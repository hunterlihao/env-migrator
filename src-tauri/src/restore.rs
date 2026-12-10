use crate::bundle::read_bundle;
use crate::model::*;
use crate::paths;
use std::collections::HashSet;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use zip::ZipArchive;

fn read_manifest(archive: &mut ZipArchive<Cursor<Vec<u8>>>) -> Result<Manifest, String> {
    let mut f = archive
        .by_name("manifest.json")
        .map_err(|_| "迁移包缺少 manifest.json".to_string())?;
    let mut s = String::new();
    f.read_to_string(&mut s).map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|e| format!("manifest 解析失败: {e}"))
}

fn read_entry(archive: &mut ZipArchive<Cursor<Vec<u8>>>, name: &str) -> Result<Vec<u8>, String> {
    let mut f = archive
        .by_name(name)
        .map_err(|e| format!("读取条目失败: {e}"))?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

fn backup_root() -> Result<PathBuf, String> {
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    let ts = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
    let dir = base.join("env-migrator").join("backups").join(ts);
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建备份目录失败: {e}"))?;
    Ok(dir)
}

/// 覆盖前把已存在的文件备份到备份目录。
fn backup_file(src: &Path, backup_dir: &Path, counter: &mut usize) {
    if !src.is_file() {
        return;
    }
    *counter += 1;
    let name = src
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".to_string());
    let dest = backup_dir.join(format!("{}_{}", counter, name));
    let _ = std::fs::copy(src, &dest);
}

fn write_file(dest: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(dest, bytes).map_err(|e| e.to_string())
}

fn set_user_env(name: &str, value: &str) -> Result<(), String> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE, REG_EXPAND_SZ};
    use winreg::{RegKey, RegValue};

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let env = hkcu
        .open_subkey_with_flags("Environment", KEY_SET_VALUE)
        .map_err(|e| format!("打开注册表 Environment 失败: {e}"))?;

    if value.contains('%') {
        let mut bytes: Vec<u8> = value
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        bytes.extend_from_slice(&[0, 0]);
        env.set_raw_value(name, &RegValue { bytes, vtype: REG_EXPAND_SZ })
            .map_err(|e| e.to_string())?;
    } else {
        env.set_value(name, &value).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// 广播 WM_SETTINGCHANGE，让资源管理器/新进程感知环境变量变化。
fn broadcast_env_change() {
    use windows_sys::Win32::Foundation::{LPARAM, WPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
    };

    let param: Vec<u16> = "Environment\0".encode_utf16().collect();
    let mut result: usize = 0;
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0 as WPARAM,
            param.as_ptr() as LPARAM,
            SMTO_ABORTIFHUNG,
            1000,
            &mut result,
        );
    }
}

/// 是否以管理员身份运行（通过尝试写入 HKLM 环境变量判断）。
pub fn is_elevated() -> bool {
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_WRITE};
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    hklm.open_subkey_with_flags(
        "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment",
        KEY_WRITE,
    )
    .is_ok()
}

/// 执行还原。
pub fn restore(req: &RestoreRequest) -> Result<RestoreReport, String> {
    let zip_bytes = read_bundle(&req.path, &req.passphrase)?;
    let mut archive =
        ZipArchive::new(Cursor::new(zip_bytes)).map_err(|e| format!("迁移包损坏: {e}"))?;
    let manifest = read_manifest(&mut archive)?;

    let selected: HashSet<String> = if req.selected_ids.is_empty() {
        manifest.items.iter().map(|i| i.id.clone()).collect()
    } else {
        req.selected_ids.iter().cloned().collect()
    };

    let backup_dir = backup_root()?;
    let mut counter = 0usize;
    let mut env_changed = false;
    let mut report = RestoreReport {
        restored: Vec::new(),
        skipped: Vec::new(),
        failed: Vec::new(),
        backup_dir: Some(backup_dir.to_string_lossy().to_string()),
    };

    // 一次性收集 zip 内条目名，供目录树还原时按前缀匹配
    let entry_names: Vec<String> = (0..archive.len())
        .filter_map(|i| archive.by_index(i).ok().map(|f| f.name().to_string()))
        .collect();

    for item in &manifest.items {
        if !selected.contains(&item.id) {
            continue;
        }
        match item.kind {
            ItemKind::EnvVar => {
                if let Some(env) = &item.env {
                    match set_user_env(&env.name, &env.value) {
                        Ok(_) => {
                            env_changed = true;
                            report.restored.push(format!("环境变量 {}", env.name));
                        }
                        Err(e) => report.failed.push(RestoreFailure {
                            item: env.name.clone(),
                            reason: e,
                        }),
                    }
                }
            }
            ItemKind::File => {
                let target = paths::expand(&item.target);
                let target_path = PathBuf::from(&target);
                let ap = item.archive_path.clone().unwrap_or_default();
                if ap.is_empty() {
                    report.skipped.push(item.id.clone());
                    continue;
                }

                if ap.ends_with('/') {
                    // 目录树：逐文件还原
                    let mut count = 0usize;
                    for name in &entry_names {
                        if let Some(rel) = name.strip_prefix(&ap) {
                            if rel.is_empty() || rel.ends_with('/') {
                                continue;
                            }
                            let dest = target_path.join(rel.replace('/', "\\"));
                            match read_entry(&mut archive, name) {
                                Ok(bytes) => {
                                    backup_file(&dest, &backup_dir, &mut counter);
                                    match write_file(&dest, &bytes) {
                                        Ok(_) => count += 1,
                                        Err(e) => report.failed.push(RestoreFailure {
                                            item: format!("{}::{}", item.id, rel),
                                            reason: e,
                                        }),
                                    }
                                }
                                Err(e) => report
                                    .failed
                                    .push(RestoreFailure { item: name.clone(), reason: e }),
                            }
                        }
                    }
                    if count > 0 {
                        report
                            .restored
                            .push(format!("{}（{} 个文件）", item.id, count));
                    } else {
                        report.skipped.push(item.id.clone());
                    }
                } else {
                    // 单文件
                    match read_entry(&mut archive, &ap) {
                        Ok(bytes) => {
                            backup_file(&target_path, &backup_dir, &mut counter);
                            match write_file(&target_path, &bytes) {
                                Ok(_) => report.restored.push(item.id.clone()),
                                Err(e) => report
                                    .failed
                                    .push(RestoreFailure { item: item.id.clone(), reason: e }),
                            }
                        }
                        Err(e) => report
                            .failed
                            .push(RestoreFailure { item: item.id.clone(), reason: e }),
                    }
                }
            }
        }
    }

    if env_changed {
        broadcast_env_change();
    }
    Ok(report)
}
