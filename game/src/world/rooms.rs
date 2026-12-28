//! Derive room roles from finished, accessible furniture. No saved room IDs.
use crate::town::{Map, Object, home};
use bevy::prelude::*;
use std::collections::{HashMap, HashSet, VecDeque};
type Label = &'static str;
type Needs = &'static [(Label, usize)];
type Role = (Label, Label, u8, Needs);
const ROLES: &[Role] = &[
    (
        "Bedroom",
        "rest",
        15,
        &[("Bed", 1), ("Chest", 1), ("Light", 1)],
    ),
    (
        "Double bedroom",
        "rest",
        10,
        &[("Bed", 2), ("Chest", 1), ("Light", 1)],
    ),
    (
        "Barracks",
        "rest",
        5,
        &[("Bed", 3), ("Chest", 1), ("Light", 1)],
    ),
    (
        "Luxury bedroom",
        "rest",
        25,
        &[
            ("Bed", 1),
            ("Closet", 1),
            ("Rug", 1),
            ("Table", 1),
            ("Light", 1),
        ],
    ),
    (
        "Lounge",
        "recreation",
        20,
        &[("Sofa", 1), ("Table", 1), ("Seats", 2), ("Light", 1)],
    ),
    (
        "Dining room",
        "company",
        15,
        &[("Table", 1), ("Seats", 4), ("Light", 1)],
    ),
    (
        "Nursery",
        "comfort",
        15,
        &[("Crib", 2), ("Chair", 1), ("Storage", 1)],
    ),
    (
        "Bathroom",
        "hygiene",
        25,
        &[("Bathtub", 1), ("Water barrel", 1), ("Light", 1)],
    ),
    (
        "Kitchen",
        "cooking",
        15,
        &[("Stove or fireplace", 1), ("Counter", 1), ("Shelf", 1)],
    ),
    (
        "Bakery",
        "baking",
        20,
        &[
            ("Stove", 1),
            ("Grain Grinder", 1),
            ("Counter", 1),
            ("Shelf", 1),
        ],
    ),
    ("Pantry", "preservation", 20, &[("Food storage", 3)]),
    (
        "Cellar",
        "preservation",
        40,
        &[("Food storage", 3), ("Underground", 1), ("Unheated", 1)],
    ),
    (
        "Butchery",
        "butchery",
        10,
        &[("Butcher Table", 1), ("Counter", 1), ("Barrel", 1)],
    ),
    (
        "Brewery",
        "stamina",
        15,
        &[("Fermentation barrel", 2), ("Table", 1), ("Shelf", 1)],
    ),
    ("Storeroom", "stamina", 10, &[("Storage", 4)]),
    ("Granary", "preservation", 30, &[("Grain storage", 3)]),
    (
        "Workshop",
        "crafting",
        10,
        &[("Crafting Bench", 1), ("Table", 1), ("Chest", 1)],
    ),
    (
        "Carpenter's workshop",
        "woodworking",
        20,
        &[("Sawbench", 1), ("Crafting Bench", 1), ("Chest", 1)],
    ),
    (
        "Smithy",
        "stamina",
        20,
        &[("Forge", 1), ("Anvil", 1), ("Barrel", 1), ("Chest", 1)],
    ),
    (
        "Tailor's workshop",
        "tailoring",
        20,
        &[("Spinner", 1), ("Table", 1), ("Fabric storage", 1)],
    ),
    (
        "Tannery",
        "tanning",
        20,
        &[("Tanning Rack", 2), ("Barrel", 1), ("Chest", 1)],
    ),
    (
        "Mason's workshop",
        "stamina",
        20,
        &[("Stonecutting bench", 1), ("Table", 1), ("Storage", 1)],
    ),
    (
        "Jeweller's workshop",
        "comfort",
        15,
        &[
            ("Fine workbench", 1),
            ("Chair", 1),
            ("Light", 1),
            ("Chest", 1),
        ],
    ),
    (
        "Clinic",
        "healing",
        15,
        &[("Medical bed", 1), ("Medicine cabinet", 1), ("Light", 1)],
    ),
    (
        "Hospital ward",
        "healing",
        25,
        &[
            ("Medical bed", 3),
            ("Medicine cabinet", 2),
            ("Water barrel", 1),
        ],
    ),
    (
        "Apothecary",
        "healing",
        10,
        &[("Herbalist table", 1), ("Shelf", 2), ("Barrel", 1)],
    ),
    (
        "Library",
        "recreation",
        20,
        &[("Shelf", 3), ("Desk", 1), ("Chair", 1), ("Light", 1)],
    ),
    (
        "Study",
        "recreation",
        15,
        &[("Desk", 1), ("Chair", 1), ("Shelf", 1), ("Light", 1)],
    ),
    (
        "Classroom",
        "company",
        15,
        &[("Desk", 3), ("Chair", 3), ("Shelf", 1)],
    ),
    (
        "Armoury",
        "stamina",
        10,
        &[("Weapon rack", 2), ("Armor stand", 1), ("Chest", 1)],
    ),
    (
        "Guardroom",
        "stamina",
        15,
        &[("Weapon rack", 1), ("Table", 1), ("Chair", 2)],
    ),
    (
        "Training room",
        "stamina",
        20,
        &[("Training dummy", 2), ("Weapon rack", 1)],
    ),
    ("Prison cell", "rest", 5, &[("Bed", 1), ("Secure door", 1)]),
    (
        "Treasury",
        "stamina",
        10,
        &[("Locked chest", 3), ("Secure door", 1)],
    ),
    (
        "Council chamber",
        "company",
        20,
        &[("Large table", 1), ("Chair", 6), ("Banner", 1)],
    ),
    (
        "Throne room",
        "comfort",
        25,
        &[("Throne", 1), ("Banner", 2), ("Light", 2), ("Rug", 1)],
    ),
    (
        "Tavern",
        "company",
        20,
        &[
            ("Bar counter", 1),
            ("Table", 2),
            ("Seats", 6),
            ("Barrel", 1),
        ],
    ),
    (
        "Great hall",
        "company",
        25,
        &[("Table", 3), ("Seats", 12), ("Fireplace", 1), ("Banner", 2)],
    ),
    (
        "Chapel",
        "comfort",
        20,
        &[("Altar", 1), ("Bench", 2), ("Light", 2)],
    ),
    (
        "Music room",
        "recreation",
        20,
        &[("Instrument", 1), ("Seats", 3), ("Light", 1)],
    ),
    (
        "Art gallery",
        "comfort",
        20,
        &[("Artwork", 4), ("Light", 2)],
    ),
    (
        "Games room",
        "recreation",
        20,
        &[("Games table", 1), ("Chair", 2), ("Light", 1)],
    ),
    (
        "Shop",
        "company",
        15,
        &[("Counter", 1), ("Shelf", 2), ("Chest", 1)],
    ),
    (
        "Stable",
        "animal rest",
        10,
        &[
            ("Animal bed", 2),
            ("Feeding trough", 1),
            ("Water trough", 1),
        ],
    ),
    (
        "Barn",
        "animal rest",
        15,
        &[
            ("Animal bed", 4),
            ("Feeding trough", 1),
            ("Water trough", 1),
        ],
    ),
    (
        "Chicken coop",
        "animal rest",
        10,
        &[("Nesting box", 3), ("Feeding trough", 1)],
    ),
    (
        "Kennel",
        "animal rest",
        10,
        &[("Animal bed", 2), ("Feeding trough", 1)],
    ),
];
// A building grants one additional resident benefit in its participating rooms.
const SETS: &[(Label, Label, Needs)] = &[
    (
        "Manor",
        "comfort",
        &[("Bedroom", 3), ("Dining room", 1), ("Lounge", 1)],
    ),
    (
        "Family home",
        "company",
        &[("Bedroom", 1), ("Kitchen", 1), ("Lounge", 1)],
    ),
    ("Cottage", "comfort", &[("Bedroom", 1), ("Kitchen", 1)]),
    ("Cookhouse", "stamina", &[("Kitchen", 1), ("Pantry", 1)]),
    (
        "Mess hall",
        "company",
        &[("Kitchen", 1), ("Dining room", 1)],
    ),
    ("Bakehouse", "stamina", &[("Bakery", 1), ("Granary", 1)]),
    ("Inn", "comfort", &[("Tavern", 1), ("Bedroom", 2)]),
    ("Alehouse", "recreation", &[("Tavern", 1), ("Brewery", 1)]),
    (
        "Hospital",
        "comfort",
        &[("Hospital ward", 1), ("Clinic", 1), ("Apothecary", 1)],
    ),
    ("Infirmary", "comfort", &[("Clinic", 1), ("Apothecary", 1)]),
    ("Academy", "recreation", &[("Library", 1), ("Study", 1)]),
    ("School", "company", &[("Library", 1), ("Classroom", 1)]),
    (
        "Guild workshop",
        "stamina",
        &[("Workshop", 1), ("Storeroom", 1)],
    ),
    ("Arsenal", "stamina", &[("Smithy", 1), ("Armoury", 1)]),
    (
        "Military barracks",
        "stamina",
        &[("Barracks", 1), ("Armoury", 1), ("Training room", 1)],
    ),
    ("Jail", "stamina", &[("Guardroom", 1), ("Prison cell", 2)]),
    (
        "Town hall",
        "company",
        &[("Council chamber", 1), ("Treasury", 1)],
    ),
    (
        "Royal court",
        "comfort",
        &[("Throne room", 1), ("Great hall", 1), ("Treasury", 1)],
    ),
    ("Monastery", "comfort", &[("Chapel", 1), ("Library", 1)]),
    ("Ranch", "stamina", &[("Stable", 1), ("Granary", 1)]),
];
const DIR: [IVec2; 4] = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X];
const RANK: [Label; 5] = ["Basic", "Comfortable", "Fine", "Luxurious", "Magnificent"];
#[derive(Default, Clone, PartialEq)]
struct Room {
    index: usize,
    counts: HashMap<Label, usize>,
    order: Vec<usize>,
    rank: usize,
    missing: Vec<Label>,
    links: Vec<usize>,
    building: usize,
    combo: Option<usize>,
    hint: Option<(Label, Label)>,
    area: usize,
    blocked: usize,
    accessible: bool,
}
#[derive(Default, Clone, PartialEq)]
pub(crate) struct Index {
    revision: u64,
    rooms: Vec<Room>,
}
pub(crate) struct Report {
    pub index: usize,
    pub name: Label,
    pub complete: bool,
    pub lines: Vec<String>,
    pub options: usize,
}
impl Room {
    fn add(&mut self, key: Label, n: usize) {
        *self.counts.entry(key).or_default() += n
    }
    fn count(&self, key: Label) -> usize {
        self.counts.get(key).copied().unwrap_or(0)
    }
    fn qualifies(&self, id: usize) -> bool {
        let (name, _, _, needs) = ROLES[id];
        self.missing.is_empty()
            && needs.iter().all(|&(k, n)| self.count(k) >= n)
            && match name {
                "Bedroom" | "Luxury bedroom" | "Prison cell" => self.count("Bed") == 1,
                "Double bedroom" => self.count("Bed") == 2,
                _ => true,
            }
    }
    fn active(&self) -> Option<usize> {
        self.order.first().copied().filter(|&id| self.qualifies(id))
    }
    fn amount(&self, id: usize) -> f32 {
        ROLES[id].2 as f32 * (1. + self.rank as f32 * 0.25)
    }
    fn rate(&self, act: &str) -> f32 {
        let Some(id) = self.active() else { return 1. };
        let role = ROLES[id];
        if role.1 == act
            || matches!(
                (role.0, act),
                ("Bakery", "cooking") | ("Carpenter's workshop", "crafting")
            )
        {
            1. + self.amount(id) * 0.01
        } else {
            1.
        }
    }
}
fn count_item(room: &mut Room, m: &Map, i: usize) {
    let o = &m.objects[i];
    let k = match o.kind.as_str() {
        "Bed" if o.medical => "Medical bed",
        "Hospital bed" => "Medical bed",
        "Bookcase" => "Shelf",
        "Box" => "Crate",
        "Cupboard" => "Cabinet",
        "Wardrobe" => "Closet",
        k => k,
    };
    // Use canonical strings from the recipe table, without retaining object references.
    if let Some(&key) = KEYS.get(k) {
        room.add(key, 1);
    }
    match k {
        "Lamp" | "Lantern" | "Candle" | "Torch" => room.add("Light", 1),
        "Chair" | "Stool" => room.add("Seats", 1),
        "Bench" => room.add("Seats", 2),
        "Large table" => room.add("Table", 1),
        "Locked chest" => room.add("Chest", 1),
        "Stove" | "Fireplace" => room.add("Stove or fireplace", 1),
        "Water barrel" | "Fermentation barrel" => room.add("Barrel", 1),
        _ => {}
    }
    if matches!(
        k,
        "Cabinet"
            | "Closet"
            | "Chest"
            | "Crate"
            | "Locked chest"
            | "Shelf"
            | "Medicine cabinet"
            | "Seed basket"
    ) {
        room.add("Storage", 1);
        let rules = crate::town_storage::crate_rules(m, i);
        let accepts = |item| rules.is_some_and(|z| z.accepts(item));
        use crate::inventory::*;
        if accepts(GRAIN) && !FOOD_ITEMS.iter().any(|&i| i != GRAIN && accepts(i)) {
            room.add("Grain storage", 1)
        }
        if (FOOD_ITEMS.iter().any(|&i| i != GRAIN && accepts(i)) && !accepts(PLANK))
            || (rules.is_none() && k == "Cabinet")
        {
            room.add("Food storage", 1)
        }
        if (accepts(CLOTH) && !accepts(PLANK)) || (rules.is_none() && k == "Closet") {
            room.add("Fabric storage", 1)
        }
    }
}
static KEYS: std::sync::LazyLock<HashSet<Label>> =
    std::sync::LazyLock::new(|| ROLES.iter().flat_map(|r| r.3.iter().map(|n| n.0)).collect());
type Cell = (usize, IVec2);
fn at(
    m: &Map,
    rooms: &[Room],
    p: IVec2,
    level: i32,
    mine: Option<i32>,
    group: u64,
) -> Option<usize> {
    rooms.iter().position(|r| {
        let o = &m.objects[r.index];
        o.level == level
            && o.mine_floor == mine
            && (!o.diagonal || o.group == group)
            && o.contains(p)
    })
}
fn build(m: &Map, revision: u64) -> Index {
    let _rooms = crate::frame_stats::measure(crate::frame_stats::Work::Rooms);
    let mut rooms: Vec<Room> = m
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| home(o) && o.build_step.is_none() && o.work_order.is_none())
        .map(|(index, _)| Room { index, ..default() })
        .collect();
    if rooms.is_empty() {
        return Index { revision, rooms };
    }
    // Deck tiles participate in access, but never count as furnished rooms.
    let houses = rooms.len();
    let mut decks = HashMap::new();
    for (index, o) in m.objects.iter().enumerate() {
        if o.kind == "Floor"
            && o.level > 0
            && o.mine_floor.is_none()
            && o.build_step.is_none()
            && !o.diagonal
        {
            decks.insert((o.level, o.pos()), rooms.len());
            rooms.push(Room { index, ..default() });
        }
    }
    let surface = |p: IVec2, level: i32, group: u64| {
        at(m, &rooms[..houses], p, level, None, group).or_else(|| decks.get(&(level, p)).copied())
    };
    let mut entrances = VecDeque::<Cell>::new();
    let mut portals = HashMap::<Cell, Vec<Cell>>::new();
    let mut solids = HashSet::new();
    let mut items = vec![Vec::new(); rooms.len()];
    let mut heat = HashSet::new();
    let mut gaps = HashSet::new();
    let mut doors = HashSet::new();
    for (id, r) in rooms.iter().enumerate() {
        let o = &m.objects[r.index];
        if id >= houses {
            let p = o.pos();
            for (side, d) in DIR.iter().enumerate() {
                if crate::construction::rail(m, o, side) {
                    continue;
                }
                let q = p + *d;
                if let Some(&other) = decks.get(&(o.level, q)) {
                    if !crate::construction::rail(m, &m.objects[rooms[other].index], (side + 2) % 4)
                    {
                        portals.entry((id, p)).or_default().push((other, q));
                    }
                }
            }
            continue;
        }
        crate::town_buildings::barriers(m, o, |p, s, fixture, kind| {
            if !matches!(kind, "Door" | "Opening" | "Gap")
                || fixture.is_some_and(|f| f.build_step.is_some())
            {
                return;
            }
            let q = p + DIR[s];
            if kind == "Door" {
                doors.insert((id, p));
            }
            if let Some(other) = surface(q, o.level, o.group) {
                if kind == "Door" {
                    doors.insert((other, q));
                }
                portals.entry((id, p)).or_default().push((other, q));
                portals.entry((other, q)).or_default().push((id, p));
            } else if kind == "Door" {
                // A door suspended in the air provides no exterior approach.
                if o.level == 0 {
                    entrances.push_back((id, p));
                }
            } else {
                gaps.insert(id);
            }
        });
    }
    for (i, o) in m.objects.iter().enumerate() {
        if home(o)
            || o.build_step.is_some()
            || o.work_order.is_some()
            || o.person.is_some()
            || crate::town::fixture(&o.kind)
        {
            continue;
        }
        if o.mine_floor.is_some() || o.kind == "Floor" {
            continue;
        }
        if crate::construction::access_piece(o) {
            if let Some(link) = crate::construction::access(m, o) {
                let a = link.foot.xz().floor().as_ivec2();
                let b = link.head.xz().floor().as_ivec2();
                let lo = surface(a, link.lower, o.group);
                let hi = surface(b, link.upper, o.group);
                if o.access_top.is_some() {
                    for tread in link.treads() {
                        let p = tread.xz().floor().as_ivec2();
                        if let Some(id) = surface(p, link.lower, o.group) {
                            solids.insert((id, p));
                        }
                    }
                    for height in link.lower + 1..=link.upper {
                        for p in o.tiles() {
                            if height == link.upper && p == b {
                                continue;
                            }
                            if let Some(id) = surface(p, height, o.group) {
                                solids.insert((id, p));
                            }
                        }
                    }
                }
                match (lo, hi) {
                    (Some(lo), Some(hi)) => {
                        portals.entry((lo, a)).or_default().push((hi, b));
                        portals.entry((hi, b)).or_default().push((lo, a));
                    }
                    (None, Some(hi))
                        if link.lower == 0
                            && m.inside(a)
                            && m.water_depth(a) == 0
                            && m.frame(o) == Transform::IDENTITY =>
                    {
                        entrances.push_back((hi, b))
                    }
                    _ => {}
                }
            }
            continue;
        }
        let Some(id) = surface(o.pos(), o.level, o.group) else {
            continue;
        };
        if !o.tiles().all(|p| m.objects[rooms[id].index].contains(p)) {
            continue;
        }
        if matches!(o.kind.as_str(), "Stove" | "Fireplace" | "Firepit" | "Forge") {
            heat.insert(id);
        }
        if matches!(
            o.kind.as_str(),
            "Floor" | "Grass" | "Flowers" | "Sedge" | "Hare" | "Bird" | "Villager"
        ) || crate::town_fauna::resident(&o.kind)
        {
            continue;
        }
        if o.kind != "Rug" {
            solids.extend(o.tiles().map(|p| (id, p)));
        }
        items[id].push(i);
    }
    let mut reachable = HashSet::new();
    let mut entered = HashSet::new();
    while let Some((id, p)) = entrances.pop_front() {
        if solids.contains(&(id, p)) || !reachable.insert((id, p)) {
            continue;
        }
        entered.insert(id);
        let o = &m.objects[rooms[id].index];
        for q in DIR.map(|d| d + p) {
            if o.contains(q) && !reachable.contains(&(id, q)) {
                entrances.push_back((id, q));
            }
        }
        if let Some(edges) = portals.get(&(id, p)) {
            for &(other, q) in edges {
                if !solids.contains(&(other, q)) {
                    rooms[id].links.push(other);
                    entrances.push_back((other, q));
                }
            }
        }
    }
    for (id, r) in rooms.iter_mut().take(houses).enumerate() {
        let o = &m.objects[r.index];
        r.area = o.tiles().count();
        r.accessible = entered.contains(&id);
        if !r.accessible {
            r.missing.push(if o.level > 0 {
                "stairs or clear landing"
            } else {
                "clear entrance"
            })
        }
        if gaps.contains(&id) {
            r.missing.push("outer wall")
        }
        if o.tiles().any(|p| {
            o.roof_at(p) == 3
                && !m.objects.iter().any(|up| {
                    up.level == o.level + 1 + i32::from(o.double_height)
                        && (home(up) || up.kind == "Floor")
                        && up.contains(p)
                        && up.build_step.is_none()
                })
        }) {
            r.missing.push("roof")
        }
        let mut decor = 0;
        for &i in &items[id] {
            let f = &m.objects[i];
            if entered.contains(&id)
                && !f.tiles().any(|p| {
                    reachable.contains(&(id, p))
                        || DIR.iter().any(|d| reachable.contains(&(id, p + *d)))
                })
            {
                r.blocked += 1;
                continue;
            }
            count_item(r, m, i);
            if matches!(
                f.kind.as_str(),
                "Rug" | "Plant" | "Vase" | "Artwork" | "Banner"
            ) {
                decor += 1
            }
        }
        // A sunken ground-floor room also works where the excavated side opens onto a path.
        let below_grade = o.level == 0 && r.count("Food storage") >= 3 && {
            let floor = m.base(o);
            DIR.iter()
                .filter(|&&d| {
                    let mut edge = o
                        .tiles()
                        .map(|p| p + d)
                        .filter(|&q| !o.contains(q))
                        .peekable();
                    edge.peek().is_some()
                        && edge.all(|q| {
                            m.inside(q) && m.tile(q.x, q.y).height as f32 * 0.25 >= floor + 1.5
                        })
                })
                .count()
                >= 3
        };
        if o.mine_floor.is_some() || o.level < 0 || below_grade {
            r.add("Underground", 1);
        }
        if !heat.contains(&id) {
            r.add("Unheated", 1);
        }
        if items[id].iter().any(|&i| {
            let f = &m.objects[i];
            f.kind == "Door bar" && DIR.iter().any(|d| doors.contains(&(id, f.pos() + *d)))
        }) {
            r.add("Secure door", 1);
        }
        let space = r.area.saturating_sub(items[id].len());
        if r.count("Light") > 0 && space >= 4 {
            r.rank = 1
                + usize::from(decor > 0)
                + usize::from(decor >= 2 && space >= 8)
                + usize::from(decor >= 3 && space >= 12 && o.floor_finish.is_some());
        }
        r.order = (0..ROLES.len()).collect();
        let mut order = std::mem::take(&mut r.order);
        order.sort_by_cached_key(|&idx| {
            let (name, _, _, needs) = ROLES[idx];
            let total = needs.iter().map(|n| n.1).sum::<usize>();
            let got = needs
                .iter()
                .map(|&(k, n)| {
                    if matches!(k, "Unheated" | "Underground") {
                        0
                    } else {
                        r.count(k).min(n)
                    }
                })
                .sum::<usize>();
            let priority = if o.room_goal.as_deref() == Some(name) {
                20_000
            } else if r.qualifies(idx) {
                10000
                    + total * 10
                    + needs.len()
                    + match name {
                        "Storeroom" => 0,
                        "Pantry" | "Granary" | "Cellar" => 100,
                        _ => 200,
                    }
            } else if name == o.kind && name != "Room" {
                9000
            } else {
                got * 1000 / total + got
            };
            std::cmp::Reverse(priority)
        });
        r.order = order;
    }
    let mut visited = HashSet::new();
    for start in 0..houses {
        if !visited.insert(start) {
            continue;
        }
        let mut component = vec![start];
        let mut j = 0;
        while j < component.len() {
            for &other in &rooms[component[j]].links {
                if visited.insert(other) {
                    component.push(other);
                }
            }
            j += 1;
        }
        component.retain(|&id| id < houses);
        for &id in &component {
            rooms[id].building = start;
        }
        let mut counts = HashMap::new();
        for &id in &component {
            if let Some(role) = rooms[id].active() {
                *counts.entry(family(role)).or_insert(0usize) += 1;
            }
        }
        for &id in &component {
            if let Some(role) = rooms[id].active() {
                rooms[id].combo = SETS.iter().position(|s| {
                    s.2.iter().any(|n| n.0 == family(role))
                        && s.2
                            .iter()
                            .all(|&(k, n)| counts.get(k).copied().unwrap_or(0) >= n)
                });
                if rooms[id].combo.is_none() {
                    rooms[id].hint = SETS.iter().find_map(|&(building, _, needs)| {
                        if !needs.iter().any(|n| n.0 == family(role)) {
                            return None;
                        }
                        let mut missing = needs.iter().flat_map(|&(k, n)| {
                            std::iter::repeat_n(
                                k,
                                n.saturating_sub(counts.get(k).copied().unwrap_or(0)),
                            )
                        });
                        let key = missing.next()?;
                        missing.next().is_none().then_some((building, key))
                    });
                }
            }
        }
    }
    rooms.truncate(houses);
    Index { revision, rooms }
}
fn family(id: usize) -> Label {
    match ROLES[id].0 {
        "Luxury bedroom" | "Double bedroom" => "Bedroom",
        "Cellar" => "Pantry",
        "Carpenter's workshop" => "Workshop",
        name => name,
    }
}
/// Share the entrance flood fill with Watch so a dangling ladder never adds bed capacity.
pub(crate) fn accessible_storeys(m: &Map, group: u64) -> HashSet<i32> {
    let temporary;
    let index = match m.room_index.as_deref() {
        Some(index) => index,
        None => {
            temporary = build(m, 0);
            &temporary
        }
    };
    index
        .rooms
        .iter()
        .filter(|r| r.accessible)
        .filter_map(|r| m.objects.get(r.index))
        .filter(|o| o.kind == "Room" && o.group == group)
        .map(|o| o.level)
        .collect()
}
pub(crate) fn refresh(m: &mut Map, revision: u64) {
    if m.room_index.as_ref().is_none_or(|x| x.revision != revision) {
        m.room_index = Some(std::sync::Arc::new(build(m, revision)));
    }
}
fn local(m: &Map, p: Vec3) -> Option<&Room> {
    m.room_index.as_ref()?.rooms.iter().find(|r| {
        let Some(o) = m.objects.get(r.index) else {
            return false;
        };
        if !home(o) {
            return false;
        }
        let point = if o.diagonal {
            m.frame(o).compute_affine().inverse().transform_point3(p)
        } else {
            p
        };
        o.contains(point.xz().floor().as_ivec2())
            && (m.base(o) + 0.12 - p.y).abs() < crate::town::LEVEL * 0.5
    })
}
pub(crate) fn at_position(m: &Map, p: Vec3, act: &str) -> f32 {
    local(m, p).map_or(1., |r| r.rate(act))
}
pub(crate) fn factor(m: &Map, o: &Object, act: &str) -> f32 {
    let Some(index) = m.room_index.as_ref() else {
        return 1.;
    };
    index
        .rooms
        .iter()
        .find(|r| {
            m.objects.get(r.index).is_some_and(|room| {
                home(room)
                    && room.level == o.level
                    && room.mine_floor == o.mine_floor
                    && (!room.diagonal || room.group == o.group)
                    && room.contains(o.pos())
            })
        })
        .map_or(1., |r| r.rate(act))
}
// The simulation already decays needs each tick. Offset that loss while the resident is here.
pub(crate) fn benefits(m: &Map, p: Vec3) -> [f32; 5] {
    let mut delta = [0.; 5];
    if let Some(r) = local(m, p)
        && let Some(id) = r.active()
    {
        for (i, k) in ["comfort", "recreation", "company", "hygiene", "stamina"]
            .iter()
            .enumerate()
        {
            if ROLES[id].1 == *k {
                delta[i] += r.amount(id) * 0.01;
            }
            if r.combo.is_some_and(|set| SETS[set].1 == *k) {
                delta[i] += 0.10;
            }
        }
    }
    delta
}
pub(crate) fn complete(m: &Map, index: usize) -> bool {
    m.room_index
        .as_deref()
        .and_then(|idx| {
            idx.rooms
                .binary_search_by_key(&index, |r| r.index)
                .ok()
                .map(|i| &idx.rooms[i])
        })
        .and_then(Room::active)
        .is_some()
}
pub(crate) fn inspect(m: &Map, p: IVec2, level: i32) -> Option<Report> {
    browse(m, p, level, 0)
}
pub(crate) fn browse(m: &Map, p: IVec2, level: i32, offset: i32) -> Option<Report> {
    let fresh;
    let index = if let Some(cached) = m.room_index.as_deref() {
        cached
    } else {
        fresh = build(m, 0);
        &fresh
    };
    let r = index.rooms.iter().find(|r| {
        m.objects
            .get(r.index)
            .is_some_and(|o| o.level == level && o.mine_floor == m.view_floor && o.contains(p))
    })?;
    let idx = r.index;
    let id = r.order[offset.rem_euclid(r.order.len() as i32) as usize];
    let (name, act, _, needs) = ROLES[id];
    let complete = r.active() == Some(id);
    let mut lines = vec![];
    let quality = if complete {
        RANK[r.rank]
    } else if r.qualifies(id) {
        "Eligible"
    } else {
        "Incomplete"
    };
    let mode = match m.objects[idx].room_goal.as_deref() {
        Some(goal) if goal == name => "Set",
        Some(_) => "Preview",
        None => "Auto",
    };
    let height = if m.objects[idx].double_height {
        " · 2 high"
    } else {
        ""
    };
    lines.push(format!(
        "F{} · {quality} · {} tiles · {mode}{height}",
        level + 1,
        r.area
    ));
    let room = &m.objects[idx];
    let spot =
        m.frame(room)
            .transform_point(vec3(p.x as f32 + 0.5, m.base(room), p.y as f32 + 0.5));
    if crate::town_colony::privy_odor(m, spot) > 0. {
        lines.push("Outhouse smell lowers comfort here".into());
    }
    if !r.missing.is_empty() {
        lines.push(format!("Need {}", r.missing.join(", ")))
    } else if r.qualifies(id) && !complete {
        lines.push(if let Some(active) = r.active() {
            format!("Active: {}", ROLES[active].0)
        } else {
            "Set this type for bonus".to_string()
        })
    } else if matches!(
        name,
        "Bedroom" | "Luxury bedroom" | "Double bedroom" | "Prison cell"
    ) && r.count("Bed") > needs[0].1
    {
        lines.push(format!(
            "Remove {} extra bed(s)",
            r.count("Bed") - needs[0].1
        ))
    } else {
        let prefix = if complete { "" } else { "Goal: " };
        let gain = if complete {
            r.amount(id)
        } else {
            ROLES[id].2 as f32
        };
        let effect = match act {
            "comfort" | "recreation" | "company" | "hygiene" | "stamina" => {
                format!("-{gain}% {act} loss")
            }
            "preservation" => format!("-{gain}% spoilage"),
            _ => format!("+{gain}% {act}"),
        };
        lines.push(format!("{prefix}{effect}"));
    }
    if complete && let Some(set) = r.combo {
        lines.push(format!("{} -10% {} loss", SETS[set].0, SETS[set].1))
    } else if r.blocked > 0 {
        lines.push(format!("{} out of reach", r.blocked))
    }
    if complete
        && lines.len() == 2
        && let Some((building, other)) = r.hint
    {
        lines.push(format!("+ {other} for {building}"));
    }
    for &(key, n) in needs {
        let have = r.count(key);
        let label = match key {
            "Secure door" => "Bar beside door",
            "Underground" => "3 banks 1.5m high",
            "Unheated" => "No heat source",
            "Food storage" => "Food bin / cabinet",
            "Fabric storage" => "Cloth bin / closet",
            "Grain storage" => "Grain-only bin",
            _ => key,
        };
        lines.push(format!(
            "{} {}  {}/{}",
            if have >= n { "OK" } else { "Need" },
            label,
            have,
            n
        ));
    }
    Some(Report {
        index: idx,
        name,
        complete,
        lines,
        options: r.order.len(),
    })
}

/// Store names rather than recipe numbers so future additions do not change old choices.
pub(crate) fn designate(t: &mut crate::town::Town, index: usize, offset: Option<i32>) {
    refresh(&mut t.map, t.revision);
    let Some(r) = t
        .map
        .room_index
        .as_ref()
        .and_then(|x| x.rooms.iter().find(|r| r.index == index))
    else {
        return;
    };
    let goal = offset.map(|n| {
        ROLES[r.order[n.rem_euclid(r.order.len() as i32) as usize]]
            .0
            .to_owned()
    });
    if t.map.objects[index].room_goal != goal {
        t.map.objects[index].room_goal = goal;
        t.revision += 1;
        refresh(&mut t.map, t.revision);
    }
}

/// Show connected rooms and every storey of their buildings, including a
/// disconnected upper room so a broken stair can be discovered from below.
pub(crate) fn overview(m: &Map, index: usize, ambient: i32) -> Vec<String> {
    let Some(cache) = m.room_index.as_ref() else {
        return vec![];
    };
    let Some(start) = cache.rooms.iter().find(|r| r.index == index) else {
        return vec![];
    };
    let mut buildings = HashSet::from([start.building]);
    let mut groups = HashSet::new();
    loop {
        let before = (buildings.len(), groups.len());
        for r in &cache.rooms {
            let Some(o) = m.objects.get(r.index) else {
                continue;
            };
            if buildings.contains(&r.building) && o.group != 0 {
                groups.insert(o.group);
            }
            if groups.contains(&o.group) {
                buildings.insert(r.building);
            }
        }
        if before == (buildings.len(), groups.len()) {
            break;
        }
    }
    let mut list: Vec<_> = cache
        .rooms
        .iter()
        .filter(|r| buildings.contains(&r.building))
        .filter_map(|r| Some((r, m.objects.get(r.index)?)))
        .collect();
    list.sort_by_key(|(_, o)| (o.level, o.z, o.x));
    let thermal = crate::town_fire::Thermal::new(m);
    let mut residents = HashMap::<usize, Vec<&str>>::new();
    for person in m
        .objects
        .iter()
        .filter(|p| p.kind == "Villager" && !p.dead() && !p.undead())
    {
        if let Some(p) = person.person.as_ref()
            && let Some(room) = local(m, p.position)
        {
            residents.entry(room.index).or_default().push(&p.name);
        }
    }
    let mut lines = Vec::new();
    for (r, o) in list {
        let name = ROLES[r.order[0]].0;
        let floor = if o.double_height {
            format!("F{}–{}", o.level + 1, o.level + 2)
        } else {
            format!("F{}", o.level + 1)
        };
        let state = if r.active().is_some() {
            ""
        } else if r
            .missing
            .iter()
            .any(|s| s.contains("landing") || s.contains("entrance"))
        {
            " · no access"
        } else {
            " · incomplete"
        };
        let temperature = thermal.room_temperature(m, o, ambient);
        lines.push(format!("{floor}  {name}  {temperature:.0}°C{state}"));
        if let Some(people) = residents.get(&r.index) {
            for row in people.chunks(3) {
                lines.push(format!("  {}", row.join(", ")));
            }
        } else {
            lines.push("  Unoccupied".into());
        }
    }
    lines
}

pub(crate) fn toggle_height(t: &mut crate::town::Town, index: usize) -> Result<Label, Label> {
    let m = &mut t.map;
    let o = m
        .objects
        .get(index)
        .filter(|o| home(o) && o.mine_floor.is_none())
        .ok_or("Choose a room first")?;
    let raise = !o.double_height;
    if raise {
        if o.level >= 15 {
            return Err("Already at the highest floor");
        }
        if m.objects
            .iter()
            .chain(m.plan.blueprints.iter())
            .any(|other| {
                other.mine_floor.is_none()
                    && other.person.is_none()
                    && (other.level == o.level + 1
                        || (crate::construction::access_piece(other)
                            && other.level <= o.level
                            && other.access_top.unwrap_or(other.level + 1) > o.level))
                    && m.intersects(o, other)
            })
        {
            return Err("Clear the floor, plans and stairs above this room first");
        }
    }
    let o = &mut m.objects[index];
    o.double_height = raise;
    t.revision += 1;
    refresh(m, t.revision);
    Ok(if raise {
        "Double-height room"
    } else {
        "Standard ceiling height"
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pair() -> Map {
        let mut m = Map::blank(24);
        for (kind, x, z, group) in [
            ("Cottage", -4, 0, 1),
            ("Cottage", -4, 4, 2),
            ("Bed", -4, 0, 1),
            ("Chest", 0, 0, 1),
            ("Lamp", 0, 2, 1),
            ("Stove", -4, 4, 2),
            ("Counter", 0, 4, 2),
            ("Shelf", 0, 5, 2),
        ] {
            let mut o = Object::at(kind, x, z, 0);
            o.group = group;
            m.objects.push(o);
        }
        refresh(&mut m, 1);
        m
    }
    #[test]
    fn combined_rooms_follow_doors_and_removal() {
        let mut m = pair();
        let a = ivec2(-2, 2);
        let b = ivec2(-2, 5);
        assert_eq!(inspect(&m, a, 0).unwrap().name, "Bedroom");
        assert_eq!(inspect(&m, b, 0).unwrap().name, "Kitchen");
        assert!(factor(&m, &m.objects[2], "rest") > 1.);
        assert!(
            inspect(&m, b, 0)
                .unwrap()
                .lines
                .iter()
                .any(|s| s.starts_with("Cottage "))
        );
        let mut wall = Object::at("Wall", -2, 4, 2);
        wall.group = 2;
        m.objects.push(wall);
        refresh(&mut m, 2);
        assert!(!inspect(&m, a, 0).unwrap().complete);
        assert!(
            !inspect(&m, b, 0)
                .unwrap()
                .lines
                .iter()
                .any(|s| s.starts_with("Cottage "))
        );
        m.objects.pop();
        m.objects[4].level = 1;
        refresh(&mut m, 3);
        assert_eq!(factor(&m, &m.objects[2], "rest"), 1.);
        assert!(
            inspect(&m, a, 0)
                .unwrap()
                .lines
                .iter()
                .any(|s| s.contains("Light  0/1"))
        );
    }
    #[test]
    fn chosen_room_survives_reload_and_rechecks_furniture() {
        let mut t = crate::town::Town {
            map: pair(),
            revision: 1,
            ..default()
        };
        let p = ivec2(-2, 2);
        let i = (0..ROLES.len() as i32)
            .find(|&i| browse(&t.map, p, 0, i).unwrap().name == "Clinic")
            .unwrap();
        designate(&mut t, 0, Some(i));
        let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
        assert!(m.room_index.is_none());
        refresh(&mut m, 3);
        let r = inspect(&m, p, 0).unwrap();
        assert_eq!(r.name, "Clinic");
        assert!(!r.complete);
        assert_eq!(factor(&m, &m.objects[2], "rest"), 1.);
    }
    #[test]
    fn stacked_rooms_need_a_clear_landing_and_count_their_own_beds() {
        let mut m = pair();
        let mut upper = m.objects[0].clone();
        upper.level = 1;
        let mut bed = m.objects[2].clone();
        bed.level = 1;
        m.objects.extend([upper, bed]);
        let inaccessible = |m: &Map| {
            build(m, 2).rooms[2]
                .missing
                .contains(&"stairs or clear landing")
        };
        assert!(inaccessible(&m));
        let mut ladder = Object::at("Ladder", -2, 1, 0);
        ladder.group = 1;
        m.objects.push(ladder);
        let index = build(&m, 3);
        assert!(!inaccessible(&m));
        for id in [0, 2] {
            assert_eq!(index.rooms[id].count("Bed"), 1);
        }
        let mut crate_item = Object::at("Crate", -2, 1, 0);
        crate_item.group = 1;
        crate_item.level = 1;
        m.objects.push(crate_item);
        assert!(inaccessible(&m));
    }

    #[test]
    fn double_height_reserves_air_after_reload_and_rejects_existing_floors() {
        let mut t = crate::town::Town {
            map: pair(),
            ..default()
        };
        let mut upper = t.map.objects[0].clone();
        upper.level = 1;
        t.map.objects.push(upper.clone());
        assert!(toggle_height(&mut t, 0).is_err());
        t.map.objects.pop();
        toggle_height(&mut t, 0).unwrap();
        t.map = serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
        assert!(!t.map.allowed(&upper));
        toggle_height(&mut t, 0).unwrap();
        assert!(t.map.allowed(&upper));
    }
    #[test]
    fn heat_stays_on_its_storey() {
        let mut m = Map::blank(16);
        let mut fire = Object::at("Fireplace", 0, 0, 0);
        fire.level = 1;
        let p = fire.center().with_y(m.base(&fire));
        m.objects.push(fire);
        assert!(crate::town_fire::warmth_at(&m, p) > 0.99);
        assert_eq!(
            crate::town_fire::warmth_at(&m, p - Vec3::Y * crate::town::LEVEL),
            0.
        );
    }
}
