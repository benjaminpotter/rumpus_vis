use bevy::prelude::*;
use rumpus_vis::*;

// I basically want to show an animation.
// The keyframes are the data input.
// For example
//  - orientations,
//  - positions
//
//  Data can be read from a bag file.

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(ControlPlugin)
        .add_plugins(BodyPlugin)
        .add_plugins(ToolPlugin)
        .add_plugins(BagPlugin)
        .add_systems(Startup, setup)
        .run();
}

/// set up a simple 3D scene
fn setup(mut commands: Commands) {
    // light
    commands.spawn((
        PointLight {
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));

    // camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
