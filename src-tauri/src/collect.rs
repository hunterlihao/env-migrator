use crate::crypto::hex_sha256;
use crate::model::{CatalogItem, EnvVar, ItemKind, ManifestItem, SensitiveHit};
use crate::paths;
use regex::Regex;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// 单文件采集上限，避免把超大模型文件读进内存。
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// 敏感扫描单文件读取上限。
const SCAN_MAX_BYTES: u64 = 512 * 1024;

/// 采集结果：清单条目 + 待写入 zip 的文件内容。
pub struct Collected {
    pub items: Vec<ManifestItem>,
    pub files: Vec<(String, Vec<u8>)>,
    pub warnings: Vec<String>,
}

/// 把 id 规整为可用于 zip 路径的安全片段。
fn sanitize(id: &str) -> String {
    id.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

fn read_limited(path: &Path) -> Result<Vec<u8>, String> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if meta.len() > MAX_FILE_BYTES {
        return Err(format!("超过 {}MB 上限，已跳过", MAX_FILE_BYTES / 1024 / 1024));
    }
    std::fs::read(path).map_err(|e| e.to_string())
}

/// 采集一个文件或目录。
fn collect_path(
    id: &str,
    category: &str,
    template: &str,
    actual: &Path,
    sensitive: bool,
    out: &mut Collected,
) {
    if actual.is_file() {
        match read_limited(actual) {
            Ok(bytes) => {
                let sha = hex_sha256(&bytes);
                let archive = format!("files/{}", sanitize(id));
                out.files.push((archive.clone(), bytes));
                out.items.push(ManifestItem {
                    id: id.to_string(),
                    category: category.to_string(),
                    kind: ItemKind::File,
                    source: actual.to_string_lossy().to_string(),
                    target: template.to_string(),
                    sha256: Some(sha),
                    sensitive,
                    archive_path: Some(archive),
                    env: None,
                });
            }
            Err(e) => out.warnings.push(format!("{id}: {e}")),
        }
    } else if actual.is_dir() {
        let prefix = format!("files/{}/", sanitize(id));
        for entry in WalkDir::new(actual).follow_links(false) {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    out.warnings.push(e.to_string());
                    continue;
                }
            };
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            match read_limited(path) {
                Ok(bytes) => {
                    let rel = path.strip_prefix(actual).unwrap_or(path);
                    let rel_s = rel.to_string_lossy().replace('\\', "/");
                    out.files.push((format!("{}{}", prefix, rel_s), bytes));
                }
                Err(e) => out.warnings.push(format!("{}: {e}", path.display())),
            }
        }
        out.items.push(ManifestItem {
            id: id.to_string(),
            category: category.to_string(),
            kind: ItemKind::File,
            source: actual.to_string_lossy().to_string(),
            target: template.to_string(),
            sha256: None,
            sensitive,
            archive_path: Some(prefix),
            env: None,
        });
    }
}

fn collect_catalog_file(ci: &CatalogItem, out: &mut Collected) {
    let actual = PathBuf::from(paths::expand(&ci.source));
    if !actual.exists() {
        out.warnings.push(format!("{} 不存在，已跳过", ci.label));
        return;
    }
    collect_path(&ci.id, &ci.category, &ci.source, &actual, ci.sensitive, out);
}

fn decode_reg_string(rv: &winreg::RegValue) -> Option<String> {
    use winreg::enums::{REG_EXPAND_SZ, REG_SZ};
    if rv.vtype != REG_SZ && rv.vtype != REG_EXPAND_SZ {
        return None;
    }
    let u16s: Vec<u16> = rv
        .bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    let s = String::from_utf16_lossy(&u16s);
    Some(s.trim_end_matches('\0').to_string())
}

fn is_sensitive_name(name: &str) -> bool {
    let upper = name.to_uppercase();
    ["KEY", "TOKEN", "SECRET", "PASSWORD", "PASS", "API", "CREDENTIAL"]
        .iter()
        .any(|k| upper.contains(k))
}

fn collect_env(out: &mut Collected) -> Result<(), String> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let env = hkcu
        .open_subkey_with_flags("Environment", KEY_READ)
        .map_err(|e| format!("读取用户环境变量失败: {e}"))?;

    for item in env.enum_values() {
        let (name, rv) = match item {
            Ok(v) => v,
            Err(_) => continue,
        };
        let value = match decode_reg_string(&rv) {
            Some(v) => v,
            None => continue,
        };
        let sensitive = is_sensitive_name(&name);
        let id = format!("env-user::{}", name);
        out.items.push(ManifestItem {
            id,
            category: "env".to_string(),
            kind: ItemKind::EnvVar,
            source: name.clone(),
            target: name.clone(),
            sha256: None,
            sensitive,
            archive_path: None,
            env: Some(EnvVar {
                scope: "user".to_string(),
                name,
                value,
                sensitive,
            }),
        });
    }
    Ok(())
}

/// 采集所有选中项。
pub fn collect_items(selected: &[String], custom_dirs: &[String]) -> Result<Collected, String> {
    let catalog = crate::catalog::build_catalog();
    let mut out = Collected {
        items: Vec::new(),
        files: Vec::new(),
        warnings: Vec::new(),
    };

    for id in selected {
        match catalog.iter().find(|c| &c.id == id) {
            Some(ci) => match ci.kind {
                ItemKind::File => collect_catalog_file(ci, &mut out),
                ItemKind::EnvVar => {
                    collect_env(&mut out)?;
                }
            },
            None => {}
        }
    }

    // 用户自定义目录
    for (i, dir) in custom_dirs.iter().enumerate() {
        let p = PathBuf::from(dir);
        if !p.exists() {
            out.warnings.push(format!("自定义目录不存在: {dir}"));
            continue;
        }
        let id = format!("custom-{i}");
        let template = paths::templatize(dir);
        collect_path(&id, "custom", &template, &p, false, &mut out);
    }

    Ok(out)
}

// ---------------- 敏感信息扫描 ----------------

fn scan_patterns() -> Vec<(&'static str, Regex)> {
    let defs = [
        ("OpenAI Key", r"sk-[A-Za-z0-9]{20,}"),
        ("GitHub Token", r"ghp_[A-Za-z0-9]{20,}"),
        ("AWS Access Key", r"AKIA[0-9A-Z]{16}"),
        ("私钥文件", r"-----BEGIN [A-Z ]*PRIVATE KEY-----"),
        (
            "疑似凭据",
            r"(?i)(api[_-]?key|secret|token|password)\s*[:=]\s*\S{6,}",
        ),
    ];
    defs.iter()
        .filter_map(|(name, pat)| Regex::new(pat).ok().map(|re| (*name, re)))
        .collect()
}

fn mask(s: &str) -> String {
    let head: String = s.chars().take(6).collect();
    format!("{}***", head)
}

fn scan_file(item_id: &str, path: &Path, patterns: &[(&'static str, Regex)], hits: &mut Vec<SensitiveHit>) {
    let meta = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(_) => return,
    };
    if !meta.is_file() || meta.len() > SCAN_MAX_BYTES {
        return;
    }
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(_) => return,
    };
    // 跳过二进制文件
    if bytes.iter().take(2048).any(|&b| b == 0) {
        return;
    }
    let text = String::from_utf8_lossy(&bytes);
    for (name, re) in patterns {
        if let Some(m) = re.find(&text) {
            hits.push(SensitiveHit {
                item_id: item_id.to_string(),
                pattern: (*name).to_string(),
                sample: mask(m.as_str()),
            });
        }
    }
}

/// 扫描选中项中的敏感信息。
pub fn scan_sensitive(selected: &[String], custom_dirs: &[String]) -> Vec<SensitiveHit> {
    let catalog = crate::catalog::build_catalog();
    let patterns = scan_patterns();
    let mut hits = Vec::new();

    let mut targets: Vec<(String, PathBuf)> = Vec::new();
    for id in selected {
        if let Some(ci) = catalog.iter().find(|c| &c.id == id) {
            if ci.kind == ItemKind::File {
                targets.push((ci.id.clone(), PathBuf::from(paths::expand(&ci.source))));
            }
        }
    }
    for (i, dir) in custom_dirs.iter().enumerate() {
        targets.push((format!("custom-{i}"), PathBuf::from(dir)));
    }

    for (id, path) in targets {
        if path.is_file() {
            scan_file(&id, &path, &patterns, &mut hits);
        } else if path.is_dir() {
            for entry in WalkDir::new(&path).max_depth(4) {
                if let Ok(e) = entry {
                    if e.file_type().is_file() {
                        scan_file(&id, e.path(), &patterns, &mut hits);
                    }
                }
            }
        }
    }
    hits
}
