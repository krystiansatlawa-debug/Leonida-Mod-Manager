#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod download;
mod staging;
mod install_plan;
mod discovery;
mod dependencies;
mod diagnostics;
mod packages;
mod vodka;
mod locations;
mod rpf_browser;
mod migration;
mod local_archive;
mod plugin_order;
mod app_log;
#[tauri::command]
fn launcher_info() -> serde_json::Value {
 serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"configured":cfg!(windows) && !cfg!(debug_assertions) && option_env!("LEONIDA_UPDATER_PUBLIC_KEY").is_some_and(|k|!k.trim().is_empty())})
}

#[tauri::command]
fn check_directory(path: String) -> Result<String, String> {
 if std::path::Path::new(&path).is_dir() { Ok("Katalog istnieje. Zgodność z grą nie została jeszcze sprawdzona.".into()) } else { Err("Nie znaleziono katalogu.".into()) }
}
#[tauri::command]
fn open_media_url(url:String)->Result<(),String>{
 let parsed=reqwest::Url::parse(&url).map_err(|e|e.to_string())?;
 if parsed.scheme()!="https" || !parsed.username().is_empty() || parsed.password().is_some() {return Err("Nieprawidłowy adres".into())}
 #[cfg(windows)] {
  std::process::Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler",parsed.as_str()]).spawn().map_err(|e|e.to_string())?;
  Ok(())
 }
 #[cfg(not(windows))] {Err("Otwieranie materiałów jest dostępne w Windows".into())}
}
fn main() { tauri::Builder::default().plugin({
 let mut updater=tauri_plugin_updater::Builder::new();
 if let Some(key)=option_env!("LEONIDA_UPDATER_PUBLIC_KEY").filter(|k|!k.trim().is_empty()){updater=updater.pubkey(key.trim());}
 updater.build()
 }).setup(|app|{app_log::init(app.handle());Ok(())}).manage(download::DownloadState::default()).invoke_handler(tauri::generate_handler![app_log::log_event,app_log::read_app_log,app_log::open_app_logs,app_log::export_app_report,plugin_order::list_plugin_order,plugin_order::apply_plugin_order,plugin_order::restore_plugin_order,local_archive::stage_local_archive,rpf_browser::pick_folder,migration::save_snapshot,migration::list_snapshots,migration::preview_snapshot,migration::restore_snapshot,migration::preview_migration,migration::copy_migration,install_plan::read_mod_config,install_plan::write_mod_config,rpf_browser::pick_file,rpf_browser::rebuild_copy,rpf_browser::read_media_file,rpf_browser::list_entries,rpf_browser::read_entry,rpf_browser::export_entry,locations::inspect_locations,locations::open_location,vodka::scan_duplicates,vodka::launch_vodka,vodka::disk_usage,open_media_url,vodka::detect_vodka,vodka::existing_frameworks,install_plan::repair_install,install_plan::verify_installations,vodka::scan_existing_mods,vodka::vodka_layout,packages::prepare_package,launcher_info,check_directory,download::download_asset,download::cancel_download,staging::list_downloads,staging::stage_zip,install_plan::preview_install,install_plan::install_new_files,install_plan::installed_records,install_plan::backup_mod,install_plan::list_backups,install_plan::verify_backup,install_plan::apply_update,install_plan::disable_mod,install_plan::enable_mod,install_plan::uninstall_disabled,install_plan::restore_version,dependencies::scan_dependencies,dependencies::scan_runtime_conflicts,diagnostics::analyze_logs,install_plan::scan_ownership_conflicts,discovery::discover_portal]).run(tauri::generate_context!()).expect("Leonida startup failed"); }
