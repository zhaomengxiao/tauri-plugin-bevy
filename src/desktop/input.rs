//! Input handling methods for the Bevy plugin.

use crate::{bevy, models, Result};

impl<R: tauri::Runtime> super::Bevy<R> {
    /// Inject keyboard input.
    pub fn inject_keyboard(&self, key: &str, pressed: bool) -> Result<()> {
        if let Some(runtime) = self.runtime_mut().as_mut() {
            runtime.inject_keyboard_input(key, pressed);
            Ok(())
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    /// Inject keyboard input for a specific viewport.
    pub fn inject_keyboard_viewport(&self, key: &str, pressed: bool, viewport_id: &str) -> Result<()> {
        if let Some(runtime) = self.runtime_mut().as_mut() {
            runtime.inject_keyboard_viewport(key, pressed, viewport_id);
            Ok(())
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    /// Inject mouse input for a specific viewport.
    pub fn inject_mouse(&self, input: models::MouseInput) -> Result<()> {
        if let Some(runtime) = self.runtime_mut().as_mut() {
            runtime.inject_mouse(input);
            Ok(())
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    /// Set keyboard focus to a specific viewport.
    ///
    /// This determines which viewport receives keyboard input events.
    pub fn set_viewport_focus(&self, viewport_id: Option<String>) -> Result<()> {
        if let Some(runtime) = self.runtime_mut().as_mut() {
            let world = runtime.app_mut().world_mut();
            let mut input_state = world.resource_mut::<bevy::ViewportInputState>();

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
        if let Some(runtime) = self.runtime_mut().as_ref() {
            let world = runtime.app().world();
            let input_state = world.resource::<bevy::ViewportInputState>();

            Ok(input_state.get_keyboard_focus().map(|s| s.clone()))
        } else {
            Err(crate::Error::BevyNotReady)
        }
    }

    /// Inject keyboard input (legacy method, now same as inject_keyboard).
    pub fn inject_keyboard_mut(&self, key: &str, pressed: bool) -> Result<()> {
        self.inject_keyboard(key, pressed)
    }
}
