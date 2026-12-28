#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}

// Project in metres, so adjoining panels share a continuous surface even when resized.
@group(2) @binding(100) var pattern: texture_2d<f32>;
@group(2) @binding(101) var surface_sampler: sampler;
@group(2) @binding(102) var<uniform> scale: vec4<f32>;

@group(2) @binding(103) var roof_colors: texture_2d<f32>;
@group(2) @binding(104) var<uniform> roof_frame: vec4<f32>;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    // Match luminousGlass in work/glow.js. Alpha is inverse emission.
    if scale.w < 0.0 {
        var core: FragmentOutput;
        core.color=vec4(scale.xyz,-scale.w-1.0);
        return core;
    }
    var pbr = pbr_input_from_standard_material(in, front);
    let n = abs(in.world_normal);
    let p = in.world_position.xyz;
    let horizontal = select(p.z, p.x, n.z >= n.x);
    var uv = select(vec2(horizontal, -p.y), p.xz, n.y > 0.7);
    if scale.z > 0.0 && n.y < 0.995 {
        uv = vec2(horizontal, -p.y);
    }
    let texel = textureSample(pattern, surface_sampler, fract(uv * scale.xy)).rgb;
    let detail = clamp(vec3(0.4) + texel * 2.3, vec3(0.4), vec3(1.8));
    var color = pbr.material.base_color.rgb;
    if scale.w > 0.0 {
        let offset = p.xz - roof_frame.xy;
        let cell = vec2<i32>(floor(vec2(dot(offset, roof_frame.zw), dot(offset, vec2(-roof_frame.w, roof_frame.z)))));
        let last = vec2<i32>(textureDimensions(roof_colors)) - vec2<i32>(1);
        color = textureLoad(roof_colors, clamp(cell, vec2<i32>(0), last), 0).rgb;
    }
    pbr.material.base_color = vec4(color * detail, 1.0);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
