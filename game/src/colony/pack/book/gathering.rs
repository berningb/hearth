use super::*;
use town_colony::tools::{Source, SupplyWalk, supplies};
use town_storage::{self as storage, Place};

#[derive(Default)]
pub(super) struct Access {
    routes: Box<town_colony::Routes>,
    origin: Option<(u64, IVec3)>,
    reachable: Vec<(Source, IVec2, bool)>,
}

#[derive(Clone)]
pub(super) struct Bundle {
    source: Source,
    row: usize,
    loot: Loot,
}

pub(super) struct Trip {
    path: SupplyWalk,
    revision: u64,
    bundle: Bundle,
    count: u16,
    pub(super) label: String,
}

impl Bundle {
    fn pack(&self, f: &mut Fighter, count: u16) -> Result<(), &'static str> {
        let unit = Loot {
            qty: 1,
            ..self.loot.clone()
        };
        for _ in 0..count {
            if f.receive_loot(unit.clone(), None).is_none()
                && !(0..2).any(|id| {
                    f.wearing_bag(carry::icon(id)) && f.put_in(id, unit.clone()).is_some()
                })
            {
                return Err("Make room to carry materials");
            }
        }
        Ok(())
    }

    fn take(&self, m: &mut Map, from: Vec3, count: u16) -> bool {
        // Another job can claim this row while the crafter is walking.
        let claims = town_colony::tools::Claims::read(m);
        let locked = match self.source {
            Source::Store(place) => claims.held(self.source, self.loot.item)
                .saturating_sub(storage::contents(m, place).into_iter()
                    .filter(|(row, l)| *row < self.row && l.item == self.loot.item)
                    .map(|(_, l)| u32::from(l.qty)).sum()),
            Source::Stockpile(_) => claims.locked(town_colony::tools::Lot::Drop(self.row), self.loot.item),
        };
        if u32::from(count) + locked > u32::from(self.loot.qty) { return false; }
        match self.source {
            Source::Store(place) => {
                storage::access(m, place, from).is_some()
                    && !crate::settlement::forbidden(m, storage::anchor(m, place).to_array())
                    && storage::take_bundle(m, place, self.row, &self.loot, count)
            }
            Source::Stockpile(at) => {
                if !supplies(m, false).any(|(i, p)| i == self.row && p == at) {
                    return false;
                }
                let d = &mut m.drops[self.row];
                if d.loot != self.loot
                    || Vec3::from_array(d.at).distance_squared(from) > 2.25 * 2.25
                {
                    return false;
                }
                d.loot.qty -= count;
                if d.loot.qty == 0 {
                    m.drops.remove(self.row);
                }
                true
            }
        }
    }
}

impl Stock {
    // Stage the whole carry load before the first step. Live inventory changes
    // only one bundle at a time, after reaching its actual source.
    pub(super) fn gather(
        &self,
        f: &Fighter,
        r: &Recipe,
        qty: u16,
    ) -> Result<(Option<Fighter>, Option<(Bundle, u16)>), &'static str> {
        let used = self.allocate(r, qty).ok_or("Missing materials")?;
        let mut packed = None;
        let mut first = None;
        for (src, _, count, _) in used.entries {
            if let From::Stored(i) = src {
                let bundle = &self.stores[i];
                bundle.pack(packed.get_or_insert_with(|| f.clone()), count)?;
                if first.is_none() {
                    first = Some((bundle.clone(), count));
                }
            }
        }
        Ok((packed, first))
    }
}

impl Book {
    pub(super) fn available_stock(&mut self, y: &Yard, t: &Town, source: Filter) -> Stock {
        let mut stock = Stock::read(y, source);
        if self.production.is_some() || source != Filter::All {
            return stock;
        }
        let m = &t.map;
        let f = &y.f[0];
        let access = &mut self.supplies;
        let origin = (t.revision, f.p.floor().as_ivec3());
        if access.origin != Some(origin) {
            access.origin = Some(origin);
            access.reachable.clear();
        }
        let claims = town_colony::tools::Claims::read(m);
        let mut rows = Vec::new();
        for place in storage::stores(m).filter(|p| *p != Place::Base) {
            let at = storage::anchor(m, place);
            if crate::settlement::forbidden(m, at.to_array()) {
                continue;
            }
            for (row, loot) in storage::contents(m, place) {
                rows.push((
                    at,
                    Bundle {
                        source: Source::Store(place),
                        row,
                        loot,
                    },
                ));
            }
        }
        let mut held = Vec::<(Source,usize,u32)>::new();
        for (row, at) in supplies(m, false) {
            rows.push((
                at,
                Bundle {
                    source: Source::Stockpile(at),
                    row,
                    loot: m.drops[row].loot.clone(),
                },
            ));
        }
        rows.sort_by_key(|(at, _)| (*at - f.p.xz().floor().as_ivec2()).length_squared());
        for (at, b) in rows {
            let id = b.loot.item;
            if id >= stock.counts.len() || f.favorite(id) || b.loot.pack.is_some() {
                continue;
            }
            let reachable = access
                .reachable
                .iter()
                .find(|(s, a, _)| *s == b.source && *a == at)
                .map(|v| v.2)
                .unwrap_or_else(|| {
                    let ok = SupplyWalk::plan(m, &mut access.routes, t.revision, f.p, b.source)
                        .is_some();
                    access.reachable.push((b.source, at, ok));
                    ok
                });
            if !reachable {
                continue;
            }
            let free = if matches!(b.source, Source::Stockpile(_)) {
                claims.free_drop(m, b.row) as u16
            } else if claims.empty() {
                b.loot.qty
            } else {
                let pos = held.iter().position(|(s, item, _)| *s == b.source && *item == id)
                    .unwrap_or_else(|| {
                        held.push((b.source, id, claims.held(b.source, id)));
                        held.len() - 1
                    });
                let locked = &mut held[pos].2;
                let used = u32::from(b.loot.qty).min(*locked);
                *locked -= used;
                b.loot.qty - used as u16
            };
            if free == 0 { continue; }
            stock.entries.push((
                From::Stored(stock.stores.len()),
                id,
                free,
                b.loot.wear,
            ));
            stock.counts[id] += u32::from(free);
            stock.stores.push(b);
        }
        stock
    }

    pub(super) fn fetching(&mut self, y: &mut Yard, t: &mut Town, index: usize, dt: f32) -> bool {
        if self.paused || !self.activate_next(y.f[0].p) { return false; }
        match self.fetch_step(y, t, index, dt) {
            Ok(active) => active,
            Err(reason) => {
                self.paused = true;
                self.message = reason.into();
                true
            }
        }
    }

    fn fetch_step(
        &mut self,
        y: &mut Yard,
        t: &mut Town,
        index: usize,
        dt: f32,
    ) -> Result<bool, &'static str> {
        let Some(order) = self.orders.front().map(|a| &a.task) else {
            return Ok(false);
        };
        if order.gathered || order.source != Filter::All || self.production.is_some() {
            return Ok(false);
        }
        let f = &y.f[0];
        if f.hp <= 0 || f.hp < order.hp || f.p.distance_squared(order.start) > 0.04 {
            return Err("Crafting interrupted");
        }
        if dt <= 0. {
            return Ok(true);
        }
        if order.walk.is_none()
            && Stock::read(y, Filter::All).limit(&self.recipes()[order.recipe]) >= order.qty
        {
            self.orders.current_mut().unwrap().gathered = true;
            return Ok(false);
        }
        if order
            .walk
            .as_ref()
            .is_none_or(|trip| trip.revision != t.revision)
        {
            let (id, qty) = (order.recipe, order.qty);
            let stock = self.available_stock(y, t, Filter::All);
            let r = &self.recipes()[id];
            availability(y, &stock, r, Stations::default(), false, qty)?;
            let Some((bundle, count)) = stock.gather(f, r, qty)?.1 else {
                self.orders.current_mut().unwrap().gathered = true;
                return Ok(false);
            };
            let path = SupplyWalk::plan(
                &t.map,
                &mut self.supplies.routes,
                t.revision,
                f.p,
                bundle.source,
            )
            .ok_or("Storage unreachable")?;
            let name = match bundle.source {
                Source::Store(Place::Furn(i)) => t.map.objects[i].kind.as_str(),
                Source::Store(Place::Cart(_)) => "Cart",
                _ => "Stockpile",
            };
            let label = format!(
                "Fetch {} {} from {}",
                count,
                items::NAMES[bundle.loot.item],
                name
            );
            let p = t.map.objects[index]
                .person
                .as_mut()
                .ok_or("Crafter unavailable")?;
            p.cancel();
            self.orders.current_mut().unwrap().walk = Some(Trip {
                path,
                revision: t.revision,
                bundle,
                count,
                label,
            });
        }
        let order = self.orders.current_mut().unwrap();
        let trip = order.walk.as_mut().unwrap();
        let p = t.map.objects[index]
            .person
            .as_mut()
            .ok_or("Crafter unavailable")?;
        let mobility = f.walk_factor();
        if mobility <= 0. {
            return Err("Cannot walk to storage");
        }
        let arrived = trip.path.advance(p, dt, mobility);
        order.start = p.position;
        y.f[0].p = p.position;
        y.f[0].yaw = p.heading;
        if arrived {
            let mut next = y.f[0].clone();
            trip.bundle.pack(&mut next, trip.count)?;
            if !trip.bundle.take(&mut t.map, next.p, trip.count) {
                return Err("Storage changed. Craft again.");
            }
            y.f[0] = next;
            t.map.objects[index].person.as_mut().unwrap().equipment =
                Equipment::capture(&y.f[0], y.selected);
            t.revision += 1;
            order.walk = None;
            y.nearby.clear();
        }
        Ok(true)
    }
}
