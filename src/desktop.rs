//! Desktop platform implementation for the Bevy plugin.

use serde::de::DeserializeOwned;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{plugin::PluginApi, AppHandle, Emitter, Runtime, WebviewWindow};

use crate::bevy_runtime::BevyRuntime;
use crate::viewport::SharedViewportRegistry;
use crate::BevyPluginOptions;
use crate::Result;

/// Initialize the Bevy plugin for desktop platforms.
pub fn init<R: Runtime, C: DeserializeOwned>(
    app: &AppHandle<R>,
    _api: PluginApi<R, C>,
    options: BevyPluginOptions,
) -> crate::Result<Bevy<R>> {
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

    /// Set viewport configuration (without clipping - for backward compatibility).
    pub fn set_viewport(&self, id: String, x: f32, y: f32, width: f32, height: f32) -> Result<()> {
        self.viewport_registry.set_viewport(&id, x, y, width, height);
        Ok(())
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
        self.viewport_registry.set_viewport_with_clipping(
            &id,
            x,
            y,
            width,
            height,
            original_width,
            original_height,
            clip_offset_x,
            clip_offset_y,
        );
        Ok(())
    }

    /// Inject keyboard input.
    pub fn inject_keyboard(&self, key: &str, pressed: bool) -> Result<()> {
        if let Some(runtime) = self.runtime.lock().unwrap().as_mut() {
            runtime.inject_keyboard_input(key, pressed);
            Ok(())
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    /// Inject keyboard input for a specific viewport.
    pub fn inject_keyboard_viewport(&self, key: &str, pressed: bool, viewport_id: &str) -> Result<()> {
        if let Some(runtime) = self.runtime.lock().unwrap().as_mut() {
            runtime.inject_keyboard_viewport(key, pressed, viewport_id);
            Ok(())
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    /// Inject mouse input for a specific viewport.
    pub fn inject_mouse(&self, input: crate::models::MouseInput) -> Result<()> {
        if let Some(runtime) = self.runtime.lock().unwrap().as_mut() {
            runtime.inject_mouse(input);
            Ok(())
        } else {
            Err(crate::Error::BevyNotReady)
        }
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

    /// Inject keyboard input (legacy method, now same as inject_keyboard).
    pub fn inject_keyboard_mut(&self, key: &str, pressed: bool) -> Result<()> {
        self.inject_keyboard(key, pressed)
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

    /// Set a camera preset for a viewport.
    ///
    /// This registers a camera configuration for the viewport.
    /// The camera will be updated on the next frame by the sync_camera_config system.
    pub fn set_camera_preset(&self, viewport_id: &str, preset: crate::models::CameraPreset) -> Result<()> {
        if let Some(runtime) = self.runtime.lock().unwrap().as_mut() {
            let config = preset.to_config();
            let world = runtime.app_mut().world_mut();

            // Register in config registry - the sync_camera_config system will update the camera
            let mut config_registry = world.resource_mut::<crate::auto_camera::CameraConfigRegistry>();
            config_registry.register(viewport_id.to_string(), config);

            eprintln!("[BEVY INFO] Camera preset '{:?}' registered for viewport '{}'", preset, viewport_id);

            Ok(())
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    /// Set a camera transform for a viewport.
    ///
    /// This directly sets the transform for a camera.
    /// The camera will be updated on the next frame by the sync_camera_config system.
    pub fn set_camera_transform(&self, viewport_id: &str, transform: crate::models::CameraTransform) -> Result<()> {
        if let Some(runtime) = self.runtime.lock().unwrap().as_mut() {
            let position = transform.position_vec3();
            let look_at = transform.look_at_vec3();
            let up = transform.up_vec3();

            let world = runtime.app_mut().world_mut();

            // Register in config registry - the sync_camera_config system will update the camera
            let config = crate::auto_camera::DefaultCameraConfig {
                position,
                look_at,
                up,
                order: 0,
            };
            let mut config_registry = world.resource_mut::<crate::auto_camera::CameraConfigRegistry>();
            config_registry.register(viewport_id.to_string(), config);

            eprintln!("[BEVY INFO] Camera transform registered for viewport '{}'", viewport_id);

            Ok(())
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    /// Get the current transform for a viewport's camera.
    ///
    /// Returns the registered config or None if not found.
    pub fn get_camera_transform(&self, viewport_id: &str) -> Result<Option<crate::models::CameraTransform>> {
        if let Some(runtime) = self.runtime.lock().unwrap().as_ref() {
            let world = runtime.app().world();
            let config_registry = world.resource::<crate::auto_camera::CameraConfigRegistry>();

            Ok(config_registry.get(viewport_id).map(|config| crate::models::CameraTransform {
                position: config.position.to_array(),
                look_at: config.look_at.to_array(),
                up: config.up.to_array(),
            }))
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    /// Set keyboard focus to a specific viewport.
    ///
    /// This determines which viewport receives keyboard input events.
    pub fn set_viewport_focus(&self, viewport_id: Option<String>) -> Result<()> {
        if let Some(runtime) = self.runtime.lock().unwrap().as_mut() {
            let world = runtime.app_mut().world_mut();
            let mut input_state = world.resource_mut::<crate::viewport_input::ViewportInputState>();

            // Log before moving
            if let Some(ref id) = viewport_id {
                eprintln!("[BEVY INFO] Keyboard focus set to viewport '{}'", id);
            } else {
                eprintln!("[BEVY INFO] Keyboard focus cleared");
            }

            input_state.set_keyboard_focus(viewport_id);

            Ok(())
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    /// Get the current keyboard focus viewport.
    ///
    /// Returns the viewport ID with keyboard focus, or None if no focus.
    pub fn get_viewport_focus(&self) -> Result<Option<String>> {
        if let Some(runtime) = self.runtime.lock().unwrap().as_ref() {
            let world = runtime.app().world();
            let input_state = world.resource::<crate::viewport_input::ViewportInputState>();

            Ok(input_state.get_keyboard_focus().map(|s| s.clone()))
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    /// List entities in the scene.
    ///
    /// @param filter - Filter type: "named" (entities with Name), "cameras", or "all" (with names)
    pub fn list_entities(&self, filter: &str) -> Result<Vec<crate::models::EntityInfo>> {
        if let Some(runtime) = self.runtime.lock().unwrap().as_mut() {
            let world = runtime.app_mut().world_mut();

            let scene_entities = match filter {
                "cameras" => crate::scene::list_cameras(world),
                _ => crate::scene::list_named_entities(world),
            };

            // Convert scene::EntityInfo to models::EntityInfo
            let entities = scene_entities
                .into_iter()
                .map(|e| crate::models::EntityInfo {
                    id: e.id,
                    name: e.name,
                })
                .collect();

            Ok(entities)
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }
}

/// Frame ticker helper for controlling frame rate in custom event loops.
pub struct BevyFrameTicker {
    target_frame_duration: Duration,
    last_frame: std::time::Instant,
}

impl BevyFrameTicker {
    /// Create a new frame ticker with the target FPS.
    pub fn new(target_fps: u32) -> Self {
        Self {
            target_frame_duration: Duration::from_secs_f64(1.0 / target_fps as f64),
            last_frame: std::time::Instant::now(),
        }
    }

    /// Tick the frame ticker, calling the update function if enough time has elapsed.
    ///
    /// Returns true if the update function was called.
    pub fn tick<F>(&mut self, update_fn: F) -> bool
    where
        F: FnOnce(),
    {
        let now = std::time::Instant::now();
        let elapsed = now - self.last_frame;

        if elapsed >= self.target_frame_duration {
            update_fn();
            self.last_frame = now;
            true
        } else {
            false
        }
    }

    /// Sleep if needed to maintain target frame rate.
    pub fn sleep_if_needed(&self) {
        let elapsed = self.last_frame.elapsed();
        if elapsed < self.target_frame_duration {
            std::thread::sleep(self.target_frame_duration - elapsed);
        }
    }

    /// Get the target frame duration.
    pub fn target_duration(&self) -> Duration {
        self.target_frame_duration
    }

    /// Reset the last frame time to now.
    pub fn reset(&mut self) {
        self.last_frame = std::time::Instant::now();
    }
}

impl From<&BevyPluginOptions> for BevyFrameTicker {
    fn from(options: &BevyPluginOptions) -> Self {
        Self::new(options.target_fps)
    }
}
