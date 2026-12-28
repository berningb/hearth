use crate::town::Object;
use bevy::{
    prelude::*,
    render::{render_asset::RenderAssetUsages, render_resource::PrimitiveTopology},
};

/// Shared meshes for a ground-level tuft. The soil is separate so harvest
/// and growth can change the plants without moving the surface underneath.
pub(super) struct GrainArt {
    shoots: Handle<Mesh>,
    green: Handle<Mesh>,
    ripe: Handle<Mesh>,
    cotton: [Handle<Mesh>; 3],
    herb: [Handle<Mesh>;3],
    soil: Handle<Mesh>,
    pub material: Handle<StandardMaterial>,
}

impl GrainArt {
    pub fn new(meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) -> Self {
        Self {
            shoots: meshes.add(wheat(0)),
            green: meshes.add(wheat(1)),
            ripe: meshes.add(wheat(2)),
            cotton: std::array::from_fn(|stage| meshes.add(crop_mesh(stage, 1))),
            herb: std::array::from_fn(|stage|meshes.add(crop_mesh(stage,2))),
            soil: meshes.add(tilled_soil()),
            material: mats.add(StandardMaterial {
                cull_mode: None,
                double_sided: true,
                perceptual_roughness: 0.96,
                ..default()
            }),
        }
    }

    pub fn mesh(&self, growth: f32, species: u8) -> &Handle<Mesh> {
        if species!=0 {
            let stage = if growth < 0.32 {
                0
            } else if growth < 0.83 {
                1
            } else {
                2
            };
            return if species==2 {&self.herb[stage]} else {&self.cotton[stage]};
        }
        if growth < 0.32 {
            &self.shoots
        } else if growth < 0.83 {
            &self.green
        } else {
            &self.ripe
        }
    }

    pub fn plant(&self, c: &mut Commands, parent: Entity, o: &Object) -> Entity {
        let growth = o.work_order.unwrap_or(1.);
        let seed = (o.x.wrapping_mul(11) ^ o.z.wrapping_mul(23)).rem_euclid(17) as f32;
        c.spawn((
            ChildOf(parent),
            Mesh3d(self.mesh(growth, if o.kind=="Healwort"{2}else{u8::from(o.kind=="Cotton")}).clone()),
            MeshMaterial3d(self.material.clone()),
            Transform::from_scale(vec3(1., 0.94 + seed * 0.008, 1.)),
            crop_visibility(growth),
        ))
        .id()
    }

    pub fn bed(&self, c: &mut Commands, parent: Entity) {
        c.spawn((
            ChildOf(parent),
            Mesh3d(self.soil.clone()),
            MeshMaterial3d(self.material.clone()),
            Transform::IDENTITY,
        ));
    }
}

pub(super) fn crop_visibility(growth: f32) -> Visibility {
    if growth <= 0. {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    }
}

#[derive(Default)]
struct Facets {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}

fn color(rgb: u32) -> [f32; 4] {
    Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
        .to_linear()
        .to_f32_array()
}

impl Facets {
    fn triangle(&mut self, points: [Vec3; 3], colors: [[f32; 4]; 3]) {
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize();
        self.positions.extend(points.map(|point| point.to_array()));
        self.normals.extend([normal.to_array(); 3]);
        self.colors.extend(colors);
    }

    fn quad(&mut self, [a, b, c, d]: [Vec3; 4], shade: [f32; 4]) {
        self.triangle([a, b, c], [shade; 3]);
        self.triangle([a, c, d], [shade; 3]);
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
    }
}

fn wheat(stage: usize) -> Mesh {
    crop_mesh(stage, 0)
}

fn crop_mesh(stage: usize, species: u8) -> Mesh {
    let mut art = Facets::default();
    let stem = color(if species!=0 {
        0x688748
    } else {
        [0x648848, 0x769347, 0xad9850][stage]
    });
    let leaf = [
        color([0x557b38, 0x597c35, 0x687840][stage]),
        color([0x8bbf52, 0x9aa94d, 0xbbab5f][stage]),
    ];
    let kernel = [
        color([0x88a947, 0x96ad48, 0xc89139][stage]),
        color([0xb3ca68, 0xb8cc6d, 0xeec56b][stage]),
    ];
    for (i, (x, z, height, angle)) in [
        (-0.26, -0.38, 0.68, 0.6),
        (0.23, -0.34, 0.62, 2.0),
        (-0.22, -0.17, 0.59, 3.2),
        (0.26, -0.13, 0.75, 5.6),
        (-0.26, 0.04, 0.73, 1.7),
        (0.25, 0.10, 0.65, 3.9),
        (-0.23, 0.26, 0.64, 5.1),
        (0.27, 0.33, 0.71, 0.2),
    ]
    .into_iter()
    .enumerate()
    {
        let direction = Quat::from_rotation_y(angle) * Vec3::X;
        let side = direction.cross(Vec3::Y);
        let root = vec3(x, 0.037, z);
        let top = root + Vec3::Y * height * [0.36, 0.77, 1.][stage] + direction * 0.055;
        // Square-section stems hold their silhouette from the town camera.
        let corners = [direction, side, -direction, -side];
        for j in 0..4 {
            let a = corners[j];
            let b = corners[(j + 1) % 4];
            art.quad(
                [
                    root + a * 0.013,
                    root + b * 0.013,
                    top + b * 0.008,
                    top + a * 0.008,
                ],
                stem,
            );
        }
        for (j, fraction) in [0.27, 0.54].into_iter().enumerate() {
            let base = root.lerp(top, fraction);
            let outward = direction * if (i + j) % 2 == 0 { 1. } else { -1. };
            let shoulder = base + outward * 0.092 + Vec3::Y * 0.12;
            let tip = base + outward * 0.21 + Vec3::Y * if j == 0 { 0.105 } else { 0.17 };
            let fold = shoulder + Vec3::Y * 0.018;
            for (j, edge) in [shoulder - side * 0.041, shoulder + side * 0.041]
                .into_iter()
                .enumerate()
            {
                art.triangle([base, edge, fold], [leaf[j]; 3]);
                art.triangle([fold, edge, tip], [leaf[j]; 3]);
            }
        }
        if stage == 0 {
            continue;
        }
        if species!=0 {
            if stage == 2 {
                for (offset, tint) in [
                    (direction * 0.042, 0xf4eddb),
                    (side * 0.05, 0xfff9e9),
                    (-direction * 0.041, 0xe8deca),
                ] {
                    boll(&mut art, top + offset, 0.065, color(if species==2 {0xae83ce} else {tint}));
                }
            } else {
                boll(&mut art, top, 0.044, color(0x68994e));
            }
            continue;
        }
        // Stacked, pointed florets and short awns read as ears of wheat.
        let head = top - Vec3::Y * 0.125;
        for row in 0..3 {
            let joint = head + Vec3::Y * (row as f32 * 0.055);
            for s in [-1., 1.] {
                let axis = if row % 2 == 0 { direction } else { side } * s;
                let across = axis.cross(Vec3::Y);
                let shoulder = joint + axis * (0.050 - row as f32 * 0.008) + Vec3::Y * 0.039;
                let tip = shoulder + Vec3::Y * 0.059 + axis * 0.018;
                let ridge = shoulder + axis * 0.016;
                let left = shoulder + across * 0.028;
                let right = shoulder - across * 0.028;
                art.quad([joint, left, tip, ridge], kernel[0]);
                art.quad([joint, ridge, tip, right], kernel[1]);
                art.quad([joint, right, tip, left], kernel[1]);
                art.triangle(
                    [
                        tip - across * 0.007,
                        tip + across * 0.007,
                        tip + Vec3::Y * 0.064 + axis * 0.022,
                    ],
                    [kernel[1]; 3],
                );
            }
        }
    }
    art.mesh()
}

fn boll(art: &mut Facets, center: Vec3, radius: f32, shade: [f32; 4]) {
    let sides = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z];
    let upper = center + Vec3::Y * radius;
    let lower = center - Vec3::Y * radius;
    for i in 0..sides.len() {
        let left = center + sides[i] * radius;
        let right = center + sides[(i + 1) % sides.len()] * radius;
        art.triangle([left, upper, right], [shade; 3]);
        art.triangle([left, right, lower], [shade; 3]);
    }
}

fn tilled_soil() -> Mesh {
    let mut art = Facets::default();
    // Matching cross-sections at either end join into continuous furrows.
    let profile = [
        (-0.5, 0.009, 0x68503a),
        (-0.39, 0.019, 0x8b684b),
        (-0.26, 0.054, 0xa07a53),
        (-0.15, 0.024, 0x8b684b),
        (0., 0.009, 0x60452f),
        (0.15, 0.024, 0x89654a),
        (0.26, 0.051, 0xa17a54),
        (0.39, 0.019, 0x8e6849),
        (0.5, 0.009, 0x68503a),
    ];
    let point = |col: usize, row: usize| {
        let (x, y, rgb) = profile[col];
        let boundary = col == 0 || col == 8 || row == 0 || row == 9;
        let noise = ((col * 19 + row * 37 + col * row * 3) % 13) as f32 / 12. - 0.5;
        let shift = if boundary { 0. } else { noise };
        let mut shade = color(rgb);
        for channel in &mut shade[..3] {
            *channel *= 1. + shift * 0.59;
        }
        (
            vec3(
                x + shift * 0.053,
                y + shift * 0.019,
                row as f32 / 9. - 0.5 + shift * 0.071,
            ),
            shade,
        )
    };
    for col in 0..8 {
        for row in 0..9 {
            let (a, ca) = point(col, row);
            let (b, cb) = point(col, row + 1);
            let (c, cc) = point(col + 1, row + 1);
            let (d, cd) = point(col + 1, row);
            art.triangle([a, b, c], [ca, cb, cc]);
            art.triangle([a, c, d], [ca, cc, cd]);
        }
    }
    art.mesh()
}
