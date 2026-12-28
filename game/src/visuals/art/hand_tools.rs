//! Compact tool meshes shared by the grip, floor pickups and Library studio.
use bevy::prelude::*;
use hearth_goods::{items, inventory};
use hearth_rendering::Piece;
pub fn make(
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) -> [Vec<Piece>; 9] {
    let cube = meshes.add(Cuboid::from_size(Vec3::ONE));
    let round = meshes.add(Cylinder::new(0.5, 1.).mesh().resolution(10));
    let tip = meshes.add(Cone::new(0.5, 1.).mesh().resolution(8));
    let palette = [
        (147, 85, 42),
        (204, 137, 68),
        (89, 58, 38),
        (112, 111, 116),
        (173, 170, 162),
        (221, 169, 92),
    ]
    .map(|(r, g, b)| {
        mats.add(StandardMaterial {
            base_color: Color::srgb_u8(r, g, b),
            perceptual_roughness: 0.83,
            ..default()
        })
    });
    std::array::from_fn(|index| {
        let item = inventory::HAMMER + index;
        let mut out = Vec::new();
        let mut piece = |mesh: &Handle<Mesh>, mat: usize, at: Vec3, size: Vec3, angle: f32| {
            out.push(Piece {
                name: items::NAMES[item].into(),
                m: mesh.clone(),
                mat: palette[mat].clone(),
                t: Transform::from_translation(at)
                    .with_rotation(Quat::from_rotation_z(angle))
                    .with_scale(size),
            });
        };
        use inventory::*;
        if matches!(
            item,
            HAMMER | HOE | PICKAXE | SHOVEL | DIGGING_STICK | SICKLE
        ) {
            let len = match item {
                HAMMER => 0.48,
                SICKLE => 0.29,
                SHOVEL | HOE => 0.97,
                _ => 0.77,
            };
            piece(
                &round,
                0,
                vec3(0., len * 0.5 - 0.15, 0.),
                vec3(0.048, len, 0.048),
                0.,
            );
            for y in [-0.13, 0.055, len - 0.21] {
                piece(&round, 2, Vec3::Y * y, vec3(0.058, 0.026, 0.058), 0.);
            }
            let y = len - 0.15;
            match item {
                HAMMER => {
                    piece(&cube, 3, vec3(0., y, 0.), vec3(0.24, 0.10, 0.105), 0.);
                    piece(&cube, 4, vec3(-0.12, y, 0.), vec3(0.045, 0.12, 0.12), 0.);
                    piece(&cube, 2, vec3(0., y, 0.), vec3(0.055, 0.114, 0.12), 0.);
                }
                PICKAXE => {
                    piece(&cube, 3, vec3(0., y, 0.), vec3(0.19, 0.085, 0.085), 0.);
                    for sign in [-1., 1.] {
                        piece(
                            &tip,
                            4,
                            vec3(0.18 * sign, y - 0.036, 0.),
                            vec3(0.105, 0.205, 0.094),
                            -sign * 1.94,
                        );
                    }
                }
                HOE => {
                    piece(&cube, 3, vec3(0.054, y, 0.), vec3(0.17, 0.056, 0.07), 0.);
                    piece(
                        &cube,
                        4,
                        vec3(0.134, y - 0.026, 0.),
                        vec3(0.088, 0.036, 0.20),
                        -0.48,
                    );
                }
                DIGGING_STICK => {
                    piece(&tip, 1, vec3(0., y + 0.074, 0.), vec3(0.05, 0.15, 0.05), 0.)
                }
                SHOVEL => {
                    piece(
                        &cube,
                        3,
                        vec3(0., y + 0.06, 0.),
                        vec3(0.21, 0.21, 0.045),
                        0.,
                    );
                    piece(
                        &tip,
                        4,
                        vec3(0., y + 0.205, 0.),
                        vec3(0.21, 0.10, 0.044),
                        0.,
                    );
                    piece(&round, 4, vec3(0., y, 0.), vec3(0.066, 0.18, 0.066), 0.);
                    for sign in [-1., 1.] {
                        piece(
                            &round,
                            1,
                            vec3(sign * 0.039, -0.19, 0.),
                            vec3(0.032, 0.14, 0.032),
                            sign * 0.61,
                        );
                    }
                    piece(
                        &round,
                        1,
                        vec3(0., -0.24, 0.),
                        vec3(0.035, 0.174, 0.035),
                        1.57,
                    );
                }
                _ => {
                    for i in 0..10 {
                        let a = i as f32 * 0.38;
                        piece(
                            &cube,
                            if i < 6 { 3 } else { 4 },
                            vec3(0.175 * (a.cos() - 1.), y + 0.175 * a.sin(), 0.),
                            vec3(0.08 - i as f32 * 0.006, 0.086, 0.032),
                            a,
                        );
                    }
                }
            }
        } else if item == SAW {
            for sign in [-1., 1.] {
                piece(
                    &cube,
                    1,
                    vec3(0.058 * sign, 0., 0.),
                    vec3(0.04, 0.155, 0.06),
                    0.,
                );
                piece(
                    &cube,
                    0,
                    vec3(0., 0.071 * sign, 0.),
                    vec3(0.145, 0.037, 0.06),
                    0.,
                );
            }
            piece(&cube, 4, vec3(0., 0.32, 0.), vec3(0.144, 0.47, 0.02), 0.);
            for i in 0..8 {
                piece(
                    &tip,
                    3,
                    vec3(-0.087, 0.12 + 0.057 * i as f32, 0.),
                    vec3(0.056, 0.045, 0.021),
                    1.57,
                );
            }
        } else if item == NEEDLE {
            piece(&tip, 4, vec3(0., 0.07, 0.), vec3(0.025, 0.245, 0.025), 0.);
            for sign in [-1., 1.] {
                piece(
                    &round,
                    3,
                    vec3(sign * 0.012, -0.075, 0.),
                    vec3(0.011, 0.052, 0.011),
                    0.,
                );
            }
            piece(
                &round,
                4,
                vec3(0., -0.10, 0.),
                vec3(0.012, 0.032, 0.012),
                1.57,
            );
        } else {
            for i in 0..6 {
                let w = 0.29 + i as f32 * 0.022;
                piece(
                    &round,
                    if i % 2 == 0 { 1 } else { 5 },
                    vec3(0., -0.38 + i as f32 * 0.043, 0.),
                    vec3(w, 0.044, w),
                    0.,
                );
            }
            piece(
                &round,
                2,
                vec3(0., -0.14, 0.),
                vec3(0.346, 0.012, 0.346),
                0.,
            );
            for i in 0..11 {
                let a = i as f32 * std::f32::consts::PI / 10.;
                piece(
                    &cube,
                    0,
                    vec3(0.18 * a.cos(), 0.16 * a.sin() - 0.16, 0.),
                    vec3(0.032, 0.063, 0.042),
                    a,
                );
            }
        }
        out
    })
}
