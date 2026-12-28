//! Native, low profile furniture models used by room bonuses.
//!
//! These small props are built from shared timber, turned and rounded meshes. Their silhouettes and
//! warm/cool material accents keep each function recognizable at the town camera.
use hearth_rendering::Piece;
use bevy::prelude::*;
use std::collections::HashMap;

pub(super) fn load(
    models: &mut HashMap<String, Vec<Piece>>,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) {
    let cube = meshes.add(Cuboid::new(1., 1., 1.));
    let wood = mats.add(StandardMaterial {
        base_color: Color::srgb_u8(132, 83, 50),
        perceptual_roughness: 0.91,
        ..default()
    });
    let oak = mats.add(StandardMaterial {
        base_color: Color::srgb_u8(180, 126, 76),
        perceptual_roughness: 0.89,
        ..default()
    });
    let dark = mats.add(StandardMaterial {
        base_color: Color::srgb_u8(69, 47, 37),
        perceptual_roughness: 0.93,
        ..default()
    });
    let iron = mats.add(StandardMaterial {
        base_color: Color::srgb_u8(81, 97, 101),
        metallic: 0.58,
        perceptual_roughness: 0.62,
        ..default()
    });
    let cloth = mats.add(StandardMaterial {
        base_color: Color::srgb_u8(164, 112, 98),
        perceptual_roughness: 0.98,
        ..default()
    });
    let linen = mats.add(StandardMaterial {
        base_color: Color::srgb_u8(220, 204, 166),
        perceptual_roughness: 0.97,
        ..default()
    });
    let brass = mats.add(StandardMaterial {
        base_color: Color::srgb_u8(183, 145, 77),
        metallic: 0.52,
        perceptual_roughness: 0.57,
        ..default()
    });
    let stone = mats.add(StandardMaterial {
        base_color: Color::srgb_u8(122, 119, 109),
        perceptual_roughness: 0.94,
        ..default()
    });
    let green = mats.add(StandardMaterial {
        base_color: Color::srgb_u8(67, 105, 75),
        perceptual_roughness: 0.97,
        ..default()
    });
    let red = mats.add(StandardMaterial {
        base_color: Color::srgb_u8(143, 57, 48),
        perceptual_roughness: 0.94,
        ..default()
    });
    let round = meshes.add(Cylinder::new(0.5, 1.).mesh().resolution(12));
    let orb = meshes.add(Sphere::new(0.5).mesh().uv(12, 8));
    let water = mats.add(StandardMaterial {
        base_color: Color::srgb_u8(69, 141, 154),
        perceptual_roughness: 0.23,
        ..default()
    });
    let piece = |name: &str, at: Vec3, size: Vec3, mat: &Handle<StandardMaterial>| Piece {
        name: name.into(),
        m: match name {
            "barrel body" | "barrel head" | "water line" | "iron hoop" | "hoop" | "bung" | "lid"
            | "stool seat" | "game piece" | "candle" | "helmet" | "lamp shade" => round.clone(),
            "sound table" | "lute body" | "helm" | "dummy head" | "stuffed body" | "target"
            | "sound hole" | "padded bed" | "entrance" | "sun" | "flame" => orb.clone(),
            _ => cube.clone(),
        },
        mat: if matches!(name, "water" | "water surface" | "water mark") {
            water.clone()
        } else {
            mat.clone()
        },
        t: Transform::from_translation(at).with_scale(size),
    };
    // Match the centered footprint used for placement and player collision.
    let mut add = |name: &str, mut parts: Vec<Piece>| {
        let (height, half) = super::collider(name).expect("room prop needs blocking bounds");
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for part in &parts {
            lo = lo.min(part.t.translation - part.t.scale * 0.5);
            hi = hi.max(part.t.translation + part.t.scale * 0.5);
        }
        let top = if matches!(name, "Fine workbench" | "Herbalist table" | "Games table") {
            hi.y - lo.y
        } else {
            height
        };
        let scale = vec3(half.x * 2., top, half.y * 2.) / (hi - lo);
        let origin = ((lo + hi) * 0.5).with_y(lo.y);
        for part in &mut parts {
            part.t.translation = (part.t.translation - origin) * scale;
            part.t.scale *= scale;
        }
        models.insert(name.to_ascii_lowercase(), parts);
    };
    let four_legs =
        |p: &mut Vec<Piece>, height: f32, spread: f32, material: &Handle<StandardMaterial>| {
            for x in [-spread, spread] {
                for z in [-spread, spread] {
                    p.push(piece(
                        "leg",
                        vec3(x, height * 0.5, z),
                        vec3(0.075, height, 0.075),
                        material,
                    ));
                }
            }
        };

    // Stool: round-looking thick seat on four splayed, dark legs.
    let mut p = Vec::new();
    four_legs(&mut p, 0.52, 0.25, &dark);
    p.push(piece(
        "stool seat",
        vec3(0., 0.56, 0.),
        vec3(0.62, 0.13, 0.62),
        &oak,
    ));
    add("Stool", p);
    // Crib has a bright linen mattress, high endboards and open side rails.
    let mut p = vec![piece(
        "crib mattress",
        vec3(0., 0.32, 0.),
        vec3(0.78, 0.12, 0.94),
        &linen,
    )];
    for x in [-0.38, 0.38] {
        p.push(piece(
            "crib end",
            vec3(x, 0.56, 0.),
            vec3(0.10, 0.60, 1.02),
            &wood,
        ));
    }
    for x in [-0.43, 0.43] {
        p.push(piece(
            "crib rail",
            vec3(x, 0.60, 0.),
            vec3(0.07, 0.49, 0.90),
            &oak,
        ));
        for z in [-0.34, -0.11, 0.11, 0.34] {
            p.push(piece(
                "crib spindle",
                vec3(x, 0.59, z),
                vec3(0.04, 0.39, 0.04),
                &wood,
            ));
        }
    }
    for x in [-0.34, 0.34] {
        for z in [-0.40, 0.40] {
            p.push(piece(
                "crib foot",
                vec3(x, 0.17, z),
                vec3(0.08, 0.34, 0.08),
                &dark,
            ));
        }
    }
    add("Crib", p);
    // Tub: solid stone surround with a pale inset basin and raised rim.
    let mut p = vec![
        piece(
            "tub base",
            vec3(0., 0.20, 0.),
            vec3(0.91, 0.25, 0.66),
            &stone,
        ),
        piece("water", vec3(0., 0.37, 0.), vec3(0.70, 0.025, 0.45), &linen),
    ];
    for x in [-0.44, 0.44] {
        p.push(piece(
            "rim",
            vec3(x, 0.43, 0.),
            vec3(0.09, 0.22, 0.70),
            &stone,
        ));
    }
    for z in [-0.31, 0.31] {
        p.push(piece(
            "rim",
            vec3(0., 0.43, z),
            vec3(0.79, 0.22, 0.08),
            &stone,
        ));
    }
    add("Bathtub", p);
    // Feed trough has a deep open top and strong timber legs.
    let mut p = vec![piece(
        "trough bottom",
        vec3(0., 0.46, 0.),
        vec3(0.90, 0.16, 0.45),
        &wood,
    )];
    for x in [-0.42, 0.42] {
        p.push(piece(
            "end",
            vec3(x, 0.62, 0.),
            vec3(0.08, 0.31, 0.50),
            &oak,
        ));
    }
    for z in [-0.22, 0.22] {
        p.push(piece(
            "rim",
            vec3(0., 0.65, z),
            vec3(0.88, 0.12, 0.06),
            &oak,
        ));
    }
    four_legs(&mut p, 0.45, 0.34, &dark);
    add("Feeding trough", p);
    // Water trough shares the stout frame, with a clear blue-silver water surface.
    let mut p = vec![
        piece(
            "trough shell",
            vec3(0., 0.50, 0.),
            vec3(0.88, 0.27, 0.51),
            &stone,
        ),
        piece(
            "water surface",
            vec3(0., 0.65, 0.),
            vec3(0.70, 0.025, 0.36),
            &iron,
        ),
    ];
    for x in [-0.33, 0.33] {
        for z in [-0.20, 0.20] {
            p.push(piece(
                "support",
                vec3(x, 0.24, z),
                vec3(0.08, 0.48, 0.08),
                &wood,
            ));
        }
    }
    add("Water trough", p);

    // Weapon rack: angled feet, a waist rail, and individual visible pegs.
    let mut p = Vec::new();
    for x in [-0.38, 0.38] {
        p.push(piece(
            "upright",
            vec3(x, 0.65, 0.),
            vec3(0.09, 1.30, 0.10),
            &wood,
        ));
        p.push(piece(
            "foot",
            vec3(x, 0.08, 0.),
            vec3(0.28, 0.10, 0.35),
            &dark,
        ));
    }
    for y in [0.35, 0.95] {
        p.push(piece(
            "rack rail",
            vec3(0., y, 0.),
            vec3(0.87, 0.10, 0.15),
            &oak,
        ));
    }
    for x in [-0.28, 0., 0.28] {
        p.push(piece(
            "weapon peg",
            vec3(x, 1.02, 0.10),
            vec3(0.07, 0.22, 0.08),
            &iron,
        ));
    }
    add("Weapon rack", p);
    // Armor stand: broad display shoulders, torso block and sturdy plinth.
    let p = vec![
        piece("plinth", vec3(0., 0.10, 0.), vec3(0.55, 0.18, 0.55), &dark),
        piece("post", vec3(0., 0.65, 0.), vec3(0.10, 0.96, 0.10), &wood),
        piece(
            "armor breastplate",
            vec3(0., 1.12, 0.),
            vec3(0.44, 0.53, 0.25),
            &iron,
        ),
        piece(
            "shoulders",
            vec3(0., 1.37, 0.),
            vec3(0.75, 0.14, 0.24),
            &iron,
        ),
        piece("helm", vec3(0., 1.58, 0.), vec3(0.27, 0.25, 0.27), &brass),
    ];
    add("Armor stand", p);

    // Forge: heavy stone base, dark fire mouth, hood and bright coal bed.
    let p = vec![
        piece(
            "stone hearth",
            vec3(0., 0.43, 0.),
            vec3(0.83, 0.83, 0.72),
            &stone,
        ),
        piece(
            "fire mouth",
            vec3(0., 0.37, 0.37),
            vec3(0.48, 0.42, 0.08),
            &dark,
        ),
        piece("coal", vec3(0., 0.39, 0.43), vec3(0.28, 0.10, 0.04), &red),
        piece("hood", vec3(0., 1.12, 0.), vec3(0.56, 0.42, 0.55), &dark),
        piece(
            "chimney",
            vec3(0., 1.53, 0.),
            vec3(0.30, 0.48, 0.30),
            &stone,
        ),
    ];
    add("Forge", p);
    // Anvil silhouette, with horn pointing forward, flared base and visible face.
    let p = vec![
        piece(
            "anvil foot",
            vec3(0., 0.13, 0.),
            vec3(0.60, 0.18, 0.38),
            &iron,
        ),
        piece(
            "anvil waist",
            vec3(0., 0.38, 0.),
            vec3(0.29, 0.42, 0.26),
            &iron,
        ),
        piece(
            "anvil face",
            vec3(0., 0.67, 0.),
            vec3(0.66, 0.18, 0.39),
            &iron,
        ),
        piece(
            "anvil horn",
            vec3(0., 0.64, 0.34),
            vec3(0.29, 0.12, 0.36),
            &iron,
        ),
    ];
    add("Anvil", p);

    // Fermenter keeps the barrel recognizable with iron hoops and a bung.
    let mut p = vec![
        piece(
            "barrel body",
            vec3(0., 0.51, 0.),
            vec3(0.62, 0.94, 0.62),
            &wood,
        ),
        piece(
            "barrel head",
            vec3(0., 1.00, 0.),
            vec3(0.58, 0.07, 0.58),
            &oak,
        ),
    ];
    for y in [0.22, 0.80] {
        p.push(piece(
            "iron hoop",
            vec3(0., y, 0.),
            vec3(0.68, 0.075, 0.68),
            &iron,
        ));
    }
    p.push(piece(
        "bung",
        vec3(0.20, 1.05, 0.12),
        vec3(0.10, 0.04, 0.10),
        &dark,
    ));
    add("Fermentation barrel", p);
    // Medicine cabinet gets a clean pale body, twin doors, green cross and feet.
    let mut p = vec![
        piece(
            "cabinet body",
            vec3(0., 0.77, 0.),
            vec3(0.72, 1.42, 0.38),
            &linen,
        ),
        piece(
            "cabinet crown",
            vec3(0., 1.52, 0.),
            vec3(0.84, 0.13, 0.46),
            &wood,
        ),
        piece(
            "green medical cross",
            vec3(0., 0.96, 0.21),
            vec3(0.32, 0.32, 0.04),
            &green,
        ),
    ];
    for x in [-0.27, 0.27] {
        p.push(piece(
            "cabinet door",
            vec3(x, 0.73, 0.21),
            vec3(0.32, 0.86, 0.04),
            &linen,
        ));
        p.push(piece(
            "brass handle",
            vec3(x + 0.10, 0.73, 0.25),
            vec3(0.04, 0.12, 0.04),
            &brass,
        ));
    }
    for x in [-0.25, 0.25] {
        p.push(piece(
            "cabinet foot",
            vec3(x, 0.12, 0.),
            vec3(0.08, 0.24, 0.08),
            &dark,
        ));
    }
    add("Medicine cabinet", p);
    // Herbalist table: working counter, two open shelves and jars with green contents.
    let mut p = vec![
        piece("worktop", vec3(0., 0.86, 0.), vec3(0.94, 0.13, 0.54), &oak),
        piece(
            "lower shelf",
            vec3(0., 0.35, 0.),
            vec3(0.82, 0.09, 0.44),
            &wood,
        ),
    ];
    for x in [-0.39, 0.39] {
        p.push(piece(
            "table leg",
            vec3(x, 0.43, 0.),
            vec3(0.09, 0.82, 0.09),
            &dark,
        ));
    }
    for x in [-0.27, 0., 0.27] {
        p.push(piece(
            "herb jar",
            vec3(x, 1.02, 0.),
            vec3(0.16, 0.20, 0.16),
            &green,
        ));
        p.push(piece(
            "jar lid",
            vec3(x, 1.13, 0.),
            vec3(0.18, 0.035, 0.18),
            &brass,
        ));
    }
    add("Herbalist table", p);
    // Training dummy has a stuffed trunk, cross arms, round-ish head and target.
    let p = vec![
        piece(
            "dummy post",
            vec3(0., 0.75, 0.),
            vec3(0.11, 1.48, 0.11),
            &wood,
        ),
        piece(
            "stuffed body",
            vec3(0., 1.05, 0.),
            vec3(0.48, 0.61, 0.36),
            &linen,
        ),
        piece(
            "dummy head",
            vec3(0., 1.49, 0.),
            vec3(0.31, 0.31, 0.31),
            &linen,
        ),
        piece("target", vec3(0., 1.07, 0.20), vec3(0.22, 0.24, 0.04), &red),
        piece(
            "crossarm",
            vec3(0., 1.35, 0.),
            vec3(0.90, 0.12, 0.12),
            &wood,
        ),
        piece("base", vec3(0., 0.08, 0.), vec3(0.56, 0.16, 0.48), &dark),
    ];
    add("Training dummy", p);

    // Altar: stepped stone dais, golden front emblem and candle pair.
    let mut p = vec![
        piece(
            "altar base",
            vec3(0., 0.24, 0.),
            vec3(0.86, 0.48, 0.60),
            &stone,
        ),
        piece(
            "altar top",
            vec3(0., 0.55, 0.),
            vec3(0.98, 0.16, 0.68),
            &linen,
        ),
        piece(
            "altar cloth",
            vec3(0., 0.49, 0.35),
            vec3(0.74, 0.32, 0.035),
            &red,
        ),
        piece(
            "emblem",
            vec3(0., 0.49, 0.38),
            vec3(0.15, 0.20, 0.03),
            &brass,
        ),
    ];
    for x in [-0.32, 0.32] {
        p.push(piece(
            "candle",
            vec3(x, 0.74, 0.),
            vec3(0.09, 0.24, 0.09),
            &linen,
        ));
        p.push(piece(
            "flame",
            vec3(x, 0.88, 0.),
            vec3(0.045, 0.09, 0.045),
            &brass,
        ));
    }
    add("Altar", p);
    // Instrument is a compact lute with neck, tuning pegs and contrasting bridge.
    let mut p = vec![
        piece(
            "lute body",
            vec3(0., 0.55, 0.),
            vec3(0.47, 0.65, 0.16),
            &wood,
        ),
        piece(
            "sound table",
            vec3(0., 0.56, 0.09),
            vec3(0.39, 0.54, 0.025),
            &oak,
        ),
        piece(
            "sound hole",
            vec3(0., 0.58, 0.11),
            vec3(0.10, 0.12, 0.025),
            &dark,
        ),
        piece("neck", vec3(0., 1.07, 0.), vec3(0.11, 0.75, 0.10), &dark),
        piece("head", vec3(0., 1.46, 0.), vec3(0.16, 0.22, 0.12), &wood),
        piece(
            "bridge",
            vec3(0., 0.32, 0.11),
            vec3(0.21, 0.04, 0.035),
            &dark,
        ),
    ];
    for x in [-0.04, 0., 0.04] {
        p.push(piece(
            "string",
            vec3(x, 0.91, 0.13),
            vec3(0.009, 0.89, 0.008),
            &brass,
        ));
    }
    p.push(piece(
        "stand",
        vec3(0., 0.14, -0.07),
        vec3(0.08, 0.28, 0.08),
        &dark,
    ));
    p.push(piece(
        "stand foot",
        vec3(0., 0.04, 0.),
        vec3(0.43, 0.08, 0.35),
        &dark,
    ));
    add("Instrument", p);

    // Throne uses a taller carved back, broad arms and red cushion.
    let mut p = vec![
        piece("seat", vec3(0., 0.69, 0.), vec3(0.72, 0.15, 0.62), &oak),
        piece(
            "cushion",
            vec3(0., 0.79, 0.02),
            vec3(0.55, 0.10, 0.47),
            &red,
        ),
        piece(
            "high back",
            vec3(0., 1.30, -0.22),
            vec3(0.70, 1.15, 0.14),
            &wood,
        ),
        piece(
            "back panel",
            vec3(0., 1.31, -0.13),
            vec3(0.46, 0.83, 0.05),
            &red,
        ),
    ];
    for x in [-0.32, 0.32] {
        p.push(piece(
            "throne arm",
            vec3(x, 0.91, 0.02),
            vec3(0.14, 0.43, 0.55),
            &oak,
        ));
        p.push(piece(
            "throne foot",
            vec3(x, 0.35, 0.22),
            vec3(0.11, 0.70, 0.11),
            &dark,
        ));
        p.push(piece(
            "finial",
            vec3(x, 1.94, -0.22),
            vec3(0.13, 0.17, 0.13),
            &brass,
        ));
    }
    add("Throne", p);
    // Banner is a narrow pole with finial and clear colored cloth panel.
    let p = vec![
        piece(
            "banner pole",
            vec3(0., 1.05, 0.),
            vec3(0.08, 2.10, 0.08),
            &wood,
        ),
        piece(
            "banner crossbar",
            vec3(0., 1.93, 0.),
            vec3(0.72, 0.09, 0.09),
            &brass,
        ),
        piece(
            "banner cloth",
            vec3(0., 1.45, 0.02),
            vec3(0.58, 0.84, 0.045),
            &red,
        ),
        piece(
            "banner badge",
            vec3(0., 1.48, 0.05),
            vec3(0.20, 0.25, 0.025),
            &brass,
        ),
        piece(
            "banner finial",
            vec3(0., 2.17, 0.),
            vec3(0.16, 0.16, 0.16),
            &brass,
        ),
        piece(
            "banner base",
            vec3(0., 0.08, 0.),
            vec3(0.48, 0.14, 0.48),
            &dark,
        ),
    ];
    add("Banner", p);
    // Framed art: wooden surround, inset canvas and bold landscape-like motif.
    let mut p = vec![
        piece("frame", vec3(0., 1.05, 0.), vec3(0.82, 0.78, 0.12), &wood),
        piece(
            "canvas",
            vec3(0., 1.05, 0.07),
            vec3(0.64, 0.60, 0.025),
            &linen,
        ),
        piece("hill", vec3(0., 0.89, 0.09), vec3(0.59, 0.22, 0.02), &green),
        piece(
            "sun",
            vec3(0.20, 1.22, 0.10),
            vec3(0.16, 0.16, 0.03),
            &brass,
        ),
        piece(
            "art easel",
            vec3(0., 0.47, -0.08),
            vec3(0.07, 0.94, 0.07),
            &dark,
        ),
    ];
    for x in [-0.40, 0.40] {
        p.push(piece(
            "frame side",
            vec3(x, 1.05, 0.07),
            vec3(0.07, 0.80, 0.04),
            &oak,
        ));
    }
    add("Artwork", p);
    // Games table: bright checker-like inlaid board and four stout legs.
    let mut p = Vec::new();
    four_legs(&mut p, 0.76, 0.35, &dark);
    p.push(piece(
        "game table",
        vec3(0., 0.82, 0.),
        vec3(0.94, 0.13, 0.78),
        &wood,
    ));
    p.push(piece(
        "board",
        vec3(0., 0.90, 0.),
        vec3(0.68, 0.025, 0.59),
        &linen,
    ));
    for x in [-0.22, 0.22] {
        for z in [-0.19, 0.19] {
            p.push(piece(
                "game square",
                vec3(x, 0.92, z),
                vec3(0.18, 0.02, 0.16),
                &dark,
            ));
        }
    }
    for x in [-0.20, 0.20] {
        p.push(piece(
            "game piece",
            vec3(x, 0.98, 0.),
            vec3(0.07, 0.10, 0.07),
            &red,
        ));
    }
    add("Games table", p);
    // Bar counter: thick top, paneled customer face, small serving shelf.
    let p = vec![
        piece(
            "bar body",
            vec3(0., 0.51, 0.),
            vec3(0.96, 0.95, 0.43),
            &wood,
        ),
        piece("bar top", vec3(0., 1.03, 0.), vec3(1.04, 0.15, 0.55), &oak),
        piece(
            "front panel",
            vec3(0., 0.59, 0.23),
            vec3(0.75, 0.59, 0.045),
            &dark,
        ),
        piece(
            "brass rail",
            vec3(0., 0.20, 0.31),
            vec3(0.96, 0.06, 0.07),
            &brass,
        ),
        piece("foot", vec3(0., 0.06, 0.), vec3(0.98, 0.12, 0.48), &dark),
    ];
    add("Bar counter", p);
    // Stone bench: squared masonry seat with block feet and clear chisel facets.
    let p = vec![
        piece(
            "stone slab",
            vec3(0., 0.51, 0.),
            vec3(0.96, 0.19, 0.42),
            &stone,
        ),
        piece(
            "left block",
            vec3(-0.36, 0.25, 0.),
            vec3(0.23, 0.50, 0.40),
            &stone,
        ),
        piece(
            "right block",
            vec3(0.36, 0.25, 0.),
            vec3(0.23, 0.50, 0.40),
            &stone,
        ),
    ];
    add("Stonecutting bench", p);
    // Fine workbench: dark cabinet, jeweller's lamp, tiny brass vise and gem.
    let p = vec![
        piece("cabinet", vec3(0., 0.41, 0.), vec3(0.80, 0.77, 0.47), &dark),
        piece(
            "precision top",
            vec3(0., 0.83, 0.),
            vec3(0.94, 0.13, 0.59),
            &oak,
        ),
        piece(
            "vise foot",
            vec3(0.25, 0.93, 0.),
            vec3(0.22, 0.08, 0.18),
            &iron,
        ),
        piece(
            "vise jaws",
            vec3(0.25, 1.00, 0.),
            vec3(0.20, 0.09, 0.12),
            &brass,
        ),
        piece(
            "work gem",
            vec3(-0.18, 0.96, 0.04),
            vec3(0.12, 0.12, 0.10),
            &green,
        ),
        piece(
            "lamp stem",
            vec3(-0.34, 1.16, 0.),
            vec3(0.05, 0.43, 0.05),
            &iron,
        ),
        piece(
            "lamp shade",
            vec3(-0.34, 1.38, 0.),
            vec3(0.24, 0.10, 0.18),
            &brass,
        ),
    ];
    add("Fine workbench", p);
    // Water barrel reuses familiar barrel form with a tap and blue water marker.
    let mut p = vec![
        piece(
            "barrel body",
            vec3(0., 0.51, 0.),
            vec3(0.62, 0.94, 0.62),
            &wood,
        ),
        piece("lid", vec3(0., 1.00, 0.), vec3(0.59, 0.06, 0.59), &oak),
        piece(
            "water mark",
            vec3(0., 0.75, 0.32),
            vec3(0.20, 0.14, 0.035),
            &iron,
        ),
        piece("tap", vec3(0., 0.37, 0.39), vec3(0.22, 0.08, 0.08), &brass),
    ];
    for y in [0.22, 0.80] {
        p.push(piece(
            "hoop",
            vec3(0., y, 0.),
            vec3(0.68, 0.07, 0.68),
            &iron,
        ));
    }
    add("Water barrel", p);

    // The hollow pail shares the barrel materials. Its raised bail identifies
    // the portable shape at settlement camera scale.
    let mut bucket = vec![
        piece("barrel head", vec3(0., 0.025, 0.), vec3(0.41, 0.05, 0.41), &dark),
        piece("water line", vec3(0., 0.38, 0.), vec3(0.39, 0.016, 0.39), &water),
        piece("pail grip", vec3(0., 0.65, 0.), vec3(0.30, 0.065, 0.065), &wood),
        piece("bail", vec3(0., 0.65, 0.), vec3(0.51, 0.028, 0.028), &iron),
    ];
    for side in [-1., 1.] {
        bucket.push(piece("bail", vec3(side * 0.245, 0.50, 0.), vec3(0.028, 0.32, 0.028), &iron));
        bucket.push(piece("rivet", vec3(side * 0.255, 0.35, 0.), Vec3::splat(0.048), &brass));
    }
    for i in 0..12 {
        let angle = i as f32 * std::f32::consts::TAU / 12.;
        let radial = vec3(angle.sin(), 0., angle.cos());
        let stave = if i % 3 == 0 { &wood } else { &oak };
        for (name, radius, height, size, material) in [
            ("stave", 0.212, 0.235, vec3(0.117, 0.45, 0.042), stave),
            ("bucket band", 0.236, 0.075, vec3(0.13, 0.04, 0.018), &iron),
            ("bucket band", 0.236, 0.41, vec3(0.13, 0.04, 0.018), &iron),
        ] {
            let mut part = piece(name, radial * radius + Vec3::Y * height, size, material);
            part.t.rotation = Quat::from_rotation_y(angle);
            bucket.push(part);
        }
    }
    add("Water Bucket", bucket);
    // Large table keeps the existing table language and extends a 6-place frame.
    let mut p = Vec::new();
    four_legs(&mut p, 0.77, 0.39, &dark);
    p.push(piece(
        "broad tabletop",
        vec3(0., 0.83, 0.),
        vec3(1.22, 0.14, 0.90),
        &oak,
    ));
    p.push(piece(
        "apron",
        vec3(0., 0.70, 0.),
        vec3(1.06, 0.12, 0.76),
        &wood,
    ));
    add("Large table", p);
    // Locked chest: visible iron braces, corner straps and a central lock plate.
    let mut p = vec![
        piece(
            "chest body",
            vec3(0., 0.36, 0.),
            vec3(0.78, 0.62, 0.53),
            &wood,
        ),
        piece(
            "chest lid",
            vec3(0., 0.70, 0.),
            vec3(0.82, 0.13, 0.56),
            &oak,
        ),
        piece(
            "lock plate",
            vec3(0., 0.42, 0.29),
            vec3(0.17, 0.24, 0.045),
            &iron,
        ),
        piece(
            "keyhole",
            vec3(0., 0.43, 0.32),
            vec3(0.055, 0.08, 0.02),
            &dark,
        ),
    ];
    for x in [-0.30, 0.30] {
        p.push(piece(
            "iron strap",
            vec3(x, 0.52, 0.29),
            vec3(0.07, 0.42, 0.045),
            &iron,
        ));
    }
    add("Locked chest", p);
    // Door bar is a visible timber beam with capped ends and center clasp.
    let p = vec![
        piece(
            "bar timber",
            vec3(0., 0.92, 0.),
            vec3(0.92, 0.14, 0.15),
            &dark,
        ),
        piece(
            "iron end",
            vec3(-0.43, 0.92, 0.),
            vec3(0.09, 0.21, 0.20),
            &iron,
        ),
        piece(
            "iron end",
            vec3(0.43, 0.92, 0.),
            vec3(0.09, 0.21, 0.20),
            &iron,
        ),
        piece(
            "center clasp",
            vec3(0., 0.92, 0.09),
            vec3(0.18, 0.21, 0.035),
            &brass,
        ),
    ];
    let mut p = p;
    for x in [-0.34, 0.34] {
        p.push(piece(
            "bracket",
            vec3(x, 0.45, 0.),
            vec3(0.08, 0.90, 0.10),
            &wood,
        ));
        p.push(piece(
            "bracket foot",
            vec3(x, 0.05, 0.),
            vec3(0.19, 0.10, 0.30),
            &iron,
        ));
    }
    add("Door bar", p);
    // Low padded animal bed with raised timber edging and plush blanket.
    let mut p = vec![
        piece(
            "bed base",
            vec3(0., 0.13, 0.),
            vec3(0.77, 0.18, 0.67),
            &wood,
        ),
        piece(
            "padded bed",
            vec3(0., 0.25, 0.),
            vec3(0.70, 0.12, 0.58),
            &linen,
        ),
        piece(
            "blanket",
            vec3(0., 0.32, 0.08),
            vec3(0.48, 0.06, 0.30),
            &cloth,
        ),
    ];
    for x in [-0.37, 0.37] {
        p.push(piece(
            "bed rim",
            vec3(x, 0.27, 0.),
            vec3(0.08, 0.20, 0.72),
            &oak,
        ));
    }
    for z in [-0.32, 0.32] {
        p.push(piece(
            "bed rim",
            vec3(0., 0.27, z),
            vec3(0.72, 0.20, 0.08),
            &oak,
        ));
    }
    add("Animal bed", p);
    // Nesting box: sloped-feeling pitched cap, entrance hole and straw-lined nest.
    let p = vec![
        piece(
            "nest box",
            vec3(0., 0.42, 0.),
            vec3(0.58, 0.78, 0.48),
            &wood,
        ),
        piece("nest cap", vec3(0., 0.86, 0.), vec3(0.66, 0.16, 0.56), &oak),
        piece(
            "entrance",
            vec3(0., 0.53, 0.26),
            vec3(0.20, 0.23, 0.04),
            &dark,
        ),
        piece(
            "nest straw",
            vec3(0., 0.12, 0.12),
            vec3(0.39, 0.06, 0.28),
            &linen,
        ),
    ];
    add("Nesting box", p);
}
