use super::{Cell, Kind, Order};
use crate::{
    inventory,
    town::{Map, Object, home},
    town_harvest as harvest,
    town_pack::Drop,
    town_storage,
};
use bevy::prelude::*;

const OCHRE: usize = 3;
const FLOOR_OCHRE: usize = 2;
const BUILT: &[&str] = &[
    "Wall",
    "Open wall",
    "Floor",
    "Balcony",
    "Stairs",
    "Ladder",
    "Railing",
    "Fence",
    "Fence Gate",
    "Prison Bars",
    "Door",
    "Window",
    "Opening",
    "Casement",
    "Curtains",
    "Stakes",
    "Palisade",
    "Gate",
    "Bridge",
    "Bench",
    "Table",
    "Sofa",
    "Chair",
    "Bed",
    "Desk",
    "Counter",
    "Shelf",
    "Cabinet",
    "Closet",
    "Crate",
    "Chest",
    "Stove",
    "Grain Grinder",
    "Crafting Bench",
    "Spinner",
    "Tanning Rack",
    "Sawbench", "Butcher Table", "Bird feeder", "Scarecrow", "Seed basket",
    "Fireplace",
    "Firepit",
    "Lamp",
    "Lantern",
    "Vase",
    "Plant",
    "Rug",
    "Well",
    "Water Bucket",
    "Outhouse",
];

pub(crate) fn is_site_work(kind: Kind) -> bool {
    !matches!(kind, Kind::Chop | Kind::Gather | Kind::Harvest | Kind::Haul | Kind::Collect(_))
}

fn building(object: &Object) -> bool {
    home(object) || BUILT.contains(&object.kind.as_str())
}

pub(crate) fn anchor(m: &Map, object: &Object) -> Cell {
    m.frame(object)
        .transform_point(vec3(object.x as f32 + 0.5, 0., object.z as f32 + 0.5))
        .xz()
        .floor()
        .as_ivec2()
        .to_array()
}

fn ground_object(m: &Map, object: &Object) -> bool {
    object.level == 0
        && object.elevation == 0.
        && object.person.is_none()
        && !object.dead()
        && m.inside(IVec2::from_array(anchor(m, object)))
}

fn is_floor(object: &Object) -> bool {
    object.kind == "Floor" || home(object)
}

// Older Build shelves exposed static Workshop copies as well as native fixtures.
// Keep actors, loose items and live fauna out of the building removal path.
pub(crate) fn removable_prop(o: &Object) -> bool {
    if o.person.is_some() || o.hop.is_some() || o.dead() {
        return false;
    }
    BUILT.contains(&o.kind.as_str()) || matches!(o.kind.as_str(), "Bowl" | "Mug")
        || (o.kind.starts_with("Workshop/")
            && !crate::town_fauna::resident(&o.kind)
            && crate::town_species::for_placement(&o.kind).is_none()
            && crate::town_ui::categories::build_prop(&o.kind))
}

fn can_remove(m: &Map, index: usize) -> bool {
    let object = &m.objects[index];
    if object.kind == "Outhouse" && crate::town_colony::privy_busy(m, object.pos()) {
        return false;
    }
    if !home(object) && !removable_prop(object) {
        return false;
    }
    if m.objects
        .iter()
        .filter_map(|o| o.person.as_ref())
        .any(|person| {
            let local = m
                .frame(object)
                .compute_affine()
                .inverse()
                .transform_point3(person.position);
            object.contains(local.xz().floor().as_ivec2())
        })
    {
        return false;
    }
    // Removing a room automatically would orphan its attached fixtures or upper storeys.
    if home(object)
        && object.group != 0
        && m.objects
            .iter()
            .enumerate()
            .any(|(i, piece)| i != index && piece.group == object.group)
    {
        return false;
    }
    if home(object) || matches!(object.kind.as_str(), "Floor" | "Balcony" | "Bridge") {
        return !m.objects.iter().enumerate().any(|(i, piece)| {
            i != index && (piece.level > 0 || piece.elevation > 0.) && object.contains(piece.pos())
        });
    }
    true
}

fn object_matches(m: &Map, index: usize, kind: Kind) -> bool {
    let object = &m.objects[index];
    if let Kind::RemoveAccess { lower, upper, yaw, ladder } = kind {
        return crate::construction::terrain_access_piece(object)
            && object.mine_floor == Some(lower)
            && object.access_top == Some(upper)
            && object.yaw == yaw
            && (object.kind == "Ladder") == ladder;
    }
    if let Kind::RemoveBelow(h)=kind {
        return object.mine_floor==Some(h) && !m.objects.iter().filter_map(|o|o.person.as_ref())
            .any(|p|p.sleeping_bed()==Some(index));
    }
    if object.mine_floor.is_some() || !ground_object(m, object) {
        return false;
    }
    match kind {
        Kind::Mine => object.group == 0 && object.kind == "Rock",
        Kind::Deconstruct => can_remove(m, index),
        Kind::CutPlants => {
            object.group == 0
                && object.harvest.as_ref().is_none_or(|state| state.fall == 0.)
                && (harvest::tree(object)
                    || harvest::bush(&object.kind)
                    || matches!(object.kind.as_str(), "Grain" | "Cotton" | "Flowers" | "Sedge" | "Lily"))
        }
        Kind::PaintBuilding => building(object) && object.kind != "Floor" && object.color != OCHRE,
        Kind::PaintFloor => is_floor(object) && object.floor_finish != Some(FLOOR_OCHRE),
        Kind::RemovePaint => {
            building(object)
                && (object.color != 0
                    || object.floor_finish.is_some()
                    || !object.walls.is_empty()
                    || !object.roof_colors.is_empty())
        }
        _ => false,
    }
}

pub(crate) fn object_target(m: &Map, order: Order) -> Option<usize> {
    m.objects.iter().enumerate().find_map(|(i, object)| {
        (anchor(m, object) == order.at && object_matches(m, i, order.kind)).then_some(i)
    })
}

pub(crate) fn removal_order(m: &Map, index: usize) -> Result<Order, &'static str> {
    let object = &m.objects[index];
    let kind = match (object.mine_floor, object.access_top) {
        (Some(lower), Some(upper)) if crate::construction::access_piece(object) => {
            Kind::RemoveAccess { lower, upper, yaw: object.yaw, ladder: object.kind == "Ladder" }
        }
        _ => m.view_floor.map_or(Kind::Deconstruct, Kind::RemoveBelow),
    };
    let order = Order {
        at: anchor(m, object),
        kind,
    };
    if object.person.is_some() || !object_matches(m, index, order.kind) {
        return Err("This object cannot be deconstructed");
    }
    // Cell-based orders must resolve to the piece the player pointed at.
    if object_target(m, order) != Some(index) {
        return Err("Another piece occupies this deconstruction tile");
    }
    Ok(order)
}

pub(crate) fn mark_deconstruction(m: &mut Map, index: usize) -> Result<bool, &'static str> {
    let order = removal_order(m, index)?;
    let kind = order.kind;
    if m.plan.orders.contains(&order) {
        return Ok(false);
    }
    if matches!(kind, Kind::RemoveAccess { .. }) {
        m.plan.orders.push(order);
    } else {
        super::replace_work_orders(m, vec![order]);
    }
    Ok(true)
}

fn ground_paint(m: &Map, at: Cell, erase: bool) -> bool {
    let [x, z] = at;
    m.inside(ivec2(x, z))
        && match m.tile(x, z) {
            tile if erase => tile.tint != 0,
            tile => matches!(tile.kind.as_str(), "Path" | "Sand") && tile.tint != OCHRE,
        }
}

fn smoothed_height(m: &Map, at: Cell) -> Option<i32> {
    let p = IVec2::from_array(at);
    if !m.inside(p) || !m.tile(p.x,p.y).underground.is_empty() || m.tile(p.x, p.y).kind == "Water" {
        return None;
    }
    let mut heights = [0; 4];
    for (i, offset) in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
        .into_iter()
        .enumerate()
    {
        let q = p + offset;
        if !m.inside(q) || m.tile(q.x, q.y).kind == "Water" {
            return None;
        }
        heights[i] = m.tile(q.x, q.y).height;
    }
    heights.sort_unstable();
    let height = heights[1].midpoint(heights[2]);
    if m.tile(p.x, p.y).height == height {
        return None;
    }
    // Leave existing structures, plants and loose goods at their original height.
    if m.objects
        .iter()
        .any(|o| o.level == 0 && o.person.is_none() && (o.contains(p) || anchor(m, o) == at))
        || m.drops.iter().any(|d| drop_cell(d) == at)
        || harvest::haulable_debris(m).any(|(_, position, _)| position.xz().floor().as_ivec2() == p)
    {
        return None;
    }
    Some(height)
}

fn drop_cell(drop: &Drop) -> Cell {
    [drop.at[0].floor() as i32, drop.at[2].floor() as i32]
}

fn claimable(m: &Map, at: Cell) -> bool {
    super::forbidden(m, at)
        && (m
            .drops
            .iter()
            .any(|d| d.embedded.is_none() && d.valid() && drop_cell(d) == at)
            || harvest::haulable_debris(m)
                .any(|(_, p, _)| p.xz().floor().as_ivec2().to_array() == at))
}

pub(crate) fn candidates(m: &Map, kind: Kind) -> Vec<Cell> {
    if kind == Kind::Claim {
        return m
            .plan
            .forbidden
            .iter()
            .copied()
            .filter(|&at| claimable(m, at))
            .collect();
    }
    let mut cells: Vec<_> = m
        .objects
        .iter()
        .enumerate()
        .filter(|(i, _)| object_matches(m, *i, kind))
        .map(|(_, object)| anchor(m, object))
        .collect();
    if matches!(kind, Kind::Smooth | Kind::PaintFloor | Kind::RemovePaint) {
        let half = m.size / 2;
        for z in m.world_center.y-half..m.world_center.y+half {
            for x in m.world_center.x-half..m.world_center.x+half {
                let at = [x, z];
                let valid = match kind {
                    Kind::Smooth => smoothed_height(m, at).is_some(),
                    _ => ground_paint(m, at, kind == Kind::RemovePaint),
                };
                if valid {
                    cells.push(at);
                }
            }
        }
    }
    cells
}

fn neighbors(m: &Map, at: Cell) -> impl Iterator<Item=i32> + '_ {
    [IVec2::X,IVec2::NEG_X,IVec2::Y,IVec2::NEG_Y].into_iter()
        .map(move |d| IVec2::from_array(at)+d)
        .filter(|&p| m.inside(p) && m.tile(p.x,p.y).kind != "Water")
        .map(|p| m.tile(p.x,p.y).height)
}

pub(super) fn markable(m: &Map, order: Order) -> bool {
    let p = IVec2::from_array(order.at);
    if !m.inside(p) { return false; }
    if order.kind == Kind::Mine && object_target(m,order).is_some() { return true; }
    let t = m.tile(p.x,p.y);
    if let Kind::Slice(lo,hi)=order.kind && hi!=t.height {
        return t.kind!="Water" && t.can_slice(lo,hi)
            && !m.objects.iter().any(|o|o.mine_floor.is_some_and(|h|lo<h && h<=hi) && o.contains(p));
    }
    if let Kind::Tunnel(h)=order.kind {
        return t.kind!="Water" && t.can_excavate(h);
    }
    if let Kind::Stairs(h)|Kind::Shaft(h,_)=order.kind {
        if !(-108..=32).contains(&h) || m.objects.iter().any(|o|
            o.mine_floor.is_some_and(|v|v==h || v==h-12) && o.contains(p)) {return false;}
        if !t.has_floor(h) || t.stairs_from(h) || !(t.has_floor(h-12) || t.can_excavate(h-12)) {
            return false;
        }
        if h!=t.height {return true;}
    }
    if t.kind == "Water" || m.plan.area_at(order.at).is_some()
        || m.objects.iter().any(|o| o.level == 0 && o.kind != "Villager" && (o.contains(p) || anchor(m,o)==order.at))
        || harvest::haulable_debris(m).any(|(_,v,_)| v.xz().floor().as_ivec2()==p)
    { return false; }
    match order.kind {
        Kind::Stairs(_) | Kind::Shaft(_,_) => true,
        Kind::Slice(lo,hi) => t.can_slice(lo,hi) && t.open_cut_floor(lo).is_some_and(|floor|
            !m.objects.iter().any(|o|o.mine_floor.is_some_and(|h|floor<=h && h<=hi) && o.contains(p))),
        Kind::Cut(n) => (2..=12).contains(&n) && t.hollows.is_empty() && t.underground.is_empty()
            && t.height-i32::from(n)>=-12,
        Kind::Mine => t.hollows.is_empty() && t.underground.is_empty() && t.height > -12 && neighbors(m,order.at).any(|h| (h-(t.height-1)).abs()<=1),
        _ => false,
    }
}

pub(crate) fn valid(m: &Map, order: Order) -> bool {
    match order.kind {
        Kind::Mine | Kind::Cut(_) | Kind::Stairs(_) | Kind::Shaft(_,_) => markable(m,order),
        Kind::Slice(_,_) => markable(m,order),
        Kind::Tunnel(h) => markable(m,order) && [IVec2::X,IVec2::NEG_X,IVec2::Y,IVec2::NEG_Y].into_iter().any(|d|{
            let p=IVec2::from_array(order.at)+d;
            m.inside(p) && m.tile(p.x,p.y).kind!="Water" && m.tile(p.x,p.y).has_floor(h)
        }),
        Kind::Smooth => smoothed_height(m, order.at).is_some(),
        Kind::Claim => claimable(m, order.at),
        Kind::PaintFloor | Kind::RemovePaint => {
            object_target(m, order).is_some()
                || ground_paint(m, order.at, order.kind == Kind::RemovePaint)
        }
        _ => object_target(m, order).is_some(),
    }
}

fn deconstruct(m: &mut Map, index: usize, at: Vec3) {
    for (_, loot) in town_storage::contents(m, index) {
        m.drops.push(Drop {
            at: at.to_array(),
            embedded: None,
            loot,
        });
    }
    let object = &m.objects[index];
    // Only structural pieces yield salvage.
    if !building(object) { return; }
    let material = if matches!(object.kind.as_str(), "Keep" | "Tower" | "Well") {
        inventory::ROCK
    } else {
        inventory::PLANK
    };
    let qty = if home(object) { 3 } else { 1 };
    harvest::product(m, at, material, qty, 0);
}

// Return the removed object separately so the colony loop can reindex references
// after all villagers have finished their current tick.
pub(crate) fn finish(m: &mut Map, order: Order, heading: f32) -> (bool, Option<usize>) {
    let [x, z] = order.at;
    let ground = m.tile(x, z).height as f32 * 0.25;
    let at = vec3(x as f32 + 0.5, ground + 0.04, z as f32 + 0.5);
    match order.kind {
        Kind::Smooth => {
            let Some(height) = smoothed_height(m, order.at) else {
                return (false, None);
            };
            m.cell(ivec2(x, z)).height = height;
        }
        Kind::Claim if claimable(m, order.at) => {
            m.plan.forbidden.remove(&order.at);
            m.plan.orders.push(Order {
                kind: Kind::Haul,
                at: order.at,
            });
        }
        Kind::Slice(lo,hi) => {
            if !valid(m,order) {return (false,None);}
            let t=m.cell(ivec2(x,z));
            let opens_surface = hi==t.height;
            let qty=t.carve(lo,hi);
            if qty==0 {return (false,None);}
            let floor=if opens_surface {t.height} else {t.cavity(lo).unwrap()[0]} as f32*0.25;
            for d in &mut m.drops {
                if drop_cell(d)==order.at && d.embedded.is_none() && d.at[1]>floor && d.at[1]<hi as f32*0.25+0.05 {
                    d.at[1]=floor+0.04;
                }
            }
            harvest::product(m,at.with_y(floor+0.04),inventory::ROCK,qty,0);
            super::mining::clear_empty_orders(m, order.at);
            if opens_surface {
                m.flood(&[ivec2(x, z)]);
            }
        }
        Kind::Stairs(h) | Kind::Shaft(h,_) | Kind::Tunnel(h) => {
            if !valid(m,order) {return (false,None);}
            let t=m.cell(ivec2(x,z));
            let stairs=matches!(order.kind,Kind::Stairs(_)|Kind::Shaft(_,_));
            let floor=if stairs { h-12 } else {h};
            let fresh=!t.has_floor(floor);
            t.add_floor(floor);
            if stairs { t.stairs.push(h); }
            if let Kind::Shaft(_,remaining)=order.kind && remaining>1 {
                let next=Order {kind:if remaining==2 {Kind::Stairs(floor)} else {Kind::Shaft(floor,remaining-1)},at:order.at};
                if markable(m,next) && !m.plan.orders.contains(&next) {m.plan.orders.push(next);}
            }
            if fresh {
                harvest::product(m,at.with_y(h as f32*0.25+0.04),inventory::ROCK,9,0);
            }
        }
        Kind::RemoveBelow(h) => {
            let Some(index)=object_target(m,order) else {return (false,None);};
            deconstruct(m,index,at.with_y(h as f32*0.25+0.04));
            return (true,Some(index));
        }
        Kind::RemoveAccess { upper, .. } => {
            let Some(index) = object_target(m, order) else { return (false, None) };
            let (_, landing) = crate::construction::access_cells(&m.objects[index]);
            let landing = vec3(landing.x as f32 + 0.5, upper as f32 * 0.25 + 0.04, landing.y as f32 + 0.5);
            deconstruct(m, index, landing);
            return (true, Some(index));
        }
        Kind::Cut(_) | Kind::Mine if object_target(m,order).is_none() => {
            let steps=if let Kind::Cut(n)=order.kind {n} else {1};
            if !valid(m,order) {return (false,None);}
            let t=m.cell(ivec2(x,z));
            t.height-=i32::from(steps);
            t.kind="Path".into();
            t.tint=0;
            for d in &mut m.drops {
                if drop_cell(d)==order.at && d.embedded.is_none() {d.at[1]-=0.25*f32::from(steps);}
            }
            harvest::product(m,at-Vec3::Y*0.25*f32::from(steps),inventory::ROCK,u16::from(steps),0);
            m.flood(&[ivec2(x, z)]);
        }
        Kind::Mine | Kind::Deconstruct | Kind::CutPlants => {
            let Some(index) = object_target(m, order) else {
                return (false, None);
            };
            match order.kind {
                Kind::Mine => harvest::product(m, at, inventory::ROCK, 4, 0),
                Kind::Deconstruct => deconstruct(m, index, at),
                Kind::CutPlants if harvest::tree(&m.objects[index]) => {
                    harvest::fell_for_stockpile(&mut m.objects[index], heading);
                    return (true, None);
                }
                Kind::CutPlants if harvest::bush(&m.objects[index].kind) => {
                    harvest::product(m, at, inventory::STICK, 1, 0);
                }
                _ => {}
            }
            return (true, Some(index));
        }
        Kind::PaintBuilding | Kind::PaintFloor | Kind::RemovePaint => {
            let index = object_target(m, order);
            if let Some(index) = index {
                let object = &mut m.objects[index];
                match order.kind {
                    Kind::PaintBuilding => {
                        object.color = OCHRE;
                        object.walls.clear();
                        object.roof_colors.clear();
                    }
                    Kind::PaintFloor => object.floor_finish = Some(FLOOR_OCHRE),
                    _ => {
                        object.color = 0;
                        object.walls.clear();
                        object.roof_colors.clear();
                        object.floor_finish = None;
                    }
                }
            }
            let paint_ground = (index.is_none() && order.kind == Kind::PaintFloor)
                || order.kind == Kind::RemovePaint;
            let erase = order.kind == Kind::RemovePaint;
            let ground_changed = paint_ground && ground_paint(m, order.at, erase);
            if ground_changed {
                m.cell(ivec2(x, z)).tint = if erase { 0 } else { OCHRE };
            }
            return (index.is_some() || ground_changed, None);
        }
        _ => return (false, None),
    }
    (true, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointed_deconstruction_marks_only_the_hovered_piece_once() {
        let mut map = Map::blank(16);
        map.objects.push(Object::at("Chair", 1, 0, 0));
        map.objects.push(Object::at("Table", 1, 0, 0));
        map.objects.push(Object::at("Rock", 2, 0, 0));
        map.objects.push(Object::at("Shelf", 3, 0, 0));
        map.objects[3].mine_floor = Some(-4);

        assert!(mark_deconstruction(&mut map, 1).is_err());
        assert!(mark_deconstruction(&mut map, 2).is_err());
        assert!(map.plan.orders.is_empty());
        assert_eq!(mark_deconstruction(&mut map, 0), Ok(true));
        assert_eq!(mark_deconstruction(&mut map, 0), Ok(false));
        let order = Order { at: [1, 0], kind: Kind::Deconstruct };
        assert_eq!(map.plan.orders.as_slice(), &[order]);
        assert_eq!(object_target(&map, order), Some(0));
        assert_eq!(map.objects.len(), 4);

        map.view_floor = Some(-4);
        assert!(mark_deconstruction(&mut map, 0).is_err());
        assert_eq!(mark_deconstruction(&mut map, 3), Ok(true));
        let order = Order { at: [3, 0], kind: Kind::RemoveBelow(-4) };
        assert_eq!(map.plan.orders.last(), Some(&order));
        assert_eq!(object_target(&map, order), Some(3));
    }

    #[test]
    fn mine_and_deconstruct_preserve_salvage_and_dont_remove_objects_during_tick() {
        let mut map = Map::blank(16);
        map.objects.push(Object::at("Rock", 1, 0, 0));
        let mut shelf = Object::at("Shelf", 3, 0, 0);
        town_storage::seed_room("Kitchen", &mut shelf);
        map.objects.push(shelf);
        let stored: Vec<_> = town_storage::contents(&map, 1)
            .into_iter()
            .map(|(_, loot)| loot)
            .collect();
        for (order, expected) in [
            (
                Order {
                    kind: Kind::Mine,
                    at: [1, 0],
                },
                0,
            ),
            (
                Order {
                    kind: Kind::Deconstruct,
                    at: [3, 0],
                },
                1,
            ),
        ] {
            assert!(candidates(&map, order.kind).contains(&order.at));
            assert_eq!(finish(&mut map, order, 0.), (true, Some(expected)));
            assert_eq!(map.objects.len(), 2);
        }
        assert_eq!(
            map.drops
                .iter()
                .find(|d| d.loot.item == inventory::ROCK)
                .unwrap()
                .loot
                .qty,
            4
        );
        assert!(!stored.is_empty());
        assert!(
            stored
                .iter()
                .all(|loot| map.drops.iter().any(|drop| drop.loot == *loot))
        );
    }

    #[test]
    fn smooth_and_paint_change_only_the_designated_surfaces() {
        let mut map = Map::blank(16);
        map.cell(ivec2(2, 0)).height = 1;
        map.cell(ivec2(3, 0)).kind = "Path".into();
        map.objects.push(Object::at("Wall", 1, 0, 0));
        let smooth = Order {
            kind: Kind::Smooth,
            at: [2, 0],
        };
        assert_eq!(finish(&mut map, smooth, 0.), (true, None));
        assert_eq!(map.tile(2, 0).height, 0);
        assert_eq!(finish(&mut map, smooth, 0.), (false, None));
        let wall = Order {
            kind: Kind::PaintBuilding,
            at: [1, 0],
        };
        let path = Order {
            kind: Kind::PaintFloor,
            at: [3, 0],
        };
        assert_eq!(finish(&mut map, wall, 0.), (true, None));
        assert_eq!(finish(&mut map, path, 0.), (true, None));
        assert_eq!(map.objects[0].color, OCHRE);
        assert_eq!(map.tile(3, 0).tint, OCHRE);
        assert_eq!(
            finish(
                &mut map,
                Order {
                    kind: Kind::RemovePaint,
                    ..path
                },
                0.
            ),
            (true, None)
        );
        assert_eq!(map.tile(3, 0).tint, 0);
        assert_eq!(map.objects[0].color, OCHRE);
    }
}
