use super::{card_name, items, workshop};
use crate::vault::{Live, intern};

pub(crate) const SECTIONS: [&str; 6] = ["Build", "Home", "World", "Gear", "Items", "Clothing"];
pub(crate) const COUNT: usize = 9;
type Group = (&'static str, Vec<&'static str>);
#[cfg(test)]
pub(crate) const TERRAIN_TAB: usize = 2 * COUNT + 8;
#[cfg(test)]
pub(crate) const WALLPAPER: usize = COUNT + 8;

pub(crate) static GROUPS: Live<Vec<Group>> = Live::new(|| {
    let mut groups: Vec<Group> = vec![
        (
            "Buildings",
            vec!["Cottage", "Bakery", "Inn", "Market", "Workshop", "Tower"],
        ),
        (
            "Rooms",
            vec!["Bedroom", "Kitchen", "Lounge", "Library", "Room"],
        ),
        ("Floors", vec!["Floor", "Balcony", "Stairs", "Ladder"]),
        ("Walls", vec!["Wall", "Open wall", "Railing", "Fence", "Fence Gate"]),
        (
            "Doors",
            vec!["Door", "Window", "Opening", "Casement", "Curtains"],
        ),
        ("Roofs", vec![]),
        ("Supports", vec![]),
        ("Defense", vec!["Stakes", "Palisade", "Gate", "Keep", "Door bar"]),
        ("Scenes", vec![]),
        (
            "Furniture",
            vec!["Bench", "Sawbench", "Table", "Large table", "Games table", "Bar counter", "Sofa", "Chair", "Stool", "Bed", "Hospital bed", "Crib", "Animal bed", "Desk", "Counter", "Crafting Bench", "Fine workbench", "Stonecutting bench", "Herbalist table", "Spinner", "Tanning Rack", "Forge", "Anvil", "Training dummy", "Weapon rack", "Armor stand", "Instrument", "Throne", "Altar"],
        ),
        ("Storage", vec!["Shelf", "Cabinet", "Closet", "Medicine cabinet", "Locked chest", "Fermentation barrel", "Water barrel", "Seed basket"]),
        ("Kitchen", vec!["Butcher Table", "Stove", "Fireplace", "Firepit", "Grain Grinder", "Bowl", "Mug"]),
        ("Lighting", vec!["Lamp", "Lantern"]),
        ("Decor", vec!["Vase", "Plant", "Rug", "Banner", "Artwork"]),
        ("Utilities", vec!["Well", "Water Bucket", "Outhouse", "Bathtub", "Feeding trough", "Water trough", "Nesting box", "Bird feeder", "Scarecrow"]),
        (
            "Studio",
            vec!["Studio 1", "Studio 2", "Studio 3", "Studio 4"],
        ),
        ("Kits", vec![]),
        ("Wallpaper", vec![]),
        ("Trees", vec!["Tree", "Apple tree", "Pine", "Fir", "Maple", "Bush", "Red berry bush", "Blueberry bush", "Blackberry bush"]),
        ("Plants", vec!["Flowers", "Lily", "Sedge"]),
        ("Rocks", vec!["Rock"]),
        ("Water", vec!["Water", "Bridge"]),
        ("Animals", vec!["Hare","Squirrel"]),
        ("People", vec!["Villager"]),
        ("Carts", vec![]),
        ("Farming", vec!["Grain", "Cotton", "Healwort"]),
        (
            "Terrain",
            vec!["Raise", "Dig", "Flatten", "Grass", "Sand", "Path"],
        ),
        ("Weapons", vec![]),
        ("Archery", vec![]),
        ("Armor", vec![]),
        ("Shields", vec![]),
        ("Boots", vec![]),
        ("Gloves", vec![]),
        ("Attachments", vec![]),
        ("Tools", vec![]),
        ("Restraints", vec![]),
        ("Food", vec![]),
        ("Drinks", vec![]),
        ("Medicine", vec![]),
        ("Timber", vec!["Wood"]),
        ("Crafting", vec![]),
        ("Carcasses", vec![]),
        ("Catches", vec![]),
        ("Containers", vec!["Crate", "Chest"]),
        ("Materials", vec![]),
        ("Outfits", vec![]),
        ("Garments", vec![]),
        ("Capes", vec![]),
        ("Hats", vec![]),
        ("Hoods", vec![]),
        ("Hair", vec![]),
        ("Packs", vec![]),
        ("Jewelry", vec![]),
        ("Glasses", vec![]),
    ];
    let allowed: Vec<_> = groups.iter().map(|g| g.0).collect();
    let mut add = |category: &str, key: &'static str| {
        groups
            .iter_mut()
            .find(|g| g.0 == category)
            .unwrap()
            .1
            .push(key);
    };
    for (key, id) in items::CARDS.iter() {
        add(
            match *id {
                0 | 11 => "Weapons",
                1 | 5 => "Archery",
                4 => "Medicine",
                6..=8 => "Armor",
                items::LEATHER_VEST | items::LINEN_SHIRT => "Garments",
                9 => "Boots",
                10 => "Gloves",
                12 | 17..=19 | 51..=53 | crate::inventory::BREAD | crate::inventory::COOKED_MEAT => "Food",
                13..=15 => "Timber",
                21 | 24 | 29..=32 => "Packs",
                23 | 34 => "Drinks",
                25 => "Containers",
                26 => "Jewelry",
                crate::inventory::SADDLE => "Tools",
                27 | 33 => "Attachments",
                28 | 35..=38 | crate::inventory::WOLF | crate::inventory::BEAR => "Carcasses",
                39..=43 => "Catches",
                crate::inventory::ROD => "Tools",
                _ => "Crafting",
            },
            key,
        );
    }
    // Also expose every valid mount without moving food and crafting cards out of Items.
    for (key, id) in items::CARDS.iter() {
        if !matches!(id, 27 | 33) && mountable(*id) {
            add("Attachments", key);
        }
    }
    for (key, _) in workshop::LIBRARY.snapshot().iter() {
        let requested = workshop::card_metadata(key).map(|r| r[1].as_str());
        let tab = requested.filter(|c| allowed.contains(c)).unwrap_or_else(|| category(key));
        add(tab, intern(key));
    }
    for (_, cards) in &mut groups {
        cards.retain(|key| crate::vault::visible(key));
        let first = cards.partition_point(|k| !k.starts_with("Workshop/"));
        cards[first..].sort_by_cached_key(|k| card_name(k).to_lowercase());
    }
    groups
});

fn mountable(item: usize) -> bool {
    use crate::{
        carry::{MOUNT, Pack},
        inventory::{PORTER, SCOUT},
    };
    (SCOUT..=PORTER).any(|kind| {
        let bag = Pack::new(kind);
        (0..6).any(|slot| bag.accepts(0, MOUNT + slot, item, 1))
    })
}

pub(crate) fn label(name: &'static str) -> &'static str {
    if name == "Packs" { "Containers" } else { name }
}

pub(crate) fn build_prop(key: &str) -> bool {
    matches!(category(key), "Walls" | "Doors" | "Supports" | "Roofs" | "Floors" | "Furniture"
        | "Storage" | "Containers" | "Kitchen" | "Lighting" | "Utilities" | "Carts" | "Defense"
        | "Decor" | "Buildings" | "Scenes" | "Kits" | "Studio" | "Farming")
}

pub(crate) fn category(key: &str) -> &'static str {
    if key == "Prison Bars" { return "Walls"; }
    if key == "Workshop/Game/assets/orchardbed" { return "Decor"; }
    if key == "Workshop/Game/assets/piplet" { return "Animals"; }
    if key == "Workshop/Game/assets/morel" { return "Animals"; }
    if key == "Workshop/Game/assets/mossring" { return "Decor"; }
    let path = key.strip_prefix("Workshop/").unwrap_or(key);
    if let Some(wear) = path.strip_prefix("Wardrobe/") {
        return match wear.split('/').next().unwrap() {
            "Weapons" => "Weapons",
            "Shields" => "Shields",
            "Armor" => "Armor",
            "Boots" => "Boots",
            "Capes" => "Capes",
            "Clothing" => "Garments",
            "Earrings" | "Necklaces" | "Rings" => "Jewelry",
            "Glasses" => "Glasses",
            "Gloves" => "Gloves",
            "Hairstyles" => "Hair",
            "Handcuffs" => "Restraints",
            "Hats" => "Hats",
            "Hoods" => "Hoods",
            "Materials" => "Materials",
            "Mustaches" => "Hair",
            "Equipment" => match card_name(key) {
                "Arrow Quiver" => "Archery",
                "Wardens Shield" => "Shields",
                "Trail Pack" | "Herbalist Satchel" => "Packs",
                "Camp Bedroll" => "Attachments",
                "Miners Lamp" => "Lighting",
                _ => "Tools",
            },
            _ => "Outfits",
        };
    }
    match path.split('/').next().unwrap() {
        "Scenes" | "Reliefs" => return "Scenes",
        "Characters" => return "People",
        "Variants" => return "Studio",
        "Meadow" => {
            return if path.contains("flowers") || path.contains("sedge") {
                "Plants"
            } else {
                "Rocks"
            };
        }
        _ => (),
    }
    match path
        .rsplit('/')
        .next()
        .unwrap()
        .to_ascii_lowercase()
        .as_str()
    {
        "sword" | "axe" => "Weapons",
        "bow" | "longbow" => "Archery",
        "armor" => "Armor",
        "hoe" => "Tools",
        "beltbag" | "backpack" | "porterbag" | "rangerbag" | "scoutbag" | "trailbag" => "Packs",
        "amber" => "Jewelry",
        "jewelcase" | "pixchest" | "chest" | "crate" => "Containers",
        "bedroll" | "torch" => "Attachments",
        "watercup" | "canteen" => "Drinks",
        "bandage" | "bandage_roll" | "blood" => "Medicine",
        "boards" | "timberlog" | "wood" => "Timber",
        "apple" | "grain" | "meat" => "Food",
        "remains" => "Carcasses",
        "fragments" => "Crafting",
        "cabinet" | "closet" => "Storage",
        "bench" | "chair" | "table" => "Furniture",
        "bowl" | "mug" | "stove" | "stovecap" | "stovepipe" | "stovekit" => "Kitchen",
        "vase" => "Decor",
        "lantern" | "pixlantern" => "Lighting",
        "outhouse" => "Utilities",
        "house" | "burgh" | "croft" | "tower" => "Buildings",
        "casement" | "curtains" => "Doors",
        "bastion" | "fortgate" | "forttower" | "palisade" | "stakes" => "Defense",
        "curvefloor" | "cutfloor" => "Floors",
        "wall" | "curvewall" | "cutwall" | "lowwall" | "woodrail" | "stonerail" | "fence" => {
            "Walls"
        }
        "ironpost" | "logpillar" | "oakpost" | "roundpost" | "stonepost" | "support" | "braced"
        | "header" | "crownbar" => "Supports",
        s if s.starts_with("peaked")
            || s.starts_with("ridge")
            || s.ends_with("crest")
            || s == "pediment" =>
        {
            "Roofs"
        }
        "block" | "earthblock" | "curveband" | "cutband" | "curves" => "Walls",
        "cart" | "coveredwagon" | "dray" | "ironwheel" | "leadline" | "yoke" => "Carts",
        "manger" => "Farming",
        "tree" | "fir" | "pine" | "maple" | "river_birch" | "river_snag" | "river_twig"
        | "forestkit" => "Trees",
        "kelp" | "lily" | "flowers" | "sedge" | "pond_leaves" => "Plants",
        "rock" | "rocks" | "pebbles" => "Rocks",
        "hero" | "villager" | "goblin" => "People",
        "cat" | "courser" | "gobbler" | "hen" | "stag" | "wildlife" | "hare" | "bird" | "hawk"
        | "rabbit" | "pond_frog" | "eel" | "pond_koi" | "pond_perch" | "pond_turtle" => "Animals",
        "bridge" | "water" | "watergrid" | "waterkit" | "pool" | "shore" | "shoal" | "drift"
        | "ripple" | "drop" | "lakebed" | "shell" => "Water",
        "kit" | "grounditems" => "Kits",
        _ => "Studio",
    }
}

#[test]
fn library_categories_cover_each_asset_once() {
    let groups = GROUPS.snapshot();
    assert_eq!(groups.len(), COUNT * SECTIONS.len());
    assert_eq!(groups[TERRAIN_TAB].0, "Terrain");
    assert_eq!(groups[WALLPAPER].0, "Wallpaper");
    let mut seen = std::collections::HashSet::new();
    for (group, cards) in groups.iter() {
        let mut local = std::collections::HashSet::new();
        for &key in cards {
            assert!(local.insert(key));
            if *group == "Attachments"
                && let Some(id) = items::pickup(key)
            {
                assert!(mountable(id));
                if !matches!(id, 27 | 33) {
                    continue;
                }
            }
            assert!(seen.insert(key), "{key}");
        }
    }
    for (key, _) in items::CARDS.iter() {
        assert!(seen.contains(key.as_str()));
    }
    for (key, _) in workshop::LIBRARY.snapshot().iter() {
        assert!(seen.contains(key.as_str()));
    }
    for key in crate::town_land::PROPS.snapshot().iter() {
        assert!(seen.contains(key), "{key}");
    }
    assert_eq!(category("Workshop/Wardrobe/Weapons/Steel Sword"), "Weapons");
    assert_eq!(category("Workshop/Parts/bow"), "Archery");
    assert_eq!(category("Workshop/Imports/cabinet-123/cabinet"), "Storage");
}

#[test]
fn container_routes() {
    let groups = GROUPS.snapshot();
    let cards = |section: &str, name: &str| {
        &groups
            .iter()
            .enumerate()
            .find(|(i, (g, _))| SECTIONS[i / COUNT] == section && label(g) == name)
            .unwrap()
            .1
            .1
    };
    for stem in [
        "backpack",
        "beltbag",
        "scoutbag",
        "trailbag",
        "rangerbag",
        "porterbag",
    ] {
        assert_eq!(category(&format!("Workshop/Game/assets/{stem}")), "Packs");
    }
    for stem in ["pixchest", "jewelcase", "crate"] {
        assert_eq!(
            category(&format!("Workshop/Game/assets/{stem}")),
            "Containers"
        );
    }
    let bags = cards("Clothing", "Containers");
    let boxes = cards("Items", "Containers");
    let gear = cards("Gear", "Attachments");
    for k in [
        "Pickup Backpack",
        "Pickup Waist pack",
        "Pickup Scout pack",
        "Pickup Trail pack",
        "Pickup Ranger pack",
        "Pickup Porter pack",
    ] {
        assert!(bags.contains(&k) && !boxes.contains(&k));
    }
    for k in ["Crate", "Chest", "Pickup Jewelry box"] {
        assert!(boxes.contains(&k) && !bags.contains(&k));
    }
    for (k, id) in items::CARDS.iter() {
        assert_eq!(gear.contains(&k.as_str()), mountable(*id));
    }
}
pub(crate) const MENU_SECTIONS: [&str; 12] = [
    "Entities", "Environment", "Agriculture", "Construction",
    "Furniture & fixtures", "Equipment", "Appearance", "Resources",
    "Consumables", "Transportation", "Prefabs", "Development",
];
pub(crate) const MENU_TERRAIN: usize = 1;
pub(crate) const MENU_WALLPAPER: usize = 2;

#[derive(Clone, Copy)]
pub(crate) enum MenuCard {
    Asset(&'static str),
    Variants(&'static str, usize),
    Back(&'static str, usize),
}

pub(crate) struct MenuPage {
    pub section: usize,
    pub title: &'static str,
    pub cards: Vec<MenuCard>,
    pub visible: bool,
}

fn menu_page(section: usize, title: &'static str, visible: bool) -> MenuPage {
    MenuPage {
        section,
        title,
        cards: Vec::new(),
        visible,
    }
}

fn menu_location(key: &str, old_group: &'static str) -> (usize, &'static str) {
    // Tool interactions rely on the terrain shortcut's page identity.
    if matches!(key, "Raise" | "Dig" | "Flatten" | "Grass" | "Sand" | "Path") {
        return (1, "Terrain");
    }
    if let Some(path) = crate::capabilities::path(key) {
        let mut parts = path.split('/');
        if let Some(section) = parts.next().and_then(|s| MENU_SECTIONS.iter().position(|n| *n == s)) {
            return (section, parts.next().filter(|s| !s.is_empty()).unwrap_or("Other"));
        }
    }
    // Infer the section for older Workshop placements and future imports.
    let section = match old_group {
        "Animals" | "People" => 0,
        "Trees" | "Plants" | "Rocks" | "Water" | "Terrain" => 1,
        "Farming" => 2,
        "Floors" | "Walls" | "Doors" | "Roofs" | "Supports" | "Defense" => 3,
        "Furniture" | "Storage" | "Kitchen" | "Lighting" | "Decor" | "Utilities" => 4,
        "Weapons" | "Archery" | "Armor" | "Shields" | "Boots" | "Gloves" | "Tools"
        | "Attachments" | "Packs" | "Restraints" => 5,
        "Outfits" | "Garments" | "Capes" | "Hats" | "Hoods" | "Hair" | "Jewelry" | "Glasses" => 6,
        "Timber" | "Crafting" | "Carcasses" | "Catches" | "Materials" => 7,
        "Food" | "Drinks" | "Medicine" => 8,
        "Carts" => 9,
        "Buildings" | "Rooms" | "Scenes" => 10,
        _ => 11,
    };
    (section, old_group)
}

pub(crate) static MENU_PAGES: Live<Vec<MenuPage>> = Live::new(|| {
    let mut pages = vec![
        menu_page(3, "Walls", true),
        menu_page(1, "Terrain", true),
        menu_page(4, "Wallpaper", true),
    ];
    let mut keys = std::collections::HashSet::new();
    let mut variant_families = std::collections::BTreeMap::<&str, Vec<(&str, usize)>>::new();
    let mut placements = std::collections::BTreeMap::<&str, usize>::new();

    // Attachments duplicates IDs already listed under their primary group. Keep their placement
    // once. Reusable capability and inventory code still decides socket compatibility.
    for (group, cards) in GROUPS.snapshot().iter() {
        for &key in cards {
            if !keys.insert(key) {
                continue;
            }
            let (section, title) = menu_location(key, group);
            let page = pages.iter().position(|p| p.section == section && p.title == title)
                .unwrap_or_else(|| {
                    let index = pages.len();
                    pages.push(menu_page(section, title, true));
                    index
                });
            let family = crate::capabilities::variant_of(key)
                .or_else(|| (title == "People" && !matches!(key, "Villager" | crate::town_species::GOBLIN)).then_some("Villager"));
            match family {
                Some(parent) if parent != key => {
                    variant_families.entry(parent).or_default().push((key, page));
                }
                _ => {
                    placements.insert(key, page);
                    pages[page].cards.push(MenuCard::Asset(key));
                }
            }
        }
    }

    for (parent, cards) in variant_families {
        let Some(&page) = placements.get(parent) else {
            for (key, page) in cards {
                pages[page].cards.push(MenuCard::Asset(key));
            }
            continue;
        };
        let mut variants = menu_page(pages[page].section, pages[page].title, false);
        variants.cards.push(MenuCard::Back(parent, page));
        variants.cards.extend(cards.into_iter().map(|(key, _)| MenuCard::Asset(key)));
        let tab = pages.len();
        pages.push(variants);
        let cards = &mut pages[page].cards;
        let position = cards.iter().position(|card| matches!(card, MenuCard::Asset(key) if *key == parent)).unwrap();
        cards.insert(position + 1, MenuCard::Variants(parent, tab));
    }
    pages
});

pub(crate) fn menu_tabs(section: usize) -> impl Iterator<Item = usize> {
    let pages = MENU_PAGES.snapshot();
    (0..pages.len()).filter(move |&tab| {
        let page = &pages[tab];
        page.section == section && page.visible && (!page.cards.is_empty() || tab == MENU_WALLPAPER)
    })
}

#[test]
fn build_menu_taxonomy_preserves_every_registered_action() {
    use std::collections::HashSet;
    for id in 0..items::PICKUP_KEYS.len() {
        assert_eq!(crate::capabilities::item_has(id, "attach"), mountable(id), "pack socket {id}");
    }
    let expected: HashSet<_> = GROUPS.snapshot().iter().flat_map(|(_, keys)| keys.iter().copied()).collect();
    let mut actual = HashSet::new();
    let pages = MENU_PAGES.snapshot();
    for (index, page) in pages.iter().enumerate() {
        assert!(page.section < MENU_SECTIONS.len());
        for card in &page.cards {
            match *card {
                MenuCard::Asset(key) => assert!(actual.insert(key), "Duplicate placement {key}"),
                MenuCard::Variants(key, tab) => {
                    assert!(page.visible && !pages[tab].visible);
                    assert!(matches!(pages[tab].cards.first(), Some(MenuCard::Back(parent, back)) if *parent == key && *back == index));
                }
                MenuCard::Back(_, tab) => assert!(!page.visible && pages[tab].visible),
            }
        }
    }
    assert_eq!(actual, expected);
    assert_eq!(pages[MENU_TERRAIN].title, "Terrain");
    assert!(matches!(pages[MENU_TERRAIN].cards.first(), Some(MenuCard::Asset("Raise"))));
    assert_eq!(pages[MENU_WALLPAPER].title, "Wallpaper");
    let people = menu_tabs(0).find(|&tab| pages[tab].title == "People").unwrap();
    let base: Vec<_> = pages[people].cards.iter().filter_map(|card| match *card {
        MenuCard::Asset(key) => Some(key),
        _ => None,
    }).collect();
    assert_eq!(base.first(), Some(&"Villager"));
    assert!(base.iter().skip(1).all(|key| *key == crate::town_species::GOBLIN));
}
