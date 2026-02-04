//! Core Bevy runtime integration with Tauri event loop.

use bevy::app::PluginsState;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::render::settings::{RenderCreation, WgpuSettings};
use bevy::render::RenderPlugin;
use bevy::tasks::tick_global_task_pools_on_main_thread;
use bevy::window::CompositeAlphaMode;
use bevy::picking::mesh_picking::MeshPickingPlugin;
use std::sync::Arc;
use tauri::Runtime;

use crate::models::MouseInput;
use crate::bevy::viewport::{SharedViewportRegistry, ViewportClipRegistry};
use crate::bevy::viewport_input::{
    ViewportInputPlugin, ViewportMouseEvent, ViewportKeyboardEvent, ViewportMouseButton,
    MouseEventType, ViewportInputState,
};
use crate::bevy::auto_camera::{CameraConfigRegistry, auto_create_cameras, auto_remove_cameras};
use crate::bevy::scene::SceneQueryPlugin;
use tauri::WebviewWindow;

/// Bevy runtime that manages the Bevy App and provides external frame control.
///
/// # Safety
///
/// This type is marked `Send + Sync` to allow storage in Tauri's state management,
/// but the actual Bevy `App` is not thread-safe. All access to the runtime should
/// occur on the main thread only.
pub struct BevyRuntime {
    app: App,
    frame_count: u64,
}

// SAFETY: Bevy's App is not actually thread-safe, but we ensure all access
// occurs on the main thread through Tauri's event loop.
unsafe impl Send for BevyRuntime {}
unsafe impl Sync for BevyRuntime {}

impl BevyRuntime {
    /// Create a new Bevy runtime.
    ///
    /// The `app_customizer` callback is invoked after core plugins are registered
    /// but before app.finish() and app.cleanup(). Use this to register custom plugins.
    pub fn new<R: Runtime>(
        window: WebviewWindow<R>,
        viewport_registry: Arc<std::sync::Mutex<crate::bevy::viewport::ViewportRegistry>>,
        app_customizer: Option<crate::AppCustomizer>,
    ) -> Self {
        let mut app = App::new();

        // Set up window
        app.insert_resource(ClearColor(Color::srgb(0.1, 0.1, 0.15)));
        app.insert_resource(SharedViewportRegistry(viewport_registry));
        app.insert_resource(CameraConfigRegistry::default());
        app.insert_resource(ViewportClipRegistry::default());

        // Insert the Tauri window as a NonSend resource (important!)
        app.insert_non_send_resource(window);

        // Configure Bevy plugins with primary window
        // The window handle will be replaced with Tauri's window in insert_window_handle
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Bevy".to_string(),
                        transparent: true,
                        composite_alpha_mode: CompositeAlphaMode::Auto,
                        ..default()
                    }),
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(WgpuSettings::default()),
                    ..default()
                })
                .disable::<bevy::ui::UiPlugin>()
                .disable::<bevy::audio::AudioPlugin>()
                .disable::<bevy::animation::AnimationPlugin>()
                .disable::<bevy::gltf::GltfPlugin>(),
        );

        // Add mesh picking plugins for interactive 3D objects
        // Following official Bevy 0.18 mesh_picking example pattern
        // Only MeshPickingPlugin is needed, DefaultPlugins already includes picking input
        app.add_plugins(MeshPickingPlugin);

        // Add viewport input plugin for per-viewport input events
        app.add_plugins(ViewportInputPlugin);

        // Add scene query plugin for frontend entity queries
        app.add_plugins(SceneQueryPlugin);

        // Add systems - replace window handle with Tauri window
        app.add_systems(Startup, crate::bevy::window::replace_window_handle);
        // Auto-create cameras for dynamically registered viewports
        app.add_systems(Update, auto_create_cameras);
        // Auto-remove cameras when their viewport is unregistered
        app.add_systems(Update, auto_remove_cameras);
        // Update viewports
        app.add_systems(Update, crate::bevy::viewport::update_viewport);

        // Call the app customizer if provided
        // This allows applications to register custom plugins
        if let Some(customizer) = app_customizer {
            customizer(&mut app);
        }

        app.finish();
        app.cleanup();

        Self {
            app,
            frame_count: 0,
        }
    }

    /// Update without internal sleep - for use when caller controls frame rate.
    pub fn update_without_sleep(&mut self) {
        self.frame_count += 1;

        // Check if the window still exists before updating
        // This prevents crashes during window shutdown (0x80070578)
        let world = self.app.world_mut();
        let has_window = world.contains_non_send::<tauri::WebviewWindow>();

        if !has_window {
            // Window is destroyed, skip update to prevent crashes
            return;
        }

        if self.app.plugins_state() != PluginsState::Cleaned {
            if self.app.plugins_state() != PluginsState::Ready {
                tick_global_task_pools_on_main_thread();
            }
        }

        // Use catch_unwind to handle potential panics in app.update()
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.app.update();
        }));

        if let Err(e) = result {
            // Suppress errors during shutdown (window check may fail race condition)
            eprintln!(
                "[BEVY ERROR] update_without_sleep: app.update() panicked at frame={}: {:?}",
                self.frame_count, e
            );
        }
    }

    /// Handle a window event from Tauri.
    pub fn handle_window_event(&mut self, event: tauri::WindowEvent) {
        match event {
            tauri::WindowEvent::Resized(size) => {
                crate::bevy::window::handle_window_resize(size, &mut self.app)
            }
            tauri::WindowEvent::ScaleFactorChanged {
                scale_factor,
                new_inner_size,
                ..
            } => crate::bevy::window::handle_window_factor_change(
                scale_factor,
                new_inner_size,
                &mut self.app,
            ),
            _ => {}
        }
    }

    /// Convert a frontend key string to a Bevy KeyCode.
    ///
    /// This helper function extracts the common keyboard mapping logic
    /// used by both `inject_keyboard_input` and `inject_keyboard_viewport`.
    fn parse_key_code(key: &str) -> Option<KeyCode> {
        let key_code = match key {
            "KeyW" | "w" | "W" => KeyCode::KeyW,
            "KeyA" | "a" | "A" => KeyCode::KeyA,
            "KeyS" | "s" | "S" => KeyCode::KeyS,
            "KeyD" | "d" | "D" => KeyCode::KeyD,
            "KeyQ" | "q" | "Q" => KeyCode::KeyQ,
            "KeyE" | "e" | "E" => KeyCode::KeyE,
            "Space" | " " => KeyCode::Space,
            "Enter" => KeyCode::Enter,
            "Escape" | "Esc" => KeyCode::Escape,
            "ShiftLeft" | "Shift" => KeyCode::ShiftLeft,
            "ControlLeft" | "Control" => KeyCode::ControlLeft,
            "AltLeft" | "Alt" => KeyCode::AltLeft,
            _ => return None,
        };
        Some(key_code)
    }

    /// Inject keyboard input into Bevy from the frontend.
    pub fn inject_keyboard_input(&mut self, key: &str, pressed: bool) {
        if let Some(key_code) = Self::parse_key_code(key) {
            let world = self.app.world_mut();
            let mut button_input = world.resource_mut::<ButtonInput<KeyCode>>();
            if pressed {
                button_input.press(key_code);
            } else {
                button_input.release(key_code);
            }
        }
    }

    /// Inject keyboard input for a specific viewport.
    /// This sends a ViewportKeyboardEvent that can be processed by systems.
    pub fn inject_keyboard_viewport(&mut self, key: &str, pressed: bool, viewport_id: &str) {
        let key_code = match Self::parse_key_code(key) {
            Some(kc) => kc,
            None => return,
        };

        // Create the keyboard event
        let keyboard_event = ViewportKeyboardEvent {
            viewport_id: viewport_id.to_string(),
            key_code,
            pressed,
            raw_key: key.to_string(),
        };

        // Send the event using bevy's event system
        let world = self.app.world_mut();
        // In Bevy 0.18, we need to use EventRegistry to send events
        // For now, we'll just update the global input and input state
        // The event system can be added later when needed by user code

        // Also update the global input for compatibility
        let mut button_input = world.resource_mut::<ButtonInput<KeyCode>>();
        if pressed {
            button_input.press(key_code);
        } else {
            button_input.release(key_code);
        }

        // Update keyboard focus in the input state
        let mut input_state = world.resource_mut::<ViewportInputState>();
        input_state.set_keyboard_focus(Some(viewport_id.to_string()));
        // Store the last keyboard event for systems to read
        input_state.last_keyboard_event = Some(keyboard_event);
    }

    /// Inject mouse input for a specific viewport.
    /// This sends a ViewportMouseEvent that can be processed by systems.
    ///
    /// The input coordinates (x, y) should be in viewport-relative normalized
    /// coordinates (0-1 within the viewport). This method converts them to
    /// window-relative normalized coordinates before storing them.
    pub fn inject_mouse(&mut self, input: MouseInput) {
        let viewport_id = input.viewport_id.clone().unwrap_or_default();

        // Determine the event type
        let event_type = match input.event_type.as_str() {
            "move" => MouseEventType::Move,
            "button" => MouseEventType::Button,
            "wheel" => MouseEventType::Wheel,
            "enter" => MouseEventType::Enter,
            "leave" => MouseEventType::Leave,
            _ => MouseEventType::Move,
        };

        // Parse the button if present
        let button = input.button.and_then(|b| ViewportMouseButton::from_str(&b));

        // Convert viewport-relative normalized coordinates to window-relative normalized coordinates
        // Input is (0-1) within the viewport, need to convert to (0-1) within the window
        let world = self.app.world_mut();
        let viewport_registry = world.resource::<crate::bevy::viewport::SharedViewportRegistry>();

        // Get the viewport's normalized rect from the registry
        let viewport_rect = viewport_registry
            .0
            .lock()
            .unwrap()
            .viewports
            .get(&viewport_id)
            .and_then(|data| {
                let data = data.lock().unwrap();
                Some((data.x, data.y, data.width, data.height))
            });

        // Convert from viewport-relative (0-1) to window-relative (0-1)
        let window_normalized_pos = if let Some((vx, vy, vw, vh)) = viewport_rect {
            // Clamp input to valid range
            let x = input.x.clamp(0.0, 1.0);
            let y = input.y.clamp(0.0, 1.0);
            // Convert: viewport_relative -> window_relative
            let wx = vx + x * vw;
            let wy = vy + y * vh;
            Vec2::new(wx, wy)
        } else {
            // If viewport not found in registry, use as-is (fallback)
            Vec2::new(input.x, input.y)
        };

        // Create the mouse event with window-relative coordinates
        let mouse_event = ViewportMouseEvent {
            viewport_id: viewport_id.clone(),
            position: window_normalized_pos, // Store window-relative
            button,
            pressed: input.pressed,
            event_type,
        };

        // Update the input state with window-relative coordinates
        let mut input_state = world.resource_mut::<ViewportInputState>();
        input_state.set_mouse_position(viewport_id.clone(), window_normalized_pos);

        if let Some(btn) = button {
            input_state.set_button_state(viewport_id.clone(), btn, input.pressed);
        }

        // Store the last mouse event for systems to read
        input_state.last_mouse_event = Some(mouse_event);

        // Update hovered state for enter/leave events
        match event_type {
            MouseEventType::Enter => {
                input_state.set_hovered_viewport(Some(viewport_id));
            }
            MouseEventType::Leave => {
                if input_state.get_hovered_viewport().map(|v| v == &viewport_id).unwrap_or(false) {
                    input_state.set_hovered_viewport(None);
                }
            }
            MouseEventType::Move => {
                input_state.set_hovered_viewport(Some(viewport_id));
            }
            _ => {}
        }
    }

    /// Get the current frame count.
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    /// Get mutable reference to the Bevy App.
    pub fn app_mut(&mut self) -> &mut App {
        &mut self.app
    }

    /// Get reference to the Bevy App.
    pub fn app(&self) -> &App {
        &self.app
    }
}
