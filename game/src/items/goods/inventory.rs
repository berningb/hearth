//! Stable inventory indices shared by gameplay and model builders.
pub const AXE: usize = 0;
pub const ARROWS: usize = 5;
pub const SWORD: usize = 11;
pub const RATION: usize = 12;
pub const LOG: usize = 13;
pub const PLANK: usize = 14;
pub const STICK: usize = 15;
pub const BONE: usize = 16;
pub const GRAIN: usize = 17;
pub const MEAT: usize = 18;
pub const APPLE: usize = 19;
pub const ROCK: usize = 20;
pub const BACKPACK: usize = 21;
pub const CLOTH: usize = 22;
pub const CUP: usize = 23;
pub const WAIST: usize = 24;
pub const CASE: usize = 25;
pub const RING: usize = 26;
pub const TORCH: usize = 27;
pub const TURKEY: usize = 28;
pub const SCOUT: usize = 29;
pub const TRAIL: usize = 30;
pub const RANGER: usize = 31;
pub const PORTER: usize = 32;
pub const BEDROLL: usize = 33;
pub const CANTEEN: usize = 34;
pub const DEER: usize = 35;
pub const HORSE: usize = 36;
pub const CHICKEN: usize = 37;
pub const HARE: usize = 38;
pub const FROG: usize = 39;
pub const FISH: usize = 40;
pub const PERCH: usize = 41;
pub const KOI: usize = 42;
pub const TURTLE: usize = 43;
pub const HIDE: usize = 44;
pub const FAT: usize = 45;
pub const FEATHERS: usize = 46;
pub const SHELL: usize = 47;
pub const STAFF: usize = 48;
pub const ROD: usize = 49;
pub const BAIT: usize = 50;
pub const BERRIES: usize = 51;
pub const BLUEBERRIES: usize = 52;
pub const BLACKBERRIES: usize = 53;
pub const FLOUR: usize = 54;
pub const BREAD: usize = 55;
pub const COOKED_MEAT: usize = 56;
pub const COTTON: usize = 57;
pub const STRING: usize = 58;
pub const BONE_DUST: usize = 59;
pub const EGG: usize = 60;
pub const BIRD_NEST: usize = 61;
pub const LEAF: usize = 62;
pub const WHEAT_SEED: usize = 63;
pub const COTTON_SEED: usize = 64;
pub const BERRY_SEED: usize = 65;
pub const BLUEBERRY_SEED: usize = 66;
pub const BLACKBERRY_SEED: usize = 67;
pub const APPLE_SEED: usize = 68;
pub const ACORN: usize = 69;
pub const PINECONE: usize = 70;
pub const LEATHER: usize = 71;
pub const SADDLE: usize = 72;
pub const KNIFE: usize = 73;
pub const SPEAR: usize = 74;
pub const WOLF: usize = 75;
pub const BEAR: usize = 76;
pub const HAMMER: usize = 77;
pub const PICKAXE: usize = 78;
pub const HOE: usize = 79;
pub const DIGGING_STICK: usize = 80;
pub const SHOVEL: usize = 81;
pub const SICKLE: usize = 82;
pub const SAW: usize = 83;
pub const NEEDLE: usize = 84;
pub const BASKET: usize = 85;
pub const HERB_SEED: usize = 86;
pub const HERB: usize = 87;
pub const MEDICINE: usize = 88;
pub const MEDKIT: usize = 89;
pub const PEG_LEG: usize = 90;
pub const HOOK: usize = 91;
pub const WOOD_ARM: usize = 92;
pub const WOOD_LEG: usize = 93;
pub const PROSTHETIC: usize = 94;

pub const SEEDS: [usize; 9] = [
    WHEAT_SEED,
    COTTON_SEED,
    BERRY_SEED,
    BLUEBERRY_SEED,
    BLACKBERRY_SEED,
    APPLE_SEED,
    ACORN,
    PINECONE,
    HERB_SEED,
];

pub const fn seed_slot(item: usize) -> Option<usize> {
    match item {
        WHEAT_SEED..=PINECONE => Some(item - WHEAT_SEED),
        HERB_SEED => Some(8),
        _ => None,
    }
}

pub const fn seed_from(item: usize) -> Option<usize> {
    match item {
        GRAIN => Some(WHEAT_SEED),
        COTTON => Some(COTTON_SEED),
        BERRIES => Some(BERRY_SEED),
        BLUEBERRIES => Some(BLUEBERRY_SEED),
        BLACKBERRIES => Some(BLACKBERRY_SEED),
        APPLE => Some(APPLE_SEED),
        HERB => Some(HERB_SEED),
        _ => None,
    }
}
pub const FOOD_ITEMS: [usize; 9] = [
    GRAIN,
    MEAT,
    APPLE,
    BERRIES,
    BLUEBERRIES,
    BLACKBERRIES,
    BREAD,
    EGG,
    COOKED_MEAT,
];
pub const RATION_INPUTS: &[usize] = &[MEAT, APPLE, BERRIES, BLUEBERRIES, BLACKBERRIES];
