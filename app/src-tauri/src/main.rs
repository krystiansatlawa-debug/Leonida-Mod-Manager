#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod download;
mod staging;
mod install_plan;
mod discovery;
mod dependencies;
mod diagnostics;
mod packages;
mod vodka;
#[tauri::command]
fn launcher_info() -> serde_json::Value {
 serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"configured":cfg!(windows) && !cfg!(debug_assertions) && option_env!("LEONIDA_UPDATER_PUBLIC_KEY").is_some_and(|k|!k.trim().is_empty())})
}

#[tauri::command]
fn check_directory(path: String) -> Result<String, String> {
 if std::path::Path::new(&path).is_dir() { Ok("Katalog istnieje. Zgodność z grą nie została jeszcze sprawdzona.".into()) } else { Err("Nie znaleziono katalogu.".into()) }
}
fn main() { tauri::Builder::default().plugin({
 let mut updater=tauri_plugin_updater::Builder::new();
 if let Some(key)=option_env!("LEONIDA_UPDATER_PUBLIC_KEY").filter(|k|!k.trim().is_empty()){updater=updater.pubkey(key.trim());}
 updater.build()
 }).manage(download::DownloadState::default()).invoke_handler(tauri::generate_handler![vodka::existing_frameworks,install_plan::repair_install,install_plan::verify_installations,vodka::scan_existing_mods,vodka::vodka_layout,packages::prepare_package,launcher_info,check_directory,download::download_asset,download::cancel_download,staging::list_downloads,staging::stage_zip,install_plan::preview_install,install_plan::install_new_files,install_plan::installed_records,install_plan::backup_mod,install_plan::list_backups,install_plan::verify_backup,install_plan::apply_update,install_plan::disable_mod,install_plan::enable_mod,install_plan::uninstall_disabled,install_plan::restore_version,dependencies::scan_dependencies,dependencies::scan_runtime_conflicts,diagnostics::analyze_logs,install_plan::scan_ownership_conflicts,discovery::discover_portal]).run(tauri::generate_context!()).expect("Leonida startup failed"); }
