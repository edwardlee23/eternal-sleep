// The shadow of a figure has its shape, not that of the card it is drawn on.

import bevy_pbr::prepass::io::{FragmentOutput, VertexOutput};

@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var picture_sampler: sampler;

@if(PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    if textureSample(picture, picture_sampler, in.uv).a < 0.5 {
        discard;
    }
    var out: FragmentOutput;
    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
    return out;
}

@if(!PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput) {
    if textureSample(picture, picture_sampler, in.uv).a < 0.5 {
        discard;
    }
}
