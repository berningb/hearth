#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput
@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(1) var linear: sampler;
@group(1) @binding(0) var mask: texture_2d<f32>;
@group(1) @binding(1) var<uniform> radius: vec4<f32>;

// The web renderer stores inverse emission in scene alpha. The depth buffer
// has already rejected lamps behind opaque surfaces before this pass runs.
fn core(p: vec2<i32>) -> vec3<f32> {
    let last=vec2<i32>(textureDimensions(frame))-1;
    let c=textureLoad(frame,min(p,last),0);
    let hue=vec3(1.,.39,.075);
    return hue*(1.-c.a);
}
@fragment fn extract(v:FullscreenVertexOutput)->@location(0) vec4<f32>{
    let p=vec2<i32>(v.position.xy)*2;
    return vec4(.25*(core(p)+core(p+vec2(1,0))+core(p+vec2(0,1))+core(p+vec2(1,1))),1.);
}
@fragment fn reduce(v:FullscreenVertexOutput)->@location(0) vec4<f32>{
    return textureSampleLevel(frame,linear,v.uv,0.);
}
fn veil(uv:vec2<f32>, size:f32)->vec3<f32>{
    let lod=max(0.,log2(.5*size));
    let d=size*.46/vec2<f32>(textureDimensions(frame));
    let e=vec2(d.x,-d.y);
    return .25*(textureSampleLevel(mask,linear,uv+d,lod).rgb+textureSampleLevel(mask,linear,uv-d,lod).rgb+
                textureSampleLevel(mask,linear,uv+e,lod).rgb+textureSampleLevel(mask,linear,uv-e,lod).rgb);
}
@fragment fn combine(v:FullscreenVertexOutput)->@location(0) vec4<f32>{
    let rgb=textureSampleLevel(frame,linear,v.uv,0.).rgb;
    let halo=.4*veil(v.uv,radius.x*.34)+.65*veil(v.uv,radius.x)+.72*veil(v.uv,radius.x*2.1);
    return vec4(rgb+(1.-rgb)*min(halo,vec3(1.)),1.);
}
