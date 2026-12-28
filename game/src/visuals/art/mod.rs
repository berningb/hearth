use super::*;
use std::collections::HashMap;
use hearth_fixtures::{hand_tools, medical};
use bevy::render::render_asset::RenderAssetUsages;

pub(crate) use hearth_rendering::Piece;
pub(crate) use hearth_rendering::read;

pub(crate) fn meadow(
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) -> std::collections::HashMap<String, Vec<Piece>> {
    macro_rules! family {
        ($kind:literal, $($i:literal),*) => {
            [$((
                concat!($kind, $i).to_owned(),
                read(&crate::workshop::native(concat!("meadow/",$kind,$i,".glb"),include_bytes!(concat!("../../../assets/models/meadow/", $kind, $i, "/", $kind, $i, ".glb"))), meshes, mats),
            )),*]
        };
    }
    family!("flowers", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9)
        .into_iter()
        .chain(family!("rock", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9))
        .chain(family!("sedge", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9))
        .collect()
}

#[test]
fn meadow_variants_load_with_named_swatches() {
    let models = meadow(&mut Assets::default(), &mut Assets::default());
    assert_eq!(models.len(), 30);
    for (key, parts) in models {
        assert!(!parts.is_empty());
        for p in parts {
            let mut fields = p.name.split('_');
            assert_eq!(fields.next(), Some(key.as_str()));
            assert!(Srgba::hex(fields.next().unwrap()).is_ok());
        }
    }
}

#[test]
fn dunecoil_piece_transforms_roundtrip() {
    let bytes = crate::workshop::vault_model("dunecoil.glb").unwrap();
    let scene = gltf::Gltf::from_slice(&bytes).unwrap();
    let mut worst = 0.0f32;
    let mut worst_name = String::new();
    for node in scene.nodes() {
        let matrix = Mat4::from_cols_array_2d(&node.transform().matrix());
        let tr = Transform::from_matrix(matrix);
        let back = tr.compute_matrix();
        let err = (back - matrix)
            .abs()
            .to_cols_array()
            .into_iter()
            .fold(0.0f32, f32::max);
        if err > worst {
            worst = err;
            worst_name = node.name().unwrap_or("").to_string();
        }
    }
    assert!(worst < 0.002, "{worst_name} from_matrix error {worst}");
}

pub(crate) const BONES: [(&str, usize, [f32; 3]); 14] = [
    ("body", 99, [0., 0.62, 0.]),
    ("head", 0, [0., 1.21, 0.]),
    ("armL", 0, [0.328, 1.09, 0.]),
    ("elbowL", 2, [0.339, 0.89, 0.]),
    ("handL", 3, [0.339, 0.695, 0.]),
    ("armR", 0, [-0.328, 1.09, 0.]),
    ("elbowR", 5, [-0.339, 0.89, 0.]),
    ("handR", 6, [-0.339, 0.695, 0.]),
    ("legL", 99, [0.133, 0.62, 0.]),
    ("kneeL", 8, [0.133, 0.335, 0.]),
    ("footL", 9, [0.133, 0.13, 0.]),
    ("legR", 99, [-0.133, 0.62, 0.]),
    ("kneeR", 11, [-0.133, 0.335, 0.]),
    ("footR", 12, [-0.133, 0.13, 0.]),
];
#[derive(Component)]
pub struct Part(pub usize, pub usize);
#[derive(Component)]
pub struct Gear(pub usize, pub usize);
#[derive(Component, Copy, Clone)]
pub(crate) struct ClothingItem(pub usize);
#[derive(Component)]
pub struct RigRoot;

#[derive(Component, Clone)]
pub struct ArmorFinish([Handle<StandardMaterial>; 3]);

impl ArmorFinish {
    pub fn material(&self, durability: u8) -> &Handle<StandardMaterial> {
        &self.0[durability.clamp(1, 3) as usize - 1]
    }
}

// Reuse the mesh's existing clusters of steel, trim, leather and enamel.
// Dull bronze and then iron oxide replace the polished steel as it wears.
fn armor_finishes(armor: &[Piece], mats: &mut Assets<StandardMaterial>) -> Vec<ArmorFinish> {
    let mut cache = std::collections::HashMap::new();
    armor
        .iter()
        .map(|p| {
            let color = p.name.split('_').nth(2).unwrap();
            cache
                .entry(color)
                .or_insert_with(|| {
                    let (worn, bad) = match color {
                        "394c62" => ("48413e", "341f29"),
                        "839db4" => ("98805f", "93412b"),
                        "bcd2db" => ("d4b88d", "df8251"),
                        "f2b84d" => ("c1813d", "844329"),
                        "723e2c" => ("56382c", "39212a"),
                        "de583d" => ("ad4c33", "813637"),
                        _ => ("843639", "542435"),
                    };
                    let mut tint = |hex: &str| {
                        mats.add(StandardMaterial {
                            base_color: Srgba::hex(hex).unwrap().into(),
                            perceptual_roughness: 0.98,
                            ..default()
                        })
                    };
                    ArmorFinish([tint(bad), tint(worn), p.mat.clone()])
                })
                .clone()
        })
        .collect()
}

pub fn armor_wear(
    y: Res<Yard>,
    mut armor: Query<(&Gear, &ArmorFinish, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    for (&Gear(owner, slot), finish, mut material) in &mut armor {
        let fighter = &y.f[owner];
        if !fighter.active || fighter.gear & (1 << slot) == 0 {
            continue;
        }
        let next = finish.material(fighter.durability[slot]);
        if &material.0 != next {
            material.0 = next.clone();
        }
    }
}

// Share the hero's meshes and joint pivots, with separate surface colors for the horde.
fn undead_tint<'a>(color: &str, cloth: &'a str) -> &'a str {
    match color {
        "efae79" | "e9a16a" | "e99c69" => "91ae72",
        "e88c62" | "d88150" => "607c50",
        "341e1a" => "f03a20",
        "ffebbc" => "361d24",
        "296964" | "367c70" | "3d8980" => cloth,
        "623021" | "77371e" | "804027" | "873e2a" | "8c4322" | "a1542d" | "a3562c" => "36372c",
        _ => "514439",
    }
}

// Keep leather, metal, trim and unknown Workshop swatches in their original materials.
pub(crate) fn town_undead_material(name: &str, source: &StandardMaterial) -> StandardMaterial {
    let mut mat = source.clone();
    let swatch = name.split('_').nth(2).unwrap_or_default();
    let tint = undead_tint(swatch, "773638");
    if tint != "514439" {
        mat.base_color = Srgba::hex(tint).unwrap().into();
    }
    if swatch == "341e1a" {
        mat.emissive = LinearRgba::rgb(0.95, 0.045, 0.012);
    }
    mat
}

#[test]
fn town_undead_preserve_shading_and_only_eyes_glow() {
    let src = StandardMaterial::default();
    let material = |name| town_undead_material(name, &src);
    let skin = material("villager_head_efae79_12");
    let tunic = material("villager_body_296964_1");
    let boot = material("villager_legL_743e26_44");
    assert_ne!(skin.base_color, tunic.base_color);
    assert_eq!(boot.base_color, src.base_color);
    for part in [skin, tunic, boot] {
        assert_eq!(part.emissive, src.emissive);
    }
    assert_ne!(material("villager_head_341e1a_22").emissive, src.emissive);
}

fn undead_palette(human: &[Piece], mats: &mut Assets<StandardMaterial>, cloth: &str) -> Vec<Piece> {
    let mut pieces = human.to_vec();
    for piece in &mut pieces {
        let mut m = mats.get(&piece.mat).unwrap().clone();
        let color = piece.name.split('_').nth(2).unwrap();
        let tint = undead_tint(color, cloth);
        m.base_color = Srgba::hex(tint).unwrap().into();
        piece.mat = mats.add(m);
    }
    pieces
}
// Fit the forked river branch to the former 79 cm pickup. Its mesh origin
// lies inside the thick end, 38 mm above the lowest bark.
pub(crate) fn ground_stick(twigs: &[Piece]) -> Vec<Piece> {
    let fit = Transform::from_xyz(0., 0.034, 0.).with_scale(Vec3::splat(0.89));
    twigs
        .iter()
        .cloned()
        .map(|mut part| {
            part.t = fit.mul_transform(part.t);
            part
        })
        .collect()
}

// Hash the ground position, independent of drop order, stack count and time.
pub(crate) fn stick_yaw(at: Vec3) -> f32 {
    let mut h = at.x.to_bits().rotate_left(13) ^ at.z.to_bits();
    h = (h ^ (h >> 16)).wrapping_mul(0x7feb352d);
    h = (h ^ (h >> 15)).wrapping_mul(0x846ca68b);
    (h >> 8) as f32 * (std::f32::consts::TAU / 16_777_216.)
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    macro_rules! kit {
        ($s:literal) => {
            read(
                &crate::workshop::native(
                    concat!($s, ".glb").rsplit('/').next().unwrap(),
                    include_bytes!(concat!("../../../assets/", $s, ".glb")),
                ),
                &mut meshes,
                &mut mats,
            )
        };
    }
    // Fitted limb supports still need a straight splint.
    let mut stick = kit!("models/construction/boards/boards")
        .into_iter()
        .find(|p| p.name.starts_with("boards_stick_"))
        .unwrap();
    stick.t.translation -= vec3(0.16, 0., 0.025);
    c.insert_resource(BandageKit(kit!("models/equipment/bandage/bandage"), stick));
    c.insert_resource(BloodKit(kit!("models/effects/blood/blood")));
    let human = kit!("models/characters/hero/hero");
    let armor = kit!("models/equipment/armor/armor");
    let mut clothing = [
        kit!("models/equipment/leather_vest/leather_vest"),
        kit!("models/equipment/linen_shirt/linen_shirt"),
    ];
    linen_tint(&mut clothing[1], &mut mats);
    c.insert_resource(TownArmor(armor.clone()));
    let finishes = armor_finishes(&armor, &mut mats);
    let axe = kit!("models/equipment/axe/axe");
    let sword = kit!("models/equipment/sword/sword");
    let (knife, spear) = field_blades(&sword, &axe);
    c.insert_resource(HandWeapons(axe.clone(), sword.clone(), knife, spear));
    let roll = kit!("models/equipment/bandage_roll/bandage_roll");
    let tools = kit!("models/equipment/longbow/longbow");
    let mut loot = LootKit::new(&sword, &axe, &roll, &tools, &armor);
    loot.hand_tools = hand_tools::make(&mut meshes, &mut mats);
    loot.medical = medical::make(&mut meshes, &mut mats);
    loot.stick = ground_stick(&kit!("models/terrain/river_twig/river_twig"));
    let rod_pose = Transform::from_xyz(0., 0.045, -0.8)
        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
    loot.rod = kit!("models/fishing/gear/fishing_rod/fishing_rod")
        .into_iter()
        .map(|mut part| {
            part.t = rod_pose.mul_transform(part.t);
            part
        })
        .collect();
    loot.bait = kit!("models/fishing/gear/bait/bait");
    c.insert_resource(loot);
    let undead =
        ["773638", "515370", "726338"].map(|cloth| undead_palette(&human, &mut mats, cloth));
    for who in 0..COUNT {
        let root = c
            .spawn((
                Transform::default(),
                Visibility::default(),
                Part(who, 14),
                RigRoot,
            ))
            .id();
        let mut joints = vec![];
        for (i, (name, parent, pt)) in BONES.iter().enumerate() {
            let pivot = Vec3::from(*pt);
            let local = if *parent == 99 {
                pivot
            } else {
                pivot - Vec3::from(BONES[*parent].2)
            };
            joints.push(
                c.spawn((
                    Name::new(*name),
                    ChildOf(if *parent == 99 { root } else { joints[*parent] }),
                    Transform::from_translation(local),
                    Visibility::default(),
                    Part(who, i),
                ))
                .id(),
            );
        }
        let body = if who >= 2 {
            &undead[who % undead.len()]
        } else {
            &human
        };
        for (index, p) in body.iter().chain(&armor).enumerate() {
            let v: Vec<_> = p.name.split('_').collect();
            let mut i = BONES.iter().position(|b| b.0 == v[1]).unwrap();
            let slot = if v[0] == "villager" {
                let slot = ["helmet", "chest", "legs", "boots", "gloves"]
                    .iter()
                    .position(|s| *s == v[3])
                    .unwrap();
                let n = v[4].parse::<usize>().unwrap();
                if slot == 3 || slot == 4 {
                    i += if matches!(n,25|29|48|52|37..=39|60..=62) {
                        2
                    } else {
                        1
                    };
                }
                Some(slot)
            } else {
                None
            };
            let id = p.place(&mut c, joints[i], BONES[i].2.into());
            if let Some(s) = slot {
                c.entity(id)
                    .insert((Gear(who, s), ClothingItem(6 + s), finishes[index - body.len()].clone()));
            }
            if who == 1 && (v[1] == "body" || v[1].starts_with("arm")) && slot.is_none() {
                let mut m = mats.get(&p.mat).unwrap().clone();
                let rgb = m.base_color.to_srgba();
                if rgb.green > rgb.red {
                    m.base_color = Color::srgb(rgb.green, 0.085, 0.056);
                    c.entity(id).insert(MeshMaterial3d(mats.add(m)));
                }
            }
        }
        if who < 2 {
            for (item, parts) in [(items::LEATHER_VEST, &clothing[0]), (items::LINEN_SHIRT, &clothing[1])] {
                let finishes = armor_finishes(parts, &mut mats);
                for (part, finish) in parts.iter().zip(finishes) {
                    let Some(joint) = BONES.iter().position(|b| b.0 == part.name.split('_').nth(1).unwrap_or("body")) else { continue };
                    let entity = part.place(&mut c, joints[joint], BONES[joint].2.into());
                    c.entity(entity).insert((Gear(who, 1), ClothingItem(item), finish));
                }
            }
        }
        if who >= 2 {
            continue;
        }
        for (left, joint) in [(false, 7), (true, 4)] {
            let grip = c
                .spawn((
                    HeldRoll(who, left),
                    ChildOf(joints[joint]),
                    Visibility::Hidden,
                    Transform::from_xyz(0., -0.063, 0.111)
                        .with_rotation(Quat::from_rotation_x(-0.24)),
                ))
                .id();
            for piece in &roll {
                piece.place(&mut c, grip, Vec3::ZERO);
            }
        }
        for k in 0..3 {
            let grip = c
                .spawn((
                    Transform::from_xyz(0., -0.07, 0.011),
                    Visibility::default(),
                    ChildOf(joints[if k == 1 { 4 } else { 7 }]),
                    Gear(who, 5 + k),
                    Part(who, 15 + k),
                ))
                .id();
            let rot = match k {
                1 => Quat::from_rotation_z(-FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2),
                2 => Quat::from_rotation_x(FRAC_PI_2),
                _ => Quat::IDENTITY,
            };
            let holder = c
                .spawn((
                    Transform::from_rotation(rot),
                    Visibility::default(),
                    ChildOf(grip),
                ))
                .id();
            let offset = [Vec3::ZERO, vec3(1., 0.047, -0.697), vec3(0., 0.055, -0.21)][k];
            if k == 1 {
                for side in [-1., 1.] {
                    let strand = c
                        .spawn((
                            archery::Strand(who, side),
                            Visibility::default(),
                            Transform::default(),
                            ChildOf(holder),
                        ))
                        .id();
                    tools
                        .iter()
                        .find(|p| p.name == "bow_ffe2bf_27")
                        .unwrap()
                        .place(&mut c, strand, offset + vec3(0., 0.004, 0.387));
                }
                let arrow = c
                    .spawn((
                        archery::Arrow(who),
                        Visibility::default(),
                        Transform::default(),
                        ChildOf(holder),
                    ))
                    .id();
                if who == 0 {
                    c.insert_resource(ArrowKit(
                        tools
                            .iter()
                            .filter(|p| {
                                p.name.starts_with("bow_")
                                    && p.name.split('_').last().unwrap().parse::<usize>().unwrap()
                                        >= 37
                            })
                            .cloned()
                            .collect(),
                        offset + vec3(0., 0.069, 0.627),
                    ));
                }
                let flying = {
                    Some(
                        c.spawn((
                            archery::Flying(who),
                            Visibility::Hidden,
                            Transform::default(),
                        ))
                        .id(),
                    )
                };
                for p in &tools {
                    if p.name.starts_with("bow_")
                        && p.name.split('_').last().unwrap().parse::<usize>().unwrap() >= 37
                    {
                        let origin = offset + vec3(0., 0.069, 0.627);
                        p.place(&mut c, arrow, origin);
                        if let Some(e) = flying {
                            p.place(&mut c, e, origin);
                        }
                    }
                }
            }
            for p in if k == 0 { &axe } else { &tools } {
                if k == 0 || p.name.starts_with(if k == 1 { "bow_" } else { "hoe_" }) {
                    let n = p.name.split('_').last().unwrap().parse::<usize>().unwrap();
                    if k == 1 && (n == 27 || n >= 37) {
                        continue;
                    }
                    p.place(&mut c, holder, offset);
                }
            }
        }
    }
    let ground = kit!("models/construction/earthblock/earthblock");
    let img = Image::from_buffer(
        include_bytes!("../../../assets/textures/grass.png"),
        bevy::image::ImageType::Extension("png"),
        bevy::image::CompressedImageFormats::NONE,
        true,
        bevy::image::ImageSampler::nearest(),
        RenderAssetUsages::default(),
    )
    .unwrap();
    c.queue(move |w: &mut World| {
        let tex = w.resource_mut::<Assets<Image>>().add(img);
        let grass = w
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color_texture: Some(tex),
                perceptual_roughness: 1.,
                ..default()
            });
        for x in -5..=5 {
            for z in -5..=5 {
                w.spawn((
                    Mesh3d(ground[0].m.clone()),
                    MeshMaterial3d(grass.clone()),
                    Transform::from_xyz(x as f32 * 5., -0.2, z as f32 * 5.)
                        .with_scale(vec3(5., 0.2, 5.)),
                ));
            }
        }
    });
    let palisade = kit!("models/construction/palisade/palisade");
    c.insert_resource(Palisade(
        palisade.clone(),
        [
            Color::srgba(0.3, 1., 0.67, 0.45),
            Color::srgba(1., 0.24, 0.15, 0.38),
        ]
        .map(|base_color| {
            mats.add(StandardMaterial {
                base_color,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })
        }),
    ));
    let scenery = [kit!("models/terrain/forestkit/forestkit"), palisade].concat();
    let variants = meadow(&mut meshes, &mut mats);
    let mut stamp = |name: &str, x: f32, z: f32, yaw: f32, size: f32| {
        let e = c
            .spawn((
                Transform::from_xyz(x, 0., z)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(size)),
                Visibility::default(),
            ))
            .id();
        if matches!(name, "braced" | "stakes" | "fortgate") {
            c.entity(e).insert(Fence);
        }
        if name == "crate" {
            c.entity(e).insert(inventory::Crate(x));
        }
        let pieces = if matches!(name, "flowers" | "rock") {
            let seed = crate::town_land::scatter(x.floor() as i32, z.floor() as i32);
            &variants[&format!("{name}{}", seed % 10)]
        } else {
            &scenery
        };
        for p in pieces {
            if p.name.starts_with(name) {
                let piece = p.place(&mut c, e, Vec3::ZERO);
                if matches!(
                    name,
                    "fir" | "maple" | "rock" | "crate" | "braced" | "stakes" | "fortgate"
                ) {
                    c.entity(piece).insert(Solid);
                }
            }
        }
    };
    for i in -9i32..=9 {
        let x = i as f32;
        if i.abs() > 1 {
            stamp(if i % 4 == 0 { "braced" } else { "stakes" }, x, -8., 0., 1.);
        }
        for sign in [-1., 1.] {
            stamp(
                if i % 3 == 0 { "maple" } else { "fir" },
                x * 1.8,
                sign * (14.5 + (x * 5.).sin()),
                x,
                1.2,
            );
            stamp("fir", sign * (15.5 + x.cos()), x * 1.6, x, 1.1);
        }
    }
    stamp("fortgate", 0., -8., 0., 1.);
    for i in 0..48 {
        let a = i as f32 * 2.4;
        let r = 7.6 + (i % 7) as f32 * 0.43;
        stamp(
            if i % 3 == 0 { "rock" } else { "flowers" },
            a.cos() * r * 1.28,
            a.sin() * r,
            a,
            0.8 + (a.sin() * 0.31),
        );
    }
    for x in [-5., 4.5, 5.45] {
        stamp("crate", x, -6.7, x * 0.05, 1.);
    }
    c.spawn((
        crate::editor::SkyLight,
        bevy::render::view::RenderLayers::from_layers(&[0, 26]),
        DirectionalLight {
            illuminance: 12500.,
            shadows_enabled: true,
            color: Color::srgb(1., 0.91, 0.78),
            ..default()
        },
        bevy::pbr::CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 35.,
            ..default()
        }
        .build(),
        Transform::from_xyz(-4., 8., 4.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    c.insert_resource(AmbientLight {
        brightness: 460.,
        color: Color::srgb(0.91, 0.94, 1.),
        ..default()
    });
    c.spawn((
        Camera3d::default(),
        crate::editor::SightCamera,
        bevy::core_pipeline::prepass::DepthPrepass,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: bevy::render::camera::ScalingMode::FixedVertical {
                viewport_height: 6.,
            },
            ..OrthographicProjection::default_3d()
        }),
        bevy::core_pipeline::tonemapping::Tonemapping::TonyMcMapface,
        Transform::from_xyz(0., 7., 11.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

#[derive(Resource)]
pub struct Palisade(Vec<Piece>, [Handle<StandardMaterial>; 2]);
impl Palisade {
    pub fn place(
        &self,
        c: &mut Commands,
        parent: Entity,
        kind: usize,
        valid_preview: Option<bool>,
    ) {
        let name = ["stakes", "braced", "fortgate"][kind];
        for p in self.0.iter().filter(|p| p.name.starts_with(name)) {
            let id = p.place(c, parent, Vec3::ZERO);
            if let Some(valid) = valid_preview {
                c.entity(id).insert((
                    MeshMaterial3d(self.1[(!valid) as usize].clone()),
                    bevy::pbr::NotShadowCaster,
                ));
            } else {
                c.entity(id).insert(Solid);
            }
        }
    }
}
#[derive(Component)]
pub struct Fence;
#[derive(Component)]
pub struct Solid;
pub fn cutaway(y: Res<Yard>, mut walls: Query<(&Transform, &mut Visibility), With<Fence>>) {
    let front = Quat::from_rotation_y(y.orbit) * Vec3::Z;
    for (t, mut vis) in &mut walls {
        let d = t.translation - y.f[0].p;
        let depth = d.dot(front);
        vis.set_if_neq(
            if depth > 0. && depth < 6. && d.cross(front).length_squared() < 9. {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
        );
    }
}

#[derive(Resource)]
pub struct ArrowKit(Vec<Piece>, Vec3);
impl ArrowKit {
    pub fn place(&self, c: &mut Commands, e: Entity) {
        for p in &self.0 {
            if p.name.ends_with("_38") || p.name.ends_with("_39") {
                continue;
            }
            p.place(c, e, self.1);
        }
    }
}

#[derive(Resource)]
pub struct BloodKit(Vec<Piece>);
#[cfg(test)]
#[test]
fn corpse_pools_track_bodies_and_survive_drop_expiration() {
    let mut t = town::Town {
        map: town::Map::blank(32),
        active: true,
        ..default()
    };
    let mut o = town::Object::at("Villager", 0, 0, 0);
    let mut p = town_colony::Person::new(&t.map, &o, 0);
    p.position = vec3(1., 3., 2.);
    p.heading = 0.;
    o.person = Some(Box::new(p));
    let b = town_health::Bone {
        key: town_health::key(&o),
        part: 0,
    };
    assert!(town_health::melee_hit(&mut o, b, Vec3::ZERO, 110.));
    t.map.objects.push(o);
    town_fauna::tick(&mut t.map, 0.01);
    town_harvest::fallen(&mut t.map, 0);
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(50));
    let mut app = App::new();
    app.insert_resource(time)
        .insert_resource(t)
        .init_resource::<Yard>()
        .insert_resource(BloodKit(read(
            include_bytes!("../../../assets/models/effects/blood/blood.glb"),
            &mut Assets::default(),
            &mut Assets::default(),
        )))
        .add_systems(Update, health::corpse_pools);
    app.update();
    let mut q = app
        .world_mut()
        .query_filtered::<&Transform, With<health::CorpsePool>>();
    assert_eq!(q.iter(app.world()).count(), 2);
    assert!(q.iter(app.world()).all(|tr| tr.scale.x < 0.4));
    for _ in 0..930 {
        app.update();
    }
    assert_eq!(q.iter(app.world()).count(), 2);
    let tr = q
        .iter(app.world())
        .find(|tr| tr.translation.y > 2.)
        .unwrap();
    assert!((tr.translation - vec3(1., 3.005, 1.17)).length() < 0.001 && tr.scale.x > 1.4);
    app.world_mut()
        .resource_mut::<town::Town>()
        .map
        .debris
        .clear();
    app.update();
    assert_eq!(q.iter(app.world()).count(), 1);
    app.world_mut().resource_mut::<town::Town>().active = false;
    {
        let mut y = app.world_mut().resource_mut::<Yard>();
        y.f[2].active = true;
        y.f[2].hp = 0;
    }
    app.update();
    assert_eq!(q.iter(app.world()).count(), 1);
    assert!(q.single(app.world()).unwrap().translation.y < 0.01);
    app.world_mut().resource_mut::<Yard>().f[2].hp = 52;
    app.update();
    assert_eq!(q.iter(app.world()).count(), 0);
}
#[test]
#[cfg(test)]
fn town_blood_pools_on_raised_ground_and_merges() {
    let mut app = App::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(50));
    let blood = BloodKit(read(
        include_bytes!("../../../assets/models/effects/blood/blood.glb"),
        &mut Assets::default(),
        &mut Assets::default(),
    ));
    for name in ["drop", "pool"] {
        assert!(blood.0.iter().any(|p| p.name.starts_with(name)));
    }
    app.insert_resource(blood)
        .insert_resource(time)
        .init_resource::<Yard>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(town::Town {
            active: true,
            ..default()
        })
        .add_systems(
            Update,
            (
                |mut c: Commands, blood: Res<BloodKit>, mut frame: Local<u32>| {
                    if *frame == 0 || *frame == 12 {
                        health::drip(&mut c, &blood, Vec3::Y * 4., Some(3.), 1.);
                    }
                    *frame += 1;
                },
                health::particles,
            )
                .chain(),
        );
    for _ in 0..33 {
        app.update();
    }
    let world = app.world_mut();
    let mut q = world.query_filtered::<&Transform, (With<health::Pool>, With<town::TownRoot>)>();
    let tr = q.single(world).unwrap();
    assert!((tr.translation.y - 3.004).abs() < 0.001);
    assert!(tr.scale.x > 0.13);
}
#[cfg(test)]
#[test]
fn medical_pickup_models_cover_every_new_item() {
    let mut kit = LootKit::default();
    let models = medical::make(&mut Assets::default(), &mut Assets::default());
    kit.medical = models;
    for item in inventory::HERB_SEED..=inventory::PROSTHETIC {
        let parts = kit.medical_model(item).expect("medical pickup model");
        assert!(!parts.is_empty());
        assert!(parts.iter().all(|part| part.name == items::NAMES[item]));
    }
}
impl BloodKit {
    pub fn place(&self, c: &mut Commands, e: Entity, name: &str) {
        for p in &self.0 {
            if p.name.starts_with(name) {
                p.place(
                    c,
                    e,
                    if name == "drop" {
                        Vec3::X * 2.
                    } else {
                        Vec3::ZERO
                    },
                );
            }
        }
    }
}

#[derive(Resource)]
pub struct BandageKit(Vec<Piece>, Piece);
impl BandageKit {
    pub fn place(&self, c: &mut Commands, id: Entity, w: &health::Bleed) {
        c.entity(id).insert((
            ChildOf(w.bone),
            Visibility::default(),
            Transform::from_translation(w.at + w.normal * 0.002)
                .with_rotation(Quat::from_rotation_arc(Vec3::Z, w.normal)),
        ));
        if w.kind == town_health::Injury::Fracture {
            // Keep support parallel to the bone and reuse the dressing at both ends.
            let short = matches!(w.joint, 4 | 7 | 10 | 13);
            let length = if short { 0.16 } else { 0.32 };
            let axis = Quat::from_rotation_arc(Vec3::Z, w.normal).inverse() * Vec3::Y;
            let rotation = Quat::from_rotation_arc(Vec3::Z, axis);
            let brace = c
                .spawn((
                    ChildOf(id),
                    Transform::from_translation(Vec3::Z * 0.014)
                        .with_rotation(rotation)
                        .with_scale(vec3(0.5, 0.45, length / 0.79)),
                    Visibility::Inherited,
                ))
                .id();
            self.1.place(c, brace, Vec3::Y * 0.046);
            for side in [-1., 1.] {
                let tie = c
                    .spawn((
                        ChildOf(id),
                        Transform::from_translation(axis * side * length * 0.28 + Vec3::Z * 0.03)
                            .with_scale(Vec3::splat(0.68)),
                        Visibility::Inherited,
                    ))
                    .id();
                for part in &self.0 {
                    part.place(c, tie, Vec3::ZERO);
                }
            }
        } else {
            for part in &self.0 {
                part.place(c, id, Vec3::ZERO);
            }
        }
    }
}

#[derive(Component)]
pub struct HeldRoll(pub usize, pub bool);

// Cache the ground poses once, sharing mesh and material handles with held gear.
#[derive(Resource)]
pub(crate) struct HandWeapons(
    pub Vec<Piece>,
    pub Vec<Piece>,
    pub Vec<Piece>,
    pub Vec<Piece>,
);

// Build both silhouettes about the palm, before the ground pose rotates the shaft.
fn field_blades(sword: &[Piece], axe: &[Piece]) -> (Vec<Piece>, Vec<Piece>) {
    let mut knife = Vec::new();
    let mut spear = Vec::new();
    for p in sword {
        let part = p.name.split('_').nth(1).unwrap_or("");
        let blade = matches!(part, "edge" | "steel" | "fuller");
        let mut k = p.clone();
        if blade {
            k.t.scale *= vec3(0.64, 0.36, 0.68);
            k.t.translation.y += 0.06;
            let mut tip = k.clone();
            tip.t.translation.y += 1.00;
            spear.push(tip);
        } else {
            if part == "jewel" {
                continue;
            }
            k.t.scale *= vec3(0.8, 0.68, if part == "guard" { 0.36 } else { 0.75 });
            k.t.translation.y *= 0.68;
        }
        knife.push(k);
    }
    if let Some(p) = axe.iter().find(|p| p.name.ends_with("_0")) {
        let mut haft = p.clone();
        haft.t.scale *= vec3(0.78, 1.95, 0.78);
        haft.t.translation.y -= 0.27;
        spear.push(haft);
    }
    if let Some(p) = sword.iter().find(|p| p.name.contains("_wrap_")) {
        for y in [-0.51, -0.13, 0.11, 1.01, 1.055, 1.10] {
            let mut ring = p.clone();
            ring.t.translation.y = y - 0.088;
            spear.push(ring);
        }
    }
    (knife, spear)
}
#[derive(Resource)]
#[cfg_attr(test, derive(Default))]
pub struct LootKit {
    pub(crate) hand_tools: [Vec<Piece>; 9],
    stick: Vec<Piece>,
    sword: Vec<Piece>,
    knife: Vec<Piece>,
    spear: Vec<Piece>,
    axe: Vec<Piece>,
    bow: Vec<Piece>,
    roll: Vec<Piece>,
    arrows: Vec<Piece>,
    armor: [Vec<Piece>; 5],
    clothing: [Vec<Piece>; 2],
    staff: Vec<Piece>,
    rod: Vec<Piece>,
    bait: Vec<Piece>,
    medical: [Vec<Piece>; 9],
}

impl LootKit {
    pub(crate) fn preview_bow(tools: &[Piece]) -> Vec<Piece> {
        Self::new(&[], &[], &[], tools, &[]).bow
    }

    fn new(
        sword: &[Piece],
        axe: &[Piece],
        roll: &[Piece],
        tools: &[Piece],
        armor: &[Piece],
    ) -> Self {
        fn pose(p: &Piece, offset: Vec3, t: Transform) -> Piece {
            let mut part = p.clone();
            part.t.translation -= offset;
            part.t = t.mul_transform(part.t);
            part
        }
        let axe_pose = Transform::from_rotation(
            Quat::from_rotation_y(-0.65) * Quat::from_rotation_z(-FRAC_PI_2),
        );
        let roll_pose =
            Transform::from_rotation(Quat::from_rotation_y(-0.55)).with_scale(Vec3::splat(1.35));
        let (knife, spear) = field_blades(sword, axe);
        let mut kit = Self {
            hand_tools: default(),
            stick: Vec::new(),
            sword: sword
                .iter()
                .map(|p| pose(p, vec3(0.062, 0.40, 0.), axe_pose))
                .collect(),
            knife: knife
                .iter()
                .map(|p| pose(p, vec3(0.042, 0.14, 0.), axe_pose))
                .collect(),
            spear: spear
                .iter()
                .map(|p| pose(p, vec3(0.045, 0.40, 0.), axe_pose))
                .collect(),
            axe: axe
                .iter()
                .map(|p| pose(p, vec3(0.063, 0.2835, 0.1025), axe_pose))
                .collect(),
            roll: roll
                .iter()
                .map(|p| pose(p, vec3(0., -0.07455, 0.0097), roll_pose))
                .collect(),
            bow: Vec::new(),
            arrows: Vec::new(),
            // Bottom centers in the Sculta character's rest pose.
            staff: Vec::new(),
            rod: Vec::new(),
            bait: Vec::new(),
            medical: default(),
            clothing: default(),
            armor: [
                ("helmet", 1.301, 0.001),
                ("chest", 0.811, 0.0285),
                ("legs", 0.336, 0.0245),
                ("boots", 0.029, 0.051),
                ("gloves", 0.535, 0.002),
            ]
            .map(|(slot, y, z)| {
                let t = Transform::from_rotation(Quat::from_rotation_y(-0.45));
                armor
                    .iter()
                    .filter(|p| p.name.split('_').nth(3) == Some(slot))
                    .map(|p| {
                        // Bring the two gauntlets together when off the character.
                        let x = match slot {
                            "gloves" if p.name.contains("_armL_") => 0.19,
                            "gloves" => -0.19,
                            _ => 0.,
                        };
                        pose(p, vec3(x, y, z), t)
                    })
                    .collect()
            }),
        };
        let bow_pose = Transform::from_rotation(Quat::from_rotation_y(-0.4));
        let bow_center = vec3(1., 0., -0.598);
        for p in tools.iter().filter(|p| p.name.starts_with("bow_")) {
            let index: usize = p.name.rsplit('_').next().unwrap().parse().unwrap();
            match index {
                // Extend the original string to the resting longbow tips.
                27 => {
                    let mut string = bow_pose.with_scale(vec3(1.65, 1., 1.));
                    string.translation =
                        bow_pose.rotation * (vec3(1., 0.051, -0.47254) - bow_center);
                    kit.bow.push(pose(p, vec3(1., 0.051, -0.31), string));
                }
                37.. => {
                    for side in [-1.0_f32, 0., 1.] {
                        let yaw = Quat::from_rotation_y(-0.55);
                        let shift = yaw * vec3(side * 0.112, 0.056 * (1. - side.abs()), 0.);
                        let t = Transform::from_translation(shift)
                            .with_rotation(yaw * Quat::from_rotation_y(-side * 0.145));
                        kit.arrows.push(pose(p, vec3(1., 0.0955, -0.5065), t));
                    }
                }
                _ => kit.bow.push(pose(p, bow_center, bow_pose)),
            }
        }
        kit
    }

    pub(crate) fn fill_clothing(&mut self, models: &HashMap<String, Vec<Piece>>) {
        self.clothing = ["hearth/leather vest", "hearth/linen shirt"].map(|key| {
            models[key].iter().map(|source| {
                let mut part = source.clone();
                part.t.translation = (part.t.translation - vec3(0., 0.6075, 0.)) * 0.38;
                part.t.scale *= 0.38;
                part
            }).collect()
        });
    }

    pub(crate) fn fill_staff(&mut self, parts: &[Piece]) {
        let origin = vec3(-0.46, -0.12, 0.80);
        let pose =
            Transform::from_rotation(Quat::from_rotation_x(-0.55) * Quat::from_rotation_y(-0.4));
        self.staff = parts
            .iter()
            .filter(|p| p.name.split('_').nth(1) == Some("staff"))
            .map(|p| {
                let mut part = p.clone();
                part.t.translation -= origin;
                part.t = pose.mul_transform(part.t);
                part
            })
            .collect();
    }

    pub fn spawn_loot(&self, c: &mut Commands, id: Entity, item: usize) {
        if (inventory::HAMMER..=inventory::BASKET).contains(&item) {
            let pose = if item == inventory::BASKET {
                Transform::from_xyz(0., 0.41, 0.)
            } else {
                Transform::from_xyz(-0.18, 0.063, 0.)
                    .with_rotation(Quat::from_rotation_y(-0.53) * Quat::from_rotation_z(-FRAC_PI_2))
            };
            let root = c.spawn((ChildOf(id), pose, Visibility::Inherited)).id();
            for part in &self.hand_tools[item - inventory::HAMMER] {
                part.place(c, root, Vec3::ZERO);
            }
            return;
        }
        if let Some(parts) = self.medical_model(item) {
            for p in parts {
                p.place(c, id, Vec3::ZERO);
            }
            return;
        }
        let parts = match item {
            items::LEATHER_VEST => &self.clothing[0],
            items::LINEN_SHIRT => &self.clothing[1],
            inventory::STICK => &self.stick,
            inventory::SWORD => &self.sword,
            inventory::AXE => &self.axe,
            inventory::KNIFE => &self.knife,
            inventory::SPEAR => &self.spear,
            1 => &self.bow,
            4 | inventory::RATION => &self.roll,
            5 => &self.arrows,
            6..=10 => &self.armor[item - 6],
            inventory::STAFF => &self.staff,
            inventory::ROD => &self.rod,
            inventory::BAIT => &self.bait,
            _ => return,
        };
        for p in parts {
            p.place(c, id, Vec3::ZERO);
        }
    }
    fn medical_model(&self, item: usize) -> Option<&[Piece]> {
        self.medical
            .get(item.checked_sub(inventory::HERB_SEED)?)
            .map(Vec::as_slice)
            .filter(|parts| !parts.is_empty())
    }
}

pub(crate) fn linen_tint(parts: &mut [Piece], mats: &mut Assets<StandardMaterial>) {
    let mut cache = std::collections::HashMap::new();
    for part in parts.iter_mut().filter(|part| part.name.contains("PineDoublet")) {
        let hex = match part.name.split('_').nth(2).unwrap_or_default() {
            "255a43" | "394c62" => "d7c6a2",
            "97bd6e" | "839db4" => "eee3c9",
            "16342a" | "723e2c" => "8f7c5d",
            "efb955" | "f2b84d" => "b9a47d",
            _ => continue,
        };
        part.mat = cache.entry(hex).or_insert_with(|| mats.add(StandardMaterial {
            base_color: Srgba::hex(hex).unwrap().into(),
            perceptual_roughness: 0.96,
            ..default()
        })).clone();
    }
}

#[derive(Resource)]
pub(crate) struct TownArmor(pub Vec<Piece>);
