//! Flight is a movement mode on a saved animal. Only the mesh rig is transient.
use super::{Landscape, Map, Piece, Town, TownRoot, natural_scale, placement_y, scatter};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[path = "birds/foraging.rs"]
mod foraging;
#[path = "birds/nesting.rs"]
pub(crate) mod nesting;

const SCALE: f32 = 0.74;
const TREES: [&str; 5] = ["Tree", "Apple tree", "Maple", "Fir", "Pine"];

#[derive(Default)]
pub(super) struct Flock {
    key: Option<(u8, Option<u32>, i32, u64)>,
    revision: Option<u64>,
    clock: f64,
    last_gust: i32,
    next_branch: f32,
    perches: Vec<Vec3>,
    nests: nesting::Display,
    rigs: std::collections::HashMap<u32, Rig>,
}

struct Rig {
    root: Entity,
    joints: [Entity; 5],
    twig: Entity,
    food: Entity,
    seeds: Entity,
    lining: Entity,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Flight {
    pub(crate) id: u32,
    #[serde(with = "crate::town_fauna::vector")]
    from: Vec3,
    #[serde(with = "crate::town_fauna::vector")]
    to: Vec3,
    perch: bool,
    #[serde(default)]
    ground: bool,
    taking_off: bool,
    yaw: f32,
    elapsed: f32,
    duration: f32,
    rest: f32,
    phase: f32,
    seed: u32,
    #[serde(default)]
    last_tree: Option<[f32; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    nest: Option<nesting::Nest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fledge: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cargo: Option<foraging::Cargo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    foraging: Option<foraging::Source>,
}

// Only roll a new sequence when populating a map. Saved flights own their RNG state.
fn roll(seed: &mut u32) -> f32 {
    *seed = scatter(*seed as i32, 17);
    (*seed >> 8) as f32 / 16777216.
}

fn nearby(map: &Map, pos: Vec3, seed: &mut u32) -> Vec3 {
    let angle = TAU * roll(seed);
    let distance = 6. + 15. * roll(seed);
    let bound = (map.size as f32 * 0.5 - 1.6).max(0.);
    let center = map.world_center.as_vec2().extend(0.).xzy();
    let p = (pos + vec3(angle.cos(), 0., angle.sin()) * distance)
        .clamp(center - Vec3::splat(bound), center + Vec3::splat(bound));
    p.with_y(map.tile(p.x.floor() as i32, p.z.floor() as i32).height as f32 * 0.25 + 5.5)
}

impl Rig {
    fn spawn(
        c: &mut Commands,
        parts: &[Piece],
        o: &crate::town::Object,
        kit: &crate::town_fish::Kit,
        plumage: &Handle<StandardMaterial>,
    ) -> Self {
        let root = c
            .spawn((
                super::CreatureRoot(crate::town_health::key(o), 0.32),
                TownRoot,
                Transform::from_translation(o.hop.as_ref().unwrap().position)
                    .with_scale(Vec3::splat(SCALE)),
                Visibility::Hidden,
            ))
            .id();
        let joints = std::array::from_fn(|_| {
            c.spawn((ChildOf(root), Transform::IDENTITY, Visibility::Inherited))
                .id()
        });
        for (part, p) in parts.iter().enumerate() {
            let parent = match p.name.split('_').nth(1) {
                Some("wingL") => joints[0],
                Some("tipL") => joints[1],
                Some("wingR") => joints[2],
                Some("tipR") => joints[3],
                Some("head") => joints[4],
                _ => root,
            };
            let e = p.place(c, parent, Vec3::ZERO);
            if matches!(p.name.split('_').nth(1),Some("wingL"|"wingR")) {
                c.entity(e).insert(MeshMaterial3d(plumage.clone()));
            }
            let bone = crate::town_health::Bone {
                key: crate::town_health::key(o),
                part,
            };
            c.entity(e)
                .insert((bone, crate::hit::TownSurface::Actor(bone, e)));
        }
        // The head joint rotates around its hinge in body space.
        let twig = c
            .spawn((
                ChildOf(joints[4]),
                Visibility::Hidden,
                Transform::from_xyz(0., 0.066, 0.418)
                    .with_rotation(Quat::from_rotation_y(FRAC_PI_2))
                    .with_scale(Vec3::splat(0.58)),
            ))
            .id();
        for piece in &kit.river[2] {
            piece.place(c, twig, Vec3::ZERO);
        }
        let food = c
            .spawn((
                ChildOf(joints[4]),
                Visibility::Hidden,
                Transform::from_xyz(0., 0.066, 0.426).with_scale(Vec3::splat(0.083)),
                Mesh3d(kit.egg.0.clone()),
                MeshMaterial3d(kit.egg.1.clone()),
            ))
            .id();
        let seeds = c
            .spawn((
                ChildOf(joints[4]),
                Visibility::Hidden,
                Transform::from_xyz(0., 0.072, 0.426).with_scale(vec3(0.06, 0.04, 0.092)),
                Mesh3d(kit.egg.0.clone()),
                MeshMaterial3d(kit.egg.1.clone()),
            ))
            .id();
        let lining = c
            .spawn((
                ChildOf(joints[4]),
                Visibility::Hidden,
                Transform::from_xyz(0., 0.066, 0.43).with_scale(Vec3::splat(0.42)),
            ))
            .id();
        if let Some(leaf) = kit.surface[1].first() {
            leaf.place(c, lining, Vec3::ZERO);
        }
        Self {
            root,
            joints,
            twig,
            food,
            seeds,
            lining,
        }
    }
}

impl Flight {
    fn settled(id: u32, start: Vec3, mut seed: u32, wait: f32) -> Self {
        Self {
            id,
            from: start,
            to: start,
            perch: true,
            ground: true,
            taking_off: false,
            yaw: TAU * roll(&mut seed),
            elapsed: 1.,
            duration: 0.,
            rest: 1. + wait,
            phase: roll(&mut seed) * 100.,
            seed,
            last_tree: None,
            nest: None,
            fledge: None,
            cargo: None,
            foraging: None,
        }
    }

    fn depart(
        &mut self,
        map: &Map,
        trees: &[Vec3],
        indices: &[usize],
        personality: crate::town_fauna::traits::Personality,
        people: &[Vec3],
    ) {
        let pos = self.position();
        let free = |p: Vec3| {
            !indices.iter().any(|&i| {
                map.objects[i]
                    .flight
                    .as_ref()
                    .is_some_and(|f| f.to.distance_squared(p) < 2.25)
            })
        };
        self.foraging = None;
        let trip = if self.cargo.is_none() {
            self.build_trip(map).or_else(|| {
                if roll(&mut self.seed) > 0.56 {
                    return None;
                }
                let (at, source) = self.forage_trip(map, pos, free)?;
                self.foraging = Some(source);
                Some((at, true))
            })
        } else {
            None
        };
        if let Some((at, ground)) = trip {
            self.from = pos;
            self.to = at;
            self.ground = ground;
            self.perch = true;
            self.taking_off = true;
            self.elapsed = 0.;
            self.duration = (pos.distance(at) / 5.1).max(1.2);
            self.rest = if ground { 1.4 } else { 3. };
            return;
        }
        let mut target = self
            .nest
            .as_ref()
            .map(|n| Vec3::from_array(n.crown))
            .filter(|&at| pos.distance_squared(at) > 0.01);
        let preference = personality
            .steer(map, "Bird", pos, people)
            .map(|d| d.normalize_or_zero());
        // Prefer open ground. Pick uniformly among nearby crowns, skipping the last one.
        if target.is_none() && self.ground && roll(&mut self.seed) < 0.25 {
            let mut count = 0;
            for &p in trees {
                if !(25. ..=625.).contains(&p.xz().distance_squared(pos.xz()))
                    || self.last_tree == Some(p.to_array())
                    || !free(p)
                {
                    continue;
                }
                count += 1;
                if roll(&mut self.seed) * (count as f32) < 1. {
                    target = Some(p);
                }
            }
        }
        self.ground = target.is_none();
        if let Some(p) = target {
            self.last_tree = Some(p.to_array());
        } else {
            for attempt in 0..20 {
                let p = nearby(map, pos, &mut self.seed);
                if attempt < 9
                    && preference.is_some_and(|d| d.dot((p - pos).xz().normalize_or_zero()) < 0.55)
                {
                    continue;
                }
                if attempt < 12
                    && personality.shy()
                    && people
                        .iter()
                        .any(|person| person.xz().distance_squared(p.xz()) < 30.)
                {
                    continue;
                }
                if p.xz().distance_squared(pos.xz()) >= 16.
                    && let Some(at) = ground_roost(map, p)
                    && free(at)
                {
                    target = Some(at);
                    break;
                }
            }
        }
        self.taking_off = self.perch && self.elapsed >= self.duration;
        self.from = pos;
        self.perch = target.is_some();
        // Water or a dense settlement can leave no safe landing site.
        self.to = target.unwrap_or_else(|| nearby(map, pos, &mut self.seed));
        self.elapsed = 0.;
        self.duration = (pos.distance(self.to) / (4.6 + roll(&mut self.seed) * 1.6)).max(1.7);
        self.rest = if self.perch {
            18. + 24. * roll(&mut self.seed)
        } else {
            0.
        };
    }

    fn position(&self) -> Vec3 {
        if self.elapsed >= self.duration {
            return self.to;
        }
        let u = self.elapsed / self.duration;
        let t = u * u * (3. - 2. * u);
        let arc = (PI * u).sin();
        let side = (self.to - self.from).cross(Vec3::Y).normalize_or_zero();
        self.from.lerp(self.to, t)
            + (Vec3::Y * (2.2 + 0.6 * self.duration.min(4.)) + side * 1.4) * arc
    }

    fn heading(&self, u: f32) -> f32 {
        let d = self.to - self.from;
        d.x.atan2(d.z) + 0.32 * (PI * u).cos()
    }

    fn pose(
        &mut self,
        rig: &Rig,
        asleep: bool,
        size: f32,
        pos: Vec3,
        dt: f32,
        transforms: &mut Query<&mut Transform>,
    ) {
        let u = (self.elapsed / self.duration.max(0.001)).min(1.);
        let fold = if self.perch {
            ((self.elapsed - self.duration + 0.08) / 0.32).clamp(0., 1.)
        } else {
            0.
        };
        if self.duration > 0. {
            let turn = (self.heading(u) - self.yaw + PI).rem_euclid(TAU) - PI;
            self.yaw += turn.clamp(-7. * dt, 7. * dt);
        }
        let pitch = -0.21 * (PI * u).cos() * (1. - fold) - 0.12 * fold;
        *transforms.get_mut(rig.root).unwrap() =
            Transform::from_translation(pos + Vec3::Y * (0.15 * SCALE * (size - 1.) * fold))
                .with_rotation(Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(pitch))
                .with_scale(Vec3::splat(SCALE * size));
        let flap = self.phase * TAU * 4.3;
        let tucked = if self.taking_off {
            (1. - self.elapsed / 0.2).max(fold)
        } else {
            fold
        };
        for (i, s) in [(0, 1.), (2, -1.)] {
            let shoulder = vec3(0.125 * s, 0.04, 0.);
            let rotation = Quat::from_rotation_y(s * 1.42 * tucked)
                * Quat::from_rotation_z(
                    s * ((1. - tucked) * (0.18 + 0.74 * flap.sin()) - 0.16 * tucked),
                );
            let wing = hinge(shoulder, rotation);
            let tip = hinge(
                vec3(0.49 * s, 0.04, 0.),
                Quat::from_rotation_z(s * 0.36 * (flap - 0.9).sin() * (1. - tucked)),
            );
            *transforms.get_mut(rig.joints[i]).unwrap() = wing;
            *transforms.get_mut(rig.joints[i + 1]).unwrap() = wing.mul_transform(tip);
        }
        *transforms.get_mut(rig.joints[4]).unwrap() = hinge(
            vec3(0., 0.05, 0.16),
            if asleep {
                Quat::from_rotation_y(1.1) * Quat::from_rotation_x(0.65)
            } else {
                Quat::from_rotation_y(0.58 * fold * (self.phase * 2.4).sin())
            },
        );
    }
}

fn hinge(at: Vec3, rotation: Quat) -> Transform {
    Transform::from_translation(at - rotation * at).with_rotation(rotation)
}

#[cfg(test)]
#[test]
fn save_keeps_flight_and_never_reseeds_hunted_birds() {
    let mut map = Map::blank(32);
    seed(&mut map);
    assert_eq!(map.objects.len(), 6);
    let flights: Vec<_> = map
        .objects
        .iter()
        .map(|o| o.flight.as_ref().unwrap())
        .collect();
    assert!(
        flights
            .iter()
            .all(|f| f.perch && f.ground && f.elapsed < f.rest)
    );
    assert!(flights.windows(2).all(|pair| pair[0].rest < pair[1].rest));
    assert!(flights.iter().all(|f| {
        flights
            .iter()
            .filter(|g| g.to.distance_squared(f.to) < 9.)
            .count()
            == 1
    }));
    map.objects.remove(1);
    let mut saved: Map = serde_json::from_str(&serde_json::to_string(&map).unwrap()).unwrap();
    seed(&mut saved);
    assert_eq!(saved.objects.len(), 5);
    assert_eq!(saved.objects[1].flight, map.objects[1].flight);
}

#[test]
fn birds_enter_from_outside_while_flock_is_alive() {
    let mut map = Map::blank(32);
    map.colony.fauna.birds_seeded = true;
    seed(&mut map);
    assert_eq!(map.objects.len(), 3);
    let first = map.objects[0].flight.as_ref().unwrap();
    assert!(first.from.xz().abs().max_element() > 16.);
    assert!(map.inside(first.to.xz().floor().as_ivec2()));
    seed(&mut map);
    assert_eq!(map.objects.len(), 3);
    map.colony.fish_growth_days += 1.;
    seed(&mut map);
    assert!(map.objects.len() > 3);
}

fn ground_roost(map: &Map, pos: Vec3) -> Option<Vec3> {
    let (surface, _) = crate::town_fauna::footing(map, pos, None)?;
    Some(surface + Vec3::Y * (0.15 * SCALE))
}

fn seed(map: &mut Map) {
    let day = map.colony.fish_growth_days;
    let established = map.colony.fauna.birds_seeded;
    if established
        && map
            .colony
            .fauna
            .bird_return_day
            .is_some_and(|until| day < until)
    {
        return;
    }
    let live = map
        .objects
        .iter()
        .filter(|o| o.kind == "Bird" && crate::town_fauna::creature(o))
        .count();
    let ticket = scatter((day * 1000.) as i32, map.seed.unwrap_or_default() as i32);
    map.colony.fauna.birds_seeded = true;
    map.colony.fauna.bird_return_day = Some(day + 0.28 + f64::from(ticket % 240) * 0.001);
    if live >= 12 || (!established && live > 0) {
        return;
    }
    let last_id = map
        .objects
        .iter()
        .filter_map(|o| o.flight.as_ref().map(|f| f.id))
        .max()
        .unwrap_or(0);
    use std::hash::BuildHasher;
    let salt = std::hash::RandomState::new().hash_one(map.seed) as u32;
    let count = if established {
        (if live == 0 {
            3
        } else {
            1 + (ticket as usize % 2)
        })
        .min(12 - live)
    } else {
        (map.size / 10).clamp(6, 8) as usize
    };
    let columns = (count as f32).sqrt().ceil() as usize;
    let rows = count.div_ceil(columns);
    let mut patches: Vec<_> = (0..rows * columns).collect();
    let mut shuffle = salt;
    for i in (1..patches.len()).rev() {
        patches.swap(i, (roll(&mut shuffle) * (i + 1) as f32) as usize);
    }
    for i in 0..count {
        let mut rng = scatter(salt as i32, i as i32);
        let wait = 3. + 30. * (i as f32 + roll(&mut rng)) / count as f32;
        let mut start = Vec3::ZERO;
        let mut landed = false;
        // Spread starts across the whole map. Search other patches if this one is flooded.
        for n in 0..32 {
            let patch = if n < 10 {
                patches[i]
            } else {
                (roll(&mut rng) * (rows * columns) as f32) as usize
            };
            let x = ((patch % columns) as f32 + 0.15 + 0.7 * roll(&mut rng)) / columns as f32;
            let z = ((patch / columns) as f32 + 0.15 + 0.7 * roll(&mut rng)) / rows as f32;
            start = vec3(x - 0.5, 0., z - 0.5) * (map.size - 2).max(1) as f32;
            if let Some(p) = ground_roost(map, start)
                && !map
                    .objects
                    .iter()
                    .filter_map(|o| o.flight.as_ref())
                    .any(|f| f.to.distance_squared(p) < 9.)
            {
                start = p;
                landed = true;
                break;
            }
        }
        let mut flight = Flight::settled(last_id + i as u32 + 1, start, rng, wait);
        if !landed {
            flight.from = nearby(map, start, &mut flight.seed);
            flight.to = nearby(map, flight.from, &mut flight.seed);
            flight.perch = false;
            flight.rest = 0.;
            flight.duration = 2. + 3. * roll(&mut flight.seed);
            flight.elapsed = flight.duration * roll(&mut flight.seed);
        }
        if established {
            let edge = map.size as f32 * 0.5 + 3.;
            let along = (roll(&mut flight.seed) - 0.5) * map.size as f32 * 0.82;
            let altitude = flight.to.y + 3.2 + roll(&mut flight.seed) * 1.5;
            flight.from = map.world_center.as_vec2().extend(0.).xzy() + match ticket % 4 {
                0 => vec3(edge, altitude, along),
                1 => vec3(-edge, altitude, along),
                2 => vec3(along, altitude, edge),
                _ => vec3(along, altitude, -edge),
            };
            flight.elapsed = 0.;
            flight.duration = (flight.from.distance(flight.to) / 5.4).max(2.);
            flight.yaw = flight.heading(0.);
        }
        let tile = flight.position().xz().floor().as_ivec2().clamp(
            map.world_center + IVec2::splat(-map.size / 2),
            map.world_center + IVec2::splat((map.size - 1) / 2),
        );
        let mut o = crate::town::Object::at("Bird", tile.x, tile.y, 0);
        if established {
            o.animal_life = Some(Box::new(crate::town_fauna::creatures::Life::bird(
                tile,
                1.2 + 3. * roll(&mut flight.seed),
                (ticket as usize + i) % 2 == 0,
            )));
        }
        o.flight = Some(Box::new(flight));
        map.objects.push(o);
        map.colony.fauna.creature_revision += 1;
    }
}

pub(super) fn update(
    mut c: Commands,
    mut town: ResMut<Town>,
    mut edit: ResMut<crate::editor::Edit>,
    land: Res<Landscape>,
    mut flock: Local<Flock>,
    kit: Res<crate::town_fish::Kit>,
    mut transforms: Query<&mut Transform>,
    mut visibility: Query<&mut Visibility>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut bird_colors: Local<Option<[Handle<StandardMaterial>; 7]>>,
    mut cargo_materials: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    let flock = &mut *flock;
    let active = town.active && !town.editor_only && town.map.size > 0;
    let revision = town.revision;
    let now = town.weather_time;
    let strength = town.weather[0].clamp(0, 100) as f32 * 0.01;
    let shed = town.map.colony.speed > 0 && !town.weather_paused && town.map.view_floor.is_none();
    let map = &mut town.map;
    let key = active.then(|| (map.slot, map.seed, map.size, crate::vault::models()));
    if flock.key != key {
        for (_, rig) in flock.rigs.drain() {
            c.entity(rig.root).try_despawn();
        }
        flock.nests.clear(&mut c);
        *flock = Flock {
            key,
            clock: map.colony.fish_growth_days,
            ..default()
        };
    }
    if !active {
        return;
    }
    if !map.colony.fauna.birds_seeded || map.colony.fish_growth_days > flock.clock {
        seed(map);
    }
    let Some(parts) = land.models.get("bird") else {
        return;
    };
    let changed = flock.revision != Some(revision);
    if changed {
        flock.revision = Some(revision);
        flock.perches.clear();
        for o in &map.objects {
            if o.level != 0
                || o.group != 0
                || o.mine_floor.is_some()
                || crate::town_harvest::bush_size(o) < 1.
                || !TREES.contains(&o.kind.as_str())
            {
                continue;
            }
            let crown = land.crowns[&o.kind.to_ascii_lowercase()];
            let offset = Quat::from_rotation_y(o.yaw as f32 * FRAC_PI_2) * crown * natural_scale(o);
            let top = map
                .frame(o)
                .transform_point(o.center() + Vec3::Y * placement_y(map, o) + offset);
            flock.perches.push(top + Vec3::Y * (0.15 * SCALE));
        }
    }
    let mut branch_ready = shed
        && now >= flock.next_branch
        && map
            .drops
            .iter()
            .filter(|d| d.loot.item == crate::inventory::STICK)
            .count()
            < 64;
    let beat = (now * 0.6) as i32;
    if shed && beat != flock.last_gust && !flock.perches.is_empty() {
        flock.last_gust = beat;
        let gust = crate::breeze::velocity(now).length();
        let bits = scatter(beat, map.seed.unwrap_or_default() as i32);
        // A natural break can also occur in still weather. Favor trees in view.
        if branch_ready {
            let focus = edit.player.as_ref().map_or(edit.focus, |p| p.position);
            let mut close = flock.perches.clone();
            close.sort_by(|a, b| {
                a.xz()
                    .distance_squared(focus.xz())
                    .total_cmp(&b.xz().distance_squared(focus.xz()))
            });
            let crown = close[bits as usize % close.len().min(6)];
            super::shedding::release(&mut c, &kit, crown, bits, true);
            flock.next_branch = now + 12. + (bits % 10) as f32 - 4. * strength;
            branch_ready = false;
        }
        if gust > 1.02
            && strength > 0.
            && map
                .drops
                .iter()
                .filter(|d| d.loot.item == crate::inventory::LEAF)
                .count()
                < 90
        {
            for i in 0..(1 + (strength * 2.) as usize) {
                let seed = scatter(bits as i32, i as i32);
                let crown = flock.perches[seed as usize % flock.perches.len()];
                super::shedding::release(&mut c, &kit, crown, seed, false);
            }
        }
    }
    // Use the continuous simulation clock so pause, sleep and midnight work alike.
    let dt = ((map.colony.fish_growth_days - flock.clock) as f32 * crate::town_colony::DAY_SECONDS)
        .clamp(0., 0.4);
    flock.clock = map.colony.fish_growth_days;

    let indices: Vec<_> = map
        .objects
        .iter()
        .enumerate()
        .filter_map(|(i, o)| (o.kind == "Bird" && crate::town_fauna::creature(o)).then_some(i))
        .collect();
    flock.rigs.retain(|id, rig| {
        let keep = transforms.contains(rig.root)
            && indices
                .iter()
                .any(|&i| map.objects[i].flight.as_ref().is_some_and(|f| f.id == *id));
        if !keep {
            c.entity(rig.root).try_despawn();
        }
        keep
    });
    let mut next_id = flock
        .rigs
        .keys()
        .copied()
        .chain(
            map.objects
                .iter()
                .filter_map(|o| o.flight.as_ref().map(|f| f.id)),
        )
        .max()
        .unwrap_or_default();
    edit.dirty |= nesting::decay_abandoned(map, dt);
    nesting::advance(map, &indices, &flock.perches, &mut next_id, dt);
    let nest_owners: Vec<_> = map
        .objects
        .iter()
        .enumerate()
        .filter_map(|(i, o)| o.flight.as_ref()?.nest.as_ref().map(|_| i))
        .collect();
    flock
        .nests
        .sync(&mut c, map, &nest_owners, &kit, &mut visibility, &edit);
    let colors = bird_colors.get_or_insert_with(|| {
        [
            [0.64, 0.20, 0.08],
            [0.68, 0.15, 0.17],
            [0.26, 0.30, 0.63],
            [0.32, 0.13, 0.38],
            // Wing coverts in Flight::species order. Preserve the original contrasting tips.
            [0.55, 0.30, 0.15],
            [0.40, 0.34, 0.28],
            [0.21, 0.43, 0.69],
        ]
        .map(|[r, g, b]| {
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: 0.86,
                ..default()
            })
        })
    });
    let people = crate::town_fauna::people(map);
    for &i in &indices {
        let mut b = map.objects[i].flight.take().unwrap_or_else(|| {
            next_id += 1;
            let start = map.objects[i]
                .center()
                .with_y(map.base(&map.objects[i]) + 0.15 * SCALE);
            let mut rng = scatter(next_id as i32, map.seed.unwrap_or_default() as i32);
            let wait = 4. + 18. * roll(&mut rng);
            Box::new(Flight::settled(next_id, start, rng, wait))
        });
        let lost = changed
            && b.perch
            && if b.ground {
                b.foraging != Some(foraging::Source::Feeder)
                    && ground_roost(map, b.to) != Some(b.to)
            } else {
                !flock.perches.contains(&b.to)
            };
        if dt > 0. && b.forage_landed(map) {
            edit.dirty = true;
        }
        let asleep = crate::town_fauna::sleeping(&map.objects[i]);
        let assigned = map.objects[i].animal_order.is_some_and(|mark| {
            map.objects.iter().any(|o| {
                o.person
                    .as_ref()
                    .is_some_and(|p| p.animal_order == Some(mark.id))
            })
        });
        let personality = crate::town_fauna::traits::of(&map.objects[i]);
        let nursing = b
            .fledge
            .is_some_and(|until| map.colony.fish_growth_days < until);
        if !nursing || lost {
            b.fledge = None;
        }
        let hold = b.perch && (asleep || assigned || nursing);
        let startled = personality.shy()
            && b.perch
            && b.ground
            && b.elapsed >= b.duration + 1. + (b.seed % 20) as f32 * 0.1
            && people.iter().any(|p| p.distance_squared(b.to) < 12.25);
        if lost || (dt > 0. && !hold && (startled || b.elapsed >= b.duration + b.rest)) {
            if shed && !lost && b.perch && !b.ground {
                let twig = branch_ready && b.seed % 7 == 0;
                if twig {
                    flock.next_branch = now + 18.;
                    branch_ready = false;
                }
                if twig
                    || map
                        .drops
                        .iter()
                        .filter(|d| d.loot.item == crate::inventory::LEAF)
                        .count()
                        < 90
                {
                    super::shedding::release(&mut c, &kit, b.to, b.seed, twig);
                }
            }
            b.depart(map, &flock.perches, &indices, personality, &people);
        }
        // Pause the remaining rest while asleep so the flock does not launch together at dawn.
        if !hold || b.elapsed < b.duration + 0.32 {
            b.elapsed += dt;
        }
        if dt > 0. && b.release_in_flight(map, &people, dt) {
            edit.dirty = true;
        }
        b.phase = (b.phase + dt).rem_euclid(100.);
        let pos = b.position() + b.perch_offset();
        let material = b.carried_material();
        let fruit = b.cargo.map(|c| c.food).and_then(|food| match food {
            crate::inventory::APPLE => Some(0),
            crate::inventory::BERRIES => Some(1),
            crate::inventory::BLUEBERRIES => Some(2),
            crate::inventory::BLACKBERRIES => Some(3),
            _ => None,
        });
        let has_seed = b.cargo.is_some_and(|c| c.food == c.seed);
        let tile = pos.xz().floor().as_ivec2().clamp(
            map.world_center + IVec2::splat(-map.size / 2),
            map.world_center + IVec2::splat((map.size - 1) / 2),
        );
        let o = &mut map.objects[i];
        o.x = tile.x;
        o.z = tile.y;
        let h = o.hop.get_or_insert_with(Default::default);
        h.position = pos;
        h.heading = b.yaw;
        h.air = !b.perch || b.elapsed < b.duration;
        h.phase = if h.air {
            (b.elapsed / b.duration).min(1.)
        } else {
            0.
        };
        h.hit = (h.hit - dt).max(0.);
        let visible =
            map.view_floor.is_none() && map.fog.live(pos) && edit.player.as_ref().is_none_or(|p| p.sees(pos, 0));
        let id = b.id;
        o.flight = Some(b);
        if let Some(rig) = flock.rigs.get_mut(&id) {
            for (entity, shown) in [
                (rig.food, fruit.is_some()),
                (
                    rig.seeds,
                    has_seed || material == Some(crate::inventory::FEATHERS),
                ),
                (rig.lining, material == Some(crate::inventory::LEAF)),
            ] {
                if let Ok(mut v) = visibility.get_mut(entity) {
                    *v = if shown {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                }
            }
            if let Some(index) = fruit
                && let Ok(mut material) = cargo_materials.get_mut(rig.food)
                && material.0 != colors[index]
            {
                material.0 = colors[index].clone();
            }
            *visibility.get_mut(rig.twig).unwrap() = if material == Some(crate::inventory::STICK) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            *visibility.get_mut(rig.root).unwrap() = if visible {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if visible {
                let size = crate::town_fauna::creatures::scale(o);
                o.flight
                    .as_mut()
                    .unwrap()
                    .pose(rig, asleep, size, pos, dt, &mut transforms);
            }
        } else {
            flock.rigs.insert(id, Rig::spawn(&mut c, parts, o, &kit, &colors[4+(id%3) as usize]));
        }
    }
}
