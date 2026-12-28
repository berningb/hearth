//! Order-independent survival recipes. Hand crafting fetches missing materials before timed work.
use super::*;
use crate::care::BANDAGE;
use crate::inventory::*;
use town::{Map, Object};
#[path = "book/ui.rs"]
pub(crate) mod ui;
#[path = "book/kitchen.rs"]
pub(crate) mod kitchen;
#[path = "book/overhead.rs"]
pub(crate) mod overhead;
#[path = "book/gathering.rs"]
mod gathering;
#[path = "book/queue.rs"]
mod queue;
pub(crate) use queue::SavedBook;
#[cfg(test)]
#[path = "book/catalog_tests.rs"]
mod catalog_tests;

const MATERIAL_ROWS: usize = 4;
const CATEGORIES: &[&str] = &[
    "All",
    "Essentials",
    "Equipment",
    "Packs",
    "Furniture",
    "Outdoors",
];
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Output {
    Item(usize, u16),
    Prop(&'static str),
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Station {
    Hand,
    Table,
    Mill,
    Bake,
    Woodcraft,
    Spin,
    Tan,
    Saw,
    Butcher,
    Well,
}
impl Station {
    fn label(self) -> &'static str {
        match self {
            Self::Hand => "By hand",
            Self::Well => "Well",
            Self::Table => "Crafting table",
            Self::Mill => "Grain Grinder",
            Self::Woodcraft => "Crafting Bench",
            Self::Spin => "Spinner",
            Self::Tan => "Tanning Rack",
            Self::Butcher => "Butcher Table",
            Self::Saw => "Sawbench",
            Self::Bake => "Stove, Fireplace or Firepit",
        }
    }
    fn missing(self) -> &'static str {
        match self {
            Self::Hand => "",
            Self::Well => "Move closer to a well",
            Self::Table => "Move closer to a table",
            Self::Mill => "Move closer to a grain grinder",
            Self::Woodcraft => "Move closer to a crafting bench",
            Self::Spin => "Move closer to a spinner",
            Self::Tan => "Move closer to a tanning rack",
            Self::Butcher => "Move closer to a butcher table",
            Self::Saw => "Move closer to a sawbench",
            Self::Bake => "Move closer to a stove, fireplace or firepit",
        }
    }
    fn at(o: &Object) -> Option<Self> {
        Self::for_kind(&o.kind)
    }
    fn for_kind(kind: &str) -> Option<Self> {
        match kind {
            "Well" => Some(Self::Well),
            "Grain Grinder" => Some(Self::Mill),
            "Crafting Bench" => Some(Self::Woodcraft),
            "Spinner" => Some(Self::Spin),
            "Tanning Rack" => Some(Self::Tan),
            "Butcher Table" => Some(Self::Butcher),
            "Sawbench" => Some(Self::Saw),
            "Stove" | "Fireplace" | "Firepit" => Some(Self::Bake),
            k if crate::capabilities::has(k, "craft_at_table") => Some(Self::Table),
            _ => None,
        }
    }
}

pub(crate) fn production_station(kind: &str) -> bool {
    Station::for_kind(kind).is_some()
}

#[derive(Clone, Copy, Default)]
struct Stations(u16);
impl Stations {
    fn has(self, station: Station) -> bool {
        station == Station::Hand || self.0 & (1 << station as u8) != 0
    }
    fn add(&mut self, station: Station) {
        self.0 |= 1 << station as u8;
    }
}
#[derive(Clone)]
struct Recipe {
    category: usize,
    out: Output,
    inputs: &'static [(usize, u16)],
    station: Station,
}
impl Recipe {
    fn reinforces(&self)->bool{
        matches!(self.out,Item(id,1) if self.station==Station::Woodcraft && items::tool(id) && self.inputs.first()==Some(&(id,1)))
    }
    pub(crate) fn retained(&self)->Option<usize>{
        if self.station==Station::Butcher{return Some(KNIFE);}
        match self.out {
            Item(id,_) if items::armor_slot(id).is_some()=>Some(NEEDLE),
            Item(PLANK,_) if self.station==Station::Hand && self.inputs.iter().any(|x|x.0==LOG)=>Some(AXE),
            Item(DIGGING_STICK,_)=>Some(KNIFE),
            _=>None,
        }
    }
    fn seconds(&self)->f32 {if self.placed(){3.}else if self.station != Station::Hand {2.}else{1.25}}
    fn section(&self)->usize {
        match self.out {
            Item(0|ROD|TORCH|HAMMER..=BASKET,_)=>2,
            Item(1|SWORD|ARROWS|KNIFE|SPEAR,_)=>3,
            Item(id,_) if items::armor_slot(id).is_some()=>5,
            Item(MEAT|RATION|CUP|BAIT|FLOUR|BREAD|COOKED_MEAT,_)=>6,
            Item(PLANK|STICK|CLOTH|LEATHER|STRING|BONE_DUST,_)=>7,
            Item(BANDAGE,_)=>8,
            Prop(_)=>9,
            _=>4,
        }
    }
    fn name(&self) -> &'static str {
        match self.out {
            Output::Item(i, _) => items::NAMES[i],
            Output::Prop(s) => s,
        }
    }
    fn offcuts(&self) -> u16 {
        match (self.out, self.station) {
            (Item(PLANK, _), Station::Saw) => 4,
            (Item(PLANK, _), Station::Hand) => 2,
            _ => 0,
        }
    }
    fn title(&self) -> String {
        if self.reinforces(){return format!("Reinforce {}",self.name());}
        if self.station == Station::Butcher {
            return format!("Butcher {}", items::NAMES[self.inputs[0].0]);
        }
        match self.out {
            Output::Item(PLANK, n) => format!("{n} Planks + {} Sticks", self.offcuts()),
            Output::Item(STICK, n) => format!("{n} Sticks"),
            Output::Item(LEATHER, 1) => "Tan hide into leather".into(),
            Output::Item(7, _) => "Chest armor".into(),
            Output::Item(_, n) if n > 1 => format!("{} ×{}", self.name(), n),
            Output::Prop("Chest") => "Storage chest".into(),
            Prop(key) => crate::town_ui::card_name(key).into(),
            Item(CUP, _) if self.station == Station::Well => "Fill cup".into(),
            _ => self.name().into(),
        }
    }
    fn cost(&self) -> String {
        let mut cost=self.inputs
            .iter()
            .map(|&(i, n)| format!("{n} {}", items::NAMES[i]))
            .collect::<Vec<_>>()
            .join(" + ");
        if let Some(tool)=self.retained(){
            let name=if tool==AXE{"Axe or saw"}else{items::NAMES[tool]};
            cost.push_str(&format!(" + {name} (tool)"));
        }
        cost
    }
    fn placed(&self) -> bool {
        matches!(self.out, Output::Prop(_))
    }
}
macro_rules! recipe {
 (2,$out:expr,bench,$($i:expr=>$n:expr),+) => {Recipe{category:2,out:$out,station:Station::Woodcraft,inputs:&[$(($i,$n)),+]}};
 ($cat:expr,$out:expr,$table:expr,$($i:expr=>$n:expr),+) => {Recipe{category:$cat,out:$out,station:if $table { Station::Table } else { Station::Hand },inputs:&[$(($i,$n)),+]}}
}
use Output::{Item, Prop};

pub(crate) fn masonry_cost(kind: &str) -> Option<&'static [(usize, u16)]> {
    match kind {
        "Floor" => Some(&[(ROCK, 1)]),
        "Wall" => Some(&[(ROCK, 2)]),
        _ => None,
    }
}

// Watch reserves the entire masonry phase in rock when placing its blueprints.
// The payment survives saves and identifies the recipe even after a brush is staged.
pub(crate) fn build_cost(kind: &str, paid: &[(usize, u16)]) -> Option<&'static [(usize, u16)]> {
    // Preserve partly paid plank benches from earlier settlements.
    if kind == "Crafting Bench" && paid.iter().any(|&(id, n)| id == PLANK && n > 0) {
        return Some(&[(PLANK, 4), (STICK, 2)]);
    }
    if paid.iter().any(|&(id, n)| id == ROCK && n > 0)
        && let Some(cost) = masonry_cost(kind)
    {
        return Some(cost);
    }
    construction_cost(kind)
}

pub(crate) fn construction_cost(kind: &str) -> Option<&'static [(usize, u16)]> {
    RECIPES.iter().find_map(|recipe| match recipe.out {
        Prop(name) if name == kind => Some(recipe.inputs),
        _ => None,
    }).or_else(|| {
        // Structural tools and library variants are built directly on the map.
        let cost: &'static [(usize, u16)] = match kind {
            "Wall" | "Floor" | "Opening" => &[(PLANK, 2)],
            "Balcony" => &[(PLANK, 2), (STICK, 4)],
            "Railing" => &[(STICK, 2)],
            "Prison Bars" => &[(PLANK, 2), (ROCK, 2)],
            "Door" => &[(PLANK, 3), (STICK, 1)],
            "Window" | "Casement" => &[(PLANK, 1), (STICK, 2)],
            "Curtains" => &[(CLOTH, 2)],
            "Stairs" => &[(PLANK, 5)],
            "Keep" => &[(ROCK, 24), (PLANK, 12)],
            "Plant" => &[(ROCK, 1), (STICK, 1)],
            "Outhouse" => &[(PLANK, 6), (STICK, 2)],
            _ if kind.starts_with("Workshop/") => {
                if let Some(owner) = crate::capabilities::alias_of(kind)
                    && !owner.starts_with("Workshop/")
                    && let Some(inputs) = construction_cost(owner)
                {
                    return Some(inputs);
                }
                let name = crate::town_ui::card_name(kind);
                if !name.starts_with("Workshop/") && let Some(inputs) = construction_cost(name) {
                    return Some(inputs);
                }
                match crate::town_ui::categories::category(kind) {
                    "Carts" => &[(PLANK, 6), (STICK, 4)],
                    "Lighting" => &[(STICK, 2), (FAT, 1)],
                    "Storage" | "Containers" | "Furniture" => &[(PLANK, 4), (STICK, 2)],
                    "Decor" => &[(STICK, 2)],
                    "Kitchen" => &[(ROCK, 3), (PLANK, 1)],
                    _ => &[(PLANK, 2)],
                }
            }
            _ => return None,
        };
        Some(cost)
    })
}
macro_rules! butcher {
    ($id:ident) => {
        Recipe { category: 1, out: Item(MEAT, crate::town_harvest::butcher_meat($id)),
            station: Station::Butcher, inputs: &[($id, 1)] }
    }
}
static RECIPES: &[Recipe] = &[
    recipe!(1,Item(PLANK,PLANKS_PER_LOG),false,LOG=>1),
    recipe!(1,Item(STRING,1),false,LEAF=>3),
    recipe!(1,Item(WHEAT_SEED,2),false,GRAIN=>1),
    recipe!(1,Item(BANDAGE,2),false,CLOTH=>1),
    recipe!(1,Item(MEDICINE,1),false,HERB=>2),
    recipe!(1,Item(MEDKIT,1),true,MEDICINE=>2,CLOTH=>1),
    recipe!(1,Item(ARROWS,3),false,STICK=>1,BONE=>1),
    recipe!(1,Item(ARROWS,3),false,STICK=>1,ROCK=>1),
    recipe!(1,Item(ARROWS,3),false,STICK=>1,FEATHERS=>1),
    recipe!(1,Item(TORCH,1),false,STICK=>1,CLOTH=>1),
    recipe!(1,Item(TORCH,1),false,STICK=>1,FAT=>1),
    recipe!(1,Item(CLOTH,1),false,STRING=>3),
    Recipe { category: 1, out: Item(LEATHER, 1), station: Station::Tan, inputs: &[(HIDE, 1)] },
    recipe!(1,Item(CUP,1),false,SHELL=>1),
    recipe!(1,Item(BAIT,5),false,GRAIN=>1),
    recipe!(1,Item(RATION,1),false,MEAT=>1),
    recipe!(1,Item(RATION,1),false,APPLE=>1),
    recipe!(1,Item(RATION,1),false,BERRIES=>1),
    Recipe { category: 1, out: Item(STRING, 2), station: Station::Spin, inputs: &[(COTTON, 1)] },
    Recipe { category: 2, out: Item(ROD, 1), station: Station::Woodcraft, inputs: &[(STICK, 2), (STRING, 1)] },
    recipe!(2,Item(AXE,1),bench,ROCK=>2,STICK=>1),
    Recipe { category: 2, out: Item(1, 1), station: Station::Woodcraft, inputs: &[(STICK, 3), (STRING, 1)] },
    recipe!(2,Item(KNIFE,1),bench,ROCK=>1,STICK=>1),
    recipe!(2,Item(HAMMER,1),false,ROCK=>1,STICK=>1,STRING=>1),
    recipe!(2,Item(PICKAXE,1),bench,ROCK=>3,STICK=>2,STRING=>1),
    recipe!(2,Item(HOE,1),bench,ROCK=>1,STICK=>2,STRING=>1),
    recipe!(2,Item(DIGGING_STICK,1),bench,STICK=>1),
    recipe!(2,Item(SHOVEL,1),bench,ROCK=>1,STICK=>2,STRING=>1),
    recipe!(2,Item(SICKLE,1),bench,ROCK=>1,STICK=>1,STRING=>1),
    recipe!(2,Item(SAW,1),bench,ROCK=>1,STICK=>1,STRING=>1),
    recipe!(2,Item(NEEDLE,1),bench,BONE=>1,ROCK=>1),
    recipe!(2,Item(BASKET,1),bench,STICK=>8,STRING=>3),
    recipe!(2,Item(PEG_LEG,1),false,STICK=>2,CLOTH=>1),
    recipe!(2,Item(HOOK,1),false,BONE=>1,STRING=>1),
    recipe!(2,Item(WOOD_ARM,1),true,STICK=>3,STRING=>2),
    recipe!(2,Item(WOOD_LEG,1),false,STICK=>2,STRING=>1),
    recipe!(2,Item(PROSTHETIC,1),true,WOOD_ARM=>1,WOOD_LEG=>1,LEATHER=>2,CLOTH=>2),
    recipe!(2,Item(SPEAR,1),bench,ROCK=>1,STICK=>3,STRING=>1),
    recipe!(2,Item(SWORD,1),bench,ROCK=>3,STICK=>1,CLOTH=>1),
    recipe!(2,Item(6,1),true,LEATHER=>1,BONE=>2),
    recipe!(2,Item(7,1),true,LEATHER=>3,BONE=>3,CLOTH=>1),
    recipe!(2,Item(8,1),true,LEATHER=>2,BONE=>2),
    recipe!(2,Item(9,1),true,LEATHER=>2,CLOTH=>1),
    recipe!(2,Item(10,1),true,LEATHER=>1,CLOTH=>1),
    recipe!(2,Item(CASE,1),true,PLANK=>5),
    recipe!(2,Item(RING,1),true,ROCK=>1,FAT=>1),
    recipe!(3,Item(WAIST,1),false,CLOTH=>1),
    recipe!(3,Item(BACKPACK,1),true,CLOTH=>3,LEATHER=>1),
    recipe!(3,Item(SCOUT,1),false,CLOTH=>1,STICK=>1),
    recipe!(3,Item(TRAIL,1),false,CLOTH=>1,STICK=>2),
    recipe!(3,Item(RANGER,1),false,STICK=>1,CLOTH=>1),
    recipe!(3,Item(PORTER,1),false,STICK=>1,CLOTH=>2),
    recipe!(3,Item(BEDROLL,1),false,BONE=>1,CLOTH=>1),
    recipe!(3,Item(CANTEEN,1),false,ROCK=>1,CLOTH=>1),
    recipe!(2,Item(SADDLE,1),false,LEATHER=>1),
    recipe!(4,Prop("Table"),false,PLANK=>2,STICK=>2),
    recipe!(4,Prop("Crafting Bench"),false,STICK=>6,ROCK=>2),
    recipe!(4,Prop("Spinner"),false,PLANK=>2,STICK=>3),
    recipe!(4,Prop("Crate"),true,PLANK=>8),
    recipe!(4,Prop("Chair"),true,PLANK=>2,STICK=>2),
    recipe!(4,Prop("Bench"),true,PLANK=>3,STICK=>2),
    recipe!(4,Prop("Chest"),true,PLANK=>6,ROCK=>1),
    recipe!(4,Prop("Bed"),true,PLANK=>4,CLOTH=>3),
    recipe!(4,Prop("Desk"),true,PLANK=>5,STICK=>2),
    recipe!(4,Prop("Shelf"),true,PLANK=>4,STICK=>2),
    recipe!(4,Prop("Cabinet"),true,PLANK=>7,STICK=>2),
    recipe!(4,Prop("Closet"),true,PLANK=>8,STICK=>3),
    recipe!(4,Prop("Sofa"),true,PLANK=>4,CLOTH=>4),
    recipe!(4,Prop("Counter"),true,PLANK=>5),
    recipe!(4,Prop("Stove"),true,ROCK=>8,STICK=>2),
    recipe!(4,Prop("Grain Grinder"),true,ROCK=>4,PLANK=>2),
    recipe!(4,Prop("Fireplace"),true,ROCK=>6,STICK=>2),
    recipe!(5,Prop("Firepit"),false,ROCK=>5,STICK=>2),
    recipe!(4,Prop("Rug"),true,CLOTH=>3),
    recipe!(4,Prop("Bowl"),true,PLANK=>1),
    recipe!(4,Prop("Mug"),true,PLANK=>1,STICK=>1),
    recipe!(4,Prop("Vase"),true,ROCK=>2),
    recipe!(4,Prop("Lamp"),true,STICK=>2,FAT=>1),
    recipe!(4,Prop("Lantern"),true,STICK=>2,FAT=>1,ROCK=>1),
    recipe!(5,Prop("Fence"),false,STICK=>4),
    recipe!(5,Prop("Fence Gate"),false,STICK=>4),
    recipe!(5,Prop("Stakes"),false,STICK=>3),
    recipe!(5,Prop("Palisade"),false,LOG=>3),
    recipe!(5,Prop("Gate"),true,PLANK=>6,STICK=>2),
    recipe!(5,Prop("Ladder"),false,STICK=>6),
    recipe!(5,Prop("Well"),true,ROCK=>10,PLANK=>4),
    recipe!(1,Item(RATION,1),false,BLUEBERRIES=>1),
    recipe!(1,Item(RATION,1),false,BLACKBERRIES=>1),
    Recipe { category: 1, out: Item(FLOUR, 1), station: Station::Mill, inputs: &[(GRAIN, 2)] },
    Recipe { category: 1, out: Item(BREAD, 2), station: Station::Bake, inputs: &[(FLOUR, 1), (STICK, 1)] },
    Recipe { category: 1, out: Item(COOKED_MEAT, 1), station: Station::Bake, inputs: &[(MEAT, 1)] },
    Recipe { category: 1, out: Item(CLOTH, 1), station: Station::Spin, inputs: &[(STRING, 2)] },
    recipe!(4,Prop("Sawbench"),false,LOG=>2,ROCK=>2),
    Recipe { category: 1, out: Item(PLANK, PLANKS_PER_LOG), station: Station::Saw, inputs: &[(LOG, 1)] },
    Recipe { category: 1, out: Item(STICK, 8), station: Station::Saw, inputs: &[(PLANK, 1)] },
    recipe!(4,Prop("Butcher Table"),false,PLANK=>3,ROCK=>2),
    butcher!(WOLF), butcher!(BEAR), butcher!(TURKEY), butcher!(DEER), butcher!(HORSE), butcher!(CHICKEN), butcher!(HARE),
    butcher!(FROG), butcher!(FISH), butcher!(PERCH), butcher!(KOI), butcher!(TURTLE),
    Recipe { category: 1, out: Item(BONE_DUST, 1), station: Station::Mill, inputs: &[(BONE, 1)] },
    recipe!(4,Prop("Hospital bed"),true,PLANK=>6,CLOTH=>3,STICK=>2),
    recipe!(1,Item(BAIT,8),false,BONE_DUST=>1,FAT=>1),
    recipe!(4,Prop("Bird feeder"),false,PLANK=>2,STICK=>2),
    recipe!(4,Prop("Scarecrow"),false,STICK=>3,CLOTH=>2),
    recipe!(4,Prop("Seed basket"),false,STICK=>3,STRING=>1),
    recipe!(4,Prop("Tanning Rack"),false,PLANK=>2,STICK=>4),
    recipe!(2,Item(AXE,1),bench,AXE=>1,LEATHER=>1,STRING=>1),
    recipe!(2,Item(KNIFE,1),bench,KNIFE=>1,LEATHER=>1,STRING=>1),
    recipe!(2,Item(SPEAR,1),bench,SPEAR=>1,LEATHER=>1,STRING=>1),
    recipe!(2,Item(HAMMER,1),bench,HAMMER=>1,LEATHER=>1,STRING=>1),
    recipe!(2,Item(PICKAXE,1),bench,PICKAXE=>1,LEATHER=>1,STRING=>1),
    recipe!(2,Item(HOE,1),bench,HOE=>1,LEATHER=>1,STRING=>1),
    recipe!(2,Item(DIGGING_STICK,1),bench,DIGGING_STICK=>1,LEATHER=>1,STRING=>1),
    recipe!(2,Item(SHOVEL,1),bench,SHOVEL=>1,LEATHER=>1,STRING=>1),
    recipe!(2,Item(SICKLE,1),bench,SICKLE=>1,LEATHER=>1,STRING=>1),
    recipe!(2,Item(SAW,1),bench,SAW=>1,LEATHER=>1,STRING=>1),
    recipe!(2,Item(NEEDLE,1),bench,NEEDLE=>1,LEATHER=>1,STRING=>1),
    recipe!(2,Item(BASKET,1),bench,BASKET=>1,LEATHER=>1,STRING=>1),
    recipe!(4,Prop("Stool"),true,PLANK=>2,STICK=>1),
    recipe!(4,Prop("Crib"),true,PLANK=>4,CLOTH=>2),
    recipe!(4,Prop("Bathtub"),true,PLANK=>5,ROCK=>4),
    recipe!(4,Prop("Feeding trough"),true,PLANK=>4),
    recipe!(4,Prop("Water trough"),true,PLANK=>4,ROCK=>2),
    recipe!(4,Prop("Weapon rack"),true,PLANK=>4,STICK=>4),
    recipe!(4,Prop("Armor stand"),true,PLANK=>3,STICK=>3),
    recipe!(4,Prop("Forge"),true,ROCK=>8,STICK=>2),
    recipe!(4,Prop("Anvil"),true,ROCK=>12),
    recipe!(4,Prop("Fermentation barrel"),true,PLANK=>6,STICK=>2),
    recipe!(4,Prop("Medicine cabinet"),true,PLANK=>5,STICK=>2),
    recipe!(4,Prop("Herbalist table"),true,PLANK=>4,STICK=>2),
    recipe!(4,Prop("Training dummy"),true,PLANK=>3,CLOTH=>2,STICK=>3),
    recipe!(4,Prop("Altar"),true,PLANK=>4,ROCK=>4),
    recipe!(4,Prop("Instrument"),true,PLANK=>3,STICK=>3,STRING=>2),
    recipe!(4,Prop("Throne"),true,PLANK=>8,CLOTH=>3),
    recipe!(4,Prop("Banner"),true,CLOTH=>3,STICK=>2),
    recipe!(4,Prop("Artwork"),true,PLANK=>2,CLOTH=>1),
    recipe!(4,Prop("Games table"),true,PLANK=>4,STICK=>2),
    recipe!(4,Prop("Bar counter"),true,PLANK=>6),
    recipe!(4,Prop("Stonecutting bench"),true,PLANK=>4,ROCK=>6),
    recipe!(4,Prop("Fine workbench"),true,PLANK=>6,STICK=>3),
    recipe!(4,Prop("Water barrel"),true,PLANK=>5,STICK=>2),
    recipe!(4,Prop("Large table"),true,PLANK=>5,STICK=>3),
    recipe!(4,Prop("Locked chest"),true,PLANK=>6,ROCK=>2),
    recipe!(4,Prop("Animal bed"),true,PLANK=>3,CLOTH=>2),
    recipe!(4,Prop("Nesting box"),true,PLANK=>3,STICK=>1),
    recipe!(5,Prop("Door bar"),true,PLANK=>2,ROCK=>2),
    recipe!(2,Item(items::LEATHER_VEST,1),true,LEATHER=>2,STRING=>1),
    recipe!(2,Item(items::LINEN_SHIRT,1),true,CLOTH=>2,STRING=>1),
    // Keep new placed recipes at the end. Saved orders refer to recipe indices.
    recipe!(4,Prop("Water Bucket"),true,PLANK=>2,STICK=>1),
];

pub(crate) fn garment_cost(item:usize)->Option<&'static [(usize,u16)]>{
    RECIPES.iter().find(|r|r.out==Item(item,1) && r.retained()==Some(NEEDLE)).map(|r|r.inputs)
}
pub(crate) fn camp_recipe(item: usize) -> Option<(&'static [(usize,u16)],u16,bool)> {
    RECIPES.iter().find_map(|r| match r.out {
        Item(id,n) if id == item && !r.reinforces() && matches!(r.station, Station::Hand | Station::Woodcraft)
            => Some((r.inputs, n, r.station == Station::Woodcraft)),
        _=>None,
    })
}

pub(crate) fn prop_craft_cost(key: &str) -> Option<String> {
    construction_cost(key).map(|inputs| inputs.iter()
        .map(|&(id, n)| format!("{n} {}", items::NAMES[id]))
        .collect::<Vec<_>>().join(" + "))
}

#[derive(Default)]
pub(crate) struct Book {
    arena: Option<std::sync::Arc<[Recipe]>>,
    production: Option<(usize, &'static str, IVec2)>,
    pub(crate) open: bool,
    selected: usize,
    category: usize,
    filter: usize,
    sort: u8,
    pinned: Vec<usize>,
    source: Filter,
    page: usize,
    query: String,
    typing: bool,
    qty: u16,
    message: String,
    supplies: gathering::Access,
    orders: crate::timed_action::Actions<CraftOrder>,
    paused: bool,
    cursor: usize,
    handoff: bool,
}

// Indexed furniture and carts can move or be renumbered while waiting.
fn source_anchor(m: &Map, source: Filter, from: Vec3) -> Option<Vec3> {
    town_storage::access(m, source.place()?, from)
}

struct CraftOrder {
    held: bool,
    walk: Option<gathering::Trip>,
    gathered: bool,
    anchor: Option<Vec3>,
    recipe: usize,
    qty: u16,
    source: Filter,
    site: Option<Object>,
    start: Vec3,
    hp: i32,
}

impl Book {
    fn recipes(&self) -> &[Recipe] {
        self.arena.as_deref().unwrap_or(RECIPES)
    }

    fn arena_catalog(&mut self) {
        if self.arena.is_some() { return; }
        // Keep recipe indices stable for queued work and favorites until inventory closes.
        let mut recipes = RECIPES.to_vec();
        for key in crate::settlement_ui::survival_pieces() {
            if recipes.iter().any(|r| r.out == Prop(key)) { continue; }
            if let Some(inputs) = construction_cost(key) {
                recipes.push(Recipe { category: 4, out: Prop(key), inputs, station: Station::Hand });
            }
        }
        recipes.push(Recipe { category: 1, out: Item(CUP, 1), inputs: &[(CUP, 1)], station: Station::Well });
        self.arena = Some(recipes.into());
    }

    /// Open the hand crafting list for the selected villager in overhead view.
    pub(super) fn open_crafting(&mut self) {
        self.arena_catalog();
        self.production = None;
        self.open = true;
        self.qty = 1;
        self.source = Filter::All;
        self.category = 0;
        self.page = 0;
        self.query.clear();
        self.filter = 0;
        self.message.clear();
    }

    pub(super) fn open_production(&mut self, i: usize, o: &Object) {
        self.arena_catalog();
        self.production = Some((i, crate::vault::intern(&o.kind), o.pos()));
        self.open = true;
        self.qty = 1;
        self.source = Filter::All;
        self.category = 0;
        self.page = 0;
        self.query.clear();
        self.filter = 0;
        self.message.clear();
    }

    fn includes(&self, r: &Recipe) -> bool {
        if let Some((_, key, _)) = self.production {
            let station = Station::for_kind(key);
            return !r.placed() && (station == Some(r.station)
                || station == Some(Station::Woodcraft) && r.station == Station::Table);
        }
        !r.placed() && r.station == Station::Hand
    }

    pub(crate) fn preview_rect(&self, icons: &town_icons::Icons) -> Option<Rect> {
        match self.recipes().get(self.selected)?.out {
            Item(id, _) => icons.model_item(id).map(|(_, rect)| rect),
            Prop(name) => icons.rect(name),
        }
    }


    fn enqueue(&mut self, y: &Yard, m: &Map, site: Option<Object>) {
        let r = &self.recipes()[self.selected];
        if !self.includes(r) { return; }
        let seconds = r.seconds();
        self.orders.push(CraftOrder {
            held: false, walk: None, gathered: false,
            anchor: source_anchor(m, self.source, y.f[0].p),
            recipe: self.selected, qty: self.qty, source: self.source, site,
            start: y.f[0].p, hp: y.f[0].hp,
        }, seconds * f32::from(self.qty));
        self.qty = 1;
        self.message.clear();
    }

    fn advance(&mut self, y: &mut Yard, m: &mut Map, index: usize, dt: f32,
        clear: impl Fn(&Map, Vec3) -> bool + Copy,
        reachable: impl Fn(&Map, Vec3) -> bool,
    ) -> bool {
        if self.paused || !self.activate_next(y.f[0].p) { return false; }
        let Some(current) = self.orders.front() else { return false };
        let f = &y.f[0];
        if f.hp <= 0 || f.hp < current.task.hp || f.p.distance_squared(current.task.start) > 0.04 {
            self.orders.remove(0);
            self.select_order(0);
            self.message = "Crafting interrupted".into();
            return false;
        }
        let pending = &current.task;
        if pending.source.place().is_some() && (pending.anchor.is_none()
            || pending.anchor != source_anchor(m, pending.source, pending.start)) {
            self.orders.remove(0);
            self.message = "Nearby source changed".into();
            return false;
        }
        let activity = match self.recipes()[pending.recipe].station {
            Station::Saw => "woodworking", Station::Spin => "tailoring",
            Station::Tan => "tanning", Station::Butcher => "butchery",
            Station::Bake => "cooking", Station::Mill => "baking",
            Station::Woodcraft | Station::Table => "crafting", _ => "",
        };
        let speed = crate::town_rooms::at_position(m, f.p, activity);
        let Some(order) = self.orders.advance(dt * speed) else { return false };
        self.cursor = self.cursor.saturating_sub(1);
        self.activate_next(f.p);
        let ticket = Book {
            arena: self.arena.clone(), production: self.production,
            selected: order.recipe, qty: order.qty, source: order.source, ..default()
        };
        let result = if order.site.as_ref().is_some_and(|o| !reachable(m, placement_anchor(m, o))) {
            Err("Site out of reach")
        } else {
            make(y, m, index, &ticket, order.site, clear)
        };
        match result {
            Ok(msg) => {
                if let Some(next) = self.orders.current_mut() {
                    if next.source == Filter::All { next.start = y.f[0].p; }
                }
                self.message = format!("{} ×{}   •   {}", self.recipes()[order.recipe].name(), order.qty, msg);
                true
            }
            Err(why) => {
                self.cursor = 0;
                self.message = why.into();
                false
            }
        }
    }

    fn status(&self) -> String {
        if let Some(a) = self.orders.front() {
            let index = self.cursor.min(self.orders.len() - 1);
            let row = self.orders.iter().nth(index).unwrap_or(a);
            if self.paused && !self.message.is_empty() { return self.message.clone(); }
            if !self.paused && index == 0 && let Some(trip) = &row.task.walk {
                return trip.label.clone();
            }
            let state = if row.task.held { "Held" } else if self.paused { "Paused" } else if index == 0 { "Active" } else { "Waiting" };
            format!("{}/{}  {} x{}   {:.0}%  {state}", index + 1, self.orders.len(),
                self.recipes()[row.task.recipe].name(), row.task.qty, row.fraction() * 100.)
        } else {
            self.message.clone()
        }
    }
}
fn eligible(n: &Nearby, filter: Filter) -> bool {
    filter != Filter::All
        && n.count > 0
        && n.town_source().is_some_and(|s| {
            s.group() == filter
                && matches!(
                    s,
                    TownLoot::Furniture(_, Some(_))
                        | TownLoot::Cart(_, Some(_))
                        | TownLoot::Pile(_, Some(_))
                        | TownLoot::Ground(_)
                        | TownLoot::GroundBag(..)
                        | TownLoot::Wood(_)
                        | TownLoot::River(_)
                        | TownLoot::Carcass(_)
                        | TownLoot::Fragments(_)
                )
        })
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum From {
    Pocket(usize),
    Bag(usize, usize),
    Stored(usize),
    Nearby(TownLoot),
}
#[derive(Clone)]
struct Stock {
    stores: Vec<gathering::Bundle>,
    entries: Vec<(From, usize, u16, u8)>,
    counts: [u32; items::CATALOG.len()],
}
impl Stock {
    fn allocate(&self, recipe: &Recipe, batches: u16) -> Option<Stock> {
        let mut used = Stock {
            stores: vec![],
            entries: vec![],
            counts: [0; items::CATALOG.len()],
        };
        for &(item, amount) in recipe.inputs {
            let mut left = amount.checked_mul(batches)?;
            for &(src, id, qty, wear) in &self.entries {
                if left == 0 {
                    break;
                }
                if id != item || qty == 0 {
                    continue;
                }
                let n = left.min(qty);
                used.entries.push((src, id, n, wear));
                used.counts[id] += u32::from(n);
                left -= n;
            }
            if left != 0 {
                return None;
            }
        }
        Some(used)
    }

    fn read(y: &Yard, source: Filter) -> Self {
        Self::inventory(&y.f[0], &y.nearby, source)
    }
    fn inventory(f: &Fighter, nearby: &[Nearby], source: Filter) -> Self {
        let mut entries = Vec::new();
        // An explicitly selected source pays first, then carried supplies.
        for n in nearby {
            if eligible(n, source) {
                entries.push((From::Nearby(n.town_source().unwrap()), n.item, n.count, n.wear));
            }
        }
        let mut copy = f.clone();
        for i in 0..f.bag.len() {
            if is_pocket(i)
                && let Some(l) = copy.take_slot(i)
            {
                entries.push((From::Pocket(i), l.item, l.qty, l.wear));
            }
        }
        for id in 0..2 {
            if !f.wearing_bag(carry::icon(id)) {
                continue;
            }
            if let Some(pack) = f.pocket(id) {
                for (k, l) in pack.rows().filter(|(k, _)| *k < carry::MOUNT) {
                    entries.push((From::Bag(id, k), l.item, l.qty, l.wear));
                    if let Some(child) =
                        carry::child_id(id, k, l.item).and_then(|id| f.pocket(id).map(|p| (id, p)))
                    {
                        for (j, v) in child.1.rows().filter(|(j, _)| *j < carry::MOUNT) {
                            entries.push((From::Bag(child.0, j), v.item, v.qty, v.wear));
                        }
                    }
                }
            }
        }
        entries.retain(|&(_, i, _, _)| i < items::CATALOG.len() && !f.favorite(i));
        let mut counts = [0; items::CATALOG.len()];
        for &(_, i, n, _) in &entries {
            counts[i] += u32::from(n);
        }
        Self { entries, counts, stores: vec![] }
    }
    fn limit(&self, r: &Recipe) -> u16 {
        r.inputs
            .iter()
            .map(|&(i, n)| self.counts[i] / u32::from(n))
            .min()
            .unwrap_or(0)
            .min(if r.placed() || r.station == Station::Tan { 1 } else { u16::MAX as u32 }) as u16
    }
}
fn stage(
    f: &Fighter,
    stock: &Stock,
    r: &Recipe,
    batches: u16,
    stations: Stations,
    mut nearby: impl FnMut(usize, u8) -> Option<u8>,
) -> Result<Fighter, &'static str> {
    if batches == 0 || stock.limit(r) < batches {
        return Err("Missing materials");
    }
    if !stations.has(r.station) {
        return Err(r.station.missing());
    }
    let mut next = f.clone();
    if let Some(tool)=r.retained() {
        for _ in 0..batches {
            if !(tool==AXE && next.work_use(SAW)) && !next.work_use(tool) { return Err("Need a usable tool in hand or pockets"); }
        }
    }
    let mut wear = 0;
    let mut bodies = Vec::new();
    for &(item, amount) in r.inputs {
        let mut need = amount.checked_mul(batches).ok_or("Too many materials")?;
        for &(src, id, count, state) in &stock.entries {
            if id != item || need == 0 {
                continue;
            }
            for _ in 0..need.min(count) {
                let w = match src {
                    From::Pocket(k) => next
                        .take_drop(k, true)
                        .filter(|v| v.item == item)
                        .map(|v| v.wear),
                    From::Bag(b, k) => next
                        .pull(b, k, true)
                        .filter(|v| v.item == item)
                        .map(|v| v.wear),
                    From::Stored(_) => None,
                    From::Nearby(_) => nearby(item, state),
                }
                .ok_or("Source changed or out of reach")?;
                if r.station == Station::Butcher { bodies.push(w); }
                wear = wear.max(w);
                need -= 1;
            }
        }
        if need > 0 {
            return Err("Missing materials");
        }
    }
    if r.station == Station::Tan { return Ok(next); }
    // Retained tools are shared equipment and keep their quantity. Charge wear
    // on the staged inventory so every later failure leaves the original intact.
    if let Item(item, qty) = r.out
        && !matches!(carry::bag_slot(item), BACKPACK | WAIST)
    {
        let mut give = |item: usize, qty: u16, freshness: u8| -> Result<(), &'static str> {
            let l = Loot {
                fish: None,
                item,
                qty,
                wear: match item {
                    id if items::tool(id) && r.reinforces()=>items::REINFORCED,
                    id if items::armor_slot(id).is_some() => 3,
                    CUP if r.station == Station::Well => 3,
                    MEAT => freshness,
                    RATION => wear.min(2),
                    _ => 0,
                },
                origin: 0,
                pack: None,
            };
            if next.receive_loot(l.clone(), None).is_some() {
                return Ok(());
            }
            for id in 0..2 {
                if next.wearing_bag(carry::icon(id)) && next.put_in(id, l.clone()).is_some() {
                    return Ok(());
                }
            }
            Err("Make room in pockets or a worn bag")
        };
        if r.station == Station::Butcher {
            for state in bodies {
                let (amount, freshness, extras) = crate::town_harvest::butcher_yield(r.inputs[0].0, state);
                give(MEAT, amount, freshness)?;
                for &(id, n) in extras { give(id, n, 0)?; }
            }
            return Ok(next);
        }
        for _ in 0..batches {
            give(item, qty, 0)?;
            if r.offcuts() > 0 {
                give(STICK, r.offcuts(), 0)?;
            }
        }
    }
    Ok(next)
}

pub(crate) fn production_in_reach(m: &Map, o: &Object, p: Vec3, clear: impl Fn(&Map, Vec3) -> bool) -> bool {
    if o.work_order.is_some() || !production_station(&o.kind) || o.mine_floor != m.view_floor { return false; }
    let at = m.frame(o).transform_point(o.center() + Vec3::Y * town_land::placement_y(m, o));
    (at.y - p.y).abs() < 0.65 && at.distance_squared(p) <= REACH_SQ && clear(m, at)
}

fn reachable_stations(m: &Map, p: Vec3, clear: impl Fn(&Map, Vec3) -> bool) -> Stations {
    let mut stations = Stations::default();
    for (o, station) in m.objects.iter().filter_map(|o| Station::at(o).map(|s| (o, s))) {
        if stations.has(station) || (station == Station::Tan && (o.tan_remaining > 0. || o.relocate_to.is_some())) || o.work_order.is_some() || matches!(o.kind.as_str(),"Firepit"|"Fireplace")&&!crate::town_fire::lit(o) {
            continue;
        }
        let at = m.frame(o).transform_point(o.center() + Vec3::Y * town_land::placement_y(m, o));
        let same_floor = station == Station::Table
            || ((at.y - p.y).abs() < 0.65 && o.mine_floor == m.view_floor);
        if same_floor && at.distance_squared(p) <= REACH_SQ && clear(m, at) {
            stations.add(station);
            if station == Station::Woodcraft { stations.add(Station::Table); }
        }
    }
    stations
}
// Check the selected corner, not the center of a large building beyond arm's reach.
fn placement_anchor(m: &Map, o: &Object) -> Vec3 {
    vec3(o.x as f32 + 0.5, town_land::placement_y(m, o), o.z as f32 + 0.5)
}

fn valid_site(m: &Map, o: &Object, p: Vec3) -> bool {
    (if crate::construction::tool(&o.kind) { crate::construction::needed(m, o) } else { m.allowed(o) })
        && m.inside(o.pos()) && m.inside(o.last_cell())
        && o.tiles().all(|tile| {
            let t = m.tile(tile.x, tile.y);
            m.water_depth(tile) == 0
                && t.height == m.tile(o.x, o.z).height
                && (t.height as f32 * 0.25 - p.y).abs() < 0.5
                && tile != p.xz().floor().as_ivec2()
                && !m.objects.iter().any(|b| {
                    b.person
                        .as_ref()
                        .is_some_and(|v| v.position.xz().floor().as_ivec2() == tile)
                })
        })
        && !m.objects.iter().any(|b| {
            b.level == o.level
                && !(town::fixture(&o.kind) && town::fixture(&b.kind) && o.yaw != b.yaw)
                && (!town::home(b) || town::home(o))
                && !matches!(b.kind.as_str(), "Floor" | "Rug" | "Villager" | "Flowers")
                && m.intersects(o, b)
        })
}
fn make(
    y: &mut Yard,
    m: &mut Map,
    index: usize,
    b: &Book,
    site: Option<Object>,
    clear: impl Fn(&Map, Vec3) -> bool + Copy,
) -> Result<&'static str, &'static str> {
    let r = &b.recipes()[b.selected];
    let p = y.f[0].p;
    if r.placed() || b.production.is_some_and(|(i, key, pos)| {
        !b.includes(r) || !m.objects.get(i).is_some_and(|o| o.kind == key && o.pos() == pos && production_in_reach(m, o, p, clear))
    }) { return Err("Station unavailable"); }
    let rack = if r.station == Station::Tan {
        let i = m.objects.iter().enumerate().find(|(i, o)| {
            Station::at(o) == Some(Station::Tan) && b.production.is_none_or(|(k, _, _)| k == *i)
                && production_in_reach(m, o, p, clear) && o.relocate_to.is_none() && o.tan_remaining <= 0.
        }).map(|(i, _)| i);
        Some(i.ok_or(if b.production.is_some() { "Rack busy" } else { Station::Tan.missing() })?)
    } else { None };
    let mut work = m.clone();
    let mut fresh = Yard::default();
    fresh.f[0] = y.f[0].clone();
    discover(&mut fresh, &work, index, |at| clear(&work, at));
    let stock = Stock::read(&fresh, b.source);
    let stations = reachable_stations(&work, p, clear);
    let mut tmp = y.f[0].clone();
    let allocated = stock.allocate(r, b.qty).ok_or("Missing materials")?;
    let mut nearby: Vec<_> = allocated.entries.iter().filter_map(|&(src, item, qty, wear)| {
        let From::Nearby(source) = src else { return None };
        let stack = match source {
            TownLoot::Furniture(_, Some(k)) | TownLoot::Cart(_, Some(k)) | TownLoot::Pile(_, Some(k))
            | TownLoot::Ground(k) | TownLoot::GroundBag(k, _) | TownLoot::Fragments(k)
            | TownLoot::Carcass(crate::town_harvest::Carcass::Animal(k)) => k,
            _ => 0,
        };
        Some((stack, source, item, qty, wear))
    }).collect();
    // Remove higher indices first. Smaller indices keep referring to the same stacks.
    nearby.sort_by_key(|entry| std::cmp::Reverse(entry.0));
    for (_, source, item, qty, wear) in nearby {
        // Extract a physical bundle once. A partial transfer changes its source
        // from debris to a ground drop, so its old index cannot be reused.
        if let TownLoot::Fragments(k) = source {
            let d = work.debris.get(k).filter(|d| d.fragments())
                .ok_or("Source changed")?;
            let at = d.position();
            if item != BONE || qty > 3 || at.distance_squared(p) > REACH_SQ || !clear(&work, at) {
                return Err("Source changed or out of reach");
            }
            work.debris.remove(k);
            if qty < 3 { crate::town_harvest::product(&mut work, at, BONE, 3 - qty, 0); }
            continue;
        }
        for _ in 0..qty {
            fresh.nearby.clear();
            discover(&mut fresh, &work, index, |at| clear(&work, at));
            let row = fresh.nearby.iter().position(|entry| {
                entry.item == item && entry.wear == wear
                    && entry.town_source() == Some(source) && eligible(entry, b.source)
            }).ok_or("Source changed or out of reach")?;
            let loot = extract(&fresh, &mut work, index, &mut tmp, row, true, clear)
                .ok_or("Source changed or out of reach")?;
            if loot.item != item || loot.qty != 1 || loot.wear != wear {
                return Err("Source changed");
            }
        }
    }
    let next = stage(&y.f[0], &allocated, r, b.qty, stations, |_, wear| Some(wear))?;
    let msg = match r.out {
        Item(LEATHER, 1) if r.station == Station::Tan => {
            work.objects[rack.unwrap()].tan_remaining = kitchen::TAN_SECONDS;
            "Hide drying - collect leather at the rack"
        }
        Prop(name) => {
            let o = site
                .filter(|o| o.kind == name && valid_site(&work, o, p))
                .ok_or("Choose a clear, level site")?;
            if crate::construction::tool(name) {
                if crate::construction::apply(&mut work, name, o.level, &[o], false) == 0 {
                    return Err("Site blocked");
                }
            } else {
                work.place(o).ok_or("Site blocked")?;
            }
            "Placed"
        }
        Item(i, _) if matches!(carry::bag_slot(i), BACKPACK | WAIST) => {
            for _ in 0..b.qty {
                work.drops.push(Drop {
                    loot: Loot {
                        fish: None,
                        item: i,
                        qty: 1,
                        wear: 0,
                        pack: Some(carry::Pack::new(i)),
                        origin: 0,
                    },
                    at: p.to_array(),
                    embedded: None,
                });
            }
            "Made • collect from Nearby"
        }
        _ => "Made • stored in inventory",
    };
    if r.placed() && work.objects.get(index).is_none_or(|o| o.person.is_none()) {
        return Err("Site changed");
    }
    y.f[0] = next;
    *m = work;
    y.sync_hand();
    Ok(msg)
}

fn source_name(source: Filter, m: &Map) -> String {
    match source {
        Filter::Ground => "Ground".into(),
        Filter::Cart(i) => format!("Cart #{}", i + 1),
        Filter::Furniture(i) => format!(
            "{} #{}",
            m.objects.get(i).map_or("Storage", |o| o.kind.as_str()),
            i + 1
        ),
        Filter::Pile(p) => format!("Pile {}, {}", p[0], p[1]),
        _ => "Off".into(),
    }
}
fn sources(y: &Yard) -> Vec<Filter> {
    let mut v = vec![Filter::All];
    for n in &y.nearby {
        if let Some(src) = n.town_source() {
            let g = src.group();
            if eligible(n, g) && !v.contains(&g) {
                v.push(g);
            }
        }
    }
    v
}
fn availability(
    y: &Yard,
    stock: &Stock,
    r: &Recipe,
    stations: Stations,
    _controlled: bool,
    qty: u16,
) -> Result<(), &'static str> {
    if r.placed() {
        return Err("Use Build in overhead view");
    }
    if !stock.stores.is_empty() {
        let (packed, _) = stock.gather(&y.f[0], r, qty)?;
        if let Some(f) = packed {
            let carried = Stock::inventory(&f, &[], Filter::All);
            return stage(&f, &carried, r, qty, stations, |_, wear| Some(wear)).map(|_| ());
        }
    }
    stage(&y.f[0], stock, r, qty, stations, |_, wear| Some(wear)).map(|_| ())
}
const GROUPS:[&str;9]=["All recipes","Favorites","Tools","Weapons","Equipment","Clothing","Food","Materials","Medical"];
const ROWS: usize = 7;
fn visible(b: &Book, y: &Yard, stock: &Stock, stations: Stations, controlled: bool) -> Vec<(usize, bool)> {
    let q = b.query.to_lowercase();
    let mut list:Vec<_>=b.recipes()
        .iter()
        .enumerate()
        .filter(|(_,r)| b.includes(r))
        .filter(|(id,r)| match b.category {
            0 => true, 1 => b.pinned.contains(id),
            group => r.section() == group,
        })
        .filter(|(_, r)| {
            q.is_empty()
                || r.name().to_lowercase().contains(&q)
                || r.title().to_lowercase().contains(&q)
                || r.cost().to_lowercase().contains(&q)
                || r.station.label().to_lowercase().contains(&q)
        })
        .map(|(i, r)| (i, availability(y, stock, r, stations, controlled, 1).is_ok()))
        .filter(|(_, ok)| b.filter == 0 || (*ok == (b.filter == 1)))
        .collect();
    match b.sort {
        0=>list.sort_by_key(|&(id,_)| b.recipes()[id].name()),
        1=>list.sort_by_key(|&(id,_)| std::cmp::Reverse(b.recipes()[id].name())),
        _=>list.sort_by_key(|&(id,ok)| (!ok,b.recipes()[id].name())),
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> (Map, Yard) {
        let mut m = Map::blank(32);
        let mut o = Object::at("Villager", 0, 0, 0);
        let mut actor = town_colony::Person::new(&m, &o, 0);
        actor.position = Vec3::ZERO;
        o.person = Some(Box::new(actor));
        m.objects.push(o);
        let mut y = Yard::default();
        y.f[0] = town_health::fighter(&m.objects[0]);
        y.f[0].p = Vec3::ZERO;
        y.f[0].pack = carry::starter();
        y.f[0].waist = carry::starter();
        (m, y)
    }
    fn one(item: usize) -> Loot {
        Loot {
            fish: None,
            item,
            qty: 1,
            wear: 0,
            pack: None,
            origin: 0,
        }
    }
    fn pick(out: Output) -> Book {
        Book {
            selected: RECIPES.iter().position(|r| r.out == out).unwrap(),
            qty: 1,
            ..default()
        }
    }
    #[test]
    fn sawbench_preserves_hand_split_and_requires_a_nearby_station_for_extra_sticks() {
        let (mut m, mut y) = setup();
        let mut saw = pick(Item(PLANK, PLANKS_PER_LOG));
        for slot in 0..20 { y.f[0].take_slot(slot); }
        assert_eq!(RECIPES[saw.selected].offcuts(), 2);
        saw.selected = RECIPES.iter().position(|r| r.station == Station::Saw && r.out == Item(PLANK, PLANKS_PER_LOG)).unwrap();
        y.f[0].store(LOG, 1, None, 0).unwrap();
        assert_eq!(make(&mut y, &mut m, 0, &saw, None, |_,_| true), Err(Station::Saw.missing()));
        assert_eq!(y.f[0].wood[0], 1);
        m.objects.push(Object::at("Sawbench", 1, 0, 0));
        make(&mut y, &mut m, 0, &saw, None, |_,_| true).unwrap();
        assert_eq!(Stock::read(&y, Filter::All).counts[PLANK], u32::from(PLANKS_PER_LOG));
        assert_eq!(Stock::read(&y, Filter::All).counts[STICK], 4);
        make(&mut y, &mut m, 0, &pick(Item(STICK, 8)), None, |_,_| true).unwrap();
        let remaining = Stock::read(&y, Filter::All);
        assert_eq!(remaining.counts[PLANK], u32::from(PLANKS_PER_LOG) - 1);
        assert_eq!(remaining.counts[STICK], 12);
    }

    #[test]
    fn grain_to_bread_requires_the_right_reachable_station_and_survives_reload() {
        for kind in ["Stove", "Fireplace", "Firepit"] {
            let (mut m, mut y) = setup();
            let f = &mut y.f[0];
            for slot in 0..20 { f.take_slot(slot); }
            f.put_in(0, Loot { qty: 2, ..one(GRAIN) }).unwrap();
            f.put_in(0, one(STICK)).unwrap();
            let mill = pick(Item(FLOUR, 1));
            let bake = pick(Item(BREAD, 2));
            assert_eq!(make(&mut y, &mut m, 0, &mill, None, |_, _| true),
                       Err(Station::Mill.missing()));
            m.objects.push(Object::at("Grain Grinder", 1, 0, 0));
            make(&mut y, &mut m, 0, &mill, None, |_, _| true).unwrap();
            assert!(y.f[0].carried(&[GRAIN]).is_none());
            assert_eq!(make(&mut y, &mut m, 0, &bake, None, |_, _| true),
                       Err(Station::Bake.missing()));

            m.objects.push(Object::at(kind, 7, 0, 0));
            assert!(make(&mut y, &mut m, 0, &bake, None, |_, _| true).is_err());
            m.objects.last_mut().unwrap().x = 1;
            m.objects.last_mut().unwrap().z = 1;
            assert!(make(&mut y, &mut m, 0, &bake, None, |_, _| false).is_err());
            let stock = Stock::read(&y, Filter::All);
            assert_eq!((stock.counts[FLOUR], stock.counts[STICK]), (1, 1));

            make(&mut y, &mut m, 0, &bake, None, |_, _| true).unwrap();
            assert!(y.f[0].carried(&[FLOUR, STICK]).is_none());
            let equipment = Equipment::capture(&y.f[0], 0);
            let saved = serde_json::to_string(&equipment).unwrap();
            let restored: Equipment = serde_json::from_str(&saved).unwrap();
            restored.load(&mut y);
            let slot = y.f[0].bag.iter().position(|&i| i == Some(BREAD)).unwrap();
            assert_eq!(y.f[0].take_drop(slot, true).unwrap().qty, 1);
            m.objects[0].person.as_mut().unwrap().replay_thirst();
            interact(&mut y, &mut m, 0, slot, items::Use::Eat, |_, _| true).unwrap();
            let saved = serde_json::to_value(m.objects[0].person.as_ref().unwrap()).unwrap();
            assert_eq!(saved["hunger"].as_f64(), Some(100.));
            assert!(y.f[0].carried(&[BREAD]).is_none());
        }
    }

    #[test]
    fn healwort_leaves_craft_medicine_and_medical_supplies_at_their_stations() {
        for item in [MEDICINE, MEDKIT, PEG_LEG, HOOK, WOOD_ARM, WOOD_LEG, PROSTHETIC] {
            assert!(RECIPES.iter().any(|r| r.out == Item(item, 1)), "missing recipe for {}", items::NAMES[item]);
        }
        let bed = RECIPES.iter().find(|r| r.out == Prop("Hospital bed")).unwrap();
        assert_eq!(bed.inputs, &[(PLANK, 6), (CLOTH, 3), (STICK, 2)]);
        assert!(bed.station==Station::Table);
        let (mut m, mut y) = setup();
        for i in 0..20{y.f[0].take_slot(i);}
        y.f[0].store(HERB, 2, None, 0).unwrap();
        make(&mut y, &mut m, 0, &pick(Item(MEDICINE, 1)), None, |_, _| true).unwrap();
        assert_eq!(y.f[0].portable_stacks.get(&MEDICINE), Some(&1));
        assert_eq!(y.f[0].portable_stacks.get(&HERB), None);

        y.f[0].store(MEDICINE, 2, None, 0).unwrap();
        y.f[0].store(CLOTH, 1, None, 0).unwrap();
        assert_eq!(make(&mut y, &mut m, 0, &pick(Item(MEDKIT, 1)), None, |_, _| true), Err(Station::Table.missing()));
        m.objects.push(Object::at("Table", 1, 0, 0));
        make(&mut y, &mut m, 0, &pick(Item(MEDKIT, 1)), None, |_, _| true).unwrap();
        assert!(!y.f[0].bag.contains(&Some(CLOTH)));
        assert_eq!(y.f[0].portable_stacks.get(&MEDICINE), Some(&1));
        assert_eq!(y.f[0].portable_stacks.get(&MEDKIT), Some(&1));
    }

    #[test]
    fn cooked_meat_station_nearby_and_expiry() {
        for kind in ["Stove", "Fireplace", "Firepit"] {
            let (mut m, mut y) = setup();
            for slot in 0..20 { y.f[0].take_slot(slot); }
            let mut cook = pick(Item(COOKED_MEAT, 1));
            y.f[0].put_in(0, one(MEAT)).unwrap();
            assert_eq!(make(&mut y, &mut m, 0, &cook, None, |_, _| true), Err(Station::Bake.missing()));
            m.objects.push(Object::at(kind, 1, 0, 0));
            make(&mut y, &mut m, 0, &cook, None, |_, _| true).unwrap();
            assert!(y.f[0].carried(&[MEAT]).is_none());
            assert!(make(&mut y, &mut m, 0, &cook, None, |_, _| true).is_err());
            town_harvest::product(&mut m, Vec3::Z, MEAT, 1, 1);
            cook.source = Filter::Ground;
            make(&mut y, &mut m, 0, &cook, None, |_, _| true).unwrap();
            assert!(m.drops.is_empty());
            let slot = y.f[0].bag.iter().position(|&i| i == Some(COOKED_MEAT)).unwrap();
            assert_eq!(y.f[0].cooked_meat, 2);
            assert_eq!(y.f[0].wear_at(slot), 0);
            let mut eq = Equipment::capture(&y.f[0], 0);
            for hour in 1..48 { eq.age(hour % 12 == 0); }
            let saved = serde_json::to_vec(&eq).unwrap();
            let mut eq: Equipment = serde_json::from_slice(&saved).unwrap();
            eq.load(&mut y);
            assert_eq!(y.f[0].wear_at(slot), 47);
            m.objects[0].person.as_mut().unwrap().replay_thirst();
            interact(&mut y, &mut m, 0, slot, items::Use::Eat, |_, _| true).unwrap();
            assert_eq!(y.f[0].cooked_meat, 1);
            eq = Equipment::capture(&y.f[0], 0);
            eq.age(true);
            assert!(!eq.spend_food(FOOD_ITEMS.len()-1));
            eq.load(&mut y);
            assert_eq!(items::status(COOKED_MEAT, y.f[0].wear_at(slot)), "Spoiled");
            assert_eq!(interact(&mut y, &mut m, 0, slot, items::Use::Eat, |_, _| true), Err("Cooked meat has spoiled"));
            let portion = y.f[0].take_drop(slot, true).unwrap();
            assert_eq!((portion.qty, portion.wear), (1,48));
            y.f[0].put_in(0, portion).unwrap();
            assert!(!Equipment::capture(&y.f[0], 0).has_food(FOOD_ITEMS.len()-1));
        }
    }
    #[test]
    fn clothing_uses_finished_materials_and_only_racks_consume_hide() {
        for recipe in RECIPES {
            if recipe.inputs.iter().any(|&(id, _)| id == HIDE) {
                assert!(recipe.station == Station::Tan && recipe.out == Item(LEATHER, 1));
            }
        }
        for id in [6, 7, 8, 9, 10, items::LEATHER_VEST] {
            assert!(garment_cost(id).unwrap().iter().any(|&(i, _)| i == LEATHER));
        }
        assert_eq!(garment_cost(items::LINEN_SHIRT).unwrap(), &[(CLOTH, 2), (STRING, 1)]);
        assert_eq!(camp_recipe(CLOTH).unwrap().0, &[(STRING, 3)]);
    }

    #[test]
    fn registry_has_reachable_inputs_and_real_outputs() {
        let mut reachable = vec![
            HERB, WOLF, BEAR, TURKEY, DEER, HORSE, CHICKEN, HARE, FROG, FISH, PERCH, KOI, TURTLE,
            LOG, STICK, LEAF, BONE, ROCK, HIDE, FAT, SHELL, COTTON, FEATHERS, GRAIN, MEAT, APPLE, BERRIES, BLUEBERRIES, BLACKBERRIES,
        ];
        let mut stations = Stations::default();
        for _ in 0..RECIPES.len() {
            for r in RECIPES {
                if stations.has(r.station) && r.retained().is_none_or(|id|reachable.contains(&id)) && r.inputs.iter().all(|(i, _)| reachable.contains(i)) {
                    if let Item(i, _) = r.out
                        && !reachable.contains(&i)
                    {
                        reachable.push(i);
                    }
                    if let Prop(kind) = r.out
                        && let Some(station) = Station::at(&Object::at(kind, 0, 0, 0))
                    {
                        stations.add(station);
                    }
                }
            }
        }
        let icons = town_icons::Icons::default();
        for (selected, r) in RECIPES.iter().enumerate() {
            let book = Book { selected, ..Default::default() };
            match r.out {
                Prop(name) => {
                    assert!(icons.build(name).is_some());
                    assert_eq!(book.preview_rect(&icons), icons.rect(name));
                }
                Item(id, _) => assert_eq!(book.preview_rect(&icons), Some(icons.model_item(id).unwrap().1)),
            }
            assert!(r.inputs.len() <= MATERIAL_ROWS && !r.inputs.is_empty());
            for &(i, count) in r.inputs {
                assert!(count > 0 && reachable.contains(&i) && items::portable(i), "Missing input {} for {}", items::NAMES[i], r.name());
            }
            match r.out {
                Prop(name) => {
                    assert!(town_land::PROPS.snapshot().contains(&name) && icons.rect(name).is_some());
                }
                Item(id, q) => assert!(
                    q > 0 && items::portable(id) && icons.item(id).is_some(),
                    "{}",
                    r.name()
                ),
            }
        }
    }
    #[test]
    fn hand_craft_visits_two_crates_before_spending() {
        let (mut m, mut y) = setup();
        let left = town_storage::Place::Furn(m.place(Object::at("Crate", -5, 0, 0)).unwrap());
        let right = town_storage::Place::Furn(m.place(Object::at("Crate", 6, 0, 0)).unwrap());
        town_storage::stow_loot(&mut m, left, one(STICK)).unwrap();
        town_storage::stow_loot(&mut m, right, one(BONE)).unwrap();
        let mut t = Town { map: m, ..default() };
        let mut b = pick(Item(ARROWS, 3));
        let arrows = y.f[0].arrows;
        let stock = b.available_stock(&y, &t, Filter::All);
        assert!(availability(&y, &stock, &b.recipes()[b.selected], Stations::default(), false, 1).is_ok());
        b.enqueue(&y, &t.map, None);
        assert!(b.fetching(&mut y, &mut t, 0, 0.1));
        for place in [left, right] {
            assert_eq!(town_storage::contents(&t.map, place).len(), 1);
        }
        for _ in 0..300 {
            if !b.fetching(&mut y, &mut t, 0, 0.1) { break; }
        }
        for place in [left, right] {
            assert!(town_storage::contents(&t.map, place).is_empty());
        }
        assert_eq!(y.f[0].arrows, arrows);
        assert!(b.advance(&mut y, &mut t.map, 0, 10., |_, _| true, |_, _| true));
        assert_eq!(y.f[0].arrows, arrows + 3);
    }

    #[test]
    fn combine_nested_and_selected_storage_and_rollback_when_blocked() {
        let (mut m, mut y) = setup();
        let crate_id = m.place(Object::at("Crate", 1, 0, 0)).unwrap();
        let place = town_storage::Place::Furn(crate_id);
        town_storage::stow_loot(&mut m, place, one(BONE)).unwrap();
        let mut bag = one(WAIST);
        bag.pack = carry::starter();
        y.f[0].put_at(0, Some(2), bag).unwrap();
        let child = carry::child_id(0, 2, WAIST).unwrap();
        y.f[0].put_in(child, one(STICK)).unwrap();
        let mut b = pick(Item(ARROWS, 3));
        let arrows = y.f[0].arrows;
        assert!(make(&mut y, &mut m, 0, &b, None, |_, _| true).is_err());
        b.source = Filter::Furniture(crate_id);
        assert!(make(&mut y, &mut m, 0, &b, None, |_, _| false).is_err());
        assert_eq!(y.f[0].contents(child).len(), 1);
        assert_eq!(town_storage::contents(&m, place).len(), 1);
        make(&mut y, &mut m, 0, &b, None, |_, _| true).unwrap();
        assert_eq!(y.f[0].arrows, arrows + 3);
        assert!(y.f[0].contents(child).is_empty());
        assert!(town_storage::contents(&m, place).is_empty());
    }
    #[test]
    fn timed_action_craft_snapshots_orders_and_rechecks_before_spending() {
        let (mut m, mut y) = setup();
        y.f[0].put_in(1, one(CLOTH)).unwrap();
        y.f[0].put_in(0, one(CLOTH)).unwrap();
        let mut b = pick(Item(BANDAGE, 2));
        let before = y.f[0].bandages;
        b.qty = 2;
        b.enqueue(&y, &m, None);
        b.enqueue(&y, &m, None);
        b.selected = 0;
        assert!(!b.advance(&mut y, &mut m, 0, 1.25, |_, _| true, |_, _| true));
        assert!(b.status().contains("50%"));
        assert_eq!(y.f[0].packed_count(CLOTH), 2);
        // The order checks current stock at completion. Moving a stack does not cancel it.
        let cloth_slot = y.f[0].contents(1).into_iter().find(|(_, loot)| loot.item == CLOTH).unwrap().0;
        let cloth = y.f[0].pull(1, cloth_slot, true).unwrap();
        y.f[0].put_in(0, cloth).unwrap();
        assert!(b.advance(&mut y, &mut m, 0, 1.25, |_, _| true, |_, _| true));
        assert_eq!(b.orders.len(), 1);
        assert!(!b.advance(&mut y, &mut m, 0, 2., |_, _| true, |_, _| true));
        assert_eq!(b.message, "Missing materials");
        assert_eq!(b.orders.len(), 0);
        assert_eq!(u16::from(y.f[0].bandages) + y.f[0].packed_count(BANDAGE), u16::from(before) + 4);
    }
    #[test]
    fn timed_action_craft_interrupts_before_commit() {
        for damage in [true, false] {
            let (mut m, mut y) = setup();
            y.f[0].put_in(1, one(CLOTH)).unwrap();
            let mut b = pick(Item(BANDAGE, 2));
            b.enqueue(&y, &m, None);
            if damage { y.f[0].hp -= 1; } else { y.f[0].p.x += 1.; }
            assert!(!b.advance(&mut y, &mut m, 0, 3., |_, _| true, |_, _| true));
            assert_eq!(b.orders.len(), 0);
            assert_eq!(y.f[0].packed_count(CLOTH), 1);
        }
    }
    #[test]
    fn craft_batches_respect_favorites_and_exact_output() {
        let (mut m, mut y) = setup();
        y.f[0].put_in(1, one(CLOTH)).unwrap();
        y.f[0].put_in(0, one(CLOTH)).unwrap();
        let n = y.f[0].bandages;
        let mut b = pick(Item(BANDAGE, 2));
        b.qty = 2;
        y.f[0].favorites |= 1 << CLOTH;
        assert!(make(&mut y, &mut m, 0, &b, None, |_, _| true).is_err());
        y.f[0].favorites = 0;
        make(&mut y, &mut m, 0, &b, None, |_, _| true).unwrap();
        // A batch that does not fit in pockets goes to a worn pack.
        assert_eq!(
            u16::from(y.f[0].bandages) + y.f[0].packed_count(BANDAGE),
            u16::from(n) + 4
        );
        assert_eq!(y.f[0].packed_count(CLOTH), 0);
    }
    #[test]
    fn spin_cotton_then_shape_a_bow_at_the_bench() {
        let (mut m, mut y) = setup();
        y.f[0].put_in(0, one(COTTON)).unwrap();
        y.f[0].put_in(1, Loot { qty: 3, ..one(STICK) }).unwrap();
        let spin=pick(Item(STRING,2));
        assert_eq!(make(&mut y,&mut m,0,&spin,None,|_,_|true),Err(Station::Spin.missing()));
        m.objects.push(Object::at("Spinner",1,0,0));
        make(&mut y,&mut m,0,&spin,None,|_,_|true).unwrap();
        let bow=pick(Item(1,1));
        m.objects.push(Object::at("Table",-1,0,0));
        assert_eq!(make(&mut y,&mut m,0,&bow,None,|_,_|true),Err(Station::Woodcraft.missing()));
        m.objects.push(Object::at("Crafting Bench",0,-1,0));
        make(&mut y,&mut m,0,&bow,None,|_,_|true).unwrap();
        let stock=Stock::read(&y,Filter::All);
        assert_eq!((stock.counts[COTTON],stock.counts[STRING],stock.counts[STICK]),(0,1,0));
    }

    #[test]
    fn nearby_leather_is_spent_only_when_saddle_fits() {
        let (mut m, mut y) = setup();
        crate::town_harvest::product(&mut m, Vec3::ZERO, LEATHER, 1, 0);
        let mut b = pick(Item(SADDLE, 1));
        b.source = Filter::Ground;
        let mut full = Yard::default();
        full.f[0] = y.f[0].clone();
        full.f[0].pack = None;
        full.f[0].waist = None;
        full.f[0].bag[..20].fill(Some(SWORD));
        assert!(make(&mut full, &mut m, 0, &b, None, |_, _| true).is_err());
        assert_eq!(m.drops[0].loot.item, LEATHER);
        make(&mut y, &mut m, 0, &b, None, |_, _| true).unwrap();
        assert!(m.drops.is_empty());
        assert_eq!(Stock::read(&y, Filter::All).counts[SADDLE], 1);
    }

    #[test]
    fn deer_hide_to_saddle_survives_reload_and_horse_loss() {
        use crate::town_fauna as fauna;
        let (mut m, mut y) = setup();
        fauna::tick(&mut m, 0.1);
        assert!(m.colony.fauna.animals.iter().all(|a| a.saddle_wear.is_none()));
        assert_eq!(fauna::mount(&mut m, 0, 0, false), "Equip a saddle before riding");
        assert!(make(&mut y, &mut m, 0, &pick(Item(SADDLE, 1)), None, |_, _| true).is_err());
        let (_, _, products) = crate::town_harvest::butcher_yield(DEER, 0);
        assert!(products.contains(&(HIDE, 1)));
        y.f[0].put_in(0, one(HIDE)).unwrap();
        let mut tan = pick(Item(LEATHER, 1));
        assert_eq!(make(&mut y, &mut m, 0, &tan, None, |_, _| true), Err(Station::Tan.missing()));
        let rack = m.objects.len();
        m.objects.push(Object::at("Tanning Rack", 1, 0, 0));
        tan.open_production(rack, &m.objects[rack]);
        m.objects[rack].x = 9;
        assert_eq!(make(&mut y, &mut m, 0, &tan, None, |_, _| true), Err("Station unavailable"));
        m.objects[rack].x = 1;
        make(&mut y, &mut m, 0, &tan, None, |_, _| true).unwrap();
        assert_eq!(m.objects[rack].tan_remaining, kitchen::TAN_SECONDS);
        assert_eq!(Stock::read(&y, Filter::All).counts[LEATHER], 0);
        y.f[0].put_in(0, one(HIDE)).unwrap();
        assert_eq!(make(&mut y, &mut m, 0, &tan, None, |_, _| true), Err("Rack busy"));
        assert_eq!(Stock::read(&y, Filter::All).counts[HIDE], 1);
        kitchen::advance_racks(&mut m, kitchen::TAN_SECONDS);
        assert_eq!(m.drops.iter().filter(|d| d.loot.item == LEATHER).count(), 1);
        let index = m.drops.iter().position(|d| d.loot.item == LEATHER).unwrap();
        y.f[0].p = Vec3::from_array(m.drops[index].at);
        discover(&mut y, &m, 0, |_| true);
        let mut ticket = pick(Item(SADDLE, 1));
        ticket.source = Filter::Ground;
        make(&mut y, &mut m, 0, &ticket, None, |_, _| true).unwrap();
        let stock = Stock::read(&y, Filter::All);
        // The spare hide offered to a busy rack was never consumed.
        assert_eq!((stock.counts[HIDE], stock.counts[LEATHER], stock.counts[SADDLE]), (1, 0, 1));
        m.objects[0].person.as_mut().unwrap().equipment.sync(&y.f[0]);
        assert_eq!(fauna::change_saddle(&mut m, 0, 0, true), "Saddle equipped");
        assert_ne!(fauna::change_saddle(&mut m, 0, 1, true), "Saddle equipped");
        let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(fauna::mount(&mut m, 0, 0, false), "In the saddle");
        assert_eq!(fauna::change_saddle(&mut m, 0, 0, false), "Dismount first");
        fauna::dismount(&mut m, &mut Vec3::default());
        let mut full = m.clone();
        let mut f = town_health::fighter(&full.objects[0]);
        f.pack = None;
        f.waist = None;
        f.bag[..20].fill(Some(SWORD));
        full.objects[0].person.as_mut().unwrap().equipment.sync(&f);
        assert_eq!(fauna::change_saddle(&mut full, 0, 0, false), "Make room for the saddle first");
        assert!(full.colony.fauna.animals[0].saddle_wear.is_some());
        assert_eq!(fauna::change_saddle(&mut m, 0, 0, false), "Saddle removed");
        assert_eq!(fauna::mount(&mut m, 0, 0, false), "Equip a saddle before riding");
        assert_eq!(fauna::change_saddle(&mut m, 0, 1, true), "Saddle equipped");
        fauna::remove_animal(&mut m, 1);
        assert_eq!(m.drops.iter().filter(|d| d.loot.item == SADDLE).count(), 1);
    }

    #[test]
    fn fishing_gear_crafts_uses_stacks_and_survives_reload() {
        let (mut m, mut y) = setup();
        assert!(make(&mut y, &mut m, 0, &pick(Item(ROD, 1)), None, |_, _| true).is_err());
        y.f[0].put_in(0, Loot { qty: 2, ..one(STICK) }).unwrap();
        y.f[0].put_in(1, one(STRING)).unwrap();
        y.f[0].put_in(0, one(GRAIN)).unwrap();
        assert_eq!(make(&mut y, &mut m, 0, &pick(Item(ROD, 1)), None, |_, _| true), Err(Station::Woodcraft.missing()));
        m.objects.push(Object::at("Crafting Bench", 1, 0, 0));
        make(&mut y, &mut m, 0, &pick(Item(ROD, 1)), None, |_, _| true).unwrap();
        make(&mut y, &mut m, 0, &pick(Item(BAIT, 5)), None, |_, _| true).unwrap();
        if let Some(rod_slot) = y.f[0].bag.iter().position(|item| *item == Some(ROD)) {
            y.f[0].stow_slot(0, rod_slot, false).unwrap();
        }
        let (bag, slot) = packed_supply(&y.f[0], ROD).unwrap();
        y.open_bag = Some(bag);
        transfer(&mut y, &mut m, 0, GRID + slot - LOOT_START, None, true, false, |_, _| true).unwrap();
        assert!(packed_supply(&y.f[0], ROD).is_none());
        let selected = y.selected;
        assert_eq!(y.f[0].bag[HAND], Some(ROD));
        assert_eq!(y.slot_item(y.hotbar_source(selected)), Some(ROD));
        let f = &mut y.f[0];
        assert!(has_rod(f) && has_bait(f));
        let bait_count = |f: &Fighter| f.bait + f.packed_count(BAIT);
        assert_eq!(bait_count(f), 5);
        assert_eq!(f.packed_count(STICK) + f.packed_count(STRING) + f.packed_count(GRAIN), 0);
        assert!(use_bait(f));
        assert_eq!(bait_count(f), 4);

        m.objects[0].person.as_mut().unwrap().equipment = Equipment::capture(f, selected);
        let m: Map = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        let equipment = &m.objects[0].person.as_ref().unwrap().equipment;
        assert!(equipment.holds_rod());
        let mut restored = Yard::default();
        equipment.load(&mut restored);
        assert_eq!(restored.selected, selected);
        restored.select((selected + 1) % 5);
        assert_ne!(restored.f[0].bag[HAND], Some(ROD));
        assert!(has_rod(&restored.f[0]));
        restored.select(selected);
        assert_eq!(restored.f[0].bag[HAND], Some(ROD));
        let mut f = restored.f[0].clone();
        assert_eq!(bait_count(&f), 4);
        for count in (0..4).rev() {
            assert!(use_bait(&mut f));
            assert_eq!(bait_count(&f), count);
        }
        assert!(!has_bait(&f) && !use_bait(&mut f));
    }

    #[test]
    fn cart_is_opt_in_and_new_pack_round_trips() {
        let (mut m, mut y) = setup();
        m.colony.fauna = town_fauna::populate(&m);
        m.colony.fauna.carts[0].position = Vec3::X;
        let place = town_storage::Place::Cart(0);
        town_storage::stow_loot(&mut m, place, one(CLOTH)).unwrap();
        y.f[0].put_in(1, one(STICK)).unwrap();
        let mut b = pick(Item(RANGER, 1));
        assert!(make(&mut y, &mut m, 0, &b, None, |_, _| true).is_err());
        b.source = Filter::Cart(0);
        make(&mut y, &mut m, 0, &b, None, |_, _| true).unwrap();
        assert!(
            !town_storage::contents(&m, place)
                .iter()
                .any(|(_, l)| l.item == CLOTH)
        );
        let bytes = serde_json::to_vec(&m.drops).unwrap();
        let drops: Vec<Drop> = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(drops.last().unwrap().loot.item, RANGER);
        assert!(drops.last().unwrap().loot.pack.is_some());
    }
    #[test]
    fn cooked_meat_keeps_age_in_storage_and_split_stacks() {
        let (mut m, mut y) = setup();
        let chest = m.place(Object::at("Chest", 1, 0, 0)).unwrap();
        let place = town_storage::Place::Furn(chest);
        let f = &mut y.f[0];
        for slot in 0..20 { f.take_slot(slot); }
        let slot = f.store(COOKED_MEAT, 2, None, 46).unwrap();
        f.store(COOKED_MEAT, 1, None, 0).unwrap();
        let portion = f.take_drop(slot, true).unwrap();
        assert_eq!((portion.wear, f.cooked_meat, f.wear_at(slot)), (46, 2, 46));
        town_storage::stow_loot(&mut m, place, portion).unwrap();
        let portion = f.take_drop(slot, true).unwrap();
        f.put_in(0, portion).unwrap();
        m.objects[0].person.as_mut().unwrap().equipment.sync(f);
        let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        for hour in 47..=48 {
            town_storage::age_supplies(&mut m, false);
            let eq = &m.objects[0].person.as_ref().unwrap().equipment;
            eq.load(&mut y);
            assert_eq!(y.f[0].wear_at(slot), hour);
            assert_eq!(y.f[0].contents(0)[0].1.wear, hour);
            assert_eq!(town_storage::contents(&m, place)[0].1.wear, hour);
            assert_eq!(eq.has_food(FOOD_ITEMS.len()-1), hour < 48);
        }
    }
    #[test]
    fn full_pockets_leave_meat_on_ground() {
        let (mut m, mut y) = setup();
        let f = &mut y.f[0];
        f.pack = None;
        f.waist = None;
        f.town_pockets = true;
        f.bag[..20].fill(Some(SWORD));
        m.objects.push(Object::at("Firepit", 1, 0, 0));
        town_harvest::product(&mut m, Vec3::Z, MEAT, 1, 2);
        let mut b = pick(Item(COOKED_MEAT, 1));
        b.source = Filter::Ground;
        assert_eq!(make(&mut y, &mut m, 0, &b, None, |_, _| true), Err("Make room in pockets or a worn bag"));
        assert_eq!((m.drops[0].loot.item, m.drops[0].loot.wear), (MEAT, 2));
    }
    #[test]
    fn full_output_keeps_ground_materials() {
        let (mut m, mut y) = setup();
        let f = &mut y.f[0];
        f.pack = None;
        f.waist = None;
        f.town_pockets = true;
        f.bag[..20].fill(Some(SWORD));
        m.drops.push(Drop {
            loot: one(CLOTH),
            at: [0.; 3],
            embedded: None,
        });
        let mut b = pick(Item(BANDAGE, 2));
        b.source = Filter::Ground;
        assert!(make(&mut y, &mut m, 0, &b, None, |_, _| true).is_err());
        assert_eq!(m.drops.len(), 1);
    }
    #[test]
    fn crafting_excludes_builds_and_checks_the_exact_station() {
        let (mut m, mut y) = setup();
        let mut b = Book::default();
        b.arena_catalog();
        for key in crate::settlement_ui::survival_pieces().filter(|&key| key != "Open wall") {
            let mut rows = b.recipes().iter().filter(|r| r.out == Prop(key));
            let r = rows.next().unwrap_or_else(|| panic!("Missing {key}"));
            assert!(!b.includes(r) && rows.next().is_none());
            assert_eq!(Some(r.inputs), construction_cost(key));
        }
        let saw = b.recipes().iter().position(|r| r.station == Station::Saw && r.out == Item(PLANK, PLANKS_PER_LOG)).unwrap();
        assert!(!b.includes(&b.recipes()[saw]));
        let mut overhead = Book::default();
        overhead.open_crafting();
        for recipe in overhead.recipes() {
            assert_eq!(overhead.includes(recipe), b.includes(recipe));
            assert_eq!(overhead.includes(recipe), !recipe.placed() && recipe.station == Station::Hand);
        }
        m.objects.push(Object::at("Sawbench", 1, 0, 0));
        m.objects.push(Object::at("Sawbench", 0, 1, 0));
        b.open_production(1, &m.objects[1]);
        b.selected = saw;
        assert!(b.includes(&b.recipes()[saw]));
        assert!(b.recipes().iter().filter(|r| b.includes(r)).all(|r| r.station == Station::Saw));
        y.f[0].put_in(0, one(LOG)).unwrap();
        assert!(make(&mut y, &mut m, 0, &b, None, |_, _| false).is_err());
        m.objects[1].x = 8;
        assert!(make(&mut y, &mut m, 0, &b, None, |_, _| true).is_err());
        assert_eq!(Stock::read(&y, Filter::All).counts[LOG], 1);
    }

    #[test]
    fn crafting_cannot_place_tables_or_charge_materials() {
        let (mut m, mut y) = setup();
        y.f[0]
            .put_in(
                0,
                Loot {
                    qty: 2,
                    ..one(PLANK)
                },
            )
            .unwrap();
        y.f[0]
            .put_in(
                1,
                Loot {
                    qty: 2,
                    ..one(STICK)
                },
            )
            .unwrap();
        let b = pick(Prop("Table"));
        assert!(make(&mut y, &mut m, 0, &b, None, |_, _| true).is_err());
        assert!(make(&mut y, &mut m, 0, &b, Some(Object::at("Table", 1, 0, 0)), |_, _| true).is_err());
        assert!(!reachable_stations(&m, Vec3::ZERO, |_, _| true).has(Station::Table));
        assert_eq!(y.f[0].contents(0)[0].1.qty, 2);
        assert_eq!(y.f[0].contents(1)[0].1.qty, 2);
    }
}
