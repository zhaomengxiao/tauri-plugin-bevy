const COMMANDS: &[&str] = &[
  "update_frame",
  "is_bevy_ready",
  "init_bevy",
  "set_viewport",
  "set_viewports_batch",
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
