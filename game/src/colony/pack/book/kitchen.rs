use super::*;
use crate::{settlement::forbidden, town_harvest as harvest, town_storage as storage};

pub(crate) const TAN_SECONDS: f32 = 120.;

pub(crate) fn loose_hide(m: &Map) -> bool {
    crate::town_colony::tools::stock(m, HIDE).next().is_some()
}

// The caller owns the hide until this commit. A loaded rack is independent
// of its worker and of any subsequent changes to the order list.
pub(crate) fn load_rack(m: &mut Map, i: usize) -> bool {
    let Some(o) = m.objects.get(i) else { return false };
    if Station::at(o) != Some(Station::Tan) || o.tan_remaining > 0.
        || o.work_order.is_some() || o.relocate_to.is_some() || satisfied(m, o)
    {
        return false;
    }
    let rack = &mut m.objects[i];
    if rack.batches > 0 && !keep(rack, 0) {
        adjust(rack, 0, false);
    }
    rack.tan_remaining = TAN_SECONDS;
    true
}

pub(crate) fn advance_racks(m: &mut Map, dt: f32) {
    if dt <= 0. { return; }
    for i in 0..m.objects.len() {
        let rack = &mut m.objects[i];
        if rack.tan_remaining <= 0. || rack.kind != "Tanning Rack" { continue; }
        rack.tan_remaining = (rack.tan_remaining - dt).max(0.);
        if rack.tan_remaining == 0. {
            let rack = &m.objects[i];
            let at = m.frame(rack).transform_point(rack.center().with_y(town_land::placement_y(m, rack)));
            harvest::product(m, at, LEATHER, 1, 0);
        }
    }
}

fn butcher_choices(row: usize) -> impl Iterator<Item = &'static Recipe> {
    RECIPES.iter().filter(move |r| r.station == Station::Butcher && matches!(
        (row, r.inputs[0].0),
        (0, TURKEY | WOLF | BEAR | DEER | HORSE | CHICKEN | HARE) | (1, FROG | FISH | PERCH | KOI | TURTLE)
    ))
}

// Keep the original bow and rod IDs for saves. Use the persistent item ID
// and recipe grade for additional rows so catalog insertions cannot move orders.
fn bench_rows() -> impl Iterator<Item = (usize, &'static Recipe)> {
    RECIPES.iter().filter_map(|r| {
        let Item(item, _) = r.out else { return None };
        if !matches!(r.station, Station::Woodcraft | Station::Table) {
            return None;
        }
        let row = match item {
            1 => 0,
            ROD => 1,
            _ => 2 + 2 * item + usize::from(r.reinforces()),
        };
        Some((row, r))
    })
}

// Row order is stable even when the craft book is sorted differently.
fn choice(o: &Object, row: usize) -> Option<&'static Recipe> {
    let station = Station::at(o)?;
    let output = match (station, row) {
        (Station::Butcher, _) => return butcher_choices(row).next(),
        (Station::Bake, 0) => BREAD,
        (Station::Bake, 1) => COOKED_MEAT,
        (Station::Woodcraft, _) => return bench_rows().find_map(|(id, r)| (id == row).then_some(r)),
        (Station::Saw, 0) => PLANK,
        (Station::Saw, 1) => STICK,
        (Station::Tan, 0) => LEATHER,
        (Station::Spin, 0) => STRING,
        (Station::Spin, 1) => CLOTH,
        (Station::Mill, 0) => FLOUR,
        (Station::Mill, 1) => BONE_DUST,
        _ => return None,
    };
    RECIPES
        .iter()
        .find(|r| r.station == station && matches!(r.out, Item(id, _) if id == output))
}

pub(crate) fn selected(o: &Object) -> usize {
    usize::from(match Station::at(o) {
        Some(Station::Bake | Station::Butcher | Station::Mill) => o.cook_meat,
        Some(Station::Woodcraft) => o.craft_rod,
        Some(Station::Saw) => o.cut_sticks,
        Some(Station::Spin) => o.spin_cloth,
        _ => false,
    })
}

pub(crate) fn select(o: &mut Object, row: usize) -> bool {
    if row >= 2 || o.batches != 0 || choice(o, row).is_none() || selected(o) == row {
        return false;
    }
    match Station::at(o) {
        Some(Station::Bake | Station::Butcher | Station::Mill) => o.cook_meat = row == 1,
        Some(Station::Woodcraft) => o.craft_rod = row == 1,
        Some(Station::Saw) => o.cut_sticks = row == 1,
        Some(Station::Spin) => o.spin_cloth = row == 1,
        _ => return false,
    }
    true
}

pub(crate) fn order(o: &Object) -> Vec<usize> {
    if o.kind == "Crafting Bench" {
        let mut recipes: Vec<_> = bench_rows().collect();
        recipes.sort_by_key(|&(row, recipe)| match row {
            0 | 1 => (0, row ^ usize::from(o.station_reversed)),
            _ if recipe.reinforces() => (3, 0),
            _ if recipe.station == Station::Table => (2, 0),
            _ => (1, 0),
        });
        let mut rows: Vec<_> = recipes.into_iter().map(|(row, _)| row).collect();
        if o.bench_priority.is_empty() {
            return rows;
        }
        rows.sort_by_key(|row| {
            o.bench_priority.iter().position(|id| id == row).unwrap_or(usize::MAX)
        });
        return rows;
    }
    let rows = if o.station_reversed { [1, 0] } else { [0, 1] };
    rows.into_iter().filter(|&row| choice(o, row).is_some()).collect()
}

pub(crate) fn reorder(o: &mut Object, from: usize, to: usize) -> bool {
    if from == to || choice(o, from).is_none() || choice(o, to).is_none() {
        return false;
    }
    if o.kind == "Crafting Bench" {
        let mut rows = order(o);
        let Some(from_index) = rows.iter().position(|&row| row == from) else { return false };
        let Some(to_index) = rows.iter().position(|&row| row == to) else { return false };
        let row = rows.remove(from_index);
        rows.insert(to_index, row);
        o.station_reversed = rows.iter().find(|&&row| row < 2) == Some(&1);
        o.bench_priority = rows;
    } else {
        o.station_reversed = !o.station_reversed;
    }
    true
}

pub(crate) fn item(o: &Object, row: usize) -> Option<usize> {
    if Station::at(o) == Some(Station::Butcher) {
        return [DEER, FISH].get(row).copied();
    }
    let Item(id, _) = choice(o, row)?.out else {
        return None;
    };
    Some(id)
}

// The two original rows still use the legacy selected/alternate counts.
// The aggregate is still used by station job assignment and existing saves.
pub(crate) fn count(o: &Object, row: usize) -> u16 {
    if row >= 2 {
        return o.bench_orders.get(&row).map_or(0, |entry| entry.0);
    }
    if selected(o) == row {
        o.bench_orders.values().fold(
            o.batches.saturating_sub(o.alternate_batches),
            |left, entry| left.saturating_sub(entry.0),
        )
    } else {
        o.alternate_batches
    }
}

pub(crate) fn keep(o: &Object, row: usize) -> bool {
    if row < 2 {
        o.keep_stock[row]
    } else {
        o.bench_orders.get(&row).is_some_and(|entry| entry.1)
    }
}

pub(crate) fn any_keep(o: &Object) -> bool {
    o.keep_stock.contains(&true) || o.bench_orders.values().any(|entry| entry.1)
}

pub(crate) fn toggle_keep(o: &mut Object, row: usize) -> bool {
    if choice(o, row).is_none() {
        return false;
    }
    if row < 2 {
        o.keep_stock[row] = !o.keep_stock[row];
    } else {
        let entry = o.bench_orders.entry(row).or_default();
        entry.1 = !entry.1;
        if *entry == (0, false) {
            o.bench_orders.remove(&row);
        }
    }
    true
}

pub(crate) fn clear(o: &mut Object) {
    o.batches = 0;
    o.alternate_batches = 0;
    o.keep_stock = [false; 2];
    o.bench_orders.clear();
}

pub(crate) fn adjust(o: &mut Object, row: usize, increase: bool) -> bool {
    if choice(o, row).is_none()
        || (increase && o.batches == u16::MAX)
        || (!increase && (count(o, row) == 0 || o.batches == 0))
    {
        return false;
    }
    if row >= 2 {
        let entry = o.bench_orders.entry(row).or_default();
        if increase {
            entry.0 += 1;
        } else {
            entry.0 -= 1;
            if *entry == (0, false) {
                o.bench_orders.remove(&row);
            }
        }
    } else {
        if o.batches == 0 {
            select(o, row);
        }
        if selected(o) != row {
            if increase {
                o.alternate_batches += 1;
            } else {
                o.alternate_batches -= 1;
            }
        }
    }
    if increase {
        o.batches += 1;
    } else {
        o.batches -= 1;
    }
    true
}

fn recipe(o: &Object) -> Option<&'static Recipe> {
    choice(o, selected(o))
}

pub(crate) fn crafting(o: &Object) -> bool {
    matches!(Station::at(o), Some(Station::Woodcraft | Station::Spin | Station::Tan | Station::Saw))
}

pub(crate) fn row_details(o: &Object, row: usize) -> Option<(String, String)> {
    if Station::at(o) == Some(Station::Butcher) {
        return match row {
            0 => Some(("Butcher game".into(), "1 animal carcass".into())),
            1 => Some(("Clean catch".into(), "1 whole catch".into())),
            _ => None,
        };
    }
    let r = choice(o, row)?;
    Some((r.title(), r.cost()))
}

pub(crate) fn details(o: &Object) -> Option<(String, String)> {
    if Station::at(o) == Some(Station::Butcher) { return row_details(o, selected(o)); }
    let r = recipe(o)?;
    Some((r.title(), r.cost()))
}

enum Source {
    Store(storage::Place),
    Gear(storage::Place, Loot),
    Loose(usize),
    Debris(usize),
    Hare(usize),
}

// Rebuild the whole withdrawal list at commit. Hauling or a second cook
// may have changed any of these stacks since the job started.
use crate::town_colony::tools::{Claims, Lot, Source as Supply};

fn plan(m: &Map, r: &Recipe, claims: &Claims) -> Result<Ingredients, usize> {
    let mut picks = Vec::new();
    for &(item, required) in r.inputs {
        let mut left = required;
        let mut take = |src, n: u32| {
            let used = n.min(left.into()) as u16;
            if used > 0 {
                picks.push((src, item, used));
                left -= used;
            }
            left == 0
        };
        let basic_tool = r.reinforces() && matches!(r.out, Item(id, _) if id == item);
        if storage::stores(m).any(|p| {
            if forbidden(m, storage::anchor(m, p).to_array()) {
                return false;
            }
            let held = claims.held(Supply::Store(p), item);
            if basic_tool {
                return storage::contents(m, p).into_iter().filter(|(_, loot)| {
                    loot.item == item && loot.wear & items::REINFORCED == 0
                }).skip(held as usize).any(|(_, loot)| take(Source::Gear(p, loot), 1));
            }
            let n = storage::ingredient_count(m, p, item).saturating_sub(held);
            n > 0 && take(Source::Store(p), n)
        }) {
            continue;
        }
        let allowed = |at: Vec3| !forbidden(m, at.xz().floor().as_ivec2().to_array());
        if m.drops.iter().enumerate().any(|(k, d)| {
            d.loot.item == item
                && (!basic_tool || d.loot.wear & items::REINFORCED == 0)
                && d.embedded.is_none()
                && d.valid()
                && allowed(Vec3::from_array(d.at))
                && take(Source::Loose(k), claims.free_drop(m, k))
        }) {
            continue;
        }
        if (r.station == Station::Butcher || matches!(item, STICK | LOG | PLANK | BONE))
            && harvest::haulable_debris(m)
                .any(|(k, at, l)| l.item == item && (l.qty == 1 || item == BONE)
                    && allowed(at)
                    && take(Source::Debris(k), u32::from(l.qty).saturating_sub(claims.locked(Lot::Debris(k), item))))
        {
            continue;
        }
        if item == HARE && m.objects.iter().enumerate().any(|(k, o)| {
            o.kind == "Hare" && claims.locked(Lot::Hare(k), item) == 0 && harvest::Carcass::Hare(k).contents(m)
                .is_some_and(|(at, _)| allowed(at) && take(Source::Hare(k), 1))
        }) {
            continue;
        }
        return Err(item);
    }
    Ok(picks)
}

// Count primary output units, including meat for both butcher rows.
pub(crate) fn stock(m: &Map, o: &Object, row: usize) -> (u32, u32) {
    let Some(r) = choice(o, row) else { return (0, 0) };
    let Item(id, _) = r.out else { return (0, 0) };
    let reinforced = r.reinforces();
    let eligible = |loot: &Loot| loot.item == id && (!reinforced || loot.wear & items::REINFORCED != 0);
    let stored = storage::stores(m)
        .map(|p| {
            if !reinforced {
                return storage::ingredient_count(m, p, id);
            }
            storage::contents(m, p)
                .iter()
                .filter(|(_, loot)| eligible(loot))
                .map(|(_, loot)| u32::from(loot.qty))
                .sum()
        })
        .fold(0u32, u32::saturating_add);
    // Reserve stacks at production sites and en route so two workers cannot
    // repeatedly fill the same deficit before a hauler unloads.
    let mut pending = 0u32;
    let mut producers = Vec::new();
    for object in &m.objects {
        if id == LEATHER && object.tan_remaining > 0. {
            pending = pending.saturating_add(1);
        }
        if (id == LEATHER && object.kind == "Tanning Rack") || (0..2).chain(object.bench_orders.keys().copied()).any(|r| {
            keep(object, r) && count(object, r) > 0
                && matches!(choice(object, r), Some(recipe)
                    if matches!(recipe.out, Item(i, _) if i == id) && (!reinforced || recipe.reinforces()))
        }) {
            producers.push(object);
        }
        if let Some(p) = &object.person {
            pending = pending.saturating_add(p.incoming_stock(id, reinforced));
        }
    }
    for d in &m.drops {
        if !eligible(&d.loot) || d.embedded.is_some() || !d.valid() { continue; }
        let at = Vec3::from_array(d.at);
        if !forbidden(m, at.xz().floor().as_ivec2().to_array())
            && (producers.iter().any(|s| crate::town_colony::at_station(m, s, at))
                || id == LEATHER && m.colony.watch_mode && at.xz().floor().as_ivec2().to_array() == m.colony.store)
        {
            pending = pending.saturating_add(u32::from(d.loot.qty));
        }
    }
    (stored, pending)
}

fn needed(m: &Map, o: &Object, row: usize) -> bool {
    let n = count(o, row);
    if n == 0 || !keep(o, row) { return n > 0; }
    let (stored, pending) = stock(m, o, row);
    stored.saturating_add(pending) < u32::from(n)
}

pub(crate) fn satisfied(m: &Map, o: &Object) -> bool {
    o.batches > 0 && !order(o).into_iter().any(|row| needed(m, o, row))
}

type Ingredients = Vec<(Source, usize, u16)>;
type Batch = (usize, &'static Recipe, Ingredients);

// Use the same fallback recipe and stack order for a reservation and its
// eventual withdrawal. A blocked first recipe must not reserve unused stock.
pub(crate) fn reserve<'a>(m: &Map, station: usize, owner: &'a str, claims: &mut Claims<'a>) {
    let Some(o) = m.objects.get(station) else { return };
    if o.kind == "Tanning Rack" { return; } // A rack uses the carried hide.
    let Ok((_, _, picks)) = next_with(m, station, claims, |_| true) else { return };
    for (source, id, n) in picks {
        let (lot, at) = match source {
            Source::Store(place) | Source::Gear(place, _) => (Lot::Store(place), storage::anchor(m, place)),
            Source::Loose(i) => (Lot::Drop(i), Vec3::from_array(m.drops[i].at).xz().floor().as_ivec2()),
            Source::Debris(i) => (Lot::Debris(i), m.debris[i].position().xz().floor().as_ivec2()),
            Source::Hare(i) => (Lot::Hare(i), m.objects[i].pos()),
        };
        claims.add(lot, id, n.into(), owner, at);
    }
}

fn row_plan(m: &Map, o: &Object, row: usize, claims: &Claims) -> Result<(&'static Recipe, Ingredients), Option<usize>> {
    if Station::at(o) == Some(Station::Butcher) {
        if let Some(batch) = butcher_choices(row).find_map(|r| plan(m, r, claims).ok().map(|picks| (r, picks))) {
            return Ok(batch);
        }
        return Err(item(o, row));
    }
    let r = choice(o, row).ok_or(None)?;
    let picks = plan(m, r, claims).map_err(Some)?;
    Ok((r, picks))
}

pub(crate) fn available(m: &Map, i: usize, row: usize) -> bool {
    m.objects.get(i).is_some_and(|o| {
        o.tan_remaining <= 0. && o.work_order.is_none() && o.relocate_to.is_none()
            && row_plan(m, o, row, &Claims::except(m, None, Some(i), None)).is_ok_and(|(r, _)| r.retained().is_none_or(|tool| has_retained_tool(m, tool)))
    })
}

// This powers the material display. The job planner checks actual reach and
// the selected worker's equipment when assigning an order.
fn has_retained_tool(m: &Map, tool: usize) -> bool {
    m.objects.iter().any(|o| {
        !o.dead() && !o.undead() && o.person.as_ref().is_some_and(|p| {
            if p.equipment.has_loose(tool) {
                return true;
            }
            if p.equipment.pack.is_none() && p.equipment.waist.is_none() {
                return false;
            }
            let mut f = crate::Fighter::new(0.);
            p.equipment.apply(&mut f);
            f.packed_count(tool) > 0
        })
    }) || storage::stores(m).any(|place| {
        !matches!(place, storage::Place::Base)
            && !forbidden(m, storage::anchor(m, place).to_array())
            && storage::ingredient_count(m, place, tool) > 0
    }) || m.drops.iter().any(|d| {
        if d.loot.item != tool || d.embedded.is_some() || !d.valid() {
            return false;
        }
        let at = Vec3::from_array(d.at).xz().floor().as_ivec2();
        m.inside(at) && !forbidden(m, at.to_array())
            && m.plan.zone_at(at.to_array()).is_some_and(|zone| zone.accepts(tool))
    })
}

fn next_batch(m: &Map, i: usize, usable: impl FnMut(Option<usize>) -> bool) -> Result<Batch, Option<usize>> {
    next_with(m, i, &Claims::except(m, None, Some(i), None), usable)
}

fn next_with(m: &Map, i: usize, claims: &Claims, mut usable: impl FnMut(Option<usize>) -> bool) -> Result<Batch, Option<usize>> {
    let o = m.objects.get(i).ok_or(None)?;
    if o.kind == "Tanning Rack" && o.batches == 0 && o.tan_remaining <= 0.
        && o.relocate_to.is_none() && o.work_order.is_none()
    {
        if !loose_hide(m) { return Err(Some(HIDE)); }
        let r = choice(o, 0).ok_or(None)?;
        return usable(None).then_some((0, r, Vec::new())).ok_or(None);
    }
    if o.tan_remaining > 0. || o.batches == 0 || o.relocate_to.is_some() || o.work_order.is_some() {
        return Err(None);
    }
    let mut missing = None;
    for row in order(o) {
        if !needed(m, o, row) {
            continue;
        }
        match row_plan(m, o, row, claims) {
            Ok((r, picks)) if usable(r.retained()) => return Ok((row, r, picks)),
            Ok(_) => {}
            Err(id) => missing = missing.or(id),
        }
    }
    Err(missing)
}

pub(crate) fn shortage(m: &Map, i: usize) -> Option<String> {
    let id = next_batch(m, i, |_| true).err().flatten()?;
    let name = missing_label(&m.objects[i], id);
    let claims = Claims::except(m, None, Some(i), None);
    let blocked = claims.describe(id, claims.free_units(m, id));
    Some(blocked.map_or_else(|| format!("Need {name}"), |line| format!("Need {name} / {line}")))
}

fn missing_label(o: &Object, item: usize) -> &'static str {
    match (Station::at(o), item) {
        (Some(Station::Butcher), DEER) => "an animal carcass",
        (Some(Station::Butcher), _) => "a whole catch",
        _ => items::NAMES[item],
    }
}

pub(crate) fn missing(m: &Map, i: usize) -> Option<&'static str> {
    next_batch(m, i, |_| true)
        .err()
        .flatten()
        .map(|item| missing_label(&m.objects[i], item))
}

pub(crate) fn tool(m:&Map,i:usize)->Option<usize>{
    next_batch(m, i, |_| true).ok()?.1.retained()
}
pub(crate) fn ready(m: &Map, i: usize) -> bool {
    next_batch(m, i, |_| true).is_ok()
}

pub(crate) fn plan_worker<T>(
    m: &Map, i: usize, mut plan: impl FnMut(Option<usize>) -> Option<T>,
) -> Option<T> {
    let mut route = None;
    next_batch(m, i, |tool| {
        route = plan(tool);
        route.is_some()
    }).ok()?;
    route
}

#[cfg(test)]
pub(crate) fn finish(m: &mut Map, i: usize, at: Vec3) -> bool {
    finish_worker(m, i, at, |_| true).is_some()
}

pub(crate) fn finish_worker(
    m: &mut Map, i: usize, at: Vec3, equip: impl FnMut(Option<usize>) -> bool,
) -> Option<Option<usize>> {
    // Rack workers bring a physical hide and commit it through load_rack.
    if m.objects.get(i)?.kind == "Tanning Rack" { return None; }
    let (row, r, mut picks) = next_batch(m, i, equip).ok()?;
    let Item(output, amount) = r.out else { return None };
    let wear = if r.reinforces() {
        items::REINFORCED
    } else if items::armor_slot(output).is_some() {
        3
    } else {
        0
    };
    let mut products = (amount, wear, &[][..]);
    if r.station == Station::Butcher {
        let [(source, item, 1)] = picks.as_slice() else { return None };
        let state = match *source {
            Source::Store(p) => storage::ingredient_wear(m, p, *item),
            Source::Gear(_, ref loot) => Some(loot.wear),
            Source::Loose(k) => Some(m.drops[k].loot.wear),
            Source::Hare(k) => harvest::Carcass::Hare(k).loot(m).map(|l| l.wear),
            Source::Debris(k) => harvest::Carcass::Animal(k).loot(m).map(|l| l.wear),
        };
        let Some(state) = state else { return None };
        products = harvest::butcher_yield(*item, state);
    }
    // Consume debris from highest index downward so multi-stock recipes
    // cannot shift the location of a later withdrawal.
    picks.sort_by_key(|(source, _, _)| match source {
        Source::Debris(k) => std::cmp::Reverse(k + 1),
        _ => std::cmp::Reverse(0),
    });
    for (source, item, qty) in picks {
        match source {
            Source::Store(p) => storage::spend_ingredient(m, p, item, qty),
            Source::Gear(p, loot) => {
                let removed = storage::take_gear(m, p, &loot);
                debug_assert!(removed);
            }
            Source::Loose(k) => m.drops[k].loot.qty -= qty,
            Source::Hare(k) => harvest::Carcass::Hare(k).consume(m),
            Source::Debris(k) if item == BONE => {
                // One skeleton fragment bundle represents three bones.
                let at = m.debris.remove(k).position();
                if qty < 3 {
                    harvest::product(m, at, BONE, 3 - qty, 0);
                }
            }
            Source::Debris(k) => harvest::take_haulable_debris(m, k),
        }
    }
    m.drops.retain(|d| d.loot.qty > 0);
    if !keep(&m.objects[i], row) {
        adjust(&mut m.objects[i], row, false);
    }
    if matches!(carry::bag_slot(output), BACKPACK | WAIST) {
        m.drops.push(Drop {
            loot: Loot { item: output, qty: 1, wear: 0, origin: 0, fish: None,
                pack: Some(carry::Pack::new(output)) },
            at: at.to_array(),
            embedded: None,
        });
    } else {
        harvest::product(m, at, output, products.0, products.1);
    }
    for &(id, n) in products.2 { harvest::product(m, at, id, n, 0); }
    if r.offcuts() > 0 {
        harvest::product(m, at, STICK, r.offcuts(), 0);
    }
    Some(r.retained())
}

#[test]
fn drying_survives_save_pause_and_order_changes_without_double_output() {
    let mut m = Map::blank(16);
    m.objects.push(Object::at("Tanning Rack", 2, 0, 0));
    m.objects.push(Object::at("Tanning Rack", 4, 0, 0));
    assert!(adjust(&mut m.objects[0], 0, true));
    assert!(load_rack(&mut m, 0));
    assert_eq!(m.objects[0].batches, 0);
    assert!(!load_rack(&mut m, 0));
    advance_racks(&mut m, TAN_SECONDS / 2.);
    clear(&mut m.objects[0]);
    let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
    advance_racks(&mut m, 0.);
    assert_eq!(m.objects[0].tan_remaining, TAN_SECONDS / 2.);
    assert!(adjust(&mut m.objects[1], 0, true));
    assert!(toggle_keep(&mut m.objects[1], 0));
    assert!(satisfied(&m, &m.objects[1]));
    assert!(!load_rack(&mut m, 1));
    assert!(m.drops.is_empty());
    advance_racks(&mut m, TAN_SECONDS);
    advance_racks(&mut m, TAN_SECONDS);
    assert_eq!(m.drops.len(), 1);
    assert_eq!((m.drops[0].loot.item, m.drops[0].loot.qty), (LEATHER, 1));
    assert!(crate::town_colony::at_station(&m, &m.objects[0], Vec3::from_array(m.drops[0].at)));
}

#[test]
fn bench_skips_missing_retained_tool_and_can_make_an_empty_backpack() {
    let mut m = Map::blank(24);
    let at = Vec3::Z;
    m.objects.push(Object::at("Crafting Bench", 0, 0, 0));
    let row = |output| bench_rows().find(|(_, r)| r.out == Item(output, 1)).unwrap().0;
    let dig = row(DIGGING_STICK);
    let knife = row(KNIFE);
    let backpack = row(BACKPACK);
    for id in [dig, knife, backpack] {
        assert!(adjust(&mut m.objects[0], id, true));
    }
    assert!(reorder(&mut m.objects[0], knife, dig));
    assert!(order(&m.objects[0]).iter().position(|&r| r == dig)
        < order(&m.objects[0]).iter().position(|&r| r == knife));

    for (item, qty) in [(STICK, 2), (ROCK, 1), (CLOTH, 3), (LEATHER, 1)] {
        harvest::product(&mut m, at, item, qty, 0);
    }
    assert!(!available(&m, 0, dig));
    assert!(available(&m, 0, knife));
    assert_eq!(finish_worker(&mut m, 0, at, |tool| tool.is_none()), Some(None));
    assert_eq!(m.drops.last().unwrap().loot.item, KNIFE);
    assert_eq!(count(&m.objects[0], dig), 1);

    assert_eq!(finish_worker(&mut m, 0, at, |tool| tool.is_none()), Some(None));
    let drop = m.drops.last().unwrap();
    assert_eq!(drop.loot.item, BACKPACK);
    assert!(drop.valid());
    assert_eq!(drop.loot.pack, Some(carry::Pack::new(BACKPACK)));

    assert_eq!(finish_worker(&mut m, 0, at, |tool| tool == Some(KNIFE)), Some(Some(KNIFE)));
    assert_eq!(m.objects[0].batches, 0);
}

#[test]
fn butcher_uses_remaining_portions_and_falls_back_to_available_order() {
    let mut m = Map::blank(24);
    m.objects.push(Object::at("Butcher Table", 0, 0, 0));
    m.objects.push(Object::at("Crate", 2, 0, 0));
    assert!(adjust(&mut m.objects[0], 1, true));
    assert!(adjust(&mut m.objects[0], 0, true));
    harvest::product(&mut m, Vec3::Z, DEER, 1, 2);
    let body = m.drops.pop().unwrap().loot;
    let place = storage::Place::Furn(1);
    assert_eq!(storage::stow_loot(&mut m, place, body), Some(1));
    assert!(finish(&mut m, 0, Vec3::Z));
    assert_eq!(storage::ingredient_count(&m, place, DEER), 0);
    assert_eq!(count(&m.objects[0], 1), 1);
    assert!(!finish(&mut m, 0, Vec3::Z));
    assert_eq!(m.drops.iter().map(|d| (d.loot.item, d.loot.qty)).collect::<Vec<_>>(),
        [(MEAT, 5), (HIDE, 1), (BONE, 3), (FAT, 1)]);
    harvest::product(&mut m, Vec3::Z, TURTLE, 1, 0);
    assert!(finish(&mut m, 0, Vec3::Z));
    assert_eq!(m.drops.last().unwrap().loot.item, SHELL);
    assert_eq!(m.objects[0].batches, 0);
}

#[test]
fn keep_planks_pauses_for_hauling_then_resumes_after_use() {
    let mut m = Map::blank(24);
    m.objects.push(Object::at("Sawbench", 0, 0, 0));
    m.objects.push(Object::at("Crate", 2, 0, 0));
    let place = storage::Place::Furn(1);
    let at = m.frame(&m.objects[0]).transform_point(m.objects[0].center()
        .with_y(crate::town_land::placement_y(&m, &m.objects[0])));
    m.objects[0].keep_stock[0] = true;
    assert!(adjust(&mut m.objects[0], 0, true));
    assert!(reorder(&mut m.objects[0], 0, 1));
    harvest::product(&mut m, at, LOG, 2, 0);
    assert!(finish(&mut m, 0, at));
    let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
    assert_eq!(stock(&m, &m.objects[0], 0), (0, 4));
    assert!(!finish(&mut m, 0, at));
    let boards = m.drops.remove(1).loot;
    assert_eq!(storage::stow_loot(&mut m, place, boards), Some(4));
    assert!(!ready(&m, 0));
    storage::spend_ingredient(&mut m, place, PLANK, 4);
    assert!(ready(&m, 0));
    clear(&mut m.objects[0]);
    assert!(!ready(&m, 0));
}

#[test]
fn sawbench_saves_both_orders_and_spends_each_piece_once() {
    let mut m = Map::blank(24);
    m.objects.push(Object::at("Sawbench", 0, 0, 0));
    m.objects.push(Object::at("Crate", 2, 0, 0));
    assert!(crafting(&m.objects[0]));
    assert!(adjust(&mut m.objects[0], 1, true));
    assert!(adjust(&mut m.objects[0], 0, true));
    assert!(!finish(&mut m, 0, Vec3::Z));
    harvest::product(&mut m, Vec3::Z, LOG, 1, 0);
    let log = m.drops.pop().unwrap().loot;
    let place = storage::Place::Furn(1);
    assert_eq!(storage::stow_loot(&mut m, place, log), Some(1));
    let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
    assert_eq!(selected(&m.objects[0]), 1);
    assert!(finish(&mut m, 0, Vec3::Z));
    assert_eq!(storage::ingredient_count(&m, place, LOG), 0);
    assert_eq!(count(&m.objects[0], 1), 1);
    let planks = |map: &Map| map.drops.iter().filter(|d| d.loot.item == PLANK).map(|d| d.loot.qty).sum::<u16>();
    assert_eq!(planks(&m), PLANKS_PER_LOG);
    assert_eq!(m.drops.iter().filter(|d| d.loot.item == STICK).map(|d| d.loot.qty).sum::<u16>(), 4);
    assert!(finish(&mut m, 0, Vec3::Z));
    assert_eq!(m.objects[0].batches, 0);
    assert_eq!(planks(&m), PLANKS_PER_LOG - 1);
    assert_eq!(m.drops.iter().filter(|d| d.loot.item == STICK).map(|d| d.loot.qty).sum::<u16>(), 12);
    assert!(!finish(&mut m, 0, Vec3::Z));
}

#[test]
fn meat_orders_use_one_raw_portion_and_age_on_ground() {
    let mut m = Map::blank(24);
    let mut o = Object::at("Firepit", 1, 0, 0);
    o.cook_meat = true;
    o.batches = 2;
    m.objects.push(o);
    m.colony.stock[2] = 1;
    let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
    assert!(finish(&mut m, 0, Vec3::ZERO));
    assert!(!finish(&mut m, 0, Vec3::ZERO));
    assert_eq!(m.colony.stock[2], 0);
    for hour in 1..=48 {
        storage::age_supplies(&mut m, hour % 12 == 0);
    }
    let l = &m.drops[0].loot;
    assert_eq!((l.item, l.qty, l.wear), (COOKED_MEAT, 1, 48));
    assert!(m.drops[0].valid());
}

#[test]
fn kitchen_orders_survive_reload_and_recheck_every_stack() {
    let mut m = Map::blank(24);
    for kind in ["Grain Grinder", "Firepit", "Stove", "Fireplace"] {
        let mut o = Object::at(kind, m.objects.len() as i32, 0, 0);
        o.batches = 1;
        m.objects.push(o);
    }
    let at = Vec3::X * 5.;
    m.colony.stock[1] = 2;
    assert!(finish(&mut m, 0, at));
    assert_eq!(m.colony.stock[1], 0);
    assert_eq!(missing(&m, 1), Some(items::NAMES[STICK]));
    harvest::product(&mut m, Vec3::Z, STICK, 1, 0);
    assert!(ready(&m, 1) && ready(&m, 2) && ready(&m, 3));
    let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
    m.plan.forbidden.insert([0, 1]);
    assert!(!finish(&mut m, 1, at));
    assert_eq!(m.drops.len(), 2);
    m.plan.forbidden.clear();
    assert!(finish(&mut m, 1, at));
    assert!(!finish(&mut m, 2, at));
    assert_eq!((m.objects[1].batches, m.objects[2].batches), (0, 1));
    assert_eq!(m.drops.len(), 1);
    assert_eq!((m.drops[0].loot.item, m.drops[0].loot.qty), (BREAD, 2));
}

#[test]
fn kitchen_cancel_and_mixed_storage_keep_exact_quantities() {
    let mut m = Map::blank(24);
    m.objects.push(Object::at("Stove", 0, 0, 0));
    m.objects.push(Object::at("Crate", 2, 0, 0));
    let place = storage::Place::Furn(1);
    let at = Vec3::Z;
    harvest::product(&mut m, at, FLOUR, 2, 0);
    let flour = m.drops.pop().unwrap().loot;
    assert_eq!(storage::stow_loot(&mut m, place, flour), Some(2));
    harvest::product(&mut m, at, STICK, 2, 0);
    m.objects[0].batches = 2;
    assert!(ready(&m, 0));
    m.objects[0].batches = 0;
    assert!(!finish(&mut m, 0, at));
    assert_eq!(storage::ingredient_count(&m, place, FLOUR), 2);
    m.objects[0].batches = 2;
    assert!(finish(&mut m, 0, at));
    assert_eq!(storage::ingredient_count(&m, place, FLOUR), 1);
    assert_eq!(m.drops[0].loot.qty, 1);
    assert!(finish(&mut m, 0, at));
    assert_eq!(storage::ingredient_count(&m, place, FLOUR), 0);
    assert_eq!(m.objects[0].batches, 0);
    assert_eq!(m.drops.len(), 2);
    assert!(
        m.drops
            .iter()
            .all(|d| d.loot.item == BREAD && d.loot.qty == 2)
    );
}

#[test]
fn station_rows_save_priority_and_skip_missing_batches() {
    let mut m = Map::blank(24);
    let mut stove = Object::at("Stove", 0, 0, 0);
    stove.batches = 6;
    assert_eq!((count(&stove, 0), count(&stove, 1)), (6, 0));
    assert!(!adjust(&mut stove, 1, false));
    assert!(adjust(&mut stove, 1, true));
    assert!(adjust(&mut stove, 1, true));
    assert!(adjust(&mut stove, 0, false));
    assert!(reorder(&mut stove, 1, 0));
    m.objects.push(stove);
    let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
    assert_eq!(order(&m.objects[0]), [1, 0]);
    assert_eq!((count(&m.objects[0], 0), count(&m.objects[0], 1)), (5, 2));
    m.colony.stock[2] = 1;
    for id in [FLOUR, STICK] {
        harvest::product(&mut m, Vec3::ZERO, id, 1, 0);
    }
    assert!(finish(&mut m, 0, Vec3::ZERO));
    assert_eq!(m.drops.last().unwrap().loot.item, COOKED_MEAT);
    assert_eq!(missing(&m, 0), None);
    assert!(finish(&mut m, 0, Vec3::ZERO));
    assert_eq!(m.drops.last().unwrap().loot.item, BREAD);
    assert_eq!((count(&m.objects[0], 0), count(&m.objects[0], 1)), (4, 1));
    assert_eq!(missing(&m, 0), Some(items::NAMES[MEAT]));
    clear(&mut m.objects[0]);
    assert_eq!((count(&m.objects[0], 0), count(&m.objects[0], 1)), (0, 0));
    assert_eq!(order(&m.objects[0]), [1, 0]);
    let mut mill = Object::at("Grain Grinder", 0, 0, 0);
    assert!(adjust(&mut mill, 1, true));
    assert_eq!(item(&mill, 1), Some(BONE_DUST));
    assert!(reorder(&mut mill, 0, 1));
}
