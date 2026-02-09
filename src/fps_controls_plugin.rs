use avian3d::prelude::{LinearVelocity, RayHits};
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use bevy_inspector_egui::bevy_egui::input::{
    egui_wants_any_keyboard_input, egui_wants_any_pointer_input,
};

pub struct FpsControlsPlugin;

impl Plugin for FpsControlsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_mouse).add_systems(
            Update,
            (
                handle_movement.run_if(not(egui_wants_any_keyboard_input)),
                handle_mouse_look,
                handle_escape,
                handle_jump,
                handle_mouse_click.run_if(not(egui_wants_any_pointer_input)),
            ),
        );
    }
}

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct FpsCamera {
    pub sensitivity: f32,
}

fn setup_mouse(mut cursor_options: Query<&mut CursorOptions, With<PrimaryWindow>>) {
    if let Ok(mut cursor) = cursor_options.single_mut() {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
}

fn handle_escape(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut cursor_options: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        if let Ok(mut cursor) = cursor_options.single_mut() {
            cursor.grab_mode = CursorGrabMode::None;
            cursor.visible = true;
        }
    }
}

fn handle_mouse_click(
    mouse: Res<ButtonInput<MouseButton>>,
    mut cursor_options: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if mouse.just_pressed(MouseButton::Left) {
        if let Ok(mut cursor) = cursor_options.single_mut() {
            cursor.grab_mode = CursorGrabMode::Locked;
            cursor.visible = false;
        }
    }
}

fn handle_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<(&Transform, &mut LinearVelocity), With<Player>>,
    camera_query: Query<&Transform, (With<FpsCamera>, Without<Player>)>,
    cursor_options: Query<&CursorOptions, With<PrimaryWindow>>,
) {
    if let Ok(cursor) = cursor_options.single() {
        if cursor.grab_mode == CursorGrabMode::None {
            return;
        }
    }
    let camera_transform = camera_query.single().unwrap();
    let fwd = camera_transform.forward();
    let right = camera_transform.right();

    let mut direction = Vec3::ZERO;

    if keyboard_input.pressed(KeyCode::KeyW) {
        direction += *fwd;
    }
    if keyboard_input.pressed(KeyCode::KeyS) {
        direction -= *fwd;
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        direction -= *right;
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        direction += *right;
    }

    let speed = 10.0;
    let movement = direction.normalize_or_zero() * speed;

    if let Ok((_, mut velocity)) = player_query.single_mut() {
        // Keep vertical velocity from gravity, only update horizontal movement
        let new_vel = Vec3::new(movement.x, velocity.y, movement.z);
        velocity.0 = new_vel;
    }
}

fn handle_mouse_look(
    accumulated_mouse_motion: Res<AccumulatedMouseMotion>,
    mut query: Query<(&mut Transform, &FpsCamera)>,
    cursor_options: Query<&CursorOptions, With<PrimaryWindow>>,
) {
    if let Ok(cursor) = cursor_options.single() {
        if cursor.grab_mode == CursorGrabMode::None {
            return;
        }
    }
    let delta = accumulated_mouse_motion.delta;

    for (mut transform, camera) in query.iter_mut() {
        let (mut yaw, mut pitch, _) = transform.rotation.to_euler(EulerRot::YXZ);

        pitch -= (delta.y * camera.sensitivity).to_radians();
        yaw -= (delta.x * camera.sensitivity).to_radians();

        pitch = pitch.clamp(-std::f32::consts::PI / 2.0, std::f32::consts::PI / 2.0);

        transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
    }
}

fn handle_jump(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<(&mut LinearVelocity, &RayHits), With<Player>>,
) {
    if keyboard_input.just_pressed(KeyCode::Space) {
        if let Ok((mut velocity, hits)) = player_query.single_mut() {
            // Only allow jump if player is grounded (ray hits something below)
            if !hits.is_empty() {
                velocity.y = 8.0;
            }
        }
    }
}
