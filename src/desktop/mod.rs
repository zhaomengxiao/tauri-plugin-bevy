//! Desktop platform implementation for the Bevy plugin.

mod input;

use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{plugin::PluginApi, AppHandle, Emitter, Runtime, WebviewWindow};

use crate::api::{self, ViewportAPI};
use crate::bevy::BevyRuntime;
use crate::bevy::SharedViewportRegistry;
use crate::BevyPluginOptions;
use crate::Result;

pub use api::BevyFrameTicker;

/// Initialize the Bevy plugin for desktop platforms.
pub fn init<R: Runtime, C: serde::de::DeserializeOwned>(
    app: &AppHandle<R>,
    _api: PluginApi<R, C>,
    options: BevyPluginOptions,
) -> Result<Bevy<R>> {
    let viewport_registry = SharedViewportRegistry::default();
    let target_fps = options.target_fps;
    let app_customizer = options.app_customizer.clone();
    let target_frame_duration = Duration::from_secs_f64(1.0 / target_fps as f64);

    Ok(Bevy {
        app: app.clone(),
        runtime: Arc::new(Mutex::new(None)),
        viewport_registry,
        options,
        bevy_ready: Arc::new(Mutex::new(false)),
        app_customizer,
        target_frame_duration,
    })
}

/// Access to the Bevy APIs.
pub struct Bevy<R: Runtime> {
    app: AppHandle<R>,
    runtime: Arc<Mutex<Option<BevyRuntime>>>,
    viewport_registry: SharedViewportRegistry,
    options: BevyPluginOptions,
    bevy_ready: Arc<Mutex<bool>>,
    app_customizer: Option<crate::SyncAppCustomizer>,
    target_frame_duration: Duration,
}

impl<R: Runtime> Bevy<R> {
    /// Check if Bevy runtime is ready.
    pub fn is_ready(&self) -> bool {
        *self.bevy_ready.lock().unwrap()
    }

    /// Get the viewport registry.
    pub fn viewport_registry(&self) -> &SharedViewportRegistry {
        &self.viewport_registry
    }

    /// Initialize the Bevy runtime (called during first window event).
    pub fn init_runtime(&self, window: WebviewWindow<R>) -> Result<()> {
        self.init_runtime_internal(window)
    }

    /// Internal initialization method.
    fn init_runtime_internal(&self, window: WebviewWindow<R>) -> Result<()> {
        let mut runtime_guard = self.runtime.lock().unwrap();
        if runtime_guard.is_some() {
            return Ok(());
        }

        // Take the customizer (can only be used once)
        let customizer = self.app_customizer.as_ref().and_then(|c| c.take());

        let runtime = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            BevyRuntime::new(window, self.viewport_registry.0.clone(), customizer)
        })) {
            Ok(r) => r,
            Err(e) => {
                return Err(crate::Error::Bevy(format!("BevyRuntime::new panicked: {:?}", e)));
            }
        };

        // Emit ready event
        let _ = self.app.emit("bevy-ready", ());

        *self.bevy_ready.lock().unwrap() = true;
        *runtime_guard = Some(runtime);

        Ok(())
    }

    /// Update Bevy without sleep (for external frame control).
    pub fn update_without_sleep(&self) -> Result<()> {
        if let Some(runtime) = self.runtime.lock().unwrap().as_mut() {
            runtime.update_without_sleep();
        }
        Ok(())
    }

    /// Handle a window event.
    pub fn handle_window_event(&self, event: tauri::WindowEvent) -> Result<()> {
        if let Some(runtime) = self.runtime.lock().unwrap().as_mut() {
            runtime.handle_window_event(event);
        }
        Ok(())
    }

    /// Get the target frame duration.
    pub fn target_frame_duration(&self) -> Duration {
        self.target_frame_duration
    }

    /// Get a reference to the app handle.
    pub fn app(&self) -> &AppHandle<R> {
        &self.app
    }

    /// Get the plugin options.
    pub fn options(&self) -> &BevyPluginOptions {
        &self.options
    }

    /// Get whether the runtime is initialized.
    pub fn has_runtime(&self) -> bool {
        self.runtime.lock().unwrap().is_some()
    }

    /// Get mutable reference to the runtime (for internal use).
    pub fn runtime_mut(&self) -> std::sync::MutexGuard<'_, Option<BevyRuntime>> {
        self.runtime.lock().unwrap()
    }

    /// Initialize runtime if not already initialized.
    pub fn ensure_runtime(&self) -> Result<()> {
        if self.runtime.lock().unwrap().is_some() {
            return Ok(());
        }
        Err(crate::Error::Bevy("Runtime must be initialized externally".to_string()))
    }

    /// Reset the Bevy runtime, allowing re-initialization after errors.
    ///
    /// This will:
    /// 1. Drop the existing runtime (if any)
    /// 2. Clear the bevy_ready flag
    /// 3. Allow init_runtime to be called again
    ///
    /// Use this when the runtime has encountered a panic or error
    /// and needs to be re-initialized.
    pub fn reset_runtime(&self) -> Result<()> {
        // Clear the runtime
        {
            let mut runtime_guard = self.runtime.lock().unwrap();
            *runtime_guard = None;
        }

        // Clear the ready flag
        *self.bevy_ready.lock().unwrap() = false;

        eprintln!("[BEVY INFO] Runtime has been reset. Call init_bevy to re-initialize.");

        Ok(())
    }

    /// Get the current runtime state.
    ///
    /// Returns information about whether the runtime is ready,
    /// whether it exists, the current frame count, and viewport count.
    pub fn get_runtime_state(&self) -> crate::models::RuntimeState {
        let ready = self.is_ready();
        let exists = self.has_runtime();
        let viewport_count = self.viewport_count();

        let frame_count = if let Some(runtime) = self.runtime.lock().unwrap().as_ref() {
            runtime.frame_count()
        } else {
            0
        };

        crate::models::RuntimeState::new(ready, exists, frame_count, viewport_count)
    }

    // ========== Viewport API (delegates to shared API) ==========

    /// Set viewport configuration (without clipping).
    pub fn set_viewport(&self, id: String, x: f32, y: f32, width: f32, height: f32) -> Result<()> {
        api::set_viewport(&self.viewport_registry, id, x, y, width, height)
    }

    /// Set viewport configuration with clipping information.
    #[allow(clippy::too_many_arguments)]
    pub fn set_viewport_with_clipping(
        &self,
        id: String,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        original_width: f32,
        original_height: f32,
        clip_offset_x: f32,
        clip_offset_y: f32,
    ) -> Result<()> {
        api::set_viewport_with_clipping(
            &self.viewport_registry,
            id,
            x,
            y,
            width,
            height,
            original_width,
            original_height,
            clip_offset_x,
            clip_offset_y,
        )
    }

    /// Get the number of registered viewports.
    pub fn viewport_count(&self) -> usize {
        self.viewport_registry.count()
    }

    /// List all viewport IDs.
    pub fn list_viewports(&self) -> Vec<String> {
        self.viewport_registry.list_ids()
    }

    /// Remove a viewport by ID.
    pub fn remove_viewport(&self, id: &str) -> bool {
        self.viewport_registry.remove(id)
    }

    // ========== Camera API (delegates to shared API) ==========

    /// Set a camera preset for a viewport.
    pub fn set_camera_preset(&self, viewport_id: &str, preset: crate::models::CameraPreset) -> Result<()> {
        if let Some(runtime) = self.runtime_mut().as_mut() {
            api::set_camera_preset(runtime, viewport_id, preset)
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    /// Set a camera transform for a viewport.
    pub fn set_camera_transform(&self, viewport_id: &str, transform: crate::models::CameraTransform) -> Result<()> {
        if let Some(runtime) = self.runtime_mut().as_mut() {
            api::set_camera_transform(runtime, viewport_id, transform)
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    /// Get the current transform for a viewport's camera.
    pub fn get_camera_transform(&self, viewport_id: &str) -> Result<Option<crate::models::CameraTransform>> {
        if let Some(runtime) = self.runtime_mut().as_ref() {
            api::get_camera_transform(runtime, viewport_id)
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    // ========== Scene API (delegates to shared API) ==========

    /// List entities in the scene.
    pub fn list_entities(&self, filter: &str) -> Result<Vec<crate::models::EntityInfo>> {
        if let Some(runtime) = self.runtime_mut().as_mut() {
            api::list_entities(runtime, filter)
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }
}

impl<R: Runtime> ViewportAPI for Bevy<R> {
    fn set_viewport(&self, id: String, x: f32, y: f32, width: f32, height: f32) -> Result<()> {
        self.set_viewport(id, x, y, width, height)
    }

    fn set_viewport_with_clipping(
        &self,
        id: String,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        original_width: f32,
        original_height: f32,
        clip_offset_x: f32,
        clip_offset_y: f32,
    ) -> Result<()> {
        self.set_viewport_with_clipping(
            id,
            x,
            y,
            width,
            height,
            original_width,
            original_height,
            clip_offset_x,
            clip_offset_y,
        )
    }

    fn viewport_count(&self) -> usize {
        self.viewport_count()
    }

    fn list_viewports(&self) -> Vec<String> {
        self.list_viewports()
    }

    fn remove_viewport(&self, id: &str) -> bool {
        self.remove_viewport(id)
    }
}
