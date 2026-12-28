use super::*;
use crate::town::{COLORS, LEVEL, Map, Object, Town, TownRoot, home};
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::pbr::ExtendedMaterial;
pub use hearth_materials::{Finish, Pattern, luminous};
use std::collections::HashMap;
pub fn install(app: &mut App) {
    hearth_materials::load_finish(app);
    crate::town_light::install(app);
    hearth_materials::install_finish(app);
    app.add_systems(Startup, setup);
}

#[derive(Component)]
pub struct Buildings;

// Only the near walls and their shadow copies change as the camera turns.
// Keep them under the original room transform, separate from permanent geometry.
#[derive(Component)]
pub(crate) struct CutWalls {
    room: usize,
    inverse: Quat,
    low: [bool; 4],
}
fn near_sides(eye: Vec3) -> [bool; 4] {
    std::array::from_fn(|k| eye.dot(axis(k)) > 0.)
}
#[derive(Resource)]
pub struct HouseKit {
    pub(crate) parts: HashMap<String, Vec<art::Piece>>,
    pub(crate) textures: Vec<Handle<Image>>,
    materials: HashMap<(usize, u32, bool), Handle<Finish>>,
}
fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut kit = HouseKit {
        parts: default(),
        textures: vec![],
        materials: default(),
    };
    for p in art::read(include_bytes!("../../assets/models/kits/kit/kit.glb"), &mut meshes, &mut mats) {
        // The kit uses two blue layers over a solid wood backing.
        // Keep the original icon materials and reuse the sash for live glass.
        if p.name.starts_with("window_") && !p.name.starts_with("window_8b5437_") {
            let mut live = p.clone();
            if p.name.starts_with("window_446578_") || p.name.starts_with("window_91bdc6_") {
                let mut glass = mats.get(&p.mat).unwrap().clone();
                glass.base_color = glass.base_color.with_alpha(0.18);
                glass.alpha_mode = AlphaMode::Blend;
                live.mat = mats.add(glass);
            }
            kit.parts.entry("glazed".into()).or_default().push(live);
        }
        kit.parts
            .entry(p.name.split('_').next().unwrap().to_string())
            .or_default()
            .push(p);
    }
    for p in art::read(
        include_bytes!("../../assets/models/buildings/curves/curves.glb"),
        &mut meshes,
        &mut mats,
    ) {
        kit.parts.insert(p.name.clone(), vec![p]);
    }
    kit.parts.insert(
        "support".into(),
        art::read(
            include_bytes!("../../assets/models/buildings/support/support.glb"),
            &mut meshes,
            &mut mats,
        ),
    );
    macro_rules! patterns {
        ($($name:literal),+) => {$(
            kit.textures.push(images.add(Image::from_buffer(include_bytes!(concat!("../../assets/textures/house/",$name,".png")), ImageType::Extension("png"),CompressedImageFormats::NONE,true,ImageSampler::nearest(),default()).unwrap()));
        )+};
    }
    patterns!(
        "wallPlaster",
        "wallTimber",
        "wallStone",
        "wallClay",
        "wallPlaster2",
        "wallTimber2",
        "wallStone2",
        "wallClay2",
        "wallPlaster3",
        "wallTimber3",
        "wallStone3",
        "wallClay3",
        "floor1",
        "floor2",
        "floor3",
        "floor4",
        "floor5",
        "floor6",
        "floor7",
        "floor8",
        "floor9",
        "roof1",
        "roof2",
        "roof3",
        "roof4",
        "roof5",
        "roof6",
        "roof7",
        "roof8",
        "roof9"
    );
    c.insert_resource(kit);
}

const WALL: [u32; 12] = [
    0xffe6bf, 0xbd7943, 0xa6a19a, 0xd47b53, 0xffedc7, 0xab6538, 0xb4b3ae, 0xd98659, 0xffedcb,
    0xc08a58, 0x979da2, 0xc66747,
];
const WOOD: (usize, u32) = (1, 0x643a2b);
const STONE: (usize, u32) = (6, 0x86766a);
const FLOOR_COLORS: [u32; 9] = [
    0xb47b4b, 0xa3693f, 0xad7848, 0xa29d92, 0x918d85, 0xc4bcab, 0xbd6744, 0xc09368, 0xa29579,
];
const DIR: [IVec2; 4] = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X];

struct Builder<'a, 'w, 's> {
    c: &'a mut Commands<'w, 's>,
    root: Entity,
    kit: &'a mut HouseKit,
    mats: &'a mut Assets<Finish>,
    images: Option<&'a mut Assets<Image>>,
    shade_only: bool,
    roof_material: Option<Handle<Finish>>,
}
impl Builder<'_, '_, '_> {
    fn piece(&mut self, name: &str, finish: (usize, u32), pos: Vec3, size: Vec3, yaw: usize) {
        let (index, rgb) = finish;
        let flat = name == "brick" || name.ends_with("floor");
        let material = self
            .kit
            .materials
            .entry((index, rgb, flat))
            .or_insert_with(|| {
                let scale = match index {
                    0..12 => vec4(0.33, 1. / LEVEL, 0., 0.),
                    12..21 => vec4(0.27, 0.27, 0., 0.),
                    _ if flat => vec4(0.27, 0.27, 0., 0.),
                    _ => vec4(0.27, 0.48, 1., 0.),
                };
                self.mats.add(ExtendedMaterial {
                    base: StandardMaterial {
                        base_color: Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
                        perceptual_roughness: 0.88,
                        ..default()
                    },
                    extension: Pattern {
                        texture: self.kit.textures[index].clone(),
                        scale,
                        roof_colors: None,
                        roof_frame: Vec4::ZERO,
                    },
                })
            });
        let part = &self.kit.parts[name][0];
        let mut piece = self.c.spawn((
            Mesh3d(part.m.clone()),
            MeshMaterial3d(
                self.roof_material
                    .clone()
                    .unwrap_or_else(|| material.clone()),
            ),
            Transform::from_translation(pos)
                .with_scale(size)
                .with_rotation(Quat::from_rotation_y(yaw as f32 * FRAC_PI_2))
                .mul_transform(part.t),
            ChildOf(self.root),
        ));
        if self.shade_only {
            piece.insert(bevy::render::view::RenderLayers::layer(26));
        } else if self.images.is_some() {
            piece.insert(crate::hit::TownSurface::Scenery);
        }
    }
    fn panel(&mut self, finish: (usize, u32), pos: Vec3, size: Vec3, yaw: usize) {
        self.piece("brick", finish, pos, size, yaw);
    }
    fn model(&mut self, name: &str, pos: Vec3, size: Vec3, yaw: usize) {
        self.model_instance(name, pos, size, yaw, None);
    }
    fn model_instance(
        &mut self,
        name: &str,
        pos: Vec3,
        size: Vec3,
        yaw: usize,
        door: Option<crate::town_light::Key>,
    ) {
        let id = self
            .c
            .spawn((
                Transform::from_translation(pos)
                    .with_scale(size)
                    .with_rotation(Quat::from_rotation_y(yaw as f32 * FRAC_PI_2)),
                Visibility::Inherited,
                ChildOf(self.root),
            ))
            .id();
        let leaf = door.map(|key| crate::town_light::leaf(self.c, id, key));
        for part in &self.kit.parts[name] {
            // The dark 543c34 backing is a solid slab covering the entire
            // opening. Only the c7b79d doorstep stays fixed as the leaf turns.
            let hinged = leaf.filter(|_| !part.name.contains("_c7b79d_"));
            let entity = part.place(self.c, hinged.unwrap_or(id), Vec3::ZERO);
            if self.shade_only {
                self.c
                    .entity(entity)
                    .insert(bevy::render::view::RenderLayers::layer(26));
            } else if self.images.is_some() {
                self.c
                    .entity(entity)
                    .insert(crate::hit::TownSurface::Scenery);
            }
        }
    }
}

fn inside(p: IVec2, y: f32) -> Vec3 {
    vec3(p.x as f32 + 0.5, y, p.y as f32 + 0.5)
}
fn axis(side: usize) -> Vec3 {
    let v = DIR[side];
    vec3(v.x as f32, 0., v.y as f32)
}
// The web kit is authored in +X,+Z, with its pivot at the inner tile vertex.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Corner {
    k: usize,
    round: bool,
}
impl Corner {
    fn at(o: &Object, p: IVec2) -> Option<Self> {
        if o.corners.is_empty() {
            return None;
        }
        (0..4).find_map(|k| {
            let style = o.corner_at(p, k);
            (matches!(style, 1 | 2)).then_some(Self {
                k,
                round: style == 1,
            })
        })
    }
    fn next(self) -> usize {
        (self.k + 1) % 4
    }
    fn covers(self, side: usize) -> bool {
        self.k == side || self.next() == side
    }
    fn pivot(self, p: IVec2, y: f32) -> Vec3 {
        inside(p, y) - (axis(self.k) + axis(self.next())) * 0.5
    }
    fn floor(self) -> &'static str {
        if self.round { "curvefloor" } else { "cutfloor" }
    }
    fn band(self) -> &'static str {
        if self.round { "curveband" } else { "cutband" }
    }
}

// The last edit wins even if the shared edge was edited from opposite rooms.
fn fixture_at<'a>(
    map: &'a Map,
    owner: &Object,
    cell: IVec2,
    side: usize,
    other: Option<&Object>,
) -> Option<&'a Object> {
    map.objects.iter().rev().find(|a| {
        a.group != 0
            && a.level == owner.level
            && town::fixture(&a.kind)
            && fixture_matches(a, owner, cell, side, other)
    })
}

fn fixture_matches(a: &Object, owner: &Object, cell: IVec2, side: usize, other: Option<&Object>) -> bool {
    (a.group == owner.group && a.pos() == cell && a.yaw == side as i32)
        || (other.is_some_and(|b| b.group == a.group)
            && a.pos() == cell + DIR[side]
            && a.yaw == ((side + 2) % 4) as i32)
}

// Clockwise runs include both exterior edges and interior courtyard walls.
#[derive(Clone, Copy)]
struct Run {
    start: IVec2,
    side: usize,
    len: i32,
}
impl Run {
    fn cell(self, i: i32) -> IVec2 {
        self.start + DIR[(self.side + 1) % 4] * i
    }
}
fn perimeter(o: &Object) -> Vec<Run> {
    let mut runs = vec![];
    for z in o.z..o.z + o.d {
        for x in o.x..o.x + o.w {
            let p = ivec2(x, z);
            if !o.contains(p) {
                continue;
            }
            for side in 0..4 {
                if o.contains(p + DIR[side]) {
                    continue;
                }
                let edge = |q| o.contains(q) && !o.contains(q + DIR[side]);
                let tangent = DIR[(side + 1) % 4];
                if edge(p - tangent) {
                    continue;
                }
                let mut run = Run {
                    start: p,
                    side,
                    len: 1,
                };
                while edge(run.cell(run.len)) {
                    run.len += 1;
                }
                runs.push(run);
            }
        }
    }
    runs
}

// Score each connected shared interval separately, including recessed walls.
fn shared_passage(map: &Map, o: &Object, b: &Object, side: usize, seed: IVec2) -> Option<IVec2> {
    let along = if side == 0 { IVec2::X } else { IVec2::Y };
    let contact = |p| o.contains(p) && b.contains(p + DIR[side]);
    let mut start = seed;
    while contact(start - along) {
        start -= along;
    }
    let mut len = 1;
    while contact(start + along * len) {
        len += 1;
    }
    let middle = len / 2;
    let mut best = None;
    for k in 0..len {
        let p = start + along * k;
        if let Some(a) = fixture_at(map, o, p, side, Some(b)) {
            if matches!(a.kind.as_str(), "Door" | "Opening") || (a.kind == "Wall" && k == middle) {
                return None;
            }
            continue;
        }
        let blocked = map.objects.iter().any(|a| {
            a.level == o.level
                && !home(a)
                && !town::fixture(&a.kind)
                && a.kind != "Rug"
                && (a.contains(p) || a.contains(p + DIR[side]))
        });
        let score = (blocked, (k - middle).abs());
        if best.is_none_or(|(old, _)| score < old) {
            best = Some((score, p));
        }
    }
    best.map(|(_, p)| p)
}

// Keep editor picking and drawing on the same perimeter and override rules.
fn wall_layout(
    map: &Map,
    o: &Object,
    runs: &[Run],
    mut visit: impl FnMut(Run, i32, bool, Option<&Object>, &str),
) {
    // Restrict repeated edge queries to this level. Preserve map order for
    // shared rooms and reverse edit order for competing fixtures.
    let mut neighbors = Vec::new();
    let mut fixtures = Vec::new();
    for a in map.objects.iter().filter(|a| a.level == o.level) {
        if home(a) && (a.group == o.group || !(a.diagonal || o.diagonal)) {
            neighbors.push(a);
        }
        if a.group != 0 && town::fixture(&a.kind) { fixtures.push(a); }
    }
    let lookup = |cell: IVec2, side: usize, other: Option<&Object>| {
        fixtures.iter().rev().copied().find(|a| fixture_matches(a, o, cell, side, other))
    };
    let front = o.yaw.rem_euclid(4) as usize;
    let entrance = runs
        .iter()
        .filter(|r| r.side == front)
        .max_by_key(|r| (r.len, r.start.dot(DIR[front])))
        .map(|r| r.start);
    let has_door = runs.iter().any(|r| {
        r.side == front
            && (0..r.len).any(|i| {
                lookup(r.cell(i), front, None).is_some_and(|a| a.kind == "Door")
            })
    });
    for run in runs {
        let side = run.side;
        let len = run.len;
        let mut shared = None;
        let door = side == front && Some(run.start) == entrance && o.level == 0;
        for i in 0..len {
            let p = run.cell(i);
            // Both straight edges, including their generated fixtures, are
            // replaced by one continuous corner wall.
            if Corner::at(o, p).is_some_and(|c| c.covers(side)) {
                continue;
            }
            let next = p + DIR[side];
            let neighbor = neighbors.iter().copied().find(|a| a.contains(next));
            if neighbor.is_none() {
                shared = None;
            }
            if neighbor.is_some() && side >= 2 {
                continue;
            }
            // Shared walls are emitted once. A fixture can belong to either adjoining face.
            let fixture = lookup(p, side, neighbor);
            // A border-centered fixture occupies the positive half of its
            // anchor cell and the negative half of the following cell.
            let along = DIR[(side + 1) % 4].abs();
            let feature = if o.contains(p - along)
                && lookup(p - along, side, neighbor)
                    .is_some_and(|a| a.half != [false; 2])
            {
                "HalfWall"
            } else if let Some(a) = fixture {
                a.kind.as_str()
            } else if let Some(a) = neighbor {
                if shared.is_none_or(|(id, _)| id != a.pos()) {
                    shared = Some((a.pos(), shared_passage(map, o, a, side, p)));
                }
                if shared.and_then(|(_, gap)| gap) == Some(p) {
                    "Opening"
                } else {
                    "Wall"
                }
            } else if o.custom_room {
                "Wall"
            } else if door && !has_door && i == len / 2 {
                "Door"
            } else if len >= 3 && (i - len / 2).abs() % 2 == if door { 1 } else { 0 } {
                if o.kind == "Inn" || o.kind == "Bakery" {
                    "Casement"
                } else {
                    "Window"
                }
            } else {
                "Wall"
            };

            visit(*run, i, neighbor.is_some(), fixture, feature);
        }
    }
}

pub fn barriers(map: &Map, o: &Object, mut visit: impl FnMut(IVec2, usize, Option<&Object>, &str)) {
    wall_layout(map, o, &perimeter(o), |r, i, _, fixture, feature| {
        visit(r.cell(i), r.side, fixture, feature)
    });
}
// Generated from the same door edge as movement and picking. No saved props.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DoorStep {
    pub center: Vec3,
    pub normal: Vec3,
    bottom: f32,
}
impl DoorStep {
    pub fn contains(&self, p: Vec3) -> bool {
        let delta = (p - self.center).xz();
        (-0.2501..0.2499).contains(&delta.dot(self.normal.xz()))
            && delta.perp_dot(self.normal.xz()).abs() <= 0.55
    }
}

pub(crate) fn door_steps(
    map: &Map,
    o: &Object,
    at: IVec2,
    side: usize,
    fixture: Option<&Object>,
) -> Vec<DoorStep> {
    let mut steps = Vec::new();
    if o.level != 0 {
        return steps;
    }
    let frame = map.frame(o);
    let normal = frame.rotation * axis(side);
    let tangent = frame.rotation * axis((side + 1) % 4).abs();
    let shift = if fixture.is_some_and(|a| a.half != [false; 2]) {
        0.5
    } else {
        0.
    };
    let start = frame.transform_point(inside(at, map.base(o)) + axis(side) * 0.5) + tangent * shift;
    // Half-tile treads follow descending ground and stop when land meets the run.
    for i in 0..map.size * 2 {
        let center = start + normal * (0.25 + 0.5 * i as f32) + Vec3::Y * (0.12 - i as f32 * 0.25);
        let tile = center.xz().floor().as_ivec2();
        if !map.inside(tile) {
            break;
        }
        let ground = map.tile(tile.x, tile.y);
        if center.y - ground.height as f32 * 0.25 < 0.13 {
            break;
        }
        if map.objects.iter().any(|b| {
            if b.level != 0
                || std::ptr::eq(b, o)
                || town::fixture(&b.kind)
                || matches!(
                    b.kind.as_str(),
                    "Villager"
                        | "Hare"
                        | "Grass"
                        | "Flowers"
                        | "Sedge"
                        | "Grain"
                        | "Cotton"
                        | "Rug"
                )
            {
                return false;
            }
            let f = map.frame(b);
            b.contains(
                (f.rotation.inverse() * (center - f.translation))
                    .xz()
                    .floor()
                    .as_ivec2(),
            )
        }) {
            break;
        }
        let mut bottom = center.y;
        for x in [-0.53, 0., 0.53] {
            for z in [-0.24, 0.24] {
                let p = (center + tangent * x + normal * z).xz().floor().as_ivec2();
                bottom = bottom.min((map.tile(p.x, p.y).height - map.water_depth(p)) as f32 * 0.25);
            }
        }
        steps.push(DoorStep {
            center,
            normal,
            bottom: bottom - 0.03,
        });
    }
    steps
}

fn closed_pane_model(feature: &str) -> &'static str {
    if feature == "Curtains" {
        "curtains"
    } else {
        "window"
    }
}

// Find the room that actually draws the selected fixture. Shared walls
// are drawn only once, sometimes by the room opposite the selection.
pub(crate) fn pane_owner(map: &Map, f: &Object) -> Option<(usize, IVec2, usize)> {
    if f.group == 0 || !matches!(f.kind.as_str(), "Window" | "Casement" | "Curtains") {
        return None;
    }
    let near = f.pos();
    let far = near + DIR[f.yaw.rem_euclid(4) as usize];
    for (i, o) in map.objects.iter().enumerate() {
        if !home(o) || o.level != f.level || !(o.contains(near) || o.contains(far)) {
            continue;
        }
        let mut owner = None;
        barriers(map, o, |p, side, fixture, _| {
            if fixture.is_some_and(|v| std::ptr::eq(v, f)) {
                owner = Some((i, p, side));
            }
        });
        if owner.is_some() {
            return owner;
        }
    }
    None
}

pub fn automatic(map: &Map) -> Vec<Object> {
    let mut result = Vec::new();
    for o in map.objects.iter().filter(|o| home(o)) {
        wall_layout(map, o, &perimeter(o), |run, i, _, fixture, feature| {
            if fixture.is_none() && !matches!(feature, "Wall" | "HalfWall") {
                let p = run.cell(i);
                let mut obj = Object::at(feature, p.x, p.y, run.side as i32);
                obj.group = o.group;
                obj.level = o.level;
                result.push(obj);
            }
        });
    }
    result
}

// Merge uncovered cells into rectangular spans so a stair or a smaller
// storey above doesn't require one separate draw entity per floor tile.
fn spans(o: &Object, mut visible: impl FnMut(IVec2) -> bool) -> Vec<(IVec2, IVec2)> {
    sections(o, |p| visible(p).then(|| Corner::at(o, p)))
        .into_iter()
        .map(|(p, s, _)| (p, s))
        .collect()
}

fn sections<T: Copy + Eq>(
    o: &Object,
    mut sample: impl FnMut(IVec2) -> Option<T>,
) -> Vec<(IVec2, IVec2, T)> {
    let mut key = |p| if o.contains(p) { sample(p) } else { None };
    let mut spans: Vec<(IVec2, IVec2, T)> = Vec::new();
    for z in o.z..o.z + o.d {
        let mut x = o.x;
        while x < o.x + o.w {
            let Some(style) = key(ivec2(x, z)) else {
                x += 1;
                continue;
            };
            let start = x;
            x += 1;
            while x < o.x + o.w && key(ivec2(x, z)) == Some(style) {
                x += 1;
            }
            if let Some((_, size, _)) = spans
                .iter_mut()
                .find(|(p, s, t)| *t == style && p.x == start && s.x == x - start && p.y + s.y == z)
            {
                size.y += 1;
            } else {
                spans.push((ivec2(start, z), ivec2(x - start, 1), style));
            }
        }
    }
    spans
}

fn center(p: IVec2, size: IVec2, y: f32) -> Vec3 {
    let mid = p.as_vec2() + size.as_vec2() * 0.5;
    vec3(mid.x, y, mid.y)
}
fn painted(color: usize, (texture, base): (usize, u32)) -> (usize, u32) {
    (
        texture,
        if color > 0 {
            COLORS.get(color).copied().unwrap_or(base)
        } else {
            base
        },
    )
}
fn wall_style(o: &Object, p: IVec2, side: usize) -> (usize, u32) {
    let i = o.wall_finish(p, side);
    painted(o.wall_at(p, side), (i, WALL[i]))
}
// Each gable is one piece. Sample the wall under its ridge, excluding the overhang.
fn gable_style(o: &Object, p: IVec2, size: IVec2, side: usize) -> (usize, u32) {
    let last = size - IVec2::ONE;
    let offset = match side {
        0 => ivec2(last.x / 2, last.y),
        1 => ivec2(last.x, last.y / 2),
        2 => ivec2(last.x / 2, 0),
        _ => ivec2(0, last.y / 2),
    };
    wall_style(o, p + offset, side)
}
fn roof_style(o: &Object, color: usize) -> (usize, u32) {
    const ROOFS: [u32; 9] = [
        0xc65b39, 0xb85336, 0xca6942, 0x626d86, 0x4e6880, 0x596980, 0xc79a4b, 0x9c623e, 0x759348,
    ];
    if let Some(i) = o.roof_finish.filter(|&i| i < ROOFS.len()) {
        return painted(color, (21 + i, ROOFS[i]));
    }
    let (tex, base) = match o.kind.as_str() {
        "Tower" => (25, 0x486578),
        "Keep" => (24, 0x55617b),
        "Inn" => (22, 0xa74935),
        "Market" => (28, 0x558375),
        "Workshop" => (28, 0x905536),
        "Bakery" => (23, 0xd77446),
        _ => (21, 0xbf5133),
    };
    painted(color, (tex, base))
}
// Loose walls occupy a tile edge. A pair shares one style, owned by
// the first edge in clockwise order. More than two sides is ambiguous.
pub fn junction(map: &Map, o: &Object, p: IVec2) -> Option<usize> {
    if o.kind != "Wall" || o.group != 0 || o.diagonal || o.pos() != p {
        return None;
    }
    let mut neighbors = map.objects.iter().filter(|a| {
        a.kind == "Wall"
            && a.group == 0
            && !a.diagonal
            && a.pos() == p
            && a.level == o.level
            && a.elevation == o.elevation
            && a.yaw != o.yaw
    });
    let other = neighbors.next()?.yaw.rem_euclid(4) as usize;
    if neighbors.next().is_some() {
        return None;
    }
    let side = o.yaw.rem_euclid(4) as usize;
    if (side + 1) % 4 == other {
        Some(side)
    } else if (other + 1) % 4 == side {
        Some(other)
    } else {
        None
    }
}

impl Builder<'_, '_, '_> {
    fn freestanding(&mut self, map: &Map, base: f32, o: &Object) {
        let side = o.yaw.rem_euclid(4) as usize;
        let tangent = axis((side + 1) % 4);
        let length = if side % 2 == 0 { o.w } else { o.d } as f32;
        if let Some(k) = junction(map, o, o.pos())
            && let Some(owner) = map.objects.iter().find(|a| {
                a.kind == "Wall"
                    && a.group == 0
                    && !a.diagonal
                    && a.pos() == o.pos()
                    && a.level == o.level
                    && a.elevation == o.elevation
                    && a.yaw.rem_euclid(4) as usize == k
            })
            && let Some(c) = Corner::at(owner, o.pos()).filter(|c| c.k == k)
        {
            if side == k {
                self.corner_wall(c, o.pos(), base, wall_style(owner, o.pos(), k), false, true);
            }
            return;
        }
        let at = center(o.pos(), ivec2(o.w, o.d), base) + axis(side) * 0.5;
        self.panel(
            wall_style(o, o.pos(), side),
            at + Vec3::Y * 1.30,
            vec3(length, 2.36, 0.18),
            side,
        );
        self.panel(STONE, at + Vec3::Y * 0.12, vec3(length, 0.24, 0.28), side);
        self.panel(WOOD, at + Vec3::Y * 2.51, vec3(length, 0.18, 0.26), side);
        for sign in [-1., 1.] {
            let post = at + tangent * (sign * (length - 0.1) * 0.5);
            self.panel(WOOD, post + Vec3::Y * 1.33, vec3(0.10, 2.18, 0.23), side);
        }
    }
    fn corner_wall(
        &mut self,
        c: Corner,
        p: IVec2,
        base: f32,
        finish: (usize, u32),
        low: bool,
        loose: bool,
    ) {
        let pos = c.pivot(p, base);
        // Straight Bevy panels straddle the grid line. Center the
        // kit's 0.8..1 radius wall on the same line.
        let wall = if c.round { "curvewall" } else { "cutwall" };
        self.piece(
            wall,
            finish,
            pos + Vec3::Y * 0.09,
            vec3(1.1, if low { 0.31 } else { 2.42 }, 1.1),
            c.k,
        );
        self.piece(
            c.band(),
            WOOD,
            pos + Vec3::Y * if low { 0.39 } else { 2.42 },
            vec3(1.1, if low { 0.06 } else { 0.18 }, 1.1),
            c.k,
        );
        if loose {
            self.piece(c.band(), STONE, pos, vec3(1.1, 0.24, 1.1), c.k);
        } else if !low {
            self.piece(
                c.band(),
                WOOD,
                pos + Vec3::Y * 0.105,
                vec3(1.1, 0.15, 1.1),
                c.k,
            );
        }
    }
    fn walls(&mut self, map: &Map, o: &Object, base: f32, cut: bool, eye: Vec3, runs: &[Run]) {
        let front = o.yaw.rem_euclid(4) as usize;
        if !o.corners.is_empty() {
            for run in runs {
                let p = run.cell(run.len - 1);
                let Some(c) = Corner::at(o, p).filter(|c| c.k == run.side) else {
                    continue;
                };
                let low = cut && (eye.dot(axis(c.k)) > 0. || eye.dot(axis(c.next())) > 0.);
                let side = if o.wall_at(p, c.k) != o.color {
                    c.k
                } else {
                    c.next()
                };
                self.corner_wall(c, p, base, wall_style(o, p, side), low, false);
            }
        }
        wall_layout(map, o, runs, |run, i, shared, fixture, feature| {
            if feature == "Gap" {
                return;
            }
            let p = run.cell(i);
            let side = run.side;
            let n = axis(side);
            let u = axis((side + 1) % 4);
            let low = cut && eye.dot(n) > 0.;
            if self.shade_only && eye != Vec3::ZERO && (shared || eye.dot(n) <= 0.) {
                return;
            }
            let wall = wall_style(o, p, side);
            let pos = inside(p, base) + n * 0.5;
            let shifted = feature != "HalfWall" && fixture.is_some_and(|a| a.half != [false; 2]);
            if shifted || feature == "HalfWall" {
                let fill = pos + u.abs() * if shifted { -0.25 } else { 0.25 };
                if low && !shared {
                    self.panel(wall, fill + Vec3::Y * 0.25, vec3(0.5, 0.3, 0.17), side);
                    self.panel(WOOD, fill + Vec3::Y * 0.42, vec3(0.5, 0.06, 0.21), side);
                } else {
                    self.panel(wall, fill + Vec3::Y * 1.30, vec3(0.5, 2.42, 0.16), side);
                    self.panel(WOOD, fill + Vec3::Y * 2.51, vec3(0.5, 0.18, 0.25), side);
                    self.panel(WOOD, fill + Vec3::Y * 0.18, vec3(0.5, 0.15, 0.22), side);
                }
                if !shifted {
                    return;
                }
            }
            let pos = if shifted { pos + u.abs() * 0.5 } else { pos };
            let facing = fixture.map_or(side, |a| a.yaw as usize);
            let passage = matches!(feature, "Door" | "Opening");
            if feature == "Door" && !shared && !self.shade_only && self.images.is_some() {
                let frame = map.frame(o);
                for step in door_steps(map, o, p, side, fixture) {
                    let top = frame.rotation.inverse() * (step.center - frame.translation);
                    let h = (top.y - step.bottom).max(0.1);
                    self.panel(
                        STONE,
                        top - Vec3::Y * (h * 0.5 + 0.04),
                        vec3(1.06, h - 0.08, 0.50),
                        side,
                    );
                    self.panel(
                        (6, 0xc7b79d),
                        top - Vec3::Y * 0.04,
                        vec3(1.10, 0.08, 0.50),
                        side,
                    );
                }
            }
            let pane = matches!(feature, "Window" | "Casement" | "Curtains");
            let mut beam = |mat, height: f32, width, h, depth| {
                self.panel(mat, pos + Vec3::Y * height, vec3(width, h, depth), side)
            };
            if low && !shared {
                if !passage {
                    beam(wall, 0.25, 1., 0.3, 0.17);
                    beam(WOOD, 0.42, 1., 0.06, 0.21);
                }
                return;
            }
            if passage || pane {
                beam(wall, 2.36, 1., 0.3, 0.16);
                if pane {
                    beam(wall, 0.48, 1., 0.76, 0.16);
                }
            } else {
                beam(wall, 1.30, 1., 2.42, 0.16);
            }
            beam(WOOD, 2.51, 1., 0.18, 0.25);
            if !passage {
                beam(WOOD, 0.18, 1., 0.15, 0.22);
            }
            if i == 0 || i % 3 == 0 || pane || passage {
                self.panel(
                    WOOD,
                    pos - u * 0.5 + Vec3::Y * 1.3,
                    vec3(0.105, 2.42, 0.23),
                    side,
                );
            }
            if pane || passage {
                self.panel(
                    WOOD,
                    pos + u * 0.5 + Vec3::Y * 1.3,
                    vec3(0.105, 2.42, 0.23),
                    side,
                );
            }
            if pane {
                if self.images.is_some() && !shared && !self.shade_only {
                    if feature != "Curtains" {
                        crate::town_light::window(
                            self.c,
                            self.root,
                            map,
                            o,
                            pos + Vec3::Y * 1.47,
                            n,
                        );
                    }
                }
                let state = o.window_state(p, side);
                let glazed = self.images.is_some() && feature != "Curtains";
                if state != 0 || glazed {
                    // Keep the frame and sill physical. An intact sash slides up.
                    for sign in [-1., 1.] {
                        self.panel(
                            WOOD,
                            pos + Vec3::Y * 1.52 + u * sign * 0.426,
                            vec3(0.065, 1.34, 0.23),
                            side,
                        );
                    }
                    self.panel(WOOD, pos + Vec3::Y * 0.895, vec3(0.93, 0.09, 0.30), side);
                    self.panel(WOOD, pos + Vec3::Y * 2.165, vec3(0.93, 0.09, 0.22), side);
                    if state == 1 {
                        self.panel(WOOD, pos + Vec3::Y * 2.05, vec3(0.79, 0.12, 0.15), side);
                    }
                    if state != 0 {
                        return;
                    }
                }
                // The kit's casement has permanently swung-out leaves. A
                // shut sash needs the flat glazing on both faces instead.
                let model = if glazed {
                    "glazed"
                } else {
                    closed_pane_model(feature)
                };
                self.model(
                    model,
                    pos + axis(facing) * 0.02 + Vec3::Y * 0.09,
                    vec3(0.89, 0.97, 1.),
                    facing,
                );
                if !glazed && (cut || shared || o.roof == 3 || o.roofs.iter().any(|v| v.1 == 3)) {
                    self.model(
                        model,
                        pos - axis(facing) * 0.04 + Vec3::Y * 0.09,
                        vec3(0.89, 0.97, 1.),
                        (facing + 2) % 4,
                    );
                }
            } else if feature == "Door" {
                self.model_instance(
                    "entry",
                    pos + Vec3::Y * 0.08,
                    vec3(0.74, 0.98, 1.),
                    facing,
                    self.images.is_some().then_some((o.group, o.level, p, side)),
                );
            }
            if side == front
                && o.level == 0
                && !shared
                && matches!(o.kind.as_str(), "Bakery" | "Market")
            {
                for j in 0..2 {
                    let cloth = if j == 0 {
                        roof_style(o, o.color)
                    } else {
                        (0, 0xffecc8)
                    };
                    let awning = pos + u * (j as f32 * 0.5 - 0.25) + Vec3::Y * 2.38;
                    self.panel(cloth, awning + n * 0.53, vec3(0.5, 0.1, 1.), side);
                    self.panel(
                        cloth,
                        awning + n * 1.02 - Vec3::Y * 0.09,
                        vec3(0.5, 0.23, 0.08),
                        side,
                    );
                }
            }
        });
    }

    // The six courses share one tiny lookup texture. A new brush color
    // must not introduce another roof, gable, or collision section.
    fn roof_paint(
        &mut self,
        map: &Map,
        o: &Object,
        p: IVec2,
        size: IVec2,
    ) -> Option<Handle<Finish>> {
        if self.shade_only || o.roof_colors.is_empty() {
            return None;
        }
        let images = self.images.as_deref_mut()?;
        use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
        let mut data = Vec::with_capacity((size.x * size.y * 4) as usize);
        for z in p.y..p.y + size.y {
            for x in p.x..p.x + size.x {
                let rgb = roof_style(o, o.roof_color(ivec2(x, z))).1;
                data.extend_from_slice(&[(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255]);
            }
        }
        let image = images.add(Image::new(
            Extent3d {
                width: size.x as u32,
                height: size.y as u32,
                ..default()
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            default(),
        ));
        let frame = map.frame(o);
        let origin = frame.transform_point(vec3(p.x as f32, 0., p.y as f32));
        let axis = frame.rotation * Vec3::X;
        Some(self.mats.add(ExtendedMaterial {
            base: StandardMaterial {
                perceptual_roughness: 0.88,
                ..default()
            },
            extension: Pattern {
                texture: self.kit.textures[roof_style(o, o.color).0].clone(),
                scale: vec4(0.27, 0.48, 1., 1.),
                roof_colors: Some(image),
                roof_frame: vec4(origin.x, origin.z, axis.x, axis.z),
            },
        }))
    }
    fn pitched(&mut self, map: &Map, o: &Object, p: IVec2, size: IVec2, top: f32, whole: bool) {
        let turn = usize::from(size.y > size.x);
        let over = if whole { 0.52 } else { 0. };
        let span = size.max_element() as f32 + over;
        let depth = size.min_element() as f32 + over;
        let tower = o.hip(p);
        let rise = (depth * if tower { 0.62 } else { 0.40 }).min(if whole { 4.6 } else { 1.5 });
        let mid = center(p, size, top + 0.12);
        let long = axis(1 - turn);
        let short = axis(turn);
        let finish = roof_style(o, o.roof_color(p));
        self.panel(WOOD, mid - Vec3::Y * 0.075, vec3(span, 0.15, depth), turn);
        self.roof_material = self.roof_paint(map, o, p, size);
        let course = if tower { "peaked" } else { "ridge" };
        for i in 0..6 {
            self.piece(
                &format!("{course}{i}"),
                finish,
                mid,
                vec3(span, rise, depth),
                turn,
            );
        }
        self.roof_material = None;
        if !tower {
            for side in [3 - turn, 1 - turn] {
                let end = mid + axis(side) * (span * 0.5);
                self.piece(
                    "gable",
                    gable_style(o, p, size, side),
                    end,
                    vec3(depth * 0.83, rise * 0.83, 0.055),
                    1 - turn,
                );
                self.panel(
                    WOOD,
                    end + Vec3::Y * (rise * 0.41),
                    vec3(0.09, rise * 0.82, 0.115),
                    turn,
                );
            }
        }
        self.piece(
            "crownbar",
            WOOD,
            mid + Vec3::Y * rise,
            vec3(span * if tower { 0.57 } else { 1.01 }, 0.135, 0.19),
            turn,
        );
        if whole && !tower && depth >= 3. && span >= 4. {
            if depth >= 4. && span >= 5. {
                let sign = if axis(o.yaw.rem_euclid(4) as usize).dot(short) < 0. {
                    -1.
                } else {
                    1.
                };
                self.model(
                    "dormer",
                    mid + long * (span * 0.13)
                        + short * (depth * 0.29 * sign)
                        + Vec3::Y * (rise * 0.24),
                    Vec3::splat((depth * 0.19).min(1.25)),
                    turn + if sign < 0. { 2 } else { 0 },
                );
            }
        }
    }
}

fn stair(map: &Map, level: i32, p: IVec2) -> bool {
    map.objects.iter().any(|a| {
        a.level == level
            && a.access_top.is_none()
            && crate::construction::access_piece(a)
            && a.contains(p)
    })
}

fn uncovered(map: &Map, o: &Object, p: IVec2) -> bool {
    !map.objects.iter().any(|a| {
        (home(a) || a.kind == "Floor")
            && a.level == o.level + 1 + i32::from(o.double_height)
            && a.contains(p)
    }) && !stair(map, o.level, p)
        && !crate::construction::access_opening(map, o, p, o.level + 1)
}
// Paint selections follow physical roof regions, independent of earlier colors.
pub(crate) fn roof_regions(map: &Map, o: &Object) -> Vec<(IVec2, IVec2, usize)> {
    sections(o, |p| {
        let style = o.roof_at(p);
        (style != 3 && uncovered(map, o, p)).then_some(style)
    })
}

pub(crate) fn roof_sections(map: &Map, o: &Object) -> Vec<(IVec2, IVec2, (usize, usize))> {
    sections(o, |p| {
        let style = o.roof_at(p);
        (style != 3 && uncovered(map, o, p)).then(|| {
            // Keep the original ridge continuous over the eaves.
            let corner = if matches!(style, 0 | 4 | 5) {
                None
            } else {
                Corner::at(o, p)
            };
            let color = if matches!(style, 0 | 4 | 5) {
                o.color
            } else {
                o.roof_color(p)
            };
            (style, color, corner)
        })
    })
    .into_iter()
    .map(|(p, s, (style, color, _))| (p, s, (style, color)))
    .collect()
}
fn exposed_drop(map: &Map, o: &Object, p: IVec2) -> bool {
    if o.contains(p) {
        return o.roof_at(p) == 3 && uncovered(map, o, p);
    }
    uncovered(map, o, p)
        && !map
            .objects
            .iter()
            .any(|a| home(a) && a.level == o.level && a.contains(p) && a.roof_at(p) != 3)
}

// The editor and renderer must agree on which automatic supports exist.
fn supports(map: &Map, o: &Object, runs: &[Run], mut emit: impl FnMut(Vec3, f32)) {
    let base = map.base(o);
    if o.kind == "Floor" {
        let p = o.pos();
        if o.removed_posts.is_empty() && crate::construction::post(map, o) {
            let ground = map
                .objects
                .iter()
                .filter(|b| (home(b) || b.kind == "Floor") && b.level < o.level && b.contains(p))
                .map(|b| map.base(b) + if home(b) { LEVEL } else { 0.12 })
                .fold(map.tile(p.x, p.y).height as f32 * 0.25, f32::max);
            if base > ground {
                emit(inside(p, ground), base - ground);
            }
        }
    } else if o.level > 0 && !o.hide_posts {
        // Limit supports to exposed corners and stop at the first occupied level.
        let mut corners = std::collections::HashSet::new();
        for run in runs {
            for corner in [run.start, run.cell(run.len - 1)] {
                if !corners.insert(corner)
                    || o.removed_posts.contains(&(corner - o.pos()).to_array())
                {
                    continue;
                }
                let below = map
                    .objects
                    .iter()
                    .filter(|a| home(a) && a.level < o.level && a.contains(corner))
                    .max_by_key(|a| a.level);
                if below.is_some_and(|a| a.level + 1 == o.level) {
                    continue;
                }
                let ground = below.map_or_else(
                    || map.tile(corner.x, corner.y).height as f32 * 0.25,
                    |a| map.base(a) + LEVEL,
                );
                if base > ground {
                    emit(inside(corner, ground), base - ground);
                }
            }
        }
    }
}

pub(crate) fn support_bounds(map: &Map) -> Vec<(usize, Vec3, Vec3)> {
    let mut result = Vec::new();
    for (i, o) in map.objects.iter().enumerate() {
        let runs = if home(o) && o.level > 0 && !o.hide_posts {
            perimeter(o)
        } else if o.kind == "Floor" && o.level > 0 {
            Vec::new()
        } else {
            continue;
        };
        supports(map, o, &runs, |foot, height| {
            // Half-width of the column base and cap in support.glb.
            let half = vec3(0.23, 0., 0.23);
            result.push((i, foot - half, foot + half + Vec3::Y * height));
        });
    }
    result
}

impl Builder<'_, '_, '_> {
    fn storey(&mut self, map: &Map, o: &Object, cut: bool, eye: Vec3, room: usize, inverse: Quat) {
        let base = map.base(o);
        let size = ivec2(o.w, o.d);
        let runs = perimeter(o);
        let deck = match o.kind.as_str() {
            "Keep" | "Tower" => (15, 0xa59d92),
            "Inn" => (13, 0xa3693f),
            "Bakery" => (18, 0xbd6744),
            "Market" => (17, 0xd1ba94),
            _ => (12, 0xb47b4b),
        };
        let floor = o
            .floor_finish
            .filter(|&i| i < FLOOR_COLORS.len())
            .map_or(deck, |i| (12 + i, FLOOR_COLORS[i]));
        if o.level == 0 {
            for (p, s) in spans(o, |_| true) {
                let low = (p.x..p.x + s.x)
                    .flat_map(|x| (p.y..p.y + s.y).map(move |z| map.tile(x, z).height))
                    .min()
                    .unwrap_or_default() as f32
                    * 0.25;
                let h = (base - low + 0.18).max(0.18);
                if let Some(c) = Corner::at(o, p) {
                    self.piece(
                        c.floor(),
                        STONE,
                        c.pivot(p, base + 0.07 - h),
                        vec3(1.09, h, 1.09),
                        c.k,
                    );
                    continue;
                }
                self.panel(
                    STONE,
                    center(p, s, base + 0.07 - h * 0.5),
                    vec3(s.x as f32 + 0.18, h, s.y as f32 + 0.18),
                    0,
                );
            }
        } else {
            self.draw_supports(map, o, &runs);
        }
        let access: Vec<_> = map.objects.iter().filter(|a| a.access_top.is_some()).collect();
        for (p, s) in spans(o, |p| {
            !stair(map, o.level - 1, p)
                && !crate::construction::opening_in(map, o, p, o.level, access.iter().copied())
        }) {
            if let Some(c) = Corner::at(o, p) {
                self.piece(c.floor(), floor, c.pivot(p, base), vec3(1., 0.12, 1.), c.k);
                continue;
            }
            self.panel(
                floor,
                center(p, s, base + 0.06),
                vec3(s.x as f32, 0.12, s.y as f32),
                0,
            );
        }
        let parent = self.root;
        if cut && eye != Vec3::ZERO && self.images.is_some() {
            self.root = self.c.spawn((
                CutWalls { room, inverse, low: near_sides(eye) },
                Transform::IDENTITY, Visibility::Inherited, ChildOf(parent),
            )).id();
        }
        self.walls(map, o, base, cut, eye, &runs);
        if cut {
            if self.images.is_none() {
                return;
            }
            // Retain actual hidden walls, eaves and roof pitches for sunlight.
            // Camera, picking and local window lights ignore these copies.
            self.shade_only = true;
            if eye != Vec3::ZERO {
                self.walls(map, o, base, false, eye, &runs);
            }
        }
        self.root = parent;
        if o.double_height {
            // Keep the upper volume empty: no intermediate deck, doors or stair landing.
            // Use the existing corner profiles, material palette and perimeter runs.
            let y = base + LEVEL;
            for run in &runs {
                for i in 0..run.len {
                    let p = run.cell(i);
                    let side = run.side;
                    let wall = wall_style(o, p, side);
                    if let Some(c) = Corner::at(o, p) {
                        if c.k == side {
                            self.corner_wall(c, p, y, wall, false, false);
                        }
                        if c.k == side || c.next() == side {
                            continue;
                        }
                    }
                    let at = inside(p, y) + axis(side) * 0.5;
                    self.panel(wall, at + Vec3::Y * 1.26, vec3(1., 2.52, 0.16), side);
                    self.panel(WOOD, at + Vec3::Y * 2.51, vec3(1., 0.18, 0.25), side);
                    if i % 3 == 0 {
                        self.panel(
                            WOOD,
                            at - axis((side + 1) % 4) * 0.5 + Vec3::Y * 1.25,
                            vec3(0.12, 2.5, 0.23),
                            side,
                        );
                    }
                }
            }
        }
        let top = base + o.ceiling_height();
        for (p, s, (style, color)) in roof_sections(map, o) {
            if matches!(style, 0 | 4 | 5) {
                self.pitched(map, o, p, s, top, s == size);
                continue;
            }
            let finish = if style == 2 && o.roof_finish.is_none() {
                painted(color, deck)
            } else {
                roof_style(o, color)
            };
            if let Some(c) = Corner::at(o, p) {
                self.piece(c.floor(), finish, c.pivot(p, top), vec3(1., 0.12, 1.), c.k);
                if style == 2 {
                    for height in [0.375, 0.855] {
                        self.piece(
                            c.band(),
                            WOOD,
                            c.pivot(p, top + height),
                            vec3(1.06, 0.09, 1.06),
                            c.k,
                        );
                    }
                }
                continue;
            }
            self.panel(
                finish,
                center(p, s, top + 0.06),
                vec3(s.x as f32, 0.12, s.y as f32),
                0,
            );
            if style != 2 {
                continue;
            }
            // Inspect only the perimeter of this rectangle. Adjacent roof
            // panels (including other homes) must not gain internal rails.
            for side in 0..4 {
                let len = if side % 2 == 0 { s.x } else { s.y };
                for i in 0..len {
                    let cell = p + match side {
                        0 => ivec2(i, s.y - 1),
                        1 => ivec2(s.x - 1, i),
                        2 => ivec2(i, 0),
                        _ => ivec2(0, i),
                    };
                    if !exposed_drop(map, o, cell + DIR[side]) {
                        continue;
                    }
                    self.railing(cell, top, side);
                }
            }
        }
    }
}
pub fn preview(
    c: &mut Commands,
    kit: &mut HouseKit,
    mats: &mut Assets<Finish>,
    map: &Map,
) -> Entity {
    let root = c.spawn((Transform::default(), Visibility::Inherited)).id();
    let mut b = Builder {
        c,
        kit,
        mats,
        root,
        images: None,
        shade_only: false,
        roof_material: None,
    };
    if let [o] = map.objects.as_slice()
        && (town::fixture(&o.kind) || o.kind == "Railing")
    {
        let pos = inside(o.pos(), 0.);
        let yaw = o.yaw.rem_euclid(4) as usize;
        match o.kind.as_str() {
            "Railing" => b.railing(o.pos(), 0., yaw),
            "Door" => b.model("entry", pos, Vec3::ONE, yaw),
            "Window" => b.model("window", pos, Vec3::ONE, yaw),
            "Curtains" => b.model("curtains", pos, Vec3::ONE, yaw),
            "Casement" => b.model("casement", pos, Vec3::ONE, yaw),
            "Opening" => {
                for sign in [-1., 1.] {
                    b.panel(
                        WOOD,
                        pos + axis((yaw + 1) % 4) * sign * 0.54 + Vec3::Y * 1.1,
                        vec3(0.14, 2.2, 0.22),
                        yaw,
                    );
                }
                b.panel(WOOD, pos + Vec3::Y * 2.26, vec3(1.35, 0.18, 0.25), yaw);
                b.panel(STONE, pos + Vec3::Y * 0.06, vec3(1.31, 0.12, 0.42), yaw);
            }
            _ => b.freestanding(map, 0., o),
        }
    } else {
        let room = map
            .objects
            .first()
            .is_some_and(|o| town::ROOMS.contains(&o.kind.as_str()));
        b.draw(map, None, if room { 0 } else { 99 }, vec3(0.5, 0., 1.), &[]);
        if room {
            return root;
        }
        for stove in map.objects.iter().filter(|s| s.kind == "Stove") {
            let (base, Some(height)) = crate::town_smoke::outlet(map, stove, 99) else {
                continue;
            };
            let yaw = stove.yaw.rem_euclid(4) as usize;
            let pipe = base
                + Quat::from_rotation_y(yaw as f32 * std::f32::consts::FRAC_PI_2)
                    * vec3(0., 1.14, -0.2);
            b.model(
                "chimney",
                pipe.with_y((height - 0.49).max(pipe.y)),
                Vec3::splat(0.81),
                yaw,
            );
        }
    }
    root
}

impl Builder<'_, '_, '_> {
    fn railing(&mut self, cell: IVec2, top: f32, side: usize) {
        let pos = inside(cell, top) + axis(side) * 0.46;
        for sign in [-1., 1.] {
            self.panel(
                WOOD,
                pos + Vec3::Y * 0.5 + axis((side + 1) % 4) * (0.46 * sign),
                vec3(0.08, 0.76, 0.08),
                side,
            );
        }
        for height in [0.42, 0.9] {
            self.panel(WOOD, pos + Vec3::Y * height, vec3(1., 0.09, 0.09), side);
        }
    }
    fn deck_tile(&mut self, map: &Map, o: &Object) {
        let base = map.base(o);
        let p = o.pos();
        if crate::construction::access_opening(map, o, p, o.level) {
            return;
        }
        let i = o
            .floor_finish
            .filter(|&i| i < FLOOR_COLORS.len())
            .unwrap_or(0);
        self.panel(
            (12 + i, FLOOR_COLORS[i]),
            inside(p, base + 0.06),
            vec3(1., 0.12, 1.),
            0,
        );
        if o.mine_floor.is_some() {
            return;
        }
        for k in 0..4 {
            if crate::construction::rail(map, o, k) {
                self.railing(p, base, k)
            }
        }
        self.draw_supports(map, o, &[]);
    }
    fn draw_supports(&mut self, map: &Map, o: &Object, runs: &[Run]) {
        supports(map, o, runs, |foot, height| {
            self.model("support", foot, vec3(1., height / 3.15, 1.), 0);
        });
    }
    fn draw(&mut self, map: &Map, town: Option<&Town>, cut: i32, eye: Vec3, hidden_rooms: &[usize]) {
        let parent = self.root;
        for (i, o) in map.objects.iter().enumerate() {
            if o.mine_floor != map.view_floor {
                continue;
            }
            if o.mine_floor.is_some() && o.kind == "Door" {
                let side = o.yaw.rem_euclid(4) as usize;
                let at = inside(o.pos(), map.base(o)) + axis(side) * 0.5;
                for sign in [-1., 1.] {
                    self.panel(
                        WOOD,
                        at + axis((side + 1) % 4) * 0.443 * sign + Vec3::Y * 1.1,
                        vec3(0.114, 2.2, 0.22),
                        side,
                    );
                }
                self.panel(WOOD, at + Vec3::Y * 2.16, vec3(1., 0.18, 0.23), side);
                continue;
            }
            let cut = town.map_or(cut, |t| t.cut_at(i));
            let hidden = o.level > cut;
            if hidden && !(home(o) && town.is_some()) {
                continue;
            }
            if !home(o) && o.kind != "Wall" && o.kind != "Floor" {
                continue;
            }
            if hidden_rooms.binary_search(&i).is_ok() { continue; }
            let frame = map.frame(o);
            let eye = frame.rotation.inverse() * eye;
            self.root = if frame == Transform::IDENTITY {
                parent
            } else {
                self.c
                    .spawn((frame, Visibility::Inherited, ChildOf(parent)))
                    .id()
            };
            if home(o) {
                let outside = town.is_some_and(|t| t.peel.is_some() && t.exterior.contains(&i));
                self.shade_only = hidden;
                self.storey(
                    map,
                    o,
                    o.level == cut || (o.double_height && cut == o.level + 1),
                    if outside || hidden { Vec3::ZERO } else { eye },
                    i, frame.rotation.inverse(),
                );
                self.shade_only = false;
            } else if o.kind == "Floor" {
                self.deck_tile(map, o);
            } else if o.kind == "Wall" && o.group == 0 {
                self.freestanding(map, map.base(o), o);
            }
        }
    }
}

pub fn render(
    mut c: Commands,
    town: Res<Town>,
    mut kit: ResMut<HouseKit>,
    mut mats: ResMut<Assets<Finish>>,
    mut images: ResMut<Assets<Image>>,
    old: Query<Entity, With<Buildings>>,
    mut exterior: Local<Vec<usize>>,
    mut local: Local<Option<(i32, Vec<usize>)>>,
    mut last: Local<Option<(u64, i32)>>,
    mut layers: Query<(Entity, &mut CutWalls)>,
    mut fog: Local<(u64, Vec<usize>)>,
) {
    if !town.active {
        return;
    }
    let _timing = crate::frame_stats::measure(crate::frame_stats::Work::Buildings);
    let eye = vec3(town.yaw.sin(), 0., town.yaw.cos());
    let key = (town.revision, town.cut);
    // Crossing a new terrain patch rarely reveals a building. Only invalidate
    // static geometry if the set of hidden structures actually changes.
    let mut changed = false;
    if fog.0 != town.map.fog.layout || last.map(|v| v.0) != Some(town.revision) {
        let mut hidden = Vec::new();
        if town.map.fog.layout != 0 {
            for (i, o) in town.map.objects.iter().enumerate() {
                if !home(o) && !matches!(o.kind.as_str(), "Wall" | "Floor") { continue; }
                let frame = town.map.frame(o);
                if !o.tiles().any(|p| {
                    let at = frame.transform_point(vec3(p.x as f32 + 0.5, 0., p.y as f32 + 0.5));
                    town.map.fog.drawn(at.xz().floor().as_ivec2())
                }) {
                    hidden.push(i);
                }
            }
        }
        changed = hidden != fog.1;
        *fog = (town.map.fog.layout, hidden);
    }
    if !changed && *last == Some(key) && *local == town.peel && *exterior == town.exterior && !old.is_empty() {
        for (root, mut layer) in &mut layers {
            let local_eye = layer.inverse * eye;
            let low = near_sides(local_eye);
            if low == layer.low { continue; }
            let Some(o) = town.map.objects.get(layer.room).filter(|o| home(o)) else { continue; };
            layer.low = low;
            c.entity(root).despawn_related::<Children>();
            let mut builder = Builder {
                c: &mut c, root, kit: &mut kit, mats: &mut mats,
                images: Some(&mut images), shade_only: false, roof_material: None,
            };
            let runs = perimeter(o);
            let base = town.map.base(o);
            builder.walls(&town.map, o, base, true, local_eye, &runs);
            builder.shade_only = true;
            builder.walls(&town.map, o, base, false, local_eye, &runs);
        }
        return;
    }
    local.clone_from(&town.peel);
    exterior.clone_from(&town.exterior);
    *last = Some(key);
    for id in &old {
        c.entity(id).despawn();
    }
    let root = c
        .spawn((
            TownRoot,
            Buildings,
            Transform::default(),
            Visibility::Inherited,
        ))
        .id();

    let mut builder = Builder {
        c: &mut c,
        root,
        kit: &mut kit,
        mats: &mut mats,
        images: Some(&mut images),
        shade_only: false,
        roof_material: None,
    };
    builder.draw(&town.map, Some(&town), town.cut, eye, &fog.1);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entry_treads_rotate_with_shifted_doors_and_stop_at_land() {
        let mut m = Map::blank(32);
        let mut house = Object::at("Cottage", -2, -4, 0);
        house.group = 1;
        house.diagonal = true;
        m.objects.push(house);
        m.cell(ivec2(-2, -4)).height = 4;
        let o = &m.objects[0];
        let mut fixture = Object::at("Door", 0, -1, 0);
        fixture.half = [true, false];
        let steps = door_steps(&m, o, fixture.pos(), 0, Some(&fixture));
        assert_eq!(steps.len(), 4);
        let frame = m.frame(o);
        let top = frame.transform_point(vec3(1., 1.12, 0.25));
        assert!(steps[0].center.distance(top) < 0.001);
        assert!(!steps[0].contains(top + frame.rotation * Vec3::X * 0.6));
        assert!(steps.iter().all(|s| s.bottom <= 0.));
        let mut upper = o.clone();
        upper.level = 1;
        assert!(door_steps(&m, &upper, fixture.pos(), 0, None).is_empty());
    }

    #[test]
    fn curved_cells_replace_two_edges_and_one_slab_at_all_rotations() {
        let mut house = Object::at("Cottage", -3, 1, 0);
        let map = Map::blank(16);
        for (k, local) in [[4, 3], [4, 0], [0, 0], [0, 3]].into_iter().enumerate() {
            let p = house.pos() + IVec2::from_array(local);
            house.corners = vec![(local, k, 1 + k % 2)];
            let c = Corner::at(&house, p).unwrap();
            assert_eq!(c.round, k % 2 == 0);
            let spans = spans(&house, |_| true);
            assert!(spans.contains(&(p, IVec2::ONE)));
            let runs = perimeter(&house);
            assert!(runs.iter().any(|r| r.side == k && r.cell(r.len - 1) == p));
            let mut edges = 0;
            wall_layout(&map, &house, &runs, |run, i, _, _, _| {
                assert_ne!(run.cell(i), p);
                edges += 1;
            });
            assert_eq!(edges, 2 * (house.w + house.d) - 2);
            let rot = Quat::from_rotation_y(k as f32 * FRAC_PI_2);
            let outer = c.pivot(p, 0.) + rot * (Vec3::X + Vec3::Z);
            assert!(outer.distance(inside(p, 0.) + (axis(k) + axis(c.next())) * 0.5) < 0.0001);
        }
    }

    #[test]
    fn both_loose_edges_find_same_owner_without_crossing_storeys() {
        let mut map = Map::blank(16);
        for k in 0..4 {
            let a = Object::at("Wall", 0, 0, k);
            let b = Object::at("Wall", 0, 0, (k + 1) % 4);
            map.objects = vec![a.clone(), b.clone()];
            assert_eq!(junction(&map, &a, a.pos()), Some(k as usize));
            assert_eq!(junction(&map, &b, b.pos()), Some(k as usize));
            map.objects[1].level = 1;
            assert_eq!(junction(&map, &a, a.pos()), None);
        }
    }

    #[test]
    fn courtyard_and_corner_cut_have_one_wall_per_exposed_edge() {
        let mut house = Object::at("Cottage", -3, 1, 0);
        house.missing = vec![[0, 0], [2, 2]];
        let runs = perimeter(&house);
        let mut edges = std::collections::HashSet::new();
        for run in runs {
            for i in 0..run.len {
                let p = run.cell(i);
                assert!(house.contains(p));
                assert!(!house.contains(p + DIR[run.side]));
                assert!(edges.insert((p, run.side)));
            }
        }
        assert_eq!(edges.len(), 2 * (house.w + house.d) as usize + 4);
        let area: i32 = spans(&house, |_| true).iter().map(|(_, s)| s.x * s.y).sum();
        assert_eq!(area, house.w * house.d - 2);
    }

    #[test]
    fn roof_fills_only_uncovered_lower_cells() {
        let mut lower = Object::at("Cottage", 0, 0, 0);
        lower.missing = vec![[0, 0]];
        let mut upper = lower.clone();
        upper.level = 1;
        upper.missing.extend([[1, 0], [2, 0]]);
        assert_eq!(
            spans(&lower, |p| !upper.contains(p)),
            vec![(ivec2(1, 0), ivec2(2, 1))]
        );
    }

    #[test]
    fn shut_casement_uses_glazing_and_room_state() {
        assert_eq!(closed_pane_model("Casement"), "window");
        assert_eq!(closed_pane_model("Curtains"), "curtains");
        let mut map = Map::blank(32);
        let mut room = Object::at("Cottage", -2, -4, 0);
        room.group = 1;
        let mut f = Object::at("Casement", 1, -1, 0);
        f.group = 1;
        map.objects.extend([room, f]);
        let (i, p, s) = pane_owner(&map, &map.objects[1]).unwrap();
        assert_eq!((i, p, s), (0, ivec2(1, -1), 0));
        for state in [1, 0, 2, 0] {
            map.objects[i].set_window_state(p, s, state);
            assert_eq!(map.objects[i].window_state(p, s), state);
        }
        assert!(map.objects[i].windows.is_empty());
    }
    #[test]
    fn fixture_belongs_to_one_building_floor_and_face() {
        let mut map = Map::blank(16);
        let mut b = Object::at("Cottage", 0, 0, 0);
        b.group = 1;
        let mut a = Object::at("Door", 2, 3, 0);
        a.group = 1;
        map.objects.push(a);
        let p = ivec2(2, 3);
        assert!(fixture_at(&map, &b, p, 0, None).is_some());
        assert!(fixture_at(&map, &b, p, 2, None).is_none());
        b.level = 1;
        assert!(fixture_at(&map, &b, p, 0, None).is_none());
        b.level = 0;
        b.group = 2;
        assert!(fixture_at(&map, &b, p, 0, None).is_none());
    }

    #[test]
    fn automatic_omits_manual_fixtures_and_closed_edges() {
        let mut map = Map::blank(16);
        let mut house = Object::at("Cottage", 0, 0, 0);
        house.group = 1;
        map.objects.push(house);
        let mut door = Object::at("Door", 2, 3, 0);
        door.group = 1;
        assert!(automatic(&map).contains(&door));
        let mut wall = door.clone();
        wall.kind = "Wall".into();
        door.x = 1;
        map.objects.extend([wall, door]);
        let fixtures = automatic(&map);
        assert!(fixtures.iter().any(|a| a.kind == "Window"));
        assert!(!fixtures.iter().any(|a| a.kind == "Door"));
        assert!(!fixtures.iter().any(|a| a.yaw == 0 && matches!(a.x, 1 | 2)));
    }

    #[test]
    fn automatic_shared_passage_has_one_owner_and_respects_opposite_wall() {
        let mut map = Map::blank(16);
        let mut a = Object::at("Cottage", -4, 0, 0);
        a.group = 1;
        let mut b = Object::at("Cottage", -4, 4, 0);
        b.group = 2;
        map.objects.extend([a, b]);
        let passages = |map: &Map| {
            automatic(map)
                .into_iter()
                .filter(|a| a.kind == "Opening")
                .collect::<Vec<_>>()
        };
        let mut gap = Object::at("Opening", -2, 3, 0);
        gap.group = 1;
        assert_eq!(passages(&map), vec![gap]);
        let mut wall = Object::at("Wall", -2, 4, 2);
        wall.group = 2;
        map.objects.push(wall);
        assert!(passages(&map).is_empty());
        map.objects.pop();
        map.objects[1].diagonal = true;
        assert!(passages(&map).is_empty());
    }

    #[test]
    fn shared_opening_respects_last_edit_from_either_room() {
        let mut map = Map::blank(16);
        let mut a = Object::at("Cottage", -4, 0, 0);
        a.group = 1;
        let mut b = Object::at("Cottage", -4, 4, 0);
        b.group = 2;
        let p = ivec2(-2, 3);
        assert_eq!(shared_passage(&map, &a, &b, 0, p), Some(p));
        let mut window = Object::at("Window", -2, 3, 0);
        window.group = 1;
        map.objects.push(window);
        assert_ne!(shared_passage(&map, &a, &b, 0, p), Some(p));
        let mut door = Object::at("Door", -2, 4, 2);
        door.group = 2;
        map.objects.push(door);
        assert_eq!(fixture_at(&map, &a, p, 0, Some(&b)).unwrap().kind, "Door");
        assert_eq!(shared_passage(&map, &a, &b, 0, p), None);
    }

    #[test]
    fn terrace_rails_stop_at_other_roofs_upstairs_rooms_and_stairs() {
        let mut map = Map::blank(16);
        let mut house = Object::at("Cottage", 0, 0, 0);
        house.roof = 2;
        assert!(!exposed_drop(&map, &house, ivec2(1, 0)));
        let edge = ivec2(0, -1);
        assert!(exposed_drop(&map, &house, edge));
        let neighbor = Object::at("Cottage", 0, -4, 0);
        map.objects.push(neighbor);
        assert!(!exposed_drop(&map, &house, edge));
        map.objects[0].roof = 3;
        assert!(exposed_drop(&map, &house, edge));
        map.objects[0].level = 1;
        assert!(!exposed_drop(&map, &house, edge));
        map.objects[0] = Object::at("Ladder", 0, -1, 0);
        assert!(!exposed_drop(&map, &house, edge));
    }

    #[test]
    fn gables_follow_finish_and_local_wall_paint_on_both_axes() {
        let mut o = Object::at("Cottage", -3, 1, 0);
        let p = o.pos() + IVec2::ONE;
        o.finish = 7;
        for (side, cell) in [[2, 4], [4, 2], [2, 1], [1, 2]].into_iter().enumerate() {
            let size = if side % 2 == 0 {
                ivec2(3, 4)
            } else {
                ivec2(4, 3)
            };
            assert_eq!(gable_style(&o, p, size, side).0, 7);
            o.wall_finishes.push((cell, side, 8));
            o.walls.push((cell, side, 4));
            assert_eq!(gable_style(&o, p, size, side), (8, COLORS[4]));
        }
    }

    #[test]
    fn roof_paint_preserves_ridges_and_wall_finishes_are_per_face() {
        let map = Map::blank(16);
        let mut o = Object::at("Cottage", -3, 1, 0);
        let before = roof_sections(&map, &o);
        o.roof_colors.push(([1, 1], 6));
        assert_eq!(roof_sections(&map, &o), before);
        o.wall_finishes.push(([0, 0], 2, 8));
        assert_eq!(wall_style(&o, o.pos(), 2).0, 8);
        assert_eq!(wall_style(&o, o.pos(), 3).0, o.finish);
    }

    #[test]
    fn tile_overrides_use_relative_positions_and_distinct_wall_faces() {
        let map = Map::blank(16);
        let mut o = Object::at("Room", -3, 1, 0);
        o.roof = 3;
        o.roofs = vec![([0, 0], 0), ([1, 0], 1), ([1, 1], 1), ([2, 0], 2)];
        o.walls = vec![([0, 0], 2, 4)];
        assert_eq!(wall_style(&o, o.pos(), 2).1, COLORS[4]);
        assert_eq!(wall_style(&o, o.pos(), 3).1, WALL[o.finish]);
        let parts = roof_sections(&map, &o);
        assert_eq!(parts.len(), 3);
        assert!(parts.contains(&(ivec2(-2, 1), ivec2(1, 2), (1, 0))));
        o.roof_colors.push(([1, 1], 6));
        let split = roof_sections(&map, &o);
        assert_eq!(split.len(), 4);
        assert!(split.contains(&(ivec2(-2, 2), IVec2::ONE, (1, 6))));
        assert!(exposed_drop(&map, &o, ivec2(0, 1)));
        assert!(!exposed_drop(&map, &o, ivec2(-2, 1)));
    }

    #[test]
    fn color_and_finish_are_independent() {
        let mut wall = Object::at("Wall", 0, 0, 0);
        wall.color = 2;
        wall.finish = 7;
        assert_eq!(wall_style(&wall, wall.pos(), 0), (7, COLORS[2]));
        wall.kind = "Inn".into();
        assert_eq!(wall_style(&wall, wall.pos(), 0), (7, COLORS[2]));
        assert_eq!(roof_style(&wall, wall.color).1, COLORS[2]);
    }

    #[test]
    fn partial_roofs_and_stairwells_partition_without_overlap() {
        let house = Object::at("Cottage", -2, -3, 0);
        let hole = Object::at("Stairs", -1, -3, 0);
        let deck = spans(&house, |cell| !hole.contains(cell));
        assert_eq!(deck.len(), 3);
        for x in house.x..house.x + house.w {
            for z in house.z..house.z + house.d {
                let count = deck
                    .iter()
                    .filter(|(start, size)| {
                        (start.x..start.x + size.x).contains(&x)
                            && (start.y..start.y + size.y).contains(&z)
                    })
                    .count();
                assert_eq!(count, usize::from(!hole.contains(ivec2(x, z))));
            }
        }
    }
}
