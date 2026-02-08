use avian3d::prelude::*;
use bevy::prelude::*;

use crate::fps_controls_plugin::{FpsCamera, Player};

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Player entity with capsule collider
    commands.spawn((
        Transform::from_xyz(0.0, 4.0, 0.0),
        Visibility::default(),
        RigidBody::Dynamic,
        Collider::capsule(0.4, 2.0),
        LinearVelocity::default(),
        AngularVelocity::default(),
        Friction::new(0.2),
        ColliderDensity(60.0),
        Player,
        LockedAxes::ROTATION_LOCKED,
        // Add a ray caster for ground detection
        RayCaster::new(Vec3::ZERO, Dir3::NEG_Y).with_max_distance(2.5),
        children!((
            Camera3d::default(),
            Transform::from_xyz(0.0, 0.7, 0.0),
            FpsCamera { sensitivity: 0.1 },
        )),
    ));

    // Circular base with collider
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(12.0, 0.1),
        children!((
            Mesh3d(meshes.add(Circle::new(12.0))),
            Transform {
                rotation: Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
                ..default()
            },
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb_u8(200, 200, 200),
                // unlit: true,
                ..default()
            })),
        )),
    ));

    // Cube with collider
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb_u8(124, 144, 255),
            // unlit: true,
            ..default()
        })),
        Transform::from_xyz(3.0, 4.0, 3.0),
        RigidBody::Dynamic,
        Collider::cuboid(1.0, 1.0, 1.0),
    ));

    // Light
    commands.spawn((
        PointLight {
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));
}