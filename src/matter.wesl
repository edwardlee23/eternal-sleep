// What the stage is made of: rough and matt, under one sun and one lamp, in the mist.
//
// The material that comes with Bevy can do far more, and a browser on Windows works on its
// shader for six seconds before the first picture. The sums are those of Bevy, without
// the reflections, which a surface this rough hardly has.

import bevy_pbr::render::{
    fog::linear_fog,
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::{clustered_lights, fog, lights, view},
    pbr_lighting::{EnvBRDFApprox, F_AB, getDistanceAttenuation},
    shadows::fetch_directional_shadow,
};

struct Matter {
    colour: vec4<f32>,
    emissive: vec4<f32>,
    /// 0 for what shows its colour as it is, also in the mist.
    lit: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> matter: Matter;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var picture_sampler: sampler;

/// Light scattered by a rough surface (Burley), for light from l.
fn scattered(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>) -> f32 {
    let towards_light = saturate(dot(n, l));
    let towards_eye = max(dot(n, v), 0.0001);
    let half_way = saturate(dot(l, normalize(l + v)));
    let edge = 2.0 * half_way * half_way - 0.5;
    let enters = 1.0 + edge * pow(1.0 - towards_light, 5.0);
    let leaves = 1.0 + edge * pow(1.0 - towards_eye, 5.0);
    return towards_light * enters * leaves / 3.14159265;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let texel = textureSample(picture, picture_sampler, in.uv);
    if texel.a < 0.5 {
        discard;
    }
    let colour = matter.colour.rgb * texel.rgb;
    var out: FragmentOutput;
    if matter.lit == 0.0 {
        out.color = vec4(colour, 1.0);
        return out;
    }

    let at = in.world_position.xyz;
    let to_eye = view.world_position.xyz - at;
    let v = normalize(to_eye);
    var n = normalize(in.world_normal);
    if !is_front {
        n = -n;
    }

    let depth = dot(vec4(
        view.view_from_world[0].z,
        view.view_from_world[1].z,
        view.view_from_world[2].z,
        view.view_from_world[3].z,
    ), in.world_position);
    let shadow = fetch_directional_shadow(0u, in.world_position, n, depth, in.position.xy);
    let sun = lights.directional_lights[0].color.rgb
        * scattered(n, v, lights.directional_lights[0].direction_to_light)
        * shadow;

    let to_lamp = clustered_lights.data[0].position_radius.xyz - at;
    let reach = clustered_lights.data[0].color_inverse_square_range;
    let lamp = reach.rgb
        * scattered(n, v, normalize(to_lamp))
        * getDistanceAttenuation(dot(to_lamp, to_lamp), reach.w);

    let around = EnvBRDFApprox(colour, F_AB(1.0, max(dot(n, v), 0.0001))) * lights.ambient_color.rgb;
    let seen = view.exposure * (colour * (sun + lamp) + around) + matter.emissive.rgb * texel.rgb;
    out.color = linear_fog(fog, vec4(seen, 1.0), length(to_eye), vec3(0.0));
    return out;
}