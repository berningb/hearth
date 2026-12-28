// Stable card keys in atlas order. Never derive positions from the live library sort.
use super::*;
const KEYS: &[&str] = &[
    "Cottage",
    "Bakery",
    "Inn",
    "Market",
    "Workshop",
    "Tower",
    "Keep",
    "Room",
    "Bedroom",
    "Kitchen",
    "Lounge",
    "Library",
    "Floor",
    "Balcony",
    "Stairs",
    "Ladder",
    "Wall",
    "Open wall",
    "Railing",
    "Fence",
    "Door",
    "Window",
    "Opening",
    "Casement",
    "Curtains",
    "Stakes",
    "Palisade",
    "Gate",
    "Well",
    "Outhouse",
    "Bench",
    "Table",
    "Sofa",
    "Chair",
    "Bed",
    "Desk",
    "Counter",
    "Shelf",
    "Cabinet",
    "Closet",
    "Stove",
    "Bowl",
    "Mug",
    "Lamp",
    "Lantern",
    "Vase",
    "Plant",
    "Rug",
    "Chest",
    "Bridge",
    "Saw",
    "Knife",
    "Hammer",
    "Wood",
    "Grain",
    "Tree",
    "Apple tree",
    "Pine",
    "Fir",
    "Maple",
    "Bush",
    "Red berry bush",
    "Blueberry bush",
    "Blackberry bush",
    "Flowers",
    "Lily",
    "Sedge",
    "Rock",
    "Water",
    "Grass",
    "Sand",
    "Path",
    "Raise",
    "Dig",
    "Flatten",
    "Hare",
    "Villager",
    "Crate",
    "Workshop/Parts/stonepost/stonepost",
    "Workshop/Parts/oakpost/oakpost",
    "Workshop/Parts/peaked0/peaked0",
    "Workshop/Parts/peaked1/peaked1",
    "Workshop/Parts/peaked2/peaked2",
    "Workshop/Parts/peaked3/peaked3",
    "Workshop/Parts/peaked4/peaked4",
    "Workshop/Parts/peaked5/peaked5",
    "Workshop/Parts/ridge0/ridge0",
    "Workshop/Parts/ridge1/ridge1",
    "Workshop/Parts/ridge2/ridge2",
    "Workshop/Parts/ridge3/ridge3",
    "Workshop/Parts/ridge4/ridge4",
    "Workshop/Parts/ridge5/ridge5",
    "Workshop/Parts/pediment/pediment",
    "Workshop/Parts/stonecrest/stonecrest",
    "Workshop/Parts/woodcrest/woodcrest",
    "Workshop/Parts/braced/braced",
    "Workshop/Parts/crownbar/crownbar",
    "Workshop/Parts/header/header",
    "Workshop/Parts/ironpost/ironpost",
    "Workshop/Parts/logpillar/logpillar",
    "Workshop/Parts/curvefloor/curvefloor",
    "Workshop/Parts/cutfloor/cutfloor",
    "Workshop/Parts/block/block",
    "Workshop/Parts/curveband/curveband",
    "Workshop/Game/assets/curves",
    "Workshop/Parts/curvewall/curvewall",
    "Workshop/Parts/cutband/cutband",
    "Workshop/Parts/cutwall/cutwall",
    "Workshop/Game/assets/earthblock",
    "Workshop/Parts/lowwall/lowwall",
    "Workshop/Parts/stonerail/stonerail",
    "Workshop/Parts/roundpost/roundpost",
    "Workshop/Parts/bastion/bastion",
    "Workshop/Parts/fortgate/fortgate",
    "Workshop/Game/assets/fragments",
    "Workshop/Reliefs/Lake-1-0566892/Lake-1-0566892",
    "Workshop/Scenes/Layout-03227d3/Scene",
    "Workshop/Scenes/Market-c4b1ea5/Scene",
    "Workshop/Scenes/Orchard-lane-875e9ee/Scene",
    "Workshop/Scenes/Willow-Row-d3a5fea/Scene",
    "Workshop/Game/assets/mossring",
    "Workshop/Game/assets/orchardbed",
    "Workshop/Parts/stovecap/stovecap",
    "Workshop/Parts/stovepipe/stovepipe",
    "Workshop/Wardrobe/Equipment/Miners Lamp",
    "Workshop/Parts/house/house",
    "Workshop/Parts/forttower/forttower",
    "Workshop/Parts/woodrail/woodrail",
    "Workshop/Game/assets/support",
    "Workshop/Parts/tower/tower",
    "Grain Grinder",
    "Fireplace",
    "Firepit",
];

pub(super) fn sheet() -> Image {
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    Image::from_buffer(
        include_bytes!("../../../assets/icons/ui/build-icons.png"),
        ImageType::Extension("png"),
        CompressedImageFormats::NONE, true, ImageSampler::linear(), default(),
    ).expect("embedded builder icons")
}

fn index(name: &str) -> Option<usize> {
    static TILES: std::sync::LazyLock<std::collections::HashMap<&str, usize>> =
        std::sync::LazyLock::new(|| KEYS.iter().enumerate().map(|(i, &k)| (k, i)).collect());
    let key = match name {
        "Crafting Bench" => "Table",
        "Spinner" => "Grain Grinder",
        "Cotton" => "Grain",
        "Workshop/Parts/bowl/bowl" => "Bowl",
        "Workshop/Game/assets/palisade" => "Palisade",
        "Workshop/Parts/mug/mug" => "Mug",
        _ => name,
    };
    TILES.get(key).copied()
}

impl Icons {
    fn building_tile(&self, i: usize) -> (Handle<Image>, Rect) {
        let min = vec2((i % 10) as f32, (i / 10) as f32) * TILE as f32;
        (self.2.clone(), Rect { min, max: min + Vec2::splat(TILE as f32) })
    }

    // Keep model previews for newly imported assets and custom Studio slots.
    pub(crate) fn build(&self, name: &str) -> Option<(Handle<Image>, Rect)> {
        if let Some(tile) = self.addition(name) { return Some(tile); }
        if name == "Cotton" { return self.item(crate::inventory::COTTON); }
        if matches!(name, "Fence Gate" | "Crafting Bench" | "Spinner") {
            return Some((self.0.clone(), self.rect(name)?));
        }
        let parent = crate::capabilities::variant_of(name);
        if let Some(i) = index(name).or_else(|| parent.and_then(index)) {
            return Some(self.building_tile(i));
        }
        if let Some(id) = items::pickup(name).or_else(|| parent.and_then(items::pickup)) {
            return self.item(id);
        }
        Some((self.0.clone(), self.rect(name)?))
    }
}

#[test]
fn construction_sheet_covers_current_cards_and_tools() {
    let im = sheet();
    assert_eq!((im.width(), im.height()), (10 * TILE, 14 * TILE));
    let icons = Icons::default();
    for (i, name) in KEYS.iter().enumerate() {
        assert_eq!(index(name), Some(i));
        let tile = icons.build(name).unwrap().1;
        assert!(tile.max.y <= im.height() as f32);
    }
    for (_, keys) in town_ui::categories::GROUPS.snapshot().iter() {
        for &key in keys {
            if key != "Fence Gate" && !key.starts_with("Workshop/") && !key.starts_with("Studio ") && items::pickup(key).is_none() {
                assert!(index(key).is_some() || icons.addition(key).is_some(), "missing {key}");
            }
        }
    }
}
