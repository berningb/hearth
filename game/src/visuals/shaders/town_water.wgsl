#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::{view, globals, view_transmission_texture, view_transmission_sampler},
}
#ifdef DEPTH_PREPASS
#import bevy_pbr::prepass_utils::prepass_depth
#endif
@group(2) @binding(100) var<uniform> depth: f32;
@group(2) @binding(101) var<uniform> wakes: array<vec4<f32>, 4>;

@group(2) @binding(103) var<uniform> travel: vec2<f32>;
@group(2) @binding(102) var<uniform> bobber: vec4<f32>;

// A running fish leaves two narrow crests behind it and overlapping ripples
// where it breaks the surface. All distances are in world units.
fn fish_wake(delta: vec2<f32>, heading: f32, time: f32) -> vec3<f32> {
    let axis = vec2(sin(heading), cos(heading));
    let normal = vec2(axis.y, -axis.x);
    let across = dot(delta, normal);
    let aft = -dot(delta, axis);
    let crest = abs(across) - (0.09 + 0.42 * max(aft, 0.));
    let trail = smoothstep(-0.12, 0.12, aft) * (1. - smoothstep(0.36, 1.65, aft));
    let crest_phase = sin(11. * aft + time * 11.);
    let breakup = 0.74 + 0.26 * crest_phase;
    let foam = trail * breakup * (1. - smoothstep(0.022, 0.082, abs(crest)));
    var slope = normal * sign(across) * trail * sin(35. * crest)
        * (1. - smoothstep(0., 0.16, abs(crest)));
    var rings = 0.;
    for (var i = 0u; i < 3u; i++) {
        let age = fract(time * 1.75 + f32(i) / 3.);
        let center = delta + axis * (0.54 * age);
        let radius = length(center);
        let band = radius - (0.10 + 0.76 * age);
        let fade = smoothstep(0., 0.12, age) * (1. - smoothstep(0.28, 1., age));
        rings += fade * (1. - smoothstep(0.019, 0.075, abs(band)));
        slope += center / max(radius, 0.01) * fade * sin(38. * band)
            * (1. - smoothstep(0., 0.17, abs(band)));
    }
    return vec3(slope * 0.20, foam * 1.06 + rings * 0.63);
}

// March from the surface toward the mirrored view direction. The first depth
// crossing samples the opaque scene, never the water itself.
fn reflected(p: vec3<f32>, dir: vec3<f32>) -> vec4<f32> {
#ifdef DEPTH_PREPASS
    let dims = vec2<f32>(textureDimensions(view_transmission_texture));
    let start = view.clip_from_world * vec4(p,1.);
    let step_clip = view.clip_from_world * vec4(dir,0.);
    for (var i=1; i<=24; i=i+1) {
        let t = f32(i)*(0.049+0.009*f32(i));
        let clip = start + step_clip*t;
        let uv = clip.xy*vec2(0.5,-0.5)+0.5;
        let edge = min(uv,1.-uv);
        if min(edge.x,edge.y)<0.002 { break; }
        let z = prepass_depth(vec4(uv*dims,0.,1.),0u);
        // Orthographic reverse Z. Reject foreground occluders and terrain below the surface.
        if z>=clip.z {
            let scene = view.world_from_clip * vec4(clip.xy,z,1.);
            let gap = distance(scene.xyz,p+dir*t);
            if scene.y>p.y+0.045 && gap<0.42+0.13*t {
                let col=textureSampleLevel(view_transmission_texture,view_transmission_sampler,uv,0.).rgb;
                let fade = smoothstep(0.,0.045,min(edge.x,edge.y))*(1.-smoothstep(3.3,6.3,t));
                return vec4(col,fade);
            }
        }
    }
#endif
    return vec4(0.);
}
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    var pbr=pbr_input_from_standard_material(in,front);
    let p=in.world_position.xyz;
    let t=globals.time;
    let q=p.xz;
    let uv=q-travel;
    let swell=sin(dot(uv,vec2(1.8,2.9))+0.25*sin(t*1.1));
    let crosswave=sin(dot(uv,vec2(-3.5,1.6))+0.21*cos(t*0.83)+0.52*swell);
    let ripple=sin(uv.y*13.+uv.x*4.+crosswave*2.2+0.35*sin(t*2.));
    var slope=vec2(0.);
    var foam=0.;
    for (var i=0u; i<4u; i++) {
        let w=wakes[i];
        let offset=q-w.xy;
        if dot(w.zw,w.zw)<0.0001 || dot(offset,offset)>12. { continue; }
        let speed=length(w.zw);
        let axis=w.zw/speed;
        let side=vec2(axis.y,-axis.x);
        let aft=-dot(offset,axis);
        let x=dot(offset,side);
        let crest=abs(x)-0.64-0.38*aft;
        let envelope=speed*smoothstep(-0.65,0.15,aft)*(1.-smoothstep(0.25,3.,aft))
            *(1.-smoothstep(0.,0.42,abs(crest)));
        let wave=sin(crest*19.-t*5.+ripple*0.55);
        slope+=envelope*wave*0.14*(sign(x)*side+axis*0.38);
        foam+=envelope*smoothstep(-0.15,0.95,wave);
    }
    if bobber.w < 0. && distance(q,bobber.xy) < 1.85 {
        let wake = fish_wake(q-bobber.xy,bobber.z,t);
        slope += wake.xy;
        foam += wake.z;
    } else if bobber.w > 0. {
        let delta=q-bobber.xy;
        let radius=length(delta);
        let pulse=radius-(0.08+0.63*bobber.z)*bobber.w;
        let fade=(1.-bobber.z)*bobber.w;
        foam+=fade*(1.-smoothstep(0.008,0.041,abs(pulse)));
        slope+=delta/max(0.01,radius)*fade*sin(36.*pulse)*(1.-smoothstep(0.,0.16,abs(pulse)))*0.34;
    }
    let n=normalize(vec3(0.027*swell+0.013*ripple+slope.x,1.,0.034*crosswave+0.024*ripple+slope.y));
    let up=in.world_normal.y>0.92;
    let tint=mix(vec3(0.044,0.273,0.302),vec3(0.016,0.156,0.209),clamp(depth+0.12*swell+0.09*crosswave,0.,1.));
    pbr.material.base_color=vec4(tint*(0.93+0.10*swell*crosswave+0.055*ripple),1.);
    pbr.material.specular_transmission=0.;
    pbr.N=select(pbr.N,n,up);
    var lit=apply_pbr_lighting(pbr);
    if up {
        let eye=normalize(view.world_from_view[2].xyz);
        let hit=reflected(p,reflect(-eye,n));
        let fresnel=pow(1.-clamp(dot(n,eye),0.,1.),3.);
        let dims=vec2<f32>(textureDimensions(view_transmission_texture));
        let uv=clamp(in.position.xy/dims+n.xz*0.043,vec2(0.001),vec2(0.999));
        let bed=textureSampleLevel(view_transmission_texture,view_transmission_sampler,uv,0.).rgb;
        let caustic=pow(1.-abs(sin(swell*2.6+crosswave*2.3+0.34*ripple+t*0.57)),8.);
        var surface_detail=0.;
#ifdef DEPTH_PREPASS
        let z=prepass_depth(vec4(uv*dims,0.,1.),0u);
        let object=view.world_from_clip*vec4((uv-0.5)*vec2(2.,-2.),z,1.);
        surface_detail=1.-smoothstep(0.19,0.40,abs(p.y-object.y));
#endif
        let bottom=bed*mix(vec3(0.56,0.91,0.93),vec3(0.97,0.98,0.97),surface_detail)*(1.+0.5*caustic);
        let clarity=mix(mix(0.79,0.54,depth),0.88,surface_detail)*(1.-fresnel);
        let sky=lit.rgb*vec3(1.4,1.32,1.39);
        lit=vec4(mix(lit.rgb,bottom,clarity),lit.a);
        lit=vec4(mix(lit.rgb,mix(sky,hit.rgb,hit.a),0.17+0.32*hit.a+0.37*fresnel),lit.a);
    }
    if up { lit=vec4(mix(lit.rgb,vec3(0.68,0.89,0.87),min(0.68,foam)),lit.a); }
    var out: FragmentOutput;
    out.color=main_pass_post_lighting_processing(pbr,lit);
    return out;
}
