use crate::{
    Fighter, carry,
    inventory::{self, BACKPACK, HAND, Loot, WAIST},
    town::Map,
    town_health,
    town_pack::Drop,
};
use bevy::prelude::{Vec3, Vec3Swizzles};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    Slot(usize),
    Bag(usize, usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Equip(usize),
    Unequip,
    Drop(bool),
}

pub(crate) fn destination(item: usize) -> Option<usize> {
    match carry::bag_slot(item) {
        BACKPACK => Some(26),
        WAIST => Some(27),
        _ if crate::items::armor_slot(item).is_some() => crate::items::armor_slot(item).map(|slot| slot + 20),
        _ if inventory::hand_item(item) => Some(HAND),
        _ => None,
    }
}

pub(super) fn take(fighter: &mut Fighter, source: Source, one: bool) -> Option<Loot> {
    match source {
        Source::Slot(slot) => fighter.take_drop(slot, one),
        Source::Bag(bag, slot) => fighter.pull(bag, slot, one),
    }
}

pub(super) fn put_away(fighter: &mut Fighter, loot: Loot) -> bool {
    fighter.grow_pockets();
    if matches!(carry::bag_slot(loot.item), BACKPACK | WAIST) {
        if fighter.fits_pockets(&loot)
            && let Some(slot) = (5..fighter.bag.len())
                .chain(0..5)
                .find(|&slot| fighter.free_pocket(slot))
            && fighter.receive_loot(loot.clone(), Some(slot)).is_some()
        {
            return true;
        }
    } else {
        let mut staged = fighter.clone();
        if staged.receive_loot(loot.clone(), None).is_some() {
            *fighter = staged;
            return true;
        }
    }
    for bag in 0..2 {
        if fighter.wearing_bag(carry::icon(bag)) && fighter.put_in(bag, loot.clone()).is_some() {
            return true;
        }
    }
    false
}

fn equip(fighter: &mut Fighter, loot: Loot, slot: usize) -> Result<(), &'static str> {
    if destination(loot.item) != Some(slot) {
        return Err("That item does not fit this slot");
    }
    let previous = fighter.take_slot(slot);
    match slot {
        26 | 27 => {
            fighter
                .receive_loot(loot, None)
                .ok_or("Cannot wear this bag")?;
        }
        20..=24 => {
            if loot.qty != 1 || !(1..=3).contains(&loot.wear) {
                return Err("This armor is damaged");
            }
            fighter.bag[slot] = Some(loot.item);
            fighter.set_wear(slot, loot.wear);
        }
        HAND => {
            // The stack counters and wear follow the item into Hand.
            let Some(from) = fighter.receive_loot(loot, None) else {
                return Err("No room to ready this item");
            };
            fighter.swap_slots(from, slot);
        }
        _ => return Err("That equipment slot is unavailable"),
    }
    if let Some(old) = previous
        && !put_away(fighter, old)
    {
        return Err("No room for the currently equipped item");
    }
    Ok(())
}

pub(crate) fn apply(
    map: &mut Map,
    actor: usize,
    source: Source,
    expected: &Loot,
    command: Command,
) -> Result<(), String> {
    let object = map.objects.get(actor).ok_or("Pawn unavailable")?;
    let person = object
        .person
        .as_ref()
        .filter(|_| !object.dead() && object.resident())
        .ok_or("Pawn unavailable")?;
    let position = person.position;
    let mut current = town_health::fighter(object);
    let mut fighter = current.clone();
    let mut loot = take(&mut fighter, source, false).ok_or("Item unavailable")?;
    loot.origin = expected.origin;
    if &loot != expected {
        return Err("Item changed. Try again.".into());
    }

    let ground = match command {
        Command::Equip(slot) => {
            if source == Source::Slot(slot) {
                return Ok(());
            }
            if let Source::Slot(from) = source
                && inventory::is_pocket(from)
                && slot == HAND
                && destination(loot.item) == Some(HAND)
            {
                // An in-pocket swap never increases carried weight, even on old overloaded saves.
                current.swap_slots(from, HAND);
                if from < 5 {
                    current.hand_home = from;
                }
                fighter = current;
            } else {
                equip(&mut fighter, loot, slot)?;
            }
            None
        }
        Command::Unequip => {
            if !matches!(source, Source::Slot(20..=27)) {
                return Err("Choose an equipped item".into());
            }
            if source == Source::Slot(HAND) && fighter.free_pocket(current.hand_home) {
                current.swap_slots(HAND, current.hand_home);
                fighter = current;
            } else if !put_away(&mut fighter, loot) {
                return Err("No room in pockets or worn bags".into());
            }
            None
        }
        Command::Drop(one) => {
            if one && loot.qty > 1 {
                loot = take(&mut current, source, true).ok_or("Cannot split this stack")?;
                fighter = current;
            }
            let drop = Drop {
                loot,
                at: (position + Vec3::Y * 0.015).to_array(),
                embedded: None,
            };
            if !drop.valid() || !map.inside(position.xz().floor().as_ivec2()) {
                return Err("No place to drop this item".into());
            }
            Some(drop)
        }
    };

    fighter.weapon = fighter.bag[HAND].unwrap_or(3);
    let pawn = map.objects[actor].person.as_mut().unwrap();
    if let Command::Equip(slot) = command {
        pawn.keep_manual_gear(slot, &fighter);
    }
    pawn.equipment.sync_readied_gear(&fighter);
    if let Some(drop) = ground {
        map.drops.push(drop);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        inventory::{ARROWS, ROD},
        town::Object,
        town_colony::Person,
    };

    fn setup() -> Map {
        let mut map = Map::blank(16);
        let mut o = Object::at("Villager", 0, 0, 0);
        o.person = Some(Box::new(Person::new(&map, &o, 0)));
        map.objects.push(o);
        map
    }

    #[test]
    fn equip_and_remove_rod_across_worn_bag_and_save() {
        let mut map = setup();
        // Match settlement spawn, which packs spare armor before issuing tools.
        map.objects[0].person.as_mut().unwrap().equipment.outfit(0);
        let mut f = town_health::fighter(&map.objects[0]);
        let rod = Loot {
            item: ROD,
            qty: 1,
            wear: 0,
            origin: 0,
            pack: None,
            fish: None,
        };
        f.put_in(0, rod.clone()).unwrap();
        let cell = f
            .pocket(0)
            .unwrap()
            .rows()
            .find(|(_, item)| item.item == ROD)
            .unwrap()
            .0;
        map.objects[0].person.as_mut().unwrap().equipment.sync(&f);
        apply(
            &mut map,
            0,
            Source::Bag(0, cell),
            &rod,
            Command::Equip(HAND),
        )
        .unwrap();
        let mut map: Map = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
        let f = town_health::fighter(&map.objects[0]);
        assert_eq!(f.bag[HAND], Some(ROD));
        assert_eq!(f.packed_count(ROD), 0);
        apply(&mut map, 0, Source::Slot(HAND), &rod, Command::Unequip).unwrap();
        let f = town_health::fighter(&map.objects[0]);
        assert_eq!(f.bag[HAND], None);
        assert!(f.bag.contains(&Some(ROD)) || f.packed_count(ROD) == 1);
    }

    #[test]
    fn split_drop_and_reject_stale_stack() {
        let mut map = setup();
        let mut f = town_health::fighter(&map.objects[0]);
        let slot = f.bag.iter().position(|item| *item == Some(ARROWS)).unwrap();
        let arrows = f.arrows;
        assert!(arrows > 1);
        let loot = f.take_slot(slot).unwrap();
        let source = Source::Slot(slot);
        apply(&mut map, 0, source, &loot, Command::Drop(true)).unwrap();
        assert_eq!(map.drops.len(), 1);
        assert_eq!(map.drops[0].loot.qty, 1);
        assert!(apply(&mut map, 0, source, &loot, Command::Drop(false)).is_err());
        let mut f = town_health::fighter(&map.objects[0]);
        let rest = f.take_slot(slot).unwrap();
        assert_eq!(rest.qty, arrows - 1);
        apply(&mut map, 0, source, &rest, Command::Drop(false)).unwrap();
        assert_eq!(map.drops.iter().map(|d| d.loot.qty).sum::<u16>(), arrows);
    }

    #[test]
    fn worn_pack_drop_keeps_its_contents_and_invalid_equip_is_atomic() {
        let mut map = setup();
        let mut fighter = town_health::fighter(&map.objects[0]);
        let arrows = Loot {
            item: ARROWS,
            qty: 4,
            wear: 0,
            origin: 0,
            pack: None,
            fish: None,
        };
        fighter.put_in(0, arrows).unwrap();
        map.objects[0]
            .person
            .as_mut()
            .unwrap()
            .equipment
            .sync(&fighter);
        let loot = fighter.take_slot(26).unwrap();
        let before = map.objects[0].person.as_ref().unwrap().equipment.clone();
        let source = Source::Slot(26);
        assert!(apply(&mut map, 0, source, &loot, Command::Equip(27)).is_err());
        assert_eq!(map.objects[0].person.as_ref().unwrap().equipment, before);
        assert!(map.drops.is_empty());
        apply(&mut map, 0, source, &loot, Command::Drop(false)).unwrap();
        assert_eq!(map.drops[0].loot.pack, loot.pack);
        assert!(!town_health::fighter(&map.objects[0]).wearing_bag(BACKPACK));
    }
}
