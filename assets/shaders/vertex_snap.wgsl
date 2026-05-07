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

    // TODO: I'm not sure what the implications are of the fourth vector component
    // It may have issues when the multiplier is < 1.
    var world_pos = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(in.position, 1.0));

    // Snap vertex position to a grid of 1/multiplier units.
    world_pos *= settings.multiplier;
    world_pos = floor(world_pos);
    world_pos /= settings.multiplier;

    out.world_position = world_pos;

    // Fulfill other attributes
    out.position = position_world_to_clip(out.world_position.xyz);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(in.normal, in.instance_index);
    out.uv = in.uv;
    // There's some other fields but idk what they do so I'm gonna keep being
    // blissfully unaware until its a problem.

    return out;
};
