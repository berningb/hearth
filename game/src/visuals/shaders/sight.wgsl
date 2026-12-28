#import bevy_pbr::{forward_io::VertexOutput,mesh_view_bindings::view,prepass_utils::prepass_depth}
struct Sight {
    pose: vec4<f32>,
    rays: array<vec4<f32>,128>,
    arena: u32,
    start: vec2<i32>,
    explored: array<vec4<u32>,96>,
}
@group(2) @binding(0) var<uniform> sight: Sight;
@group(2) @binding(1) var settlement: texture_2d<f32>;
fn reach(i: i32) -> f32 {
    let k = u32(i & 511);
    return sight.rays[k / 4u][k % 4u];
}
fn known(p: vec2<i32>) -> f32 {
    if any(p < vec2(0i)) || any(p >= vec2(96i)) { return 0.; }
    let x = u32(p.x);
    let word = sight.explored[u32(p.y)][x >> 5u];
    return f32((word >> (x & 31u)) & 1u);
}
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
#ifdef DEPTH_PREPASS
    let depth = prepass_depth(in.position,0u);
    let uv = (in.position.xy-view.viewport.xy)/view.viewport.zw;
    let clip = vec4(uv*vec2(2.,-2.)+vec2(-1.,1.),depth,1.);
    let world = view.world_from_clip*clip;
    let ground = world.xz/world.w;
    if sight.arena >= 3u {
        let tile = vec2<i32>(floor(ground)) - sight.start;
        let size = vec2<i32>(textureDimensions(settlement, 0));
        if depth <= 0. || any(tile < vec2(0i)) || any(tile >= size) {
            return vec4(0.,0.,0.,1.);
        }
        let state = textureLoad(settlement, tile, 0).r;
        if state < 0.1 { return vec4(0.,0.,0.,1.); }
        if state < 0.8 { return vec4(0.012,0.022,0.042,0.66); }
        if sight.arena == 3u { return vec4(0.); }
    }
    if sight.arena == 1u || sight.arena == 2u {
        let cell = ground - vec2<f32>(sight.start) - 0.5;
        let q = vec2<i32>(floor(cell));
        let f = fract(cell);
        let seen = mix(mix(known(q),known(q+vec2(1i,0i)),f.x),
                       mix(known(q+vec2(0i,1i)),known(q+vec2(1i,1i)),f.x),f.y);
        let mist = vec3(0.009,0.016,0.032);
        if seen < 0.5 || depth <= 0. { return vec4(mist,1.); }
        if sight.arena == 2u { return vec4(mist,1.-smoothstep(0.5,1.,seen)); }
    }
    let offset = ground - sight.pose.xy;
    let r = length(offset);
    let a = atan2(offset.x,offset.y);
    let k = a*81.48733086;
    let i = i32(floor(k));
    // Filter angular edges over a small penumbra, keeping the wall boundary sharp.
    var shadow = 0.;
    for (var j = -4; j <= 4; j++) {
        let dist = mix(reach(i+j),reach(i+j+1),fract(k));
        shadow += (5.-abs(f32(j)))*smoothstep(dist+0.04,dist+0.46,r)/25.;
    }
    let facing = smoothstep(0.26,0.56,cos(a-sight.pose.z));
    let cone = mix(1.,facing,smoothstep(0.9,1.65,r));

    let shade = mix(0.65+0.16*shadow,0.81*shadow,cone);
    return vec4(vec3(0.009,0.016,0.032)*sight.pose.w,shade);
#else
    return vec4(0.);
#endif
}
