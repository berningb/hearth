//! Reusable game capabilities compiled from definitions/capabilities.py.
//! Match exact saved IDs for gameplay. Visual aliases share browsing metadata only.
use serde::Deserialize;
use std::{
    collections::{BTreeMap, HashMap},
    sync::LazyLock,
};

#[derive(Deserialize)]
struct Profile {
    path: String,
    grants: BTreeMap<String, String>,
    display: Option<String>,
    variant: Option<String>,
    capacity: Option<u32>,
}
#[derive(Deserialize)]
struct Registry {
    assets: HashMap<String, Profile>,
    aliases: HashMap<String, String>,
}
static LIBRARY: LazyLock<Registry> = LazyLock::new(|| {
    serde_json::from_str(include_str!("capability_catalog.json"))
        .expect("bundled Hearth capability profiles")
});
fn lookup(key: &str) -> Option<&'static Profile> {
    LIBRARY
        .assets
        .get(key)
        .or_else(|| LIBRARY.assets.get(LIBRARY.aliases.get(key)?))
}
pub(crate) fn path(key: &str) -> Option<&'static str> {
    Some(&lookup(key)?.path)
}
pub(crate) fn display(key: &str) -> Option<&'static str> {
    lookup(key)?.display.as_deref()
}
// Model aliases are duplicate representations. Authored variants remain distinct choices.
pub(crate) fn alias_of(key: &str) -> Option<&'static str> {
    LIBRARY.aliases.get(key).map(String::as_str)
}
pub(crate) fn variant_of(key: &str) -> Option<&'static str> {
    lookup(key)?.variant.as_deref().or_else(|| alias_of(key))
}

// Only these flags have live Workshop controls. Conditions (reach, occupancy,
// cooldowns, death, decor mode, etc.) remain with the action handlers.
fn enabled(key: &str, ability: &str) -> bool {
    match ability {
        "carry_rider" | "pull_cart" | "accept_feed" | "tie" | "jump" | "ride" | "wear_outfit"
        | "roam" => crate::templates::flag(key, ability, true),
        _ => true,
    }
}
pub(crate) fn has(key: &str, ability: &str) -> bool {
    LIBRARY
        .assets
        .get(key)
        .is_some_and(|p| p.grants.contains_key(ability) && enabled(key, ability))
}
pub(crate) fn item_has(id: usize, ability: &str) -> bool {
    crate::items::PICKUP_KEYS.get(id).is_some_and(|key| has(key, ability))
}
pub(crate) fn resident_flag(key: &str, ability: &str, fallback: bool) -> bool {
    // Newly imported residents have a native profile before the next catalog build.
    if LIBRARY.assets.contains_key(key) {
        has(key, ability)
    } else {
        crate::templates::flag(key, ability, fallback)
    }
}
pub(crate) fn furniture_capacity(key: &str) -> u32 {
    let units = match key {
        // Retain old map object names. A Workshop alias is never a furniture ID.
        "Bookcase" => 16,
        "Box" => 20,
        "Cupboard" => 32,
        "Wardrobe" => 48,
        "Seed basket" => 8,
        "Bird feeder" => 5,
        _ => match LIBRARY
            .assets
            .get(key)
            .filter(|p| p.grants.contains_key("store"))
            .and_then(|p| p.capacity)
        {
            Some(n) => n,
            None => return 0,
        },
    };
    crate::templates::number(key, "capacity", units as f32).round() as u32
}
pub(crate) fn describe(key: &str) -> String {
    let Some(p) = LIBRARY.assets.get(key) else {
        return String::new();
    };
    let mut lines = Vec::new();
    if let Some(parent) = &p.variant {
        lines.push(format!(
            "Model family — {}",
            display(parent).unwrap_or_else(|| parent.rsplit('/').next().unwrap_or(parent))
        ));
    }
    for (ability, source) in &p.grants {
        let state = if enabled(key, ability) {
            ""
        } else {
            " (disabled)"
        };
        let mut label = ability.replace('_', " ");
        label[..1].make_ascii_uppercase();
        lines.push(format!("{label}{state} — {source}"));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_profiles_and_model_variants_resolve() {
        assert_eq!(LIBRARY.assets.len(), 582);
        assert_eq!(variant_of("Apple tree"), Some("Tree"));
        for key in ["Red berry bush", "Blueberry bush", "Blackberry bush"] {
            assert_eq!(variant_of(key), Some("Bush"));
            assert!(has(key, "pick_berries") && has(key, "search_bush"));
        }
        assert_eq!(LIBRARY.aliases.len(), 126);
        for (key, p) in &LIBRARY.assets {
            assert!(!p.grants.is_empty(), "{key}");
            if let Some(v) = &p.variant {
                assert_eq!(path(key), path(v));
                assert_eq!(variant_of(v), None);
            }
        }
        for (alias, key) in &LIBRARY.aliases {
            assert!(path(alias).is_some());
            assert_eq!(path(alias), path(key));
            assert!(!has(alias, "pick_up") && !has(alias, "sit"));
            assert_eq!(furniture_capacity(alias), 0);
        }
        for (key, _) in crate::items::CARDS.iter() {
            assert!(has(key, "pick_up"), "missing pickup {key}");
        }
        assert!(!has("Workshop/Wardrobe/Weapons/Steel Sword", "attack"));
        assert!(has("Pickup Sword", "attack"));
        assert!(has("Pickup Axe", "chop"));
        for id in 0..=crate::items::PICKUP_KEYS.len() {
            assert_eq!(item_has(id, "break_window"), matches!(id, 0 | crate::inventory::SWORD));
            assert_eq!(item_has(id, "attack"), matches!(id, 0 | crate::inventory::SWORD | crate::inventory::STAFF | crate::inventory::STICK | crate::inventory::KNIFE | crate::inventory::SPEAR));
        }
    }
    #[test]
    fn capabilities_compose_without_leaking_between_siblings() {
        assert!(has("Bench", "sit") && has("Bench", "store"));
        assert!(has("Chair", "sit") && !has("Chair", "store"));
        assert_eq!(furniture_capacity("Bench"), 8);
        assert_eq!(furniture_capacity("Chest"), 48);
        assert_eq!(furniture_capacity("Bookcase"), 16);
        assert_eq!(furniture_capacity("Workshop/Game/assets/dray"), 0);
        assert_eq!(furniture_capacity("Pickup Chest"), 0);
        assert!(has("Stool", "sit"));
        assert!(has("Table", "craft_at_table") && !has("Desk", "craft_at_table"));
        for k in ["Maple", "Tree", "Apple tree", "Pine", "Fir"] {
            assert!(has(k, "fell"));
            assert_eq!(has(k, "pick_apple"), matches!(k, "Maple" | "Tree" | "Apple tree"));
        }
        assert!(has("Villager", "wear_outfit"));
        assert!(!has(crate::town_species::GOBLIN, "wear_outfit"));
        assert!(has(crate::town_species::GOBLIN, "ride"));
        assert!(!has("unknown", "ride"));
        assert!(resident_flag("new resident", "ride", true));
    }
}
