//! Stable saved IDs. Append entries, never reorder or recycle them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Use {
    Equip,
    Treat,
    Fire,
    Eat,
    Split,
    Craft,
    Build,
    Carcass,
    Process,
    Reserved,
    Ingredient,
    ExtractSeeds,
    PackFood,
    Dress,
    Drink,
    Open,
    MakeTorch,
    Sew(usize),
    Mount,
    Admire,
    Repair,
    Heat,
    Fill,
    Pour,
    Empty,
    FishingGear,
    Release,
    Install,
}
use Use::*;
pub struct Item {
    pub name: &'static str,
    pub stack: bool,
    pub action: Use,
    pub inspect: &'static str,
}
macro_rules! catalog {
    ($(($id:literal,$name:literal,$stack:literal,$action:ident,$info:literal)),+ $(,)?) => {
        pub const CATALOG: &[Item] = &[$(Item{name:$name,stack:$stack,action:$action,inspect:$info}),+];
        pub const NAMES: &[&str] = &[$($name),+];
        pub const PICKUP_KEYS: &[&str] = &[$(concat!("Pickup ", $name)),+];
        pub const IDS: &[usize] = &[$($id),+];
    }
}
catalog![
    (0, "Axe", false, Equip, "Chop trees. Replace with 2 rocks and 1 stick."),
    (1, "Bow", false, Equip, "Requires arrows to shoot"),
    (2, "Hoe", false, Reserved, "Reserved tool"),
    (3, "Fists", false, Reserved, "Empty hands"),
    (4, "Bandages", true, Treat, "Dress an injured limb"),
    (5, "Arrows", true, Fire, "Ammunition for a bow"),
    (6, "Helmet", false, Equip, "Protects the head"),
    (7, "Chest", false, Equip, "Protects the torso"),
    (8, "Legs", false, Equip, "Protects the legs"),
    (9, "Boots", false, Equip, "Protect the feet"),
    (10, "Gloves", false, Equip, "Protect the hands"),
    (11, "Sword", false, Equip, "Close combat weapon"),
    (12, "Ration", false, Eat, "Restores up to 65 hunger"),
    (13, "Log", true, Split, "4 planks + 2 sticks by hand, or 4 planks + 4 sticks at a Sawbench"),
    (14, "Plank", true, Build, "Build with planks or split one into 8 sticks at a Sawbench"),
    (
        15,
        "Stick",
        true,
        Craft,
        "Equip in Hand for 2 melee damage. Add rock or bone for 3 arrows."
    ),
    (16, "Bone", true, Craft, "Combine with a stick for 3 arrows or mill into Bone Dust at a Grain Grinder"),
    (17, "Grain", true, Ingredient, "Mill into flour, extract planting seed, or use as animal feed"),
    (18, "Meat", true, PackFood, "Raw meat. Cook at a stove, fireplace or firepit, or pack a ration"),
    (19, "Apple", true, Eat, "Eat, feed a horse or pack with F"),
    (20, "Rock", true, Craft, "1 rock + 1 stick = 3 arrows"),
    (
        21,
        "Backpack",
        false,
        Equip,
        "Holds up to 18 kg. Wear to reduce carry weight"
    ),
    (22, "Cloth", false, Dress, "Weave from string for clothing, bandages and repairs"),
    (23, "Water cup", false, Drink, "Refill at a nearby well"),
    (24, "Waist pack", false, Equip, "Holds up to 5 kg"),
    (25, "Jewelry box", false, Open, "Holds three amber rings"),
    (26, "Amber ring", false, Admire, "Admire to improve mood"),
    (27, "Torch", false, Equip, "Hold in Hand or attach to a backpack for light"),
    (28, "Turkey carcass", false, Carcass, "Two axe hits yield meat, feathers and bone"),
    (29, "Scout pack", false, Equip, "7 kg / 0.45 kg empty. One water loop"),
    (30, "Trail pack", false, Equip, "12 kg / 0.85 kg empty. Light and flex loops"),
    (31, "Ranger pack", false, Equip, "18 kg / 1.4 kg empty. Light, water, roll and flex"),
    (32, "Porter pack", false, Equip, "25 kg / 2.2 kg empty. Six attachment slots"),
    (33, "Bedroll", false, Mount, "Strap below a Ranger or Porter pack"),
    (34, "Canteen", false, Drink, "Refill at a well. Fits water and flex loops"),
    (35, "Deer carcass", false, Carcass, "Three axe hits yield meat, hide, bones and fat"),
    (36, "Horse carcass", false, Carcass, "Three axe hits yield meat, hide, bones and fat"),
    (37, "Chicken carcass", false, Carcass, "Two axe hits yield meat, feathers and bone"),
    (38, "Hare carcass", false, Carcass, "Two axe hits yield meat, hide and bone"),
    (39, "Whole frog", false, Carcass, "Drop and strike once with an axe for meat"),
    (40, "Whole fish", false, Carcass, "Drop and clean with an axe for meat"),
    (41, "Whole perch", false, Carcass, "Clean with an axe for meat and bone"),
    (42, "Whole koi", false, Carcass, "Clean with an axe for meat and fat"),
    (43, "Whole turtle", false, Carcass, "Two axe hits yield meat and a shell"),
    (44, "Hide", false, Ingredient, "Dry on a Tanning Rack to make leather"),
    (45, "Animal fat", false, Process, "Combine with a stick to make a torch"),
    (46, "Feathers", false, Craft, "Fletch three arrows with one stick"),
    (47, "Turtle shell", false, Process, "Make a refillable water cup"),
    (48, "Staff", false, Equip, "Two-hand thrust and sweep"),
    (49, "Fishing rod", false, Equip, "Equip in Hand and carry bait to cast from shore"),
    (50, "Fishing bait", true, FishingGear, "One bait is used each time you cast"),
    (51, "Berries", true, Eat, "Red berries. Eat fresh to restore 18 hunger"),
    (52, "Blueberries", true, Eat, "Eat fresh to restore 18 hunger"),
    (53, "Blackberries", true, Eat, "Eat fresh to restore 18 hunger"),
    (54, "Flour", true, Ingredient, "Bake two loaves with one stick at a stove, fireplace or firepit"),
    (55, "Bread", true, Eat, "Eat fresh to restore 80 hunger"),
    (56, "Cooked Meat", true, Eat, "Restores 90 hunger. Spoils after 48 game hours"),
    (57, "Cotton", true, Ingredient, "Harvest from a growing plot and spin into string"),
    (58, "String", true, Ingredient, "Weave cloth with 3 string by hand or 2 at a Spinner"),
    (59, "Bone Dust", true, Ingredient, "Grind one bone at a Grain Grinder. Mix with fat to make bait."),
    (60, "Egg", true, Eat, "A fresh bird egg restores 12 hunger"),
    (61, "Bird nest", true, Craft, "Salvage two sticks from an empty nest"),
    (62, "Leaf", true, Craft, "Twist three leaves into one string"),
    (63, "Wheat seeds", true, Ingredient, "Sow in a grow zone to raise grain"),
    (64, "Cotton seeds", true, Ingredient, "Sow in a grow zone to raise cotton"),
    (65, "Berry seeds", true, Ingredient, "Sow in a grow zone to raise berry bushes"),
    (66, "Blueberry seeds", true, Ingredient, "Sow in a grow zone to raise blueberry bushes"),
    (67, "Blackberry seeds", true, Ingredient, "Sow in a grow zone to raise blackberry bushes"),
    (68, "Apple seeds", true, Ingredient, "Sow in a grow zone to raise apple trees"),
    (69, "Acorn", true, Ingredient, "Sow in a grow zone to raise oaks"),
    (70, "Pinecone", true, Ingredient, "Sow in a grow zone to raise pines"),
    (71, "Leather", false, Ingredient, "Tan one hide for clothing, armor, backpacks and saddles"),
    (72, "Horse saddle", false, Ingredient, "Approach a grown horse and choose Equip saddle to ride"),
    (73, "Knife", false, Equip, "Short reach utility blade"),
    (74, "Spear", false, Equip, "Long reach, awkward indoors"),
    (75, "Wolf carcass", false, Carcass, "Three axe hits yield meat, hide and bones"),
    (76, "Bear carcass", false, Carcass, "Four axe hits yield meat, hides, bones and fat"),
    (77, "Carpenter's hammer", false, Equip, "Required to build wooden structures"),
    (78, "Pickaxe", false, Equip, "Required to mine rock and ore"),
    (79, "Stone hoe", false, Equip, "Till soil before sowing seeds"),
    (80, "Digging stick", false, Equip, "A primitive tool for preparing a small garden"),
    (81, "Shovel", false, Equip, "Dig soil 50% faster"),
    (82, "Sickle", false, Equip, "Required to harvest mature grain efficiently"),
    (83, "Hand saw", false, Equip, "Process logs into planks without a sawbench"),
    (84, "Sewing needle", false, Equip, "Required to sew cloth clothing"),
    (85, "Woven basket", false, Equip, "Gather loose materials 40% faster"),
    (86, "Healwort seeds", true, Ingredient, "Sow in a grow zone to raise healwort"),
    (87, "Healwort leaves", true, Ingredient, "Medicinal leaves gathered from healwort"),
    (88, "Herbal medicine", true, Treat, "Herbal medicine for treating wounds and sickness"),
    (89, "Medical supplies", true, Treat, "A prepared supply kit for medical treatment"),
    (90, "Peg leg", false, Install, "A wooden replacement leg fitted to an amputated limb"),
    (91, "Hand hook", false, Install, "A simple hook fitted in place of a hand"),
    (92, "Wooden arm", false, Install, "A wooden replacement arm fitted to an amputated limb"),
    (93, "Wooden leg", false, Install, "A wooden replacement leg fitted to an amputated limb"),
    (94, "Fitted prosthetic", false, Install, "A fitted replacement limb made for a specific patient"),
    (95, "Leather vest", false, Equip, "Sewn from leather. Reduces damage to the torso and arms by 14%"),
    (96, "Linen shirt", false, Equip, "Sewn from cloth. Reduces damage to the torso and arms by 7%"),
];
pub const LEATHER_VEST: usize = 95;
pub const LINEN_SHIRT: usize = 96;
pub fn armor_slot(item: usize) -> Option<usize> {
    match item {
        6..=10 => Some(item - 6),
        LEATHER_VEST | LINEN_SHIRT => Some(1),
        _ => None,
    }
}
pub const MEAT_LIFETIME: u8 = 48;
pub fn spoiled(item: usize, wear: u8) -> bool {
    item == crate::inventory::COOKED_MEAT && wear >= MEAT_LIFETIME
}
pub fn age(item: usize, state: &mut u8, day: bool) {
    // Called once per game hour. Other foods use the half-day quality scale.
    if item == crate::inventory::COOKED_MEAT {
        *state = state.saturating_add(1).min(MEAT_LIFETIME);
    } else if matches!(item, 12 | 18 | 19 | 51..=53 | crate::inventory::BREAD) {
        if *state == 3 {
            *state = 0;
        } else if day {
            *state = (*state + 1).min(2);
        }
    }
}
// Preserve existing save IDs and the zero-wear default. Bit 7 marks a
// reinforced tool. Lower bits count completed uses within that grade.
pub const REINFORCED:u8=128;
pub fn tool(item:usize)->bool{
    matches!(item,crate::inventory::AXE|crate::inventory::KNIFE|crate::inventory::SPEAR|crate::inventory::HAMMER..=crate::inventory::BASKET)
}
pub fn condition(wear:u8)->(u8,u8){
    let limit:u8=if wear & REINFORCED!=0 {40}else{25};
    (limit.saturating_sub(wear & !REINFORCED),limit)
}
pub static CARDS: std::sync::LazyLock<Vec<(String,usize)>> = std::sync::LazyLock::new(||
    PICKUP_KEYS.iter().enumerate().filter(|(id,_)| portable(*id))
        .map(|(id,key)| ((*key).to_owned(),id)).collect());
pub fn pickup(key:&str)->Option<usize> {
    key.starts_with("Pickup ").then(|| CARDS.iter().find(|(name,_)| name==key).map(|x| x.1)).flatten()
}
pub fn portable(id: usize) -> bool {
    CATALOG
        .get(id)
        .is_some_and(|x| !matches!(x.action, Reserved))
}
