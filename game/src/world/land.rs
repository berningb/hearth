#[path = "land/birds.rs"]
pub(crate) mod birds;
#[path = "../entities/wildlife/art/brush_fall.rs"]
pub(crate) mod brush_fall;
#[path = "land/grain.rs"]
mod grain;
#[path = "../entities/wildlife/art/residents.rs"]
pub(crate) mod residents;
#[path = "land/shedding.rs"]
mod shedding;
#[derive(Component)]
pub(crate) struct CreatureRoot(pub town_health::Key, pub f32);
impl CreatureRoot {
    pub(crate) fn object<'a>(&self, map: &'a Map) -> Option<&'a Object> {
        map.objects
            .iter()
            .find(|o| town_health::key(o) == self.0 && crate::town_fauna::creature(o))
    }
}
#[path = "land/craft_fixtures.rs"]
mod craft_fixtures;
#[path = "land/fence.rs"]
pub(crate) mod fence;
#[path = "../combat/palisade.rs"]
pub(crate) mod palisade;
use crate::town_health::{self, Bone};
use crate::{
    art::{self, Piece},
    town::{self, Map, Object, Town, TownRoot},
};
use bevy::{math::Affine2, prelude::*, render::render_asset::RenderAssetUsages};
pub(crate) use craft_fixtures::collider as craft_fixture_collider;
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

pub static PROPS: crate::vault::Live<Vec<&str>> = crate::vault::Live::new(|| {
    let mut props = vec![
        "Fir",
        "Maple",
        "Pine",
        "Tree",
        "Bush",
        "Flowers",
        "Rock",
        "Sedge",
        "Lily",
        "Bridge",
        "Well",
        "Crate",
        "Fence",
        "Fence Gate",
        "Lamp",
        "Bench",
        "Table",
        "Chair",
        "Bed", "Hospital bed",
        "Desk",
        "Shelf",
        "Sofa",
        "Counter",
        "Stove",
        "Rug",
        "Plant",
        "Vase",
        "Bowl",
        "Mug",
        "Chest",
        "Lantern",
        "Hare",
        "Squirrel",
        "Wood",
        "Grain",
        "Cotton", "Healwort",
        "Stakes",
        "Palisade",
        "Gate",
        "Stairs",
        "Ladder",
        "Villager",
        "Studio 1",
        "Studio 2",
        "Studio 3",
        "Studio 4",
        "Cabinet",
        "Closet",
        "Outhouse",
        "Grain Grinder",
        "Fireplace",
        "Firepit",
        "Crafting Bench",
        "Spinner", "Tanning Rack",
        "Sawbench",
        "Butcher Table",
        "Bird feeder",
        "Scarecrow",
        "Seed basket",
        "Stool",
        "Crib",
        "Bathtub",
        "Feeding trough",
        "Water trough",
        "Weapon rack",
        "Armor stand",
        "Forge",
        "Anvil",
        "Fermentation barrel",
        "Medicine cabinet",
        "Herbalist table",
        "Training dummy",
        "Altar",
        "Instrument",
        "Throne",
        "Banner",
        "Artwork",
        "Games table",
        "Bar counter",
        "Stonecutting bench",
        "Fine workbench",
        "Water barrel",
        "Water Bucket",
        "Large table",
        "Locked chest",
        "Door bar",
        "Animal bed",
        "Nesting box",
        "Prison Bars",
    ];
    props.extend(
        crate::town_species::PROFILES
            .iter()
            .filter(|profile| profile.embedded_model.is_some())
            .map(|profile| profile.placement_key),
    );
    props.extend(
        crate::workshop::LIBRARY
            .snapshot()
            .iter()
            .map(|(key, _)| crate::vault::intern(key))
            .filter(|key| {
                !crate::town_species::for_placement(key).is_some_and(|p| p.embedded_model.is_some())
            }),
    );
    props.extend(crate::town_harvest::BUSH_KINDS);
    props.push(crate::town_harvest::APPLE_TREE);
    props
});

use hearth_materials::{Bed, Lake, Ripples, Sediment};
impl Landscape {
    pub(crate) fn crates(&self) -> &[Piece] {
        &self.models["crate"]
    }
}
#[derive(Component)]
struct Crop(CropKey);

// Contents change without a navigation rebuild. Track the physical anchor
// so water levels follow relocation and floor changes independently.
#[derive(Component)]
struct BucketSurface {
    at: IVec2,
    level: i32,
    mine: Option<i32>,
}

fn bucket_levels(
    town: Res<town::Town>,
    mut buckets: Query<(&BucketSurface, &mut Transform, &mut Visibility)>,
) {
    for (key, mut surface, mut visible) in &mut buckets {
        let amount = town.map.objects.iter().find(|o| o.kind == "Water Bucket"
            && o.pos() == key.at && o.level == key.level && o.mine_floor == key.mine)
            .map_or(0, |o| o.bucket_water.min(crate::town::BUCKET_CAPACITY));
        let fraction = f32::from(amount) / f32::from(crate::town::BUCKET_CAPACITY);
        surface.translation.y = 0.05 + 0.33 * fraction;
        *visible = if amount == 0 { Visibility::Hidden } else { Visibility::Inherited };
    }
}

/// Pivot for the outhouse leaf and latch. The settlement visit drives `open`.
#[derive(Component)]
pub(crate) struct OuthouseDoor {
    pub(crate) at: IVec2,
}

pub(crate) fn outhouse_doors(
    town: Res<town::Town>,
    mut doors: Query<(&OuthouseDoor, &mut Transform)>,
) {
    for (door, mut transform) in &mut doors {
        let open = crate::town_colony::privy_door(&town.map, door.at).clamp(0., 1.);
        transform.rotation = Quat::from_rotation_y(-open * 1.92);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct CropKey(i32, i32, i32, [bool; 2], u64, Option<i32>);

impl From<&Object> for CropKey {
    fn from(o: &Object) -> Self {
        Self(o.x, o.z, o.level, o.half, o.group, o.mine_floor)
    }
}

use crate::town_harvest::Fruit;

#[derive(Component)]
struct BushFruit {
    key: (IVec2, i32, u64),
    visible: Fruit,
    variety: usize,
    clusters: Option<Entity>,
}

pub(crate) fn berry_clusters(stage: Fruit) -> [Transform; 6] {
    let size = match stage {
        Fruit::Bare => 0.,
        Fruit::Small => 0.69,
        Fruit::Growing => 0.94,
        Fruit::Ripe => 1.36,
    };
    // Just below measured kit.glb leaf surfaces, so even small fruit stays attached.
    [
        (-0.53, 0.644, 0.13),
        (0.52, 0.64, -0.15),
        (0.20, 0.74, 0.08),
        (-0.18, 0.727, -0.16),
        (-0.22, 0.44, 0.32),
        (0.29, 0.478, -0.33),
    ]
    .map(|(x, y, z)| {
        Transform::from_xyz(x, y, z)
            .with_rotation(Quat::from_rotation_y(x * 1.3))
            .with_scale(Vec3::splat(size))
    })
}

pub(crate) fn berry_parts(
    stage: Fruit,
    source: &[Piece],
    mats: &mut Assets<StandardMaterial>,
) -> Vec<Piece> {
    let mut parts = source.to_vec();
    for p in &mut parts {
        let colors = match stage {
            Fruit::Small => [0xc7da69, 0xe3ef88, 0xa3c756],
            Fruit::Growing => [0xef8b64, 0xffaf79, 0xdf6750],
            _ => break,
        };
        let Some(i) = ["9d193b", "ee3140", "ff5946"]
            .iter()
            .position(|c| p.name.contains(*c))
        else {
            continue;
        };
        let rgb = colors[i] as u32;
        p.mat = mats.add(StandardMaterial {
            base_color: Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
            perceptual_roughness: 0.85,
            ..default()
        });
    }
    parts
}

pub(crate) fn apple_clusters(stage: Fruit) -> [Transform; 12] {
    let size = match stage {
        Fruit::Bare => 0.,
        Fruit::Small => 0.94,
        Fruit::Growing => 1.53,
        Fruit::Ripe => 2.1,
    };
    [
        (0., 1.72, 1.02),
        (0.88, 2.12, 0.75),
        (1.13, 1.94, 0.),
        (0.78, 2.53, -0.84),
        (-0.12, 1.83, -1.06),
        (-0.90, 2.28, -0.73),
        (-1.38, 2.03, 0.45),
        (-0.85, 2.58, 1.16),
        (0.64, 3.12, 0.95),
        (1.22, 3.24, 0.16),
        (-0.59, 3.12, -0.58),
        (0.49, 3.05, -0.79),
    ]
    .map(|(x, y, z)| {
        Transform::from_xyz(x, y - 0.066 * size, z)
            .with_rotation(Quat::from_rotation_y(x * 3.1))
            .with_scale(Vec3::splat(size))
    })
}

pub(crate) fn apple_parts(
    stage: Fruit,
    source: &[Piece],
    mats: &mut Assets<StandardMaterial>,
) -> Vec<Piece> {
    let mut parts = source.to_vec();
    for p in &mut parts {
        let Some(n @ 1..=9) = p.name.rsplit('_').next().and_then(|v| v.parse::<u8>().ok()) else {
            continue;
        };
        let light = n as f32 / 10.;
        let color = match stage {
            Fruit::Small => Color::srgb(0.65 + 0.31 * light, 0.8 + 0.2 * light, 0.21),
            Fruit::Growing => Color::srgb(1., 0.48 + 0.32 * light, 0.16),
            _ => break,
        };
        p.mat = mats.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.8,
            ..default()
        });
    }
    parts
}

fn berry_growth(
    mut c: Commands,
    town: Res<Town>,
    land: Res<Landscape>,
    mut bushes: Query<(Entity, &mut BushFruit)>,
) {
    if !town.active || bushes.is_empty() {
        return;
    }
    let stages: HashMap<_, _> = town
        .map
        .objects
        .iter()
        .filter(|o| crate::town_harvest::fruit_plant(&o.kind))
        .map(|o| {
            (
                ((o.center().xz() * 2.).as_ivec2(), o.level, o.group),
                crate::town_harvest::fruit(o),
            )
        })
        .collect();
    for (root, mut bush) in &mut bushes {
        let stage = stages.get(&bush.key).copied().unwrap_or_default();
        if stage == bush.visible {
            continue;
        }
        bush.visible = stage;
        if let Some(old) = bush.clusters.take() {
            c.entity(old).try_despawn();
        }
        let key = match stage {
            Fruit::Bare => continue,
            Fruit::Small if bush.variety == crate::inventory::APPLE => "apple_small",
            Fruit::Growing if bush.variety == crate::inventory::APPLE => "apple_growing",
            Fruit::Ripe if bush.variety == crate::inventory::APPLE => "apple_ripe",
            Fruit::Small => "berry_small",
            Fruit::Growing => "berry_growing",
            Fruit::Ripe => match bush.variety {
                crate::inventory::BLUEBERRIES => "berry_blue",
                crate::inventory::BLACKBERRIES => "berry_black",
                _ => "berry_ripe",
            },
        };
        let parent = c
            .spawn((Transform::IDENTITY, Visibility::Inherited, ChildOf(root)))
            .id();
        bush.clusters = Some(parent);
        let points = if bush.variety == crate::inventory::APPLE {
            apple_clusters(stage).to_vec()
        } else {
            berry_clusters(stage).to_vec()
        };
        for at in points {
            let cluster = c.spawn((at, Visibility::Inherited, ChildOf(parent))).id();
            for p in &land.models[key] {
                p.place(&mut c, cluster, Vec3::ZERO);
            }
        }
    }
}

fn crop_growth(
    town: Res<Town>,
    land: Res<Landscape>,
    mut crops: Query<(&Crop, &mut Mesh3d, &mut Visibility)>,
) {
    if !town.active || crops.is_empty() {
        return;
    }
    let growth: HashMap<_, _> = town
        .map
        .objects
        .iter()
        .filter(|o| crate::settlement::is_crop(&o.kind))
        .map(|o| {
            (
                CropKey::from(o),
                (o.work_order.unwrap_or(1.), if o.kind=="Healwort"{2}else{u8::from(o.kind=="Cotton")}),
            )
        })
        .collect();
    for (crop, mut mesh, mut visibility) in &mut crops {
        if let Some(&(stage, cotton)) = growth.get(&crop.0) {
            let grown = land.grain.mesh(stage, cotton);
            if &mesh.0 != grown {
                mesh.0 = grown.clone();
            }
            visibility.set_if_neq(grain::crop_visibility(stage));
        }
    }
}
#[path = "land/outline.rs"]
mod outline;
pub fn install(app: &mut App) {
    app.add_systems(Update, outline::update.after(villagers));
    app.add_systems(
        Update,
        saw_motion.after(render).after(crate::town_colony::tick),
    );
    app.add_systems(Update, (outhouse_doors, bucket_levels).after(crate::town_colony::tick));
    hearth_materials::install_water(app);
    crate::town_colony::install(app);
    crate::town_fish::install(app);
    app.add_systems(
        PostUpdate,
        wildlife_visibility.before(bevy::render::view::VisibilitySystems::VisibilityPropagate),
    );
    app.add_systems(
        Update,
        (
            dress
                .after(render)
                .after(crate::town_colony::tick)
                .before(villagers),
            sway_kelp,
        ),
    );
    app.add_systems(Startup, load).add_systems(
        Update,
        (
            animate,
            birds::update,
            shedding::update,
            crate::ecology::update,
            villagers,
            crop_growth,
            berry_growth,
            fade_trees.after(animate),
            brush_fall::animate,
        )
            .after(render)
            .after(crate::town_colony::tick),
    );
}

type Mat = Handle<StandardMaterial>;
#[derive(Resource)]
pub struct Landscape {
    grain: grain::GrainArt,
    sources: HashMap<std::path::PathBuf, String>,
    models: HashMap<String, Vec<Piece>>,
    use_outfits: bool,
    cord_materials: [Mat; 3],
    anchors: HashMap<String, Vec3>,
    tops: HashMap<String, f32>,
    crowns: HashMap<String, Vec3>,
    radii: HashMap<String, f32>,
    block: Handle<Mesh>,
    soil: Mat,
    rock_texture: Handle<Image>,
    strata: [Mat; 3],
    beds: Vec<Handle<Bed>>,
    lakes: Vec<Handle<Lake>>,
    textures: [Handle<Image>; 3],
    surfaces: HashMap<[i32; 6], Mat>,
    tinted: HashMap<(AssetId<StandardMaterial>, usize), Mat>,
}
impl Landscape {
    pub(crate) fn forget(&mut self, path: &std::path::Path) {
        self.sources.remove(path);
    }
    pub(crate) fn ashfall(&self) -> Option<&[Piece]> {
        self.models
            .get("workshop/game/assets/ashfall")
            .map(Vec::as_slice)
    }

    pub(crate) fn actor_model(&self, profile: &crate::town_species::Profile) -> &[Piece] {
        &self.models[profile.model]
    }

    pub(crate) fn goblin_staff(&self) -> Vec<Piece> {
        self.models
            .get("workshop/game/assets/goblin")
            .into_iter()
            .flatten()
            .filter(|p| p.name.split('_').nth(1) == Some("staff"))
            .cloned()
            .collect()
    }
}
pub(crate) fn reload(world: &mut World) {
    use bevy::ecs::system::RunSystemOnce;
    residents::TRACKS.reload();
    PROPS.reload();
    world.run_system_once(load).expect("reload vault landscape");
}
fn load(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut beds: ResMut<Assets<Bed>>,
    mut lakes: ResMut<Assets<Lake>>,
    loot: Option<ResMut<art::LootKit>>,
    previous: Option<Res<Landscape>>,
) {
    let mut models: HashMap<String, Vec<Piece>> = default();
    macro_rules! asset {
        ($n:literal) => {
            include_bytes!(concat!("../../assets/", $n)).as_slice()
        };
    }
    for (index, (file, embedded)) in [
        ("kit.glb", asset!("models/kits/kit/kit.glb")),
        ("forestkit.glb", asset!("models/terrain/forestkit/forestkit.glb")),
        ("rocks.glb", asset!("models/terrain/rocks/rocks.glb")),
        ("sedge.glb", asset!("models/terrain/sedge/sedge.glb")),
        ("palisade.glb", asset!("models/construction/palisade/palisade.glb")),
        ("waterkit.glb", asset!("models/terrain/waterkit/waterkit.glb")),
        ("stovekit.glb", asset!("models/furnishings/stovekit/stovekit.glb")),
        ("pixlantern.glb", asset!("models/furnishings/pixlantern/pixlantern.glb")),
        ("pixchest.glb", asset!("models/furnishings/pixchest/pixchest.glb")),
        ("wildlife.glb", asset!("models/creatures/wildlife/wildlife.glb")),
        ("groundItems.glb", asset!("models/kits/groundItems/groundItems.glb")),
        ("villager.glb", asset!("models/characters/villager/villager.glb")),
        ("lakebed.glb", asset!("models/terrain/lakebed/lakebed.glb")),
        ("cabinet.glb", asset!("models/furnishings/cabinet/cabinet.glb")),
        ("closet.glb", asset!("models/furnishings/closet/closet.glb")),
        ("outhouse.glb", asset!("models/furnishings/outhouse/outhouse.glb")),
        ("grain_grinder.glb", asset!("models/furnishings/grain_grinder/grain_grinder.glb")),
        ("fireplace.glb", asset!("models/furnishings/fireplace/fireplace.glb")),
        ("firepit.glb", asset!("models/furnishings/firepit/firepit.glb")),
    ]
    .into_iter()
    .enumerate()
    {
        let data = crate::workshop::native(file, embedded);
        let bytes = data.as_ref();
        let pieces = art::read(bytes, &mut meshes, &mut mats);
        // The chest uses named swatches instead of hexadecimal node names.
        if pieces
            .first()
            .is_some_and(|p| p.name.starts_with("pixchest_"))
        {
            let scene = gltf::Gltf::from_slice(bytes).unwrap();
            for (p, node) in pieces.iter().zip(scene.nodes()) {
                let material = node.mesh().unwrap().primitives().next().unwrap().material();
                let pbr = material.pbr_metallic_roughness();
                let [r, g, b, a] = pbr.base_color_factor();
                let mat = mats.get_mut(&p.mat).unwrap();
                mat.base_color = Color::linear_rgba(r, g, b, a);
                mat.perceptual_roughness = pbr.roughness_factor();
                mat.metallic = pbr.metallic_factor();
            }
        }
        for p in pieces {
            let mut name = p.name.split('_').next().unwrap();
            // Use the dedicated stove asset instead of loading both versions.
            if index == 0 && name == "stove" {
                continue;
            }
            name = match name {
                "pixchest" => "chest",
                "pixlantern" => "lantern",
                "braced" => "palisade",
                "fortgate" => "gate",
                "grinder" => "grain grinder",
                _ => name,
            };
            if matches!(name, "firepit" | "fireplace") {
                crate::town_fire::prepare(&p, &mut mats);
            }
            models.entry(name.to_string()).or_default().push(p);
        }
    }
    // Squirrels reuse the small hare rig pieces, recolored russet, with a
    // thick curled tail that reads clearly from the settlement camera.
    if let Some(hare) = models.get("hare").cloned() {
        let russet = mats.add(StandardMaterial {
            base_color: Color::srgb_u8(174, 89, 39),
            perceptual_roughness: 0.88,
            ..default()
        });
        let cream = mats.add(StandardMaterial {
            base_color: Color::srgb_u8(232, 196, 145),
            perceptual_roughness: 0.9,
            ..default()
        });
        let mut squirrel = Vec::new();
        let dark = mats.add(StandardMaterial {base_color:Color::srgb_u8(134,55,28),..default()});
        let gold = mats.add(StandardMaterial {base_color:Color::srgb_u8(225,130,62),..default()});
        for mut part in hare {
            let name = part.name.to_ascii_lowercase();
            if name.starts_with("hare_tail") { continue; }
            part.name = part.name.replacen("hare_", "squirrel_", 1);
            // Keep original white glints, eye and nose swatches. Shorten ears at their roots.
            if name.contains("hare_ear") {
                part.t.scale.y*=0.45;
                part.t.translation.y=part.t.translation.y*0.45+0.485*0.55;
            }
            part.mat = match name.split('_').nth(2) {
                Some("ffe4b7"|"fff0cb")=>cream.clone(),
                Some("af693e"|"805038")=>dark.clone(),
                Some("c98851")=>russet.clone(),
                Some("db9d5d")=>gold.clone(),
                _=>part.mat,
            };
            squirrel.push(part);
        }
        // Tapered overlapping tufts curve up and back toward the shoulders.
        let tuft=meshes.add(Sphere::new(1.).mesh().ico(1).unwrap());
        for (i,(y,z,ry,rz,angle)) in [
            (0.31,-0.39,0.14,0.19,0.46),
            (0.47,-0.53,0.26,0.16,-0.21),
            (0.69,-0.49,0.23,0.18,0.41),
            (0.80,-0.33,0.16,0.24,0.04),
            (0.72,-0.17,0.13,0.15,0.75),
            (0.64,-0.19,0.08,0.10,0.),
        ].into_iter().enumerate(){
            squirrel.push(Piece{name:format!("squirrel_tail_{i}"),m:tuft.clone(),
                mat: match i {0|1=>dark.clone(),3=>gold.clone(),5=>cream.clone(),_=>russet.clone()},
                t:Transform::from_xyz(0.,y,z).with_scale(vec3(ry*0.69,ry,rz)).with_rotation(Quat::from_rotation_x(angle))});
        }
        models.insert("squirrel".into(), squirrel);
    }
    let berries = art::read(
        include_bytes!("../../assets/models/forage/berries/berries.glb"),
        &mut meshes,
        &mut mats,
    );
    craft_fixtures::load(&mut models, &mut meshes, &mut mats);
    models.insert(
        "berry_small".into(),
        berry_parts(Fruit::Small, &berries, &mut mats),
    );
    models.insert(
        "berry_growing".into(),
        berry_parts(Fruit::Growing, &berries, &mut mats),
    );
    models.insert("berry_ripe".into(), berries);
    models.insert(
        "berry_blue".into(),
        art::read(
            include_bytes!("../../assets/models/forage/blueberries/blueberries.glb"),
            &mut meshes,
            &mut mats,
        ),
    );
    models.insert(
        "berry_black".into(),
        art::read(
            include_bytes!("../../assets/models/forage/blackberries/blackberries.glb"),
            &mut meshes,
            &mut mats,
        ),
    );
    models.extend(art::meadow(&mut meshes, &mut mats));
    models.insert(
        "angler_rod".into(),
        art::read(
            include_bytes!("../../assets/models/fishing/gear/fishing_rod_flex/fishing_rod_flex.glb"),
            &mut meshes,
            &mut mats,
        ),
    );
    for (name, data) in [
        ("Koi", include_bytes!("../../assets/models/fishing/catches/pond_koi/pond_koi.glb").as_slice()),
        (
            "Perch",
            include_bytes!("../../assets/models/fishing/catches/pond_perch/pond_perch.glb").as_slice(),
        ),
        ("Fish", include_bytes!("../../assets/models/fishing/catches/shoal/shoal.glb").as_slice()),
        ("Eel", include_bytes!("../../assets/models/fishing/catches/eel/eel.glb").as_slice()),
    ] {
        models.insert(
            format!("catch_{name}"),
            art::read(data, &mut meshes, &mut mats),
        );
    }
    models.insert(
        "angler_line".into(),
        art::read(
            include_bytes!("../../assets/models/fishing/gear/fishing_line/fishing_line.glb"),
            &mut meshes,
            &mut mats,
        ),
    );
    let cord_materials = [
        models["angler_line"]
            .iter()
            .find(|p| p.name.starts_with("cord_"))
            .unwrap()
            .mat
            .clone(),
        mats.add(StandardMaterial {
            base_color: Color::srgb_u8(255, 174, 68),
            unlit: true,
            ..default()
        }),
        mats.add(StandardMaterial {
            base_color: Color::srgb_u8(255, 64, 58),
            unlit: true,
            ..default()
        }),
    ];
    // The stock rig bakes the belt, tunic trim, cuffs and boot soles into
    // separate meshes. Keep the underlying limb segments on their normal joints.
    let mut survivor = models["villager"].clone();
    let skin = survivor.iter().find(|p| p.name == "villager_head_efae79_12").unwrap().mat.clone();
    survivor.retain_mut(|p| {
        if p.name.starts_with("villager_head_") { return true; }
        let part = p.name.rsplit('_').next().unwrap_or("");
        let keep = matches!(part, "1" | "25" | "26" | "28" | "29" | "30" | "32"
            | "39" | "40" | "42" | "43" | "44" | "46");
        if keep { p.mat = skin.clone(); }
        keep
    });
    models.insert("arena_survivor".into(), survivor);
    let original = models["villager"][0].m.id();
    let mut sources = HashMap::new();
    for (key, path) in crate::workshop::LIBRARY.snapshot().iter() {
        let id = key.to_ascii_lowercase();
        if let Some(old) = previous.as_ref()
            && old.sources.get(path) == Some(&id)
            && let Some(parts) = old.models.get(&id)
        {
            models.insert(id.clone(), parts.clone());
        }
        sources.insert(path.clone(), id);
    }
    crate::workshop::load(&mut models, &mut meshes, &mut mats);
    let vest = models.get("workshop/wardrobe/armor/leather jack").filter(|v| !v.is_empty())
        .cloned().unwrap_or_else(|| art::read(include_bytes!("../../assets/models/equipment/leather_vest/leather_vest.glb"), &mut meshes, &mut mats));
    let mut shirt = models.get("workshop/wardrobe/clothing/pine doublet").filter(|v| !v.is_empty())
        .cloned().unwrap_or_else(|| art::read(include_bytes!("../../assets/models/equipment/linen_shirt/linen_shirt.glb"), &mut meshes, &mut mats));
    art::linen_tint(&mut shirt, &mut mats);
    models.insert("hearth/linen shirt".into(), shirt);
    models.insert("hearth/leather vest".into(), vest);
    for profile in crate::town_species::PROFILES {
        if let Some(bytes) = profile.embedded_model
            && !models.contains_key(profile.model)
        {
            models.insert(
                profile.model.into(),
                crate::town_species::load_model(bytes, &mut meshes, &mut mats),
            );
        }
    }
    if let Some(mut loot) = loot {
        loot.fill_clothing(&models);
        loot.fill_staff(
            models
                .get("workshop/game/assets/goblin")
                .map(Vec::as_slice)
                .unwrap_or(&[]),
        );
    }
    fence::prepare(&mut models, &mut meshes);
    let apples = art::read(
        include_bytes!("../../assets/models/forage/apple/apple.glb"),
        &mut meshes,
        &mut mats,
    );
    models.insert(
        "apple_small".into(),
        apple_parts(Fruit::Small, &apples, &mut mats),
    );
    models.insert(
        "apple_growing".into(),
        apple_parts(Fruit::Growing, &apples, &mut mats),
    );
    models.insert("apple_ripe".into(), apples);
    models.insert(
        "bush_clear".into(),
        brush_fall::pieces(&models["bush"], &mut meshes, &mut mats),
    );
    models.insert("apple tree".into(), models["tree"].clone());
    for name in crate::town_harvest::BUSH_KINDS {
        models.insert(name.to_ascii_lowercase(), models["bush"].clone());
    }
    let use_outfits = original == models["villager"][0].m.id();
    // Cotton shares the grain anchor. Growth meshes supply the actual canopy.
    models.insert("cotton".into(), models["grain"].clone());
    models.insert("healwort".into(),models["grain"].clone());
    if !models.contains_key("hospital bed") && let Some(mut bed)=models.get("bed").cloned(){
        let linen=mats.add(StandardMaterial{base_color:Color::srgb_u8(197,220,208),perceptual_roughness:0.96,..default()});
        for piece in &mut bed{
            if piece.name.contains("pillow")||piece.name.contains("blanket")||piece.name.contains("sheet"){piece.mat=linen.clone();}
        }
        models.insert("hospital bed".into(),bed);
    }
    // GLB pivots vary, particularly for items exported together on a single sheet.
    let mut radii = HashMap::new();
    let mut tops = HashMap::new();
    let mut crowns = HashMap::new();
    let anchors = PROPS
        .snapshot()
        .iter()
        .map(|kind| {
            let key = kind.to_ascii_lowercase();
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = Vec3::splat(f32::NEG_INFINITY);
            let mut crown = Vec3::NEG_INFINITY;
            for piece in &models[&key] {
                let mesh = meshes.get(&piece.m).unwrap();
                let vertices = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                for &v in vertices {
                    let p = piece.t.transform_point(Vec3::from_array(v));
                    min = min.min(p);
                    max = max.max(p);
                    if p.y > crown.y
                        || (p.y == crown.y && p.xz().length_squared() < crown.xz().length_squared())
                    {
                        crown = p;
                    }
                }
            }
            radii.insert(key.clone(), (max - min).xz().max_element() * 0.5);
            if matches!(
                key.as_str(),
                "tree" | "apple tree" | "maple" | "fir" | "pine"
            ) {
                crowns.insert(key.clone(), crown);
            }
            tops.insert(key.clone(), max.y);
            (key, ((min + max) * 0.5).with_y(min.y))
        })
        .collect();
    let block = art::read(asset!("models/construction/earthblock/earthblock.glb"), &mut meshes, &mut mats)[0]
        .m
        .clone();
    let decode = |bytes: &[u8]| {
        Image::from_buffer(
            bytes,
            bevy::image::ImageType::Extension("png"),
            bevy::image::CompressedImageFormats::NONE,
            true,
            bevy::image::ImageSampler::nearest(),
            RenderAssetUsages::default(),
        )
        .unwrap()
    };
    let textures = [
        images.add(
            crate::workshop::texture("grass.png").unwrap_or_else(|| decode(asset!("textures/grass.png"))),
        ),
        images.add(
            crate::workshop::texture("path.png")
                .unwrap_or_else(|| decode(asset!("textures/house/floor7.png"))),
        ),
        images.add(
            crate::workshop::texture("sand.png").unwrap_or_else(|| decode(asset!("textures/Sand.png"))),
        ),
    ];
    let soil = mats.add(StandardMaterial {
        base_color: Color::srgb_u8(133, 88, 58),
        perceptual_roughness: 1.,
        ..default()
    });
    let gravel = images.add(
        crate::workshop::texture("riverbed.png").unwrap_or_else(|| decode(asset!("textures/riverbed.png"))),
    );
    c.insert_resource(Landscape {
        grain: grain::GrainArt::new(&mut meshes, &mut mats),
        sources,
        use_outfits,
        models,
        cord_materials,
        anchors,
        tops,
        crowns,
        radii,
        block,
        soil,
        strata: [0x694231_u32, 0x946242, 0xc28f62].map(|rgb| {
            mats.add(StandardMaterial {
                base_color: Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
                perceptual_roughness: 1.,
                ..default()
            })
        }),
        rock_texture: gravel.clone(),
        beds: (0..=8)
            .map(|i| {
                beds.add(Bed {
                    base: StandardMaterial {
                        base_color_texture: Some(textures[2].clone()),
                        perceptual_roughness: 1.,
                        ..default()
                    },
                    extension: Sediment {
                        gravel: gravel.clone(),
                        depth: i as f32 / 8.,
                    },
                })
            })
            .collect(),
        textures,
        lakes: (0..=8)
            .map(|i| {
                lakes.add(Lake {
                    base: StandardMaterial {
                        specular_transmission: 0.01,
                        perceptual_roughness: 0.27,
                        reflectance: 0.28,
                        ..default()
                    },
                    extension: Ripples {
                        wakes: [Vec4::ZERO; 4],
                        float_wave: Vec4::ZERO,
                        travel: Vec2::ZERO,
                        depth: i as f32 / 8.,
                    },
                })
            })
            .collect(),
        surfaces: default(),
        tinted: default(),
    });
}

pub(crate) const SIDE: i32 = 4;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TerrainPeel {
    center: IVec2,
    layer: PeelLayer,
    locked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PeelLayer {
    Cave(i32),
    Rock(i32),
}

impl TerrainPeel {
    const RADIUS: i32 = 5;
    const RIM_STEPS: i32 = 1;

    pub(crate) fn nearby_floors(map: &Map, at: IVec2) -> Vec<i32> {
        Self::nearby_tiles(map, at)
            .flat_map(|(_, tile)| Self::cave_floors(tile))
            .collect()
    }

    fn nearby_tiles(map: &Map, at: IVec2) -> impl Iterator<Item = (IVec2, &town::Tile)> {
        (-Self::RADIUS..=Self::RADIUS)
            .flat_map(move |z| (-Self::RADIUS..=Self::RADIUS).map(move |x| ivec2(x, z)))
            .filter(|offset| offset.length_squared() <= Self::RADIUS.pow(2))
            .map(move |offset| at + offset)
            .filter(move |v| map.inside(*v))
            .map(move |v| (v, map.tile(v.x, v.y)))
    }

    fn cave_floors(tile: &town::Tile) -> impl Iterator<Item = i32> + '_ {
        tile.floors()
            .chain(
                tile.hollows
                    .iter()
                    .filter(|[lo, hi]| hi - lo >= 7)
                    .map(|[lo, _]| *lo),
            )
            .filter(|&floor| tile.kind != "Water" && floor < tile.height)
    }

    pub(crate) fn for_floor(at: IVec2, floor: i32, current: Option<Self>) -> Self {
        current
            .filter(|p| {
                p.locked
                    && p.layer == PeelLayer::Cave(floor)
                    && (p.center - at).length_squared() <= 4
            })
            .unwrap_or(Self {
                center: at,
                layer: PeelLayer::Cave(floor),
                locked: true,
            })
    }

    pub(crate) fn for_camera(
        map: &Map,
        at: IVec2,
        zoom: f32,
        current: Option<Self>,
    ) -> Option<Self> {
        if map.view_floor.is_some() || !map.inside(at) {
            return None;
        }
        // Keep the same opening while aiming around inside it.
        if map.tile(at.x, at.y).kind == "Water" {
            return None;
        }
        if let Some(peel) = current
            && !peel.locked
            && zoom <= 13.5
            && (peel.center - at).length_squared() <= 9
            && match peel.layer {
                PeelLayer::Cave(floor) => map
                    .tile(peel.center.x, peel.center.y)
                    .cavity(floor)
                    .is_some(),
                PeelLayer::Rock(_) => false,
            }
        {
            return Some(peel);
        }
        if zoom > 12. {
            return None;
        }
        let (center, floor) = Self::nearby_tiles(map, at)
            .filter(|(pos, _)| (at - *pos).length_squared() <= 9)
            .filter_map(|(pos, tile)| Self::cave_floors(tile).max().map(|floor| (pos, floor)))
            .min_by_key(|(pos, floor)| ((at - *pos).length_squared(), -*floor))?;
        Some(Self {
            center,
            layer: PeelLayer::Cave(floor),
            locked: false,
        })
    }

    fn layer_at(self, map: &Map, at: IVec2) -> Option<PeelLayer> {
        if (at - self.center).length_squared() > Self::RADIUS.pow(2) {
            return None;
        }
        let tile = map.tile(at.x, at.y);
        match self.layer {
            PeelLayer::Cave(height) if tile.kind != "Water" => {
                let cavity = |tile: &town::Tile| {
                    tile.cavity(height).or_else(|| {
                        tile.floors()
                            .find(|&h| h == height + 1)
                            .and_then(|h| tile.cavity(h))
                    })
                };
                if let Some([floor, _]) = cavity(tile) {
                    return Some(PeelLayer::Cave(floor));
                }
                let at_rim = tile.height > height
                    && IVec2::AXES
                        .into_iter()
                        .chain(IVec2::AXES.map(|axis| -axis))
                        .map(|offset| at + offset)
                        .any(|p| map.inside(p) && cavity(map.tile(p.x, p.y)).is_some());
                let supports_access = at_rim
                    && map.objects.iter().any(|object| {
                        crate::construction::terrain_access_piece(object)
                            && crate::construction::access_cells(object).1 == at
                    });
                (at_rim && !supports_access).then_some(PeelLayer::Rock(height))
            }
            _ => None,
        }
    }

    pub(crate) fn mining_surface(self, map: &Map, at: IVec2) -> Option<i32> {
        match self.layer_at(map, at) {
            Some(PeelLayer::Cave(floor)) => Some(floor),
            Some(PeelLayer::Rock(floor)) => {
                Some((floor + Self::RIM_STEPS).min(map.tile(at.x, at.y).height))
            }
            _ => None,
        }
    }

    pub(crate) fn grid_height(self, map: &Map, at: IVec2) -> Option<i32> {
        match self.layer_at(map, at)? {
            PeelLayer::Cave(floor) => Some(floor * 250),
            PeelLayer::Rock(floor) => {
                Some((floor + Self::RIM_STEPS).min(map.tile(at.x, at.y).height) * 250)
            }
        }
    }

    pub(crate) fn hides_surface(self, map: &Map, at: IVec2) -> bool {
        matches!(
            self.layer_at(map, at),
            Some(PeelLayer::Cave(_) | PeelLayer::Rock(_))
        )
    }

    pub(crate) fn is_cave(self) -> bool {
        matches!(self.layer, PeelLayer::Cave(_))
    }

    pub(crate) fn floor_locked(self) -> bool {
        self.locked
    }

    fn overlaps_patch(self, origin: IVec2, size: IVec2) -> bool {
        let nearest = self.center.clamp(origin, origin + size - IVec2::ONE);
        (nearest - self.center).length_squared() <= Self::RADIUS.pow(2)
    }

    pub(crate) fn shows_object(self, map: &Map, o: &Object) -> bool {
        match self.layer_at(map, o.pos()) {
            Some(PeelLayer::Cave(floor)) => {
                o.mine_floor == Some(floor)
                    || town::home(o)
                    || o.level > 0
                    || crate::construction::terrain_access_piece(o)
                        && (o.mine_floor.unwrap()..=o.access_top.unwrap()).contains(&floor)
            }
            Some(PeelLayer::Rock(_)) => town::home(o) || o.level > 0,
            None => o.mine_floor.is_none(),
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
struct Cell {
    rock: bool,
    section: bool,
    rim: u8,
    stair: u8,
    tint: usize,
    depth: i32,
    height: i32,
    kind: u8,
    shore: u8,
    gaps: Vec<[i32; 2]>,
}
const WATER: u8 = 3;
type Patch = [Cell; 16];

fn visible_ground(t: &town::Tile, slice: i32, mining_cutaway: bool) -> (i32, Option<[i32; 2]>) {
    let hollow = t.cavity(slice).or_else(|| {
        // The adjacent stair landing may be one step higher than the cut.
        if mining_cutaway && t.floors().any(|h| h == slice + 1) {
            t.cavity(slice + 1)
        } else {
            None
        }
    });
    (
        hollow.map_or(slice.min(t.height), |[floor, _]| floor),
        hollow,
    )
}

// Millimetres keep adjacent edges comparable when coalescing grid lines.
pub(super) fn grid_surface(t: &town::Tile, view: Option<i32>, cutaway: bool) -> i32 {
    let slice = view.unwrap_or(t.height);
    let (height, hollow) = visible_ground(t, slice, cutaway);
    height * 250
        + if view.is_some() && slice < t.height && hollow.is_none() {
            815 // Cut rock cap.
        } else if t.kind == "Water" && hollow.is_none() {
            -100
        } else {
            0
        }
}

fn sample(m: &Map, x: i32, z: i32, peel: Option<TerrainPeel>) -> Cell {
    let t = m.tile(x, z);
    let peeled = peel.and_then(|p| p.layer_at(m, ivec2(x, z)));
    let view = match (peel, peeled) {
        (_, Some(PeelLayer::Cave(floor) | PeelLayer::Rock(floor))) => Some(floor),
        (Some(_), _) => None,
        _ => m.view_floor,
    };
    let slice = view.unwrap_or(t.height);
    let mining_cutaway = m
        .mine_band()
        .is_some_and(|(bottom, _)| Some(bottom) == m.view_floor);
    let mut gaps = Vec::new();
    if view.is_none() && t.kind != "Water" {
        gaps.extend(t.hollows.iter().copied());
        gaps.extend(t.floors().map(|floor| [floor, floor + 9]));
        gaps.sort_unstable();
    }
    let (h, hollow) = visible_ground(t, slice, mining_cutaway);
    let rock = view.is_some() && slice < t.height && hollow.is_none();
    let mut rim = 0;
    if rock {
        for (i, (dx, dz)) in [(0, 1), (1, 0), (0, -1), (-1, 0)].into_iter().enumerate() {
            let n = m.tile(x + dx, z + dz);
            if n.height <= slice
                || n.cavity(slice).is_some()
                || (mining_cutaway && n.has_floor(slice + 1))
            {
                rim |= 1 << i;
            }
        }
    }
    let kind = match t.kind.as_str() {
        _ if hollow.is_some() => 1,
        "Water" => WATER,
        "Sand" => 2,
        "Path" => 1,
        _ => 0,
    };
    let mut shore = 0;
    if kind == WATER {
        for (i, (dx, dz)) in [(0, 1), (1, 0), (0, -1), (-1, 0)].into_iter().enumerate() {
            if m.tile(x + dx, z + dz).kind != "Water" {
                shore |= 1 << i;
            }
        }
    }
    Cell {
        rock,
        section: matches!(peeled, Some(PeelLayer::Cave(_) | PeelLayer::Rock(_))),
        rim,
        stair: u8::from(t.stairs_from(h)) + 2 * u8::from(t.stairs_from(h + 12)),
        tint: if view.is_some() { 0 } else { t.tint },
        height: h,
        depth: if kind == WATER {
            m.water_depth(ivec2(x, z))
        } else {
            0
        },
        kind,
        shore,
        gaps,
    }
}

fn soil_bands(cell: &Cell, top: f32) -> impl Iterator<Item = [f32; 2]> {
    cell.gaps
        .iter()
        .map(|&[lo, hi]| [lo as f32 * 0.25, hi as f32 * 0.25])
        .chain(std::iter::once([top, top]))
        .scan(-32.0_f32, move |base, [lo, hi]| {
            let band = [*base, lo.min(top)];
            *base = base.max(hi);
            Some(band)
        })
        .filter(|&[lo, hi]| hi > lo)
}

// A flat meadow costs one pair of instanced blocks per patch. Split only at edits.
fn rectangles(
    patch: &Patch,
    width: i32,
    depth: i32,
    mut draw: impl FnMut(i32, i32, i32, i32, &Cell),
) {
    let mut used = [false; 16];
    for z in 0..depth {
        for x in 0..width {
            let idx = |a, b| (a + b * SIDE) as usize;
            if used[idx(x, z)] {
                continue;
            }
            let cell = &patch[idx(x, z)];
            let free = |a, b| cell.stair == 0 && !used[idx(a, b)] && &patch[idx(a, b)] == cell;
            let mut w = 1;
            while x + w < width && free(x + w, z) {
                w += 1
            }
            let mut d = 1;
            while z + d < depth && (x..x + w).all(|a| free(a, z + d)) {
                d += 1;
            }
            for b in z..z + d {
                for a in x..x + w {
                    used[idx(a, b)] = true;
                }
            }
            draw(x, z, w, d, cell);
        }
    }
}

fn child(c: &mut Commands, parent: Entity, t: Transform) -> Entity {
    c.spawn((t, Visibility::default(), ChildOf(parent))).id()
}
#[derive(Component)]
struct Kelp(f32, f32);
fn sway_kelp(time: Res<Time>, town: Res<Town>, mut plants: Query<(&Kelp, &mut Transform)>) {
    if !town.active {
        return;
    }
    for (Kelp(yaw, phase), mut tr) in &mut plants {
        let t = time.elapsed_secs() * 1.37 + phase;
        tr.rotation = Quat::from_rotation_z(0.13 * t.sin() + 0.045 * (t * 2.7).cos())
            * Quat::from_rotation_y(*yaw);
    }
}
fn bed_depth(cell: &Cell) -> f32 {
    0.25 + 0.066 * cell.depth.clamp(1, 8) as f32
}
pub(super) fn scatter(x: i32, z: i32) -> u32 {
    let mut v =
        (x as u32).wrapping_mul(0x9e3779b1) ^ (z as u32).wrapping_mul(0x85ebca77) ^ 0xc0ffee;
    v = (v ^ (v >> 16)).wrapping_mul(0x7feb352d);
    v = (v ^ (v >> 15)).wrapping_mul(0x846ca68b);
    v ^ (v >> 16)
}
impl Landscape {
    fn surface(
        &mut self,
        mats: &mut Assets<StandardMaterial>,
        k: usize,
        [x, z, w, d]: [i32; 4],
        tint: usize,
    ) -> Mat {
        let index = k.min(2);
        self.surfaces
            .entry([x, z, w, d, k as i32, tint as i32])
            .or_insert_with(|| {
                let uv_transform = Affine2::from_scale_angle_translation(
                    vec2(w as f32, d as f32) / SIDE as f32,
                    0.,
                    vec2(x as f32, z as f32) / SIDE as f32,
                );
                let mut base_color = [
                    Color::WHITE,
                    Color::srgb(1.18, 1.13, 1.04),
                    Color::srgb(1.55, 1.38, 1.26),
                ][index];
                if k >= WATER as usize {
                    base_color = Color::srgb(0.18, 0.78, 1.08);
                }
                if k == 4 {
                    base_color = Color::srgb(0.48, 0.45, 0.42);
                }
                if k == 5 {
                    base_color = Color::srgb(0.53, 0.49, 0.44);
                }
                if tint != 0
                    && let Some(&rgb) = town::COLORS.get(tint)
                {
                    let color = Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
                    base_color = base_color.mix(&color, 0.8);
                }
                mats.add(StandardMaterial {
                    base_color,
                    base_color_texture: Some(if k >= 4 {
                        self.rock_texture.clone()
                    } else {
                        self.textures[index].clone()
                    }),
                    emissive: if k == 5 {
                        LinearRgba::rgb(0.034, 0.03, 0.026)
                    } else {
                        LinearRgba::BLACK
                    },
                    uv_transform,
                    perceptual_roughness: 1.,
                    ..default()
                })
            })
            .clone()
    }
    fn patch(
        &mut self,
        c: &mut Commands,
        mats: &mut Assets<StandardMaterial>,
        patch: &Patch,
        origin: IVec2,
        size: IVec2,
    ) -> Entity {
        let root = c
            .spawn((
                TownRoot,
                Transform::from_xyz(origin.x as f32, 0., origin.y as f32),
                Visibility::default(),
            ))
            .id();
        rectangles(patch, size.x, size.y, |x, z, w, d, cell| {
            let pos = vec3(
                x as f32 + w as f32 * 0.5,
                cell.height as f32 * 0.25,
                z as f32 + d as f32 * 0.5,
            );
            let scale = vec3(w as f32, 1., d as f32);
            if cell.rock {
                // Cut rock remains a solid column, with soil bands visible on exposed faces.
                let cap = self.surface(mats, 4, [x, z, w, d], 0);
                let mut band = |y: f32, height: f32, mat: Mat| {
                    c.spawn((
                        ChildOf(root),
                        crate::hit::TownSurface::Ground,
                        Mesh3d(self.block.clone()),
                        MeshMaterial3d(mat),
                        Transform::from_xyz(pos.x, y, pos.z).with_scale(scale.with_y(height)),
                    ));
                };
                if cell.section {
                    let top = pos.y + TerrainPeel::RIM_STEPS as f32 * 0.25;
                    band(-32., 32. + top - 0.06, self.strata[0].clone());
                    band(top - 0.06, 0.06, cap);
                    return;
                }
                band(
                    -32.,
                    32. + pos.y + if cell.rim == 0 { 0.72 } else { 0.08 },
                    self.strata[0].clone(),
                );
                if cell.rim != 0 {
                    band(pos.y + 0.08, 0.32, self.strata[1].clone());
                    band(pos.y + 0.40, 0.075, self.strata[2].clone());
                    band(pos.y + 0.475, 0.245, self.strata[0].clone());
                }
                band(pos.y + 0.72, 0.095, cap);
                return;
            }
            if cell.stair != 0 {
                let down = cell.stair & 1 != 0;
                for i in 0..12 {
                    let z = (if i < 6 { i } else { 11 - i }) as f32 * 0.13 - 0.325;
                    let x = if i < 6 { -0.22 } else { 0.22 };
                    let y = if down { -3. } else { 0. };
                    let rise = (i + 1) as f32 * 0.25;
                    c.spawn((
                        ChildOf(root),
                        crate::hit::TownSurface::Ground,
                        Mesh3d(self.block.clone()),
                        MeshMaterial3d(self.soil.clone()),
                        Transform::from_xyz(pos.x + x, pos.y + y, pos.z + z).with_scale(vec3(
                            0.44,
                            rise - 0.045,
                            0.13,
                        )),
                    ));
                    c.spawn((
                        ChildOf(root),
                        Mesh3d(self.block.clone()),
                        MeshMaterial3d(self.surface(mats, 1, [0, 0, 1, 1], 0)),
                        Transform::from_xyz(pos.x + x, pos.y + y + rise - 0.045, pos.z + z)
                            .with_scale(vec3(0.45, 0.045, 0.135)),
                    ));
                }
                if down {
                    for (x, z, w, d) in [
                        (0., -0.46, 1., 0.08),
                        (0., 0.46, 1., 0.08),
                        (-0.46, 0., 0.08, 0.84),
                        (0.46, 0., 0.08, 0.84),
                    ] {
                        c.spawn((
                            ChildOf(root),
                            Mesh3d(self.block.clone()),
                            MeshMaterial3d(self.soil.clone()),
                            Transform::from_xyz(pos.x + x, pos.y - 3., pos.z + z)
                                .with_scale(vec3(w, 3.08, d)),
                        ));
                    }
                    return;
                }
            }
            let water = cell.kind == WATER;
            let top = if water { -0.1 } else { 0. };
            let soil_top = pos.y + top - 0.085;
            let floor = if water {
                pos.y + top - bed_depth(cell)
            } else {
                soil_top
            };
            for [base, top] in soil_bands(cell, floor) {
                let soil =
                    Transform::from_xyz(pos.x, base, pos.z).with_scale(scale.with_y(top - base));
                let mut ground = c.spawn((
                    ChildOf(root),
                    crate::hit::TownSurface::Ground,
                    Mesh3d(self.block.clone()),
                    soil,
                ));
                if water {
                    ground.insert((
                        MeshMaterial3d(self.beds[cell.depth.clamp(0, 8) as usize].clone()),
                        bevy::pbr::NotShadowCaster,
                    ));
                } else {
                    ground.insert(MeshMaterial3d(self.soil.clone()));
                }
            }
            let mut surface = c.spawn((
                ChildOf(root),
                crate::hit::TownSurface::Ground,
                Mesh3d(self.block.clone()),
                Transform::from_xyz(pos.x, soil_top, pos.z).with_scale(scale.with_y(0.085)),
            ));
            if water {
                surface.insert(bevy::pbr::NotShadowCaster);
                surface.insert(MeshMaterial3d(
                    self.lakes[cell.depth.clamp(0, 8) as usize].clone(),
                ));
            } else {
                surface.insert(MeshMaterial3d(self.surface(
                    mats,
                    if cell.section { 5 } else { cell.kind as usize },
                    [x, z, w, d],
                    cell.tint,
                )));
            }
        });
        for z in 0..size.y {
            for x in 0..size.x {
                let cell = &patch[(x + z * SIDE) as usize];
                if cell.kind != WATER {
                    continue;
                }
                let center = vec3(
                    x as f32 + 0.5,
                    cell.height as f32 * 0.25 - 0.1,
                    z as f32 + 0.5,
                );
                // World-cell seeds survive patch rebuilding, camera movement and reloads.
                let wx = origin.x + x;
                let wz = origin.y + z;
                let seed = scatter(wx, wz);
                let mut state = seed;
                let mut rand = || {
                    state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                    (state >> 8) as f32 / 16777216.
                };
                let bed = center - Vec3::Y * bed_depth(cell);
                let mut prop = |kind: &str, at: Vec3, size: f32, yaw: f32| {
                    let id = child(
                        c,
                        root,
                        Transform::from_translation(at)
                            .with_rotation(Quat::from_rotation_y(yaw))
                            .with_scale(Vec3::splat(size)),
                    );
                    if kind == "kelp" {
                        c.entity(id)
                            .insert(Kelp(yaw, wx as f32 * 0.69 + wz as f32 * 0.47));
                    }
                    let pivot = if kind == "rock" {
                        self.anchors["rock"]
                    } else {
                        Vec3::ZERO
                    };
                    for p in &self.models[kind] {
                        p.place(c, id, pivot);
                    }
                };
                let at = bed + vec3(rand() * 0.50 - 0.25, 0., rand() * 0.50 - 0.25);
                let yaw = rand() * 6.283185;
                match seed % 100 {
                    // Collectible river finds are drawn by town_fish::river.
                    25..=52 => {
                        let size = (bed_depth(cell) * 1.73).min(1.23);
                        prop("kelp", at, size * (0.67 + 0.33 * rand()), yaw);
                        if seed % 3 != 0 {
                            prop("kelp", at + vec3(0.19, 0., -0.14), size * 0.64, yaw + 1.5);
                        }
                    }
                    53..=67 if cell.depth <= 5 => {
                        prop("shell", at, 1.05 + 0.49 * rand(), yaw);
                        prop(
                            "shell",
                            at + vec3(-0.17, 0., 0.16),
                            0.75 + 0.26 * rand(),
                            yaw + 2.,
                        );
                    }
                    _ => {}
                }
                for i in 0..4 {
                    if cell.shore & (1 << i) == 0 {
                        continue;
                    }
                    let rot = Quat::from_rotation_y(i as f32 * FRAC_PI_2);
                    let edge = child(
                        c,
                        root,
                        Transform::from_translation(center + rot * Vec3::Z * 0.46)
                            .with_rotation(rot),
                    );
                    for p in &self.models[if seed % 4 == 0 { "pebbles" } else { "shore" }] {
                        p.place(c, edge, Vec3::ZERO);
                    }
                }
            }
        }
        root
    }
}

fn prop_height(map: &Map, o: &Object, homes: &[&Object]) -> f32 {
    let supporting = homes.iter().copied().find(|b| {
        b.mine_floor == o.mine_floor
            && b.group == o.group
            && b.contains(o.pos())
            && (o.level == b.level
                || (b.level + 1 == o.level && matches!(b.roof_at(o.pos()), 1 | 2)))
    });
    let floor = if let Some(b) = supporting {
        map.base(b) + (o.level - b.level) as f32 * town::LEVEL + 0.12
    } else {
        map.base(o)
    };
    floor + o.elevation
}

fn cultivated_ground_crop(o: &Object) -> bool {
    crate::settlement::is_crop(&o.kind)
        // Grow brush plots and replanted crops use work_order. Growing
        // zones also retain their cultivated marker between planting cycles.
        && (o.zone_crop || !o.wild_crop && o.work_order.is_some())
        && !o.decor
        && o.group == 0
        && o.level == 0
        && o.mine_floor.is_none()
        && o.elevation == 0.
}

pub(crate) fn tilled_grain(map: &Map, o: &Object) -> bool {
    cultivated_ground_crop(o)
        && matches!(map.tile(o.x, o.z).kind.as_str(), "" | "Grass")
}

pub(crate) fn natural_scale(o: &Object) -> f32 {
    let variation = (o.x * 7 + o.z * 13).rem_euclid(11) as f32;
    (0.9 + 0.02 * variation) * crate::town_harvest::bush_size(o)
}

// Reuse the kit's rails and step pieces at a consistent tread and rung height.
fn fitted_access_parts(kind: &str, parts: &[art::Piece], rise: f32) -> Option<Vec<art::Piece>> {
    let thickness = (town::LEVEL / rise).min(2.);
    let piece = |name| parts.iter().find(|p| p.name == name);
    if kind == "Ladder" {
        let rung = piece("ladder_e6ad60_37")?;
        let mut fitted: Vec<_> = parts
            .iter()
            .filter(|p| !p.name.starts_with("ladder_e6ad60_"))
            .cloned()
            .collect();
        let count = (rise / 0.27).round().max(1.) as usize;
        for step in 0..count {
            let mut rung = rung.clone();
            rung.t.scale.y *= thickness;
            rung.t.translation.y += (step as f32 + 0.5) * 3.15 / count as f32 - 0.26 * thickness;
            fitted.push(rung);
        }
        return Some(fitted);
    }
    if kind != "Stairs" {
        return None;
    }
    let base = piece("stairs_794933_0")?;
    let treads = [piece("stairs_d29960_1")?, piece("stairs_e7b577_4")?];
    let mut fitted: Vec<_> = parts
        .iter()
        .filter(|p| p.name.starts_with("stairs_683e2b_") || p.name.starts_with("stairs_a16036_"))
        .cloned()
        .collect();
    let count = (rise / (town::LEVEL / 14.)).round().max(1.) as usize;
    let depth = 3.36 / count as f32;
    for step in 0..count {
        let top = 3.15 * (count - step) as f32 / count as f32;
        let z = step as f32 * depth;
        let mut base = base.clone();
        base.t.scale *= vec3(
            1.,
            ((top - 0.06 * thickness) / 3.09).max(0.01),
            depth / 0.24,
        );
        base.t.translation = vec3(0., 0., z);
        fitted.push(base);
        let mut tread = treads[step % 2].clone();
        tread.t.scale *= vec3(1., thickness, depth / 0.24);
        tread.t.translation = vec3(0., top - 3.15 * thickness, z);
        fitted.push(tread);
    }
    Some(fitted)
}

impl Landscape {
    pub(crate) fn tree_top(&self, map: &Map, o: &Object) -> Vec3 {
        let height = self.tops[&o.kind.to_ascii_lowercase()] * natural_scale(o);
        map.frame(o)
            .transform_point(o.center() + Vec3::Y * (placement_y(map, o) + height))
    }

    fn prop(
        &mut self,
        c: &mut Commands,
        mats: &mut Assets<StandardMaterial>,
        o: &Object,
        y: f32,
        rise: f32,
        preview_parent: Option<Entity>,
        icon: bool,
        meshes: Option<&Assets<Mesh>>,
    ) -> Entity {
        let mut center = o.center() + Vec3::Y * y;
        let rotation = Quat::from_rotation_y(o.yaw as f32 * FRAC_PI_2);
        let (w, d) = if o.yaw % 2 == 0 {
            (o.w as f32, o.d as f32)
        } else {
            (o.d as f32, o.w as f32)
        };
        let terrain_stair = crate::construction::terrain_stair_footprint(o).is_some();
        let mut offset = Vec3::ZERO;
        let scale = match o.kind.as_str() {
            "Stairs" => {
                offset.z = 1.68;
                vec3(
                    w / 1.22,
                    rise / 3.15,
                    (d - f32::from(u8::from(terrain_stair))) / 3.45,
                )
            }
            "Ladder" => {
                offset = vec3(0., -0.025, 0.18);
                vec3(1., rise / 3.15, 1.)
            }
            "Bridge" => {
                center.y -= 0.1;
                vec3(w, 1., d)
            }
            "Lily" => {
                center.y -= 0.1;
                Vec3::ONE
            }
            "Wood" => {
                offset = vec3(0., 0., 0.55);
                Vec3::ONE
            }
            "Bed" | "Hospital bed" => vec3(w * 0.57, 1., d * 0.46),
            "Shelf" | "Counter" => vec3(w * 0.59, 1., 0.94),
            "Chest" => vec3(w * 0.66, 1., 1.),
            "Table" => vec3(w * 0.74, 1., d * 0.8),
            "Bench" | "Sofa" => vec3(w * 0.44, 1., 0.88),
            "Fence" => vec3(w, 1., 1.),
            "Gate" => vec3(w / 3., 1., 1.),
            "Stakes" | "Palisade" => vec3(w, 1., 1.),
            "Sedge" => Vec3::splat(1.8),
            "Hare" => Vec3::splat(0.87),
            "Squirrel" => Vec3::splat(0.68),
            "Rug" => vec3(w / 1.9, 1., d / 1.32),
            kind if crate::town_harvest::fruit_plant(kind)
                || matches!(kind, "Fir" | "Pine" | "Maple" | "Tree" | "Flowers" | "Rock") =>
            {
                Vec3::splat(natural_scale(o))
            }
            _ => Vec3::ONE,
        };
        let profile = (o.kind == "Villager").then(|| crate::town_species::of(o));
        let name = profile.map_or_else(|| o.kind.to_ascii_lowercase(), |p| p.model.to_owned());
        let roaming =
            crate::town_fauna::resident(&o.kind) && !o.decor && o.group == 0 && o.level == 0;
        if profile.is_some_and(|p| p.species != crate::town_species::Species::Human)
            || (roaming
                && crate::town_fauna::wildlife::BODIES.snapshot()[&o.kind].family != "generic")
            || o.kind == crate::town_fauna::CAT
        {
            offset = Vec3::ZERO;
        } else if name.starts_with("studio ") || name.starts_with("workshop/") {
            offset = self.anchors[&name];
        }
        if preview_parent.is_some() {
            center = Vec3::ZERO;
            if icon && !crate::settlement::is_crop(&o.kind) {
                offset = self.anchors[&name];
            }
        }
        if terrain_stair && !icon {
            center += rotation * Vec3::Z * 0.5;
        }
        let root = c
            .spawn((
                Transform {
                    translation: center,
                    rotation,
                    scale,
                },
                Visibility::default(),
            ))
            .id();
        if let Some(parent) = preview_parent {
            c.entity(root).insert(ChildOf(parent));
            if o.kind == crate::town_harvest::APPLE_TREE {
                for mut at in apple_clusters(Fruit::Ripe) {
                    at.translation -= offset;
                    let cluster = c.spawn((at, Visibility::Inherited, ChildOf(root))).id();
                    for p in &self.models["apple_ripe"] {
                        p.place(c, cluster, Vec3::ZERO);
                    }
                }
            } else if let Some(i) = crate::town_harvest::variety(&o.kind) {
                let key = ["berry_ripe", "berry_blue", "berry_black"][i];
                for mut at in berry_clusters(Fruit::Ripe) {
                    at.translation -= offset;
                    let cluster = c.spawn((at, Visibility::Inherited, ChildOf(root))).id();
                    for p in &self.models[key] {
                        p.place(c, cluster, Vec3::ZERO);
                    }
                }
            }
        } else {
            c.entity(root).insert(TownRoot);
            if crate::town_harvest::tree(o) {
                c.entity(root).insert(Canopy {
                    height: self.tops[&name] * scale.y,
                    radius: self.radii[&name] * scale.x,
                    ..default()
                });
            }
            if crate::town_harvest::fruit_plant(&o.kind) && !o.decor {
                c.entity(root).insert(BushFruit {
                    key: ((o.center().xz() * 2.).as_ivec2(), o.level, o.group),
                    visible: Fruit::Bare,
                    clusters: None,
                    variety: if o.kind == "Apple tree" {
                        crate::inventory::APPLE
                    } else {
                        crate::town_harvest::berry_item(o)
                    },
                });
            }
            let flexibility = match o.kind.as_str() {
                "Fir" | "Pine" => 0.032,
                "Maple" | "Tree" | "Apple tree" => 0.048,
                kind if crate::town_harvest::bush(kind) => 0.074,
                "Flowers" | "Sedge" => 0.22,
                _ => 0.,
            };
            if flexibility > 0. {
                c.entity(root).insert(Sway {
                    rotation,
                    flexibility,
                    brush: if crate::town_harvest::bush(&o.kind) {
                        Some((0.24 + 0.32 * natural_scale(o), 0.42))
                    } else if crate::town_harvest::tree(o) {
                        Some((0.24 + 0.8 * natural_scale(o), 0.055))
                    } else {
                        None
                    },
                });
            }
        }
        if crate::settlement::is_crop(&o.kind) {
            let plant = self.grain.plant(c, root, o);
            if preview_parent.is_none() {
                c.entity(plant)
                    .insert((Crop(CropKey::from(o)), crate::hit::TownSurface::Scenery));
            } else if cultivated_ground_crop(o) {
                self.grain.bed(c, root);
            }
            if o.color != 0
                && let Some(&rgb) = town::COLORS.get(o.color)
            {
                let mat = &self.grain.material;
                let handle = self.tinted.entry((mat.id(), o.color)).or_insert_with(|| {
                    let mut material = mats.get(mat).unwrap().clone();
                    let tint = Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
                    material.base_color = material.base_color.mix(&tint, 0.48);
                    mats.add(material)
                });
                c.entity(plant).insert(MeshMaterial3d(handle.clone()));
            }
            return root;
        }
        let mut mobile = (roaming && preview_parent.is_none()).then(|| residents::Resident {
            key: town_health::key(o),
            kind: o.kind.clone(),
            pieces: vec![],
        });
        let mut tabby =
            (preview_parent.is_none() && o.kind == crate::town_fauna::CAT).then(|| YardCat {
                key: town_health::key(o),
                parts: Vec::new(),
            });
        let mut hare = (preview_parent.is_none() && matches!(o.kind.as_str(),"Hare"|"Squirrel")).then(|| Hare {
            key: town_health::key(o),
            phase: (center.x * 1.73 + center.z * 2.53).rem_euclid(11.),
            parts: Vec::new(),
        });
        let mut actor = (preview_parent.is_none() && o.kind == "Villager").then(|| {
            let joints = JOINTS.map(|(_, pivot)| {
                c.spawn((
                    ChildOf(root),
                    Visibility::Inherited,
                    Transform::from_translation(pivot),
                ))
                .id()
            });
            Villager {
                origin: center,
                key: (o.x, o.z, o.level),
                joints,
                snack: None,
                dressing_roll: None,
                trophy: None,
                tackle: None,
                limbs: stride::Limbs::spawn(
                    c,
                    joints,
                    profile.unwrap().species == crate::town_species::Species::Goblin,
                ),
                staff: vec![],
                hood: vec![],
            }
        });
        // Keep save IDs and footprints stable. A given tile always draws the same clump.
        let parts = if o.person.as_ref().is_some_and(|p| p.arena_survivor) {
            &self.models["arena_survivor"]
        } else if matches!(name.as_str(), "rock" | "sedge" | "flowers") {
            let variant = scatter(o.x, o.z) % 10;
            &self.models[&format!("{name}{variant}")]
        } else {
            &self.models[&name]
        };
        let fitted = if o.access_top.is_some() {
            fitted_access_parts(&o.kind, parts, rise)
        } else {
            None
        };
        let parts = fitted.as_deref().unwrap_or(parts);
        if preview_parent.is_none() {
            crate::town_light::lamp(c, root, &o.kind);
        }
        let burning =
            preview_parent.is_none() && matches!(o.kind.as_str(), "Firepit" | "Fireplace");
        if burning {
            let phase = (o.x as f32 * 3.11 + o.z as f32 * 8.79 + o.level as f32).sin() * 19.;
            crate::town_fire::spawn_at(c, root, parts, o.kind == "Fireplace", phase, false,
                Some([o.x, o.z, o.level]));
        }
        // All three boards and the hardware swing together about the left jamb.
        let pivot = vec3(-0.373, 0., 0.48);
        let leaf = (o.kind == "Outhouse").then(|| {
            let mut hinge = c.spawn((
                ChildOf(root),
                Transform::from_translation(pivot),
                Visibility::Inherited,
            ));
            if preview_parent.is_none() {
                hinge.insert(OuthouseDoor { at: o.pos() });
            }
            hinge.id()
        });
        let gate = if preview_parent.is_some() {
            None
        } else if o.kind == "Fence Gate" {
            Some([crate::town_light::gate_leaf(c, root, o, -1.), root])
        } else if o.kind == "Gate" {
            Some([-1., 1.].map(|side| crate::town_light::gate_leaf(c, root, o, side)))
        } else {
            None
        };
        for (piece_index, p) in parts.iter().enumerate() {
            if burning && crate::town_fire::moving(&p.name) {
                continue;
            }
            if let Some(hinge) = leaf
                && (p.name.starts_with("outhouse_door_")
                    || p.name.starts_with("outhouse_latch_")
                    || p.name.starts_with("outhouse_hinge_"))
            {
                let mut part = p.clone();
                part.t.translation -= pivot;
                // Authored boards span x=-0.373..0.037, jambs span -0.38..0.38.
                if p.name.starts_with("outhouse_door_") {
                    part.t.translation.x *= 1.82;
                    part.t.scale.x *= 1.82;
                } else if p.name.starts_with("outhouse_latch_") {
                    part.t.translation.x += 0.34;
                }
                part.place(c, hinge, Vec3::ZERO);
                continue;
            }
            let e = if let Some(v) = &actor {
                let label = p.name.split('_').nth(1).unwrap_or("body");
                let label = crate::town_species::town_joint(label);
                let j = JOINTS
                    .iter()
                    .position(|(key, _)| *key == label)
                    .unwrap_or(0);
                let parent = v.limbs.parent(v.joints, j, p, meshes.unwrap());
                let bone = Bone {
                    key: town_health::key(o),
                    part: v.limbs.part(parent, j),
                };
                c.entity(parent).insert(bone);
                let id = p.place(c, parent, JOINTS[j].1);
                c.entity(id).insert((
                    crate::hit::TownSurface::Actor(bone, parent),
                    LimbVisual { owner: (o.x, o.z, o.level), joint: town_health::joint(bone, p.t.translation) },
                ));
                id
            } else {
                let parent = match (gate, p.name.as_str()) {
                    (Some([left, _]), "gate_left") => left,
                    (Some([_, right]), "gate_right") => right,
                    _ => root,
                };
                p.place(c, parent, offset)
            };
            if preview_parent.is_none() && o.kind == "Water Bucket" && p.name == "water line" {
                c.entity(e).insert(BucketSurface { at: o.pos(), level: o.level, mine: o.mine_floor });
            }
            if preview_parent.is_none()
                && matches!(
                    p.name.as_str(),
                    "sawbench_blade"
                        | "sawbench_tooth"
                        | "sawbench_grip"
                        | "sawbench_grip_top"
                        | "sawbench_grip_base"
                        | "sawbench_socket"
                        | "sawbench_rivet"
                )
            {
                c.entity(e).insert(SawPart(
                    (o.pos(), o.level, o.group, o.mine_floor),
                    p.t.translation - offset,
                ));
            }
            if profile.is_some_and(|p| p.built_in_staff)
                && preview_parent.is_none()
                && p.name.split('_').nth(1) == Some("staff")
                && let Some(v) = actor.as_mut()
            {
                v.staff.push(e);
            }
            if p.name.split('_').nth(1) == Some("hood")
                && let Some(v) = actor.as_mut()
            {
                v.hood.push(e);
            }
            if preview_parent.is_none() {
                if hare.is_some() || mobile.is_some() || tabby.is_some() {
                    let bone = Bone {
                        key: town_health::key(o),
                        part: piece_index,
                    };
                    c.entity(e)
                        .insert((bone, crate::hit::TownSurface::Actor(bone, e)));
                } else if actor.is_none() {
                    let surface =
                        if crate::town_harvest::tree(o) || crate::town_harvest::bush(&o.kind) {
                            crate::hit::TownSurface::Vegetation(o.center(), o.level, o.group)
                        } else if crate::town_harvest::breakable(o) {
                            crate::hit::TownSurface::Container(o.pos(), o.level, o.group)
                        } else {
                            crate::hit::TownSurface::Scenery
                        };
                    c.entity(e).insert(surface);
                }
                if matches!(o.kind.as_str(), "Lamp" | "Lantern") {
                    c.entity(e).insert(bevy::pbr::NotShadowCaster);
                }
                if o.kind != "Stove" || o.smoke != 3 {
                    crate::town_light::bulb(c, e, &p.name);
                }
            }
            if let Some(a) = &mut mobile
                && let Some(k) = p.name.split('_').nth(1)
            {
                a.pieces.push((e, k.to_owned(), p.t));
            }
            if let Some(a) = &mut tabby
                && let Some(label) = p.name.split('_').nth(1)
                && let Some(j) = cat::PARTS.iter().position(|&k| k == label)
            {
                a.parts.push((e, j, p.t));
            }
            if let Some(h) = &mut hare {
                let part = p.name.split('_').nth(1).unwrap();
                let index = PIVOTS.iter().position(|(key, _)| *key == part).unwrap();
                let mut rest = p.t;
                rest.translation -= PIVOTS[index].1;
                h.parts.push((e, index, rest));
            }
            if o.person.as_ref().is_some_and(|p| p.is_undead()) {
                let handle = self
                    .tinted
                    .entry((p.mat.id(), usize::MAX))
                    .or_insert_with(|| {
                        let mat = art::town_undead_material(&p.name, mats.get(&p.mat).unwrap());
                        mats.add(mat)
                    });
                c.entity(e).insert(MeshMaterial3d(handle.clone()));
            } else if o.color != 0
                && let Some(&rgb) = town::COLORS.get(o.color)
            {
                let handle = self.tinted.entry((p.mat.id(), o.color)).or_insert_with(|| {
                    let mut material = mats.get(&p.mat).unwrap().clone();
                    let tint = Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
                    material.base_color = material.base_color.mix(&tint, 0.48);
                    mats.add(material)
                });
                c.entity(e).insert(MeshMaterial3d(handle.clone()));
            }
        }
        if mobile.is_some() || tabby.is_some() || hare.is_some() {
            c.entity(root).insert(CreatureRoot(
                town_health::key(o),
                self.tops[&name] * scale.y,
            ));
        }
        if let Some(a) = mobile {
            c.entity(root).insert(a);
        }
        if let Some(a) = tabby {
            c.entity(root).insert(a);
        }
        if let Some(h) = hare {
            c.entity(root)
                .insert((h, crate::town_ui::labels::ActorAnchor(town_health::key(o))));
        }
        if let Some(v) = actor {
            c.entity(v.joints[1])
                .insert(crate::town_ui::labels::ActorAnchor(town_health::key(o)));
            c.entity(root).insert(v);
        }
        root
    }
}

/// Isolated, origin-centered thumbnail scene. All descendants share the same root.
pub fn placement_y(m: &Map, o: &Object) -> f32 {
    if o.access_top.is_some()
        && let Some(link) = crate::construction::access(m, o)
    {
        return link.foot.y;
    }
    if o.group == 0 {
        return m.base(o) + o.elevation;
    }
    let homes: Vec<_> = m
        .objects
        .iter()
        .filter(|b| town::home(b) && b.group == o.group)
        .collect();
    prop_height(m, o, &homes)
}

pub(crate) fn palisade_preview(
    c: &mut Commands,
    land: &Landscape,
    o: &Object,
    mask: u8,
    frame: Quat,
) -> Entity {
    let root = c.spawn((Transform::IDENTITY, Visibility::Inherited)).id();
    let local = c
        .spawn((
            Transform::from_rotation(frame.inverse()),
            Visibility::Inherited,
            ChildOf(root),
        ))
        .id();
    if o.kind == "Fence" {
        fence::spawn(c, local, &land.models["fence"], mask, true);
        return root;
    }
    palisade::spawn(
        c,
        local,
        &land.models["palisade"],
        mask,
        frame * Quat::from_rotation_y(o.yaw as f32 * FRAC_PI_2),
        true,
    );
    root
}

pub fn placement_preview(
    c: &mut Commands,
    land: &mut Landscape,
    mats: &mut Assets<StandardMaterial>,
    o: &Object,
    rise: f32,
) -> Entity {
    let root = c.spawn((Transform::IDENTITY, Visibility::default())).id();
    land.prop(c, mats, o, 0., rise, Some(root), false, None);
    root
}

pub fn preview(
    c: &mut Commands,
    land: &mut Landscape,
    mats: &mut Assets<StandardMaterial>,
    o: &Object,
) -> Entity {
    let root = c.spawn((Transform::IDENTITY, Visibility::default())).id();
    if PROPS.snapshot().contains(&o.kind.as_str()) {
        land.prop(c, mats, o, 0., town::LEVEL, Some(root), true, None);
        return root;
    }
    let kind = match o.kind.as_str() {
        "Water" => WATER as usize,
        "Sand" => 2,
        "Path" => 1,
        _ => 0,
    };
    let stepped = matches!(o.kind.as_str(), "Raise" | "Dig");
    let n = if stepped { 3 } else { 1 };
    for x in 0..n {
        for z in 0..n {
            let height = match (o.kind.as_str(), x == 1 && z == 1) {
                ("Raise", true) | ("Dig", false) => 0.52,
                ("Raise", false) | ("Dig", true) => 0.16,
                _ => 0.24,
            };
            let span = 1. / n as f32;
            let center = vec3(
                (x as f32 + 0.5) * span - 0.5,
                0.,
                (z as f32 + 0.5) * span - 0.5,
            );
            let top = land.surface(mats, kind, [x, z, 1, 1], 0);
            for (y, h, material) in [(0., height, land.soil.clone()), (height, 0.065, top)] {
                c.spawn((
                    ChildOf(root),
                    Mesh3d(land.block.clone()),
                    MeshMaterial3d(material),
                    Transform::from_translation(center.with_y(y)).with_scale(vec3(span, h, span)),
                ));
            }
        }
    }
    if o.kind == "Water" {
        for p in &land.models["ripple"] {
            p.place(c, root, Vec3::NEG_Y * 0.305);
        }
    }
    root
}

#[derive(Default)]
pub struct Cache {
    // Keep the complete fixed map in simulation, but render only nearby terrain and vegetation.
    arena_view: Option<(IVec2,i32)>,
    fog_layout: u64,
    generation: u64,
    last: Option<(u64, i32, i32, u64)>,
    peel: Option<(i32, Vec<usize>)>,
    terrain_peel: Option<TerrainPeel>,
    patches: HashMap<IVec2, (Patch, Entity)>,
    props: HashMap<[i32; 17], Vec<Entity>>,
    carried: HashMap<usize, (Entity, Object)>,
}
pub fn render(
    edit: Res<crate::editor::Edit>,
    mut c: Commands,
    town: Res<Town>,
    mut land: ResMut<Landscape>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    meshes: Res<Assets<Mesh>>,
    mut cache: Local<Cache>,
    mut lakes: ResMut<Assets<Lake>>,
) {
    let m = &town.map;
    let key = (
        town.revision,
        town.cut,
        m.size,
        m.colony.fauna.creature_revision,
    );
    if !town.active || m.size <= 0 {
        return;
    }
    let _timing = crate::frame_stats::measure(crate::frame_stats::Work::Terrain);
    let generation = crate::vault::models();
    if cache.generation != generation {
        cache.generation = generation;
        for e in cache.props.drain().flat_map(|(_, es)| es) {
            c.entity(e).try_despawn();
        }
        for (_, (e, _)) in cache.carried.drain() {
            c.entity(e).try_despawn();
        }
        cache.last = None;
    }
    // Water moves even when the terrain cache is unchanged.
    let mut wakes = [Vec4::ZERO; 4];
    if let Some(h) = crate::town_fauna::ridden(m) {
        let f = &m.colony.fauna;
        let horse = &f.animals[h];
        let wake = |p: Vec3, angle: f32| {
            let strength = (horse.pace / 3.).min(1.)
                * ((crate::town_fauna::immersion(m, p) - 0.1) / 0.5).clamp(0., 1.);
            if strength > 0. {
                vec4(p.x, p.z, angle.sin() * strength, angle.cos() * strength)
            } else {
                Vec4::ZERO
            }
        };
        for (slot, cart) in wakes.iter_mut().zip(
            f.carts
                .iter()
                .filter(|c| crate::town_fauna::cart_horse(c) == Some(h)),
        ) {
            *slot = wake(cart.position, cart.heading);
        }
    }
    let float_wave = edit.player.as_ref().map_or(Vec4::ZERO, |p| {
        if let Some((at, seconds)) = p.release_toss() {
            let age = seconds - fishing_pose::RELEASE_IMPACT;
            if age >= 0. {
                return vec4(at.x, at.z, (age / 0.5).min(1.), 1.65);
            }
        }
        p.float_wave()
    });
    for handle in &land.lakes {
        if lakes.get(handle).is_some_and(|lake| {
            lake.extension.travel != m.drift.waves
                || lake.extension.wakes != wakes
                || lake.extension.float_wave != float_wave
        }) {
            let ext = &mut lakes.get_mut(handle).unwrap().extension;
            ext.travel = m.drift.waves;
            ext.wakes = wakes;
            ext.float_wave = float_wave;
        }
    }
    let mut carrying = std::collections::HashSet::new();
    let mut carry_changed = false;
    if !town.editor_only && m.view_floor.is_none() {
        for (index, worker) in crate::town_colony::relocation_carriers(m) {
            let object = &m.objects[index];
            carrying.insert(index);
            let facing = Quat::from_rotation_y(worker.heading);
            let grip = crate::town_colony::Person::stock_grip(worker.stock_reach().unwrap_or(0.));
            let at = worker.position + facing * (grip + Vec3::Z * 0.25);
            let pose = Transform::from_translation(at)
                .with_rotation(facing)
                .with_scale(Vec3::splat(0.65));
            if let Some((entity, model)) = cache.carried.get(&index) {
                if model == object {
                    c.entity(*entity).insert(pose);
                    continue;
                }
                c.entity(*entity).try_despawn();
            }
            let entity = c.spawn((TownRoot, pose, Visibility::Inherited)).id();
            land.prop(
                &mut c,
                &mut mats,
                object,
                0.,
                town::LEVEL,
                Some(entity),
                false,
                Some(&meshes),
            );
            cache.carried.insert(index, (entity, object.clone()));
            carry_changed = true;
        }
    }
    cache.carried.retain(|index, (entity, _)| {
        let keep = carrying.contains(index);
        if !keep {
            c.entity(*entity).try_despawn();
            carry_changed = true;
        }
        keep
    });
    let previous_peel = cache.terrain_peel;
    let next_peel = town.terrain_peel;
    let peel_changed = previous_peel != next_peel;
    let next_view: Option<(IVec2, i32)> = None;
    let moved = cache.arena_view != next_view || cache.fog_layout != m.fog.layout;
    cache.fog_layout = m.fog.layout;
    cache.arena_view=next_view;
    let nearby=|origin:IVec2|next_view.is_none_or(|(p,r)|(origin-p).abs().max_element()<=r);
    if !moved && !carry_changed && !peel_changed && cache.last == Some(key) && cache.peel == town.peel {
        return;
    }
    cache.peel.clone_from(&town.peel);
    cache.terrain_peel = next_peel;
    if cache.last.map(|p| p.2) != Some(m.size) {
        for (_, (_, e)) in cache.patches.drain() {
            c.entity(e).despawn();
        }
    }
    let terrain_changed =
        cache.last.map(|p| p.0) != Some(town.revision) || cache.patches.is_empty();
    if moved || terrain_changed || peel_changed {
        cache.patches.retain(|origin, (_, entity)| {
            if m.inside(*origin) && nearby(*origin) && m.fog.drawn(*origin) { return true; }
            c.entity(*entity).try_despawn();
            false
        });
        for z in (0..m.size).step_by(SIDE as usize) {
            for x in (0..m.size).step_by(SIDE as usize) {
                let origin = m.world_center + IVec2::new(x - m.size / 2, z - m.size / 2);
                if !nearby(origin) || !m.fog.drawn(origin) {continue}
                let size = IVec2::new(SIDE.min(m.size - x), SIDE.min(m.size - z));
                if !terrain_changed && cache.patches.contains_key(&origin)
                    && ![previous_peel, next_peel]
                        .into_iter()
                        .flatten()
                        .any(|peel| peel.overlaps_patch(origin, size))
                {
                    continue;
                }
                let patch = std::array::from_fn(|idx| {
                    sample(
                        m,
                        origin.x + idx as i32 % SIDE,
                        origin.y + idx as i32 / SIDE,
                        next_peel,
                    )
                });
                if cache.patches.get(&origin).is_some_and(|p| p.0 == patch) {
                    continue;
                }
                let entity = land.patch(&mut c, &mut mats, &patch, origin, size);
                if let Some((_, e)) = cache.patches.insert(origin, (patch, entity)) {
                    c.entity(e).despawn();
                }
            }
        }
    }
    let props = PROPS.snapshot();
    let mut old = std::mem::take(&mut cache.props);
    let homes: Vec<_> = m
        .objects
        .iter()
        .filter(|o| town::home(o) || o.kind == "Floor")
        .collect();
    for o in m.objects.iter().enumerate().filter_map(|(i, o)| {
        (!carrying.contains(&i) && (o.level <= town.cut_at(i) || o.kind == "Villager")).then_some(o)
    }) {
        // Keep moving actors in simulation even if their original spawn is dark.
        if o.person.is_none() && o.group == 0 && !o.diagonal
            && !matches!(o.kind.as_str(), "Villager" | "Bird" | "Hare" | "Squirrel")
            && o.kind != crate::town_fauna::CAT && !crate::town_fauna::resident(&o.kind)
            && !m.fog.drawn(o.pos()) && !o.tiles().any(|at| m.fog.drawn(at))
        { continue; }
        if !nearby(o.pos()) && (crate::town_harvest::tree(o) || crate::town_harvest::bush(&o.kind) || o.kind=="Rock") {continue}
        if o.kind != "Villager" && !crate::construction::terrain_access_visible(m, o) {
            if let Some(peel) = next_peel {
                if !peel.shows_object(m, o) {
                    continue;
                }
            } else if o.mine_floor != m.view_floor
                && !(m
                    .mine_band()
                    .is_some_and(|(bottom, _)| Some(bottom) == m.view_floor)
                    && o.mine_floor.is_some_and(|h| Some(h - 1) == m.view_floor))
            {
                continue;
            }
        }
        if crate::town_fish::placed_eel(m, o) {
            continue;
        }
        let Some(i) = props.iter().position(|&p| o.kind == p) else {
            continue;
        };
        let (y, rise) = if o.access_top.is_some()
            && let Some(link) = crate::construction::access(m, o)
        {
            (link.foot.y, link.head.y - link.foot.y)
        } else {
            (prop_height(m, o, &homes), town::LEVEL)
        };
        let frame = m.frame(o);
        let tilled = tilled_grain(m, o);
        let links = palisade::links(m, o);
        let id = [
            i as i32,
            links as i32,
            o.x * 2 + o.half[0] as i32,
            o.z * 2 + o.half[1] as i32,
            o.w,
            o.d,
            o.yaw,
            o.color as i32,
            y.to_bits() as i32,
            rise.to_bits() as i32,
            i32::from(o.access_top.is_some()),
            i32::from(o.mine_floor.is_some()),
            frame.translation.x.to_bits() as i32,
            frame.translation.z.to_bits() as i32,
            frame.rotation.y.to_bits() as i32,
            // A new founder may share the previous map's spawn tile and species.
            // Bare bodies have different meshes, independent of wearable gear.
            i32::from(o.person.as_ref().is_some_and(|p| p.arena_survivor)),
            if o.kind == "Villager" {
                let key = crate::town_species::of(o).placement_key;
                -(props.iter().position(|k| *k == key).unwrap_or(0) as i32) - 1
            } else if crate::settlement::is_crop(&o.kind) {
                i32::from(tilled)
            } else if crate::town_harvest::fruit_plant(&o.kind) {
                crate::town_harvest::bush_size(o).to_bits() as i32
            } else {
                o.smoke as i32
            },
        ];
        let e = old.get_mut(&id).and_then(Vec::pop).unwrap_or_else(|| {
            if links != 0 {
                let root = c
                    .spawn((
                        TownRoot,
                        Transform::from_translation(o.center().with_y(y)),
                        Visibility::Inherited,
                    ))
                    .id();
                let facing = frame.rotation * Quat::from_rotation_y(o.yaw as f32 * FRAC_PI_2);
                if o.kind == "Fence" {
                    fence::spawn(&mut c, root, &land.models["fence"], links, false);
                    return root;
                }
                palisade::spawn(&mut c, root, &land.models["palisade"], links, facing, false);
                return root;
            }
            let id = land.prop(&mut c, &mut mats, o, y, rise, None, false, Some(&meshes));
            if tilled {
                land.grain.bed(&mut c, id);
            }
            if frame == Transform::IDENTITY {
                return id;
            }
            let parent = c.spawn((TownRoot, frame, Visibility::Inherited)).id();
            c.entity(id).remove::<TownRoot>().insert(ChildOf(parent));
            parent
        });
        cache.props.entry(id).or_default().push(e);
    }
    for e in old.into_values().flatten() {
        c.entity(e).despawn();
    }
    cache.last = Some(key);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn berry_clusters_grow_in_place_and_preview_matches_pickup() {
        let mut meshes = Assets::default();
        let mut mats = Assets::default();
        let berries = art::read(
            include_bytes!("../../assets/models/forage/berries/berries.glb"),
            &mut meshes,
            &mut mats,
        );
        assert_eq!(berries.len(), 5);
        let mut last = berry_clusters(Fruit::Bare);
        for stage in [Fruit::Small, Fruit::Growing, Fruit::Ripe] {
            let next = berry_clusters(stage);
            for (old, new) in last.iter().zip(&next) {
                assert_eq!(old.translation, new.translation);
                assert!(new.scale.x > old.scale.x);
            }
            let parts = berry_parts(stage, &berries, &mut mats);
            assert_eq!(
                parts
                    .iter()
                    .zip(&berries)
                    .filter(|(a, b)| a.mat != b.mat)
                    .count(),
                if stage == Fruit::Ripe { 0 } else { 3 }
            );
            last = next;
        }
        assert!(
            crate::town_icons::Icons::default()
                .item(crate::inventory::BERRIES)
                .is_some()
        );
    }

    #[test]
    fn a_flat_patch_batches_but_painted_steps_keep_their_footprints() {
        let mut patch = std::array::from_fn(|_| Cell::default());
        let mut count = 0;
        rectangles(&patch, 4, 4, |_, _, w, d, _| {
            assert_eq!((w, d), (4, 4));
            count += 1;
        });
        assert_eq!(count, 1);
        patch[5].height = 2;
        patch[6].kind = WATER;
        patch[8].kind = 1;
        patch[9].kind = 1;
        let mut visits = [0; 16];
        rectangles(&patch, 4, 4, |x, z, w, d, value| {
            for j in z..z + d {
                for i in x..x + w {
                    let idx = (j * 4 + i) as usize;
                    assert!(value == &patch[idx]);
                    visits[idx] += 1;
                }
            }
        });
        assert_eq!(visits, [1; 16]);
    }

    #[test]
    fn mined_bank_mesh_keeps_the_roof_and_separate_voids() {
        let mut m = Map::blank(8);
        let at = ivec2(1, 1);
        let solid = sample(&m, 1, 1, None);
        m.cell(at).hollows = vec![[-4, -3], [-2, -1]];
        let mined = sample(&m, 1, 1, None);
        assert!(mined != solid);
        assert_eq!(mined.height, solid.height);
        assert_eq!(
            soil_bands(&mined, -0.085).collect::<Vec<_>>(),
            [[-32.0, -1.0], [-0.75, -0.5], [-0.25, -0.085]]
        );
    }

    #[test]
    fn zoom_cutaway_opens_nearby_caves_but_keeps_water_visible() {
        let mut m = Map::blank(24);
        for x in [0, 1, 7] {
            m.cell(ivec2(x, 0)).add_floor(-12);
        }
        let cave = TerrainPeel::for_camera(&m, IVec2::ZERO, 10., None).unwrap();
        assert_eq!(sample(&m, 0, 0, Some(cave)).height, -12);
        assert_eq!(sample(&m, 1, 0, Some(cave)).height, -12);
        let rim = sample(&m, 2, 0, Some(cave));
        assert!(rim.rock);
        assert_eq!(rim.height, -12);
        assert_eq!(sample(&m, 6, 0, Some(cave)).height, 0);
        assert_eq!(sample(&m, 0, 0, None).height, 0);
        assert!(TerrainPeel::for_camera(&m, IVec2::ZERO, 14., Some(cave)).is_none());

        for x in [-1, -8] {
            let tile = m.cell(ivec2(x, 0));
            tile.kind = "Water".into();
            tile.depth = 6;
        }
        for zoom in [2.5, 9., 12., 13.5] {
            for previous in [None, Some(cave)] {
                assert!(TerrainPeel::for_camera(&m, IVec2::NEG_X, zoom, previous).is_none());
            }
        }
        let water = sample(&m, -1, 0, Some(cave));
        assert!(water == sample(&m, -1, 0, None));
        assert_eq!(water.kind, WATER);
        assert_eq!(water.depth, 6);
        assert_eq!(m.water_depth(IVec2::NEG_X), 6);
        m.view_floor = Some(-12);
        assert!(TerrainPeel::for_camera(&m, IVec2::ZERO, 10., Some(cave)).is_none());
    }

    #[test]
    fn floor_lock_opens_cave_at_selected_depth_without_cutting_distant_land() {
        let mut map = Map::blank(32);
        for x in [0, 1, 8] {
            let tile = map.cell(ivec2(x, 0));
            tile.hollows = vec![[-24, -15], [-12, -4]];
        }
        assert!(TerrainPeel::nearby_floors(&map, IVec2::ZERO).contains(&-24));
        let auto = TerrainPeel::for_camera(&map, IVec2::ZERO, 12., None).unwrap();
        assert_eq!(
            TerrainPeel::for_camera(&map, IVec2::X, 13., Some(auto)),
            Some(auto)
        );
        map.view_floor = Some(-24);
        assert_eq!(sample(&map, 8, 0, Some(auto)).height, 0);
        let lock = TerrainPeel::for_floor(IVec2::ZERO, -24, Some(auto));
        assert_eq!(TerrainPeel::for_floor(IVec2::X, -24, Some(lock)), lock);
        assert_eq!(sample(&map, 1, 0, Some(lock)).height, -24);
        assert!(sample(&map, 2, 0, Some(lock)).section);
        assert_eq!(sample(&map, 8, 0, Some(lock)).height, 0);
        assert_eq!(lock.grid_height(&map, ivec2(2, 0)), Some(-5750));
        map.view_floor = None;
        assert_eq!(
            TerrainPeel::for_camera(&map, IVec2::ZERO, 10., Some(lock)),
            Some(auto)
        );
    }

    #[test]
    fn water_and_dry_land_have_one_shared_bank_across_a_patch_boundary() {
        let mut m = Map::blank(8);
        m.cell(ivec2(-1, 0)).kind = "Water".into();
        assert_eq!(sample(&m, -1, 0, None).shore, 15);
        m.cell(ivec2(0, 0)).kind = "Water".into();
        assert_eq!(sample(&m, -1, 0, None).shore, 13);
        assert_eq!(sample(&m, 0, 0, None).shore, 7);
    }
}

// Local joint centers from work/wildlifeRig.js. Animate the original GLB
// pieces around these pivots without modifying the meshes.
pub(crate) const PIVOTS: [(&str, Vec3); 9] = [
    ("body", vec3(0., 0.26, 0.)),
    ("head", vec3(0., 0.32, 0.18)),
    ("tail", vec3(0., 0.25, -0.34)),
    ("earL", vec3(0.085, 0.485, 0.24)),
    ("earR", vec3(-0.085, 0.485, 0.24)),
    ("foreL", vec3(0.105, 0.22, 0.18)),
    ("foreR", vec3(-0.105, 0.22, 0.18)),
    ("hindL", vec3(0.145, 0.245, -0.16)),
    ("hindR", vec3(-0.145, 0.245, -0.16)),
];

// Hares and swimmers move independently during Update. Read their final root
// positions before Bevy propagates visibility to meshes, labels and picking.
pub(crate) fn wildlife_visibility(
    town: Res<Town>,
    edit: Res<crate::editor::Edit>,
    mut roots: Query<
        (
            &Transform,
            Option<&crate::town_fish::Catch>,
            &mut Visibility,
        ),
        Or<(
            With<Hare>,
            With<CreatureRoot>,
            With<crate::town_fish::WaterCreature>,
        )>,
    >,
) {
    for (pose, catch, mut visibility) in &mut roots {
        let caught = catch
            .is_some_and(|c| town.map.caught.contains(&c.key) || town.map.held_fish == Some(c.key));
        let unseen = edit
            .player
            .as_ref()
            .is_some_and(|p| !p.sees(pose.translation, 0));
        visibility.set_if_neq(if caught || unseen || !town.map.fog.live(pose.translation) || town.map.view_floor.is_some() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

#[derive(Component, Default)]
pub(crate) struct YardCat {
    key: town_health::Key,
    parts: Vec<(Entity, usize, Transform)>,
}
#[derive(Component, Default)]
pub(crate) struct Hare {
    key: town_health::Key,
    phase: f32,
    parts: Vec<(Entity, usize, Transform)>,
}
#[derive(Component, Default)]
pub(crate) struct Canopy {
    pub(crate) height: f32,
    pub(crate) radius: f32,
    char_level: u8,
    fade: f32,
    originals: Vec<(Entity, Mat)>,
}

impl Canopy {
    fn obscures(&self, offset: Vec3, eye: Vec2, slope: f32) -> bool {
        let along = offset.xz().dot(eye);
        let side = offset.xz().perp_dot(eye);
        let reach = self.radius + 0.23;
        if side.abs() >= reach {
            return false;
        }
        let span = (reach * reach - side * side).sqrt();
        // Intersect the camera rays from the character's feet through their head.
        along + span > 0.
            && (along - span).max(0.) * slope + 0.12 < offset.y + self.height
            && (along + span) * slope + 1.8 > offset.y
    }
}

fn fade_trees(
    town: Res<Town>,
    edit: Res<crate::editor::Edit>,
    time: Res<Time>,
    mut trees: Query<(&mut Transform, &Children, &mut Canopy, Option<&BushFruit>, &Sway)>,
    mut visibility: Query<&mut Visibility>,
    mut pieces: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut variants: Local<HashMap<(AssetId<StandardMaterial>, u8), Mat>>,
) {
    let eye = (Quat::from_rotation_y(town.yaw) * Vec3::Z).xz();
    let slope = edit.pitch.tan();
    for (mut root, children, mut tree, fruit, sway) in &mut trees {
        let char_level = 0;
        let falling = false;
        let _ = sway;
        let hide = town.active && !falling
            && edit
                .player
                .as_ref()
                .is_some_and(|p| tree.obscures(root.translation - p.position, eye, slope));
        if !hide && tree.fade == 0. && char_level == tree.char_level {
            continue;
        }
        let previous = tree.fade.round() as u8;
        tree.fade = (tree.fade + time.delta_secs() * if hide { 70. } else { -46. }).clamp(0., 10.);
        let step = tree.fade.round() as u8;
        if let Some(cluster) = fruit.and_then(|f| f.clusters)
            && let Ok(mut vis) = visibility.get_mut(cluster)
        {
            *vis = if step >= 6 {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
        }
        if step == previous && char_level == tree.char_level {
            continue;
        }
        tree.char_level = char_level;
        if tree.originals.is_empty() {
            for child in children.iter() {
                if let Ok(mat) = pieces.get(child) {
                    tree.originals.push((child, mat.0.clone()));
                }
            }
        }
        for (child, base) in &tree.originals {
            let Ok(mut piece) = pieces.get_mut(*child) else {
                continue;
            };
            if step == 0 && char_level == 0 {
                piece.0 = base.clone();
            } else if let Some(source) = mats.get(base) {
                let mut faded = source.clone();
                if char_level > 0 {
                    let u = char_level as f32 / 12.;
                    faded.base_color = faded.base_color.mix(&Color::srgb_u8(12, 10, 9), u);
                    faded.reflectance *= 1. - 0.93 * u;
                    faded.perceptual_roughness = 1.;
                }
                if step > 0 {
                    faded.alpha_mode = AlphaMode::Blend;
                    faded.base_color.set_alpha(1. - 0.093 * step as f32);
                }
                piece.0 = variants
                    .entry((base.id(), step + 11 * char_level))
                    .or_insert_with(|| mats.add(faded))
                    .clone();
            }
        }
    }
}

#[test]
fn tree_fade_follows_camera_and_clears_above_crown() {
    let tree = Canopy {
        height: 4.,
        radius: 1.,
        ..default()
    };
    assert!(tree.obscures(Vec3::Z * 2., Vec2::Y, 1.));
    assert!(!tree.obscures(Vec3::Z * 2., -Vec2::Y, 1.));
    assert!(!tree.obscures(Vec3::Z * 2., Vec2::X, 1.));
    assert!(!tree.obscures(Vec3::Z * 2., Vec2::Y, 6.));
}

#[derive(Component)]
struct Sway {
    rotation: Quat,
    flexibility: f32,
    // Contact radius and maximum deflection in radians.
    brush: Option<(f32, f32)>,
}

fn hare_pose(t: f32, phase: f32, swimming: bool) -> [Transform; 9] {
    let mut pose = PIVOTS.map(|(_, p)| Transform::from_translation(p));
    let pulse = |x: f32| (std::f32::consts::PI * x.clamp(0., 1.)).sin().powi(2);
    let lift = if swimming {
        0.35
    } else {
        4. * phase * (1. - phase)
    };
    let launch = if swimming {
        (t * 11.).sin()
    } else {
        (std::f32::consts::TAU * phase).sin()
    };
    let breath = (4.6 * t).sin() * 0.007;
    pose[0].translation.y += breath;
    pose[0].rotation = Quat::from_rotation_x(-0.15 * launch);
    pose[1].translation.y += breath;
    pose[1].rotation = Quat::from_rotation_y(0.18 * (2.2 * t).sin())
        * Quat::from_rotation_x(0.045 * (3. * t).sin() - 0.11 * launch);
    pose[2].rotation = Quat::from_rotation_x(0.15 * (t * 6.).sin() + 0.28 * lift);
    for (i, sign) in [1., -1.].into_iter().enumerate() {
        let twitch = pulse((t + sign * 0.37).rem_euclid(2.8) / 0.34);
        pose[3 + i].translation = pose[1].transform_point(PIVOTS[3 + i].1 - PIVOTS[1].1);
        pose[3 + i].rotation = pose[1].rotation
            * Quat::from_rotation_x(-0.35 * lift - 0.18 * twitch)
            * Quat::from_rotation_z(sign * (0.06 + 0.28 * twitch));
        pose[5 + i].rotation = Quat::from_rotation_x(0.41 * launch + 0.19 * lift);
        pose[7 + i].rotation = Quat::from_rotation_x(0.36 * launch - 0.18 * lift);
    }
    if swimming {
        for j in [1, 3, 4] {
            pose[j].translation.y += 0.05;
        }
        for j in [6, 8] {
            pose[j].rotation = pose[j].rotation.inverse();
        }
    }
    pose
}

fn animate(
    town: Res<Town>,
    edit: Res<crate::editor::Edit>,
    mut was_touching: Local<bool>,
    menu: Res<crate::menu::Menu>,
    time: Res<Time>,
    mut elapsed: Local<f32>,
    mut wind: Local<f32>,
    residents: Query<(Entity, &residents::Resident)>,
    cats: Query<(Entity, &YardCat)>,
    hares: Query<(Entity, &Hare)>,
    plants: Query<(Entity, &Sway)>,
    mut transforms: Query<&mut Transform>,
) {
    if !town.active || menu.open {
        return;
    }
    let dt = time.delta_secs().min(0.08);
    *elapsed += dt;
    let t = *elapsed;
    residents::animate(&town, t, &residents, &mut transforms);
    for (root, a) in &cats {
        let Some(o) = town
            .map
            .objects
            .iter()
            .find(|o| o.kind == crate::town_fauna::CAT && town_health::key(o) == a.key)
        else {
            continue;
        };
        if let Some(h) = &o.hop
            && let Ok(mut tr) = transforms.get_mut(root)
        {
            tr.translation = h.position;
            tr.rotation = Quat::from_rotation_y(h.heading);
        }
        let phase = o
            .hop
            .as_ref()
            .filter(|h| h.phase > 0.)
            .map(|h| h.phase * 2.);
        let asleep = crate::town_fauna::sleeping(o);
        if let Ok(mut tr) = transforms.get_mut(root) {
            tr.scale = Vec3::splat(crate::town_fauna::creatures::scale(o));
            tr.scale.y *= if asleep {
                0.7 + 0.015 * (t * 3.).sin()
            } else {
                1.
            };
        }
        let pose = cat::pose(if asleep { 0. } else { t }, phase);
        for &(e, j, rest) in &a.parts {
            if let Ok(mut part) = transforms.get_mut(e) {
                *part = pose[j].mul_transform(rest);
            }
        }
    }
    for (root, h) in &hares {
        let Some(o) = town
            .map
            .objects
            .iter()
            .find(|o| matches!(o.kind.as_str(),"Hare"|"Squirrel") && town_health::key(o) == h.key)
        else {
            continue;
        };
        let dead = o.dead();
        if let Ok(mut tr) = transforms.get_mut(root) {
            if let Some(hop) = &o.hop {
                tr.translation = hop.position;
                tr.rotation = Quat::from_rotation_y(hop.heading);
            }
            let size=if o.kind=="Squirrel"{0.68}else{0.87};
            tr.scale = Vec3::splat(size * crate::town_fauna::creatures::scale(o));
        }
        let mut pose = if dead {
            PIVOTS.map(|(_, p)| Transform::from_translation(p))
        } else {
            hare_pose(
                t + h.phase,
                o.hop.as_ref().map_or(0., |v| v.phase),
                o.hop.as_ref().is_some_and(|v| v.swimming),
            )
        };
        if crate::town_fauna::sleeping(o) {
            pose[1].rotation *= Quat::from_rotation_x(0.5);
            pose[1].translation.y -= 0.06;
        }
        for &(entity, index, rest) in &h.parts {
            if let Ok(mut part) = transforms.get_mut(entity) {
                *part = pose[index].mul_transform(rest);
            }
        }
    }
    let falling = town
        .map
        .objects
        .iter()
        .any(|o| o.harvest.as_ref().is_some_and(|s| s.fall > 0.));
    if falling {
        for (entity, sway) in &plants {
            if let Ok(mut tr) = transforms.get_mut(entity)
                && let Some(rot) = crate::town_harvest::falling(&town.map, tr.translation)
            {
                tr.rotation = rot * sway.rotation;
            }
        }
    }
    let search = edit.player.as_ref().and_then(|p| p.rustling());
    let passing = edit.player.as_ref().filter(|a| a.brush > 0.005);
    let touching = search.is_some() || passing.is_some();
    let reset = std::mem::replace(&mut *was_touching, touching);
    if town.weather_paused && !touching && !reset {
        return;
    }
    let t = town.weather_time;
    let flow = crate::breeze::velocity(t);
    let target = town.weather[0].clamp(0, 100) as f32 / 100.;
    if *wind == 0. && target == 0. && !touching && !reset {
        return;
    }
    *wind = wind.lerp(target, 1. - (-dt * 5.).exp());
    if *wind < 0.0001 {
        *wind = 0.;
    }
    for (entity, sway) in &plants {
        let Ok(mut tr) = transforms.get_mut(entity) else {
            continue;
        };
        if falling && crate::town_harvest::falling(&town.map, tr.translation).is_some() {
            continue;
        }
        let phase = tr.translation.dot(vec3(0.84, 0., 0.21));
        let gust = 0.56 + 0.44 * (t * 2.7 - phase).sin() + 0.24 * (t * 5.3 - phase * 1.62).sin();
        let mut lean = gust * sway.flexibility * *wind;
        if let Some((at, u)) = search
            && tr.translation.distance_squared(at) < 0.001
        {
            let (weight, phase) = search_motion(u);
            lean += weight * (0.14 * phase.sin() + 0.045 * (phase * 3.).sin());
        }
        let mut bend = flow * lean;
        if let (Some(a), Some((radius, amplitude))) = (passing, sway.brush) {
            let offset = tr.translation - a.position;
            if offset.y.abs() < 0.8 && offset.xz().length_squared() < radius * radius {
                let forward = a.velocity.xz().normalize_or_zero();
                let side = vec2(forward.y, -forward.x);
                let across = (offset.xz().dot(side) / radius * 2.).clamp(-1., 1.);
                let contact = crate::pose::ramp(radius, radius * 0.25, offset.xz().length());
                let sweep = (a.distance * std::f32::consts::TAU).sin();
                bend += (side * (0.8 * across + 0.32 * sweep) + forward * 0.56)
                    * (amplitude * a.brush * contact);
            }
        }
        tr.rotation = Quat::from_rotation_x(bend.y)
            * Quat::from_rotation_z(-bend.x)
            * sway.rotation;
    }
}

// Model-space pivots from the web villagerRig. Both boots face +Z.
const JOINTS: [(&str, Vec3); 6] = [
    ("body", vec3(0., 0.62, 0.)),
    ("head", vec3(0., 1.21, 0.)),
    ("armL", vec3(0.328, 1.09, 0.)),
    ("armR", vec3(-0.328, 1.09, 0.)),
    ("legL", vec3(0.133, 0.62, 0.)),
    ("legR", vec3(-0.133, 0.62, 0.)),
];

struct Tackle {
    joints: [Entity; fishing_pose::COUNT],
    cords: Vec<Entity>,
    load: usize,
}

#[derive(Component)]
pub(crate) struct Villager {
    snack: Option<(Entity, bool)>,
    dressing_roll: Option<(Entity, usize)>,
    trophy: Option<Entity>,
    tackle: Option<Tackle>,
    pub(crate) key: (i32, i32, i32),
    origin: Vec3,
    joints: [Entity; 6],
    limbs: stride::Limbs,
    staff: Vec<Entity>,
    hood: Vec<Entity>,
}

#[derive(Component)]
struct LimbVisual { owner: (i32, i32, i32), joint: usize }

fn search_motion(u: f32) -> (f32, f32) {
    let ramp = (u.min(1. - u) * 6.).clamp(0., 1.);
    (
        ramp * ramp * (3. - 2. * ramp),
        u * std::f32::consts::TAU * 4.,
    )
}

fn apple_pose(pose: &mut [Transform; 6], progress: f32) {
    let (weight, phase) = search_motion(progress);
    pose[1].rotation *= Quat::from_rotation_x(-0.42 * weight);
    for (arm, side) in pose[2..4].iter_mut().zip([1., -1.]) {
        let reach = -2.28 - 0.48 * side * phase.sin();
        let rotation = Quat::from_euler(EulerRot::XYZ, reach, 0., -side * 0.19);
        arm.rotation = arm.rotation.slerp(rotation, weight);
    }
}

#[derive(Component)]
struct SawPart((IVec2, i32, u64, Option<i32>), Vec3);

fn saw_stroke(progress: f32) -> f32 {
    (progress * std::f32::consts::TAU * 4.).sin()
}

fn saw_motion(t: Res<Town>, mut parts: Query<(&SawPart, &mut Transform)>) {
    if !t.active || parts.is_empty() {
        return;
    }
    let mut strokes = HashMap::new();
    for p in t.map.objects.iter().filter_map(|o| o.person.as_ref()) {
        if let Some(i) = p.cooking_at()
            && let Some(crate::town_colony::WorkPose::Saw(progress)) = p.work_pose(&t.map)
        {
            let o = &t.map.objects[i];
            strokes.insert(
                (o.pos(), o.level, o.group, o.mine_floor),
                saw_stroke(progress),
            );
        }
    }
    for (part, mut tr) in &mut parts {
        tr.translation =
            part.1 + vec3(0.072, -0.008, 0.) * strokes.get(&part.0).copied().unwrap_or(0.);
    }
}

fn saw_pose(pose: &mut [Transform; 6], progress: f32) {
    let stroke = saw_stroke(progress);
    let hip = pose[0].translation;
    let lean = Quat::from_rotation_x(0.61 + 0.09 * stroke);
    pose[0].rotation = lean * pose[0].rotation;
    for joint in &mut pose[1..4] {
        joint.translation = hip + lean * (joint.translation - hip);
    }
    pose[1].rotation *= Quat::from_rotation_x(0.35);
    pose[2].rotation = Quat::from_euler(EulerRot::XYZ, -0.85, 0., -0.17);
    pose[3].rotation = Quat::from_euler(EulerRot::XYZ, -0.96 - 0.17 * stroke, 0., 0.16);
}

// Brace with the left arm and drive the hammer down on each completed course.
fn build_pose(pose: &mut [Transform; 6], progress: f32) {
    let strike = crate::town_colony::BUILD_HITS
        .into_iter()
        .map(|center| {
            let u = (1. - (progress - center).abs() / 0.105).clamp(0., 1.);
            u * u * (3. - 2. * u)
        })
        .fold(0., f32::max);
    let dip = strike;
    let hip = pose[0].translation;
    let bend = Quat::from_rotation_x(0.14 + dip * 0.53);
    pose[0].translation = hip - Vec3::Y * dip * 0.075;
    pose[0].rotation = bend * pose[0].rotation;
    let bent_hip = pose[0].translation;
    for joint in &mut pose[1..4] {
        joint.translation = bent_hip + bend * (joint.translation - hip);
    }
    pose[1].rotation *= Quat::from_rotation_x(-0.1 * dip);
    pose[2].rotation = Quat::from_euler(EulerRot::XYZ, -0.97 + strike * 0.36, 0., 0.16);
    let ready = Quat::from_euler(EulerRot::XYZ, -2.34, 0., -0.14);
    let hit = Quat::from_euler(EulerRot::XYZ, -0.75, 0., 0.14);
    pose[3].rotation = ready.slerp(hit, strike);
}

fn stock_pose(pose: &mut [Transform; 6], reach: f32, holds_stock: bool) {
    let bend = Quat::from_rotation_x(0.82 * reach);
    let hip = pose[0].translation;
    let lowered = hip - Vec3::Y * (0.12 * reach);
    pose[0].translation = lowered;
    pose[0].rotation = bend * pose[0].rotation;
    for joint in &mut pose[1..4] {
        joint.translation = lowered + bend * (joint.translation - hip);
    }
    pose[1].rotation *= Quat::from_rotation_x(0.38 * reach);
    let grip = crate::town_colony::Person::stock_grip(reach);
    for (arm, side) in pose[2..4].iter_mut().zip([1., -1.]) {
        let to_grip = grip + Vec3::X * (side * 0.13) - arm.translation;
        let aim = Quat::from_rotation_arc(Vec3::NEG_Y, to_grip.normalize());
        arm.rotation = arm
            .rotation
            .slerp(aim, if holds_stock { 1. } else { reach });
    }
}

fn brush_aside(pose: &mut [Transform; 6], elbows: &mut [Transform], cycles: f32, weight: f32, weapon: usize, lateral: f32) {
    let phase = cycles * std::f32::consts::TAU;
    let bend = Quat::from_rotation_y(-0.12 * phase.cos() * weight)
        * Quat::from_rotation_x(0.18 * weight);
    let hip = pose[0].translation;
    pose[0].rotation = bend * pose[0].rotation;
    for joint in &mut pose[1..4] {
        joint.translation = hip + bend * (joint.translation - hip);
    }
    for (j, side) in [1., -1.].into_iter().enumerate() {
        // A bow occupies the left hand. Other held items use the right.
        if weapon != 3 && j == usize::from(weapon != 1) { continue; }
        let outward = 0.5 + 0.5 * side * phase.sin();
        let reach = 0.5 + 0.5 * side * phase.cos();
        // Reach toward the centre, sweep outwards, then fold the elbow to recover.
        let arm = &mut pose[2 + j];
        let sweep = (-0.48 + 1.52 * outward + side * lateral * 0.56).clamp(-0.48, 1.52);
        let rotation = Quat::from_rotation_y(side * sweep)
            * Quat::from_rotation_x(-0.32 - 0.83 * reach);
        arm.rotation = arm.rotation.slerp(rotation, weight);
        let pin = Vec3::NEG_Y * 0.20;
        let elbow = elbows[j].rotation.slerp(Quat::from_rotation_x(-0.88 + 0.68 * reach), weight);
        elbows[j] = Transform::from_translation(pin - elbow * pin).with_rotation(elbow);
    }
}

#[test]
fn brushing_sweeps_outward_without_moving_boots_or_occupied_arm() {
    let rest = JOINTS.map(|(_, p)| Transform::from_translation(p));
    let hand = |cycles, weapon, j: usize| {
        let mut pose = rest;
        let mut elbows = [Transform::IDENTITY; 2];
        brush_aside(&mut pose, &mut elbows, cycles, 1., weapon, 0.);
        assert_eq!(pose[4..], rest[4..]);
        pose[2 + j].transform_point(elbows[j].transform_point(Vec3::NEG_Y * 0.49))
    };
    assert!(hand(0.25, 3, 0).x > hand(0.75, 3, 0).x + 0.3);
    assert!(hand(0.75, 3, 1).x < hand(0.25, 3, 1).x - 0.3);
    for (weapon, j) in [(1, 0), (crate::inventory::SWORD, 1)] {
        let grip = hand(0., weapon, j) - rest[2 + j].translation;
        assert!(grip.z.abs() < 0.16);
    }
}

fn search_pose(pose: &mut [Transform; 6], u: f32) {
    let (weight, phase) = search_motion(u);
    let sweep = phase.sin();
    let bend = Quat::from_rotation_y(-0.14 * sweep * weight)
        * Quat::from_rotation_x((0.76 + 0.055 * (phase * 2.).cos()) * weight);
    let hip = pose[0].translation;
    pose[0].rotation = bend * pose[0].rotation;
    // Joints share a root. Follow the chest with both shoulders and the neck.
    for joint in &mut pose[1..4] {
        joint.translation = hip + bend * (joint.translation - hip);
    }
    pose[1].rotation *= Quat::from_rotation_x(0.54 * weight);
    for (arm, side) in pose[2..4].iter_mut().zip([1., -1.]) {
        let reach = -0.97 - 0.33 * side * sweep;
        let rake = -side * 0.32 + 0.21 * phase.cos();
        arm.rotation = arm
            .rotation
            .slerp(Quat::from_euler(EulerRot::XYZ, reach, 0., rake), weight);
    }
}

#[test]
fn stock_motion_supports_goods_between_both_hands() {
    let rest = JOINTS.map(|(_, p)| Transform::from_translation(p));
    for reach in [0., 0.5, 1.] {
        let mut pose = rest;
        stock_pose(&mut pose, reach, true);
        let hands = pose[2..4]
            .iter()
            .map(|arm| arm.transform_point(Vec3::NEG_Y * 0.49));
        let grip = crate::town_colony::Person::stock_grip(reach);
        for (hand, side) in hands.zip([1., -1.]) {
            assert!(
                hand.distance(grip + Vec3::X * (side * 0.13)) < 0.17,
                "{reach} {hand}"
            );
        }
        assert_eq!(pose[4..], rest[4..]);
    }
}

#[test]
fn bush_search_reaches_with_both_hands_then_recovers() {
    let rest = JOINTS.map(|(_, p)| Transform::from_translation(p));
    for u in [0., 1.] {
        let mut pose = rest;
        search_pose(&mut pose, u);
        assert_eq!(pose, rest);
    }
    for (u, lead, other) in [(0.3125, 2, 3), (0.4375, 3, 2)] {
        let mut pose = rest;
        search_pose(&mut pose, u);
        let hand = |i: usize| pose[i].transform_point(Vec3::NEG_Y * 0.52);
        assert!(hand(lead).z > hand(other).z && hand(lead).z > 0.75);
        assert_eq!(pose[4..], rest[4..]);
    }
}

fn walk_pose(t: f32, distance: f32, pace: f32) -> [Transform; 6] {
    ground_pose(t, distance, pace, 0.)
}

fn ground_pose(t: f32, distance: f32, pace: f32, run: f32) -> [Transform; 6] {
    let drive = run * pace;
    let mut pose = JOINTS.map(|(_, p)| Transform::from_translation(p));
    let phase = distance * std::f32::consts::TAU;
    let cross = phase.cos();
    let swing = pace * (0.98 * phase.sin()).asin() / 0.98_f32.asin();
    let idle = 1. - pace;
    let mut bob = 0.;
    for (i, sign) in [1., -1.].into_iter().enumerate() {
        // Support is centered at q=0. Drive back quickly, then linger
        // behind the hips before bringing the boot through for landing.
        let q = phase + if i == 0 { std::f32::consts::PI } else { 0. };
        let kick = 0.72 * q.sin() + 0.08 * (1. - q.cos()) - 0.036 * (2. * q).sin();
        let angle = -sign * swing * 0.41 * (1. - run) + drive * kick;
        let (s, c) = angle.sin_cos();
        // The sole runs from -0.126 to +0.218 in local Z. Plant its lowest
        // corner during support and lift only the returning foot.
        let sole = 0.62 * (c - 1.) + 0.046 * s + 0.172 * s.abs();
        pose[4 + i].rotation = Quat::from_rotation_x(angle);
        let walk_lift = 0.074 * (cross * sign).max(0.).powi(2);
        let flight = ((0.60 - q.cos()) / 1.60).max(0.);
        // Carry both hips up with the torso between supports.
        let airborne = (1. - (q.cos() / 0.66).powi(2)).max(0.);
        let recovery = flight * flight * (0.195 + 0.13 * q.sin()) + 0.078 * airborne * airborne;
        pose[4 + i].translation.y += sole + pace * (walk_lift * (1. - run) + recovery * run);
        bob += 0.5 * sole;
        let arm = 0.39 * swing + 0.035 * (2.6 * t).sin() * idle;
        let pump = -0.91 * (q - 0.28).sin() - 0.10 * (2. * q).sin() - 0.22;
        pose[2 + i].rotation = Quat::from_euler(
            EulerRot::XYZ,
            arm * sign * (1. - run) + drive * pump,
            sign * drive * 0.14,
            sign * (0.05 + 0.032 * pace + drive * (0.075 + 0.055 * q.cos())),
        );
    }
    // Compress just after contact and let the head settle a beat later.
    let impact = (2. * phase - 0.40).cos();
    let rock = (phase - 0.25).cos();
    let bob = bob * (1. - run) + drive * (0.026 - 0.061 * impact);
    pose[0].translation.x -= 0.026 * drive * rock;
    pose[0].translation.y += bob + 0.008 * (3. * t).sin() * idle;
    pose[0].rotation = Quat::from_euler(
        EulerRot::XYZ,
        0.056 * pace + drive * (0.215 + 0.048 * impact),
        0.105 * swing * (1. - run) + drive * 0.245 * (phase - 0.30).sin(),
        0.028 * cross * pace + 0.035 * drive * rock,
    );
    pose[1].rotation = Quat::from_euler(
        EulerRot::XYZ,
        0.037 * (2.17 * t).sin() * idle
            - 0.09 * pace
            - drive * (0.148 + 0.032 * (2. * phase - 0.85).cos()),
        0.36 * (1.36 * t).sin() * idle
            - 0.095 * swing * (1. - run)
            - 0.205 * drive * (phase - 0.42).sin(),
        0.035 * (1.83 * t).sin() * idle - 0.024 * cross * pace - 0.026 * drive * rock,
    );
    for i in 1..4 {
        pose[i].translation = pose[0].transform_point(JOINTS[i].1 - JOINTS[0].1);
        pose[i].rotation = pose[0].rotation * pose[i].rotation;
    }
    pose
}

fn look_stride(
    pose: &mut [Transform; 6],
    heading: f32,
    velocity: Vec3,
    distance: f32,
    pace: f32,
    run: f32,
) {
    let speed = velocity.xz().length();
    if pace < 0.02 || speed < 0.06 {
        return;
    }
    let travel = velocity.xz() / speed;
    let side = travel.dot(vec2(heading.cos(), -heading.sin()));
    let cross = side.abs();
    if cross < 0.12 {
        return;
    }
    let phase = distance * std::f32::consts::TAU;
    let keep = (1. - cross).clamp(0.16, 1.);
    for i in 0..2 {
        let q = phase + if i == 0 { std::f32::consts::PI } else { 0. };
        let swing = q.sin() * pace;
        let leg = &mut pose[4 + i];
        let fwd = leg.rotation.to_scaled_axis().x * keep;
        leg.rotation =
            Quat::from_rotation_x(fwd) * Quat::from_rotation_z(-swing * side * (0.42 + 0.10 * run));
        leg.translation.x += swing * side * (0.12 + 0.04 * run);
        leg.translation.y += (-q.cos()).max(0.) * pace * cross * 0.045;
    }
}

// Animation only. The player's collision and vertical trajectory own the root.
fn movement_pose(
    t: f32,
    cycles: f32,
    pace: f32,
    run: f32,
    low: f32,
    air: f32,
    rise: f32,
    landing: f32,
    lead: f32,
) -> [Transform; 6] {
    let settle = (landing / 0.24).clamp(0., 1.);
    let impact = (std::f32::consts::PI * settle.powi(2)).sin();
    let jump = (air * 10.).clamp(0., 1.);
    let tuck = (1. - (rise / 5.15).powi(2)).max(0.);
    let reach = ((rise + 4.) / 9.).clamp(0., 1.);
    let crouch = low * (1. - jump);
    let bend = (crouch + 0.55 * impact * (1. - crouch)).min(1.);
    let mut pose = ground_pose(t, cycles, pace * (1. - jump), run * (1. - bend));
    if bend + jump <= 0.0001 {
        return pose;
    }

    let phase = cycles * std::f32::consts::TAU;
    let sway = phase.cos() * pace;
    let body = &mut pose[0];
    body.translation.y += jump * (0.035 * tuck - 0.015) - bend * (0.185 + 0.012 * sway * sway);
    body.translation.x -= crouch * 0.042 * sway;
    body.translation.z -= bend * 0.073;
    body.rotation =
        Quat::from_rotation_x(0.39 * bend + jump * (0.08 + 0.21 * tuck)) * body.rotation;
    let torso = *body;
    pose[1].rotation = torso.rotation
        * Quat::from_rotation_x(-0.31 * bend - 0.19 * jump * tuck)
        * Quat::from_rotation_y(-0.09 * phase.sin() * pace);
    for i in 1..4 {
        pose[i].translation = torso.transform_point(JOINTS[i].1 - JOINTS[0].1);
    }
    for (i, side) in [1., -1.].into_iter().enumerate() {
        let front = side * lead;
        let step = side * phase.sin() * pace;
        let arm = &mut pose[2 + i];
        let balance = torso.rotation
            * Quat::from_euler(
                EulerRot::XYZ,
                -0.76 + 0.31 * step + 0.06 * (t * 2.6).sin(),
                side * 0.08,
                side * 0.29,
            );
        arm.rotation = arm.rotation.slerp(balance, bend);
        let sweep = Quat::from_euler(
            EulerRot::XYZ,
            -0.28 - 0.96 * reach + front * (0.85 - 0.28 * reach),
            side * 0.17,
            side * (0.37 + 0.56 * (1. - reach)),
        );
        arm.rotation = arm.rotation.slerp(sweep, jump.max(settle.powi(4)));
        let leg = &mut pose[4 + i];
        // Keep the lowest sole corner on the ground while shifting weight.
        let angle = leg.rotation.to_scaled_axis().x * (1. - 0.38 * bend);
        let (sn, cs) = angle.sin_cos();
        let length = 1. - 0.29 * bend;
        let lift = pace * (side * phase.cos()).max(0.).powi(2) * (0.074 - 0.044 * bend);
        let sole = length * 0.62 * cs + 0.046 * sn + 0.172 * sn.abs();
        if bend > 0. {
            // Solve against the actual shortened boot even while easing into a crouch.
            leg.translation.y = sole + lift;
        }
        leg.translation.x += side * 0.033 * bend - 0.032 * sway * crouch;
        leg.translation.z -= 0.05 * bend;
        leg.scale.y = length;
        let airborne_angle = -front * (0.20 + 0.55 * tuck) + 0.09 * (1. - reach);
        leg.rotation = Quat::from_rotation_x(angle.lerp(airborne_angle, jump));
        leg.translation.y += jump * (0.04 + 0.065 * front) * tuck;
    }
    pose
}

// The mattress is 0.70 above the floor and the pillow faces local -Z.
// Keep the simulation at the bedside so a waking villager can walk away.
fn sleep_frame(m: &Map, bed: &Object) -> Transform {
    let frame = m.frame(bed);
    let yaw = frame.rotation * Quat::from_rotation_y(bed.yaw as f32 * FRAC_PI_2);
    let center = frame.transform_point(bed.center() + Vec3::Y * placement_y(m, bed));
    Transform::from_translation(center + yaw * vec3(0., 0.885, 0.90))
        .with_rotation(yaw * Quat::from_rotation_x(-FRAC_PI_2))
}
fn sleeping_pose(t: f32) -> [Transform; 6] {
    let mut pose = JOINTS.map(|(_, p)| Transform::from_translation(p));
    pose[0].translation.z += 0.007 * (t * 1.8).sin();
    pose[1].translation.z += 0.18;
    pose[1].rotation = Quat::from_euler(EulerRot::XYZ, 0.19, 0.12, 0.);
    for (i, side) in [1., -1.].into_iter().enumerate() {
        pose[i + 2].rotation = Quat::from_rotation_x(-0.14);
        pose[i + 4].rotation = Quat::from_rotation_z(side * 0.035);
        pose[i + 4].translation.z -= 0.045;
    }
    pose
}

fn swim_pose(pose: &mut [Transform; 6], phase: f32, pace: f32, weight: f32) {
    let pitch = 0.14 + pace * (0.56 + 0.055 * phase.cos());
    let kick = (2. * phase - 0.7).sin();
    let body = Quat::from_euler(EulerRot::XYZ, pitch, 0.05 * phase.sin(), 0.044 * kick);
    let spread = 0.81 - 0.34 * pace + (0.38 + 0.07 * pace) * phase.sin();
    let pull = -0.89 - 0.36 * phase.cos() - pace * (0.33 + 0.59 * phase.cos());
    for (i, tr) in pose.iter_mut().enumerate() {
        let sign = if i % 2 == 0 { 1. } else { -1. };
        let pivot = JOINTS[0].1;
        let pos = pivot + body * (JOINTS[i].1 - pivot);
        let rot = match i {
            0 => body,
            1 => Quat::from_rotation_x(-0.055),
            2 | 3 => body * Quat::from_rotation_x(pull) * Quat::from_rotation_z(spread * sign),
            _ => body * Quat::from_rotation_x(0.12 + pace * 0.42 + sign * 0.25 * kick),
        };
        tr.translation = tr.translation.lerp(pos, weight);
        tr.rotation = tr.rotation.slerp(rot, weight);
    }
}

fn spring_load(remaining: f32, air: f32) -> f32 {
    if remaining > 0. {
        ((1. - remaining / 0.12) * FRAC_PI_2).sin().powi(2)
    } else if air > 0. {
        (1. - air / 0.068).max(0.).powi(2)
    } else {
        0.
    }
}

// Both arms rise independently of the gait. Keep the free glove above the
// wrist, and turn the grip across the front without moving the weapon pivot.
fn guard_pose(pose: &mut [Transform; 6], weight: f32, wrist: Quat) -> Quat {
    let torso = Quat::from_euler(EulerRot::YXZ, 0.2 * weight, 0.11 * weight, 0.);
    let hip = pose[0].translation;
    pose[0].rotation = torso * pose[0].rotation;
    for joint in &mut pose[1..4] {
        joint.translation = hip + torso * (joint.translation - hip);
    }
    let off = Quat::from_euler(EulerRot::YXZ, -0.45, -1.92, -0.12);
    let main = Quat::from_euler(EulerRot::YXZ, 0.45, -1.45, 0.11);
    pose[2].rotation = pose[2].rotation.slerp(off, weight);
    pose[3].rotation = pose[3].rotation.slerp(main, weight);
    let cross = Quat::from_rotation_arc(Vec3::Y, vec3(0.74, 0.65, 0.12).normalize());
    wrist.slerp(main.inverse() * cross, weight)
}

// Shoulder yaw, arm pitch, chest turn and wrist pitch in radians.
// Each cut ends at the starting guard of the next one.
fn arena_cut(
    pose: &mut [Transform; 6],
    sword: bool,
    swing: f32,
    pace: f32,
    distance: f32,
    (step, start, weight): (usize, f32, f32),
) -> Quat {
    use crate::pose::ramp;
    let x = 1. - swing;
    let pump = 0.12 * pace * (distance * std::f32::consts::TAU).sin();
    let ready = if sword {
        vec4(-0.18, -0.55 + pump, 0., 1.50)
    } else {
        vec4(-0.16, -0.46 + pump, 0., 1.50)
    };
    let cross = vec4(0.94, -1.04, 0.64, 2.24);
    let high = vec4(-0.85, -1.80, -0.32, 2.32);
    let (from, load, through, exit) = match step {
        0 => (ready, vec4(-1.23, -1.88, -0.48, 2.04),
              vec4(1.22, -0.92, 0.80, 2.86), cross),
        1 => (cross, vec4(1.36, -1.16, 0.88, 2.28),
              vec4(-1.18, -1.69, -0.48, 2.90), high),
        _ => (high, vec4(-0.38, -2.65, -0.34, 2.40),
              vec4(0.46, -0.57, 0.58, 2.65), ready),
    };
    // Pass through forward extension at the damage sample without stopping.
    let contact = 1. - crate::pose::MELEE_CONTACT;
    let hit = vec4(0.30, -1.29, 0.36, 2.83);
    let u = ramp(contact - 0.24, contact + 0.24, x);
    let arc = load.lerp(through, u) + (hit - (load + through) * 0.5) * (4. * u * (1. - u));
    let wind = ramp(0., 0.31, x);
    let settle = ramp(0.79, 1., x);
    let angles = ready.lerp(from, start).lerp(arc, wind).lerp(exit, settle);
    let a = ready.lerp(angles, weight);
    let active = (start + (1. - start) * wind)
        * if step == 2 { 1. - settle } else { 1. };
    let drive = ramp(0.26, contact, x) * (1. - ramp(0.62, 1., x));
    let lean = (if step == 2 { 0.30 } else { 0.20 }) * drive
        - 0.09 * wind * (1. - ramp(0.31, contact, x));
    let torso = Quat::from_euler(EulerRot::YXZ, a.z, lean * weight, -0.09 * a.z);
    let hip = pose[0].translation;
    pose[0].rotation = torso * pose[0].rotation;
    for joint in &mut pose[1..4] {
        joint.translation = hip + torso * (joint.translation - hip);
    }
    let off = Quat::from_euler(EulerRot::YXZ, 0.32, -0.58 + 0.88 * a.z, 0.40);
    pose[2].rotation = pose[2].rotation.slerp(off, active * weight);
    let roll = if sword { -0.18 } else { -0.16 };
    pose[3].rotation = Quat::from_euler(EulerRot::YXZ, a.x, a.y, roll * (1. - drive));
    Quat::from_rotation_x(a.w) * Quat::from_rotation_y(if sword { 0.95 * drive } else { 0. })
}

fn arena_punch(pose: &mut [Transform; 6], elbow: &mut Transform, swing: f32) {
    use crate::pose::{MELEE_CONTACT, ramp};
    let phase = 1. - swing;
    let contact = 1. - MELEE_CONTACT;
    let extend = ramp(0.15, contact, phase) * ramp(0.92, contact, phase);
    let ready = ramp(0., 0.18, phase) * ramp(1., 0.75, phase);
    let turn = Quat::from_rotation_y(-0.12 * ready + 0.42 * extend);
    let hip = pose[0].translation;
    pose[0].rotation = turn * pose[0].rotation;
    for part in &mut pose[1..4] {
        part.translation = hip + turn * (part.translation - hip);
    }
    // Left hand guards while the right shoulder drives the fist along +Z.
    pose[2].rotation = pose[2].rotation.slerp(Quat::from_rotation_x(-0.94), ready);
    let strike = Quat::from_euler(EulerRot::YXZ, 0.24, -0.44 - 1.08 * extend, -0.06);
    pose[3].rotation = pose[3].rotation.slerp(strike, ready);
    let bend = elbow.rotation.slerp(Quat::from_rotation_x(-1.28 + 1.22 * extend), ready);
    let pin = Vec3::NEG_Y * 0.20;
    *elbow = Transform::from_translation(pin - bend * pin).with_rotation(bend);
}

fn attack_pose(
    pose: &mut [Transform; 6],
    weapon: usize,
    swing: f32,
    pace: f32,
    cycles: f32,
) -> Quat {
    let sword = weapon == crate::inventory::SWORD;
    let staff = weapon == crate::inventory::STAFF;
    let x = 1. - swing;
    let ease = |a: f32, b: f32| {
        let u = ((x - a) / (b - a)).clamp(0., 1.);
        u * u * (3. - 2. * u)
    };
    let wind = ease(0., 0.29) * (1. - ease(0.29, 0.56));
    let hit = ease(0.29, 0.56) * (1. - ease(0.64, 1.));
    let follow = ease(0.55, 0.72) * (1. - ease(0.72, 1.));
    let turn = -0.46 * wind + 0.55 * hit;
    let torso = Quat::from_rotation_y(turn) * Quat::from_rotation_x(0.17 * hit - 0.08 * wind);
    let hip = pose[0].translation;
    pose[0].rotation = torso * pose[0].rotation;
    for i in 1..4 {
        pose[i].translation = hip + torso * (pose[i].translation - hip);
    }
    let pump = 0.12 * pace * (cycles * std::f32::consts::TAU).sin() * (1. - wind - hit);
    let (pitch, yaw, roll) = if weapon == crate::inventory::SPEAR {
        pose[3].translation.z += 0.30*hit - 0.14*wind;
        (-0.58-0.32*wind-0.95*hit, -0.11-0.14*wind+0.09*hit, -0.07)
    } else if weapon == crate::inventory::KNIFE {
        (-0.6-0.58*wind-0.72*hit, -0.2-0.75*wind+0.93*hit, -0.45+0.62*hit)
    } else if staff {
        (
            -0.28 - 0.62 * wind - 1.22 * hit,
            -0.10 - 0.18 * wind + 0.22 * hit + 0.98 * follow,
            -0.08 - 0.16 * wind + 0.42 * follow,
        )
    } else if sword {
        (
            -0.55 - 1.46 * wind - 0.67 * hit,
            -0.18 - 0.94 * wind + 0.48 * hit + 0.76 * follow,
            -0.18 - 0.35 * wind + 0.18 * hit,
        )
    } else {
        (
            -0.46 - 1.86 * wind - 0.26 * hit,
            -0.16 - 0.25 * wind + 0.48 * hit,
            -0.16 - 0.17 * wind,
        )
    };
    pose[3].rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch + pump, roll);
    pose[2].rotation = pose[2].rotation.slerp(
        if staff {
            Quat::from_euler(EulerRot::XYZ, -1.18 * wind - 1.05 * hit, 0.42, -0.55)
        } else {
            Quat::from_euler(EulerRot::XYZ, -0.83 * wind + 0.55 * hit, 0., 0.38)
        },
        wind + hit,
    );
    // Extend from the wrist at contact. The handle remains centered on the glove.
    Quat::from_rotation_x(
        1.50 + if staff {
            0.38 * hit + 0.55 * follow
        } else if sword {
            1.26 * hit + 0.15 * follow
        } else {
            0.71 * hit + 0.23 * follow
        },
    ) * Quat::from_rotation_y(if staff {
        0.85 * follow
    } else if sword {
        1.15 * hit
    } else {
        0.
    })
}

// The sill stays fixed in world space as the body passes over it.
// Transfer weight to the trailing hand before the leading leg sweeps past.
fn vault_pose(pose: &mut [Transform; 6], u: f32, sill: Vec3) {
    let ramp = |a: f32, b: f32| {
        let x = ((u - a) / (b - a)).clamp(0., 1.);
        x * x * (3. - 2. * x)
    };
    let load = ramp(0., 0.17) - ramp(0.19, 0.32);
    let catch = ramp(0.77, 0.90) - ramp(0.90, 1.);
    let turn = ramp(0.17, 0.44) - ramp(0.58, 0.88);
    let tuck = ramp(0.24, 0.43) - ramp(0.61, 0.79);
    let blend = ramp(0., 0.14) - ramp(0.90, 1.);
    let lean = Quat::from_euler(
        EulerRot::ZXY,
        0.49 * tuck,
        0.52 * load + 0.89 * tuck + 0.49 * catch,
        1.14 * turn,
    );
    let hip = vec3(-0.065 * turn, 0.62 - 0.14 * load - 0.17 * catch, 0.);
    let mut target = JOINTS.map(|(_, p)| Transform::from_translation(p));
    target[0].translation = hip;
    target[0].rotation = lean;
    target[1].translation = hip + lean * Vec3::Y * 0.59;
    target[1].rotation = Quat::from_euler(
        EulerRot::YXZ,
        0.54 * turn,
        0.35 * tuck + 0.15 * load,
        0.32 * tuck,
    );
    for (i, side) in [1., -1.].into_iter().enumerate() {
        let arm = &mut target[2 + i];
        let shoulder = hip + lean * vec3(0.28 * side, 0.45, 0.);
        let release = if i == 0 { 0.31 } else { 0.49 };
        let pin = ramp(0.01, 0.16) - ramp(release, release + 0.15);
        let palm = sill + vec3(side * 0.244, 1.015, -0.025);
        let reach =
            Quat::from_rotation_arc(Vec3::NEG_Y, (palm - shoulder).normalize_or(Vec3::NEG_Y));
        let free = Quat::from_euler(
            EulerRot::XYZ,
            0.85 * turn - 0.73 * catch,
            0.,
            side * (0.12 + 0.31 * turn),
        );
        arm.rotation = free.slerp(reach, pin);
        arm.translation = shoulder.lerp(palm - arm.rotation * vec3(0., -0.465, 0.), pin);

        // Turn the pelvis across the opening. The first boot clears the sill
        // before the second rolls up alongside it and follows it down.
        let lag = 0.075 * i as f32;
        let swing = ramp(0.21 + lag, 0.43 + lag) - ramp(0.59 + lag, 0.82 + lag);
        let boot = &mut target[4 + i];
        let pelvis = Quat::from_rotation_y(-1.23 * turn);
        boot.translation =
            hip + pelvis * vec3(0.133 * side, 0., 0.) + Vec3::Y * side * 0.076 * swing;
        // Keep the trailing heel behind the leading boot until it has
        // cleared the jamb, then unwind toward the landing.
        let yaw = 1.38 - 0.65 * side + 0.31 * (ramp(0.33, 0.68) - 0.5);
        boot.rotation = Quat::from_rotation_y(yaw * swing)
            * Quat::from_rotation_x(-1.51 * swing - 0.19 * (load + catch));
        boot.scale.y = 1. - 0.22 * load - 0.27 * catch - 0.28 * swing;
    }
    for (joint, to) in pose.iter_mut().zip(target) {
        joint.translation = joint.translation.lerp(to.translation, blend);
        joint.rotation = joint.rotation.slerp(to.rotation, blend);
        joint.scale = joint.scale.lerp(to.scale, blend);
    }
}

#[path = "../entities/player/art/fishing_pose.rs"]
mod fishing_pose;
fn gesture_pose(pose: &mut [Transform; 6], action: &str, phase: f32) -> Transform {
    let wave = (phase * std::f32::consts::TAU * 2.).sin();
    let weight = (phase.min(1. - phase) * 3.3).clamp(0., 1.);
    let w = weight * weight * (3. - 2. * weight);
    let drinking = action == "Drink";
    let lift = match action {
        "Chat" => 0.73 + wave * 0.35,
        "Play" => 2.3 + wave * 0.6,
        _ => 1.18 + wave * 0.08,
    };
    pose[1].rotation *=
        Quat::from_rotation_x(w * if drinking { -0.29 } else { 0.19 + wave * 0.08 });
    let elbow = vec3(0., -0.2, 0.);
    let bend = Quat::from_rotation_x(-w * if action == "Play" { 0.4 } else { 1.25 });
    for j in 2..4 {
        if j == 2 && !matches!(action, "Wash" | "Play") {
            continue;
        }
        let side = if j == 2 { 1. } else { -1. };
        let reach = Quat::from_rotation_y(
            -side
                * if matches!(action, "Play" | "Chat") {
                    -0.4
                } else {
                    0.77
                },
        ) * Quat::from_rotation_x(-lift);
        pose[j].rotation = pose[j].rotation.slerp(reach, w);
    }
    Transform::from_translation(elbow - bend * elbow).with_rotation(bend)
}

// The town rig has independent shoulder roots and elbow pivots in arm space.
// Keep the legs on their current gait while the free hand circles and presses.
fn bandage_pose(
    pose: &mut [Transform; 6],
    elbows: &mut [Transform; 2],
    joint: usize,
    u: f32,
) -> usize {
    use crate::pose::ramp;
    let hand = usize::from(!matches!(joint, 5..=7 | 11..=13));
    let side = if hand == 1 { 1. } else { -1. };
    let reach = ramp(0., 0.22, u) * (1. - ramp(0.79, 1., u));
    let press = ramp(0.62, 0.76, u);
    let (sin, cos) = (ramp(0.18, 0.68, u) * std::f32::consts::TAU * 2.).sin_cos();
    let leg = joint >= 8;
    let lean = Quat::from_rotation_x(reach * if leg { 0.67 } else { 0.16 });
    let hip = pose[0].translation;
    pose[0].rotation = lean * pose[0].rotation;
    for part in &mut pose[1..4] {
        part.translation = hip + lean * (part.translation - hip);
    }
    pose[1].rotation *= Quat::from_rotation_x(reach * if joint == 1 { 0.1 } else { 0.42 });
    let target = match joint {
        1 => vec3(0., 1.24, 0.24),
        2..=7 => vec3(0.04 * side, 0.97, 0.36),
        8.. => vec3(0.09 * side, 0.56, 0.28),
        _ => vec3(0., 0.86, 0.27),
    };
    let pivot = Vec3::NEG_Y * 0.20;
    for (i, elbow) in elbows.iter_mut().enumerate() {
        let shoulder = &mut pose[i + 2];
        let offset = if i == hand {
            vec3(-side * 0.065, 0., 0.06 - press * 0.065)
                + vec3(0., sin, cos) * (0.085 * (1. - press))
        } else {
            vec3(side * 0.09, -0.055, 0.)
        };
        let delta = target + offset - shoulder.translation;
        // Solve the 20 cm upper arm and 28 cm forearm around the elbow pin.
        let cosine = (delta.length_squared() - 0.20f32.powi(2) - 0.28f32.powi(2)) / (2. * 0.20 * 0.28);
        let bend = Quat::from_rotation_x(-cosine.clamp(-0.96, 1.).acos());
        let wrist = pivot + bend * (Vec3::NEG_Y * 0.28);
        let aim = Quat::from_rotation_arc(wrist.normalize(), delta.normalize_or(Vec3::Z));
        shoulder.rotation = shoulder.rotation.slerp(aim, reach);
        let rot = elbow.rotation.slerp(bend, reach);
        *elbow = Transform::from_translation(pivot - rot * pivot).with_rotation(rot);
    }
    hand
}

fn villagers(
    loot: Res<art::LootKit>,
    food_assets: Res<crate::town_harvest::Models>,
    mut commands: Commands,
    landscape: Res<Landscape>,
    edit: Res<crate::editor::Edit>,
    mut town: ResMut<Town>,
    menu: Res<crate::menu::Menu>,
    time: Res<Time>,
    mut actors: Query<(Entity, &mut Villager, &mut Visibility, Option<&mut Worn>)>,
    mut transforms: Query<&mut Transform>,
    mut staff_vis: Query<&mut Visibility, (Without<Villager>, Without<LimbVisual>)>,
    mut limb_vis: Query<(&LimbVisual, &mut Visibility), Without<Villager>>,
) {
    if !town.active || menu.open {
        return;
    }
    let t = &mut *town;
    t.stroll.clear();
    for (id, mut v, mut visibility, worn) in &mut actors {
        let Some(o) = t
            .map
            .objects
            .iter()
            .find(|o| o.kind == "Villager" && v.key == (o.x, o.z, o.level))
        else {
            continue;
        };
        let Some(p) = o.person.as_ref() else { continue };
        for (limb, mut vis) in &mut limb_vis {
            if limb.owner == v.key {
                *vis = if o.injuries.as_ref().is_some_and(|inj| inj.clinical.missing[limb.joint] || inj.clinical.implants[limb.joint] > 0) {
                    Visibility::Hidden
                } else { Visibility::Inherited };
            }
        }
        let frame = t.map.frame(o);
        let visit = p.visit(&t.map);
        let distance = visit.as_ref().map_or(p.distance, |v| v.stride);
        let pace = visit.as_ref().map_or(p.pace.min(1.), |v| v.pace);
        let seed = (v.origin.x * 1.13 + v.origin.z * 3.7).rem_euclid(3.8);
        let bed = p
            .sleeping_bed()
            .and_then(|i| t.map.objects.get(i))
            .filter(|b| matches!(b.kind.as_str(),"Bed"|"Hospital bed"));
        let sleeping = bed.map(|b| sleep_frame(&t.map, b));
        let mut root = visit
            .as_ref()
            .map(|v| v.root)
            .or(sleeping)
            .unwrap_or_else(|| {
                Transform::from_translation(p.position)
                    .with_rotation(Quat::from_rotation_y(p.heading))
            });
        let controlled = edit.player.as_ref().filter(|a| {
            t.map
                .objects
                .get(a.index)
                .is_some_and(|v| std::ptr::eq(v, o))
        });
        let seat = controlled
            .filter(|_| !o.dead())
            .and_then(|a| {
                crate::town_fauna::seat(&t.map, a.index)
                    .map(|(pos, yaw)| (pos, yaw, crate::town_fauna::cart_seated(&t.map, a.index)))
            })
            .or_else(|| {
                if p.warming(){return Some((p.position+Vec3::Y*0.35,p.heading,true));}
                let chair = crate::town_colony::seat_at(&t.map, p.seated_at()?)?;
                let frame = t.map.frame(chair);
                let pos = frame.transform_point(
                    chair.center() + Vec3::Y * (placement_y(&t.map, chair) + 0.52),
                );
                let yaw = frame.rotation.to_euler(EulerRot::YXZ).0 + chair.yaw as f32 * FRAC_PI_2;
                Some((pos, yaw, true))
            });
        if let Some((pos, yaw, _)) = seat {
            root.translation = pos - Vec3::Y * 0.62;
            root.rotation = Quat::from_rotation_y(yaw);
        }
        let swim = if seat.is_some() {
            0.
        } else {
            controlled.map_or_else(
                || {
                    let at = p.position.xz().floor().as_ivec2();
                    let surface = t.map.tile(at.x, at.y).height as f32 * 0.25;
                    if t.map.water_depth(at) >= 4 && surface - p.position.y <= 1.03 {
                        ((surface - p.position.y - 0.5) * 2.).clamp(0., 1.)
                    } else {
                        0.
                    }
                },
                |a| a.swim,
            )
        };
        let stroke = time.elapsed_secs() * 3.55 + distance * 1.22;
        root.translation.y += swim * (0.034 * (stroke - 0.6).sin() + 0.045 * pace);
        if o.dead() {
            root = Transform::from_translation(p.position + Vec3::Y * 0.21).with_rotation(
                Quat::from_rotation_y(p.heading) * Quat::from_rotation_x(-FRAC_PI_2),
            );
        }
        let level = t.map.live_level(o);
        let off_layer = t
            .map
            .view_floor
            .is_some_and(|h| (root.translation.y - h as f32 * 0.25).abs() > 1.55);
        *visibility = if off_layer || !t.map.fog.live(root.translation)
            || edit.player.as_ref().map_or(level > t.cut, |a| {
                controlled.is_none() && !a.sees(root.translation, level)
            }) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        let landing = controlled
            .and_then(|a| a.landing())
            .filter(|_| !o.dead() && sleeping.is_none());
        if let Some((_, _, _, age)) = landing {
            root.rotation = root
                .rotation
                .slerp(Quat::from_rotation_y(t.yaw), (age / 0.47).min(1.));
        }
        let toss = controlled.and_then(|a| a.release_toss());
        if let Some((at, seconds)) = toss {
            let heading = at - root.translation;
            let turn = (seconds / 0.24).clamp(0., 1.);
            root.rotation = root.rotation.slerp(
                Quat::from_rotation_y(heading.x.atan2(heading.z)),
                turn * turn * (3. - 2. * turn),
            );
        }
        let angling = match controlled {
            Some(a) => a.fishing_pose(),
            None => p.fishing_pose(),
        }
        .filter(|_| !o.dead() && sleeping.is_none() && seat.is_none());
        if let Some((target, _, _)) = angling {
            let aim = target - root.translation;
            root.rotation = Quat::from_rotation_y(aim.x.atan2(aim.z));
        }
        let pick = if sleeping.is_some() {
            root.translation + root.rotation * Vec3::Y * 0.9 - Vec3::Y * 0.8
        } else {
            root.translation
        };
        t.stroll
            .insert(v.key, pick - frame.transform_point(v.origin));
        if let Ok(mut tr) = transforms.get_mut(id) {
            tr.translation = frame.rotation.inverse() * (root.translation - frame.translation);
            tr.rotation = frame.rotation.inverse() * root.rotation;
        }
        let mut pose = if o.dead() {
            let mut rest = walk_pose(0., 0., 0.);
            if p.is_undead() {
                rest[1].rotation = Quat::from_rotation_y(0.38);
                rest[2].rotation = Quat::from_rotation_z(0.83);
                rest[3].rotation = Quat::from_rotation_z(-0.4);
                rest[4].rotation = Quat::from_rotation_z(0.19);
                rest[5].rotation = Quat::from_rotation_z(-0.32);
            }
            rest
        } else if sleeping.is_some() {
            sleeping_pose(time.elapsed_secs() + seed)
        } else {
            let t = time.elapsed_secs() + seed;
            if let Some(a) = controlled {
                movement_pose(
                    t,
                    distance,
                    pace,
                    a.run,
                    a.crouch.max(spring_load(a.spring, a.air)),
                    a.air,
                    a.rise,
                    a.landing,
                    a.lead,
                )
            } else {
                walk_pose(t, distance, pace)
            }
        };
        if let Some(a) = controlled.filter(|_| sleeping.is_none() && !o.dead()) {
            look_stride(&mut pose, a.heading, a.velocity, distance, pace, a.run);
        }
        let mut blend = if o.dead() || sleeping.is_some() || seat.is_some() {
            0.
        } else {
            1. - swim
        };
        let mut local = Vec3::Z;
        let mut speed = p.pace * 1.15;
        if let Some(a) = controlled {
            speed = a.speed;
            local = Quat::from_rotation_y(-a.heading) * a.velocity.with_y(0.).normalize_or_zero();
            // Backpedalling already reverses the phase in advance_stride.
            if local.z < -0.15 {
                local = -local;
            }
            let impact = (std::f32::consts::PI * (a.landing / 0.24).clamp(0., 1.).powi(2)).sin();
            blend *= 1.
                - a.crouch
                    .max(spring_load(a.spring, a.air))
                    .max(impact)
                    .max(a.air * 10.)
                    .clamp(0., 1.);
            if a.vault_phase().is_some() || a.box_jump && a.air > 0. {
                blend = 0.;
            }
        }
        use crate::town_colony::{CHOPPING_AXE, WorkPose};
        let work = (controlled.is_none() && sleeping.is_none() && seat.is_none() && !o.dead())
            .then(|| p.work_pose(&t.map))
            .flatten();
        let stock_reach = if sleeping.is_some() || seat.is_some() || o.dead() {
            None
        } else if let Some(player) = controlled {
            player.pickup_reach().filter(|_| swim < 0.1 && landing.is_none() && angling.is_none())
        } else {
            p.stock_reach()
                .or_else(|| (p.holds_stock() || p.holds_furniture()).then_some(0.))
        };
        let (weapon, swing) = match work {
            Some(WorkPose::Chop(swing)) => (CHOPPING_AXE, swing),
            Some(WorkPose::Strike(swing)) => (p.equipment.weapon, swing),
            Some(WorkPose::Build(_) | WorkPose::Saw(_)) => (usize::MAX, 0.),
            _ => (
                p.equipment.weapon,
                controlled.map_or(p.combat_swing(), |a| a.swing),
            ),
        };
        let mut arms = [1. - controlled.map_or(0., |a| a.guard); 2];
        if controlled.is_some_and(|a| a.draw.is_some()) || swing > 0. || p.is_undead() {
            arms = [0.; 2];
        } else if crate::inventory::melee(weapon) {
            arms[1] = 0.;
        }
        if visit.is_some() {
            speed = pace * 1.65;
            local = Vec3::Z;
            arms = [1.; 2];
        }
        let mut hinges = v.limbs.pose(
            &mut pose,
            distance * std::f32::consts::TAU,
            speed,
            local,
            time.elapsed_secs() + seed,
            blend,
            arms,
        );
        if let Some(visit) = &visit {
            let sit = visit.sit;
            let inside = crate::pose::ramp(0.06, 0.33, visit.stride.min(2. - visit.stride));
            let duck = inside * (1. - sit);
            if duck > 0. {
                pose = movement_pose(
                    time.elapsed_secs() + seed,
                    distance,
                    pace,
                    0.,
                    duck,
                    0.,
                    0.,
                    0.,
                    1.,
                );
                hinges.fill(Transform::IDENTITY);
            }
            // Tuck shoulders and keep the brim clear of the jamb during the turn.
            pose[1].scale *= 1. - 0.13 * duck;
            pose[1].translation.z -= 0.16 * duck;
            // Keep the square brim and pack inside the stall as the shoulders pivot.
            let swivel = visit.swivel;
            pose[1].scale *= 1. - 0.24 * swivel.abs() * duck;
            pose[0].scale.z *= 1. - 0.24 * swivel.abs() * duck;
            for i in 0..2 {
                let side = if i == 0 { 1. } else { -1. };
                let leg = &mut pose[4 + i];
                leg.rotation = leg.rotation.slerp(Quat::from_rotation_x(-1.42), sit);
                let knee = Quat::from_rotation_x(1.42 * sit);
                let pin = Vec3::NEG_Y * 0.31;
                if sit > 0. {
                    hinges[2 + i] =
                        Transform::from_translation(pin - knee * pin).with_rotation(knee);
                }
                let arm = &mut pose[2 + i];
                arm.translation.x = arm.translation.x.lerp(side * 0.23, inside);
                arm.translation.z -= duck * (0.05 + 0.08 * swivel.abs());
                arm.rotation = arm.rotation.slerp(
                    Quat::from_rotation_x(-0.34) * Quat::from_rotation_z(-side * 0.08),
                    duck,
                );
                arm.rotation = arm.rotation.slerp(
                    Quat::from_rotation_x(-0.82) * Quat::from_rotation_z(-side * 0.20),
                    sit,
                );
                if i == usize::from(visit.stride < 0.5 || visit.stride > 1.5) {
                    let reach = if inside > 0.5 { -0.54 } else { -1.33 };
                    arm.rotation = arm
                        .rotation
                        .slerp(Quat::from_rotation_x(reach), visit.reach);
                }
            }
            pose[0].rotation = pose[0].rotation.slerp(Quat::from_rotation_x(0.09), sit);
        }
        if let Some(a) = controlled.filter(|a| a.box_jump && a.air > 0.) {
            // Gather both feet over the lip, then reach down for the lid.
            let drive = (a.air / 0.14).min(1.) * ((a.rise + 2.65) / 2.7).clamp(0., 1.);
            let tuck = (1. - (a.rise / 5.8).powi(2)).max(0.) * drive;
            for (i, side) in [1., -1.].into_iter().enumerate() {
                let foot = &mut pose[4 + i];
                foot.rotation = foot
                    .rotation
                    .slerp(Quat::from_rotation_x(-0.62 + side * 0.09), drive);
                foot.translation.y = foot.translation.y.lerp(0.64, tuck);
                foot.scale.y *= 1. - 0.17 * tuck;
                let arm = &mut pose[2 + i];
                arm.rotation = arm.rotation.slerp(
                    Quat::from_euler(EulerRot::XYZ, -1.58 - 0.37 * (a.rise / 6.), 0., side * 0.29),
                    drive,
                );
            }
        }
        if p.is_undead() && !o.dead() {
            let sway = (distance * 3.14 + seed).sin() * 0.10;
            pose[0].rotation *= Quat::from_rotation_x(0.26);
            pose[1].translation += vec3(0., -0.06, 0.15);
            pose[1].rotation *= Quat::from_rotation_z(0.24 + sway);
            for arm in &mut pose[2..4] {
                arm.translation.z += 0.12;
            }
        }
        if p.is_undead() && !o.dead() && p.equipment.weapon == 3 {
            let lunge = (p.combat_swing() * std::f32::consts::PI).sin();
            for (k, arm) in pose[2..4].iter_mut().enumerate() {
                arm.rotation = Quat::from_rotation_x(-1.07 - 0.5 * lunge - k as f32 * 0.22);
            }
        }
        if p.sprinting() && !o.dead() {
            let pump = (distance * std::f32::consts::TAU).sin();
            pose[0].rotation *= Quat::from_rotation_x(0.17);
            pose[1].translation += vec3(0., -0.05, 0.09);
            for (j, side) in [1., -1.].into_iter().enumerate() {
                pose[2+j].rotation = Quat::from_rotation_x(-0.36 + side * 0.87 * pump);
                let elbow = Quat::from_rotation_x(-1.14);
                let pin = Vec3::NEG_Y * 0.20;
                hinges[j] = Transform::from_translation(pin - elbow * pin).with_rotation(elbow);
            }
        }
        if p.shield_raised() && !o.dead() {
            pose[2].rotation = Quat::from_euler(EulerRot::YXZ, -0.42, -1.23, 0.);
        }
        let guard = controlled.map_or(0., |a| a.guard);
        if sleeping.is_none() && !o.dead() && weapon == crate::inventory::TORCH {
            // Keep the wrist out beyond the shoulder and the flame above the fist.
            pose[3].rotation = Quat::from_rotation_z(-0.38) * Quat::from_rotation_x(-0.62);
            let pin = Vec3::NEG_Y * 0.20;
            let elbow = Quat::from_rotation_x(-0.88);
            hinges[1] = Transform::from_translation(pin - elbow * pin).with_rotation(elbow);
        } else if (controlled.is_some() || p.contestant.is_some()) && weapon == 3 && swing > 0.
            && sleeping.is_none() && !o.dead()
        {
            arena_punch(&mut pose, &mut hinges[1], swing);
        } else if sleeping.is_none() && !o.dead() && crate::inventory::melee(weapon) {
            let chain = controlled
                .filter(|_| matches!(weapon, 0 | crate::inventory::SWORD))
                .and_then(|a| a.chain_pose());
            let wrist = if let Some(chain) = chain {
                arena_cut(&mut pose, weapon == crate::inventory::SWORD, swing, pace, distance, chain)
            } else {
                attack_pose(&mut pose, weapon, swing, pace, distance)
            };
            let wrist = guard_pose(&mut pose, guard, wrist);
            if let Some(handle) = worn.as_ref().and_then(|w| w.grip)
                && let Ok(mut tr) = transforms.get_mut(handle)
            {
                tr.rotation = wrist;
            }
        } else if guard > 0. && sleeping.is_none() && !o.dead() {
            let _ = guard_pose(&mut pose, guard, Quat::IDENTITY);
        }
        if let Some(a) = controlled
            && a.brush > 0.005 && a.air == 0. && a.spring == 0. && swim < 0.1
            && a.draw.is_none() && swing <= 0. && guard < 0.01 && a.dressing.is_none()
            && a.search_progress().is_none() && a.vault_phase().is_none() && stock_reach.is_none()
            && sleeping.is_none() && seat.is_none() && !o.dead()
            && angling.is_none() && landing.is_none() && toss.is_none()
        {
            let lateral = (Quat::from_rotation_y(-a.heading) * a.velocity.with_y(0.).normalize_or_zero()).x;
            brush_aside(&mut pose, &mut hinges, distance, a.brush, weapon, lateral);
        }
        if p.is_undead() && p.crawl > 0. && !o.dead() {
            stride::crawl(&mut pose, &mut hinges, p.crawl_blend(), distance, swing, swim);
        }
        for (e, joint) in v.limbs.ids.into_iter().zip(hinges) {
            if let Ok(mut tr) = transforms.get_mut(e) {
                *tr = joint;
            }
        }
        if swim > 0.001 {
            swim_pose(&mut pose, stroke, pace, swim);
        }
        if let Some((_, _, bench)) = seat {
            pose = JOINTS.map(|(_, p)| Transform::from_translation(p));
            for (i, side) in [1., -1.].into_iter().enumerate() {
                pose[4 + i].translation.x = side * if bench { 0.15 } else { 0.345 };
                pose[4 + i].rotation = Quat::from_rotation_x(if bench { -0.69 } else { -0.32 })
                    * Quat::from_rotation_z(if bench { 0. } else { side * 0.29 });
                pose[2 + i].rotation =
                    Quat::from_rotation_x(-1.08) * Quat::from_rotation_z(-side * 0.33);
            }
            let lean = crate::town_fauna::ridden(&t.map)
                .filter(|_| !bench)
                .map_or(0., |i| {
                    crate::town_fauna_art::flight(&t.map.colony.fauna.animals[i])
                });
            pose[0].rotation = Quat::from_rotation_x(0.065 + 0.31 * lean);
        }
        let draw = controlled.and_then(|a| a.draw).or_else(|| {
            if p.arena_archer() { return (p.archer_draw() > 0.).then(|| p.archer_draw()); }
            (p.equipment.weapon == 1 && p.combat_swing() > 0.45)
                .then_some((1. - p.combat_swing()) / 0.55)
        });
        if let Some(power) = draw {
            pose[2].rotation = Quat::from_rotation_x(-FRAC_PI_2) * Quat::from_rotation_z(-0.5);
            pose[3].rotation =
                Quat::from_rotation_x(-1.22 + 0.55 * power) * Quat::from_rotation_z(0.84);
        }
        let vault = controlled.and_then(|a| a.vault_phase());
        if let Some((u, sill)) = vault.zip(controlled.and_then(|a| a.vault_sill())) {
            vault_pose(&mut pose, u, sill);
        }
        // A damped hinge for each split hem, pinned to the waist.
        let search = match (controlled, work) {
            (Some(player), _) => player
                .search_progress()
                .map(|u| (u, player.picking_apples())),
            (None, Some(WorkPose::Forage { progress, apples })) => Some((progress, apples)),
            _ => None,
        }
        .filter(|_| sleeping.is_none() && seat.is_none() && !o.dead());
        if let Some((u, apples)) = search {
            if apples {
                apple_pose(&mut pose, u);
            } else {
                search_pose(&mut pose, u);
            }
        }
        let sawing = matches!(work, Some(WorkPose::Saw(_)));
        if let Some(WorkPose::Saw(progress)) = work {
            saw_pose(&mut pose, progress);
        }
        if let Some(WorkPose::Build(progress)) = work.filter(|_| search.is_none()) {
            build_pose(&mut pose, progress);
        }
        if let Some(reach) = stock_reach {
            stock_pose(&mut pose, reach, controlled.is_none() && (p.holds_stock() || p.holds_furniture()));
        }
        if p.leading() && controlled.is_none() && !o.dead() {
            let arm = &mut pose[2];
            let grip = crate::town_colony::escort::GRIP;
            arm.rotation = Quat::from_rotation_arc(
                Vec3::NEG_Y,
                (grip - arm.translation).normalize_or(Vec3::NEG_Y),
            );
            arm.translation = grip + arm.rotation * Vec3::Y * 0.475;
            if let Ok(mut tr) = transforms.get_mut(v.limbs.ids[0]) {
                *tr = Transform::IDENTITY;
            }
        }
        if sawing
            || search.is_some()
            || stock_reach.is_some()
            || matches!(work, Some(WorkPose::Build(_)))
        {
            for &elbow in &v.limbs.ids[..2] {
                if let Ok(mut tr) = transforms.get_mut(elbow) {
                    *tr = Transform::IDENTITY;
                }
            }
        }
        if let Some((fish, from, scale, age)) = landing {
            let tr = if let Some((target, seconds)) = toss {
                let local = root.rotation.inverse() * (target - root.translation);
                fishing_pose::release(&mut pose, local, seconds, age, scale)
            } else {
                let local = root.rotation.inverse() * (from - root.translation);
                let right = root.rotation.inverse() * (Quat::from_rotation_y(t.yaw) * Vec3::X);
                let mut tr = fishing_pose::present(&mut pose, local, age, scale);
                // Swing wide of the silhouette on the same side as the hooked fish.
                let u = (age / 0.62).clamp(0., 1.);
                let side = if local.dot(right) < 0. { -1. } else { 1. };
                tr.translation += right * (side * 0.82 * (std::f32::consts::PI * u).sin());
                Some(tr)
            };
            for &elbow in &v.limbs.ids[..2] {
                if let Ok(mut tr) = transforms.get_mut(elbow) {
                    *tr = Transform::IDENTITY;
                }
            }
            if let Some(tr) = tr {
                if let Some(entity) = v.trophy {
                    if let Ok(mut current) = transforms.get_mut(entity) {
                        *current = tr;
                    }
                } else {
                    let entity = commands
                        .spawn((ChildOf(id), Visibility::Inherited, tr))
                        .id();
                    let name = fish.measure(scale).0;
                    for piece in &landscape.models[&format!("catch_{name}")] {
                        piece.place(&mut commands, entity, Vec3::ZERO);
                    }
                    v.trophy = Some(entity);
                }
            } else if let Some(entity) = v.trophy.take() {
                commands.entity(entity).despawn();
            }
        } else if let Some(entity) = v.trophy.take() {
            commands.entity(entity).despawn();
        }
        let carrying = landing.is_none()
            && search.is_none()
            && work.is_none()
            && stock_reach.is_none()
            && p.equipment.holds_rod()
            && !o.dead()
            && sleeping.is_none()
            && swim < 0.1
            && vault.is_none()
            && seat.is_none();
        if angling.is_some() || carrying {
            let (target, seconds, reel) = angling.unwrap_or((root.translation, 0., false));
            let end = root.rotation.inverse() * (target - root.translation);
            let screen_right = Quat::from_rotation_y(t.yaw) * Vec3::X;
            let lean = controlled.map_or(0., |a| a.fishing_lean());
            let mut frames = fishing_pose::sample(
                &mut pose,
                end,
                seconds,
                reel,
                lean,
                angling.is_none(),
                root.rotation.inverse() * screen_right,
                if angling.is_none() { guard } else { 0. },
            );
            let load = controlled.map_or(usize::from(reel), |a| a.fishing_line_load());
            // Widen the stressed cord enough to read at the normal fishing zoom.
            let cord_width = 1. + 0.6 * load as f32;
            frames[1].scale.x *= cord_width;
            frames[1].scale.z *= cord_width;
            for &elbow in &v.limbs.ids[..2] {
                if let Ok(mut tr) = transforms.get_mut(elbow) {
                    *tr = Transform::IDENTITY;
                }
            }
            if let Some(tackle) = &mut v.tackle {
                for (e, frame) in tackle.joints.into_iter().zip(frames) {
                    if let Ok(mut tr) = transforms.get_mut(e) {
                        *tr = frame;
                    }
                }
                if tackle.load != load {
                    for &cord in &tackle.cords {
                        commands
                            .entity(cord)
                            .insert(MeshMaterial3d(landscape.cord_materials[load].clone()));
                    }
                    tackle.load = load;
                }
            } else {
                let ids = frames.map(|frame| {
                    commands
                        .spawn((ChildOf(id), Visibility::Inherited, frame))
                        .id()
                });
                for piece in &landscape.models["angler_rod"] {
                    piece.place(
                        &mut commands,
                        ids[fishing_pose::parent(&piece.name)],
                        Vec3::ZERO,
                    );
                }
                let mut cords = Vec::new();
                for piece in &landscape.models["angler_line"] {
                    if piece.name.starts_with("cord_") {
                        let cord = piece.place(&mut commands, ids[1], Vec3::ZERO);
                        commands
                            .entity(cord)
                            .insert(MeshMaterial3d(landscape.cord_materials[load].clone()));
                        cords.push(cord);
                    } else {
                        piece.place(&mut commands, ids[2], Vec3::ZERO);
                    }
                }
                v.tackle = Some(Tackle {
                    joints: ids,
                    cords,
                    load,
                });
            }
        } else if let Some(tackle) = v.tackle.take() {
            for e in tackle.joints {
                commands.entity(e).despawn();
            }
        }
        let gesture = p.need_pose().filter(|_| {
            !o.dead()
                && sleeping.is_none()
                && angling.is_none()
                && landing.is_none()
                && vault.is_none()
        });
        if let Some((action, u)) = gesture {
            let hinge = gesture_pose(&mut pose, action, u);
            for j in 0..2 {
                if (j == 1 || action == "Wash" || action == "Play")
                    && let Ok(mut tr) = transforms.get_mut(v.limbs.ids[j])
                {
                    *tr = hinge;
                }
            }
        }
        let dressing = controlled.and_then(|a| a.dressing).filter(|_| !o.dead() && sleeping.is_none());
        let wrapping = dressing.map(|(joint, u)| {
            let ids = [v.limbs.ids[0], v.limbs.ids[1]];
            let mut elbows = ids.map(|id| transforms.get(id).copied().unwrap_or_default());
            let hand = bandage_pose(&mut pose, &mut elbows, joint, u);
            for (id, elbow) in ids.into_iter().zip(elbows) {
                if let Ok(mut tr) = transforms.get_mut(id) {
                    *tr = elbow;
                }
            }
            hand
        });
        if let Some((roll, hand)) = v.dressing_roll && Some(hand) != wrapping {
            commands.entity(roll).despawn();
            v.dressing_roll = None;
        }
        if let Some(hand) = wrapping && v.dressing_roll.is_none() {
            let roll = commands.spawn((
                ChildOf(v.limbs.ids[hand]),
                Visibility::Inherited,
                Transform::from_xyz(0., -0.48, 0.055)
                    .with_rotation(Quat::from_rotation_y(1.5)),
            )).id();
            loot.spawn_loot(&mut commands, roll, crate::care::BANDAGE);
            v.dressing_roll = Some((roll, hand));
        }
        let held = match gesture {
            Some(("Drink", _)) => Some(true),
            Some(("Eat", _)) => Some(false),
            _ => None,
        };
        if let Some((food, old)) = v.snack
            && Some(old) != held
        {
            commands.entity(food).despawn();
            v.snack = None;
        }
        if let Some(drink) = held
            && v.snack.is_none()
        {
            let food = commands
                .spawn((
                    ChildOf(v.limbs.ids[1]),
                    Visibility::Inherited,
                    Transform::from_xyz(0., -0.48, 0.06)
                        .with_rotation(Quat::from_rotation_x(2.35))
                        .with_scale(Vec3::splat(if drink { 0.8 } else { 1.55 })),
                ))
                .id();
            let parts = if drink {
                food_assets.preview("Water cup").unwrap_or_default()
            } else {
                &landscape.models["apple_ripe"]
            };
            for piece in parts {
                piece.place(&mut commands, food, Vec3::Y * 0.066);
            }
            v.snack = Some((food, drink));
        }
        if let Some(mut worn) = worn {
            let dt = time.delta_secs().min(0.033);
            for i in 0..2 {
                let Some(id) = worn.hem[i] else { continue };
                let swing = pose[4 + i].rotation.to_euler(EulerRot::XYZ).0;
                let target = if seat.is_some() {
                    -0.93
                } else {
                    (swing.min(0.) * 0.73 - 0.06).max(-1.1)
                };
                let [mut angle, mut velocity] = worn.motion[i];
                velocity += ((target - angle) * 159. - velocity * 16.) * dt;
                angle = (angle + velocity * dt).clamp(-1.35, -0.015);
                worn.motion[i] = [angle, velocity];
                if let Ok(mut tr) = transforms.get_mut(id) {
                    tr.rotation = Quat::from_rotation_x(angle);
                }
            }
            if let Some(handle) = worn.grip
                && let Ok(mut tr) = transforms.get_mut(handle)
            {
                tr.scale = Vec3::splat(
                    if sawing
                        || wrapping.is_some()
                        || p.leading()
                        || visit.is_some()
                        || gesture.is_some()
                        || vault.is_some()
                        || angling.is_some()
                        || search.is_some()
                        || stock_reach.is_some()
                    {
                        0.001
                    } else {
                        1.
                    },
                );
            }
        }
        for (e, joint) in v.joints.into_iter().zip(pose) {
            if let Ok(mut tr) = transforms.get_mut(e) {
                *tr = joint;
            }
        }
        for &hood in &v.hood {
            if let Ok(mut vis) = staff_vis.get_mut(hood) {
                *vis = if p.equipment.gear & 1 == 0 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
        }
        let show = !p.leading()
            && visit.is_none()
            && search.is_none()
            && stock_reach.is_none()
            && angling.is_none()
            && weapon == crate::inventory::STAFF;
        for &staff in &v.staff {
            if let Ok(mut vis) = staff_vis.get_mut(staff) {
                *vis = if show {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
        }
    }
}

#[cfg(test)]
mod villager_tests {
    use super::*;
    #[test]
    fn side_vault_plants_gloves_and_sweeps_both_boots_laterally() {
        for tick in 16..=49 {
            let u = tick as f32 / 100.;
            let sill = vec3(
                0.,
                -0.7 * ((u - 0.19) / 0.23).clamp(0., 1.),
                0.49 - (u - 0.2) / 0.6,
            );
            let mut pose = walk_pose(0., 0., 0.);
            vault_pose(&mut pose, u, sill);
            for (i, side) in [1., -1.].into_iter().enumerate() {
                if i == 1 || tick <= 31 {
                    let palm = pose[2 + i].transform_point(vec3(0., -0.465, 0.));
                    assert!(palm.distance(sill + vec3(side * 0.244, 1.015, -0.025)) < 0.001);
                }
                if tick == 49 {
                    let leg = pose[4 + i];
                    let foot = leg.transform_point(vec3(0., -0.62, 0.));
                    assert!(
                        foot.x - leg.translation.x > 0.27 && foot.y > sill.y + 0.94,
                        "{foot:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn idle_bow_string_faces_up_for_every_heading() {
        for quarter in 0..4 {
            for time in [0., 0.6, 1.8] {
                let rot = Quat::from_rotation_y(quarter as f32 * FRAC_PI_2)
                    * walk_pose(time, 0., 0.)[2].rotation
                    * carried_bow()
                    * Quat::from_rotation_y(-0.4);
                assert!((rot * Vec3::Z).y > 0.99);
                assert!((rot * Vec3::X).y.abs() < 0.05);
            }
        }
    }
    #[test]
    fn sleeper_faces_up_with_head_at_pillow() {
        let m = Map::blank(16);
        for yaw in 0..4 {
            let bed = Object::at("Bed", 0, 0, yaw);
            let tr = sleep_frame(&m, &bed);
            let pose = sleeping_pose(0.);
            let head = tr.transform_point(pose[1].translation);
            let axis = Quat::from_rotation_y(yaw as f32 * FRAC_PI_2) * Vec3::Z;
            assert!(tr.rotation.mul_vec3(Vec3::Z).dot(Vec3::Y) > 0.999);
            assert!((head - bed.center()).dot(axis) < -0.30);
            assert!((head.y - 0.28 - 0.81).abs() < 0.03);
        }
    }
    #[test]
    fn run_has_contact_and_flight_without_clipping() {
        for run in [0.25, 0.6, 1.] {
            for i in 0..=240 {
                let pose = ground_pose(0., i as f32 / 240., 1., run);
                let ground = pose[4..]
                    .iter()
                    .flat_map(|leg| {
                        [-0.126, 0.218].map(|z| leg.transform_point(vec3(0., -0.62, z)).y)
                    })
                    .fold(f32::INFINITY, f32::min);
                assert!(ground >= -0.00001);
                if i % 120 == 0 {
                    assert!(ground.abs() < 0.00001);
                }
                if i % 120 == 60 {
                    assert!(ground > 0.001);
                }
            }
        }
    }
    #[test]
    fn movement_preview() {
        let Ok(path) = std::env::var("HEARTH_POSE_PREVIEW") else {
            return;
        };
        let mut data = String::new();
        for i in 0..90 {
            let t = i as f32 / 45.;
            let a = t - 0.47;
            let y = (5.15 * a - 9.5 * a * a).max(0.);
            let land = if a >= 5.15 / 9.5 {
                (0.24 - a + 5.15 / 9.5).max(0.)
            } else {
                0.
            };
            let mut jump = movement_pose(
                t,
                0.,
                0.,
                0.,
                spring_load(
                    if a < 0. && a >= -0.12 { -a } else { 0. },
                    if y > 0. { a } else { 0. },
                ),
                if y > 0. { a } else { 0. },
                if y > 0. { 5.15 - 19. * a } else { 0. },
                land,
                1.,
            );
            for j in &mut jump {
                j.translation.y += y;
            }
            let low = (t * 5.).min(1.).min((2. - t) * 5.);
            let walk = ((t - 0.45) * 6.)
                .clamp(0., 1.)
                .min(((1.65 - t) * 6.).clamp(0., 1.));
            for pose in [
                jump,
                movement_pose(t, t * 1.22, walk, 0., low, 0., 0., 0., 1.),
            ] {
                for joint in pose {
                    data.push_str(&format!("{:?}\n", joint.compute_matrix().to_cols_array()));
                }
            }
        }
        std::fs::write(path, data).unwrap();
    }
    #[test]
    fn guard_raises_hands_and_keeps_feet_on_the_walk_cycle() {
        let mut pose = walk_pose(0., 0.25, 0.7);
        let feet = [pose[4], pose[5]];
        let wrist = guard_pose(&mut pose, 1., Quat::IDENTITY);
        for arm in &pose[2..4] {
            let palm = arm.transform_point(vec3(0., -0.465, 0.));
            assert!(palm.z > 0.3 && palm.y > 0.94, "{palm:?}");
        }
        let blade = pose[3].rotation * wrist * Vec3::Y;
        assert!(blade.x > 0.6 && blade.y > 0.5);
        assert_eq!(feet, [pose[4], pose[5]]);
    }
    #[test]
    fn melee_reaches_forward_and_returns_to_guard() {
        for weapon in [0, crate::inventory::SWORD] {
            let sword = weapon == crate::inventory::SWORD;
            let tip = |swing| {
                let mut pose = walk_pose(0., 0., 0.);
                let wrist = attack_pose(&mut pose, weapon, swing, 0., 0.);
                pose[3].transform_point(
                    vec3(-0.011, -0.465, 0.011)
                        + wrist * Vec3::Y * if sword { 1.017 } else { 0.69 },
                )
            };
            assert!(tip(0.45).z > if sword { 1.30 } else { 0.96 });
            assert!(tip(0.71).y > 1.4);
            assert!(tip(0.).distance(tip(1.)) < 0.001);
        }
    }
    #[test]
    fn staff_thrusts_forward_then_sweeps_and_recovers() {
        let sample = |swing| {
            let mut pose = walk_pose(0., 0., 0.);
            let wrist = attack_pose(&mut pose, crate::inventory::STAFF, swing, 0., 0.);
            (pose, wrist)
        };
        let (ready, _) = sample(1.);
        let (hit, wrist) = sample(0.45);
        let (sweep, _) = sample(0.28);
        let (done, _) = sample(0.);
        let tip = hit[3].transform_point(vec3(-0.011, -0.465, 0.011) + wrist * Vec3::Z * 1.15);
        assert!(tip.z > 0.85, "{tip:?}");
        assert!(hit[2].rotation.angle_between(ready[2].rotation) > 0.35);
        assert!(sweep[3].rotation.angle_between(hit[3].rotation) > 0.2);
        assert!(done[3].rotation.angle_between(ready[3].rotation) < 0.001);
        let mut sword = walk_pose(0., 0., 0.);
        attack_pose(&mut sword, crate::inventory::SWORD, 0.45, 0., 0.);
        assert!(hit[3].rotation.angle_between(sword[3].rotation) > 0.15);
    }
    #[test]
    fn sneak_stays_low_and_has_support() {
        for i in 0..120 {
            let pose = movement_pose(0., i as f32 / 120., 1., 0., 1., 0., 0., 0., 1.);
            assert!(pose[0].translation.y < 0.5);
            let ground = pose[4..]
                .iter()
                .flat_map(|leg| [-0.126, 0.218].map(|z| leg.transform_point(vec3(0., -0.62, z)).y))
                .fold(f32::INFINITY, f32::min);
            assert!(ground.abs() < 0.00001);
        }
    }
    #[test]
    fn support_boot_stays_planted() {
        for i in 0..=120 {
            let pose = walk_pose(0., i as f32 / 120., 1.);
            let ground = pose[4..]
                .iter()
                .flat_map(|leg| [-0.126, 0.218].map(|z| leg.transform_point(vec3(0., -0.62, z)).y))
                .fold(f32::INFINITY, f32::min);
            assert!(ground.abs() < 0.00001);
        }
    }
    #[test]
    fn looking_sideways_steps_across_instead_of_forward() {
        let mut pose = walk_pose(0., 0.25, 1.);
        let before = pose[4].rotation;
        look_stride(&mut pose, 0., Vec3::X * 2.85, 0.25, 1., 0.);
        assert_ne!(pose[4].rotation, before);
        let ground = pose[4..]
            .iter()
            .flat_map(|leg| [-0.126, 0.218].map(|z| leg.transform_point(vec3(0., -0.62, z)).y))
            .fold(f32::INFINITY, f32::min);
        assert!(ground > -0.04, "strafe sole {ground}");
    }
}

#[derive(Component)]
struct Worn {
    hem: [Option<Entity>; 2],
    motion: [[f32; 2]; 2],
    grip: Option<Entity>,
    signature: (u8, usize, bool, bool, [Option<usize>; 6], usize, bool, bool, [u8; 14], Option<usize>),
    roots: Vec<Entity>,
}

// Undo the loot display yaw, point the tips fore/aft and roll the string upward.
fn carried_bow() -> Quat {
    Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_y(FRAC_PI_2 + 0.4)
}

pub(crate) fn strap_transform(side: usize, item: usize, kind: usize) -> Transform {
    use crate::inventory::*;
    let (x, d, bottom) = match kind {
        SCOUT => (0.23, 0.32, 0.72),
        TRAIL => (0.28, 0.34, 0.67),
        RANGER => (0.31, 0.36, 0.625),
        PORTER => (0.34, 0.38, 0.575),
        _ => (0.29, 0.355, 0.63),
    };
    let sign = if side == 0 { 1. } else { -1. };
    if matches!(kind, SCOUT..=PORTER) {
        return match side {
            0 | 1 => Transform::from_xyz(sign * x, if item == TORCH { 0.67 } else { 0.78 }, -d),
            2 => Transform::from_xyz(0., bottom - 0.18, -d - 0.03),
            3 => Transform::from_xyz(0., if item == TORCH { 0.77 } else { 0.91 }, -d - 0.24),
            4 | 5 => Transform::from_xyz(if side == 4 { 0.18 } else { -0.18 }, 0.62, -0.61),
            _ => Transform::IDENTITY,
        };
    }
    // Viewed from behind, the character's positive X is the left strap.
    let sign = if side == 0 { 1. } else { -1. };
    let y = if item == crate::inventory::TORCH {
        0.60
    } else {
        0.72
    };
    Transform::from_xyz(0.043 + sign * 0.29, y, -0.355)
        .with_rotation(Quat::from_rotation_z(-sign * 0.12))
}

fn dress(
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    packs: Res<crate::town_harvest::Models>,
    mut c: Commands,
    t: Res<Town>,
    actors: Query<(Entity, &Villager, Option<&Worn>)>,
    armor: Res<art::TownArmor>,
    loot: Res<art::LootKit>,
    hands: Res<art::HandWeapons>,
    kit: Res<crate::town_fauna_art::Kit>,
    land: Res<Landscape>,
) {
    if !t.active {
        return;
    }
    for (id, v, worn) in &actors {
        let Some((object, person, profile)) = t
            .map
            .objects
            .iter()
            .find(|o| o.kind == "Villager" && v.key == (o.x, o.z, o.level))
            .and_then(|o| {
                o.person
                    .as_ref()
                    .map(|p| (o, p, crate::town_species::of(o)))
            })
        else {
            continue;
        };
        let (back, waist) = person.equipment.worn_bags();
        let chopping = !object.dead()
            && matches!(
                person.work_pose(&t.map),
                Some(crate::town_colony::WorkPose::Chop(_))
            );
        let building = !object.dead()
            && matches!(
                person.work_pose(&t.map),
                Some(crate::town_colony::WorkPose::Build(_))
            );
        let weapon = if chopping {
            crate::town_colony::CHOPPING_AXE
        } else {
            person.equipment.weapon
        };
        let (right_grip, left_grip) = object.injuries.as_ref().map_or((true, true), |v| (
            town_health::clinical::can_grip(v, true), town_health::clinical::can_grip(v, false)));
        let weapon = if !right_grip || matches!(weapon, 1 | 4) && !left_grip { 3 } else { weapon };
        let implants=object.injuries.as_ref().map_or([0;14],|v|v.clinical.implants);
        let signature = (
            person.equipment.gear,
            weapon,
            back,
            waist,
            person
                .equipment
                .pack
                .as_ref()
                .map(|p| p.mounts())
                .unwrap_or_default(),
            person
                .equipment
                .pack
                .as_ref()
                .map_or(crate::inventory::BACKPACK, |p| p.kind()),
            building,
            !object.dead() && left_grip && person.shield_raised(),
            implants,
            person.equipment.worn_armor(1),
        );
        if let Some(old) = worn {
            if old.signature == signature {
                continue;
            }
            for &root in &old.roots {
                c.entity(root).despawn();
            }
        }
        let mut grip = None;
        let mut roots = vec![];
        let mut hem = [None; 2];
        if signature.3 {
            let bag = c
                .spawn((
                    ChildOf(v.joints[0]),
                    Visibility::Inherited,
                    Transform::from_xyz(0.26, 0.06, -0.02)
                        .with_rotation(Quat::from_rotation_y(-1.35)),
                ))
                .id();
            for part in packs.preview("Waist pack").unwrap() {
                part.place(&mut c, bag, Vec3::ZERO);
            }
            roots.push(bag);
        }
        if signature.2 {
            for (side, item) in signature.4.into_iter().enumerate() {
                let Some(item) = item else { continue };
                let Some(parts) = packs.preview(crate::items::NAMES[item]) else {
                    continue;
                };
                let torch = item == crate::inventory::TORCH;
                let mut socket = strap_transform(side, item, signature.5);
                socket.translation -= JOINTS[0].1;
                let root = c
                    .spawn((ChildOf(v.joints[0]), Visibility::Inherited, socket))
                    .id();
                if torch {
                    crate::town_fire::torch(&mut c, root, parts);
                } else {
                    for part in parts {
                        part.place(&mut c, root, Vec3::ZERO);
                    }
                }
                roots.push(root);
            }
            for part in packs.worn(signature.5) {
                roots.push(part.place(&mut c, v.joints[0], JOINTS[0].1));
            }
        }
        if signature.7 {
            // Reuse the Workshop board, brass trim and boss in the source's +Z frame.
            // The guarding arm stays behind the grip and the lower legs remain exposed.
            let root = c.spawn((
                ChildOf(id), Visibility::Inherited,
                Transform::from_xyz(0.07, 0.94, 0.54).with_scale(Vec3::splat(1.22)),
            )).id();
            if let Some(parts) = land.models.get("workshop/wardrobe/shields/oak roundshield")
                .filter(|parts| parts.iter().any(|p| p.name.contains("OakRoundshield")))
            {
                for part in parts {
                    let id = part.place(&mut c, root, vec3(0.496, 0.689, 0.214));
                    c.entity(id).insert(crate::hit::TownSurface::Shield);
                }
            } else {
                // Standalone installs can run without the editable Workshop library.
                let board = Mesh::from(Cylinder::new(0.31, 0.11))
                    .rotated_by(Quat::from_rotation_x(FRAC_PI_2));
                c.spawn((
                    ChildOf(root), Mesh3d(meshes.add(board)),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: Color::srgb(0.48, 0.27, 0.11),
                        perceptual_roughness: 0.86, ..default()
                    })),
                    crate::hit::TownSurface::Shield,
                ));
            }
            roots.push(root);
        }
        if land.use_outfits && !person.arena_survivor && profile.wear_outfit() && !person.is_undead() {
            let variant = crate::town_fauna_art::outfit(&person.name);
            for part in &kit.clothes[variant] {
                let joint = part.name.split('_').nth(1).unwrap();
                if signature.0 & (if joint == "head" { 1 } else { 2 }) != 0 {
                    continue;
                }
                if joint.starts_with("hem") {
                    let i = usize::from(joint == "hemR");
                    let pin = vec3(if i == 0 { 0.106 } else { -0.106 }, 0.644, 0.233);
                    let parent = *hem[i].get_or_insert_with(|| {
                        let id = c
                            .spawn((
                                ChildOf(v.joints[0]),
                                Transform::from_translation(pin - JOINTS[0].1),
                                Visibility::Inherited,
                            ))
                            .id();
                        roots.push(id);
                        id
                    });
                    part.place(&mut c, parent, pin);
                } else if let Some(j) = JOINTS.iter().position(|&(s, _)| s == joint) {
                    let parent = v.limbs.parent(v.joints, j, part, &meshes);
                    let id=part.place(&mut c, parent, JOINTS[j].1);
                    if j>=2 {
                        let bone=Bone { key:town_health::key(object), part:v.limbs.part(parent,j) };
                        c.entity(id).insert(LimbVisual { owner:v.key, joint:town_health::joint(bone,part.t.translation) });
                    }
                    roots.push(id);
                }
            }
        }
        let clothing_key = match signature.9 {
            Some(crate::items::LEATHER_VEST) => Some("hearth/leather vest"),
            Some(crate::items::LINEN_SHIRT) => Some("hearth/linen shirt"),
            _ => None,
        };
        let worn_clothing = clothing_key.filter(|key| land.models.get(*key).is_some_and(|parts| !parts.is_empty()));
        if profile.capabilities.armor
            && let Some(key) = worn_clothing
            && let Some(parts) = land.models.get(key)
        {
            for part in parts {
                let Some(bone) = part.name.split('_').nth(1) else { continue };
                let Some(joint) = JOINTS.iter().position(|&(name, _)| name == bone) else { continue };
                let mut fitted = part.clone();
                fitted.t.translation *= profile.armor_scale();
                fitted.t.scale *= profile.armor_scale();
                let parent = v.limbs.parent(v.joints, joint, &fitted, &meshes);
                let entity = fitted.place(&mut c, parent, JOINTS[joint].1);
                let bone = Bone { key: (v.key.0, v.key.1, v.key.2, false), part: v.limbs.part(parent, joint) };
                c.entity(parent).insert(bone);
                c.entity(entity).insert((crate::hit::TownSurface::Actor(bone, parent),
                    LimbVisual { owner:v.key, joint:town_health::joint(bone, fitted.t.translation) }));
                roots.push(entity);
            }
        }
        for part in armor.0.iter().filter(|_| profile.capabilities.armor) {
            let mut it = part.name.split('_');
            let Some(bone) = it.nth(1) else {
                continue;
            };
            let Some(slot) = it.nth(1).and_then(|s| {
                ["helmet", "chest", "legs", "boots", "gloves"]
                    .iter()
                    .position(|&k| k == s)
            }) else {
                continue;
            };
            if signature.0 & (1 << slot) == 0 || slot == 1 && worn_clothing.is_some() {
                continue;
            }
            if let Some(j) = JOINTS.iter().position(|&(name, _)| name == bone) {
                let mut fitted = part.clone();
                fitted.t.translation *= profile.armor_scale();
                fitted.t.scale *= profile.armor_scale();
                let parent = v.limbs.parent(v.joints, j, &fitted, &meshes);
                let id = fitted.place(&mut c, parent, JOINTS[j].1);
                let bone = Bone {
                    key: (v.key.0, v.key.1, v.key.2, false),
                    part: v.limbs.part(parent, j),
                };
                c.entity(parent).insert(bone);
                c.entity(id).insert((crate::hit::TownSurface::Actor(bone, parent),
                    LimbVisual { owner:v.key, joint:town_health::joint(bone, fitted.t.translation) }));
                roots.push(id);
            }
        }
        for joint in 2..14 {
            let item=match signature.8[joint] {
                town_health::clinical::PEG_LEG=>crate::inventory::PEG_LEG,
                town_health::clinical::HOOK=>crate::inventory::HOOK,
                town_health::clinical::WOOD_ARM=>crate::inventory::WOOD_ARM,
                town_health::clinical::WOOD_LEG=>crate::inventory::WOOD_LEG,
                town_health::clinical::PROSTHETIC=>crate::inventory::PROSTHETIC,
                _=>continue,
            };
            let side=if (2..=4).contains(&joint)||(8..=10).contains(&joint) {1.} else {-1.};
            let parent=match joint {2..=4=>2,5..=7=>3,8..=10=>4,_=>5};
            let y=match joint {2|5=>-0.08,3|6=>-0.30,4|7=>-0.49,8|11=>-0.18,9|12=>-0.40,_=>-0.54};
            let root=c.spawn((ChildOf(v.joints[parent]),Visibility::Inherited,
                Transform::from_xyz(if joint>=8 {side*0.13}else{side*0.03},y,0.02).with_scale(Vec3::splat(0.65)))).id();
            loot.spawn_loot(&mut c,root,item);
            roots.push(root);
        }
        let weapon = (!signature.6 && profile.capabilities.held_items).then_some(signature.1);
        if matches!(weapon, Some(crate::inventory::AXE | crate::inventory::SWORD | crate::inventory::STICK | crate::inventory::KNIFE | crate::inventory::SPEAR | crate::inventory::HAMMER..=crate::inventory::BASKET)) {
            // Original Sculta hand center minus the arm pivot, before loot display transforms.
            let root = c
                .spawn((
                    ChildOf(v.limbs.ids[1]),
                    Visibility::Inherited,
                    Transform::from_xyz(-0.011, -0.465, 0.011)
                        .with_rotation(Quat::from_rotation_x(1.50)),
                ))
                .id();
            grip = Some(root);
            if (crate::inventory::HAMMER..=crate::inventory::BASKET).contains(&signature.1) {
                for part in &loot.hand_tools[signature.1-crate::inventory::HAMMER] {part.place(&mut c,root,Vec3::ZERO);}
            } else if signature.1 == crate::inventory::STICK {
                // Point the twig's fork (-Z) along the swing axis (+Y), gripping the straight end.
                let shaft = c.spawn((
                    ChildOf(root),
                    Visibility::Inherited,
                    Transform::from_xyz(0., 0.28, -0.034)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                )).id();
                loot.spawn_loot(&mut c, shaft, signature.1);
            } else {
                let source=match signature.1 {
                    crate::inventory::SPEAR=>&hands.3,
                    crate::inventory::KNIFE=>&hands.2,
                    crate::inventory::AXE=>&hands.0,
                    _=>&hands.1,
                };
                for part in source {part.place(&mut c,root,Vec3::ZERO);}
            }
            roots.push(root);
        } else if matches!(weapon, Some(1 | 4)) {
            let bow = signature.1 == 1;
            let hand = if bow { 2 } else { 3 };
            let offset = if bow {
                vec3(0.09, -0.46, 0.08)
            } else {
                vec3(-0.08, -0.48, 0.12)
            };
            let rot = if bow {
                carried_bow()
            } else {
                Quat::from_rotation_y(1.5) * Quat::from_rotation_z(0.48)
            };
            let root = c
                .spawn((
                    ChildOf(v.limbs.ids[hand - 2]),
                    Transform::from_translation(offset).with_rotation(rot),
                    Visibility::Inherited,
                ))
                .id();
            grip = Some(root);
            loot.spawn_loot(&mut c, root, signature.1);
            roots.push(root);
        } else if weapon == Some(crate::inventory::TORCH) {
            let wrist = Quat::from_rotation_x(1.68) * Quat::from_rotation_z(0.20);
            let socket = Transform::from_translation(
                vec3(-0.011, -0.465, 0.011) - wrist * Vec3::Y * 0.19,
            ).with_rotation(wrist);
            let root = c.spawn((ChildOf(v.limbs.ids[1]), Visibility::Inherited, socket)).id();
            crate::town_fire::torch(&mut c, root, packs.preview("Torch").unwrap());
            grip = Some(root);
            roots.push(root);
        } else if weapon == Some(crate::inventory::STAFF) && !profile.built_in_staff {
            let root = c
                .spawn((
                    ChildOf(v.limbs.ids[1]),
                    Visibility::Inherited,
                    Transform::IDENTITY,
                ))
                .id();
            grip = Some(root);
            for part in land.goblin_staff() {
                part.place(&mut c, root, JOINTS[3].1);
            }
            roots.push(root);
        }
        if signature.6 {
            let root = c
                .spawn((
                    ChildOf(v.limbs.ids[1]),
                    Visibility::Inherited,
                    Transform::from_xyz(-0.011, -0.465, 0.011)
                        .with_rotation(Quat::from_rotation_x(2.72)),
                ))
                .id();
            grip = Some(root);
            let wood = materials.add(StandardMaterial {
                base_color: Color::srgb(0.43, 0.24, 0.10),
                perceptual_roughness: 0.83,
                ..default()
            });
            let steel = materials.add(StandardMaterial {
                base_color: Color::srgb(0.22, 0.25, 0.28),
                metallic: 0.72,
                perceptual_roughness: 0.34,
                ..default()
            });
            let face = materials.add(StandardMaterial {
                base_color: Color::srgb(0.69, 0.67, 0.58),
                metallic: 0.55,
                perceptual_roughness: 0.29,
                ..default()
            });
            for (shape, position, material) in [
                (
                    Cuboid::new(0.055, 0.38, 0.055),
                    Vec3::new(0., 0.11, 0.),
                    wood,
                ),
                (
                    Cuboid::new(0.12, 0.11, 0.24),
                    Vec3::new(0., 0.31, 0.),
                    steel,
                ),
                (
                    Cuboid::new(0.125, 0.115, 0.05),
                    Vec3::new(0., 0.31, 0.126),
                    face,
                ),
            ] {
                c.spawn((
                    Mesh3d(meshes.add(Mesh::from(shape))),
                    MeshMaterial3d(material),
                    Transform::from_translation(position),
                    ChildOf(root),
                ));
            }
            roots.push(root);
        }
        c.entity(id).insert(Worn {
            hem,
            motion: [[0.; 2]; 2],
            grip,
            signature,
            roots,
        });
    }
}

#[path = "../entities/fauna/art/cat.rs"]
mod cat;
#[path = "../entities/player/art/goblin.rs"]
mod goblin;
#[path = "../visuals/animation/stride.rs"]
mod stride;
#[path = "../content/workshop/people.rs"]
pub(crate) mod workshop_people;

#[path = "../content/library/people.rs"]
pub(crate) mod library_people;

#[test]
fn meal_reaches_mouth_then_hand_returns() {
    let mut pose = JOINTS.map(|(_, v)| Transform::from_translation(v));
    let start = pose[3].transform_point(vec3(0., -0.48, 0.06));
    let elbow = gesture_pose(&mut pose, "Eat", 0.5);
    let bite = pose[3].transform_point(elbow.transform_point(vec3(0., -0.48, 0.06)));
    assert!(bite.distance(vec3(0., 1.25, 0.26)) < 0.2, "{bite:?}");
    assert!(bite.y > start.y + 0.5);
    let mut rest = JOINTS.map(|(_, v)| Transform::from_translation(v));
    assert_eq!(gesture_pose(&mut rest, "Eat", 1.), Transform::IDENTITY);
    assert_eq!(rest[3].rotation, Quat::IDENTITY);
}
