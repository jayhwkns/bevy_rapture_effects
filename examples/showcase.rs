//! Showcases visual effects in a simple rotating cube scene.
//!
//! Based on [Bevy's Custom Post-Processing Example](https://bevy.org/examples/shaders/custom-post-processing/)
use bevy::{
    color::palettes::css::RED, pbr::ExtendedMaterial, pbr::OpaqueRendererMethod, prelude::*,
};
use bevy_rapture_effects::prelude::*;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, RaptureEffectsPlugin))
        .add_systems(Startup, (setup, setup_ui))
        .add_systems(Update, rotate)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ExtendedMaterial<StandardMaterial, VertexSnapExtension>>>,
) {
    // camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(Vec3::new(0.0, 0.0, 5.0)).looking_at(Vec3::default(), Vec3::Y),
        Camera {
            clear_color: Color::BLACK.into(),
            ..default()
        },
    ));

    // cube
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: RED.into(),
                opaque_render_method: OpaqueRendererMethod::Forward,
                // unlit: true,
                ..Default::default()
            },
            extension: VertexSnapExtension::default(),
        })),
        Transform::from_xyz(0.0, 0.5, 0.0),
        Rotates,
    ));

    // light
    commands.spawn(DirectionalLight {
        illuminance: 1_000.,
        ..default()
    });
}

// TODO: toggle and scale effects
fn setup_ui(mut commands: Commands) {
    commands.spawn((Node {
        flex_direction: FlexDirection::Column,
        position_type: PositionType::Absolute,
        row_gap: px(6),
        left: px(12),
        bottom: px(12),
        ..Default::default()
    },));
}

#[derive(Component)]
struct Rotates;

/// Rotates any entity around the x and y axis
fn rotate(time: Res<Time>, mut query: Query<&mut Transform, With<Rotates>>) {
    for mut transform in &mut query {
        transform.rotate_x(0.55 * time.delta_secs());
        transform.rotate_z(0.15 * time.delta_secs());
    }
}
