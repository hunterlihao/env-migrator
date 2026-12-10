mod bundle;
mod catalog;
mod collect;
mod crypto;
mod model;
mod paths;
mod restore;

use model::*;

#[tauri::command]
fn list_catalog() -> Vec<CatalogItem> {
    catalog::build_catalog()
}

#[tauri::command]
fn scan_sensitive(selected_ids: Vec<String>, custom_dirs: Vec<String>) -> Vec<SensitiveHit> {
    collect::scan_sensitive(&selected_ids, &custom_dirs)
}

#[tauri::command]
fn create_bundle(req: CreateRequest) -> Result<BundleInfo, String> {
    bundle::create(&req)
}

#[tauri::command]
fn inspect_bundle(path: String, passphrase: String) -> Result<InspectResult, String> {
    bundle::inspect(&path, &passphrase)
}

#[tauri::command]
fn restore_bundle(req: RestoreRequest) -> Result<RestoreReport, String> {
    restore::restore(&req)
}

#[tauri::command]
fn is_elevated() -> bool {
    restore::is_elevated()
}

#[tauri::command]
fn default_output_path() -> String {
    let base = std::env::var("USERPROFILE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    let ts = chrono::Local::now().format("%Y%m%d-%H%M%S");
    base.join(format!("env-migration-{}.envmig", ts))
        .to_string_lossy()
        .to_string()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            list_catalog,
            scan_sensitive,
            create_bundle,
            inspect_bundle,
            restore_bundle,
            is_elevated,
            default_output_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
