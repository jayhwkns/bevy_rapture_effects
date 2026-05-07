//! PSX-Style vertex-snapping, otherwise known as vertex warping.
use bevy::{
    pbr::MaterialExtension, prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef,
};

/// Settings for a `MaterialExtension` that snaps vertices to a grid.
///
/// uniform 100 in Rust -> binding 100 in WGSL
#[derive(Asset, AsBindGroup, Reflect, Clone)]
pub struct VertexSnapExtension {
    /// How much the vertex position is multiplied by, floored, then divided by.
    ///
    /// Vertices are snapped to a grid where each length is (1 / multiplier)
    /// units.
    #[uniform(100)]
    multiplier: f32,
}

impl VertexSnapExtension {
    const SHADER_PATH: &str = "shaders/vertex_snap.wgsl";

    /// Creates an instance with multiplier.
    /// Falls back to 1 when multiplier is 0.
    pub fn new(multiplier: f32) -> Self {
        if multiplier == 0.0 {
            Self { multiplier: 1.0 }
        } else {
            Self { multiplier }
        }
    }
}

impl MaterialExtension for VertexSnapExtension {
    fn vertex_shader() -> ShaderRef {
        Self::SHADER_PATH.into()
    }
}

impl Default for VertexSnapExtension {
    fn default() -> Self {
        Self { multiplier: 100.0 }
    }
}
