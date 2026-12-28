use super::{COLS, Icons, TILE, atlas_rows};
use crate::{
    items,
    town_ui::{
        card_label,
        categories::{COUNT, GROUPS, SECTIONS, label},
    },
    workshop,
};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
};
use serde_json::json;

fn library_file(key: &str) -> Option<String> {
    let root = workshop::library_root()?;
    workshop::LIBRARY.snapshot().iter().find(|(id, _)| id == key).and_then(|(_, path)| {
        path.strip_prefix(&root)
            .ok()
            .map(|rel| format!("library/{}", rel.to_string_lossy().replace('\\', "/")))
    })
}

fn source(key: &str) -> Option<String> {
    if key.starts_with("Workshop/") {
        return library_file(key);
    }
    let name = match key {
        "Pickup Backpack" => "backpack",
        "Pickup Waist pack" => "beltbag",
        "Pickup Scout pack" => "scoutbag",
        "Pickup Trail pack" => "trailbag",
        "Pickup Ranger pack" => "rangerbag",
        "Pickup Porter pack" => "porterbag",
        "Pickup Jewelry box" => "jewelcase",
        "Pickup Bedroll" => "bedroll",
        "Pickup Water cup" => "watercup",
        "Pickup Canteen" => "canteen",
        "Pickup Apple" => "apple",
        "Pickup Berries" => "berries",
        "Pickup Blueberries" => "blueberries",
        "Pickup Blackberries" => "blackberries",
        "Pickup Flour" => "flour",
        "Pickup Bread" => "bread",
        "Pickup Cooked Meat" => "cooked_meat",
        "Grain Grinder" => "grain_grinder",
        "Fireplace" => "fireplace",
        "Firepit" => "firepit",
        "Pickup Cloth" | "Pickup String" => "bandage_roll",
        "Pickup Cotton" => "berries",
        "Pickup Sword" => "sword",
        "Pickup Axe" => "axe",
        "Pickup Fishing rod" => "fishing_rod",
        "Pickup Fishing bait" => "bait",
        "Pickup Amber ring" => "amber",
        "Cabinet" => "cabinet",
        "Closet" => "closet",
        "Chest" => "pixchest",
        "Pickup Torch" | "Crate" | "Pickup Rock" => {
            let stem = key.trim_start_matches("Pickup ").to_lowercase();
            return workshop::LIBRARY.snapshot()
                .iter()
                .find(|(k, _)| k.ends_with(&format!("/{stem}")))
                .and_then(|(k, _)| library_file(k));
        }
        _ => return None,
    };
    library_file(&format!("Workshop/Game/assets/{name}"))
}

pub(crate) fn catalog(icons: &Icons) -> serde_json::Value {
    let mut cards = Vec::new();
    for (i, (group, keys)) in GROUPS.snapshot().iter().enumerate() {
        for &key in keys {
            let Some(rect) = icons.rect(key) else {
                continue;
            };
            let kind = if items::pickup(key).is_some() {
                "Pickup"
            } else if key.starts_with("Workshop/") {
                "Scenery"
            } else {
                "Build"
            };
            cards.push(json!({"section":SECTIONS[i/COUNT],"category":label(group),"name":card_label(key),
                "key":key,"kind":kind,"file":source(key),"x":rect.min.x as u32/TILE,"y":rect.min.y as u32/TILE}));
        }
    }
    json!({"cards":cards,"columns":COLS,"rows":atlas_rows(),"tile":TILE})
}

// Only publish generated previews, never overwrite Workshop sources or map data.
pub(super) fn export_library(c: &mut Commands, icons: &Icons) {
    let Some(root) = workshop::library_root().filter(|r| r.is_dir()) else {
        return;
    };
    let dir = root.join("HearthBuild");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let mut data = catalog(icons);
    // Native wildlife is previewable but is never a building placement tool.
    let cards = data["cards"].as_array_mut().unwrap();
    for name in ["Wolf", "Bear"] {
        if let Some(mut card) = cards.iter().find(|c| c["name"] == format!("{name} carcass")).cloned() {
            card["name"] = name.into();
            card["key"] = name.into();
            card["category"] = "Animals".into();
            card["section"] = "World".into();
            card["kind"] = "Animal".into();
            cards.push(card);
        }
    }
    let bytes = serde_json::to_vec(&data).unwrap();
    c.spawn(Screenshot::image(icons.0.clone()))
        .observe(move |ev: Trigger<ScreenshotCaptured>| {
            let image = ev.event().0.clone();
            let dir = dir.clone();
            let bytes = bytes.clone();
            std::thread::spawn(move || {
                let Ok(img) = image.try_into_dynamic() else {
                    return;
                };
                let tmp = dir.join("cards.next.png");
                if img.save(&tmp).is_err() {
                    warn!("Cannot write Workshop previews");
                    return;
                }
                let data = dir.join("catalog.next");
                if std::fs::write(&data, bytes)
                    .and_then(|_| std::fs::rename(tmp, dir.join("cards.png")))
                    .and_then(|_| std::fs::rename(data, dir.join("catalog.json")))
                    .is_err()
                {
                    warn!("Cannot refresh Workshop catalog");
                }
            });
        });
}

#[test]
fn native_catalog_maps_every_build_card() {
    let data = catalog(&Icons::default());
    let cards = data["cards"].as_array().unwrap();
    assert_eq!(cards.len(), GROUPS.snapshot().iter().map(|g| g.1.len()).sum::<usize>());
    for card in cards {
        let key = card["key"].as_str().unwrap();
        assert!(Icons::default().rect(key).is_some(), "{key}");
    }
}
