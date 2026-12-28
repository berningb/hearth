//! Game-facing inventory actions and condition labels.
pub use hearth_goods::items::*;
use Use::*;

pub fn status(item: usize, wear: u8) -> String {
    match item {
        id if tool(id) => {
            let (left,limit)=condition(wear);
            let grade=if wear & REINFORCED!=0{"Reinforced · "}else{""};
            format!("{grade}{left} of {limit} uses left")
        }
        crate::inventory::COOKED_MEAT if spoiled(item, wear) => "Spoiled".into(),
        crate::inventory::COOKED_MEAT => format!("{}h left", MEAT_LIFETIME - wear),
        id if crate::items::armor_slot(id).is_some() && wear>3=>format!("Durability {}/3 • Wet {}%",wear&3,(wear>>2)*2),
        id if crate::items::armor_slot(id).is_some() => format!("Durability {wear}/3"),
        12 | 18 | 19 | 51..=53 | crate::inventory::BREAD => ["Fresh", "Aging", "Stale", "Hot"][wear.min(3) as usize].into(),
        23 | 34 => format!("{} / 300 ml", wear as u16 * 100),
        28 | 35..=43 if crate::town_harvest::started(item, wear) => "Partly butchered".into(),
        25 => format!("{}/3 rings", crate::carry::ring_count(wear)),
        _ => String::new(),
    }
}

#[test]
fn catalog_ids_and_actions() {
    for (i, d) in CATALOG.iter().enumerate() {
        assert_eq!(i, IDS[i]);
        assert!(!d.inspect.is_empty() && !d.name.is_empty());
        assert!(!NAMES[..i].contains(&d.name));
        assert_eq!(portable(i), matches!(i, 0 | 1 | 4..=96));
    }
    assert_eq!(CATALOG[48].name, "Staff");
    assert!(matches!(CATALOG[48].action, Equip));
    assert_eq!(crate::inventory::STAFF, 48);
}

use super::*;
#[derive(Clone, Copy)]
pub struct Menu {
    pub slot: usize,
    pub item: usize,
    pub pos: Vec2,
}
impl Menu {
    pub fn action(self, row: usize) -> Option<Use> {
        let primary = CATALOG[self.item].action;
        if primary == FishingGear {
            return None;
        }
        match (self.item, row) {
            (crate::inventory::TORCH, 2) if self.slot < crate::inventory::LOOT_START => Some(Mount),
            (crate::inventory::TORCH, 3) if self.slot >= crate::inventory::LOOT_START => Some(Mount),
            (40..=42, 0) if self.slot < crate::inventory::LOOT_START => Some(Release),
            (40..=42, 3) if crate::inventory::grid_cell(self.slot).is_some() => Some(Release),
            (22,3)=>Some(Sew(24)),
            (22,4)=>Some(Sew(29)),
            (22,5)=>Some(Sew(30)),
            (15,4)=>Some(Sew(31)),
            (15,5)=>Some(Sew(32)),
            (16,3)=>Some(Sew(33)),
            (20,3)=>Some(Sew(34)),
            (34,2) if self.slot < crate::inventory::LOOT_START=>Some(Mount),
            (15, 3) => Some(MakeTorch),
            (item, 3) if crate::items::armor_slot(item).is_some() => Some(Repair),
            (12, 3) => Some(Heat),
            (19, 3) => Some(PackFood),
            (19, 4) => Some(ExtractSeeds),
            (item, 3) if crate::inventory::seed_from(item).is_some() => Some(ExtractSeeds),
            (23 | 34, 3) => Some(Fill),
            (23 | 34, 4) => Some(Pour),
            (23 | 34, 5) => Some(Empty),
            (_, 2) if self.slot >= crate::inventory::LOOT_START && !matches!(primary, Equip | Reserved | Ingredient | Build | Carcass) => {
                Some(primary)
            }
            (_, 0)
                if self.slot < crate::inventory::LOOT_START
                    && !matches!(primary, Equip | Fire | Treat | Build | Reserved | Ingredient | Carcass) =>
            {
                Some(primary)
            }
            _ => None,
        }
    }
    pub fn rows(self) -> [&'static str; 6] {
        let def = &CATALOG[self.item];
        let mut rows = [""; 6];
        if self.slot >= crate::inventory::LOOT_START {
            rows[0] = "Take one";
            rows[1] = "Take stack";
            if def.action == Equip {
                rows[2] = "Take and equip";
            }
        } else {
            rows[0] = match def.action {
                Equip if crate::inventory::is_pocket(self.slot) => "Equip",
                Equip => "Unequip",
                Treat => "Treat injury",
                Fire => "Equip bow",
                _ => "Close",
            };
            rows[1] = "Drop one";
            if def.stack {
                rows[2] = "Drop stack";
            }
        }
        for (k, label) in rows.iter_mut().enumerate() {
            if let Some(action) = self.action(k) {
                *label = match action {
                    Release => "Release into water",
                    Process if self.item == 45 => "Make torch (1 stick)",
                    Process => "Make water cup",
                    Dress => "Make 2 bandages",
                    Repair => "Repair +1 (1 cloth)",
                    Drink => "Drink 100 ml",
                    Fill => "Fill at well",
                    Pour => "Pour into carried cup",
                    Empty => "Empty vessel",
                    Open => "Open jewelry box",
                    Sew(24)=>"Sew waist pack",
                    Sew(29)=>"Scout (+1 stick)",
                    Sew(30)=>"Trail (+2 sticks)",
                    Sew(31)=>"Ranger (+1 cloth)",
                    Sew(32)=>"Porter (+2 cloth)",
                    Sew(33)=>"Bedroll (+1 cloth)",
                    Sew(34)=>"Canteen (+1 cloth)",
                    MakeTorch => "Make torch (1 cloth)",
                    Mount => "Attach to backpack",
                    Admire => "Admire ring",
                    Heat => "Heat at stove",
                    PackFood => "Pack ration",
                    ExtractSeeds => "Extract seeds",
                    Eat if self.item == 19 => "Eat apple",
                    Eat if self.item == 51 => "Eat berries",
                    Eat if self.item == 52 => "Eat blueberries",
                    Eat if self.item == 53 => "Eat blackberries",
                    Eat if self.item == crate::inventory::BREAD => "Eat bread",
                    Eat if self.item == crate::inventory::COOKED_MEAT => "Eat cooked meat",
                    Eat if self.item == crate::inventory::EGG => "Eat egg",
                    Eat => "Eat ration",
                    Split => "Split log",
                    Craft if self.item == crate::inventory::BIRD_NEST => "Salvage 2 sticks",
                    Craft if self.item == crate::inventory::LEAF => "Twist 3 leaves into string",
                    Craft => "Craft 3 arrows",
                    Treat => "Take and treat",
                    Fire => "Take and equip bow",
                    _ => "Close",
                }
            }
        }
        rows
    }
    pub fn height(self) -> f32 {
        64. + 34. * (self.rows().iter().rposition(|s| !s.is_empty()).unwrap_or(1) + 1) as f32
    }
}
