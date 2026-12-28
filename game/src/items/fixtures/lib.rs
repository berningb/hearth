use hearth_rendering::Piece;
use bevy::prelude::*;
use std::collections::HashMap;

#[path = "../../world/room_furniture.rs"]
mod room_furniture;

pub fn collider(kind: &str) -> Option<(f32, Vec2)> {
    match kind {
        "Crafting Bench" => Some((0.94, vec2(0.45, 0.34))),
        "Stool" => Some((0.60, vec2(0.31, 0.31))),
        "Crib" => Some((0.87, vec2(0.45, 0.73))),
        "Bathtub" => Some((0.54, vec2(0.82, 0.40))),
        "Feeding trough" | "Water trough" => Some((0.66, vec2(0.75, 0.32))),
        "Weapon rack" => Some((1.40, vec2(0.75, 0.23))),
        "Armor stand" => Some((1.72, vec2(0.39, 0.28))),
        "Forge" => Some((1.58, vec2(0.75, 0.66))),
        "Anvil" => Some((0.78, vec2(0.36, 0.24))),
        "Water Bucket" => Some((0.68, vec2(0.27, 0.25))),
        "Fermentation barrel" | "Water barrel" => Some((1.03, vec2(0.34, 0.34))),
        "Medicine cabinet" => Some((1.45, vec2(0.35, 0.20))),
        "Herbalist table" | "Fine workbench" | "Stonecutting bench" => Some((0.90, vec2(0.78, 0.34))),
        "Training dummy" => Some((1.65, vec2(0.41, 0.24))),
        "Altar" => Some((0.92, vec2(0.72, 0.35))),
        "Instrument" => Some((1.52, vec2(0.30, 0.23))),
        "Throne" => Some((1.65, vec2(0.45, 0.38))),
        "Banner" => Some((1.86, vec2(0.24, 0.24))),
        "Artwork" => Some((1.46, vec2(0.44, 0.12))),
        "Games table" => Some((0.90, vec2(0.48, 0.45))),
        "Bar counter" => Some((1.10, vec2(1.32, 0.38))),
        "Large table" => Some((0.90, vec2(1.32, 0.73))),
        "Locked chest" => Some((0.82, vec2(0.41, 0.29))),
        "Animal bed" => Some((0.37, vec2(0.68, 0.38))),
        "Nesting box" => Some((0.91, vec2(0.33, 0.28))),
        "Door bar" => Some((1.03, vec2(0.48, 0.16))),
        "Tanning Rack" => Some((1.52, vec2(0.48, 0.32))),
        "Spinner" => Some((1.22, vec2(0.45, 0.30))),
        "Sawbench" => Some((0.91, vec2(0.44, 0.31))),
        "Butcher Table" => Some((1.40, vec2(0.43, 0.34))),
        "Bird feeder" => Some((0.96, vec2(0.30, 0.24))),
        "Scarecrow" => Some((1.65, vec2(0.17, 0.13))),
        "Seed basket" => Some((0.32, vec2(0.29, 0.23))),
        _ => None,
    }
}

pub fn load(
    models: &mut HashMap<String, Vec<Piece>>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tanning_rack: fn(&mut Assets<Mesh>, &mut Assets<StandardMaterial>) -> Vec<Piece>,
) {
    room_furniture::load(models, meshes, materials);
    models.insert("tanning rack".into(), tanning_rack(meshes, materials));
    let cube = meshes.add(Cuboid::new(1., 1., 1.));
    let mut material = |r, g, b| {
        materials.add(StandardMaterial {
            base_color: Color::srgb_u8(r, g, b),
            perceptual_roughness: 0.93,
            ..default()
        })
    };
    let oak = material(164, 110, 68);
    let walnut = material(106, 65, 42);
    let steel = material(87, 111, 118);
    let cotton = material(233, 210, 167);
    let part = |name: &str, at: Vec3, size: Vec3, mat: &Handle<StandardMaterial>| Piece {
        name: name.into(),
        m: cube.clone(),
        mat: mat.clone(),
        t: Transform::from_translation(at).with_scale(size),
    };

    let straw = material(218, 174, 83);
    let straw_dark = material(171, 112, 54);
    let coat = material(92, 127, 112);

    let tilted = |name, at, size, mat, angle| {
        let mut p = part(name, at, size, mat);
        p.t.rotation = Quat::from_rotation_z(angle);
        p
    };
    models.insert(
        "scarecrow".into(),
        vec![
            part(
                "stake",
                vec3(0., 0.69, 0.),
                vec3(0.095, 1.38, 0.10),
                &walnut,
            ),
            part("crossbar", vec3(0., 1.09, 0.), vec3(0.86, 0.08, 0.08), &oak),
            tilted(
                "left_sleeve",
                vec3(-0.26, 1.08, 0.01),
                vec3(0.30, 0.16, 0.15),
                &coat,
                0.16,
            ),
            tilted(
                "right_sleeve",
                vec3(0.26, 1.08, 0.01),
                vec3(0.30, 0.16, 0.15),
                &coat,
                -0.16,
            ),
            part("coat", vec3(0., 0.95, 0.01), vec3(0.32, 0.37, 0.18), &coat),
            part(
                "rope_belt",
                vec3(0., 0.90, 0.01),
                vec3(0.33, 0.042, 0.19),
                &straw_dark,
            ),
            part(
                "sack",
                vec3(0., 1.35, 0.015),
                vec3(0.22, 0.26, 0.19),
                &cotton,
            ),
            tilted(
                "hat_brim",
                vec3(0., 1.48, 0.01),
                vec3(0.39, 0.055, 0.29),
                &straw,
                0.09,
            ),
            tilted(
                "hat_crown",
                vec3(-0.02, 1.55, 0.01),
                vec3(0.22, 0.12, 0.18),
                &straw_dark,
                0.09,
            ),
            part(
                "left_straw",
                vec3(-0.43, 1.06, 0.01),
                vec3(0.12, 0.064, 0.09),
                &straw,
            ),
            part(
                "right_straw",
                vec3(0.43, 1.06, 0.01),
                vec3(0.12, 0.064, 0.09),
                &straw,
            ),
        ],
    );
    let mut feeder = vec![
        part("post", vec3(0., 0.39, 0.), vec3(0.11, 0.78, 0.11), &walnut),
        part("tray", vec3(0., 0.77, 0.), vec3(0.62, 0.07, 0.48), &oak),
        part(
            "front_rim",
            vec3(0., 0.84, 0.217),
            vec3(0.62, 0.09, 0.045),
            &walnut,
        ),
        part(
            "back_rim",
            vec3(0., 0.84, -0.217),
            vec3(0.62, 0.09, 0.045),
            &walnut,
        ),
    ];
    for x in [-0.285, 0.285] {
        feeder.push(part(
            "side_rim",
            vec3(x, 0.84, 0.),
            vec3(0.045, 0.09, 0.43),
            &walnut,
        ));
        feeder.push(tilted(
            "brace",
            vec3(x * 0.48, 0.65, 0.),
            vec3(0.047, 0.27, 0.05),
            &oak,
            -3. * x,
        ));
    }
    models.insert("bird feeder".into(), feeder);
    let mut basket = vec![part(
        "woven_base",
        vec3(0., 0.044, 0.),
        vec3(0.48, 0.08, 0.36),
        &straw_dark,
    )];
    for row in 0..4 {
        let y = 0.09 + row as f32 * 0.052;
        let width = 0.48 + row as f32 * 0.029;
        let depth = 0.36 + row as f32 * 0.029;
        let mat = if row % 2 == 0 { &straw } else { &straw_dark };
        for sign in [-1., 1.] {
            basket.push(part(
                "weave_long",
                vec3(0., y, sign * depth * 0.5),
                vec3(width + 0.05, 0.056, 0.048),
                mat,
            ));
            basket.push(part(
                "weave_short",
                vec3(sign * width * 0.5, y, 0.),
                vec3(0.05, 0.056, depth),
                mat,
            ));
        }
    }
    models.insert("seed basket".into(), basket);

    // Reuse the table's legs and top, with its book and cup removed.
    let mut bench: Vec<_> = models["table"]
        .iter()
        .filter(|p| p.name.starts_with("table_8b5437") || p.name.starts_with("table_dba56f"))
        .cloned()
        .map(|mut p| {
            let scale = vec3(0.68, 1., 0.68);
            p.t.translation *= scale;
            p.t.scale *= scale;
            p
        })
        .collect();
    bench.extend([
        part(
            "bench_brace",
            vec3(0., 0.29, 0.23),
            vec3(0.81, 0.09, 0.08),
            &walnut,
        ),
        part(
            "bench_vise_face",
            vec3(-0.30, 0.76, -0.30),
            vec3(0.22, 0.22, 0.08),
            &walnut,
        ),
        part(
            "bench_vise_jaw",
            vec3(-0.30, 0.87, -0.27),
            vec3(0.24, 0.09, 0.10),
            &steel,
        ),
        part(
            "bench_rule",
            vec3(0.03, 0.82, 0.12),
            vec3(0.55, 0.04, 0.06),
            &oak,
        ),
    ]);
    models.insert("crafting bench".into(), bench);

    // Shared with the Library model. Dimensions in metres, angles in radians.
    #[derive(serde::Deserialize)]
    struct Trestle {
        colors: Vec<[u8; 3]>,
        parts: Vec<(String, usize, [f32; 3], [f32; 3], f32)>,
    }
    for (model, prefix, data) in [
        ("sawbench", "sawbench", include_str!("../../content/workshop/sawbench.json")),
        (
            "butcher table",
            "butcher",
            include_str!("../../content/workshop/butcher_table.json"),
        ),
    ] {
        let spec: Trestle = serde_json::from_str(data).expect(model);
        let palette: Vec<_> = spec
            .colors
            .into_iter()
            .enumerate()
            .map(|(i, [r, g, b])| {
                let metal = matches!(i, 4 | 5);
                materials.add(StandardMaterial {
                    base_color: Color::srgb_u8(r, g, b),
                    metallic: if metal { 0.58 } else { 0. },
                    perceptual_roughness: if metal { 0.35 } else { 0.9 },
                    ..default()
                })
            })
            .collect();
        let pieces = spec
            .parts
            .into_iter()
            .map(|(name, color, pos, size, angle)| {
                let mut piece = part(
                    &format!("{prefix}_{name}"),
                    pos.into(),
                    size.into(),
                    &palette[color],
                );
                piece.t.rotation = Quat::from_rotation_z(angle);
                piece
            })
            .collect();
        models.insert(model.into(), pieces);
    }

    let mut spinner = vec![
        part(
            "spinner_treadle",
            vec3(0., 0.06, 0.14),
            vec3(0.39, 0.12, 0.30),
            &walnut,
        ),
        part(
            "spinner_table",
            vec3(0., 0.49, 0.),
            vec3(0.90, 0.11, 0.43),
            &oak,
        ),
        part(
            "spinner_tower",
            vec3(0.10, 0.71, 0.06),
            vec3(0.10, 0.48, 0.12),
            &walnut,
        ),
        part(
            "spinner_axle",
            vec3(0.10, 0.93, 0.01),
            vec3(0.09, 0.09, 0.21),
            &steel,
        ),
        part(
            "spinner_spindle",
            vec3(-0.31, 0.65, -0.04),
            vec3(0.20, 0.035, 0.04),
            &steel,
        ),
        part(
            "spinner_spool",
            vec3(-0.31, 0.65, -0.04),
            vec3(0.10, 0.09, 0.09),
            &cotton,
        ),
        part(
            "spinner_spool_stand",
            vec3(-0.37, 0.59, -0.04),
            vec3(0.08, 0.10, 0.08),
            &walnut,
        ),
    ];
    for x in [-0.34, 0.34] {
        for z in [-0.16, 0.16] {
            spinner.push(part(
                "spinner_leg",
                vec3(x, 0.24, z),
                vec3(0.09, 0.48, 0.09),
                &walnut,
            ));
        }
    }
    let hub = vec3(0.10, 0.93, -0.10);
    for i in 0..12 {
        let angle = i as f32 * std::f32::consts::TAU / 12.;
        let outward = vec3(angle.cos(), angle.sin(), 0.);
        let rotation = Quat::from_rotation_z(angle);
        let mut rim = part(
            "spinner_rim",
            hub + outward * 0.253,
            vec3(0.060, 0.145, 0.063),
            &oak,
        );
        rim.t.rotation = rotation;
        spinner.push(rim);
        if i % 2 == 0 {
            let mut spoke = part(
                "spinner_spoke",
                hub + outward * 0.119,
                vec3(0.242, 0.031, 0.041),
                &walnut,
            );
            spoke.t.rotation = rotation;
            spinner.push(spoke);
        }
    }
    models.insert("spinner".into(), spinner);
}

#[path = "../../visuals/art/medical.rs"]
pub mod medical;
#[path = "../../visuals/art/hand_tools.rs"]
pub mod hand_tools;
