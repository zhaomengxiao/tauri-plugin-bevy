//! Keyboard-controlled camera movement system.
//!
//! This module provides a camera controller that responds to keyboard input
//! to move and rotate the camera. It demonstrates:
//! - WASD movement in the horizontal plane
//! - Q/E for up/down movement
//! - Mouse drag for camera rotation
//! - Per-viewport keyboard focus support

use bevy::prelude::*;
use bevy::input::keyboard::KeyCode;
use tauri_plugin_bevy::ViewportInputState;
use tauri_plugin_bevy::ViewportId;
use tauri_plugin_bevy::EditorCamera;

/// Movement speed in units per second.
const MOVE_SPEED: f32 = 5.0;

/// Boost multiplier when Shift is held.
const SPRINT_MULTIPLIER: f32 = 3.0;

/// Marker component for cameras that can be controlled by keyboard.
#[derive(Component)]
pub struct KeyboardControlled {
    /// Current movement speed.
    pub speed: f32,
    /// Whether rotation is enabled.
    pub enable_rotation: bool,
}

impl Default for KeyboardControlled {
    fn default() -> Self {
        Self {
            speed: MOVE_SPEED,
            enable_rotation: true,
        }
    }
}

/// Resource storing mouse drag state for camera rotation.
#[derive(Resource, Default)]
pub struct CameraRotationState {
    /// Whether we're currently dragging to rotate.
    pub is_dragging: bool,
    /// Previous mouse position for delta calculation.
    pub previous_pos: Option<Vec2>,
    /// The viewport being rotated.
    pub active_viewport: Option<String>,
}

impl CameraRotationState {
    /// Start a drag operation.
    pub fn start_drag(&mut self, viewport_id: String) {
        self.is_dragging = true;
        self.active_viewport = Some(viewport_id);
    }

    /// End the current drag operation.
    pub fn end_drag(&mut self) {
        self.is_dragging = false;
        self.active_viewport = None;
        self.previous_pos = None;
    }

    /// Update drag position and return the delta.
    #[allow(dead_code)]
    pub fn update_position(&mut self, pos: Vec2) -> Option<Vec2> {
        let delta = if let Some(prev) = self.previous_pos {
            pos - prev
        } else {
            Vec2::ZERO
        };
        self.previous_pos = Some(pos);
        Some(delta)
    }
}

/// System to move keyboard-controlled cameras based on WASD input.
///
/// This system:
/// 1. Reads keyboard state from the global ButtonInput resource
/// 2. Moves cameras with the KeyboardControlled component
/// 3. Respects per-viewport keyboard focus from ViewportInputState
pub fn move_keyboard_controlled_cameras(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    input_state: Res<ViewportInputState>,
    mut cameras: Query<(
        &ViewportId,
        &mut Transform,
        &KeyboardControlled,
    )>,
) {
    let dt = time.delta_secs();

    // Calculate movement direction from WASD keys
    let mut move_dir = Vec3::ZERO;

    if keyboard.pressed(KeyCode::KeyW) {
        move_dir.z -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        move_dir.z += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyA) {
        move_dir.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) {
        move_dir.x += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyQ) {
        move_dir.y -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyE) {
        move_dir.y += 1.0;
    }

    // If no movement input, skip
    if move_dir == Vec3::ZERO {
        return;
    }

    // Normalize the movement direction
    let move_dir = move_dir.normalize();

    // Apply sprint multiplier if Shift is held
    let speed_boost = if keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight) {
        SPRINT_MULTIPLIER
    } else {
        1.0
    };

    // Get the viewport with keyboard focus, if any
    let focused_viewport = input_state.get_keyboard_focus().map(|s| s.as_str());

    for (viewport_id, mut transform, controller) in cameras.iter_mut() {
        // Check if this viewport should respond to keyboard input
        if let Some(focused) = focused_viewport {
            // Only move if this viewport has focus
            if focused != viewport_id.0 {
                continue;
            }
        }

        // Calculate the movement direction relative to the camera's orientation
        let forward = transform.forward();
        let right = transform.right();
        let up = transform.up();

        // Forward/backward (W/S) - move in the XZ plane (flatten the forward vector)
        let forward_flat = Vec3::new(forward.x, 0.0, forward.z).normalize();
        let movement = if move_dir.z != 0.0 {
            forward_flat * move_dir.z
        } else {
            Vec3::ZERO
        };

        // Left/right (A/D)
        let strafe = if move_dir.x != 0.0 {
            right * move_dir.x
        } else {
            Vec3::ZERO
        };

        // Up/down (Q/E)
        let vertical = if move_dir.y != 0.0 {
            up * move_dir.y
        } else {
            Vec3::ZERO
        };

        // Combine all movement directions
        let total_movement = (movement + strafe + vertical).normalize();

        // Apply the movement
        transform.translation += total_movement * controller.speed * speed_boost * dt;
    }
}

/// System to rotate keyboard-controlled cameras via mouse drag.
///
/// This system:
/// 1. Reads mouse drag events from ViewportInputState
/// 2. Rotates cameras based on mouse movement
/// 3. Only rotates the camera with keyboard focus
pub fn rotate_keyboard_controlled_cameras(
    input_state: Res<ViewportInputState>,
    mut rotation_state: ResMut<CameraRotationState>,
    mut cameras: Query<(
        &ViewportId,
        &mut Transform,
        &KeyboardControlled,
    )>,
) {
    // Get the last mouse event
    let last_event = match &input_state.last_mouse_event {
        Some(e) => e,
        None => return,
    };

    // Handle mouse button state for drag
    let is_left_pressed = input_state.is_button_pressed(&last_event.viewport_id, tauri_plugin_bevy::ViewportMouseButton::Left);

    // Check if we should start/end drag
    if is_left_pressed && !rotation_state.is_dragging {
        rotation_state.start_drag(last_event.viewport_id.clone());
    } else if !is_left_pressed && rotation_state.is_dragging {
        rotation_state.end_drag();
        return;
    }

    // Only process rotation if we're actively dragging
    if !rotation_state.is_dragging {
        return;
    }

    // Check if this event is for the active viewport
    if rotation_state.active_viewport.as_ref() != Some(&last_event.viewport_id) {
        return;
    }

    // Get the focused viewport
    let focused_viewport = match input_state.get_keyboard_focus() {
        Some(v) => v,
        None => return,
    };

    // Calculate mouse delta from movement
    let mouse_delta = match last_event.event_type {
        tauri_plugin_bevy::MouseEventType::Move => {
            // Get previous position from state
            if let Some(prev) = rotation_state.previous_pos {
                last_event.position - prev
            } else {
                rotation_state.previous_pos = Some(last_event.position);
                return;
            }
        }
        _ => {
            rotation_state.previous_pos = Some(last_event.position);
            return;
        }
    };

    rotation_state.previous_pos = Some(last_event.position);

    // Find and rotate the camera for this viewport
    for (viewport_id, mut transform, controller) in cameras.iter_mut() {
        if viewport_id.0.as_str() != focused_viewport {
            continue;
        }

        if !controller.enable_rotation {
            continue;
        }

        // Rotate based on mouse delta (normalized coordinates)
        // Use a sensitivity factor for smooth rotation
        let sensitivity = 2.0;

        // Yaw (horizontal rotation) - rotate around Y axis
        transform.rotate_y(-mouse_delta.x * sensitivity);

        // Pitch (vertical rotation) - rotate around local X axis
        transform.rotate_local_x(-mouse_delta.y * sensitivity);

        // Clamp pitch to avoid gimbal lock
        let forward = transform.forward();
        let pitch = forward.y.acos();

        // Limit pitch to roughly 85 degrees up/down
        const MAX_PITCH: f32 = 85.0_f32.to_radians();
        const MIN_PITCH: f32 = 5.0_f32.to_radians(); // Prevent looking straight up

        if pitch > MAX_PITCH || pitch < MIN_PITCH {
            // Revert the pitch rotation by rotating back
            transform.rotate_local_x(mouse_delta.y * sensitivity);
        }
    }
}

/// Plugin that registers keyboard-controlled camera systems.
pub struct KeyboardCameraPlugin;

impl Plugin for KeyboardCameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraRotationState>();
        app.add_systems(Startup, add_keyboard_controlled_to_cameras);
        app.add_systems(Update, add_keyboard_controlled_to_cameras);
        app.add_systems(Update, move_keyboard_controlled_cameras);
        app.add_systems(Update, rotate_keyboard_controlled_cameras);
    }

    fn name(&self) -> &str {
        "KeyboardCameraPlugin"
    }
}

/// System that automatically adds KeyboardControlled component to all EditorCamera cameras.
///
/// This system runs on startup and every update to ensure that any cameras created
/// by the auto_camera system also get keyboard control capabilities.
fn add_keyboard_controlled_to_cameras(
    mut commands: Commands,
    cameras: Query<(Entity, &ViewportId), (With<EditorCamera>, Without<KeyboardControlled>)>,
) {
    for (entity, viewport_id) in cameras.iter() {
        commands.entity(entity).insert(KeyboardControlled::default());
        eprintln!("[KeyboardCamera] Added keyboard control to camera for viewport: {}", viewport_id.0);
    }
}

/// Helper function to add a keyboard-controlled camera to a viewport.
///
/// # Arguments
///
/// * `commands` - The Bevy commands resource
/// * `viewport_id` - The ID of the viewport this camera belongs to
/// * `position` - The initial position of the camera
/// * `look_at` - The point the camera should look at
///
/// # Returns
///
/// The entity ID of the created camera.
///
/// # Note
///
/// This function is provided for manual camera creation. The example app uses
/// the auto-camera system which automatically creates cameras and the
/// `add_keyboard_controlled_to_cameras` system adds the KeyboardControlled
/// component to them.
#[allow(dead_code)]
pub fn spawn_keyboard_controlled_camera(
    commands: &mut Commands,
    viewport_id: String,
    position: Vec3,
    look_at: Vec3,
) -> Entity {
    let transform = Transform::from_translation(position)
        .looking_at(look_at, Vec3::Y);

    commands.spawn((
        Camera3d::default(),
        Camera {
            // This will be set by the viewport system
            viewport: None,
            ..default()
        },
        transform,
        EditorCamera,
        ViewportId(viewport_id),
        KeyboardControlled::default(),
    )).id()
}
