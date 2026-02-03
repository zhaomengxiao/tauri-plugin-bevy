//! Tauri plugin for integrating Bevy 3D engine with Tauri applications.
//!
//! This plugin enables multi-viewport rendering, where Bevy content can be
//! rendered to multiple DOM elements within a Tauri window.
//!
//! # Example
//!
//! ```rust,no_run
//! use tauri::Manager;
//!
//! tauri::Builder::default()
//!     .plugin(tauri_plugin_bevy::init())
//!     .run(tauri::generate_context!())
//!     .expect("error while running tauri application");
//! ```

use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

// Public exports
pub use models::*;
pub use error::{Error, Result};

// Core modules
#[cfg(desktop)]
mod desktop;
#[cfg(mobile)]
mod mobile;

mod bevy_runtime;
mod commands;
mod error;
mod models;
mod viewport;
mod viewport_input;
mod window;
mod auto_camera;
mod scene;

// Re-export key types for users
pub use bevy_runtime::BevyRuntime;
pub use viewport::{EditorCamera, SharedViewportRegistry, ViewportData, ViewportId, ViewportRegistry, ViewportClipData, ViewportClipRegistry, update_viewport};
pub use viewport_input::{
    ViewportInputPlugin, ViewportInputState, ViewportMouseEvent, ViewportKeyboardEvent,
    ViewportMouseButton, MouseEventType, viewport_to_world_ray, point_in_viewport, window_to_viewport_coords
};
pub use auto_camera::{CameraConfigRegistry, DefaultCameraConfig, auto_create_cameras, auto_remove_cameras};
pub use window::{css_to_physical_pixels, handle_window_factor_change, handle_window_resize, physical_to_css_pixels, replace_window_handle};
pub use scene::{EntityInfo, ComponentData, SceneQueryCache, SceneQueryPlugin};

// Platform-specific Bevy type
#[cfg(desktop)]
use desktop::Bevy;
#[cfg(mobile)]
use mobile::Bevy;

/// App 自定义回调 - 允许应用在 Bevy 初始化时注册插件
///
/// # 约束
/// Bevy 0.18 不支持运行时动态插件。此回调在 app.finish() 之前调用，
/// 是应用添加自定义 Bevy 插件和系统的唯一时机。
pub type AppCustomizer = Box<dyn FnOnce(&mut bevy::prelude::App) + Send + 'static>;

/// Thread-safe wrapper for AppCustomizer
///
/// Uses interior mutability (Arc<Mutex>) to allow the customizer to be stored
/// in Tauri's state management which requires Sync and Clone.
#[derive(Default, Clone)]
pub struct SyncAppCustomizer(pub std::sync::Arc<std::sync::Mutex<Option<AppCustomizer>>>);

unsafe impl Sync for SyncAppCustomizer {}
unsafe impl Send for SyncAppCustomizer {}

impl SyncAppCustomizer {
    /// Take the customizer out of the wrapper (can only be called once)
    pub fn take(&self) -> Option<AppCustomizer> {
        self.0.lock().unwrap().take()
    }

    /// Create a new wrapper with a customizer
    pub fn new(customizer: AppCustomizer) -> Self {
        Self(std::sync::Arc::new(std::sync::Mutex::new(Some(customizer))))
    }
}

/// Plugin initialization options.
pub struct BevyPluginOptions {
    /// Target frame rate (default: 60).
    pub target_fps: u32,
    /// Whether the window should be transparent (default: true).
    pub transparent: bool,
    /// Enable custom event loop integration (default: true).
    pub enable_event_loop_integration: bool,
    /// Optional callback to customize the Bevy App during initialization.
    ///
    /// This is called after core plugins are registered but before
    /// app.finish() and app.cleanup(). Use this to register custom
    /// Bevy plugins specific to your application.
    pub app_customizer: Option<SyncAppCustomizer>,
}

impl Default for BevyPluginOptions {
    fn default() -> Self {
        Self {
            target_fps: 60,
            transparent: true,
            enable_event_loop_integration: true,
            app_customizer: Some(SyncAppCustomizer::default()),
        }
    }
}

impl BevyPluginOptions {
    /// Create new plugin options with the specified target FPS.
    pub fn with_fps(mut self, fps: u32) -> Self {
        self.target_fps = fps;
        self
    }

    /// Set whether the window should be transparent.
    pub fn with_transparency(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }

    /// Enable or disable event loop integration.
    pub fn with_event_loop_integration(mut self, enabled: bool) -> Self {
        self.enable_event_loop_integration = enabled;
        self
    }

    /// Set an App customizer callback.
    ///
    /// The callback will be invoked during Bevy initialization,
    /// allowing you to register custom plugins, systems, and resources.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use bevy::prelude::*;
    ///
    /// tauri_plugin_bevy::init_with_options(
    ///     tauri_plugin_bevy::BevyPluginOptions::default()
    ///         .with_app_customizer(|app: &mut App| {
    ///             app.add_plugins(MyCustomPlugin);
    ///         })
    /// )
    /// ```
    pub fn with_app_customizer<F>(mut self, f: F) -> Self
    where
        F: FnOnce(&mut bevy::prelude::App) + Send + 'static,
    {
        self.app_customizer = Some(SyncAppCustomizer::new(Box::new(f)));
        self
    }
}

/// Extensions to [`tauri::App`], [`tauri::AppHandle`] and [`tauri::Window`] to access the Bevy APIs.
pub trait BevyExt<R: Runtime> {
    /// Get access to the Bevy APIs.
    fn bevy(&self) -> &Bevy<R>;
}

impl<R: Runtime, T: Manager<R>> BevyExt<R> for T {
    fn bevy(&self) -> &Bevy<R> {
        self.state::<Bevy<R>>().inner()
    }
}

/// Initializes the plugin with default options.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    init_with_options(BevyPluginOptions::default())
}

/// Initializes the plugin with custom options.
pub fn init_with_options<R: Runtime>(options: BevyPluginOptions) -> TauriPlugin<R> {
    Builder::new("bevy")
        .invoke_handler(tauri::generate_handler![
            commands::update_frame,
            commands::is_bevy_ready,
            commands::init_bevy,
            commands::reset_runtime,
            commands::get_runtime_state,
            commands::set_camera_preset,
            commands::set_camera_transform,
            commands::get_camera_transform,
            commands::set_viewport_focus,
            commands::get_viewport_focus,
            commands::list_entities,
            commands::set_viewport,
            commands::set_viewports_batch,
            commands::inject_keyboard,
            commands::inject_keyboard_viewport,
            commands::inject_mouse,
            commands::get_viewport_count,
            commands::list_viewports,
            commands::remove_viewport,
            commands::sync_window_size,
            commands::ping,
        ])
        .setup(|app, api| {
            #[cfg(mobile)]
            let bevy = mobile::init(app, api, options)?;
            #[cfg(desktop)]
            let bevy = desktop::init(app, api, options)?;
            app.manage(bevy);
            Ok(())
        })
        .build()
}

// Re-export BevyFrameTicker on desktop
#[cfg(desktop)]
pub use desktop::BevyFrameTicker;
