use crate::model::*;
use crate::{collect, crypto, paths};
use std::io::{Cursor, Read, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

fn hostname() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "unknown".to_string())
}

/// 读取迁移包字节，必要时解密。
pub fn read_bundle(path: &str, passphrase: &str) -> Result<Vec<u8>, String> {
    let data = std::fs::read(path).map_err(|e| format!("读取迁移包失败: {e}"))?;
    if crypto::is_encrypted_blob(&data) {
        if passphrase.is_empty() {
            return Err("该迁移包已加密，请输入口令".into());
        }
        crypto::decrypt(&data, passphrase)
    } else {
        Ok(data)
    }
}

fn read_manifest(archive: &mut ZipArchive<Cursor<Vec<u8>>>) -> Result<Manifest, String> {
    let mut f = archive
        .by_name("manifest.json")
        .map_err(|_| "迁移包缺少 manifest.json".to_string())?;
    let mut s = String::new();
    f.read_to_string(&mut s).map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|e| format!("manifest 解析失败: {e}"))
}

/// 创建迁移包。
pub fn create(req: &CreateRequest) -> Result<BundleInfo, String> {
    if req.output_path.trim().is_empty() {
        return Err("请指定输出路径".into());
    }

    let collected = collect::collect_items(&req.selected_ids, &req.custom_dirs)?;
    if collected.items.is_empty() {
        return Err("没有采集到任何内容，请检查所选项目是否存在".into());
    }

    let manifest = Manifest {
        schema_version: 1,
        created_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        source_host: hostname(),
        encrypted: !req.passphrase.is_empty(),
        items: collected.items.clone(),
    };

    // 在内存中构建 zip
    let mut zip_bytes: Vec<u8> = Vec::new();
    {
        let mut zw = ZipWriter::new(Cursor::new(&mut zip_bytes));
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zw.start_file("manifest.json", opts)
            .map_err(|e| e.to_string())?;
        let mjson = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
        zw.write_all(&mjson).map_err(|e| e.to_string())?;

        for (archive_path, bytes) in &collected.files {
            zw.start_file(archive_path.as_str(), opts)
                .map_err(|e| e.to_string())?;
            zw.write_all(bytes).map_err(|e| e.to_string())?;
        }
        zw.finish().map_err(|e| e.to_string())?;
    }

    // 可选加密
    let final_bytes = if req.passphrase.is_empty() {
        zip_bytes
    } else {
        crypto::encrypt(&zip_bytes, &req.passphrase)?
    };

    if let Some(parent) = std::path::Path::new(&req.output_path).parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("创建输出目录失败: {e}"))?;
        }
    }
    std::fs::write(&req.output_path, &final_bytes).map_err(|e| format!("写入迁移包失败: {e}"))?;

    Ok(BundleInfo {
        path: req.output_path.clone(),
        size: final_bytes.len() as u64,
        sha256: crypto::hex_sha256(&final_bytes),
        item_count: manifest.items.len(),
        encrypted: manifest.encrypted,
    })
}

fn preview_item(it: &ManifestItem) -> PreviewItem {
    match it.kind {
        ItemKind::EnvVar => PreviewItem {
            id: it.id.clone(),
            category: it.category.clone(),
            kind: it.kind,
            target: it
                .env
                .as_ref()
                .map(|e| e.name.clone())
                .unwrap_or_else(|| it.target.clone()),
            sensitive: it.sensitive,
            exists: true,
            action: "env".to_string(),
            env: it.env.clone(),
        },
        ItemKind::File => {
            let resolved = paths::expand(&it.target);
            let exists = std::path::Path::new(&resolved).exists();
            PreviewItem {
                id: it.id.clone(),
                category: it.category.clone(),
                kind: it.kind,
                target: resolved,
                sensitive: it.sensitive,
                exists,
                action: if exists { "overwrite" } else { "add" }.to_string(),
                env: None,
            }
        }
    }
}

/// 查看迁移包内容并生成还原预览。
pub fn inspect(path: &str, passphrase: &str) -> Result<InspectResult, String> {
    let zip_bytes = read_bundle(path, passphrase)?;
    let mut archive =
        ZipArchive::new(Cursor::new(zip_bytes)).map_err(|e| format!("迁移包损坏: {e}"))?;
    let manifest = read_manifest(&mut archive)?;
    let preview = manifest.items.iter().map(preview_item).collect();
    Ok(InspectResult { manifest, preview })
}
