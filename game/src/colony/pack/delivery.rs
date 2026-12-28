use super::*;
use std::collections::VecDeque;
use town_storage::Place;

// A selected store wins. Otherwise check all stores, even when browsing a body or ground loot.
pub(super) fn quick_store(
    y: &mut Yard,
    m: &mut town::Map,
    slot: usize,
    filter: Filter,
    clear: impl Fn(&town::Map, Vec3) -> bool,
) -> Option<bool> {
    if let Filter::Pack(id) = filter {
        return y.f[0].stow_slot(id, slot, false).map(|_| true);
    }
    let from = y.f[0].p;
    let mut candidates = Vec::new();
    let stores = (0..m.objects.len())
        .map(Place::Furn)
        .chain((0..m.colony.fauna.carts.len()).map(Place::Cart))
        .chain(town_storage::ground_stores(m).map(Place::Ground));
    for place in stores {
        if filter.place().is_some_and(|p| p != place) {
            continue;
        }
        if let Some(at) = town_storage::access(m, place, from).filter(|p| clear(m, *p)) {
            candidates.push((from.distance_squared(at), place));
        }
    }
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    candidates
        .into_iter()
        .find_map(|(_, place)| town_storage::stow(m, place, &mut y.f[0], slot, false))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Destination {
    Loose(Vec3),
    Store(Place),
}

impl From<Vec3> for Destination {
    fn from(at: Vec3) -> Self {
        Self::Loose(at)
    }
}

impl Destination {
    fn reachable(self, m: &town::Map, player: &editor::Player, from: Vec3) -> bool {
        match self {
            Self::Loose(at) => player.can_place_from(m, from, at),
            Self::Store(id) => town_storage::access(m, id, from)
                .is_some_and(|at| player.can_place_from(m, from, at)),
        }
    }

    pub(crate) fn outline(self, t: &Town) -> Option<Transform> {
        let tile = |at| {
            Transform::from_translation(at + Vec3::Y * 0.04).with_scale(vec3(0.94, 0.025, 0.94))
        };
        Some(match self {
            Self::Loose(at) => tile(at),
            Self::Store(Place::Furn(i)) => {
                let o = t.map.objects.get(i)?;
                let (lo, hi) = editor::bounds(&t.map, o, t.cut);
                let frame = t.map.frame(o);
                Transform::from_translation(frame.transform_point((lo + hi) * 0.5))
                    .with_rotation(frame.rotation)
                    .with_scale(hi - lo + Vec3::splat(0.035))
            }
            Self::Store(Place::Cart(i)) => {
                let c = t.map.colony.fauna.carts.get(i)?;
                Transform::from_translation(c.position + Vec3::Y * 0.72)
                    .with_rotation(Quat::from_rotation_y(c.heading))
                    .with_scale(vec3(1.6, 1.42, 2.3))
            }
            Self::Store(Place::Ground([x, z])) => tile(vec3(
                x as f32 + 0.5,
                t.map.tile(x, z).height as f32 * 0.25,
                z as f32 + 0.5,
            )),
            _ => return None,
        })
    }
}

pub(crate) fn target(
    t: &Town,
    player: &editor::Player,
    ray: Ray3d,
    picker: &hit::HitTest,
) -> Option<Destination> {
    let fauna = &t.map.colony.fauna;
    if let Some((root, d)) = picker.fauna_hit(ray)
        && let Some(id) = root.checked_sub(fauna.animals.len())
        && id < fauna.carts.len()
        && picker
            .town_surface(ray, d, town_health::key(t.map.objects.get(player.index)?))
            .is_none()
    {
        return Some(Destination::Store(Place::Cart(id)));
    }
    if let Some((id, point)) = editor::pick(t, ray, false) {
        let o = &t.map.objects[id];
        if town_storage::capacity(o) > 0 {
            return Some(Destination::Store(Place::Furn(id)));
        }
        if o.kind == "Table" {
            return tabletop_at(t, ray, id, point).map(Destination::Loose);
        }
    }
    let at = player.drop_tile(&t.map, ray)?;
    let cell = at.xz().floor().as_ivec2().to_array();
    if town_storage::ground_stores(&t.map).any(|p| p == cell)
        && (at.y - t.map.tile(cell[0], cell[1]).height as f32 * 0.25).abs() < 0.3
    {
        return Some(Destination::Store(Place::Ground(cell)));
    }
    Some(Destination::Loose(at))
}

#[derive(Clone, Copy)]
pub(crate) enum Source {
    Slot(usize),
    Bag(usize, usize),
}

impl Source {
    pub(crate) fn from_row(y: &Yard, row: usize) -> Option<Self> {
        if row < crate::inventory::LOOT_START {
            return Some(Self::Slot(row));
        }
        match y.source_entry(row - crate::inventory::LOOT_START)?.town_source()? {
            TownLoot::Pack(id, Some(i)) => Some(Self::Bag(id, i)),
            _ => None,
        }
    }
    fn deposit(self, m: &mut town::Map, place: Place, f: &mut Fighter, one: bool) -> Option<bool> {
        match self {
            Self::Slot(i) => town_storage::stow(m, place, f, i, one),
            Self::Bag(id, i) => {
                let mut next = f.clone();
                let mut loot = next.pull(id, i, one)?;
                let n = town_storage::stow_loot(m, place, loot.clone())?;
                let full = n == loot.qty;
                if !full {
                    // Only stackable goods can be partially accepted. The source cell is vacant.
                    loot.qty -= n;
                    next.restore(id, i, loot)
                        .expect("return remainder to original bag cell");
                }
                *f = next;
                Some(full)
            }
        }
    }
    fn take(self, f: &mut Fighter, one: bool) -> Option<Loot> {
        match self {
            Self::Slot(i) => f.take_drop(i, one),
            Self::Bag(id, i) => f.pull(id, i, one),
        }
    }
}

pub(super) fn edge_pan(cursor: Vec2, size: Vec2, yaw: f32, zoom: f32, dt: f32) -> Vec3 {
    let edge = |d: f32| (1. - d / 36.).clamp(0., 1.);
    let x = edge(size.x - cursor.x) - edge(cursor.x);
    let z = edge(size.y - cursor.y) - edge(cursor.y);
    Quat::from_rotation_y(yaw) * vec3(x, 0., z).clamp_length_max(1.) * zoom * dt.min(0.05)
}

pub(crate) struct Order {
    owner: usize,
    source: Source,
    one: bool,
    expected: Loot,
    pub(crate) target: Destination,
    path: VecDeque<(Vec3, Option<town_light::Key>)>,
    pub(crate) direction: Vec3,
    best: f32,
    stalled: f32,
    avoid: Vec<Vec3>,
    hp: i32,
}

impl Order {
    pub(crate) fn new(
        t: &Town,
        p: &editor::Player,
        f: &Fighter,
        source: Source,
        one: bool,
        target: impl Into<Destination>,
    ) -> Option<Self> {
        if f.hp <= 0 || p.sleeping(&t.map) || town_fauna::mounted(&t.map, p.index) {
            return None;
        }
        let mut snapshot = f.clone();
        let expected = source.take(&mut snapshot, false)?;
        let target = target.into();
        let reachable = |from| target.reachable(&t.map, p, from);
        let path = if reachable(p.position) {
            VecDeque::new()
        } else {
            town_colony::Routes::approach(&t.map, p.position, &[], reachable)?
        };
        Some(Self {
            owner: p.index,
            source,
            one,
            expected,
            target,
            path,
            direction: Vec3::ZERO,
            best: f32::INFINITY,
            stalled: 0.,
            avoid: Vec::new(),
            hp: f.hp,
        })
    }
}

// Only a slot snapshot is queued. A cancelled or blocked walk cannot lose an item.
pub(crate) fn advance(
    t: &mut Town,
    e: &mut Edit,
    y: &mut Yard,
    pending: &mut Vec<Drop>,
    dt: f32,
    cancel: bool,
) {
    let Some(mut order) = e.delivery.take() else {
        return;
    };
    let Some(p) = e.player.as_mut() else { return };
    let f = &mut y.f[0];
    let mut snapshot = f.clone();
    if cancel
        || p.index != order.owner
        || f.hp < order.hp
        || p.sleeping(&t.map)
        || order.source.take(&mut snapshot, false) != Some(order.expected.clone())
        || town_fauna::mounted(&t.map, p.index)
    {
        p.feedback = Some(("Placement cancelled".into(), 1.4));
        return;
    }
    if order.target.reachable(&t.map, p, p.position) {
        let at = match order.target {
            Destination::Store(place) => {
                let result = order.source.deposit(&mut t.map, place, f, order.one);
                if result.is_some() {
                    y.sync_hand();
                    e.dirty = true;
                }
                p.feedback = Some((
                    match result {
                        Some(true) => format!("Stored {}", items::NAMES[order.expected.item]),
                        Some(false) => "Stored what fit. Kept the rest".into(),
                        None => "Storage full or filtered. Item kept".into(),
                    },
                    1.8,
                ));
                return;
            }
            Destination::Loose(at) => at,
        };
        let mut next = f.clone();
        if let Some(loot) = order.source.take(&mut next, order.one) {
            pending.push(Drop {
                at: at.to_array(),
                loot: loot.clone(),
                embedded: None,
            });
            *f = next;
            y.sync_hand();
            e.dirty = true;
            p.feedback = Some((format!("Placed {}", items::NAMES[loot.item]), 1.3));
        }
        return;
    }
    while let Some(&(dest, door)) = order.path.front() {
        let delta = (dest - p.position).with_y(0.);
        let distance = delta.length();
        if let Some(key) = door
            && distance < 1.65
            && p.doors.insert(key)
        {
            t.revision += 1;
        }
        // Only intermediate corners may be cut. A final tile center can lie
        // exactly at maximum reach, so finish only after the live check above.
        if order.path.len() > 1 && distance < 0.16 && (dest.y - p.position.y).abs() < 0.55 {
            order.path.pop_front();
            order.best = f32::INFINITY;
            order.stalled = 0.;
            continue;
        }
        if distance + 0.015 < order.best {
            order.best = distance;
            order.stalled = 0.;
        } else {
            order.stalled += dt.min(0.1);
            if order.stalled > 1.2 {
                // Live villagers and moving carts can invalidate an otherwise valid tile path.
                if order.avoid.len() >= 2 {
                    break;
                }
                order.avoid.push(dest);
                let Some(path) =
                    town_colony::Routes::approach(&t.map, p.position, &order.avoid, |from| {
                        order.target.reachable(&t.map, p, from)
                    })
                else {
                    break;
                };
                order.path = path;
                order.best = f32::INFINITY;
                order.stalled = 0.;
                continue;
            }
        }
        order.direction = delta.normalize_or_zero();
        e.delivery = Some(order);
        return;
    }
    p.feedback = Some(("Path blocked. Item kept".into(), 1.8));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn placement_pans_only_at_edges_and_follows_camera_rotation() {
        let size = vec2(1200., 800.);
        assert_eq!(edge_pan(size * 0.5, size, 0., 12., 0.05), Vec3::ZERO);
        assert!(edge_pan(vec2(1199., 400.), size, 0., 12., 0.05).x > 0.);
        assert!(
            edge_pan(
                vec2(1199., 400.),
                size,
                std::f32::consts::FRAC_PI_2,
                12.,
                0.05
            )
            .z < 0.
        );
    }

    #[test]
    fn shift_store_uses_nearest_reachable_and_honors_selection() {
        let mut m = town::Map::blank(16);
        let mut y = Yard::default();
        let f = &mut y.f[0];
        f.p = vec3(0.5, 0., 0.5);
        f.bag = vec![None; 26];
        f.store(inventory::APPLE, 5, Some(8), 0).unwrap();
        for x in [2, 1] {
            m.objects.push(town::Object::at("Chest", x, 0, 0));
        }
        let mut o = town::Object::at("Villager", 0, 0, 0);
        let mut person = town_colony::Person::new(&m, &o, 0);
        person.position = f.p;
        o.person = Some(Box::new(person));
        m.objects.push(o);
        discover(&mut y, &m, 2, |_| true);
        assert_eq!(
            quick_store(&mut y, &mut m, 8, Filter::All, |_, _| false),
            None
        );
        assert_eq!(y.f[0].food[2], 5);
        assert_eq!(
            quick_store(&mut y, &mut m, 8, Filter::All, |_, _| true),
            Some(true)
        );
        assert_eq!(town_storage::contents(&m, Place::Furn(1))[0].1.qty, 5);
        assert_eq!(y.f[0].bag[8], None);
        discover(&mut y, &m, 2, |_| true);
        let row = y
            .nearby
            .iter()
            .position(|n| n.count > 0 && n.item == inventory::APPLE)
            .unwrap();
        transfer(&mut y, &mut m, 2, row, Some(8), false, false, |_, _| true).unwrap();
        assert_eq!(y.f[0].food[2], 5);
        assert_eq!(
            quick_store(&mut y, &mut m, 8, Filter::Furniture(0), |_, _| true),
            Some(true)
        );
        assert_eq!(town_storage::contents(&m, Place::Furn(0))[0].1.qty, 5);
    }
}
