use super::*;
use inventory::Loot;
use std::path::PathBuf;
pub fn folder() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default()
        .join("Hearth")
}
pub fn restore_inventory(f: &mut Fighter, old: &Fighter) {
    f.bag = old.bag.clone();
    f.arrows = old.arrows;
    f.bandages = old.bandages;
    f.bait = old.bait;
    f.berries = old.berries;
    f.blueberries = old.blueberries;
    f.blackberries = old.blackberries;
    f.wood[inventory::STICK - inventory::LOG] = old.wood[inventory::STICK - inventory::LOG];
    f.gear = old.gear;
    f.pack_wear = old.pack_wear.clone();
    f.durability = old.durability;
    f.weapon = old.weapon;
}
#[derive(serde::Serialize, serde::Deserialize)]
struct Snapshot {
    bins: [Vec<Loot>; 3],
    bag: Vec<Option<usize>>,
    arrows: u16,
    bandages: u8,
    #[serde(default)]
    sticks: Option<u16>,
    pack_wear: Vec<u8>,
    durability: [u8; 5],
    selected: usize,
}
impl Snapshot {
    fn matches(&self, y: &Yard) -> bool {
        let f = &y.f[0];
        self.bag == f.bag
            && self.arrows == f.arrows
            && self.bandages == f.bandages
            && self.sticks == Some(f.wood[inventory::STICK - inventory::LOG])
            && self.pack_wear == f.pack_wear
            && self.durability == f.durability
            && self.selected == y.selected
            && self.bins == y.crates.bins
    }
    fn capture(y: &Yard) -> Self {
        let f = &y.f[0];
        Self {
            bins: y.crates.bins.clone(),
            bag: f.bag.clone(),
            arrows: f.arrows,
            bandages: f.bandages,
            sticks: Some(f.wood[inventory::STICK - inventory::LOG]),
            pack_wear: f.pack_wear.clone(),
            durability: f.durability,
            selected: y.selected,
        }
    }
    fn apply(self, y: &mut Yard) -> bool {
        if self.bag.len()!=26 || self.pack_wear.len()<20 || self.selected >= 5
            || self.bag.iter().flatten().any(|&i| i > 10 && i != inventory::STICK && items::armor_slot(i).is_none())
            || self.bag.iter().filter(|&&i| i == Some(inventory::STICK)).count()
                != usize::from(self.sticks.unwrap_or(0) > 0)
            || !matches!(self.bag[25], None | Some(0 | 1 | 4))
            || (0..5).any(|i| {
                self.bag[20 + i].is_some() != (self.durability[i] > 0)
                    || self.bag[20 + i].is_some_and(|id| items::armor_slot(id) != Some(i))
                    || self.durability[i] > 3
            })
            || self
                .bins
                .iter()
                .flatten()
                .any(|v| (v.item > 10 && v.item != inventory::STICK && items::armor_slot(v.item).is_none()) || v.qty == 0 || v.wear > 3)
        {
            return false;
        }
        let f = &mut y.f[0];
        f.bag = self.bag;
        f.weapon = f.bag[25].unwrap_or(3);
        f.pack_wear = self.pack_wear;
        f.pack_wear.resize(26,0);
        f.hand_home=self.selected;
        f.durability = self.durability;
        f.gear = (0..5)
            .filter(|&i| f.durability[i] > 0)
            .fold(0, |v, i| v | (1 << i));
        f.arrows = self.arrows;
        f.bandages = self.bandages;
        f.wood[inventory::STICK - inventory::LOG] = self.sticks.unwrap_or(0);
        y.selected = self.selected;
        y.crates.bins = self.bins;
        if self.sticks.is_none() && !f.receive(inventory::STICK, 2, None) {
            y.crates.bins[1].push(Loot {
                fish: None,
                pack: None,
                item: inventory::STICK,
                qty: 2,
                origin: 0,
                wear: 0,
            });
        }
        true
    }
}
#[derive(Resource)]
pub struct Save {
    path: Option<PathBuf>,
    prior: Snapshot,
    retry_at: Option<std::time::Instant>,
}
impl Save {
    pub fn load(y: &mut Yard, testing: bool) -> Self {
        // Only a real Yard session gets a starter supply. Town also uses Yard for UI.
        if !testing { y.f[0].receive(inventory::STICK,2,Some(19)); }
        let mut path = (!testing).then(|| folder().join("yard-storage.json"));
        if let Some(file) = &path
            && file.exists()
            && !std::fs::read(file)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Snapshot>(&bytes).ok())
                .is_some_and(|s| s.apply(y))
        {
            path = None;
            y.armor_notice = "Storage unreadable. Autosave disabled".into();
            y.armor_timer = 8.;
        }
        Self {
            path,
            prior: Snapshot::capture(y),
            retry_at: None,
        }
    }
}
pub fn autosave(mut save: ResMut<Save>, mut y: ResMut<Yard>) {
    save_if_changed(&mut save, &mut y, std::time::Instant::now());
}

fn save_if_changed(save: &mut Save, y: &mut Yard, now: std::time::Instant) {
    let Some(file) = &save.path else {
        return;
    };
    if save.prior.matches(y) {
        save.retry_at = None;
        return;
    }
    if save.retry_at.is_some_and(|deadline| now < deadline) {
        return;
    }
    let next = Snapshot::capture(y);
    let temp = file.with_extension("pending");
    let result = std::fs::create_dir_all(file.parent().expect("yard save directory"))
        .and_then(|_| std::fs::write(&temp, serde_json::to_vec(&next)?))
        .and_then(|_| std::fs::rename(&temp, file));
    if result.is_err() {
        y.armor_notice = "Could not save crate contents".into();
        y.armor_timer = 6.;
        // Keep the last committed snapshot until replacement succeeds.
        save.retry_at = Some(now + std::time::Duration::from_secs(1));
        return;
    }
    save.retry_at = None;
    save.prior = next;
}
#[test]
fn legacy_yard_save_gets_sticks_and_consumption_survives_reload() {
    let mut y = Yard::default();
    let mut legacy = serde_json::to_value(Snapshot::capture(&y)).unwrap();
    legacy.as_object_mut().unwrap().remove("sticks");
    for slot in legacy["bag"].as_array_mut().unwrap() {
        if slot.as_u64() == Some(inventory::STICK as u64) {
            *slot = serde_json::Value::Null;
        }
    }
    assert!(serde_json::from_value::<Snapshot>(legacy).unwrap().apply(&mut y));
    assert_eq!(y.f[0].wood[inventory::STICK - inventory::LOG], 2);
    assert!(town_health::splint(&mut y.f[0]));
    let serialized = serde_json::to_vec(&Snapshot::capture(&y)).unwrap();
    let mut loaded = Yard::default();
    assert!(serde_json::from_slice::<Snapshot>(&serialized).unwrap().apply(&mut loaded));
    assert_eq!(loaded.f[0].wood[inventory::STICK - inventory::LOG], 1);
}

#[test]
fn save_round_trip() {
    let mut y = Yard::default();
    y.crates.bins[0].clear();
    y.crates.bins[2].push(Loot { fish: None, pack:None,
        item: 6,
        origin: 20,
        qty: 1,
        wear: 1,
    });
    y.select(0);
    y.f[0].absorb_arrow(1);
    let data = serde_json::to_vec(&Snapshot::capture(&y)).unwrap();
    let mut loaded = Yard::default();
    assert!(
        serde_json::from_slice::<Snapshot>(&data)
            .unwrap()
            .apply(&mut loaded)
    );
    assert!(Snapshot::capture(&y).matches(&loaded));
    assert_eq!(loaded.f[0].weapon, 0);
    loaded.change_mode(true);
    assert!(Snapshot::capture(&y).matches(&loaded));
}

#[test]
fn failed_save_retries_unchanged_inventory_after_backoff() {
    use std::{fs, time::{Duration, Instant}};
    let mut yard = Yard::default();
    let mut save = Save::load(&mut yard, true);
    let dir = std::env::temp_dir().join(format!("hearth-retry-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("yard-storage.json");
    save.path = Some(file.clone());
    let pending = file.with_extension("pending");
    fs::create_dir(&pending).unwrap(); // Force a write failure without touching real saves.
    yard.f[0].arrows += 1;
    let now = Instant::now();
    save_if_changed(&mut save, &mut yard, now);
    assert!(!save.prior.matches(&yard));
    fs::remove_dir(&pending).unwrap();
    save_if_changed(&mut save, &mut yard, now + Duration::from_millis(500));
    assert!(!file.exists());
    save_if_changed(&mut save, &mut yard, now + Duration::from_secs(1));
    let disk: Snapshot = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert!(disk.matches(&yard) && save.prior.matches(&yard));
    assert!(save.retry_at.is_none());
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
}
