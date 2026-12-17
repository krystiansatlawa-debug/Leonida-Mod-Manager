#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[tauri::command]
fn check_directory(path: String) -> Result<String, String> {
 if std::path::Path::new(&path).is_dir() { Ok("Katalog istnieje. Zgodność z grą nie została jeszcze sprawdzona.".into()) } else { Err("Nie znaleziono katalogu.".into()) }
}
fn main() { tauri::Builder::default().invoke_handler(tauri::generate_handler![check_directory]).run(tauri::generate_context!()).expect("VICE startup failed"); }