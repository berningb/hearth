//! Settlement stores. The original colony stock remains the overflow pile.
//! Furniture owns its contents so that moves, saves and undo keep them together.
use crate::{
    inventory::Loot,
    town::{Map, Object, Town},
    town_pack::Drop,
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

type Goods = [u32; 3];
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bin {
    meat_age: u8,
    // Fractional hourly and half-day ticks saved by cold storage, in basis points.
    preservation: [u16; 2],
    goods: Goods,
    gear: Vec<Loot>,
    allow: [bool; 3],
    rank: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    rules: Option<Box<crate::settlement::Zone>>,
}
impl Bin {
    pub(crate) fn gear(&self) -> &[Loot] {
        &self.gear
    }
}
impl Default for Bin {
    fn default() -> Self {
        Self {
            meat_age: 0,
            preservation: [0; 2],
            goods: [0; 3],
            gear: vec![],
            allow: [true; 3],
            rank: 2,
            rules: None,
        }
    }
}
pub(crate) fn seed_room(room: &str, o: &mut Object) {
    use crate::inventory::*;
    if capacity(o) == 0 || o.bin.is_some() {
        return;
    }
    let list: &[(usize, u16, u8)] = match (room, o.kind.as_str()) {
        ("Kitchen" | "Bakery", "Counter") => &[(CUP, 1, 0), (RATION, 1, 0)],
        ("Market", "Crate") => &[(APPLE, 3, 0), (CLOTH, 1, 0)],
        ("Workshop", "Counter") => &[(CLOTH, 1, 0), (STICK, 2, 0)],
        ("Tower" | "Keep", "Chest") => &[(6, 1, 2), (ARROWS, 6, 0)],
        ("Bedroom", "Chest") => &[(CASE, 1, 1), (CLOTH, 1, 0)],
        (_, "Shelf") => &[(CUP, 1, 0), (CLOTH, 1, 0)],
        _ => return,
    };
    let b = o.bin.get_or_insert_with(default);
    for &(item, qty, wear) in list {
        b.gear.push(Loot {
            fish: None,
            item,
            qty,
            wear,
            origin: 0,
            pack: None,
        })
    }
}
pub(crate) fn age_supplies(m: &mut Map, day: bool) {
    let age = |l: &mut Loot| {
        crate::items::age(l.item, &mut l.wear, day);
        if let Some(p) = &mut l.pack {
            p.age(day)
        }
    };
    for pack in m.colony.fauna.animals.iter_mut().filter_map(|a| a.saddle_pack.as_mut()) {
        pack.age(day);
    }
    for d in &mut m.drops {
        age(&mut d.loot)
    }
    for o in &mut m.objects {
        if let Some(p) = &mut o.person {
            p.equipment.age(day)
        }
    }
    let age_bin = |b: &mut Bin, saved: u16| {
        let mut skip = |slot: usize| {
            b.preservation[slot] += saved;
            if b.preservation[slot] < 10_000 { return false; }
            b.preservation[slot] -= 10_000;
            true
        };
        let hour_skip = skip(0);
        let half_skip = day && skip(1);
        for l in &mut b.gear {
            if !(if l.item == crate::inventory::COOKED_MEAT { hour_skip } else { half_skip }) {
                age(l)
            }
        }
        if day && !half_skip {
            b.meat_age = (b.meat_age.min(2) + 1).min(2)
        }
    };
    for i in 0..m.objects.len() {
        if m.objects[i].bin.is_none() { continue; }
        let rate = crate::town_rooms::factor(m, &m.objects[i], "preservation");
        let saved = ((rate - 1.) * 10_000.).round() as u16;
        age_bin(m.objects[i].bin.as_deref_mut().unwrap(), saved);
    }
    let s = &mut m.colony.storage;
    for b in s.carts.iter_mut().map(|c| &mut c.bin)
        .chain(s.ground.iter_mut().map(|(_, b)| b))
        .chain(std::iter::once(&mut s.base)) {
        age_bin(b, 0)
    }
}
impl Bin {
    pub fn empty(&mut self) {
        self.meat_age = 0;
        self.preservation = [0; 2];
        self.goods = [0; 3];
        self.gear.clear();
    }
}
#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
struct Cart {
    boxes: u32,
    bin: Bin,
}
#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Storage {
    #[serde(skip)]
    pub open: bool,
    carts: Vec<Cart>,
    ground: Vec<([i32; 2], Bin)>,
    // Only gear is kept here. Goods retain the original stock field.
    base: Bin,

}
#[derive(Copy, Clone, Default, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) enum Place {
    #[default]
    Base,
    Furn(usize),
    Cart(usize),
    Ground([i32; 2]),
    Pack(usize),
}

impl From<usize> for Place {
    fn from(i: usize) -> Self {
        Self::Furn(i)
    }
}
pub fn capacity(o: &Object) -> u32 {
    crate::capabilities::furniture_capacity(&o.kind)
}
pub(crate) fn default_crate_rules() -> crate::settlement::Zone {
    crate::settlement::Zone { id: 0, name: String::new(), cells: Default::default(), color: 0,
        priority: 2, allow: [true; 5], allow_items: None, pasture: false, growing: None, hidden: false }
}
fn garden_rules(kind: &str) -> Option<&'static crate::settlement::Zone> {
    fn rules(kind: &str, priority: u8) -> crate::settlement::Zone {
        let mut zone = default_crate_rules();
        zone.priority = priority;
        zone.allow = [false; 5];
        for item in 0..crate::items::CATALOG.len() {
            if crate::items::portable(item) && fixture_accepts(kind, item) {
                crate::settlement::filters::set_item(&mut zone, item, true);
            }
        }
        zone
    }
    use std::sync::LazyLock;
    static FEEDER: LazyLock<crate::settlement::Zone> = LazyLock::new(|| rules("Bird feeder", 0));
    static BASKET: LazyLock<crate::settlement::Zone> = LazyLock::new(|| rules("Seed basket", 2));
    match kind {
        "Bird feeder" => Some(&FEEDER),
        "Seed basket" => Some(&BASKET),
        _ => None,
    }
}
pub(crate) fn crate_rules(m: &Map, i: usize) -> Option<&crate::settlement::Zone> {
    let o = m.objects.get(i)?;
    o.bin.as_ref().and_then(|b| b.rules.as_deref()).or_else(|| garden_rules(&o.kind))
}
pub(crate) fn crate_rules_mut(m: &mut Map, i: usize) -> &mut crate::settlement::Zone {
    m.room_index = None;
    let initial = garden_rules(&m.objects[i].kind);
    let b = m.objects[i].bin.get_or_insert_with(default);
    b.rules.get_or_insert_with(|| Box::new(initial.cloned().unwrap_or_else(default_crate_rules)))
}
fn world(m: &Map, o: &Object) -> IVec2 {
    m.frame(o)
        .transform_point(o.center())
        .xz()
        .floor()
        .as_ivec2()
}
pub(crate) fn anchor(m: &Map, p: Place) -> IVec2 {
    match p {
        Place::Base => IVec2::from_array(m.colony.store),
        Place::Furn(i) => world(m, &m.objects[i]),
        Place::Ground(x) => IVec2::from_array(x),
        Place::Cart(i) => crate::town_fauna::carts(m)
            .into_iter()
            .find(|(j, _)| *j == i)
            .map(|(_, v)| v.xz().floor().as_ivec2())
            .unwrap_or_default(),
        Place::Pack(i) => m.objects[i]
            .person
            .as_ref()
            .unwrap()
            .position
            .xz()
            .floor()
            .as_ivec2(),
    }
}
fn bin(m: &Map, p: Place) -> Option<&Bin> {
    let s = &m.colony.storage;
    match p {
        Place::Base => Some(&s.base),
        Place::Furn(i) => m.objects.get(i)?.bin.as_deref(),
        Place::Cart(i) => Some(&s.carts.get(i)?.bin),
        Place::Ground(at) => Some(&s.ground.iter().find(|v| v.0 == at)?.1),
        Place::Pack(_) => None,
    }
}
fn bin_mut(m: &mut Map, p: Place) -> &mut Bin {
    let s = &mut m.colony.storage;
    match p {
        Place::Base => &mut s.base,
        Place::Furn(i) => {
            let o = &mut m.objects[i];
            o.decor = false;
            o.bin.get_or_insert_with(default)
        }
        Place::Cart(i) => {
            if i >= s.carts.len() {
                s.carts.resize_with(i + 1, || Cart { bin: Bin { rank: 0, ..default() }, ..default() });
            }
            &mut s.carts[i].bin
        }
        Place::Ground(at) => {
            let idx = s.ground.iter().position(|v| v.0 == at).unwrap_or_else(|| {
                s.ground.push((
                    at,
                    Bin {
                        rank: 0,
                        ..default()
                    },
                ));
                s.ground.len() - 1
            });
            &mut s.ground[idx].1
        }
        Place::Pack(_) => unreachable!(),
    }
}
pub(crate) fn goods(m: &Map, p: Place) -> Goods {
    match p {
        Place::Base => m.colony.stock,
        Place::Pack(i) => {
            let p = m.objects[i].person.as_ref().unwrap();
            let mut carried = p.bag;
            carried[0] += u32::from(p.equipment.wood[1]);
            for k in 1..=2 {
                carried[k] += u32::from(p.equipment.food[k - 1]);
            }
            carried
        }
        _ => bin(m, p).map(|b| b.goods).unwrap_or_default(),
    }
}
fn goods_mut(m: &mut Map, p: Place) -> &mut Goods {
    match p {
        Place::Base => &mut m.colony.stock,
        Place::Pack(i) => &mut m.objects[i].person.as_mut().unwrap().bag,
        _ => &mut bin_mut(m, p).goods,
    }
}
pub(crate) fn limit(m: &Map, p: Place) -> u32 {
    match p {
        Place::Base => u32::MAX,
        Place::Pack(_) => u32::MAX,
        Place::Furn(i) => capacity(&m.objects[i]),
        Place::Cart(i) => cart_slots(cargo(m, i).0),
        Place::Ground(_) => 20,
    }
}
fn available_limit(m: &Map, p: Place) -> u32 {
    limit(m, p).saturating_sub(bin(m, p).map_or(0, |b| b.gear.len() as u32))
}
pub(crate) fn fixture_accepts(kind: &str, item: usize) -> bool {
    use crate::inventory::{APPLE, BERRIES, BLACKBERRIES, GRAIN, SEEDS};
    match kind {
        "Seed basket" => SEEDS.contains(&item),
        "Bird feeder" => SEEDS.contains(&item) || matches!(item, APPLE | GRAIN | BERRIES..=BLACKBERRIES),
        _ => true,
    }
}

fn allowed_fixture(m: &Map, p: Place, item: usize) -> bool {
    !matches!(p, Place::Furn(i) if !fixture_accepts(&m.objects[i].kind, item))
}

fn accepts(m: &Map, p: Place, k: usize) -> bool {
    allowed_fixture(m, p, STOCK_ITEMS[k])
        && bin(m, p).is_none_or(|b| b.rules.as_ref().map_or(b.allow[k], |z| z.accepts(STOCK_ITEMS[k])))
}
fn put(m: &mut Map, p: Place, bag: &mut Goods, k: usize, n: u32) -> u32 {
    let cap = available_limit(m, p);
    let allowed = accepts(m, p, k);
    if !allowed || bag[k] == 0 || used(&goods(m, p)) >= cap {
        return 0;
    }
    if let Place::Pack(i) = p {
        let mut carried = goods(m, p);
        let mut source = *bag;
        let mut f = crate::town_health::fighter(&m.objects[i]);
        let n=n.min(u32::from(f.pocket_room(STOCK_ITEMS[k])));
        let count = transfer(&mut source, &mut carried, k, n, cap, allowed);
        if count == 0 || f.store(STOCK_ITEMS[k], count as u16, None, 0).is_none() {
            return 0;
        }
        m.objects[i].person.as_mut().unwrap().equipment.sync(&f);
        *bag = source;
        return count;
    }
    let empty = goods(m, p)[k] == 0;
    let count = transfer(bag, goods_mut(m, p), k, n, cap, allowed);
    if count > 0 && empty && k == 2 {
        bin_mut(m, p).meat_age = 0;
    }
    count
}
pub(crate) fn move_goods(m: &mut Map, src: Place, dst: Place, k: usize, n: u32) -> u32 {
    if src == dst {
        return 0;
    }
    let mut bag = goods(m, src);
    let age = if let Place::Pack(i) = src {
        let f = crate::town_health::fighter(&m.objects[i]);
        f.bag
            .iter()
            .position(|id| *id == Some(crate::inventory::MEAT))
            .map_or(0, |j| f.wear_at(j))
    } else {
        bin(m, src).map_or(0, |b| b.meat_age)
    };
    let empty = goods(m, dst)[k] == 0;
    let n=n.min(goods(m,src)[k]);
    let count = put(m, dst, &mut bag, k, n);
    if count > 0 && k == 2 {
        if let Place::Pack(i) = dst {
            let mut f = crate::town_health::fighter(&m.objects[i]);
            if let Some(j) = f.bag
                .iter()
                .position(|id| *id == Some(crate::inventory::MEAT))
            {
                f.set_wear(j, age.max(f.wear_at(j)));
                m.objects[i].person.as_mut().unwrap().equipment.sync(&f);
            }
        } else {
            let b = bin_mut(m, dst);
            b.meat_age = if empty { age } else { age.max(b.meat_age) };
        }
    }
    if count > 0 {
        if let Place::Pack(i) = src {
            let mut f = crate::town_health::fighter(&m.objects[i]);
            if k == 0 && f.wood[1] > 0 {
                let used = count.min(u32::from(f.wood[1])) as u16;
                f.use_wood(crate::inventory::PLANK, used).unwrap();
                m.objects[i].person.as_mut().unwrap().equipment.sync(&f);
            }
            if k > 0 && f.food[k - 1] > 0 {
                let n = count.min(f.food[k - 1] as u32);
                f.consume_food(STOCK_ITEMS[k], n as u16).unwrap();
                m.objects[i].person.as_mut().unwrap().equipment.sync(&f);
            }
            bag[0] -= u32::from(f.wood[1]);
            for j in 1..=2 {
                bag[j] -= u32::from(f.food[j - 1]);
            }
        }
        *goods_mut(m, src) = bag;
    }
    count
}
fn cart_slots(boxes: u32) -> u32 {
    (boxes * 20).max(4)
}

pub(crate) fn remove_cart_storage(m: &mut Map, i: usize) {
    let bins = &mut m.colony.storage.carts;
    if i < bins.len() {
        bins.remove(i);
    }
}

pub fn cargo(m: &Map, i: usize) -> (u32, f32) {
    let Some(c) = m.colony.storage.carts.get(i) else {
        return (0, 0.);
    };
    let [wood, grain, meat] = c.bin.goods;
    let mass = c.boxes as f32 * 6.
        + wood as f32 * 3.
        + grain as f32
        + meat as f32 * 1.5
        + c.bin.gear.iter().map(Loot::mass).sum::<f32>();
    (c.boxes.min(crate::town_fauna::wagon::capacity(m, i)), mass)
}
pub(crate) fn stores(m: &Map) -> impl Iterator<Item = Place> + '_ {
    std::iter::once(Place::Base)
        .chain(
            m.objects
                .iter()
                .enumerate()
                .filter(|(_, o)| capacity(o) > 0)
                .map(|(i, _)| Place::Furn(i)),
        )
        .chain(
            m.colony
                .storage
                .ground
                .iter()
                .map(|(at, _)| Place::Ground(*at)),
        )
        .chain(
            crate::town_fauna::carts(m)
                .into_iter()
                .map(|(id, _)| Place::Cart(id)),
        )
}
fn rank(m: &Map, p: Place) -> u8 {
    match p {
        Place::Base => 0,
        Place::Ground(_) => bin(m, p).map_or(0, |b| b.rank),
        Place::Cart(_) => bin(m, p).map_or(0, |b| b.rank),
        _ => bin(m, p).map_or(2, |b| b.rules.as_ref().map_or(b.rank, |z| z.priority.min(4))),
    }
}
// Colony jobs address outdoor tiles and ground-floor furniture by XZ only.
fn ground_stocks(m: &Map) -> impl Iterator<Item = Place> + '_ {
    stores(m).filter(|&p| !matches!(p, Place::Furn(i) if m.objects[i].level != 0))
}
fn ordered(m: &Map, from: IVec2, bag: Option<Goods>) -> Vec<Place> {
    let mut results = vec![];
    for p in ground_stocks(m) {
        let q = goods(m, p);
        let priority = if let Some(items) = bag {
            let priority = rank(m, p);
            if priority == 0 && p != Place::Base && bin(m, p).is_none_or(|b| b.rules.is_none())
                || used(&q) >= available_limit(m, p)
                || !(0..3).any(|i| items[i] > 0 && accepts(m, p, i))
            {
                continue;
            }
            priority
        } else {
            if q[2] == 0 {
                continue;
            }
            0
        };
        let d = anchor(m, p).as_vec2().distance_squared(from.as_vec2());
        results.push((std::cmp::Reverse(priority), d as u64, p));
    }
    results.sort_by_key(|v| (v.0, v.1));
    results.into_iter().map(|(_, _, p)| p).collect()
}
pub fn destinations(m: &Map, from: IVec2, bag: Goods) -> Vec<IVec2> {
    ordered(m, from, Some(bag))
        .into_iter()
        .map(|p| anchor(m, p))
        .collect()
}
fn stockpile_food(m:&Map,d:&Drop)->Option<IVec2> {
    let at=Vec3::from_array(d.at).xz().floor().as_ivec2();
    (d.embedded.is_none() && d.loot.qty>0 && !crate::items::spoiled(d.loot.item, d.loot.wear) &&
        crate::town_colony::diet::human_food(d.loot.item)
        && !crate::settlement::forbidden(m,at.to_array()) && m.plan.zone_at(at.to_array()).is_some_and(|z|z.accepts(d.loot.item))).then_some(at)
}
pub fn food_sources(m: &Map, from: IVec2) -> Vec<IVec2> {
    let mut sources:Vec<_>=ordered(m, from, None).into_iter().map(|p|anchor(m,p)).collect();
    if !m.plan.zones.is_empty() {
        let mut food:Vec<_>=m.drops.iter().filter_map(|d|stockpile_food(m,d)).collect();
        food.sort_by_key(|at|(*at-from).length_squared());
        sources.extend(food);
    }
    sources
}
pub fn deposit(m: &mut Map, at: IVec2, bag: &mut Goods) {
    if let Some(p) = ordered(m, at, Some(*bag))
        .into_iter()
        .find(|&p| anchor(m, p) == at)
    {
        for k in 0..3 {
            put(m, p, bag, k, u32::MAX);
        }
    }
}
pub fn eat(m: &mut Map, at: IVec2) -> Option<usize> {
    if !m.plan.zones.is_empty() && let Some(i)=m.drops.iter().position(|d|stockpile_food(m,d)==Some(at)) {
        let item=m.drops[i].loot.item;
        m.drops[i].loot.qty-=1;
        if m.drops[i].loot.qty==0 {m.drops.remove(i);}
        return Some(item);
    }
    let place = ground_stocks(m).find(|&place| anchor(m, place) == at && goods(m, place)[2] > 0)?;
    goods_mut(m, place)[2] -= 1;
    Some(crate::inventory::MEAT)
}
pub fn take_grain(m: &mut Map) -> bool {
    let src = ground_stocks(m).find(|&p| goods(m, p)[1] > 0);
    if let Some(p) = src {
        goods_mut(m, p)[1] -= 1;
        return true;
    }
    false
}
pub fn totals(m: &Map) -> Goods {
    let mut sum = [0u32; 3];
    for p in stores(m) {
        for (to, v) in sum.iter_mut().zip(goods(m, p)) {
            *to = to.saturating_add(v)
        }
    }
    sum
}
#[cfg(test)]
mod policy_tests {
    use super::*;
    #[test]
    fn partial_stack_and_rejected_transfer_keep_the_remainder() {
        let mut a = [9, 0, 0];
        let mut b = [0, 2, 2];
        assert_eq!(transfer(&mut a, &mut b, 0, 9, 6, false), 0);
        assert_eq!(transfer(&mut a, &mut b, 0, 9, 6, true), 2);
        assert_eq!(a, [7, 0, 0]);
        assert_eq!(b, [2, 2, 2]);
        assert_eq!(transfer(&mut a, &mut b, 0, 9, 6, true), 0);
    }
    #[test]
    fn overflow_cannot_destroy_stock() {
        let mut a = [20, 0, 0];
        let mut b = [u32::MAX - 1, 0, 0];
        assert_eq!(transfer(&mut a, &mut b, 0, 20, u32::MAX, true), 1);
        assert_eq!(a[0], 19);
    }
}
fn used(q: &[u32; 3]) -> u32 {
    q.iter().copied().fold(0u32, u32::saturating_add)
}
fn transfer(
    src: &mut [u32; 3],
    dst: &mut [u32; 3],
    kind: usize,
    amount: u32,
    limit: u32,
    allowed: bool,
) -> u32 {
    if !allowed {
        return 0;
    }
    let count = amount.min(src[kind]).min(limit.saturating_sub(used(dst)));
    dst[kind] += count;
    src[kind] -= count;
    count
}
pub(crate) fn boxes(m: &mut Map, i: usize, add: bool) -> &'static str {
    let n = cargo(m, i).0;
    if add {
        if n >= crate::town_fauna::wagon::capacity(m, i) {
            return "This cart is full.";
        }
        let mut need = 2u32;
        let sources = stores(m)
            .filter(|p| matches!(p, Place::Base | Place::Furn(_)) && goods(m, *p)[0] > 0)
            .collect::<Vec<_>>();
        if sources.iter().map(|&p| goods(m, p)[0] as u64).sum::<u64>() < 2 {
            return "Store 2 wood in stock or furniture first.";
        }
        for p in sources {
            let q = &mut goods_mut(m, p)[0];
            let take = need.min(*q);
            *q -= take;
            need -= take;
            if need == 0 {
                break;
            }
        }
        let p = Place::Cart(i);
        if n == 0 {
            bin_mut(m, p).rank = 0
        }
        m.colony.storage.carts[i].boxes = n + 1;
        "Built a box using 2 wood."
    } else {
        if n == 0 {
            return "No boxes on this cart.";
        }
        let cart = &mut m.colony.storage.carts[i];
        if used(&cart.bin.goods).saturating_add(cart.bin.gear.len() as u32) > cart_slots(n - 1) {
            return "Unload more items before removing a box.";
        }
        if used(&m.colony.stock) > u32::MAX - 2 {
            return "Stockpile full.";
        }
        m.colony.stock[0] += 2;
        cart.boxes = n - 1;
        "Dismantled a box. Recovered 2 wood."
    }
}

pub(crate) fn migrate_tables(m: &mut Map) {
    for i in 0..m.objects.len() {
        if m.objects[i].kind != "Table" || m.objects[i].bin.is_none() {
            continue;
        }
        let at = drop_point(m, Place::Furn(i));
        let b = m.objects[i].bin.take().unwrap();
        let mut items = b.gear;
        for (item, mut qty) in STOCK_ITEMS.into_iter().zip(b.goods) {
            while qty > 0 {
                let count = qty.min(u16::MAX as u32);
                items.push(Loot {
                    fish: None,
                    item,
                    qty: count as u16,
                    origin: 0,
                    wear: 0,
                    pack: None,
                });
                qty -= count;
            }
        }
        for (n, loot) in items.into_iter().enumerate() {
            let offset = vec3((n % 3) as f32 - 1., 0., ((n / 3) % 3) as f32 - 1.) * 0.2;
            m.drops.push(Drop {
                loot,
                at: (at + offset).to_array(),
                embedded: None,
            });
        }
    }
}
fn drop_point(m: &Map, p: Place) -> Vec3 {
    let at = anchor(m, p);
    if let Place::Furn(i) = p {
        let o = &m.objects[i];
        let h = crate::town_land::placement_y(m, o)
            + if o.kind == "Table" {
                0.805
            } else if o.kind == "Counter" {
                0.86
            } else {
                0.18
            };
        return m.frame(o).transform_point(
            o.center()
                + Vec3::Y * h
                + Quat::from_rotation_y(o.yaw as f32 * std::f32::consts::FRAC_PI_2)
                    * Vec3::Z
                    * if matches!(o.kind.as_str(), "Table" | "Counter") {
                        0.
                    } else {
                        0.75
                    },
        );
    }
    vec3(
        at.x as f32 + 0.5,
        m.tile(at.x, at.y).height as f32 * 0.25 + 0.16,
        at.y as f32 + 0.5,
    )
}
#[cfg(test)]
fn nearby(m: &Map, point: Vec3) -> Option<usize> {
    m.drops
        .iter()
        .enumerate()
        .filter_map(|(i, d)| {
            let distance = point.distance_squared(Vec3::from_array(d.at));
            (d.embedded.is_none()
                && distance <= 2.25 * 2.25
                && matches!(d.loot.item, 0 | 1 | 4..=11)
                && d.loot.qty > 0
                && d.loot.wear <= 3)
                .then_some((i, distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|a| a.0)
}
#[cfg(test)]
fn equipment(m: &mut Map, p: Place, stow: bool) -> &'static str {
    if matches!(p, Place::Pack(_)) {
        return "Use Items for personal equipment.";
    }
    let pt = drop_point(m, p);
    if stow {
        let Some(id) = nearby(m, pt) else {
            return "Drop gear within 2.25 tiles first.";
        };
        if used(&goods(m, p)) >= available_limit(m, p) {
            return "No space for equipment.";
        }
        let loot = m.drops.remove(id).loot;
        bin_mut(m, p).gear.push(loot);
        "Stored the nearest loose item."
    } else {
        if bin(m, p).is_none_or(|b| b.gear.is_empty()) {
            return "No stored equipment.";
        }
        let loot = bin_mut(m, p).gear.pop().unwrap();
        m.drops.push(Drop {
            loot,
            at: pt.to_array(),
            embedded: None,
        });
        "Placed the item in the world. E picks it up."
    }
}
// Storage uses the same actor, reach checks and input as Tab.
pub(crate) fn open_crate(t: &mut Town, i: usize) {
    t.crate_focus = Some(i);
    t.map.colony.open = false;
    t.command = Some("Items".into());
}

pub(crate) fn open_cart(t: &mut Town, _player: usize, i: usize) {
    t.cart_focus = Some(i);
    t.command = Some("Items".into());
    t.map.colony.open = false;
}

// Used by the settlement replay to select its inventory actor.
pub(crate) fn toggle(t: &mut Town) {
    if !t.selected.is_some_and(|i| t.map.objects.get(i).is_some_and(|o| o.person.is_some() && !o.dead())) {
        let at = t.selected.and_then(|i| t.map.objects.get(i)).map(|o| o.center()).unwrap_or_default();
        t.selected = t.map.objects.iter().enumerate()
            .filter(|(_, o)| o.person.is_some() && !o.dead())
            .min_by_key(|(_, o)| (o.person.as_ref().unwrap().position.distance_squared(at)*100.) as u32)
            .map(|(i,_)| i);
    }
    if t.selected.is_some() {
        t.map.colony.open = false;
        t.command = Some("Items".into());
    }
}

#[cfg(test)]
mod storage_tests {
    use super::*;
    #[test]
    fn planks_move_between_ordinary_slots_and_stock() {
        let mut m = Map::blank(24);
        let mut o = Object::at("Villager", 0, 0, 0);
        o.person = Some(Box::new(crate::town_colony::Person::new(&m, &o, 0)));
        m.objects.push(o);
        let mut f=crate::town_health::fighter(&m.objects[0]);
        f.wear(31);
        m.objects[0].person.as_mut().unwrap().equipment.sync(&f);
        m.colony.stock = [4, 0, 0];
        assert_eq!(move_goods(&mut m, Place::Base, Place::Pack(0), 0, 4), 3);
        assert_eq!(goods(&m, Place::Pack(0))[0], 3);
        assert_eq!(move_goods(&mut m, Place::Pack(0), Place::Base, 0, 2), 2);
        assert_eq!(crate::town_health::fighter(&m.objects[0]).wood[1], 1);
        assert_eq!(move_goods(&mut m, Place::Pack(0), Place::Base, 0, 1), 1);
        assert_eq!(m.colony.stock[0], 4);
        assert!(
            !crate::town_health::fighter(&m.objects[0])
                .bag
                .contains(&Some(crate::inventory::PLANK))
        );
    }

    #[test]
    fn priority_filters_and_full_stores_fall_back_without_losing_goods() {
        let mut m = Map::blank(24);
        m.colony.stock = [0; 3];
        m.objects.push(Object::at("Chest", 2, 0, 0));
        m.objects.push(Object::at("Desk", 5, 0, 0));
        m.objects[1].w = 1;
        let table = bin_mut(&mut m, Place::Furn(1));
        table.rank = 4;
        table.allow[0] = false;
        let mut bag = [2, 11, 0];
        let goal = destinations(&m, IVec2::ZERO, bag)[0];
        assert_eq!(goal, ivec2(5, 0));
        deposit(&mut m, goal, &mut bag);
        assert_eq!(bag, [2, 3, 0]);
        let goal = destinations(&m, IVec2::ZERO, bag)[0];
        assert_eq!(goal, ivec2(2, 0));
        deposit(&mut m, goal, &mut bag);
        assert_eq!(bag, [0; 3]);
        assert_eq!(totals(&m), [2, 11, 0]);
        m.objects[1].x = 4;
        assert_eq!(eat(&mut m, ivec2(5, 0)), None);
        assert_eq!(eat(&mut m, ivec2(4, 0)), None);
        assert!(food_sources(&m, ivec2(4, 0)).is_empty());
        assert!(take_grain(&mut m));
        assert_eq!(totals(&m), [2, 10, 0]);
        bin_mut(&mut m, Place::Furn(0)).rank = 1;
        assert_eq!(destinations(&m, IVec2::ZERO, [2, 0, 0])[0], ivec2(2, 0));
        bin_mut(&mut m, Place::Furn(0)).rank = 0;
        assert_eq!(destinations(&m, IVec2::ZERO, [2, 0, 0]), [IVec2::ZERO]);
    }
    #[test]
    fn ground_jobs_cannot_reach_through_a_floor() {
        let mut m = Map::blank(24);
        m.colony.stock = [0; 3];
        m.objects.push(Object::at("Chest", 4, 0, 1));
        m.objects[0].level = 1;
        let chest = Place::Furn(0);
        bin_mut(&mut m, chest).rank = 4;
        goods_mut(&mut m, chest)[1] = 2;
        let at = anchor(&m, chest);
        let mut bag = [1, 0, 0];
        assert!(!destinations(&m, at, bag).contains(&at));
        assert!(food_sources(&m, at).is_empty());
        deposit(&mut m, at, &mut bag);
        assert_eq!(bag, [1, 0, 0]);
        assert_eq!(eat(&mut m, at), None);
        assert!(!take_grain(&mut m));
        assert_eq!(totals(&m), [0, 2, 0]);
    }
    #[test]
    fn filtered_transfers_keep_rejected_stock() {
        let mut m = Map::blank(16);
        m.objects.push(Object::at("Shelf", 3, 0, 0));
        m.colony.stock = [3, 8, 0];
        let p = Place::Furn(0);
        bin_mut(&mut m, p).allow = [false, true, true];
        assert_eq!(move_goods(&mut m, Place::Base, p, 0, 3), 0);
        assert_eq!(move_goods(&mut m, Place::Base, p, 1, 8), 8);
        assert_eq!(goods(&m, p), [0, 8, 0]);
        assert_eq!(m.colony.stock, [3, 0, 0]);
        assert_eq!(move_goods(&mut m, p, Place::Base, 1, 1), 1);
        assert_eq!(goods(&m, p), [0, 7, 0]);
        assert_eq!(m.colony.stock, [3, 1, 0]);
    }
    #[test]
    fn gear_survives_save_and_drop_without_duplication() {
        let mut m = Map::blank(16);
        m.objects.push(Object::at("Shelf", 3, 0, 0));
        let p = Place::Furn(0);
        let loot = Loot {
            fish: None,
            pack: None,
            item: 6,
            qty: 1,
            origin: 10,
            wear: 2,
        };
        m.drops.push(Drop {
            loot: loot.clone(),
            at: drop_point(&m, p).to_array(),
            embedded: None,
        });
        equipment(&mut m, p, true);
        assert!(m.drops.is_empty());
        let mut restored: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        equipment(&mut restored, p, false);
        equipment(&mut restored, p, false);
        assert_eq!(restored.drops.len(), 1);
        assert_eq!(restored.drops[0].loot, loot);
        assert!(bin(&restored, p).unwrap().gear.is_empty());
    }
    #[test]
    fn cart_mass_follows_contents_and_dismantle_requires_free_space() {
        let mut m = Map::blank(16);
        m.colony.stock = [4, 22, 0];
        boxes(&mut m, 0, true);
        boxes(&mut m, 0, true);
        assert_eq!(cargo(&m, 0), (2, 12.));
        assert_eq!(move_goods(&mut m, Place::Base, Place::Cart(0), 1, 40), 22);
        assert_eq!(cargo(&m, 0), (2, 34.));
        boxes(&mut m, 0, false);
        assert_eq!(cargo(&m, 0), (2, 34.));
        move_goods(&mut m, Place::Cart(0), Place::Base, 1, 22);
        boxes(&mut m, 0, false);
        boxes(&mut m, 0, false);
        assert_eq!(cargo(&m, 0), (0, 0.));
        assert_eq!(m.colony.stock, [4, 22, 0]);
    }
}

const STOCK_ITEMS: [usize; 3] = [
    crate::inventory::PLANK,
    crate::inventory::GRAIN,
    crate::inventory::MEAT,
];

/// Return the closest point on the oriented furniture footprint.
pub(crate) fn ground_stores(m: &Map) -> impl Iterator<Item = [i32; 2]> + '_ {
    m.colony.storage.ground.iter().map(|(at, _)| *at)
}
pub(crate) fn access(m: &Map, i: impl Into<Place>, from: Vec3) -> Option<Vec3> {
    let i = match i.into() {
        Place::Ground(at)
            if m.inside(IVec2::from_array(at)) && bin(m, Place::Ground(at)).is_some() =>
        {
            let point = drop_point(m, Place::Ground(at));
            return (point.distance_squared(from) <= 2.25 * 2.25).then_some(point);
        }
        Place::Cart(i) => {
            let cart = m.colony.fauna.carts.get(i)?;
            let rot = Quat::from_rotation_y(cart.heading);
            let half = vec3(0.64, 0., 0.94);
            let at = cart.position
                + rot * (rot.inverse() * (from - cart.position)).clamp(-half, half)
                + Vec3::Y * 0.35;
            return (at.distance_squared(from) <= 2.25 * 2.25).then_some(at);
        }
        Place::Furn(i) => i,
        _ => return None,
    };
    let o = m.objects.get(i)?;
    if capacity(o) == 0 {
        return None;
    }
    let frame = m.frame(o);
    let center = o.center();
    let offset = frame.compute_affine().inverse().transform_point3(from) - center;
    let half = vec3(o.w as f32 * 0.46, 0., o.d as f32 * 0.46);
    let at = frame
        .transform_point(center + offset.clamp(-half, half))
        .with_y(crate::town_land::placement_y(m, o) + 0.1);
    (at.distance_squared(from) <= 2.25 * 2.25).then_some(at)
}

pub(crate) fn occupancy(m: &Map, i: impl Into<Place>) -> u32 {
    let p = i.into();
    used(&goods(m, p)) + bin(m, p).map_or(0, |b| b.gear.len() as u32)
}
pub(crate) fn contents(m: &Map, i: impl Into<Place>) -> Vec<(usize, Loot)> {
    let mut rows = vec![];
    if let Some(b) = bin(m, i.into()) {
        for (k, &item) in STOCK_ITEMS.iter().enumerate() {
            if b.goods[k] > 0 {
                rows.push((
                    k,
                    Loot {
                        fish: None,
                        pack: None,
                        item,
                        qty: b.goods[k].min(u16::MAX as u32) as u16,
                        origin: 0,
                        wear: if k == 2 { b.meat_age } else { 0 },
                    },
                ));
            }
        }
        rows.extend(
            b.gear
                .iter()
                .enumerate()
                .filter(|(_, l)| crate::items::portable(l.item) && l.qty > 0)
                .map(|(j, l)| (j + 3, l.clone())),
        );
    }
    rows
}

// The worker has already checked reach and staged the transfer in their inventory.
pub(crate) fn take_gear(m: &mut Map, place: Place, expected: &Loot) -> bool {
    let Some(index) = bin(m, place).and_then(|b| b.gear.iter().position(|l| l == expected && l.qty > 0)) else {
        return false;
    };
    let gear = &mut bin_mut(m, place).gear;
    gear[index].qty -= 1;
    if gear[index].qty == 0 { gear.remove(index); }
    true
}

pub(crate) fn withdraw(
    m: &mut Map,
    i: impl Into<Place>,
    k: usize,
    f: &mut crate::Fighter,
    expected: (usize, u16, u8),
    one: bool,
    dst: Option<usize>,
) -> Option<usize> {
    let i = i.into();
    let (_, l) = contents(m, i).into_iter().find(|v| v.0 == k)?;
    if (l.item, l.qty, l.wear) != expected {
        return None;
    }
    let n = if one { 1 } else { l.qty };
    if k < 3 && goods(m,i)[k] < u32::from(n) { return None; }
    let slot = f.receive_loot(Loot { qty: n, ..l }, dst)?;
    remove_units(m, i, k, n, l.qty);
    Some(slot)
}

// The caller has staged the exact row in pockets or a worn bag.
pub(crate) fn take_bundle(m: &mut Map, i: Place, k: usize, expected: &Loot, n: u16) -> bool {
    if n == 0 || n > expected.qty || !contents(m, i).iter().any(|(row, l)| *row == k && l == expected) {
        return false;
    }
    remove_units(m, i, k, n, expected.qty);
    true
}

fn remove_units(m: &mut Map, i: Place, k: usize, n: u16, total: u16) {
    let b = bin_mut(m, i);
    if k < 3 {
        b.goods[k] -= u32::from(n);
    } else if total == n {
        b.gear.remove(k - 3);
    } else {
        b.gear[k - 3].qty -= n;
    }
}

pub(crate) fn stow(
    m: &mut Map,
    i: impl Into<Place>,
    f: &mut crate::Fighter,
    src: usize,
    one: bool,
) -> Option<bool> {
    if src >= crate::inventory::LOOT_START { return None; }
    let mut next = f.clone();
    let l = next.take_drop(src, one)?;
    let n = stow_loot(m, i.into(), l.clone())?;
    if n < l.qty {
        // Partial deposits keep the rest in the original occupied slot.
        next = f.clone();
        if l.item == STOCK_ITEMS[0] {
            next.use_wood(l.item, n).unwrap();
        } else {
            next.consume_food(l.item, n).unwrap();
        }
    }
    *f = next;
    Some(n == l.qty)
}

// Shared by pocket transfers and world deliveries from wearable containers.
pub(crate) fn stow_room(m: &Map, place: Place, item: usize) -> Option<u32> {
    if !matches!(place,Place::Ground(_) if bin(m,place).is_some())
        && !matches!(place,Place::Cart(id) if id<m.colony.fauna.carts.len())
        && !matches!(place,Place::Furn(id) if m.objects.get(id).is_some_and(|o|capacity(o)>0))
    {
        return None;
    }
    if !allowed_fixture(m, place, item) { return None; }
    if let Some(z) = bin(m, place).and_then(|b| b.rules.as_deref()) {
        if !z.accepts(item) { return None; }
    } else if let Some(k) = STOCK_ITEMS.iter().position(|&id| id == item) {
        if !accepts(m, place, k) {return None;}
    } else if item == crate::inventory::APPLE && !accepts(m, place, 1) && !accepts(m, place, 2) {
        return None;
    }
    let room = available_limit(m, place).saturating_sub(used(&goods(m, place)));
    (room > 0).then_some(if STOCK_ITEMS.contains(&item) {room} else {u32::MAX})
}

/// The same acceptance and capacity rules apply to hauling and direct deposits.
pub(crate) fn garden_stores(m: &Map) -> impl Iterator<Item = (Place, [i32; 2], u8)> + '_ {
    m.objects.iter().enumerate().filter_map(move |(i, o)| {
        let default_rank = garden_rules(&o.kind)?.priority;
        if o.level != 0 || o.group != 0 || o.mine_floor.is_some() || o.elevation != 0.
            || o.decor || o.build_step.is_some() || o.dead()
        {
            return None;
        }
        let at = world(m, o).to_array();
        if crate::settlement::forbidden(m, at) { return None; }
        let place = Place::Furn(i);
        let priority = crate_rules(m, i).map_or(default_rank, |rules| rules.priority);
        Some((place, at, priority))
    })
}

pub(crate) fn stow_loot(m: &mut Map, place: Place, l: Loot) -> Option<u16> {
    stow_room(m, place, l.item)?;
    if let Some(k) = STOCK_ITEMS.iter().position(|id| *id == l.item) {
        let mut pending = [0; 3];
        pending[k] = u32::from(l.qty);
        let empty = goods(m, place)[k] == 0;
        let n = put(m, place, &mut pending, k, u32::from(l.qty));
        if n > 0 && k == 2 {
            let b = bin_mut(m, place);
            b.meat_age = if empty {
                l.wear
            } else {
                b.meat_age.max(l.wear)
            };
        }
        (n > 0).then_some(n as u16)
    } else {
        bin_mut(m, place).gear.push(l.clone());
        Some(l.qty)
    }
}

#[cfg(test)]
mod nearby_tests {
    use super::*;
    use crate::{
        Fighter,
        inventory::{APPLE, GRAIN, MEAT},
    };
    #[test]
    fn garden_storage_limits_items_and_a_feeder_spends_one_portion() {
        use crate::inventory::{STICK, WHEAT_SEED};
        let mut m = Map::blank(16);
        m.objects.push(Object::at("Seed basket", 0, 0, 0));
        m.objects.push(Object::at("Bird feeder", 1, 0, 0));
        let loot = |item| Loot { item, qty: 2, wear: 0, fish: None, origin: 0, pack: None };
        assert!(stow_loot(&mut m, Place::Furn(0), loot(GRAIN)).is_none());
        let seed = loot(WHEAT_SEED);
        let at = crate::settlement::destination(&m, [-2,0], &seed, &Default::default()).unwrap();
        assert_eq!(at, [0,0]);
        crate::settlement::deposit(&mut m, at, seed).unwrap();
        assert!(stow_loot(&mut m, Place::Furn(1), loot(STICK)).is_none());
        assert_eq!(stow_loot(&mut m, Place::Furn(1), loot(GRAIN)), Some(2));
        let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        let at = feeder(&m, Vec3::ZERO, &[GRAIN]).unwrap();
        assert_eq!(feed(&mut m, at, &[GRAIN]), Some(GRAIN));
        assert_eq!(ingredient_count(&m, Place::Furn(1), GRAIN), 1);
        assert_eq!(ingredient_count(&m, Place::Furn(0), WHEAT_SEED), 2);
    }

    #[test]
    fn table_is_only_a_surface() {
        let mut m = Map::blank(16);
        m.objects.push(Object::at("Table", 0, 0, 0));
        bin_mut(&mut m, Place::Furn(0)).goods = [2, 4, 0];
        migrate_tables(&mut m);
        migrate_tables(&mut m);
        assert_eq!(capacity(&m.objects[0]), 0);
        assert!(access(&m, 0, Vec3::ZERO).is_none());
        assert_eq!(m.drops.len(), 2);
        assert_eq!(m.drops[1].loot.qty, 4);
        assert!(m.objects[0].bin.is_none());
    }
    #[test]
    fn space_filters_and_furniture_roundtrip() {
        let mut m = Map::blank(16);
        m.objects.push(Object::at("Desk", 0, 0, 0));
        let mut f = Fighter::new(0.);
        let i = f.store(GRAIN, 10, None, 0).unwrap();
        let p = Place::Furn(0);
        bin_mut(&mut m, p).allow[1] = false;
        assert_eq!(stow(&mut m, 0, &mut f, i, false), None);
        assert_eq!(f.food[0], 10);
        bin_mut(&mut m, p).allow[1] = true;
        assert_eq!(stow(&mut m, 0, &mut f, i, false), Some(false));
        assert_eq!(f.food[0], 2);
        assert_eq!(goods(&m, p)[1], 8);
        assert!(withdraw(&mut m, 0, 1, &mut f, (GRAIN, 7, 0), false, None).is_none());
        withdraw(&mut m, 0, 1, &mut f, (GRAIN, 8, 0), true, None).unwrap();
        assert_eq!(f.food[0], 3);
        let j = f.store(6, 1, None, 2).unwrap();
        stow(&mut m, 0, &mut f, j, false).unwrap();
        assert!(stow(&mut m, 0, &mut f, i, false).is_none());
        let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        let k = withdraw(&mut m, 0, 3, &mut f, (6, 1, 2), false, None).unwrap();
        assert_eq!(f.wear_at(k), 2);
        assert_eq!(goods(&m, p)[1], 7);
        assert!(access(&m, 0, Vec3::ZERO).is_some());
        assert!(access(&m, 0, Vec3::Y * 3.).is_none());
    }
    #[test]
    fn foods_survive_drop_pack_and_storage() {
        let mut m = Map::blank(16);
        let mut o = Object::at("Villager", 0, 0, 0);
        o.person = Some(Box::new(crate::town_colony::Person::new(&m, &o, 0)));
        m.objects.push(o);
        m.objects.push(Object::at("Cabinet", 1, 0, 0));
        let mut f = crate::town_health::fighter(&m.objects[0]);
        f.wear(31);
        for id in [GRAIN, MEAT, APPLE] {
            let i = f.store(id, 3, None, 0).unwrap();
            let drop = f.take_drop(i, true).unwrap();
            assert_eq!(drop.qty, 1);
            assert_eq!(f.food[id - GRAIN], 2);
            f.store(id, 1, None, 0).unwrap();
            if id == GRAIN {
                assert!(!f.make_ration(id));
                assert_eq!(f.food[0], 3);
                f.consume_food(GRAIN, 1).unwrap();
            } else {
                assert!(f.make_ration(id));
            }
        }
        let apples = f.bag.iter().position(|v| *v == Some(APPLE)).unwrap();
        stow(&mut m, 1, &mut f, apples, true).unwrap();
        withdraw(&mut m, 1, 3, &mut f, (APPLE, 1, 0), false, None).unwrap();
        assert_eq!(f.food, [2, 2, 2]);
        m.objects[0].person.as_mut().unwrap().equipment.sync(&f);
        for k in 1..=2 {
            assert_eq!(move_goods(&mut m, Place::Pack(0), Place::Furn(1), k, 2), 2);
            assert_eq!(move_goods(&mut m, Place::Furn(1), Place::Pack(0), k, 1), 1);
        }
        assert_eq!(crate::town_health::fighter(&m.objects[0]).food, [1, 1, 2]);
        assert_eq!(goods(&m, Place::Furn(1)), [0, 1, 1]);
    }
}

// The colony stock and furniture bins keep grain separately from portable gear.
pub(crate) fn ingredient_wear(m: &Map, place: Place, item: usize) -> Option<u8> {
    bin(m, place)?.gear.iter().find(|l| l.item == item && l.qty > 0).map(|l| l.wear)
}

#[cfg(test)]
pub(crate) fn store_sticks(m: &mut Map, qty: u16) {
    m.colony.storage.base.gear.push(Loot {
        item: crate::inventory::STICK, qty, origin: 0, wear: 0, pack: None, fish: None,
    });
}

fn stocked_feeders<'a>(
    m: &'a Map, foods: &'a [usize],
) -> impl Iterator<Item = (usize, Vec3, usize)> + 'a {
    m.objects.iter().enumerate().filter_map(move |(i, o)| {
        if o.kind != "Bird feeder" || o.level != 0 || o.group != 0
            || o.decor || o.build_step.is_some() || o.dead() || o.mine_floor.is_some()
        {
            return None;
        }
        let at = o.center().with_y(crate::town_land::placement_y(m, o) + 0.8);
        let item = foods.iter().copied().find(|&item| {
            fixture_accepts(&o.kind, item) && ingredient_count(m, Place::Furn(i), item) > 0
        })?;
        Some((i, at, item))
    })
}

/// Find a nearby tray stocked with a food this bird will eat.
pub(crate) fn feeder(m: &Map, from: Vec3, foods: &[usize]) -> Option<Vec3> {
    stocked_feeders(m, foods)
        .filter(|(_, at, _)| at.distance_squared(from) <= 28. * 28.)
        .min_by(|a, b| a.1.distance_squared(from).total_cmp(&b.1.distance_squared(from)))
        .map(|(_, at, _)| at)
}

/// Recheck the feeder and its stock when the bird arrives.
pub(crate) fn feed(m: &mut Map, at: Vec3, foods: &[usize]) -> Option<usize> {
    let (i, _, item) = stocked_feeders(m, foods)
        .filter(|(_, tray, _)| tray.xz().distance_squared(at.xz()) < 0.55 * 0.55)
        .min_by(|a, b| a.1.distance_squared(at).total_cmp(&b.1.distance_squared(at)))?;
    spend_ingredient(m, Place::Furn(i), item, 1);
    Some(item)
}

pub(crate) fn ingredient_count(m: &Map, place: Place, item: usize) -> u32 {
    if let Some(k) = STOCK_ITEMS.iter().position(|&id| id == item) {
        return goods(m, place)[k];
    }
    bin(m, place).map_or(0, |b| b.gear.iter().filter(|l| l.item == item)
        .map(|l| u32::from(l.qty)).sum())
}

pub(crate) fn spend_ingredient(m: &mut Map, place: Place, item: usize, mut qty: u16) {
    if let Some(k) = STOCK_ITEMS.iter().position(|&id| id == item) {
        goods_mut(m, place)[k] -= u32::from(qty);
        return;
    }
    let b = bin_mut(m, place);
    for l in b.gear.iter_mut().filter(|l| l.item == item) {
        let used = qty.min(l.qty);
        l.qty -= used;
        qty -= used;
        if qty == 0 { break; }
    }
    debug_assert_eq!(qty, 0);
    b.gear.retain(|l| l.qty != 0);
}
