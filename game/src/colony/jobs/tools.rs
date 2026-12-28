//! Plan supply stops without moving items. Commit one unit only at each stop.
use super::*;
use crate::{Fighter, inventory::Loot, settlement, town_storage::Place};

pub(super) fn work_speed(a: Action, p: &Person) -> f32 {
    use crate::inventory::{BASKET, DIGGING_STICK, PLANK, SAW, SHOVEL, SICKLE};
    let speed = match a {
        Harvest | HarvestGrowing | PickMarked => {
            if p.equipment.has_loose(SICKLE) {
                1.3
            } else {
                0.6
            }
        }
        Plant | SowGrowing if p.equipment.weapon == DIGGING_STICK => 0.6,
        SiteWork(settlement::Kind::Cut(_)) if p.equipment.has_loose(SHOVEL) => 1.5,
        Camp(watch::Task::Make(PLANK)) if p.equipment.has_loose(SAW) => 1.6,
        GatherMarked | Camp(watch::Task::Gather(_) | watch::Task::WildGrain)
            if p.equipment.has_loose(BASKET) =>
        {
            1.4
        }
        _ => 1.,
    };
    if p.equipment.reinforced()
        && (required(a, p) == Some(p.equipment.weapon)
            || matches!(a, Camp(watch::Task::Make(PLANK)))
                && matches!(p.equipment.weapon, SAW | crate::inventory::AXE))
    {
        speed * 1.2
    } else {
        speed
    }
}

pub(super) fn hunt_use(p: &mut Person) {
    match p.equipment.weapon {
        1 => {
            p.equipment.shoot();
        }
        crate::inventory::SWORD => {}
        id => {
            p.equipment.work_use(id);
        }
    }
}
pub(super) fn required(action: Action, p: &Person) -> Option<usize> {
    use crate::inventory::{
        BASKET, DIGGING_STICK, HAMMER, HOE, KNIFE, PICKAXE, SHOVEL, SICKLE, SPEAR, SWORD,
    };
    match action {
        Harvest | HarvestGrowing | PickMarked if p.equipment.has_loose(SICKLE) => Some(SICKLE),
        GatherMarked if p.equipment.has_loose(BASKET) => Some(BASKET),
        SiteWork(settlement::Kind::Cut(_)) if p.equipment.has_loose(SHOVEL) => Some(SHOVEL),
        SlaughterMarked => Some(KNIFE),
        Hunt | Track | HuntMarked => Some(
            [SPEAR, SWORD, 0, 1]
                .into_iter()
                .find(|&id| has_tool(p, id) && (id != 1 || p.equipment.ammo() > 0))
                .unwrap_or(SPEAR),
        ),
        Chop | FellMarked => Some(0),
        SiteWork(
            crate::settlement::Kind::Mine
            | crate::settlement::Kind::Tunnel(_)
            | crate::settlement::Kind::Slice(_, _),
        ) => Some(PICKAXE),
        SowGrowing | Plant => Some(if has_tool(p, DIGGING_STICK) {
            DIGGING_STICK
        } else {
            HOE
        }),
        BuildAt => Some(HAMMER),
        _ => None,
    }
}

pub(super) fn has_tool(p: &Person, item: usize) -> bool {
    if p.equipment.has_loose(item) {
        return true;
    }
    if p.equipment.pack.is_none() && p.equipment.waist.is_none() {
        return false;
    }
    let mut f = Fighter::new(0.);
    p.equipment.apply(&mut f);
    f.packed_count(item) > 0
}

pub(super) fn equip_tool(p: &mut Person, item: usize) -> bool {
    use crate::inventory::HAND;
    let mut f = Fighter::new(0.);
    p.equipment.apply(&mut f);
    if f.bag[HAND] == Some(item) {
        return true;
    }
    if !f.bag.contains(&Some(item)) {
        let Some((bag, slot)) = crate::inventory::packed_supply(&f, item) else {
            return false;
        };
        let Some(loot) = f.pull(bag, slot, true) else {
            return false;
        };
        if f.receive_loot(loot, None).is_none() {
            return false;
        }
    }
    let Some(slot) = f.bag.iter().position(|&x| x == Some(item)) else {
        return false;
    };
    f.swap_slots(slot, HAND);
    f.weapon = item;
    p.equipment.sync(&f);
    true
}

pub(super) fn trip(m: &Map, p: &Person, r: &Routes, a: Action) -> Option<(SupplyRoute, Vec3)> {
    let mut needs = Vec::new();
    if let Some(id) = required(a, p).filter(|&id| !has_tool(p, id)) {
        needs.push(id);
    }
    if a == Plant && !has_tool(p, crate::inventory::WHEAT_SEED) {
        needs.insert(0, crate::inventory::WHEAT_SEED);
    }
    if super::lighting::needs(m, p, a) && !has_tool(p, crate::inventory::TORCH) {
        if let Some(route) = light_trip_with(m, p, r, &needs) {
            return Some(route);
        }
    }
    if needs.is_empty() {
        return Some((SupplyRoute::default(), p.position));
    }
    let mut f = Fighter::new(0.);
    p.equipment.apply(&mut f);
    prepare_for_work(m, r, p.position, &mut f, &needs)
}

/// Plan lighting supplies alongside any tools or materials the job needs.
pub(super) fn light_trip_with(
    m: &Map,
    p: &Person,
    r: &Routes,
    work_needs: &[usize],
) -> Option<(SupplyRoute, Vec3)> {
    let mut f = Fighter::new(0.);
    p.equipment.apply(&mut f);
    prepare_lit(m,p,r,work_needs,&mut f)
}

pub(super) fn prepare_lit(m:&Map,p:&Person,r:&Routes,work_needs:&[usize],f:&mut Fighter)
    ->Option<(SupplyRoute,Vec3)> {
    use crate::inventory::{CLOTH, FAT, STICK, TORCH};
    if !m.torch_lit(p.position) { return None; }
    // Keep the work tool last so the planner can still substitute a digging stick or weapon.
    for recipe in [&[TORCH][..], &[STICK, FAT], &[STICK, CLOTH]] {
        let mut needs:Vec<_> = recipe.iter().copied().filter(|&id| !has_tool(p,id)).collect();
        needs.extend_from_slice(work_needs);
        if let Some(route) = prepare_for_work(m, r, p.position, f, &needs) {
            return Some(route);
        }
        if has_tool(p,TORCH) {break;}
    }
    None
}

// Retry the whole journey on a fresh inventory snapshot. An unreachable
// second stop must leave the first item available for other workers.
pub(super) fn prepare_for_work(
    m: &Map,
    r: &Routes,
    from: Vec3,
    f: &mut Fighter,
    needs: &[usize],
) -> Option<(SupplyRoute, Vec3)> {
    use crate::inventory::{AXE, DIGGING_STICK, HOE, SPEAR, SWORD};
    let alternatives: &[usize] = match needs.last().copied() {
        Some(HOE) => &[DIGGING_STICK],
        Some(SPEAR) => &[SWORD, AXE],
        _ => &[],
    };
    if needs.is_empty() {
        return Some((SupplyRoute::default(), from));
    }
    let mut ids = needs.to_vec();
    for id in std::iter::once(*needs.last()?).chain(alternatives.iter().copied()) {
        *ids.last_mut()? = id;
        let mut trial = f.clone();
        if let Some(route) = prepare(m, r, from, &mut trial, ids.iter().copied()) {
            *f = trial;
            return Some(route);
        }
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Source {
    Store(Place),
    Stockpile(IVec2),
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Pickup {
    pub(super) source: Source,
    pub(super) item: usize,
    path: VecDeque<nav::Step>,
}

impl Pickup {
    pub(super) fn resumable(&self, m: &Map) -> bool {
        self.item < crate::items::NAMES.len()
            && super::saved_work::safe_path(m, &self.path)
            && match self.source {
                Source::Store(Place::Furn(i)) => m.objects.get(i).is_some_and(|o| storage::capacity(o) > 0),
                Source::Store(Place::Pack(i)) => m.objects.get(i).is_some_and(|o| o.person.is_some()),
                Source::Store(Place::Cart(i)) => crate::town_fauna::carts(m).into_iter().any(|(j, _)| j == i),
                Source::Store(Place::Ground(at)) => m.inside(IVec2::from_array(at)),
                Source::Stockpile(at) => m.inside(at),
                Source::Store(Place::Base) => true,
            }
    }
}

// A claim never moves supplies. Rebuild from live work at each assignment or
// payment, so cancellation, death and completed pickups release them immediately.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lot {
    Store(Place),
    Drop(usize),
    Debris(usize),
    Hare(usize),
}

struct Hold<'a> {
    lot: Lot,
    item: usize,
    qty: u32,
    owner: &'a str,
    at: IVec2,
}

#[derive(Default)]
pub(crate) struct Claims<'a>(Vec<Hold<'a>>);

impl<'a> Claims<'a> {
    pub(crate) fn read(m: &'a Map) -> Self {
        Self::except(m, None, None, None)
    }

    // The worker completing a station batch or a build strike spends its own
    // share. An explicit handoff also frees the switching worker's old claim.
    pub(crate) fn except(m: &'a Map, site: Option<IVec2>, station: Option<usize>, switching: Option<usize>) -> Self {
        let mut claims = Self::default();
        let mut work = vec![];
        for (i, o) in m.objects.iter().enumerate() {
            let Some(worker) = o.person.as_deref() else { continue };
            if o.dead() || o.undead() || Some(i) == switching { continue; }
            let Some(job) = worker.job() else { continue };
            if job.action == BuildAt && Some(job.at) == site
                || station.is_some() && worker.cooking_at() == station { continue; }
            if worker.stock_trip.is_some() {
                designated::reserve_haul(m, worker, &mut claims);
            }
            for stop in &worker.pickups {
                match stop.source {
                    Source::Store(place) => {
                        if stop.resumable(m) {
                            claims.add(Lot::Store(place), stop.item, 1, &worker.name, storage::anchor(m, place));
                        }
                    }
                    Source::Stockpile(at) => {
                        if let Some((k, _)) = stock(m, stop.item).find(|&(k, cell)|
                            cell == at && claims.free_drop(m, k) > 0)
                        {
                            claims.add(Lot::Drop(k), stop.item, 1, &worker.name, at);
                        }
                    }
                }
            }
            if job.action == BuildAt || worker.cooking_at().is_some() {
                work.push((worker, job));
            }
        }
        for (worker, job) in work {
            if job.action == BuildAt {
                build_now::reserve(m, job.at, &worker.name, &mut claims);
            } else if let Some(i) = worker.cooking_at() {
                crate::town_pack::book::kitchen::reserve(m, i, &worker.name, &mut claims);
            }
        }
        claims
    }

    pub(crate) fn add(&mut self, lot: Lot, item: usize, qty: u32, owner: &'a str, at: IVec2) {
        if qty > 0 { self.0.push(Hold { lot, item, qty, owner, at }); }
    }

    pub(crate) fn held(&self, source: Source, item: usize) -> u32 {
        self.0.iter().filter(|h| h.item == item && match (source, h.lot) {
            (Source::Store(place), Lot::Store(other)) => place == other,
            (Source::Stockpile(at), Lot::Drop(_)) => at == h.at,
            _ => false,
        }).map(|h| h.qty).sum()
    }

    pub(crate) fn locked(&self, lot: Lot, item: usize) -> u32 {
        self.0.iter().filter(|h| h.lot == lot && h.item == item).map(|h| h.qty).sum()
    }

    pub(crate) fn free_drop(&self, m: &Map, k: usize) -> u32 {
        let d = &m.drops[k];
        u32::from(d.loot.qty).saturating_sub(self.locked(Lot::Drop(k), d.loot.item))
    }

    pub(crate) fn free_units(&self, m: &Map, item: usize) -> u32 {
        let bins = storage::stores(m).filter(|&p| !settlement::forbidden(m, storage::anchor(m,p).to_array()))
            .map(|p| storage::ingredient_count(m, p, item).saturating_sub(self.held(Source::Store(p), item)));
        let drops = m.drops.iter().enumerate().filter(|(_, d)| d.loot.item == item && d.embedded.is_none()
            && d.valid() && !settlement::forbidden(m, tile(Vec3::from_array(d.at)).to_array()))
            .map(|(k, _)| self.free_drop(m, k));
        bins.chain(drops).fold(0, u32::saturating_add)
    }

    pub(crate) fn blocked(&self, lot: Lot, item: usize, m: &Map) -> Option<String> {
        let h = self.0.iter().find(|h| h.lot == lot && h.item == item)?;
        Some(format!("{}: {} free, {} held by {} at {}, {}", crate::items::NAMES[item],
            self.free_units(m, item), h.qty, h.owner, h.at.x, h.at.y))
    }

    pub(crate) fn empty(&self) -> bool { self.0.is_empty() }

    pub(crate) fn describe(&self, item: usize, free: u32) -> Option<String> {
        let claim = self.0.iter().find(|h| h.item == item)?;
        let total: u32 = self.0.iter().filter(|h| h.item == item && h.owner == claim.owner && h.lot == claim.lot)
            .map(|h| h.qty).sum();
        Some(format!("{free} free / {} holds {total} at {}, {}", claim.owner, claim.at.x, claim.at.y))
    }

}

pub(crate) fn stock(m: &Map, item: usize) -> impl Iterator<Item = (usize, IVec2)> + '_ {
    matching_supplies(m, true, Some(item))
}

pub(crate) fn supplies(m: &Map, loose: bool) -> impl Iterator<Item = (usize, IVec2)> + '_ {
    matching_supplies(m, loose, None)
}

fn matching_supplies(m: &Map, loose: bool, wanted: Option<usize>)
    -> impl Iterator<Item = (usize, IVec2)> + '_
{
    // A single torch query should never validate thousands of unrelated seeds.
    // Claims cannot change while the iterator borrows this map.
    let claims = std::cell::OnceCell::new();
    m.drops.iter().enumerate().filter_map(move |(i, d)| {
        let item = d.loot.item;
        if wanted.is_some_and(|id| id != item) { return None; }
        let pos = Vec3::from_array(d.at);
        let at = tile(pos);
        if !d.valid()
            || d.embedded.is_some()
            || !m.inside(at)
            || settlement::forbidden(m, at.to_array())
        {
            return None;
        }
        let zone = m.plan.zone_at(at.to_array());
        if (m.colony.watch_mode && at.to_array() == m.colony.store)
            || zone.is_some_and(|z| z.accepts(item))
        {
            return Some((i, at));
        }
        if !loose || !(item == crate::inventory::HIDE
            || crate::inventory::SEEDS.contains(&item) && zone.is_none()
                && !m.plan.orders.iter().any(|o| o.at == at.to_array()))
        {
            return None;
        }
        let ground = m.tile(at.x, at.y);
        (ground.kind != "Water"
            && (pos.y - ground.height as f32 * 0.25).abs() < 0.2
            && !claims.get_or_init(|| designated::claimed_drops(m).collect::<Vec<_>>()).contains(&d))
            .then_some((i, at))
    })
}

pub(super) fn ground_seed_available(m: &Map, item: usize) -> bool {
    stock(m, item).next().is_some()
}

fn stored(m: &Map, place: Place, item: usize) -> Option<Loot> {
    if crate::inventory::SEEDS.contains(&item)
        && matches!(place, Place::Furn(i) if m.objects[i].kind == "Bird feeder")
    {
        return None;
    }
    storage::contents(m, place)
        .into_iter()
        .find(|(k, l)| *k >= 3 && l.item == item)
        .map(|(_, l)| l)
}

fn pack(f: &mut Fighter, l: &Loot) -> bool {
    let mut unit = l.clone();
    unit.qty = 1;
    f.receive_loot(unit.clone(), None).is_some()
        || f.put_in(0, unit.clone())
            .or_else(|| f.put_in(1, unit))
            .is_some()
}

#[derive(Default)]
pub(super) struct SupplyRoute {
    stops: VecDeque<Pickup>,
}
impl SupplyRoute {
    pub(super) fn start(self, p: &mut Person, mut final_path: VecDeque<nav::Step>) {
        p.pickups = self.stops;
        for stop in p.pickups.iter_mut().rev() {
            std::mem::swap(&mut stop.path, &mut final_path);
        }
        p.path = final_path;
    }
}

pub(crate) struct SupplyWalk(VecDeque<nav::Step>);

impl SupplyWalk {
    pub(crate) fn plan(m: &Map, routes: &mut Routes, revision: u64, from: Vec3, source: Source) -> Option<Self> {
        if routes.revision != Some(revision) {
            routes.rebuild(m, revision);
        }
        let at = match source {
            Source::Store(place) => storage::anchor(m, place),
            Source::Stockpile(at) => at,
        };
        let path = if let Source::Store(place @ Place::Furn(i)) = source {
            routes.fixture_path(m, from, &m.objects[i], |p| storage::access(m, place, p).is_some())?
        } else {
            routes.find(m, from, Job { at, action: Haul })?
        };
        let dest = path.back().map_or(from, |step| step.dest);
        if let Source::Store(place) = source {
            storage::access(m, place, dest)?;
        }
        Some(Self(path))
    }

    pub(crate) fn advance(&mut self, p: &mut Person, dt: f32, mobility: f32) -> bool {
        let pace = p.efficiency() * p.equipment.carry_speed() * mobility;
        std::mem::swap(&mut self.0, &mut p.path);
        nav::advance(p, dt, pace);
        std::mem::swap(&mut self.0, &mut p.path);
        if self.0.is_empty() { p.door = None; }
        self.0.is_empty()
    }
}

pub(super) fn prepare(
    m: &Map,
    r: &Routes,
    from: Vec3,
    f: &mut Fighter,
    missing: impl IntoIterator<Item = usize>,
) -> Option<(SupplyRoute, Vec3)> {
    prepare_sources(m, r, from, f, missing, true)
}

pub(super) fn prepare_sources(
    m: &Map, r: &Routes, mut from: Vec3, f: &mut Fighter,
    missing: impl IntoIterator<Item = usize>, include_stores: bool,
) -> Option<(SupplyRoute, Vec3)> {
    let _timing = crate::frame_stats::measure(crate::frame_stats::Work::Supplies);
    let mut route = SupplyRoute::default();
    let claims = std::cell::OnceCell::new();
    for item in missing {
        let mut sources: Vec<_> = storage::stores(m)
            .filter_map(|place| {
                if !include_stores || matches!(place, Place::Base) {
                    return None;
                }
                let loot = stored(m, place, item)?;
                let at = storage::anchor(m, place);
                (!settlement::forbidden(m, at.to_array())).then_some((
                    at,
                    Source::Store(place),
                    loot,
                ))
            })
            .chain(
                stock(m, item).filter(|&(i, _)| claims.get_or_init(|| Claims::read(m)).free_drop(m, i) > 0)
                    .map(|(i, at)| (at, Source::Stockpile(at), m.drops[i].loot.clone())),
            )
            .collect();
        sources.sort_by_key(|(at, _, _)| (*at - tile(from)).length_squared());
        // Multiple stacks can share a tile. A failed path is independent of
        // stack quantity and wear, but inventory and access checks are not.
        let mut unreachable = HashSet::new();
        let (pickup, dest, next) = sources.into_iter().find_map(|(at, source, loot)| {
            if unreachable.contains(&at) { return None; }
            let planned = route.stops.iter().filter(|s| s.source == source && s.item == item).count() as u32;
            let held = claims.get_or_init(|| Claims::read(m)).held(source,item) + planned;
            // A single unclaimed unit is enough. Count shared stacks only on contention.
            if held >= u32::from(loot.qty) {
                let units: u32 = match source {
                Source::Store(place) => storage::contents(m,place).into_iter()
                    .filter(|(key, l)| *key >= 3 && l.item == item)
                    .map(|(_, l)| u32::from(l.qty)).sum(),
                Source::Stockpile(_) => stock(m, item).filter(|(_, cell)| *cell == at)
                    .map(|(i, _)| u32::from(m.drops[i].loot.qty)).sum(),
                };
                if held >= units { return None; }
            }
            let Some(path) = r.find(m, from, Job { at, action: Haul }) else {
                unreachable.insert(at);
                return None;
            };
            let dest = path.back().map_or(from, |step| step.dest);
            match source {
                Source::Store(place) => {
                    storage::access(m, place, dest)?;
                }
                Source::Stockpile(_) if (tile(dest) - at).length_squared() > 1 => return None,
                _ => {}
            }
            let mut next = f.clone();
            pack(&mut next, &loot).then_some((Pickup { source, item, path }, dest, next))
        })?;
        route.stops.push_back(pickup);
        *f = next;
        from = dest;
    }
    Some((route, from))
}

pub(super) fn collect(m: &mut Map, p: &mut Person) -> bool {
    let Some(stop) = p.pickups.pop_front() else {
        return false;
    };
    let mut f = Fighter::new(0.);
    f.wear(0);
    p.equipment.apply(&mut f);
    // The colony tick holds the worker outside the map during collection.
    // Recheck the remaining owners after a route or an inventory edit.
    let claims = Claims::read(m);
    match stop.source {
        Source::Store(place) => {
            if storage::access(m, place, p.position).is_none()
                || settlement::forbidden(m, storage::anchor(m, place).to_array())
            {
                return false;
            }
            if storage::ingredient_count(m, place, stop.item) <= claims.held(stop.source, stop.item) {
                return false;
            }
            let Some(l) = stored(m, place, stop.item) else {
                return false;
            };
            if !pack(&mut f, &l) || !storage::take_gear(m, place, &l) {
                return false;
            }
        }
        Source::Stockpile(at) => {
            let found = stock(m, stop.item).find(|(i, x)| {
                *x == at && claims.free_drop(m, *i) > 0
                    && Vec3::from_array(m.drops[*i].at).distance_squared(p.position) <= 2.25 * 2.25
            });
            let Some((i, _)) = found else { return false };
            if !pack(&mut f, &m.drops[i].loot) {
                return false;
            }
            m.drops[i].loot.qty -= 1;
            if m.drops[i].loot.qty == 0 {
                m.drops.remove(i);
            }
        }
    }
    p.equipment.sync(&f);
    p.path = stop.path;
    true
}


#[cfg(test)]
mod reservation_tests {
    use super::*;

    #[test]
    fn ingredient_claim_uses_only_one_unit_per_stop_and_cancels_immediately() {
        let mut m = Map::blank(20);
        let item = crate::inventory::MEDICINE;
        let at = ivec2(2, 1);
        m.colony.watch_mode = true;
        m.colony.store = at.to_array();
        crate::town_harvest::product(&mut m, vec3(2.5, 0., 1.5), item, 2, 0);
        let mut o = Object::at("Villager", 0, 0, 0);
        let mut worker = Person::new(&m, &o, 0);
        worker.assign(Job { at, action: Haul });
        worker.pickups.push_back(Pickup { source: Source::Stockpile(at), item, path: default() });
        o.person = Some(Box::new(worker));
        m.objects.push(o);
        let holds = Claims::read(&m);
        assert_eq!(holds.free_drop(&m, 0), 1);
        assert_eq!(holds.free_units(&m, item), 1);
        assert!(holds.describe(item, 1).unwrap().contains("at 2, 1"));
        m.objects[0].person.as_mut().unwrap().cancel();
        assert_eq!(Claims::read(&m).free_drop(&m, 0), 2);
    }
}
