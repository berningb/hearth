//! Watch supply chain. Materials occupy the stockpile and grain uses native stores.
use super::*;
use crate::inventory::{HERB, HERB_SEED, MEDICINE};
#[path = "camp/bakery.rs"]
mod bakery;
#[path = "camp/clothes.rs"]
mod clothes;
#[path = "camp/downtime.rs"]
mod downtime;
#[path = "camp/growth.rs"]
mod growth;
#[path = "camp/hunt.rs"]
mod hunt;
#[path = "camp/livestock.rs"]
mod livestock;
pub(in crate::town_colony) use livestock::retreat;
#[path = "camp/rooms.rs"]
pub(super) mod rooms;
use crate::inventory::{
    BASKET, GRAIN, HAMMER, HAND, HOE, KNIFE, LEAF, LOG, PLANK, ROCK, SAW, SICKLE, STICK, STRING,
    WHEAT_SEED,
};
use crate::inventory::{BONE, CLOTH, FAT, HIDE, LEATHER, MEAT, NEEDLE, SPEAR};
use crate::items::{LEATHER_VEST, LINEN_SHIRT};
use crate::town_pack::book::{camp_recipe, construction_cost};
pub(in crate::town_colony) use hunt::migrate;
const AXE: usize = 0;
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(in crate::town_colony) enum Task {
    MarkStockpile,
    MarkField,
    Gather(usize),
    Deposit(usize),
    Make(usize),
    Fetch(usize),
    Return(usize),
    Load,
    Supply,
    WildGrain,
    HerbPlot,
    SetUp(#[serde(deserialize_with = "fixture_kind")] Fixture),
    SetUpFloor,
    Stalk,
    Butcher,
    Wear(usize),
    Bakery(bakery::Step),
    Downtime(downtime::Step),
    Livestock(livestock::Step),
    Improve(growth::Step),
}
// Resolve saved building names to the static planner vocabulary. In particular,
// do not forward arbitrary imported strings to construction_cost or leak them.
type Fixture = &'static str;
fn fixture_kind<'de, D: serde::Deserializer<'de>>(d: D) -> Result<&'static str, D::Error> {
    let value = <String as serde::Deserialize>::deserialize(d)?;
    const FIXTURES: &[&str] = &[
        "Well", "Bed", "Hospital bed", "Outhouse", "Tanning Rack", "Table", "Bench",
        "Altar", "Chest", "Crafting Bench", "Lamp", "Grain Grinder", "Firepit", "Stove",
    ];
    FIXTURES.iter().copied().find(|&kind| kind == value)
        .ok_or_else(|| serde::de::Error::unknown_variant(&value, FIXTURES))
}

use Task::*;
pub(in crate::town_colony) const STONE: Task = Improve(growth::Step::Stone);
impl Task {
    // Use the rank of the step performed now. A carpenter may need a
    // hammer, but crafting one is still a job for an enabled crafter.
    pub(in crate::town_colony) fn work_rank(self, p: &Person) -> Option<u8> {
        let [logging, farming, hunting, hauling] = p.priorities();
        Some(match self {
            MarkStockpile | Gather(_) | Load => hauling,
            MarkField | WildGrain | HerbPlot => farming,
            Stalk | Butcher => hunting,
            SetUp(_) | SetUpFloor | Improve(growth::Step::Pave) => p.build_priority,
            Improve(growth::Step::Stone) => p.mine_priority,
            Make(_) | Downtime(downtime::Step::Repair(_)) => p.craft_priority,
            Bakery(_) => p.cook_priority,
            Livestock(livestock::Step::Retreat) => return None,
            Livestock(_) => hauling,
            Fetch(AXE) => logging,
            Fetch(HOE | SICKLE | WHEAT_SEED) => farming,
            Fetch(SPEAR | KNIFE) => hunting,
            Fetch(HAMMER) => p.build_priority,
            Fetch(BASKET) => hauling,
            Fetch(_) => p.craft_priority,
            Downtime(downtime::Step::Practice(AXE)) => logging,
            Downtime(downtime::Step::Practice(HOE)) => farming,
            Downtime(downtime::Step::Practice(SPEAR)) => hunting,
            Downtime(downtime::Step::Practice(_)) => p.build_priority,
            // A priority change cannot strand the worker with a paid load.
            Deposit(_) | Supply | Return(_) | Wear(_) => return None,
        })
    }

    fn permitted(self, p: &Person) -> bool {
        self.work_rank(p).is_none_or(|rank| p.allows(rank))
    }

    pub(in crate::town_colony) fn label(self) -> &'static str {
        match self {
            MarkStockpile => "Marking stockpile",
            MarkField => "Marking growing zone",
            SetUpFloor => "Building an upstairs room",
            SetUp("Bed") => "Making bedding",
            SetUp("Hospital bed") => "Building hospital bed",
            HerbPlot => "Tending healwort",
            Make(MEDICINE) => "Preparing medicine",
            SetUp("Outhouse") => "Building outhouse",
            SetUp("Tanning Rack") => "Building tanning rack",
            SetUp("Bench") => "Building chapel pews",
            SetUp("Altar") => "Building chapel altar",
            SetUp("Table") => "Building work table",
            Stalk => "Hunting deer",
            Butcher => "Butchering deer",
            Wear(_) => "Getting dressed",
            Bakery(step) => step.label(),
            Downtime(s) => s.label(),
            Livestock(s) => s.label(),
            Improve(s) => s.label(),
            SetUp("Grain Grinder") => "Building grain grinder",
            Make(7 | 8 | LEATHER_VEST | LINEN_SHIRT) => "Sewing clothes",
            SetUp("Firepit") => "Building firepit",
            SetUp(kind) => kind,
            Gather(LEAF) => "Gathering leaves",
            Gather(ROCK) => "Gathering stone",
            Gather(STICK) => "Gathering sticks",
            Gather(LOG) => "Collecting logs",
            Gather(_) => "Gathering",
            Deposit(_) => "Stocking camp",
            Make(PLANK) => "Splitting logs",
            Make(WHEAT_SEED) => "Extracting seeds",
            Make(STRING) => "Twisting leaves",
            Make(HAMMER) => "Crafting hammer",
            Make(HOE) => "Crafting hoe",
            Make(AXE) => "Crafting axe",
            Make(_) => "Crafting",
            Fetch(_) => "Collecting supplies",
            Return(_) => "Returning tool",
            Load => "Loading planks",
            Supply => "Delivering planks",
            WildGrain => "Gathering wild grain",
        }
    }
    pub(in crate::town_colony) fn goal(self) -> &'static str {
        match self {
            MarkStockpile => "Choose a place to store supplies",
            MarkField => "Lay out a grain field",
            SetUpFloor => "Make room for more beds",
            SetUp("Bed") => "Prepare sleeping places",
            SetUp("Hospital bed") => "Reserve space for patients",
            HerbPlot | Make(MEDICINE) => "Keep herbal medicine in reserve",
            Bakery(_) => "Keep prepared meals in reserve",
            Downtime(s) => s.goal(),
            Livestock(s) => s.goal(),
            Improve(s) => s.goal(),
            SetUp("Grain Grinder") => "Turn harvested grain into flour",
            SetUp("Outhouse") => "Provide sanitation",
            SetUp("Tanning Rack") => "Dry hides into leather",
            SetUp("Table") => "Prepare a tailoring table",
            Stalk => "Hunt for meat and hides",
            Butcher => "Recover meat, hide and bones",
            Wear(LEATHER_VEST | LINEN_SHIRT) => "Put on clothing",
            Wear(7) => "Put on chest armor",
            Wear(_) => "Put on leg armor",
            Make(7 | 8 | LEATHER_VEST | LINEN_SHIRT) => "Sew protective clothing",
            Make(CLOTH) => "Weave string into cloth",
            Make(NEEDLE) => "Make a bone needle",
            Make(SPEAR) => "Make a hunting spear",
            SetUp("Firepit") => "Prepare campfire",
            SetUp(_) => "Furnish the settlement",
            Make(AXE) => "Make an axe",
            Make(HAMMER) => "Make a hammer",
            Make(HOE) => "Make a hoe",
            Make(STRING) => "Make string",
            Make(PLANK) => "Cut logs into planks",
            Make(WHEAT_SEED) => "Reserve seeds for sowing",
            Make(KNIFE) => "Make a knife",
            Make(SICKLE) => "Make a sickle",
            Make(SAW) => "Make a hand saw",
            Make(BASKET) => "Weave a basket",
            Fetch(AXE) => "Equip axe",
            Fetch(HAMMER) => "Equip hammer",
            Fetch(HOE) => "Equip hoe",
            Fetch(WHEAT_SEED) => "Plant grain",
            Gather(ROCK) => "Collect loose stone",
            Gather(STICK) => "Collect fallen sticks",
            Gather(LEAF) => "Gather leaves for string",
            Gather(LOG) => "Collect felled timber",
            WildGrain => "Find food and seed grain",
            Load | Supply => "Supply building site",
            Return(_) => "Share equipment",
            Deposit(_) => "Bring materials home",
            _ => "Prepare supplies",
        }
    }
    pub(in crate::town_colony) fn seconds(self) -> f32 {
        match self {
            MarkStockpile => 4.,
            MarkField => 6.,
            Make(PLANK) => 3.,
            Bakery(_) => 2.,
            Downtime(s) => s.seconds(),
            Livestock(s) => s.seconds(),
            Improve(s) => s.seconds(),
            Stalk => 1.2,
            Butcher => 3.,
            SetUpFloor => 8.,
            SetUp(_) => 4.,
            Make(_) => 2.,
            Gather(_) | WildGrain => 1.6,
            _ => 0.7,
        }
    }
    pub(in crate::town_colony) fn item(self) -> Option<usize> {
        match self {
            Gather(id) | Deposit(id) | Make(id) | Fetch(id) | Return(id) => Some(id),
            Load | Supply => Some(PLANK),
            WildGrain => Some(GRAIN),
            HerbPlot => Some(HERB),
            SetUp(_) | SetUpFloor | MarkStockpile | MarkField => None,
            Stalk => Some(SPEAR),
            Butcher => Some(KNIFE),
            Wear(id) => Some(id),
            Bakery(step) => Some(step.output().0),
            Downtime(s) => s.item(),
            Livestock(s) => s.item(),
            Improve(s) => s.item(),
        }
    }
}
fn base(m: &Map) -> IVec2 {
    IVec2::from_array(m.colony.store)
}
fn pos(m: &Map, at: IVec2) -> Vec3 {
    Vec3::new(
        at.x as f32 + 0.5,
        m.tile(at.x, at.y).height as f32 * 0.25,
        at.y as f32 + 0.5,
    )
}
fn ground(m: &Map, id: usize, at: IVec2) -> Option<usize> {
    m.drops.iter().position(|d| {
        d.loot.item == id
            && d.loot.qty > 0
            && !crate::items::spoiled(id, d.loot.wear)
            && d.embedded.is_none()
            && tile(Vec3::from_array(d.at)) == at
    })
}
fn stock_tile(m: &Map, id: usize) -> IVec2 {
    let offset = match id {
        LOG | STICK | ROCK => -1,
        LEAF | HIDE | BONE | FAT | HERB | HERB_SEED => 1,
        _ => 0,
    };
    base(m) + ivec2(offset, 0)
}
pub(in crate::town_colony) fn pile(m: &Map, id: usize) -> u32 {
    if id == PLANK {
        return m.colony.stock[0];
    }
    if id == GRAIN {
        return storage::totals(m)[1];
    }
    m.drops
        .iter()
        .filter(|d| {
            d.loot.item == id
                && d.embedded.is_none()
                && tile(Vec3::from_array(d.at)) == stock_tile(m, id)
                && !crate::items::spoiled(id, d.loot.wear)
        })
        .map(|d| u32::from(d.loot.qty))
        .sum()
}
pub(super) fn put(m: &mut Map, id: usize, n: u16, wear: u8) {
    if id == MEAT {
        m.colony.stock[2] += u32::from(n);
        return;
    }
    if id == PLANK {
        m.colony.stock[0] += u32::from(n);
        return;
    }
    if crate::items::CATALOG[id].stack
        && let Some(i) = ground(m, id, stock_tile(m, id))
        && let Some(new) = m.drops[i].loot.qty.checked_add(n)
    {
        m.drops[i].loot.qty = new;
        return;
    }
    crate::town_harvest::product(m, pos(m, stock_tile(m, id)), id, n, wear);
}
#[test]
fn barracks_recruits_without_grain_or_medicine_then_splits() {
    let mut m = super::world(731);
    let mut hall = Object::at("Room", -7, -5, 0);
    hall.w = 7;
    hall.d = 3;
    hall.roof = 0;
    hall.group = m.next_id();
    m.objects.push(hall);
    for _ in 0..5 {
        let bed = growth::inside_bed(&m, false).unwrap();
        assert_ne!(bed.x, -4);
        m.objects.push(bed);
    }
    assert_eq!(super::indoor_beds(&m).count(), 5);
    assert_eq!(super::admission(&m, 4), Err("Need another outhouse"));
    let fifth = m.objects.len() - 1;
    m.objects.push(Object::at("Outhouse", -6, 1, 0));
    assert_eq!(super::admission(&m, 4), Err("Need another outhouse"));
    m.objects.push(Object::at("Outhouse", 5, 1, 0));
    assert_eq!(super::admission(&m, 4), Err("Need more prepared meals"));
    put(&mut m, crate::inventory::COOKED_MEAT, 10, 0);
    assert!(super::admission(&m, 4).is_ok());
    m.objects[fifth].medical = true;
    assert_eq!(super::admission(&m, 4), Err("Need another indoor bed"));
    m.objects[fifth].medical = false;
    for x in [1, 5, 9, 13, 17] {
        let mut room = Object::at("Room", x, -5, 0);
        room.w = 3;
        room.d = 3;
        room.group = m.next_id();
        m.objects.push(room);
    }
    assert_eq!(growth::inside_bed(&m, true).unwrap().x, 17);
}

#[test]
fn stockpile_leaves_the_street_open_and_privies_keep_their_distance() {
    let mut m = super::world(731);
    for id in [LOG, LEAF, HAMMER] {
        assert_ne!(stock_tile(&m, id).x, 0);
    }
    let hall = Object::at("Room", -6, -5, 0);
    m.objects.push(hall.clone());
    let privy = campsite(&m, "Outhouse").unwrap();
    assert!(
        hall.tiles()
            .all(|cell| (cell - privy.pos()).length_squared() >= 16)
    );
    assert!(!privy_site(
        &m,
        &Object::at("Outhouse", hall.x, hall.z + hall.d, 0)
    ));
}

#[test]
fn outside_bed_takes_priority_over_new_bedding() {
    let mut m = Map::blank(32);
    let mut hall = Object::at("Room", -3, -5, 0);
    hall.w = 7;
    hall.d = 3;
    hall.group = m.next_id();
    m.objects.push(hall);
    m.objects.push(Object::at("Bed", 2, 2, 0));
    move_bedding(&mut m);
    assert!(pending_bed(&m));
    assert_eq!(m.objects.len(), 2);
    assert!(campsite(&m, "Bed").is_none());
}
#[test]
fn upstairs_expansion_links_sleeping_room_and_clear_landing() {
    let mut m = super::world(731);
    let mut hall = Object::at("Room", -7, -5, 0);
    hall.w = 7;
    hall.d = 5;
    hall.group = m.next_id();
    m.objects.push(hall.clone());
    let (upper, ladder) = upstairs_site(&m).expect("hall has a clear upstairs site");
    assert_eq!(upper.level, 1);
    assert_eq!(upper.group, hall.group);
    assert_eq!(upper.room_goal, None);
    assert!(!upper.double_height);
    assert_eq!(ladder.level, 0);
    assert_eq!(ladder.group, hall.group);
    assert!(crate::construction::access(&m, &ladder).is_some());
}

pub(in crate::town_colony) fn spend(m: &mut Map, id: usize, n: u16) {
    if id == PLANK {
        m.colony.stock[0] -= u32::from(n);
        return;
    }
    if id == GRAIN {
        for _ in 0..n {
            assert!(storage::take_grain(m), "validated grain supply");
        }
        return;
    }
    for _ in 0..n {
        let i = ground(m, id, stock_tile(m, id)).expect("validated camp ingredients");
        m.drops[i].loot.qty -= 1;
        if m.drops[i].loot.qty == 0 {
            m.drops.remove(i);
        }
    }
}
pub(super) fn scatter(m: &mut Map, seed: u32) {
    let wild_grain = |x, z| {
        let mut plant = Object::at("Grain", x, z, 0);
        plant.wild_crop = true;
        plant
    };
    // Finite natural finds. No finished tools, prepared seed or building stock.
    let mut rng = seed;
    let mut cells = HashSet::new();
    for n in 0..132 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let at = ivec2(
            ((rng >> 16) % 32) as i32 - 25,
            ((rng >> 8) % 38) as i32 - 19,
        );
        if at.abs().max_element() < 6
            || ((-7..=-1).contains(&at.x) && (-5..=-3).contains(&at.y))
            || m.water_depth(at) > 0
            || m.objects.iter().any(|o| o.contains(at))
            || !cells.insert(at)
        {
            continue;
        }
        if n % 10 == 0 {
            m.objects.push(wild_grain(at.x, at.y));
            continue;
        }
        let (item, qty) = match n % 3 {
            0 => (ROCK, 2),
            1 => (STICK, 3),
            _ => (LEAF, 6),
        };
        crate::town_harvest::product(m, pos(m, at), item, qty, 0);
    }
    for (x, z) in [(-5, 1), (-3, -2), (4, -2)] {
        m.objects.push(wild_grain(x, z));
    }
}
fn held(p: &Person, id: usize) -> bool {
    p.equipment.has_loose(id)
}
fn busy(m: &Map, task: Task) -> bool {
    m.objects
        .iter()
        .filter_map(|o| o.person.as_ref()?.job())
        .any(|j| j.action == Camp(task))
}
fn order(m: &Map, p: &mut Person, r: &Routes, j: Job) -> bool {
    if p.permits_job(j) && let Some(path) = r.find(m, p.position, j) {
        p.assign(j);
        p.path = path;
        return true;
    }
    false
}
fn local(m: &Map, p: &mut Person, r: &Routes, t: Task) -> bool {
    order(
        m,
        p,
        r,
        Job {
            at: base(m),
            action: Camp(t),
        },
    )
}
// Plan and collect the same carryable amount. A loaded worker must not
// repeatedly walk to a stack that cannot fit in their remaining pockets.
fn pickup_count(f: &crate::Fighter, loot: &crate::inventory::Loot, fetch: bool) -> u16 {
    let mut bundle = loot.clone();
    bundle.qty = bundle.qty.min(f.pocket_room(bundle.item));
    if fetch || !crate::items::CATALOG[bundle.item].stack {
        bundle.qty = bundle.qty.min(1);
    }
    if bundle.qty > 0 && f.clone().receive_loot(bundle.clone(), None).is_some() {
        bundle.qty
    } else {
        0
    }
}

fn gather_cells(m: &Map, p: &Person, taken: &HashSet<IVec2>, id: usize) -> HashSet<IVec2> {
    let mut f = crate::Fighter::new(0.);
    p.equipment.apply(&mut f);
    let mut fits = HashMap::new();
    let claims = std::cell::OnceCell::new();
    let near_camp = p.hunger.min(p.needs.water).min(p.energy) < 34.;
    m.drops.iter().enumerate()
        .filter(|(_, d)| d.loot.item == id && d.loot.qty > 0 && d.embedded.is_none()
            && !crate::items::spoiled(id, d.loot.wear)
            && *fits.entry((d.loot.qty,d.loot.wear)).or_insert_with(|| pickup_count(&f, &d.loot, false) > 0))
        .filter(|&(i, _)| claims.get_or_init(|| tools::Claims::read(m)).free_drop(m,i) > 0)
        .map(|(_, d)| tile(Vec3::from_array(d.at)))
        // Leave cross-map supply runs to rested hands. Keep urgent fuel
        // and tool collection possible around the kitchen and fields.
        .filter(|&a| !near_camp || (a - base(m)).length_squared() <= 24 * 24)
        .filter(|&a| a != stock_tile(m, id) && !taken.contains(&a) && m.water_depth(a) == 0
            && (id != LEATHER || !crate::settlement::forbidden(m, a.to_array())))
        .collect()
}

fn gather(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>, id: usize) -> bool {
    if !Gather(id).permitted(p) { return false; }
    let cells = gather_cells(m, p, taken, id);
    if let Some((at, path)) = r.nearest_work(m, p.position, &cells) {
        p.assign(Job {
            at,
            action: Camp(Gather(id)),
        });
        p.path = path;
        return true;
    }
    false
}
fn make(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>, id: usize) -> bool {
    if busy(m, Make(id)) || (id == PLANK && keep_logs(m)) {
        return false;
    }
    let Some((cost, _, needs_bench)) = camp_recipe(id) else {
        return false;
    };
    if needs_bench && !m.objects.iter().any(|o| o.kind == "Crafting Bench") {
        return setup(m, p, r, taken, "Crafting Bench");
    }
    for &(key, qty) in cost {
        if pile(m, key) >= u32::from(qty) {
            continue;
        }
        if key == STRING {
            return make(m, p, r, taken, STRING);
        }
        if key == GRAIN {
            return false;
        }
        if busy(m, Gather(key)) || busy(m, Deposit(key)) {
            return false;
        }
        return gather(m, p, r, taken, key);
    }
    if !Make(id).permitted(p) { return false; }
    if let Some((bench, path)) = m.objects.iter()
        .filter(|o| {
            o.kind == "Crafting Bench" && (needs_bench || o.group != 0)
                && o.work_order.is_none() && o.relocate_to.is_none()
        })
        .find_map(|o| r.cooking_path(m, p.position, o).map(|path| (o, path)))
    {
        p.assign(Job {
            at: bench.pos(),
            action: Camp(Make(id)),
        });
        p.path = path;
        return true;
    }
    !needs_bench && local(m, p, r, Make(id))
}
fn request(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>, id: usize) -> bool {
    if held(p, id) {
        return false;
    }
    if let Some(i) = ground(m, id, stock_tile(m, id))
        && !busy(m, Fetch(id))
    {
        let mut f = crate::Fighter::new(0.);
        p.equipment.apply(&mut f);
        return pickup_count(&f, &m.drops[i].loot, true) > 0 && local(m, p, r, Fetch(id));
    }
    if busy(m, Fetch(id))
        || id != WHEAT_SEED && m.objects
            .iter()
            .any(|o| !o.dead() && o.person.as_ref().is_some_and(|q| held(q, id)))
    {
        return false;
    }
    make(m, p, r, taken, id)
}
fn missing(site: &Object) -> u16 {
    let cost = crate::town_pack::book::build_cost(&site.kind, &site.build_paid)
        .and_then(|c| c.iter().find(|(id, _)| *id == PLANK))
        .map_or(0, |x| x.1);
    cost.saturating_sub(
        site.build_paid
            .iter()
            .find(|(id, _)| *id == PLANK)
            .map_or(0, |x| x.1),
    )
}
// Hand-built bedding uses the native bed's sleep, ownership and placement rules.
fn setup_cost(kind: &str) -> &'static [(usize, u16)] {
    if kind == "Bed" {
        &[(LEAF, 8), (STICK, 4), (STRING, 1)]
    } else {
        construction_cost(kind).unwrap()
    }
}
fn pending_bed(m: &Map) -> bool {
    m.objects
        .iter()
        .any(|o| o.kind == "Bed" && !o.prison_bed && o.relocate_to.is_some())
}

fn needs_floor(m: &Map) -> bool {
    let population = m
        .objects
        .iter()
        .filter(|o| o.kind == "Villager" && !o.dead() && !o.undead())
        .count();
    population > 0
        && !pending_bed(m)
        && super::indoor_beds(m).count() <= population
        && growth::inside_bed(m, false).is_none()
}

fn privy_site(m: &Map, o: &Object) -> bool {
    let front = tile(o.center()) + IVec2::Y;
    m.inside(front)
        && m.water_depth(front) == 0
        && !m.objects.iter().any(|b| {
            b.level == 0
                && b.person.is_none()
                && (b.contains(front)
                    || ((crate::town::home(b)
                        || matches!(b.kind.as_str(), "Bed" | "Hospital bed"))
                        && b.tiles().any(|at| (at - o.pos()).length_squared() < 16)))
        })
        && !m.plan.blueprints.iter().any(|b| b.contains(front))
        && !(-3..=3).any(|x| {
            (-3..=3)
                .any(|z| x * x + z * z < 16 && super::townscape::reserved(m, o.pos() + ivec2(x, z)))
        })
}

pub(super) fn campsite(m: &Map, kind: &str) -> Option<Object> {
    if matches!(kind, "Bench" | "Altar" | "Lamp")
        && let Some(site) = rooms::chapel_site(m, kind)
    {
        return Some(site);
    }
    if matches!(kind, "Bench" | "Altar") {
        return None;
    }
    let pop = || {
        m.objects
            .iter()
            .filter(|o| o.kind == "Villager" && !o.dead() && !o.undead())
            .count()
    };
    let limit = match kind {
        "Bed" => pop() + 1,
        "Outhouse" => (pop() + 1).div_ceil(4),
        "Chest" | "Lamp" => pop().div_ceil(5),
        "Hospital bed" => pop().div_ceil(10),
        "Grain Grinder" => bakery::mill_target(pop() as u32),
        _ => 1,
    };
    let existing = m
        .objects
        .iter()
        .filter(|o| o.kind == kind && (kind != "Bed" || !o.medical && !o.prison_bed))
        .count();
    if existing >= limit {
        return None;
    }
    if kind == "Bed" {
        if pending_bed(m) {
            return None;
        }
        // Leave a place for a sleeping resident's camp bed until they wake.
        if existing >= pop()
            && m.objects
                .iter()
                .filter_map(beds::eligible)
                .filter_map(|p| p.bed.and_then(|i| m.objects.get(i)))
                .any(|o| o.kind == "Bed" && !o.prison_bed && !o.medical && o.group == 0)
        {
            return None;
        }
        if let Some(b) = growth::inside_bed(m, false) {
            return Some(b);
        }
        if existing >= pop() {
            return None;
        }
    }
    if kind == "Stove" {
        return rooms::stove_site(m);
    }
    let preferred: &[(i32, i32)] = match kind {
        "Well" => &[(4, 4), (-5, 4), (3, -5), (-4, -5)],
        "Bed" => &[(-2, 2), (-1, 2), (0, 2)],
        "Hospital bed" => &[(3, 1), (5, 1)],
        "Outhouse" => &[(-9, 1), (9, 1), (-10, 1), (10, 1)],
        "Table" => &[(-2, -1), (-3, 1), (1, -1)],
        "Grain Grinder" => &[(2, -1), (4, -1)],
        "Firepit" => &[(4, 1)],
        "Crafting Bench" => &[(-5, -1)],
        "Tanning Rack" => &[(3, -1), (-4, 1), (5, -1)],
        _ => &[],
    };
    preferred
        .iter()
        .copied()
        .chain(
            (1..m.size / 2)
                .flat_map(|i| [-i, i])
                .flat_map(|x| (-2..=1).map(move |z| (x, z))),
        )
        .map(|(x, z)| Object::at(kind, x, z, 0))
        .find(|o| {
            m.inside(o.pos())
                && m.water_depth(o.pos()) == 0
                && !o.contains(base(m))
                && !m
                    .objects
                    .iter()
                    .any(|b| b.kind != "Villager" && b.overlaps(o))
                && !o.tiles().any(|at| {
                    !m.inside(at) || m.plan.area_at(at.to_array()).is_some()
                        || matches!(at.y, -2 | 0 | 3)
                        || at.x == 0
                        || (at.y == base(m).y && (at.x - base(m).x).abs() <= 1)
                        || m.tile(at.x, at.y).kind == "Path"
                        || m.objects.iter().any(|v| {
                            v.kind == "Outhouse" && privy::entrance(m, v.pos()) == Some(at)
                        })
                })
                && (kind != "Outhouse" || privy_site(m, o))
                && (kind != "Table" || (o.pos() - base(m)).length_squared() <= 8)
                && !m.plan.blueprints.iter().any(|b| b.overlaps(o))
                && m.allowed(o)
        })
}
pub(super) fn move_bedding(m: &mut Map) {
    if m.objects
        .iter()
        .any(|o| o.kind == "Bed" && !o.prison_bed && o.relocate_to.is_some())
    {
        return;
    }
    let shared = rooms::barracks(m).map(|o| o.group);
    let split = rooms::homes(m).next().is_some() && rooms::bunks(m) > 1;
    let mut candidates: Vec<_> = m
        .objects
        .iter()
        .enumerate()
        .filter(|(i, o)| {
            o.kind == "Bed"
                && !o.medical && !o.prison_bed
                && (o.group == 0 || (split && Some(o.group) == shared))
                && !m
                    .objects
                    .iter()
                    .filter_map(beds::eligible)
                    .any(|p| p.bed == Some(*i))
        })
        .map(|(i, _)| i)
        .collect();
    candidates.sort_by_key(|&i| (m.objects[i].group != 0, m.objects[i].bed_owner.is_none()));
    if candidates.is_empty() {
        return;
    }
    // The layout is immutable until designation. Preserve bed and slot order.
    let mut slots = Vec::new();
    growth::bed_slot(m, true, |slot| {
        slots.push((slot.group, slot.pos(), slot.level));
        false
    });
    let mut checks = nav::RelocationChecks::default();
    for i in candidates {
        let group = m.objects[i].group;
        if let Some(&(_, at, level)) = slots.iter().find(|&&(target, at, level)| {
            (group == 0 || group != target)
                && relocation::destination_object_on_floor(m, i, at, level).is_some()
        }) && relocation::designate_checked(m, i, at, level, &mut checks).is_ok() {
            break;
        }
    }
}
pub(in crate::town_colony) fn prepared(m: &Map) -> u32 {
    bakery::portions(m)
}
// A compact upstairs room costs for its floor, perimeter walls and roof.
const UPSTAIRS_COST: &[(usize, u16)] = &[(PLANK, 24), (STICK, 6)];

fn walkable_landing(m: &Map, room: &Object, cell: IVec2) -> bool {
    if !room.contains(cell) { return false; }
    let ladder = Object::at("Ladder", cell.x, cell.y, 0);
    !m.objects.iter().any(|o| {
        o.level == room.level
            && o.mine_floor == room.mine_floor
            && !crate::town::home(o)
            && !matches!(
                o.kind.as_str(),
                "Floor" | "Rug" | "Door" | "Opening" | "Window" | "Gap"
            )
            && o.overlaps(&ladder)
    })
}

fn connected_landings(m: &Map, room: &Object) -> HashSet<IVec2> {
    let mut seen = HashSet::new();
    let mut todo = VecDeque::new();
    let dirs = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X];
    crate::town_buildings::barriers(m, room, |at, side, _, feature| {
        if !matches!(feature, "Door" | "Opening") || !room.contains(at) {
            return;
        }
        let outside = at + dirs[side];
        let shared = m.objects.iter().any(|o| {
            crate::town::home(o)
                && o.group != room.group
                && o.level == room.level
                && o.contains(outside)
        });
        if room.level == 0 && !shared && walkable_landing(m, room, at) {
            todo.push_back(at);
        }
    });
    for o in m.objects.iter().filter(|o| {
        o.group == room.group
            && matches!(o.kind.as_str(), "Stairs" | "Ladder")
            && o.level < room.level
    }) {
        if let Some(link) = crate::construction::access(m, o)
            && link.upper == room.level
        {
            let at = tile(link.head);
            if walkable_landing(m, room, at) {
                todo.push_back(at);
            }
        }
    }
    while let Some(at) = todo.pop_front() {
        if !seen.insert(at) {
            continue;
        }
        for d in dirs {
            let next = at + d;
            if !seen.contains(&next) && walkable_landing(m, room, next) {
                todo.push_back(next);
            }
        }
    }
    seen
}

fn upstairs_site(m: &Map) -> Option<(Object, Object)> {
    let mut sleeping_groups: Vec<u64> = rooms::homes(m).map(|o| o.group).collect();
    sleeping_groups.extend(rooms::barracks(m).map(|o| o.group));
    sleeping_groups.sort_unstable();
    sleeping_groups.dedup();
    let mut groups: Vec<u64> = m
        .objects
        .iter()
        .filter(|o| {
            o.kind == "Room"
                && o.group != 0
                && !o.diagonal
                && !o.double_height
                && o.mine_floor.is_none()
                && o.build_step.is_none()
                && o.work_order.is_none()
                && sleeping_groups.contains(&o.group)
        })
        .map(|o| o.group)
        .collect();
    groups.sort_unstable();
    groups.dedup();
    for group in groups {
        let Some(top) = m
            .objects
            .iter()
            .filter(|o| o.group == group && o.kind == "Room")
            .map(|o| o.level)
            .max()
        else {
            continue;
        };
        if !(0..3).contains(&top)
            || m.objects
                .iter()
                .any(|o| o.group == group && o.level == top + 1)
        {
            continue;
        }
        let Some(lower) = m
            .objects
            .iter()
            .find(|o| o.group == group && o.kind == "Room" && o.level == top)
        else {
            continue;
        };
        if lower.w < 3
            || lower.d < 3
            || lower.double_height
            || lower.diagonal
            || lower.mine_floor.is_some()
            || !lower.missing.is_empty()
            || !crate::town_rooms::accessible_storeys(m, group).contains(&top)
        {
            continue;
        }
        let mut upper = lower.clone();
        upper.level = top + 1;
        upper.room_goal = None;
        upper.double_height = false;
        upper.build_step = None;
        upper.work_order = None;
        upper.roof = 1;
        upper.roofs.clear();
        upper.roof_colors.clear();
        upper.missing.clear();
        upper.walls.clear();
        upper.windows.clear();
        upper.wall_finishes.clear();
        upper.corners.clear();
        if !m.allowed(&upper) {
            continue;
        }
        let connected = std::cell::OnceCell::new();
        for at in lower.tiles().filter(|&at| {
            [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
                .into_iter()
                .all(|d| lower.contains(at + d))
        }) {
            if !walkable_landing(m, lower, at) {
                continue;
            }
            let mut ladder = Object::at("Ladder", at.x, at.y, 0);
            ladder.group = group;
            ladder.level = top;
            ladder.mine_floor = None;
            let Some(link) = crate::construction::access(m, &ladder) else {
                continue;
            };
            let low = tile(link.foot);
            let high = tile(link.head);
            if !connected.get_or_init(|| connected_landings(m, lower)).contains(&low) || !upper.contains(high) {
                continue;
            }
            if !m.allowed(&ladder) {
                continue;
            }
            return Some((upper, ladder));
        }
    }
    None
}

fn building_entrance(m: &Map, group: u64) -> Option<IVec2> {
    let room = m
        .objects
        .iter()
        .find(|o| o.group == group && o.level == 0 && o.kind == "Room")?;
    Some(room.pos() + ivec2(room.w / 2, if room.yaw == 2 { -1 } else { room.d }))
}

fn setup_floor(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>) -> bool {
    let Some(at) = upstairs_site(m).and_then(|(room, _)| building_entrance(m, room.group)) else {
        return false;
    };
    for &(id, n) in UPSTAIRS_COST {
        if pile(m, id) >= u32::from(n) {
            continue;
        }
        if id == PLANK {
            return make(m, p, r, taken, PLANK);
        }
        return !busy(m, Gather(id)) && !busy(m, Deposit(id)) && gather(m, p, r, taken, id);
    }
    if !held(p, HAMMER) {
        return request(m, p, r, taken, HAMMER);
    }
    order(
        m,
        p,
        r,
        Job {
            at,
            action: Camp(SetUpFloor),
        },
    )
}

fn setup(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>, kind: &'static str) -> bool {
    if ![p.build_priority, p.craft_priority, p.priorities()[3]].into_iter().any(|rank| p.allows(rank))
        || busy(m, SetUp(kind))
    {
        return false;
    }
    let Some(site) = campsite(m, kind) else { return false };
    for &(id, n) in setup_cost(kind) {
        if pile(m, id) >= u32::from(n) {
            continue;
        }
        if id == CLOTH {
            return make(m, p, r, taken, CLOTH);
        }
        if id == STRING {
            return make(m, p, r, taken, STRING);
        }
        if id == PLANK {
            return false;
        }
        return !busy(m, Gather(id)) && !busy(m, Deposit(id)) && gather(m, p, r, taken, id);
    }
    if !matches!(kind, "Bed" | "Firepit") && !held(p, HAMMER) {
        return request(m, p, r, taken, HAMMER);
    }
    let job = Job { at: site.pos(), action: Camp(SetUp(kind)) };
    if taken.contains(&job.at) || !p.permits_job(job) {
        return false;
    }
    let Some(mut path) = r.find(m, p.position, Job { at: base(m), ..job }) else {
        return false;
    };
    let pickup = path.back().map_or(p.position, |step| step.dest);
    let Some(approach) = r.build_path(m, pickup, &site) else { return false };
    path.extend(approach);
    p.assign(job);
    p.path = path;
    true
}
pub(in crate::town_colony) fn wake_for_need(
    m: &Map,
    p: &mut Person,
    r: &Routes,
    taken: &HashSet<IVec2>,
) -> bool {
    if livestock::retreat(m, p, r) {
        return true;
    }
    let mut needs = [
        (p.needs.water, Drink),
        (p.hunger, Eat),
        (p.needs.bladder, Privy),
    ];
    needs.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (value, action) in needs {
        if value >= if action == Drink { 32. } else { 18. } {
            continue;
        }
        if action == Drink
            && let Some((at, path)) = r.watch_water(m, p.position)
        {
            p.assign(Job { action, at });
            p.path = path;
            return true;
        }
        if needs::choices(m, p, action).into_iter().any(|job| {
            if action == Eat {
                bakery::meal(m, p, r, taken, job)
            } else {
                order(m, p, r, job)
            }
        }) {
            return true;
        }
    }
    false
}

fn keep_logs(m: &Map) -> bool {
    if m.colony.watch_perimeter.is_none() || pile(m, LOG) >= 3
        || m.plan.blueprints.iter().any(|b| b.kind == "Palisade")
    { return false; }
    // Give each new entrance a flanking section, then let the saw
    // replenish planks for the next entrance and unfinished housing.
    let gates = m.objects.iter().filter(|o| o.kind == "Gate").count();
    let walls = m.objects.iter().filter(|o| o.kind == "Palisade").count();
    m.colony.stock[0] >= 12 || walls < gates
}

fn timber_work(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>) -> bool {
    if m.colony.watch_perimeter.is_some() && pile(m, LOG) < 3
        && !busy(m, Gather(LOG)) && gather(m, p, r, taken, LOG)
    {
        return true;
    }
    // A craft specialist can split timber with a saw while another worker
    // uses the camp axe. Never make a crafter fetch a disabled logging tool.
    if (held(p, AXE) || held(p, SAW)) && !keep_logs(m) && pile(m, LOG) > 0
        && Make(PLANK).permitted(p)
    {
        if held(p, SAW) { tools::equip_tool(p, SAW); }
        if make(m, p, r, taken, PLANK) { return true; }
    }
    if !held(p, AXE) {
        if request(m, p, r, taken, AXE) {
            return true;
        }
        if pile(m, LOG) < 2 && !busy(m, Gather(LOG)) && gather(m, p, r, taken, LOG) {
            return true;
        }
    } else {
        // Loose river logs can be a whole map away. Search trees and
        // carryable logs together so a nearby pine can supply the camp.
        let chop = p.permits_job(Job { at: base(m), action: Chop });
        let collect = Gather(LOG).permitted(p);
        if !chop && !collect { return false; }
        let logs = if collect { gather_cells(m, p, taken, LOG) } else { HashSet::new() };
        let timber = m
            .objects
            .iter()
            .filter(|o| {
                chop && crate::town_harvest::tree(o)
                    && !taken.contains(&o.pos())
                    && work(o).is_some_and(|j| j.action == Chop)
                    && m.water_depth(o.pos()) == 0
            })
            .map(Object::pos)
            .chain(logs.iter().copied())
            .collect();
        if let Some((at, path)) = r.nearest_work(m, p.position, &timber) {
            let action = if logs.contains(&at) { Camp(Gather(LOG)) } else { Chop };
            if action == Chop && !tools::equip_tool(p, AXE) { return false; }
            p.assign(Job { at, action });
            p.path = path;
            return true;
        }
    }
    false
}

// A destroyed section leaves a normal, cancelable plan. Camp supplies
// are separate from building storage, so account for any earlier strikes.
pub(super) fn supply_defense(m: &mut Map) -> bool {
    let Some(index) = m.plan.blueprints.iter().position(|b| {
        matches!(b.kind.as_str(), "Gate" | "Fence Gate" | "Palisade")
            && !m.objects.iter().any(|o| o.person.as_ref().is_some_and(|p|
                p.job().is_some_and(|j| j.action == BuildAt && j.at == b.pos())))
            && construction_cost(&b.kind).is_some_and(|cost| cost.iter().any(|&(id, qty)|
                !b.build_paid.iter().any(|&(item, n)| id == item && n >= qty)))
    }) else { return false };
    let site = &m.plan.blueprints[index];
    let cost = construction_cost(&site.kind).unwrap();
    let claims = tools::Claims::read(m);
    for &(id, qty) in cost {
        let paid = site.build_paid.iter().find(|p| p.0 == id).map_or(0, |p| p.1);
        let held = if id == PLANK { 0 } else { claims.held(tools::Source::Stockpile(stock_tile(m, id)), id) };
        if pile(m, id).saturating_sub(held) < u32::from(qty.saturating_sub(paid)) { return false; }
    }
    for &(id, qty) in cost {
        let paid = m.plan.blueprints[index].build_paid.iter().find(|p| p.0 == id).map_or(0, |p| p.1);
        spend(m, id, qty.saturating_sub(paid));
    }
    m.plan.blueprints[index].build_paid = cost.to_vec();
    true
}

fn construction_work(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>, pop: u32) -> bool {
    if !m.plan.blueprints.is_empty() {
        if held(p, HAMMER) {
            if SetUpFloor.permitted(p) && tools::equip_tool(p, HAMMER) && build_now::plan(m, p, r, taken) {
                return true;
            }
        } else if request(m, p, r, taken, HAMMER) {
            return true;
        }
        if m.colony.stock[0] >= 2
            && !busy(m, Load)
            && m.plan
                .blueprints
                .iter()
                .any(|b| missing(b) > 0 && !taken.contains(&b.pos()))
            && local(m, p, r, Load)
        {
            return true;
        }
    }
    // Peaceful towns still maintain their defenses. Collect sticks directly:
    // sawing another log cannot refill the gate hardware pile.
    let perimeter = m.colony.watch_perimeter.is_some();
    let sticks = pile(m, STICK);
    if perimeter && sticks < 4 && !held(p, STICK)
        && !busy(m, Gather(STICK)) && !busy(m, Deposit(STICK))
        && gather(m, p, r, taken, STICK)
    {
        return true;
    }
    let plank_target = (pop * 4 + 8).max(if perimeter { 12 } else { 0 });
    let want_wood = m.colony.stock[0] < plank_target || keep_logs(m)
        || (!perimeter && sticks < pop + 3);
    if want_wood && timber_work(m, p, r, taken) {
        return true;
    }
    if matches!(p.planning_rank, 0 | 3) && !want_wood && held(p, AXE) && local(m, p, r, Return(AXE)) {
        return true;
    }
    if matches!(p.planning_rank, 0 | 3) && m.plan.blueprints.is_empty() && m.colony.watch_lot.is_none() && held(p, HAMMER) {
        return local(m, p, r, Return(HAMMER));
    }
    false
}

// Snapshot urgent needs outside the rank loop. Finish a carried delivery
// before reserving another job, even when Hauling was just switched off.
pub(in crate::town_colony) fn personal(
    m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>,
) -> bool {
    if livestock::retreat(m, p, r) {
        return true;
    }
    if p.needs.water < 32.
        && (p.hunger > 8. || p.needs.water <= p.hunger)
        && let Some((at, path)) = r.watch_water(m, p.position)
    {
        p.assign(Job { action: Drink, at });
        p.path = path;
        return true;
    }
    let jobs = needs::schedule_with_routes(m, p, taken, Some(r));
    for &j in jobs.iter().filter(|j| j.action.skill().is_none()) {
        if j.action == Rest {
            p.assign(j);
            if let Some((bed, path)) = r.bed(m, p.position, p.bed_resident) {
                p.bed = Some(bed);
                p.path = path;
            }
            return true;
        }
        if j.action == Eat {
            if bakery::meal(m, p, r, taken, j) {
                return true;
            }
            continue;
        }
        if order(m, p, r, j) {
            return true;
        }
    }
    if p.sleep_time(m) {
        p.delay = 1.;
        return true;
    }
    if p.bag[1] > 0 {
        for at in storage::destinations(m, tile(p.position), p.bag) {
            // A mixed load must keep building supplies in the camp stock.
            if at != base(m)
                && (p.bag[0] > 0
                    || p.bag[2] > 0
                    || !m
                        .objects
                        .iter()
                        .any(|o| o.kind == "Chest" && o.relocate_to.is_none() && o.contains(at)))
            {
                continue;
            }
            if order(m, p, r, Job { at, action: Haul }) {
                return true;
            }
        }
    }
    for id in [
        HERB, HERB_SEED, MEAT, HIDE, LEATHER, BONE, FAT, LOG, ROCK, LEAF, STICK,
    ] {
        if held(p, id)
            && order(
                m,
                p,
                r,
                Job {
                    at: stock_tile(m, id),
                    action: Camp(Deposit(id)),
                },
            )
        {
            return true;
        }
    }
    if p.bag[0] > 0 {
        for site in &m.plan.blueprints {
            if missing(site) == 0 || taken.contains(&site.pos()) {
                continue;
            }
            if let Some(path) = r.build_path(m, p.position, site) {
                p.assign(Job {
                    at: site.pos(),
                    action: Camp(Supply),
                });
                p.path = path;
                return true;
            }
        }
        if order(
            m,
            p,
            r,
            Job {
                at: base(m),
                action: Haul,
            },
        ) {
            return true;
        }
    }
    false
}

pub(in crate::town_colony) fn assign(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>, fish: &[fishing::Target]) {
    if p.planning_rank == 0 && personal(m, p, r, taken) { return; }
    // The founder planner can scan every tree, blueprint and enclosure. Do
    // not repeat it on an empty rank (common when all ranks default to 2).
    if p.planning_rank != 0 && !p.priorities().into_iter()
        .chain([p.cook_priority, p.craft_priority, p.fish_priority, p.mine_priority, p.build_priority])
        .any(|rank| p.allows(rank))
    {
        return;
    }
    if p.sleep_time(m) { return; }
    if m.settlement_terrain == crate::town_maps::DRY_PLAINS
        && !m.objects.iter().any(|o| o.kind == "Well")
        && !m.plan.blueprints.iter().any(|o| o.kind == "Well")
        && setup(m, p, r, taken, "Well")
    {
        return;
    }
    // An open breach takes priority over founding another workshop.
    if SetUpFloor.permitted(p) && m.plan.blueprints.iter().any(|b|
        matches!(b.kind.as_str(), "Gate" | "Palisade" | "Fence Gate"))
        && held(p, HAMMER) && tools::equip_tool(p, HAMMER)
        && build_now::plan(m, p, r, taken)
    {
        return;
    }
    // Bring the first three loose logs home even when a house has
    // consumed every plank. Keep only one carrier away from urgent work.
    if m.colony.watch_perimeter.is_some() && pile(m, LOG) < 3
        && !busy(m, Gather(LOG)) && !busy(m, Deposit(LOG)) && !held(p, LOG)
        && gather(m, p, r, taken, LOG)
    {
        return;
    }
    // These are automatic founding steps. The player can draw either zone
    // first, in which case the worker rechecks the designation on arrival.
    if let Some(job) = founding_job(m)
        && !taken.contains(&job.at) && order(m, p, r, job) {
        return;
    }
    let food = pile(m, GRAIN);
    let pop = m.objects.iter().filter(|o| o.resident() && !o.dead()).count() as u32;
    // The active worker is temporarily borrowed out of the map. When the
    // kitchen runs short, claim available batches before starting more work.
    let low_meals = bakery::portions(m) < pop;
    if low_meals && bakery::assign(m, p, r, taken, pop) {
        return;
    }
    let first_shelter = !m.objects.iter().any(|o| o.kind == "Room" && o.level == 0);
    // A fast-growing field can always offer another job. Once grain covers
    // the camp reserve, give the first home a turn before recycling crops.
    let grain_reserve = pop * 2 + 4;
    // A spare bed is useless if every pair of planks goes into the next building.
    let need_privy = !first_shelter
        && m.objects.iter().filter(|o| o.kind == "Outhouse").count() * 4 <= pop as usize
        && super::indoor_beds(m).count() > pop as usize;
    let defer_crops = (first_shelter || need_privy) && food >= grain_reserve;
    // Direct orders already own the pawn. For free workers, check manager
    // designations after urgent needs, before choosing independent work.
    if m.colony.fauna.wilderness {
        let through = if p.planning_rank == 0 { 3 } else { p.planning_rank };
        let mut station_priority = if p.planning_rank == 0 { 0 } else { through - 1 };
        if relocation::plan(m, p, r)
            || animal_work::plan(m, p, r, taken)
            || (!m.plan.orders.is_empty() && designated::plan(m, p, r, taken, through))
            || (!defer_crops && p.bag[1] == 0 && plan_crop(m, p, r, taken))
            || (!m.plan.fishing.is_empty() && fishing::scheduled(m, p, r, fish))
            || cooking::plan(m, p, r, &mut station_priority, through)
            || (m.colony.watch_lot.is_none() && build_now::plan(m, p, r, taken))
        {
            return;
        }
    }
    if !stocked_site(m) {
        if !held(p, STICK) && gather(m, p, r, taken, STICK) { return; }
        if matches!(p.planning_rank, 0 | 3) { p.delay = 0.5; }
        return;
    }
    // At most one extra woodcutter before routine expansion. Leave the
    // rest of the camp available for household jobs and food production.
    if m.colony.watch_perimeter.is_some() && (!low_meals || pile(m, LOG) < 3)
        && (m.colony.stock[0] < 12 || pile(m, LOG) < 6)
        && !m.objects.iter().any(|o| o.person.as_ref().is_some_and(|p| p.job().is_some_and(|j| j.action == Chop)))
        && !busy(m, Gather(LOG)) && !busy(m, Make(PLANK))
        && timber_work(m, p, r, taken)
    {
        return;
    }
    // Finish deliveries first, then accumulate the full privy cost before loading
    // more planks for expansion. Fall through when no valid site or work exists.
    if need_privy && !busy(m, SetUp("Outhouse")) && campsite(m, "Outhouse").is_some() {
        let short = setup_cost("Outhouse").iter()
            .any(|&(id, n)| id == PLANK && pile(m, id) < u32::from(n));
        if short && timber_work(m, p, r, taken)
            || !short && setup(m, p, r, taken, "Outhouse")
        {
            return;
        }
    }
    // Complete deliveries and sanitation first. An existing rack can dry
    // the next hide while the camp works on food, clothing and shelter.
    if m.objects.iter().any(|o| o.kind == "Tanning Rack") {
        if cooking::plan_rack(m, p, r) { return; }
    } else if !first_shelter && p.build_priority > 0
        && !m.plan.blueprints.iter().any(|o| o.kind == "Tanning Rack")
        && crate::town_pack::book::kitchen::loose_hide(m)
        && (if pile(m, PLANK) < 2 { timber_work(m, p, r, taken) }
            else { setup(m, p, r, taken, "Tanning Rack") })
    {
        return;
    }
    if !busy(m, Gather(LEATHER)) && !busy(m, Deposit(LEATHER))
        && m.drops.iter().any(|d| d.loot.item == LEATHER && d.valid()
            && m.objects.iter().any(|o| o.kind == "Tanning Rack" && cooking::at_station(m, o, Vec3::from_array(d.at))))
        && gather(m, p, r, taken, LEATHER)
    {
        return;
    }
    // A single worker must finish the seed and tool chain before filling
    // reserves. Other workers can still forage while those jobs are claimed.
    let mut jobs = needs::schedule_with_routes(m, p, taken, Some(r));
    jobs.retain(|j| {
        !defer_crops && matches!(j.action, Tend | Harvest | Plant)
            && m.objects
                .iter()
                .any(|o| o.kind == "Grain" && o.pos() == j.at && o.work_order.is_some())
    });
    for &j in jobs.iter().filter(|j| matches!(j.action, Tend | Harvest)) {
        if !p.permits_job(j) { continue; }
        if j.action == Harvest && held(p, SICKLE) {
            tools::equip_tool(p, SICKLE);
        }
        if order(m, p, r, j) {
            return;
        }
    }
    // Native zones have no placeholder Grain object. Bootstrap the same
    // hoe and seed chain when normal crop assignment lacked supplies.
    let field_sow = !defer_crops && p.needs.priorities[1] != 0 && crate::settlement::crop_jobs(m).any(|j|
        j.action == crate::settlement::CropWork::Sow && !taken.contains(&IVec2::from_array(j.at))
        && !crate::settlement::forbidden(m, j.at)
        && crate::settlement::sow_seed(m, j.at) == Some(WHEAT_SEED));
    let sow = field_sow || jobs.iter().any(|j| j.action == Plant)
        && (food < pop * 9 || !m.objects.iter().any(|o|
            o.kind == "Grain" && o.work_order.is_some_and(|g| g > 0.)));
    if sow {
        if !held(p, HOE) {
            if request(m, p, r, taken, HOE) {
                return;
            }
        } else if !held(p, WHEAT_SEED) {
            if request(m, p, r, taken, WHEAT_SEED) {
                return;
            }
        } else if MarkField.permitted(p) && tools::equip_tool(p, HOE)
            && jobs.iter().any(|&j| j.action == Plant && order(m, p, r, j))
        {
            return;
        }
    }
    if matches!(p.planning_rank, 0 | 3) && !sow && held(p, HOE) && local(m, p, r, Return(HOE)) {
        return;
    }
    if food < grain_reserve && WildGrain.permitted(p) {
        let mut wild: Vec<_> = m
            .objects
            .iter()
            .filter(|o| o.kind == "Grain" && o.work_order.is_none() && !taken.contains(&o.pos()))
            .map(|o| o.pos())
            .collect();
        wild.sort_by_key(|a| (*a - tile(p.position)).length_squared());
        if wild.into_iter().take(6).any(|at| {
            order(
                m,
                p,
                r,
                Job {
                    at,
                    action: Camp(WildGrain),
                },
            )
        }) {
            return;
        }
    }
    if !low_meals && bakery::assign(m, p, r, taken, pop) {
        return;
    }
    if setup(m, p, r, taken, "Firepit") {
        return;
    }
    if m.objects
        .iter()
        .any(|o| o.kind == "Firepit" && o.fire.is_some_and(|s| s.fuel < 90.))
        && pile(m, STICK) == 0
        && !busy(m, Gather(STICK))
        && !busy(m, Deposit(STICK))
        && gather(m, p, r, taken, STICK)
    {
        return;
    }
    if first_shelter && setup(m, p, r, taken, "Bed") {
        return;
    }
    // Secure the first roof before stocking spare medicine or adding facilities.
    if first_shelter && construction_work(m, p, r, taken, pop) {
        return;
    }
    if pile(m, MEDICINE) < pop + 2 && !busy(m, HerbPlot) && !busy(m, Make(MEDICINE)) {
        if pile(m, HERB) >= 2 && local(m, p, r, Make(MEDICINE)) {
            return;
        }
        if !busy(m, Deposit(HERB))
            && let Some(o) = m
                .objects
                .iter()
                .filter(|o| {
                    o.kind == "Healwort"
                        && !o.zone_crop
                        && (o.work_order.is_some() || crate::town_harvest::fruit(o) == crate::town_harvest::Fruit::Ripe)
                        && !taken.contains(&o.pos())
                        && o.work_order.unwrap_or(1.)
                            >= match o.tended {
                                0 => 0.33,
                                1 => 0.67,
                                _ => 1.,
                            }
                })
                .min_by_key(|o| (tile(p.position) - o.pos()).length_squared())
            && order(
                m,
                p,
                r,
                Job {
                    at: o.pos(),
                    action: Camp(HerbPlot),
                },
            )
        {
            return;
        }
    }
    let bed_relocation_pending = pending_bed(m);
    if rooms::assign(m, p, r, taken) {
        return;
    }
    if SetUpFloor.permitted(p) && !busy(m, SetUpFloor) && needs_floor(m) && setup_floor(m, p, r, taken) {
        return;
    }
    if !first_shelter && !bed_relocation_pending && setup(m, p, r, taken, "Bed") {
        return;
    }
    if setup(m, p, r, taken, "Outhouse") {
        return;
    }
    if m.objects
        .iter()
        .filter_map(beds::eligible)
        .any(|q| q.care.resting && q.needs.water < 45.)
        && pile(m, crate::inventory::CANTEEN) == 0
        && !held(p, crate::inventory::CANTEEN)
        && !m
            .objects
            .iter()
            .filter_map(beds::eligible)
            .any(|q| held(q, crate::inventory::CANTEEN))
        && pile(m, CLOTH) > 0
        && make(m, p, r, taken, crate::inventory::CANTEEN)
    {
        return;
    }
    // Spare hands can still farm when the building work is claimed or blocked.
    if defer_crops && m.colony.fauna.wilderness && p.bag[1] == 0 && plan_crop(m, p, r, taken) {
        return;
    }
    if clothes::assign(m, p, r, taken) || hunt::assign(m, p, r, taken) {
        return;
    }
    if setup(m, p, r, taken, "Hospital bed") {
        return;
    }
    if setup(m, p, r, taken, "Stove") || growth::furnish(m, p, r, taken) {
        return;
    }
    if !first_shelter && construction_work(m, p, r, taken, pop) {
        return;
    }
    if livestock::assign(m, p, r, taken) || growth::assign(m, p, r, taken, pop) {
        return;
    }
    for id in [SICKLE, SAW, BASKET] {
        if id == SAW && !held(p, AXE) && p.priorities()[0] > 0 {
            continue;
        }
        if request(m, p, r, taken, id) {
            return;
        }
    }
    // Practice and idle delays must not hide a lower-ranked productive job.
    if p.planning_rank == 0 { idle(m, p, r, taken); }
}

pub(in crate::town_colony) fn idle(
    m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>,
) {
    if p.delay <= 0. && !downtime::assign(m, p, r, taken) { p.wait_for_work(); }
}
pub(in crate::town_colony) fn finish(m: &mut Map, p: &mut Person, at: IVec2, task: Task) {
    match task {
        Downtime(s) => return downtime::finish(m, p, at, s),
        Livestock(s) => return livestock::finish(m, p, at, s),
        Improve(s) => return growth::finish(m, p, at, s),
        _ => {}
    }
    if matches!(task, Stalk | Butcher) {
        hunt::finish(m, p, at, task);
        return;
    }
    if !matches!(
        task,
        SetUp(_) | Gather(_) | WildGrain | Supply | HerbPlot | Bakery(_) | Make(7 | 8 | LEATHER_VEST | LINEN_SHIRT)
    ) && !(matches!(task, Make(_))
        && m.objects.iter().any(|o| {
            o.kind == "Crafting Bench" && o.pos() == at && cooking::at_station(m, o, p.position)
        }))
        && (tile(p.position)
            - match task {
                Deposit(id) => stock_tile(m, id),
                SetUpFloor | MarkField | MarkStockpile => at,
                _ => base(m),
            })
        .length_squared()
            > 1
    {
        return;
    }
    let mut f = crate::Fighter::new(0.);
    p.equipment.apply(&mut f);
    match task {
        MarkStockpile => {
            choose_store(m);
            let [x,z] = at.to_array();
            if at == base(m) && !stocked_site(m)
                && (x-1..=x+1).all(|i| open_ground(m, [i,z])) {
                crate::settlement::paint(m, crate::settlement::Tool::Stockpile, None, [x-1,z], [x+1,z]);
            }
        }
        MarkField => {
            if stocked_site(m) && let Some((start, end)) = field_site(m) && start == at {
                crate::settlement::paint(m, crate::settlement::Tool::Growing, None, at.to_array(), end.to_array());
            }
        }
        Wear(id) => clothes::wear(m, p, id),
        Bakery(step) => bakery::finish(m, p, at, step),
        Stalk | Butcher | Downtime(_) | Livestock(_) | Improve(_) => unreachable!(),
        Make(id @ (7 | 8 | LEATHER_VEST | LINEN_SHIRT)) => clothes::sew(m, p, id, at),
        WildGrain => unreachable!("wild crop removal is deferred by the actor loop"),
        HerbPlot => {
            if (tile(p.position) - at).length_squared() > 1 {
                return;
            }
            let Some(o) = m
                .objects
                .iter_mut()
                .find(|o| o.kind == "Healwort" && !o.zone_crop && o.pos() == at
                    && (o.work_order.is_some() || crate::town_harvest::fruit(o) == crate::town_harvest::Fruit::Ripe))
            else {
                return;
            };
            if o.work_order.unwrap_or(1.) < 1. {
                o.tended = (o.tended + 1).min(2);
                return;
            }
            if f.store(HERB, 2, None, 0).is_none() {
                return;
            }
            // Sow the single seed from this harvest back into the same plot.
            o.work_order = Some(0.01);
            o.tended = 0;
            p.equipment.sync(&f);
        }
        SetUpFloor => {
            if !needs_floor(m)
                || UPSTAIRS_COST
                    .iter()
                    .any(|&(id, n)| pile(m, id) < u32::from(n))
                || !held(p, HAMMER)
            {
                return;
            }
            if let Some((upper, ladder)) = upstairs_site(m)
                && building_entrance(m, upper.group) == Some(at)
            {
                // The site search validated the two landings against this map.
                m.objects.extend([upper, ladder]);
                m.room_index = None;
                for &(id, n) in UPSTAIRS_COST {
                    spend(m, id, n);
                }
                p.equipment.work_use(HAMMER);
            }
        }
        SetUp(kind) => {
            if kind == "Bed" {
                // An indoor slot can open between job assignment and the next Watch planning tick.
                move_bedding(m);
                if pending_bed(m) {
                    return;
                }
            }
            let cost = setup_cost(kind);
            if cost.iter().any(|&(id, n)| pile(m, id) < u32::from(n)) {
                return;
            }
            if let Some(o) = campsite(m, kind)
                && o.pos() == at
                && build_now::reach(m, &o)(p.position)
                && (matches!(kind, "Bed" | "Firepit") || held(p, HAMMER))
                && m.place(o).is_some()
            {
                if !matches!(kind, "Bed" | "Firepit") {
                    p.equipment.work_use(HAMMER);
                }
                for &(id, n) in cost {
                    spend(m, id, n);
                }
            }
        }
        Gather(id) | Fetch(id) => {
            if id == LEATHER && crate::settlement::forbidden(m, at.to_array()) { return; }
            if let Some(i) = ground(m, id, at) {
                let mut l = m.drops[i].loot.clone();
                // Recheck at arrival. Between planning and collection a doctor,
                // station or issued haul may have reserved part of the same stack.
                l.qty = tools::Claims::read(m).free_drop(m, i) as u16;
                let n = pickup_count(&f, &l, matches!(task, Fetch(_)));
                l.qty = n;
                if n == 0 || f.receive_loot(l, None).is_none() {
                    return;
                }
                m.drops[i].loot.qty -= n;
                if m.drops[i].loot.qty == 0 {
                    m.drops.remove(i);
                }
                p.equipment.sync(&f);
                if matches!(task, Gather(_)) && held(p, BASKET) {
                    p.equipment.work_use(BASKET);
                }
                if matches!(task, Fetch(_)) && id != WHEAT_SEED {
                    tools::equip_tool(p, id);
                }
            }
        }
        Deposit(id) | Return(id) => {
            if let Some(slot) = f.bag.iter().position(|&x| x == Some(id))
                && let Some(l) = f.take_slot(slot)
            {
                if slot == HAND {
                    f.weapon = 3;
                }
                p.equipment.sync(&f);
                put(m, id, l.qty, l.wear);
            }
        }
        Make(id) => {
            let Some((cost, n, needs_bench)) = camp_recipe(id) else {
                return;
            };
            if needs_bench && !m.objects.iter().any(|o| {
                o.kind == "Crafting Bench" && o.pos() == at && o.work_order.is_none()
                    && o.relocate_to.is_none() && cooking::at_station(m, o, p.position)
            }) {
                return;
            }
            if cost.iter().any(|&(k, q)| pile(m, k) < u32::from(q)) {
                return;
            }
            if id == PLANK && !p.equipment.work_use(SAW) && !p.equipment.work_use(AXE) {
                return;
            }
            for &(k, q) in cost {
                spend(m, k, q);
            }
            put(m, id, n, 0);
            if id == PLANK {
                put(m, STICK, 2, 0);
            }
            p.crafting = (p.crafting + 1).min(20);
        }
        Load => {
            if m.colony.stock[0] >= 2 {
                m.colony.stock[0] -= 2;
                p.bag[0] += 2;
            }
        }
        Supply => {
            if let Some(site) = m
                .plan
                .blueprints
                .iter_mut()
                .find(|b| b.pos() == at && missing(b) > 0)
            {
                let n = missing(site).min(p.bag[0] as u16);
                if n > 0 {
                    if let Some((_, paid)) = site.build_paid.iter_mut().find(|(id, _)| *id == PLANK)
                    {
                        *paid += n;
                    } else {
                        site.build_paid.push((PLANK, n));
                    }
                    p.bag[0] -= u32::from(n);
                }
            }
        }
    }
}
