//! Per-viewport input event handling for mouse and keyboard.
//!
//! This module provides:
//! - Event storage for per-viewport input events
//! - Systems to process input events in Bevy
//! - Utilities for raycasting and interaction

use bevy::prelude::*;
use bevy::input::keyboard::KeyCode;
use bevy::input::mouse::MouseButton;
use bevy::picking::pointer::{PointerInput, PointerId, PointerAction, Location, PointerButton};
use bevy::window::{PrimaryWindow, WindowRef};
use bevy::camera::RenderTarget;
use std::collections::HashMap;

/// A mouse button event associated with a specific viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ViewportMouseButton {
    Left,
    Right,
    Middle,
    Other(u16),
}

impl ViewportMouseButton {
    /// Convert from Bevy's MouseButton.
    pub fn from_bevy(button: MouseButton) -> Self {
        match button {
            MouseButton::Left => Self::Left,
            MouseButton::Right => Self::Right,
            MouseButton::Middle => Self::Middle,
            MouseButton::Other(code) => Self::Other(code),
            MouseButton::Back => Self::Other(3),
            MouseButton::Forward => Self::Other(4),
        }
    }

    /// Convert to Bevy's MouseButton.
    pub fn to_bevy(self) -> MouseButton {
        match self {
            Self::Left => MouseButton::Left,
            Self::Right => MouseButton::Right,
            Self::Middle => MouseButton::Middle,
            Self::Other(code) => MouseButton::Other(code),
        }
    }

    /// Parse from string representation (from frontend).
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            "middle" => Some(Self::Middle),
            _ => None,
        }
    }

    /// Convert to Bevy picking's PointerButton for pointer events.
    pub fn to_pointer_button(self) -> PointerButton {
        match self {
            Self::Left => PointerButton::Primary,
            Self::Right => PointerButton::Secondary,
            Self::Middle => PointerButton::Middle,
            Self::Other(_) => PointerButton::Primary, // Fallback to primary
        }
    }
}

/// The type of mouse event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseEventType {
    /// Mouse moved within the viewport.
    Move,
    /// Mouse button pressed or released.
    Button,
    /// Mouse wheel scrolled.
    Wheel,
    /// Mouse entered the viewport.
    Enter,
    /// Mouse left the viewport.
    Leave,
}

/// A mouse event associated with a specific viewport.
#[derive(Event, Debug, Clone)]
pub struct ViewportMouseEvent {
    /// The viewport that received this event.
    pub viewport_id: String,
    /// Mouse position in viewport-relative normalized coordinates (0-1).
    pub position: Vec2,
    /// The mouse button involved (if any).
    pub button: Option<ViewportMouseButton>,
    /// Whether the button was pressed (true) or released (false).
    pub pressed: bool,
    /// The type of mouse event.
    pub event_type: MouseEventType,
}

/// A keyboard event associated with a specific viewport.
#[derive(Event, Debug, Clone)]
pub struct ViewportKeyboardEvent {
    /// The viewport that should receive this keyboard event.
    pub viewport_id: String,
    /// The key code.
    pub key_code: KeyCode,
    /// Whether the key was pressed (true) or released (false).
    pub pressed: bool,
    /// The raw key string from the frontend.
    pub raw_key: String,
}

/// Resource storing the latest per-viewport input states.
#[derive(Resource, Default)]
pub struct ViewportInputState {
    /// Current mouse position per viewport (normalized coordinates).
    pub mouse_position: HashMap<String, Vec2>,
    /// Current mouse button state per viewport.
    pub mouse_buttons: HashMap<String, HashMap<ViewportMouseButton, bool>>,
    /// Current keyboard focus (which viewport last received keyboard input).
    pub keyboard_focus: Option<String>,
    /// Which viewport is currently hovered by the mouse.
    pub hovered_viewport: Option<String>,
    /// The last mouse event received (for systems to poll).
    pub last_mouse_event: Option<ViewportMouseEvent>,
    /// The last keyboard event received (for systems to poll).
    pub last_keyboard_event: Option<ViewportKeyboardEvent>,
}

impl ViewportInputState {
    /// Get the current mouse position for a viewport.
    pub fn get_mouse_position(&self, viewport_id: &str) -> Option<Vec2> {
        self.mouse_position.get(viewport_id).copied()
    }

    /// Set the mouse position for a viewport.
    pub fn set_mouse_position(&mut self, viewport_id: String, position: Vec2) {
        self.mouse_position.insert(viewport_id, position);
    }

    /// Check if a mouse button is pressed for a viewport.
    pub fn is_button_pressed(&self, viewport_id: &str, button: ViewportMouseButton) -> bool {
        self.mouse_buttons
            .get(viewport_id)
            .and_then(|buttons| buttons.get(&button))
            .copied()
            .unwrap_or(false)
    }

    /// Set a mouse button state for a viewport.
    pub fn set_button_state(&mut self, viewport_id: String, button: ViewportMouseButton, pressed: bool) {
        self.mouse_buttons
            .entry(viewport_id)
            .or_insert_with(HashMap::new)
            .insert(button, pressed);
    }

    /// Set the keyboard focus to a viewport.
    pub fn set_keyboard_focus(&mut self, viewport_id: Option<String>) {
        self.keyboard_focus = viewport_id;
    }

    /// Get the viewport with keyboard focus.
    pub fn get_keyboard_focus(&self) -> Option<&String> {
        self.keyboard_focus.as_ref()
    }

    /// Set the hovered viewport.
    pub fn set_hovered_viewport(&mut self, viewport_id: Option<String>) {
        self.hovered_viewport = viewport_id;
    }

    /// Get the currently hovered viewport.
    pub fn get_hovered_viewport(&self) -> Option<&String> {
        self.hovered_viewport.as_ref()
    }
}

/// Convert normalized viewport coordinates to world coordinates using a camera.
///
/// # Arguments
///
/// * `viewport_pos` - Normalized position within the viewport (0-1)
/// * `camera` - The camera component
/// * `camera_transform` - The camera's global transform
///
/// # Returns
///
/// A ray in world space originating from the camera through the screen position.
pub fn viewport_to_world_ray(
    viewport_pos: Vec2,
    camera: &Camera,
    camera_transform: &GlobalTransform,
) -> Option<Ray3d> {
    if !camera.is_active {
        return None;
    }

    // Get the viewport size
    let viewport = camera.viewport.as_ref()?;
    let viewport_size = viewport.physical_size;

    // Convert normalized viewport position to physical pixel position
    let pixel_pos = Vec2::new(
        viewport_pos.x * viewport_size.x as f32,
        viewport_pos.y * viewport_size.y as f32,
    );

    // Use Bevy's viewport to world conversion
    camera.viewport_to_world(camera_transform, pixel_pos).ok()
}

/// Check if a point in normalized window coordinates is within a viewport.
///
/// # Arguments
///
/// * `point` - Normalized window coordinates (0-1)
/// * `viewport_rect` - (x, y, width, height) in normalized coordinates
///
/// # Returns
///
/// true if the point is within the viewport, false otherwise.
pub fn point_in_viewport(point: Vec2, viewport_rect: (f32, f32, f32, f32)) -> bool {
    let (x, y, width, height) = viewport_rect;
    point.x >= x
        && point.x <= x + width
        && point.y >= y
        && point.y <= y + height
}

/// Convert window coordinates to viewport-relative normalized coordinates.
///
/// # Arguments
///
/// * `window_pos` - Normalized window coordinates (0-1)
/// * `viewport_rect` - (x, y, width, height) in normalized coordinates
///
/// # Returns
///
/// Normalized coordinates relative to the viewport (0-1), or None if outside.
pub fn window_to_viewport_coords(
    window_pos: Vec2,
    viewport_rect: (f32, f32, f32, f32),
) -> Option<Vec2> {
    let (x, y, width, height) = viewport_rect;

    // Check if point is within viewport
    if !point_in_viewport(window_pos, viewport_rect) {
        return None;
    }

    // Convert to viewport-relative coordinates
    Some(Vec2::new(
        (window_pos.x - x) / width,
        (window_pos.y - y) / height,
    ))
}

/// Plugin that registers all viewport input systems.
pub struct ViewportInputPlugin;

impl Plugin for ViewportInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ViewportInputState>();
        // In Bevy 0.18, events are automatically registered when using the Event trait
        // The events will be lazily initialized when first accessed

        // Add system to sync viewport mouse input to Bevy's picking system
        app.add_systems(Update, sync_mouse_to_picking);
    }
}

/// System that syncs viewport mouse positions to Bevy's picking system.
/// This is necessary because in Tauri, mouse events come from the webview,
/// not from the native window, so we need to manually update PointerLocation.
fn sync_mouse_to_picking(
    input_state: Res<ViewportInputState>,
    mut pointer_inputs: MessageWriter<PointerInput>,
    q_window: Query<(Entity, &Window), With<PrimaryWindow>>,
    // Track previous button state to detect changes
    mut previous_button_state: Local<HashMap<ViewportMouseButton, bool>>,
    // Track previous mouse position to calculate delta for drag events
    mut previous_mouse_pos: Local<Vec2>,
) {
    // Get the primary window for pixel conversion
    let (window_entity, window) = match q_window.single() {
        Ok(w) => w,
        Err(_) => return,
    };

    let window_size = UVec2::new(window.width().floor() as u32, window.height().floor() as u32);

    // Sync each viewport's mouse position - only send the last hovered viewport's position
    // to avoid sending duplicate pointer moves for multiple viewports
    let hovered_id = input_state.hovered_viewport.clone().unwrap_or_default();

    if let Some(normalized_pos) = input_state.mouse_position.get(&hovered_id) {
        // Convert normalized (0-1) to physical pixel coordinates
        let physical_pos = Vec2::new(
            normalized_pos.x * window_size.x as f32,
            normalized_pos.y * window_size.y as f32,
        );

        // Calculate delta from previous position (for drag events)
        let delta = physical_pos - *previous_mouse_pos;
        *previous_mouse_pos = physical_pos;

        // Create a PointerInput message to update the mouse pointer location
        // Follow the same pattern as the official mouse_pick_events function
        let primary_window_entity = q_window.single().map(|(e, _)| e).ok();
        let target = match RenderTarget::Window(WindowRef::Entity(window_entity))
            .normalize(primary_window_entity)
        {
            Some(t) => t,
            None => return,
        };

        let location = Location {
            target,
            position: physical_pos,
        };

        // Always send move event to update pointer location (with delta for dragging)
        pointer_inputs.write(PointerInput {
            pointer_id: PointerId::Mouse,
            location: location.clone(),
            action: PointerAction::Move { delta },
        });

        // Check for button state changes and send press/release events
        if let Some(buttons) = input_state.mouse_buttons.get(&hovered_id) {
            for (button, &current_pressed) in buttons {
                let previous_pressed = *previous_button_state.get(button).unwrap_or(&false);

                // Detect state change
                if current_pressed != previous_pressed {
                    let pointer_button = button.to_pointer_button();

                    if current_pressed {
                        // Button was pressed
                        pointer_inputs.write(PointerInput {
                            pointer_id: PointerId::Mouse,
                            location: location.clone(),
                            action: PointerAction::Press(pointer_button),
                        });
                    } else {
                        // Button was released
                        pointer_inputs.write(PointerInput {
                            pointer_id: PointerId::Mouse,
                            location: location.clone(),
                            action: PointerAction::Release(pointer_button),
                        });
                    }

                    // Update previous state
                    previous_button_state.insert(*button, current_pressed);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_in_viewport() {
        // Viewport covering the right half of the screen
        let viewport = (0.5, 0.0, 0.5, 1.0);

        assert!(point_in_viewport(Vec2::new(0.75, 0.5), viewport));
        assert!(!point_in_viewport(Vec2::new(0.25, 0.5), viewport));
    }

    #[test]
    fn test_window_to_viewport_coords() {
        // Viewport covering the right half of the screen
        let viewport = (0.5, 0.0, 0.5, 1.0);

        // Point in the middle of the viewport
        let result = window_to_viewport_coords(Vec2::new(0.75, 0.5), viewport);
        assert_eq!(result, Some(Vec2::new(0.5, 0.5)));

        // Point outside the viewport
        let result = window_to_viewport_coords(Vec2::new(0.25, 0.5), viewport);
        assert_eq!(result, None);
    }
}
