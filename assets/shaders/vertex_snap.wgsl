// PSX-Style vertex-snapping, otherwise known as vertex warping.
#import bevy_pbr::{
    mesh_functions,
    forward_io::{Vertex, VertexOutput},
    view_transformations::position_world_to_clip,
};

struct VertexSnapExtension {
    multiplier: f32,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(100)
var<uniform> settings: VertexSnapExtension;

@vertex
fn vertex(in: Vertex) -> VertexOutput {
    var out: VertexOutput;

    var world_from_local = mesh_functions::get_world_from_local(in.instance_index);

    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(in.position, 1.0));

    // Snap vertex position to a grid of 1/multiplier units.
    out.world_position *= settings.multiplier;
    out.world_position = floor(out.world_position);
    out.world_position /= settings.multiplier;

    out.position = position_world_to_clip(out.world_position.xyz);
    out.uv = in.uv;

    return out;
};
