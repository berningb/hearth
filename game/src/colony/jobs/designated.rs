use super::*;
use crate::{
    inventory::{self, Loot},
    settlement::{self, Kind, Order, work as site},
    town_fish::river,
    town_harvest::{self as harvest, Debris, Fruit},
    town_pack::Drop,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Cargo {
    origin: [i32; 2],
    loot: Loot,
    // Some (even when empty) identifies a hunter's last stack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hunt: Option<Vec<Loot>>,
    // Separate items retain condition, fish data and container contents.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    extra: Vec<(Loot, [i32; 2])>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Collection {
    anchor: IVec2,
    item: usize,
    harvest: Option<Action>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Trip {
    marked_only: bool,
    source: Pickup,
    dest: Option<[i32; 2]>,
}

impl Trip {
    pub(super) fn resumable(&self, m: &Map) -> bool {
        m.inside(IVec2::from_array(self.source.cell()))
            && self.dest.is_none_or(|at| m.inside(IVec2::from_array(at)))
            && self.source.current(m).is_some()
    }

    pub(super) fn river_cell(&self) -> Option<IVec2> {
        if let Pickup::River(f) = self.source { Some(f.cell) } else { None }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum Pickup {
    Drop(Drop),
    Debris(Debris),
    River(river::Find),
    Nest(crate::town_land::birds::nesting::Harvest),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LooseTarget {
    Drop(usize),
    Debris(usize),
    River(IVec2),
    Nest(crate::town_land::birds::nesting::Harvest),
}

#[derive(Clone, Debug)]
pub(crate) struct LooseSnapshot(Pickup, Loot);

impl PartialEq for LooseSnapshot {
    fn eq(&self, other: &Self) -> bool {
        self.0.same_source(&other.0) && self.1 == other.1
    }
}

pub(crate) fn pickup_snapshot(m: &Map, target: LooseTarget) -> Option<LooseSnapshot> {
    let (source, loot) = match target {
        LooseTarget::Drop(i) => {
            let drop = m.drops.get(i).filter(|drop| loose(drop))?;
            (Pickup::Drop(drop.clone()), drop.loot.clone())
        }
        LooseTarget::Debris(i) => {
            let (_, _, loot) = harvest::haulable_debris(m).find(|entry| entry.0 == i)?;
            (Pickup::Debris(m.debris[i].clone()), loot)
        }
        LooseTarget::Nest(n) => {
            if !n.current(m) {return None;}
            (Pickup::Nest(n),goods(n.item,1))
        }
        LooseTarget::River(cell) => {
            let find = river::find(m, cell)?;
            (Pickup::River(find), river_loot(find))
        }
    };
    Some(LooseSnapshot(source, loot))
}

impl LooseSnapshot {
    pub(crate) fn name(&self) -> Option<&'static str> {
        crate::items::NAMES.get(self.1.item).copied()
    }
    pub(crate) fn collect_order(&self) -> Order {
        use settlement::PickupKey::*;
        let item = self.1.item;
        let key = match &self.0 {
            Pickup::Drop(d) => Drop(item, d.at.map(f32::to_bits)),
            Pickup::Debris(d) => Debris(item, d.position().to_array().map(f32::to_bits)),
            Pickup::River(_) => River(item),
            Pickup::Nest(n) => Nest(item, n.owner),
        };
        Order { kind: Kind::Collect(key), at: self.0.cell() }
    }
    pub(crate) fn at(&self) -> IVec2 { IVec2::from_array(self.0.cell()) }
}

// Resolve saved marks against live sources. Vector indices change as goods are taken.
fn collection_source(m: &Map, order: Order) -> Option<LooseSnapshot> {
    use settlement::PickupKey::*;
    let target = match order.kind {
        Kind::Collect(Drop(item, pos)) => LooseTarget::Drop(m.drops.iter().position(|d|
            loose(d) && d.loot.item == item && d.at.map(f32::to_bits) == pos)?),
        Kind::Collect(Debris(item, pos)) => LooseTarget::Debris(harvest::haulable_debris(m)
            .find(|(i,_,loot)| loot.item == item && m.debris[*i].position().to_array().map(f32::to_bits) == pos)?.0),
        Kind::Collect(River(_)) => LooseTarget::River(IVec2::from_array(order.at)),
        Kind::Collect(Nest(..)) => LooseTarget::Nest(crate::town_land::birds::nesting::harvest_at(m, order.at)?),
        _ => return None,
    };
    pickup_snapshot(m, target).filter(|s| s.collect_order() == order)
}

pub(super) fn prune_collections(m: &mut Map) {
    if !m.plan.orders.iter().any(|o| matches!(o.kind, Kind::Collect(_))) { return; }
    let mut orders = std::mem::take(&mut m.plan.orders);
    orders.retain(|o| !matches!(o.kind, Kind::Collect(_)) || collection_source(m, *o).is_some());
    m.plan.orders = orders;
}

impl Pickup {
    fn same_source(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::River(a), Self::River(b)) => a.same_source(*b),
            (Self::Debris(a), Self::Debris(b)) => harvest::same_haulable_debris(a, b),
            _ => self == other,
        }
    }

    fn path(&self, m: &Map, routes: &Routes, position: Vec3, job: Job) -> Option<VecDeque<nav::Step>> {
        match self {
            Self::Drop(d) => routes.pickup_path(m, position, job, Vec3::from_array(d.at)),
            Self::Debris(d) => routes.pickup_path(m, position, job, d.position()),
            Self::Nest(_) => routes.find(m,position,job),
            Self::River(find) => routes.river_path(m, position, *find, true),
        }
    }

    fn cell(&self) -> [i32; 2] {
        match self {
            Self::Drop(drop) => at_drop(drop),
            Self::Debris(debris) => tile(debris.position()).to_array(),
            Self::Nest(n) => n.at,
            Self::River(find) => find.cell.to_array(),
        }
    }

    fn current(&self, m: &Map) -> Option<(usize, Loot)> {
        match self {
            Self::Drop(drop) => {
                let index = m.drops.iter().position(|entry| entry == drop)?;
                Some((index, drop.loot.clone()))
            }
            Self::Debris(debris) => harvest::haulable_debris(m)
                .find(|(i, _, _)| harvest::same_haulable_debris(&m.debris[*i], debris))
                .map(|(i, _, loot)| (i, loot)),
            Self::Nest(n) => n.current(m).then(||(0,goods(n.item,1))),
            Self::River(find) => {
                let current = river::find(m, find.cell)?;
                current.same_source(*find).then(|| (0, river_loot(current)))
            }
        }
    }

    fn take(&self, m: &mut Map, qty: u16) -> Option<Loot> {
        let (index, mut loot) = self.current(m)?;
        if qty != loot.qty {
            if !matches!(self, Self::Drop(_)) || qty == 0 || qty > loot.qty { return None; }
            m.drops[index].loot.qty -= qty;
            loot.qty = qty;
            return Some(loot);
        }
        match self {
            Self::Drop(_) => {
                m.drops.remove(index);
            }
            Self::Nest(n) => n.take(m)?,
            Self::Debris(_) => harvest::take_haulable_debris(m, index),
            Self::River(find) => {
                river::remove(m, find.cell);
            }
        }
        Some(loot)
    }
}

fn river_loot(find: river::Find) -> Loot {
    Loot {
        fish: None,
        item: find.item,
        qty: 1,
        wear: 0,
        origin: 0,
        pack: None,
    }
}

fn loose_pickups(m: &Map) -> impl Iterator<Item = (Pickup, Loot)> + '_ {
    let dropped = m
        .drops
        .iter()
        .filter(|drop| loose(drop))
        .map(|drop| (Pickup::Drop(drop.clone()), drop.loot.clone()));
    let debris =
        harvest::haulable_debris(m).map(|(i, _, loot)| (Pickup::Debris(m.debris[i].clone()), loot));
    dropped.chain(debris)
}

pub(super) fn handles(action: Action) -> bool {
    matches!(
        action,
        FellMarked | GatherMarked | PickMarked | SiteWork(_) | LoadStockpile | UnloadStockpile | TakeLoose
    )
}

fn at_drop(drop: &Drop) -> [i32; 2] {
    tile(Vec3::from_array(drop.at)).to_array()
}

fn loose(drop: &Drop) -> bool {
    drop.embedded.is_none() && drop.valid()
}

pub(crate) fn target(m: &Map, order: Order) -> Option<usize> {
    m.objects.iter().position(|o| {
        [o.x, o.z] == order.at
            && o.level == 0
            && o.group == 0
            && o.elevation == 0.
            && !o.decor
            && !o.dead()
            && o.harvest.as_ref().is_none_or(|s| s.fall == 0.)
            && match order.kind {
                Kind::Chop => harvest::tree(o),
                Kind::Gather => harvest::bush_ready(o),
                Kind::Harvest => {
                    harvest::ripe_apples(o)
                        || harvest::bush_ready(o) && harvest::fruit(o) == Fruit::Ripe
                        || work(o).is_some_and(|j| j.action == Harvest)
                }
                _ => false,
            }
    })
}

pub(super) fn picking_apples(m: &Map, job: Job) -> bool {
    job.action == PickMarked
        && order(job)
            .and_then(|order| target(m, order))
            .is_some_and(|i| m.objects[i].kind == harvest::APPLE_TREE)
}

fn work_job(m: &Map, order: Order) -> Option<Job> {
    if matches!(order.kind, Kind::Haul | Kind::Collect(_)) { return None; }
    if site::is_site_work(order.kind) {
        return site::valid(m, order).then_some(Job {
            at: IVec2::from_array(order.at),
            action: SiteWork(order.kind),
        });
    }
    target(m, order)?;
    Some(Job {
        at: IVec2::from_array(order.at),
        action: match order.kind {
            Kind::Chop => FellMarked,
            Kind::Gather => GatherMarked,
            Kind::Harvest => PickMarked,
            _ => return None,
        },
    })
}

fn order(job: Job) -> Option<Order> {
    Some(Order {
        at: job.at.to_array(),
        kind: match job.action {
            FellMarked => Kind::Chop,
            GatherMarked => Kind::Gather,
            PickMarked => Kind::Harvest,
            SiteWork(kind) => kind,
            _ => return None,
        },
    })
}

// Hauls must keep the whole source snapshot intact until pickup. Once the
// actor has collected it the in-flight cargo is the sole owner.
pub(super) fn reserve_haul<'a>(m: &Map, p: &'a Person, claims: &mut tools::Claims<'a>) {
    if !p.job().is_some_and(|j| matches!(j.action, LoadStockpile | TakeLoose)) { return; }
    let Some(src) = p.stock_trip.as_ref().map(|t| &t.source) else { return };
    if !matches!(src, Pickup::Drop(_) | Pickup::Debris(_)) { return; }
    let Some((k, loot)) = src.current(m) else { return };
    let lot = if matches!(src, Pickup::Drop(_)) { tools::Lot::Drop(k) } else { tools::Lot::Debris(k) };
    claims.add(lot, loot.item, loot.qty.into(), &p.name, IVec2::from_array(src.cell()));
}

impl Pickup {
    fn lot(&self, m: &Map) -> Option<tools::Lot> {
        match self {
            Self::Drop(_) => Some(tools::Lot::Drop(self.current(m)?.0)),
            Self::Debris(_) => Some(tools::Lot::Debris(self.current(m)?.0)),
            _ => None,
        }
    }
}

pub(crate) fn claimed_drops(m: &Map) -> impl Iterator<Item = &Drop> {
    m.objects.iter().filter(|o| !o.dead() && !o.undead()).filter_map(|o| {
        let worker = o.person.as_ref()?;
        if !matches!(worker.job()?.action, LoadStockpile | TakeLoose) { return None; }
        match &worker.stock_trip.as_ref()?.source {
            Pickup::Drop(drop) => Some(drop),
            _ => None,
        }
    })
}

pub(crate) fn claimed_drop(m: &Map, d: &Drop) -> bool {
    claimed_drops(m).any(|claimed| claimed == d)
}

fn collecting(p: &Person, source: &Pickup) -> bool {
    p.job().is_some_and(|job| matches!(job.action, LoadStockpile | TakeLoose))
        && p.stock_trip.as_ref().is_some_and(|trip| trip.source.same_source(source))
}

fn claims(m: &Map, except: Option<usize>, source: Option<&Pickup>) -> HashSet<[i32; 2]> {
    m.objects
        .iter()
        .enumerate()
        .filter(|(i, o)| Some(*i) != except && !o.dead() && !o.undead())
        .filter_map(|(_, o)| o.person.as_ref())
        .flat_map(|p| {
            let primary = if source.is_some_and(|source| collecting(p, source)) {
                None
            } else if let Some(job) = p.job().filter(|job| job.action == UnloadStockpile) {
                Some(job.at.to_array())
            } else {
                p.stock_trip.as_ref().and_then(|trip| trip.dest)
            };
            primary.into_iter().chain(p.stock_carry.iter().flat_map(|c| c.extra.iter().map(|e| e.1)))
        })
        .collect()
}

fn unload(
    m: &Map,
    routes: &Routes,
    position: Vec3,
    origin: [i32; 2],
    loot: &Loot,
    claimed: &HashSet<[i32; 2]>,
) -> Option<(Job, VecDeque<nav::Step>)> {
    unload_indexed(m, routes, position, origin, loot, claimed, None)
}

fn unload_indexed(
    m: &Map,
    routes: &Routes,
    position: Vec3,
    origin: [i32; 2],
    loot: &Loot,
    claimed: &HashSet<[i32; 2]>,
    piles: Option<&settlement::PileIndex>,
) -> Option<(Job, VecDeque<nav::Step>)> {
    let first = settlement::destination_with_index(m, origin, loot, claimed, piles)?;
    let mut reached = HashSet::new();
    let job = Job { action: UnloadStockpile, at: IVec2::from_array(first) };
    if let Some(path) = routes.storage_route(m, position, job.at, &mut reached) {
        return Some((job, path));
    }
    // A failed search already visited every reachable dry approach. Keep
    // storage priority and merging rules, but exclude all sealed cells at once.
    let mut excluded = claimed.clone();
    let garden = crate::town_storage::garden_stores(m).map(|(_,at,_)| at);
    for at in m.plan.zones.iter().filter(|z| z.stockpile()).flat_map(|z| z.cells.iter().copied()).chain(garden) {
        let cell = IVec2::from_array(at);
        if ![IVec2::ZERO, IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
            .into_iter().any(|d| reached.contains(&(cell + d)))
        {
            excluded.insert(at);
        }
    }
    let dest = settlement::destination_with_index(m, origin, loot, &excluded, piles)?;
    let next = Job { action: UnloadStockpile, at: IVec2::from_array(dest) };
    Some((next, routes.find(m, position, next)?))
}

// Find the largest quantity that one accepting cell can receive.
fn storage_count(m: &Map, source: [i32; 2], loot: &Loot, claimed: &HashSet<[i32; 2]>) -> Option<u16> {
    storage_count_indexed(m, source, loot, claimed, None)
}

fn storage_count_indexed(
    m: &Map, source: [i32; 2], loot: &Loot, claimed: &HashSet<[i32; 2]>,
    piles: Option<&settlement::PileIndex>,
) -> Option<u16> {
    if settlement::destination_with_index(m, source, loot, claimed, piles).is_some() { return Some(loot.qty); }
    if !stackable(loot) { return None; }
    let (mut low, mut high) = (0, loot.qty);
    while low + 1 < high {
        let mid = low + (high - low) / 2;
        let part = Loot { qty: mid, ..loot.clone() };
        if settlement::destination_with_index(m, source, &part, claimed, piles).is_some() { low = mid; }
        else { high = mid; }
    }
    (low > 0).then_some(low)
}

fn load(
    m: &Map,
    p: &Person,
    routes: &Routes,
    pickup: Pickup,
    loot: Loot,
    claimed: &HashSet<[i32; 2]>,
) -> Option<(Job, VecDeque<nav::Step>, Trip)> {
    load_indexed(m, p, routes, pickup, loot, claimed, None)
}

fn load_indexed(
    m: &Map,
    p: &Person,
    routes: &Routes,
    pickup: Pickup,
    loot: Loot,
    claimed: &HashSet<[i32; 2]>,
    piles: Option<&settlement::PileIndex>,
) -> Option<(Job, VecDeque<nav::Step>, Trip)> {
    if p.stock_carry.is_some() {
        return None;
    }
    let source = pickup.cell();
    if settlement::forbidden(m, source) {
        return None;
    }
    // Reject unavailable storage before inventory simulation or route finding.
    let sample = Loot { qty: 1, ..loot.clone() };
    settlement::destination_with_index(m, source, &sample, claimed, piles)?;
    let mut loot = loot;
    if matches!(pickup, Pickup::Drop(_)) && loot.qty > 1 {
        loot.qty = hand_load(p, &loot);
        loot.qty = storage_count_indexed(m, source, &loot, claimed, piles)?;
    }
    let job = Job {
        action: LoadStockpile,
        at: IVec2::from_array(source),
    };
    let path = pickup.path(m, routes, p.position, job)?;
    let arrival = path.back().map_or(p.position, |step| step.dest);
    let (delivery, _) = unload_indexed(m, routes, arrival, source, &loot, claimed, piles)?;
    Some((
        job,
        path,
        Trip {
            marked_only: false,
            source: pickup,
            dest: Some(delivery.at.to_array()),
        },
    ))
}

pub(super) fn valid(m: &Map, p: &Person, job: Job) -> bool {
    if let Some(area) = p.collection {
        if settlement::forbidden(m, job.at.to_array()) { return false; }
        if matches!(job.action, LoadStockpile | TakeLoose)
            && m.plan.zone_at(job.at.to_array()).is_some_and(|z| z.accepts(area.item))
        { return false; }
        if let Some(order) = order(job)
            && target(m, order).is_none_or(|i| !area.matches(&m.objects[i]))
        { return false; }
    }
    if let Some(order) = order(job) {
        return (p.issued || m.plan.orders.contains(&order))
            && if site::is_site_work(order.kind) {
                site::valid(m, order)
            } else {
                target(m, order).is_some()
            };
    }
    if matches!(job.action, LoadStockpile | TakeLoose) {
        return p.stock_trip.as_ref().is_some_and(|trip| {
            (!trip.marked_only || (p.needs.priorities[3] > 0 && if job.action == TakeLoose {
                m.plan.orders.iter().any(|&o| o.at == job.at.to_array()
                    && collection_source(m,o).is_some_and(|s| s.0.same_source(&trip.source)))
            } else { haul_mark(m, job.at) }))
                && !settlement::forbidden(m, trip.source.cell()) && trip.source.current(m).is_some()
        });
    }
    true
}

pub(super) fn collect_kill(m: &mut Map, p: &mut Person, first: usize, at: IVec2) {
    // Harvest appends only this kill's products. Never scoop up nearby loose goods.
    if p.stock_carry.is_some() || first == m.drops.len() {
        return;
    }
    let mut products = m.drops.drain(first..).map(|drop| drop.loot);
    p.stock_carry = Some(Cargo {
        origin: at.to_array(),
        loot: products.next().unwrap(),
        hunt: Some(products.collect()),
        extra: Vec::new(),
    });
}

pub(super) fn returning(p: &Person) -> bool {
    p.stock_carry.as_ref().is_some_and(|cargo| cargo.hunt.is_some())
}

impl Person {
    pub(crate) fn incoming_stock(&self, item: usize, reinforced: bool) -> u32 {
        let Some(c) = &self.stock_carry else { return 0 };
        std::iter::once(&c.loot)
            .chain(c.extra.iter().map(|(loot, _)| loot))
            .chain(c.hunt.iter().flatten())
            .filter(|l| l.item == item && (!reinforced || l.wear & crate::items::REINFORCED != 0))
            .map(|l| u32::from(l.qty))
            .sum()
    }
}

pub(super) fn drop_cargo(m: &mut Map, p: &mut Person) {
    if let Some(Cargo { loot, hunt, extra, .. }) = p.stock_carry.take() {
        for loot in std::iter::once(loot).chain(hunt.into_iter().flatten()).chain(extra.into_iter().map(|e| e.0)) {
            m.drops.push(Drop { loot, at: p.position.to_array(), embedded: None });
        }
    }
}

pub(super) fn finish_return(m: &mut Map, p: &mut Person, at: IVec2) {
    if let Some(cargo) = &mut p.stock_carry
        && cargo.loot.item == inventory::MEAT
    {
        let mut meat = [0, 0, u32::from(cargo.loot.qty)];
        storage::deposit(m, at, &mut meat);
        cargo.loot.qty = meat[2] as u16;
        if meat[2] == 0 {
            advance_bundle(p);
            // No remaining product had an accepting route when this trip began.
        }
    }
    drop_cargo(m, p);
}

fn advance_bundle(p: &mut Person) {
    let Some(cargo) = &mut p.stock_carry else { return };
    if let Some((next, _)) = cargo.extra.pop() {
        cargo.loot = next;
    } else if let Some(next) = cargo.hunt.as_mut().and_then(Vec::pop) {
        cargo.loot = next;
    } else {
        p.stock_carry = None;
    }
}

pub(super) fn finish(m: &mut Map, p: &mut Person, job: Job, routes: &Routes) -> (bool, Option<usize>) {
    let is_valid = valid(m, p, job);
    let issued = p.issued;
    let area = p.collection;
    let load = std::mem::take(&mut p.harvest_load);
    let trip = p.stock_trip.take();
    let marked_only = trip.as_ref().is_some_and(|t| t.marked_only);
    p.cancel();
    if !is_valid {
        return (false, None);
    }
    if let Some(order) = order(job) {
        if site::is_site_work(order.kind) {
            let result = site::finish(m, order, p.heading);
            if result.0 {
                m.plan.orders.retain(|entry| *entry != order);
            }
            return result;
        }
        let Some(i) = target(m, order) else {
            return (false, None);
        };
        if area.is_some() && !can_pick(p, &m.objects[i]) { return (false, None); }
        let mut output = match job.action {
            FellMarked => {
                harvest::fell_for_stockpile(&mut m.objects[i], p.heading);
                None
            }
            PickMarked if m.objects[i].kind == "Grain" => {
                m.objects[i].work_order = Some(0.);
                m.objects[i].tended = 0;
                Some((inventory::GRAIN, harvest::GRAIN_YIELD))
            }
            PickMarked if harvest::ripe_apples(&m.objects[i]) => harvest::take_apples(m, i),
            _ => harvest::take_bush(
                m,
                i,
                (crate::town_land::scatter(job.at.x, job.at.y) % 8) as usize,
            ),
        };
        if let Some((item, qty)) = output && let Some(area) = area {
            let (pack, taken) = pack_loot(p, &goods(item, qty));
            if taken > 0 { p.equipment.sync(&pack); }
            output = Some((item, qty - taken));
            continue_harvest(m, p, routes, area, issued, load, item, taken);
        }
        if let Some((item, qty)) = output
            && qty > 0
        {
            let at = center(job.at);
            let ground = m.tile(job.at.x, job.at.y).height as f32 * 0.25;
            harvest::product(m, vec3(at.x, ground, at.y), item, qty, 0);
        }
        m.plan.orders.retain(|entry| *entry != order);
        return (true, None);
    }
    match job.action {
        LoadStockpile | TakeLoose => {
            let Some(mut trip) = trip else {
                return (false, None);
            };
            let origin = trip.source.cell();
            if let Pickup::Nest(n) = &trip.source && n.base(m).distance_squared(p.position)>2.25*2.25 {
                return (false,None);
            }
            if let Pickup::River(find) = &trip.source && !find.in_reach(p.position) {
                return (false, None);
            }
            let Some((_, current)) = trip.source.current(m) else { return (false, None) };
            let qty;
            let mut pack = None;
            let mut separate = None;
            if job.action == TakeLoose {
                let (next, count) = pack_loot(p, &current);
                if count == 0 || !can_split(&trip.source, &current, count) { return (false, None); }
                pack = Some(next);
                qty = count;
            } else if let Some(cargo) = &p.stock_carry {
                let Some((count, dest, other)) = extra_load(m, p, routes, p.position, cargo, &current)
                    else { p.issued = issued; return (false, None) };
                if !can_split(&trip.source, &current, count) { return (false, None); }
                qty = count;
                trip.dest = Some(dest);
                separate = other;
            } else {
                let mut load = current.clone();
                if matches!(trip.source, Pickup::Drop(_)) { load.qty = hand_load(p, &current); }
                let claimed = claims(m, None, None);
                let Some(count) = storage_count(m, origin, &load, &claimed) else { return (false, None) };
                if !can_split(&trip.source, &current, count) { return (false, None); }
                load.qty = count;
                let Some((delivery, _)) = unload(m, routes, p.position, origin, &load, &claimed)
                    else { return (false, None) };
                trip.dest = Some(delivery.at.to_array());
                qty = count;
            }
            let Some(loot) = trip.source.take(m, qty) else { return (false, None) };
            if marked_only && let Some(inventory) = &pack {
                p.equipment.sync(inventory);
                prune_collections(m);
                return (true, None);
            }
            if !loose_pickups(m).any(|(pickup, _)| pickup.cell() == origin)
                && river::find(m, IVec2::from_array(origin)).is_none()
            {
                m.plan.orders.retain(|entry| {
                    entry.at != origin || !matches!(entry.kind, Kind::Haul | Kind::Gather)
                });
            }
            if let Some(pack) = pack {
                p.equipment.sync(&pack);
            } else {
                if let Some(cargo) = &mut p.stock_carry {
                    if let Some(dest) = separate {
                        cargo.extra.push((loot, dest));
                    } else {
                        cargo.loot.qty += loot.qty;
                    }
                } else {
                    p.stock_carry = Some(Cargo { origin, loot, hunt: None, extra: Vec::new() });
                }
                // Keep the destination claimed between pickup and next planning step.
                p.stock_trip = Some(trip);
                p.issued = issued;
            }
            let area = area.unwrap_or(Collection { anchor: job.at, item: current.item, harvest: None });
            next_collection(m, p, routes, area, issued, marked_only);
            if area.harvest.is_some() && !load.is_empty() {
                if p.job().is_some() {
                    p.harvest_load = load;
                } else {
                    send_harvest(m, p, routes, area, issued, load);
                }
            }
            (true, None)
        }
        UnloadStockpile => {
            let Some(cargo) = &p.stock_carry else { return (false, None) };
            if settlement::deposit(m, job.at.to_array(), cargo.loot.clone()).is_err() {
                return (false, None);
            }
            advance_bundle(p);
            p.issued = issued && p.stock_carry.is_some();
            (true, None)
        }
        _ => (false, None),
    }
}

pub(super) fn continue_haul(m: &Map, p: &mut Person, routes: &Routes) -> bool {
    let hunter = returning(p);
    if !p.issued && !hunter { return false; }
    let Some(cargo) = &mut p.stock_carry else { return false };
    let mut claimed = claims(m, None, None);
    claimed.extend(cargo.extra.iter().map(|e| e.1));
    let mut route = unload(m, routes, p.position, cargo.origin, &cargo.loot, &claimed);
    if let Some(rest) = &mut cargo.hunt {
        // Try each product before falling back to a store or the villager's home.
        for i in 0..rest.len() {
            if route.is_some() { break; }
            std::mem::swap(&mut cargo.loot, &mut rest[i]);
            route = unload(m, routes, p.position, cargo.origin, &cargo.loot, &claimed);
            if route.is_none() {
                std::mem::swap(&mut cargo.loot, &mut rest[i]);
            }
        }
        if route.is_none() {
            let home = ivec2(p.origin[0], p.origin[1]);
            route = storage::destinations(m, tile(p.position), [0, 0, 1])
                .into_iter().chain([home]).find_map(|at| {
                    let job = Job { action: Haul, at };
                    Some((job, routes.find(m, p.position, job)?))
                });
        }
    }
    if let Some((job, path)) = route {
        p.assign(job);
        p.issued = true;
        p.path = path;
        true
    } else {
        p.issued = false;
        if hunter { p.delay = 1.; }
        hunter
    }
}

pub(super) fn plan(m: &Map, p: &mut Person, routes: &Routes, taken: &HashSet<IVec2>, through: u8) -> bool {
    let mut claimed = claims(m, None, None);
    if let Some(cargo) = &p.stock_carry { claimed.extend(cargo.extra.iter().map(|e| e.1)); }
    if let Some(cargo) = &p.stock_carry
        && let Some((job, path)) = unload(m, routes, p.position, cargo.origin, &cargo.loot, &claimed)
    {
        p.assign(job);
        p.path = path;
        return true;
    }
    if plan_marks(m, p, routes, taken, false, through) {
        return true;
    }
    if p.stock_carry.is_some() { return false; }
    if (m.plan.zones.is_empty() && !m.plan.orders.iter().any(|o| matches!(o.kind, Kind::Haul | Kind::Collect(_)))) || !p.allows(p.needs.priorities[3]) || p.needs.priorities[3] > through {
        return false;
    }
    let marked: HashSet<_> = m
        .plan
        .orders
        .iter()
        .filter(|order| matches!(order.kind, Kind::Haul | Kind::Gather | Kind::Collect(_)))
        .map(|order| order.at)
        .collect();
    plan_pickups(m, p, routes, taken, &marked, &claimed, false)
}

fn mining_kind(kind: Kind) -> bool {
    matches!(kind, Kind::Mine | Kind::Cut(_) | Kind::Tunnel(_) | Kind::Slice(_, _))
}

pub(super) fn is_mining(job: Job) -> bool {
    matches!(job.action, SiteWork(kind) if mining_kind(kind))
}

// Normal mining competes with other marks by priority and distance.
// First and last get a separate pass before and after routine work.
pub(super) fn mining_pass(
    m: &Map, p: &mut Person, routes: &Routes, taken: &HashSet<IVec2>, rank: u8,
) -> bool {
    p.mine_priority == rank && p.stock_carry.is_none()
        && plan_marks(m, p, routes, taken, true, rank)
}

pub(super) fn requested_marks(m: &Map, p: &mut Person, routes: &Routes, taken: &HashSet<IVec2>) -> bool {
    plan_marks(m, p, routes, taken, false, 3)
        || p.mine_priority != 0 && plan_marks(m, p, routes, taken, true, 3)
}

fn plan_marks(
    m: &Map, p: &mut Person, routes: &Routes, taken: &HashSet<IVec2>, mining_only: bool, through: u8,
) -> bool {
    let here = tile(p.position);
    let priority = |job: &Job| {
        if is_mining(*job) { p.mine_priority } else { p.needs.priorities[job.action.skill().unwrap()] }
    };
    let mut jobs: Vec<_> = m
        .plan
        .orders
        .iter()
        .copied()
        .filter(|order| {
            if mining_kind(order.kind) { mining_only || p.mine_priority == 2 } else { !mining_only }
        })
        .filter_map(|order| work_job(m, order))
        .filter(|job| {
            !taken.contains(&job.at) && p.permits_job(*job) && (1..=through).contains(&priority(job))
        })
        .collect();
    jobs.sort_by_key(|job| {
        (
            priority(job),
            (here - job.at).length_squared(),
        )
    });
    // Resume beyond blocked marks on the next planning pass. Mining has
    // a separate pass, so an unreachable mine cannot displace gathering.
    let cursor = usize::from(mining_only);
    let start = std::mem::take(&mut p.mark_cursor[cursor]);
    let start = if start < jobs.len() { start } else { 0 };
    let began = std::time::Instant::now();
    for (index, job) in jobs.into_iter().enumerate().skip(start) {
        if index > start && began.elapsed().as_millis() >= 6 {
            p.mark_cursor[cursor] = index;
            break;
        }
        let mut collection = None;
        if matches!(job.action, PickMarked | GatherMarked)
            && let Some(i) = order(job).and_then(|mark| target(m, mark))
        {
            let o = &m.objects[i];
            if harvest::bush_ready(o) || harvest::ripe_apples(o) || o.kind == "Grain" {
                if settlement::forbidden(m, job.at.to_array()) || !can_pick(p, o) { continue; }
                collection = Some(Collection { anchor: job.at, item: product_item(o), harvest: Some(job.action) });
            }
        }
        if let Some((supplies,from))=tools::trip(m,p,routes,job.action)
            && let Some(path) = routes.find(m, from, job) {
            p.assign(job);
            p.collection = collection;
            supplies.start(p,path);
            return true;
        }
    }
    false
}

fn haul_mark(m: &Map, at: IVec2) -> bool {
    m.plan.orders.contains(&Order { kind: Kind::Haul, at: at.to_array() })
}

// Only interrupt after validating both legs and an unclaimed storage cell.
pub(super) fn interrupt_for_haul(
    m: &Map, p: &mut Person, routes: &Routes, taken: &HashSet<IVec2>,
    marked: &HashSet<[i32; 2]>, dt: f32,
) -> bool {
    if marked.is_empty() {
        p.pickup_cursor[1] = 0;
        p.haul_retry = 0.;
        return false;
    }
    // Idle workers compare painted hauling with all other roles in the planner.
    // Interrupt lower ranks only, never higher work, personal care or a delivery.
    if p.drafted || p.needs.priorities[3] == 0
        || p.job().is_none_or(|job| {
            !matches!(job.action, Walk | Sit | Chat | Play | LoadStockpile)
                && p.work_rank(job).is_none_or(|current| current <= p.needs.priorities[3])
        })
    {
        return false;
    }
    // A worker already approaching the newly marked stack owns its reservation.
    if let Some(job) = p.job()
        && job.action == LoadStockpile && haul_mark(m, job.at)
        && let Some(trip) = &mut p.stock_trip
    {
        trip.marked_only = true;
        p.issued = true;
        return false;
    }
    if p.stock_carry.is_some() || !p.harvest_load.is_empty() {
        // Finish delivering goods already in hand before taking another order.
        return false;
    }
    p.haul_retry -= dt;
    if p.haul_retry > 0. || marked.iter().all(|at| taken.contains(&IVec2::from_array(*at))) {
        return false;
    }
    if plan_pickups(m, p, routes, taken, marked, &claims(m, None, None), true) {
        p.haul_retry = 0.;
        return true;
    }
    // Blocked orders must not force a full path search every frame.
    p.haul_retry = 0.5;
    false
}

fn plan_pickups(
    m: &Map, p: &mut Person, routes: &Routes, taken: &HashSet<IVec2>,
    marked: &HashSet<[i32; 2]>, claimed: &HashSet<[i32; 2]>, marked_only: bool,
) -> bool {
    let here = tile(p.position);
    let _phase = crate::frame_stats::phase(2);
    // Inventory collection is an order even when no stockpile exists. Reuse
    // the simulation's routes and reservations instead of rebuilding on click.
    let supplies = tools::Claims::read(m);
    let collect_orders: Vec<_> = m.plan.orders.iter().copied()
        .filter(|o| matches!(o.kind, Kind::Collect(_))).collect();
    let collecting_cells: HashSet<_> = collect_orders.iter().map(|o| o.at).collect();
    let began = std::time::Instant::now();
    let n = collect_orders.len();
    for offset in 0..n {
        let index = p.pickup_cursor[2] % n;
        p.pickup_cursor[2] = (index + 1) % n;
        let order = collect_orders[index];
        if offset > 0 && began.elapsed().as_millis() >= 6 {
            p.pickup_cursor[2] = index;
            break;
        }
        let at = IVec2::from_array(order.at);
        if taken.contains(&at) || settlement::forbidden(m,order.at) { continue; }
        let Some(LooseSnapshot(source, loot)) = collection_source(m,order) else { continue };
        if source.lot(m).is_some_and(|lot| supplies.locked(lot, loot.item) > 0) { continue; }
        let (_, qty) = pack_loot(p, &loot);
        if qty == 0 || !can_split(&source, &loot, qty) { continue; }
        let job = Job { action: TakeLoose, at };
        let Some(path) = source.path(m,routes,p.position,job) else { continue };
        p.assign(job);
        p.path = path;
        p.issued = true;
        p.stock_trip = Some(Trip { source, dest: None, marked_only: true });
        return true;
    }
    if marked_only && marked.len() == collecting_cells.len() { return false; }
    let river_goods = marked.iter().filter_map(|&at| {
        let find = river::find(m, IVec2::from_array(at))?;
        Some((Pickup::River(find), river_loot(find)))
    });
    // Rank lightweight references. Clone a drop only when trying its route.
    let extra: Vec<_> = harvest::haulable_debris(m)
        .filter(|(i, _, loot)| supplies.locked(tools::Lot::Debris(*i), loot.item) == 0)
        .map(|(i, _, loot)| (Pickup::Debris(m.debris[i].clone()), loot))
        .chain(river_goods).collect();
    let drops = m.drops.iter().enumerate().filter(|(i, d)| loose(d)
        && supplies.locked(tools::Lot::Drop(*i), d.loot.item) == 0)
        .map(|(i, d)| (i, at_drop(d)));
    let others = extra.iter().enumerate().map(|(i, (source, _))| (m.drops.len() + i, source.cell()));
    let mut pickups: Vec<_> = drops.chain(others).filter_map(|(i, at)| {
        let unmarked = !marked.contains(&at);
        let cell = IVec2::from_array(at);
        if collecting_cells.contains(&at) || (marked_only && unmarked) || taken.contains(&cell) { return None; }
        Some((unmarked, (here - cell).length_squared(), at, i))
    }).collect();
    // Original index preserves the stable order of pickups sharing a tile.
    pickups.sort_unstable();
    let piles = (pickups.len() > 1).then(|| settlement::PileIndex::new(m));
    // Spread expensive failed searches across planning passes. Resume where
    // we stopped so a blocked shoreline cannot starve farther reachable goods.
    let cursor = usize::from(marked_only);
    let start = p.pickup_cursor[cursor];
    p.pickup_cursor[cursor] = 0;
    let start = if start < pickups.len() { start } else { 0 };
    let began = std::time::Instant::now();
    for (offset, (_, _, _, i)) in pickups.into_iter().enumerate().skip(start) {
        if offset > start && began.elapsed().as_millis() >= 6 {
            p.pickup_cursor[cursor] = offset;
            break;
        }
        let (pickup, loot) = if let Some(d) = m.drops.get(i) {
            (Pickup::Drop(d.clone()), d.loot.clone())
        } else {
            extra[i - m.drops.len()].clone()
        };
        if let Some((job, path, mut trip)) = load_indexed(m, p, routes, pickup, loot, claimed, piles.as_ref()) {
            p.assign(job);
            trip.marked_only = marked_only || haul_mark(m, job.at);
            p.issued = trip.marked_only;
            p.path = path;
            p.stock_trip = Some(trip);
            return true;
        }
    }
    false
}

fn goods(item: usize, qty: u16) -> Loot {
    Loot { item, qty, origin: 0, wear: 0, fish: None, pack: None }
}

fn product_item(o: &Object) -> usize {
    if o.kind == "Healwort" { inventory::HERB }
    else if o.kind == "Cotton" { inventory::COTTON }
    else if o.kind == "Grain" { inventory::GRAIN }
    else if harvest::ripe_apples(o) { inventory::APPLE }
    else if harvest::fruit(o) == Fruit::Ripe { harvest::berry_item(o) }
    else { inventory::STICK }
}

fn field_item(m: &Map, at: IVec2) -> Option<usize> {
    if settlement::crop_work(m, at.to_array()) != Some(settlement::CropWork::Harvest) { return None; }
    m.objects.iter().find(|o| o.pos() == at && settlement::is_crop(&o.kind)
        && o.mine_floor.is_none() && o.group == 0 && o.level == 0
        && o.elevation == 0. && !o.decor && !o.dead()).map(product_item)
}

pub(super) fn field_collection(m: &Map, p: &Person, at: IVec2) -> Result<Collection, String> {
    let item = field_item(m, at).ok_or("Crop no longer ready")?;
    if settlement::forbidden(m, at.to_array()) { return Err("That crop is forbidden".into()); }
    if pack_loot(p, &goods(item, 1)).1 == 0 { return Err("No room in inventory".into()); }
    Ok(Collection { anchor: at, item, harvest: Some(HarvestGrowing) })
}

pub(super) fn finish_field(m: &mut Map, p: &mut Person, routes: &Routes, job: Job) -> bool {
    let issued = p.issued;
    let load = std::mem::take(&mut p.harvest_load);
    let area = p.collection;
    p.cancel();
    let Some(area) = area else { return false };
    if field_item(m, job.at) != Some(area.item) || settlement::forbidden(m, job.at.to_array())
        || pack_loot(p, &goods(area.item, 1)).1 == 0 { return false; }
    let first = m.drops.len();
    if !settlement::finish_crop(m, job.at.to_array(), settlement::CropWork::Harvest) { return false; }
    if let Some(drop) = m.drops.get_mut(first) {
        let (pack, count) = pack_loot(p, &drop.loot);
        p.equipment.sync(&pack);
        drop.loot.qty -= count;
        if drop.loot.qty == 0 { m.drops.remove(first); }
        continue_harvest(m, p, routes, area, issued, load, area.item, count);
    }
    true
}

// Only track the new yield. Cancelling any leg leaves it in the real inventory.
fn continue_harvest(
    m: &Map, p: &mut Person, routes: &Routes, area: Collection, issued: bool,
    mut load: Vec<(usize, u16)>, item: usize, count: u16,
) {
    if count > 0 {
        if let Some((_, n)) = load.iter_mut().find(|(id, _)| *id == item) {
            *n += count;
        } else {
            load.push((item, count));
        }
    }
    if issued || (!p.sleep_time(m) && p.hunger.min(p.energy).min(p.needs.water) > 15.) {
        next_collection(m, p, routes, area, issued, false);
    }
    if p.job().is_some() {
        p.harvest_load = load;
    } else {
        send_harvest(m, p, routes, area, issued, load);
    }
}

fn send_harvest(
    m: &Map, p: &mut Person, routes: &Routes, area: Collection, issued: bool,
    mut load: Vec<(usize, u16)>,
) {
    let claimed = claims(m, None, None);
    let origin = area.anchor.to_array();
    while let Some((item, count)) = load.pop() {
        // Watch milling and planting draw from chest and camp grain stocks.
        if item == inventory::GRAIN && m.colony.watch_mode {
            for at in storage::destinations(m, tile(p.position), [0, count.into(), 0]) {
                if at != IVec2::from_array(m.colony.store)
                    && !m.objects.iter().any(|o| o.kind == "Chest" && o.relocate_to.is_none() && o.contains(at))
                { continue; }
                let job = Job { action: Haul, at };
                if let Some(path) = routes.find(m, p.position, job) {
                    p.assign(job);
                    p.path = path;
                    p.issued = issued;
                    p.collection = Some(area);
                    load.push((item, count));
                    p.harvest_load = load;
                    return;
                }
            }
        }
        let mut f = crate::Fighter::new(0.);
        p.equipment.apply(&mut f);
        let Some(mut loot) = take_yield(&mut f, item, count) else { continue };
        let Some(qty) = storage_count(m, origin, &loot, &claimed) else { continue };
        loot.qty = qty;
        if let Some((job, path)) = unload(m, routes, p.position, origin, &loot, &claimed) {
            if count > qty { load.push((item, count - qty)); }
            load.push((item, qty));
            p.assign(job);
            p.path = path;
            p.issued = issued;
            p.collection = Some(area);
            p.harvest_load = load;
            return;
        }
    }
}

// Simulate removal on a copy. Split loads when food aged during the trip.
fn take_yield(f: &mut crate::Fighter, item: usize, count: u16) -> Option<Loot> {
    let mut loot = goods(item, 0);
    for _ in 0..count {
        let unit = if let Some(slot) = f.bag.iter().enumerate().position(|(i, id)|
            inventory::is_pocket(i) && *id == Some(item)
                && (loot.qty == 0 || f.wear_at(i) == loot.wear))
        {
            f.take_drop(slot, true)?
        } else {
            let Some((bag, slot)) = (0..2).find_map(|bag| f.contents(bag).into_iter()
                .find(|(_, l)| l.item == item && (loot.qty == 0 || l.wear == loot.wear))
                .map(|(i, _)| (bag, i))) else { break };
            f.pull(bag, slot, true)?
        };
        loot.wear = unit.wear;
        loot.qty += unit.qty;
    }
    (loot.qty > 0).then_some(loot)
}

pub(super) fn deliver_harvest(m: &mut Map, p: &mut Person, routes: &Routes, job: Job) {
    let mut load = std::mem::take(&mut p.harvest_load);
    let issued = p.issued;
    let area = p.collection;
    p.cancel();
    let (Some(area), Some((item, count))) = (area, load.pop()) else { return };
    let mut f = crate::Fighter::new(0.);
    p.equipment.apply(&mut f);
    // Commit the inventory change only after the destination accepts the goods.
    if let Some(loot) = take_yield(&mut f, item, count) {
        if count > loot.qty { load.push((item, count - loot.qty)); }
        let count = loot.qty;
        if job.action == Haul {
            let mut grain = [0, u32::from(count), 0];
            storage::deposit(m, job.at, &mut grain);
            if grain[1] > 0 {
                p.equipment.apply(&mut f);
                take_yield(&mut f, item, count - grain[1] as u16);
                load.push((item, grain[1] as u16));
            }
            p.equipment.sync(&f);
        } else if settlement::deposit(m, job.at.to_array(), loot).is_ok() {
            p.equipment.sync(&f);
        } else {
            load.push((item, count));
        }
    }
    if !load.is_empty() { send_harvest(m, p, routes, area, issued, load); }
}

fn berries(item: usize) -> bool {
    matches!(item, inventory::BERRIES..=inventory::BLACKBERRIES)
}

impl Collection {
    pub(super) fn resumable(&self, m: &Map) -> bool {
        m.inside(self.anchor) && self.item < crate::items::NAMES.len()
            && matches!(self.harvest, None | Some(Harvest | GatherMarked | PickMarked | HarvestGrowing))
    }

    fn matches(self, o: &Object) -> bool {
        if !harvest::bush_ready(o) && !harvest::ripe_apples(o)
            && !(o.kind == "Grain" && work(o).is_some_and(|j| j.action == Harvest))
        { return false; }
        let item = product_item(o);
        item == self.item || berries(self.item) && berries(item)
    }
}

fn can_pick(p: &Person, o: &Object) -> bool {
    pack_loot(p, &goods(product_item(o), 1)).1 > 0
}

fn stackable(loot: &Loot) -> bool {
    loot.pack.is_none() && loot.fish.is_none()
        && crate::items::CATALOG.get(loot.item).is_some_and(|def| def.stack)
}

fn can_split(source: &Pickup, loot: &Loot, qty: u16) -> bool {
    qty == loot.qty || matches!(source, Pickup::Drop(_)) && stackable(loot)
}

// Use the same transfers as the inventory screen. Never strip condition or payload.
fn fit(f: &mut crate::Fighter, loot: &Loot) -> u16 {
    let mut left = loot.qty;
    let mut chunk = left;
    while left > 0 {
        let part = Loot { qty: chunk, ..loot.clone() };
        if crate::town_pack::receive_ground(f, part.clone(), None).is_some()
            || f.put_in(0, part.clone()).is_some() || f.put_in(1, part).is_some()
        {
            left -= chunk;
            chunk = left.min(chunk);
        } else if chunk > 1 && stackable(loot) {
            chunk /= 2;
        } else { break; }
    }
    loot.qty - left
}

fn pack_loot(p: &Person, loot: &Loot) -> (crate::Fighter, u16) {
    let mut f = crate::Fighter::new(0.);
    p.equipment.apply(&mut f);
    let n = fit(&mut f, loot);
    (f, n)
}

// Keep the existing two-handed haul for a single bulky item.
fn hand_load(p: &Person, loot: &Loot) -> u16 {
    if loot.qty <= 1 || !stackable(loot) { return loot.qty; }
    pack_loot(p, &Loot { qty: loot.qty.min(75), ..loot.clone() }).1.max(1)
}

fn extra_load(m: &Map, p: &Person, routes: &Routes, arrival: Vec3, cargo: &Cargo, next: &Loot)
    -> Option<(u16, [i32; 2], Option<[i32; 2]>)>
{
    if cargo.hunt.is_some() || cargo.loot.item != next.item { return None; }
    let (mut f, n) = pack_loot(p, &cargo.loot);
    if n != cargo.loot.qty { return None; }
    for (loot, _) in &cargo.extra {
        if fit(&mut f, loot) != loot.qty { return None; }
    }
    let count = fit(&mut f, next).min(75);
    if count == 0 { return None; }
    let mut claimed = claims(m, None, None);
    claimed.extend(cargo.extra.iter().map(|e| e.1));
    if stackable(next) && stackable(&cargo.loot) && cargo.loot.wear == next.wear {
        let qty = count.min(75u16.saturating_sub(cargo.loot.qty));
        let mut combined = cargo.loot.clone();
        combined.qty += qty;
        if qty > 0 && let Some(total) = storage_count(m, cargo.origin, &combined, &claimed)
            && total > cargo.loot.qty
        {
            combined.qty = total;
            if let Some((job, _)) = unload(m, routes, arrival, cargo.origin, &combined, &claimed) {
                return Some((total - cargo.loot.qty, job.at.to_array(), None));
            }
        }
    }
    // Non-stackable goods and distinct conditions require separate storage cells.
    let (first, _) = unload(m, routes, arrival, cargo.origin, &cargo.loot, &claimed)?;
    claimed.insert(first.at.to_array());
    let mut second = Loot { qty: count, ..next.clone() };
    second.qty = storage_count(m, cargo.origin, &second, &claimed)?;
    let (other, _) = unload(m, routes, arrival, cargo.origin, &second, &claimed)?;
    Some((second.qty, first.at.to_array(), Some(other.at.to_array())))
}

fn kind_is_full(p: &Person, area: Collection) -> bool {
    // Gear, fish and bags need the actual item's state to determine whether they fit.
    let one = goods(area.item, 1);
    if !stackable(&one) || berries(area.item) || area.item == inventory::MEAT
        || area.item == inventory::COOKED_MEAT { return false; }
    let Some(cargo) = &p.stock_carry else { return pack_loot(p, &one).1 == 0 };
    let (mut f, n) = pack_loot(p, &cargo.loot);
    if n < cargo.loot.qty { return true; }
    for (loot, _) in &cargo.extra {
        if fit(&mut f, loot) < loot.qty { return true; }
    }
    fit(&mut f, &Loot { qty: 1, ..cargo.loot.clone() }) == 0
}

fn next_collection(m: &Map, p: &mut Person, routes: &Routes, area: Collection, issued: bool, marked_only: bool) {
    let Collection { anchor, item, harvest: action } = area;
    let reserved: HashSet<_> = m.objects.iter().filter_map(|o| o.person.as_ref()?.job().map(|j| j.at)).collect();
    const RADIUS: i32 = 8;
    let field = (!issued && action == Some(HarvestGrowing)).then(|| m.plan.area_at(anchor.to_array())).flatten();
    let same_field = |at: IVec2| field.is_some_and(|z| z.cells.contains(&at.to_array()));
    let available = |at: IVec2| ((at - anchor).length_squared() <= RADIUS * RADIUS || same_field(at))
        && !reserved.contains(&at) && !settlement::forbidden(m, at.to_array());
    if kind_is_full(p, area) { return; }
    let mut choices = Vec::new();
    // A direct gather includes nearby loose sticks as well as ready, bare bushes.
    // Keep marked jobs limited to the player's explicit cells.
    if action.is_none() || issued && action == Some(GatherMarked) && item == inventory::STICK {
        let loose_at = |at: IVec2| available(at)
            && !m.plan.orders.iter().any(|o| o.at == at.to_array() && matches!(o.kind,Kind::Collect(_)))
            && (!marked_only || haul_mark(m, at))
            && !m.plan.zone_at(at.to_array()).is_some_and(|z| z.accepts(area.item));
        let supplies = tools::Claims::read(m);
        for (k, drop) in m.drops.iter().enumerate() {
            let at = IVec2::from_array(at_drop(drop));
            if drop.loot.item == item && loose(drop) && loose_at(at)
                && supplies.locked(tools::Lot::Drop(k), item) == 0 {
                choices.push((at, Some((Pickup::Drop(drop.clone()), drop.loot.clone()))));
            }
        }
        for (index, pos, loot) in harvest::haulable_debris(m) {
            if loot.item == item && loose_at(tile(pos))
                && supplies.locked(tools::Lot::Debris(index), item) == 0 {
                choices.push((tile(pos), Some((Pickup::Debris(m.debris[index].clone()), loot))));
            }
        }
        for x in -RADIUS..=RADIUS {
            for z in -RADIUS..=RADIUS {
                let at = anchor + ivec2(x, z);
                if let Some(find) = river::find(m, at)
                    && find.item == item && loose_at(at)
                    && (issued || m.plan.orders.iter().any(|o| o.at == at.to_array()
                        && matches!(o.kind, Kind::Gather | Kind::Haul)))
                {
                    choices.push((at, Some((Pickup::River(find), river_loot(find)))));
                }
            }
        }
    }
    if let Some(action) = action {
        for (index, o) in m.objects.iter().enumerate() {
            let at = ivec2(o.x, o.z);
            if !available(at) { continue; }
            let eligible = if action == HarvestGrowing {
                settlement::is_crop(&o.kind) && product_item(o) == item && field_item(m, at) == Some(item) && can_pick(p, o)
            } else {
                let Some(mark) = order(Job { action, at }) else { continue };
                area.matches(o) && can_pick(p, o)
                    && !settlement::in_growing_zone(m, at.to_array())
                    && !m.plan.orders.iter().any(|o| o.at == mark.at && o.kind != mark.kind)
                    && (issued || m.plan.orders.contains(&mark))
                    && target(m, mark) == Some(index)
            };
            if eligible { choices.push((at, None)); }
        }
    }
    let origin = tile(p.position);
    choices.sort_by_key(|(at, source)| ((*at - origin).length_squared(), source.is_none(), at.to_array()));
    let began = std::time::Instant::now();
    for (at, choice) in choices {
        // Extra items are optional. A costly miss should not delay delivery.
        if began.elapsed().as_millis() >= 6 { break; }
        let action = match choice {
            None => action.expect("only harvest jobs add plants"),
            Some(_) if p.stock_carry.is_some() => LoadStockpile,
            Some(_) => TakeLoose,
        };
        let job = Job { action, at };
        let (path, trip) = if let Some((source, loot)) = choice {
            // Incidental collection may reach from shore. Only enter water for ordered goods.
            let path = match &source {
                Pickup::River(find) => {
                    let marked = m.plan.orders.iter().any(|o| o.at == at.to_array()
                        && matches!(o.kind, Kind::Gather | Kind::Haul));
                    routes.river_path(m, p.position, *find, marked)
                }
                _ => source.path(m, routes, p.position, job),
            };
            let Some(path) = path else { continue };
            let dest = if let Some(cargo) = &p.stock_carry {
                let arrival = path.back().map_or(p.position, |step| step.dest);
                let Some((qty, dest, _)) = extra_load(m, p, routes, arrival, cargo, &loot) else { continue };
                if !can_split(&source, &loot, qty) { continue; }
                Some(dest)
            } else {
                let (_, count) = pack_loot(p, &loot);
                if count == 0 || !can_split(&source, &loot, count) { continue; }
                None
            };
            (path, Some(Trip { source, dest, marked_only }))
        } else {
            let Some(path) = routes.find(m, p.position, job) else { continue };
            (path, None)
        };
        p.assign(job);
        p.path = path;
        p.stock_trip = trip;
        p.collection = Some(area);
        p.issued = issued;
        return;
    }
}

// A click without a selected actor prefers idle villagers, then nearby routine workers.
// Never replace explicit orders or interrupt a delivery.
pub(crate) fn assign_nearby(
    m: &mut Map, cell: [i32; 2], assign: impl Fn(&mut Map, usize) -> Result<String, String>,
) -> Result<String, String> {
    let at = center(IVec2::from_array(cell));
    let mut workers = Vec::new();
    for (i, o) in m.objects.iter().enumerate() {
        let Some(p) = o.person.as_deref() else { continue };
        if o.kind == "Villager" && !o.dead() && !o.undead() && !p.controlled && !p.drafted
            && !p.issued && !p.stay && !p.treating && !p.defending && p.stock_trip.is_none()
            && !p.holds_stock() && !p.holds_furniture() && p.sleeping_bed().is_none()
        {
            workers.push((p.job().is_some(), p.position.xz().distance_squared(at), i));
        }
    }
    workers.sort_by(|a,b| a.0.cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
    let mut reason = "No villager available for this task".to_owned();
    for (_, _, i) in workers {
        match assign(m, i) {
            Ok(message) => return Ok(message),
            Err(message) => reason = message,
        }
    }
    Err(reason)
}

pub(crate) fn direct_pickup(
    m: &mut Map,
    actor: usize,
    target: LooseTarget,
    haul: bool,
) -> Result<String, String> {
    let object = m.objects.get(actor)
        .filter(|o| o.kind == "Villager" && !o.dead() && !o.undead())
        .ok_or("Select a living villager")?;
    let mut person = object.person.clone()
        .unwrap_or_else(|| Box::new(Person::new(m, object, actor)));
    if person.controlled || person.drafted {
        return Err("Leave direct control or undraft to pick up goods".into());
    }
    let LooseSnapshot(source, loot) = pickup_snapshot(m, target).ok_or("Item unavailable")?;
    let at = source.cell();
    if let Some(lot) = source.lot(m)
        && let Some(reason) = tools::Claims::except(m, None, None, Some(actor)).blocked(lot, loot.item, m)
        && !m.objects.iter().filter_map(|o| o.person.as_deref()).any(|q| collecting(q, &source))
    {
        return Err(reason);
    }
    if settlement::forbidden(m, at) {
        return Err("That stack is forbidden".into());
    }
    let mut routes = Routes::default();
    routes.rebuild(m, 0);
    let (job, path, trip) = if haul {
        let claimed = claims(m, Some(actor), Some(&source));
        load(m, &person, &routes, source, loot, &claimed).ok_or("No reachable stockpile for that stack")?
    } else {
        let (_, count) = pack_loot(&person, &loot);
        if count == 0 || !can_split(&source, &loot, count) {
            return Err("No room in inventory for that item".into());
        }
        let job = Job { action: TakeLoose, at: IVec2::from_array(at) };
        let path = source.path(m, &routes, person.position, job).ok_or("No route to item")?;
        (job, path, Trip { source, dest: None, marked_only: false })
    };
    let mut prior = None;
    for (i, object) in m.objects.iter_mut().enumerate() {
        if i != actor && let Some(other) = object.person.as_mut()
            && collecting(other, &trip.source)
        {
            prior = Some(other.name.clone());
            other.cancel();
        }
    }
    drop_cargo(m, &mut person);
    person.stay = false;
    person.assign(job);
    person.path = path;
    person.stock_trip = Some(trip);
    person.issued = true;
    let name = person.name.clone();
    m.objects[actor].person = Some(person);
    let mut message = format!("{name} · {}", job.action.label());
    if let Some(owner) = prior { message.push_str(&format!(" · Reassigned from {owner}")); }
    Ok(message)
}

pub(crate) fn direct(m: &mut Map, actor: usize, at: [i32; 2], kind: Option<Kind>) -> String {
    direct_to(m, actor, at, kind, None)
}

pub(super) fn direct_to(m: &mut Map, actor: usize, at: [i32; 2], kind: Option<Kind>, floor: Option<usize>) -> String {
    let Some(object) = m.objects.get(actor) else {
        return "Select a villager".into();
    };
    if object.kind != "Villager" || object.dead() || object.undead() {
        return "Select a living villager".into();
    }
    if object.person.as_ref().is_some_and(|p| p.controlled) {
        return "Leave direct control to issue orders".into();
    }
    if kind == Some(Kind::Gather) && river::find(m, IVec2::from_array(at)).is_some() {
        return direct_pickup(m, actor, LooseTarget::River(IVec2::from_array(at)), false)
            .unwrap_or_else(|reason| reason);
    }
    let mut routes = Routes::default();
    routes.rebuild(m, 0);
    let mut person = object
        .person
        .clone()
        .unwrap_or_else(|| Box::new(Person::new(m, object, actor)));
    let mut supplies=tools::SupplyRoute::default();
    let (job, path, trip) = if let Some(kind) = kind {
        if let Some(job) = work_job(m, Order { kind, at }) {
            if let Some(v) = &object.injuries {
                let ability = crate::town_health::clinical::body_function(v);
                if ability.manipulation <= 0. { return "Needs a usable arm and hand".into(); }
                if ability.walk <= 0. && (tile(person.position) - job.at).length_squared() > 2 {
                    return format!("Cannot walk to {}, {}", at[0], at[1]);
                }
            }
            let Some((route,from))=tools::trip(m,&person,&routes,job.action) else {
                return format!("Need reachable {}", crate::items::NAMES[tools::required(job.action,&person).unwrap()]);
            };
            supplies=route;
            let Some(path) = routes.find(m, from, job) else {
                return format!("No route to work at {}, {}",at[0],at[1]);
            };
            (job, path, None)
        } else if matches!(kind, Kind::Haul | Kind::Gather) {
            if settlement::forbidden(m, at) {
                return "That stack is forbidden".into();
            }
            let river_good = river::find(m, IVec2::from_array(at))
                .map(|find| (Pickup::River(find), river_loot(find)));
            let Some((job, path, trip)) = loose_pickups(m)
                .chain(river_good)
                .filter(|(pickup, _)| pickup.cell() == at)
                .find_map(|(pickup, loot)| {
                    let claimed = claims(m, Some(actor), Some(&pickup));
                    load(m, &person, &routes, pickup, loot, &claimed)
                })
            else {
                return "No reachable stockpile for that stack".into();
            };
            (job, path, Some(trip))
        } else {
            return "No work available there".into();
        }
    } else {
        let job = Job {
            action: Walk,
            at: IVec2::from_array(at),
        };
        let path = match floor {
            Some(index) => routes.floor_path(m, person.position, index),
            None => routes.find(m, person.position, job),
        };
        let Some(path) = path else {
            return "No route there".into();
        };
        (job, path, None)
    };
    let collection = order(job).filter(|o| matches!(o.kind, Kind::Gather | Kind::Harvest))
        .and_then(|o| target(m, o).map(|i| (o, &m.objects[i])));
    let collection = if let Some((_, object)) = collection {
        if settlement::forbidden(m, at) { return "That resource is forbidden".into(); }
        if !can_pick(&person, object) { return "No room in inventory".into(); }
        Some(Collection { anchor: job.at, item: product_item(object), harvest: Some(job.action) })
    } else { None };
    let mut prior = None;
    if kind.is_some() {
        let conflicts = |other: &Person| {
            other.job() == Some(job) && order(job).is_some()
                || trip.as_ref().is_some_and(|trip| collecting(other, &trip.source))
        };
        for (i, object) in m.objects.iter_mut().enumerate() {
            if i != actor && let Some(other) = object.person.as_mut() && conflicts(other) {
                prior = Some(other.name.clone());
                other.cancel();
            }
        }
    }
    drop_cargo(m, &mut person);
    person.stay = false;
    person.assign(job);
    supplies.start(&mut person,path);
    person.stock_trip = trip;
    person.collection = collection;
    person.issued = true;
    let name = person.name.clone();
    m.objects[actor].person = Some(person);
    let mut message = format!("{name} · {}", job.action.label());
    if let Some(owner) = prior { message.push_str(&format!(" · Reassigned from {owner}")); }
    message
}
pub(super) fn render_cargo(
    mut commands: Commands,
    town: Res<Town>,
    kit: Res<crate::art::LootKit>,
    wood: Res<harvest::Models>,
    mut rendered: Local<HashMap<usize, (Entity, usize)>>,
    mut transforms: Query<&mut Transform, With<CarriedStock>>,
) {
    let mut seen = HashSet::new();
    if town.active {
        for (i, o) in town.map.objects.iter().enumerate() {
            let Some(person) = o.person.as_ref().filter(|_| !o.dead()) else {
                continue;
            };
            let Some(cargo) = person.stock_carry.as_ref() else {
                continue;
            };
            let item = cargo.loot.item;
            let Some(name) = crate::items::NAMES.get(item) else {
                continue;
            };
            let facing = Quat::from_rotation_y(person.heading);
            let at =
                person.position + facing * Person::stock_grip(person.stock_reach().unwrap_or(0.));
            let pose = Transform::from_translation(at)
                .with_rotation(facing)
                .with_scale(Vec3::splat(0.48));
            seen.insert(i);
            if let Some(&(id, carried)) = rendered.get(&i) {
                if carried == item
                    && let Ok(mut transform) = transforms.get_mut(id)
                {
                    *transform = pose;
                    continue;
                }
                commands.entity(id).try_despawn();
            }
            let id = commands
                .spawn((
                    CarriedStock,
                    crate::settlement_ui::CargoOwner(i),
                    crate::town::TownRoot,
                    pose,
                    Visibility::Inherited,
                ))
                .id();
            if let Some(parts) = wood.preview(name) {
                for part in parts {
                    part.place(&mut commands, id, Vec3::ZERO);
                }
            } else {
                kit.spawn_loot(&mut commands, id, item);
            }
            rendered.insert(i, (id, item));
        }
    }
    rendered.retain(|i, (entity, _)| {
        if seen.contains(i) {
            true
        } else {
            commands.entity(*entity).try_despawn();
            false
        }
    });
}

#[derive(Component)]
pub(super) struct CarriedStock;

#[cfg(test)]
mod tests {
    use super::*;

    fn equipped_worker(m: &Map, index: usize) -> Person {
        let mut p = Person::new(m, &m.objects[index], index);
        let mut f = crate::Fighter::new(0.);
        p.equipment.apply(&mut f);
        for slot in 0..20 { f.take_slot(slot); }
        f.store(inventory::PICKAXE, 1, None, 0).unwrap();
        f.store(inventory::SHOVEL, 1, None, 0).unwrap();
        f.store(inventory::AXE, 1, None, 0).unwrap();
        p.equipment.sync(&f);
        p
    }

    fn clearing() -> Town {
        let mut town = Town {
            map: Map::blank(16),
            ..default()
        };
        town.map.colony.fauna = crate::town_fauna::wilderness();
        town.map.objects.push(Object::at("Villager", -2, 0, 0));
        town.map.objects.push(Object::at("Villager", 0, -2, 0));
        for i in 0..2 {
            let worker = equipped_worker(&town.map, i);
            town.map.objects[i].person = Some(Box::new(worker));
        }
        town.map.plan.zones.push(settlement::Zone {
            id: 1,
            name: "Wood yard".into(),
            cells: [[3, 2], [4, 2], [5, 2], [6, 2]].into(),
            priority: 2,
            color: 0,
            allow: [true, false, false, false, false],
            allow_items: None,
            pasture: false, growing: None,
            hidden: false,
        });
        town
    }

    #[test]
    fn fitted_cave_stairs_mark_from_surface_and_are_dismantled_from_the_landing() {
        let mut town = clearing();
        town.map.cell(ivec2(0, 1)).height = -7;
        town.map.cell(ivec2(0, 2)).height = -12;
        let mut stair = Object::at("Stairs", 0, 0, 0);
        assert!(crate::construction::fit_terrain_access(&town.map, &mut stair, IVec2::ZERO, 0));
        let index = town.map.objects.len();
        town.map.objects.push(stair.clone());

        assert_eq!(site::mark_deconstruction(&mut town.map, index), Ok(true));
        town.map.view_floor = Some(-6);
        assert_eq!(site::mark_deconstruction(&mut town.map, index), Ok(false));
        let order = town.map.plan.orders[0];
        assert!(order.visible(&town.map, Some(-6)));
        assert!(work_job(&town.map, order).is_some());
        town.map = serde_json::from_slice(&serde_json::to_vec(&town.map).unwrap()).unwrap();
        let mut edit = Edit::default();
        test_advance(&mut town, &mut edit, 300);
        assert!(!town.map.objects.contains(&stair));
        assert!(town.map.objects.iter().all(|o| o.kind != "Stairs"));
        assert!(town.map.plan.orders.is_empty());
        assert_eq!(town.map.tile(0, 2).height, -12);
    }

    #[test]
    fn mining_side_layers_can_extend_below_the_workers_feet() {
        use crate::settlement::{paint, Tool};

        let mut town = clearing();
        let mut edit = Edit::default();
        for x in 1..=2 {
            town.map.cell(ivec2(x, 0)).height = 8;
        }
        // Start on the face, then add three layers below the neighboring ground.
        town.map.mine_top = Some(2);
        town.map.cut_steps = 5;
        paint(&mut town.map, Tool::Mine, None, [1, 0], [2, 0]);
        // Queue another exposed layer on the same columns.
        town.map.mine_top = Some(3);
        town.map.cut_steps = 1;
        paint(&mut town.map, Tool::Mine, None, [1, 0], [2, 0]);
        assert_eq!(town.map.plan.orders.len(), 4);

        test_advance(&mut town, &mut edit, 400);

        assert!(town.map.plan.orders.is_empty(), "{:?}", town.map.plan.orders);
        for x in 1..=2 {
            let tile = town.map.tile(x, 0);
            assert_eq!(tile.height, 8);
            assert_eq!(tile.cavity(0), Some([-3, 3]));
        }
    }

    #[test]
    fn mining_one_layer_roof_and_individual_slices_survive_reload() {
        use crate::settlement::{Tool,paint};
        let mut town=clearing();
        let mut edit=Edit::default();
        paint(&mut town.map,Tool::Stairs,None,[0,0],[0,0]);
        test_advance(&mut town,&mut edit,150);
        town.map.mine_top=Some(-1);
        town.map.view_floor=Some(-13);
        town.map.cut_steps=12;
        paint(&mut town.map,Tool::Mine,None,[1,0],[2,0]);
        test_advance(&mut town,&mut edit,350);
        assert!(town.map.plan.orders.is_empty());
        for x in 1..=2 {
            let t=town.map.tile(x,0);
            assert!(t.has_floor(0) && t.has_floor(-13));
            assert_eq!(t.cavity(-1),None);
            assert_eq!(t.cavity(-2),Some([-13,-1]));
        }
        town.map.cut_steps=1;
        let mut routes=Routes::default();
        for top in (-11..=-1).rev() {
            town.map.mine_top=Some(top);
            town.map.view_floor=Some(top-1);
            paint(&mut town.map,Tool::Mine,None,[0,1],[0,1]);
            // Keep the live route cache. Reinitializing it cancels work each tick.
            for _ in 0..400 {
                advance_clock(&mut town,&mut edit,&mut routes,0.1,&[]);
                if town.map.plan.orders.is_empty() {break;}
            }
            assert!(town.map.plan.orders.is_empty(),"unfinished {:?}",town.map.plan.orders);
            let t=town.map.tile(0,1);
            assert_eq!(t.cavity(top-1),Some([top-1,-1]));
            assert_eq!(t.height,0);
        }
        let mut saved:Map=serde_json::from_slice(&serde_json::to_vec(&town.map).unwrap()).unwrap();
        assert!(saved.tiles.iter_mut().all(|t|t.migrate_mine()));
        assert!(saved.tile(0,1).has_floor(-12));
        assert_eq!(saved.cell(ivec2(0,1)).carve(-12,-1),0);
        assert!(saved.tile(0,1).cavity(-1).is_none());
    }

    #[test]
    fn mining_full_block_then_three_flights_and_second_level_base() {
        use crate::settlement::{Tool,paint};
        let mut town=clearing();
        let mut edit=Edit::default();
        town.map.cut_steps=12;
        paint(&mut town.map,Tool::Mine,None,[-3,1],[-3,1]);
        test_advance(&mut town,&mut edit,300);
        assert_eq!(town.map.tile(-3,1).height,-12);
        town.map.stair_flights=3;
        paint(&mut town.map,Tool::Stairs,None,[0,0],[0,0]);
        test_advance(&mut town,&mut edit,500);
        assert_eq!(town.map.tile(0,0).underground,vec![-12,-24,-36]);
        crate::settlement_ui::change_floor(&mut town,&mut edit,true);
        crate::settlement_ui::change_floor(&mut town,&mut edit,true);
        assert_eq!(town.map.view_floor,Some(-24));
        paint(&mut town.map,Tool::Mine,None,[1,0],[3,1]);
        test_advance(&mut town,&mut edit,800);
        let m=&mut town.map;
        assert!(m.plan.orders.is_empty());
        assert_eq!(m.tile(3,1).underground,vec![-24]);
        let piece=|name,x,z| {
            let mut o=Object::at(name,x,z,0);
            o.mine_floor=Some(-24);
            o
        };
        assert!(!m.allowed(&piece("Bed",0,0)));
        assert!(!m.allowed(&piece("Bed",3,1)));
        assert!(m.place(piece("Floor",3,0)).is_some());
        let bed=m.place(piece("Bed",3,0)).unwrap();
        assert!(m.place(piece("Chest",1,1)).is_some());
        assert!(!m.allowed(&piece("Chair",1,1)));
        assert!(m.place(Object::at("Chest",1,1,0)).is_some());
        let restored:Map=serde_json::from_slice(&serde_json::to_vec(m).unwrap()).unwrap();
        assert_eq!(restored.base(&restored.objects[bed]),-6.);
        let mut r=Routes::default();
        r.rebuild(&restored,1);
        let (target,path)=r.bed(&restored,vec3(0.5,0.,0.5),None).unwrap();
        assert_eq!(target,bed);
        assert_eq!(path.back().unwrap().dest.y,-6.);
        let surface=Job{at:ivec2(3,0),action:Walk};
        assert!(r.find(&restored,vec3(0.5,0.,0.5),surface).unwrap().iter().all(|s|s.dest.y==0.));
    }

    #[test]
    fn mining_two_levels_keep_surface_paths_and_separate_work_faces() {
        use crate::settlement::{Tool,paint};
        let mut town=clearing();
        let mut edit=Edit::default();
        for (level,x) in [(0,0),(-12,2)] {
            town.map.view_floor=(level!=0).then_some(level);
            paint(&mut town.map,Tool::Stairs,None,[x,0],[x,0]);
            test_advance(&mut town,&mut edit,220);
            assert!(town.map.tile(x,0).stairs_from(level),"stairs {level}");
            town.map.view_floor=Some(level-12);
            paint(&mut town.map,Tool::Mine,None,[0,0],[3,0]);
            test_advance(&mut town,&mut edit,500);
            assert!(town.map.plan.orders.is_empty(),"orders {:?}",town.map.plan.orders);
        }
        let mut m:Map=serde_json::from_slice(&serde_json::to_vec(&town.map).unwrap()).unwrap();
        let mut r=Routes::default();
        r.rebuild(&m,1);
        let job=Job{at:ivec2(3,0),action:Walk};
        let start=vec3(-0.5,0.,0.5);
        let path=r.find(&m,start,job).unwrap();
        assert!(path.iter().all(|s|s.dest.y==0.));
        for h in [-12,-24] {
            m.view_floor=Some(h);
            let path=r.find(&m,start,job).unwrap();
            assert_eq!(path.back().unwrap().dest.y,h as f32*0.25);
            let mut last=start;
            for s in path {
                assert!((s.dest.y-last.y).abs()<=0.26);
                last=s.dest;
            }
            m.view_floor=None;
            assert_eq!(r.find(&m,last,job).unwrap().back().unwrap().dest.y,0.);
        }
        let haul=Job{at:ivec2(3,0),action:LoadStockpile};
        let deep=vec3(3.5,-5.96,0.5);
        let haul_path=r.pickup_path(&m,start,haul,deep).unwrap();
        assert_eq!(haul_path.back().unwrap().dest.y,-6.);
        m.cell(ivec2(2,0)).stairs.clear();
        r.rebuild(&m,2);
        m.view_floor=Some(-24);
        assert!(r.find(&m,start,job).is_none());
        assert!(r.pickup_path(&m,start,haul,deep).is_none());
    }

    #[test]
    fn mining_legacy_roof_restores_surface() {
        let mut tile:crate::town::Tile=serde_json::from_str(r#"{"height":-8,"roof_top":4,"kind":"Path"}"#).unwrap();
        assert!(tile.migrate_mine());
        assert_eq!(tile.height,4);
        assert!(tile.has_floor(-8));
        assert!(!tile.can_excavate(-10));
    }

    #[test]
    fn mining_tunnel_advances_from_open_face_and_survives_reload() {
        use crate::settlement::{Tool, paint};
        let mut town = clearing();
        let mut edit = Edit::default();
        for x in 1..=4 {
            for z in -2..=2 {
                town.map.cell(ivec2(x,z)).height = 12;
            }
        }
        town.map.view_floor=Some(0);
        paint(&mut town.map, Tool::Mine, None, [0,0], [3,0]);
        assert_eq!(town.map.plan.orders.len(),3);
        assert!(!site::valid(&town.map,Order {kind:Kind::Tunnel(0),at:[2,0]}));
        town.map = serde_json::from_slice(&serde_json::to_vec(&town.map).unwrap()).unwrap();
        test_advance(&mut town, &mut edit, 300);
        assert!(town.map.plan.orders.is_empty());
        for x in 1..=3 {
            let t = town.map.tile(x,0);
            assert_eq!(t.height,12);
            assert!(t.has_floor(0));
            assert_eq!(town.map.tile(x,1).height,12);
        }
        assert_eq!(town.map.drops.iter().filter(|d| d.loot.item==inventory::ROCK)
            .map(|d| d.loot.qty).sum::<u16>(),27);
    }

    #[test]
    fn mining_down_keeps_a_step_out_and_moves_loose_stone() {
        use crate::settlement::{Tool, paint};
        let mut town = clearing();
        let mut edit = Edit::default();
        for end in [[2,0],[1,0]] {
            paint(&mut town.map,Tool::Mine,None,[1,0],end);
            test_advance(&mut town,&mut edit,150);
        }
        assert_eq!(town.map.tile(1,0).height,-2);
        assert_eq!(town.map.tile(2,0).height,-1);
        assert_eq!(town.map.drops.iter().filter(|d| at_drop(d)==[1,0]
            && (d.at[1]+0.46).abs()<0.001).count(),2);
        paint(&mut town.map,Tool::Mine,None,[1,0],[1,0]);
        assert!(town.map.plan.orders.is_empty());
    }

    #[test]
    fn mining_order_yields_haulable_stone_and_respects_forbidden_pickups() {
        use crate::settlement::{Tool, paint};
        let mut town = clearing();
        let mut edit = Edit::default();
        let at = [1, 0];
        town.map.objects.push(Object::at("Rock", at[0], at[1], 0));
        paint(&mut town.map, Tool::Mine, None, at, at);
        test_advance(&mut town, &mut edit, 140);
        assert!(!town.map.objects.iter().any(|o| o.kind == "Rock"));
        assert!(town.map.plan.orders.is_empty());
        let stones = |map: &Map, inside_stockpile| {
            map.drops
                .iter()
                .filter(|d| {
                    d.loot.item == inventory::ROCK
                        && map.plan.zone_at(at_drop(d)).is_some() == inside_stockpile
                })
                .map(|d| d.loot.qty)
                .sum::<u16>()
        };
        assert_eq!(stones(&town.map, false), 4);
        paint(&mut town.map, Tool::Forbid, None, at, at);
        town.map.plan.zones[0].allow[1] = true;
        assert_eq!(
            direct(&mut town.map, 0, at, Some(Kind::Haul)),
            "That stack is forbidden"
        );
        test_advance(&mut town, &mut edit, 100);
        assert_eq!(stones(&town.map, false), 4);
        paint(&mut town.map, Tool::Claim, None, at, at);
        test_advance(&mut town, &mut edit, 450);
        assert!(!settlement::forbidden(&town.map, at));
        assert_eq!(stones(&town.map, true), 4);
    }

    #[test]
    fn marked_trees_fall_and_two_workers_move_all_logs_to_stockpile() {
        let mut town = clearing();
        let mut edit = Edit::default();
        for at in [[0, 0], [-1, 3]] {
            town.map.objects.push(Object::at("Tree", at[0], at[1], 0));
            town.map.plan.orders.push(Order {
                kind: Kind::Chop,
                at,
            });
        }
        let stored_logs = |map: &Map| {
            map.drops
                .iter()
                .filter(|drop| {
                    drop.loot.item == inventory::LOG && map.plan.zone_at(at_drop(drop)).is_some()
                })
                .map(|drop| drop.loot.qty)
                .sum::<u16>()
        };
        let mut routes = Routes::default();
        let mut raised_axe = false;
        let mut axe_follow_through = false;
        for _ in 0..200 {
            simulate(&mut town, &mut edit, &mut routes, 0.1);
            for person in town.map.objects.iter().filter_map(|o| o.person.as_ref()) {
                if let Some(WorkPose::Chop(swing)) = person.work_pose(&town.map) {
                    assert!(person.path.is_empty());
                    raised_axe |= (0.65..0.82).contains(&swing);
                    axe_follow_through |= (0.32..0.50).contains(&swing);
                }
            }
        }
        assert!(raised_axe && axe_follow_through);
        assert!(town.map.plan.orders.is_empty());
        assert!(!town.map.objects.iter().any(harvest::tree));
        let logs_on_ground = town
            .map
            .drops
            .iter()
            .filter(|drop| drop.loot.item == inventory::LOG)
            .map(|drop| drop.loot.qty)
            .sum::<u16>();
        let logs_in_transit = town
            .map
            .objects
            .iter()
            .filter_map(|o| o.person.as_ref()?.stock_carry.as_ref())
            .filter(|cargo| cargo.loot.item == inventory::LOG)
            .map(|cargo| cargo.loot.qty)
            .sum::<u16>();
        assert_eq!(logs_on_ground + logs_in_transit, 4);
        for _ in 0..30 {
            if stored_logs(&town.map) == 4 {
                break;
            }
            test_advance(&mut town, &mut edit, 20);
        }
        assert_eq!(stored_logs(&town.map), 4, "{:?}", town.map.drops);
    }

    #[test]
    fn gather_and_right_click_store_legacy_logs_and_general_items() {
        let mut town = clearing();
        let mut edit = Edit::default();
        town.map.plan.zones[0].allow = [true; 5];
        let tree_index = town.map.objects.len();
        let mut tree = Object::at("Tree", -1, 1, 0);
        let ray = Ray3d::new(Vec3::Y, Dir3::NEG_Y);
        for _ in 0..3 {
            harvest::chop(&mut tree, ray);
        }
        town.map.objects.push(tree);
        let (removed, _) = harvest::advance_growth(&mut town.map, 1.);
        assert_eq!(removed, vec![tree_index]);
        town.map.objects.remove(tree_index);
        let logs: Vec<_> = harvest::haulable_debris(&town.map)
            .map(|(_, position, loot)| (tile(position).to_array(), loot.item))
            .collect();
        assert_eq!(logs.len(), 2);
        assert!(logs.iter().all(|&(_, item)| item == inventory::LOG));
        assert!(direct(&mut town.map, 0, logs[0].0, Some(Kind::Gather)).contains("Collecting"));
        town.map.plan.orders.push(Order {
            kind: Kind::Gather,
            at: logs[1].0,
        });
        harvest::product(&mut town.map, vec3(0.5, 0., -0.5), inventory::CLOTH, 3, 0);
        town.map.plan.orders.push(Order {
            kind: Kind::Gather,
            at: [0, -1],
        });

        test_advance(&mut town, &mut edit, 800);
        assert!(town.map.plan.orders.is_empty());
        assert!(town.map.debris.is_empty());
        for (item, expected) in [(inventory::LOG, 2), (inventory::CLOTH, 3)] {
            let stored = town
                .map
                .drops
                .iter()
                .filter(|drop| {
                    drop.loot.item == item && town.map.plan.zone_at(at_drop(drop)).is_some()
                })
                .map(|drop| drop.loot.qty)
                .sum::<u16>();
            assert_eq!(stored, expected);
        }
    }

    #[test]
    fn directed_forage_poses_only_after_arrival_and_stops_when_canceled() {
        for (kind, order, apples) in [
            ("Red berry bush", Kind::Gather, false),
            (harvest::APPLE_TREE, Kind::Harvest, true),
        ] {
            let at = [3, -4];
            let mut town = clearing();
            town.map.objects.push(Object::at(kind, at[0], at[1], 0));
            assert!(direct(&mut town.map, 0, at, Some(order)).contains("Rowan"));
            {
                let person = town.map.objects[0].person.as_ref().unwrap();
                assert!(!person.path.is_empty());
                assert_eq!(person.work_pose(&town.map), None);
            }

            let mut edit = Edit::default();
            let mut routes = Routes::default();
            let found = (0..250).any(|_| {
                simulate(&mut town, &mut edit, &mut routes, 0.05);
                let person = town.map.objects[0].person.as_ref().unwrap();
                matches!(person.work_pose(&town.map),
                    Some(WorkPose::Forage { progress, apples: orchard })
                        if progress > 0.3 && orchard == apples)
            });
            assert!(found, "{kind}");
            town.map.objects[0].person.as_mut().unwrap().cancel();
            assert_eq!(
                town.map.objects[0]
                    .person
                    .as_ref()
                    .unwrap()
                    .work_pose(&town.map),
                None
            );
            assert!(town.map.drops.is_empty());
        }
    }

    #[test]
    fn bush_gather_continues_to_loose_sticks_but_spares_ripe_bushes() {
        let mut town = clearing();
        let m = &mut town.map;
        m.plan.zones.clear();
        m.objects.truncate(1);
        for x in [0, 2, 3] {
            m.objects.push(Object::at("Red berry bush", x, 0, 0));
        }
        for i in [1, 2] { harvest::take_bush(m, i, 0).unwrap(); }
        harvest::product(m, vec3(1.5, 0., 0.5), inventory::STICK, 1, 0);
        direct(m, 0, [0, 0], Some(Kind::Gather));
        test_advance(&mut town, &mut Edit::default(), 180);
        assert!(town.map.drops.is_empty(), "{:?}, {}", town.map.drops, town.map.objects[0].person.as_ref().unwrap().activity());
        assert_eq!(town.map.objects.iter().filter(|o| harvest::bush_ready(o)).count(), 1);
        assert!(town.map.objects.iter().any(|o| harvest::bush_ready(o) && o.x == 3
            && harvest::fruit(o) == Fruit::Ripe));
        assert!(crate::town_health::fighter(&town.map.objects[0]).carried(&[inventory::STICK]).is_some());
    }

    #[test]
    fn rock_pickup_fills_pockets_without_taking_other_goods_or_crossing_radius() {
        let mut town = clearing();
        let m = &mut town.map;
        m.objects.truncate(1);
        m.plan.zones.clear();
        for (x, item, qty) in [(-2, inventory::ROCK, 2), (0, inventory::ROCK, 50),
            (-1, inventory::CLOTH, 1), (7, inventory::ROCK, 1)] {
            harvest::product(m, vec3(x as f32 + 0.5, 0., 0.5), item, qty, 0);
        }
        direct_pickup(m, 0, LooseTarget::Drop(0), false).unwrap();
        let worker = m.objects[0].person.as_ref().unwrap();
        let capacity = pack_loot(worker, &goods(inventory::ROCK, 52)).1;
        assert!((3..52).contains(&capacity));
        test_advance(&mut town, &mut Edit::default(), 100);
        let restored: Map = serde_json::from_slice(&serde_json::to_vec(&town.map).unwrap()).unwrap();
        let mut f = crate::town_health::fighter(&restored.objects[0]);
        assert_eq!(std::iter::from_fn(|| f.carried(&[inventory::ROCK])).count(), capacity as usize);
        assert_eq!(restored.drops.len(), 3);
        assert_eq!(restored.drops[0].loot.qty, 52 - capacity);
        assert_eq!(restored.drops[1].loot.item, inventory::CLOTH);
        assert_eq!(at_drop(&restored.drops[2]), [7, 0]);
    }

    #[test]
    fn separate_haul_items_survive_interruption_and_save() {
        let mut town = clearing();
        let m = &mut town.map;
        m.objects.truncate(1);
        m.plan.zones[0].allow = [true; 5];
        for x in [-2, 0] {
            harvest::product(m, vec3(x as f32 + 0.5, 0., 0.5), inventory::TORCH, 1, 0);
        }
        direct_pickup(m, 0, LooseTarget::Drop(0), true).unwrap();
        let mut routes = Routes::default();
        let mut edit = Edit::default();
        for _ in 0..100 {
            simulate(&mut town, &mut edit, &mut routes, 0.1);
            if town.map.drops.is_empty() { break; }
        }
        assert!(town.map.drops.is_empty());
        let mut restored: Map = serde_json::from_slice(&serde_json::to_vec(&town.map).unwrap()).unwrap();
        let mut worker = restored.objects[0].person.take().unwrap();
        drop_cargo(&mut restored, &mut worker);
        assert_eq!(restored.drops.len(), 2);
        assert!(restored.drops.iter().all(|d| d.loot.item == inventory::TORCH && d.loot.qty == 1));
    }

    #[test]
    fn stick_menu_fills_remaining_room_and_leaves_excess() {
        let mut town = clearing();
        let m = &mut town.map;
        m.plan.zones.clear();
        m.objects.truncate(1);
        let mut worker = equipped_worker(m, 0);
        // Keep all capacity in one pocket stack before freeing three units.
        worker.equipment.pack = None;
        worker.equipment.waist = None;
        let (mut pack, capacity) = pack_loot(&worker, &goods(inventory::STICK, 1000));
        assert!(capacity > 3);
        assert_eq!(pack.wood[2], capacity);
        for _ in 0..3 {
            let slot = pack.bag.iter().position(|&id| id == Some(inventory::STICK)).unwrap();
            assert_eq!(pack.take_drop(slot, true).unwrap().item, inventory::STICK);
        }
        worker.equipment.sync(&pack);
        m.objects[0].person = Some(Box::new(worker));
        for (x, count) in [(1, 1), (0, 5), (2, 1)] {
            harvest::product(m, vec3(x as f32 + 0.5, 0., 0.5), inventory::STICK, count, 0);
        }
        m.plan.forbidden.insert([2, 0]);
        let clicked = context::Target::Loose(LooseTarget::Drop(0));
        let command = context::Command::Pick(false);
        assert!(context::options(m, 0, clicked).unwrap().1.iter().any(|e| e.command == command));
        context::issue(m, 0, clicked, command).unwrap();
        assert_eq!(m.objects[0].person.as_ref().unwrap().job().unwrap().at, ivec2(1, 0));
        test_advance(&mut town, &mut Edit::default(), 100);
        let m = &mut town.map;
        assert_eq!(m.drops.iter().map(|d| (at_drop(d), d.loot.qty)).collect::<Vec<_>>(),
            vec![([0, 0], 3), ([2, 0], 1)]);
        assert_eq!(pack_loot(m.objects[0].person.as_ref().unwrap(), &goods(inventory::STICK, 1)).1, 0);
        assert!(context::issue(m, 0, clicked, command).is_err());
        m.drops.clear();
        assert!(context::issue(m, 0, clicked, command).is_err());
    }

    #[test]
    fn painted_haul_interrupts_enabled_workers_and_skips_unmarked_neighbors() {
        let mut town = clearing();
        let m = &mut town.map;
        m.objects.push(Object::at("Villager", 1, 1, 0));
        let mut routes = Routes::default();
        routes.rebuild(m, 0);
        for (i, priority) in [1, 3, 0].into_iter().enumerate() {
            let mut p = Person::new(m, &m.objects[i], i);
            p.needs.priorities[3] = priority;
            p.assign(Job { action: Rest, at: tile(p.position) });
            m.objects[i].person = Some(Box::new(p));
        }
        for x in -3..=0 {
            harvest::product(m, vec3(x as f32 + 0.5, 0., 1.5), inventory::STICK, 1, 0);
        }
        settlement::paint(m, settlement::Tool::Haul, None, [-3, 1], [-1, 1]);
        let mut edit = Edit::default();
        simulate(&mut town, &mut edit, &mut routes, 0.1);
        let jobs: Vec<_> = town.map.objects.iter().map(|o| o.person.as_ref().unwrap().job().unwrap()).collect();
        assert_eq!(jobs[0].action, LoadStockpile);
        assert_eq!(jobs[1].action, LoadStockpile);
        assert_ne!(jobs[0].at, jobs[1].at);
        assert_eq!(jobs[2].action, Rest);
        for _ in 0..300 {
            simulate(&mut town, &mut edit, &mut routes, 0.1);
            if town.map.plan.orders.is_empty() { break; }
        }
        assert!(town.map.plan.orders.is_empty());
        assert!(town.map.drops.iter().any(|d| at_drop(d) == [0, 1]));
        assert!(town.map.objects.iter().all(|o| {
            let p = o.person.as_ref().unwrap();
            !p.issued || p.job().is_none_or(|j| j.action != LoadStockpile)
        }));
    }

    #[test]
    fn stick_haul_collects_before_unloading_and_leaves_stored_goods() {
        let mut town = clearing();
        let m = &mut town.map;
        m.objects.truncate(1);
        for (x, z) in [(-2, 0), (-1, 0), (3, 2)] {
            harvest::product(m, vec3(x as f32 + 0.5, 0., z as f32 + 0.5), inventory::STICK, 1, 0);
        }
        direct_pickup(m, 0, LooseTarget::Drop(0), true).unwrap();
        let mut edit = Edit::default();
        let mut routes = Routes::default();
        let mut combined = false;
        for _ in 0..160 {
            simulate(&mut town, &mut edit, &mut routes, 0.1);
            let p = town.map.objects[0].person.as_ref().unwrap();
            combined |= p.stock_carry.as_ref().is_some_and(|cargo| cargo.loot.qty == 2);
        }
        assert!(combined);
        assert_eq!(town.map.drops.len(), 1);
        assert_eq!(at_drop(&town.map.drops[0]), [3, 2]);
        assert_eq!(town.map.drops[0].loot.qty, 3);
    }

    #[test]
    fn deep_river_marks_allow_swimming_and_a_dry_delivery() {
        let mut town = clearing();
        let m = &mut town.map;
        let zones = std::mem::take(&mut m.plan.zones);
        *m = Map::blank(50);
        m.plan.zones = zones;
        m.plan.zones[0].allow = [true; 5];
        m.objects.push(Object::at("Villager", 5, 0, 0));
        for x in 7..=17 {
            for z in -1..=10 {
                let cell = m.cell(ivec2(x, z));
                cell.kind = "Water".into();
                cell.depth = 4;
            }
        }
        let mut routes = Routes::default();
        routes.rebuild(m, 0);
        let start = vec3(5.5, 0., 0.5);
        for at in [ivec2(12, 5), ivec2(13, 1)] {
            let find = river::find(m, at).unwrap();
            assert_eq!(find.item, inventory::ROCK);
            assert!(routes.river_path(m, start, find, false).is_none());
            let path = routes.river_path(m, start, find, true).unwrap();
            let end = path.back().unwrap().dest;
            assert!(end.y < -0.9 && find.in_reach(end));
            let mut interrupted = Person::new(m, &m.objects[0], 0);
            interrupted.position = end;
            assert!(routes.return_to_bank(m, &mut interrupted));
            assert_eq!(m.water_depth(tile(interrupted.path.back().unwrap().dest)), 0);
            m.plan.orders.push(Order { kind: Kind::Gather, at: at.to_array() });
        }
        direct_pickup(m, 0, LooseTarget::River(ivec2(12, 5)), true).unwrap();
        test_advance(&mut town, &mut Edit::default(), 600);
        assert!(town.map.gathered.contains(&[12, 5]));
        assert!(town.map.gathered.contains(&[13, 1]));
        assert!(town.map.drops.iter().any(|d| d.loot.item == inventory::ROCK && d.loot.qty >= 2));
    }

    #[test]
    fn direct_pickup_takes_clicked_drop_without_stockpile() {
        let mut town = clearing();
        town.map.plan.zones.clear();
        let m = &mut town.map;
        let at = vec3(1.5, 0., 0.5);
        harvest::product(m, at, inventory::CLOTH, 3, 0);
        harvest::product(m, at, inventory::STICK, 2, 0);
        let clicked = LooseTarget::Drop(1);
        assert!(pickup_snapshot(m, clicked) != pickup_snapshot(m, LooseTarget::Drop(0)));
        m.plan.forbidden.insert([1, 0]);
        assert!(direct_pickup(m, 0, clicked, false).is_err());
        m.plan.forbidden.clear();
        assert!(direct_pickup(m, 0, clicked, true).is_err());
        direct_pickup(m, 0, clicked, false).unwrap();
        assert_eq!(m.drops.len(), 2);
        assert!(!m.objects[0].person.as_ref().unwrap().path.is_empty());
        let mut edit = Edit::default();
        test_advance(&mut town, &mut edit, 80);
        assert_eq!(town.map.drops.len(), 1);
        assert_eq!(town.map.drops[0].loot.item, inventory::CLOTH);
        let saved = serde_json::to_vec(&town.map).unwrap();
        let restored: Map = serde_json::from_slice(&saved).unwrap();
        let mut fighter = crate::town_health::fighter(&restored.objects[0]);
        let stick_count: u16 = std::iter::from_fn(|| fighter.carried(&[inventory::STICK]))
            .map(|loot| loot.qty).sum();
        assert_eq!(stick_count, 2);
    }

    #[test]
    fn direct_marked_work_transfers_to_selected_villager() {
        let mut town = clearing();
        let m = &mut town.map;
        let at = [0, 0];
        m.objects.push(Object::at("Red berry bush", at[0], at[1], 0));
        let kind = Some(Kind::Harvest);
        assert!(direct(m, 0, at, kind).contains("Harvest"));
        assert!(direct(m, 1, at, kind).contains("Harvest"));
        assert!(m.objects[0].person.as_ref().unwrap().job().is_none());
        let worker = m.objects[1].person.as_ref().unwrap();
        assert!(worker.issued);
        assert_eq!(worker.job().unwrap().at.to_array(), at);
    }

    #[test]
    fn direct_haul_survives_save_with_cargo_and_deleted_destination() {
        let mut town = clearing();
        let mut edit = Edit::default();
        harvest::product(&mut town.map, vec3(-1.5, 0., 0.5), inventory::STICK, 7, 0);
        assert!(direct(&mut town.map, 0, [-2, 0], Some(Kind::Haul)).contains("Collecting"));
        for _ in 0..30 {
            test_advance(&mut town, &mut edit, 1);
            if town.map.objects[0]
                .person
                .as_ref()
                .is_some_and(|p| p.stock_carry.is_some())
            {
                break;
            }
        }
        assert!(town.map.drops.is_empty());
        let saved = serde_json::to_vec(&town.map).unwrap();
        town.map = serde_json::from_slice(&saved).unwrap();
        assert_eq!(
            town.map.objects[0]
                .person
                .as_ref()
                .unwrap()
                .stock_carry
                .as_ref()
                .unwrap()
                .loot
                .qty,
            7
        );
        town.map.plan.zones.clear();
        test_advance(&mut town, &mut edit, 40);
        assert_eq!(
            town.map.drops.iter().map(|drop| drop.loot.qty).sum::<u16>(),
            7
        );
        assert!(
            town.map
                .objects
                .iter()
                .all(|o| o.person.as_ref().is_none_or(|p| p.stock_carry.is_none()))
        );
    }

    #[test]
    fn harvest_carries_both_picks_before_storing_only_the_new_fruit() {
        let mut town = clearing();
        let m = &mut town.map;
        m.plan.zones[0].allow = [true; 5];
        for x in [0, 1] { m.objects.push(Object::at("Red berry bush", x, 0, 0)); }
        let mut p = equipped_worker(m, 0);
        let (pack, n) = pack_loot(&p, &goods(inventory::BERRIES, 1));
        assert_eq!(n, 1);
        p.equipment.sync(&pack);
        m.objects[0].person = Some(Box::new(p));
        assert!(direct(m, 0, [0, 0], Some(Kind::Harvest)).contains("Harvesting"));
        let mut p = m.objects[0].person.take().unwrap();
        let mut routes = Routes::default();
        routes.rebuild(m, 0);
        for x in [0, 1] {
            let job = p.job().unwrap();
            assert_eq!(job, Job { action: PickMarked, at: ivec2(x, 0) });
            p.position = vec3(x as f32 + 0.5, 0., 0.5);
            finish_with_routes(m, &mut p, job, &routes);
            assert!(m.drops.is_empty());
            let mut f = crate::Fighter::new(0.);
            p.equipment.apply(&mut f);
            assert_eq!(take_yield(&mut f, inventory::BERRIES, 10).unwrap().qty, 3 + 2 * x as u16);
        }
        let delivery = p.job().unwrap();
        assert_eq!(delivery.action, UnloadStockpile);
        p.position = vec3(delivery.at.x as f32 + 0.5, 0., delivery.at.y as f32 + 0.5);
        finish_with_routes(m, &mut p, delivery, &routes);
        assert_eq!(m.drops[0].loot.qty, 4);
        assert_eq!(m.drops[0].loot.item, inventory::BERRIES);
        assert!(m.plan.zone_at(at_drop(&m.drops[0])).is_some());
        let mut f = crate::Fighter::new(0.);
        p.equipment.apply(&mut f);
        assert_eq!(take_yield(&mut f, inventory::BERRIES, 10).unwrap().qty, 1);
    }

    #[test]
    fn cancellation_stops_felling_and_right_click_harvests_selected_villager() {
        let mut town = clearing();
        let mut edit = Edit::default();
        let tree = [-1, 1];
        town.map
            .objects
            .push(Object::at("Tree", tree[0], tree[1], 0));
        town.map.plan.orders.push(Order {
            kind: Kind::Chop,
            at: tree,
        });
        test_advance(&mut town, &mut edit, 3);
        town.map.plan.orders.clear();
        town.map
            .objects
            .push(Object::at("Red berry bush", -1, -1, 0));
        assert!(direct(&mut town.map, 1, [-1, -1], Some(Kind::Harvest)).contains("Harvesting"));
        test_advance(&mut town, &mut edit, 100);
        assert!(town.map.objects.iter().any(harvest::tree));
        assert!(!town.map.drops.iter().any(|drop| drop.loot.item == inventory::BERRIES));
        let mut f = crate::town_health::fighter(&town.map.objects[1]);
        assert_eq!(std::iter::from_fn(|| f.carried(&[inventory::BERRIES])).count(), 2);
    }
}
