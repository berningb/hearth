use crate::{Fighter, inventory::*};
use serde::{Deserialize, Serialize};
pub const POCKET_KG:f32=16.;
pub const LIMIT: f32 = 24.;
const CAPACITY: f32 = 18.;
// A packed bag keeps its own contents and sockets. Limit nesting to one layer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Bundle {
    #[serde(default, skip_serializing_if="Option::is_none")]
    fish: Option<crate::town_fish::FishStats>,
    item: usize,
    qty: u16,
    wear: u8,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pack: Option<Box<Pack>>,
}
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from="SavedPack")]
pub struct Pack { cells: Vec<Option<Bundle>>, model: usize }
#[derive(Deserialize)]
#[serde(untagged)]
enum SavedPack {
    Legacy(Vec<Option<Bundle>>),
    Current { cells: Vec<Option<Bundle>>, model: usize },
}
impl From<SavedPack> for Pack {
    fn from(saved: SavedPack) -> Self {
        match saved {
            SavedPack::Legacy(cells) => Self { cells, model: 0 },
            SavedPack::Current { cells, model } => Self { cells, model },
        }
    }
}
impl Pack {
    pub fn new(kind:usize)->Self { Self{model:if kind==WAIST {0}else{kind},cells:vec![]} }
    pub fn kind(&self)->usize { match self.model { SCOUT..=PORTER=>self.model,_=>BACKPACK } }
    pub(crate) fn limit(&self,id:usize)->f32 {
        match self.kind() { SCOUT=>7.,TRAIL=>12.,RANGER=>18.,PORTER=>25.,_=>limit(id) }
    }
}
pub fn bag_slot(item:usize)->usize { if matches!(item,SCOUT..=PORTER){BACKPACK}else{item} }
impl Loot {
    fn storable(&self)->bool {
        if matches!(bag_slot(self.item),BACKPACK|WAIST) {
            self.qty==1 && self.pack.as_ref().is_some_and(|p|p.cells.iter().flatten().all(|b|b.pack.is_none()))
        } else {self.pack.is_none()}
    }
}
pub fn starter() -> Option<Pack> {
    Some(Pack::default())
}

pub(crate) fn mass(item: usize, qty: u16) -> f32 {
    let unit = match item {
        0 => 2.,
        1 => 1.,
        4 => 0.2,
        5 => 0.05,
        6 => 1.5,
        7 => 4.,
        8 => 2.,
        9 => 1.,
        10 => 0.5,
        95 => 1.2,
        96 => 0.6,
        SWORD => 1.4, KNIFE => 0.35, SPEAR => 1.8,
        RATION => 0.4,
        LOG => 7.,
        PLANK => 3.,
        STICK => 0.25,
        BONE => 0.3,
        GRAIN => 1.,
        MEAT => 1.5,
        APPLE => 0.2,
        BERRIES..=BLACKBERRIES => 0.15,
        FLOUR => 0.65,
        BREAD => 0.45,
        COOKED_MEAT => 0.35,
        COTTON => 0.12,
        EGG => 0.06,
        BIRD_NEST => 0.24,
        LEAF => 0.005,
        WHEAT_SEED..=APPLE_SEED => 0.014,
        ACORN | PINECONE => 0.045,
        HERB_SEED => 0.014,
        HERB => 0.006,
        MEDICINE => 0.08,
        MEDKIT => 0.35,
        PEG_LEG | WOOD_LEG => 0.8,
        HOOK => 0.2,
        WOOD_ARM => 0.7,
        PROSTHETIC => 1.1,
        BONE_DUST => 0.15,
        STRING => 0.06,
        ROCK => 0.8,
        BACKPACK => 1.,
        SCOUT=>0.45, TRAIL=>0.85, RANGER=>1.4, PORTER=>2.2, BEDROLL=>1.2, CANTEEN=>0.3,
        WAIST => 0.35,
        CASE => 0.3,
        TORCH => 0.45,
        TURKEY => 6.,
        HORSE => 17.,
        WOLF => 10.,
        BEAR => 22.,
        DEER => 13.,
        CHICKEN => 3.2,
        HARE => 5.5,
        FROG | FISH => 1.5,
        PERCH | KOI => 3.5,
        TURTLE => 4.,
        HIDE | LEATHER => 0.7,
        SADDLE => 3.,
        FAT => 0.3,
        FEATHERS => 0.1,
        SHELL => 0.8,
        STAFF => 1.6,
        ROD => 0.45,
        BAIT => 0.025,
        RING => 0.025,
        CLOTH => 0.15,
        CUP => 0.2,
        _ => 1.,
    };
    let unit = crate::items::PICKUP_KEYS
        .get(item)
        .map_or(unit, |key| crate::templates::number(key, "mass_kg", unit));
    unit * qty as f32
}
// States 0..=3 preserve the old contiguous ring counts in saved cases.
// Remaining states encode non-contiguous occupancy of the three cells.
const CASE_CELLS: [u8; 8] = [0, 1, 3, 7, 2, 4, 5, 6];
fn cells(state: u8) -> u8 {
    CASE_CELLS.get(state as usize).copied().unwrap_or(0)
}
fn case_state(mask: u8) -> Option<u8> {
    CASE_CELLS.iter().position(|&m| m == mask).map(|v| v as u8)
}
pub fn ring_count(state: u8) -> u32 {
    cells(state).count_ones()
}
pub fn valid_state(item: Option<usize>, state: u8) -> bool {
    if item.and_then(crate::items::armor_slot).is_some(){return state<=3 || state<=203 && state&3!=0;}
    matches!(item, Some(TURKEY | WOLF | BEAR | DEER..=TURTLE)) || (item == Some(COOKED_MEAT) && state <= crate::items::MEAT_LIFETIME) || (item.is_some_and(crate::items::tool) && crate::items::condition(state).0>0) || state <= 3 || (item == Some(CASE) && state < 8)
}
fn extra(item: usize, wear: u8) -> f32 {
    match item {
        CUP | CANTEEN => 0.1 * wear as f32,
        CASE => 0.025 * ring_count(wear) as f32,
        _ => 0.,
    }
}
impl Loot {
    pub fn mass(&self) -> f32 {
        self.fish.map_or_else(|| mass(self.item, self.qty), |s| s.weight_g as f32 / 1000.)
            + extra(self.item, self.wear)
            + self.pack.as_ref().map_or(0., |p| p.weight())
    }
}
impl Pack {
    pub(crate) fn take_sip(&mut self) -> bool {
        let Some(vessel) = self.cells.iter_mut().flatten()
            .find(|b| matches!(b.item, CUP | CANTEEN) && b.wear > 0)
        else { return false; };
        vessel.wear -= 1;
        true
    }

    pub fn weight(&self) -> f32 {
        self.cells
            .iter()
            .flatten()
            .map(|b| f64::from(b.fish.map_or_else(||mass(b.item, b.qty), |s|s.weight_g as f32 / 1000.) + extra(b.item, b.wear) + b.pack.as_ref().map_or(0.,|p|p.weight())))
            .sum::<f64>() as f32
    }
    pub fn rows(&self) -> impl Iterator<Item = (usize, Loot)> + '_ {
        (0..self.cells.len()).filter_map(|i| Some((i, self.entry(i)?)))
    }
    pub fn entry(&self, i: usize) -> Option<Loot> {
        let b = self.cells.get(i)?.as_ref()?;
        Some(Loot {
            fish: b.fish,
            item: b.item,
            qty: b.qty,
            wear: b.wear,
            origin: i,
            pack: b.pack.as_deref().cloned(),
        })
    }
    pub fn withdraw(
        &mut self,
        f: &mut Fighter,
        i: usize,
        l: Loot,
        dst: Option<usize>,
    ) -> Option<usize> {
        let b = self.cells.get_mut(i)?.as_mut()?;
        if l.fish != b.fish || l.pack.as_ref()!=b.pack.as_deref() || l.item != b.item || l.wear != b.wear || l.qty == 0 {
            return None;
        }
        let remaining = b.qty.checked_sub(l.qty)?;
        let slot = f.receive_loot(l, dst)?;
        b.qty = remaining;
        if remaining == 0 {
            self.cells[i] = None
        }
        Some(slot)
    }
    pub(crate) fn insert(&mut self, l: Loot) -> Option<()> {
        if !l.storable() || self.weight() + l.mass() > self.limit(0) + EPS {
            return None;
        }
        if crate::items::CATALOG[l.item].stack
            && let Some(b) = self
                .cells
                .iter_mut()
                .take(MOUNT)
                .flatten()
                .find(|b| b.item == l.item && b.wear == l.wear)
        {
            b.qty = b.qty.checked_add(l.qty)?;
        } else {
            let entry = Some(Bundle {
            fish: l.fish,
                item: l.item,
                qty: l.qty,
                wear: l.wear, pack:l.pack.map(Box::new),
            });
            if let Some(empty) = self.cells.iter_mut().take(MOUNT).find(|v| v.is_none()) {
                *empty = entry;
            } else {
                if self.cells.len() >= MOUNT { return None; }
                self.cells.push(entry);
            }
        }
        Some(())
    }
}
impl Fighter {
    // One payload per bag type. A pocket item marks it as carried instead of worn.
    pub fn wearing_bag(&self, item: usize) -> bool {
        let item=if item==BACKPACK {self.bag_icon(0)}else{item};
        let present = match bag_slot(item) {
            BACKPACK => self.pack.as_ref().is_some_and(|p|p.kind()==item),
            WAIST => self.waist.is_some(),
            _ => false,
        };
        present && !self.bag.contains(&Some(item))
    }
    pub fn receive_loot(&mut self, l: Loot, dst: Option<usize>) -> Option<usize> {
        if matches!(bag_slot(l.item), BACKPACK | WAIST) {
            if dst.is_some_and(|i| is_pocket(i) && !self.free_pocket(i)) { return None; }
            let place = if l.item != WAIST {
                &mut self.pack
            } else {
                &mut self.waist
            };
            if place.is_some() || l.qty != 1 {
                return None;
            }
            let mut payload = l.pack?; payload.model=if l.item==WAIST || l.item==BACKPACK {0}else{l.item};
            if let Some(i) = dst.filter(|&i| is_pocket(i)) {
                if self.bag[i].is_some() {
                    return None;
                }
                *place = Some(payload);
                self.bag[i] = Some(l.item);
                self.pack_wear[i] = 0;
                return Some(i);
            }
            *place = Some(payload);
            return Some(if l.item != WAIST { 26 } else { 27 });
        }
        if l.fish.is_some() {
            if !self.fits_pockets(&l) { return None; }
            return self.store_catch(l, dst);
        }
        self.store(l.item, l.qty, dst, l.wear)
    }
    pub fn pack_item(&mut self, src: usize, one: bool) -> Option<()> {
        let mut next = self.clone();
        let loot = next.take_drop(src, one)?;
        next.pack.as_mut()?.insert(loot)?;
        *self = next;
        Some(())
    }
    pub fn unpack_item(&mut self, i: usize, l: Loot, dst: Option<usize>) -> Option<usize> {
        let mut p = self.pack.clone()?;
        let slot = p.withdraw(self, i, l, dst)?;
        self.pack = Some(p);
        Some(slot)
    }
    pub fn pocket_weight(&self) -> f32 {
        let mut copy=self.clone();
        (0..self.bag.len()).filter(|&i| is_pocket(i) || i==HAND)
            .filter_map(|i| copy.take_slot(i)).map(|l|f64::from(l.mass())).sum::<f64>() as f32
    }
    pub fn pocket_room(&self,item:usize)->u16 {
        if !self.town_pockets {return u16::MAX}
        ((POCKET_KG+EPS-self.pocket_weight())/mass(item,1)).floor() as u16
    }
    pub fn fits_pockets(&self,l:&Loot)->bool {
        !self.town_pockets || self.pocket_weight()+l.mass()<=POCKET_KG+EPS
    }
    pub fn weight(&self) -> f32 {
        let mut copy = self.clone();
        (0..self.bag.len()).filter(|&i| !matches!(i,26|27))
            .filter_map(|i| copy.take_slot(i))
            .map(|l| l.mass())
            .sum::<f32>()
            + copy.pack.map_or(0., |p| mass(p.kind(),1))
            + copy.waist.map_or(0., |_| 0.35)
    }
    pub fn carry_speed(&self) -> f32 {
        let total = LIMIT / self.weight().max(LIMIT);
        let pockets = if self.town_pockets {
            POCKET_KG / self.pocket_weight().max(POCKET_KG)
        } else { 1. };
        total.min(pockets).max(0.35)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn single(item: usize) -> Loot {
        Loot {
            fish: None,
            item,
            qty: 1,
            origin: 0,
            wear: 0,
            pack: None,
        }
    }

    #[test]
    fn bags_grow_to_weight_limit_and_preserve_sparse_saves() {
        let mut f = Fighter::new(-1.);
        for (id, count) in [(0, 720), (1, 200)] {
            let slot = if id == 0 { &mut f.pack } else { &mut f.waist };
            *slot =
                Some(serde_json::from_str("[null,null,null,null,null,null,null,null]").unwrap());
            for _ in 0..count {
                f.put_in(id, single(RING)).unwrap();
            }
            assert_eq!(f.pocket(id).unwrap().weight(), limit(id));
            assert_eq!(f.contents(id).len(), count);
            assert!(f.put_in(id, single(RING)).is_none());
            f.pull(id, 19, false).unwrap();
            let saved = serde_json::to_vec(f.pocket(id).unwrap()).unwrap();
            let p: Pack = serde_json::from_slice(&saved).unwrap();
            assert!(p.entry(19).is_none());
            assert_eq!(p.entry(count - 1).unwrap().item, RING);
            f.put_in(id, single(RING)).unwrap();
            assert_eq!(f.contents(id).len(), count);
        }
    }

    #[test]
    fn inner_bag_limit_sockets_and_ancestor_mass_survive_reload() {
        let mut f=Fighter::new(-1.);
        f.waist=starter();
        f.put_at(1,Some(3),Loot{pack:Some(Pack::new(SCOUT)),..single(SCOUT)}).unwrap();
        let id=child_id(1,3,SCOUT).unwrap();
        assert!(f.put_at(id,Some(MOUNT),single(TORCH)).is_none());
        f.put_at(id,Some(MOUNT),single(CANTEEN)).unwrap();
        f.put_in(id,Loot{qty:4,..single(GRAIN)}).unwrap();
        assert!(f.put_in(id,single(GRAIN)).is_none());
        assert!(f.put_in(id,Loot{pack:starter(),..single(WAIST)}).is_none());
        f.waist=serde_json::from_slice(&serde_json::to_vec(&f.waist).unwrap()).unwrap();
        assert_eq!(f.pull(id,0,false).unwrap().qty,4);
        assert_eq!(f.pull(id,MOUNT,false).unwrap().item,CANTEEN);
        f.pack=Some(Pack::new(PORTER));
        f.put_in(0,Loot{pack:starter(),..single(WAIST)}).unwrap();
        let belt=child_id(0,0,WAIST).unwrap();
        assert!(f.put_in(belt,single(LOG)).is_none());
        assert!(f.put_at(belt,Some(MOUNT),single(CUP)).is_none());
        f.put_in(belt,single(CUP)).unwrap();
        assert_eq!(f.bag_name(belt),"Waist pack");
    }
    #[test]
    fn late_boxes_keep_their_parent_and_respect_its_weight() {
        let mut f = Fighter::new(-1.);
        f.pack = starter();
        f.waist = starter();
        for id in 0..2 {
            f.put_at(id, Some(101), single(CASE)).unwrap();
        }
        let waist_case = 22 + STRIDE + 101;
        f.put_in(waist_case, single(RING)).unwrap();
        assert!(f.contents(22 + 101).is_empty());
        assert_eq!(f.contents(waist_case).len(), 1);
        for _ in 0..187 {
            f.put_in(1, single(RING)).unwrap();
        }
        assert!(f.put_in(waist_case, single(RING)).is_none());
    }

    #[test]
    fn loaded_pack_survives_drop_and_reload_without_nesting() {
        let mut f = Fighter::new(-1.);
        f.pack = starter();
        let slot = f.store(LOG, 3, None, 0).unwrap();
        let before = f.weight();
        assert!(f.carry_speed() < 1.);
        assert!(f.pack_item(slot, false).is_none());
        assert_eq!(f.wood[0], 3);
        f.pack_item(slot, true).unwrap();
        f.pack_item(slot, true).unwrap();
        assert_eq!(f.wood[0], 1);
        assert!((f.weight() - before + 14.).abs() < 0.001);
        assert!(f.pack_item(26, false).is_none());
        let bag = f.take_slot(26).unwrap();
        let bag: Loot = serde_json::from_slice(&serde_json::to_vec(&bag).unwrap()).unwrap();
        assert_eq!(bag.mass(), 15.);
        assert_eq!(f.receive_loot(bag.clone(), None), Some(26));
        assert_eq!(f.receive_loot(bag, None), None);
        let (k, l) = f.pack.as_ref().unwrap().rows().next().unwrap();
        f.unpack_item(k, l.clone(), None).unwrap();
        assert_eq!(f.wood[0], 3);
        assert_eq!(f.pack.as_ref().unwrap().weight(), 0.);
        assert!(f.unpack_item(k, l, None).is_none());
    }
}

// The lightest item is a 25 g ring. These bounds separate address ranges,
// including nested boxes and corpse loot, even with individually split rings.
// Keep the original 720 cargo addresses stable in saved packs.
pub const MOUNT: usize = 720;
pub const STRIDE: usize = MOUNT + 6;
pub const FLEX:&str="Flex";
pub fn sockets(kind:usize)->&'static [&'static str] {
    match kind {
        SCOUT=>&["Water"],
        TRAIL=>&["Light",FLEX],
        RANGER=>&["Light","Water","Roll",FLEX],
        PORTER=>&["Light","Water","Roll",FLEX,"Cloth","Food"],
        _=>&[FLEX,FLEX],
    }
}
impl Pack {
    pub fn accepts(&self,id:usize,cell:usize,item:usize,qty:u16)->bool {
        if cell<capacity(id) {return true}
        if bag_type(id)!=0 || cell<MOUNT || qty!=1 {return false}
        match sockets(self.kind()).get(cell-MOUNT).copied() {
            Some("Water")=>matches!(item,CUP|CANTEEN),
            Some("Light")=>item==TORCH,
            Some("Roll")=>item==BEDROLL,
            Some("Food")=>matches!(item, APPLE | BERRIES..=BLACKBERRIES | BREAD | EGG | COOKED_MEAT),
            Some("Cloth")=>item==CLOTH,
            Some(FLEX)=>matches!(item,TORCH|CUP|CLOTH|APPLE|BERRIES..=BLACKBERRIES|ROCK|CANTEEN),
            _=>false
        }
    }
    pub fn mounts(&self) -> [Option<usize>; 6] {
        std::array::from_fn(|i|self.entry(MOUNT+i).map(|l|l.item))
    }
}
pub const CASE_BASE: usize = 22 + 2 * STRIDE;
pub const POCKETS: usize = CASE_BASE + LOOT_START;
pub const PAGE: usize = 20;
// Transient UI addresses above the pocket and jewelry-case ranges.
// Never serialize a path. The payload stays inside its parent cell.
pub fn child_id(parent:usize,cell:usize,item:usize)->Option<usize> {
    if parent>1 || cell>=capacity(parent) || !matches!(bag_slot(item),BACKPACK|WAIST) {return None}
    Some(POCKETS+1+2*(parent*STRIDE+cell)+usize::from(item==WAIST))
}
pub fn parent_cell(id:usize)->Option<(usize,usize)> {
    let addr=id.checked_sub(POCKETS+1)?/2;
    (addr<2*STRIDE).then_some((addr/STRIDE,addr%STRIDE))
}
pub fn bag_type(id:usize)->usize {
    if parent_cell(id).is_some() {(id-POCKETS-1)%2} else {id}
}
fn case_id(id:usize)->bool {id>=2 && parent_cell(id).is_none()}
const EPS: f32 = 0.0001;
fn limit(id: usize) -> f32 {
    if bag_type(id) == 0 { CAPACITY } else { 5. }
}
pub fn capacity(id: usize) -> usize {
    match bag_type(id) {
        0 => MOUNT,
        1 => 200,
        POCKETS => 20,
        _ => 3,
    }
}
pub fn name(id: usize) -> &'static str {
    match id {
        POCKETS => "Pockets",
        0 => "Backpack",
        1 => "Waist pack",
        _ => "Jewelry box",
    }
}
pub fn icon(id: usize) -> usize {
    match id {
        0 => BACKPACK,
        1 => WAIST,
        _ => CASE,
    }
}
impl Pack {
    pub fn age(&mut self, day: bool) {
        for b in self.cells.iter_mut().flatten() {
            crate::items::age(b.item, &mut b.wear, day);
            if let Some(p)=&mut b.pack {p.age(day)}
        }
    }
    pub fn remove(&mut self, k: usize, one: bool) -> Option<Loot> {
        let mut l = self.entry(k)?;
        if one && l.qty > 1 {
            self.cells[k].as_mut()?.qty -= 1;
            l.qty = 1;
        } else {
            self.cells[k] = None
        }
        Some(l)
    }
}
impl Fighter {
    // 0 and 1 are wearable bags. Other IDs address a case by its parent slot.
    pub fn bag_icon(&self,id:usize)->usize {
        if bag_type(id)==0 {self.pocket(id).map_or(BACKPACK,Pack::kind)} else {icon(bag_type(id))}
    }
    pub fn bag_name(&self,id:usize)->&'static str {
        if bag_type(id)==0 {crate::items::NAMES[self.bag_icon(id)]} else {name(bag_type(id))}
    }
    pub fn containers(&self) -> Vec<usize> {
        let mut ids = vec![POCKETS];
        if self.wearing_bag(BACKPACK) {
            ids.push(0)
        }
        if self.wearing_bag(WAIST) {
            ids.push(1)
        }
        for i in (0..self.bag.len()).filter(|&i| is_pocket(i)) {
            if self.bag[i] == Some(CASE) {
                ids.push(pocket_case(i))
            }
        }
        for (k, p) in [self.pack.as_ref(), self.waist.as_ref()]
            .into_iter()
            .enumerate()
        {
            if self.wearing_bag(icon(k))
                && let Some(p) = p
            {
                for (i, l) in p.rows() {
                    if l.item == CASE {
                        ids.push(22 + k * STRIDE + i)
                    }
                }
            }
        }
        ids
    }
    pub fn packed_count(&self, item: usize) -> u16 {
        [self.pack.as_ref(), self.waist.as_ref()]
            .iter()
            .flatten()
            .flat_map(|p| p.rows())
            .filter(|(_, l)| l.item == item)
            .fold(0u16, |n, (_, l)| n.saturating_add(l.qty))
    }
    pub fn carried(&mut self, ids: &[usize]) -> Option<Loot> {
        if let Some(slot) = self.bag
            .iter()
            .position(|x| x.is_some_and(|id| ids.contains(&id)))
        {
            return self.take_drop(slot, true);
        }
        for k in 0..2 {
            if let Some((i, _)) = self
                .contents(k)
                .into_iter()
                .find(|(_, l)| ids.contains(&l.item))
            {
                return self.pull(k, i, true);
            }
        }
        None
    }
    pub fn pour(&mut self, source: &mut Loot) -> bool {
        let mut pour = |state: &mut u8, room:u8| {
            let n = source.wear.min(room).min(3u8.saturating_sub(*state));
            *state += n;
            source.wear -= n;
            n > 0
        };
        for i in (0..self.bag.len()).filter(|&i| is_pocket(i)) {
            if matches!(self.bag[i],Some(CUP|CANTEEN)) && pour(&mut self.pack_wear[i],3) {
                return true;
            }
        }
        for (id,p) in [&mut self.pack, &mut self.waist].into_iter().enumerate() {
            let Some(p)=p else {continue};
            let room=((p.limit(id)-p.weight()+EPS)*10.) as u8;
            for b in p.cells.iter_mut().flatten() {
                if matches!(b.item,CUP|CANTEEN) && pour(&mut b.wear,room) {
                    return true;
                }
            }
        }
        false
    }
    pub fn pocket(&self, id: usize) -> Option<&Pack> {
        match id {
            0 => self.pack.as_ref(),
            1 => self.waist.as_ref(),
            _ => {
                let (parent,k)=parent_cell(id)?;
                let b=self.pocket(parent)?.cells.get(k)?.as_ref()?;
                if child_id(parent,k,b.item)?!=id {return None}
                b.pack.as_deref()
            },
        }
    }
    pub fn pocket_mut(&mut self, id: usize) -> Option<&mut Pack> {
        match id {
            0 => self.pack.as_mut(),
            1 => self.waist.as_mut(),
            _ => {
                let (parent,k)=parent_cell(id)?;
                let b=self.pocket_mut(parent)?.cells.get_mut(k)?.as_mut()?;
                if child_id(parent,k,b.item)?!=id {return None}
                b.pack.as_deref_mut()
            },
        }
    }
    fn rings(&mut self, id: usize) -> Option<&mut u8> {
        match id {
            2..=21 if self.bag[id - 2] == Some(CASE) => Some(&mut self.pack_wear[id - 2]),
            CASE_BASE..POCKETS if self.bag.get(id-CASE_BASE)==Some(&Some(CASE)) => Some(&mut self.pack_wear[id-CASE_BASE]),
            22..CASE_BASE => {
                let b = self
                    .pocket_mut((id - 22) / STRIDE)?
                    .cells
                    .get_mut((id - 22) % STRIDE)?
                    .as_mut()?;
                (b.item == CASE).then_some(&mut b.wear)
            }
            _ => None,
        }
    }
    pub fn contents(&self, id: usize) -> Vec<(usize, Loot)> {
        if let Some(p) = self.pocket(id) {
            return p.rows().collect();
        }
        let mut copy = self.clone();
        let n = copy.rings(id).copied().unwrap_or(0);
        (0..3)
            .filter(|&k| cells(n) & (1 << k) != 0)
            .map(|k| {
                (
                    k,
                    Loot {
                        fish: None,
                        item: RING,
                        wear: 0,
                        origin: k,
                        qty: 1,
                        pack: None,
                    },
                )
            })
            .collect()
    }
    pub fn grid_len(&self, id: usize) -> usize {
        let Some(pack) = self.pocket(id) else {
            return capacity(id);
        };
        let used = pack
            .cells
            .iter()
            .take(MOUNT)
            .rposition(Option::is_some)
            .map_or(0, |i| i + 1);
        // Keep an empty row available for precise drops, including at page boundaries.
        (used + 1).next_multiple_of(5).min(capacity(id))
    }
    pub fn capacity_label(&self, id: usize) -> String {
        if id == POCKETS {
            return format!("{:.1}/{}kg", self.pocket_weight(),POCKET_KG);
        }
        if let Some(p) = self.pocket(id) {
            format!(
                "{:.1}/{} kg  |  U drop",
                p.weight().max(0.),
                p.limit(id)
            )
        } else {
            format!("{}/3 rings", self.contents(id).len())
        }
    }
    fn commit_pack(&mut self,id:usize,p:Pack)->Option<()> {
        let weight=p.weight();
        if weight>p.limit(id)+EPS {return None}
        if let Some((parent,_))=parent_cell(id) {
            let outer=self.pocket(parent)?;
            let delta=weight-self.pocket(id)?.weight();
            if outer.weight()+delta>outer.limit(parent)+EPS {return None}
        }
        *self.pocket_mut(id)?=p;
        Some(())
    }
    pub fn restore(&mut self, id: usize, k: usize, l: Loot) -> Option<()> {
        if case_id(id) {
            return self.put_at(id, Some(k), l);
        }
        if parent_cell(id).is_some() && l.pack.is_some() {return None}
        let mut p = self.pocket(id)?.clone();
        if !p.accepts(id,k,l.item,l.qty)
            || p.cells.get(k).is_some_and(Option::is_some)
            || !l.storable()
        {
            return None;
        }
        p.cells.resize(p.cells.len().max(k + 1), None);
        p.cells[k] = Some(Bundle {
            fish: l.fish,
            item: l.item,
            qty: l.qty,
            wear: l.wear, pack:l.pack.map(Box::new),
        });
        self.commit_pack(id,p)
    }
    pub fn arrange(&mut self, id: usize, from: usize, to: usize) -> Option<()> {
        if case_id(id) && (from >= capacity(id) || to >= capacity(id)) {
            return None;
        }
        if case_id(id) {
            let state = self.rings(id)?;
            let mask = cells(*state);
            if mask & (1 << from) == 0 {
                return None;
            }
            if mask & (1 << to) == 0 {
                *state = case_state(mask ^ (1 << from) ^ (1 << to))?;
            }
            return Some(());
        }
        let p = self.pocket_mut(id)?;
        let src = p.entry(from)?;
        if !p.accepts(id,to,src.item,src.qty) || p.entry(to).is_some_and(|dst| !p.accepts(id,from,dst.item,dst.qty)) {
            return None;
        }
        p.cells.resize(p.cells.len().max(to + 1), None);
        p.cells.swap(from, to);
        Some(())
    }
    pub fn put_at(&mut self, id: usize, k: Option<usize>, l: Loot) -> Option<()> {
        if case_id(id) {
            if l.item != RING || l.qty != 1 {
                return None;
            }
            if (22..CASE_BASE).contains(&id) {
                let parent = (id - 22) / STRIDE;
                if self.pocket(parent)?.weight() + l.mass() > self.pocket(parent)?.limit(parent) + EPS {
                    return None;
                }
            }
            if !(22..CASE_BASE).contains(&id) && !self.fits_pockets(&l) {return None;}
            let n = self.rings(id)?;
            let mask = cells(*n);
            let i = k.or_else(|| (0..3).find(|&i| mask & (1 << i) == 0))?;
            if i >= 3 || mask & (1 << i) != 0 {
                return None;
            }
            *n = case_state(mask | (1 << i))?;
            return Some(());
        }
        if parent_cell(id).is_some() && l.pack.is_some() {return None}
        let mut p = self.pocket(id)?.clone();
        if let Some(i) = k {
            if !p.accepts(id,i,l.item,l.qty) {
                return None;
            }
            let Some(b) = p.cells.get_mut(i).and_then(Option::as_mut) else {
                return self.restore(id, i, l);
            };
            if i >= MOUNT || b.item != l.item || b.wear != l.wear || !crate::items::CATALOG[l.item].stack {
                return None;
            }
            b.qty = b.qty.checked_add(l.qty)?;
        } else {
            p.insert(l)?;
        }
        self.commit_pack(id,p)
    }
    pub fn put_in(&mut self, id: usize, l: Loot) -> Option<()> {
        self.put_at(id, None, l)
    }
    pub fn pull(&mut self, id: usize, i: usize, one: bool) -> Option<Loot> {
        if !case_id(id) {
            return self.pocket_mut(id)?.remove(i, one);
        }
        let (_, l) = self.contents(id).into_iter().find(|&(k, _)| k == i)?;
        let state = self.rings(id)?;
        *state = case_state(cells(*state) & !(1 << i))?;
        Some(l)
    }
    pub fn stow_slot(&mut self, id: usize, slot: usize, one: bool) -> Option<()> {
        let mut next = self.clone();
        let l = next.take_drop(slot, one)?;
        next.put_in(id, l)?;
        *self = next;
        Some(())
    }
}
