const COMMANDS: &[&str] = &[
    "update_frame",
    "is_bevy_ready",
    "init_bevy",
    "reset_runtime",
    "get_runtime_state",
    "set_viewport",
    "set_viewports_batch",
    "set_camera_preset",
    "set_camera_transform",
    "get_camera_transform",
    "set_viewport_focus",
    "get_viewport_focus",
    "list_entities",
    "inject_keyboard",
    "inject_keyboard_viewport",
    "inject_mouse",
    "get_viewport_count",
    "list_viewports",
    "remove_viewport",
    "sync_window_size",
    "ping",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .ios_path("ios")
        .build();
}
