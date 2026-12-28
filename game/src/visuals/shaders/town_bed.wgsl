#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}
@group(2) @binding(100) var gravel: texture_2d<f32>;
@group(2) @binding(101) var gravel_sampler: sampler;
@group(2) @binding(102) var<uniform> depth: f32;

fn grain(p: vec2<f32>) -> f32 {
    let a = fract(vec3(p.xyx) * vec3(0.1031,0.1030,0.0973));
    let b = a + dot(a,a.yzx+33.33);
    return fract((b.x+b.y)*b.z);
}

fn drift(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = smoothstep(vec2(0.),vec2(1.),fract(p));
    return mix(mix(grain(i),grain(i+vec2(1.,0.)),f.x),
               mix(grain(i+vec2(0.,1.)),grain(i+vec2(1.)),f.x),f.y);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    // Continuous even where the renderer splits a patch after digging.
    let p = in.world_position.xz;
    let shoal = drift(p*0.39);
    let eddy = drift(p*1.23+shoal);
    let flecks = drift(p*4.7);
    let flow = vec2(shoal,eddy)*vec2(0.61,0.26);
    var v = in;
    v.uv = fract((p+flow)*0.21);
    var pbr = pbr_input_from_standard_material(v,front);
    // Treat short vertical depth transitions as sediment continuations.
    pbr.N = vec3(0.,1.,0.);
    let sand = pbr.material.base_color.rgb;
    let uv = vec2(0.8*p.x-0.6*p.y,0.6*p.x+0.8*p.y)+flow;
    let stones = textureSample(gravel,gravel_sampler,fract(uv*0.145)).rgb;
    let deposits = 0.51*shoal+0.32*eddy+0.17*flecks;
    let gravel_cover = smoothstep(0.31,0.61,deposits+0.08*depth);
    let pigment = mix(vec3(1.38,1.22,0.92),vec3(0.54,0.84,0.81),
                      smoothstep(0.22,0.94,0.54*depth+0.69*deposits));
    let relief = 0.86+0.28*flecks;
    pbr.material.base_color = vec4(mix(sand,stones,gravel_cover)*pigment*relief,1.);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr,apply_pbr_lighting(pbr));
    return out;
}
