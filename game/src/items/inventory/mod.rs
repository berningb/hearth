use super::*;
mod preview;
use care::BANDAGE;
pub use hearth_goods::inventory::*;
pub(crate) fn has_favorite(low: u64, high: u64, item: usize) -> bool {
    match item {
        0..=63 => low & (1u64 << item) != 0,
        64..=127 => high & (1u64 << (item - 64)) != 0,
        _ => false,
    }
}

pub(crate) fn packed_supply(f: &Fighter, item: usize) -> Option<(usize, usize)> {
    for bag in 0..2 {
        let Some(pack) = f.pocket(bag) else { continue };
        for (slot, loot) in pack.rows() {
            if loot.item == item && loot.qty > 0 {
                return Some((bag, slot));
            }
            if let Some(child) = carry::child_id(bag, slot, loot.item)
                && let Some(pack) = f.pocket(child)
                && let Some((inside, _)) = pack.rows().find(|(_, stored)| stored.item == item && stored.qty > 0)
            {
                return Some((child, inside));
            }
        }
    }
    None
}

pub(crate) fn has_rod(f: &Fighter) -> bool {
    f.bag.contains(&Some(ROD)) || packed_supply(f, ROD).is_some()
}

pub(crate) fn has_bait(f: &Fighter) -> bool {
    (f.bait > 0 && f.bag.contains(&Some(BAIT))) || packed_supply(f, BAIT).is_some()
}

pub(crate) fn use_bait(f: &mut Fighter) -> bool {
    if f.bait > 0 && let Some(slot) = f.bag.iter().position(|v| *v == Some(BAIT)) {
        return f.take_drop(slot, true).is_some();
    }
    packed_supply(f, BAIT).is_some_and(|(bag, slot)| f.pull(bag, slot, true).is_some())
}
pub fn melee(id: usize) -> bool {
    crate::capabilities::item_has(id, "attack")
}
pub fn hand_item(id: usize) -> bool {
    matches!(id, 0 | 1 | care::BANDAGE | SWORD | STAFF | STICK | ROD | TORCH | KNIFE | SPEAR | HAMMER..=BASKET)
}
fn equipment_target(item: usize) -> Option<usize> {
    if let Some(slot) = items::armor_slot(item) { return Some(6 + slot); }
    match item {
        BACKPACK | WAIST | SCOUT..=PORTER => Some(carry::bag_slot(item)),
        _ if hand_item(item) => Some(11),
        _ => None,
    }
}
// Preserve saved armor and Hand IDs (20..26) and both worn bag origins.
pub const LOOT_START: usize = 1024;
pub const EXTRA:usize = 28;
pub const POCKET_PAGE:usize = 15;
pub fn is_pocket(i:usize)->bool { i<20 || (EXTRA..LOOT_START).contains(&i) }
pub fn pocket_case(i:usize)->usize { if i<20 {i+2} else {carry::CASE_BASE+i} }
pub const GRID: usize = DRAG_GRID + carry::POCKETS * carry::STRIDE;
// A visible GRID cell follows the selected tab. While viewing another tab,
// encode the original bag and cell separately from visible slot IDs.
pub const DRAG_GRID: usize = 9600;
pub fn parent_slot(slot:usize)->bool {(DRAG_GRID..DRAG_GRID+carry::PAGE).contains(&slot)}
fn drag_origin(slot: usize) -> Option<(usize, usize)> {
    let offset = slot.checked_sub(DRAG_GRID)?;
    (slot < GRID).then_some((offset / carry::STRIDE, offset % carry::STRIDE))
}
pub fn grid_cell(slot: usize) -> Option<usize> {
    slot.checked_sub(GRID)
        .filter(|&i| i < carry::STRIDE)
        .or_else(|| drag_origin(slot).map(|(_, k)| k))
}
pub const TAB_BASE: usize = GRID + carry::STRIDE;

pub(crate) const PLANKS_PER_LOG: u16 = 4;
pub(crate) const STICK_DAMAGE: f32 = 2.;
pub fn starter() -> Vec<Option<usize>> {
    let mut bag = vec![None; 26];
    bag[..5].copy_from_slice(&[Some(0), None, None, Some(BANDAGE), Some(ARROWS)]);
    for i in 0..5 {
        bag[i + 20] = Some(6 + i);
    }
    bag[25] = Some(1);
    bag
}
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Loot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) fish: Option<crate::town_fish::FishStats>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pack: Option<carry::Pack>,
    pub item: usize,
    pub qty: u16,
    pub origin: usize,
    pub wear: u8,
}

impl Fighter {
    pub(crate) fn favorite(&self, item: usize) -> bool {
        has_favorite(self.favorites, self.favorites_high, item)
    }

    fn toggle_favorite(&mut self, item: usize) {
        match item {
            0..=63 => self.favorites ^= 1u64 << item,
            64..=127 => self.favorites_high ^= 1u64 << (item - 64),
            _ => {}
        }
    }

    pub(crate) fn consume_food(&mut self, item: usize, n: u16) -> Option<()> {
        let slot = self.bag.iter().position(|v| *v == Some(item))?;
        let qty = match item {
            EGG => &mut self.eggs,
            BERRIES => &mut self.berries,
            BLUEBERRIES => &mut self.blueberries,
            BLACKBERRIES => &mut self.blackberries,
            _ => self.food.get_mut(item.checked_sub(GRAIN)?)?,
        };
        *qty = qty.checked_sub(n)?;
        if *qty == 0 {
            self.bag[slot] = None;
        }
        Some(())
    }
    pub(crate) fn make_ration(&mut self, item: usize) -> bool {
        if !RATION_INPUTS.contains(&item) {
            return false;
        }
        let mut next = self.clone();
        let age = next.bag
            .iter()
            .position(|v| *v == Some(item))
            .map_or(0, |i| next.wear_at(i));
        if next.consume_food(item, 1).is_none() || next.store(RATION, 1, None, age.min(2)).is_none()
        {
            return false;
        }
        *self = next;
        true
    }
    pub(crate) fn use_wood(&mut self, item: usize, count: u16) -> Option<()> {
        let slot = self.bag.iter().position(|v| *v == Some(item))?;
        let qty = &mut self.wood[item - LOG];
        *qty = qty.checked_sub(count)?;
        if *qty == 0 {
            self.bag[slot] = None;
        }
        Some(())
    }

    pub(crate) fn split_log(&mut self) -> Option<()> {
        let mut next = self.clone();
        if !next.work_use(SAW) && !next.work_use(AXE){return None;}
        next.use_wood(LOG, 1)?;
        next.store(PLANK, PLANKS_PER_LOG, None, 0)?;
        next.store(STICK, 2, None, 0)?;
        *self = next;
        Some(())
    }

    // UI pages pin the five shortcuts. Storage skips the reserved equipment IDs.
    pub fn pocket_cells(&self) -> usize {
        if !self.town_pockets {return POCKET_PAGE}
        let used = self.bag.iter().enumerate().rev()
            .find(|(i,item)| *i>=5 && is_pocket(*i) && item.is_some())
            .map_or(0, |(i,_)| if i<20 {i-4} else {i-12});
        // One spare row. Even 640 separate 25 g rings fit without using a shortcut.
        (used+1).next_multiple_of(5).min((carry::POCKET_KG / carry::mass(RING,1)).round() as usize)
    }
    pub fn pocket_pages(&self) -> usize {
        self.pocket_cells().div_ceil(POCKET_PAGE)
    }
    pub fn grow_pockets(&mut self) {
        if self.town_pockets {
            let size=self.bag.len().max(EXTRA + (self.pocket_pages()-1)*POCKET_PAGE);
            self.bag.resize(size,None);
            self.pack_wear.resize(size,0);
        }
    }
    pub(crate) fn free_pocket(&self, i: usize) -> bool {
        is_pocket(i) && self.bag.get(i)==Some(&None) && !(i == self.hand_home && self.bag[HAND].is_some())
    }
    fn spare(&mut self) -> Option<usize> {
        self.grow_pockets();
        (5..self.bag.len()).chain(0..5).find(|&i| self.free_pocket(i))
    }
    pub fn wear_at(&self, i: usize) -> u8 {
        match i {
            HAND => self.pack_wear.get(i).copied().unwrap_or(0),
            0..20 | EXTRA.. => self.pack_wear[i],
            20..25 => self.durability[i - 20],
            _ => 0,
        }
    }
    pub(crate) fn set_wear(&mut self, i: usize, v: u8) {
        match i {
            HAND => {if self.pack_wear.len()<=HAND {self.pack_wear.resize(HAND+1,0);} self.pack_wear[i]=v;},
            0..20 | EXTRA.. => self.pack_wear[i] = v,
            20..25 => {
                self.garment_water[i-20]=(v>>2)*2;
                let v=v&3;
                self.durability[i - 20] = v;
                let bit = 1 << (i - 20);
                if v > 0 {
                    self.gear |= bit;
                } else {
                    self.gear &= !bit;
                }
            }
            _ => (),
        }
    }
    // The portable armor state packs moisture in 2% steps above two durability bits.
    // The equipped fighter keeps the original, uncompressed moisture while wearing it.
    fn transport_state(&self,i:usize)->u8{
        if (20..25).contains(&i){self.durability[i-20]|(self.garment_water[i-20].min(100).div_ceil(2)<<2)}else{self.wear_at(i)}
    }
    pub(crate) fn swap_slots(&mut self, a: usize, b: usize) {
        let (wa, wb) = (self.transport_state(a), self.transport_state(b));
        self.bag.swap(a, b);
        let left = self.fish_slots.remove(&a);
        if let Some(right) = self.fish_slots.remove(&b) { self.fish_slots.insert(a, right); }
        if let Some(left) = left { self.fish_slots.insert(b, left); }
        self.set_wear(a, wb);
        self.set_wear(b, wa);
        self.grow_pockets();
    }
    // Called only on staged fighters. Worn armor does not use pocket capacity.
    pub(crate) fn wear_looted_armor(&mut self, loot: Loot, source: town_pack::TownLoot) -> Option<()> {
        let armor_slot = items::armor_slot(loot.item)?;
        if loot.wear&3==0 || !carry::valid_state(Some(loot.item),loot.wear) || loot.qty != 1 {
            return None;
        }
        let slot = armor_slot + 20;
        if let Some(old) = self.take_slot(slot) {
            if let town_pack::TownLoot::Pack(bag, Some(cell)) = source {
                self.put_at(bag, Some(cell), old)?;
            } else {
                self.receive_loot(old, None)?;
            }
        }
        self.bag[slot] = Some(loot.item);
        self.set_wear(slot, loot.wear);
        Some(())
    }
    fn can_remove_armor(&self,slot:usize)->bool {
        !self.town_pockets || !(20..25).contains(&slot)
            || self.bag[slot].is_some_and(|id| self.pocket_room(id)>0)
    }
    pub fn wear(&mut self, mask: u8) {
        for k in 0..5 {
            let worn = self.bag[k + 20].is_some();
            if mask & (1 << k) != 0 {
                if !worn && let Some(src) = self.bag.iter().position(|v| v.is_some_and(|item| items::armor_slot(item) == Some(k))) {
                    self.swap_slots(src, k + 20);
                }
            } else if worn && self.can_remove_armor(k+20) && let Some(dst) = self.spare() {
                self.swap_slots(k + 20, dst);
            }
        }
    }
    pub fn owned_armor(&self) -> u8 {
        (0..5).fold(0, |bits, i| {
            bits | if self.bag.iter().flatten().any(|item| items::armor_slot(*item) == Some(i)) {
                1 << i
            } else {
                0
            }
        })
    }
    pub(crate) fn take_slot(&mut self, origin: usize) -> Option<Loot> {
        if matches!(origin, 26 | 27) {
            if !self.wearing_bag(carry::icon(origin - 26)) {
                return None;
            }
            return Some(Loot {
                fish: None,
                item: self.bag_icon(origin-26),
                origin,
                wear: 0,
                qty: 1,
                pack: Some(if origin == 26 {
                    self.pack.take()?
                } else {
                    self.waist.take()?
                }),
            });
        }
        if let Some(item @ (BACKPACK | WAIST | SCOUT..=PORTER)) = self.bag.get(origin).copied().flatten() {
            let pack = if item != WAIST { self.pack.take()? } else { self.waist.take()? };
            self.bag[origin] = None;
            self.set_wear(origin, 0);
            return Some(Loot { fish: None, item, origin, wear: 0, qty: 1, pack: Some(pack) });
        }
        let item = self.bag.get_mut(origin)?.take()?;
        let wear = self.transport_state(origin);
        self.set_wear(origin, 0);
        let qty = match item {
            GRAIN..=APPLE => std::mem::take(&mut self.food[item - GRAIN]),
            BERRIES => std::mem::take(&mut self.berries),
            BLUEBERRIES => std::mem::take(&mut self.blueberries),
            BLACKBERRIES => std::mem::take(&mut self.blackberries),
            BONE_DUST => std::mem::take(&mut self.bone_dust),
            EGG => std::mem::take(&mut self.eggs),
            LEAF => std::mem::take(&mut self.leaves),
            WHEAT_SEED..=PINECONE => std::mem::take(&mut self.seeds[item - WHEAT_SEED]),
            HERB_SEED => std::mem::take(&mut self.seeds[8]),
            HERB | MEDICINE | MEDKIT => self.portable_stacks.remove(&item).unwrap_or(0),
            BIRD_NEST => std::mem::take(&mut self.nests),
            FLOUR => std::mem::take(&mut self.flour),
            COOKED_MEAT => std::mem::take(&mut self.cooked_meat),
            BREAD => std::mem::take(&mut self.bread),
            ROCK => std::mem::take(&mut self.rocks),
            BONE => std::mem::take(&mut self.bones),
            LOG..=STICK => std::mem::take(&mut self.wood[item - LOG]),
            ARROWS => std::mem::take(&mut self.arrows),
            BANDAGE => std::mem::take(&mut self.bandages) as u16,
            BAIT => std::mem::take(&mut self.bait),
            COTTON..=STRING => std::mem::take(&mut self.fibers[item - COTTON]),

            _ => 1,
        };
        (qty > 0).then_some(Loot {
            fish: self.fish_slots.remove(&origin),
            pack: None,
            item,
            qty,
            origin,
            wear,
        })
    }
    pub(crate) fn take_drop(&mut self, src: usize, one: bool) -> Option<Loot> {
        // Hand is not a pocket. Repacking a partial stack would move it off the hotbar.
        if one && src == HAND && matches!(self.bag[HAND], Some(BANDAGE | STICK)) {
            let item = self.bag[HAND]?;
            match item {
                BANDAGE if self.bandages > 1 => self.bandages -= 1,
                STICK if self.wood[2] > 1 => self.wood[2] -= 1,
                _ => return self.take_slot(src),
            }
            return Some(Loot { item, qty: 1, origin: HAND, wear: 0, pack: None, fish: None });
        }
        let mut loot = self.take_slot(src)?;
        if one && loot.qty > 1 {
            self.store_inner(loot.item, loot.qty - 1, Some(src), loot.wear)?;
            loot.qty = 1;
        }
        Some(loot)
    }
    pub(crate) fn receive_at(&mut self, l: Loot, target: Option<usize>) -> Option<()> {
        let Some(k) = target else {
            return self.receive_loot(l, None).map(|_| ());
        };
        if !is_pocket(k) || k>=self.bag.len() || (k == self.hand_home && self.bag[HAND].is_some() && self.bag[k].is_none()) || self.bag[k].is_some_and(|id| id != l.item || !items::CATALOG[id].stack) {
            return None;
        }
        let slot = self.receive_loot(l, Some(k))?;
        // Pockets share one counter per stackable type.
        if is_pocket(slot) && slot != k {
            self.swap_slots(slot, k);
        }
        Some(())
    }
    pub fn receive(&mut self, item: usize, qty: u16, preferred: Option<usize>) -> bool {
        self.store(
            item,
            qty,
            preferred,
            if items::armor_slot(item).is_some() { 3 } else { 0 },
        )
        .is_some()
    }
    pub(crate) fn store(&mut self, item: usize, qty:u16, preferred:Option<usize>, wear:u8) -> Option<usize> {
        if item >= items::CATALOG.len() { return None; }
        if self.town_pockets && !self.fits_pockets(&Loot{ fish: None,item,qty,wear,origin:0,pack:None}) {return None;}
        self.store_inner(item,qty,preferred,wear)
    }
    pub(crate) fn store_catch(&mut self, loot: Loot, dst: Option<usize>) -> Option<usize> {
        let stats = loot.fish?;
        if !matches!(loot.item, FISH | PERCH | KOI) || loot.qty != 1 { return None; }
        let slot = self.store_inner(loot.item, 1, dst, loot.wear)?;
        self.fish_slots.insert(slot, stats);
        Some(slot)
    }
    fn store_inner(
        &mut self,
        item: usize,
        qty: u16,
        preferred: Option<usize>,
        wear: u8,
    ) -> Option<usize> {
        let def = items::CATALOG.get(item)?;
        if matches!(item, BACKPACK | WAIST | SCOUT..=PORTER) || qty == 0 || (!def.stack && qty != 1) {
            return None;
        }
        if !carry::valid_state(Some(item), wear) {
            return None;
        }
        let existing = self.bag.iter().position(|v| *v == Some(item));
        let dst = existing
            .filter(|_| def.stack)
            .or_else(|| preferred.filter(|&i| self.free_pocket(i)))
            .or_else(|| self.spare())?;
        // Keep expired food from ruining a newly cooked portion.
        if item == COOKED_MEAT && existing.is_some()
            && items::spoiled(item, wear) != items::spoiled(item, self.wear_at(dst)) {
            return None;
        }
        let condition = if matches!(item, MEAT | APPLE | BERRIES..=BLACKBERRIES | BREAD | COOKED_MEAT) && existing.is_some() {
            wear.max(self.wear_at(dst))
        } else {
            wear
        };
        match item {
            GRAIN..=APPLE => self.food[item - GRAIN] = self.food[item - GRAIN].checked_add(qty)?,
            ROCK => self.rocks = self.rocks.checked_add(qty)?,
            BONE => self.bones = self.bones.checked_add(qty)?,
            LOG..=STICK => self.wood[item - LOG] = self.wood[item - LOG].checked_add(qty)?,
            ARROWS => self.arrows = self.arrows.checked_add(qty)?,
            BANDAGE => self.bandages = self.bandages.checked_add(qty.try_into().ok()?)?,
            BAIT => self.bait = self.bait.checked_add(qty)?,
            COTTON..=STRING => {
                let stack = &mut self.fibers[item - COTTON];
                *stack = stack.checked_add(qty)?;
            }
            BERRIES => self.berries = self.berries.checked_add(qty)?,
            BLUEBERRIES => self.blueberries = self.blueberries.checked_add(qty)?,
            BLACKBERRIES => self.blackberries = self.blackberries.checked_add(qty)?,
            BONE_DUST => self.bone_dust = self.bone_dust.checked_add(qty)?,
            EGG => self.eggs = self.eggs.checked_add(qty)?,
            LEAF => self.leaves = self.leaves.checked_add(qty)?,
            WHEAT_SEED..=PINECONE => {
                let count = &mut self.seeds[item - WHEAT_SEED];
                *count = count.checked_add(qty)?;
            }
            HERB_SEED => self.seeds[8] = self.seeds[8].checked_add(qty)?,
            HERB | MEDICINE | MEDKIT => {
                let count = self.portable_stacks.entry(item).or_default();
                *count = count.checked_add(qty)?;
            }
            BIRD_NEST => self.nests = self.nests.checked_add(qty)?,
            FLOUR => self.flour = self.flour.checked_add(qty)?,
            COOKED_MEAT => self.cooked_meat = self.cooked_meat.checked_add(qty)?,
            BREAD => self.bread = self.bread.checked_add(qty)?,

            _ => (),
        }
        self.set_wear(dst, condition);
        self.fish_slots.remove(&dst);
        self.bag[dst] = Some(item);
        self.grow_pockets();
        Some(dst)
    }
}
pub(crate) const HAND: usize = 25;
pub const CRATE_SLOT: usize = TAB_BASE + 100;
impl Yard {
    pub fn bag_pages(&self) -> usize {
        self.open_bag.map_or_else(||self.f[0].pocket_pages(), |id| self.f[0].grid_len(id).div_ceil(carry::PAGE))
    }
    pub fn bag_offset(&self) -> usize {
        (self.bag_focus / carry::PAGE).min(self.bag_pages() - 1) * carry::PAGE
    }
    pub fn pocket_page_index(&self) -> usize {
        if self.open_bag.is_some() { self.pocket_page.min(self.f[0].pocket_pages()-1) }
        else { self.bag_offset()/carry::PAGE }
    }
    pub fn parent_anchor(&self,slot:usize)->bool {
        drag_origin(slot).is_some_and(|path|Some(path)==self.parent_bag())
    }
    pub fn selected_grid_cell(&self)->(usize,usize) {
        if self.left_selected && let Some((id,_))=self.parent_bag() {
            (id,self.parent_focus)
        } else {(self.open_bag.unwrap_or(carry::POCKETS),self.bag_focus)}
    }
    pub fn visible_slot(&self, slot: usize) -> usize {
        if parent_slot(slot) && let Some((parent,_))=self.parent_bag() {
            return slot+parent*carry::STRIDE+self.parent_offset()
        }
        let page = self.pocket_page_index();
        if (5..20).contains(&slot) && page>0 {
            return EXTRA + (page-1)*POCKET_PAGE + slot-5;
        }
        if (GRID..GRID + carry::PAGE).contains(&slot) { slot + self.bag_offset() } else { slot }
    }
    pub(crate) fn bag_entry(&self, slot: usize) -> Option<Nearby> {
        let k = grid_cell(slot)?;
        let id = drag_origin(slot).map(|(id, _)| id).or(self.open_bag)?;
        let l = if let Some(p) = self.f[0].pocket(id) {
            p.entry(k)?
        } else {
            self.f[0].contents(id).into_iter().find(|(i, _)| *i == k)?.1
        };
        Some(Nearby::town(
            town_pack::TownLoot::Pack(id, Some(k)),
            self.f[0].bag_name(id).into(),
            Some(l),
            0.,
        ))
    }
    pub(crate) fn source_entry(&self, row: usize) -> Option<Nearby> {
        if grid_cell(row + LOOT_START).is_some() {
            self.bag_entry(row + LOOT_START)
        } else {
            self.nearby.get(row).cloned()
        }
    }
    // The numbered pocket and HUD point at the single held item. Old saves
    // can still have a second item occupying its home.
    pub(crate) fn hotbar_source(&self, i: usize) -> usize {
        let bag = &self.f[0].bag;
        if i < 5 && i == self.selected && bag[i].is_none() && bag[HAND].is_some() {
            HAND
        } else {
            i
        }
    }

    pub fn slot_item(&self, i: usize) -> Option<usize> {
        if matches!(i, 26 | 27) {
            let item = self.f[0].bag_icon(i - 26);
            return self.f[0].wearing_bag(item).then_some(item);
        }
        if grid_cell(i).is_some() {
            return Some(self.bag_entry(i)?.item);
        }
        if i >= LOOT_START {
            return self
                .nearby
                .get(i - LOOT_START)
                .filter(|n| n.count > 0 && (!n.materials() || items::portable(n.item)))
                .map(|n| n.item);
        }
        self.f[0].bag.get(i).copied().flatten()
    }
    pub(crate) fn sync_hand(&mut self) {
        let f = &mut self.f[0];
        f.hand_home = self.selected;
        let weapon = f.bag[HAND].unwrap_or(3);
        if weapon != f.weapon {
            self.aiming = false;
            self.target = None;
            f.weapon = weapon;
            f.swing = 0.;
            f.charge = 0.;
            f.wait = 0.;
        }
    }
    fn stow(&mut self) {
        let f = &mut self.f[0];
        if f.bag[HAND].is_some() {
            let to = if f.bag[self.selected].is_none() {
                self.selected
            } else {
                let Some(slot) = f.spare() else {
                    return;
                };
                slot
            };
            f.swap_slots(to, HAND);
        }
    }
    pub fn select(&mut self, slot: usize) {
        let was_empty = self.f[0].bag[slot].is_none();
        self.stow();
        if was_empty {
            self.selected = slot;
            self.inspected = slot;
            self.sync_hand();
            return;
        }
        if self.f[0].bag[HAND].is_some() {
            if !self.f[0].bag[slot].is_some_and(hand_item) {
                return;
            }
            self.f[0].swap_slots(slot, HAND);
            self.selected = slot;
            self.inspected = HAND;
            self.sync_hand();
            return;
        }
        self.selected = slot;
        if self.f[0].bag[slot].is_some_and(hand_item) {
            self.f[0].swap_slots(slot, HAND);
        }
        self.inspected = if self.f[0].bag[HAND].is_some() {
            HAND
        } else {
            slot
        };
        self.sync_hand();
    }
    pub(crate) fn toggle_bag(&mut self, item: usize, target: Option<usize>) {
        let f = &mut self.f[0];
        let item=if item==BACKPACK {f.bag_icon(0)}else{item};
        if let Some(i) = f.bag.iter().position(|&v| v == Some(item)) {
            f.bag[i] = None;
            f.pack_wear[i] = 0;
            self.select_container(if item != WAIST { 0 } else { 1 });
            self.note("Bag equipped");
        } else if f.wearing_bag(item) {
            let Some(i) = target.or_else(|| f.spare()).filter(|&i| f.free_pocket(i)) else {
                self.note("Need an empty pocket");
                return;
            };
            f.bag[i] = Some(item);
            f.pack_wear[i] = 0;
            self.select_container(carry::POCKETS);
            self.inspected = i;
            self.note("Bag moved to Pockets");
        } else {
            self.note("Find a matching bag");
        }
    }
    pub(crate) fn equip_packed_rod(&mut self, bag: usize, slot: usize) -> Option<()> {
        let mut staged = self.f[0].clone();
        let rod = staged.pull(bag, slot, false)?;
        if rod.item != ROD || rod.qty != 1 {
            return None;
        }
        // If pockets are full, swap an active item into the pack before drawing the rod.
        let mut source = staged.receive_loot(rod.clone(), None);
        if source.is_none() {
            let outgoing = if staged.bag[HAND].is_some() { HAND } else { self.selected };
            let previous = staged.take_slot(outgoing)?;
            staged.put_in(bag, previous)?;
            source = staged.receive_loot(rod, None);
        }
        let source = source?;
        let old = std::mem::replace(&mut self.f[0], staged);
        self.equip(source);
        if self.f[0].bag[HAND] != Some(ROD) {
            self.f[0] = old;
            return None;
        }
        Some(())
    }

    pub(crate) fn equip(&mut self, src: usize) {
        if !is_pocket(src) {
            return;
        }
        match self.f[0].bag[src] {
            Some(item @ (BACKPACK | WAIST | SCOUT..=PORTER)) => self.toggle_bag(item, None),
            Some(id) if let Some(armor_slot) = items::armor_slot(id) => {
                let f = &mut self.f[0];
                f.swap_slots(src, armor_slot + 20);
                self.inspected = armor_slot + 20;
            }
            Some(id) if hand_item(id) || id == RATION => {
                if src < 5 {
                    self.select(src);
                } else {
                    let dst = (0..5)
                        .find(|&i| self.slot_item(i).is_none())
                        .unwrap_or(self.selected);
                    self.stow();
                    self.f[0].swap_slots(src, dst);
                    self.select(dst);
                }
            }
            _ => {}
        }
    }
    fn unequip(&mut self, item: usize) {
        if let Some(armor_slot) = items::armor_slot(item) {
            let f = &mut self.f[0];
            if !f.can_remove_armor(armor_slot + 20) {
                self.note("Too heavy for pockets");
                return;
            }
            f.wear(f.gear & !(1 << armor_slot));
        } else {
            self.stow();
            self.sync_hand();
        }
        self.inspected = self.f[0]
            .bag
            .iter()
            .position(|v| *v == Some(item))
            .unwrap_or(self.selected);
    }
    fn transfer(&mut self, src: usize, dst: usize) {
        if src == dst {
            return;
        }
        if !self.f[0].can_remove_armor(src) {
            self.note("Too heavy for pockets");
            return;
        }
        if src != HAND && self.hotbar_source(dst) == HAND {
            if !is_pocket(src) { return; }
            self.stow();
        }
        let f = &mut self.f[0];
        if !is_pocket(src) && f.bag[dst].is_some() {
            let Some(spare) = f.spare() else {
                return;
            };
            f.swap_slots(dst, spare);
        }
        f.swap_slots(src, dst);
        if (20..25).contains(&src) {
            f.gear &= !(1 << (src - 20));
        }
        self.inspected = dst;
        self.sync_hand();
    }
    fn drop_item(
        &mut self,
        c: &mut Commands,
        kit: &art::LootKit,
        src: usize,
        one: bool,
        pending: Option<&mut Vec<town_pack::Drop>>,
    ) {
        let f = &mut self.f[0];
        if f.hp == 0 {
            return;
        }
        let Some(loot) = f.take_drop(src, one) else {
            return;
        };
        let at = f.p
            + Quat::from_rotation_y((self.clock * 3.).sin() * 0.63) * f.dir() * 0.9
            + Vec3::Y * 0.015;
        if let Some(drops) = pending {
            drops.push(town_pack::Drop {
                embedded: None,
                loot,
                at: at.to_array(),
            });
            return;
        }
        let id = c
            .spawn((
                loot.clone(),
                Transform::from_translation(at).with_rotation(Quat::from_rotation_y(
                    if loot.item == STICK { crate::art::stick_yaw(at) } else { f.yaw },
                )),
                Visibility::default(),
            ))
            .id();
        kit.spawn_loot(c, id, loot.item);
    }
}

#[derive(Default)]
pub struct Gesture {
    hover_tab: Option<(usize, f32)>,
    bag_click: Option<(Option<usize>,usize,usize,f32)>,
    bag_button: Option<usize>,
    packed_dressing: bool,
    held: bool,
    gear: bool,
    start: Vec2,
}
impl Gesture {
    fn hover_container(&mut self, y: &mut Yard, tab: Option<usize>) {
        if y.parent_bag().is_some(){return}
        let target = tab.and_then(|i| y.f[0].containers().get(i).copied());
        let (Some(src), Some(id)) = (
            y.drag,
            target.filter(|&id| id != y.open_bag.unwrap_or(carry::POCKETS)),
        ) else {
            self.hover_tab = None;
            return;
        };
        let Some((_, since)) = self.hover_tab.filter(|&(prev, _)| prev == id) else {
            self.hover_tab = Some((id, y.clock));
            return;
        };
        if y.clock - since < 0.25 {
            return;
        }
        if let Some(k) = grid_cell(src) {
            let Some(origin) = drag_origin(src).map(|v| v.0).or(y.open_bag) else {
                return;
            };
            y.drag = Some(if origin == id {
                GRID + k
            } else {
                DRAG_GRID + origin * carry::STRIDE + k
            });
        }
        y.open_bag = (id != carry::POCKETS).then_some(id);
        y.bag_focus = 0;
        self.hover_tab = None;
    }
}
#[derive(Clone, Copy, Default)]
pub(crate) struct Claim {
    pub row: usize,
    pub one: bool,
    pub equip: bool,
}

impl Claim {
    fn click(row: usize, shift: bool) -> Self {
        Self {
            row,
            one: !shift,
            equip: false,
        }
    }
}

pub fn input<const TOWN: bool>(
    mut c: Commands,
    mut session: ResMut<town_pack::Session>,
    mut yard: ResMut<Yard>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    slots: Query<(&hud::Slot, &Interaction, Has<hud::Quick>)>,
    targets: Query<(&Interaction, Option<&hud::Limb>, Has<hud::Dressing>)>,
    tabs: Query<(&hud::HealthTab, &Interaction)>,
    panel: Query<(&ComputedNode, &GlobalTransform), With<hud::PanelArea>>,
    equipment: Query<(&hud::EquipSlot, &Interaction)>,
    viewer: Query<&Interaction, With<hud::Viewer>>,
    close: Query<&Interaction, With<hud::Close>>,
    drop_one: Query<&Interaction, With<hud::DropOne>>,
    window: Single<&Window>,
    kit: Res<art::LootKit>,
    mut g: Local<Gesture>,
) {
    let session = &mut *session;
    if TOWN && (!session.controlled || session.book.open) {return;}
    let y = if TOWN { &mut session.yard } else { &mut *yard };
    let was_open = y.inventory;
    if TOWN && y.drag.is_none() {
        session.placing = false;
    }
    let click = mouse.just_pressed(MouseButton::Left);
    if keys.just_pressed(KeyCode::Tab) {
        y.inventory = !y.inventory;
    }
    if keys.just_pressed(KeyCode::KeyH) {
        y.inventory = !(y.inventory && y.health_tab && !y.needs_tab);
        y.needs_tab = false;
        y.health_tab = y.inventory;
    }
    if keys.just_pressed(KeyCode::Escape)
        || (click && close.iter().any(|i| *i == Interaction::Pressed))
    {
        y.inventory = false;
    }
    if was_open != y.inventory
        || !window.focused
        || window.cursor_position().is_none()
        || mouse.just_pressed(MouseButton::Right)
    {
        y.drag = None;
    }
    y.pending_dress = false;
    let over = slots
        .iter()
        .find(|(_, v, _)| **v != Interaction::None)
        .map(|(s, _, quick)| (y.visible_slot(s.0), quick));
    if !y.inventory || mouse.just_pressed(MouseButton::Right) || !window.focused {
        g.bag_click=None;
    }
    if TOWN && y.inventory && session.menu.is_none() && over.is_some_and(|(s,_)|y.parent_anchor(s)) {
        if click || mouse.just_pressed(MouseButton::Right) {
            y.drag=None;
            y.note("This bag is open. Use Back to move it.");
            return
        }
    }
    let gear = equipment
        .iter()
        .find(|(_, v)| **v != Interaction::None)
        .map(|(s, _)| s.0);
    let cursor = window.cursor_position().unwrap_or_default();
    let shift = y.inventory
        && !y.health_tab
        && (keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight));
    if TOWN {
        if !y.inventory || y.health_tab || y.f[0].hp <= 0 {
            session.menu = None;
        } else if mouse.just_pressed(MouseButton::Right) {
            if std::mem::take(&mut session.placing) {
                return;
            }
            let scale = session.scale.max(0.01);
            let bound = (Vec2::new(window.width(), window.height()) / scale - vec2(248., 268.))
                .max(Vec2::ZERO);
            session.menu = over
                .filter(|(slot, _)| {
                    *slot < LOOT_START || grid_cell(*slot).is_some() || !session.changed_rows
                })
                .map(|(slot, _)| y.hotbar_source(slot))
                .or_else(|| gear.filter(|&g| g <= 11).map(|g| 14 + g))
                .and_then(|slot| {
                    let item = if slot >= LOOT_START {
                        y.source_entry(slot - LOOT_START).filter(|n| n.count > 0)?.item
                    } else {
                        y.slot_item(slot)?
                    };
                    Some(items::Menu {
                        slot,
                        item,
                        pos: (cursor / scale).min(bound),
                    })
                });
            return;
        }
        if let Some(menu) = session.menu {
            y.drag = None;
            if !click {
                return;
            }
            session.menu = None;
            let p = cursor / session.scale.max(0.01) - menu.pos;
            if !(0.0..248.).contains(&p.x) || !(58.0..262.).contains(&p.y) {
                return;
            }
            let row = ((p.y - 58.) / 34.) as usize;
            if let Some(action) = menu.action(row) {
                if y.slot_item(menu.slot) == Some(menu.item) {
                    session.action = Some((menu.slot, action));
                }
                return;
            }
            if matches!(menu.rows()[row], "Close" | "") {
                return;
            }
            let src = menu.slot;
            if src >= LOOT_START {
                y.claim = Some(Claim {
                    row: src - LOOT_START,
                    one: row == 0,
                    equip: row == 2,
                });
            } else if y.slot_item(src) == Some(menu.item) {
                if row > 0 {
                    y.drop_item(&mut c, &kit, src, row == 1, Some(&mut session.pending));
                    y.sync_hand();
                } else {
                    use items::Use::*;
                    match items::CATALOG[menu.item].action {
                        Equip if is_pocket(src) => y.equip(src),
                        Equip => y.unequip(menu.item),
                        Fire => {
                            if let Some(i) = y.f[0].bag.iter().position(|v| *v == Some(1)) {
                                y.equip(i);
                            } else {
                                y.note("Need a bow");
                            }
                        }
                        Treat => {
                            y.health_tab = true;
                            y.needs_tab = false;
                            y.note("Drag bandage to an injured limb");
                        }
                        FishingGear => (),
                        action => session.action = Some((src, action)),
                    }
                }
            }
            return;
        }
    }
    if click {
        y.drag = None;
        g.held = y.inventory || over.is_some() || was_open;
        g.start = cursor;
        g.gear = false;
        g.bag_button = None;
        g.packed_dressing = false;
        if y.inventory
            && let Some((tab, _)) = tabs.iter().find(|(_, v)| **v == Interaction::Pressed)
        {
            if tab.0==0 { y.back_container(); g.bag_click=None; }
            y.health_tab = TOWN && matches!(tab.0,2..=4);
            y.needs_tab = TOWN && matches!(tab.0,3|4);
            y.bio_tab = TOWN && tab.0==4;
        } else if y.inventory && drop_one.iter().any(|i| *i == Interaction::Pressed) {
            if y.open_bag.is_some() {
                let (id,k)=y.selected_grid_cell();
                if let Some(loot) = y.f[0].pull(id, k, true) {
                    session.pending.push(town_pack::Drop {
                        loot,
                        at: (y.f[0].p + Vec3::Y * 0.02).to_array(),
                        embedded: None,
                    });
                } else {
                    y.note("Select an item first");
                }
            } else {
                y.drop_item(
                    &mut c,
                    &kit,
                    y.inspected,
                    true,
                    TOWN.then_some(&mut session.pending),
                );
                y.sync_hand();
            }
        } else if y.health_tab
            && !y.needs_tab
            && y.inventory
            && targets
                .iter()
                .any(|(i, _, d)| d && *i == Interaction::Pressed)
        {
            y.drag = y.f[0].bag.iter().position(|k| *k == Some(BANDAGE));
            if TOWN && y.drag.is_none() && y.f[0].packed_count(BANDAGE) > 0 {
                g.packed_dressing = true;
            } else if y.drag.is_none() {
                y.note("No bandages left");
            }
        } else if let Some((slot, quick)) = over {
            let src = y.hotbar_source(slot);
            if TOWN && (TAB_BASE..TAB_BASE + 7).contains(&src) {
                let target = y.f[0].containers().get(src - TAB_BASE).copied();
                if let Some(id @ 0..=1) = target {
                    y.drag = Some(26 + id);
                } else {
                    session.toggle_pack = target;
                }
            } else if src >= CRATE_SLOT {
                let current = src - CRATE_SLOT;
                let mut ids = y.nearby.iter().filter_map(Nearby::crate_id);
                if let Some(k) = ids
                    .clone()
                    .skip_while(|k| *k != current)
                    .find(|k| *k != current)
                    .or_else(|| ids.next())
                {
                    y.crates.choose(k);
                }
            } else if src >= LOOT_START {
                if (!TOWN || !session.changed_rows || grid_cell(src).is_some())
                    && let Some(entry) = y.source_entry(src - LOOT_START)
                {
                    if let Some(k) = entry.crate_id() {
                        y.crates.choose(k);
                    }
                    if let Some(town_pack::TownLoot::Cart(i, None)) = entry.town_source() {
                        session.fit_box = Some((i, !shift));
                    } else if entry.count > 0 {
                        if TOWN {
                            if let Some(k) = grid_cell(src) {
                                y.left_selected=drag_origin(src).is_some() && y.parent_bag().is_some();
                                if y.left_selected {y.parent_focus=k;} else {y.bag_focus=k;}
                            }
                            y.drag = Some(src);
                        } else {
                            y.claim = Some(Claim::click(src - LOOT_START, shift));
                        }
                    }
                }
            } else if y.f[0].bag[src].is_some() {
                y.inspected = src;
                if TOWN && y.inventory && keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]) {
                    let item = y.f[0].bag[src].unwrap();
                    y.f[0].toggle_favorite(item);
                    y.note("Favorite item type toggled");
                } else {
                    y.drag = Some(src);
                }
            } else {
                y.inspected = slot;
                if quick && y.f[0].bag[HAND].is_none() {
                    y.select(slot);
                }
            }
        } else if TOWN && y.inventory && matches!(gear, Some(BACKPACK | WAIST | SCOUT..=PORTER)) {
            let item = gear.unwrap();
            if y.f[0].wearing_bag(item) {
                y.drag = Some(if item != WAIST { 26 } else { 27 });
            } else {
                g.bag_button = gear;
            }
        } else if y.inventory
            && let Some(id @ 6..=11) = gear
        {
            let src = id + 14;
            if y.f[0].bag[src].is_some() {
                y.inspected = src;
                y.drag = Some(src);
                g.gear = true;
            }
        }
    }
    y.care.capture = y.inventory || was_open || g.held;
    if g.packed_dressing
        && (!y.inventory || !y.health_tab || mouse.just_pressed(MouseButton::Right))
    {
        g.packed_dressing = false;
    }
    if TOWN && mouse.just_released(MouseButton::Left) && std::mem::take(&mut g.packed_dressing) {
        y.pending_dress = viewer.iter().any(|v| *v != Interaction::None);
        y.dress_request = targets
            .iter()
            .find_map(|(i, l, _)| l.filter(|_| *i != Interaction::None).map(|l| l.0));
    }
    let inside = y.inventory
        && panel.iter().any(|(node, t)| {
            let d = (window.physical_cursor_position().unwrap_or_default()
                - t.translation().truncate())
            .abs();
            d.cmple(node.size() * 0.5).all()
        });
    if TOWN
        && inside
        && !session.placing
        && window.focused
        && !y.health_tab
        && mouse.pressed(MouseButton::Left)
        && cursor.distance(g.start) > 6.
        && y.drag.is_some()
    {
        let tab = over
            .filter(|(d, _)| (TAB_BASE..TAB_BASE + 7).contains(d))
            .map(|(d, _)| d - TAB_BASE);
        g.hover_container(y, tab);
    } else {
        g.hover_tab = None;
    }
    if TOWN && session.controlled {
        if y.drag.is_none() || !window.focused || !y.inventory || y.health_tab {
            session.placing = false;
        } else if !inside
            && cursor.distance(g.start) > 6.
            && y.drag
                .and_then(|src| town_pack::delivery::Source::from_row(y, src))
                .is_some()
        {
            // Stay in world mode even over the original (now hidden) panel.
            session.placing = true;
        }
    }
    if TOWN && mouse.just_released(MouseButton::Left)
        && let Some(item) = g.bag_button.take()
        && y.inventory && !y.health_tab
    {
        if gear == Some(carry::bag_slot(item)) {
            y.toggle_bag(item, None);
        }
    }
    if mouse.just_released(MouseButton::Left)
        && let Some(src) = y.drag.take()
        && let Some(item) = y.slot_item(src)
    {
        let model = viewer.iter().any(|v| *v != Interaction::None);
        let limb = targets
            .iter()
            .find_map(|(i, l, _)| l.filter(|_| *i != Interaction::None).map(|l| l.0));
        let last=g.bag_click.take();
        if TOWN && !shift && !session.placing && y.inventory && !y.health_tab
            && over.is_some_and(|(dst,quick)|dst==src && !quick)
            && cursor.distance(g.start)<6. && matches!(carry::bag_slot(item),BACKPACK|WAIST)
            && (is_pocket(src) || grid_cell(src).is_some())
        {
            if last.is_some_and(|(bag,slot,kind,t)| (bag,slot,kind)==(y.open_bag,src,item) && (0.0..=0.42).contains(&(y.clock-t))) {
                if let Some(k)=grid_cell(src) {
                    if let Some(parent)=drag_origin(src).map(|p|p.0).or(y.open_bag) {
                        y.open_inner(parent,k,item);
                    }
                } else {
                    let id=usize::from(item==WAIST);
                    if y.open_bag!=Some(id) {y.select_container(id);}
                }
                session.bulk=None;
                session.target_cell=None;
                session.toggle_pack=None;
            } else {
                g.bag_click=Some((y.open_bag,src,item,y.clock));
            }
        } else if TOWN && session.placing {
            session.placing = false;
            session.world_drop =
                town_pack::delivery::Source::from_row(y, src).map(|source| (source, shift));
        } else if TOWN && matches!(src, 26 | 27) {
            if let Some((dst, _)) = over.filter(|(i, _)| is_pocket(*i)) {
                y.toggle_bag(item, Some(dst));
            } else if let Some((dst,_))=over.filter(|(i,_)|*i>=LOOT_START && *i!=TAB_BASE && cursor.distance(g.start)>=6.) {
                let target=if (TAB_BASE..TAB_BASE+7).contains(&dst) {
                    y.f[0].containers().get(dst-TAB_BASE).copied().map(town_storage::Place::Pack)
                } else if let Some(k)=grid_cell(dst) {
                    session.target_cell=Some(k);
                    drag_origin(dst).map(|p|p.0).or(y.open_bag).map(town_storage::Place::Pack)
                } else {
                    y.nearby.get(dst-LOOT_START).and_then(|n|n.town_source()).and_then(|s|s.group().place())
                };
                session.deposit=target.map(|p|(p,src,false));
            } else if (shift && cursor.distance(g.start) < 6.)
                || over.is_some_and(|(i, _)| i == TAB_BASE)
            {
                y.toggle_bag(item, None);
            } else if cursor.distance(g.start) < 6.
                && (gear == Some(carry::bag_slot(item)) || over.is_some_and(|(i, _)| (TAB_BASE..TAB_BASE + 7).contains(&i)))
            {
                session.toggle_pack = Some(src - 26);
            }
        } else if TOWN && shift && cursor.distance(g.start) < 6.
            && let Some(id) = y.open_bag
            && (is_pocket(src) || src == HAND || grid_cell(src).is_some())
        {
            // Both visible panes take priority over equipment and nearby storage shortcuts.
            session.target_cell = None;
            if grid_cell(src).is_some() {
                let dest=if drag_origin(src).is_some() {id} else {y.parent_bag().map_or(carry::POCKETS,|p|p.0)};
                session.route = Some((src - LOOT_START, town_storage::Place::Pack(dest), false));
            } else {
                session.deposit = Some((town_storage::Place::Pack(id), src, false));
            }
        } else if shift && src < LOOT_START && cursor.distance(g.start) < 6. {
            if !is_pocket(src) {
                y.unequip(item);
            } else if items::CATALOG[item].action == items::Use::Equip {
                y.equip(src);
            } else if TOWN {
                session.quick_store = Some(src);
            } else {
                y.quick_store(src);
            }
        } else if TOWN && src >= LOOT_START && !y.health_tab
            && equipment_target(item).is_some_and(|target| {
                gear == Some(target) || (gear.is_none() && model && matches!(target, 6..=11))
            })
        {
            if !session.changed_rows || grid_cell(src).is_some() {
                y.claim = Some(Claim { row: src - LOOT_START, one: false, equip: true });
            }
        } else if TOWN && let Some(target @ (BACKPACK | WAIST | SCOUT..=PORTER)) = gear
            && y.f[0].wearing_bag(target) && carry::bag_slot(item) != target
        {
            let place = town_storage::Place::Pack(usize::from(target == WAIST));
            if src >= LOOT_START { session.route = Some((src-LOOT_START,place,shift)); }
            else { session.deposit = Some((place,src,shift)); }
        } else if TOWN && src >= LOOT_START {
            if !session.changed_rows || grid_cell(src).is_some() {
                if let Some((dst, _)) = over
                    && let Some(k) = grid_cell(dst)
                    && let Some(id) = drag_origin(dst).map(|p|p.0).or(y.open_bag)
                {
                    if y.parent_anchor(dst) {
                        y.note("Drop into the open bag on the right");
                    } else if let Some(from) = grid_cell(src).filter(|_| drag_origin(src).map(|p|p.0).or(y.open_bag)==Some(id)) {
                        if from != k {
                            if item == RING && y.slot_item(dst) == Some(CASE) && id < 2 {
                                session.route = Some((
                                    src - LOOT_START,
                                    town_storage::Place::Pack(22 + id * carry::STRIDE + k),
                                    false,
                                ));
                            } else if y.f[0].arrange(id, from, k).is_some() {
                                if k < carry::MOUNT { if y.left_selected { y.parent_focus=k; } else {y.bag_focus = k;} }
                            } else if k >= carry::MOUNT {
                                y.note("Item does not fit this loop");
                            }
                        } else if cursor.distance(g.start) < 6. {
                            if shift {
                                y.claim = Some(Claim::click(src - LOOT_START, true));
                            } else if item == CASE {
                                session.action = Some((src, items::Use::Open));
                            }
                        }
                    } else {
                        session.target_cell = Some(k);
                        session.route = Some((src - LOOT_START, town_storage::Place::Pack(id), shift));
                    }
                } else if let Some((dst, _)) =
                    over.filter(|(d, _)| (TAB_BASE..TAB_BASE + 7).contains(d))
                {
                    if let Some(&id) = y.f[0].containers().get(dst - TAB_BASE) {
                        session.route = Some((src - LOOT_START, town_storage::Place::Pack(id), shift));
                    }
                } else if let Some((dst, _)) = over
                    && dst != src
                    && dst >= LOOT_START
                    && let Some(to) = y
                        .nearby
                        .get(dst - LOOT_START)
                        .and_then(|n| n.town_source())
                        .and_then(|v| v.group().place())
                {
                    session.route = Some((src - LOOT_START, to, shift));
                } else if let Some((dst, _)) = over
                    && is_pocket(dst)
                    && (drag_origin(src).is_some() || cursor.distance(g.start) >= 6.)
                {
                    session.target_cell = Some(dst);
                    session.route =
                        Some((src - LOOT_START, town_storage::Place::Pack(carry::POCKETS), shift));
                } else if cursor.distance(g.start) < 6. || over.is_some_and(|(d, _)| d < LOOT_START) {
                    y.claim = Some(Claim::click(
                        src - LOOT_START,
                        if cursor.distance(g.start) < 6. {
                            shift
                        } else {
                            !shift
                        },
                    ));
                }
            }
        } else if TOWN
            && let Some((dst, _)) = over
            && let Some(k) = grid_cell(dst)
            && let Some(id) = drag_origin(dst).map(|p|p.0).or(y.open_bag)
            && !y.parent_anchor(dst)
        {
            session.target_cell = Some(k);
            session.deposit = Some((town_storage::Place::Pack(id), src, shift));
        } else if TOWN
            && item == RING
            && let Some((dst, _)) = over
            && is_pocket(dst)
            && y.slot_item(dst) == Some(CASE)
        {
            session.deposit = Some((town_storage::Place::Pack(pocket_case(dst)), src, false));
        } else if let Some((dst, _)) = over.filter(|(d, _)| *d >= LOOT_START) {
            if TOWN {
                use town_pack::TownLoot::*;
                use town_storage::Place;
                let target = if (TAB_BASE..TAB_BASE + 7).contains(&dst) {
                    y.f[0]
                        .containers()
                        .get(dst - TAB_BASE)
                        .copied()
                        .map(Place::Pack)
                } else {
                    match y.nearby.get(dst - LOOT_START).and_then(|n| n.town_source()) {
                        Some(Furniture(i, _)) => Some(Place::Furn(i)),
                        Some(Pile(at, _)) => Some(Place::Ground(at)),
                        Some(Cart(i, _)) => Some(Place::Cart(i)),
                        Some(Pack(id, _)) => Some(Place::Pack(id)),
                        _ => None,
                    }
                };
                session.deposit = target.map(|p| (p, src, shift));
            }
            let crate_id = dst
                .checked_sub(CRATE_SLOT)
                .or_else(|| y.nearby.get(dst - LOOT_START)?.crate_id());
            if let Some(k) = crate_id {
                y.deposit(src, k);
            }
        } else if y.health_tab
            && !y.needs_tab
            && y.inventory
            && item == BANDAGE
            && (model || limb.is_some())
        {
            y.pending_dress = model;
            y.dress_request = limb;
        } else if let Some((dst, quick)) = over {
            if src == HAND && y.hotbar_source(dst) == HAND {
                y.unequip(item);
            } else if quick && dst == HAND {
                y.equip(src);
            } else if TOWN && src == dst && item == CASE && !quick {
                session.toggle_pack = Some(pocket_case(src));
            } else if src == dst {
                if quick {
                    y.select(dst);
                } else if item != ARROWS {
                    y.equip(src);
                }
            } else if TOWN
                && matches!(
                    (item, y.slot_item(dst)),
                    (STICK, Some(BONE | ROCK)) | (BONE | ROCK, Some(STICK))
                )
            {
                session.action = Some((if item == STICK { dst } else { src }, items::Use::Craft));
            } else {
                y.transfer(src, dst);
            }
        } else if let Some(target) = gear {
            if g.gear && cursor.distance(g.start) < 6. {
                y.unequip(item);
            } else if equipment_target(item) == Some(target) {
                y.equip(src);
            }
        } else if model && !y.health_tab {
            y.equip(src);
        } else if cursor.distance(g.start) > 6. && !inside {
            y.drop_item(
                &mut c,
                &kit,
                src,
                TOWN && shift,
                TOWN.then_some(&mut session.pending),
            );
        }
        y.sync_hand();
    }
    if !mouse.pressed(MouseButton::Left) {
        g.held = false;
        y.drag = None;
    }
}
pub fn fonts(
    mut commands: Commands,
    mut fonts: ResMut<Assets<Font>>,
    mut labels: Query<&mut TextFont, Without<hud::LabelId>>,
) {
    let Some(root) = std::env::var_os("WINDIR") else {
        return;
    };
    let mut load = |name: &str| {
        std::fs::read(std::path::Path::new(&root).join("Fonts").join(name))
            .ok()
            .and_then(|bytes| Font::try_from_bytes(bytes).ok())
            .map(|font| fonts.add(font))
    };
    let title = load("georgiab.ttf");
    let body = load("segoeuib.ttf");
    commands.insert_resource(crate::library::Type(title.clone().unwrap_or_default(), load("seguisb.ttf").or_else(||body.clone()).unwrap_or_default(),load("segoeui.ttf").unwrap_or_default()));
    for mut label in &mut labels {
        if let Some(font) = if label.font_size >= 17. {
            &title
        } else {
            &body
        } {
            label.font = font.clone();
        }
    }
}
#[derive(Component)]
pub struct Crate(pub f32);
#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    Town(town_pack::TownLoot),
    Loose(Entity),
    Shaft(Entity, Entity),
    Body(usize, usize, usize),
    Supply(usize, usize),
}
#[derive(Clone, PartialEq)]
pub struct Nearby {
    pub label: String,
    pub item: usize,
    pub count: u16,
    pub wear: u8,
    source: Source,
    pub(crate) fish: Option<crate::town_fish::FishStats>,
    pub(crate) payload: Option<carry::Pack>,
    origin: Option<usize>,
    distance: f32,
}
impl Nearby {
    pub(crate) fn town(
        source: town_pack::TownLoot,
        label: String,
        loot: Option<Loot>,
        distance: f32,
    ) -> Self {
        Self {
            label,
            item: loot.as_ref().map_or(0, |v| v.item),
            count: loot.as_ref().map_or(1, |v| v.qty),
            wear: loot.as_ref().map_or(0, |v| v.wear),
            source: Source::Town(source),
            origin: loot.as_ref().map(|v| v.origin),
            fish: loot.as_ref().and_then(|v|v.fish),
            payload: loot.and_then(|v|v.pack),
            distance,
        }
    }
    pub(crate) fn town_source(&self) -> Option<town_pack::TownLoot> {
        match self.source {
            Source::Town(source) => Some(source),
            _ => None,
        }
    }
    pub(crate) fn materials(&self) -> bool {
        matches!(self.town_source(), Some(town_pack::TownLoot::Supplies(..)))
    }
    pub fn crate_id(&self) -> Option<usize> {
        match self.source {
            Source::Supply(k, _) => Some(k),
            _ => None,
        }
    }
}

pub struct Storage {
    pub bins: [Vec<Loot>; 3],
    pub selected: Option<usize>,
    preferred: Option<usize>,
}
impl Default for Storage {
    fn default() -> Self {
        Self {
            bins: std::array::from_fn(|k| {
                vec![Loot {
                    fish: None,
                    pack: None,
                    item: if k == 1 { BANDAGE } else { ARROWS },
                    qty: if k == 1 { 3 } else { 6 },
                    origin: HAND,
                    wear: 0,
                }]
            }),
            selected: None,
            preferred: None,
        }
    }
}
impl Storage {
    fn rows(&self, k: usize, distance: f32, rows: &mut Vec<Nearby>) {
        let bin = &self.bins[k];
        for index in 0..bin.len().max(1) {
            let entry = bin.get(index);
            rows.push(Nearby {
                fish: entry.and_then(|l| l.fish), payload: None,
                source: Source::Supply(k, index),
                label: format!("Crate {}", k + 1),
                item: entry.map_or(0, |l| l.item),
                count: entry.map_or(0, |l| l.qty),
                wear: entry.map_or(0, |l| l.wear),
                origin: None,
                distance,
            });
        }
    }
    fn choose(&mut self, k: usize) {
        self.preferred = Some(k);
        self.selected = Some(k);
    }
    fn refresh(&mut self, nearby: &[Nearby]) {
        let mut ids = nearby.iter().filter_map(Nearby::crate_id);
        self.selected = self
            .preferred
            .filter(|k| ids.clone().any(|i| i == *k))
            .or_else(|| ids.next());
    }
}
impl Yard {
    fn quick_store(&mut self, src: usize) {
        if let Some(k) = self.crates.selected {
            self.deposit(src, k);
        } else {
            self.armor_notice = "No crate within reach".into();
            self.armor_timer = 1.6;
        }
    }
    fn deposit(&mut self, src: usize, k: usize) {
        if self.f[0].hp == 0 || !self.nearby.iter().any(|n| n.crate_id() == Some(k)) {
            return;
        }
        let Some(loot) = self.f[0].take_slot(src) else {
            return;
        };
        let bin = &mut self.crates.bins[k];
        if matches!(loot.item, ARROWS | BANDAGE)
            && let Some(stack) = bin.iter_mut().find(|v| {
                v.item == loot.item
                    && v.qty
                        .checked_add(loot.qty)
                        .is_some_and(|sum| loot.item == ARROWS || sum <= u8::MAX as u16)
            })
        {
            stack.qty += loot.qty;
        } else {
            bin.push(loot);
        }
        self.crates.choose(k);
        self.sync_hand();
    }
    fn withdraw(&mut self, k: usize, index: usize, dst: Option<usize>, one: bool) -> Option<usize> {
        let loot = self.crates.bins[k].get(index)?.clone();
        let qty = if one { 1 } else { loot.qty };
        let slot = self.f[0].receive_loot(Loot { qty, ..loot.clone() }, dst)?;
        if qty == loot.qty {
            self.crates.bins[k].remove(index);
        } else {
            self.crates.bins[k][index].qty -= qty;
        }
        self.crates.choose(k);
        Some(slot)
    }
}
pub fn salvage(c: &mut Commands, kit: &art::LootKit, f: &Fighter) {
    for k in 0..5 {
        if f.gear & (1 << k) == 0 {
            continue;
        }
        let angle = k as f32 * TAU / 5.;
        let pos = f.p + vec3(angle.cos() * 0.52, 0.015, angle.sin() * 0.52);
        let e = c
            .spawn((
                Loot {
                    fish: None,
                    pack: None,
                    item: f.bag[k + 20].unwrap_or(k + 6),
                    qty: 1,
                    wear: f.durability[k],
                    origin: 20 + k,
                },
                Transform::from_translation(pos),
                Visibility::default(),
            ))
            .id();
        kit.spawn_loot(c, e, f.bag[k + 20].unwrap_or(k + 6));
    }
}
pub fn recover(
    mut c: Commands,
    mut yard: ResMut<Yard>,
    keys: Res<ButtonInput<KeyCode>>,
    loose: Query<(Entity, &Transform), (With<archery::Embedded>, Without<ChildOf>)>,
    loot: Query<(Entity, &Transform, &Loot)>,
    wounds: Query<(Entity, &health::Bleed)>,
    crates: Query<(&Transform, &Crate)>,
) {
    let y = &mut *yard;
    let f = &mut y.f[0];
    for (item, empty) in [(ARROWS, f.arrows == 0), (BANDAGE, f.bandages == 0)] {
        if empty && let Some(i) = f.bag.iter().position(|k| *k == Some(item)) {
            f.bag[i] = None;
            if y.drag == Some(i) {
                y.drag = None;
            }
        }
    }
    if keys.just_pressed(KeyCode::KeyR) || y.clear_arrows {
        y.clear_arrows = false;
        for (e, _, _) in &loot {
            c.entity(e).despawn();
        }
        y.pickup = false;
        y.pickup_item = None;
        y.nearby.clear();
        y.claim = None;
        y.loot_prompt = false;
        y.crates.refresh(&[]);
        return;
    }
    let hand = f.p + Vec3::Y * 0.9;
    let range = 2.25 * 2.25;
    let mut available = Vec::new();
    for (e, tr) in &loose {
        let axis = tr.rotation * Vec3::NEG_Z;
        let shaft = tr.translation + axis * (hand - tr.translation).dot(axis).clamp(0., 0.83);
        let d = hand.distance_squared(shaft);
        if d <= range {
            available.push(Nearby {
                fish: None, payload: None,
                source: Source::Loose(e),
                label: "Ground".into(),
                item: ARROWS,
                count: 1,
                wear: 0,
                origin: None,
                distance: d,
            });
        }
    }
    for (e, tr, l) in &loot {
        let d = hand.distance_squared(tr.translation);
        if d <= range {
            available.push(Nearby {
                fish: None, payload: None,
                source: Source::Loose(e),
                label: "Ground".into(),
                item: l.item,
                count: l.qty,
                wear: l.wear,
                origin: Some(l.origin),
                distance: d,
            });
        }
    }
    for (tr, Crate(x)) in &crates {
        let k = if *x < 0. {
            0
        } else if *x < 5. {
            1
        } else {
            2
        };
        let d = tr.translation.distance_squared(f.p);
        if d <= range {
            y.crates.rows(k, d, &mut available);
        }
    }
    for (i, z) in y.f.iter().enumerate().skip(2) {
        let d = z.p.distance_squared(y.f[0].p);
        if !z.active || z.hp > 0 || d > range {
            continue;
        }
        for k in 0..5 {
            if z.gear & (1 << k) != 0 {
                available.push(Nearby {
                    fish: None, payload: None,
                    source: Source::Body(i, k, y.waves.number),
                    label: format!("Zombie {}", i - 1),
                    item: z.bag[k + 20].unwrap_or(k + 6),
                    count: 1,
                    wear: z.durability[k],
                    origin: None,
                    distance: d,
                });
            }
        }
        for (id, w) in &wounds {
            if w.owner == i
                && let Some(arrow) = w.arrow
            {
                available.push(Nearby {
                    fish: None, payload: None,
                    source: Source::Shaft(id, arrow),
                    label: format!("Zombie {}", i - 1),
                    item: ARROWS,
                    count: 1,
                    wear: 0,
                    origin: None,
                    distance: d,
                });
            }
        }
    }
    available.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    let request = y.claim.take().and_then(|claim| {
        let source = y.nearby.get(claim.row)?.source;
        let row = available.iter().position(|v| v.source == source)?;
        Some(Claim { row, ..claim })
    });
    y.nearby = available;
    y.crates.refresh(&y.nearby);
    let first = y.nearby.first();
    y.pickup = first.is_some() && y.f[0].hp > 0 && !y.aiming && y.care.actions[0].is_none();
    let ground = y
        .nearby
        .iter()
        .position(|v| matches!(v.source, Source::Loose(_)));
    y.pickup_item = ground.map(|idx| y.nearby[idx].item);
    y.loot_prompt = ground.is_none()
        || y.nearby
            .iter()
            .any(|v| matches!(v.source, Source::Body(..) | Source::Shaft(..)));
    let quick = y.pickup && request.is_none() && keys.just_pressed(KeyCode::KeyE);
    if quick && y.loot_prompt {
        y.inventory = true;
        y.health_tab = false;
        y.care.capture = true;
    } else if y.f[0].hp > 0
        && let Some(Claim {
            row: index,
            one,
            equip,
        }) = request.or_else(|| {
            quick.then_some(Claim {
                row: ground.unwrap_or(0),
                ..default()
            })
        })
    {
        let entry = y.nearby[index].clone();
        if entry.count == 0 {
            return;
        }
        let source = entry.source;
        let distance = entry.distance;
        let qty = if one { 1 } else { entry.count };
        let stored = match source {
            Source::Supply(k, i) => y.withdraw(k, i, None, one),
            _ => y.f[0].store(entry.item, qty, entry.origin, entry.wear),
        };
        let Some(slot) = stored else {
            y.armor_notice = "Inventory full".into();
            y.armor_timer = 1.6;
            return;
        };
        if let Source::Loose(e) = source
            && qty < entry.count
        {
            c.entity(e).insert(Loot {
                fish: None,
                pack: None,
                item: entry.item,
                qty: entry.count - qty,
                wear: entry.wear,
                origin: entry.origin.unwrap_or(slot),
            });
            y.nearby[index].count -= qty;
            y.inspected = slot;
            y.sync_hand();
            return;
        }
        y.nearby.remove(index);
        match source {
            Source::Town(_) => unreachable!(),
            Source::Loose(e) => {
                c.entity(e).despawn();
            }
            Source::Supply(k, _) => {
                y.nearby.retain(|n| n.crate_id() != Some(k));
                y.crates.rows(k, distance, &mut y.nearby);
                y.nearby.sort_by(|a, b| a.distance.total_cmp(&b.distance));
            }
            Source::Body(i, k, _) => {
                y.f[i].gear &= !(1 << k);
                y.f[i].durability[k] = 0;
            }
            Source::Shaft(w, a) => {
                c.entity(w).despawn();
                c.entity(a).despawn();
            }
        }
        y.inspected = slot;
        if equip {
            y.equip(slot);
        }
        y.pickup = false;
        y.pickup_item = None;
    }
    y.sync_hand();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn double_click_nested_bag_moves_between_panes_and_returns_to_page() {
        use town_pack::Session;
        let mut app=App::new();
        app.init_resource::<Session>().init_resource::<Yard>().init_resource::<art::LootKit>()
            .init_resource::<ButtonInput<KeyCode>>().init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update,input::<true>);
        let w=app.world_mut();
        let mut win=Window::default();
        win.focused=true;
        win.set_cursor_position(Some(vec2(100.,100.)));
        w.spawn(win);
        let slot=w.spawn((hud::Slot(GRID+2),Interaction::Pressed)).id();
        w.resource_mut::<Session>().controlled = true;
        let y=&mut w.resource_mut::<Session>().into_inner().yard;
        y.inventory=true;
        let loot=|item|Loot{ fish: None,item,origin:0,qty:1,wear:0,pack:None};
        y.f[0].pack=Some(carry::Pack::new(PORTER));
        y.f[0].put_at(0,Some(42),Loot{pack:carry::starter(),..loot(BACKPACK)}).unwrap();
        y.f[0].put_at(0,Some(41),loot(APPLE)).unwrap();
        y.select_container(0);
        y.bag_focus=42;
        let click=|app:&mut App| {
            for down in [true,false] {
                let mut mouse=app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
                mouse.clear();
                if down {mouse.press(MouseButton::Left)} else {mouse.release(MouseButton::Left)}
                app.update();
            }
        };
        click(&mut app);
        assert_eq!(app.world().resource::<Session>().yard.open_bag,Some(0));
        app.world_mut().resource_mut::<Session>().yard.clock=0.6;
        click(&mut app);
        assert_eq!(app.world().resource::<Session>().yard.open_bag,Some(0));
        app.world_mut().resource_mut::<Session>().yard.clock=0.82;
        click(&mut app);
        let y=&app.world().resource::<Session>().yard;
        assert_eq!(y.parent_bag(),Some((0,42)));
        let id=y.open_bag.unwrap();
        assert_eq!(y.slot_item(y.visible_slot(DRAG_GRID+1)),Some(APPLE));
        assert!(y.parent_anchor(y.visible_slot(DRAG_GRID+2)));
        // Dropping from the left targets the chosen right-hand cell.
        let w=app.world_mut();
        w.entity_mut(slot).insert(hud::Slot(DRAG_GRID+1));
        let mut mouse=w.resource_mut::<ButtonInput<MouseButton>>();
        mouse.clear();
        mouse.press(MouseButton::Left);
        app.update();
        let w=app.world_mut();
        w.entity_mut(slot).insert(hud::Slot(GRID+3));
        let mut mouse=w.resource_mut::<ButtonInput<MouseButton>>();
        mouse.clear();
        mouse.release(MouseButton::Left);
        app.update();
        let w=app.world_mut();
        let mut s=w.resource_mut::<Session>();
        assert_eq!(s.target_cell.take(),Some(3));
        assert!(matches!(s.route.take(),Some((row,town_storage::Place::Pack(dst),false)) if row==DRAG_GRID+41-LOOT_START && dst==id));
        w.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::ShiftLeft);
        w.entity_mut(slot).insert(hud::Slot(DRAG_GRID+1));
        click(&mut app);
        let s=app.world_mut().resource_mut::<Session>().into_inner();
        assert!(matches!(s.route.take(),Some((row,town_storage::Place::Pack(dst),false)) if row==DRAG_GRID+41-LOOT_START && dst==id));
        let f=&mut s.yard.f[0];
        let mass=f.pack.as_ref().unwrap().weight();
        let l=f.pull(0,41,false).unwrap();
        f.put_in(id,l).unwrap();
        assert_eq!(f.pack.as_ref().unwrap().weight(),mass);
        assert_eq!(s.yard.slot_item(GRID),Some(APPLE));
        app.world_mut().entity_mut(slot).insert(hud::Slot(GRID));
        click(&mut app);
        let w=app.world_mut();
        assert!(matches!(w.resource_mut::<Session>().route.take(),Some((row,town_storage::Place::Pack(0),false)) if row==GRID-LOOT_START));
        w.entity_mut(slot).insert(Interaction::None);
        w.spawn((hud::HealthTab(0),Interaction::Pressed));
        click(&mut app);
        let y=&app.world().resource::<Session>().yard;
        assert_eq!((y.open_bag,y.bag_focus,y.bag_offset()),(Some(0),42,40));
        assert_eq!(y.f[0].pocket(id).unwrap().entry(0).unwrap().item,APPLE);
        click(&mut app);
        assert_eq!(app.world().resource::<Session>().yard.open_bag,None);
        let w=app.world_mut();
        w.resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::ShiftLeft);
        let y=&mut w.resource_mut::<Session>().into_inner().yard;
        y.toggle_bag(PORTER,Some(16));
        let back=w.query_filtered::<Entity,With<hud::HealthTab>>().single(w).unwrap();
        w.entity_mut(back).insert(Interaction::None);
        w.entity_mut(slot).insert((hud::Slot(16),Interaction::Pressed));
        click(&mut app);
        click(&mut app);
        let y=&app.world().resource::<Session>().yard;
        assert_eq!(y.open_bag,Some(0));
        assert!(!y.f[0].wearing_bag(BACKPACK));
        assert_eq!(y.slot_item(16),Some(PORTER));
        app.world_mut().entity_mut(slot).insert(Interaction::None);
        for id in [2,3,1] {
            app.world_mut().entity_mut(back).insert((hud::HealthTab(id),Interaction::Pressed));
            click(&mut app);
            let y=&app.world().resource::<Session>().yard;
            assert_eq!(y.health_tab,matches!(id,2..=4));
            assert_eq!(y.needs_tab,id==3);
            assert!(y.inventory);
        }
    }
    #[test]
    fn town_bag_button_moves_to_pockets_and_back() {
        use town_pack::Session;
        let mut app = App::new();
        app.init_resource::<Session>()
            .init_resource::<Yard>()
            .init_resource::<art::LootKit>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, input::<true>);
        let w = app.world_mut();
        let mut window = Window::default();
        window.focused = true;
        window.set_cursor_position(Some(vec2(100., 100.)));
        w.spawn(window);
        let waist = w.spawn((hud::EquipSlot(WAIST), Interaction::Pressed)).id();
        let mut session = w.resource_mut::<Session>();
        session.controlled = true;
        session.yard.inventory = true;
        session.yard.f[0].waist = carry::starter();
        let button = |app: &mut App, down: bool| {
            let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            mouse.clear();
            if down {
                mouse.press(MouseButton::Left);
            } else {
                mouse.release(MouseButton::Left);
            }
            app.update();
        };
        button(&mut app,true);
        button(&mut app,false);
        assert_eq!(app.world_mut().resource_mut::<Session>().toggle_pack.take(),Some(1));
        let w=app.world_mut();
        w.entity_mut(waist).insert(Interaction::None);
        let source=w.spawn((hud::Slot(0),Interaction::Pressed)).id();
        button(&mut app,true);
        let w=app.world_mut();
        w.despawn(source);
        w.entity_mut(waist).insert(Interaction::Hovered);
        button(&mut app,false);
        assert!(matches!(app.world_mut().resource_mut::<Session>().deposit.take(),
            Some((town_storage::Place::Pack(1),0,false))));
        app.world_mut().entity_mut(waist).insert(Interaction::Pressed);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::ShiftRight);
        for worn in [false, true] {
            button(&mut app, true);
            button(&mut app, false);
            let f = &app.world().resource::<Session>().yard.f[0];
            assert_eq!(f.wearing_bag(WAIST), worn);
            assert_eq!(f.bag.contains(&Some(WAIST)), !worn);
        }
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::ShiftRight);
        button(&mut app, true);
        button(&mut app, false);
        let w = app.world_mut();
        let f = &w.resource::<Session>().yard.f[0];
        let src = f.bag.iter().position(|&v| v == Some(WAIST)).unwrap();
        w.entity_mut(waist).insert(Interaction::None);
        let pocket = w.spawn((hud::Slot(src), Interaction::Pressed)).id();
        button(&mut app, true);
        button(&mut app, false);
        let s = app.world().resource::<Session>();
        assert!(s.yard.f[0].wearing_bag(WAIST));
        assert!(s.quick_store.is_none());
        let tab = TAB_BASE + s.yard.f[0].containers().iter().position(|&id| id == 1).unwrap();
        app.world_mut().entity_mut(pocket).insert(hud::Slot(tab));
        button(&mut app, true);
        button(&mut app, false);
        assert!(!app.world().resource::<Session>().yard.f[0].wearing_bag(WAIST));
    }

    #[test]
    fn town_input_distinguishes_shift_click_and_dragging_outside() {
        use town_pack::Session;
        let mut app = App::new();
        app.init_resource::<Session>()
            .init_resource::<Yard>()
            .init_resource::<art::LootKit>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, input::<true>);
        let w = app.world_mut();
        let mut window = Window::default();
        window.focused = true;
        window.set_cursor_position(Some(vec2(100., 100.)));
        let win = w.spawn(window).id();
        let slot = w.spawn((hud::Slot(8), Interaction::Pressed)).id();
        let mut session = w.resource_mut::<Session>();
        session.controlled = true;
        session.yard.inventory = true;
        session.yard.f[0].store(LOG, 6, Some(8), 0).unwrap();
        w.resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ShiftLeft);
        let button = |app: &mut App, down: bool| {
            let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            mouse.clear();
            if down {
                mouse.press(MouseButton::Left);
            } else {
                mouse.release(MouseButton::Left);
            }
            app.update();
        };
        // The open container wins even for gear and with no nearby storage.
        for id in [0,1] {
            let w=app.world_mut();
            let y=&mut w.resource_mut::<Session>().into_inner().yard;
            y.f[0].pack=carry::starter();
            y.f[0].waist=carry::starter();
            y.select_container(id);
            y.f[0].put_in(id,Loot{ fish: None,item:BONE,qty:3,wear:0,origin:0,pack:None}).unwrap();
            for src in [8,0,GRID] {
                app.world_mut().entity_mut(slot).insert(hud::Slot(src));
                button(&mut app,true);
                button(&mut app,false);
                let mut s=app.world_mut().resource_mut::<Session>();
                assert!(s.quick_store.is_none() && s.yard.claim.is_none());
                if src==GRID {
                    assert!(matches!(s.route.take(),Some((row,town_storage::Place::Pack(carry::POCKETS),false)) if row==GRID-LOOT_START));
                } else {
                    assert!(matches!(s.deposit.take(),Some((town_storage::Place::Pack(dst),i,false)) if dst==id && i==src));
                }
            }
        }
        let y=&mut app.world_mut().resource_mut::<Session>().into_inner().yard;
        y.select_container(carry::POCKETS);
        y.f[0].pack=None;
        y.f[0].waist=None;
        // Outside bag mode a Shift-click on gear still equips it.
        for (item, target, equipped) in [(6, 6, 20), (SWORD, 11, HAND)] {
            let w = app.world_mut();
            w.entity_mut(slot).insert((hud::Slot(9), Interaction::Pressed));
            let f = &mut w.resource_mut::<Session>().into_inner().yard.f[0];
            f.bag[9] = Some(item);
            f.pack_wear[9] = 2;
            f.bag[equipped] = None;
            button(&mut app, true);
            button(&mut app, false);
            let w = app.world_mut();
            let s = w.resource::<Session>();
            assert_eq!(s.yard.f[0].bag[equipped], Some(item));
            assert!(s.quick_store.is_none());
            w.entity_mut(slot).insert(Interaction::None);
            let gear = w.spawn((hud::EquipSlot(target), Interaction::Pressed)).id();
            button(&mut app, true);
            button(&mut app, false);
            let w = app.world_mut();
            let s = w.resource::<Session>();
            let f = &s.yard.f[0];
            assert_eq!(f.bag[equipped], None);
            let dst = f.bag.iter().position(|&v| v == Some(item)).unwrap();
            assert!(is_pocket(dst));
            if item == 6 { assert_eq!(f.pack_wear[dst], 2); }
            assert!(s.quick_store.is_none());
            w.despawn(gear);
        }
        app.world_mut().entity_mut(slot).insert((hud::Slot(8), Interaction::Pressed));
        button(&mut app, true);
        button(&mut app, false);
        assert_eq!(
            app.world_mut().resource_mut::<Session>().quick_store.take(),
            Some(8)
        );
        button(&mut app, true);
        app.world_mut()
            .get_mut::<Window>(win)
            .unwrap()
            .set_cursor_position(Some(vec2(650., 450.)));
        button(&mut app, true);
        let s = app.world().resource::<Session>();
        assert!(s.placing && s.yard.drag == Some(8));
        button(&mut app, false);
        let s = app.world().resource::<Session>();
        assert!(matches!(
            s.world_drop,
            Some((town_pack::delivery::Source::Slot(8), true))
        ));
        assert!(!s.placing && s.quick_store.is_none());
        assert_eq!(s.yard.f[0].wood[0], 6);

        let w = app.world_mut();
        w.entity_mut(slot).insert(Interaction::None);
        w.spawn((hud::EquipSlot(BACKPACK), Interaction::Pressed));
        w.resource_mut::<Session>().yard.f[0].pack = carry::starter();
        button(&mut app, true);
        app.world_mut().get_mut::<Window>(win).unwrap()
            .set_cursor_position(Some(vec2(740., 450.)));
        button(&mut app, false);
        let s = app.world().resource::<Session>();
        assert!(matches!(s.world_drop, Some((town_pack::delivery::Source::Slot(26), true))));
        assert!(s.yard.f[0].wearing_bag(BACKPACK));
    }

    #[test]
    fn wood_moves_merges_drops_and_splits_without_loss() {
        let mut y = Yard::default();
        assert_eq!(y.f[0].store(LOG, 6, Some(8), 0), Some(8));
        y.transfer(8, 17);
        let f = &mut y.f[0];
        assert_eq!(f.bag[8], None);
        assert_eq!(f.bag[17], Some(LOG));
        let one = f.take_drop(17, true).unwrap();
        assert_eq!((one.item, one.qty, f.wood[0]), (LOG, 1, 5));
        assert_eq!(f.store(one.item, one.qty, Some(8), 0), Some(17));
        f.split_log().unwrap();
        assert_eq!(f.wood, [5, 4, 2]);
        assert_eq!(f.take_drop(17, false).unwrap().qty, 5);
        assert_eq!(f.bag[17], None);
        assert_eq!(f.wood, [0, 4, 2]);
        let mut full = Fighter::new(0.);
        full.bag[..20].fill(Some(0));
        full.bag[17] = None;
        full.store(LOG, 1, None, 0).unwrap();
        assert!(full.split_log().is_none());
        assert_eq!(full.wood, [1, 0, 0]);
        assert_eq!(full.bag[17], Some(LOG));
    }

    #[test]
    fn nearby_click_takes_one_then_shift_takes_the_remainder() {
        let mut y = Yard::default();
        y.crates.bins[0] = vec![Loot {
            fish: None,
            pack: None,
            item: ARROWS,
            qty: 7,
            origin: 0,
            wear: 0,
        }];
        let before = y.f[0].arrows;
        for (shift, gained) in [(false, 1), (true, 7)] {
            let claim = Claim::click(0, shift);
            assert!(!claim.equip);
            y.withdraw(0, claim.row, None, claim.one).unwrap();
            assert_eq!(y.f[0].arrows, before + gained);
            assert_eq!(y.crates.bins[0].first().map_or(0, |v| v.qty), 7 - gained);
        }
    }
    #[test]
    fn hotbar_deposit_moves_only_the_visible_item_and_never_merges_weapons() {
        let mut y = Yard::default();
        y.crates.rows(0, 1., &mut y.nearby);
        y.crates.refresh(&y.nearby);
        y.f[0].bag[y.selected] = Some(0);
        y.quick_store(y.selected);
        assert_eq!(y.f[0].bag[HAND], Some(1));
        assert_eq!(y.slot_item(y.selected), None);
        assert_eq!(y.crates.bins[0][1].item, 0);
        y.quick_store(HAND);
        y.withdraw(0, 1, Some(9), false).unwrap();
        assert_eq!(y.f[0].bag[0], Some(0));
        assert_eq!(y.f[0].bag[9], Some(0));
        assert_eq!(y.slot_item(y.selected), None);
    }
    #[test]
    fn empty_crate_accepts_worn_equipment_and_keeps_each_piece_distinct() {
        let mut y = Yard::default();
        y.crates.bins[0].clear();
        y.crates.rows(0, 1., &mut y.nearby);
        assert_eq!(y.nearby[0].count, 0);
        assert_eq!(y.slot_item(LOOT_START), None);
        assert!(y.f[0].absorb_arrow(1));
        y.deposit(20, 0);
        assert!(!y.f[0].protected(1));
        assert_eq!(y.f[0].store(6, 1, Some(7), 1), Some(7));
        y.deposit(7, 0);
        y.nearby.clear();
        y.crates.rows(0, 1., &mut y.nearby);
        assert_eq!(y.nearby.len(), 2);
        assert_eq!((y.nearby[0].wear, y.nearby[1].wear), (2, 1));
        y.withdraw(0, 1, Some(8), false).unwrap();
        y.withdraw(0, 0, Some(9), false).unwrap();
        assert_eq!(y.f[0].wear_at(8), 1);
        assert_eq!(y.f[0].wear_at(9), 2);
        assert!(y.crates.bins[0].is_empty());
    }
    #[test]
    fn full_bag_or_overflow_does_not_consume_crate_contents() {
        let mut y = Yard::default();
        y.crates.rows(0, 1., &mut y.nearby);
        y.deposit(HAND, 0);
        assert_eq!(y.f[0].weapon, 3);
        y.f[0].bag[..20].fill(Some(0));
        assert!(y.withdraw(0, 1, None, false).is_none());
        assert_eq!(y.crates.bins[0][1].item, 1);
        y.f[0].bag[4] = Some(ARROWS);
        y.f[0].arrows = u16::MAX;
        assert!(y.withdraw(0, 0, None, false).is_none());
        assert_eq!(y.crates.bins[0][0].qty, 6);
        assert_eq!(y.f[0].arrows, u16::MAX);
    }
    #[test]
    fn quick_transfer_respects_selection_and_distance() {
        let mut y = Yard::default();
        y.crates.rows(2, 1., &mut y.nearby);
        y.crates.rows(1, 2., &mut y.nearby);
        y.crates.refresh(&y.nearby);
        assert_eq!(y.crates.selected, Some(2));
        y.crates.choose(1);
        y.quick_store(4);
        assert_eq!(y.f[0].arrows, 0);
        assert_eq!(y.crates.bins[1][1].qty, 12);
        y.nearby.clear();
        y.crates.refresh(&y.nearby);
        y.quick_store(0);
        assert_eq!(y.f[0].bag[0], Some(0));
        y.crates.rows(2, 1., &mut y.nearby);
        y.crates.refresh(&y.nearby);
        y.quick_store(3);
        assert_eq!(y.crates.bins[2][1].qty, 8);
    }
    #[test]
    fn dragging_onto_held_pocket_stows_and_swaps_the_visible_items() {
        let mut y = Yard::default();
        y.select(0);
        assert_eq!(y.slot_item(0), None);
        y.transfer(1, 0);
        assert_eq!(y.slot_item(0), Some(1));
        assert_eq!(y.slot_item(1), Some(0));
        assert_eq!(y.slot_item(HAND), None);
        y.select(0);
        assert_eq!(y.slot_item(HAND), Some(1));
        assert_eq!(y.slot_item(0), None);
        y.select(0);
        assert_eq!(y.slot_item(HAND), None);
        assert_eq!(y.slot_item(0), Some(1));
        assert_eq!(y.f[0].bag.iter().filter(|v| **v == Some(0)).count(), 1);
    }
    #[test]
    fn equipped_items_never_duplicate_in_backpack() {
        let mut y = Yard::default();
        for slot in [1, 0, 2, 1, 3, 4, 1] {
            y.select(slot);
            let f = &y.f[0];
            for id in [0, 1, 4, 5, 6, 7, 8, 9, 10] {
                assert_eq!(f.bag.iter().filter(|v| **v == Some(id)).count(), 1);
            }
            if let Some(item) = f.bag[HAND] {
                assert_eq!(y.slot_item(slot), None);
                assert!(!f.bag[..20].contains(&Some(item)));
            }
        }
    }
    #[test]
    fn dropped_armor_cannot_be_toggled_back_on() {
        let mut y = Yard::default();
        let f = &mut y.f[0];
        let helmet = f.take_slot(20).unwrap();
        assert!(!f.protected(1));
        f.gear = f.owned_armor();
        assert!(!f.protected(1));
        f.receive(helmet.item, helmet.qty, Some(5));
        y.equip(5);
        assert!(y.f[0].protected(1));
    }
    #[test]
    fn alternate_chest_clothes_keep_identity_condition_and_slot_across_saves() {
        for item in [items::LEATHER_VEST, items::LINEN_SHIRT] {
            assert_eq!(items::armor_slot(item), Some(1));
            let mut f = Fighter::new(-1.);
            let source = f.store(item, 1, None, 2).unwrap();
            f.swap_slots(source, 21);
            assert_eq!(f.bag[21], Some(item));
            assert_eq!(f.wear_at(21), 2);
            assert_ne!(f.gear & (1 << 1), 0);
            let bytes = serde_json::to_vec(&crate::town_pack::Equipment::capture(&f, 0)).unwrap();
            let equipment: crate::town_pack::Equipment = serde_json::from_slice(&bytes).unwrap();
            let mut yard = Yard::default();
            equipment.load(&mut yard);
            let restored = &mut yard.f[0];
            assert_eq!(restored.bag[21], Some(item));
            assert_eq!(restored.wear_at(21), 2);
            let recovered = restored.take_slot(21).unwrap();
            assert_eq!((recovered.item, recovered.wear), (item, 2));
            assert_eq!(restored.gear & (1 << 1), 0);
        }
    }
    #[test]
    fn pickup_merges_recovered_ammo() {
        let mut f = Fighter::new(-1.);
        let stack = f.take_slot(4).unwrap();
        assert_eq!(f.arrows, 0);
        f.receive(ARROWS, 1, None);
        f.receive(stack.item, stack.qty, Some(stack.origin));
        assert_eq!(f.arrows, 13);
        assert_eq!(f.bag.iter().filter(|s| **s == Some(ARROWS)).count(), 1);
    }
    #[test]
    fn held_sticks_keep_their_stack_until_the_last_one_is_used() {
        let mut y = Yard::default();
        let slot = y.f[0].store(STICK, 3, None, 0).unwrap();
        y.equip(slot);
        assert_eq!(y.f[0].weapon, STICK);
        assert_eq!(y.f[0].carried(&[STICK]).unwrap().qty, 1);
        assert_eq!(y.f[0].bag[HAND], Some(STICK));
        assert_eq!(y.f[0].wood[2], 2);
        y.unequip(STICK);
        assert_eq!(y.f[0].bag.iter().filter(|s| **s == Some(STICK)).count(), 1);
        y.select(y.selected);
        assert_eq!(y.f[0].take_drop(HAND, false).unwrap().qty, 2);
        y.sync_hand();
        assert_eq!(y.f[0].weapon, 3);
    }
    #[test]
    fn items_in_backpack_can_equip_to_empty_hand() {
        let mut y = Yard::default();
        y.f[0].bag.swap(0, 10);
        y.equip(10);
        assert_eq!(y.f[0].weapon, 0);
        assert_eq!(y.f[0].bag[HAND], Some(0));
        assert!(y.f[0].bag[..20].iter().all(|v| *v != Some(0)));
        y.unequip(0);

        assert_eq!(y.f[0].weapon, 3);
    }
}

#[test]
fn worn_loot_keeps_individual_condition() {
    let mut y = Yard::default();
    let f = &mut y.f[0];
    assert!(f.absorb_arrow(1));
    assert_eq!(f.wear_at(20), 2);
    assert_eq!(f.store(6, 1, Some(13), 1), Some(13));
    y.equip(13);
    assert_eq!(y.f[0].wear_at(20), 1);
    assert_eq!(y.f[0].wear_at(13), 2);
    let dropped = y.f[0].take_slot(13).unwrap();
    assert_eq!(dropped.wear, 2);
    assert!(y.f[0].protected(1));
    assert!(y.f[0].absorb_arrow(1));
    assert_eq!(y.f[0].bag[20], None);
    assert!(!y.f[0].protected(1));
    assert_eq!(y.f[0].store(6, 1, Some(13), dropped.wear), Some(13));
    y.equip(13);
    assert_eq!(y.f[0].wear_at(20), 2);
}

#[test]
fn drag_hover_preserves_original_cell_across_tabs() {
    let mut y = Yard::default();
    let f = &mut y.f[0];
    f.pack = carry::starter();
    f.waist = carry::starter();
    let cup = Loot {
        fish: None,
        item: CUP,
        wear: 2,
        qty: 1,
        origin: 0,
        pack: None,
    };
    f.put_in(0, cup.clone()).unwrap();
    f.put_in(
        1,
        Loot {
            item: CLOTH,
            wear: 0,
            ..cup
        },
    )
    .unwrap();
    y.open_bag = Some(0);
    y.drag = Some(GRID);
    let mut g = Gesture::default();
    g.hover_container(&mut y, Some(2));
    y.clock = 0.2;
    g.hover_container(&mut y, Some(2));
    assert_eq!(y.open_bag, Some(0));
    g.hover_container(&mut y, None);
    y.clock = 0.5;
    g.hover_container(&mut y, Some(2));
    assert_eq!(y.open_bag, Some(0));
    for (tab, bag) in [(2, Some(1)), (0, None), (1, Some(0)), (2, Some(1))] {
        g.hover_container(&mut y, Some(tab));
        y.clock += 0.3;
        g.hover_container(&mut y, Some(tab));
        assert_eq!(y.open_bag, bag);
        let src = y.drag.unwrap();
        assert_eq!(y.slot_item(src), Some(CUP));
        assert_eq!(src == GRID, bag == Some(0));
        assert!(matches!(
            y.source_entry(src - LOOT_START).unwrap().town_source(),
            Some(town_pack::TownLoot::Pack(0, Some(0)))
        ));
    }
    assert_eq!(y.slot_item(GRID), Some(CLOTH));
    y.drag = Some(LOOT_START);
    g.hover_container(&mut y, Some(1));
    y.clock += 0.3;
    g.hover_container(&mut y, Some(1));
    assert_eq!(y.drag, Some(LOOT_START));
    assert_eq!(y.open_bag, Some(0));
}

#[test]
fn held_item_reserves_its_number_until_stowed() {
    let mut y=Yard::default();
    y.f[0].bag[..20].fill(Some(CUP));
    y.f[0].bag[1]=None;
    y.f[0].bag[HAND]=Some(1);
    y.selected=1;
    y.sync_hand();
    let before=y.f[0].weight();
    assert!(y.f[0].store(SWORD,1,None,0).is_none());
    assert_eq!(y.hotbar_source(1),HAND);
    y.unequip(1);
    assert_eq!(y.f[0].bag[1],Some(1));
    assert_eq!(y.f[0].bag[HAND],None);
    assert!((before-y.f[0].weight()).abs()<0.001);
}

#[test]
fn same_species_catches_keep_separate_profiles_when_swapped() {
    let mut f = Fighter::new(0.);
    let m = crate::town::Map::blank(16);
    let fish = |i| crate::town_fish::Catch { key: [1,3,i], item: KOI }.loot(&m);
    let small = fish(0);
    let large = fish(2);
    let a = f.receive_loot(small.clone(), None).unwrap();
    let b = f.receive_loot(large.clone(), None).unwrap();
    assert_ne!(a,b);
    f.swap_slots(a,b);
    assert_eq!(f.take_slot(a).unwrap().fish,large.fish);
    assert_eq!(f.take_slot(b).unwrap().fish,small.fish);
    assert!(f.fish_slots.is_empty());
    assert_eq!(f.store(KOI,1,Some(a),0),Some(a));
    assert!(f.take_slot(a).unwrap().fish.is_none());
}
