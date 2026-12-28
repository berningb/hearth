//! Small, readable pickup meshes for medicinal items and prosthetic parts.
use bevy::prelude::*;
use hearth_goods::{items, inventory};
use hearth_rendering::Piece;

pub fn make(
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) -> [Vec<Piece>; 9] {
    let cube = meshes.add(Cuboid::from_size(Vec3::ONE));
    let round = meshes.add(Cylinder::new(0.5, 1.).mesh().resolution(12));
    let ball = meshes.add(Sphere::new(0.5).mesh().uv(12, 8));
    let palette = [
        (142, 104, 57),  // seed
        (81, 129, 57),   // healwort
        (168, 119, 67),  // dried medicine
        (136, 88, 55),   // kit and wood
        (204, 177, 119), // cloth
        (101, 105, 105), // metal
        (69, 112, 78),   // fitted prosthetic
    ]
    .map(|(r, g, b)| {
        mats.add(StandardMaterial {
            base_color: Color::srgb_u8(r, g, b),
            perceptual_roughness: 0.88,
            ..default()
        })
    });
    std::array::from_fn(|index| {
        let item = inventory::HERB_SEED + index;
        let mut out = Vec::new();
        let mut part = |mesh: &Handle<Mesh>, mat: usize, at: Vec3, size: Vec3, angle: f32| {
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
        match item {
            HERB_SEED => part(&ball, 0, Vec3::ZERO, Vec3::splat(0.18), 0.),
            HERB => {
                part(&ball, 1, vec3(-0.09, 0., 0.), vec3(0.3, 0.08, 0.12), -0.5);
                part(&ball, 1, vec3(0.08, 0.04, 0.), vec3(0.28, 0.08, 0.12), 0.45);
                part(&round, 1, vec3(0., -0.08, 0.), vec3(0.04, 0.28, 0.04), 0.);
            }
            MEDICINE => {
                part(&cube, 2, Vec3::ZERO, vec3(0.34, 0.24, 0.22), 0.);
                part(&cube, 4, vec3(0., 0.13, 0.), vec3(0.36, 0.04, 0.24), 0.);
            }
            MEDKIT => {
                part(&cube, 3, Vec3::ZERO, vec3(0.52, 0.32, 0.36), 0.);
                part(&cube, 4, vec3(0., 0.17, 0.), vec3(0.55, 0.035, 0.38), 0.);
                part(&cube, 0, vec3(0., 0.205, 0.), vec3(0.08, 0.025, 0.28), 0.);
                part(&cube, 0, vec3(0., 0.205, 0.), vec3(0.28, 0.025, 0.08), 0.);
            }
            PEG_LEG | WOOD_LEG => {
                part(&round, 3, vec3(0., 0.12, 0.), vec3(0.13, 0.68, 0.13), -0.22);
                part(&cube, 3, vec3(0.1, -0.23, 0.), vec3(0.34, 0.12, 0.2), -0.15);
                if item == PEG_LEG {
                    part(&cube, 4, vec3(0., -0.02, 0.), vec3(0.17, 0.08, 0.17), 0.);
                }
            }
            HOOK => {
                part(&round, 3, vec3(-0.12, 0., 0.), vec3(0.12, 0.46, 0.12), 0.);
                part(&round, 5, vec3(0.03, 0.2, 0.), vec3(0.09, 0.32, 0.09), 0.85);
                part(&round, 5, vec3(0.13, 0.31, 0.), vec3(0.09, 0.2, 0.09), 1.55);
            }
            WOOD_ARM => {
                part(&round, 3, vec3(-0.05, 0., 0.), vec3(0.14, 0.58, 0.14), 0.);
                part(&cube, 4, vec3(0.08, -0.25, 0.), vec3(0.28, 0.16, 0.2), 0.);
                part(&round, 5, vec3(0., 0.28, 0.), vec3(0.17, 0.1, 0.17), 0.);
            }
            PROSTHETIC => {
                part(&round, 6, vec3(0., 0., 0.), vec3(0.17, 0.64, 0.17), -0.12);
                part(&cube, 5, vec3(0., 0.2, 0.), vec3(0.25, 0.1, 0.25), 0.);
                part(
                    &cube,
                    4,
                    vec3(0.12, -0.29, 0.),
                    vec3(0.32, 0.14, 0.24),
                    -0.1,
                );
                part(&round, 5, vec3(0., 0.31, 0.), vec3(0.19, 0.08, 0.19), 0.);
            }
            _ => {}
        }
        out
    })
}
