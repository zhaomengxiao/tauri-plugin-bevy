//! Mobile platform implementation for the Bevy plugin.

use serde::de::DeserializeOwned;
use std::sync::{Arc, Mutex};
use tauri::{
    plugin::{PluginApi, PluginHandle},
    AppHandle, Runtime,
};

use crate::viewport::SharedViewportRegistry;
use crate::BevyPluginOptions;
use crate::Result;

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_bevy);

// Initializes the Kotlin or Swift plugin classes
pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    api: PluginApi<R, C>,
    _options: BevyPluginOptions,
) -> crate::Result<Bevy<R>> {
    #[cfg(target_os = "android")]
    let handle = api.register_android_plugin("", "BevyPlugin")?;
    #[cfg(target_os = "ios")]
    let handle = api.register_ios_plugin(init_plugin_bevy)?;

    Ok(Bevy {
        handle,
        viewport_registry: SharedViewportRegistry::default(),
        bevy_ready: Arc::new(Mutex::new(false)),
    })
}

/// Access to the Bevy APIs on mobile platforms.
///
/// Note: Bevy on mobile requires native platform-specific implementation.
/// This is a placeholder for future mobile support.
pub struct Bevy<R: Runtime> {
    handle: PluginHandle<R>,
    viewport_registry: SharedViewportRegistry,
    bevy_ready: Arc<Mutex<bool>>,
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

    /// Set viewport configuration.
    pub fn set_viewport(&self, _id: String, _x: f32, _y: f32, _width: f32, _height: f32) -> Result<()> {
        // Mobile implementation would call native plugin
        Ok(())
    }

    /// Inject keyboard input (not applicable on mobile).
    pub fn inject_keyboard(&self, _key: &str, _pressed: bool) -> Result<()> {
        // Mobile uses touch input, not keyboard
        Ok(())
    }

    /// Legacy ping command.
    pub fn ping(&self, payload: crate::models::PingRequest) -> crate::Result<crate::models::PingResponse> {
        self.handle
            .run_mobile_plugin("ping", payload)
            .map_err(Into::into)
    }
}
