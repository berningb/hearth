#[path = "river.rs"]
pub(crate) mod river;
#[path = "eel.rs"]
mod eel;
#[path = "profile.rs"]
mod profile;
#[path = "population.rs"]
mod population;
pub(crate) use population::{Resident, breed, release};
pub(crate) use profile::FishStats;
use crate::inventory::{self, FISH, PERCH, KOI, FROG, TURTLE};

#[derive(Component)]
pub(crate) struct Perched(pub bool);

#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Catch {
    pub key: [i32; 3],
    pub item: usize,
}
impl Catch {
    pub(crate) fn rod_target(self) -> bool {
        matches!(self.item, FISH | PERCH | KOI)
    }
    // GLB nose-to-tail bounds along local Z, multiplied by the live swimmer scale.
    pub(crate) fn measure(self, scale: f32) -> (&'static str, u32) {
        let (name, cm) = if self.is_eel() { ("Eel", 165.) }
            else { (match self.item { KOI => "Koi", PERCH => "Perch", _ => "Fish" }, 39.9) };
        (name, (cm * scale).round() as u32)
    }
    pub(crate) fn is_eel(self) -> bool {
        self.item == FISH && (self.key[2] == eel::SLOT || self.key[2] >= 256 && self.key[2] % 256 == 138)
    }

    pub(crate) fn bite_radius(self) -> f32 {
        if self.is_eel() { 1.22 } else { self.radius() + 0.29 }
    }

    // Follow the line out from dry land. Only the first water edge counts,
    // so an island or the far bank cannot launch a fish across open water.
    pub(crate) fn bank_reach(self, m: &Map, angler: Vec2, fish: Vec2) -> f32 {
        let setback=2.5;
        let dir = (fish - angler).normalize_or_zero();
        let mut cell = angler.floor().as_ivec2();
        if !m.inside(cell) || m.tile(cell.x,cell.y).kind == "Water" { return 0.; }
        let step = dir.signum().as_ivec2();
        let stride = dir.abs().recip();
        let edge = cell.as_vec2() + Vec2::select(dir.cmpgt(Vec2::ZERO), Vec2::ONE, Vec2::ZERO);
        let mut next = (edge - angler).abs() * stride;
        if dir.x == 0. { next.x = f32::INFINITY; }
        if dir.y == 0. { next.y = f32::INFINITY; }
        loop {
            let d = next.min_element();
            if d > setback { return 0.; }
            let dry = cell;
            if next.x == d { cell.x += step.x; next.x += stride.x; }
            if next.y == d { cell.y += step.y; next.y += stride.y; }
            if !m.inside(cell) { return 0.; }
            if m.tile(cell.x,cell.y).kind == "Water" {
                // Same square footprint used by swimmer collision, plus
                // a small margin for the last movement step before contact.
                let radius = if self.is_eel() { 0.83 } else { self.radius() };
                let corner = dry.as_vec2() + Vec2::splat(0.5)
                    + step.as_vec2() * (0.5 + radius);
                let exit = (corner - angler).abs() * stride;
                return exit.min_element() + 0.08;
            }
        }
    }

    // Pick a short arc into the same water, keeping a clear escape lane.
    pub(crate) fn return_point(self, m:&Map, player:Vec3, start:Vec3) -> Vec3 {
        let cell = start.xz().floor().as_ivec2();
        let h = m.tile(cell.x,cell.y).height;
        let away = (start-player).xz().normalize_or(Vec2::Y);
        let mut best = start.xz();
        let mut score = 0.;
        for turn in [0.,0.45,-0.45,0.9,-0.9,1.4,-1.4] {
            let dir = Vec2::from_angle(turn).rotate(away);
            for i in 1..=16 {
                let p = start.xz() + dir * (i as f32 * 0.15);
                let clear = if self.is_eel() { eel::clear(m,p,h) } else { room(m,p,h,self.radius()) };
                if !clear { break; }
                let value = (i as f32).min(12.) + i as f32*0.15 - turn.abs()*2.;
                if value > score {
                    best = start.xz() + dir * (i.min(10) as f32 * 0.15);
                    score = value;
                }
            }
        }
        vec3(best.x, h as f32 * 0.25, best.y)
    }

    pub(crate) fn water_lane(self, m: &Map, from: Vec3, to: Vec3) -> bool {
        let cell = from.xz().floor().as_ivec2();
        if !m.inside(cell) {
            return false;
        }
        let level = m.tile(cell.x, cell.y).height;
        self.approach(m, from.xz(), to.xz(), level).is_some()
    }

    fn approach(self, m: &Map, from: Vec2, float: Vec2, level: i32) -> Option<Vec2> {
        if !wet(m, float.floor().as_ivec2(), level) {
            return None;
        }
        let clear = |p| {
            if self.is_eel() { eel::clear(m, p, level) }
            else { room(m, p, level, self.radius()) }
        };
        let lane = |end: Vec2| {
            let steps = (from.distance(end) / 0.2).ceil().max(1.) as u32;
            (1..=steps).all(|i| clear(from.lerp(end, i as f32 / steps as f32)))
        };
        if lane(float) {
            return Some(float);
        }
        // A cast near the bank is valid if the fish can reach the bait
        // without placing its body through the bank.
        let radius = self.bite_radius() * 0.95;
        (0..16).map(|i| float + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.) * radius)
            .filter(|&end| lane(end))
            .min_by(|a, b| from.distance_squared(*a).total_cmp(&from.distance_squared(*b)))
    }

    pub(crate) fn label(self) -> &'static str {
        if self.is_eel(){return "Catch eel";}
        match self.item {
            FROG => "Catch frog",
            TURTLE => "Catch turtle",
            PERCH => "Catch perch",
            KOI => "Catch koi",
            _ => "Catch fish",
        }
    }
    pub(crate) fn loot(self, m: &Map) -> inventory::Loot {
        inventory::Loot {
            item: self.item,
            qty: 1,
            wear: 0,
            origin: 0,
            pack: None,
            fish: matches!(self.item, FISH | PERCH | KOI).then(|| self.stats_at(m)),
        }
    }
    pub(crate) fn collect(self, m: &mut Map, index: usize) -> &'static str {
        self.keep(m, index, self.loot(m).fish)
    }
    pub(crate) fn keep(self, m:&mut Map, index:usize, stats:Option<FishStats>) -> &'static str {
        if m.caught.contains(&self.key) { return "Already caught"; }
        let mut f = crate::town_health::fighter(&m.objects[index]);
        let mut loot = self.loot(m);
        loot.fish = stats;
        if crate::town_pack::receive_catch(&mut f, loot).is_none() { return "Pack full"; }
        m.objects[index].person.as_mut().unwrap().equipment.sync(&f);
        m.caught.insert(self.key);
        m.plan.fishing.remove(&self.key);
        "Caught whole    Drop on land and use axe"
    }
}
#[derive(Component)]
pub(crate) struct WaterCreature(pub &'static str);
use crate::{
    art,
    editor::Edit,
    menu::Menu,
    town::{Map, Town, TownRoot},
};
use bevy::prelude::*;

pub fn install(app: &mut App) {
    app.add_systems(Startup, load).add_systems(Update, swim);
}

#[derive(Resource)]
pub(crate) struct Kit {
    eel: eel::Rig,
    fish: [Vec<art::Piece>; 3],
    pub(crate) surface: [Vec<art::Piece>; 2],
    frog: Vec<art::Piece>,
    pub(crate) river: [Vec<art::Piece>; 4],
    pub(crate) egg: (Handle<Mesh>, Handle<StandardMaterial>),
}
fn load(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let pieces = art::read(
        include_bytes!("../../../../assets/models/fishing/catches/shoal/shoal.glb"),
        &mut meshes,
        &mut mats,
    );
    for p in &pieces {
        if let Some(mat) = mats.get_mut(&p.mat) {
            if p.name.ends_with("_body") || p.name.ends_with("_fin") || p.name.starts_with("tail_")
            {
                mat.base_color = Color::srgb(1.42, 0.46, 0.09);
            }
            if p.name.ends_with("_back") {
                mat.base_color = Color::srgb(1.32, 0.69, 0.12);
            }
        }
    }
    let eel=eel::Rig::load(&mut mats);
    let egg = (meshes.add(Sphere::new(1.)), mats.add(StandardMaterial {
        base_color: Color::srgb(0.81, 0.89, 0.80), perceptual_roughness: 0.86, ..default()
    }));
    let mut read = |bytes: &'static [u8]| art::read(bytes, &mut meshes, &mut mats);
    c.insert_resource(Kit {
        egg,
        eel,
        fish: [
            pieces,
            read(include_bytes!("../../../../assets/models/fishing/catches/pond_perch/pond_perch.glb")),
            read(include_bytes!("../../../../assets/models/fishing/catches/pond_koi/pond_koi.glb")),
        ],
        frog: read(include_bytes!("../../../../assets/models/fishing/catches/pond_frog/pond_frog.glb")),
        river: [
            read(include_bytes!("../../../../assets/models/terrain/river_snag/river_snag.glb")),
            read(include_bytes!("../../../../assets/models/terrain/river_birch/river_birch.glb")),
            read(include_bytes!("../../../../assets/models/terrain/river_twig/river_twig.glb")),
            read(include_bytes!("../../../../assets/models/terrain/rocks/rocks.glb")),
        ],
        surface: [
            read(include_bytes!("../../../../assets/models/fishing/catches/pond_turtle/pond_turtle.glb")),
            read(include_bytes!("../../../../assets/models/terrain/pond_leaves/pond_leaves.glb")),
        ],
    });
}

struct Fish {
    catch: Catch,
    stats: FishStats,
    radius: f32,
    body: Entity,
    tail: Entity,
    pos: Vec2,
    velocity: Vec2,

    beat: f32,
    alarm: f32,
    escape: Vec2,
}

struct School {
    home: Vec2,
    level: i32,
    phase: f32,
    fish: Vec<Fish>,
}
#[derive(Default)]
struct Shoals {
    practice_start: Option<u64>,
    stock: Vec<Resident>,
    placed:Vec<IVec2>,
    eels:Vec<eel::Eel>,
    revision: Option<u64>,
    water: Vec<(IVec2, i32)>,
    groups: Vec<School>,
    river: river::River,
    seed: Option<u32>,
    floats: Vec<Float>,
    bridges: Vec<(IVec2, IVec2)>,
    descending: bool,
    clock: f32,
}
fn wet(m: &Map, p: IVec2, level: i32) -> bool {
    if !m.inside(p) {
        return false;
    }
    let t = m.tile(p.x, p.y);
    t.kind == "Water" && t.height == level
}
fn clearance(m: &Map, p: Vec2, level: i32) -> bool {
    room(m, p, level, 0.24)
}
fn room(m: &Map, p: Vec2, level: i32, radius: f32) -> bool {
    [-radius, radius].into_iter().all(|x| {
        [-radius, radius]
            .into_iter()
            .all(|z| wet(m, (p + vec2(x, z)).floor().as_ivec2(), level))
    })
}

// Prefer a spacious tile in each patch of water. Avoid doubling up at patch seams.
fn water_cells(m: &Map) -> Vec<(IVec2,i32)> {
    m
            .tiles
            .iter()
            .enumerate()
            .filter(|(_, v)| v.kind == "Water")
            .map(|(i, v)| {
                (
                    m.world_center + ivec2(i as i32 % m.size, i as i32 / m.size) - IVec2::splat(m.size / 2),
                    v.height,
                )
            })
            .collect()
}
fn sites(m: &Map, water: &[(IVec2, i32)]) -> Vec<(IVec2, i32)> {
    let mut patches = std::collections::BTreeMap::new();
    let span = (m.size / 14).max(4);
    for &(cell, level) in water {
        let score = [IVec2::X, IVec2::Y, -IVec2::X, -IVec2::Y]
            .into_iter()
            .filter(|d| wet(m, cell + *d, level))
            .count();
        if score == 0 {
            continue;
        }
        let key = ((cell.x + m.size / 2).div_euclid(span), (cell.y + m.size / 2).div_euclid(span));
        let tie = (cell.x as i64 * 719 + cell.y as i64 * 223 + cell.x as i64 * cell.y as i64 * 17).rem_euclid(103);
        let best = patches.entry(key).or_insert((0, 0, cell, level));
        if (score, tie) > (best.0, best.1) {
            *best = (score, tie, cell, level);
        }
    }
    let mut out: Vec<(IVec2, i32)> = Vec::new();
    for (_, _, cell, level) in patches.into_values() {
        if out
            .iter()
            .all(|&(p, h)| h != level || (cell - p).length_squared() >= 13)
        {
            out.push((cell, level));
        }
    }
    out
}

fn spawn(c: &mut Commands, kit: &Kit, m: &Map, cell: IVec2, level: i32, species: usize, added: Option<Catch>) -> School {
    let home = cell.as_vec2() + Vec2::splat(0.5);
    let offset = added.map_or(0., |c| (c.key[2] / 256) as f32 * 2.4);
    let phase = (home.x * 2.45 + home.y * 4.18 + offset).rem_euclid(std::f32::consts::TAU);
    let n = if added.is_some() { 1 } else { population::school_size(cell) };
    let mut fish = Vec::new();
    let pivot = vec3(0., 0., -0.135);
    for i in 0..n {
        let angle = phase + i as f32 * std::f32::consts::TAU / n as f32;
        let catch = added.unwrap_or(Catch { key: [cell.x, cell.y, i], item: [FISH, PERCH, KOI][species] });
        let stats = catch.stats_at(m);
        let scale = catch.model_scale_at(m);
        let radius = catch.radius();
        let candidate = home + 0.24 * Vec2::from_angle(angle);
        let pos = if room(m, candidate, level, radius) { candidate }
            else if room(m, home, level, radius) { home }
            else { continue };
        let body = c
            .spawn((
                TownRoot,
                Visibility::Inherited,
                Transform::from_xyz(pos.x, level as f32 * 0.25 - 0.24, pos.y)
                    .with_scale(Vec3::splat(scale)),
            ))
            .id();
        let tail = c
            .spawn((
                ChildOf(body),
                Visibility::Inherited,
                Transform::from_translation(pivot),
            ))
            .id();
        c.entity(body).insert((WaterCreature(["Fish", "Perch", "Koi"][species]), catch, stats));
        for piece in &kit.fish[species] {
            if piece.name.starts_with("tail_") {
                piece.place(c, tail, pivot);
            } else {
                piece.place(c, body, Vec3::ZERO);
            }
        }
        fish.push(Fish {
            catch,
            stats,
            radius,
            body,
            tail,
            pos,
            beat: angle,
            velocity: Vec2::from_angle(phase) * 0.55,
            alarm: 0.,
            escape: Vec2::ZERO,
        });
    }
    School {
        home,
        level,
        phase,
        fish,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Turtle,
    Leaves,
}
struct Float {
    root: Entity,
    head: Option<Entity>,
    kind: Kind,
    home: Vec3,
    phase: f32,
    rise: f32,
}
fn surface_sites(water: &[(IVec2, i32)], bridges: &[(IVec2, IVec2)]) -> Vec<(IVec2, i32, Kind)> {
    use Kind::*;
    let mut candidates: Vec<_> = water
        .iter()
        .copied()
        .filter(|(p, _)| {
            !bridges
                .iter()
                .any(|(lo, hi)| p.cmpge(*lo).all() && p.cmple(*hi).all())
        })
        .collect();
    candidates.sort_unstable_by_key(|(p, _)| crate::town_land::scatter(p.x, p.y));
    let limit = candidates.len().div_ceil(10).min(120);
    let mut out = Vec::new();
    for (p, h) in candidates {
        if out
            .iter()
            .any(|&(q, _, _): &(IVec2, i32, Kind)| (p - q).length_squared() < 4)
        {
            continue;
        }
        let kind = if crate::town_land::scatter(p.y + 87, p.x) % 4 == 0 {
            Turtle
        } else {
            Leaves
        };
        out.push((p, h, kind));
        if out.len() == limit {
            break;
        }
    }
    out
}
impl Float {
    fn spawn(c: &mut Commands, kit: &Kit, p: IVec2, h: i32, kind: Kind) -> Self {
        let phase =
            crate::town_land::scatter(p.x, p.y) as f32 * (std::f32::consts::TAU / u32::MAX as f32);
        let home = vec3(p.x as f32 + 0.5, h as f32 * 0.25 - 0.1, p.y as f32 + 0.5);
        let root = c
            .spawn((
                TownRoot,
                Visibility::Inherited,
                Transform::from_translation(home),
            ))
            .id();
        let head = matches!(kind, Kind::Turtle).then(|| {
            c.entity(root).insert((WaterCreature("Turtle"), Catch {key: [p.x,p.y,5], item: TURTLE}));
            c.spawn((ChildOf(root), Visibility::Inherited, Transform::IDENTITY))
                .id()
        });
        for piece in &kit.surface[kind as usize] {
            let parent = if piece.name.contains("_head_") {
                head.unwrap_or(root)
            } else {
                root
            };
            piece.place(c, parent, Vec3::ZERO);
        }
        Self {
            root,
            head,
            kind,
            home,
            phase,
            rise: 0.,
        }
    }
    fn animate(&mut self, now: f32, dt: f32, near: bool, transforms: &mut Query<&mut Transform>) {
        let t = now * (0.42 + 0.09 * self.phase.cos()) + self.phase;
        let target = if near {
            0.
        } else {
            (t.sin() * 3. + 0.95).clamp(0., 1.)
        };
        self.rise += (target - self.rise) * (1. - (-dt * if near { 7. } else { 3. }).exp());
        let bob = (t * 2.6).sin();
        let height = match self.kind {
            Kind::Leaves => 0.004 + 0.003 * bob,

            _ => -0.206 + 0.177 * self.rise + 0.007 * bob,
        };
        if let Ok(mut tr) = transforms.get_mut(self.root) {
            let radius = if matches!(self.kind, Kind::Leaves) { 0.025 } else { 0.12 };
            tr.translation = self.home + vec3(radius * t.cos(), height, radius * (t * 0.8).sin());
            tr.rotation = Quat::from_rotation_y(self.phase + 0.39 * (t * 0.7).sin());
        }
        if let Some(head) = self.head
            && let Ok(mut tr) = transforms.get_mut(head)
        {
            tr.translation.y = self.rise * 0.033;
            tr.rotation = Quat::from_rotation_y(0.16 * self.rise * (t * 3.).sin());
        }
    }
}

fn entry(m: &Map, p: Vec3, descending: bool) -> Option<Vec2> {
    let cell = p.xz().floor().as_ivec2();
    if !descending || !m.inside(cell) {
        return None;
    }
    let t = m.tile(cell.x, cell.y);
    (t.kind == "Water" && p.y <= t.height as f32 * 0.25 + 0.015).then_some(p.xz())
}

fn movement(pos: Vec3, speed: f32, air: f32, swim: f32, level: i32) -> Option<(Vec2, f32)> {
    // Swimming places the player's feet up to 1.02 tiles below the surface.
    if speed <= 0.08 || air > 0. || (pos.y - level as f32 * 0.25).abs() > 1.1 {
        return None;
    }
    let radius = 1.8 + 0.7 * swim;
    Some((pos.xz(), radius * radius))
}

fn threat(
    fish: Vec2,
    alarm: f32,
    splash: Option<Vec2>,
    motion: Option<(Vec2, f32)>,
) -> Option<Vec2> {
    // A splash can interrupt a burst. Let an ordinary escape play out between strokes.
    splash
        .filter(|p| p.distance_squared(fish) < 10.24)
        .or_else(|| {
            let (at, range_sq) = motion?;
            (alarm <= 0. && at.distance_squared(fish) < range_sq).then_some(at)
        })
}

fn swim(
    mut c: Commands,
    kit: Res<Kit>,
    mut town: ResMut<Town>,
    mut edit: ResMut<Edit>,
    menu: Res<Menu>,
    time: Res<Time>,
    mut state: Local<Shoals>,
    mut targets: Query<&mut river::Find>,
    mut perched: Query<&mut Perched>,
    mut meshes:ResMut<Assets<Mesh>>,
    mut transforms: Query<&mut Transform>,
) {
    if !town.active || menu.open {
        return;
    }
    if town.map.held_fish.is_some() && edit.player.as_ref().and_then(|p| p.landing()).is_none() {
        town.map.held_fish = None;
    }
    let m = &town.map;
    // Re-entering an identical pond must reset live fish, frogs and timers too.
    let new_session = state.practice_start != edit.practice_start;
    if new_session {
        state.practice_start = edit.practice_start;
        state.revision = None;
        state.clock = 0.;
        state.descending = false;
        state.river.refresh(&mut c, m, &[], &kit);
    }
    if state.stock != m.pond_fish || state.revision != Some(town.revision)
        || state.river.gathered != m.gathered
        || state.seed != m.seed
    {
        state.revision = Some(town.revision);
        let water = water_cells(m);
        let bridges: Vec<_> = m
            .objects
            .iter()
            .filter(|o| o.kind == "Bridge")
            .map(|o| (o.pos(), o.last_cell()))
            .collect();
        state.river.refresh(&mut c, m, &water, &kit);
        if new_session || water != state.water || bridges != state.bridges || state.seed != m.seed {
            for f in state.floats.drain(..) {
                c.entity(f.root).despawn();
            }
            state.floats = surface_sites(&water, &bridges)
                .into_iter()
                .filter(|(p, h, k)| matches!(k,Kind::Turtle) && !river::occupied(m, *p, *h))
                .map(|(p, h, k)| Float::spawn(&mut c, &kit, p, h, k))
                .collect();
            state.bridges = bridges;
        }
        let placed:Vec<_>=m.objects.iter().filter(|o|placed_eel(m,o)).map(|o|o.pos()).collect();
        if new_session || water != state.water || state.seed != m.seed || placed!=state.placed {
            state.stock.clear();
            state.placed=placed;
            state.seed = m.seed;
            for group in state.groups.drain(..) {
                for f in group.fish {
                    c.entity(f.body).despawn();
                }
            }
            state.groups = sites(m, &water)
                .into_iter()
                .enumerate()
                .map(|(i, (p, h))| {
                    spawn(
                        &mut c,
                        &kit,
                        m,
                        p,
                        h,
                        (i + m.seed.unwrap_or_default() as usize) % kit.fish.len(), None,
                    )
                })
                .collect();
            for old in state.eels.drain(..){c.entity(old.entity).try_despawn();}
            state.eels=eel::spawn(&mut c,m,&water,&kit.eel,&mut meshes);
            state.water = water;
        }
        if state.stock != m.pond_fish {
            // A birth or release should never move another fish off the hook.
            let old = std::mem::take(&mut state.stock);
            let changed = |slot:i32| {
                if slot < 256 { return false; }
                let i = (slot/256-1) as usize;
                old.get(i) != m.pond_fish.get(i)
            };
            state.groups.retain(|group| {
                if let Some(f) = group.fish.first().filter(|f| changed(f.catch.key[2])) {
                    c.entity(f.body).try_despawn();
                    return false;
                }
                true
            });
            state.eels.retain(|eel| {
                if !changed(eel.key[2]) { return true; }
                c.entity(eel.entity).try_despawn();
                false
            });
            let mut eels = Vec::new();
            for (p,h,catch) in population::living(m).filter(|(_,_,c)| changed(c.key[2])) {
                if catch.is_eel() {
                    eels.push((p,h,catch));
                } else {
                    let species = [FISH,PERCH,KOI].iter().position(|id| *id == catch.item).unwrap();
                    state.groups.push(spawn(&mut c, &kit, m, p,h,species,Some(catch)));
                }
            }
            state.eels.extend(eel::spawn_at(&mut c,m,eels.into_iter(),&kit.eel,&mut meshes));
            state.stock.clone_from(&m.pond_fish);
        }
    }
    if !town.editor_only && !town.weather_paused && town.map.colony.speed > 0
        && state.river.transport(&mut town.map, time.delta_secs().min(0.1), &state.bridges) {
        edit.dirty = true;
    }
    let m = &town.map;
    let player = edit.player.as_ref();
    let splash = player.and_then(|p| entry(m, p.position, state.descending));
    state.descending = splash.is_none() && player.is_some_and(|p| p.air > 0.05 && p.rise < 0.);
    if let Some(point) = splash
        && std::env::args().any(|v| v == "--test-town")
    {
        let count = state
            .groups
            .iter()
            .flat_map(|s| &s.fish)
            .filter(|f| point.distance_squared(f.pos) < 10.24)
            .count();
        eprintln!("Water entry at {point:?}, scattering {count} fish");
    }
    let dt = time.delta_secs().min(0.05);
    state.clock += dt;
    let now = state.clock;
    state
        .river
        .animate(m, dt, player.map(|p| p.position), &mut transforms, &mut targets, &mut perched);
    for f in &mut state.floats {
        let cell = f.home.xz().floor().as_ivec2();
        let nature = crate::town_fauna::creatures::aquatic_traits(m,[cell.x,cell.y,5]);
        let near = player.is_some_and(|p| p.position.distance_squared(f.home) < 2.25*nature.alarm_range_squared());
        f.animate(now, dt, near, &mut transforms);
        if matches!(f.kind, Kind::Turtle) && let Ok(mut tr) = transforms.get_mut(f.root) {
            tr.scale = Vec3::splat(crate::town_fauna::creatures::aquatic(m, [cell.x,cell.y,5]).map_or(1., |l| l.scale()));
        }
    }
    let lure = player.and_then(|p| p.lure_motion());
    // Stage the original swimmer underwater while the airborne model is visible.
    let returning = player.and_then(|p| {
        let (fish,from,_,_) = p.landing()?;
        let (at,elapsed) = p.release_toss()?;
        (elapsed < 0.85).then_some((fish,at.xz(),(at-from).xz().normalize_or(Vec2::Y)))
    });
    let mut swimmers = Vec::new();
    if !town.editor_only && !town.weather_paused && m.colony.speed > 0 && !state.eels.is_empty() {
        for (index, object) in m.objects.iter().enumerate() {
            let Some(person) = &object.person else { continue };
            let at = person.position.xz().floor().as_ivec2();
            if !m.inside(at) || object.dead() { continue; }
            let tile = m.tile(at.x, at.y);
            if tile.kind == "Water" && person.position.y <= tile.height as f32 * 0.25
                && !state.bridges.iter().any(|(lo, hi)| at.cmpge(*lo).all() && at.cmple(*hi).all())
            {
                swimmers.push((index, person.position.xz(), tile.height));
            }
        }
    }
    let mut bites = Vec::new();
    for eel in &mut state.eels {
        if m.caught.contains(&eel.key) { continue; }
        if m.colony.speed > 0 && !town.weather_paused && !town.editor_only {
            eel.bite_delay = (eel.bite_delay - dt).max(0.);
        }
        let prey = swimmers.iter().copied()
            .filter(|&(_, at, level)| level == eel.level() && at.distance_squared(eel.pos()) <= 25.)
            .min_by(|a,b| a.1.distance_squared(eel.pos()).total_cmp(&b.1.distance_squared(eel.pos())));
        let motion=player.and_then(|p|movement(p.position,p.speed,p.air,p.swim,eel.level()));
        let nature=crate::town_fauna::creatures::aquatic_traits(m,eel.key);
        let scare=threat(eel.pos(),0.,splash,motion.map(|(at,r)|(at,r*nature.alarm_range_squared())));
        if let Ok(mut tr)=transforms.get_mut(eel.entity){
            if let Some((_,at,dir)) = returning.filter(|(c,_,_)| c.key == eel.key) {
                eel.return_at(at,dir,&mut tr);
                continue;
            }
            let hunting = prey.filter(|_| !lure.is_some_and(|(fish, _, _)| fish.key == eel.key));
            eel.update(m,&kit.eel,now,dt,hunting.map(|(_, at, _)| at),scare,lure,&mut meshes,&mut tr);
            if let Some((index, at, _)) = hunting
                && eel.bite_delay == 0. && eel.pos().distance_squared(at) <= 1.21
            {
                bites.push(index);
                eel.bite_delay = 1.5;
            }
            if let Some(stats) = eel.refresh_growth(m, &mut tr) { c.entity(eel.entity).insert(stats); }
        }
    }
    for school in &mut state.groups {
        let motion =
            player.and_then(|p| movement(p.position, p.speed, p.air, p.swim, school.level));
        let theta = school.phase + now * 0.53;
        let forward = Vec2::from_angle(theta);
        let target = school.home + vec2(1.37 * theta.sin(), -1.2 * theta.cos());
        let mut positions = [(Vec2::ZERO, 0.); 5];
        for (dst, f) in positions.iter_mut().zip(&school.fish) {
            *dst = (f.pos, f.radius);
        }
        let count = school.fish.len();
        for (i, f) in school.fish.iter_mut().enumerate() {
            if let Some((_,at,dir)) = returning.filter(|(c,_,_)| *c == f.catch) {
                f.pos = at;
                f.escape = dir;
                f.alarm = 1.;
                f.velocity = dir * 2.85;
                if let Ok(mut tr) = transforms.get_mut(f.body) {
                    tr.translation = vec3(at.x,school.level as f32 * 0.25 - 0.22,at.y);
                    tr.rotation = Quat::from_rotation_y(dir.x.atan2(dir.y));
                }
                continue;
            }
            let nature = crate::town_fauna::creatures::aquatic_traits(m,f.catch.key);
            let motion = motion.map(|(at,r)| (at,r*nature.alarm_range_squared()));
            let angling = lure.filter(|(catch, _, _)| *catch == f.catch);
            if angling.is_some() {
                f.alarm = 0.;
            } else if let Some(at) = threat(f.pos, f.alarm, splash, motion) {
                let delta = f.pos - at;
                let away = delta.normalize_or(Vec2::from_angle(f.beat));
                f.escape = Vec2::from_angle((i as f32 - 1.5) * 0.39).rotate(away);
                f.alarm = 1.;
            }
            let mut spacing = Vec2::ZERO;
            for &(other, radius) in &positions[..count] {
                let delta = f.pos - other;
                spacing += delta.normalize_or_zero() * (f.radius + radius - 0.05 - delta.length()).max(0.) * 4.;
            }
            let slot = forward.perp() * ((i as f32 - 0.5 * (count - 1) as f32) * 0.39)
                - forward * if i % 2 == 0 { 0.3 } else { 0. };
            let spacing = spacing * if nature.aggressive() {1.6} else if nature.friendly() {0.8} else {1.};
            let mut cruise = forward * 0.6 + (target + slot - f.pos) * 1.04 + spacing;
            if nature.curious() && let Some(p)=player {
                let toward = p.position.xz()-f.pos;
                if (1.5..16.).contains(&toward.length_squared()) { cruise += toward*0.65; }
            }
            let cruise = cruise.clamp_length_max(1.12);
            let desired = if let Some((catch, target, hooked)) = angling {
                let target = if hooked {
                    target.xz()
                } else {
                    catch.approach(m, f.pos, target.xz(), school.level).unwrap_or(f.pos)
                };
                lure_velocity(f.pos, target, hooked)
            } else {
                let speed = if crate::town_fauna::creatures::aquatic_sleep(m,f.catch.key) {0.04} else {1.};
                (cruise*speed).lerp(f.escape * 2.85, f.alarm)
            };
            f.velocity = f
                .velocity
                .lerp(desired, 1. - (-dt * (if angling.is_some() { 12. } else { 5. + 18. * f.alarm })).exp());
            let mut next = f.pos + f.velocity * dt;
            if !room(m, next, school.level, f.radius) {
                // Slide along a bank rather than tunnelling through a narrow peninsula.
                if room(m, vec2(next.x, f.pos.y), school.level, f.radius) {
                    next.y = f.pos.y;
                    f.velocity.y = 0.;
                } else if room(m, vec2(f.pos.x, next.y), school.level, f.radius) {
                    next.x = f.pos.x;
                    f.velocity.x = 0.;
                } else {
                    next = f.pos;
                    f.velocity = if angling.is_some() { Vec2::ZERO } else { -f.velocity };
                }
                f.escape = f.escape.perp();
                f.alarm *= 0.81;
            }
            f.pos = next;
            f.beat += dt * (7. + 8. * f.velocity.length());
            if let Ok(mut tr) = transforms.get_mut(f.body) {
                let stats = f.catch.stats_at(m);
                if stats != f.stats {
                    f.stats = stats;
                    tr.scale = Vec3::splat(f.catch.scale_for(stats));
                    c.entity(f.body).insert(stats);
                }
                tr.translation = vec3(
                    f.pos.x,
                    school.level as f32 * 0.25 - 0.22 - 0.30 * (f.stats.length_cm as f32 * 0.0058 - 0.24).max(0.)
                        - 0.019 * i as f32 - 0.04 * f.alarm
                        + 0.012 * (now * 2. + i as f32).sin()
                        + if angling.is_some() { 0.075 } else { 0. },
                    f.pos.y,
                );
                if f.velocity.length_squared() > 0.001 {
                    let yaw = f.velocity.x.atan2(f.velocity.y) + 0.08 * f.beat.sin();
                    tr.rotation = tr.rotation.slerp(
                        Quat::from_rotation_y(yaw),
                        1. - (-dt * (11. + 16. * f.alarm)).exp(),
                    );
                }
            }
            if let Ok(mut tr) = transforms.get_mut(f.tail) {
                tr.rotation = Quat::from_rotation_y((0.36 + 0.28 * f.alarm) * (f.beat - 0.8).sin());
            }
            f.alarm = (f.alarm - dt * 0.89).max(0.);
        }
    }
    for index in bites {
        use crate::town_health::{self, Bone, Injury};
        let victim = &mut town.map.objects[index];
        let bone = Bone { key: town_health::key(victim), part: 0 };
        town_health::hit(victim, bone, Vec3::ZERO, 15., Injury::Bite);
        edit.dirty = true;
    }
}

// Accelerate toward the desired point. Near the bait, slow down instead
// of overshooting it. The swim systems still enforce their own clearance.
pub(crate) fn lure_velocity(from: Vec2, target: Vec2, hooked: bool) -> Vec2 {
    ((target - from) * if hooked { 5.5 } else { 3.4 })
        .clamp_length_max(if hooked { 3.25 } else { 2. })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bank_reach_stops_at_first_water_and_accounts_for_body_size() {
        let mut m = Map::blank(24);
        for z in [0,1,3,4,5] { m.cell(ivec2(0,z)).kind = "Water".into(); }
        let fish = Catch { key: [0,0,0], item: PERCH };
        let angler = vec2(0.5,-1.5);
        let reach = fish.bank_reach(&m,angler,vec2(0.5,4.));
        assert!((reach - (1.5 + fish.radius() + 0.08)).abs() < 0.001);
        assert!(reach < 2.5);
        assert_eq!(fish.bank_reach(&m,vec2(0.5,-3.),vec2(0.5,1.)),0.);
        let diagonal = vec2(-1.,-1.);
        let d = fish.bank_reach(&m,diagonal,vec2(0.5,0.5));
        assert!((d - (1. + fish.radius()) * 2f32.sqrt() - 0.08).abs() < 0.001);
    }
    #[test]
    fn bait_at_bank_is_reachable_but_bait_across_land_is_not() {
        let mut m = Map::blank(24);
        for x in -3..=3 {
            for z in -3..=3 {
                if x != 1 {
                    let tile = m.cell(ivec2(x, z));
                    tile.kind = "Water".into();
                    tile.depth = 6;
                }
            }
        }
        let fish = Catch { key: [0,0,0], item: PERCH };
        let from = vec3(-1.5, -0.28, 0.5);
        let edge = vec3(0.98, 0., 0.5);
        let target = fish.approach(&m, from.xz(), edge.xz(), 0).unwrap();
        assert!(fish.water_lane(&m, from, edge));
        assert!(clearance(&m, target, 0));
        assert!(target.distance(edge.xz()) <= fish.bite_radius());
        assert!(!fish.water_lane(&m, from, vec3(2.5, 0., 0.5)));
        assert!(lure_velocity(from.xz(), target, false).dot(target - from.xz()) > 0.);
        assert!(lure_velocity(from.xz(), target, true).length() > 2.);
    }

    #[test]
    fn surface_life_respects_bridges_spacing_and_population_budget() {
        let water: Vec<_> = (0..24)
            .flat_map(|x| (0..24).map(move |y| (ivec2(x, y), x / 12)))
            .collect();
        let bridge = [(ivec2(0, 0), ivec2(6, 23))];
        let sites = surface_sites(&water, &bridge);
        assert_eq!(sites, surface_sites(&water, &bridge));
        assert_eq!(sites.len(), 41);
        for (i, &(p, h, _)) in sites.iter().enumerate() {
            assert!(p.x > 6 && h == p.x / 12);
            assert!(
                sites[..i]
                    .iter()
                    .all(|(q, _, _)| (p - *q).length_squared() >= 4)
            );
        }
        assert!(surface_sites(&water[..1], &bridge).is_empty());
    }
    #[test]
    fn nearby_motion_scares_fish_between_bursts() {
        let walk = movement(vec3(0., 0.5, 0.), 1., 0., 0., 0);
        let swim = movement(vec3(0., -1.02, 0.), 0.6, 0., 1., 0);
        let near = vec2(1.5, 0.);
        assert_eq!(threat(near, 0., None, walk), Some(Vec2::ZERO));
        assert_eq!(threat(Vec2::X * 2.2, 0., None, swim), Some(Vec2::ZERO));
        assert_eq!(threat(Vec2::X * 2.2, 0., None, walk), None);
        assert_eq!(threat(Vec2::X * 3., 0., None, swim), None);
        assert_eq!(threat(near, 0.5, None, swim), None);
        assert_eq!(threat(near, 0.5, Some(Vec2::X), swim), Some(Vec2::X));
        assert!(movement(Vec3::ZERO, 0., 0., 1., 0).is_none());
        assert!(movement(Vec3::ZERO, 1., 0.2, 0., 0).is_none());
        assert!(movement(Vec3::ZERO, 1., 0., 0., 8).is_none());
    }

    #[test]
    fn shoal_uses_connected_water_and_detects_entry() {
        let mut m = Map::blank(16);
        m.cell(IVec2::ZERO).kind = "Water".into();
        assert!(sites(&m, &[(IVec2::ZERO, 0)]).is_empty());
        m.cell(IVec2::X).kind = "Water".into();
        assert_eq!(sites(&m, &[(IVec2::ZERO, 0), (IVec2::X, 0)]).len(), 1);
        assert!(clearance(&m, vec2(1., 0.5), 0));
        assert!(!clearance(&m, vec2(1., 0.1), 0));
        assert!(entry(&m, vec3(0.5, 0.4, 0.5), true).is_none());
        assert!(entry(&m, vec3(0.5, 0., 0.5), false).is_none());
        assert!(entry(&m, vec3(0.5, 0., 0.5), true).is_some());
    }
}

pub(crate) fn placed_eel(m:&Map,o:&crate::town::Object)->bool{
    o.kind==crate::town_fauna::EEL && o.group==0 && o.level==0 && !o.decor && m.inside(o.pos()) &&
    eel::clear(m,o.pos().as_vec2()+Vec2::splat(0.5),m.tile(o.x,o.z).height) && !river::occupied(m,o.pos(),m.tile(o.x,o.z).height)
}

pub(crate) fn restock(m:&mut Map,p:IVec2){m.caught.retain(|k|*k!=[p.x,p.y,eel::SLOT]);}
