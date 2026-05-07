use bevy::{pbr::ExtendedMaterial, prelude::*};

pub mod vertex_snap;

pub struct RaptureEffectsPlugin;

impl Plugin for RaptureEffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<
            ExtendedMaterial<StandardMaterial, vertex_snap::VertexSnapExtension>,
        >::default());
    }
}

pub mod prelude {
    pub use super::{RaptureEffectsPlugin, vertex_snap::VertexSnapExtension};
}
