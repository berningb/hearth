#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_functions::get_local_from_world,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}

// Joint-local offset and total width in metres, zero width when untreated.
@group(2) @binding(100) var<uniform> band: vec4<f32>;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, front);
    if band.w > 0.0 {
        let local = get_local_from_world(in.instance_index) * in.world_position;
        let p = (local.xyz + band.xyz) / band.w;
        // Three overlapping strips, with stepped hems and a tucked diagonal fold.
        let slant = clamp(floor(p.x * 5.0) * 0.023, -0.115, 0.115);
        let v = p.y + 0.5 + slant;
        if v >= 0.0 && v < 1.0 {
            let seam = min(abs(v - 0.31 - slant * 1.6), abs(v - 0.66));
            var cloth = select(vec3(0.94, 0.79, 0.52), vec3(1.0, 0.91, 0.72), v > 0.66);
            if seam < 0.045 || v < 0.065 || v > 0.935 {
                cloth = vec3(0.51, 0.31, 0.16);
            }
            pbr.material.base_color = vec4(cloth, 1.0);
        }
    }
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
