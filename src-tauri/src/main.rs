#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri_plugin_opener::OpenerExt;

/// Opens https://www.heshamkholef.com in the user's default system browser.
#[tauri::command]
fn open_site(app: tauri::AppHandle) -> Result<(), String> {
    app.opener()
        .open_url("https://www.heshamkholef.com", None::<&str>)
        .map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![open_site])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
