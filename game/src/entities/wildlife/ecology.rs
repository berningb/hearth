//! Saved forest litter in flight and spontaneous growth on unclaimed soil.
pub(crate) use crate::town_storage::{feed, feeder};
use crate::{
    editor::Edit,
    inventory::*,
    town::{Map, Object, Town, TownRoot},
    town_harvest as harvest,
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Forest {
    falling: Vec<Falling>,
    last: Option<i64>,
    #[serde(default)]
    buried: Vec<(IVec2, usize, i64)>,
    serial: u64,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Falling {
    serial: u64,
    at: Vec3,
    speed: f32,
    item: usize,
}
#[derive(Component)]
pub(crate) struct Overhead(u64, usize);

pub(crate) const SCARECROW_RADIUS: f32 = 8.;
pub(crate) fn protected(center: Vec2, at: Vec2) -> bool {
    center.distance_squared(at) <= SCARECROW_RADIUS * SCARECROW_RADIUS
}

pub(crate) fn scarecrow(o: &Object) -> bool {
    o.kind == "Scarecrow"
        && o.build_step.is_none()
        && !o.dead()
        && o.level == 0
        && o.group == 0
        && !o.decor
        && o.mine_floor.is_none()
}
pub(crate) fn scared(m: &Map, at: Vec3) -> bool {
    m.objects
        .iter()
        .any(|o| scarecrow(o) && protected(o.center().xz(), at.xz()))
}
pub(crate) fn windborne(id: usize) -> bool {
    id == LEAF || SEEDS.contains(&id)
}

pub(crate) fn sapling(seed: usize, at: IVec2) -> Option<Object> {
    match seed {
        HERB_SEED => {
            let mut herb = harvest::healwort_seedling(at);
            herb.wild_crop = true;
            Some(herb)
        }
        BERRY_SEED..=APPLE_SEED => Some(harvest::seedling(at, seed - BERRY_SEED)),
        ACORN | PINECONE => {
            // All hardwoods and pines use the same planted growth stages as orchard trees.
            let mut o = harvest::seedling(at, 3);
            o.kind = if seed == ACORN { "Tree" } else { "Pine" }.into();
            Some(o)
        }
        WHEAT_SEED | COTTON_SEED => {
            let mut o = Object::at(
                if seed == WHEAT_SEED {
                    "Grain"
                } else {
                    "Cotton"
                },
                at.x,
                at.y,
                0,
            );
            o.work_order = Some(0.02);
            o.tended = 2;
            o.wild_crop = true;
            Some(o)
        }
        _ => None,
    }
}
fn floor(m: &Map, p: Vec3) -> Option<f32> {
    let q = p.xz().floor().as_ivec2();
    if !m.inside(q) {
        return None;
    }
    let tile = m.tile(q.x, q.y);
    Some(tile.height as f32 * 0.25 + if tile.kind == "Water" { -0.095 } else { 0.025 })
}
fn land(m: &mut Map, mut pos: Vec3, item: usize) {
    let Some(y) = floor(m, pos) else { return };
    pos.y = y;
    if item == STICK {
        crate::town_fish::river::land_branch(m, pos);
    } else {
        harvest::product(m, pos, item, 1, 0);
    }
}
pub(crate) fn spill(m: &mut Map, pos: Vec3, item: usize) {
    let Some(y) = floor(m, pos) else { return };
    if pos.y <= y + 0.22 {
        land(m, pos, item);
        return;
    }
    m.ecology.serial = m.ecology.serial.wrapping_add(1);
    m.ecology.falling.push(Falling {
        serial: m.ecology.serial,
        at: pos,
        speed: 0.,
        item,
    });
}

pub(crate) fn near_seed(m: &Map, from: Vec3, r: f32) -> Option<usize> {
    m.drops
        .iter()
        .enumerate()
        .filter_map(|(k, d)| {
            if !SEEDS.contains(&d.loot.item) || !d.valid() || d.embedded.is_some() {
                return None;
            }
            let p = Vec3::from_array(d.at);
            let dist = p.distance_squared(from);
            let q = p.xz().floor().as_ivec2();
            let a = q.to_array();
            if dist > r * r
                || !m.inside(q)
                || m.tile(q.x, q.y).kind == "Water"
                || m.plan.zone_at(a).is_some()
                || m.plan.area_at(a).is_some()
                || m.plan.orders.iter().any(|o| o.at == a)
                || crate::settlement::forbidden(m, a)
                || crate::town_colony::claimed_drop(m, d)
            {
                return None;
            }
            Some((k, dist))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(k, _)| k)
}
pub(crate) fn bury(m: &mut Map, p: Vec3, seed: usize) -> bool {
    let q = p.xz().floor().as_ivec2();
    let a = q.to_array();
    if !m.inside(q)
        || !matches!(m.tile(q.x, q.y).kind.as_str(), "" | "Grass")
        || m.plan.area_at(a).is_some()
        || m.plan.zone_at(a).is_some()
        || crate::settlement::forbidden(m, a)
        || m.ecology.buried.iter().any(|x| x.0 == q)
    {
        return false;
    }
    m.ecology
        .buried
        .push((q, seed, (m.colony.fish_growth_days * 16.) as i64 + 5));
    true
}

fn sprout(m: &mut Map, i: usize) -> bool {
    let d = &m.drops[i];
    let p = Vec3::from_array(d.at);
    let cell = p.xz().floor().as_ivec2();
    let at = cell.to_array();
    if !m.inside(cell)
        || d.loot.qty != 1
        || d.embedded.is_some()
        || !d.valid()
        || m.plan.area_at(at).is_some()
        || m.plan.zone_at(at).is_some()
        || m.plan.orders.iter().any(|o| o.at == at)
        || crate::settlement::forbidden(m, at)
        || crate::town_colony::claimed_drop(m, d)
    {
        return false;
    }
    let soil = m.tile(cell.x, cell.y);
    if !matches!(soil.kind.as_str(), "" | "Grass") || (soil.height as f32 * 0.25 - p.y).abs() > 0.14
    {
        return false;
    }
    let Some(plant) = sapling(d.loot.item, cell) else {
        return false;
    };
    let tree = matches!(d.loot.item, APPLE_SEED | ACORN | PINECONE);
    if m.objects.iter().any(|o| {
        o.level == 0
            && o.mine_floor.is_none()
            && (m.intersects(o, &plant)
                || (tree
                    && matches!(
                        o.kind.as_str(),
                        "Tree" | "Pine" | "Fir" | "Maple" | "Apple tree"
                    )
                    && o.pos().distance_squared(cell) < 9))
    }) {
        return false;
    }
    m.drops.remove(i);
    m.objects.push(plant);
    true
}

// Sixteen settlement ticks per day. Never backfill a long pause or load.
fn scatter(m: &mut Map, rain: f32, temperature: i32) -> bool {
    let tick = (m.colony.fish_growth_days * 16.).floor() as i64;
    if m.ecology.last == Some(tick) {
        return false;
    }
    let first = m.ecology.last.is_none();
    // A small patch of each annual gives settlements without legacy crops a
    // source of starter seed. Growers still have to fetch each unit.
    if first
        && let Some(origin) = m
            .objects
            .iter()
            .find(|o| o.person.is_some() && !o.dead())
            .map(|o| o.pos())
    {
        for (id, dx) in [(WHEAT_SEED, 1), (COTTON_SEED, -1)] {
            if m.drops.iter().any(|d| d.loot.item == id) {
                continue;
            }
            let Some(q) = (1..=6)
                .flat_map(|r| (-r..=r).map(move |z| origin + ivec2(dx * r, z)))
                .find(|&q| {
                    m.inside(q)
                        && matches!(m.tile(q.x, q.y).kind.as_str(), "" | "Grass")
                        && m.plan.zone_at(q.to_array()).is_none()
                        && m.plan.area_at(q.to_array()).is_none()
                        && !crate::settlement::forbidden(m, q.to_array())
                        && !m.objects.iter().any(|o| o.level == 0 && o.contains(q))
                })
            else {
                continue;
            };
            let p = vec3(
                q.x as f32 + 0.5,
                m.tile(q.x, q.y).height as f32 * 0.25 + 0.025,
                q.y as f32 + 0.5,
            );
            harvest::product(m, p, id, 4, 0);
        }
    }
    m.ecology.last = Some(tick);
    let roll = crate::town_land::scatter(tick as i32, m.seed.unwrap_or_default() as i32);
    let mut changed = false;
    for i in (0..m.ecology.buried.len()).rev() {
        let (q, seed, due) = m.ecology.buried[i];
        if tick < due {
            continue;
        }
        m.ecology.buried.swap_remove(i);
        // The squirrel retrieves two caches in three. Forgotten seeds can root in place.
        if crate::town_land::scatter(q.x ^ due as i32, q.y) % 3 == 0 && m.inside(q) {
            land(m, vec3(q.x as f32 + 0.5, 0., q.y as f32 + 0.5), seed);
            if temperature > 0 {
                changed |= sprout(m, m.drops.len() - 1);
            }
        }
    }
    if !first && temperature > 0 {
        let chance = 4 + (rain * 13.) as u32;
        for i in (0..m.drops.len()).rev() {
            if SEEDS.contains(&m.drops[i].loot.item)
                && crate::town_land::scatter(i as i32, roll as i32) % 100 < chance
                && sprout(m, i)
            {
                changed = true;
                break;
            }
        }
    }
    if m.drops
        .iter()
        .filter(|d| SEEDS.contains(&d.loot.item))
        .count()
        >= 64
    {
        return changed;
    }
    // Scatter cones and acorns from mature trees, even in forests without birds.
    for (kind, item) in [("Pine", PINECONE), ("Tree", ACORN)] {
        let bits = crate::town_land::scatter(item as i32, roll as i32);
        if !first && bits % 4 != 0 {
            continue;
        }
        let mut source = None;
        let mut count = 0;
        for o in &m.objects {
            if o.kind != kind
                || o.level != 0
                || o.group != 0
                || o.decor
                || o.mine_floor.is_some()
                || harvest::bush_size(o) < 1.
                || o.harvest.as_ref().is_some_and(|s| s.fall > 0.)
            {
                continue;
            }
            count += 1;
            if crate::town_land::scatter(count, bits as i32) % count as u32 == 0 {
                source = Some(o.center());
            }
        }
        if let Some(pos) = source {
            let angle = bits as f32 * 0.00001;
            let mut pos = pos + vec3(angle.cos(), 0., angle.sin()) * 1.45;
            if let Some(y) = floor(m, pos) {
                pos.y = y + 2.5;
                spill(m, pos, item);
            }
        }
    }
    changed
}

pub(crate) fn update(
    mut town: ResMut<Town>,
    mut edit: ResMut<Edit>,
    menu: Res<crate::menu::Menu>,
    time: Res<Time>,
    mut c: Commands,
    models: Res<harvest::Models>,
    mut rendered: Query<(Entity, &Overhead, &mut Transform, &mut Visibility)>,
) {
    if !town.active || town.editor_only || menu.open {
        return;
    }
    let running = town.map.colony.speed > 0 && !town.weather_paused && !town.items_open;
    let dt = if running {
        time.delta_secs().min(0.08)
    } else {
        0.
    };
    let weather = town.weather;
    let wind = crate::breeze::velocity(town.weather_time)
        * (weather[0].clamp(0, 100) as f32 * 0.01).sqrt();
    let mut revision = false;
    let m = &mut town.map;
    if running {
        revision = scatter(m, crate::town_weather::precipitation(weather).0, weather[2]);
        for i in (0..m.ecology.falling.len()).rev() {
            let f = &mut m.ecology.falling[i];
            let light = matches!(f.item, FEATHERS | LEAF);
            f.speed = (f.speed + dt * 6.).min(if light { 0.9 } else { 4.1 });
            let step = wind * dt * if SEEDS.contains(&f.item) {0.} else if light { 1.45 } else { 0.45 };
            let mut pos = f.at + vec3(step.x, -f.speed * dt, step.y);
            if floor(m, pos).is_none() {
                pos = m.ecology.falling[i].at - Vec3::Y * dt * 3.;
            }
            if floor(m, pos).is_none_or(|y| pos.y <= y) {
                let f = m.ecology.falling.swap_remove(i);
                land(m, pos, f.item);
                revision |= f.item == STICK;
                edit.dirty = true;
            } else {
                m.ecology.falling[i].at = pos;
            }
        }
    }
    for (e, key, mut t, mut v) in &mut rendered {
        if let Some(f) = m
            .ecology
            .falling
            .iter()
            .find(|f| f.serial == key.0 && f.item == key.1)
        {
            t.translation = f.at;
            t.rotate_y(dt * if SEEDS.contains(&f.item) {3.+wind.length()*12.} else {3.});
            t.rotate_local_z(dt * 2.);
            *v = if m.view_floor.is_none() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        } else {
            c.entity(e).try_despawn();
        }
    }
    for f in &m.ecology.falling {
        if m.view_floor.is_some()
            || rendered
                .iter()
                .any(|(_, k, _, _)| k.0 == f.serial && k.1 == f.item)
        {
            continue;
        }
        let Some(parts) = crate::items::NAMES
            .get(f.item)
            .and_then(|name| models.preview(name))
        else {
            continue;
        };
        let e = c
            .spawn((
                TownRoot,
                Overhead(f.serial, f.item),
                Transform::from_translation(f.at),
                Visibility::Inherited,
            ))
            .id();
        for part in parts {
            part.place(&mut c, e, Vec3::ZERO);
        }
    }
    if revision {
        town.revision += 1;
        edit.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forest_preserves_falling_items_and_caches_across_save() {
        let mut map = Map::blank(32);
        spill(&mut map, vec3(1.5, 4., 1.5), ACORN);
        assert!(bury(&mut map, vec3(-1.5, 0., 0.5), PINECONE));
        assert!(!bury(&mut map, vec3(-1.5, 0., 0.5), PINECONE));
        let map: Map = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
        assert_eq!(map.ecology.buried[0].1, PINECONE);
        assert_eq!(map.ecology.falling[0].item, ACORN);
        assert!(map.drops.is_empty());
    }
    #[test]
    fn only_loose_seeds_on_open_soil_take_root() {
        let mut m = Map::blank(32);
        let p = vec3(1.5, 0., 1.5);
        harvest::product(&mut m, p, BLUEBERRY_SEED, 2, 0);
        assert!(!sprout(&mut m, 0));
        m.drops[0].loot.qty = 1;
        m.tiles[17 * 32 + 17].kind = "Water".into();
        assert!(!sprout(&mut m, 0));
        m.tiles[17 * 32 + 17].kind = "Grass".into();
        assert!(sprout(&mut m, 0));
        assert!(m.drops.is_empty());
        assert_eq!(m.objects[0].kind, "Blueberry bush");
        assert_eq!(harvest::bush_size(&m.objects[0]), harvest::SEEDLING_SCALE);
        let pine = sapling(PINECONE, ivec2(6, 6)).unwrap();
        assert_eq!(pine.kind, "Pine");
        m.objects.push(pine);
        harvest::advance_growth(&mut m, crate::town_colony::DAY_SECONDS);
        assert_eq!(harvest::bush_size(&m.objects[1]), 1.);
        let healwort = sapling(HERB_SEED, ivec2(7, 7)).unwrap();
        assert_eq!(healwort.kind, harvest::HEALWORT);
        assert!(harvest::fruit_plant(&healwort.kind));
        assert_eq!(harvest::berry_item(&healwort), HERB);
        for seed in [WHEAT_SEED, COTTON_SEED, HERB_SEED] {
            let mut crop = sapling(seed, ivec2(8, 8)).unwrap();
            assert!(crop.work_order.is_some());
            assert!(!crate::town_land::tilled_grain(&m, &crop));
            crop.zone_crop = true;
            assert!(crate::town_land::tilled_grain(&m, &crop));
        }
    }
    #[test]
    fn only_finished_scarecrows_deter_nearby_birds() {
        let mut m = Map::blank(32);
        let mut post = Object::at("Scarecrow", 0, 0, 0);
        let p = post.center();
        post.build_step = Some(1);
        m.objects.push(post);
        assert!(!scared(&m, p));
        m.objects[0].build_step = None;
        assert!(scared(&m, p + Vec3::X * 8.));
        assert!(!scared(&m, p + Vec3::X * 9.));
    }
}
