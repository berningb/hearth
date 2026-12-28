//! Simulation-owned harvestables. Dynamic fauna never occupy editor object slots.
use crate::{
    art::{self, Piece},
    editor::Edit,
    inventory,
    town::{Map, Object, Town, TownRoot},
    town_fauna::{self as fauna, Kind},
    town_fauna_art as rigs, town_health,
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

const TREE_HITS: u8 = 3;
const CONTAINER_HP: u8 = 20;
const CONTAINER_SEGMENTS: u8 = 5;
const BAR_HOLD: f32 = 30.;
const BAR_FADE: f32 = 1.5;

const DAY: f32 = crate::town_colony::DAY_SECONDS;
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    cuts: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    crate_damage: Option<u8>,
    #[serde(skip)]
    bar_time: f32,
    pub fall: f32,
    yaw: f32,
    picked: f32,
    // Signed seconds relative to fruit set. None means growth has not started.
    #[serde(skip_serializing_if = "Option::is_none")]
    fruit: Option<f32>,
    #[serde(default)]
    planted: bool,
    age: f32,
    taken: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    stockpile_logs: bool,
    hare_taken: u16,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    dismantled: bool,
    #[serde(skip)]
    pub flash: f32,
}
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Supplies {
    pub apples: u32,
    pub bones: u32,
    pub sticks: u32,
    pub logs: u32,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
enum Form {
    Body(Kind, usize),
    Small(usize),
    Bones,
    Log,
    Boards, // Bundles from older saves
    Plank,
    Stick,
    Pieces,
}
use Form::*;
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Debris {
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub(crate) death: Option<Box<fauna::death::Death>>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    fish: Option<crate::town_fish::FishStats>,
    at: [f32; 3],
    yaw: f32,
    form: Form,
    age: f32,
    meat: u32,
    #[serde(default)]
    cut: bool,
    #[serde(default)]
    second_cut: bool,
    #[serde(default)]
    third_cut: bool,
    scale: f32,
    #[serde(skip)]
    flash: f32,
    #[serde(skip)]
    fall: Option<rigs::Fall>,
}
#[derive(Clone, Copy)]
struct Game {
    item: usize,
    form: Form,
    name: &'static str,
    pickup: &'static str,
    meat: u32,
    hits: u8,
    extras: &'static [(usize, u16)],
}
use inventory::{TURKEY, DEER, HORSE, CHICKEN, HARE, FISH, PERCH, KOI, FROG, TURTLE, HIDE, FAT, SHELL, FEATHERS, BONE};
const GAME: &[Game] = &[
    Game { item: TURKEY, form: Body(Kind::Turkey, 0), name: "turkey", pickup: "Pick up turkey", meat: 4, hits: 2, extras: &[(FEATHERS,1),(BONE,1)] },
    Game { item: inventory::WOLF, form: Body(Kind::Wolf, 0), name: "wolf", pickup: "Pick up wolf", meat: 5, hits: 3, extras: &[(HIDE,1),(BONE,2)] },
    Game { item: inventory::BEAR, form: Body(Kind::Bear, 0), name: "bear", pickup: "Pick up bear", meat: 10, hits: 4, extras: &[(HIDE,2),(BONE,4),(FAT,2)] },
    Game { item: DEER, form: Body(Kind::Deer, 0), name: "deer", pickup: "Pick up deer", meat: 7, hits: 3, extras: &[(HIDE,1),(BONE,3),(FAT,1)] },
    Game { item: HORSE, form: Body(Kind::Horse, 0), name: "horse", pickup: "Pick up horse", meat: 9, hits: 3, extras: &[(HIDE,1),(BONE,4),(FAT,1)] },
    Game { item: CHICKEN, form: Body(Kind::Chicken, 0), name: "chicken", pickup: "Pick up chicken", meat: 2, hits: 2, extras: &[(FEATHERS,1),(BONE,1)] },
    Game { item: HARE, form: Small(HARE), name: "hare", pickup: "Pick up hare", meat: 3, hits: 2, extras: &[(HIDE,1),(BONE,1)] },
    Game { item: FROG, form: Small(FROG), name: "frog", pickup: "Pick up frog", meat: 1, hits: 1, extras: &[] },
    Game { item: FISH, form: Small(FISH), name: "fish", pickup: "Pick up fish", meat: 1, hits: 1, extras: &[] },
    Game { item: PERCH, form: Small(PERCH), name: "perch", pickup: "Pick up perch", meat: 2, hits: 1, extras: &[(BONE,1)] },
    Game { item: KOI, form: Small(KOI), name: "koi", pickup: "Pick up koi", meat: 2, hits: 1, extras: &[(FAT,1)] },
    Game { item: TURTLE, form: Small(TURTLE), name: "turtle", pickup: "Pick up turtle", meat: 2, hits: 2, extras: &[(SHELL,1)] },
];
pub(crate) const fn butcher_meat(item: usize) -> u16 {
    let mut i = 0;
    while i < GAME.len() {
        if GAME[i].item == item { return GAME[i].meat as u16; }
        i += 1;
    }
    panic!("Unknown butcher recipe")
}

pub(crate) fn butcher_yield(item: usize, wear: u8) -> (u16, u8, &'static [(usize, u16)]) {
    let g = GAME.iter().find(|g| g.item == item).expect("butcher recipe");
    let state = u32::from(wear);
    let age = state / g.meat / u32::from(g.hits);
    ((g.meat - state % g.meat) as u16, u8::from(2 * age >= g.steps()), g.extras)
}

fn species(form: Form) -> Option<Game> {
    let key = if let Body(k, _) = form { Body(k, 0) } else { form };
    GAME.iter().copied().find(|g| g.form == key)
}
impl Game {
    // Mixed radix keeps all legacy turkey bytes and preserves exact cuts and portions.
    fn steps(self) -> u32 { 256 / (self.meat * u32::from(self.hits)) }
    fn state(self, left: u32, cuts: u8, age: f32) -> u8 {
        let t = ((age / (2. * DAY) * self.steps() as f32) as u32).min(self.steps()-1);
        ((t * u32::from(self.hits) + u32::from(cuts)) * self.meat + self.meat.saturating_sub(left)) as u8
    }
    fn dropped(self, at: Vec3, state: u8) -> Debris {
        let mut d = Debris::new(at, 0., self.form);
        let w = u32::from(state);
        d.meat = self.meat - w % self.meat;
        let cuts = w / self.meat % u32::from(self.hits);
        d.cut = cuts >= 1;
        d.second_cut = cuts >= 2;
        d.third_cut = cuts >= 3;
        d.age = (w / self.meat / u32::from(self.hits)) as f32 * (2. * DAY / self.steps() as f32);
        d.scale = match self.item { HORSE => 1.2, inventory::BEAR => 1., inventory::WOLF => 0.85, DEER => 0.9, _ => 0.44 };
        d
    }
}
pub(crate) fn started(item: usize, wear: u8) -> bool {
    GAME.iter().find(|g| g.item == item).is_some_and(|g| u32::from(wear) / g.meat % u32::from(g.hits) > 0)
}
pub(crate) fn found_feather(m: &mut Map, at: Vec3) {
    product(m, at, FEATHERS, 1, 0);
}
pub(super) fn product(m: &mut Map, at: Vec3, item: usize, qty: u16, wear: u8) {
    m.drops.push(crate::town_pack::Drop { at: at.to_array(), embedded: None,
        loot: inventory::Loot { fish: None, item, qty, wear, origin: 0, pack: None } });
}
pub(crate) const CORPSE_ROW: usize = crate::items::NAMES.len();
pub(crate) const SKELETON_ROW: usize = CORPSE_ROW + 1;
const BREAK_DOWN: &str = "Break down into 3 bones";

/// A dropped carcass becomes physical debris on the next simulation step.
pub(crate) fn ground_stacks(m: &Map) -> impl Iterator<Item = ([i32; 2], usize, u16)> + '_ {
    let drops = m.drops.iter().filter(|d| d.embedded.is_none() && d.valid())
        .map(|d| (Vec3::from_array(d.at), d.loot.item, d.loot.qty));
    let debris = haulable_debris(m).map(|(_, at, loot)| (at, loot.item, loot.qty));
    let hares = m.objects.iter().enumerate().filter(|(_, o)| o.kind == "Hare" && o.dead())
        .filter_map(|(i, _)| Carcass::Hare(i).contents(m).map(|(at, n)| (at, HARE, n)));
    // These two display rows are never portable loot or saved inventory IDs.
    let skeletons = m.debris.iter().filter(|d| d.form == Bones)
        .map(|d| (d.position(), SKELETON_ROW, 1));
    let bodies = m.objects.iter().filter(|o| o.person.is_some() && o.dead())
        .map(|o| (base(m, o), CORPSE_ROW, 1));
    drops.chain(debris).chain(hares).chain(skeletons).chain(bodies)
        .map(|(at, item, qty)| (at.xz().floor().as_ivec2().to_array(), item, qty))
}

/// Portable parts for stockpile orders. Skeletons are scenery.
pub(crate) fn haulable_debris(m: &Map) -> impl Iterator<Item = (usize, Vec3, inventory::Loot)> + '_ {
    m.debris.iter().enumerate().filter_map(|(i, debris)| {
        let position = debris.position();
        if !position.is_finite() {
            return None;
        }
        let (item, qty) = match debris.form {
            Log => (inventory::LOG, 1),
            Plank => (inventory::PLANK, 1),
            Stick => (inventory::STICK, 1),
            Boards => (inventory::PLANK, 2),
            Pieces => (inventory::BONE, 3),
            _ => return Carcass::Animal(i).loot(m).map(|loot| (i, position, loot)),
        };
        Some((i, position, inventory::Loot { fish: None, item, qty, wear: 0, origin: 0, pack: None }))
    })
}

pub(crate) fn same_haulable_debris(a: &Debris, b: &Debris) -> bool {
    a.at == b.at && a.form == b.form && a.yaw == b.yaw
}

pub(crate) fn take_haulable_debris(m: &mut Map, index: usize) {
    let debris = m.debris.remove(index);
    if debris.form == Boards {
        // Older bundles yield both planks and sticks. Haul them in separate trips.
        product(m, debris.position(), inventory::STICK, 2, 0);
    }
}

/// Deliver the same products for a hunting order, injury or natural death.
pub(crate) fn wild_products(m: &mut Map, i: usize) {
    let o = &m.objects[i];
    let at = base(m, o);
    let cell = at.xz().floor().as_ivec2();
    let at = at.with_y(m.tile(cell.x, cell.y).height as f32 * 0.25);
    let bird = o.kind == fauna::BIRD;
    let small=bird || o.kind==fauna::SQUIRREL;
    let carried=o.squirrel_seed.map(|x|x.0);
    if bird {crate::town_land::birds::nesting::on_removal(m,i);}
    if let Some(seed)=carried {product(m,at,seed,1,0);}
    product(m, at, inventory::MEAT, if small { 1 } else { 3 }, 0);
    hunting_extras(m, at, bird.then_some(Kind::Chicken));
}

pub(crate) fn hunting_extras(m: &mut Map, at: Vec3, kind: Option<Kind>) {
    let game = species(kind.map_or(Small(HARE), |k| Body(k,0))).unwrap();
    extras(m, at, game);
}
fn extras(m: &mut Map, at: Vec3, game: Game) {
    for (&(item, qty), offset) in game.extras.iter().zip([Vec3::X, -Vec3::X, Vec3::Z]) {
        let target = at + offset * 0.47;
        let cell = target.xz().floor().as_ivec2();
        let point = if m.inside(cell) && (m.tile(cell.x,cell.y).height as f32 * 0.25 - at.y).abs() < 0.15 {
            target
        } else { at };
        product(m, point, item, qty, 0);
    }
}
impl Debris {
    fn new(at: Vec3, yaw: f32, form: Form) -> Self {
        Self {
            death: None,
            fish: None,
            at: at.to_array(),
            yaw,
            form,
            age: 0.,
            meat: 0,
            cut: false,
            second_cut: false,
            third_cut: false,
            scale: 1.,
            flash: 0.,
            fall: None,
        }
    }
    fn cuts(&self) -> u8 { u8::from(self.cut) + u8::from(self.second_cut) + u8::from(self.third_cut) }
    pub(crate) fn butcher_hint(&self) -> Option<&'static str> {
        Some(match species(self.form)?.hits.saturating_sub(self.cuts()) {
            4 => "Axe    4 hits to butcher",
            3 => "Axe    3 hits to butcher",
            2 => "Axe    2 hits to butcher",
            _ => "Axe    1 hit to butcher",
        })
    }
    pub(crate) fn store_wood(&self, f: &mut crate::Fighter, dst: Option<usize>) -> Option<usize> {
        let item = match self.form {
            Log => inventory::LOG,
            Plank => inventory::PLANK,
            Stick => inventory::STICK,
            Boards => {
                let mut next = f.clone();
                let slot = next.store(inventory::PLANK, 2, dst, 0)?;
                next.store(inventory::STICK, 2, None, 0)?;
                *f = next;
                return Some(slot);
            }
            _ => return None,
        };
        f.store(item, 1, dst, 0)
    }
    pub(crate) fn fragments(&self) -> bool {
        self.form == Pieces
    }
    pub(crate) fn wood(&self) -> Option<&'static str> {
        match self.form {
            Stick => Some("Stick"),
            Plank => Some("Plank"),
            Log => Some("Log"),
            Boards => Some("Bundle"),
            _ => None,
        }
    }
    pub(crate) fn blood_footprint(&self) -> Option<(Vec3,f32,Vec2)> {
        let (offset,size)=match self.form {
            Body(k,_)=>{
                let scale=rigs::size(k);
                if matches!(k,Kind::Chicken|Kind::Turkey){(0.07*scale,vec2(0.76,0.92)*scale)}
                else {(0.19*scale,vec2(1.95,2.65)*scale)}
            }
            Small(HARE)=>(0.,vec2(0.67,0.82)),
            Small(_)=>(0.,vec2(0.4,0.53)),
            _=>return None,
        };
        Some((self.position()+self.axis()*offset,self.yaw,size))
    }
    pub(crate) fn position(&self) -> Vec3 {
        Vec3::from_array(self.at)
    }
    fn axis(&self) -> Vec3 {
        Quat::from_rotation_y(self.yaw) * Vec3::Z
    }
    pub(crate) fn remains(&self) -> Option<String> {
        Some(crate::items::NAMES[species(self.form)?.item].into())
    }
    pub(crate) fn carcass_name(&self) -> Option<&'static str> {
        Some(species(self.form)?.name)
    }
    pub(crate) fn selection_label(&self) -> String {
        self.wood().map(str::to_owned).or_else(|| self.remains()).unwrap_or_else(|| {
            if self.form == Bones { "Skeleton".into() } else { "Debris".into() }
        })
    }
    pub(crate) fn selection_bounds(&self) -> (Transform, Vec3, Vec3) {
        let (height, radius, half_length) = self.hit_dimensions();
        if let Body(kind, _) = self.form {
            let (center, yaw, size) = self.blood_footprint().unwrap();
            let half = size * 0.5;
            let frame = Transform::from_translation(center).with_rotation(Quat::from_rotation_y(yaw));
            return (frame, vec3(-half.x, -0.04, -half.y),
                    vec3(half.x, if matches!(kind, Kind::Horse | Kind::Deer) { 0.8 } else { 0.4 }, half.y));
        }
        let frame = Transform::from_translation(self.position())
            .with_rotation(Quat::from_rotation_y(self.yaw));
        let end = half_length + radius;
        (frame, vec3(-radius, (height - radius).max(-0.04), -end) * self.scale,
         vec3(radius, height + radius, end) * self.scale)
    }
    fn hit_dimensions(&self) -> (f32, f32, f32) {
        match self.form {
            Small(_) => (0.11, 0.23, 0.18),
            Body(_, _) => (0.23, 0.37, 0.82),
            Bones => (0.11, 0.27, 0.55),
            Log => (0.18, 0.225, 0.47),
            Stick => (0.05, 0.13, 0.36),
            Plank => (0.05, 0.15, 0.47),
            Boards => (0.09, 0.22, 0.4),
            Pieces => (0.07, 0.23, 0.1),
        }
    }
    fn hit(&self, ray: Ray3d) -> Option<f32> {
        let (h, r, l) = self.hit_dimensions();
        (-4..=4)
            .filter_map(|n| {
                sphere(
                    ray,
                    self.position()
                        + (Vec3::Y * h + self.axis() * (n as f32 * l / 4.)) * self.scale,
                    r * self.scale,
                )
            })
            .min_by(f32::total_cmp)
    }
}
pub fn tree(o: &Object) -> bool {
    crate::capabilities::has(&o.kind, "fell")
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum Fruit {
    #[default]
    Bare,
    Small,
    Growing,
    Ripe,
}
pub(crate) const GRAIN_YIELD: u16 = 3;
// Keep saved fruit ages in their original units. A planted seedling starts
// three stages below fruit set, and ripens two stages after fruit set.
const STAGE: f32 = DAY / 8.;
fn fruit_rate(kind: &str, planted: bool) -> f32 {
    match kind {
        APPLE_TREE if planted => 5. * STAGE / (12. * DAY),
        APPLE_TREE => 3. * STAGE / (4. * DAY),
        HEALWORT => 5. * STAGE / (5. * DAY),
        "Tree" | "Pine" => 1.,
        _ => 5. * STAGE / (3. * DAY),
    }
}
pub(crate) const BUSH_KINDS: [&str; 3] = ["Red berry bush", "Blueberry bush", "Blackberry bush"];
pub(crate) const APPLE_TREE: &str = "Apple tree";
pub(crate) const HEALWORT: &str = "Healwort";
pub(crate) const PLANT_LABELS: [&str; 4] = ["Plant red berry", "Plant blueberry", "Plant blackberry", "Plant apple"];
pub(crate) const SEED_FOOD: [usize; 4] = [3, 4, 5, 2];

pub(crate) fn fruit_plant(kind: &str) -> bool {
    kind == APPLE_TREE || bush(kind)
}

pub(crate) fn ripe_apples(o: &Object) -> bool {
    o.kind == APPLE_TREE && fruit(o) == Fruit::Ripe && o.harvest.as_ref().is_none_or(|s| s.fall == 0.)
}

pub(crate) fn bush(kind: &str) -> bool {
    kind == "Bush" || kind == HEALWORT || BUSH_KINDS.contains(&kind)
}

pub(crate) fn variety(kind: &str) -> Option<usize> {
    BUSH_KINDS.iter().position(|&k| k == kind)
}

pub(crate) const SEEDLING_SCALE: f32 = 0.28;
pub(crate) const YOUNG_SCALE: f32 = 0.58;

pub(crate) fn bush_size(o: &Object) -> f32 {
    match o.harvest.as_ref().filter(|s| s.planted).and_then(|s| s.fruit) {
        Some(age) if age < -2. * STAGE => SEEDLING_SCALE,
        Some(age) if age < -STAGE => YOUNG_SCALE,
        _ => 1.,
    }
}

pub(crate) fn seedling(at: IVec2, variety: usize) -> Object {
    let kind = if variety == 3 { APPLE_TREE } else { BUSH_KINDS[variety] };
    let mut o = Object::at(kind, at.x, at.y, 0);
    o.harvest = Some(Box::new(State { planted: true, fruit: Some(-3. * STAGE), ..default() }));
    o
}

pub(crate) fn healwort_seedling(at: IVec2) -> Object {
    let mut o = Object::at(HEALWORT, at.x, at.y, 0);
    o.harvest = Some(Box::new(State { planted: true, fruit: Some(-3. * STAGE), ..default() }));
    o.work_order = Some(0.02);
    o.tended = 2;
    o
}

// Planted and Build variants keep their identity even if moved. Wild bushes use the patch.
pub(crate) fn berry_item(o: &Object) -> usize {
    if o.kind == HEALWORT { return inventory::HERB; }
    if let Some(i) = variety(&o.kind) { return inventory::FOOD_ITEMS[3 + i]; }
    match crate::town_land::scatter(o.x, o.z) % 3 {
        1 => inventory::BLUEBERRIES,
        2 => inventory::BLACKBERRIES,
        _ => inventory::BERRIES,
    }
}

pub(crate) fn fruit(o: &Object) -> Fruit {
    // Cultivated Healwort uses the field clock, including both tending gates.
    if o.kind == HEALWORT && let Some(growth) = o.work_order {
        return if growth >= 1. { Fruit::Ripe }
            else if growth >= 0.67 { Fruit::Growing }
            else if growth >= 0.33 { Fruit::Small }
            else { Fruit::Bare };
    }
    match o.harvest.as_ref().and_then(|s| s.fruit) {
        None if o.kind == APPLE_TREE || o.kind == HEALWORT || variety(&o.kind).is_some() => Fruit::Ripe,
        Some(age) if age >= STAGE * 2. => Fruit::Ripe,
        Some(age) if age >= STAGE => Fruit::Growing,
        Some(age) if age >= 0. => Fruit::Small,
        _ => Fruit::Bare,
    }
}

pub(crate) fn bush_ready(o: &Object) -> bool {
    bush(&o.kind) && !o.zone_crop && bush_size(o) == 1. && o.harvest.as_ref().is_none_or(|s| s.fall == 0.)
}

// Weighted loot. Clearing a bush consumes it even when no sticks turn up.
const BUSH_STICKS: [u16; 8] = [0, 0, 1, 1, 1, 1, 2, 2];

pub(crate) fn search_bush(m: &mut Map, i: usize, player: usize, feet: Vec3, roll: usize) -> &'static str {
    let Some((item, qty)) = take_bush(m, i, roll) else { return "Already searched"; };
    gather(m, player, feet, item, qty)
}

pub(crate) fn take_bush(m: &mut Map, i: usize, roll: usize) -> Option<(usize, u16)> {
    if !m.objects.get(i).is_some_and(bush_ready) {
        return None;
    }
    let berries = fruit(&m.objects[i]) == Fruit::Ripe;
    let variety = berry_item(&m.objects[i]);
    if berries && variety == inventory::HERB && m.objects[i].work_order.is_some() {
        m.objects[i].work_order = Some(0.001);
        m.objects[i].tended = 2;
    }
    let state = m.objects[i].harvest.get_or_insert_with(default);
    if berries {
        state.planted = false;
        state.fruit = Some(-3. * STAGE);
        Some((variety, 2))
    } else {
        state.taken = true;
        state.fall = 0.92;
        Some((inventory::STICK, BUSH_STICKS[roll % BUSH_STICKS.len()]))
    }
}

pub(crate) fn pick_apples(m: &mut Map, i: usize, player: usize, feet: Vec3) -> &'static str {
    let Some((item, qty)) = take_apples(m, i) else { return "Apples not ready"; };
    gather(m, player, feet, item, qty)
}

pub(crate) fn take_apples(m: &mut Map, i: usize) -> Option<(usize, u16)> {
    if !m.objects.get(i).is_some_and(ripe_apples) {
        return None;
    }
    let state = m.objects[i].harvest.get_or_insert_with(default);
    state.planted = false;
    state.fruit = Some(-STAGE);
    Some((inventory::APPLE, 4))
}

pub(crate) fn fell_for_stockpile(o: &mut Object, heading: f32) {
    let state = o.harvest.get_or_insert_with(default);
    state.yaw = heading;
    state.fall = 0.001;
    state.stockpile_logs = true;
}

fn gather(m: &mut Map, player: usize, feet: Vec3, item: usize, qty: u16) -> &'static str {
    if qty == 0 { return "Found nothing"; }
    let mut f = town_health::fighter(&m.objects[player]);
    let loot = inventory::Loot { fish: None, item, qty, wear: 0, origin: 0, pack: None };
    if f.store(item, qty, None, 0).is_none()
        && !(f.wearing_bag(inventory::BACKPACK) && f.put_in(0, loot.clone()).is_some())
        && !(f.wearing_bag(inventory::WAIST) && f.put_in(1, loot).is_some())
    {
        product(m, feet, item, qty, 0);
        return match item {
            inventory::APPLE => "Pack full    Apples at your feet",
            inventory::STICK => "Pack full    Sticks at your feet",
            _ => "Pack full    Berries at your feet",
        };
    }
    m.objects[player].person.as_mut().unwrap().equipment.sync(&f);
    match item {
        inventory::HERB => "Picked 2 Healwort leaves",
        inventory::APPLE => "Picked 4 apples",
        inventory::BLUEBERRIES => "Picked 2 blueberries",
        inventory::BLACKBERRIES => "Picked 2 blackberries",
        inventory::BERRIES => "Picked 2 red berries",
        _ if qty == 1 => "Found 1 stick",
        _ => "Found 2 sticks",
    }
}

fn base(m: &Map, o: &Object) -> Vec3 {
    if let Some(h) = &o.hop { return h.position; }
    o.person.as_ref().map_or_else(
        || m.frame(o).transform_point(o.center()).with_y(m.base(o)),
        |p| p.position,
    )
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Carcass {
    Animal(usize),
    Hare(usize),
}
impl Carcass {
    pub(crate) fn loot(self, m: &Map) -> Option<inventory::Loot> {
        let (game, left, cuts, age) = match self {
            Self::Animal(i) => {
                let d = m.debris.get(i)?;
                (species(d.form)?, d.meat, d.cuts(), d.age)
            }
            Self::Hare(i) => {
                let o = m.objects.get(i)?;
                let s = o.harvest.as_ref();
                if o.kind != "Hare" || !o.dead() || s.is_some_and(|s| s.taken) { return None; }
                (species(Small(HARE))?, 3u32.saturating_sub(s.map_or(0, |s| s.hare_taken.into())), 0, s.map_or(0., |s| s.age))
            }
        };
        let fish = match self { Self::Animal(i) => m.debris[i].fish, Self::Hare(_) => None };
        // Whole fish take one chop. The legacy wear byte tracks freshness only.
        let portions = if fish.is_some() { game.meat } else { left };
        (left > 0).then(|| inventory::Loot { fish, item: game.item, qty: 1, wear: game.state(portions,cuts,age), origin: 0, pack: None })
    }
    pub(crate) fn contents(self, m: &Map) -> Option<(Vec3, u16)> {
        self.loot(m)?;
        Some((match self {
            Self::Animal(i) => m.debris[i].position(),
            Self::Hare(i) => base(m, &m.objects[i]),
        }, 1))
    }
    pub(crate) fn withdraw(self, m: &mut Map, f: &mut crate::Fighter, n: u16, dst: Option<usize>) -> Option<usize> {
        if n != 1 { return None; }
        let slot = crate::town_pack::receive_ground(f, self.loot(m)?, dst)?;
        self.consume(m);
        Some(slot)
    }
    pub(crate) fn consume(self, m: &mut Map) {
        match self {
            Self::Animal(i) => { m.debris.remove(i); }
            Self::Hare(i) => m.objects[i].harvest.get_or_insert_with(default).taken = true,
        }
    }
}
fn sphere(ray: Ray3d, p: Vec3, r: f32) -> Option<f32> {
    let v = p - ray.origin;
    let d = v.dot(*ray.direction);
    let h = r * r - (v.length_squared() - d * d);
    (h >= 0. && d + h.sqrt() >= 0.).then(|| (d - h.sqrt()).max(0.))
}
fn trunk(ray: Ray3d, p: Vec3) -> Option<f32> {
    (0..=9)
        .filter_map(|i| sphere(ray, p + Vec3::Y * (0.14 + i as f32 * 0.23), 0.255))
        .min_by(f32::total_cmp)
}
fn animal_hit(ray: Ray3d, a: &fauna::Animal) -> Option<f32> {
    let f = Quat::from_rotation_y(a.heading) * Vec3::Z;
    let s = rigs::size(a.kind) * fauna::life::scale(a);
    let volumes: &[(f32, f32, f32)] = match a.kind {
        Kind::Wolf => &[(0.55,-0.4,0.25),(0.55,0.,0.27),(0.58,0.37,0.27),(0.74,0.71,0.22),(0.24,0.36,0.16),(0.24,-0.4,0.16)],
        Kind::Bear => &[(0.68,-0.51,0.47),(0.71,0.,0.49),(0.8,0.43,0.47),(0.95,0.84,0.30),(0.28,0.45,0.26),(0.28,-0.5,0.26)],
        Kind::Horse | Kind::Deer => &[
            (1.06, -0.48, 0.36),
            (1.06, 0., 0.36),
            (1.06, 0.48, 0.36),
            (1.43, 0.72, 0.3),
            (1.8, 1.02, 0.29),
            (0.56, 0.48, 0.23),
            (0.56, -0.48, 0.23),
        ],
        _ => &[(0.29, 0., 0.29), (0.49, 0.25, 0.16), (0.35, -0.22, 0.155)],
    };
    volumes
        .iter()
        .filter_map(|&(y, z, r)| sphere(ray, a.position + (Vec3::Y * y + f * z) * s, r * s))
        .min_by(f32::total_cmp)
}
pub(crate) fn chop(o: &mut Object, ray: Ray3d) -> String {
    let is_bush = bush(&o.kind);
    let young = bush_size(o) < 1.;
    let state = o.harvest.get_or_insert_with(default);
    state.cuts = state.cuts.saturating_add(1);
    state.bar_time = BAR_HOLD + BAR_FADE;
    if is_bush || state.cuts >= TREE_HITS {
        state.yaw = ray.direction.x.atan2(ray.direction.z);
        state.fall = if is_bush { 0.92 } else { 0.001 };
        if is_bush {
            state.taken |= young;
            "Bush cleared"
        } else {
            "Timber!"
        }
        .into()
    } else {
        format!("Chop   {} / {TREE_HITS}", state.cuts)
    }
}

fn scatter(m: &mut Map, at: Vec3, yaw: f32, bush: bool) {
    let side = Quat::from_rotation_y(yaw) * Vec3::X;
    for (form, offset) in [(Stick, -0.54), (Plank, -0.33), (Plank, -0.11), (Plank, 0.11), (Plank, 0.33), (Stick, 0.54)] {
        if bush && form == Plank {
            continue;
        }
        let mut point = at + side * if bush { offset * 0.4 } else { offset };
        let cell = point.xz().floor().as_ivec2();
        if !m.inside(cell) || (m.tile(cell.x, cell.y).height as f32 * 0.25 - at.y).abs() > 0.1 {
            point = at + side * offset * 0.65;
        }
        let angle = if form == Stick { art::stick_yaw(point) } else { yaw };
        m.debris.push(Debris::new(point, angle, form));
    }
}

pub(crate) fn fallen(m:&mut Map,i:usize){
    fallen_from(m, i, fauna::death::Cause::Unknown);
}

pub(crate) fn fallen_from(m: &mut Map, i: usize, cause: fauna::death::Cause) {
    let record = fauna::death::Death::herd(m, &m.colony.fauna.animals[i], cause);
    let a = fauna::remove_with_record(m, i, Some(record.clone()));
    let form = Body(a.kind, a.variant);
    let mut body = species(form).unwrap().dropped(a.position, 0);
    body.death = Some(Box::new(record));
    body.form = form;
    body.meat = fauna::life::meat(&a);
    body.yaw = a.heading;
    body.flash = 0.19;
    body.fall = Some(rigs::Fall::new(&a));
    m.debris.push(body);
}

pub fn impact(
    t: &mut Town,
    ray: Ray3d,
    max: f32,
    weapon: usize,
    power: f32,
) -> Option<(Vec3, String)> {
    enum Hit {
        Beast(usize),
        Timber(usize),
        Loose(usize),
        DroppedLog(usize),
    }
    let m = &mut t.map;
    let mut nearest = None;
    let mut limit = max + 0.001;
    let mut check = |d: Option<f32>, hit| {
        if let Some(v) = d
            && v < limit
        {
            nearest = Some(hit);
            limit = v;
        }
    };
    for (i, a) in m.colony.fauna.animals.iter().enumerate() {
        if Some(i) != fauna::ridden(m) {
            check(animal_hit(ray, a), Hit::Beast(i))
        }
    }
    if weapon == 0 {
        for (i, o) in m.objects.iter().enumerate().filter(|(_, o)| {
            (tree(o) || bush(&o.kind)) && !o.harvest.as_ref().is_some_and(|s| s.fall > 0.)
        }) {
            let p = base(m, o);
            let contact = if bush(&o.kind) {
                let scale = crate::town_land::natural_scale(o);
                sphere(ray, p + Vec3::Y * 0.38 * scale, 0.44 * scale)
            } else {
                trunk(ray, p)
            };
            check(contact, Hit::Timber(i));
        }
    }
    if matches!(weapon,0|inventory::KNIFE) {
        for (i, d) in m
            .debris
            .iter()
            .enumerate()
            .filter(|(_, d)| (weapon==0 && matches!(d.form, Bones | Log)) || species(d.form).is_some())
        {
            check(d.hit(ray), Hit::Loose(i));
        }
        for (i, drop) in m.drops.iter().enumerate() {
            if weapon==0 && drop.loot.item == inventory::LOG && drop.valid() {
                // Dropped logs use zero yaw, including saved stacks.
                let log = Debris::new(Vec3::from_array(drop.at), 0., Log);
                check(log.hit(ray), Hit::DroppedLog(i));
            }
        }
    }
    let msg = match nearest? {
        Hit::Beast(i) => {
            let a = &mut m.colony.fauna.animals[i];
            let hp = fauna::life::hp(a);
            let damage = (match weapon {
                0 => 43.,
                1 => 65.,
                11 => 39.,
                inventory::SPEAR => 36.,
                inventory::KNIFE => 23.,
                inventory::STICK => inventory::STICK_DAMAGE,
                _ => 9.,
            }) * power.clamp(0.1, 1.);
            let kind=if weapon==1 && power>=0.75 {town_health::Injury::Deep} else {town_health::Injury::weapon(weapon,damage)};
            let low=(ray.get_point(limit).y-a.position.y)/(rigs::size(a.kind)*fauna::life::scale(a));
            let leg=low<match a.kind {Kind::Deer|Kind::Horse=>0.72,Kind::Wolf=>0.36,Kind::Bear=>0.45,_=>0.22};
            if leg && damage>=19. {a.trauma.break_leg();}
            a.trauma.hit(kind,damage);
            a.wounds+=damage;
            a.flash = 0.19;
            if a.wounds < hp {
                let fought = weapon != 1 && m.objects.iter_mut()
                    .find(|o| o.person.as_ref().is_some_and(|p| p.controlled))
                    .is_some_and(|o| a.counterattack(o));
                format!("{:?}   {}   {:.0} / {:.0}{}", a.kind,kind.name(), (hp - a.wounds).ceil(), hp,
                    if fought { "   Fought back!" } else { "" })
            } else {
                let species = a.kind;
                fallen_from(m, i, fauna::death::Cause::Injury(kind));
                format!("{species:?} down")
            }
        }
        Hit::Timber(i) => {
            chop(&mut m.objects[i],ray)
        },
        Hit::DroppedLog(i) => {
            let at = Vec3::from_array(m.drops[i].at);
            m.drops[i].loot.qty -= 1;
            if m.drops[i].loot.qty == 0 {
                m.drops.remove(i);
            }
            scatter(m, at, 0., false);
            "Split log".into()
        }
        Hit::Loose(i) => {
            let d = &mut m.debris[i];
            if let Some(game) = species(d.form) {
                let cuts = d.cuts() + 1;
                if cuts >= game.hits {
                    let body = m.debris.remove(i);
                    let at = body.position();
                    product(m, at, inventory::MEAT, body.meat as u16, u8::from(body.age >= DAY));
                    extras(m, at, game);
                    format!("Butchered {}    {} meat", game.name, body.meat)
                } else {
                    d.cut = true;
                    d.second_cut = cuts >= 2;
                    d.third_cut = cuts >= 3;
                    d.flash = 0.19;
                    format!("Butchering {}    {cuts} / {}", game.name, game.hits)
                }
            } else if d.form == Log {
                let log = m.debris.remove(i);
                scatter(m, log.position(), log.yaw, false);
                "Split log".into()
            } else {
                d.form = Pieces;
                d.scale = 1.;
                "Bone fragments".into()
            }
        }
    };
    Some((ray.get_point(limit), msg))
}
pub fn advance(m: &mut Map, dt: f32) -> Vec<usize> {
    advance_growth(m, dt).0
}

pub(crate) fn advance_growth(m: &mut Map, dt: f32) -> (Vec<usize>, bool) {
    let mut resized = false;
    m.drops.retain(|drop| {
        let Some(game) = GAME.iter().find(|g| g.item == drop.loot.item) else { return true };
        let mut body = game.dropped(Vec3::from_array(drop.at), drop.loot.wear);
        if let Some(stats) = drop.loot.fish {
            body.fish = Some(stats);
            body.meat = stats.meat();
        }
        m.debris.push(body);
        false
    });
    for d in &mut m.debris {
        if species(d.form).is_some() {
            d.age += dt;
            if d.age >= 2. * DAY {
                d.death = None;
                d.form = Bones;
                d.meat = 0;
                d.flash = 0.;
            }
        }
    }
    let mut removed = vec![];
    for (i, o) in m.objects.iter_mut().enumerate() {
        if (fruit_plant(&o.kind) || (matches!(o.kind.as_str(), "Tree" | "Pine") && o.harvest.as_ref().is_some_and(|s|s.planted))) && !o.decor && dt > 0. {
            let old_size = bush_size(o);
            let fixed = o.kind == APPLE_TREE || o.kind == HEALWORT || variety(&o.kind).is_some();
            // Stagger the first fruit set on wild bushes within one berry cycle.
            let delay = (1 + crate::town_land::scatter(o.x, o.z) % 375) as f32;
            let s = o.harvest.get_or_insert_with(default);
            if s.fall == 0. {
                let rate = fruit_rate(&o.kind, s.planted);
                let age = s.fruit.get_or_insert_with(|| if fixed { STAGE * 2. } else { -delay });
                *age = (*age + dt * rate).min(2. * STAGE);
            }
            resized |= old_size != bush_size(o);
        } else if o.dead() {
            o.harvest.get_or_insert_with(default);
        }
        let Some(s) = o.harvest.as_mut() else {
            continue;
        };
        s.picked = (s.picked - dt).max(0.);
        if s.fall > 0. {
            s.fall += dt;
            if s.fall >= 0.92 {
                removed.push(i);
            }
        } else if o.injuries.as_ref().is_some_and(|v| v.hp <= 0) {
            s.age += dt;
            if s.dismantled || fauna::creature_kind(&o.kind) || (s.taken && o.person.is_none()) || s.age >= 2. * DAY {
                removed.push(i);
            }
        }
    }
    for &i in &removed {
        let o = &m.objects[i];
        let s = o.harvest.as_ref().unwrap();
        let p = base(m, o);
        if tree(o) {
            if bush_size(o) < 1. { continue; }
            let (stockpile_logs, yaw) = (s.stockpile_logs, s.yaw);
            let f = Quat::from_rotation_y(yaw) * Vec3::Z;
            for dist in [0.48, 1.81] {
                let mut at = p + f * dist;
                let cell = at.xz().floor().as_ivec2();
                if m.inside(cell) {
                    at.y = m.tile(cell.x, cell.y).height as f32 * 0.25;
                } else {
                    at = p;
                }
                if stockpile_logs {
                    product(m, at, inventory::LOG, 1, 0);
                    if m.colony.fauna.wilderness && dist<1. {
                        product(m,at,inventory::LEAF,6,0);
                        product(m,at,inventory::STICK,3,0);
                    }
                } else {
                    m.debris.push(Debris::new(at, yaw, Log));
                }
            }
        } else if bush(&o.kind) {
            if !s.taken { scatter(m, p, s.yaw, true); }
        } else if o.kind == "Hare" && !s.taken && s.age < 2. * DAY && s.hare_taken < 3 {
            let mut hare = species(Small(HARE)).unwrap().dropped(p, 0);
            hare.meat -= u32::from(s.hare_taken);
            hare.death = Some(Box::new(fauna::death::Death::object(m, o)));
            hare.age = s.age;
            hare.yaw = o.hop.as_ref().map_or(o.yaw as f32 * std::f32::consts::FRAC_PI_2, |h| h.heading);
            if let Some((floor, _)) = fauna::footing(m, p, Some(0.16)) {
                hare.at[1] = floor.y;
            }
            if s.age < rigs::HARE_DURATION {
                hare.fall = Some(rigs::Fall::from_rest());
            }
            m.debris.push(hare);
        } else if fauna::creature_kind(&o.kind) && o.kind != "Hare" && !s.taken && s.age < 2. * DAY {
            wild_products(m, i);
        } else if s.dismantled && o.person.is_some() {
            product(m, p, BONE, 3, 0);
        } else if !s.taken || o.person.is_some() {
            let mut bones = Debris::new(p, o.person.as_ref().map_or(0., |p| p.heading), Bones);
            if o.kind == "Hare" {
                bones.scale = 0.45;
            }
            m.debris.push(bones);
        }
    }
    for &i in &removed {
        if m.objects[i].dead() && m.objects[i].person.is_some() {
            crate::town_pack::spill_body(m, i);
        }
    }
    (removed, resized)
}
pub fn falling(m: &Map, p: Vec3) -> Option<Quat> {
    let o = m.objects.iter().find(|o| {
        o.harvest.as_ref().is_some_and(|s| s.fall > 0.)
            && tree(o)
            && base(m, o).distance_squared(p) < 0.01
    })?;
    let s = o.harvest.as_ref()?;
    Some(Quat::from_axis_angle(
        vec3(s.yaw.cos(), 0., -s.yaw.sin()),
        1.54 * (s.fall / 0.92).min(1.).powf(2.1),
    ))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResourceTarget {
    Loose(usize),
    Corpse(usize),
    Orchard(usize),
}
use ResourceTarget::*;
pub fn aimed(m: &Map, ray: Ray3d, player: Vec3) -> Option<(ResourceTarget, f32, Vec3)> {
    let mut hit = None;
    let mut best = f32::MAX;
    for (i, d) in m.debris.iter().enumerate() {
        if d.position().distance(player) < 2.25
            && let Some(t) = d.hit(ray)
            && t < best
        {
            best = t;
            hit = Some((Loose(i), t, d.position()));
        }
    }
    for (i, o) in m
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.dead() || tree(o))
    {
        let p = base(m, o);
        if p.distance(player) > 2.1 {
            continue;
        }
        let t = if o.dead() {
            let axis = Quat::from_rotation_y(o.person.as_ref().map_or(0., |p| p.heading)) * Vec3::Z;
            (-2..=2)
                .filter_map(|step| {
                    sphere(
                        ray,
                        p + Vec3::Y * 0.18
                            + axis * step as f32 * if o.kind == "Hare" { 0.1 } else { 0.31 },
                        0.32,
                    )
                })
                .min_by(f32::total_cmp)
        } else if o.kind == APPLE_TREE {
            let scale = crate::town_land::natural_scale(o);
            sphere(ray, p + Vec3::Y * 2.4 * scale, 1.28 * scale)
                .or_else(|| trunk(ray, p))
        } else {
            trunk(ray, p)
        };
        if let Some(t) = t
            && t < best
        {
            best = t;
            hit = Some((if o.dead() { Corpse(i) } else { Orchard(i) }, t, p));
        }
    }
    hit
}
pub(crate) fn available_body(o: &Object) -> bool {
    o.dead() && o.person.is_some() && !o.harvest.as_ref().is_some_and(|s| s.taken)
}

pub(crate) fn check_empty(o: &mut Object) {
    if let Some(p) = &o.person
        && p.equipment.waist.is_none()
        && p.equipment.pack.is_none()
        && p.bag == [0; 3]
        && p.supplies == Supplies::default()
        && town_health::fighter(o).bag.iter().all(Option::is_none)
    {
        o.harvest.get_or_insert_with(default).taken = true;
    }
}
pub fn actions(m: &Map, target: ResourceTarget, index: usize) -> Vec<&'static str> {
    match target {
        Loose(i) => match m.debris[i].form {
            form @ (Body(..) | Small(_)) => species(form).map_or_else(Vec::new, |g| vec![g.pickup]),
            Stick => vec!["Take stick"],
            Plank => vec!["Take plank"],
            Log => vec!["Take log"],
            Boards => vec!["Take planks and sticks"],
            Bones => vec![BREAK_DOWN],
            Pieces => vec!["Take bone pieces"],
        },
        Orchard(i) if m.objects[i].kind == APPLE_TREE => {
            let o = &m.objects[i];
            if o.harvest.as_ref().is_some_and(|s| s.fall > 0.) { return vec![]; }
            vec![match fruit(o) {
                Fruit::Ripe => "Pick apples",
                Fruit::Small => "Growing    Small apples",
                Fruit::Growing => "Growing    Ripening apples",
                Fruit::Bare if bush_size(o) == SEEDLING_SCALE => "Growing    Seedling",
                Fruit::Bare if bush_size(o) == YOUNG_SCALE => "Growing    Young tree",
                Fruit::Bare => "Growing    Apple tree",
            }]
        }
        Orchard(i)
            if crate::capabilities::has(&m.objects[i].kind, "pick_apple")
                && m.objects[i]
                    .harvest
                    .as_ref()
                    .is_none_or(|s| s.fall == 0. && s.picked == 0.) =>
        {
            vec!["Pick apple"]
        }
        Corpse(i) if i != index && m.objects[i].dead()
            && !m.objects[i].harvest.as_ref().is_some_and(|s| s.dismantled) => {
            if m.objects[i].harvest.as_ref().is_some_and(|s| s.taken) {
                if m.objects[i].person.is_some() { vec![BREAK_DOWN] } else { vec![] }
            } else if m.objects[i].kind == "Hare" {
                vec!["Pick up hare"]
            } else if let Some(p) = &m.objects[i].person
                && (p.bag != [0; 3]
                    || p.equipment.waist.is_some()
                    || p.equipment.pack.is_some()
                    || p.supplies != Supplies::default()
                    || town_health::fighter(&m.objects[i])
                        .bag
                        .iter()
                        .any(Option::is_some))
            {
                vec!["Loot body", BREAK_DOWN]
            } else if m.objects[i].person.is_some() {
                vec![BREAK_DOWN]
            } else {
                vec![]
            }
        }
        _ => vec![],
    }
}
pub fn take(m: &mut Map, target: ResourceTarget, index: usize, _action: &str) -> String {
    match target {
        Corpse(i) if _action == BREAK_DOWN => {
            let Some(o) = m.objects.get_mut(i).filter(|o| i != index && o.dead() && o.person.is_some())
                else { return "Body gone".into() };
            let state = o.harvest.get_or_insert_with(default);
            if state.dismantled { return "Already processed".into(); }
            // Normal removal spills all equipment and supplies before despawning.
            state.dismantled = true;
            "Recovered 3 bones".into()
        }
        Orchard(i) if m.objects[i].kind == APPLE_TREE => {
            let feet = base(m, &m.objects[index]);
            pick_apples(m, i, index, feet).into()
        }
        Orchard(i) => {
            let mut f = town_health::fighter(&m.objects[index]);
            if f.store(inventory::APPLE, 1, None, 0).is_none() {
                return "Backpack full".into();
            }
            m.objects[i].harvest.get_or_insert_with(default).picked = DAY;
            m.objects[index].person.as_mut().unwrap().equipment.sync(&f);
            format!("Apples   {}", f.food[2])
        }
        Loose(i) => {
            if _action == BREAK_DOWN {
                if !m.debris.get(i).is_some_and(|d| d.form == Bones) {
                    return "Skeleton gone".into();
                }
                let at = m.debris.remove(i).position();
                product(m, at, BONE, 3, 0);
                return "Recovered 3 bones".into();
            }
            if let Some(name) = m.debris[i].wood() {
                let mut f = town_health::fighter(&m.objects[index]);
                if m.debris[i].store_wood(&mut f, None).is_none() {
                    return "Backpack full".into();
                }
                m.objects[index].person.as_mut().unwrap().equipment.sync(&f);
                m.debris.remove(i);
                return format!("Picked up {name}");
            }
            if m.debris[i].fragments() {
                let mut f = town_health::fighter(&m.objects[index]);
                if f.store(inventory::BONE, 3, None, 0).is_none() {
                    return "Backpack full".into();
                }
                m.objects[index].person.as_mut().unwrap().equipment.sync(&f);
                m.debris.remove(i);
                return "+3 bones".into();
            }
            let mut f = town_health::fighter(&m.objects[index]);
            let body = Carcass::Animal(i);
            let Some(loot) = body.loot(m) else { return String::new() };
            if body.withdraw(m, &mut f, 1, None).is_none() {
                return "No room    Butcher here with an axe".into();
            }
            m.objects[index].person.as_mut().unwrap().equipment.sync(&f);
            format!("{} picked up    Use a Butcher Table or drop and chop with axe", crate::items::NAMES[loot.item])
        }
        Corpse(i) => {
            let body = Carcass::Hare(i);
            if let Some((_, n)) = body.contents(m) {
                let mut f = town_health::fighter(&m.objects[index]);
                if body.withdraw(m, &mut f, n, None).is_none() {
                    return "Backpack full".into();
                }
                m.objects[index].person.as_mut().unwrap().equipment.sync(&f);
                return "Picked up hare".into();
            }
            "Open Nearby to search belongings".into()
        }
    }
}
pub(crate) fn stone_arrows(f: &mut crate::Fighter) -> bool {
    let mut next = f.clone();
    let Some(i) = next.bag
        .iter()
        .position(|v| *v == Some(inventory::ROCK))
    else {
        return false;
    };
    let Some(left) = next.rocks.checked_sub(1) else {
        return false;
    };
    next.rocks = left;
    if left == 0 {
        next.bag[i] = None;
    }
    if next.use_wood(inventory::STICK, 1).is_none()
        || next.store(inventory::ARROWS, 3, None, 0).is_none()
    {
        return false;
    }
    *f = next;
    true
}
pub fn craft(f: &mut crate::Fighter, s: &mut Supplies) -> bool {
    let mut next = f.clone();
    let stored = next.bones > 0;
    if stored {
        let Some(i) = next.bag
            .iter()
            .position(|v| *v == Some(inventory::BONE))
        else {
            return false;
        };
        next.bones -= 1;
        if next.bones == 0 {
            next.bag[i] = None;
        }
    } else if s.bones == 0 {
        return false;
    }
    if next.use_wood(inventory::STICK, 1).is_none()
        || next.store(inventory::ARROWS, 3, None, 0).is_none()
    {
        return false;
    }
    if !stored {
        s.bones -= 1;
    }
    *f = next;
    true
}

#[derive(Resource)]
pub(crate) struct Models {
    worn: [Vec<Piece>;5],
    pub(crate) ground: [Transform;5],
    hare: Vec<Piece>,
    foods: [Vec<Piece>; 32],
    saddle: Vec<Piece>,
    bone_dust: Vec<Piece>,
    egg: Vec<Piece>,
    bird_nest: Vec<Piece>,
    leaf: Vec<Piece>,
    seeds: [Vec<Piece>; inventory::SEEDS.len()],
    cotton: Vec<Piece>,
    string: Vec<Piece>,
    rock: Vec<Piece>,
    plank: Vec<Piece>,
    stick: Vec<Piece>,
    log: Vec<Piece>,
    bones: Vec<Piece>,
    boards: Vec<Piece>,
    pieces: Vec<Piece>,
    red: Handle<StandardMaterial>,
}
impl Models {
    pub(crate) fn worn(&self,kind:usize)->&[Piece] {&self.worn[Self::index(kind)]}
    pub(crate) fn index(kind:usize)->usize {match kind {29..=32=>kind-28,_=>0}}
    pub(crate) fn preview(&self, name: &str) -> Option<&[Piece]> {
        if let Some(i) = crate::items::NAMES[HARE..=SHELL].iter().position(|&s| s == name) {
            return Some(&self.foods[16 + i]);
        }
        if let Some(index) = inventory::SEEDS.iter().position(|&id| crate::items::NAMES[id] == name) {
            return Some(&self.seeds[index]);
        }
        match name {
            "Leather" => Some(&self.foods[16 + HIDE - HARE]),
            "Horse saddle" => Some(&self.saddle),
            "Scout pack"=>Some(&self.foods[10]),
            "Trail pack"=>Some(&self.foods[11]),
            "Ranger pack"=>Some(&self.foods[12]),
            "Porter pack"=>Some(&self.foods[13]),
            "Bedroll"=>Some(&self.foods[14]),
            "Canteen"=>Some(&self.foods[15]),
            "Grain" => Some(&self.foods[0]),
            "Meat" => Some(&self.foods[1]),
            "Cloth" => Some(&self.foods[4]),
            "Water cup" => Some(&self.foods[5]),
            "Waist pack" => Some(&self.foods[6]),
            "Jewelry box" => Some(&self.foods[7]),
            "Torch" => Some(&self.foods[9]),
            "Amber ring" => Some(&self.foods[8]),
            "Backpack" => Some(&self.foods[3]),
            "Apple" => Some(&self.foods[2]),
            "Berries" => Some(&self.foods[26]),
            "Blueberries" => Some(&self.foods[27]),
            "Blackberries" => Some(&self.foods[28]),
            "Flour" => Some(&self.foods[29]),
            "Bread" => Some(&self.foods[30]),
            "Cooked Meat" => Some(&self.foods[31]),
            "Cotton" => Some(&self.cotton),
            "String" => Some(&self.string),
            "Rock" => Some(&self.rock),
            "Bone" => Some(&self.pieces),
            "Bone Dust" => Some(&self.bone_dust),
            "Egg" => Some(&self.egg),
            "Bird nest" => Some(&self.bird_nest),
            "Leaf" => Some(&self.leaf),
            "Log" => Some(&self.log),
            "Stick" => Some(&self.stick),
            "Plank" => Some(&self.plank),
            _ => None,
        }
    }
}
pub(crate) fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    macro_rules! read {
        ($s:literal) => {
            art::read(
                include_bytes!(concat!("../../../assets/", $s, ".glb")),
                &mut meshes,
                &mut mats,
            )
        };
    }
    let sheet = read!("models/kits/groundItems/groundItems");
    let worn=[read!("models/equipment/backpack/backpack"),read!("models/equipment/scoutbag/scoutbag"),read!("models/equipment/trailbag/trailbag"),read!("models/equipment/rangerbag/rangerbag"),read!("models/equipment/porterbag/porterbag")];
    let mut ground=[Transform::IDENTITY;5];
    let mut foods = [
        sheet
            .iter()
            .filter(|p| p.name.starts_with("grain_"))
            .cloned()
            .collect::<Vec<_>>(),
        sheet
            .iter()
            .filter(|p| p.name.starts_with("meat_"))
            .cloned()
            .collect(),
        read!("models/forage/apple/apple"),
        worn[0].clone(),
        read!("models/equipment/bandage_roll/bandage_roll"),
        read!("models/equipment/watercup/watercup"),
        read!("models/equipment/beltbag/beltbag"),
        read!("models/furnishings/jewelcase/jewelcase"),
        read!("models/equipment/amber/amber"),
        read!("models/equipment/torch/torch"),
        worn[1].clone(),worn[2].clone(),worn[3].clone(),worn[4].clone(),read!("models/equipment/bedroll/bedroll"),read!("models/equipment/canteen/canteen"),
        read!("models/creatures/wildlife/wildlife").into_iter().filter(|p| p.name.starts_with("hare_")).collect(),
        read!("models/fishing/catches/pond_frog/pond_frog"), read!("models/fishing/catches/shoal/shoal"), read!("models/fishing/catches/pond_perch/pond_perch"), read!("models/fishing/catches/pond_koi/pond_koi"), read!("models/fishing/catches/pond_turtle/pond_turtle"),
        read!("models/creatures/stag/stag").into_iter().filter(|p| p.name == "stag_body_b56e3c_1").collect(),
        sheet.iter().filter(|p| p.name.starts_with("meat_ffe2bf")).cloned().collect(),
        read!("models/creatures/gobbler/gobbler").into_iter().filter(|p| p.name.contains("_tail_")).collect(),
        read!("models/fishing/catches/pond_turtle/pond_turtle").into_iter().filter(|p| p.name.contains("_body_") && !p.name.contains("759d67")).collect(),
        read!("models/forage/berries/berries"), read!("models/forage/blueberries/blueberries"), read!("models/forage/blackberries/blackberries"),
        read!("models/food/flour/flour"), read!("models/food/bread/bread"), read!("models/food/cooked_meat/cooked_meat"),
    ];
    for piece in &foods[9] {
        crate::town_fire::prepare(piece, &mut mats);
    }
    // The Workshop chest uses named swatches instead of hex node names.
    let scene = gltf::Gltf::from_slice(include_bytes!("../../../assets/models/furnishings/jewelcase/jewelcase.glb")).unwrap();
    for (piece, node) in foods[7].iter().zip(scene.nodes()) {
        let pbr = node
            .mesh()
            .unwrap()
            .primitives()
            .next()
            .unwrap()
            .material()
            .pbr_metallic_roughness();
        let [r, g, b, a] = pbr.base_color_factor();
        let mat = mats.get_mut(&piece.mat).unwrap();
        mat.base_color = Color::linear_rgba(r, g, b, a);
        mat.perceptual_roughness = pbr.roughness_factor();
        mat.metallic = pbr.metallic_factor();
    }
    let hare = foods[16].clone();
    // Recenter the existing GLB parts from their sheet pivots for standalone drops.
    for (idx,(parts, width)) in foods
        .iter_mut()
        .zip([0.35, 0.32, 0.19, 0.52, 0.24, 0.22, 0.30, 0.28, 0.13, 0.73,0.52,0.56,0.67,0.79,0.58,0.24,0.62,0.28,0.46,0.51,0.53,0.45,0.45,0.2,0.35,0.31,0.21,0.21,0.21,0.27,0.31,0.30]).enumerate()
    {
        let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        for part in parts.iter() {
            let mesh = meshes.get(&part.m).unwrap();
            for p in mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap()
            {
                let point = part.t.transform_point(Vec3::from_array(*p));
                lo = lo.min(point);
                hi = hi.max(point);
            }
        }
        let center = ((lo + hi) * 0.5).with_y(lo.y);
        let scale = width / (hi - lo).max_element();
        if matches!(idx,3|10..=13) {
            ground[if idx==3 {0}else{idx-9}]=Transform::from_translation(-center*scale).with_scale(Vec3::splat(scale));
        }
        for part in parts {
            part.t.translation = (part.t.translation - center) * scale;
            part.t.scale *= scale;
        }
    }
    // Reuse the grounded berry cluster silhouette with fiber colors.
    // Reuse the flour sack with a pale bone-colored weave and a smaller footprint.
    let ivory = mats.add(Color::srgb_u8(219, 190, 146));
    let bone_dust = foods[29].iter().map(|source| {
        let mut part = source.clone();
        part.t.scale *= 0.72;
        part.t.translation *= 0.72;
        if source.name.contains("sack") || source.name.contains("bag") {
            part.mat = ivory.clone();
        }
        part
    }).collect();
    let cotton_colors = [
        mats.add(Color::srgb_u8(220, 214, 195)),
        mats.add(Color::srgb_u8(248, 241, 220)),
        mats.add(Color::srgb_u8(164, 132, 99)),
    ];
    let cotton = foods[26].iter().map(|source| {
        let mut part = source.clone();
        part.name = format!("cotton_{}", source.name);
        part.mat = if source.name.contains("5b8937") || source.name.contains("93ba47") {
            cotton_colors[2].clone()
        } else if source.name.contains("9d193b") {
            cotton_colors[0].clone()
        } else {
            cotton_colors[1].clone()
        };
        part
    }).collect();
    let string_colors = [
        mats.add(Color::srgb_u8(188, 152, 112)),
        mats.add(Color::srgb_u8(229, 203, 163)),
        mats.add(Color::srgb_u8(127, 91, 63)),
    ];
    let string = foods[4].iter().map(|source| {
        let mut part = source.clone();
        part.name = format!("string_{}", source.name);
        part.mat = if source.name.contains("ad7956") {
            string_colors[2].clone()
        } else if source.name.contains("b62b3d") || source.name.contains("cc4050") {
            string_colors[0].clone()
        } else {
            string_colors[1].clone()
        };
        part.t.scale *= 0.8;
        part.t.translation *= 0.8;
        part
    }).collect();
    let boards = read!("models/construction/boards/boards");
    // Center the bottom plank on the ground.
    let single = |name: &str, offset: Vec3| {
        let mut part = boards
            .iter()
            .find(|p| p.name.starts_with(name))
            .unwrap()
            .clone();
        part.t.translation -= offset;
        vec![part]
    };
    let egg=vec![Piece{name:"egg".into(),m:meshes.add(Sphere::new(1.)),
        mat:mats.add(Color::srgb(0.81,0.89,0.80)),
        t:Transform::from_xyz(0.,0.097,0.).with_scale(vec3(0.083,0.105,0.083)).with_rotation(Quat::from_rotation_z(-0.4))}];
    let mut leaf=read!("models/terrain/pond_leaves/pond_leaves");
    leaf.truncate(1);
    leaf[0].t.translation=vec3(-0.14,0.012,-0.115);
    leaf[0].t.scale*=1.24;
    let twigs=read!("models/terrain/river_twig/river_twig");
    let mut bird_nest=Vec::new();
    for row in 0..3 {
        for j in 0..7 {
            let pose=crate::town_land::birds::nesting::twig_pose(row,j);
            for part in &twigs {
                let mut twig=part.clone();
                twig.t=pose.mul_transform(part.t);
                twig.t.translation.y+=0.038;
                bird_nest.push(twig);
            }
        }
    }
    let seed_mesh = meshes.add(Sphere::new(1.).mesh().uv(8, 4));
    let caps = mats.add(Color::srgb(0.29, 0.18, 0.09));
    let seeds = [
        (Color::srgb(0.78, 0.55, 0.26), vec3(0.069, 0.02, 0.027)),
        (Color::srgb(0.40, 0.40, 0.24), vec3(0.05, 0.024, 0.039)),
        (Color::srgb(0.66, 0.35, 0.22), vec3(0.042, 0.017, 0.027)),
        (Color::srgb(0.39, 0.36, 0.48), vec3(0.043, 0.019, 0.029)),
        (Color::srgb(0.29, 0.22, 0.30), vec3(0.045, 0.019, 0.029)),
        (Color::srgb(0.48, 0.25, 0.14), vec3(0.065, 0.019, 0.038)),
        (Color::srgb(0.62, 0.38, 0.18), vec3(0.09, 0.054, 0.063)),
        (Color::srgb(0.43, 0.28, 0.13), vec3(0.118, 0.056, 0.063)),
        (Color::srgb(0.34, 0.42, 0.24), vec3(0.044, 0.018, 0.03)),
    ].map(|(color, scale)| {
        let material = mats.add(color);
        let large = scale.x >= 0.09;
        let mut parts = Vec::new();
        for i in 0..if large {1} else {3} {
            let angle = (i as f32 - 1.) * 0.8;
            parts.push(Piece {
                name: "seed".into(),
                m: seed_mesh.clone(),
                mat: material.clone(),
                t: Transform::from_xyz(angle * 0.09, scale.y, angle.cos() * 0.05 - 0.05)
                    .with_scale(scale)
                    .with_rotation(Quat::from_rotation_y(angle)),
            });
        }
        if large {
            let cone = scale.x > 0.1;
            for i in 0..if cone {4} else {1} {
                let factor = 1. - i as f32 * 0.17;
                parts.push(Piece {
                    name: "seed cap".into(),
                    m: seed_mesh.clone(),
                    mat: caps.clone(),
                    t: Transform::from_xyz(-0.052 + i as f32 * 0.039, scale.y, 0.)
                        .with_scale(vec3(0.038, scale.y * 1.15, scale.z * 1.14) * factor),
                });
            }
        }
        parts
    });
    let mut saddle: Vec<_> = read!("models/creatures/courser/courser").into_iter()
        .filter(crate::town_fauna_art::saddle_piece).collect();
    for p in &mut saddle {
        p.t.translation.y -= 0.81;
    }
    c.insert_resource(Models {
        saddle,
        egg,bird_nest,leaf,seeds,
        worn,ground,hare,
        foods,
        bone_dust,
        cotton,
        string,
        rock: read!("models/terrain/rocks/rocks"),
        plank: single("boards_plank_", vec3(-0.055, 0., 0.)),
        stick: art::ground_stick(&twigs),
        log: read!("models/construction/timberlog/timberlog"),
        bones: read!("models/effects/remains/remains"),
        boards,
        pieces: read!("models/effects/fragments/fragments"),
        red: mats.add(StandardMaterial {
            base_color: Color::srgb(1., 0.035, 0.018),
            emissive: LinearRgba::rgb(0.75, 0.012, 0.),
            ..default()
        }),
    });
    c.spawn((
        SupplyText,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            bottom: Val::Px(8.),
            left: Val::Px(18.),
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.),
            padding: UiRect::all(Val::Px(7.)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.08, 0.05, 0.035, 0.94)),
        GlobalZIndex(210),
    ))
    .with_children(|row| {
        row.spawn((
            Count,
            Text::new(""),
            TextFont {
                font_size: 15.,
                ..default()
            },
            TextColor(Color::srgb(1., 0.87, 0.62)),
        ));
    });
}
#[derive(Component)]
struct SupplyText;
#[derive(Component)]
struct Count;
fn supply_text(
    t: Res<Town>,
    edit: Res<Edit>,
    mut counts: Query<&mut Text, With<Count>>,
    mut q: Query<&mut Node, With<SupplyText>>,
) {
    for mut node in &mut q {
        node.display = Display::None;
        if t.active
            && t.items_open
            && let Some(p) = edit
                .player
                .as_ref()
                .map(|p| p.index)
                .or(t.selected)
                .and_then(|i| t.map.objects.get(i))
                .and_then(|o| o.person.as_ref())
        {
            let s = &p.supplies;
            let bones = s.bones.saturating_add(p.equipment.bones as u32);
            let hint = if (bones > 0 || p.equipment.rocks > 0) && p.equipment.wood[2] > 0 {
                "     B   Craft 3 arrows"
            } else {
                ""
            };
            for mut text in &mut counts {
                text.0 = format!(
                    "Bones {}   Grain {}   Meat {}   Apples {}\nP  Split log     F  Pack ration{}",
                    bones,
                    p.bag[1] + p.equipment.food[0] as u32,
                    p.bag[2] + p.equipment.food[1] as u32,
                    s.apples + p.equipment.food[2] as u32,
                    hint
                );
            }
            node.display = Display::Flex;
        }
    }
}
#[derive(Component)]
struct Tinted(Handle<StandardMaterial>);
fn flash(
    mut c: Commands,
    mut t: ResMut<Town>,
    time: Res<Time>,
    models: Res<Models>,
    roots: Query<(Entity, &rigs::PickRoot)>,
    children: Query<&Children>,
    bones: Query<(Entity, &town_health::Bone)>,
    mut materials: Query<(&mut MeshMaterial3d<StandardMaterial>, Option<&Tinted>)>,
    mut previous: Local<Vec<Entity>>,
) {
    for id in previous.drain(..) {
        if let Ok((mut mat, Some(saved))) = materials.get_mut(id) {
            mat.0 = saved.0.clone();
            c.entity(id).remove::<Tinted>();
        }
    }
    if !t.active {
        return;
    }
    let mut tint = |id| {
        if previous.contains(&id) {return;}
        if let Ok((mut mat, saved)) = materials.get_mut(id) {
            if saved.is_none() {
                c.entity(id).insert(Tinted(mat.0.clone()));
            } else {
                c.entity(id).insert(Tinted(saved.unwrap().0.clone()));
            }
            mat.0 = models.red.clone();
            previous.push(id);
        }
    };
    for (id, key) in &roots {
        if t.map
            .colony
            .fauna
            .animals
            .get(key.0)
            .is_some_and(|a| a.flash > 0.)
        {
            for child in children.iter_descendants(id) {
                tint(child)
            }
        }
    }
    let dt = time.delta_secs();
    for a in &mut t.map.colony.fauna.animals {
        a.flash = (a.flash - dt).max(0.)
    }
    for o in &mut t.map.objects {
        if let Some(s) = &mut o.harvest
            && s.bar_time > 0.
        {
            s.bar_time = (s.bar_time - dt).max(0.);
        }
        let key = town_health::key(o);
        if let Some(s) = &mut o.harvest
            && s.flash > 0.
        {
            s.flash = (s.flash - dt).max(0.);
            for (id, b) in &bones {
                if b.key == key {
                    // Villager bones are pivots. Tint all their clothing and armor meshes too.
                    if !key.3 && b.part < 6 {
                        for mesh in children.iter_descendants(id) {
                            tint(mesh);
                        }
                    }
                    tint(id)
                }
            }
        }
    }
    for d in &mut t.map.debris {
        d.flash = (d.flash - dt).max(0.);
        if let Some(f) = &mut d.fall {
            f.elapsed += dt;
            let duration = match d.form {
                Body(k, _) => rigs::duration(k),
                Small(HARE) => rigs::HARE_DURATION,
                _ => 0.,
            };
            if f.elapsed >= duration {
                d.fall = None;
            }
        }
    }
}
#[derive(Component)]
struct Remnant([Option<Entity>; 15]);
type SceneKey = (Form, [f32; 3], f32, f32, bool, bool);
fn draw(
    mut c: Commands,
    t: Res<Town>,
    edit: Res<Edit>,
    kit: Res<rigs::Kit>,
    land: Res<crate::town_land::Landscape>,
    models: Res<Models>,
    mut shown: Local<Vec<(SceneKey, Entity)>>,
    mut q: Query<(&mut Visibility, &Remnant)>,
    mut transforms: Query<&mut Transform>,
) {
    let rows = if t.active { &t.map.debris[..] } else { &[] };
    for (i, d) in rows.iter().enumerate() {
        let key = (d.form, d.at, d.yaw, d.scale, d.flash > 0., d.fall.is_some());
        let p = d.position();
        let vis = if t.map.fog.live(p) && edit.player.as_ref().is_none_or(|v| v.sees(p, 0)) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Some(&(old, id)) = shown.get(i)
            && old == key && d.fall.is_none()
            && let Ok((mut visibility, _)) = q.get_mut(id)
        {
            *visibility = vis;
            continue;
        }
        let mut pose = None;
        let mut tr = Transform::from_translation(p)
            .with_rotation(Quat::from_rotation_y(d.yaw))
            .with_scale(Vec3::splat(d.scale));
        let parts: &[Piece] = match d.form {
            Log => &models.log,
            Bones => &models.bones,
            Boards => &models.boards,
            Stick => &models.stick,
            Plank => &models.plank,
            Pieces => &models.pieces,
            Small(HARE) => {
                tr.scale = Vec3::splat(0.87);
                pose = Some(rigs::hare_collapse(d.fall.as_ref().map_or(1., |f| f.elapsed / rigs::HARE_DURATION)));
                &models.hare
            }
            Small(item) => {
                tr.scale = Vec3::ONE;
                &models.foods[16 + item - HARE]
            }
            Body(k, v) => {
                let s = rigs::size(k);
                let (root, joints) = rigs::collapse(k, v, d.fall.as_ref());
                tr.scale = Vec3::splat(s);
                tr = tr.mul_transform(root);
                pose = Some(joints);
                let base = kit.species[k as usize][v % 3].as_slice();
                if k == Kind::Horse && v == fauna::ASHFALL {
                    land.ashfall().unwrap_or(base)
                } else { base }
            }
        };
        if let Some(&(old, id)) = shown.get(i) {
            if let Ok((mut v, rig)) = q.get_mut(id) {
                if old == key {
                    *v = vis;
                    if d.fall.is_some()
                        && let Some(pose) = pose
                    {
                        *transforms.get_mut(id).unwrap() = tr;
                        for (joint, local) in rig.0.iter().zip(pose) {
                            if let Some(entity) = joint {
                                *transforms.get_mut(*entity).unwrap() = local;
                            }
                        }
                    }
                    continue;
                }
                c.entity(id).despawn();
            }
        }
        let id = c.spawn((TownRoot, tr, vis)).id();
        let mut rig = Remnant([None; 15]);
        for part in parts {
            let parent = if let Some(ref pose) = pose {
                let j = rigs::joint(part);
                *rig.0[j].get_or_insert_with(|| {
                    c.spawn((ChildOf(id), pose[j], Visibility::Inherited)).id()
                })
            } else {
                id
            };
            let child = part.place(&mut c, parent, Vec3::ZERO);
            if d.flash > 0. {
                c.entity(child).insert(MeshMaterial3d(models.red.clone()));
            }
        }
        c.entity(id).insert(rig);
        if i == shown.len() {
            shown.push((key, id))
        } else {
            shown[i] = (key, id)
        }
    }
    for (_, id) in shown.drain(rows.len()..) {
        if q.contains(id) {
            c.entity(id).despawn();
        }
    }
}
pub(crate) fn breakable(o: &Object) -> bool {
    matches!(o.kind.as_str(), "Crate" | "Chest")
}

fn container_damage(weapon: usize) -> u8 {
    match weapon {
        inventory::AXE | inventory::SWORD => 5,
        _ => 4,
    }
}

/// One call per melee contact. Full contents move to the world on the final strike.
pub(crate) fn hit_container(
    t: &mut Town,
    (cell, level, group): (IVec2, i32, u64),
    weapon: usize,
) -> Option<(String, Option<usize>)> {
    let i = t.map.objects.iter().position(|o| {
        o.pos() == cell && o.level == level && o.group == group && breakable(o)
    })?;
    let o = &mut t.map.objects[i];
    let damage = container_damage(weapon);
    let state = o.harvest.get_or_insert_with(Box::default);
    let total = state.crate_damage.unwrap_or(0).saturating_add(damage);
    if total < CONTAINER_HP {
        state.crate_damage = Some(total);
        state.bar_time = BAR_HOLD + BAR_FADE;
        return Some((format!("{}   {} / {} HP", o.kind, CONTAINER_HP - total, CONTAINER_HP), None));
    }

    let o = &t.map.objects[i];
    let floor = crate::town_land::placement_y(&t.map, o);
    let center = t.map.frame(o).transform_point(o.center().with_y(floor + 0.04));
    let mut contents = crate::town_storage::contents(&t.map, i);
    if o.kind == "Crate" {
        contents.push((0, inventory::Loot {
            item: inventory::PLANK,
            qty: 2,
            wear: 0,
            origin: 0,
            fish: None,
            pack: None,
        }));
    }
    let name = t.map.objects.remove(i).kind;
    for (j, (_, loot)) in contents.into_iter().enumerate() {
        let angle = j as f32 * std::f32::consts::TAU / 9.;
        let at = center + vec3(angle.cos(), 0., angle.sin()) * 0.32;
        t.map.drops.push(crate::town_pack::Drop {
            loot,
            at: at.to_array(),
            embedded: None,
        });
    }
    t.selected = t.selected.filter(|&j| j != i).map(|j| j - usize::from(j > i));
    t.revision += 1;
    Some((format!("{name} destroyed"), Some(i)))
}

impl State {
    fn container_bar(&self) -> Option<(u8, f32)> {
        let left = CONTAINER_HP.saturating_sub(self.crate_damage?);
        let t = (self.bar_time / BAR_FADE).min(1.);
        (left > 0 && t > 0.).then_some((left, t * t * (3. - 2. * t)))
    }

    pub(crate) fn actor_hit(&mut self) {
        self.bar_time = 4.;
        self.flash = 0.18;
    }
    fn tree_bar(&self) -> Option<(u8, f32)> {
        if self.bar_time <= 0. || self.fall > 0. || !(1..TREE_HITS).contains(&self.cuts) {
            return None;
        }
        let t = (self.bar_time / BAR_FADE).min(1.);
        Some((TREE_HITS - self.cuts, t * t * (3. - 2. * t)))
    }
}

#[derive(Component)]
struct TreeBar;

fn tree_bars(
    mut commands: Commands,
    town: Res<Town>,
    menu: Res<crate::menu::Menu>,
    land: Res<crate::town_land::Landscape>,
    scale: Res<UiScale>,
    camera: Single<
        (&Camera, &GlobalTransform),
        (
            With<Camera3d>,
            Without<crate::viewer::PortraitCamera>,
            Without<crate::town_icons::Studio>,
        ),
    >,
    edit: Res<Edit>,
    mut parts: Query<(&mut Node, &mut BackgroundColor, &mut GlobalZIndex), With<TreeBar>>,
    mut pool: Local<Vec<Entity>>,
) {
    let (cam, pose) = *camera;
    let mut used = 0;
    if town.active && !menu.open && !town.items_open && !town.map.colony.open {
        for (i, o) in town.map.objects.iter().enumerate() {
            let actor = o.person.as_deref();
            let container = breakable(o);
            let (left, alpha, top, armor, armor_max) = if let Some(p) = actor {
                let time = o.harvest.as_ref().map_or(0., |s| s.bar_time);
                let level = town.map.live_level(o);
                if o.dead() || (time <= 0. && !o.undead())
                    || edit.player.as_ref().map_or(level > town.cut_at(i), |a| {
                        a.index != i && !a.sees(p.position, level)
                    }) { continue; }
                let hp = o.hp().clamp(0, 100) as u8;
                let armor_max = p.armor_capacity();
                let armor = if armor_max > 0 { p.equipment.armor_points().min(armor_max) } else { 0 };
                // Crawlers lie close to the ground, so keep their bars over the body.
                let height = 1.96 - 0.96 * p.crawl_blend();
                (hp, (time / 0.6).min(1.), p.position + Vec3::Y * height, armor, armor_max)
            } else if container {
                let Some((left, alpha)) = o.harvest.as_deref().and_then(State::container_bar) else { continue };
                if o.level > town.cut_at(i) { continue; }
                let height = crate::town_land::placement_y(&town.map, o) + 0.9;
                let top = town.map.frame(o).transform_point(o.center().with_y(height));
                (left, alpha, top, 0, 0)
            } else {
                let Some((left, alpha)) = o.harvest.as_deref().and_then(State::tree_bar) else { continue };
                if !tree(o) || o.level > town.cut_at(i) { continue; }
                (left, alpha, land.tree_top(&town.map, o), 0, 0)
            };
            if !town.map.fog.live(top) || !edit.discovered(top.xz().floor().as_ivec2()) { continue; }
            let Ok(px) = cam.world_to_viewport(pose, top) else {
                continue;
            };
            let pos = (px / scale.0).round();
            // One dark frame and three separated cells, each worth one axe hit.
            let marker = actor.is_some() && o.undead();
            let last = if marker { 8 } else if actor.is_some() { 5 } else if container { CONTAINER_SEGMENTS * 2 } else { TREE_HITS };
            for part in 0..=last {
                let (x, y, w, h, rgb) = if marker && part >= 6 {
                    let k = (part - 6) as f32;
                    (-7. + k * 2.5, -9. + k * 3., 14. - k * 5., 3., [255,60,49])
                } else if actor.is_some() {
                    if alpha <= 0. || (part < 3 && armor_max == 0) { continue; }
                    match part {
                        0 => (-32., -30., 64., 7., [24,19,22]),
                        1 => (-30., -28., 60., 3., [76,64,48]),
                        2 => (-30., -28., 60. * armor as f32 / armor_max as f32, 3., [225,177,91]),
                        3 => (-32., -20., 64., 7., [24,19,22]),
                        4 => (-30., -18., 60., 3., [76,44,43]),
                        5 => (-30., -18., 0.6 * left as f32, 3.,
                            if marker { [255,78,56] } else { [115,230,142] }),
                        _ => continue,
                    }
                } else if part == 0 {
                    (-35., -21., 70., 10., [39, 31, 26])
                } else if container {
                    let segment = (part - 1) / 2;
                    let x = -33. + 13. * segment as f32;
                    if part % 2 == 1 {
                        (x, -19., 12., 6., [87, 69, 55])
                    } else {
                        let remaining = left.saturating_sub(segment * 4).min(4);
                        if remaining == 0 { continue; }
                        let color = if left <= 5 { [255, 126, 81] } else { [251, 200, 90] };
                        (x, -19., 3. * remaining as f32, 6., color)
                    }
                } else {
                    let color = if part > left {
                        [87, 69, 55]
                    } else if left == 1 {
                        [255, 126, 81]
                    } else {
                        [251, 200, 90]
                    };
                    (-33. + 22. * (part - 1) as f32, -19., 21., 6., color)
                };
                let node = Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(pos.x + x),
                    top: Val::Px(pos.y + y),
                    width: Val::Px(w),
                    height: Val::Px(h),
                    ..default()
                };
                let color =
                    BackgroundColor(Color::srgb_u8(rgb[0], rgb[1], rgb[2]).with_alpha(if marker && part >= 6 {1.} else {alpha}));
                if let Some(&id) = pool.get(used) {
                    if let Ok((mut n, mut bg, mut z)) = parts.get_mut(id) {
                        z.0 = 1 + part as i32;
                        *n = node;
                        *bg = color;
                    }
                } else {
                    pool.push(
                        commands
                            .spawn((
                                TreeBar,
                                node,
                                color,
                                GlobalZIndex(1 + part as i32),
                                bevy::ui::FocusPolicy::Pass,
                            ))
                            .id(),
                    );
                }
                used += 1;
            }
        }
    }
    for id in pool.drain(used..) {
        commands.entity(id).despawn();
    }
}

pub fn install(app: &mut App) {
    app.add_systems(Startup, setup)
        .add_systems(Update, (draw, supply_text).after(crate::town_colony::tick))
        .add_systems(Update, tree_bars.after(crate::town_ui::update))
        .add_systems(PostUpdate, flash);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn yard() -> Town {
        let mut t = Town {
            map: Map::blank(48),
            ..default()
        };
        let mut o = Object::at("Villager", 0, 0, 0);
        o.person = Some(Box::new(crate::town_colony::Person::new(&t.map, &o, 0)));
        t.map.objects.push(o);
        fauna::tick(&mut t.map, 0.01);
        t
    }
    #[test]
    fn dismantling_a_body_spills_gear_without_leaving_a_second_skeleton() {
        let mut m = yard().map;
        let mut o = m.objects[0].clone();
        let bone = town_health::Bone { key: town_health::key(&o), part: 0 };
        town_health::melee_hit(&mut o, bone, Vec3::ZERO, 10.);
        o.injuries.as_mut().unwrap().hp = 0;
        o.person.as_mut().unwrap().supplies.logs = 2;
        m.objects.push(o);
        assert!(actions(&m, Corpse(1), 0).contains(&BREAK_DOWN));
        take(&mut m, Corpse(1), 0, BREAK_DOWN);
        assert!(!actions(&m, Corpse(1), 0).contains(&BREAK_DOWN));
        assert_eq!(advance(&mut m, 0.01), vec![1]);
        assert!(!m.debris.iter().any(|d| d.form == Bones));
        assert!(m.drops.iter().any(|d| d.loot.item == BONE && d.loot.qty == 3));
        assert!(m.drops.iter().any(|d| d.loot.item == inventory::LOG));
    }

    #[test]
    fn berry_planting_keeps_variety_through_growth_move_reload_and_harvest() {
        for (i, name) in BUSH_KINDS.iter().enumerate() {
            let mut m = yard().map;
            let item = inventory::FOOD_ITEMS[3 + i];
            let built = Object::at(name, 1, 0, 0);
            assert_eq!((berry_item(&built), fruit(&built)), (item, Fruit::Ripe));
            m.objects.push(seedling(ivec2(1, 0), i));
            assert!(!bush_ready(&m.objects[1]));
            assert!(!m.allowed(&Object::at("Bush", 1, 0, 0)));
            assert_eq!(bush_size(&m.objects[1]), SEEDLING_SCALE);
            for (size, stage, changed) in [
                (YOUNG_SCALE, Fruit::Bare, true), (1., Fruit::Bare, true),
                (1., Fruit::Small, false), (1., Fruit::Growing, false), (1., Fruit::Ripe, false),
            ] {
                let (removed, resized) = advance_growth(&mut m, 3. * DAY / 5.);
                assert!(removed.is_empty());
                assert_eq!(resized, changed);
                m.objects[1].x += 1;
                m = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
                let o = &m.objects[1];
                assert_eq!((bush_size(o), fruit(o), berry_item(o)), (size, stage, item));
            }
            assert!(search_bush(&mut m, 1, 0, Vec3::ZERO, 0).starts_with("Picked 2"));
            assert_eq!((bush_size(&m.objects[1]), fruit(&m.objects[1])), (1., Fruit::Bare));
            advance(&mut m, 3. * DAY);
            assert_eq!((fruit(&m.objects[1]), berry_item(&m.objects[1])), (Fruit::Ripe, item));
        }
    }

    #[test]
    fn bush_search_stages_pick_and_regrow() {
        let mut m = yard().map;
        m.objects.push(Object::at("Bush", 1, 0, 0));
        advance(&mut m, 0.1);
        let wait = -m.objects[1].harvest.as_ref().unwrap().fruit.unwrap();
        assert!(wait > 0. && fruit(&m.objects[1]) == Fruit::Bare);
        for (dt, stage) in [((wait + 0.001) / fruit_rate("Bush", false), Fruit::Small), (0.6 * DAY, Fruit::Growing), (0.6 * DAY, Fruit::Ripe)] {
            assert!(advance(&mut m, dt).is_empty());
            m = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
            assert_eq!(fruit(&m.objects[1]), stage);
        }
        let item = berry_item(&m.objects[1]);
        assert!(search_bush(&mut m, 1, 0, Vec3::ZERO, 0).starts_with("Picked 2"));
        assert_eq!(berry_item(&m.objects[1]), item);
        assert_eq!(fruit(&m.objects[1]), Fruit::Bare);
        assert!(bush_ready(&m.objects[1]));
        assert!(advance(&mut m, 3. * DAY).is_empty());
        assert_eq!(fruit(&m.objects[1]), Fruit::Ripe);
    }

    #[test]
    fn wild_healwort_yields_leaves_and_regrows_after_reload() {
        let mut m = yard().map;
        m.objects.push(Object::at(HEALWORT, 1, 0, 0));
        assert!(fruit_plant(HEALWORT));
        assert!(bush_ready(&m.objects[1]));
        assert_eq!(berry_item(&m.objects[1]), inventory::HERB);
        assert_eq!(search_bush(&mut m, 1, 0, Vec3::ZERO, 0), "Picked 2 Healwort leaves");
        assert_eq!(town_health::fighter(&m.objects[0]).portable_stacks[&inventory::HERB], 2);
        assert_eq!(fruit(&m.objects[1]), Fruit::Bare);

        let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        advance_growth(&mut m, 5. * DAY);
        assert_eq!(fruit(&m.objects[1]), Fruit::Ripe);
        assert_eq!(take_bush(&mut m, 1, 0), Some((inventory::HERB, 2)));
    }

    #[test]
    fn bush_search_full_pockets_drop_once() {
        let mut m = yard().map;
        m.objects.push(Object::at("Bush", 1, 0, 0));
        let mut f = town_health::fighter(&m.objects[0]);
        f.bag[..20].fill(Some(inventory::LOG));
        f.wood[0] = 20;
        f.pack = None;
        f.waist = None;
        m.objects[0].person.as_mut().unwrap().equipment.sync(&f);
        let at = vec3(0.5, 0., 0.5);
        for _ in 0..2 { search_bush(&mut m, 1, 0, at, 7); }
        assert_eq!(m.drops.len(), 1);
        let drop = &m.drops[0];
        assert_eq!((drop.at, drop.loot.item, drop.loot.qty), (at.to_array(), inventory::STICK, 2));
        assert_eq!(town_health::fighter(&m.objects[0]).wood[2], 0);
    }

    #[test]
    fn bush_search_removal_and_loot_survive_reload() {
        for (roll, expected) in [(0, 0), (2, 1), (7, 2)] {
            let mut m = yard().map;
            m.objects.push(Object::at("Bush", 1, 0, 0));
            let sticks = |m: &Map| {
                let f = town_health::fighter(&m.objects[0]);
                f.wood[2] + f.packed_count(inventory::STICK)
            };
            let before = sticks(&m);
            search_bush(&mut m, 1, 0, Vec3::ZERO, roll);
            m = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
            assert!(!bush_ready(&m.objects[1]));
            assert_eq!(search_bush(&mut m, 1, 0, Vec3::ZERO, 7), "Already searched");
            assert_eq!(sticks(&m), before + expected);
            assert_eq!(advance(&mut m, 0.01), vec![1]);
            assert!(m.debris.is_empty(), "hand search must not duplicate axe drops");
        }
    }

    #[test]
    fn only_offer_feeding_with_an_apple_and_consume_it_once() {
        let mut t = yard();
        let m = &mut t.map;
        assert!(!fauna::can_feed(m, 0, 0));
        m.objects.push(Object::at("Tree", 1, 0, 0));
        take(m, Orchard(1), 0, "Pick apple");
        assert!(actions(m, Orchard(1), 0).is_empty());
        assert!(fauna::can_feed(m, 0, 0));
        fauna::give_food(m, Some(0), 0);
        assert!(!fauna::can_feed(m, 0, 0));
        assert_eq!(m.objects[0].person.as_ref().unwrap().supplies.apples, 0);
        advance(m, DAY);
        assert!(!actions(m, Orchard(1), 0).is_empty());
    }
    #[test]
    fn turkey_needs_two_axe_hits_and_survives_pickup_and_reload() {
        use crate::town_pack::{Session, claim_loot, refresh_loot, Drop, take_drop};
        let mut t = yard();
        let pos = t.map.objects[0].person.as_ref().unwrap().position;
        let birds = &mut t.map.colony.fauna.animals;
        birds.retain(|a| a.kind == Kind::Turkey);
        birds.truncate(1);
        birds[0].position = pos;
        let ray = Ray3d::new(pos + Vec3::Y, Dir3::NEG_Y);
        impact(&mut t, ray, 2., 1, 1.).unwrap();
        assert_eq!(actions(&t.map, Loose(0), 0), ["Pick up turkey"]);
        let y = &mut Session::default().yard;
        y.f[0] = town_health::fighter(&t.map.objects[0]);
        y.f[0].p = pos;
        refresh_loot(y, &t.map, 0);
        assert_eq!((y.nearby[0].item, y.nearby[0].count), (inventory::TURKEY, 1));
        let mut copy = t.map.clone();
        claim_loot(y, &mut copy, 0, 0, None, false).unwrap();
        assert!(copy.debris.is_empty());
        assert_eq!(y.f[0].food[1], 0);
        let mut wearer = town_health::fighter(&t.map.objects[0]);
        wearer.wear(31);
        t.map.objects[0].person.as_mut().unwrap().equipment.sync(&wearer);
        assert!(impact(&mut t, ray, 2., 1, 1.).is_none());
        assert!(impact(&mut t, ray, 0.1, 0, 1.).is_none());
        impact(&mut t, ray, 2., 0, 1.).unwrap();
        assert!(t.map.drops.is_empty());
        assert!(take(&mut t.map, Loose(0), 0, "Pick up turkey").contains("picked up"));
        assert!(t.map.debris.is_empty());
        t.map = serde_json::from_str(&serde_json::to_string(&t.map).unwrap()).unwrap();
        let mut f = town_health::fighter(&t.map.objects[0]);
        assert_eq!(f.food[1], 0);
        let slot = f.bag.iter().position(|i| *i == Some(inventory::TURKEY)).unwrap();
        let loot = f.take_slot(slot).unwrap();
        t.map.objects[0].person.as_mut().unwrap().equipment.sync(&f);
        t.map.drops.push(Drop { loot, at: pos.to_array(), embedded: None });
        advance(&mut t.map, 0.01);
        assert!(t.map.drops.is_empty());
        impact(&mut t, ray, 2., 0, 1.).unwrap();
        assert!(t.map.debris.is_empty());
        assert!(impact(&mut t, ray, 2., 0, 1.).is_none());
        assert_eq!(t.map.drops.len(), 3);
        assert_eq!(t.map.drops[1].loot.item, FEATHERS);
        assert_eq!(t.map.drops[2].loot.item, BONE);
        assert!(take_drop(&mut t.map, 0, 0));
        assert_eq!(town_health::fighter(&t.map.objects[0]).food[1], 4);
    }

    #[test]
    fn turkey_condition_survives_storage_and_body_loot() {
        use crate::{town_pack, town_storage, inventory::TURKEY};
        let mut t = yard();
        let m = &mut t.map;
        let mut f = town_health::fighter(&m.objects[0]);
        f.wear(31);
        let slot = f.store(TURKEY, 1, None, 134).unwrap();
        assert!(f.store(TURKEY, 2, None, 0).is_none());
        m.objects.push(Object::at("Cabinet", 1, 0, 0));
        town_storage::stow(m, 1, &mut f, slot, true).unwrap();
        town_storage::withdraw(m, 1, 3, &mut f, (TURKEY, 1, 134), false, None).unwrap();
        let mut o = Object::at("Villager", 0, 0, 0);
        let mut person = crate::town_colony::Person::new(m, &o, 2);
        person.position = m.objects[0].person.as_ref().unwrap().position;
        // Leave the torso unarmored so the test strike reaches the villager.
        f.take_slot(21).unwrap();
        f.take_slot(20).unwrap();
        person.equipment.sync(&f);
        o.person = Some(Box::new(person));
        let bone = town_health::Bone { key: town_health::key(&o), part: 0 };
        town_health::melee_hit(&mut o, bone, Vec3::ZERO, 10.);
        o.injuries.as_mut().unwrap().hp = 0;
        m.objects.push(o);
        *m = serde_json::from_str(&serde_json::to_string(m).unwrap()).unwrap();
        let y = &mut town_pack::Session::default().yard;
        y.f[0] = town_health::fighter(&m.objects[0]);
        y.f[0].wear(31);
        y.f[0].p = m.objects[0].person.as_ref().unwrap().position;
        town_pack::refresh_loot(y, m, 0);
        let row = y.nearby.iter().position(|r| r.item == TURKEY).unwrap();
        town_pack::claim_loot(y, m, 0, row, None, false).unwrap();
        let slot = y.f[0].bag.iter().position(|v| *v == Some(TURKEY)).unwrap();
        assert_eq!(y.f[0].wear_at(slot), 134);
    }

    #[test]
    fn turkey_full_pockets_and_legacy_portions() {
        let mut t = yard();
        let mut d = GAME[0].dropped(Vec3::ZERO, 0);
        d.meat = 2;
        d.age = DAY;
        t.map.debris.push(d);
        let mut f = town_health::fighter(&t.map.objects[0]);
        f.town_pockets = true;
        f.pack = None;
        f.bag[..20].fill(Some(inventory::LOG));
        f.wood[0] = 3;
        assert!(Carcass::Animal(0).withdraw(&mut t.map, &mut f, 1, None).is_none());
        let state = Carcass::Animal(0).loot(&t.map).unwrap().wear;
        let restored = GAME[0].dropped(Vec3::ZERO, state);
        assert_eq!((restored.meat, restored.age), (2, DAY));
    }

    #[test]
    fn nearby_carcasses_are_whole_and_recheck_range() {
        use crate::town_pack::{Session, claim_loot, refresh_loot};
        let mut t = yard();
        let m = &mut t.map;
        let pos = m.objects[0].person.as_ref().unwrap().position;
        let y = &mut Session::default().yard;
        y.f[0].p = pos;
        let mut f = town_health::fighter(&m.objects[0]);
        f.wear(31);
        f.take_slot(0).unwrap();
        m.objects[0].person.as_mut().unwrap().equipment.sync(&f);
        let mut deer = Debris::new(pos + Vec3::X, 0., Body(Kind::Deer, 0));
        deer.meat = 7;
        m.debris.push(deer);
        m.objects.push(Object::at("Hare", 0, 0, 0));
        refresh_loot(y, m, 0);
        assert_eq!(y.nearby.len(), 1);
        assert_eq!((y.nearby[0].item,y.nearby[0].count), (DEER,1));
        m.objects[0].person.as_mut().unwrap().position = pos - Vec3::X * 4.;
        assert!(claim_loot(y, m, 0, 0, None, false).is_none());
        m.objects[0].person.as_mut().unwrap().position = pos;
        assert!(take(m, Loose(0), 0, "Pick up deer").contains("picked up"));
        assert!(claim_loot(y, m, 0, 0, None, false).is_none());
        let hare = &mut m.objects[1];
        let bone = town_health::Bone { key: town_health::key(hare), part: 0 };
        town_health::melee_hit(hare, bone, Vec3::ZERO, 200.);
        assert!(hare.dead());
        refresh_loot(y,m,0);
        assert_eq!((y.nearby[0].item,y.nearby[0].count), (HARE,1));
        assert_eq!(advance(m,0.01), vec![1]);
        assert!(m.debris.last().unwrap().fall.is_some());
        m.objects.remove(1);
        assert!(claim_loot(y,m,0,0,None,false).is_none());
        refresh_loot(y,m,0);
        claim_loot(y,m,0,0,None,false).unwrap();
        assert!(m.debris.is_empty());
        assert_eq!(y.f[0].food[1], 0);
    }

    #[test]
    fn fiber_materials_keep_quantities_through_pockets_storage_and_reload() {
        use crate::{items, town_storage as storage};
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, setup);
        app.update();
        let models = app.world().resource::<Models>();
        let mut town = yard();
        let map = &mut town.map;
        let cabinet = map.objects.len();
        map.objects.push(Object::at("Cabinet", 1, 0, 0));
        let place = storage::Place::Furn(cabinet);
        let mut fighter = town_health::fighter(&map.objects[0]);
        // Equip starter armor before testing stack transfers in the 16 kg pockets.
        fighter.wear(31);
        for item in [inventory::COTTON, inventory::STRING] {
            let name = items::NAMES[item];
            assert!(models.preview(name).is_some_and(|parts| !parts.is_empty()));
            assert!(crate::town_icons::Icons::default().item(item).is_some());
            let slot = fighter.store(item, 3, None, 0).unwrap();
            assert_eq!(fighter.store(item, 2, None, 0), Some(slot));
            let one = fighter.take_drop(slot, true).unwrap();
            assert_eq!((one.item, one.qty), (item, 1));
            fighter.put_in(0, one).unwrap();
            assert_eq!(fighter.packed_count(item), 1);
            let remainder = fighter.take_slot(slot).unwrap();
            assert_eq!((remainder.item, remainder.qty), (item, 4));
            assert_eq!(storage::stow_loot(map, place, remainder), Some(4));
            assert_eq!(fighter.store(item, 2, None, 0), Some(slot));
        }
        map.objects[0].person.as_mut().unwrap().equipment.sync(&fighter);
        let mut saved: Map = serde_json::from_slice(&serde_json::to_vec(map).unwrap()).unwrap();
        let mut restored = town_health::fighter(&saved.objects[0]);
        for item in [inventory::COTTON, inventory::STRING] {
            let slot = restored.bag.iter().position(|entry| *entry == Some(item)).unwrap();
            assert_eq!(restored.take_slot(slot).unwrap().qty, 2);
            assert_eq!(restored.packed_count(item), 1);
            assert_eq!(storage::ingredient_count(&saved, place, item), 4);
            storage::spend_ingredient(&mut saved, place, item, 1);
            assert_eq!(storage::ingredient_count(&saved, place, item), 3);
        }
    }

    #[test]
    fn animal_products_have_mesh_icons_and_survive_storage_and_death() {
        use crate::{town_pack, town_storage, items};
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, setup);
        app.update();
        let art = app.world().resource::<Models>();
        for item in (DEER..=SHELL).chain([TURKEY]) {
            assert!(items::portable(item));
            assert!(!items::CATALOG[item].stack);
            assert!(crate::town_icons::Icons::default().item(item).is_some());
            if item >= HARE {
                let parts = art.preview(items::NAMES[item]).unwrap();
                assert!(!parts.is_empty() && parts.iter().all(|p| p.t.translation.is_finite()));
            }
            let mut t = yard();
            let m = &mut t.map;
            let mut f = town_health::fighter(&m.objects[0]);
            let wear = if item <= TURTLE { 5 } else { 0 };
            let loot = inventory::Loot { fish: None,item, qty:1, wear, origin:0, pack:None};
            f.put_in(0,loot.clone()).unwrap();
            assert_eq!(f.pull(0,0,false).unwrap().item,item);
            m.objects.push(Object::at("Cabinet",1,0,0));
            assert_eq!(town_storage::stow_loot(m,town_storage::Place::Furn(1),loot),Some(1));
            *m=serde_json::from_str(&serde_json::to_string(m).unwrap()).unwrap();
            assert!(town_storage::contents(m,1).iter().any(|(_,l)| (l.item,l.qty,l.wear)==(item,1,wear)));
            f.put_in(0,inventory::Loot { fish: None,item, qty:1, wear, origin:0, pack:None}).unwrap();
            m.objects[0].person.as_mut().unwrap().equipment.sync(&f);
            let bone = town_health::Bone { key: town_health::key(&m.objects[0]), part: 0 };
            town_health::melee_hit(&mut m.objects[0], bone, Vec3::ZERO, 200.);
            m.objects[0].injuries.as_mut().unwrap().hp = 0;
            town_pack::spill_body(m,0);
            assert!(m.drops.iter().any(|d|d.loot.pack.as_ref().is_some_and(|p|p.rows().any(|(_,v)| v.item==item && v.wear==wear))));
        }
    }

    #[test]
    fn catch_keeps_measurements_through_save_pack_drop_and_axe() {
        use crate::{town_fish::Catch, town_pack::Drop};
        let mut yields = Vec::new();
        for slot in [0, 2] {
            let mut t = yard();
            t.map.colony.fauna.animals.clear();
            let fish = Catch { key: [1,3,slot], item: KOI };
            t.map.colony.fish_growth_days = 14.;
            let stats = fish.stats_at(&t.map);
            assert!(fish.collect(&mut t.map, 0).starts_with("Caught"));
            t.map.colony.fish_growth_days += 50.;
            assert_ne!(stats, fish.stats_at(&t.map));
            t.map = serde_json::from_str(&serde_json::to_string(&t.map).unwrap()).unwrap();
            let mut f = town_health::fighter(&t.map.objects[0]);
            // Receive may choose pockets or a worn pack depending on catch weight.
            let mut loot = f.carried(&[KOI]).expect("saved koi in pockets or pack");
            assert_eq!(loot.fish, Some(stats));
            assert!((loot.mass() * 1000. - stats.weight_g as f32).abs() < 0.01);
            if slot == 0 {
                f.put_in(0, loot).unwrap();
                t.map.objects[0].person.as_mut().unwrap().equipment.sync(&f);
                t.map = serde_json::from_str(&serde_json::to_string(&t.map).unwrap()).unwrap();
                let mut reloaded = town_health::fighter(&t.map.objects[0]);
                let cell = reloaded.contents(0).into_iter().find(|(_, l)| l.item == KOI).unwrap().0;
                loot = reloaded.pull(0, cell, false).unwrap();
                assert_eq!(loot.fish, Some(stats));
            }
            t.map.drops.push(Drop { loot, at:[0.;3], embedded:None });
            advance(&mut t.map, 0.);
            t.map = serde_json::from_str(&serde_json::to_string(&t.map).unwrap()).unwrap();
            assert_eq!(Carcass::Animal(0).loot(&t.map).unwrap().fish, Some(stats));
            let ray = Ray3d::new(Vec3::Y, Dir3::NEG_Y);
            assert!(impact(&mut t,ray,2.,0,1.).is_some());
            assert!(impact(&mut t,ray,2.,0,1.).is_none());
            let meat: u32 = t.map.drops.iter().filter(|d| d.loot.item == inventory::MEAT)
                .map(|d| d.loot.qty as u32).sum();
            assert_eq!(meat, stats.meat());
            yields.push(meat);
        }
        assert!(yields[1] > yields[0]);
    }

    #[test]
    fn every_species_requires_axe_and_yields_exact_products_once() {
        let mut species = GAME.iter().map(|g| g.item).collect::<Vec<_>>();
        species.sort_unstable();
        let mut expected = [TURKEY, inventory::WOLF, inventory::BEAR, DEER, HORSE, CHICKEN, HARE, FROG, FISH, PERCH, KOI, TURTLE];
        expected.sort_unstable();
        assert_eq!(species.as_slice(), expected.as_slice());
        for game in GAME {
            let mut t = yard();
            t.map.colony.fauna.animals.clear();
            let ray = Ray3d::new(Vec3::Y, Dir3::NEG_Y);
            t.map.debris.push(game.dropped(Vec3::ZERO,0));
            for hit in 0..game.hits {
                let body = Carcass::Animal(0);
                let loot = body.loot(&t.map).unwrap();
                assert_eq!((loot.item,loot.qty),(game.item,1));
                assert_eq!(started(game.item,loot.wear),hit>0);
                t.map.debris.clear();
                t.map.drops.push(crate::town_pack::Drop { loot, at:[0.;3], embedded:None });
                advance(&mut t.map,0.);
                assert!(t.map.drops.is_empty());
                assert!(impact(&mut t,ray,2.,inventory::SWORD,1.).is_none());
                assert!(impact(&mut t,ray,2.,inventory::STAFF,1.).is_none());
                assert!(impact(&mut t,ray,2.,0,1.).is_some());
            }
            assert!(t.map.debris.is_empty());
            assert!(impact(&mut t,ray,2.,0,1.).is_none());
            let mut expected = vec![(inventory::MEAT, game.meat as u16)];
            expected.extend_from_slice(game.extras);
            assert_eq!(t.map.drops.iter().map(|d|(d.loot.item,d.loot.qty)).collect::<Vec<_>>(),expected);
            for left in 1..=game.meat {
                for cuts in 0..game.hits {
                    let d = game.dropped(Vec3::ZERO,game.state(left,cuts,DAY*1.99));
                    assert_eq!((d.meat,d.cuts()),(left,cuts));
                }
            }
        }
    }

    #[test]
    fn nearby_wood_stacks_recheck_reach_and_share_pack_counts() {
        use crate::town_pack::{Session, claim_loot, refresh_loot};
        let mut t = yard();
        let m = &mut t.map;
        let pos = m.objects[0].person.as_ref().unwrap().position;
        let y = &mut Session::default().yard;
        y.f[0].p = pos;
        for (form, distance) in [
            (Stick, 1.),
            (Plank, 2.),
            (Stick, 2.25),
            (Log, 1.),
            (Stick, 2.26),
        ] {
            m.debris
                .push(Debris::new(pos + Vec3::X * distance, 0., form));
        }
        refresh_loot(y, m, 0);
        assert_eq!(y.nearby.len(), 3);
        assert_eq!(y.nearby[0].count, 2);
        assert_eq!(y.slot_item(inventory::LOOT_START), Some(inventory::STICK));
        m.objects[0].person.as_mut().unwrap().position = pos - Vec3::X * 4.;
        assert!(claim_loot(y, m, 0, 0, None, false).is_none());
        m.objects[0].person.as_mut().unwrap().position = pos;
        for slot in 12..15 {
            claim_loot(y, m, 0, 0, Some(slot), false).unwrap();
        }
        refresh_loot(y, m, 0);
        assert!(y.nearby.is_empty());
        assert_eq!(m.debris.len(), 1);
        assert_eq!(y.f[0].wood, [1, 1, 2]);
        assert_eq!(y.f[0].bag[12], Some(inventory::STICK));
        assert_eq!(y.f[0].bag[13], Some(inventory::PLANK));
        assert_eq!(y.f[0].bag[14], Some(inventory::LOG));
    }

    #[test]
    fn axe_splits_one_inventory_drop_at_a_time() {
        let mut t = yard();
        t.map.colony.fauna.animals.clear();
        let at = Vec3::new(1.5, 0., 0.5);
        t.map.drops.push(crate::town_pack::Drop {
            at: at.to_array(),
            embedded: None,
            loot: inventory::Loot {
                fish: None,
                item: inventory::LOG, qty: 2, wear: 0, origin: 0, pack: None,
            },
        });
        let ray = Ray3d::new(at + Vec3::Y, Dir3::NEG_Y);
        assert!(impact(&mut t, ray, 2., 11, 1.).is_none());
        assert!(impact(&mut t, ray, 0.2, 0, 1.).is_none());
        assert_eq!(impact(&mut t, ray, 2., 0, 1.).unwrap().1, "Split log");
        t.map = serde_json::from_str(&serde_json::to_string(&t.map).unwrap()).unwrap();
        assert_eq!(t.map.drops[0].loot.qty, 1);
        assert_eq!(t.map.debris.len(), 6);
        impact(&mut t, ray, 2., 0, 1.).unwrap();
        assert!(t.map.drops.is_empty());
        assert!(impact(&mut t, ray, 2., 0, 1.).is_none());
        for (form, expected) in [(Plank, 8), (Stick, 4)] {
            assert_eq!(t.map.debris.iter().filter(|d| d.form == form).count(), expected);
        }
    }

    #[test]
    fn axe_harvest_individual_wood_and_save() {
        let mut t = yard();
        let mut f=town_health::fighter(&t.map.objects[0]);
        f.wear(31);
        f.take_slot(0).unwrap();
        t.map.objects[0].person.as_mut().unwrap().equipment.sync(&f);
        t.map.colony.fauna.animals.clear();
        t.map.objects.push(Object::at("Bush", 1, 0, 0));
        let at = base(&t.map, &t.map.objects[1]);
        let ray = Ray3d::new(at + Vec3::Y, Dir3::NEG_Y);
        assert!(impact(&mut t, ray, 2., 11, 1.).is_none());
        impact(&mut t, ray, 2., 0, 1.).unwrap();
        assert_eq!(advance(&mut t.map, 0.01), vec![1]);
        t.map.objects.remove(1);
        assert_eq!(t.map.debris.len(), 2);
        assert!(t.map.debris.iter().all(|d| d.form == Stick));
        for kind in ["Tree", "Maple", "Fir", "Pine"] {
            t.map.objects.push(Object::at(kind, 1, 0, 0));
            for _ in 0..3 {
                impact(&mut t, ray, 2., 0, 1.).unwrap();
            }
            assert_eq!(advance(&mut t.map, 1.), vec![1]);
            t.map.objects.remove(1);
            let log = t.map.debris.last().unwrap().position();
            impact(&mut t, Ray3d::new(log + Vec3::Y, Dir3::NEG_Y), 2., 0, 1.).unwrap();
        }
        t.map = serde_json::from_str(&serde_json::to_string(&t.map).unwrap()).unwrap();
        let mut total=[0;3];
        for _ in 0..t.map.debris.len() {
            let before=t.map.debris.len();
            let action = actions(&t.map, Loose(0), 0)[0];
            take(&mut t.map, Loose(0), 0, action);
            assert_eq!(t.map.debris.len()+1,before);
            let mut f=town_health::fighter(&t.map.objects[0]);
            assert!(f.pocket_weight()<=crate::carry::POCKET_KG);
            for (k,n) in f.wood.into_iter().enumerate(){
                total[k]+=n;
                if n>0 {f.use_wood(inventory::LOG+k,n).unwrap();}
            }
            t.map.objects[0].person.as_mut().unwrap().equipment.sync(&f);
        }
        assert_eq!(total, [4, 16, 10]);
    }

    #[test]
    fn character_hits_refresh_flash_and_health_timer() {
        let mut o=Object::at("Villager",0,0,0);
        let b=town_health::Bone{key:town_health::key(&o),part:0};
        assert!(town_health::melee_hit(&mut o,b,Vec3::ZERO,20.));
        let s=o.harvest.as_mut().unwrap();
        assert_eq!((s.flash,s.bar_time),(0.18,4.));
        s.flash=0.;
        s.bar_time=0.3;
        assert!(town_health::strike(&mut o,b,Vec3::ZERO,Vec3::Z,1.,0.2));
        let s=o.harvest.as_ref().unwrap();
        assert_eq!((s.flash,s.bar_time),(0.18,4.));
        assert_eq!(o.hp(),47);
    }
    #[test]
    fn hunger_containers_break_in_four_or_five_hits_and_spill_once() {
        for (weapon, strikes) in [(inventory::AXE, 4), (inventory::KNIFE, 5)] {
            let mut t = Town { map: Map::blank(48), ..default() };
            let mut chest = Object::at("Chest", 0, 0, 0);
            crate::town_storage::seed_room("Bedroom", &mut chest);
            t.map.objects.push(chest);
            let address = (IVec2::ZERO, 0, 0);
            let expected = crate::town_storage::contents(&t.map, 0);
            assert!(!expected.is_empty());
            for hit in 1..strikes {
                assert_eq!(hit_container(&mut t, address, weapon).unwrap().1, None);
                let state = t.map.objects[0].harvest.as_ref().unwrap();
                assert_eq!(state.container_bar(), Some((CONTAINER_HP - hit * container_damage(weapon), 1.)));
                assert!(t.map.drops.is_empty());
            }
            assert_eq!(hit_container(&mut t, address, weapon).unwrap().1, Some(0));
            assert!(t.map.objects.is_empty());
            assert!(hit_container(&mut t, address, weapon).is_none());
            let loot: Vec<_> = t.map.drops.into_iter().map(|d| d.loot).collect();
            assert_eq!(loot, expected.into_iter().map(|(_, loot)| loot).collect::<Vec<_>>());
        }
    }
    #[test]
    fn tree_bar_tracks_real_hits_refreshes_fades_and_stops_on_fall() {
        let mut t = Town {
            map: Map::blank(48),
            ..default()
        };
        t.map.objects.push(Object::at("Pine", 0, 0, 0));
        let point = base(&t.map, &t.map.objects[0]) + Vec3::Y;
        let ray = Ray3d::new(point - Vec3::X, Dir3::X);
        assert!(impact(&mut t, ray, 2., 11, 1.).is_none());
        assert!(impact(&mut t, ray, 2., inventory::STAFF, 1.).is_none());
        assert!(t.map.objects[0].harvest.is_none());
        impact(&mut t, ray, 2., 0, 1.).unwrap();
        let s = t.map.objects[0].harvest.as_mut().unwrap();
        assert_eq!(s.tree_bar(), Some((2, 1.)));
        s.bar_time -= 30.;
        assert_eq!(s.tree_bar(), Some((2, 1.)));
        s.bar_time -= BAR_FADE / 2.;
        assert_eq!(s.tree_bar(), Some((2, 0.5)));
        impact(&mut t, ray, 2., 0, 1.).unwrap();
        let s = t.map.objects[0].harvest.as_mut().unwrap();
        assert_eq!(s.tree_bar(), Some((1, 1.)));
        let saved: State = serde_json::from_str(&serde_json::to_string(s).unwrap()).unwrap();
        assert_eq!(saved.cuts, 2);
        assert_eq!(saved.tree_bar(), None);
        s.bar_time = 0.;
        assert_eq!(s.tree_bar(), None);
        impact(&mut t, ray, 2., 0, 1.).unwrap();
        assert_eq!(t.map.objects[0].harvest.as_ref().unwrap().tree_bar(), None);
    }

    #[test]
    fn shot_respects_cover_and_partially_looted_deer_decays_across_save() {
        let mut t = yard();
        let mut f=town_health::fighter(&t.map.objects[0]);
        f.wear(31);
        f.take_slot(0).unwrap();
        t.map.objects[0].person.as_mut().unwrap().equipment.sync(&f);
        let f = &mut t.map.colony.fauna;
        f.animals.retain(|a| a.kind == Kind::Deer);
        f.animals.truncate(1);
        f.animals[0].position = Vec3::ZERO;
        let ray = Ray3d::new(vec3(-1.3, 0.82, 0.), Dir3::X);
        assert!(impact(&mut t, ray, 0.5, 1, 1.).is_none());
        impact(&mut t, ray, 2., 1, 1.).unwrap();
        assert!(t.map.colony.fauna.animals[0].flash > 0.);
        impact(&mut t, ray, 2., 11, 1.).unwrap();
        assert!(t.map.colony.fauna.animals.is_empty());
        t.map.debris[0].meat = 6; // Previously looted save
        advance(&mut t.map, DAY);
        t.map = serde_json::from_str(&serde_json::to_string(&t.map).unwrap()).unwrap();
        assert_eq!(t.map.debris[0].meat, 6);
        let mut full = t.map.clone();
        take(&mut full, Loose(0), 0, "Pick up deer");
        assert!(full.debris.is_empty());
        assert_eq!(full.objects[0].person.as_ref().unwrap().equipment.food[1],0);
        advance(&mut t.map, DAY);
        assert_eq!(t.map.debris[0].form, Bones);
        let ray = Ray3d::new(Vec3::Y, Dir3::NEG_Y);
        assert!(impact(&mut t, ray, 2., 11, 1.).is_none());
        impact(&mut t, ray, 2., 0, 1.).unwrap();
        let mut copy = t.map.clone();
        let y = &mut crate::town_pack::Session::default().yard;
        y.f[0].p = copy.objects[0].person.as_ref().unwrap().position;
        crate::town_pack::refresh_loot(y, &copy, 0);
        assert_eq!(y.nearby[0].count, 3);
        crate::town_pack::claim_loot(y, &mut copy, 0, 0, None, false).unwrap();
        assert_eq!(y.f[0].bones, 3);
        assert!(copy.debris.is_empty());
        take(&mut t.map, Loose(0), 0, "Take bone pieces");
        let mut f = town_health::fighter(&t.map.objects[0]);
        let s = &mut t.map.objects[0].person.as_mut().unwrap().supplies;
        assert!(!craft(&mut f, s));
        f.store(inventory::STICK, 1, None, 0).unwrap();
        let ammo = f.arrows;
        assert!(craft(&mut f, s));
        assert_eq!((f.wood[2], f.bones, s.bones, f.arrows), (0, 2, 0, ammo + 3));
    }
}
