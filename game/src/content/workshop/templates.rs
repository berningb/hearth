//! Workshop publishes resolved fields in one atomic file. No paths come from save IDs.
use crate::vault::Live;
use serde_json::Value;

fn decode(bytes: &[u8]) -> Option<Value> {
    let mut doc: Value = serde_json::from_slice(bytes).ok()?;
    (doc["version"].as_u64() == Some(1) && doc["runtime"].is_object())
        .then(|| doc["runtime"].take())
}

pub(crate) static LIVE: Live<Value> = Live::new(|| {
    if !cfg!(test)
        && let Some(root) = crate::workshop::library_root()
        && let Some(bytes) =
            crate::workshop::read_local(&root.join("Game/templates.json"), 4_194_304)
        && let Some(rows) = decode(&bytes)
    {
        return rows;
    }
    decode(include_bytes!("../../../definitions/defaults.json")).expect("bundled templates")
});

pub(crate) fn flag(key: &str, name: &str, fallback: bool) -> bool {
    LIVE.snapshot()
        .get(key)
        .and_then(|r| r.get(name))
        .and_then(Value::as_bool)
        .unwrap_or(fallback)
}
fn checked(name: &str, value: f32) -> Option<f32> {
    let bounds = match name {
        "mass_kg" => 0.001..=50.,
        "sight_multiplier" => 0.25..=3.,
        "armor_scale" => 0.25..=2.,
        "draft" => 0.25..=1.5,
        "jump_height" => 0.1..=2.,
        "step_seconds" => 0.25..=3.,
        "climb_limit" => 0.0..=1.5,
        "light_multiplier" => 0.0..=2.,
        "mounted_speed_multiplier" => 0.5..=1.5,
        "capacity" | "hunger_restore" => 1.0..=100.,
        "icon_scale" => 0.55..=1.,
        _ => return None,
    };
    bounds.contains(&value).then_some(value)
}
pub(crate) fn number(key: &str, name: &str, fallback: f32) -> f32 {
    LIVE.snapshot()
        .get(key)
        .and_then(|r| r.get(name))
        .and_then(Value::as_f64)
        .and_then(|v| checked(name, v as f32))
        .unwrap_or(fallback)
}
pub(crate) fn title(key: &str) -> Option<&'static str> {
    LIVE.snapshot()
        .get(key)?
        .get("display_name")?
        .as_str()
        .filter(|v| {
            !v.trim().is_empty() && v.chars().count() <= 24 && !v.chars().any(char::is_control)
        })
        .map(crate::vault::intern)
}

#[test]
fn template_contract() {
    assert!(decode(b"{}").is_none());
    assert!(decode(br#"{"version":2,"runtime":{}}"#).is_none());
    assert!(checked("mass_kg", -1.).is_none());
    assert!(checked("capacity", f32::NAN).is_none());
    assert!(LIVE.snapshot().as_object().unwrap().len() >= 484);
    assert_eq!(
        number("Workshop/Game/assets/goblin", "sight_multiplier", 0.),
        1.15
    );
    assert!(!flag("Workshop/Game/assets/goblin", "wear_outfit", true));
    assert_eq!(
        number("Workshop/Imports/courser-f0c8215/courser", "draft", 0.),
        0.91
    );
    assert_eq!(number("unknown", "capacity", 17.), 17.);
    assert_eq!(number("Pickup Apple", "mass_kg", 0.), 0.2);
    assert_eq!(number("Chest", "capacity", 0.), 48.);
    assert_eq!(
        number("Workshop/Game/assets/coveredwagon", "capacity", 0.),
        12.
    );
    assert!(flag("Workshop/Game/assets/ashfall", "carry_rider", false));
    assert_eq!(number("Pickup Grain", "hunger_restore", 0.), 65.);
    assert!(
        LIVE.snapshot()
            .as_object()
            .unwrap()
            .values()
            .all(|row| row["build_enabled"] == true)
    );
}
