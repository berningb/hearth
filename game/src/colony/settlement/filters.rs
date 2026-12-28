//! Saved stockpile filters. The five storage classes remain the compact default,
//! while sparse per-item overrides give Seeds an independent control.
use super::Zone;
use crate::inventory;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FilterState {
    All,
    None,
    Mixed,
}

#[derive(Clone, Copy)]
pub(crate) struct FilterGroup {
    pub key: &'static str,
    pub label: &'static str,
    pub items: &'static [usize],
}

const WOOD: &[usize] = &[inventory::LOG, inventory::PLANK, inventory::STICK];
const STONE: &[usize] = &[inventory::ROCK];
const FOOD: &[usize] = &[
    inventory::RATION,
    inventory::GRAIN,
    inventory::MEAT,
    inventory::APPLE,
    inventory::BERRIES,
    inventory::BLUEBERRIES,
    inventory::BLACKBERRIES,
    inventory::FLOUR,
    inventory::BREAD,
    inventory::COOKED_MEAT,
    inventory::EGG,
    inventory::TURKEY,
    inventory::WOLF,
    inventory::BEAR,
    inventory::DEER,
    inventory::HORSE,
    inventory::CHICKEN,
    inventory::HARE,
    inventory::FROG,
    inventory::FISH,
    inventory::PERCH,
    inventory::KOI,
    inventory::TURTLE,
];
const SUPPLIES: &[usize] = &[
    inventory::COTTON,
    inventory::STRING,
    inventory::CLOTH,
    inventory::HIDE,
    inventory::LEATHER,
    inventory::FAT,
    inventory::FEATHERS,
    inventory::SHELL,
    inventory::BAIT,
    inventory::BONE,
    inventory::BONE_DUST,
    inventory::BIRD_NEST,
    inventory::LEAF,
    4, // Bandages
    5, // Arrows
    inventory::HERB,
    inventory::MEDICINE,
    inventory::MEDKIT,
];
const GEAR: &[usize] = &[
    0,
    1, // Axe, bow
    inventory::BACKPACK,
    inventory::SADDLE,
    inventory::SWORD, inventory::KNIFE, inventory::SPEAR,
    inventory::HAMMER, inventory::PICKAXE, inventory::HOE, inventory::DIGGING_STICK,
    inventory::SHOVEL, inventory::SICKLE, inventory::SAW, inventory::NEEDLE, inventory::BASKET,
    6,
    7,
    8,
    9,
    10, // Worn armour
    inventory::TORCH,
    inventory::RING,
    inventory::CUP,
    inventory::STAFF,
    inventory::ROD,
    inventory::WAIST,
    inventory::CASE,
    inventory::SCOUT,
    inventory::TRAIL,
    inventory::RANGER,
    inventory::PORTER,
    inventory::BEDROLL,
    inventory::CANTEEN,
    inventory::PEG_LEG,
    inventory::HOOK,
    inventory::WOOD_ARM,
    inventory::WOOD_LEG,
    inventory::PROSTHETIC,
    crate::items::LEATHER_VEST,
    crate::items::LINEN_SHIRT,
];

pub(crate) const GROUPS: [FilterGroup; 6] = [
    FilterGroup {
        key: "wood",
        label: "Wood",
        items: WOOD,
    },
    FilterGroup {
        key: "stone",
        label: "Stone",
        items: STONE,
    },
    FilterGroup {
        key: "food",
        label: "Food and animal products",
        items: FOOD,
    },
    FilterGroup {
        key: "supplies",
        label: "Supplies",
        items: SUPPLIES,
    },
    FilterGroup {
        key: "gear",
        label: "Tools and gear",
        items: GEAR,
    },
    FilterGroup {
        key: "seeds",
        label: "Seeds",
        items: &inventory::SEEDS,
    },
];

pub(crate) fn item_name(item: usize) -> &'static str {
    if item == crate::town_harvest::CORPSE_ROW { return "Corpse"; }
    if item == crate::town_harvest::SKELETON_ROW { return "Skeleton"; }
    crate::items::NAMES
        .get(item)
        .copied()
        .unwrap_or("Unknown item")
}

pub(crate) fn group_index(item: usize) -> usize {
    if item >= crate::items::NAMES.len() { return 3; }
    GROUPS
        .iter()
        .position(|group| group.items.contains(&item))
        .unwrap_or(4)
}

// Seeds inherit Supplies on legacy saves and keep individual overrides.
pub(super) fn default_group(item: usize) -> usize {
    match group_index(item) {
        5 => 3,
        group => group,
    }
}

pub(crate) fn state(zone: &Zone, items: &[usize]) -> FilterState {
    if items.is_empty() {
        return FilterState::None;
    }
    let accepted = items.iter().filter(|&&item| zone.accepts(item)).count();
    if accepted == items.len() {
        FilterState::All
    } else if accepted == 0 {
        FilterState::None
    } else {
        FilterState::Mixed
    }
}

pub(crate) fn set_group(zone: &mut Zone, group: usize, accepted: bool) {
    let Some(category) = GROUPS.get(group) else {
        return;
    };
    if group >= zone.allow.len() {
        for &item in category.items {
            set_item(zone, item, accepted);
        }
        return;
    }
    let seed_rules = (group == default_group(inventory::WHEAT_SEED))
        .then(|| inventory::SEEDS.map(|item| zone.accepts(item)));
    zone.allow[group] = accepted;
    if let Some(seed_rules) = seed_rules {
        for (item, was_allowed) in inventory::SEEDS.into_iter().zip(seed_rules) {
            set_item(zone, item, was_allowed);
        }
    }
    if let Some(overrides) = zone.allow_items.as_mut() {
        for &item in category.items {
            overrides.remove(&item);
        }
        if overrides.is_empty() {
            zone.allow_items = None;
        }
    }
}

pub(crate) fn set_item(zone: &mut Zone, item: usize, accepted: bool) {
    if item >= crate::items::NAMES.len() {
        return;
    }
    if zone.allow[default_group(item)] == accepted {
        if let Some(overrides) = zone.allow_items.as_mut() {
            overrides.remove(&item);
            if overrides.is_empty() {
                zone.allow_items = None;
            }
        }
        return;
    }
    zone.allow_items
        .get_or_insert_with(BTreeMap::new)
        .insert(item, accepted);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone() -> Zone {
        Zone {
            id: 1,
            name: "Test store".into(),
            cells: Default::default(),
            color: 0,
            priority: 1,
            allow: [true; 5],
            pasture: false, growing: None,
            hidden: false,
            allow_items: None,
        }
    }

    #[test]
    fn item_exception_and_group_reset_are_sparse_and_stable() {
        let mut z = zone();
        assert_eq!(state(&z, WOOD), FilterState::All);
        set_item(&mut z, inventory::LOG, false);
        assert!(!z.accepts(inventory::LOG));
        assert!(z.accepts(inventory::PLANK));
        assert_eq!(state(&z, WOOD), FilterState::Mixed);
        set_group(&mut z, 0, false);
        assert!(!z.accepts(inventory::LOG));
        assert!(!z.accepts(inventory::PLANK));
        assert_eq!(state(&z, WOOD), FilterState::None);
        set_group(&mut z, 0, true);
        assert_eq!(state(&z, WOOD), FilterState::All);
        assert!(z.allow_items.is_none());
    }

    #[test]
    fn item_overrides_serialize_and_legacy_groups_keep_defaults() {
        let mut z = zone();
        set_item(&mut z, inventory::STICK, false);
        let json = serde_json::to_string(&z).unwrap();
        let loaded: Zone = serde_json::from_str(&json).unwrap();
        assert!(!loaded.accepts(inventory::STICK));
        assert!(loaded.accepts(inventory::LOG));

        let old = json
            .replace(",\"allow_items\":{\"15\":false}", "")
            .replace(",\"growing\":null", "");
        let legacy: Zone = serde_json::from_str(&old).unwrap();
        assert!(legacy.accepts(inventory::STICK));
        assert_eq!(state(&legacy, WOOD), FilterState::All);
    }

    #[test]
    fn seed_group_and_supplies_can_change_independently() {
        let mut zone = zone();
        set_group(&mut zone, 5, false);
        assert!(zone.accepts(inventory::LEAF));
        assert!(!zone.accepts(inventory::ACORN));
        set_group(&mut zone, 3, false);
        set_group(&mut zone, 5, true);
        assert!(zone.accepts(inventory::PINECONE));
        assert!(!zone.accepts(inventory::LEAF));
        set_group(&mut zone, 3, true);
        assert!(zone.accepts(inventory::PINECONE));
    }

    #[test]
    fn all_catalog_items_have_a_valid_group_and_display_name() {
        assert!(crate::items::NAMES.len() >= 54);
        for item in 0..crate::items::NAMES.len() {
            assert_eq!(
                GROUPS
                    .iter()
                    .flat_map(|g| g.items)
                    .filter(|&&v| v == item)
                    .count(),
                usize::from(crate::items::portable(item)),
                "{item}"
            );
            let group = group_index(item);
            assert!(group < GROUPS.len());
            assert!(!item_name(item).is_empty());
        }
        assert_eq!(group_index(inventory::CUP), 4);
        assert_eq!(group_index(inventory::BONE), 3);
        assert_eq!(group_index(inventory::LOG), 0);
        assert_eq!(group_index(inventory::ROCK), 1);
        assert_eq!(group_index(inventory::APPLE), 2);
    }
}
