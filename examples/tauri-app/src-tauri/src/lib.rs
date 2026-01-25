//! Example Tauri application demonstrating the Bevy plugin integration.

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![greet])
        // Initialize the Bevy plugin with default options
        .plugin(tauri_plugin_bevy::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
