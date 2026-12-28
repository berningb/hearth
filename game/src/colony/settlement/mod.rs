use crate::{inventory::Loot, items, town::Map, town_harvest as harvest, town_pack::Drop};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};

pub(crate) mod animals;
pub(crate) mod discoveries;
mod growing;
pub(crate) mod mining;
pub(crate) mod work;
pub(crate) use growing::{Crop, CropWork, Growing, crop_jobs, crop_work, finish_crop, harvested_field, is_crop, seed_stock, sow_seed, steal_seed};
pub(crate) mod filters;
type Cell = [i32; 2];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Plan {
    #[serde(default)]
    pub enabled: bool,
    pub zones: Vec<Zone>,
    pub orders: Vec<Order>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub plans: BTreeSet<Cell>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub fishing: BTreeSet<[i32;3]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blueprints: Vec<crate::town::Object>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub forbidden: BTreeSet<Cell>,
    #[serde(default, skip_serializing_if = "discoveries::Research::is_empty")]
    pub research: discoveries::Research,
    next: u32,
}
impl Plan {
    pub fn empty(&self) -> bool {
        !self.enabled
            && self.zones.is_empty()
            && self.orders.is_empty()
            && self.plans.is_empty()
            && self.fishing.is_empty()
            && self.blueprints.is_empty()
            && self.forbidden.is_empty()
            && self.research == default()
    }
    pub fn zone_at(&self, at: Cell) -> Option<&Zone> {
        self.zones
            .iter()
            .find(|z| z.stockpile() && z.cells.contains(&at))
    }
    pub fn area_at(&self, at: Cell) -> Option<&Zone> {
        self.zones.iter().find(|z| z.cells.contains(&at))
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Zone {
    pub id: u32,
    pub name: String,
    pub cells: BTreeSet<Cell>,
    #[serde(default)]
    pub color: u8,
    pub priority: u8,
    pub allow: [bool; 5],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_items: Option<BTreeMap<usize, bool>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub growing: Option<Growing>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pasture: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}
pub(crate) fn in_growing_zone(m: &Map, at: Cell) -> bool {
    m.plan.area_at(at).is_some_and(|z| z.growing.is_some())
}
impl Zone {
    pub fn stockpile(&self) -> bool { !self.pasture && self.growing.is_none() }
    pub fn accepts(&self, item: usize) -> bool {
        if !self.stockpile() {
            return false;
        }
        self.allow_items
            .as_ref()
            .and_then(|items| items.get(&item))
            .copied()
            .unwrap_or_else(|| self.allow[filters::default_group(item)])
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Order {
    pub kind: Kind,
    pub at: Cell,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum PickupKey {
    Drop(usize, [u32; 3]),
    Debris(usize, [u32; 3]),
    River(usize),
    Nest(usize, u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Kind {
    Collect(PickupKey),
    Cut(u8),
    Shaft(i32,u8),
    RemoveBelow(i32),
    RemoveAccess { lower: i32, upper: i32, yaw: i32, ladder: bool },
    Stairs(i32),
    Tunnel(i32), // legacy full-height designation
    Slice(i32,i32),
    Mine,
    Deconstruct,
    CutPlants,
    Smooth,
    PaintBuilding,
    PaintFloor,
    RemovePaint,
    Claim,
    Chop,
    Gather,
    Harvest,
    Haul,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tool {
    Stairs,
    Mine,
    Deconstruct,
    CutPlants,
    Smooth,
    PaintBuilding,
    PaintFloor,
    RemovePaint,
    Claim,
    Hunt,
    Fish,
    Tame,
    Slaughter,
    Forbid,
    Allow,
    Plan,
    RemovePlan,
    Chop,
    Gather,
    Harvest,
    Haul,
    Cancel,
    Stockpile,
    Pasture,
    Growing,
    Expand,
    Shrink,
    Delete,
    Select,
}
impl Tool {
    pub fn parse(s: &str) -> Option<Self> {
        use Tool::*;
        Some(match s.strip_prefix("Plan:")? {
            "Mine" => Mine,
            "Stairs" => Stairs,
            "Deconstruct" => Deconstruct,
            "CutPlants" => CutPlants,
            "Smooth" => Smooth,
            "PaintBuilding" => PaintBuilding,
            "PaintFloor" => PaintFloor,
            "RemovePaint" => RemovePaint,
            "Claim" => Claim,
            "Hunt" => Hunt,
            "Fish" => Fish,
            "Tame" => Tame,
            "Slaughter" => Slaughter,
            "Forbid" => Forbid,
            "Allow" => Allow,
            "Plan" => Plan,
            "RemovePlan" => RemovePlan,
            "Chop" => Chop,
            "Gather" => Gather,
            "Harvest" => Harvest,
            "Haul" => Haul,
            "Cancel" => Cancel,
            "Stockpile" => Stockpile,
            "Pasture" => Pasture,
            "Growing" => Growing,
            "Expand" => Expand,
            "Shrink" => Shrink,
            "Delete" => Delete,
            "Select" => Select,
            _ => return None,
        })
    }
}
impl Order {
    pub fn exposed_slice_faces(&self, m: &Map) -> impl Iterator<Item = (IVec2, i32, i32)> {
        IVec2::AXES.into_iter().chain(IVec2::AXES.map(|axis| -axis)).filter_map(|normal| {
            let Kind::Slice(lo, hi) = self.kind else { return None };
            let neighbor = IVec2::from_array(self.at) + normal;
            let bottom = lo.max(m.tile(neighbor.x, neighbor.y).height);
            (m.inside(neighbor) && bottom < hi).then_some((normal, bottom, hi))
        })
    }

    pub fn visible(&self,m:&Map,view:Option<i32>)->bool {
        let surface=m.tile(self.at[0],self.at[1]).height;
        match self.kind {
            Kind::Slice(lo,hi)=>view.map_or_else(||hi==surface || self.exposed_slice_faces(m).next().is_some(), |h|lo<=h && h<hi),
            Kind::Tunnel(h)=>view.map_or_else(|| {
                // A hillside entrance can begin below sea level.
                [IVec2::X,IVec2::NEG_X,IVec2::Y,IVec2::NEG_Y].into_iter().any(|d|{
                    let at=IVec2::from_array(self.at)+d;
                    m.inside(at) && m.tile(at.x,at.y).height==h
                })
            },|v|v==h),
            Kind::Stairs(h)|Kind::Shaft(h,_)|Kind::RemoveBelow(h)=>view.unwrap_or(surface)==h,
            Kind::RemoveAccess { lower, upper, .. } => {
                work::object_target(m, *self).is_some_and(|index| {
                    let object = &m.objects[index];
                    view.map_or_else(|| crate::construction::terrain_access_visible(m, object),
                        |floor| (lower..=upper).contains(&floor))
                })
            }
            _=>view.is_none(),
        }
    }
}
fn cell(d: &Drop) -> Cell {
    [d.at[0].floor() as i32, d.at[2].floor() as i32]
}
pub(crate) fn forbidden(m: &Map, at: Cell) -> bool {
    m.plan.forbidden.contains(&at)
}
pub(crate) fn available(m: &Map, at: Cell) -> bool {
    let p = IVec2::from_array(at);
    m.inside(p)
        && !forbidden(m, at)
        && m.tile(p.x, p.y).kind != "Water"
        && !m.objects.iter().any(|o| {
            o.level == 0 && o.person.is_none() && !o.decor && o.kind != "Floor" && o.contains(p)
        })
}
fn candidates(m: &Map, kind: Kind) -> impl Iterator<Item = Cell> + '_ {
    let plants = m
        .objects
        .iter()
        .filter(move |o| {
            o.level == 0
                && o.group == 0
                && o.elevation == 0.
                && !o.decor
                && !o.dead()
                && match kind {
                    Kind::Chop => {
                        harvest::tree(o) && o.harvest.as_ref().is_none_or(|h| h.fall == 0.)
                    }
                    Kind::Harvest => {
                        harvest::ripe_apples(o)
                            || o.kind == "Grain" && o.work_order.unwrap_or(1.) >= 1.
                            || harvest::bush_ready(o) && harvest::fruit(o) == harvest::Fruit::Ripe
                    }
                    Kind::Gather => harvest::bush_ready(o),
                    _ => false,
                }
        })
        .map(|o| [o.x, o.z]);
    let collect = matches!(kind, Kind::Gather | Kind::Haul);
    plants
        .chain(
            m.drops
                .iter()
                .filter(move |d| collect && d.embedded.is_none() && d.valid())
                .map(cell),
        )
        .chain(
            harvest::haulable_debris(m)
                .filter(move |_| collect)
                .map(|(_, p, _)| p.xz().floor().as_ivec2().to_array()),
        )
}
pub(crate) fn target(m: &Map, at: Cell) -> Option<Kind> {
    if crate::town_fish::river::find(m, IVec2::from_array(at)).is_some() {
        return Some(Kind::Gather);
    }
    [Kind::Harvest, Kind::Chop, Kind::Gather, Kind::Haul]
        .into_iter()
        .find(|&k| candidates(m, k).any(|p| p == at))
}
/// A stroke is transient until release. Interpolate fast drags so no tiles are skipped.
#[derive(Default)]
pub(crate) struct Stroke {
    pub cells: BTreeSet<Cell>,
    last: Option<Cell>,
}
impl Stroke {
    pub fn push(&mut self, at: Cell) {
        let [mut x, mut z] = self.last.replace(at).unwrap_or(at);
        let [end_x, end_z] = at;
        let dx = (end_x - x).abs();
        let dz = (end_z - z).abs();
        let mut err = dx - dz;
        loop {
            self.cells.insert([x, z]);
            if [x, z] == at {
                break;
            }
            let twice = err * 2;
            if twice > -dz {
                err -= dz;
                x += (end_x - x).signum();
            }
            if twice < dx {
                err += dx;
                z += (end_z - z).signum();
            }
        }
    }
    pub fn pause(&mut self) {
        self.last = None;
    }
}
pub(crate) fn paint(
    m: &mut Map,
    tool: Tool,
    selected: Option<u32>,
    a: Cell,
    b: Cell,
) -> (Option<u32>, String) {
    apply(m, tool, selected, a, b, None, &[])
}
pub(crate) fn apply_stroke(
    m: &mut Map,
    tool: Tool,
    selected: Option<u32>,
    a: Cell,
    brush: Stroke,
) -> (Option<u32>, String) {
    let (tool, selected) = match (tool, m.plan.area_at(a)) {
        (Tool::Stockpile, Some(zone)) if zone.stockpile() => (Tool::Expand, Some(zone.id)),
        (Tool::Pasture, Some(zone)) if zone.pasture => (Tool::Expand, Some(zone.id)),
        (Tool::Growing, Some(zone)) if zone.growing.is_some() => (Tool::Expand, Some(zone.id)),
        _ => (tool, selected),
    };
    apply(m, tool, selected, a, a, Some(brush.cells), &[])
}

pub(crate) fn mine_order(m: &Map, a: Cell, b: Cell, at: Cell) -> Option<Order> {
    let tile = m.tile(at[0], at[1]);
    let height = |p: Cell| m.tile(p[0], p[1]).height;
    let steps = i32::from(m.cut_steps.max(1));
    let kind = if let Some((lo, hi)) = m.mine_band() {
        Kind::Slice(lo, hi.min(tile.height))
    } else if let Some(floor) = m.view_floor {
        Kind::Tunnel(floor)
    } else if a != b && height(b) - height(a) >= 10 {
        Kind::Tunnel(height(a))
    } else if !tile.hollows.is_empty() || !tile.underground.is_empty() {
        Kind::Slice(tile.height - steps, tile.height)
    } else if steps > 1 {
        Kind::Cut(m.cut_steps)
    } else {
        Kind::Mine
    };
    let order = Order { at, kind };
    work::markable(m, order).then_some(order)
}

#[test]
fn mining_opens_the_cap_over_a_previously_carved_bank() {
    let mut map = Map::blank(8);
    let at = [1, 1];
    map.cell(ivec2(0, 1)).height = -4;
    assert_eq!(map.cell(ivec2(1, 1)).carve(-5, -1), 4);

    let order = mine_order(&map, at, at, at).unwrap();
    assert_eq!(order.kind, Kind::Slice(-1, 0));
    assert_eq!(paint(&mut map, Tool::Mine, None, at, at).1, "Mine  ·  1 marked");
    assert_eq!(map.plan.orders, vec![order]);
    assert!(work::finish(&mut map, order, 0.).0);
    let tile = map.tile(1, 1);
    assert_eq!(tile.height, -5);
    assert!(tile.hollows.is_empty());
    assert!(map.cell(ivec2(1, 1)).migrate_mine());
}

pub(crate) fn replace_work_orders(m: &mut Map, new: Vec<Order>) {
    let mut orders = std::mem::take(&mut m.plan.orders);
    let layer = |order: Order| match order.kind {
        Kind::Slice(_,hi) if hi == m.tile(order.at[0], order.at[1]).height => hi,
        Kind::Slice(h,_)|Kind::Tunnel(h)|Kind::Stairs(h)|Kind::Shaft(h,_)|Kind::RemoveBelow(h)=>h,
        _=>m.tile(order.at[0],order.at[1]).height,
    };
    let layers: BTreeMap<_,_> = new.iter().map(|&order| (order.at, layer(order))).collect();
    orders.retain(|&order| layers.get(&order.at).is_none_or(|&h| h!=layer(order)));
    let cells: Vec<_> = new.iter()
        .filter(|o| !matches!(o.kind, Kind::Haul | Kind::Collect(_)))
        .map(|o| IVec2::from_array(o.at)).collect();
    if !cells.is_empty() {
        m.colony.requests.push(crate::town_colony::Request::Marks(cells));
    }
    orders.extend(new);
    m.plan.orders = orders;
}

// Swimmers move independently of their spawn tiles. Snapshot their live
// positions on release, then persist the catch keys rather than a rectangle.
pub(crate) fn paint_swimmers(
    m: &mut Map, tool: Tool, selected: Option<u32>, a: Cell, b: Cell,
    swimmers: impl Iterator<Item=(crate::town_fish::Catch, Vec3)>,
    pointed: Option<[i32;3]>,
) -> (Option<u32>, String) {
    let mut keys: Vec<_> = swimmers.filter(|(fish,pos)| {
        if m.caught.contains(&fish.key) || !fish.rod_target() {return false;}
        if let Some(key)=pointed {return key==fish.key;}
        let at=pos.xz().floor().as_ivec2();
        let (a,b)=(IVec2::from_array(a),IVec2::from_array(b));
        at.cmpge(a.min(b)).all() && at.cmple(a.max(b)).all()
    }).map(|(fish,_)|fish.key).collect();
    if tool==Tool::Fish && a==b && pointed.is_none() {
        keys.sort_unstable();
        keys.truncate(1);
    }
    apply(m,tool,selected,a,b,None,&keys)
}

fn apply(
    m: &mut Map,
    tool: Tool,
    selected: Option<u32>,
    a: Cell,
    b: Cell,
    stroke: Option<BTreeSet<Cell>>,
    fish: &[[i32;3]],
) -> (Option<u32>, String) {
    use Tool::*;
    let x = a[0].min(b[0])..=a[0].max(b[0]);
    let z = a[1].min(b[1])..=a[1].max(b[1]);
    let inside = |p: Cell| {
        stroke.as_ref().map_or_else(
            || x.contains(&p[0]) && z.contains(&p[1]),
            |cells| cells.contains(&p),
        )
    };
    let lo = [*x.start(), *z.start()];
    let hi = [*x.end(), *z.end()];
    match tool {
        Fish => {
            if m.view_floor.is_some() {return (selected,"Return to the surface to mark fish".into());}
            if !fish.is_empty() { m.colony.requests.push(crate::town_colony::Request::Fish); }
            let n=fish.iter().filter(|&&key|m.plan.fishing.insert(key)).count();
            let msg=if fish.is_empty() {"Click a visible fish or drag across a school".into()}
                else if n==0 {"Already marked for fishing".into()}
                else {format!("{n} fish marked. Fishers fetch missing rods and bait from storage.")};
            (selected,msg)
        }
        Hunt | Tame | Slaughter => {
            let count = animals::paint(m, tool, lo, hi);
            if count > 0 { m.colony.requests.push(crate::town_colony::Request::Animals); }
            (selected, format!("{tool:?}  /  {count} animals marked"))
        }
        Plan | RemovePlan => {
            if tool == RemovePlan {
                crate::town_colony::cancel_builds(m, |at| inside(at));
            }
            let mut n = 0;
            for i in x {
                for j in z.clone() {
                    if m.inside(ivec2(i, j))
                        && if tool == Plan {
                            m.plan.plans.insert([i, j])
                        } else {
                            m.plan.plans.remove(&[i, j])
                        }
                    {
                        n += 1;
                    }
                }
            }
            (selected, format!("Plan  /  {n} tiles changed"))
        }
        Forbid | Allow => {
            let before = m.plan.forbidden.len();
            if tool == Allow {
                m.plan.forbidden.retain(|p| !inside(*p));
            } else {
                let cells: Vec<_> = candidates(m, Kind::Haul).filter(|&p| inside(p)).collect();
                m.plan.forbidden.extend(cells);
                m.plan
                    .orders
                    .retain(|o| !inside(o.at) || !matches!(o.kind, Kind::Haul | Kind::Gather | Kind::Collect(_)));
            }
            (
                selected,
                format!(
                    "{tool:?}  /  {} stacks changed",
                    before.abs_diff(m.plan.forbidden.len())
                ),
            )
        }
        Mine => {
            let orders: Vec<_> = x.flat_map(|i| z.clone().map(move |j| [i,j]))
                .filter_map(|at| mine_order(m, a, b, at)).collect();
            let count = orders.len();
            if count == 0 {
                return (selected, "Mining blocked at this selection".into());
            }
            replace_work_orders(m, orders);
            (selected, format!("Mine  ·  {count} marked"))
        }
        Stairs | Deconstruct | CutPlants | Smooth | PaintBuilding | PaintFloor | RemovePaint
        | Claim | Chop | Gather | Harvest | Haul => {
            let kind = match tool {
                Chop => Kind::Chop,
                Gather => Kind::Gather,
                Harvest => Kind::Harvest,
                Stairs if m.stair_flights>1 => Kind::Shaft(m.view_floor.unwrap_or(m.tile(a[0],a[1]).height),m.stair_flights),
                Deconstruct if m.view_floor.is_some()=>Kind::RemoveBelow(m.view_floor.unwrap()),
                Stairs => Kind::Stairs(m.view_floor.unwrap_or(m.tile(a[0],a[1]).height)),
                Deconstruct => Kind::Deconstruct,
                CutPlants => Kind::CutPlants,
                Smooth => Kind::Smooth,
                PaintBuilding => Kind::PaintBuilding,
                PaintFloor => Kind::PaintFloor,
                RemovePaint => Kind::RemovePaint,
                Claim => Kind::Claim,
                _ => Kind::Haul,
            };
            let mut cells: BTreeSet<_> = match kind {
                Kind::Chop | Kind::Harvest | Kind::Gather | Kind::Haul => {
                    candidates(m, kind).filter(|p| inside(*p)).collect()
                }
                Kind::Shaft(_,_) | Kind::Stairs(_) => {
                    let mut targets = BTreeSet::new();
                    for i in x.clone() {
                        for j in z.clone() {
                            let at = [i,j];
                            if work::markable(m, Order { kind, at }) {
                                targets.insert(at);
                            }
                        }
                    }
                    targets
                }
                _ => work::candidates(m, kind)
                    .into_iter()
                    .filter(|p| inside(*p))
                    .collect(),
            };
            if matches!(kind, Kind::Gather | Kind::Haul) {
                for i in x.clone() {
                    for j in z.clone() {
                        if crate::town_fish::river::find(m, ivec2(i, j)).is_some_and(|f| f.at.xz().floor().as_ivec2() == f.cell) {
                            cells.insert([i, j]);
                        }
                    }
                }
                cells.extend(crate::town_fish::river::within(m, |p| inside(p.to_array())).map(|f| f.cell.to_array()));
                cells.retain(|p| !forbidden(m, *p));
                cells.retain(|p| {
                    m.plan.zone_at(*p).is_none_or(|zone| {
                        m.drops
                            .iter()
                            .any(|d| cell(d) == *p && !zone.accepts(d.loot.item))
                    }) || (kind == Kind::Gather
                        && m.objects
                            .iter()
                            .any(|o| [o.x, o.z] == *p && harvest::bush_ready(o)))
                });
            }
            if cells.is_empty() {
                return (selected, format!("No valid targets for {tool:?}"));
            }
            replace_work_orders(m, cells.iter().map(|&at| Order { at, kind }).collect());
            (selected, format!("{tool:?}  ·  {} marked", cells.len()))
        }
        Cancel => {
            let mut moves = 0;
            if m.view_floor.is_none() {
                for key in fish {
                    if m.plan.fishing.remove(key) {
                        moves += 1;
                        for worker in m.objects.iter_mut().filter_map(|o|o.person.as_mut()) {
                            worker.cancel_fishing_order(*key);
                        }
                    }
                }
                for object in &mut m.objects {
                    if let Some(to) = object.relocate_to
                        && (inside(to) || inside([object.x, object.z])) {
                        object.relocate_to = None;
                        object.relocate_level = None;
                        moves += 1;
                    }
                }
            }
            let n = moves + m.plan.orders.len() + if m.view_floor.is_none() {animals::paint(m,tool,lo,hi)} else {0};
            let view=m.view_floor;
            let mut orders=std::mem::take(&mut m.plan.orders);
            orders.retain(|o| !inside(o.at) || !o.visible(m,view));
            m.plan.orders=orders;
            (
                selected,
                format!("{} orders cancelled", n - m.plan.orders.len()),
            )
        }
        Select => m
            .plan
            .area_at(a)
            .map_or((None, "Click a zone to edit it".into()), |v| {
                (Some(v.id), v.name.clone())
            }),
        Delete | Shrink => {
            let id = if tool == Delete {
                m.plan.area_at(a).map(|v| v.id)
            } else {
                selected.or_else(|| m.plan.area_at(a).map(|v| v.id))
            };
            let Some(zone) = m.plan.zones.iter_mut().find(|v| Some(v.id) == id) else {
                return (selected, "Choose a zone first".into());
            };
            if tool == Shrink {
                zone.cells.retain(|&p| !inside(p));
            }
            if tool == Delete || zone.cells.is_empty() {
                if zone.pasture {
                    for animal in &mut m.colony.fauna.animals {
                        if animal.zone == id { animal.assign_zone(None); }
                    }
                    m.plan.zones.retain(|v| Some(v.id) != id);
                    return (None, "Animal zone removed. Animals unassigned.".into());
                }
                let contents = if zone.growing.is_some() {
                    "crops"
                } else {
                    "goods"
                };
                m.plan.zones.retain(|v| Some(v.id) != id);
                (None, format!("Zone removed · {contents} left in place"))
            } else {
                (id, format!("{} · {} tiles", zone.name, zone.cells.len()))
            }
        }
        Stockpile | Growing | Pasture | Expand => {
            let existing = m.plan.zones.iter().find(|v| Some(v.id) == selected);
            if tool == Expand && existing.is_none() {
                return (None, "Select a zone to expand".into());
            }
            let is_growing = tool == Growing
                || tool == Expand && existing.is_some_and(|zone| zone.growing.is_some());
            let mut cells =
                stroke.unwrap_or_else(|| x.flat_map(|i| z.clone().map(move |j| [i, j])).collect());
            cells.retain(|p| {
                m.plan.area_at(*p).is_none()
                    && if is_growing {
                        growing::soil(m, *p)
                    } else {
                        available(m, *p)
                    }
            });
            if cells.is_empty() {
                return (
                    selected,
                    if is_growing {
                        "Choose open soil"
                    } else {
                        "Choose free, dry ground"
                    }
                    .into(),
                );
            }
            if tool == Expand {
                let Some(zone) = m.plan.zones.iter_mut().find(|v| Some(v.id) == selected) else {
                    return (None, "Select a zone to expand".into());
                };
                zone.cells.extend(cells);
                (
                    selected,
                    format!("{} · {} tiles", zone.name, zone.cells.len()),
                )
            } else {
                m.plan.next += 1;
                let id = m.plan.next;
                let name = if tool == Pasture { format!("Pasture {id}") } else if is_growing {
                    format!("Growing zone {id}")
                } else {
                    format!("Stockpile {id}")
                };
                let msg = format!("{name} · {} tiles", cells.len());
                m.plan.zones.push(Zone {
                    id,
                    name,
                    cells,
                    pasture: tool == Pasture,
                    color: if tool == Pasture { 4 } else if is_growing { 2 } else { ((id - 1) % 6) as u8 },
                    priority: 1,
                    allow: [true; 5],
                    allow_items: None,
                    growing: is_growing.then(crate::settlement::Growing::default),
                    hidden: false,
                });
                (Some(id), msg)
            }
        }
    }
}

// One loose stack per tile. Only identical, undamaged-by-transfer stacks combine.
fn room(m: &Map, at: Cell, loot: &Loot) -> Option<Option<usize>> {
    let mut here = m
        .drops
        .iter()
        .enumerate()
        .filter(|(_, d)| d.embedded.is_none() && cell(d) == at);
    let first = here.next();
    if here.next().is_some() { return None; }
    merge_room(first, loot)
}

// Valid only for the immutable map used by a single haul planning pass.
// Missing key = empty, None = multiple loose stacks, Some = one stack.
pub(crate) struct PileIndex {
    cells: std::collections::HashMap<Cell, Option<usize>>,
    usable: std::cell::RefCell<std::collections::HashMap<Cell, bool>>,
    garden: Vec<(crate::town_storage::Place, Cell, u8)>,
}

impl PileIndex {
    pub(crate) fn new(m: &Map) -> Self {
        let mut cells = std::collections::HashMap::new();
        for (i, d) in m.drops.iter().enumerate().filter(|(_, d)| d.embedded.is_none()) {
            cells.entry(cell(d)).and_modify(|v| *v = None).or_insert(Some(i));
        }
        Self {
            cells,
            usable: Default::default(),
            garden: crate::town_storage::garden_stores(m).collect(),
        }
    }

    fn room(&self, m: &Map, at: Cell, loot: &Loot) -> Option<Option<usize>> {
        match self.cells.get(&at) {
            None => Some(None),
            Some(None) => None,
            Some(Some(i)) => merge_room(Some((*i, &m.drops[*i])), loot),
        }
    }
}

fn merge_room(first: Option<(usize, &Drop)>, loot: &Loot) -> Option<Option<usize>> {
    let Some((i, d)) = first else { return Some(None); };
    let old = &d.loot;
    (old.item == loot.item
        && old.wear == loot.wear
        && old.fish.is_none()
        && loot.fish.is_none()
        && old.pack.is_none()
        && loot.pack.is_none()
        && items::CATALOG.get(old.item)?.stack
        && u32::from(old.qty) + u32::from(loot.qty) <= 75)
        .then_some(Some(i))
}
pub(crate) fn destination(
    m: &Map,
    source: Cell,
    loot: &Loot,
    reserved: &HashSet<Cell>,
) -> Option<Cell> {
    destination_with_index(m, source, loot, reserved, None)
}

pub(crate) fn destination_with_index(
    m: &Map,
    source: Cell,
    loot: &Loot,
    reserved: &HashSet<Cell>,
    piles: Option<&PileIndex>,
) -> Option<Cell> {
    let current = m
        .plan
        .zone_at(source)
        .filter(|z| z.accepts(loot.item))
        .map(|z| z.priority);
    let stores = piles.into_iter().flat_map(|index| index.garden.iter().copied())
        .chain(piles.is_none().then(|| crate::town_storage::garden_stores(m)).into_iter().flatten());
    let garden = stores
        .filter(|(_, at, rank)| *at != source && !reserved.contains(at) && Some(*rank) > current)
        .filter(|(place, _, _)| crate::town_storage::stow_room(m, *place, loot.item)
            .is_some_and(|room| room >= u32::from(loot.qty)))
        .map(|(_, at, rank)| {
            let distance = (IVec2::from_array(at) - IVec2::from_array(source)).length_squared();
            ((std::cmp::Reverse(rank), true, distance), at)
        });
    // Rank before distance. A pile already stored never shuttles between equal priorities.
    m.plan
        .zones
        .iter()
        .filter(|z| z.accepts(loot.item) && Some(z.priority) > current)
        .flat_map(|z| z.cells.iter().map(move |&p| (z.priority, p)))
        .filter(|&(_, p)| p != source && !reserved.contains(&p))
        .filter_map(|(rank, p)| {
            let merge = match piles {
                Some(index) => index.room(m, p, loot),
                None => room(m, p, loot),
            }?.is_some();
            let d = IVec2::from_array(p) - IVec2::from_array(source);
            Some(((std::cmp::Reverse(rank), !merge, d.length_squared()), p))
        })
        .filter(|(_, p)| match piles {
            Some(index) => *index.usable.borrow_mut().entry(*p).or_insert_with(|| available(m, *p)),
            None => available(m, *p),
        })
        .chain(garden)
        .min_by_key(|x| x.0)
        .map(|x| x.1)
}
pub(crate) fn deposit(m: &mut Map, at: Cell, loot: Loot) -> Result<(), Loot> {
    let garden = crate::town_storage::garden_stores(m)
        .find(|(_, cell, _)| *cell == at)
        .map(|(place, _, _)| place);
    if let Some(place) = garden {
        if crate::town_storage::stow_room(m, place, loot.item)
            .is_some_and(|room| room >= u32::from(loot.qty))
            && crate::town_storage::stow_loot(m, place, loot.clone()) == Some(loot.qty)
        {
            return Ok(());
        }
        return Err(loot);
    }
    if !m.plan.zone_at(at).is_some_and(|z| z.accepts(loot.item)) || !available(m, at) {
        return Err(loot);
    }
    match room(m, at, &loot) {
        None => return Err(loot),
        Some(Some(i)) => m.drops[i].loot.qty += loot.qty,
        Some(None) => {
            let [x, z] = at;
            let y = m.tile(x, z).height as f32 * 0.25;
            m.drops.push(Drop {
                loot,
                at: [x as f32 + 0.5, y + 0.04, z as f32 + 0.5],
                embedded: None,
            });
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        inventory::{ROCK, STICK},
        town::Object,
    };
    fn sticks(qty: u16) -> Loot {
        Loot {
            item: STICK,
            qty,
            wear: 0,
            origin: 0,
            pack: None,
            fish: None,
        }
    }
    #[test]
    fn plans_and_item_permissions_round_trip_independently() {
        let mut m = Map::blank(16);
        m.drops.push(Drop {
            loot: sticks(2),
            at: [0.5, 0., 0.5],
            embedded: None,
        });
        paint(&mut m, Tool::Plan, None, [1, 1], [-1, 0]);
        paint(&mut m, Tool::Haul, None, [0, 0], [1, 1]);
        assert_eq!(m.plan.orders.len(), 1);
        paint(&mut m, Tool::Forbid, None, [-1, 0], [1, 1]);
        assert!(m.plan.orders.is_empty());
        assert_eq!(m.plan.forbidden.len(), 1);
        assert_eq!(m.plan.plans.len(), 6);
        let mut m: Map = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        paint(&mut m, Tool::RemovePlan, None, [0, 0], [0, 1]);
        assert_eq!(m.plan.plans.len(), 4);
        assert!(forbidden(&m, [0, 0]));
        paint(&mut m, Tool::Allow, None, [0, 0], [0, 0]);
        assert!(!forbidden(&m, [0, 0]));
    }
    #[test]
    fn stockpile_priority_recheck_and_conservation() {
        let mut m = Map::blank(20);
        paint(&mut m, Tool::Stockpile, None, [0, 0], [0, 0]);
        paint(&mut m, Tool::Stockpile, None, [3, 0], [4, 0]);
        m.plan.zones[1].priority = 4;
        let first = destination(&m, [0, 0], &sticks(3), &default()).unwrap();
        assert_eq!(first, [3, 0]);
        assert_eq!(
            destination(&m, [0, 0], &sticks(3), &HashSet::from([first])),
            Some([4, 0])
        );
        m.plan.zones[1].allow[0] = false;
        assert_eq!(deposit(&mut m, first, sticks(3)), Err(sticks(3)));
        assert_eq!(destination(&m, [0, 0], &sticks(3), &default()), None);
        m.plan.zones[1].allow[0] = true;
        deposit(&mut m, first, sticks(3)).unwrap();
        deposit(&mut m, first, sticks(72)).unwrap();
        assert!(deposit(&mut m, first, sticks(1)).is_err());
        assert!(
            deposit(
                &mut m,
                first,
                Loot {
                    item: ROCK,
                    ..sticks(1)
                }
            )
            .is_err()
        );
        paint(&mut m, Tool::Delete, None, first, first);
        assert_eq!(m.drops[0].loot.qty, 75);
        assert_eq!(
            destination(&m, first, &sticks(75), &default()),
            Some([0, 0])
        );
    }
    #[test]
    fn rectangles_save_and_cancel() {
        let mut m = Map::blank(50);
        m.objects.push(Object::at("Tree", 2, 2, 0));
        m.cell(ivec2(1, 1)).kind = "Water".into();
        let (id, _) = paint(&mut m, Tool::Stockpile, None, [2, 2], [0, 0]);
        assert_eq!(m.plan.zones[0].cells.len(), 7);
        paint(&mut m, Tool::Expand, id, [3, 0], [3, 2]);
        paint(&mut m, Tool::Shrink, id, [3, 1], [3, 2]);
        paint(&mut m, Tool::Chop, None, [-8, -8], [7, 7]);
        let mut m: Map = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(m.plan.zones[0].cells.len(), 8);
        assert_eq!(m.plan.orders.len(), 1);
        paint(&mut m, Tool::Cancel, None, [2, 2], [2, 2]);
        assert!(m.plan.orders.is_empty());
    }
}

#[test]
fn clearing_delivers_and_supplies_real_meals() {
    let mut t = crate::town::Town {
        map: crate::town_maps::clearing(),
        ..default()
    };
    let mut edit = crate::editor::Edit::default();
    paint(&mut t.map, Tool::Stockpile, None, [-5, 3], [-1, 5]);
    paint(&mut t.map, Tool::Gather, None, [-6, 0], [5, 7]);
    crate::town_colony::test_advance(&mut t, &mut edit, 1000);
    let at = crate::town_storage::food_sources(&t.map, IVec2::ZERO)
        .into_iter()
        .find(|at| t.map.plan.zone_at(at.to_array()).is_some())
        .expect("food delivered to the new stockpile");
    let count = |m: &Map| m.drops.iter().map(|d| d.loot.qty as usize).sum::<usize>();
    let before = count(&t.map);
    assert!(crate::town_storage::eat(&mut t.map, at).is_some());
    assert_eq!(count(&t.map) + 1, before);
    assert!(
        t.map
            .drops
            .iter()
            .filter(|d| d.loot.item == crate::inventory::STICK)
            .any(|d| t.map.plan.zone_at(cell(d)).is_some())
    );
}

#[test]
fn freehand_stockpile_preserves_the_inside_of_an_l() {
    let mut m = Map::blank(20);
    let mut stroke = Stroke::default();
    for at in [[-2, -2], [-2, 2], [2, 2]] {
        stroke.push(at)
    }
    let (id, _) = apply_stroke(&mut m, Tool::Stockpile, None, [-2, -2], stroke);
    assert_eq!(m.plan.zones[0].cells.len(), 9);
    assert!(m.plan.zone_at([0, 0]).is_none());
    let mut more = Stroke::default();
    more.push([2, 2]);
    more.push([3, 2]);
    assert_eq!(
        apply_stroke(&mut m, Tool::Stockpile, None, [2, 2], more).0,
        id
    );
    assert_eq!(m.plan.zones.len(), 1);
    let mut erase = Stroke::default();
    erase.push([-2, 2]);
    erase.push([-2, 1]);
    apply_stroke(&mut m, Tool::Shrink, id, [-2, 2], erase);
    assert_eq!(m.plan.zones[0].cells.len(), 8);
    m.plan.zones[0].color = 3;
    let loaded: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
    assert_eq!(loaded.plan, m.plan);
}
