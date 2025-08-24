use crate::StepEvent;
use bevy::prelude::*;
use std::f32::consts::PI;

pub struct BodyPlugin;

impl Plugin for BodyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
        app.add_systems(Update, update_body_orientation);
        app.add_systems(Update, step_body);
    }
}

#[derive(Component, Reflect)]
pub struct Body {
    orientations: Vec<Quat>,
    cursor: usize,
}

impl Body {
    pub fn from_orientations(orientations: Vec<Quat>) -> Option<Self> {
        if orientations.len() == 0 {
            return None;
        }

        Some(Self {
            orientations,
            cursor: 0,
        })
    }

    pub fn orientation(&self) -> Quat {
        self.orientations[self.cursor]
    }

    pub fn step(&mut self) {
        if self.cursor < self.orientations.len() {
            self.cursor += 1;
        }
    }
}

fn update_body_orientation(mut query: Query<(&mut Transform, &Body), With<Body>>) {
    for (mut transform, body) in query.iter_mut() {
        transform.rotation = body.orientation();
    }
}

fn step_body(mut reader: EventReader<StepEvent>, mut query: Query<&mut Body>) {
    for _event in reader.read() {
        for mut body in query.iter_mut() {
            body.step();
        }
    }
}

fn create_orientations() -> Vec<Quat> {
    (0..100)
        .into_iter()
        .map(|yaw| Quat::from_euler(EulerRot::XYZ, 0., 0., yaw as f32 / PI))
        .collect()
}

/// set up a simple 3D scene
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // cube
    commands.spawn((
        Body::from_orientations(create_orientations()).expect("at least one orientation"),
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}
