use super::*;
use bevy::render::{
    primitives::Aabb,
    render_asset::RenderAssetUsages,
    render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
    view::RenderLayers,
};
use town::{Map, Object};
use town_buildings::{Finish, HouseKit};
const TILE: u32 = 160;
const EXTRA: &[&str] = &[
    "Curtains",
    "Door",
    "Window",
    "Casement",
    "Opening",
    "Wall",
    "Grass",
    "Sand",
    "Path",
    "Water",
    "Raise",
    "Dig",
    "Flatten",
    "Floor",
    "Balcony",
    "Open wall",
    "Railing",
];
fn names() -> impl Iterator<Item = &'static str> {
    town::HOMES
        .iter()
        .chain(EXTRA)
        .copied().chain(town_land::PROPS.snapshot().as_ref().clone())
        .chain(items::NAMES[inventory::WOLF..=inventory::BEAR].iter().copied())
        .chain(items::NAMES[inventory::DEER..=inventory::SHELL].iter().copied())
        .chain([
            "Log",
            "Plank",
            "Stick",
            "Bone",
            "Meat",
            "Apple",
            "Backpack",
            "Cloth",
            "Water cup",
            "Waist pack",
            "Jewelry box",
            "Amber ring",
            "Torch",
            "Turkey carcass",
            "Scout pack",
            "Trail pack",
            "Ranger pack",
            "Porter pack",
            "Bedroll",
            "Canteen",
            "Berries",
            "Blueberries",
            "Blackberries",
            "Flour",
            "Bread",
            "Cooked Meat",
            "Cotton",
            "String",
            "Bone Dust",
            "Egg",
            "Bird nest",
            "Leaf",
            "Wheat seeds",
            "Cotton seeds",
            "Berry seeds",
            "Blueberry seeds",
            "Blackberry seeds",
            "Apple seeds",
            "Acorn",
            "Pinecone",
            "Leather",
            "Horse saddle",
        ])
}
// Keep equipment separate from furniture with the same name (Chest).
const GEAR: &[usize] = &[
    0,
    1,
    4,
    5,
    6,
    7,
    8,
    9,
    10,
    items::LEATHER_VEST,
    items::LINEN_SHIRT,
    inventory::SWORD, inventory::KNIFE, inventory::SPEAR,
    inventory::HAMMER, inventory::PICKAXE, inventory::HOE, inventory::DIGGING_STICK,
    inventory::SHOVEL, inventory::SICKLE, inventory::SAW, inventory::NEEDLE, inventory::BASKET,
    inventory::STAFF,
    inventory::ROD,
    inventory::BAIT,
    inventory::RATION,
    inventory::HERB_SEED,
    inventory::HERB,
    inventory::MEDICINE,
    inventory::MEDKIT,
    inventory::PEG_LEG,
    inventory::HOOK,
    inventory::WOOD_ARM,
    inventory::WOOD_LEG,
    inventory::PROSTHETIC,
];
const COLS: usize = 32;
fn atlas_rows() -> u32 {
    (names().count() + GEAR.len()).div_ceil(COLS).max(8) as u32
}
#[derive(Resource, Default)]
// Keep the 3D library render target separate from the painted inventory atlas.
pub struct Icons(Handle<Image>, Handle<Image>, Handle<Image>, Handle<Image>);
#[path = "../../editor/build/icons.rs"]
mod build_icons;
const PAINTED_ITEMS: usize = 59;
const PAINTED_COLS: usize = 10;
fn painted_inventory() -> Image {
    painted_sheet(include_bytes!("../../../assets/icons/painted/inventory.png"))
}
fn painted_sheet(bytes: &[u8]) -> Image {
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        default(),
    ).expect("Embedded inventory atlas")
}

#[test]
fn painted_items_have_unique_padded_tiles() {
    let sheet = painted_inventory();
    assert_eq!(sheet.width(), TILE * PAINTED_COLS as u32);
    assert_eq!(sheet.height(), TILE * 6);
    let data = sheet.data.as_ref().unwrap();
    let mut seen = std::collections::HashSet::new();
    for key in &items::PICKUP_KEYS[PAINTED_ITEMS..] {
        assert!(Icons::default().addition(key).is_some(), "missing {key}");
    }
    for id in 0..PAINTED_ITEMS {
        let (_, rect) = Icons::default().item(id).unwrap();
        let mut pixels = Vec::new();
        for y in 0..TILE {
            for x in 0..TILE {
                let offset = ((rect.min.y as u32 + y) * sheet.width() + rect.min.x as u32 + x) as usize * 4;
                let alpha = data[offset + 3];
                if x == 0 || y == 0 || x == TILE - 1 || y == TILE - 1 {
                    assert_eq!(alpha, 0);
                }
                pixels.push(alpha);
            }
        }
        assert!(pixels.iter().filter(|&&a| a > 128).count() > 500);
        assert!(seen.insert(pixels));
    }
}
impl Icons {
    fn addition(&self, key: &str) -> Option<(Handle<Image>, Rect)> {
        static SLOTS: std::sync::LazyLock<std::collections::HashMap<String, usize>> =
            std::sync::LazyLock::new(|| {
                serde_json::from_str::<Vec<String>>(include_str!("../../../assets/icons/painted/additions.json"))
                    .expect("Embedded painted icon keys")
                    .into_iter().enumerate().map(|(i, key)| (key, i)).collect()
            });
        let i = *SLOTS.get(key)?;
        let min = vec2((i % PAINTED_COLS) as f32, (i / PAINTED_COLS) as f32) * TILE as f32;
        Some((self.3.clone(), Rect { min, max: min + Vec2::splat(TILE as f32) }))
    }
    pub fn get(&self, name: &str) -> Option<Handle<Image>> {
        self.rect(name).map(|_| self.0.clone())
    }
    pub fn rect(&self, name: &str) -> Option<Rect> {
        if let Some(id) = items::pickup(name) {
            return self.model_item(id).map(|(_, rect)| rect);
        }
        let index = INDEX.snapshot();
        let i = *index.get(name).or_else(|| index.get(crate::capabilities::variant_of(name)?))?;
        Some(Self::tile(i))
    }
    pub fn item(&self, item: usize) -> Option<(Handle<Image>, Rect)> {
        if item < PAINTED_ITEMS {
            let min = vec2((item % PAINTED_COLS) as f32, (item / PAINTED_COLS) as f32) * TILE as f32;
            return Some((self.1.clone(), Rect { min, max: min + Vec2::splat(TILE as f32) }));
        }
        self.addition(items::PICKUP_KEYS.get(item)?)
    }
    pub(crate) fn model_item(&self, item: usize) -> Option<(Handle<Image>, Rect)> {
        let rect = if let Some(i) = GEAR.iter().position(|&id| id == item) {
            Self::tile(names().count() + i)
        } else {
            self.rect(items::NAMES.get(item)?)?
        };
        Some((self.0.clone(), rect))
    }
    fn tile(i: usize) -> Rect {
        let min = vec2((i % COLS) as f32, (i / COLS) as f32) * TILE as f32;
        Rect {
            min,
            max: min + Vec2::splat(TILE as f32),
        }
    }
}
#[derive(Component)]
pub struct Studio;
#[derive(Component)]
struct Sample(usize);
// Keep the studio alive until the textured pipeline has drawn, even on a cold GPU cache.
#[derive(Resource, Clone, Default)]
struct Warm(std::sync::Arc<std::sync::atomic::AtomicUsize>);
fn watch_studio(cache: Res<bevy::render::render_resource::PipelineCache>, warm: Res<Warm>) {
    use std::sync::atomic::Ordering::Relaxed;
    if warm.0.load(Relaxed) == usize::MAX {
        return;
    }
    if cache.waiting_pipelines().next().is_none() {
        warm.0.fetch_add(1, Relaxed);
    } else {
        warm.0.store(0, Relaxed);
    }
}
pub fn install(app: &mut App) {
    let warm = Warm::default();
    app.insert_resource(warm.clone());
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        render.insert_resource(warm).add_systems(
            bevy::render::Render,
            watch_studio.in_set(bevy::render::RenderSet::Cleanup),
        );
    }
    app.init_resource::<Spin>()
        .add_systems(Update, spin.after(town_pack::book::ui::draw))
        .init_resource::<Icons>()
        .add_systems(PostStartup, setup)
        .add_systems(Update, frame);
}
static INDEX: crate::vault::Live<std::collections::HashMap<&str, usize>> =
    crate::vault::Live::new(|| names().enumerate().map(|(i, k)| (k, i)).collect());

pub(crate) fn reload(world: &mut World) {
    use bevy::ecs::system::RunSystemOnce;
    INDEX.reload();
    let mut spin = world.resource_mut::<Spin>();
    spin.models.clear();
    let old = spin.current.take().map(|(_, e)| e);
    let stage = spin.stage.take().map(|s| s.root);
    let studio: Vec<_> = world.query_filtered::<Entity, (With<Studio>, Without<DisplayCamera>, Without<crate::settlement_ui::RosterCamera>)>().iter(world).collect();
    for e in studio.into_iter().chain(old).chain(stage) { world.despawn(e); }
    world.resource::<Warm>().0.store(0, std::sync::atomic::Ordering::Relaxed);
    world.run_system_once(setup).expect("refresh vault atlas");
}
fn setup(
    mut c: Commands,
    mut kit: ResMut<HouseKit>,
    mut land: ResMut<town_land::Landscape>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut finishes: ResMut<Assets<Finish>>,
    mut images: ResMut<Assets<Image>>,
    mut icons: ResMut<Icons>,
    birds: Res<town_fauna_art::Kit>,
    wood: Res<town_harvest::Models>,
    mut loot: ResMut<art::LootKit>,
) {
    if icons.2 == Handle::default() { icons.2 = images.add(build_icons::sheet()); }
    if icons.3 == Handle::default() {
        icons.3 = images.add(painted_sheet(include_bytes!("../../../assets/icons/painted/additions.png")));
    }
    if icons.1 == Handle::default() { icons.1 = images.add(painted_inventory()); }
    loot.fill_staff(&land.goblin_staff());
    let mut image = Image::new_fill(
        Extent3d {
            width: TILE * COLS as u32,
            height: TILE * atlas_rows(),
            ..default()
        },
        TextureDimension::D2,
        &[0; 4],
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
    if images.contains(icons.0.id()) && icons.0 != Handle::default() {
        images.insert(icons.0.id(), image);
    } else {
        icons.0 = images.add(image);
    }
    let layer = RenderLayers::layer(19);
    c.spawn((
        Studio,
        Camera3d::default(),
        Camera {
            order: -3,
            target: icons.0.clone().into(),
            clear_color: Color::NONE.into(),
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: bevy::render::camera::ScalingMode::FixedVertical {
                viewport_height: atlas_rows() as f32 * 10.,
            },
            ..OrthographicProjection::default_3d()
        }),
        view(),
        layer.clone(),
    ));
    c.spawn((
        Studio,
        DirectionalLight {
            illuminance: 14000.,
            ..default()
        },
        Transform::from_xyz(-2., 5., 4.).looking_at(Vec3::ZERO, Vec3::Y),
        layer.clone(),
    ));
    for (i, &item) in GEAR.iter().enumerate() {
        let root = c
            .spawn((
                Transform::default(),
                Visibility::Inherited,
                Studio,
                Sample(names().count() + i),
                layer.clone(),
            ))
            .id();
        loot.spawn_loot(&mut c, root, item);
    }
    for (i, name) in names().enumerate() {
        let name = if name == "Open wall" { "Opening" } else { name };
        let mut o = Object::at(name, 0, 0, 0);
        if name == "Room" {
            o.roof = 3;
        }
        let parts = match name {
            "Turkey carcass" => Some(town_fauna::Kind::Turkey),
            "Wolf carcass" => Some(town_fauna::Kind::Wolf),
            "Bear carcass" => Some(town_fauna::Kind::Bear),
            "Deer carcass" => Some(town_fauna::Kind::Deer),
            "Horse carcass" => Some(town_fauna::Kind::Horse),
            "Chicken carcass" => Some(town_fauna::Kind::Chicken),
            _ => None,
        }
        .map(|k| birds.species[k as usize][0].as_slice())
        .or_else(|| wood.preview(name));
        let root = if let Some(parts) = parts {
            let root = c.spawn((Transform::default(), Visibility::Inherited)).id();
            for part in parts {
                part.place(&mut c, root, Vec3::ZERO);
            }
            root
        } else if matches!(name, "Floor" | "Balcony" | "Railing") {
            let mut m = Map::blank(24);
            for x in 0..3 {
                for z in 0..2 {
                    let mut tile = Object::at("Floor", x, z, 0);
                    tile.rails = match name {
                        "Balcony" => 15,
                        "Railing" => 1,
                        _ => 0,
                    };
                    m.objects.push(tile);
                }
            }
            house_preview(&mut c, &mut kit, &mut finishes, &mut land, &mut mats, &m)
        } else if town::home(&o) || town::fixture(name) {
            let mut m = Map::blank(24);
            m.place(o);
            house_preview(&mut c, &mut kit, &mut finishes, &mut land, &mut mats, &m)
        } else {
            town_land::preview(&mut c, &mut land, &mut mats, &o)
        };
        c.entity(root).insert((Studio, Sample(i), layer.clone()));
    }
}
pub fn house_preview(
    c: &mut Commands,
    kit: &mut HouseKit,
    finishes: &mut Assets<Finish>,
    land: &mut town_land::Landscape,
    mats: &mut Assets<StandardMaterial>,
    m: &Map,
) -> Entity {
    let root = town_buildings::preview(c, kit, finishes, m);
    if m.objects
        .first()
        .is_some_and(|o| town::ROOMS.contains(&o.kind.as_str()))
    {
        for o in m
            .objects
            .iter()
            .filter(|o| town_land::PROPS.snapshot().contains(&o.kind.as_str()))
        {
            let prop = town_land::placement_preview(c, land, mats, o, 0.);
            c.entity(prop).insert((
                ChildOf(root),
                Transform::from_xyz(
                    o.x as f32 + 0.5 * o.w as f32,
                    0.12,
                    o.z as f32 + 0.5 * o.d as f32,
                ),
            ));
        }
    }
    root
}
fn view() -> Transform {
    Transform::from_xyz(50., 48., 90.).looking_at(Vec3::ZERO, Vec3::Y)
}
// Frame each model in camera space including rotated children and roof overhangs.
// Only keep the shared texture once Bevy has warmed both PBR pipelines.
fn frame(
    mut c: Commands,
    mut n: Local<u32>,
    mut epoch: Local<u64>,
    warm: Res<Warm>,
    mut attempts: Local<u32>,
    mut roots: Query<(Entity, &Sample, &mut Transform)>,
    children: Query<&Children>,
    meshes: Query<(&GlobalTransform, &Aabb)>,
    studio: Query<Entity, (With<Studio>, Without<DisplayCamera>, Without<crate::settlement_ui::RosterCamera>)>,
    surfaces: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    mut spin: ResMut<Spin>,
    icons: Res<Icons>,
    mut scene: (
        Query<(
            &GlobalTransform,
            &Mesh3d,
            Option<&MeshMaterial3d<StandardMaterial>>,
            Option<&MeshMaterial3d<Finish>>,
        )>,
        Res<Assets<Mesh>>,
        ResMut<Assets<StandardMaterial>>,
        Res<Assets<Finish>>,
    ),
) {
    if *epoch != crate::vault::models() {
        *epoch = crate::vault::models();
        *n = 0;
        *attempts = 0;
    }
    if *n > 32 {
        return;
    }
    *attempts += 1;
    if *n == 22 && *attempts < 300 && warm.0.load(std::sync::atomic::Ordering::Relaxed) < 5 {
        return;
    }
    *n += 1;
    if *n == 32 {
        warm.0
            .store(usize::MAX, std::sync::atomic::Ordering::Relaxed);
        for id in &studio {
            c.entity(id).despawn();
        }
        return;
    }
    if *n == 26 && std::env::args().any(|v| v == "--workshop-scenes") {
        export_library(&mut c, &icons);
    }
    if *n == 23 && std::env::args().any(|a| a == "--test-town") {
        use bevy::render::view::screenshot::{Screenshot, save_to_disk};
        c.spawn(Screenshot::image(icons.0.clone()))
            .observe(save_to_disk("icons.png"));
    }
    if *n != 1 && *n != 3 {
        return;
    }
    if *n == 3 && std::env::args().any(|v| v == "--workshop-scenes") {
        if let Err(e) = workshop_scenes::export(
            roots.iter().map(|(e, s, _)| (e, s.0)),
            &children,
            &scene.0,
            &scene.1,
            &scene.2,
            &scene.3,
        ) {
            warn!("Workshop scene export failed: {e}");
        }
    }
    if *n == 3 && let Some(dir) = std::env::var_os("HEARTH_SHEET_EXPORT") {
        if let Err(e) = library_sheet_mesh::export(
            std::path::Path::new(&dir),
            roots.iter().map(|(e, s, _)| (e, s.0)),
            &children,
            &scene.0,
            &scene.1,
            &scene.2,
            &scene.3,
        ) {
            warn!("Library sheet export failed: {e}");
        }
    }
    let q = view().rotation;
    let mut finishes = std::collections::HashMap::new();
    for (id, s, mut tr) in &mut roots {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for child in std::iter::once(id).chain(children.iter_descendants(id)) {
            if child != id && *n == 1 {
                c.entity(child).insert(RenderLayers::layer(19));
            }
            let Ok((world, b)) = meshes.get(child) else {
                continue;
            };
            if *n == 3
                && let Ok((mesh, mat)) = surfaces.get(child)
            {
                spin.models.entry(s.0).or_default().push((
                    world.compute_transform(),
                    mesh.clone(),
                    mat.clone(),
                ));
            }
            if *n == 3
                && let Ok((_, mesh, None, Some(finish))) = scene.0.get(child)
                && let Some(m) = scene.3.get(&finish.0)
            {
                let handle = finishes
                    .entry(finish.0.id())
                    .or_insert_with(|| scene.2.add(m.base.clone()));
                spin.models.entry(s.0).or_default().push((
                    world.compute_transform(),
                    mesh.clone(),
                    MeshMaterial3d(handle.clone()),
                ));
            }
            for j in 0..8 {
                let sign = |k| if j & k == 0 { -1. } else { 1. };
                let p = q.inverse()
                    * world.transform_point(
                        Vec3::from(b.center)
                            + Vec3::from(b.half_extents) * vec3(sign(1), sign(2), sign(4)),
                    );
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
        if *n == 1 {
            continue;
        }
        if !lo.is_finite() {
            eprintln!("No bounds for preview {}", s.0);
            continue;
        }
        let scale = 9.2 / (hi - lo).truncate().max_element().max(0.001);
        if let Some(parts) = spin.models.get_mut(&s.0) {
            let center = q * ((lo + hi) * 0.5);
            let factor = 7.8 / (hi - lo).max_element().max(0.001);
            for (tr, _, _) in parts {
                tr.translation = (tr.translation - center) * factor;
                tr.scale *= factor;
            }
        }
        let center = vec3(
            (s.0 % COLS) as f32 - (COLS - 1) as f32 * 0.5,
            (atlas_rows() - 1) as f32 * 0.5 - (s.0 / COLS) as f32,
            0.,
        ) * 10.;
        tr.translation = q * (center - (lo + hi) * 0.5 * scale) + tr.translation * scale;
        tr.scale *= scale;
    }
}

#[path = "../../content/library/browser_catalog.rs"]
mod browser_catalog;
pub(crate) use browser_catalog::catalog;
use browser_catalog::export_library;

#[path = "../../content/library/stage.rs"]
mod stage;
#[path = "../../content/library/sheet_mesh.rs"]
mod library_sheet_mesh;
// Keep mesh handles and normalized transforms, not the temporary atlas scene.
#[derive(Resource, Default)]
pub(crate) struct Spin {
    models: std::collections::HashMap<
        usize,
        Vec<(Transform, Mesh3d, MeshMaterial3d<StandardMaterial>)>,
    >,
    target: Option<Handle<Image>>,
    current: Option<(usize, Entity)>,
    stage: Option<stage::Stage>,
}
#[derive(Component)]
pub(crate) struct DisplayModel;
#[derive(Component)]
pub(crate) struct DisplayCamera;
pub(crate) fn spin(
    mut c: Commands,
    mut cache: ResMut<Spin>,
    mut images: ResMut<Assets<Image>>,
    icons: Res<Icons>,
    session: Res<town_pack::Session>,
    t: Res<town::Town>,
    time: Res<Time>,
    mut panel: Query<&mut ImageNode, With<DisplayModel>>,
    mut preview: Query<(&crate::library::Preview, &mut ImageNode), Without<DisplayModel>>,
    mut camera: Query<&mut Camera, With<DisplayCamera>>,
    mut roots: Query<&mut Transform>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut request = None;
    let (mut image, rect) = if let Ok((preview, image)) = preview.single_mut() {
        request = Some(preview);
        (image, Some(preview.rect))
    } else if let Ok(image) = panel.single_mut() {
        let book = &session.book;
        // A 2D icon position is not an index into the 3D studio.
        let rect = image.rect.filter(|_| {
            t.active
                && session.active
                && session.yard.inventory
                && book.open
                && image.color != Color::NONE
        }).and_then(|_| book.preview_rect(&icons));
        (image, rect)
    } else {
        if let Some(stage) = cache.stage.take() {
            c.entity(stage.root).despawn();
        }
        for mut cam in &mut camera {
            cam.is_active = false;
        }
        return;
    };
    let selected = rect
        .map(|rect| (rect.min.y as u32 / TILE * COLS as u32 + rect.min.x as u32 / TILE) as usize)
        .filter(|id| cache.models.contains_key(id));
    for mut cam in &mut camera {
        cam.is_active = selected.is_some();
    }
    if cache
        .stage
        .as_ref()
        .is_some_and(|s| Some(&s.request) != request || selected.is_none())
    {
        c.entity(cache.stage.take().unwrap().root).despawn();
    }
    if let Some((id, old)) = cache.current
        && (selected != Some(id) || request.is_some())
    {
        c.entity(old).despawn();
        cache.current = None;
    }
    let Some(id) = selected else { return };
    let layer = RenderLayers::layer(24);
    let target = cache
        .target
        .get_or_insert_with(|| {
            let mut img = Image::new_fill(
                Extent3d {
                    width: 320,
                    height: 320,
                    ..default()
                },
                TextureDimension::D2,
                &[0; 4],
                TextureFormat::Bgra8UnormSrgb,
                RenderAssetUsages::default(),
            );
            img.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
            let handle = images.add(img);
            c.spawn((
                Studio,
                DisplayCamera,
                Camera3d::default(),
                Camera {
                    order: -5,
                    target: handle.clone().into(),
                    clear_color: Color::NONE.into(),
                    ..default()
                },
                Projection::Orthographic(OrthographicProjection {
                    scaling_mode: bevy::render::camera::ScalingMode::FixedVertical {
                        viewport_height: 10.,
                    },
                    ..OrthographicProjection::default_3d()
                }),
                view(),
                layer.clone(),
            ));
            c.spawn((
                DirectionalLight {
                    illuminance: 14000.,
                    ..default()
                },
                Transform::from_xyz(-2., 5., 4.).looking_at(Vec3::ZERO, Vec3::Y),
                layer.clone(),
            ));
            handle
        })
        .clone();
    image.image = target;
    image.rect = None;
    if let Some(request) = request {
        if cache.stage.is_none() {
            cache.stage = Some(stage::Stage::new(
                &mut c,
                request,
                &cache.models,
                id,
                &mut meshes,
                &mut materials,
            ));
        }
        if let Some(s) = cache.stage.as_mut() {
            s.animate(&mut roots, time.delta_secs(), &mut meshes);
        }
        return;
    }
    if let Some((_, root)) = cache.current {
        if let Ok(mut tr) = roots.get_mut(root) {
            tr.rotate_y(time.delta_secs() * 0.63);
        }
    } else {
        let root = c
            .spawn((Transform::IDENTITY, Visibility::Inherited, layer.clone()))
            .with_children(|r| {
                for (tr, mesh, material) in &cache.models[&id] {
                    r.spawn((*tr, mesh.clone(), material.clone(), layer.clone()));
                }
            })
            .id();
        cache.current = Some((id, root));
    }
}

#[path = "../../content/workshop/scenes.rs"]
pub(crate) mod workshop_scenes;
