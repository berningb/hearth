use super::*;

impl Yard {
    // Only the hovered target is evaluated. Never stage a copy of the town.
    pub(crate) fn preview_drop(
        &self,
        src: usize,
        dst: Option<usize>,
        gear: Option<usize>,
        one: bool,
        map: Option<&town::Map>,
    ) -> Option<()> {
        let item = self.slot_item(src)?;
        let mut f = self.f[0].clone();
        let bag_of = |s| drag_origin(s).map(|p| p.0).or(self.open_bag);
        let take = |f: &mut Fighter| -> Option<Loot> {
            if let Some(k) = grid_cell(src) {
                return f.pull(bag_of(src)?, k, one);
            }
            if src < LOOT_START {
                return f.take_drop(src, one);
            }
            let n = self.nearby.get(src - LOOT_START)?;
            Some(Loot {
                fish: n.fish,
                item,
                qty: if one { 1 } else { n.count },
                wear: n.wear,
                origin: n.origin?,
                pack: n.payload.clone(),
            })
        };
        if let Some(target) = gear {
            if target == item && crate::items::armor_slot(item).is_some() && src >= LOOT_START {
                let source = self.source_entry(src - LOOT_START)?.town_source()?;
                let loot = take(&mut f)?;
                return f.wear_looted_armor(loot, source);
            }
            if matches!(target, BACKPACK | WAIST) {
                if carry::bag_slot(item) == target {
                    if src >= LOOT_START {
                        let l = take(&mut f)?;
                        f.receive_loot(l, None)?;
                        return Some(());
                    }
                    return is_pocket(src).then_some(());
                }
                if !f.wearing_bag(target) || matches!(src, 26 | 27) {
                    return None;
                }
                let l = take(&mut f)?;
                return f.put_in(usize::from(target == WAIST), l);
            }
            if equipment_target(item) != Some(target) {
                return None;
            }
            if target == 11 && src >= LOOT_START {
                let loot = take(&mut f)?;
                return f.receive_loot(loot, None).map(|_| ());
            }
            return is_pocket(src).then_some(());
        }
        let dst = dst?;
        if src == dst || self.parent_anchor(dst) {
            return None;
        }
        if let Some(k) = grid_cell(dst) {
            let id = bag_of(dst)?;
            if let Some(from) = grid_cell(src)
                && bag_of(src) == Some(id)
            {
                if item == RING && self.slot_item(dst) == Some(CASE) && id < 2 {
                    let l = take(&mut f)?;
                    return f.put_in(22 + id * carry::STRIDE + k, l);
                }
                return f.arrange(id, from, k);
            }
            let l = take(&mut f)?;
            return f.put_at(id, Some(k), l);
        }
        if (TAB_BASE..TAB_BASE + 7).contains(&dst) {
            let id = *f.containers().get(dst - TAB_BASE)?;
            if id == carry::POCKETS && matches!(src, 26 | 27) {
                return f.spare().map(|_| ());
            }
            if id == carry::POCKETS && src < LOOT_START {
                return None;
            }
            let l = take(&mut f)?;
            if id == carry::POCKETS {
                return f.receive_at(l, None);
            }
            return f.put_in(id, l);
        }
        if dst >= LOOT_START {
            if dst >= CRATE_SLOT {
                return (src < LOOT_START && self.crates.selected.is_some()).then_some(());
            }
            let row = self.nearby.get(dst - LOOT_START)?;
            if row.crate_id().is_some() {
                return (src < LOOT_START).then_some(());
            }
            let place = row.town_source()?.group().place()?;
            let l = take(&mut f)?;
            if let Some(src) = src.checked_sub(LOOT_START).and_then(|i| self.nearby.get(i)).and_then(|n| n.town_source()) {
                if src.group().place() == Some(place) { return None; }
                if src == town_pack::TownLoot::Wood("Bundle") {
                    let room = town_storage::stow_room(map?, place, PLANK)?;
                    return (room > 2 * u32::from(l.qty)).then_some(());
                }
            }
            let room = town_storage::stow_room(map?, place, l.item)?;
            return (src < LOOT_START || room >= u32::from(l.qty)).then_some(());
        }
        if !is_pocket(dst) {
            return None;
        }
        if matches!(src, 26 | 27) {
            return f.free_pocket(dst).then_some(());
        }
        if src >= LOOT_START {
            let l = take(&mut f)?;
            return f.receive_at(l, Some(dst));
        }
        if item == RING && self.slot_item(dst) == Some(CASE) {
            let l = take(&mut f)?;
            return f.put_in(pocket_case(dst), l);
        }
        if matches!(
            (item, self.slot_item(dst)),
            (STICK, Some(BONE | ROCK)) | (BONE | ROCK, Some(STICK))
        ) {
            f.take_drop(src, true)?;
            f.take_drop(dst, true)?;
            return f.store(ARROWS, 3, None, 0).map(|_| ());
        }
        if !f.can_remove_armor(src) {
            return None;
        }
        if !is_pocket(src) && f.bag.get(dst)?.is_some() {
            f.spare()?;
        }
        if !is_pocket(src) && src != HAND && self.hotbar_source(dst) == HAND {
            return None;
        }
        Some(())
    }
}

#[test]
fn preview_honors_shift_weight_socket_and_case_rules() {
    let mut y = Yard::default();
    let f = &mut y.f[0];
    f.waist = carry::starter();
    f.pack = Some(carry::Pack::new(SCOUT));
    f.bag[8] = Some(PLANK);
    f.wood[1] = 2;
    f.bag[9] = Some(CUP);
    f.bag[10] = Some(CASE);
    f.bag[11] = Some(RING);
    y.open_bag = Some(1);
    assert!(y.preview_drop(8, Some(GRID), None, false, None).is_none());
    assert!(y.preview_drop(8, Some(GRID), None, true, None).is_some());
    y.open_bag = Some(0);
    let mount = Some(GRID + carry::MOUNT);
    assert!(y.preview_drop(9, mount, None, false, None).is_some());
    assert!(y.preview_drop(8, mount, None, true, None).is_none());
    y.open_bag = Some(pocket_case(10));
    assert!(
        y.preview_drop(11, Some(GRID + 2), None, false, None)
            .is_some()
    );
    assert!(
        y.preview_drop(9, Some(GRID + 2), None, false, None)
            .is_none()
    );
    assert_eq!(y.f[0].wood[1], 2);
}
