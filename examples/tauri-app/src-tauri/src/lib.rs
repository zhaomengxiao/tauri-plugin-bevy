//! Example Tauri application demonstrating the Bevy plugin integration.

// Import the bevy_plugin module
mod bevy_plugin;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![greet])
        // Initialize the Bevy plugin with custom app setup
        .plugin(tauri_plugin_bevy::init_with_options(
            tauri_plugin_bevy::BevyPluginOptions::default()
                .with_app_customizer(|app: &mut bevy::prelude::App| {
                    // Register the demo scene plugin
                    // This adds the interactive 3D scene with shapes, lighting, and mouse picking
                    app.add_plugins(bevy_plugin::DemoScenePlugin);
                })
        ))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
