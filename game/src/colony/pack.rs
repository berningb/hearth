use super::*;
#[path = "pack/book.rs"]
pub(crate) mod book;
impl Fighter {
    /// Wear is usage, so an item with the ordinary initial state of zero is new.
    pub(crate) fn work_use(&mut self, item:usize)->bool {
        let slot=if self.bag[inventory::HAND]==Some(item){inventory::HAND}
            else if let Some(i)=self.bag.iter().position(|x|*x==Some(item)){i}
            else{return false;};
        let wear=self.wear_at(slot);
        if items::condition(wear).0<=1 {
            if self.take_slot(slot).is_none(){return false;}
            if slot==inventory::HAND {self.weapon=3;}
        } else { self.set_wear(slot,wear+1); }
        true
    }
}

impl Equipment {
    pub(crate) fn worn_armor(&self, slot: usize) -> Option<usize> {
        self.bag.get(20 + slot).copied().flatten()
            .filter(|&item| crate::items::armor_slot(item) == Some(slot))
    }
    pub(crate) fn has_water(&self) -> bool {
        self.bag.iter().enumerate().any(|(i, id)|
            matches!(*id, Some(inventory::CUP | inventory::CANTEEN)) && self.pack_wear.get(i).is_some_and(|&v| v > 0))
            || [&self.pack, &self.waist].into_iter().flatten().any(|p|
                p.rows().any(|(_, l)| matches!(l.item, inventory::CUP | inventory::CANTEEN) && l.wear > 0))
    }
    pub(crate) fn refill_canteens(&mut self) {
        for (slot, item) in self.bag.iter().enumerate() {
            if *item == Some(inventory::CANTEEN) && let Some(charges) = self.pack_wear.get_mut(slot) {
                *charges = (*charges).max(2);
            }
        }
    }
    pub(crate) fn take_water(&mut self) -> bool {
        if let Some(i) = self.bag.iter().enumerate().position(|(i, id)|
            matches!(*id, Some(inventory::CUP | inventory::CANTEEN)) && self.pack_wear.get(i).is_some_and(|&v| v > 0))
        { self.pack_wear[i] -= 1; return true; }
        [&mut self.pack, &mut self.waist].into_iter().flatten().any(|p| p.take_sip())
    }
    /// Water held by each clothing layer, indexed helmet/chest/legs/gloves/boots.
    /// It is independent of durability and stays with the saved equipment slot.
    pub(crate) fn wet_clothing(&mut self, amount: u8) {
        for i in 0..5 {
            if self.gear & (1 << i) != 0 {
                self.moisture[i] = self.moisture[i].saturating_add(amount).min(100);
            }
        }
    }
    pub(crate) fn dry_clothing(&mut self, amount: u8) {
        for i in 0..5 {
            self.moisture[i] = self.moisture[i].saturating_sub(amount);
        }
    }
    pub(crate) fn clothing_wetness(&self) -> u8 {
        (0..5).filter(|i| self.gear & (1 << i) != 0)
            .map(|i| self.moisture[i]).max().unwrap_or(0)
    }
    pub(crate) fn has_loose(&self,item:usize)->bool {self.bag.contains(&Some(item))}
    pub(crate) fn work_uses(&self,item:usize)->Option<u8>{
        let slot=if self.bag.get(inventory::HAND)==Some(&Some(item)){inventory::HAND}
            else {self.bag.iter().position(|x|*x==Some(item))?};
        Some(items::condition(self.pack_wear.get(slot).copied().unwrap_or(0)).0)
    }
    pub(crate) fn reinforced(&self)->bool{
        items::tool(self.weapon) && self.pack_wear.get(inventory::HAND).is_some_and(|wear|wear & items::REINFORCED!=0)
    }
    pub(crate) fn work_use(&mut self,item:usize)->bool {
        let mut f=Fighter::new(0.);
        self.apply(&mut f);
        if !f.work_use(item){return false;}
        self.sync(&f);
        true
    }
}
use crate::{editor::Edit, inventory::Loot, town::Town};
use serde::{Deserialize, Serialize};

/// Only portable equipment is saved. Combat, gestures and arena supplies stay local.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Equipment {
    #[serde(default)]
    favorites: u64,
    #[serde(default)]
    favorites_high: u64,
    #[serde(default = "carry::starter")]
    pub(crate) pack: Option<carry::Pack>,
    #[serde(default = "carry::starter")]
    pub(crate) waist: Option<carry::Pack>,
    bag: Vec<Option<usize>>,
    arrows: u16,
    #[serde(default)]
    pub(crate) wood: [u16; 3],
    #[serde(default)]
    pub(crate) rocks: u16,
    #[serde(default)]
    pub(crate) food: [u16; 3],
    #[serde(default)]
    berries: u16,
    #[serde(default)]
    blueberries: u16,
    #[serde(default)]
    blackberries: u16,
    #[serde(default)]
    bone_dust: u16,
    #[serde(default)] eggs:u16,
    #[serde(default)] nests:u16,
    #[serde(default)] leaves:u16,
    // A Vec keeps pre-Healwort eight-entry saves loadable after adding the ninth seed.
    #[serde(default)] seeds: Vec<u16>,
    #[serde(default)]
    flour: u16,
    #[serde(default)]
    bread: u16,
    #[serde(default)]
    cooked_meat: u16,
    #[serde(default)]
    fibers: [u16; 2],
    #[serde(default)]
    pub(crate) bones: u16,
    bandages: u8,
    #[serde(default, skip_serializing_if="std::collections::BTreeMap::is_empty")]
    portable_stacks: std::collections::BTreeMap<usize, u16>,
    #[serde(default)]
    bait: u16,
    #[serde(default, skip_serializing_if="std::collections::BTreeMap::is_empty")]
    fish_slots: std::collections::BTreeMap<usize, crate::town_fish::FishStats>,
    pack_wear: Vec<u8>,
    durability: [u8; 5],
    #[serde(default)]
    pub(crate) moisture: [u8; 5],
    selected: usize,
    pub gear: u8,
    pub weapon: usize,
    #[serde(default)]
    sword_issued: bool,
    #[serde(default)]
    organized: bool,
}

impl Default for Equipment {
    fn default() -> Self {
        let mut f = Fighter::new(-1.);
        f.wear(0);
        f.pack = carry::starter();
        f.waist = carry::starter();
        f.bag.swap(1, 25);
        f.weapon = 3;
        f.bag[2] = Some(inventory::SWORD);
        Self::capture(&f, 2)
    }
}

impl Equipment {
    pub(crate) fn armor_points(&self) -> u8 {
        self.durability.iter().enumerate()
            .filter(|(i, _)| self.gear & (1 << i) != 0)
            .map(|(_, wear)| (*wear).min(3))
            .sum()
    }

    pub(crate) fn seed_count(&self, item: usize) -> u32 {
        if !inventory::SEEDS.contains(&item) {
            return 0;
        }
        let pockets = if self.bag.contains(&Some(item)) {
            self.seeds.get(inventory::seed_slot(item).expect("known seed")).copied().unwrap_or(0).into()
        } else {
            0
        };
        pockets + [&self.pack, &self.waist].into_iter().flatten()
            .flat_map(|pack| pack.rows())
            .filter(|(_, loot)| loot.item == item)
            .map(|(_, loot)| u32::from(loot.qty))
            .sum::<u32>()
    }

    pub(crate) fn fishing_bait(&self) -> u16 {
        self.bait + [&self.pack,&self.waist].into_iter().flatten()
            .flat_map(|bag| bag.rows()).filter(|(_, loot)| loot.item == inventory::BAIT)
            .map(|(_,loot)| loot.qty).sum::<u16>()
    }
    pub(crate) fn holds_rod(&self) -> bool {
        self.bag.get(inventory::HAND) == Some(&Some(inventory::ROD))
    }

    /// Equip the rod through the same inventory path used by the hotbar.
    pub(crate) fn equip_fishing_rod(&mut self) -> bool {
        use inventory::{HAND, ROD};
        if self.holds_rod() {
            return true;
        }
        let mut yard = Yard::default();
        self.load(&mut yard);
        let fighter = &yard.f[0];
        if let Some(source) = fighter.bag.iter().position(|item| *item == Some(ROD)) {
            yard.equip(source);
        } else if let Some((bag, slot)) = inventory::packed_supply(fighter, ROD) {
            if yard.equip_packed_rod(bag, slot).is_none() {
                return false;
            }
        }
        if yard.f[0].bag[HAND] != Some(ROD) {
            return false;
        }
        
        *self = Self::capture(&yard.f[0], yard.selected);
        
        true
    }
    // Earlier saves put every acquired item in the personal grid. Never disturb
    // an existing loadout, numbered slots, favorites, equipment or excess stock.
    pub(crate) fn organize_legacy(&mut self) {
        if self.organized {
            return;
        }
        self.organized = true;
        if ![self.pack.as_ref(), self.waist.as_ref()]
            .into_iter()
            .all(|p| p.is_some_and(|b| b.rows().next().is_none()))
        {
            return;
        }
        let mut f = Fighter::new(-1.);
        self.apply(&mut f);
        for slot in 5..20 {
            let Some(id) = f.bag[slot] else { continue };
            if !items::portable(id) || inventory::has_favorite(self.favorites, self.favorites_high, id) {
                continue;
            }
            let preferred = match id {
                4
                | 5
                | inventory::RATION
                | inventory::APPLE
                | inventory::BERRIES..=inventory::BLACKBERRIES
                | inventory::CUP
                | inventory::ROCK
                | inventory::RING => 1,
                inventory::LOG..=inventory::MEAT | inventory::CLOTH | inventory::CASE => 0,
                _ => continue,
            };
            if f.stow_slot(preferred, slot, false).is_none() {
                let _ = f.stow_slot(1 - preferred, slot, false);
            }
        }
        let issued = self.sword_issued;
        self.sync(&f);
        self.sword_issued = issued;
    }
    pub(crate) fn selected_condition(&self) -> u8 {
        self.pack_wear.get(self.selected).copied().unwrap_or(0)
    }
    pub(crate) fn outfit(&mut self, role: usize) {
        use inventory::*;
        let mut f = Fighter::new(-1.);
        self.apply(&mut f);
        // Spawn with armor packed so unequipped gear doesn't fill Pockets.
        for slot in 5..20 {
            if f.bag[slot].is_some_and(|item| crate::items::armor_slot(item).is_some()) {
                let _=f.stow_slot(0,slot,false);
            }
        }
        for (item, qty, wear) in [
            (CUP, 1, 3),
            (CLOTH, 1, 0),
            match role {
                0 => (STICK, 3, 0),
                1 => (APPLE, 2, 0),
                _ => (BONE, 2, 0),
            },
        ] {
            let _ = f.put_in(
                if item == CUP { 1 } else { 0 },
                Loot {
                    fish: None,
                    item,
                    qty,
                    wear,
                    origin: 0,
                    pack: None,
                },
            );
        }
        if role == 1 {
            // One of the starter loadouts can fish as soon as a shore is reachable.
            for (item, qty) in [(ROD, 1), (BAIT, 5)] {
                let _ = receive_ground(&mut f, Loot { fish: None, item, qty, wear: 0, origin: 0, pack: None }, None);
            }
        }
        self.sync(&f)
    }
    pub(crate) fn sync_readied_gear(&mut self, fighter: &Fighter) {
        let sword_issued = self.sword_issued
            || fighter.bag.contains(&Some(inventory::SWORD))
            || fighter.packed_count(inventory::SWORD) > 0;
        
        *self = Self::capture(fighter, fighter.hand_home);
        
        self.sword_issued = sword_issued;
    }

    pub(crate) fn ready_staff(&mut self) {
        let mut f = Fighter::new(-1.);
        self.apply(&mut f);
        if !f.bag.contains(&Some(inventory::STAFF)) {
            if f.bag[25].is_none() {
                f.bag[25] = Some(inventory::STAFF);
            } else if let Some(i) = f.bag.iter().position(Option::is_none) {
                f.bag[i] = Some(inventory::STAFF);
            }
        }
        if f.bag[25].is_none()
            && let Some(i) = f.bag.iter().position(|v| *v == Some(inventory::STAFF))
        {
            f.bag.swap(i, 25);
        }
        f.weapon = f.bag[25].unwrap_or(3);
        self.sync(&f);
    }
    pub(crate) fn age(&mut self, day: bool) {
        for (id, state) in self.bag.iter().zip(&mut self.pack_wear) {
            if let Some(item) = id {
                items::age(*item, state, day)
            }
        }
        for p in [&mut self.pack, &mut self.waist].into_iter().flatten() {
            p.age(day)
        }
    }
    fn spoiled_stack(&self, item: usize) -> bool {
        self.bag.iter().zip(&self.pack_wear)
            .any(|(&id, &age)| id == Some(item) && items::spoiled(item, age))
    }
    pub(crate) fn has_food(&self, k: usize) -> bool {
        let Some(&item) = inventory::FOOD_ITEMS.get(k) else { return false; };
        let count = match item {
            inventory::BERRIES => self.berries,
            inventory::BLUEBERRIES => self.blueberries,
            inventory::BLACKBERRIES => self.blackberries,
            inventory::BREAD => self.bread,
            inventory::EGG => self.eggs,
            inventory::COOKED_MEAT => self.cooked_meat,
            _ => self.food[k],
        };
        (count > 0 && !self.spoiled_stack(item))
            || [self.pack.as_ref(), self.waist.as_ref()]
                .iter()
                .flatten()
                .any(|p| p.rows().any(|(_, l)| l.item == item && !items::spoiled(item, l.wear)))
    }
    pub(crate) fn carry_speed(&self) -> f32 {
        let mut f = Fighter::new(-1.);
        self.apply(&mut f);
        f.carry_speed()
    }
    pub(crate) fn spend_food(&mut self, k: usize) -> bool {
        let Some(&item) = inventory::FOOD_ITEMS.get(k) else { return false; };
        let spoiled = self.spoiled_stack(item);
        let count = match item {
            inventory::BERRIES => &mut self.berries,
            inventory::BLUEBERRIES => &mut self.blueberries,
            inventory::BLACKBERRIES => &mut self.blackberries,
            inventory::BREAD => &mut self.bread,
            inventory::EGG => &mut self.eggs,
            inventory::COOKED_MEAT => &mut self.cooked_meat,
            _ => &mut self.food[k],
        };
        if *count == 0 || spoiled {
            for p in [&mut self.pack, &mut self.waist].into_iter().flatten() {
                let slot = p
                    .rows()
                    .find(|(_, l)| l.item == item && !items::spoiled(item, l.wear))
                    .map(|(i, _)| i);
                if let Some(i) = slot {
                    return p.remove(i, true).is_some();
                }
            }
            return false;
        }
        let Some(slot) = self.bag
            .iter()
            .position(|v| *v == Some(item))
        else {
            return false;
        };
        *count -= 1;
        if *count == 0 {
            self.bag[slot] = None;
            if let Some(wear) = self.pack_wear.get_mut(slot) {
                *wear = 0;
            }
        }
        true
    }
    pub(crate) fn take_ration(&mut self) -> bool {
        if self.selected >= 5
            || self.bag[25].is_some()
            || self.bag[self.selected] != Some(inventory::RATION)
        {
            return false;
        }
        self.bag[self.selected] = None;
        true
    }

    pub(crate) fn ammo(&self) -> u16 {
        [self.pack.as_ref(), self.waist.as_ref()]
            .iter()
            .flatten()
            .flat_map(|p| p.rows())
            .filter(|(_, l)| l.item == inventory::ARROWS)
            .fold(self.arrows, |n, (_, l)| n.saturating_add(l.qty))
    }
    pub(crate) fn shoot(&mut self) -> bool {
        if self.weapon == 1 && self.arrows == 0 {
            for p in [&mut self.pack, &mut self.waist].into_iter().flatten() {
                let slot = p
                    .rows()
                    .find(|(_, l)| l.item == inventory::ARROWS)
                    .map(|(i, _)| i);
                if let Some(i) = slot {
                    return p.remove(i, true).is_some();
                }
            }
        }
        if self.weapon != 1 || self.arrows == 0 {
            return false;
        }
        self.arrows -= 1;
        if self.arrows == 0 {
            for slot in &mut self.bag {
                if *slot == Some(inventory::ARROWS) {
                    *slot = None;
                }
            }
        }
        true
    }

    pub(crate) fn worn_bags(&self) -> (bool, bool) {
        (self.pack.as_ref().is_some_and(|p|!self.bag.contains(&Some(p.kind()))),
         self.waist.is_some() && !self.bag.contains(&Some(inventory::WAIST)))
    }
    pub(crate) fn capture(f: &Fighter, selected: usize) -> Self {
        Self {
            favorites: f.favorites,
            favorites_high: f.favorites_high,
            pack: f.pack.clone(),
            waist: f.waist.clone(),
            bag: f.bag.clone(),
            arrows: f.arrows,
            wood: f.wood,
            rocks: f.rocks,
            food: f.food,
            berries: f.berries,
            blueberries: f.blueberries,
            blackberries: f.blackberries,
            bone_dust: f.bone_dust,
            eggs:f.eggs,nests:f.nests,leaves:f.leaves,
            seeds: f.seeds.to_vec(),
            flour: f.flour,
            bread: f.bread,
            cooked_meat: f.cooked_meat,
            fibers: f.fibers,
            bones: f.bones,
            bandages: f.bandages,
            portable_stacks: f.portable_stacks.clone(),
            bait: f.bait,
            fish_slots: f.fish_slots.clone(),
            pack_wear: f.pack_wear.clone(),
            durability: f.durability,
            moisture: f.garment_water,
            selected,
            gear: f.gear,
            weapon: f.weapon,
            sword_issued: true,
            organized: true,
        }
    }

    pub(crate) fn load(&self, y: &mut Yard) {
        if self.selected >= 5 || self.bag.len()<26 || self.pack_wear.len()<20 || self.pack_wear.len()>self.bag.len()
            || self.bag.iter().flatten().any(|id| !items::portable(*id))
            || self.bag[25].is_some_and(|id| id != 4 && !inventory::hand_item(id))
            || (0..5).any(|i| self.bag[20 + i].is_some() != (self.durability[i] > 0)
                || self.bag[20 + i].is_some_and(|id| items::armor_slot(id) != Some(i)))
            || self.durability.iter().any(|&v| v > 3)
            || self.moisture.iter().any(|&v| v > 100)
            || self.portable_stacks.iter().any(|(id, qty)| !matches!(*id, inventory::HERB | inventory::MEDICINE | inventory::MEDKIT) || *qty == 0 || !self.bag.contains(&Some(*id)))
            || self.bag.iter().flatten().any(|id| matches!(*id, inventory::HERB | inventory::MEDICINE | inventory::MEDKIT) && self.portable_stacks.get(id).is_none_or(|qty| *qty == 0))
            || self
                .pack_wear
                .iter()
                .enumerate()
                .any(|(i, &v)| !carry::valid_state(self.bag[i], v))
        {
            return Equipment::default().load(y);
        }
        self.apply(&mut y.f[0]);
        // Old saves get one sword, without replacing an existing hotbar item.
        if !self.sword_issued && !self.bag.contains(&Some(inventory::SWORD)) {
            let slot = (0..20)
                .cycle()
                .skip(2)
                .take(20)
                .find(|&i| self.bag[i].is_none());
            if let Some(i) = slot {
                y.f[0].bag[i] = Some(inventory::SWORD);
            }
        }
        y.selected = self.selected;
    }
    pub(crate) fn apply(&self, f: &mut Fighter) {
        f.favorites = self.favorites;
        f.favorites_high = self.favorites_high;
        f.pack = self.pack.clone();
        f.waist = self.waist.clone();
        f.bag.clone_from(&self.bag);
        f.hand_home = self.selected;
        f.arrows = self.arrows;
        f.wood = self.wood;
        f.rocks = self.rocks;
        f.food = self.food;
        f.berries = self.berries;
        f.blueberries = self.blueberries;
        f.blackberries = self.blackberries;
        f.bone_dust = self.bone_dust;
        f.eggs=self.eggs; f.nests=self.nests; f.leaves=self.leaves;
        f.seeds = [0; crate::inventory::SEEDS.len()];
        for (dst, src) in f.seeds.iter_mut().zip(&self.seeds) { *dst = *src; }
        f.flour = self.flour;
        f.bread = self.bread;
        f.cooked_meat = self.cooked_meat;
        f.fibers = self.fibers;
        f.bones = self.bones;
        f.bandages = self.bandages;
        f.portable_stacks.clone_from(&self.portable_stacks);
        f.bait = self.bait;
        f.fish_slots.clone_from(&self.fish_slots);
        f.pack_wear.clone_from(&self.pack_wear);
        f.town_pockets=true;
        f.grow_pockets();
        f.durability = self.durability;
        f.garment_water=self.moisture;
        f.gear = (0..5)
            .filter(|i| self.durability[*i] > 0)
            .fold(0, |mask, i| mask | (1 << i));
        f.weapon = f.bag[25].unwrap_or(3);
    }
    pub(crate) fn sync(&mut self, f: &Fighter) {
        
        *self = Self::capture(f, self.selected);
        
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drop {
    pub loot: Loot,
    pub at: [f32; 3],
    // Arrows store impact direction and penetration. Placed torches store the
    // wall normal (zero on ground) and remain excluded from automatic hauling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embedded: Option<[f32; 4]>,
}
impl Drop {
    pub(crate) fn valid(&self) -> bool {
        items::portable(self.loot.item)
            && self.loot.qty > 0
            && carry::valid_state(Some(self.loot.item), self.loot.wear)
            && Vec3::from_array(self.at).is_finite()
    }
}

#[derive(Resource, Default)]
pub struct Session {
    pub(crate) patient_hint:String,
    pub(crate) book:book::Book,
    pub active: bool,
    pub yard: Yard,
    pub pending: Vec<Drop>,
    pub name: String,
    pub needs: [f32; 9],
    scroll: f32,
    scene: Option<(u64, editor::LootScene)>,
    pub(crate) filter: Filter,
    pub(crate) deposit: Option<(town_storage::Place, usize, bool)>,
    pub(crate) toggle_pack: Option<usize>,
    pub(crate) target_cell: Option<usize>,
    pub(crate) route: Option<(usize, town_storage::Place, bool)>,
    cart_focus: Option<usize>,
    pub(crate) fit_box: Option<(usize, bool)>,
    pub(crate) quick_store: Option<usize>,
    pub(crate) controlled: bool,
    pub(crate) placing: bool,
    preview: Option<delivery::Destination>,
    pub(crate) world_drop: Option<(delivery::Source, bool)>,
    placement_focus: Option<Vec3>,
    pub(crate) bulk: Option<Bulk>,
    pub(crate) changed_rows: bool,
    pub(crate) scale: f32,
    pub(crate) menu: Option<items::Menu>,
    pub(crate) action: Option<(usize, items::Use)>,
    pub(crate) owner: Option<usize>,
}

impl Yard {
    pub(crate) fn parent_bag(&self)->Option<(usize,usize)> {
        self.open_bag.and_then(carry::parent_cell)
    }
    pub(crate) fn parent_offset(&self)->usize {
        let Some((id,anchor))=self.parent_bag() else {return 0};
        let cell=if self.parent_focus>=carry::MOUNT {anchor}else{self.parent_focus};
        cell.min(self.f[0].grid_len(id).saturating_sub(1))/carry::PAGE*carry::PAGE
    }
    fn bag_available(&self,id:usize)->bool {
        if let Some((parent,_))=carry::parent_cell(id) {
            return self.f[0].pocket(parent).is_some() && self.f[0].pocket(id).is_some()
        }
        if id<2 {return self.f[0].pocket(id).is_some()}
        self.f[0].containers().contains(&id)
    }
    pub(crate) fn open_inner(&mut self,parent:usize,k:usize,item:usize)->Option<()> {
        let id=carry::child_id(parent,k,item)?;
        self.f[0].pocket(id)?;
        self.parent_focus=k;
        self.open_bag=Some(id);
        self.bag_focus=0;
        self.left_selected=false;
        self.drag=None;
        self.claim=None;
        Some(())
    }
    pub(crate) fn back_container(&mut self) {
        if let Some((parent,focus))=self.parent_bag() {
            self.select_container(parent);
            if self.open_bag.is_some() { self.bag_focus=focus; }
        } else {self.select_container(carry::POCKETS);}
    }
    pub(crate) fn select_container(&mut self, id: usize) {
        self.left_selected=false;
        self.pocket_page = self.pocket_page_index();
        self.open_bag = (id != carry::POCKETS
            && self.open_bag != Some(id)
            && self.bag_available(id))
        .then_some(id);
        self.bag_focus = if self.open_bag.is_none() {self.pocket_page * carry::PAGE} else {0};
        self.drag = None;
        self.claim = None;
    }
}
pub fn playing(s: Res<Session>) -> bool {
    s.active
}

pub fn prepare(
    mut s: ResMut<Session>,
    mut t: ResMut<Town>,
    e: Res<Edit>,
    keys: Res<ButtonInput<KeyCode>>,
    wheel: Res<AccumulatedMouseScroll>,
    slots: Query<(&hud::Slot, &Interaction)>,
    scale: Res<UiScale>,
    time: Res<Time>,
) {
    if e.watch || e.player.is_none() {
        if e.watch || t.command.as_deref() == Some("Items") {
            t.command = None;
        }
        s.active = false;
        s.yard.inventory = false;
        t.items_open = false;
        t.health_walk = false;
        return;
    }
    let requested = t.command.as_deref() == Some("Items");
    let aimed = t.loot_focus.take();
    let cart = t.cart_focus.take();
    let production = t.production_focus.take().filter(|_| requested && e.player.is_some());
    let chest = t.crate_focus.take().filter(|_| requested);
    let Some(index) = e
        .player
        .as_ref()
        .map(|p| p.index)
    else {
        return;
    };
    let Some(person) = t.map.objects.get(index)
        .filter(|o| e.player.is_some() || (!o.dead() && !o.undead()))
        .and_then(|o| o.person.as_ref()) else {
        s.active = false;
        s.yard.inventory = false;
        t.items_open = false;
        return;
    };
    let s = &mut *s;
    s.scale = scale.0;
    s.controlled = e.player.is_some();
    s.needs = town_colony::values(person);
    s.name.clone_from(&person.name);
    let changed_owner = s.owner != Some(index) || s.controlled != e.player.is_some();
    if changed_owner || !s.active {
        s.yard.auto_dress = false;
        s.yard.quick_dress = false;
        s.owner = Some(index);
        s.book=default();
        if let Some(saved) = &person.saved_book {
            s.book.restore(saved, &t.map);
        }
        s.bulk = None;
        s.placing = false;
        s.quick_store = None;
        s.world_drop = None;
        if changed_owner {
            s.yard.open_bag = None;
            s.yard.health_tab = false;
            s.yard.needs_tab = false;
            s.yard.inspected = person.equipment.selected.min(4);
        }
        s.target_cell = None;
        s.toggle_pack = None;
        s.route = None;
        if changed_owner { s.filter = Filter::All; }
        s.menu = None;
        s.yard.drag = None;
        s.yard.nearby.clear();
    }
    if !s.active {
        s.active = true;
    }
    let y = &mut s.yard;
    person.equipment.load(y);
    town_health::load(&t.map.objects[index], &mut y.f[0]);
    y.f[0].p = person.position;
    y.f[0].yaw = person.heading;
    y.clock = time.elapsed_secs();
    if requested {
        t.map.colony.storage.open = false;
        t.map.colony.open = false;
        t.command = None;
        y.inventory = chest.is_some() || cart.is_some() || !y.inventory;
        y.drag = None;
        if let Some(i) = production && let Some(o) = t.map.objects.get(i) {
            s.book.open_production(i, o);
            s.menu = None;
            s.bulk = None;
            s.action = None;
            y.claim = None;
            y.inventory = true;
        }
        if production.is_some() || chest.is_some() || cart.is_some() || aimed.is_some() {
            y.select_container(carry::POCKETS);
            y.health_tab = false;
            y.needs_tab = false;
            y.inspected = if y.f[0].bag[25].is_some() { 25 } else { y.selected };
        }
    }
    if (t.map.colony.open || t.map.colony.storage.open) && !keys.just_pressed(KeyCode::Tab) {
        y.drag = None;
        s.active = false;
        return;
    }
    let number = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
    ]
    .iter()
    .position(|k| keys.just_pressed(*k));
    if !s.book.open && y.inventory && !y.health_tab && s.menu.is_none() {
        let over_grid = slots.iter().any(|(slot, hover)| *hover != Interaction::None && (inventory::grid_cell(slot.0).is_some() || (5..20).contains(&slot.0)));
        let delta = if keys.just_pressed(KeyCode::PageDown) || (over_grid && wheel.delta.y < 0.) {
            1
        } else if keys.just_pressed(KeyCode::PageUp) || (over_grid && wheel.delta.y > 0.) {
            -1
        } else { 0 };
        let offset = y.bag_offset();
        let pockets = slots.iter().any(|(slot, hover)| *hover != Interaction::None && slot.0 < 20);
        if y.parent_bag().is_some() && delta!=0 && slots.iter().any(|(slot,h)|*h!=Interaction::None && inventory::parent_slot(slot.0)) {
            let pages=y.f[0].grid_len(y.parent_bag().unwrap().0).div_ceil(carry::PAGE);
            y.parent_focus=(y.parent_offset()/carry::PAGE).saturating_add_signed(delta).min(pages-1)*carry::PAGE;
            y.left_selected=false;
        } else if y.open_bag.is_some() && pockets && delta != 0 {
            y.pocket_page = y.pocket_page_index().saturating_add_signed(delta).min(y.f[0].pocket_pages()-1);
        } else if delta != 0 || (y.bag_focus < carry::MOUNT && y.bag_focus >= offset + carry::PAGE) {
            y.left_selected=false;
            y.bag_focus = (offset / carry::PAGE).saturating_add_signed(delta).min(y.bag_pages()-1) * carry::PAGE;
            if y.open_bag.is_none() && y.inspected>=5 && inventory::is_pocket(y.inspected) {
                y.inspected=y.visible_slot(5);
            }
        }
    }
    if t.tool != "Plan:Mine" && keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]) && !y.inventory {
        let unit = if wheel.unit == bevy::input::mouse::MouseScrollUnit::Pixel {
            42.
        } else {
            1.
        };
        s.scroll += wheel.delta.y / unit;
    } else {
        s.scroll = 0.;
    }
    let steps = s.scroll.trunc() as i32;
    s.scroll -= steps as f32;
    if !s.book.open && let Some(i) = number
        .or_else(|| (steps != 0).then_some((y.selected as i32 - steps).rem_euclid(5) as usize))
    {
        y.select(i);
    }
    if y.inventory || keys.just_pressed(KeyCode::Tab) {
        if s.scene.as_ref().is_none_or(|(rev, _)| *rev != t.revision) {
            s.scene = Some((t.revision, editor::LootScene::build(&t)));
        }
        let scene = &s.scene.as_ref().unwrap().1;
        let old = std::mem::take(&mut y.nearby);
        let from = y.f[0].p;
        discover(y, &t.map, index, |p| {
            scene.loot_path(&t.map, from, p, e.player.as_ref())
        });
        if changed_owner || aimed.is_some() || cart.is_some() || chest.is_some() {
            s.cart_focus = cart;
            s.filter = chest.map(Filter::Furniture).or_else(|| aimed.map(Filter::Body)).unwrap_or_default();
        }
        if let Some(i) = s.cart_focus {
            y.nearby.sort_by_key(|n| n.town_source().is_none_or(|src| src.group() != Filter::Cart(i)));
        }
        let mut filters = vec![Filter::All];
        for n in &y.nearby {
            if let Some(src) = n.town_source() {
                let group = src.group();
                if !filters.contains(&group) {
                    filters.push(group);
                }
            }
        }
        if let Some(id) = s
            .toggle_pack
            .take()
            .or_else(|| (!s.book.open && keys.just_pressed(KeyCode::KeyI)).then_some(0))
            && !y.health_tab
        {
            y.select_container(id);
            s.bulk = None;
            s.menu = None;
        }
        if y.open_bag
            .is_some_and(|id| !y.bag_available(id))
        {
            y.back_container();
            s.menu = None;
            s.bulk = None;
        }
        if chest.is_some() && !filters.contains(&s.filter) {
            y.inventory = false;
            t.notice = "Move closer to the container".into();
        }
        if !filters.contains(&s.filter) {
            // A disappearing body must not turn a held request into Take All.
            if s.filter != Filter::All {
                s.menu = None;
                y.drag = None;
            }
            s.filter = Filter::All;
        }
        if !s.book.open && (keys.just_pressed(KeyCode::BracketRight) || keys.just_pressed(KeyCode::BracketLeft)) {
            let at = filters.iter().position(|v| *v == s.filter).unwrap_or(0);
            s.filter = filters[(at
                + if keys.just_pressed(KeyCode::BracketRight) {
                    1
                } else {
                    filters.len() - 1
                })
                % filters.len()];
        }
        if !s.book.open && s.filter != Filter::All {
            y.nearby
                .retain(|n| n.town_source().is_some_and(|src| src.group() == s.filter));
        }
        s.changed_rows = old != y.nearby;
        if s.changed_rows {
            if y.drag
                .is_some_and(|i| i >= crate::inventory::LOOT_START && inventory::grid_cell(i).is_none())
            {
                y.drag = None;
            }
            if s.menu
                .is_some_and(|m| m.slot >= crate::inventory::LOOT_START && inventory::grid_cell(m.slot).is_none())
            {
                s.menu = None;
            }
        }
    } else {
        y.nearby.clear();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TownLoot {
    Furniture(usize, Option<usize>),
    Cart(usize, Option<usize>),
    Pile([i32; 2], Option<usize>),
    Pack(usize, Option<usize>),
    River(IVec2),
    Ground(usize),
    GroundBag(usize, usize),
    Fragments(usize),
    Carcass(town_harvest::Carcass),
    Wood(&'static str),
    Body(usize, usize),
    BodyPack(usize, usize),
    Supplies(usize, usize),
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Filter {
    #[default]
    All,
    Ground,
    Body(usize),
    Furniture(usize),
    Cart(usize),
    Pile([i32; 2]),
    Pack(usize),
}
impl TownLoot {
    pub(crate) fn group(self) -> Filter {
        match self {
            Self::Pile(at, _) => Filter::Pile(at),
            Self::Cart(i, _) => Filter::Cart(i),
            Self::Pack(i, _) => Filter::Pack(i),
            Self::Furniture(i, _) => Filter::Furniture(i),
            Self::BodyPack(i, _) | Self::Body(i, _) | Self::Supplies(i, _) => Filter::Body(i),
            _ => Filter::Ground,
        }
    }
}

impl Filter {
    pub(crate) fn place(self) -> Option<town_storage::Place> {
        use town_storage::Place;
        match self {
            Self::Cart(i) => Some(Place::Cart(i)),
            Self::Furniture(i) => Some(Place::Furn(i)),
            Self::Pile(at) => Some(Place::Ground(at)),
            Self::Pack(i) => Some(Place::Pack(i)),
            _ => None,
        }
    }
}
enum Move {
    Take(TownLoot, usize, u16, u8),
}
pub(crate) struct Bulk {
    moves: crate::timed_action::Actions<Move>,
    total: usize,
    start: Vec3,
    hp: i32,
    filter: Filter,
}
impl Bulk {
    fn begin(y: &Yard, filter: Filter) -> Option<Self> {
        let f = &y.f[0];
        let mut moves: Vec<Move> = y
            .nearby
            .iter()
            .filter_map(|n| {
                let source = n.town_source()?;
                (n.count > 0).then_some(Move::Take(source, n.item, n.count, n.wear))
            })
            .collect();
        // Pop higher vector indices first. Remove indexed debris before grouped wood.
        moves.sort_by_key(|v| matches!(v, Move::Take(TownLoot::Fragments(_) | TownLoot::Carcass(_), ..)));
        let mut queue = crate::timed_action::Actions::default();
        for step in moves.into_iter().rev() {
            queue.push(step, 0.32);
        }
        (queue.len() > 0).then_some(Self {
            total: queue.len(),
            moves: queue,
            start: f.p,
            hp: f.hp,
            filter,
        })
    }
    fn interrupted(&self, f: &Fighter, filter: Filter) -> bool {
        f.p.distance_squared(self.start) > 0.04 || f.hp < self.hp || filter != self.filter
    }
}
impl Session {
    pub(crate) fn progress(&self) -> Option<String> {
        let b = self.bulk.as_ref()?;
        Some(format!(
            "Moving {} of {}    {:.0}%\nT to cancel",
            b.total - b.moves.len() + 1,
            b.total,
            100. * b.moves.front()?.fraction()
        ))
    }
}
const REACH_SQ: f32 = 2.25 * 2.25;

#[cfg(test)]
pub(crate) fn refresh_loot(y: &mut Yard, m: &town::Map, index: usize) {
    discover(y, m, index, |_| true);
}
fn discover(y: &mut Yard, m: &town::Map, index: usize, clear: impl Fn(Vec3) -> bool) {
    use inventory::Nearby;
    y.nearby.clear();

    for (id, d) in m.debris.iter().enumerate() {
        let body = town_harvest::Carcass::Animal(id);
        if let Some((at, _)) = body.contents(m) {
            let distance = at.distance_squared(y.f[0].p);
            if distance <= REACH_SQ && clear(at) {
                y.nearby.push(Nearby::town(
                    TownLoot::Carcass(body), d.remains().unwrap(), body.loot(m), distance,
                ));
            }
            continue;
        }
        if d.fragments() {
            let distance = d.position().distance_squared(y.f[0].p);
            if distance <= REACH_SQ && clear(d.position()) {
                let loot = Loot {
                    fish: None,
                    pack: None,
                    item: inventory::BONE,
                    qty: 3,
                    wear: 0,
                    origin: 0,
                };
                y.nearby.push(Nearby::town(
                    TownLoot::Fragments(id),
                    "Ground".into(),
                    Some(loot),
                    distance,
                ));
            }
            continue;
        }
        let Some(name) = d.wood() else { continue };
        let distance = d.position().distance_squared(y.f[0].p);
        if distance > REACH_SQ || !clear(d.position()) {
            continue;
        }
        let source = TownLoot::Wood(name);
        if let Some(stack) = y
            .nearby
            .iter_mut()
            .find(|n| n.town_source() == Some(source))
        {
            stack.count = stack.count.saturating_add(1);
        } else {
            let item = match name {
                "Stick" => inventory::STICK,
                "Log" => inventory::LOG,
                _ => inventory::PLANK,
            };
            let loot = Loot {
                fish: None,
                pack: None,
                item,
                qty: 1,
                wear: 0,
                origin: 0,
            };
            y.nearby.push(Nearby::town(
                source,
                "Click or drag to pack".into(),
                Some(loot),
                distance,
            ));
        }
    }
    for r in town_fish::river::nearby(m, y.f[0].p) {
        if clear(r.closest(y.f[0].p)) {
            let loot = Loot {
                fish: None,
                pack: None,
                item: r.item,
                qty: 1,
                wear: 0,
                origin: 0,
            };
            y.nearby.push(Nearby::town(
                TownLoot::River(r.cell),
                "River".into(),
                Some(loot),
                r.closest(y.f[0].p).distance_squared(y.f[0].p),
            ));
        }
    }
    for (id, drop) in m.drops.iter().enumerate() {
        let distance = Vec3::from_array(drop.at).distance_squared(y.f[0].p);
        if drop.valid() && distance <= REACH_SQ && clear(Vec3::from_array(drop.at)) {
            y.nearby.push(Nearby::town(
                TownLoot::Ground(id),
                "Ground".into(),
                Some(drop.loot.clone()),
                distance,
            ));
            if let Some(pack) = &drop.loot.pack {
                let label = items::NAMES[drop.loot.item];
                for (cell, loot) in pack.rows() {
                    y.nearby.push(Nearby::town(
                        TownLoot::GroundBag(id, cell),
                        format!("Ground / {label}"),
                        Some(loot),
                        distance,
                    ));
                }
            }
        }
    }
    for at in town_storage::ground_stores(m) {
        let place = town_storage::Place::Ground(at);
        let Some(point) = town_storage::access(m, place, y.f[0].p).filter(|at| clear(*at)) else {
            continue;
        };
        let d = point.distance_squared(y.f[0].p);
        let label = format!("Ground store  {}/20", town_storage::occupancy(m, place));
        let mut h = Nearby::town(TownLoot::Pile(at, None), label.clone(), None, d);
        h.count = 0;
        y.nearby.push(h);
        for (k, l) in town_storage::contents(m, place) {
            y.nearby.push(Nearby::town(
                TownLoot::Pile(at, Some(k)),
                label.clone(),
                Some(l),
                d,
            ));
        }
    }
    for id in 0..m.colony.fauna.carts.len() {
        let place = town_storage::Place::Cart(id);
        let Some(at) = town_storage::access(m, place, y.f[0].p).filter(|at| clear(*at)) else {
            continue;
        };
        let d = at.distance_squared(y.f[0].p);
        let (_, kg) = town_storage::cargo(m, id);
        let label = format!(
            "Cart #{}  {}/{}  {:.1} kg",
            id + 1,
            town_storage::occupancy(m, place),
            town_storage::limit(m, place),
            kg
        );
        let mut h = Nearby::town(TownLoot::Cart(id, None), label.clone(), None, d);
        h.count = 0;
        y.nearby.push(h);
        for (k, l) in town_storage::contents(m, place) {
            y.nearby.push(Nearby::town(
                TownLoot::Cart(id, Some(k)),
                label.clone(),
                Some(l),
                d,
            ));
        }
    }
    for (id, o) in m.objects.iter().enumerate() {
        if let Some(at) = town_storage::access(m, id, y.f[0].p)
            && clear(at)
        {
            let d = at.distance_squared(y.f[0].p);
            let label = format!("{} #{}", o.kind, id + 1);
            let mut header = Nearby::town(
                TownLoot::Furniture(id, None),
                format!(
                    "{label}   {}/{}",
                    town_storage::occupancy(m, id),
                    town_storage::capacity(o)
                ),
                None,
                d,
            );
            header.count = 0;
            y.nearby.push(header);
            for (k, l) in town_storage::contents(m, id) {
                y.nearby.push(Nearby::town(
                    TownLoot::Furniture(id, Some(k)),
                    label.clone(),
                    Some(l),
                    d,
                ));
            }
        }
        let body = town_harvest::Carcass::Hare(id);
        if let Some((at, _)) = body.contents(m) {
            let distance = at.distance_squared(y.f[0].p);
            if distance <= REACH_SQ && clear(at) {
                y.nearby.push(Nearby::town(
                    TownLoot::Carcass(body), "Hare carcass".into(), body.loot(m), distance,
                ));
            }
            continue;
        }
        if id == index || !town_harvest::available_body(o) {
            continue;
        }
        let p = o.person.as_ref().unwrap();
        let distance = p.position.distance_squared(y.f[0].p);
        if distance > REACH_SQ || !clear(p.position) {
            continue;
        }
        let label = format!("{} #{}", p.name, id + 1);
        let mut src = town_health::fighter(o);
        for id_bag in 0..2 {
            if let Some(pack) = src.pocket(id_bag) {
                for (k, l) in pack.rows() {
                    y.nearby.push(Nearby::town(
                        TownLoot::BodyPack(id, k + carry::STRIDE * id_bag),
                        format!("{label} / {}", src.bag_name(id_bag)),
                        Some(l),
                        distance,
                    ));
                }
            }
        }
        for slot in 0..src.bag.len().max(28) {
            if let Some(loot) = src.take_slot(slot) {
                y.nearby.push(Nearby::town(
                    TownLoot::Body(id, slot),
                    format!(
                        "{} / {}",
                        label,
                        match slot {
                            26 => "Back",
                            27 => "Waist",
                            25 => "Hand",
                            20..=24 => "Worn",
                            _ => "Pack",
                        }
                    ),
                    Some(loot),
                    distance,
                ));
            }
        }
        for (k, (item, qty)) in [
            (14, p.bag[0]),
            (17, p.bag[1]),
            (18, p.bag[2]),
            (19, p.supplies.apples),
            (16, p.supplies.bones),
            (15, p.supplies.sticks),
            (13, p.supplies.logs),
        ]
        .into_iter()
        .enumerate()
        {
            if qty == 0 {
                continue;
            }
            let loot = Loot {
                fish: None,
                pack: None,
                item,
                qty: qty.min(u16::MAX as u32) as u16,
                wear: 0,
                origin: 0,
            };
            y.nearby.push(Nearby::town(
                TownLoot::Supplies(id, k),
                format!("{label} / Supplies"),
                Some(loot),
                distance,
            ));
        }
    }
}

#[cfg(test)]
pub(crate) fn claim_loot(
    y: &mut Yard,
    m: &mut town::Map,
    index: usize,
    row: usize,
    dst: Option<usize>,
    equip: bool,
) -> Option<()> {
    transfer(y, m, index, row, dst, equip, false, |_, _| true)
}

fn transfer(
    y: &mut Yard,
    m: &mut town::Map,
    index: usize,
    row: usize,
    dst: Option<usize>,
    equip: bool,
    one: bool,
    clear: impl Fn(&town::Map, Vec3) -> bool,
) -> Option<()> {
    let entry = y.source_entry(row)?;
    let source = entry.town_source()?;
    let pos = m.objects.get(index)?.person.as_ref()?.position;
    if equip && crate::items::armor_slot(entry.item).is_some() {
        let mut work = m.clone();
        let mut next = y.f[0].clone();
        let incoming = extract(y, &mut work, index, &mut next, row, false, clear)?;
        next.wear_looted_armor(incoming, source)?;
        y.f[0] = next;
        *m = work;
        if inventory::grid_cell(row + inventory::LOOT_START).is_none() {
            y.nearby.remove(row);
        }
        y.inspected = crate::items::armor_slot(entry.item).unwrap() + 20;
        return Some(());
    }
    // An explicit equip swaps loaded packs atomically, even from a nested cell.
    if equip && matches!(carry::bag_slot(entry.item),inventory::BACKPACK|inventory::WAIST) {
        let mut work=m.clone();
        let mut next=y.f[0].clone();
        let incoming=extract(y,&mut work,index,&mut next,row,false,clear)?;
        let origin=if incoming.item==inventory::WAIST {27}else{26};
        if let Some(old)=next.take_slot(origin) {
            work.drops.push(Drop{loot:old,at:pos.to_array(),embedded:None});
        }
        next.receive_loot(incoming,None)?;
        y.f[0]=next;
        *m=work;
        if inventory::grid_cell(row+inventory::LOOT_START).is_none(){y.nearby.remove(row);}
        y.inspected=origin;
        return Some(());
    }
    if equip && entry.item == inventory::ROD
        && let TownLoot::Pack(bag, Some(slot)) = source
    {
        return y.equip_packed_rod(bag, slot);
    }
    let amount = if one { 1 } else { entry.count };
    let same = |l: Loot| l.item == entry.item && l.wear == entry.wear && l.qty == entry.count && l.fish == entry.fish;
    let slot = match source {
        TownLoot::Pack(id, k) => {
            let mut next = y.f[0].clone();
            let l = next.pull(id, k?, one)?;
            if l.item != entry.item || l.qty != amount || l.wear != entry.wear || l.fish != entry.fish {
                return None;
            }
            let slot = next.receive_loot(l, dst)?;
            y.f[0] = next;
            Some(slot)
        }
        TownLoot::Cart(_, k) | TownLoot::Pile(_, k) | TownLoot::Furniture(_, k) => {
            let i = source.group().place()?;
            let at = town_storage::access(m, i, pos)?;
            if !clear(m, at) {
                return None;
            }
            Some(town_storage::withdraw(
                m,
                i,
                k?,
                &mut y.f[0],
                (entry.item, entry.count, entry.wear),
                one,
                dst,
            )?)
        }
        TownLoot::Wood(name) => {
            let pos = m.objects.get(index)?.person.as_ref()?.position;
            let mut stored = None;
            for id in (0..m.debris.len()).rev() {
                let d = &m.debris[id];
                if d.wood() == Some(name)
                    && d.position().distance_squared(pos) <= REACH_SQ
                    && clear(m, d.position())
                {
                    let Some(slot) = d.store_wood(&mut y.f[0], dst) else {
                        break;
                    };
                    stored = Some(slot);
                    m.debris.remove(id);
                    if one {
                        break;
                    }
                }
            }
            Some(stored?)
        }
        TownLoot::Carcass(body) => {
            let (at, qty) = body.contents(m)?;
            if !same(body.loot(m)?) || qty != entry.count
                || at.distance_squared(pos) > REACH_SQ || !clear(m, at)
            {
                return None;
            }
            Some(body.withdraw(m, &mut y.f[0], amount, dst)?)
        }
        TownLoot::Fragments(id) => {
            let d = m.debris.get(id)?;
            let at = d.position();
            if !d.fragments() || at.distance_squared(pos) > REACH_SQ || !clear(m, at) {
                return None;
            }
            let slot = y.f[0].store(inventory::BONE, amount, dst, 0)?;
            if amount < 3 {
                m.drops.push(Drop {
                    at: at.to_array(),
                    loot: Loot {
                        fish: None,
                        pack: None,
                        item: inventory::BONE,
                        qty: 3 - amount,
                        origin: slot,
                        wear: 0,
                    },
                    embedded: None,
                });
            }
            m.debris.remove(id);
            Some(slot)
        }
        TownLoot::River(cell) => {
            let r = town_fish::river::find(m, cell)?;
            if r.item != entry.item
                || !r.in_reach(pos)
                || !clear(m, r.closest(pos))
            {
                return None;
            }
            Some(r.store(m, &mut y.f[0], dst)?)
        }
        TownLoot::GroundBag(id, cell) => {
            let drop = m.drops.get(id)?;
            let at = Vec3::from_array(drop.at);
            if !drop.valid() || pos.distance_squared(at) > REACH_SQ || !clear(m, at) {
                return None;
            }
            let pack = m.drops[id].loot.pack.as_mut()?;
            let loot = pack.entry(cell)?;
            if !same(loot.clone()) { return None; }
            Some(pack.withdraw(&mut y.f[0], cell, Loot { qty: amount, ..loot }, dst)?)
        }
        TownLoot::Ground(id) => {
            let drop = m.drops.get(id)?;
            let at = Vec3::from_array(drop.at);
            if !same(drop.loot.clone()) || pos.distance_squared(at) > REACH_SQ || !clear(m, at) {
                return None;
            }
            Some(move_drop(&mut y.f[0], m, id, dst, amount)?)
        }
        TownLoot::BodyPack(id, _) | TownLoot::Body(id, _) | TownLoot::Supplies(id, _) => {
            let at = m.objects.get(id)?.person.as_ref()?.position;
            if pos.distance_squared(at) > REACH_SQ || !clear(m, at) {
                return None;
            }
            let o = m.objects.get_mut(id)?;
            if id == index
                || !town_harvest::available_body(o)
                || o.person.as_ref()?.position.distance_squared(y.f[0].p) > REACH_SQ
            {
                return None;
            }
            let slot = if let TownLoot::BodyPack(_, k) = source {
                let eq = &mut o.person.as_mut()?.equipment;
                let pack = if k < carry::STRIDE {
                    eq.pack.as_mut()?
                } else {
                    eq.waist.as_mut()?
                };
                let k = k % carry::STRIDE;
                let l = pack.entry(k)?;
                if !same(l.clone()) {
                    return None;
                }
                Some(pack.withdraw(&mut y.f[0], k, Loot { qty: amount, ..l }, dst)?)
            } else if let TownLoot::Body(_, origin) = source {
                let mut src = town_health::fighter(o);
                if !same(src.take_slot(origin)?) {
                    return None;
                }
                let mut src = town_health::fighter(o);
                let loot = src.take_drop(origin, one)?;
                let slot = y.f[0].receive_loot(loot, dst)?;
                src.weapon = src.bag[25].unwrap_or(3);
                o.person.as_mut()?.equipment.sync(&src);
                Some(slot)
            } else {
                let TownLoot::Supplies(_, k) = source else {
                    return None;
                };
                let p = o.person.as_mut()?;
                let stock = match k {
                    0..=2 => &mut p.bag[k],
                    3 => &mut p.supplies.apples,
                    4 => &mut p.supplies.bones,
                    5 => &mut p.supplies.sticks,
                    _ => &mut p.supplies.logs,
                };
                if (*stock).min(u16::MAX as u32) != entry.count as u32 {
                    return None;
                }
                let left = stock.checked_sub(amount as u32)?;
                let slot = y.f[0].store(entry.item, amount, dst, 0)?;
                *stock = left;
                Some(slot)
            };
            town_harvest::check_empty(&mut m.objects[id]);
            slot
        }
    };
    // Keep the row and scroll extent steady when a click takes only one.
    if inventory::grid_cell(row + crate::inventory::LOOT_START).is_none() {
        if one && entry.count > 1 && !matches!(source, TownLoot::Fragments(_)) {
            y.nearby[row].count -= 1;
        } else {
            y.nearby.remove(row);
        }
    }
    if let Some(slot) = slot.filter(|&i| i < crate::inventory::LOOT_START) {
        y.inspected = slot;
        if equip {
            y.equip(slot);
        }
    }
    Some(())
}

// Stage both ends, so a full or unreachable destination leaves the original intact.
fn route_item(y: &mut Yard, town: &mut town::Map, index: usize, row: usize,
              id: town_storage::Place, one: bool, target: Option<usize>,
              clear: impl Fn(&town::Map, Vec3) -> bool) -> Option<()> {
    let mut map = town.clone();
    let mut f = y.f[0].clone();
    let source = y.source_entry(row)?.town_source()?;
    let mut stacks = Vec::new();
    if source == TownLoot::Wood("Bundle") {
        // Debris bundles yield both materials.
        let mut tmp = Yard::default();
        tmp.f[0].bag.fill(None);
        tmp.nearby.push(y.source_entry(row)?);
        transfer(&mut tmp, &mut map, index, 0, None, false, one, &clear)?;
        stacks.extend((0..20).filter_map(|k| tmp.f[0].take_slot(k)));
    } else {
        stacks.push(extract(y, &mut map, index, &mut f, row, one, &clear)?);
    }
    if stacks.is_empty() { return None; }
    if let town_storage::Place::Pack(bag) = id {
        for (k, loot) in stacks.into_iter().enumerate() {
            let cell = if k == 0 { target } else { None };
            if bag == carry::POCKETS {
                f.receive_at(loot, cell)?;
            } else {
                f.put_at(bag, cell, loot)?;
            }
        }
    } else {
        if source.group().place() == Some(id) { return None; }
        let at = town_storage::access(&map, id, f.p)?;
        if !clear(&map, at) { return None; }
        for loot in stacks {
            let qty = loot.qty;
            if town_storage::stow_loot(&mut map, id, loot)? != qty { return None; }
        }
    }
    y.f[0] = f;
    *town = map;
    Some(())
}

// Isolate the selected stack from carried stacks of the same item.
fn collect_into(
    y: &mut Yard,
    m: &mut town::Map,
    index: usize,
    row: usize,
    bag: usize,
    one: bool,
    clear: impl Fn(&town::Map, Vec3) -> bool,
) -> Option<()> {
    let mut staged = m.clone();
    let mut f = y.f[0].clone();
    let l = extract(y, &mut staged, index, &mut f, row, one, clear)?;
    f.put_in(bag, l)?;
    y.f[0] = f;
    *m = staged;
    Some(())
}
fn extract(
    y: &Yard,
    m: &mut town::Map,
    index: usize,
    f: &mut Fighter,
    row: usize,
    one: bool,
    clear: impl Fn(&town::Map, Vec3) -> bool,
) -> Option<Loot> {
    let n = y.source_entry(row)?;
    if let TownLoot::Pack(id, Some(k)) = n.town_source()? {
        let l = f.pull(id, k, one)?;
        return (l.item == n.item && l.wear == n.wear && l.qty == if one { 1 } else { n.count })
            .then_some(l);
    }
    let mut tmp = Yard::default();
    tmp.f[0].p = f.p;
    tmp.f[0].bag.fill(None);
    tmp.f[0].arrows = 0;
    tmp.f[0].bandages = 0;
    tmp.f[0].pack = None;
    tmp.f[0].waist = None;
    tmp.nearby.push(n);
    transfer(&mut tmp, m, index, 0, None, false, one, clear)?;
    (0..28).find_map(|i| tmp.f[0].take_slot(i))
}
// Import unassigned colony cargo and pre-slot saves without losing overflow.
fn pack_wood(f: &mut Fighter, person: &mut town_colony::Person) {
    for k in 0..3 {
        let pending = if k == 2 {
            &mut person.supplies.apples
        } else {
            &mut person.bag[k + 1]
        };
        let count = ((*pending).min((u16::MAX - f.food[k]) as u32) as u16).min(f.pocket_room(inventory::GRAIN+k));
        if count > 0 && f.store(inventory::GRAIN + k, count, None, 0).is_some() {
            *pending -= count as u32;
        }
    }
    let n = (person.supplies.bones.min((u16::MAX - f.bones) as u32) as u16).min(f.pocket_room(inventory::BONE));
    if n > 0 && f.store(inventory::BONE, n, None, 0).is_some() {
        person.supplies.bones -= n as u32;
    }
    for (item, pending) in [
        (inventory::LOG, &mut person.supplies.logs),
        (inventory::PLANK, &mut person.bag[0]),
        (inventory::STICK, &mut person.supplies.sticks),
    ] {
        let room = (u16::MAX - f.wood[item - inventory::LOG]).min(f.pocket_room(item));
        let n = (*pending).min(room as u32) as u16;
        if n > 0 && f.store(item, n, None, 0).is_some() {
            *pending -= n as u32;
        }
    }
}

// Explicit Shift+B only. Re-discover after each withdrawal because a selected
// stack can disappear. Publish the staged changes only if the output fits.
fn craft_nearby(
    y: &mut Yard,
    m: &mut town::Map,
    index: usize,
    filter: Filter,
    clear: impl Fn(&town::Map, Vec3) -> bool + Copy,
) -> Option<()> {
    let mut work = m.clone();
    let mut staged = Yard::default();
    staged.f[0] = y.f[0].clone();
    let group = if filter == Filter::All {
        Filter::Ground
    } else {
        filter
    };
    for material in [inventory::STICK, inventory::BONE] {
        let f = &staged.f[0];
        if material == inventory::STICK && f.wood[2] > 0 {
            continue;
        }
        if material == inventory::BONE
            && (f.bones > 0
                || f.rocks > 0
                || work.objects[index].person.as_ref()?.supplies.bones > 0)
        {
            continue;
        }
        let ids: &[usize] = if material == inventory::STICK {
            &[inventory::STICK]
        } else {
            &[inventory::BONE, inventory::ROCK]
        };
        if let Some(l) = staged.f[0].carried(ids) {
            staged.f[0].receive_loot(l, None)?;
            continue;
        }
        discover(&mut staged, &work, index, |p| clear(&work, p));
        let row = staged.nearby.iter().position(|n| {
            n.count > 0
                && n.town_source().is_some_and(|v| v.group() == group)
                && (n.item == material
                    || (material == inventory::BONE && n.item == inventory::ROCK))
        })?;
        transfer(&mut staged, &mut work, index, row, None, false, true, clear)?;
    }
    if !town_harvest::craft(
        &mut staged.f[0],
        &mut work.objects[index].person.as_mut()?.supplies,
    ) && !town_harvest::stone_arrows(&mut staged.f[0])
    {
        return None;
    }
    y.f[0] = staged.f[0].clone();
    *m = work;
    Some(())
}

// Work against a snapshot. Only publish the source debit after every result fits.
fn interact(
    y: &mut Yard,
    m: &mut town::Map,
    index: usize,
    slot: usize,
    action: items::Use,
    clear: impl Fn(&town::Map, Vec3) -> bool + Copy,
) -> Result<Option<usize>, &'static str> {
    use inventory::*;
    use items::Use::*;
    let mut f = y.f[0].clone();
    let mut work = m.clone();
    let src = slot
        .checked_sub(crate::inventory::LOOT_START)
        .and_then(|i| y.source_entry(i)?.town_source());
    let mut l = if slot < crate::inventory::LOOT_START {
        f.take_drop(slot, true)
    } else {
        extract(y, &mut work, index, &mut f, slot - crate::inventory::LOOT_START, true, clear)
    }
    .ok_or("Item moved or out of reach")?;
    let full = "Make room for the result";
    let near = |ability: &str| {
        work.objects.iter().any(|o| {
            if !crate::capabilities::has(&o.kind, ability) || ability == "heat" && o.smoke == 3 {
                return false;
            }
            let at = work
                .frame(o)
                .transform_point(o.center() + Vec3::Y * town_land::placement_y(&work, o));
            at.distance_squared(f.p) <= REACH_SQ && clear(&work, at)
        })
    };

    let mut keep = false;
    let mut open = None;
    let mut equip_bow = false;
    let mut treat = false;
    match action {
        Release => crate::town_fish::release(&mut work, f.p, l.item, l.fish.ok_or("Only whole catches can swim")?)?,
        Eat => {
            if !crate::town_colony::diet::human_food(l.item) { return Err("This item cannot be eaten"); }
            if items::spoiled(l.item, l.wear) { return Err("Cooked meat has spoiled"); }
            if !work.objects[index]
                .person
                .as_mut()
                .unwrap()
                .eat_portion(l.item, l.wear)
            {
                return Err("Already full");
            }
        }
        Process => {
            let item = match l.item {
                FAT => {
                    f.carried(&[STICK]).ok_or("Need one stick")?;
                    TORCH
                }
                SHELL => CUP,
                _ => return Err("Cannot process this item"),
            };
            let result = Loot { fish: None, item, qty: 1, wear: 0, pack: None, origin: l.origin };
            if let Some(TownLoot::Pack(id, _)) = src && f.pocket(id).is_some() {
                f.put_in(id, result).ok_or(full)?;
            } else {
                f.receive_loot(result, None).ok_or(full)?;
            }
        }
        Sew(kind) => {
            let (base,extra,count)=match kind {
                WAIST=>(CLOTH,STICK,0), SCOUT=>(CLOTH,STICK,1), TRAIL=>(CLOTH,STICK,2),
                RANGER=>(STICK,CLOTH,1), PORTER=>(STICK,CLOTH,2),
                BEDROLL=>(BONE,CLOTH,1), CANTEEN=>(ROCK,CLOTH,1),
                _=>return Err("Unknown recipe")
            };
            if l.item!=base {return Err("Wrong material")}
            for _ in 0..count {
                f.carried(&[extra]).ok_or(if extra==STICK {"Need more sticks"}else{"Need more cloth"})?;
            }
            let pack=matches!(kind,WAIST|SCOUT..=PORTER).then(||carry::Pack::new(kind));
            work.drops.push(Drop{loot:Loot{ fish: None,item:kind,qty:1,wear:0,origin:0,pack},at:f.p.to_array(),embedded:None});
        }
        MakeTorch => {
            f.carried(&[CLOTH]).ok_or("Need one cloth")?;
            if let Some(TownLoot::Pack(id, _)) = src && f.pocket(id).is_some() {
                f.put_in(id, Loot { fish: None, item: TORCH, qty: 1, wear: 0, origin: 0, pack: None }).ok_or(full)?;
            } else {
                f.store(TORCH, 1, None, 0).ok_or(full)?;
            }
        }
        Mount => {
            if !f.wearing_bag(BACKPACK) { return Err("Wear a backpack first"); }
            let k = (carry::MOUNT..carry::STRIDE).find(|&k| f.pack.as_ref().is_some_and(|p|p.accepts(0,k,l.item,1) && p.entry(k).is_none()))
                .ok_or("No free compatible strap")?;
            f.put_at(0,Some(k),l.clone()).ok_or(full)?;
        }
        Dress => {
            f.store(4, 2, None, 0).ok_or(full)?;
        }
        Treat if matches!(l.item, MEDICINE | MEDKIT) => {
            let patient = work.objects.get_mut(index).ok_or("No patient is available")?;
            let person = patient.person.as_mut().ok_or("No patient is available")?;
            if !person.care.medicine {
                return Err("Medicine is disabled in care priorities");
            }
            if person.care.next > 0. {
                return Err("Treatment is not ready yet");
            }
            let vitals = patient.injuries.as_mut().ok_or("No medical need")?;
            let needs = town_health::clinical::needs(vitals);
            if !(needs.treatment || needs.medicine || vitals.clinical.sick > 10.) {
                return Err("No medical need");
            }
            if vitals.clinical.medicine_time > 0. {
                town_health::clinical::treat(vitals, false, 1.);
                keep = true;
            } else {
                town_health::clinical::treat(vitals, true, 1.);
                person.care.doses = person.care.doses.saturating_add(1);
                person.care.next = 20.;
            }
        }
        Treat => {
            if let Some(TownLoot::Pack(id, _)) = src {
                f.put_in(id, l.clone()).ok_or(full)?;
            } else {
                f.receive_loot(l.clone(), None).ok_or(full)?;
            }
            treat = l.item == crate::care::BANDAGE;
        }
        Fire => {
            f.receive_loot(l.clone(), None).ok_or(full)?;
            if !f.bag.contains(&Some(1)) {
                return Err("Need a bow");
            }
            equip_bow = true;
        }
        ExtractSeeds => {
            let seed = seed_from(l.item).ok_or("This item has no seeds")?;
            f.store(seed, 2, None, 0).ok_or(full)?;
        }
        Craft if l.item == BIRD_NEST => {
            f.store(STICK,2,None,0).ok_or(full)?;
        }
        Craft if l.item == LEAF => {
            for _ in 0..2 { f.carried(&[LEAF]).ok_or("Carry two more leaves")?; }
            f.store(STRING,1,None,0).ok_or(full)?;
        }
        Repair | Craft => {
            let ids: &[usize] = match (action, l.item) {
                (Repair, _) => &[CLOTH],
                (_, STICK) => &[BONE, ROCK, FEATHERS],
                _ => &[STICK],
            };
            if action == Repair && l.wear >= 3 {
                return Err("Armor is already fully repaired");
            }
            let mut material = f.carried(ids);
            // Only pull additional external ingredients from the explicitly chosen source.
            if material.is_none()
                && let Some(source) = src
                && !matches!(source, TownLoot::Pack(..))
            {
                let mut fresh = Yard::default();
                fresh.f[0] = f.clone();
                discover(&mut fresh, &work, index, |p| clear(&work, p));
                if let Some(i) = fresh.nearby.iter().position(|n| {
                    n.count > 0
                        && ids.contains(&n.item)
                        && n.town_source().is_some_and(|s| s.group() == source.group())
                }) {
                    material = extract(&fresh, &mut work, index, &mut f, i, true, clear)
                }
            }
            if action == Repair {
                material.ok_or("Need one cloth")?;
                l.wear += 1;
                keep = true
            } else {
                material.ok_or("Need a stick and bone, rock or feathers")?;
                f.store(ARROWS, 3, None, 0).ok_or(full)?;
            }
        }
        PackFood => {
            if !inventory::RATION_INPUTS.contains(&l.item) { return Err("Rations require edible ingredients"); }
            f.store(RATION, 1, None, l.wear.min(2)).ok_or(full)?;
        }
        Split => {
            if !f.work_use(inventory::SAW) && !f.work_use(inventory::AXE) {return Err("Need an axe or hand saw");}
            f.store(PLANK, inventory::PLANKS_PER_LOG, None, 0).ok_or(full)?;
            f.store(STICK, 2, None, 0).ok_or(full)?;
        }
        Heat => {
            if !near("heat") {
                return Err("Move closer to a lit stove");
            }
            if l.wear != 0 {
                return Err("Only fresh rations can be heated");
            }
            l.wear = 3;
            keep = true
        }
        Drink => {
            if l.wear == 0 {
                return Err("Vessel is empty");
            }
            if !work.objects[index].person.as_mut().unwrap().drink_cup() {
                return Err("Already hydrated");
            }
            l.wear -= 1;
            keep = true
        }
        Fill => {
            if !near("refill") {
                return Err("Move closer to a well");
            }
            l.wear = 3;
            keep = true
        }
        Empty => {
            l.wear = 0;
            keep = true
        }
        Pour => {
            if !f.pour(&mut l) {
                return Err("Need water and a second cup with room");
            }
            keep = true
        }
        Admire => {
            if !work.objects[index].person.as_mut().unwrap().admire() {
                return Err("Already happy");
            }
            keep = true
        }
        Open => keep = true,
        _ => return Err("Cannot use that here"),
    }
    if keep {
        if let Some(TownLoot::Pack(id, Some(k))) = src {
            f.restore(id, k, l).ok_or(full)?;
            if action == Open {
                open = Some(22 + id * carry::STRIDE + k);
            }
        } else if (20..25).contains(&slot) {
            f.bag[slot] = Some(l.item);
            f.set_wear(slot, l.wear);
        } else {
            let dst = f.receive_loot(l, Some(slot)).ok_or(full)?;
            if action == Open {
                open = Some(pocket_case(dst))
            }
        }
    }
    if f.pocket_weight()>y.f[0].pocket_weight().max(carry::POCKET_KG)+0.0001 {
        return Err("Too heavy for pockets");
    }
    y.f[0] = f;
    *m = work;
    if treat {
        y.auto_dress = true;
        y.health_tab = true;
        y.needs_tab = false;
    }
    if equip_bow && let Some(i) = y.f[0].bag.iter().position(|v| *v == Some(1)) {
        y.equip(i);
    }
    Ok(open)
}
#[path = "pack/delivery.rs"]
pub(crate) mod delivery;

fn tabletop(t: &Town, ray: Ray3d) -> Option<Vec3> {
    let (i, point) = editor::pick(t, ray, false)?;
    tabletop_at(t, ray, i, point)
}
fn tabletop_at(t: &Town, ray: Ray3d, i: usize, point: Vec3) -> Option<Vec3> {
    let o = &t.map.objects[i];
    if o.kind != "Table" {
        return None;
    }
    let (lo, hi) = editor::bounds(&t.map, o, t.cut);
    let height = town_land::placement_y(&t.map, o) + 0.805;
    let inset = if o.yaw % 2 == 0 {
        vec3(0.10, 0., 0.16)
    } else {
        vec3(0.16, 0., 0.10)
    };
    let mut p = point.clamp(lo + inset, hi - inset).with_y(height);
    if ray.direction.y.abs() > 0.001 {
        let world = t.map.frame(o).transform_point(p);
        let at = ray.get_point((world.y - ray.origin.y) / ray.direction.y);
        p = t
            .map
            .frame(o)
            .compute_affine()
            .inverse()
            .transform_point3(at)
            .clamp(lo + inset, hi - inset)
            .with_y(height);
    }
    Some(t.map.frame(o).transform_point(p))
}
pub fn commit(
    picker: hit::HitTest,
    window: Single<&Window>,
    camera: Single<
        (&Camera, &GlobalTransform),
        (
            With<Camera3d>,
            Without<viewer::PortraitCamera>,
            Without<town_icons::Studio>,
        ),
    >,
    mut s: ResMut<Session>,
    mut t: ResMut<Town>,
    mut e: ResMut<Edit>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    lodged: Query<&town_health::Lodged>,
    mut treatment: Local<Option<town_health::Treatment>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
) {
    if let Some(player) = e.player.as_mut() {
        player.dressing = None;
    }
    let Some(index) = e.player.as_ref().map(|p| p.index).or(t.selected) else {
        return;
    };
    let s = &mut *s;
    let y = &mut s.yard;
    if y.drag.is_some() {
        t.over_ui = true;
    }
    if t.items_open {
        keys.clear_just_pressed(KeyCode::Escape);
        t.over_ui = true;
    }
    t.items_open = y.inventory;
    t.health_walk = y.inventory && y.health_tab && !y.needs_tab && !s.book.open && window.focused && e.player.is_some() && crate::town_fauna::ridden(&t.map).is_none();
    if t.items_open {
        t.map.colony.open = false;
    }
    if s.book.open {return;}
    y.note_time -= time.delta_secs();
    if y.note_time <= 0. {
        y.care_note = "";
    }
    let cancel = keys.any_pressed([
        KeyCode::KeyW,
        KeyCode::KeyA,
        KeyCode::KeyS,
        KeyCode::KeyD,
        e.bindings.jump,
        e.bindings.crouch,
    ]) || mouse.just_pressed(MouseButton::Right);
    let request = s.world_drop.take();
    if s.placing
        && window.focused
        && let Some(cursor) = window.cursor_position()
    {
        s.placement_focus.get_or_insert(e.focus);
        let limit = t.map.size as f32 * 0.5;
        let pan = delivery::edge_pan(cursor, window.size(), t.yaw, e.zoom, time.delta_secs());
        let center = t.map.world_center.as_vec2().extend(0.).xzy();
        e.focus = (e.focus + pan).clamp(center + vec3(-limit, -4., -limit), center + vec3(limit, 40., limit));
    } else if let Some(focus) = s.placement_focus.take() {
        e.focus = focus;
    }
    s.preview = if (s.placing || request.is_some()) && window.focused {
        window
            .cursor_position()
            .and_then(|cursor| camera.0.viewport_to_world(camera.1, cursor).ok())
            .and_then(|ray| delivery::target(&t, e.player.as_ref()?, ray, &picker))
    } else {
        None
    };
    if let Some((source, one)) = request {
        let result = s
            .preview
            .and_then(|at| delivery::Order::new(&t, e.player.as_ref()?, &y.f[0], source, one, at));
        if let Some(order) = result {
            e.delivery = Some(order);
            y.inventory = false;
            t.items_open = false;
            s.bulk = None;
        } else {
            y.note("No reachable drop point");
        }
    }
    if e.delivery.is_some() {
        let stop = cancel
            || !window.focused
            || y.inventory
            || t.map.colony.open
            || t.map.colony.storage.open
            || keys.any_just_pressed([KeyCode::Escape, KeyCode::KeyE, KeyCode::KeyK])
            || mouse.just_pressed(MouseButton::Left);
        delivery::advance(&mut t, &mut e, y, &mut s.pending, time.delta_secs(), stop);
    }
    let interrupt_care = !window.focused || mouse.just_pressed(MouseButton::Right)
        || keys.any_pressed([e.bindings.jump,e.bindings.crouch])
        || e.player.as_ref().is_some_and(|p|p.air>0. || p.swim>0.4);
    let can_bandage = e.player.as_ref().is_some_and(|p| !p.sleeping(&t.map))
        && !y.inventory && !interrupt_care && !t.map.colony.open
        && !t.map.colony.storage.open && e.delivery.is_none()
        && y.f[0].weapon == crate::care::BANDAGE;
    if can_bandage && !t.over_ui && mouse.just_pressed(MouseButton::Left) {
        y.quick_dress = true;
        y.auto_dress = true;
    }
    let cancel_quick = y.quick_dress && !can_bandage;
    let from_care=y.f[0].p;
    if town_health::care(
        &mut t.map,index,
        y,
        &lodged,
        &mut treatment,
        time.delta_secs(),
        interrupt_care || cancel_quick,&keys,&mut s.patient_hint,|m,at|s.scene.as_ref().is_some_and(|(_,scene)|scene.loot_path(m,from_care,at,e.player.as_ref())),
    ) {
        e.dirty = true;
    }
    if let Some(player) = e.player.as_mut() {
        player.dressing = treatment.as_ref().and_then(|a| a.dressing_pose(&t.map));
    }
    if y.quick_dress {
        if !y.care_note.is_empty() && let Some(p) = e.player.as_mut() {
            p.feedback = Some((y.care_note.into(), 1.5));
        }
        y.quick_dress = treatment.is_some() || y.auto_dress;
    }
    y.zoom_health = (y.zoom_health
        + if y.inventory && (y.health_tab || y.open_bag.is_some()) { 1. } else { -1. } * time.delta_secs() * 6.)
        .clamp(0., 1.);
    let active =
        y.inventory && !y.health_tab && y.drag.is_none() && s.menu.is_none() && y.f[0].hp > 0;
    if active
        && keys.just_pressed(KeyCode::KeyM)
        && let Filter::Body(id) = s.filter
        && let Some(o) = t
            .map
            .objects
            .get(id)
            .filter(|o| town_harvest::available_body(o))
        && let Some(p) = o.person.as_ref()
        && p.position.distance_squared(y.f[0].p) <= REACH_SQ
        && (p.position.y - y.f[0].p.y).abs() < 0.4
        && s.scene
            .as_ref()
            .is_some_and(|(_, v)| v.loot_path(&t.map, y.f[0].p, p.position, e.player.as_ref()))
    {
        t.map.objects[id].person.as_mut().unwrap().position = y.f[0].p;
        e.dirty = true;
        s.bulk = None;
        y.note("Moved body to your feet");
    }
    if active
        && !y.needs_tab
        && keys.just_pressed(KeyCode::KeyU)
        && y.parent_bag().is_none()
        && let Some(loot) = y.f[0].take_slot(if y.open_bag == Some(1) || !y.f[0].wearing_bag(inventory::BACKPACK) {
            27
        } else {
            26
        })
    {
        s.pending.push(Drop {
            loot,
            at: (y.f[0].p + Vec3::Y * 0.02).to_array(),
            embedded: None,
        });
        s.filter = Filter::All;
        s.changed_rows = true;
        y.note("Bag dropped");
    }
    if let Some((i, add)) = s.fit_box.take()
        && active
        && !s.changed_rows
        && let Some(at) = town_storage::access(&t.map, town_storage::Place::Cart(i), y.f[0].p)
        && s.scene
            .as_ref()
            .is_some_and(|(_, scene)| scene.loot_path(&t.map, y.f[0].p, at, e.player.as_ref()))
    {
        y.note(town_storage::boxes(&mut t.map, i, add));
        e.dirty = true;
    }
    let target_cell = s.target_cell.take();
    if let Some((row, id, one)) = s.route.take()
        && active
        && (!s.changed_rows
            || inventory::grid_cell(row + crate::inventory::LOOT_START).is_some()
                && matches!(id, town_storage::Place::Pack(_)))
    {
        let pos = y.f[0].p;
        let clear = |m: &town::Map, at| {
            s.scene.as_ref().is_some_and(|(_, v)| v.loot_path(m, pos, at, e.player.as_ref()))
        };
        if route_item(y, &mut t.map, index, row, id, one, target_cell, clear).is_some() {
            e.dirty = true;
            if id == town_storage::Place::Pack(carry::POCKETS) {
                if let Some(slot) = target_cell { y.inspected = slot; }
                y.note("Moved to pockets");
            } else {
                y.note("Moved to container");
            }
        } else {
            y.note("No room or incompatible container");
        }
        s.bulk = None;
    }
    let mut claim = y.claim.take();
    let toggle = keys.just_pressed(KeyCode::KeyT)
        && !keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    if !active
        || cancel
        || claim.is_some()
        || s.quick_store.is_some()
        || s.deposit.is_some()
        || s.bulk
            .as_ref()
            .is_some_and(|b| b.interrupted(&y.f[0], s.filter))
    {
        s.bulk = None;
    } else if toggle {
        if s.bulk.take().is_some() {
            y.note("Transfer stopped");
        } else if !s.changed_rows {
            s.bulk = Bulk::begin(y, s.filter);
            if s.bulk.is_none() {
                y.note("Nothing to take");
            }
        }
    }
    if let Some(b) = &mut s.bulk
        && !s.changed_rows
        && let Some(Move::Take(src, item, count, wear)) = b.moves.advance(time.delta_secs())
    {
        claim = y.nearby.iter().position(|n| {
            n.town_source() == Some(src) && (n.item, n.count, n.wear) == (item, count, wear)
        }).map(|row| inventory::Claim { row, one: false, equip: false });
        if b.moves.len() == 0 {
            s.bulk = None;
        }
    }
    if let Some(slot) = s.quick_store.take()
        && active
    {
        let from = y.f[0].p;
        let done = delivery::quick_store(y, &mut t.map, slot, s.filter, |m, at| {
            s.scene
                .as_ref()
                .is_some_and(|(_, v)| v.loot_path(m, from, at, e.player.as_ref()))
        });
        if let Some(all) = done {
            y.sync_hand();
            e.dirty = true;
            y.note(if all { "Stored" } else { "Stored what fit" });
        } else {
            y.note("No compatible storage in reach");
        }
    }
    if let Some((id, slot, one)) = s.deposit.take()
        && active
        && (!s.changed_rows || matches!(id, town_storage::Place::Pack(_)))
    {
        let pos = y.f[0].p;
        let done = if let town_storage::Place::Pack(bag) = id {
            if bag == carry::POCKETS {
                None
            } else {
                let mut next = y.f[0].clone();
                next.take_drop(slot, one)
                    .and_then(|l| next.put_at(bag, target_cell, l))
                    .map(|_| {
                        y.f[0] = next;
                        true
                    })
            }
        } else {
            town_storage::access(&t.map, id, pos)
                .filter(|at| {
                    s.scene.as_ref().is_some_and(|(_, scene)| {
                        scene.loot_path(&t.map, pos, *at, e.player.as_ref())
                    })
                })
                .and_then(|_| town_storage::stow(&mut t.map, id, &mut y.f[0], slot, one))
        };
        if let Some(all) = done {
            e.dirty = true;
            y.sync_hand();
            y.note(if all { "Stored" } else { "Stored what fit" });
        } else {
            y.note(if matches!(id,town_storage::Place::Pack(_)) {
                "No room or incompatible container"
            } else { "Store full, filtered or out of reach" });
        }
    }
    if active
        && let Some(inventory::Claim { row, one, equip }) = claim
        && (!s.changed_rows || inventory::grid_cell(row + crate::inventory::LOOT_START).is_some())
    {
        let ground = matches!(y.nearby.get(row).and_then(inventory::Nearby::town_source),
            Some(TownLoot::Ground(_) | TownLoot::GroundBag(..) | TownLoot::River(_)
                | TownLoot::Wood(_) | TownLoot::Fragments(_) | TownLoot::Carcass(_)));
        let mut collected = false;
        let player = e.player.as_ref();
        let pos = y.f[0].p;
        let clear = |m: &town::Map, at: Vec3| {
            s.scene
                .as_ref()
                .is_some_and(|(_, v)| v.loot_path(m, pos, at, player))
        };
        if let Some(id) = y.open_bag
            && inventory::grid_cell(row + crate::inventory::LOOT_START).is_none()
            && !y.nearby.get(row).is_some_and(|n| matches!(carry::bag_slot(n.item), inventory::BACKPACK | inventory::WAIST))
            && !equip
        {
            if collect_into(y, &mut t.map, index, row, id, one, clear).is_some() {
                collected = true;
                y.note("Stored in container");
            } else {
                y.note("No room or incompatible item");
            }
        } else if transfer(y, &mut t.map, index, row, None, equip, one, |m, at| {
            s.scene
                .as_ref()
                .is_some_and(|(_, v)| v.loot_path(m, pos, at, player))
        })
        .is_some()
        {
            collected = true;
            y.note(if equip { "Equipped" } else { "Collected" });
        } else if !equip && y.open_bag.is_none() && row < y.nearby.len()
            && let Some(bag) = (0..2).find(|&bag| {
                y.f[0].wearing_bag(carry::icon(bag))
                    && collect_into(y, &mut t.map, index, row, bag, one, clear).is_some()
            })
        {
            collected = true;
            y.note(if bag == 0 { "Stored in backpack" } else { "Stored in waist pack" });
        } else if y
            .nearby
            .get(row)
            .is_some_and(|n| carry::bag_slot(n.item) == inventory::BACKPACK)
            && y.f[0].pack.is_some()
        {
            y.note("Already carrying a backpack");
        } else {
            y.note("Item unavailable or inventory full");
        }
        if collected {
            e.dirty = true;
            if ground && let Some(player) = e.player.as_mut() {
                player.start_pickup();
            }
        }
    }
    let action = s.action.take();
    if active
        && let Some((slot, op)) = action
        && (slot < crate::inventory::LOOT_START || inventory::grid_cell(slot).is_some() || !s.changed_rows)
    {
        let pos = y.f[0].p;
        match interact(y, &mut t.map, index, slot, op, |m, at| {
            s.scene
                .as_ref()
                .is_some_and(|(_, v)| v.loot_path(m, pos, at, e.player.as_ref()))
        }) {
            Ok(open) => {
                s.toggle_pack = open;
                e.dirty = true;
                y.sync_hand();
                y.note(if op == items::Use::Release {"Released into water"}else if matches!(op,items::Use::Sew(_)) {"Crafted - check Nearby"}else{"Done"});
            }
            Err(msg) => y.note(msg),
        }
    }
    if active
        && !s.changed_rows
        && keys.just_pressed(KeyCode::KeyB)
        && keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
    {
        let pos = y.f[0].p;
        let scene = s.scene.as_ref();
        if craft_nearby(y, &mut t.map, index, s.filter, |m, p| {
            scene.is_some_and(|(_, v)| v.loot_path(m, pos, p, e.player.as_ref()))
        })
        .is_some()
        {
            e.dirty = true;
            y.note("Made 3 arrows");
        } else {
            y.note("Need stick, bone or rock, and space");
        }
    } else if active
        && (keys.just_pressed(KeyCode::KeyB))
        && let Some(person) = t.map.objects[index].person.as_mut()
    {
        let mut next = y.f[0].clone();
        let made = if next.carried(&[inventory::STICK]).is_some() {
            let point = next.carried(&[inventory::BONE, inventory::ROCK]);
            if (point.is_some() || person.supplies.bones > 0)
                && next.store(inventory::ARROWS, 3, None, 0).is_some()
            {
                if point.is_none() {
                    person.supplies.bones -= 1;
                }
                y.f[0] = next;
                true
            } else {
                false
            }
        } else {
            false
        };
        if made {
            e.dirty = true;
            y.note("Made 3 arrows");
        } else {
            y.note("Need a stick, a bone or rock, and space for arrows");
        }
    }
    if active && keys.just_pressed(KeyCode::KeyP) {
        let mut next = y.f[0].clone();
        if next.carried(&[inventory::LOG]).is_some()
            && (next.work_use(inventory::SAW)||next.work_use(inventory::AXE))
            && next.store(inventory::PLANK, inventory::PLANKS_PER_LOG, None, 0).is_some()
            && next.store(inventory::STICK, 2, None, 0).is_some()
        {
            y.f[0] = next;
            e.dirty = true;
            y.note("Split log into 4 planks and 2 sticks");
        } else {
            y.note("Need a log, axe or saw and space for both stacks");
        }
    }
    if active
        && keys.just_pressed(KeyCode::KeyF)
        && let Some(person) = t.map.objects[index].person.as_mut()
    {
        if person.pack_ration(&mut y.f[0]) {
            e.dirty = true;
            y.note("Ration packed. Click it to equip.");
        } else {
            y.note("Need carried food and an empty slot");
        }
    }
    y.pickup = false;
    y.pickup_item = y.nearby.first().map(|a| a.item);
    if request.is_none()
        && mouse.just_released(MouseButton::Left)
        && !s.pending.is_empty()
        && let Some(cursor) = window.cursor_position()
        && let Ok(ray) = camera.0.viewport_to_world(camera.1, cursor)
        && let Some(at) = tabletop(&t, ray)
    {
        if at.distance_squared(y.f[0].p) <= REACH_SQ
            && s.scene
                .as_ref()
                .is_some_and(|(_, v)| v.loot_path(&t.map, y.f[0].p, at, e.player.as_ref()))
        {
            s.pending.last_mut().unwrap().at = at.to_array();
            y.note("Placed on table");
        } else {
            y.note("Table out of reach. Dropped at feet");
        }
    }
    let sword_dropped = s.pending.iter().any(|d| d.loot.item == inventory::SWORD);
    t.map.drops.append(&mut s.pending);
    if let Some(person) = t.map.objects[index].person.as_mut() {
        pack_wood(&mut y.f[0], person);
        // Crafting can consume the last equipped stick.
        if y.f[0].weapon == inventory::STICK && y.f[0].bag[inventory::HAND].is_none() {
            y.sync_hand();
        }
        let mut next = Equipment::capture(&y.f[0], y.selected);
        if !person.equipment.sword_issued
            && !next.bag.contains(&Some(inventory::SWORD))
            && !sword_dropped
        {
            next.sword_issued = false;
        }
        if person.equipment != next {
            person.equipment = next;
            e.dirty = true;
        }
    }
}

pub(crate) fn drink_carried(person: &mut town_colony::Person) -> bool {
    if town_colony::values(person)[1] >= 100. { return false; }
    let gear = &mut person.equipment;
    if let Some(slot) = gear.bag.iter().enumerate().position(|(i, id)| {
        matches!(*id, Some(inventory::CUP | inventory::CANTEEN))
            && gear.pack_wear.get(i).is_some_and(|&v| v > 0)
    }) {
        gear.pack_wear[slot] -= 1;
    } else if ![&mut gear.pack, &mut gear.waist].into_iter().flatten().any(|p| p.take_sip()) {
        return false;
    }
    person.drink_cup()
}

// Consumables stay in their numbered pocket while selected, like rations.
pub(crate) fn use_supply(person: &mut town_colony::Person) -> Option<Result<String, &'static str>> {
    let gear = &person.equipment;
    let slot = gear.selected;
    if slot >= 5 || gear.bag[inventory::HAND].is_some() {
        return None;
    }
    let item = gear.bag[slot]?;
    if item == inventory::RATION {
        return Some(if person.eat_ration() { Ok("Ate a ration".into()) } else { Err("Already full") });
    }
    let state = gear.selected_condition();
    match items::CATALOG.get(item)?.action {
        items::Use::Eat => {
            if items::spoiled(item, state) {
                return Some(Err("Cooked meat has spoiled"));
            }
            let mut fighter = Fighter::new(-1.);
            gear.apply(&mut fighter);
            fighter.take_drop(slot, true)?;
            if !person.eat_portion(item, state) {
                return Some(Err("Already full"));
            }
            person.equipment.sync_readied_gear(&fighter);
            Some(Ok(format!("Ate {}", items::NAMES[item])))
        }
        items::Use::Drink => {
            if state == 0 {
                return Some(Err("Vessel is empty"));
            }
            if !person.drink_cup() {
                return Some(Err("Already hydrated"));
            }
            person.equipment.pack_wear[slot] -= 1;
            Some(Ok(format!("Drank water. {} ml left", (state - 1) as u16 * 100)))
        }
        _ => None,
    }
}

// A trophy can exceed a whole pack. Landing it still requires a free
// slot and its full weight slows travel until put down or butchered.
pub(crate) fn receive_catch(f: &mut Fighter, loot: Loot) -> Option<usize> {
    receive_ground(f, loot.clone(), None).or_else(|| {
        loot.fish?;
        f.store_catch(loot, None)
    })
}

pub(crate) fn receive_ground(f: &mut Fighter, loot: Loot, dst: Option<usize>) -> Option<usize> {
    let preferred = if loot.pack.is_some() { dst } else { dst.or(Some(loot.origin)) };
    f.receive_loot(loot.clone(), preferred).or_else(|| {
        if dst.is_some() || !matches!(loot.item, inventory::TURKEY | inventory::WOLF | inventory::BEAR | inventory::DEER..=inventory::SHELL | inventory::MEAT | inventory::BONE | inventory::SADDLE | inventory::LEATHER)
            || !f.wearing_bag(inventory::BACKPACK) {
            return None;
        }
        f.put_in(0, loot)?;
        Some(26)
    })
}

fn move_drop(
    f: &mut Fighter,
    m: &mut town::Map,
    id: usize,
    dst: Option<usize>,
    qty: u16,
) -> Option<usize> {
    let drop = m.drops.get_mut(id)?;
    if !drop.valid() {
        return None;
    }
    let l = drop.loot.clone();
    let left = l.qty.checked_sub(qty)?;
    let slot = receive_ground(f, Loot { qty, ..l }, dst)?;
    if left == 0 {
        m.drops.remove(id);
    } else {
        drop.loot.qty = left;
    }
    Some(slot)
}
pub(crate) fn take_drop(m: &mut town::Map, index: usize, id: usize) -> bool {
    let Some(drop) = m.drops.get(id) else {
        return false;
    };
    let mut f = town_health::fighter(&m.objects[index]);
    if move_drop(&mut f, m, id, None, drop.loot.qty).is_none() {
        return false;
    }
    m.objects[index].person.as_mut().unwrap().equipment.sync(&f);
    true
}

#[derive(Component)]
struct GroundItem(usize);

#[derive(Default)]
struct GroundVisuals {
    fog_layout: u64,
    drops: Vec<Drop>,
    layer: Option<i32>,
    revision: u64,
    field_grain: std::collections::HashSet<usize>,
}

fn field_grain(m: &town::Map) -> std::collections::HashSet<usize> {
    if !m.drops.iter().any(|drop| drop.loot.item == inventory::GRAIN) {
        return Default::default();
    }
    let beds: std::collections::HashSet<_> = m.objects.iter()
        .filter(|crop| town_land::tilled_grain(m, crop))
        .map(|crop| ivec2(crop.x, crop.z))
        .collect();
    m.drops.iter().enumerate().filter_map(|(i, drop)| {
        let at = Vec3::from_array(drop.at);
        let tile = at.xz().floor().as_ivec2();
        (drop.loot.item == inventory::GRAIN && beds.contains(&tile)
            && (at.y - m.tile(tile.x, tile.y).height as f32 * 0.25).abs() <= 0.25)
            .then_some(i)
    }).collect()
}

#[test]
fn field_grain_hides_only_loose_grain_at_the_crop_surface() {
    let mut m = town::Map::blank(10);
    let mut crop = town::Object::at("Grain", 0, 0, 0);
    crop.work_order = Some(0.);
    m.objects.push(crop);
    for (at, item) in [
        (vec3(0.5, 0.04, 0.5), inventory::GRAIN),
        (vec3(1.5, 0.04, 0.5), inventory::GRAIN),
        (vec3(0.5, 2.64, 0.5), inventory::GRAIN),
        (vec3(0.5, 0.04, 0.5), inventory::STICK),
    ] {
        town_harvest::product(&mut m, at, item, 1, 0);
    }
    assert_eq!(field_grain(&m), [0].into_iter().collect());
    m.objects[0].work_order = Some(0.5);
    assert_eq!(field_grain(&m), [0].into_iter().collect());
    m.objects.clear();
    assert!(field_grain(&m).is_empty());
    assert_eq!(m.drops.len(), 4);
}

fn ground(
    mut c: Commands,
    t: Res<Town>,
    kit: Res<art::LootKit>,
    arrows: Res<art::ArrowKit>,
    wood: Res<town_harvest::Models>,
    mut prior: Local<GroundVisuals>,
    mut old: Query<(Entity,&mut GroundItem,&mut Transform)>,
) {
    let layout_changed = prior.fog_layout != t.map.fog.layout;
    prior.fog_layout = t.map.fog.layout;
    let drawn_patch = |d: &Drop| t.map.fog.drawn(Vec3::from_array(d.at).xz().floor().as_ivec2());
    let drops_changed = layout_changed || prior.drops != t.map.drops || prior.layer != t.map.view_floor;
    if !drops_changed && prior.revision == t.revision {
        return;
    }
    // Wind moves loose leaves and seeds. Update their roots without rebuilding every drop.
    if !layout_changed && prior.revision==t.revision && prior.layer.is_none() && t.map.view_floor.is_none()
        && prior.drops.len()==t.map.drops.len()
        && prior.drops.iter().zip(&t.map.drops).all(|(a,b)| a==b || crate::ecology::windborne(a.loot.item) && a.loot==b.loot && drawn_patch(a)==drawn_patch(b)) {
        for (_,slot,mut tr) in &mut old {
            if let Some(d)=t.map.drops.get(slot.0) && crate::ecology::windborne(d.loot.item) && prior.drops[slot.0].at != d.at {
                tr.translation=Vec3::from_array(d.at);
                if d.loot.item==inventory::LEAF {tr.rotation=Quat::from_rotation_y(d.at[0]*1.8+d.at[2]*1.3);}

            }
        }
        // Offscreen drops have no root but still move in the simulation.
        for (a, b) in prior.drops.iter_mut().zip(&t.map.drops) { a.at = b.at; }
        return;
    }
    prior.revision = t.revision;
    let on_field = field_grain(&t.map);
    if !drops_changed && prior.field_grain == on_field {
        return;
    }
    // A pickup shifts later indices and wind moves seeds while new items
    // arrive. Reuse interchangeable meshes in their old order by model type.
    // Packs have custom attachments, so rebuild those separately.
    let key = |d: &Drop| (d.loot.item, d.loot.item == inventory::ARROWS && d.loot.qty == 1,
        d.loot.item == inventory::TORCH && d.embedded.is_some());
    let mut roots = std::collections::HashMap::<_, Vec<(usize, Entity)>>::new();
    for (id, slot, _) in &mut old {
        if let Some(d) = prior.drops.get(slot.0).filter(|d| d.loot.pack.is_none()) {
            roots.entry(key(d)).or_default().push((slot.0, id));
        } else {
            c.entity(id).despawn();
        }
    }
    for group in roots.values_mut() {
        group.sort_unstable_by_key(|(slot, _)| std::cmp::Reverse(*slot));
    }
    let mut drawn = std::collections::HashSet::new();
    prior.layer = t.map.view_floor;
    prior.drops.clone_from(&t.map.drops);
    prior.field_grain = on_field;
    for (i, drop) in prior.drops.iter().enumerate() {
        // Keep harvested grain available to hauling and Nearby without drawing
        // tied bundles below the standing stalks or on the cut field.
        if !drawn_patch(drop) || !drop.valid() || prior.field_grain.contains(&i) { continue; }
        let mut entry = Vec3::from_array(drop.at);
        if prior.layer.is_some_and(|h| (entry.y-h as f32*0.25).abs()>1.25) { continue; }
        if let Some(pack)=&drop.loot.pack {
            let base=wood.ground[town_harvest::Models::index(drop.loot.item)];
            // Rest the lowest attached gear on the same surface as a bare bag.
            let bottom=pack.mounts().iter().enumerate().filter_map(|(side,item)| {
                let socket=town_land::strap_transform(side,(*item)?,drop.loot.item);
                Some(base.transform_point(socket.translation).y)
            }).fold(0.0_f32,f32::min);
            entry.y-=bottom;
        }
        let single = drop.loot.item == inventory::ARROWS && drop.loot.qty == 1;
        let pose = if single {
            if let Some([x, y, z, depth]) = drop.embedded {
                archery::embedded_pose(
                    entry,
                    vec3(x, y, z).normalize_or(Vec3::NEG_Y),
                    depth.clamp(0., 0.17),
                )
            } else {
                // Older saves and manually discarded singles have no impact direction.
                Transform::from_translation(entry + Vec3::Z * 0.42)
            }
        } else {
            Transform::from_translation(entry)
        };
        let pose = if drop.loot.item == inventory::TORCH && let Some([x,_,z,_]) = drop.embedded {
            pose.with_rotation(Quat::from_rotation_arc(Vec3::Y,vec3(x*0.4,1.,z*0.4).normalize()))
        } else if inventory::SEEDS.contains(&drop.loot.item) {
            // Rest at a fixed angle after landing, independent of wind and elapsed time.
            let yaw = drop.loot.item as f32 * 2.39 + entry.x * 0.72 + entry.z * 1.23;
            pose.with_rotation(Quat::from_rotation_y(yaw))
        } else if drop.loot.item == inventory::STICK {
            pose.with_rotation(Quat::from_rotation_y(crate::art::stick_yaw(entry)))
        } else {
            pose
        };
        if drop.loot.pack.is_none() {
            let k = key(drop);
            // Old saves can have many identical berries at the same point.
            // Share only the mesh. Gameplay still sees each saved pickup.
            if matches!(drop.loot.item, inventory::BERRIES | inventory::BLUEBERRIES | inventory::BLACKBERRIES)
                && !drawn.insert((k, drop.at.map(f32::to_bits))) { continue; }
            if let Some((_, id)) = roots.get_mut(&k).and_then(Vec::pop)
                && let Ok((_, mut slot, mut tr)) = old.get_mut(id)
            {
                if slot.0 != i { slot.0 = i; }
                if *tr != pose { *tr = pose; }
                continue;
            }
        }
        let id = c
            .spawn((GroundItem(i), town::TownRoot, pose, Visibility::Inherited))
            .id();
        if single {
            arrows.place(&mut c, id);
        } else if let Some(parts) = wood.preview(hud::NAMES[drop.loot.item]) {
            if drop.loot.item == inventory::TORCH && drop.embedded.is_some() {
                town_fire::torch(&mut c,id,parts);
            } else {
                for part in parts {
                    part.place(&mut c, id, Vec3::ZERO);
                }
            }
            if let Some(pack)=&drop.loot.pack {
                let base=wood.ground[town_harvest::Models::index(drop.loot.item)];
                for (side,item) in pack.mounts().into_iter().enumerate() {
                    let Some(item)=item else {continue};
                    let Some(parts)=wood.preview(items::NAMES[item]) else {continue};
                    let pose=base.mul_transform(town_land::strap_transform(side,item,drop.loot.item));
                    let socket=c.spawn((ChildOf(id),pose,Visibility::Inherited)).id();
                    for part in parts {part.place(&mut c,socket,Vec3::ZERO);}
                }
            }
        } else {
            kit.spawn_loot(&mut c, id, drop.loot.item);
        }
    }
    for (_, id) in roots.into_values().flatten() {
        c.entity(id).despawn();
    }
}

fn visibility(
    t: Res<Town>,
    mut s: ResMut<Session>,
    e: Res<Edit>,
    mut roots: Query<(&mut Visibility, Has<hud::PanelArea>), With<hud::PackUi>>,
    mut camera: Single<&mut Camera, With<viewer::PortraitCamera>>,
) {
    if e.player.is_none() && !t.items_open && s.active {
        s.active = false;
        s.yard.inventory = false;
        s.yard.drag = None;
        s.scroll = 0.;
    }
    if !s.active {
        camera.is_active = false;
    }
    for (mut v, panel) in &mut roots {
        *v = if s.active && (s.controlled || panel) && !(panel && s.placing) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

// Draw only for the currently visible row. No persistent changes to world materials.
fn mark_source(
    t: Res<Town>,
    s: Res<Session>,
    e: Res<Edit>,
    mut lines: Gizmos<editor::SelectionLines>,
    slots: Query<(&hud::Slot, &Interaction), With<hud::LootIndex>>,
) {
    let y = &s.yard;
    if let Some(target) = e
        .delivery
        .as_ref()
        .map(|o| o.target)
        .or(s.preview.filter(|_| s.placing))
    {
        if let Some(outline) = target.outline(&t) {
            let color = match target {
                delivery::Destination::Store(_) => Color::srgb(0.35, 1., 0.7),
                delivery::Destination::Loose(_) => Color::srgb(1., 0.78, 0.32),
            };
            lines.cuboid(outline, color);
        }
        return;
    }
    if !s.active || !y.inventory || y.health_tab {
        return;
    }
    let slot = s.menu.map(|v| v.slot).or_else(|| {
        slots
            .iter()
            .find(|(_, v)| **v != Interaction::None)
            .map(|(slot, _)| slot.0)
    });
    let Some(src) = slot
        .and_then(|i| i.checked_sub(crate::inventory::LOOT_START))
        .and_then(|i| y.nearby.get(i))
        .and_then(|n| n.town_source())
    else {
        return;
    };
    let mut ring = |at: Vec3, r: f32| {
        if at.distance_squared(y.f[0].p) > REACH_SQ
            || !s
                .scene
                .as_ref()
                .is_some_and(|(_, scene)| scene.loot_path(&t.map, y.f[0].p, at, e.player.as_ref()))
        {
            return;
        }
        let point = |a: f32| at + vec3(a.cos() * r, 0.075, a.sin() * r);
        for k in 0..32 {
            let a = k as f32 * std::f32::consts::TAU / 32.;
            lines.line(
                point(a),
                point(a + std::f32::consts::TAU / 32.),
                Color::srgb(1., 0.78, 0.32),
            );
        }
    };
    match src {
        TownLoot::Pack(..) => {}
        TownLoot::Pile(at, _) => {
            if let Some(point) =
                town_storage::access(&t.map, town_storage::Place::Ground(at), y.f[0].p)
            {
                ring(point, 0.55)
            }
        }
        TownLoot::Furniture(..) | TownLoot::Cart(..) => {
            if let Some(place) = src.group().place()
                && let Some(outline) = delivery::Destination::Store(place).outline(&t)
            {
                lines.cuboid(outline, Color::srgb(1., 0.78, 0.2));
            }
        }
        TownLoot::Wood(name) => {
            for d in &t.map.debris {
                if d.wood() == Some(name) {
                    ring(d.position(), 0.26)
                }
            }
        }
        TownLoot::Carcass(body) => {
            if let Some((at, _)) = body.contents(&t.map) {
                ring(at, 0.45)
            }
        }
        TownLoot::Fragments(i) => {
            if let Some(d) = t.map.debris.get(i) {
                ring(d.position(), 0.26)
            }
        }
        TownLoot::River(cell) => {
            if let Some(r) = town_fish::river::find(&t.map, cell) {
                ring(r.aim(), 0.32)
            }
        }
        TownLoot::Ground(i) | TownLoot::GroundBag(i, _) => {
            if let Some(d) = t.map.drops.get(i) {
                ring(Vec3::from_array(d.at), 0.26)
            }
        }
        TownLoot::BodyPack(i, _) | TownLoot::Body(i, _) | TownLoot::Supplies(i, _) => {
            if let Some(p) = t.map.objects.get(i).and_then(|o| o.person.as_ref()) {
                ring(p.position, 0.66)
            }
        }
    }
}

fn ground_visibility(t: Res<Town>, mut items: Query<(&Transform, &mut Visibility), With<GroundItem>>) {
    if !t.active { return; }
    for (pose, mut visibility) in &mut items {
        visibility.set_if_neq(if t.map.fog.live(pose.translation) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

pub fn install(app: &mut App) {
    app.add_systems(PostUpdate, ground_visibility.before(bevy::render::view::VisibilitySystems::VisibilityPropagate));
    app.init_resource::<Session>().add_systems(
        Update,
        (
            ground,
            visibility,
            hud::actions,
            viewer::sync_arrows.run_if(playing),
            viewer::show.run_if(playing),
            // Also clear the preview when the town session closes.
            viewer::show_pack,
            hud::update_slots.run_if(playing),
            book::ui::draw,
            mark_source,
        )
            .chain()
            .after(town_ui::update)
            .run_if(|t: Res<Town>, m: Res<menu::Menu>| t.active && !m.open),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_only_removes_catch_when_water_is_reachable() {
        let mut y = Yard::default();
        let mut m = town::Map::blank(32);
        y.f[0].p = Vec3::ZERO;
        let fish = crate::town_fish::Catch { key: [1,3,1], item: inventory::KOI };
        let slot = receive_catch(&mut y.f[0], fish.loot(&m)).unwrap();
        let op = items::Use::Release;
        assert!(interact(&mut y,&mut m,0,slot,op,|_,_|true).is_err());
        assert_eq!(y.f[0].fish_slots.get(&slot),Some(&fish.stats()));
        m.cell(IVec2::X).kind="Water".into();
        interact(&mut y,&mut m,0,slot,op,|_,_|true).unwrap();
        assert_eq!(m.pond_fish.len(),1);
        assert!(!y.f[0].fish_slots.contains_key(&slot));
        assert!(interact(&mut y,&mut m,0,slot,op,|_,_|true).is_err());
    }

    #[test]
    fn second_starter_can_fish_without_crafting() {
        let m = town::Map::blank(48);
        let o = town::Object::at("Villager", 0, 0, 0);
        let mut p = town_colony::Person::new(&m, &o, 1);
        p.equipment.outfit(1);
        let mut f = Fighter::new(0.);
        p.equipment.apply(&mut f);
        assert!(inventory::has_rod(&f));
        assert!(p.equipment.equip_fishing_rod());
        assert!(p.equipment.holds_rod());
        for _ in 0..5 { assert!(inventory::use_bait(&mut f)); }
        assert!(!inventory::has_bait(&f));
    }

    #[test]
    fn ration_requires_food_space_and_selected_hotbar_slot() {
        let m = town::Map::blank(48);
        let o = town::Object::at("Villager", 0, 0, 0);
        let mut p = town_colony::Person::new(&m, &o, 0);
        p.replay_thirst();
        let y = &mut Session::default().yard;
        p.equipment.load(y);
        p.bag = [0; 3];
        assert!(!p.pack_ration(&mut y.f[0]));
        p.bag[1] = 1;
        assert!(!p.pack_ration(&mut y.f[0]));
        assert!(!p.eat_carried_meal());
        assert!(!p.eat_portion(inventory::GRAIN, 0));
        assert_eq!(p.bag[1], 1);
        p.bag[2] = 1;
        y.f[0].bag[..8].fill(Some(0));
        y.f[0].bag[8..20].fill(None);
        assert!(!p.pack_ration(&mut y.f[0]));
        assert_eq!(p.bag[2], 1);
        y.f[0].bag[7] = None;
        assert!(p.pack_ration(&mut y.f[0]));
        assert_eq!(p.bag[2], 0);
        assert_eq!(p.bag[1], 1);
        p.equipment = Equipment::capture(&y.f[0], y.selected);
        assert!(!p.eat_ration());
        y.equip(7);
        p.equipment = Equipment::capture(&y.f[0], y.selected);
        p.equipment.load(y);
        assert_eq!(y.slot_item(y.selected), Some(inventory::RATION));
        assert!(p.eat_ration());
        assert!(!p.eat_ration());
    }

    #[test]
    fn migrate_wood_once_and_keep_slots_after_reload() {
        let m = town::Map::blank(48);
        let o = town::Object::at("Villager", 0, 0, 0);
        let mut p = town_colony::Person::new(&m, &o, 0);
        let mut old = serde_json::to_value(&p.equipment).unwrap();
        old.as_object_mut().unwrap().remove("wood");
        p.equipment = serde_json::from_value(old).unwrap();
        let y = &mut Session::default().yard;
        p.equipment.load(y);
        y.f[0].wear(31);
        p.supplies.logs = 6;
        p.bag[0] = 4;
        p.supplies.sticks = 14;
        let mut blocked = y.f[0].clone();
        blocked.bag[..20].fill(Some(0));
        pack_wood(&mut blocked, &mut p);
        assert_eq!(blocked.wood, [0; 3]);
        pack_wood(&mut y.f[0], &mut p);
        pack_wood(&mut y.f[0], &mut p);
        assert_eq!((p.supplies.logs, p.bag[0], p.supplies.sticks), (5, 4, 5));
        p.equipment.sync(&y.f[0]);
        let saved = serde_json::to_string(&p.equipment).unwrap();
        let loaded: Equipment = serde_json::from_str(&saved).unwrap();
        loaded.load(y);
        assert_eq!(y.f[0].wood, [1, 0, 9]);
        for item in inventory::LOG..=inventory::STICK {
            assert_eq!(
                y.f[0].bag[..20]
                    .iter()
                    .filter(|v| **v == Some(item))
                    .count(),
                usize::from(item!=inventory::PLANK)
            );
        }
    }

    #[test]
    fn nearby_body_transfers_only_claimed_stacks_and_supplies() {
        let mut m = town::Map::blank(48);
        for id in 0..3 {
            let mut o = town::Object::at("Villager", 0, 0, 0);
            let mut p = town_colony::Person::new(&m, &o, id);
            p.position = Vec3::ZERO;
            p.supplies.apples = 2;
            o.person = Some(Box::new(p));
            m.objects.push(o);
        }
        let y = &mut Session::default().yard;
        y.f[0].p = Vec3::ZERO;
        refresh_loot(y, &m, 0);
        assert!(y.nearby.is_empty());
        let o = &mut m.objects[1];
        let bone = town_health::Bone {
            key: town_health::key(o),
            part: 0,
        };
        town_health::melee_hit(o, bone, Vec3::ZERO, 10.);
        o.injuries.as_mut().unwrap().hp = 0;
        let p = o.person.as_mut().unwrap();
        p.position.x = 3.;
        p.equipment.bag.fill(None);
        p.equipment.pack.take();
        p.equipment.waist = None;
        p.equipment.bag[20] = Some(6);
        p.equipment.durability = [2, 0, 0, 0, 0];
        refresh_loot(y, &m, 0);
        assert!(y.nearby.is_empty());
        m.objects[1].person.as_mut().unwrap().position.x = 1.;
        refresh_loot(y, &m, 0);
        assert_eq!(y.nearby.len(), 2);
        y.f[0].bag[..20].fill(Some(0));
        assert!(claim_loot(y, &mut m, 0, 0, None, false).is_none());
        y.f[0].bag[9] = None;
        claim_loot(y, &mut m, 0, 0, Some(9), false).unwrap();
        assert_eq!(y.f[0].bag[9], Some(6));
        assert_eq!(y.f[0].wear_at(9), 2);
        refresh_loot(y, &m, 0);
        assert_eq!(y.nearby.len(), 1);
        assert!(y.nearby[0].materials());
        assert!(claim_loot(y, &mut m, 0, 0, None, false).is_none());
        y.f[0].bag[10] = None;
        claim_loot(y, &mut m, 0, 0, None, false).unwrap();
        assert_eq!(y.f[0].food[2], 2);
        assert_eq!(m.objects[0].person.as_ref().unwrap().supplies.apples, 2);
        assert!(!town_harvest::available_body(&m.objects[1]));
        refresh_loot(y, &m, 0);
        assert!(y.nearby.is_empty());
    }

    #[test]
    fn loot_one_craft_equip_and_reload_two_bodies() {
        let mut m = town::Map::blank(48);
        let y = &mut Session::default().yard;
        y.f[0].p = Vec3::ZERO;
        for id in 0..3 {
            let mut o = town::Object::at("Villager", id, 0, 0);
            let mut p = town_colony::Person::new(&m, &o, id as usize);
            p.position = Vec3::ZERO;
            if id != 0 {
                p.equipment.bag.fill(None);
                p.equipment.pack.take();
                p.equipment.waist = None;
                p.equipment.bag[20] = Some(6);
                p.equipment.durability = [id as u8, 0, 0, 0, 0];
                p.supplies.bones = 3;
                p.supplies.apples = 4;
            }
            o.person = Some(Box::new(p));
            if id != 0 {
                let bone = town_health::Bone {
                    key: town_health::key(&o),
                    part: 0,
                };
                town_health::melee_hit(&mut o, bone, Vec3::ZERO, 10.);
                o.injuries.as_mut().unwrap().hp = 0;
            }
            m.objects.push(o);
        }
        let ground = Drop {
            at: [1., 0., 0.],
            embedded: None,
            loot: Loot {
                fish: None,
                pack: None,
                item: inventory::STICK,
                qty: 2,
                origin: 8,
                wear: 0,
            },
        };
        m.drops.push(ground);
        discover(y, &m, 0, |_| false);
        assert!(y.nearby.is_empty());
        refresh_loot(y, &m, 0);
        assert_eq!(y.nearby.len(), 7);
        let find = |y: &Yard, source: TownLoot| {
            y.nearby
                .iter()
                .position(|r| r.town_source() == Some(source))
                .unwrap()
        };
        // A failed pocket drop must leave the boots on the body. A successful
        // drop must survive the same equipment reload as the next UI frame.
        let body = &mut m.objects[1].person.as_mut().unwrap().equipment;
        body.bag[23] = Some(9);
        body.durability[3] = 2;
        refresh_loot(y, &m, 0);
        let boots = find(y, TownLoot::Body(1, 23));
        let pockets = town_storage::Place::Pack(carry::POCKETS);
        assert!(route_item(y, &mut m, 0, boots, pockets, false, Some(20), |_, _| true).is_none());
        assert_eq!(town_health::fighter(&m.objects[1]).wear_at(23), 2);
        route_item(y, &mut m, 0, boots, pockets, false, Some(14), |_, _| true).unwrap();
        Equipment::capture(&y.f[0], y.selected).load(y);
        assert_eq!((y.f[0].bag[14], y.f[0].wear_at(14)), (Some(9), 2));
        assert_eq!(town_health::fighter(&m.objects[1]).bag[23], None);
        refresh_loot(y, &m, 0);
        let row = find(y, TownLoot::Supplies(1, 4));
        transfer(y, &mut m, 0, row, None, false, true, |_, _| true).unwrap();
        assert_eq!(y.f[0].bones, 1);
        let row = find(y, TownLoot::Body(2, 20));
        claim_loot(y, &mut m, 0, row, None, true).unwrap();
        assert_eq!(y.f[0].wear_at(20), 2);
        assert!(transfer(y, &mut m, 0, 0, None, false, true, |_, _| false).is_none());
        m.drops[0].at[0] = 4.;
        assert!(claim_loot(y, &mut m, 0, 0, None, false).is_none());
        m.drops[0].at[0] = 1.;
        transfer(y, &mut m, 0, 0, None, false, true, |_, _| true).unwrap();
        let ammo = y.f[0].arrows;
        let actor = m.objects[0].person.as_mut().unwrap();
        assert!(town_harvest::craft(&mut y.f[0], &mut actor.supplies));
        actor.equipment.sync(&y.f[0]);
        let restored: town::Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        let f = town_health::fighter(&restored.objects[0]);
        assert_eq!(
            (f.bones, f.wood[2], f.arrows, f.wear_at(20)),
            (0, 0, ammo + 3, 2)
        );
        assert_eq!(restored.drops[0].loot.qty, 1);
        let first = restored.objects[1].person.as_ref().unwrap();
        assert_eq!(
            (
                first.supplies.bones,
                first.supplies.apples,
                first.equipment.durability[0]
            ),
            (2, 4, 1)
        );
        assert!(restored.objects[2].person.as_ref().unwrap().equipment.bag[20].is_none());
    }

    #[test]
    fn old_bones_wait_for_space_and_do_not_duplicate() {
        let m = town::Map::blank(48);
        let o = town::Object::at("Villager", 0, 0, 0);
        let mut p = town_colony::Person::new(&m, &o, 0);
        p.supplies.bones = 5;
        let mut f = Fighter::new(-1.);
        f.bag[..20].fill(Some(0));
        pack_wood(&mut f, &mut p);
        assert_eq!((p.supplies.bones, f.bones), (5, 0));
        f.bag[7] = None;
        pack_wood(&mut f, &mut p);
        pack_wood(&mut f, &mut p);
        assert_eq!((p.supplies.bones, f.bones), (0, 5));
        let d = f.take_drop(7, true).unwrap();
        assert_eq!((d.item, d.qty, f.bones), (inventory::BONE, 1, 4));
        assert!(!town_harvest::craft(&mut f, &mut p.supplies));
        assert_eq!(f.bones, 4);
        let mut old = serde_json::to_value(&p.equipment).unwrap();
        old.as_object_mut().unwrap().remove("bones");
        let equipment: Equipment = serde_json::from_value(old).unwrap();
        assert_eq!(equipment.bones, 0);
    }

    #[test]
    fn villager_equipment_roundtrip_is_independent_of_arena() {
        let mut session = Session::default();
        let y = &mut session.yard;
        let arena = Equipment::capture(&y.f[0], y.selected);
        let starter = Equipment::default();
        starter.load(y);
        assert_eq!(y.f[0].gear, 0);
        assert_eq!(y.f[0].weapon, 3);
        let helmet = y.f[0].bag.iter().position(|s| *s == Some(6)).unwrap();
        y.equip(helmet);
        y.select(0);
        assert_eq!(y.f[0].gear, 1);
        assert_eq!(y.f[0].weapon, 0);
        let equipped = Equipment::capture(&y.f[0], y.selected);
        let json = serde_json::to_vec(&equipped).unwrap();
        starter.load(y);
        assert_ne!(Equipment::capture(&y.f[0], y.selected), equipped);
        serde_json::from_slice::<Equipment>(&json).unwrap().load(y);
        assert_eq!(Equipment::capture(&y.f[0], y.selected), equipped);
        arena.load(y);
        assert_eq!(y.f[0].gear, 31);
        assert_eq!(y.f[0].weapon, 1);
    }

    #[test]
    fn legacy_pack_gets_one_sword_without_displacing_gear() {
        let mut e = Equipment::default();
        e.bag[2] = Some(0);
        e.sword_issued = false;
        let mut y = Yard::default();
        e.load(&mut y);
        assert_eq!(y.f[0].bag[2], Some(0));
        let slot = y.f[0]
            .bag
            .iter()
            .position(|&v| v == Some(inventory::SWORD))
            .unwrap();
        assert_eq!(e.bag[slot], None);
        y.equip(slot);
        assert_eq!(y.f[0].weapon, inventory::SWORD);
        let mut saved = Equipment::capture(&y.f[0], y.selected);
        saved.bag[25] = None;
        saved.load(&mut y);
        assert!(!y.f[0].bag.contains(&Some(inventory::SWORD)));
    }
    #[test]
    fn map_keeps_ground_item_quantity_and_condition() {
        let mut map = town::Map::blank(16);
        for (item, qty, wear) in [(5, 7, 0), (7, 1, 2)] {
            map.drops.push(Drop {
                loot: Loot {
                    fish: None,
                    pack: None,
                    item,
                    qty,
                    wear,
                    origin: 10,
                },
                at: [1., 0., 2.],
                embedded: None,
            });
        }
        let saved = serde_json::to_vec(&map).unwrap();
        let restored: town::Map = serde_json::from_slice(&saved).unwrap();
        assert_eq!(restored.drops, map.drops);
        let mut f = Fighter::new(-1.);
        for drop in restored.drops {
            assert!(drop.valid());
            let loot = drop.loot;
            let slot = f
                .store(loot.item, loot.qty, Some(loot.origin), loot.wear)
                .unwrap();
            assert_eq!(f.wear_at(slot), loot.wear);
        }
        assert_eq!(f.arrows, 19);
    }
}

#[test]
fn river_pickup_is_atomic_and_persists() {
    use crate::town_fish::river::find;
    let mut m = town::Map::blank(48);
    for t in &mut m.tiles {
        t.kind = "Water".into();
    }
    let mut o = town::Object::at("Villager", 0, 0, 0);
    o.person = Some(Box::new(town_colony::Person::new(&m, &o, 0)));
    m.objects.push(o);
    let y = &mut Session::default().yard;
    m.objects[0].person.as_ref().unwrap().equipment.load(y);
    y.f[0].wear(31);
    for item in [
        inventory::LOG,
        inventory::STICK,
        inventory::ROCK,
        inventory::ROCK,
    ] {
        let r = (-24..24)
            .flat_map(|x| (-24..24).map(move |z| ivec2(x, z)))
            .filter_map(|p| find(&m, p))
            .find(|r| r.item == item)
            .unwrap();
        let mut full = Fighter::new(-1.);
        full.bag[..20].fill(Some(0));
        assert!(r.store(&mut m, &mut full, None).is_none());
        assert_eq!(find(&m, r.cell), Some(r));
        y.f[0].p = r.aim();
        m.objects[0].person.as_mut().unwrap().position = r.aim();
        refresh_loot(y, &m, 0);
        let row = y
            .nearby
            .iter()
            .position(|n| n.town_source() == Some(TownLoot::River(r.cell)))
            .unwrap();
        assert!(transfer(y, &mut m, 0, row, None, false, false, |_, _| false).is_none());
        claim_loot(y, &mut m, 0, row, None, false).unwrap();
        assert!(r.store(&mut m, &mut y.f[0], None).is_none());
    }
    m.objects[0]
        .person
        .as_mut()
        .unwrap()
        .equipment
        .sync(&y.f[0]);
    let restored: town::Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
    let mut f = town_health::fighter(&restored.objects[0]);
    assert_eq!((f.wood[0], f.wood[2], f.rocks), (1, 1, 2));
    assert_eq!(restored.gathered.len(), 4);
    assert!(
        restored
            .gathered
            .iter()
            .all(|c| find(&restored, IVec2::from_array(*c)).is_none())
    );
    let slot = f
        .bag
        .iter()
        .position(|i| *i == Some(inventory::ROCK))
        .unwrap();
    assert_eq!(f.take_drop(slot, true).unwrap().qty, 1);
    assert_eq!(f.rocks, 1);
}

#[test]
fn river_rock_recovery_body_loot_and_crafting() {
    let mut m = town::Map::blank(24);
    let y = &mut Session::default().yard;
    y.f[0].p = Vec3::ZERO;
    for id in 0..2 {
        let mut o = town::Object::at("Villager", id, 0, 0);
        let mut p = town_colony::Person::new(&m, &o, id as usize);
        p.position = Vec3::ZERO;
        if id == 1 {
            let mut f = Fighter::new(-1.);
            f.wear(0);
            f.store(inventory::ROCK, 2, None, 0).unwrap();
            p.equipment.sync(&f);
        }
        o.person = Some(Box::new(p));
        if id == 1 {
            let bone = town_health::Bone {
                key: town_health::key(&o),
                part: 0,
            };
            town_health::melee_hit(&mut o, bone, Vec3::ZERO, 10.);
            o.injuries.as_mut().unwrap().hp = 0;
        }
        m.objects.push(o);
    }
    refresh_loot(y, &m, 0);
    let row = y
        .nearby
        .iter()
        .position(|n| n.item == inventory::ROCK)
        .unwrap();
    claim_loot(y, &mut m, 0, row, Some(12), false).unwrap();
    assert_eq!(town_health::fighter(&m.objects[1]).rocks, 0);
    let f = &mut y.f[0];
    let loot = f.take_drop(12, true).unwrap();
    m.drops.push(Drop {
        loot,
        at: [0.; 3],
        embedded: None,
    });
    move_drop(f, &mut m, 0, None, 1).unwrap();
    assert_eq!(f.rocks, 2);
    assert!(!town_harvest::stone_arrows(f));
    f.store(inventory::STICK, 1, None, 0).unwrap();
    let ammo = f.arrows;
    assert!(town_harvest::stone_arrows(f));
    assert_eq!((f.rocks, f.wood[2], f.arrows), (1, 0, ammo + 3));
}

#[test]
fn tab_round_trip_keeps_inventory_selection() {
    let mut app = App::new();
    app.init_resource::<Session>().init_resource::<Yard>().init_resource::<art::LootKit>()
        .init_resource::<ButtonInput<KeyCode>>().init_resource::<ButtonInput<MouseButton>>()
        .add_systems(Update, inventory::input::<true>);
    app.world_mut().spawn(Window::default());
    {
        let mut s = app.world_mut().resource_mut::<Session>();
        s.controlled = true;
        let y = &mut s.yard;
        y.inventory = true;
        y.health_tab = true;
        y.needs_tab = true;
        y.inspected = 9;
        y.open_bag = Some(1);
        y.bag_focus = 4;
    }
    for open in [false, true] {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset(KeyCode::Tab);
        keys.press(KeyCode::Tab);
        app.update();
        let y = &app.world().resource::<Session>().yard;
        assert_eq!(y.inventory, open);
        assert!(y.health_tab && y.needs_tab);
        assert_eq!((y.inspected, y.open_bag, y.bag_focus), (9, Some(1), 4));
    }
}

#[test]
fn crate_open_isolates_store_and_preserves_stack_through_reload() {
    use inventory::APPLE;
    let mut t = Town { map: town::Map::blank(24), ..default() };
    let mut o = town::Object::at("Villager", 0, 0, 0);
    let mut person = town_colony::Person::new(&t.map, &o, 0);
    person.position = Vec3::ZERO;
    o.person = Some(Box::new(person));
    t.map.objects.push(o);
    t.map.objects.push(town::Object::at("Crate", 0, 0, 0));
    t.map.objects.push(town::Object::at("Crate", 1, 0, 0));
    t.selected = Some(0);
    t.game_only = true;
    let mut edit = Edit::default();
    edit.control_resident(&mut t);
    assert!(edit.player.is_some());
    town_storage::open_crate(&mut t, 2);
    let mut app = App::new();
    app.insert_resource(t).init_resource::<Session>().insert_resource(edit)
        .init_resource::<ButtonInput<KeyCode>>().init_resource::<AccumulatedMouseScroll>()
        .init_resource::<UiScale>().init_resource::<Time>().add_systems(Update, prepare);
    app.update();
    let mut t = app.world_mut().remove_resource::<Town>().unwrap();
    let mut s = app.world_mut().remove_resource::<Session>().unwrap();
    assert!(s.yard.inventory && matches!(s.filter, Filter::Furniture(2)));
    assert_eq!(s.yard.nearby.len(), 1);
    assert_eq!(s.yard.nearby[0].town_source(), Some(TownLoot::Furniture(2, None)));
    let y = &mut s.yard;
    y.f[0] = Fighter::new(0.);
    y.f[0].p = Vec3::ZERO;
    y.f[0].bag = vec![None; 26];
    let slot = y.f[0].store(APPLE, 3, Some(8), 0).unwrap();
    assert_eq!(delivery::quick_store(y, &mut t.map, slot, s.filter, |_, _| true), Some(true));
    assert_eq!(town_storage::occupancy(&t.map, 1), 0);
    let mut m: town::Map = serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
    refresh_loot(y, &m, 0);
    let row = y.nearby.iter().position(|n|
        matches!(n.town_source(), Some(TownLoot::Furniture(2, Some(_))))).unwrap();
    assert_eq!(y.nearby[row].count, 3);
    claim_loot(y, &mut m, 0, row, Some(slot), false).unwrap();
    assert_eq!(town_storage::occupancy(&m, 2), 0);
    assert_eq!(y.f[0].take_slot(slot).unwrap().qty, 3);
}

#[test]
fn cargo_opens_inventory_and_accepts_nearby_drag_without_pocket_space() {
    use inventory::{LOOT_START, PLANK};
    let mut t = Town::default();
    t.map = town::Map::blank(48);
    t.map.colony.fauna = town_fauna::populate(&t.map);
    t.map.colony.fauna.carts[0].position = Vec3::X;
    let mut o = town::Object::at("Villager", 0, 0, 0);
    let mut person = town_colony::Person::new(&t.map, &o, 0);
    person.position = Vec3::ZERO;
    o.person = Some(Box::new(person));
    t.map.objects.push(o);
    t.selected = Some(0);
    t.map.drops.push(Drop { loot: Loot { fish: None, item: PLANK, qty: 4, wear: 0, origin: 0, pack: None },
        at: Vec3::ZERO.to_array(), embedded: None });
    t.game_only = true;
    let mut edit = Edit::default();
    edit.control_resident(&mut t);
    assert!(edit.player.is_some());
    town_storage::open_cart(&mut t, 0, 0);
    let mut app = App::new();
    app.insert_resource(t).init_resource::<Session>().insert_resource(edit).init_resource::<Yard>()
        .init_resource::<art::LootKit>().init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>().init_resource::<AccumulatedMouseScroll>()
        .init_resource::<UiScale>().init_resource::<Time>()
        .add_systems(Update, (prepare, inventory::input::<true>).chain());
    let mut win = Window::default();
    win.focused = true;
    win.set_cursor_position(Some(vec2(100., 150.)));
    let window = app.world_mut().spawn(win).id();
    let cell = app.world_mut().spawn((hud::Slot(LOOT_START+1), Interaction::Pressed)).id();
    app.update();
    let w = app.world_mut();
    let s = w.resource::<Session>();
    assert!(s.yard.inventory && s.yard.open_bag.is_none());
    assert!(matches!(s.yard.nearby[0].town_source(), Some(TownLoot::Cart(0, None))));
    assert_eq!(s.yard.slot_item(LOOT_START+1), Some(PLANK));
    w.resource_mut::<Town>().items_open = true;
    w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
    app.update();
    let w = app.world_mut();
    w.entity_mut(cell).insert(hud::Slot(LOOT_START));
    w.get_mut::<Window>(window).unwrap().set_cursor_position(Some(vec2(100., 90.)));
    let mut mouse = w.resource_mut::<ButtonInput<MouseButton>>();
    mouse.clear();
    mouse.release(MouseButton::Left);
    app.update();
    let mut t = app.world_mut().remove_resource::<Town>().unwrap();
    let mut s = app.world_mut().resource_mut::<Session>();
    let (row, dest, one) = s.route.take().unwrap();
    assert_eq!((row, dest, one), (1, town_storage::Place::Cart(0), false));
    let y = &mut s.yard;
    y.f[0].bag.fill(Some(inventory::BONE));
    let send = |y: &mut Yard, m: &mut town::Map, one| route_item(y, m, 0, row, dest, one, None, |_,_| true);
    assert!(send(y, &mut t.map, true).is_some());
    assert_eq!(t.map.drops[0].loot.qty, 3);
    assert_eq!(town_storage::occupancy(&t.map, dest), 1);
    t.map.drops[0].loot.qty = 4;
    assert!(send(y, &mut t.map, false).is_none());
    assert_eq!(t.map.drops[0].loot.qty, 4);
    assert_eq!(town_storage::occupancy(&t.map, dest), 1);
    t.map.drops[0].loot.qty = 3;
    y.nearby[row].count = 3;
    send(y, &mut t.map, false).unwrap();
    assert!(t.map.drops.is_empty());
    assert_eq!(town_storage::occupancy(&t.map, dest), 4);
    t.map.objects.push(town::Object::at("Chest", 0, 0, 0));
    refresh_loot(y, &t.map, 0);
    let row = y.nearby.iter().position(|n| matches!(n.town_source(), Some(TownLoot::Cart(0, Some(0))))).unwrap();
    let chest = town_storage::Place::Furn(1);
    route_item(y, &mut t.map, 0, row, chest, false, None, |_,_| true).unwrap();
    assert_eq!(town_storage::occupancy(&t.map, dest), 0);
    assert_eq!(town_storage::occupancy(&t.map, chest), 4);
}

#[test]
fn cart_nearby_obeys_reach_and_shares_stock() {
    let mut m = town::Map::blank(48);
    m.colony.fauna = town_fauna::populate(&m);
    m.colony.fauna.carts[0].position = Vec3::X;
    let mut o = town::Object::at("Villager", 0, 0, 0);
    let mut p = town_colony::Person::new(&m, &o, 0);
    p.position = Vec3::ZERO;
    o.person = Some(Box::new(p));
    m.objects.push(o);
    m.colony.stock = [2, 0, 0];
    town_storage::boxes(&mut m, 0, true);
    let mut y = Yard::default();
    y.f[0].p = Vec3::ZERO;
    let slot = y.f[0].store(inventory::GRAIN, 4, None, 0).unwrap();
    let cart = town_storage::Place::Cart(0);
    assert_eq!(
        town_storage::stow(&mut m, cart, &mut y.f[0], slot, false),
        Some(true)
    );
    assert_eq!(town_storage::cargo(&m, 0), (1, 10.));
    refresh_loot(&mut y, &m, 0);
    let row = y
        .nearby
        .iter()
        .position(|n| n.town_source() == Some(TownLoot::Cart(0, Some(1))))
        .unwrap();
    m.colony.fauna.carts[0].position = Vec3::X * 8.;
    assert!(claim_loot(&mut y, &mut m, 0, row, None, false).is_none());
    m.colony.fauna.carts[0].position = Vec3::X;
    claim_loot(&mut y, &mut m, 0, row, None, false).unwrap();
    assert_eq!(y.f[0].food[0], 4);
    assert_eq!(town_storage::cargo(&m, 0), (1, 6.));
}

#[test]
fn bulk_takes_all_and_respects_interruptions() {
    let mut y = Yard::default();
    for k in 0..3 {
        y.nearby.push(inventory::Nearby::town(
            TownLoot::Ground(k),
            String::new(),
            Some(Loot {
                fish: None,
                item: inventory::APPLE,
                qty: 1,
                origin: 0,
                wear: 0,
                pack: None,
            }),
            0.,
        ));
    }
    let b = Bulk::begin(&y, Filter::All).unwrap();
    assert_eq!(b.total, 3);
    assert!(!b.interrupted(&y.f[0], Filter::All));
    assert!(b.interrupted(&y.f[0], Filter::Cart(1)));
    y.f[0].hp -= 1;
    assert!(b.interrupted(&y.f[0], Filter::All));
    y.f[0].hp += 1;
    y.f[0].p.x += 1.;
    assert!(b.interrupted(&y.f[0], Filter::All));
    assert!(matches!(
        b.moves.front().map(|a| &a.task),
        Some(Move::Take(TownLoot::Ground(2), ..))
    ));
}
#[test]
fn cursor_places_on_top_of_raised_table() {
    let mut t = Town::default();
    t.map = town::Map::blank(16);
    let mut o = town::Object::at("Table", 0, 0, 0);
    o.elevation = 0.25;
    let at = o.center() + Vec3::X * 0.1;
    let height = town_land::placement_y(&t.map, &o) + 0.805;
    t.map.objects.push(o);
    let placement = tabletop(&t, Ray3d::new(at + Vec3::Y * 6., Dir3::NEG_Y)).unwrap();
    assert!(placement.distance(at.with_y(height)) < 0.001);
    assert!(
        tabletop(
            &t,
            Ray3d::new(at + Vec3::X * 4. + Vec3::Y * 6., Dir3::NEG_Y)
        )
        .is_none()
    );
}

pub(crate) fn spill_body(m: &mut town::Map, id: usize) {
    let Some(o) = m.objects.get(id).filter(|o| o.dead()) else {
        return;
    };
    let mut f = town_health::fighter(o);
    let Some(p) = m.objects[id].person.as_mut() else {
        return;
    };
    let at = p.position;
    let mut loose: Vec<_> = (0..f.bag.len().max(28)).filter_map(|i| f.take_slot(i)).collect();
    p.equipment.sync(&f);
    let [wood, grain, meat] = std::mem::take(&mut p.bag);
    let s = std::mem::take(&mut p.supplies);
    for (item, mut n) in [
        (14, wood),
        (17, grain),
        (18, meat),
        (19, s.apples),
        (13, s.logs),
        (15, s.sticks),
        (16, s.bones),
    ] {
        while n > 0 {
            let qty = n.min(u16::MAX as u32) as u16;
            loose.push(Loot {
                fish: None,
                item,
                qty,
                wear: 0,
                origin: 0,
                pack: None,
            });
            n -= qty as u32;
        }
    }
    for (i, loot) in loose.into_iter().enumerate() {
        let offset = vec3((i % 5) as f32 - 2., 0.1, (i / 5) as f32 - 2.) * 0.16;
        m.drops.push(Drop {
            at: (at + offset).to_array(),
            loot,
            embedded: None,
        });
    }
}

#[cfg(test)]
mod container_tests {
    use super::*;
    use inventory::*;
    #[test]
    fn dynamic_pockets_pin_hotbar_and_preserve_late_slots() {
        let mut y=Yard::default();
        Equipment::default().load(&mut y);
        y.f[0].wear(31);
        y.select(2);
        let quick=y.f[0].bag[..5].to_vec();
        assert!((y.f[0].pocket_weight()-6.6).abs()<0.001);
        assert_eq!(y.f[0].pocket_cells(),5);
        for _ in 0..105 { y.f[0].store(RING,1,None,0).unwrap(); }
        assert_eq!(y.bag_pages(),8);
        y.bag_focus=7*carry::PAGE;
        for i in 0..5 {assert_eq!(y.visible_slot(i),i);}
        assert_eq!(y.hotbar_source(2),HAND);
        let dst=y.visible_slot(5);
        assert_eq!(y.f[0].store(CUP,1,None,2),Some(dst));
        assert_eq!(y.f[0].bag[..5],quick);
        let saved=serde_json::to_vec(&Equipment::capture(&y.f[0],2)).unwrap();
        let loaded:Equipment=serde_json::from_slice(&saved).unwrap();
        loaded.load(&mut y);
        assert_eq!(y.f[0].wear_at(dst),2);
        assert_eq!(y.slot_item(dst),Some(CUP));
        y.f[0].stow_slot(1,dst,false).unwrap();
        let cup=y.f[0].pull(1,0,false).unwrap();
        y.f[0].receive_at(cup,Some(dst)).unwrap();
        assert_eq!(y.f[0].take_slot(dst).unwrap().wear,2);
        assert_eq!(y.f[0].bag.iter().filter(|v|**v==Some(RING)).count(),105);
    }
    #[test]
    fn pockets_enforce_exact_mass_across_hand_armor_and_stacks(){
        let mut y=Yard::default();
        let mut eq=Equipment::default();
        eq.outfit(0);
        eq.load(&mut y);
        assert!((y.f[0].pocket_weight()-6.6).abs()<0.001);
        let f=&mut y.f[0];
        f.bag.fill(None);
        f.arrows=0;
        f.bandages=0;
        for _ in 0..640 {f.store(RING,1,None,0).unwrap();}
        assert_eq!(f.pocket_weight(),16.);
        assert!(f.store(RING,1,None,0).is_none());
        f.bag.fill(None);
        f.bag[20]=Some(6);
        f.store(LOG,2,None,0).unwrap();
        f.store(0,1,Some(0),0).unwrap();
        y.select(0);
        assert_eq!(y.f[0].pocket_weight(),16.);
        y.f[0].wear(0);
        assert_eq!(y.f[0].bag[20],Some(6));
        assert!(y.f[0].store(LOG,1,None,0).is_none());
        assert_eq!(y.f[0].wood[0],2);
    }
    #[test]
    fn wearable_bags_keep_one_payload_in_pockets_and_on_reload() {
        for (id, item_id) in [(0, BACKPACK), (1, WAIST)] {
            let mut y = Yard::default();
            Equipment::default().load(&mut y);
            y.f[0].wear(31);
            y.f[0].put_at(id, Some(2), item(CUP, 2)).unwrap();
            let before = y.f[0].weight();
            y.select_container(id);
            y.toggle_bag(item_id, Some(18));
            assert_eq!(y.open_bag, None);
            assert_eq!(y.slot_item(18), Some(item_id));
            assert!(!y.f[0].containers().contains(&id));
            assert!((y.f[0].weight() - before - 0.4).abs() < 0.001);
            let eq = Equipment::capture(&y.f[0], y.selected);
            let eq: Equipment = serde_json::from_slice(&serde_json::to_vec(&eq).unwrap()).unwrap();
            assert_eq!(eq.worn_bags(), (id != 0, id != 1));
            eq.load(&mut y);
            assert!(y.f[0].take_slot(26 + id).is_none());
            let drop = y.f[0].take_slot(18).unwrap();
            assert!(y.f[0].pocket(id).is_none());
            y.f[0].receive_at(drop, Some(16)).unwrap();
            y.equip(16);
            assert_eq!(y.open_bag, Some(id));
            assert_eq!(y.slot_item(16), None);
            assert_eq!(y.f[0].contents(id)[0].1.wear, 2);
            assert!((y.f[0].weight() - before).abs() < 0.001);
            y.f[0].bag[..20].fill(Some(0));
            y.toggle_bag(item_id, None);
            assert!(!y.f[0].wearing_bag(item_id));
            assert!(y.f[0].bag[EXTRA..].contains(&Some(item_id)));
            assert!(y.f[0].carry_speed() < 1.);
            y.toggle_bag(item_id, None);
            assert_eq!(y.f[0].contents(id)[0].1.wear, 2);
        }
    }
    #[test]
    fn loaded_bag_overflow_ground_loot_and_recovery() {
        let (mut m, mut y) = setup();
        Equipment::default().load(&mut y);
        let f = &mut y.f[0];
        f.bag.fill(None);
        f.store(LOG, 2, None, 0).unwrap();
        f.put_at(0, Some(3), Loot { qty: 1, ..item(LOG, 0) }).unwrap();
        f.put_at(0, Some(5), item(CUP, 2)).unwrap();
        y.toggle_bag(BACKPACK, Some(18));
        assert_eq!(y.slot_item(18), Some(BACKPACK));
        assert!(y.f[0].carry_speed() < 1.);
        let loot = y.f[0].take_slot(18).unwrap();
        m.drops.push(Drop { loot, at: [0.; 3], embedded: None });
        let mut m: town::Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        refresh_loot(&mut y, &m, 0);
        let row = |y: &Yard, src| y.nearby.iter().position(|n| n.town_source() == Some(src)).unwrap();
        let log = row(&y, TownLoot::GroundBag(0, 3));
        assert!(claim_loot(&mut y, &mut m, 0, log, None, false).is_none());
        let cup = row(&y, TownLoot::GroundBag(0, 5));
        claim_loot(&mut y, &mut m, 0, cup, Some(17), false).unwrap();
        assert_eq!(y.f[0].wear_at(17), 2);
        refresh_loot(&mut y, &m, 0);
        let bag = row(&y, TownLoot::Ground(0));
        claim_loot(&mut y, &mut m, 0, bag, None, false).unwrap();
        assert!(m.drops.is_empty());
        assert!(y.f[0].wearing_bag(BACKPACK));
        assert_eq!(y.f[0].contents(0).len(), 1);
        assert_eq!(y.f[0].contents(0)[0].1.item, LOG);
    }
    fn item(item: usize, wear: u8) -> Loot {
        Loot {
            fish: None,
            item,
            wear,
            qty: 1,
            origin: 0,
            pack: None,
        }
    }
    fn setup() -> (town::Map, Yard) {
        let mut m = town::Map::blank(32);
        let mut o = town::Object::at("Villager", 0, 0, 0);
        let mut p = town_colony::Person::new(&m, &o, 0);
        p.position = Vec3::ZERO;
        o.person = Some(Box::new(p));
        m.objects.push(o);
        let mut y = Yard::default();
        y.f[0] = town_health::fighter(&m.objects[0]);
        y.f[0].p = Vec3::ZERO;
        (m, y)
    }
    fn show(y: &mut Yard, id: usize, item: usize) -> usize {
        y.nearby = y.f[0]
            .contents(id)
            .into_iter()
            .map(|(i, l)| Nearby::town(TownLoot::Pack(id, Some(i)), String::new(), Some(l), 0.))
            .collect();
        crate::inventory::LOOT_START + y.nearby.iter().position(|r| r.item == item).unwrap()
    }

    #[test]
    fn medical_items_keep_templates_counts_transfers_reload_and_death() {
        use inventory::*;
        let expected = [
            (HERB_SEED, "Healwort seeds", true, 3),
            (HERB, "Healwort leaves", true, 5),
            (MEDICINE, "Herbal medicine", true, 4),
            (MEDKIT, "Medical supplies", true, 2),
            (PEG_LEG, "Peg leg", false, 1),
            (HOOK, "Hand hook", false, 1),
            (WOOD_ARM, "Wooden arm", false, 1),
            (WOOD_LEG, "Wooden leg", false, 1),
            (PROSTHETIC, "Fitted prosthetic", false, 1),
        ];
        let (mut map, mut yard) = setup();
        for i in 0..20{yard.f[0].take_slot(i);}
        for &(id, name, stack, qty) in &expected {
            assert_eq!(items::NAMES[id], name);
            assert_eq!(items::CATALOG[id].stack, stack);
            assert!(items::portable(id));
            assert!(crate::town_icons::Icons::default().model_item(id).is_some());
            yard.f[0].store(id, qty, None, if id == HERB { 2 } else { 0 }).unwrap();
        }
        map.objects[0].person.as_mut().unwrap().equipment.sync(&yard.f[0]);
        let mut map: town::Map = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
        let mut loaded = town_health::fighter(&map.objects[0]);
        for &(id, _, _, qty) in &expected {
            assert!(loaded.bag.contains(&Some(id)));
            let count = match id {
                HERB_SEED => loaded.seeds[8],
                HERB | MEDICINE | MEDKIT => loaded.portable_stacks[&id],
                _ => 1,
            };
            assert_eq!(count, qty);
            if id == HERB {
                let slot = loaded.bag.iter().position(|item| *item == Some(HERB)).unwrap();
                assert_eq!(loaded.wear_at(slot), 2);
            }
        }

        let slot = loaded.bag.iter().position(|&item| item == Some(HERB)).unwrap();
        let single = loaded.take_drop(slot, true).unwrap();
        assert_eq!((single.item, single.qty, single.wear), (HERB, 1, 2));
        map.drops.push(Drop { loot: single, at: [0.; 3], embedded: None });
        assert_eq!(map.drops[0].loot.qty, 1);
        assert_eq!(move_drop(&mut loaded, &mut map, 0, None, 1), Some(slot));
        assert!(map.drops.is_empty());
        assert_eq!(loaded.portable_stacks[&HERB], 5);
        assert_eq!(loaded.wear_at(slot), 2);

        let bone = town_health::Bone { key: town_health::key(&map.objects[0]), part: 2 };
        assert!(town_health::hit(&mut map.objects[0], bone, Vec3::ZERO, 30., town_health::Injury::Deep));
        map.objects[0].injuries.as_mut().unwrap().hp = 0;
        map.objects[0].person.as_mut().unwrap().equipment.sync(&loaded);
        let cause = crate::town_fauna::death::Death::object(&map, &map.objects[0]).cause;
        assert_eq!(cause, crate::town_fauna::death::Cause::Injury(town_health::Injury::Deep));
        let dead_map: town::Map = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
        let dead_fighter = town_health::fighter(&dead_map.objects[0]);
        for &(id, _, _, qty) in &expected {
            assert!(dead_fighter.bag.contains(&Some(id)));
            let count = match id {
                HERB_SEED => dead_fighter.seeds[8],
                HERB | MEDICINE | MEDKIT => dead_fighter.portable_stacks[&id],
                _ => 1,
            };
            assert_eq!(count, qty);
        }
    }

    #[test]
    fn medical_pickup_refuses_full_inventory_without_debiting_drop() {
        use inventory::*;
        let (mut map, mut yard) = setup();
        for slot in 0..20 { yard.f[0].bag[slot] = Some(AXE); }
        map.drops.push(Drop {
            loot: Loot { qty: 3, ..item(MEDICINE, 0) },
            at: [0.; 3],
            embedded: None,
        });
        assert_eq!(move_drop(&mut yard.f[0], &mut map, 0, None, 1), None);
        assert_eq!(map.drops[0].loot.qty, 3);
        assert_eq!(yard.f[0].portable_stacks.get(&MEDICINE), None);
    }

    #[test]
    fn medical_item_is_not_consumed_without_a_patient_need() {
        use inventory::*;
        let (mut map, mut yard) = setup();
        yard.f[0].store(MEDICINE, 1, None, 0).unwrap();
        let slot = yard.f[0].bag.iter().position(|item| *item == Some(MEDICINE)).unwrap();
        assert_eq!(interact(&mut yard, &mut map, 0, slot, items::Use::Treat, |_, _| true), Err("No medical need"));
        assert_eq!(yard.f[0].portable_stacks.get(&MEDICINE), Some(&1));
    }

    #[test]
    fn hand_medicine_consumes_only_for_needed_patient_and_respects_timer_and_priority() {
        use inventory::*;
        let (mut map, mut yard) = setup();
        let actor = &mut map.objects[0];
        let bone = town_health::Bone { key: town_health::key(actor), part: 2 };
        assert!(town_health::hit(actor, bone, Vec3::ZERO, 30., town_health::Injury::Deep));
        actor.injuries.as_mut().unwrap().clinical.infection = 50.;
        yard.f[0].store(MEDICINE, 2, None, 0).unwrap();
        let slot = yard.f[0].bag.iter().position(|item| *item == Some(MEDICINE)).unwrap();
        interact(&mut yard, &mut map, 0, slot, items::Use::Treat, |_, _| true).unwrap();
        let v = map.objects[0].injuries.as_ref().unwrap();
        assert_eq!(v.clinical.infection, 40.);
        assert_eq!(v.clinical.medicine_time, 12.);
        assert_eq!(map.objects[0].person.as_ref().unwrap().care.doses, 1);
        assert_eq!(yard.f[0].portable_stacks.get(&MEDICINE), Some(&1));

        assert_eq!(interact(&mut yard, &mut map, 0, slot, items::Use::Treat, |_, _| true), Err("Treatment is not ready yet"));
        assert_eq!(yard.f[0].portable_stacks.get(&MEDICINE), Some(&1));
        map.objects[0].person.as_mut().unwrap().care.next = 0.;
        map.objects[0].person.as_mut().unwrap().care.medicine = false;
        assert_eq!(interact(&mut yard, &mut map, 0, slot, items::Use::Treat, |_, _| true), Err("Medicine is disabled in care priorities"));
        assert_eq!(yard.f[0].portable_stacks.get(&MEDICINE), Some(&1));
    }
    #[test]
    fn seeds_transfer_and_keep_counts_and_favorites_after_reload() {
        use inventory::*;
        let (mut map, mut yard) = setup();
        map.objects.push(town::Object::at("Cabinet", 1, 0, 0));
        let source = yard.f[0].store(BLUEBERRIES, 1, Some(8), 0).unwrap();
        let menu = items::Menu { item: BLUEBERRIES, slot: source, pos: Vec2::ZERO };
        assert_eq!(menu.rows()[3], "Extract seeds");
        interact(&mut yard, &mut map, 0, source, menu.action(3).unwrap(), |_, _| true).unwrap();
        let fighter = &mut yard.f[0];
        let seed_slot = fighter.bag.iter().position(|&slot| slot == Some(BLUEBERRY_SEED)).unwrap();
        assert_eq!(fighter.seeds[BLUEBERRY_SEED - WHEAT_SEED], 2);
        assert_eq!(town_storage::stow(&mut map, 1, fighter, seed_slot, true), Some(true));
        fighter.favorites_high = 1u64 << (BLUEBERRY_SEED - 64);
        map.objects[0].person.as_mut().unwrap().equipment.sync(fighter);
        let mut map: town::Map = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
        assert_eq!(map.objects[0].person.as_ref().unwrap().equipment.seed_count(BLUEBERRY_SEED), 1);
        *fighter = town_health::fighter(&map.objects[0]);
        assert!(fighter.favorite(BLUEBERRY_SEED));
        town_storage::withdraw(&mut map, 1, 3, fighter, (BLUEBERRY_SEED, 1, 0), false, None).unwrap();
        let seed = fighter.take_drop(seed_slot, true).unwrap();
        assert_eq!(seed.qty, 1);
        map.drops.push(Drop { loot: seed, at: [0.; 3], embedded: None });
        move_drop(fighter, &mut map, 0, Some(seed_slot), 1).unwrap();
        assert!(map.drops.is_empty());
        assert_eq!(fighter.take_drop(seed_slot, false).unwrap().qty, 2);
    }

    #[test]
    fn nesting_items_keep_counts_after_save_and_split() {
        let (_,mut y)=setup();
        let f=&mut y.f[0];
        for slot in 0..20 { f.take_slot(slot); }
        for id in [inventory::EGG,inventory::BIRD_NEST,inventory::LEAF] {
            f.store(id,3,None,0).unwrap();
        }
        let saved=serde_json::to_vec(&Equipment::capture(f,0)).unwrap();
        let e:Equipment=serde_json::from_slice(&saved).unwrap();
        f.eggs=0;
        f.nests=0;
        f.leaves=0;
        e.apply(f);
        for id in [inventory::EGG,inventory::BIRD_NEST,inventory::LEAF] {
            assert_eq!(f.carried(&[id]).unwrap().qty,1);
            let slot=f.bag.iter().position(|v|*v==Some(id)).unwrap();
            assert_eq!(f.take_drop(slot,false).unwrap().qty,2);
        }
    }
    #[test]
    fn porter_death_and_recovery_keep_mounted_water() {
        let (mut m,mut y)=setup();
        let f=&mut y.f[0];
        f.pack=Some(carry::Pack::new(PORTER));
        f.put_at(0,Some(carry::MOUNT+1),item(CANTEEN,3)).unwrap();
        f.put_at(0,Some(carry::MOUNT+2),item(BEDROLL,0)).unwrap();
        f.put_at(0,Some(0),item(inventory::COOKED_MEAT,37)).unwrap();
        let o=&mut m.objects[0];
        o.person.as_mut().unwrap().equipment.sync(f);
        let bone=town_health::Bone{key:town_health::key(o),part:0};
        town_health::melee_hit(o,bone,Vec3::ZERO,10.);
        o.injuries.as_mut().unwrap().hp=0;
        spill_body(&mut m,0);
        spill_body(&mut m,0);
        assert_eq!(m.drops.iter().filter(|d|d.loot.item==PORTER).count(),1);
        let i=m.drops.iter().position(|d|d.loot.item==PORTER).unwrap();
        let mut survivor=Fighter::new(-1.);
        survivor.pack=None;
        move_drop(&mut survivor,&mut m,i,None,1).unwrap();
        let meal = survivor.pull(0,0,false).unwrap();
        assert_eq!((meal.item, meal.wear, meal.qty), (inventory::COOKED_MEAT, 37, 1));
        assert_eq!(survivor.pull(0,carry::MOUNT+1,false).unwrap().wear,3);
        assert_eq!(survivor.pull(0,carry::MOUNT+2,false).unwrap().item,BEDROLL);
    }
    #[test]
    fn new_pack_recipes_swaps_and_loaded_storage() {
        for (kind,base,extra,n,capacity,loops) in [
            (SCOUT,CLOTH,STICK,1,7,1),(TRAIL,CLOTH,STICK,2,12,2),
            (RANGER,STICK,CLOTH,1,18,4),(PORTER,STICK,CLOTH,2,25,6),
            (WAIST,CLOTH,STICK,0,5,0),(BEDROLL,BONE,CLOTH,1,0,0),(CANTEEN,ROCK,CLOTH,1,0,0)
        ] {
            let (mut m,mut y)=setup();
            y.f[0].bag[..20].fill(None);
            y.f[0].put_in(1,item(base,0)).unwrap();
            for _ in 0..n {y.f[0].put_in(1,item(extra,0)).unwrap();}
            let slot=show(&mut y,1,base);
            let menu=items::Menu{item:base,slot,pos:Vec2::ZERO};
            assert!((0..6).any(|i|menu.action(i)==Some(items::Use::Sew(kind))));
            interact(&mut y,&mut m,0,slot,items::Use::Sew(kind),|_,_|true).unwrap();
            refresh_loot(&mut y,&m,0);
            let row=y.nearby.iter().position(|v|v.item==kind && v.count==1).unwrap();
            assert!(claim_loot(&mut y,&mut m,0,row,None,capacity>0).is_some(),"claim {kind} pockets {}",y.f[0].pocket_weight());
            if capacity==0 {assert!(y.f[0].bag.contains(&Some(kind))); continue;}
            let id=usize::from(kind==WAIST);
            assert_eq!(y.slot_item(26+id),Some(kind));
            assert_eq!(m.drops.len(),1);
            let f=&mut y.f[0];
            let mut load=item(GRAIN,0); load.qty=capacity;
            f.put_in(id,load).unwrap();
            assert!(f.put_in(id,item(RING,0)).is_none());
            f.pull(id,0,false).unwrap();
            let gear=match kind {
                SCOUT=>vec![CANTEEN],TRAIL=>vec![TORCH,CANTEEN],
                _=>vec![TORCH,CANTEEN,BEDROLL,ROCK,CLOTH,APPLE]
            };
            for k in 0..loops {
                assert!(f.put_at(id,Some(carry::MOUNT+k),item(LOG,0)).is_none());
                f.put_at(id,Some(carry::MOUNT+k),item(gear[k],if gear[k]==CANTEEN {2}else{0})).unwrap();
            }
            assert!(f.put_at(id,Some(carry::MOUNT+loops),item(CUP,0)).is_none());
            let bag=f.take_slot(26+id).unwrap();
            if bag.mass()>5. {
                assert!(f.put_in(1-id,bag.clone()).is_none());
                f.pack=Some(carry::Pack::new(PORTER));
            }
            let host=if bag.mass()>5. {0}else{1-id};
            f.put_in(host,bag.clone()).unwrap();
            let saved=serde_json::to_vec(&Equipment::capture(f,0)).unwrap();
            let eq:Equipment=serde_json::from_slice(&saved).unwrap();
            eq.apply(f);
            let restored=f.pull(host,0,false).unwrap();
            if host==id {f.take_slot(26+id).unwrap();}
            assert_eq!(restored.pack,bag.pack);
            f.receive_loot(restored,None).unwrap();
            m.objects.push(town::Object::at("Chest",1,0,0));
            town_storage::stow(&mut m,1,f,26+id,false).unwrap();
            town_storage::withdraw(&mut m,1,3,f,(kind,1,0),false,None).unwrap();
            assert_eq!(f.take_slot(26+id).unwrap().pack,bag.pack);
        }
    }
    #[test]
    fn berries_split_store_drop_and_eat_after_reload() {
        let mut old = serde_json::to_value(Equipment::default()).unwrap();
        for name in ["berries", "blueberries", "blackberries"] {
            old.as_object_mut().unwrap().remove(name);
        }
        let old: Equipment = serde_json::from_value(old).unwrap();
        assert_eq!((old.berries, old.blueberries, old.blackberries), (0, 0, 0));

        for berries in [BERRIES, BLUEBERRIES, BLACKBERRIES] {
            let count = |f: &Fighter| match berries {
                BERRIES => f.berries,
                BLUEBERRIES => f.blueberries,
                BLACKBERRIES => f.blackberries,
                _ => unreachable!(),
            };
            let (mut map, mut y) = setup();
            map.objects.push(town::Object::at("Cabinet", 1, 0, 0));
            map.objects[0].person.as_mut().unwrap().replay_thirst();
            let f = &mut y.f[0];
            for i in 0..20 { f.take_slot(i); }
            let slot = f.store(berries, 2, Some(8), 0).unwrap();
            assert_eq!(town_storage::stow(&mut map, 1, f, slot, true), Some(true));
            assert_eq!(count(f), 1);
            map.objects[0].person.as_mut().unwrap().equipment.sync(f);
            let mut map: town::Map = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
            *f = town_health::fighter(&map.objects[0]);
            assert_eq!(count(f), 1);
            let loot = f.take_drop(slot, true).unwrap();
            map.drops.push(Drop { loot, at: [0.; 3], embedded: None });
            move_drop(f, &mut map, 0, Some(slot), 1).unwrap();
            town_storage::withdraw(&mut map, 1, 3, f, (berries, 1, 0), false, None).unwrap();
            assert_eq!(count(f), 2);
            assert!(map.drops.is_empty());
            interact(&mut y, &mut map, 0, slot, items::Use::Eat, |_, _| true).unwrap();
            assert_eq!(count(&y.f[0]), 1);
            let person = map.objects[0].person.as_ref().unwrap();
            assert_eq!(serde_json::to_value(person).unwrap()["hunger"].as_f64(), Some(40.));
        }
    }

    #[test]
    fn process_fat_shell_and_feathers() {
        for (input,output,stick) in [(FAT,TORCH,true),(SHELL,CUP,false),(FEATHERS,ARROWS,true)] {
            let (mut m,mut y)=setup();
            y.f[0].wear(31);
            y.f[0].put_in(0,item(input,0)).unwrap();
            let slot=show(&mut y,0,input);
            let menu=items::Menu{item:input,slot,pos:Vec2::ZERO};
            let action=menu.action(2).unwrap();
            let arrows=y.f[0].arrows;
            if stick {
                assert!(interact(&mut y,&mut m,0,slot,action,|_,_|true).is_err());
                y.f[0].put_in(0,item(STICK,0)).unwrap();
            }
            interact(&mut y,&mut m,0,slot,action,|_,_|true).unwrap();
            let rows=y.f[0].contents(0);
            assert!(!rows.iter().any(|(_,l)|matches!(l.item,STICK) || l.item==input));
            if output==ARROWS {assert_eq!(y.f[0].arrows,arrows+3)}
            else {assert!(rows.iter().any(|(_,l)|l.item==output))}
        }
    }

    #[test]
    fn torch_recipe_straps_and_loaded_pack_roundtrip() {
        let (mut m,mut y)=setup();
        y.f[0].put_in(1,item(STICK,0)).unwrap();
        let slot=show(&mut y,1,STICK);
        assert!(interact(&mut y,&mut m,0,slot,items::Use::MakeTorch,|_,_|true).is_err());
        y.f[0].put_in(1,item(CLOTH,0)).unwrap();
        interact(&mut y,&mut m,0,slot,items::Use::MakeTorch,|_,_|true).unwrap();
        let torch=show(&mut y,1,TORCH);
        interact(&mut y,&mut m,0,torch,items::Use::Mount,|_,_|true).unwrap();
        let f=&mut y.f[0];
        assert_eq!(f.grid_len(0),5);
        assert!(f.put_at(0,Some(carry::MOUNT+1),item(LOG,0)).is_none());
        f.put_at(0,Some(carry::MOUNT+1),item(CUP,2)).unwrap();
        f.put_in(0,item(CASE,0)).unwrap();
        assert!(f.arrange(0,0,carry::MOUNT).is_none());
        let saved=serde_json::to_vec(&f.take_slot(26).unwrap()).unwrap();
        f.receive_loot(serde_json::from_slice(&saved).unwrap(),None).unwrap();
        assert_eq!(f.pack.as_ref().unwrap().mounts(),[Some(TORCH),Some(CUP),None,None,None,None]);
        f.arrange(0,carry::MOUNT,1).unwrap();
        assert_eq!(f.pull(0,1,false).unwrap().item,TORCH);
        assert_eq!(f.pull(0,carry::MOUNT+1,false).unwrap().wear,2);
        assert_eq!(f.pack.as_ref().unwrap().mounts(),[None;6]);
    }
    #[test]
    fn explicit_container_drops_keep_the_requested_cell() {
        let (_, mut y) = setup();
        let f = &mut y.f[0];
        f.bag[..20].fill(None);
        f.put_at(1, Some(3), item(CUP, 2)).unwrap();
        assert!(f.put_at(1, Some(3), item(CLOTH, 0)).is_none());
        assert_eq!(f.contents(1).len(), 1);
        let cup = f.pull(1, 3, false).unwrap();
        f.receive_at(cup, Some(17)).unwrap();
        assert_eq!(f.bag[17], Some(CUP));
        assert_eq!(f.wear_at(17), 2);
        assert!(f.receive_at(item(CLOTH, 0), Some(17)).is_none());
        f.put_at(0, Some(0), item(CASE, 0)).unwrap();
        f.put_at(22, Some(2), item(RING, 0)).unwrap();
        assert_eq!(f.contents(22)[0].0, 2);
        assert!(f.put_at(22, Some(2), item(RING, 0)).is_none());
        let saved = serde_json::to_vec(&f.pack).unwrap();
        f.pack = serde_json::from_slice(&saved).unwrap();
        assert_eq!(f.contents(22)[0].0, 2);
        f.arrange(22, 2, 1).unwrap();
        assert_eq!(f.pull(22, 1, false).unwrap().item, RING);
        assert!(f.contents(22).is_empty());
    }
    #[test]
    fn nested_case_moves_intact_and_only_accepts_rings() {
        let (_, mut y) = setup();
        let f = &mut y.f[0];
        let start = f.weight();
        f.put_in(0, item(CASE, 0)).unwrap();
        assert!(f.put_in(22, item(CUP, 2)).is_none());
        assert!(f.put_in(22, item(CASE, 0)).is_none());
        for _ in 0..3 {
            f.put_in(22, item(RING, 0)).unwrap();
        }
        assert!(f.put_in(22, item(RING, 0)).is_none());
        let l = f.pull(0, 0, false).unwrap();
        f.put_in(1, l).unwrap();
        assert_eq!(f.weight(), start);
        assert_eq!(f.contents(22 + carry::STRIDE).len(), 3);
        assert_eq!(f.contents(22).len(), 0);
        let waist = f.take_slot(27).unwrap();
        let saved = serde_json::to_vec(&waist).unwrap();
        f.receive_loot(serde_json::from_slice(&saved).unwrap(), None)
            .unwrap();
        assert_eq!(f.pull(22 + carry::STRIDE, 2, true).unwrap().item, RING);
        assert_eq!(f.contents(22 + carry::STRIDE).len(), 2);
        assert!(f.put_in(1, item(LOG, 0)).is_none());
    }
    #[test]
    fn cup_volume_and_repair_are_atomic_across_bags() {
        let (mut m, mut y) = setup();
        y.f[0].put_in(1, item(CUP, 0)).unwrap();
        let cup = show(&mut y, 1, CUP);
        assert!(interact(&mut y, &mut m, 0, cup, items::Use::Fill, |_, _| true).is_err());
        m.objects.push(town::Object::at("Well", 0, 0, 0));
        interact(&mut y, &mut m, 0, cup, items::Use::Fill, |_, _| true).unwrap();
        let cup = show(&mut y, 1, CUP);
        interact(&mut y, &mut m, 0, cup, items::Use::Drink, |_, _| true).unwrap();
        y.f[0].put_in(0, item(CUP, 2)).unwrap();
        let cup = show(&mut y, 1, CUP);
        interact(&mut y, &mut m, 0, cup, items::Use::Pour, |_, _| true).unwrap();
        assert_eq!(y.f[0].contents(0)[0].1.wear, 3);
        assert_eq!(y.f[0].contents(1)[0].1.wear, 1);
        y.f[0].put_in(0, item(6, 1)).unwrap();
        let slot = show(&mut y, 0, 6);
        assert!(interact(&mut y, &mut m, 0, slot, items::Use::Repair, |_, _| true).is_err());
        y.f[0].put_in(1, item(CLOTH, 0)).unwrap();
        interact(&mut y, &mut m, 0, slot, items::Use::Repair, |_, _| true).unwrap();
        assert_eq!(y.f[0].contents(0)[1].1.wear, 2);
        assert_eq!(y.f[0].contents(1).len(), 1);
    }
    #[test]
    fn nearby_recipe_rechecks_visibility_and_full_output() {
        let (mut m, mut y) = setup();
        y.f[0].bag[..8].fill(Some(0));
        y.f[0].bag[8..20].fill(None);
        y.f[0].put_in(1, item(BONE, 0)).unwrap();
        m.drops.push(Drop {
            loot: item(STICK, 0),
            at: [1., 0., 0.],
            embedded: None,
        });
        refresh_loot(&mut y, &m, 0);
        let slot = crate::inventory::LOOT_START + y.nearby.iter().position(|r| r.item == STICK).unwrap();
        assert!(interact(&mut y, &mut m, 0, slot, items::Use::Craft, |_, _| true).is_err());
        y.f[0].bag[7] = None;
        assert!(interact(&mut y, &mut m, 0, slot, items::Use::Craft, |_, _| false).is_err());
        assert_eq!(m.drops.len(), 1);
        assert_eq!(y.f[0].contents(1).len(), 1);
        let ammo = y.f[0].arrows;
        interact(&mut y, &mut m, 0, slot, items::Use::Craft, |_, _| true).unwrap();
        assert_eq!(y.f[0].arrows, ammo + 3);
        assert!(m.drops.is_empty());
        assert!(y.f[0].contents(1).is_empty());
    }
    #[test]
    fn meals_cool_and_age_in_saved_bags_and_stores() {
        let (mut m, mut y) = setup();
        m.objects.push(town::Object::at("Stove", 0, 0, 0));
        y.f[0].put_in(0, item(RATION, 0)).unwrap();
        let slot = show(&mut y, 0, RATION);
        interact(&mut y, &mut m, 0, slot, items::Use::Heat, |_, _| true).unwrap();
        assert_eq!(y.f[0].contents(0)[0].1.wear, 3);
        m.objects[0]
            .person
            .as_mut()
            .unwrap()
            .equipment
            .sync(&y.f[0]);
        let mut chest = town::Object::at("Chest", 1, 0, 0);
        town_storage::seed_room("Bedroom", &mut chest);
        town_storage::seed_room("Bedroom", &mut chest);
        m.objects.push(chest);
        assert_eq!(town_storage::contents(&m, 2).len(), 2);
        let mut m: town::Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        for (day, expected) in [(false, 0), (true, 1), (true, 2), (true, 2)] {
            town_storage::age_supplies(&mut m, day);
            assert_eq!(
                town_health::fighter(&m.objects[0]).contents(0)[0].1.wear,
                expected
            );
        }
    }
    #[test]
    fn packed_ammo_and_bandages_are_consumed_once() {
        let (mut m, mut y) = setup();
        let f = &mut y.f[0];
        f.arrows = 0;
        f.bandages = 0;
        for v in &mut f.bag {
            if matches!(*v, Some(4 | 5)) {
                *v = None
            }
        }
        f.bag[25] = Some(1);
        f.weapon = 1;
        f.put_in(0, item(ARROWS, 0)).unwrap();
        f.put_in(1, item(4, 0)).unwrap();
        let slot = show(&mut y, 1, 4);
        interact(&mut y, &mut m, 0, slot, items::Use::Treat, |_, _| true).unwrap();
        assert!(y.health_tab && y.auto_dress);
        assert_eq!(y.f[0].packed_count(4), 1);
        assert!(y.f[0].carried(&[4]).is_some());
        assert_eq!(y.f[0].packed_count(4), 0);
        let mut gear = Equipment::capture(&y.f[0], 0);
        assert_eq!(gear.ammo(), 1);
        assert!(gear.shoot());
        assert_eq!(gear.ammo(), 0);
        assert!(!gear.shoot());
    }
    #[test]
    fn old_empty_bags_sort_once_and_protect_hotbar() {
        let (_, mut y) = setup();
        let f = &mut y.f[0];
        f.bag[..20].fill(None);
        f.wood = [0; 3];
        f.town_pockets=false; // construct an overweight pre-limit save
        f.store(LOG, 15, Some(0), 0).unwrap();
        f.store(BONE, 15, Some(6), 0).unwrap();
        f.store(ROCK, 1, Some(7), 0).unwrap();
        f.store(MEAT, 5, Some(10), 1).unwrap();
        let mut old = serde_json::to_value(Equipment::capture(f, 0)).unwrap();
        old.as_object_mut().unwrap().remove("organized");
        let mut eq: Equipment = serde_json::from_value(old).unwrap();
        eq.organize_legacy();
        eq.apply(f);
        assert_eq!(f.bag[0], Some(LOG));
        assert_eq!(f.wood[0], 15);
        assert_eq!(f.contents(0)[0].1.qty, 15);
        assert_eq!(f.contents(0)[1].1.wear, 1);
        assert_eq!(f.contents(1)[0].1.item, ROCK);
        assert_eq!(f.bones, 0);
        assert_eq!(f.rocks, 0);
        assert_eq!(f.food[1], 0);
        assert!(f.store(RING,1,None,0).is_none());
        assert_eq!(f.take_drop(0,true).unwrap().qty,1);
        assert_eq!(f.take_slot(0).unwrap().qty,14);
        for id in 0..2 {
            for (k, l) in f.contents(id) {
                f.pull(id, k, false).unwrap();
                f.receive_loot(l, None).unwrap();
            }
        }
        eq.sync(f);
        eq.organize_legacy();
        eq.apply(f);
        assert_eq!(f.rocks, 1);
        assert_eq!(f.bones, 15);
    }
    #[test]
    fn container_grid_and_world_rows_are_independent() {
        let (mut m, mut y) = setup();
        m.drops.push(Drop {
            loot: item(APPLE, 1),
            at: [1., 0., 0.],
            embedded: None,
        });
        refresh_loot(&mut y, &m, 0);
        let old = y.nearby.clone();
        let row = old.iter().position(|n| n.item == APPLE).unwrap();
        y.f[0].put_in(0, item(CASE, 2)).unwrap();
        y.f[0].put_in(1, item(CUP, 3)).unwrap();
        for (id, expected) in [(0, CASE), (1, CUP), (22, RING)] {
            y.select_container(id);
            assert_eq!(y.slot_item(GRID), Some(expected));
            assert_eq!(y.slot_item(crate::inventory::LOOT_START + row), Some(APPLE));
            assert!(old == y.nearby);
        }
        assert!(collect_into(&mut y, &mut m, 0, row, 22, true, |_, _| true).is_none());
        assert_eq!(m.drops.len(), 1);
        y.select_container(1);
        collect_into(&mut y, &mut m, 0, row, 1, true, |_, _| true).unwrap();
        assert_eq!(y.slot_item(GRID + 1), Some(APPLE));
        assert!(m.drops.is_empty());
        interact(&mut y, &mut m, 0, GRID, items::Use::Drink, |_, _| true).unwrap();
        assert_eq!(y.bag_entry(GRID).unwrap().wear, 2);
        claim_loot(&mut y, &mut m, 0, GRID + 1 - crate::inventory::LOOT_START, None, false).unwrap();
        assert_eq!(y.f[0].food[2], 1);
        assert!(old == y.nearby);
        y.select_container(carry::POCKETS);
        assert!(y.open_bag.is_none());
    }
    #[test]
    fn decay_spills_remaining_equipment_once() {
        let (mut m, _) = setup();
        let o = &mut m.objects[0];
        let p = o.person.as_mut().unwrap();
        p.equipment.outfit(1);
        p.supplies.bones = 9;
        let bone = town_health::Bone {
            key: town_health::key(o),
            part: 0,
        };
        town_health::melee_hit(o, bone, Vec3::ZERO, 10.);
        o.injuries.as_mut().unwrap().hp = 0;
        assert!(town_harvest::advance(&mut m, 2. * crate::town_colony::DAY_SECONDS + 1.).contains(&0));
        assert_eq!(m.drops.iter().filter(|d| d.loot.item == WAIST).count(), 1);
        assert!(
            m.drops
                .iter()
                .any(|d| d.loot.item == BONE && d.loot.qty == 9)
        );
        let p = m
            .drops
            .iter()
            .find(|d| d.loot.item == BACKPACK)
            .unwrap()
            .loot
            .pack.as_ref()
            .unwrap();
        assert!(p.rows().any(|(_, l)| l.item == APPLE && l.qty == 2));
        let n = m.drops.len();
        spill_body(&mut m, 0);
        assert_eq!(m.drops.len(), n);
    }
}
