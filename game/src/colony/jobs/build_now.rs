use super::*;
use crate::{settlement::forbidden, town_pack::book::{build_cost, construction_cost}, town_storage as storage};

pub(crate) fn blueprint_at(m: &Map, at: [i32; 2]) -> Option<usize> {
    m.plan
        .blueprints
        .iter()
        .position(|site| site.pos().to_array() == at)
}

fn footprint(o: &Object) -> impl Iterator<Item = IVec2> + '_ {
    let last = o.last_cell();
    (o.x..=last.x).flat_map(move |x| (o.z..=last.y).map(move |z| ivec2(x, z)))
}

fn supported_site(m: &Map, o: &Object) -> bool {
    if crate::items::pickup(&o.kind).is_some()
        || !m.inside(o.pos())
        || !m.inside(o.last_cell())
        || footprint(o).any(|at| forbidden(m, at.to_array()))
    {
        return false;
    }
    if crate::town::fixture(&o.kind)
        && m.objects.iter().any(|b| {
            o.kind == b.kind
                && o.mine_floor == b.mine_floor
                && o.group == b.group
                && o.level == b.level
                && o.pos() == b.pos()
                && o.yaw == b.yaw
        })
    {
        return false;
    }
    if o.build_brush {
        return crate::construction::needed(m, o);
    }
    if o.group != 0
        && !m
            .objects
            .iter()
            .any(|b| b.group == o.group && crate::town::home(b))
    {
        return false;
    }
    m.allowed(o)
        && (o.mine_floor.is_some()
            || o.level > 0
            || o.group != 0
            || footprint(o).all(|at| {
                m.water_depth(at) == 0 && m.tile(at.x, at.y).height == m.tile(o.x, o.z).height
            }))
}

pub(crate) fn queue_blueprint(m: &mut Map, mut site: Object) -> Result<(), &'static str> {
    if construction_cost(&site.kind).is_none() {
        return Err("This piece has no construction recipe");
    }
    if !supported_site(m, &site) {
        return Err("Choose a clear, level ground site");
    }
    if m.plan.blueprints.iter().any(|o| {
        if o.level != site.level || o.mine_floor != site.mine_floor {
            return false;
        }
        if site.build_brush || o.build_brush {
            return o.pos() == site.pos() && o.kind == site.kind && o.yaw == site.yaw;
        }
        footprint(o).any(|at| at.cmpge(site.pos()).all() && at.cmple(site.last_cell()).all())
    }) {
        return Err("Another blueprint overlaps that site");
    }
    site.work_order = None;
    site.build_step = Some(0);
    site.build_paid.clear();
    m.plan.plans.insert(site.pos().to_array());
    m.plan.blueprints.push(site);
    Ok(())
}

pub(crate) fn cancel_builds(m: &mut Map, contains: impl Fn([i32; 2]) -> bool) {
    for i in (0..m.plan.blueprints.len()).rev() {
        if contains(m.plan.blueprints[i].pos().to_array()) {
            refund(m, i);
        }
    }
    for p in m.objects.iter_mut().filter_map(|o| o.person.as_mut()) {
        if p.job()
            .is_some_and(|j| j.action == BuildAt && contains(j.at.to_array()))
        {
            p.cancel();
        }
    }
}

#[derive(Clone, Copy)]
enum Source {
    Store(storage::Place),
    Drop(usize),
    Debris(usize, u16),
}

type Payment = Vec<(Source, usize, u16)>;

// Match the Storage panel's physical stockpiles as well as its bins.
// Both quotes and strike payments use this same list of allowed sources.
fn sources(m: &Map, item: usize) -> impl Iterator<Item = (Source, u32)> + '_ {
    let stores = storage::stores(m).filter_map(move |store| {
        let qty = storage::ingredient_count(m, store, item);
        (qty > 0 && !forbidden(m, storage::anchor(m, store).to_array()))
            .then_some((Source::Store(store), qty))
    });
    let stocked = move |at: Vec3| {
        let cell = tile(at).to_array();
        m.plan.zone_at(cell).is_some() && !forbidden(m, cell)
    };
    let drops = m.drops.iter().enumerate().filter_map(move |(i, d)| {
        (d.loot.item == item && d.embedded.is_none() && d.valid()
            && stocked(Vec3::from_array(d.at)))
            .then_some((Source::Drop(i), u32::from(d.loot.qty)))
    });
    let debris = crate::town_harvest::haulable_debris(m).filter_map(move |(i, at, loot)| {
        (loot.item == item && stocked(at))
            .then_some((Source::Debris(i, loot.qty), u32::from(loot.qty)))
    });
    stores.chain(drops).chain(debris)
}

impl Source {
    fn lot(self) -> tools::Lot {
        match self {
            Self::Store(place) => tools::Lot::Store(place),
            Self::Drop(k) => tools::Lot::Drop(k),
            Self::Debris(k, _) => tools::Lot::Debris(k),
        }
    }
}

// Reserve exactly the unpaid bill. If supplies disappear, do not hold a
// partial bill forever while another ready builder could finish their site.
pub(super) fn reserve<'a>(m: &Map, at: IVec2, owner: &'a str, claims: &mut tools::Claims<'a>) {
    let Some(site) = blueprint_at(m, at.to_array()).and_then(|i| m.plan.blueprints.get(i)) else { return };
    let Ok(picks) = supplies(m, &site.kind, 1, &site.build_paid, 4, claims) else { return };
    for (src, item, n) in picks {
        let origin = match src {
            Source::Store(place) => storage::anchor(m, place),
            Source::Drop(k) => tile(Vec3::from_array(m.drops[k].at)),
            Source::Debris(k, _) => tile(m.debris[k].position()),
        };
        claims.add(src.lot(), item, n.into(), owner, origin);
    }
}

pub(crate) struct BuildStock {
    stored: [u32; crate::items::NAMES.len()],
    free: [u32; crate::items::NAMES.len()],
}

impl BuildStock {
    pub(crate) fn read(m: &Map, keys: &[&str]) -> Self {
        Self::excluding(m, keys, None, None)
    }

    fn excluding(m: &Map, keys: &[&str], except: Option<IVec2>, switching: Option<usize>) -> Self {
        let holds = tools::Claims::except(m, except, None, switching);
        let mut free = [0u32; crate::items::NAMES.len()];
        let mut stored = free;
        let mut counted = [false; crate::items::NAMES.len()];
        for key in keys {
            for &(id, _) in construction_cost(key).unwrap_or_default() {
                if counted[id] { continue; }
                counted[id] = true;
                for (src, qty) in sources(m, id) {
                    stored[id] = stored[id].saturating_add(qty);
                    free[id] = free[id].saturating_add(qty.saturating_sub(holds.locked(src.lot(), id)));
                }
            }
        }
        Self { stored, free }
    }

    pub(crate) fn for_site(m: &Map, site: &Object) -> Self {
        Self::excluding(m, &[&site.kind], Some(site.pos()), None)
    }

    pub(crate) fn stored(&self, id: usize) -> u32 {
        self.stored[id]
    }

    pub(crate) fn available(&self, id: usize) -> u32 { self.free[id] }

    pub(crate) fn allows(&self, key: &str) -> bool {
        key == "Open wall" || construction_cost(key).is_some_and(|cost|
            cost.iter().all(|&(id, n)| self.free[id] >= u32::from(n)))
    }

    fn shortage(&self, site: &Object) -> Option<String> {
        let Some(cost) = build_cost(&site.kind, &site.build_paid) else {
            return Some("Construction recipe unavailable".into());
        };
        for &(id, qty) in cost {
            let paid = site.build_paid.iter().find(|p| p.0 == id).map_or(0, |p| p.1);
            let missing = u32::from(qty.saturating_sub(paid)).saturating_sub(self.free[id]);
            if missing > 0 {
                return Some(format!("Need {missing} {} in storage", crate::items::NAMES[id]));
            }
        }
        None
    }
}

fn supplies(m: &Map, kind: &str, units: u16, paid: &[(usize, u16)], stage: u8, claims: &tools::Claims<'_>) -> Result<Payment, String> {
    let Some(cost) = build_cost(kind, paid) else {
        return Err("Construction recipe unavailable".into());
    };
    let mut picks = Vec::new();
    for &(item, required) in cost {
        let total = required.checked_mul(units).ok_or("Too many pieces")?;
        // Each of three strikes commits a quarter, rounded up to whole units.
        let due = (u32::from(total) * u32::from(stage)).div_ceil(4) as u16;
        let credit = paid.iter().find(|p| p.0 == item).map_or(0, |p| p.1);
        let mut remaining = due.saturating_sub(credit);
        if remaining == 0 { continue; }
        let mut take = |source: Source, quantity: u32| {
            let quantity = quantity.saturating_sub(claims.locked(source.lot(), item));
            let used = u32::from(remaining).min(quantity) as u16;
            if used > 0 {
                picks.push((source, item, used));
                remaining -= used;
            }
            remaining == 0
        };
        if sources(m, item).any(|(source, n)| take(source, n)) {
            continue;
        }
        return Err(format!("Need {remaining} {}", crate::items::NAMES[item]));
    }
    Ok(picks)
}

pub(crate) fn build_blocker(m: &Map, index: usize) -> Option<String> {
    blocker_for(m, index, None)
}

// An explicit switch releases only this builder's unpaid reservation.
pub(super) fn blocker_for(m: &Map, index: usize, switching: Option<usize>) -> Option<String> {
    let Some(site) = m.plan.blueprints.get(index) else {
        return Some("Blueprint unavailable".into());
    };
    if !supported_site(m, site) {
        return Some("Site unavailable".into());
    }
    let stock = BuildStock::excluding(m, &[&site.kind], Some(site.pos()), switching);
    let reason = stock.shortage(site)?;
    for &(item, required) in build_cost(&site.kind, &site.build_paid).unwrap_or_default() {
        let paid = site.build_paid.iter().find(|p| p.0 == item).map_or(0, |p| p.1);
        if u32::from(required.saturating_sub(paid)) > stock.available(item)
            && stock.stored(item) > stock.available(item)
            && let Some(detail) = tools::Claims::except(m, Some(site.pos()), None, switching)
                .describe(item, stock.available(item))
        {
            return Some(format!("{reason} / {detail}"));
        }
    }
    Some(reason)
}

pub(crate) fn direct_build(m: &mut Map, actor: usize, target: usize) -> Result<String, String> {
    if let Some(reason) = blocker_for(m, target, Some(actor)) {
        return Err(reason);
    }
    let object = m
        .objects
        .get(actor)
        .filter(|o| o.kind == "Villager" && !o.dead() && !o.undead())
        .ok_or("Select a living villager")?;
    let mut worker = object
        .person
        .clone()
        .unwrap_or_else(|| Box::new(Person::new(m, object, actor)));
    if worker.controlled || worker.drafted {
        return Err("Use an undrafted villager in settlement view".into());
    }
    let blueprint = &m.plan.blueprints[target];
    let job = Job {
        action: BuildAt,
        at: blueprint.pos(),
    };
    if worker.job() == Some(job) {
        if worker.issued { return Err("Already assigned".into()); }
        worker.issued = true;
        worker.stay = false;
        let notice = format!("{} · Building {}", worker.name, blueprint.kind);
        m.objects[actor].person = Some(worker);
        return Ok(notice);
    }
    let mut routes = Routes::default();
    routes.rebuild(m, 0);
    let (supplies,from)=tools::trip(m,&worker,&routes,BuildAt).ok_or("Need a reachable hammer")?;
    let path = routes
        .build_path(m, from, blueprint)
        .ok_or("No route to blueprint")?;
    let notice = format!("{} · Building {}", worker.name, blueprint.kind);
    for (index, site_worker) in m
        .objects
        .iter_mut()
        .enumerate()
        .filter_map(|(i, o)| o.person.as_mut().map(|p| (i, p)))
    {
        if index != actor && site_worker.job() == Some(job) {
            site_worker.cancel();
        }
    }
    designated::drop_cargo(m, &mut worker);
    resume(&mut worker, &m.plan.blueprints[target]);
    supplies.start(&mut worker,path);
    worker.issued = true;
    worker.stay = false;
    m.objects[actor].person = Some(worker);
    Ok(notice)
}

pub(super) fn reach(m: &Map, site: &Object) -> impl Fn(Vec3) -> bool + use<> {
    let frame = m.frame(site);
    let base = m.base(site);
    let lo = site.pos();
    let hi = site.last_cell();
    let edge = crate::town::fixture(&site.kind) || site.kind == "Railing";
    let normal = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X][site.yaw.rem_euclid(4) as usize];
    move |pos| {
        let local = frame.rotation.inverse() * (pos - frame.translation);
        let cell = tile(local);
        if (local.y - base).abs() > 0.47 {
            return false;
        }
        if edge {
            return cell == lo || cell == lo + normal;
        }
        (lo - cell).max(cell - hi).max(IVec2::ZERO).element_sum() == 1
    }
}

pub(super) fn face(m: &Map, at: IVec2, position: Vec3) -> Vec2 {
    let Some(i) = blueprint_at(m, at.to_array()) else {
        return center(at) - position.xz();
    };
    let site = &m.plan.blueprints[i];
    let frame = m.frame(site);
    let local = frame.rotation.inverse() * (position - frame.translation);
    let mut point = center(tile(local).clamp(site.pos(), site.last_cell()));
    if crate::town::fixture(&site.kind) || site.kind == "Railing" {
        point +=
            [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X][site.yaw.rem_euclid(4) as usize] * 0.5;
    }
    frame.transform_point(vec3(point.x, 0., point.y)).xz() - position.xz()
}

fn resume(p: &mut Person, site: &Object) {
    p.assign(Job {
        action: BuildAt,
        at: site.pos(),
    });
    let completed = site
        .build_step
        .and_then(|step| step.checked_sub(1))
        .and_then(|i| BUILD_HITS.get(i as usize))
        .copied()
        .unwrap_or(0.);
    p.actions.advance(BuildAt.seconds() * completed);
}

pub(super) fn plan(m: &Map, p: &mut Person, routes: &Routes, taken: &HashSet<IVec2>) -> bool {
    if m.plan.blueprints.is_empty()
        || !p.allows(p.build_priority)
        || p.stock_carry.is_some()
        || p.sleep_time(m)
        || p.stay
        || p.controlled
        || p.drafted
    {
        return false;
    }
    let mut seen = HashSet::new();
    let mut sites: Vec<_> = m
        .plan
        .blueprints
        .iter()
        .enumerate()
        .filter(|(_, o)| seen.insert(o.pos()) && !taken.contains(&o.pos()))
        .collect();
    sites.sort_by_key(|(_, o)| (o.pos() - tile(p.position)).length_squared());
    // Establish the passage before its adjoining wall. Keep the wall immediately
    // after the gate so a shortage or blocked approach never stalls the line.
    if let Some((_, wall)) = sites.first()
        && wall.kind == "Palisade"
        && let Some(index) = sites.iter().position(|(_, gate)| {
            if gate.kind != "Gate" { return false; }
            let axis = if gate.w >= gate.d { IVec2::X } else { IVec2::Y };
            wall.pos() == gate.pos() - axis || wall.pos() == gate.last_cell() + axis
        })
    {
        sites[..=index].rotate_right(1);
    }
    let keys: Vec<_> = sites.iter().map(|(_, site)| site.kind.as_str()).collect();
    let stock = BuildStock::read(m, &keys);
    for (i, site) in sites {
        if stock.shortage(site).is_some() || !supported_site(m, site) {
            continue;
        }
        if m.objects
            .iter()
            .filter_map(|o| o.person.as_ref())
            .any(|other| {
                other
                    .job()
                    .is_some_and(|j| j.action == BuildAt && j.at == site.pos())
            })
        {
            continue;
        }
        if m.colony.watch_mode && site.build_paid.is_empty() && m.colony.watch_lot.is_some_and(|[x,z,w,d]|
            (x..x+w).contains(&site.x) && (z..z+d).contains(&site.z)) { continue; }
        let Some((supplies,from))=tools::trip(m,p,routes,BuildAt) else {return false;};
        let Some(path) = routes.build_path(m, from, &m.plan.blueprints[i]) else {
            continue;
        };
        resume(p, site);
        supplies.start(p,path);
        return true;
    }
    false
}

pub(super) fn refresh(m: &Map, p: &mut Person, routes: &Routes) {
    if !p.pickups.is_empty() {p.cancel();return;}
    let Some(job) = p.job() else { return };
    let path = blueprint_at(m, job.at.to_array())
        .and_then(|i| routes.build_path(m, p.position, &m.plan.blueprints[i]));
    if let Some(path) = path {
        p.path = path;
    } else {
        p.cancel();
    }
}

pub(super) fn valid(m: &Map, p: &Person, at: IVec2) -> bool {
    !p.controlled
        && !p.drafted
        && !p.stay
        && (p.issued || p.build_priority > 0)
        && blueprint_at(m, at.to_array()).is_some_and(|i| {
            let site = &m.plan.blueprints[i];
            supported_site(m, site) && (!p.path.is_empty() || reach(m, site)(p.position))
        })
}

pub(super) fn complete(
    m: &mut Map,
    at: IVec2,
    position: Vec3,
    selected: &mut Option<usize>,
    edit: &mut Edit,
) -> Result<String, String> {
    let index = blueprint_at(m, at.to_array()).ok_or("Blueprint unavailable")?;
    let site = &m.plan.blueprints[index];
    if !supported_site(m, site) || !reach(m, site)(position) {
        return Err("Site unavailable".into());
    }
    if !site.build_brush
        && !crate::town::fixture(&site.kind)
        && m.objects
            .iter()
            .filter(|o| !o.dead())
            .filter_map(|o| o.person.as_ref())
            .any(|other| {
                let frame = m.frame(site);
                let cell = tile(frame.rotation.inverse() * (other.position - frame.translation));
                (other.position.y - m.base(site)).abs() < 0.45 && site.contains(cell)
            })
    {
        return Err("Site occupied".into());
    }
    let name = crate::town_ui::card_name(&site.kind).to_owned();
    let mut next = crate::editor::building::assemble(m, site)?;
    next.plan.blueprints.remove(index);
    if blueprint_at(&next, at.to_array()).is_none() {
        next.plan.plans.remove(&at.to_array());
    }
    // Structural edits can replace walls or floors before a selected actor.
    if site.build_brush || crate::town::fixture(&site.kind) || crate::town::home(site) {
        let remap = |i: usize| {
            let old = m.objects.get(i)?;
            next.objects.iter().position(|o| o == old)
        };
        *selected = selected.and_then(remap);
        if let Some(player) = &mut edit.player
            && let Some(i) = remap(player.index)
        {
            player.index = i;
        }
        edit.multi.clear();
        edit.section = None;
        edit.wall = None;
        edit.corner = None;
        let links: Vec<_> = next
            .objects
            .iter()
            .filter_map(|o| o.person.as_ref())
            .map(|p| {
                (
                    p.bed.and_then(remap),
                    p.cooking_at().is_some_and(|i| remap(i) != Some(i)),
                )
            })
            .collect();
        for (p, (bed, cancel)) in next
            .objects
            .iter_mut()
            .filter_map(|o| o.person.as_mut())
            .zip(links)
        {
            p.bed = bed;
            if cancel {
                p.cancel();
            }
        }
    }
    *m = next;
    Ok(name)
}

pub(crate) fn pay_build(m: &mut Map, kind: &str, units: u16, paid: &[(usize, u16)]) -> Result<(), String> {
    let picks = supplies(m, kind, units, paid, 4, &tools::Claims::read(m))?;
    spend(m, picks);
    Ok(())
}

pub(super) fn pay_strike(m: &mut Map, index: usize, stage: u8) -> Result<(), String> {
    let site = &m.plan.blueprints[index];
    if stage <= site.build_step.unwrap_or(0) { return Ok(()); }
    // Stock may have changed while the builder was walking.
    if let Some(reason) = build_blocker(m, index) { return Err(reason); }
    let picks = supplies(m, &site.kind, 1, &site.build_paid, stage, &tools::Claims::except(m, Some(site.pos()), None, None))?;
    let site = &mut m.plan.blueprints[index];
    for &(_, item, qty) in &picks {
        if let Some(entry) = site.build_paid.iter_mut().find(|p| p.0 == item) {
            entry.1 += qty;
        } else {
            site.build_paid.push((item, qty));
        }
    }
    site.build_step = Some(stage);
    spend(m, picks);
    Ok(())
}

fn refund(m: &mut Map, index: usize) -> Object {
    let site = m.plan.blueprints.remove(index);
    let position = m.frame(&site).transform_point(site.center().with_y(m.base(&site) + 0.08));
    for &(item, qty) in &site.build_paid {
        crate::town_harvest::product(m, position, item, qty, 0);
    }
    site
}

pub(crate) fn cancel_blueprint(m: &mut Map, index: usize) -> Option<String> {
    let at = m.plan.blueprints.get(index)?.pos();
    let assigned = blueprint_at(m, at.to_array()) == Some(index);
    let site = refund(m, index);
    if blueprint_at(m, at.to_array()).is_none() { m.plan.plans.remove(&at.to_array()); }
    for p in m.objects.iter_mut().filter_map(|o| o.person.as_mut()) {
        if assigned && p.job().is_some_and(|j| j.action == BuildAt && j.at == at) { p.cancel(); }
    }
    let note = if site.build_paid.is_empty() { "" } else { " · Materials left on ground" };
    Some(format!("Cancelled {}{note}", crate::town_ui::card_name(&site.kind)))
}

fn spend(m: &mut Map, mut picks: Payment) {
    // Costs can interleave item types. Remove high indices first in each
    // collection so later withdrawals still refer to the original stacks.
    picks.sort_unstable_by_key(|(source, _, _)| std::cmp::Reverse(match source {
        Source::Store(_) => 0,
        Source::Drop(i) | Source::Debris(i, _) => *i,
    }));
    for (source, item, used) in picks {
        match source {
            Source::Store(place) => storage::spend_ingredient(m, place, item, used),
            Source::Drop(i) => {
                m.drops[i].loot.qty -= used;
                if m.drops[i].loot.qty == 0 {
                    m.drops.remove(i);
                }
            }
            Source::Debris(i, qty) => {
                let at = m.debris[i].position();
                crate::town_harvest::take_haulable_debris(m, i);
                if used < qty {
                    crate::town_harvest::product(m, at, item, qty - used, 0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{inventory::STICK, town_harvest};

    fn give_hammer(m:&mut Map){
        let mut p=Person::new(m,&m.objects[0],0);
        let mut f=crate::Fighter::new(0.);
        p.equipment.apply(&mut f);
        for i in 0..20 { f.take_slot(i); }
        f.store(crate::inventory::HAMMER,1,None,0).unwrap();
        p.equipment.sync(&f);
        m.objects[0].person=Some(Box::new(p));
    }

    #[test]
    fn palisade_spends_only_allowed_stockpile_logs_across_stacks() {
        use crate::{inventory::LOG, settlement::{Tool, paint}};
        let mut m = Map::blank(48);
        paint(&mut m, Tool::Stockpile, None, [-2, -10], [-1, -8]);
        for (x, z, qty) in [(-1.5, -8.5, 1), (-0.5, -7.5, 1), (-1.5, -9.5, 43), (9.5, 8.5, 2)] {
            town_harvest::product(&mut m, vec3(x, 0., z), LOG, qty, 0);
        }
        queue_blueprint(&mut m, Object::at("Palisade", 4, 0, 0)).unwrap();
        let stock = |m: &Map| BuildStock::for_site(m, &m.plan.blueprints[0]).stored(LOG);
        assert_eq!(stock(&m), 45);
        m.plan.forbidden.insert([-2, -10]);
        assert!(build_blocker(&m, 0).is_some());
        assert!(pay_strike(&mut m, 0, 1).is_err());
        assert_eq!(stock(&m), 2);
        m.plan.forbidden.clear();
        assert!(build_blocker(&m, 0).is_none());
        pay_strike(&mut m, 0, 3).unwrap();
        assert_eq!(stock(&m), 42);
        assert_eq!(m.drops.len(), 2);
        assert_eq!(m.drops[1].loot.qty, 2);
    }

    #[test]
    fn builder_finishes_the_gate_and_both_palisades_at_exact_cost() {
        use crate::{inventory::{LOG, PLANK}, settlement::{Tool, paint}};
        let mut town = Town { map: Map::blank(32), ..default() };
        let m = &mut town.map;
        m.objects.push(Object::at("Villager", -3, -1, 0));
        give_hammer(m);
        paint(m, Tool::Stockpile, None, [-4, -4], [-4, -4]);
        town_harvest::product(m, vec3(-3.5, 0., -3.5), LOG, 6, 0);
        for site in [
            Object::at("Palisade", -2, 0, 0),
            Object::at("Gate", -1, 0, 0),
            Object::at("Palisade", 2, 0, 0),
        ] {
            queue_blueprint(m, site).unwrap();
        }
        let mut routes = Routes::default();
        routes.rebuild(m, 1);
        let mut worker = m.objects[0].person.take().unwrap();
        assert!(plan(m, &mut worker, &routes, &HashSet::new()));
        assert_eq!(worker.job().unwrap().at, ivec2(-2, 0));
        worker.cancel();
        m.colony.stock[0] = 6;
        storage::store_sticks(m, 2);
        assert!(plan(m, &mut worker, &routes, &HashSet::new()));
        assert_eq!(worker.job().unwrap().at, ivec2(-1, 0));
        m.objects[0].person = Some(worker);
        let mut edit = Edit::default();
        for _ in 0..450 {
            simulate(&mut town, &mut edit, &mut routes, 0.1);
            if town.map.plan.blueprints.is_empty() { break; }
        }
        let m = &town.map;
        assert!(m.plan.blueprints.is_empty());
        assert_eq!(m.objects.iter().filter(|o| o.kind == "Palisade").count(), 2);
        let gate = m.objects.iter().find(|o| o.kind == "Gate").unwrap();
        assert_eq!(gate.last_cell(), ivec2(1, 0));
        for item in [LOG, PLANK, STICK] {
            assert_eq!(BuildStock::read(m, &["Gate", "Palisade"]).stored(item), 0);
        }
        routes.rebuild(m, 2);
        let path = routes.find(m, vec3(0.5, 0., -0.5), Job { action: Walk, at: ivec2(0, 1) }).unwrap();
        assert_eq!(path.len(), 2);
        assert!(path.iter().all(|step| step.door == Some(crate::town_light::gate_key(gate))));
    }

    #[test]
    fn construction_waits_for_a_builder_and_saves_each_strike() {
        let mut town = Town {
            map: Map::blank(24),
            ..default()
        };
        let mut edit = Edit::default();
        town.map.colony.stock[0] = 4;
        let mut site = Object::at("Floor", 4, 0, 0);
        site.build_brush = true;
        queue_blueprint(&mut town.map, site).unwrap();
        test_advance(&mut town, &mut edit, 60);
        assert_eq!(town.map.plan.blueprints[0].build_step, Some(0));
        assert!(town.map.objects.is_empty());
        town.map.objects.push(Object::at("Villager", -5, 0, 0));
        give_hammer(&mut town.map);
        let mut routes = Routes::default();
        let mut stages = [false; 4];
        for _ in 0..180 {
            simulate(&mut town, &mut edit, &mut routes, 0.1);
            let Some(site) = town.map.plan.blueprints.first() else {
                break;
            };
            let step = site.build_step.unwrap() as usize;
            assert_eq!(town.map.colony.stock[0] as usize, 4 - step.div_ceil(2));
            if step > 0 {
                let p = town.map.objects[0].person.as_ref().unwrap();
                assert!(reach(&town.map, site)(p.position));
                assert!(matches!(p.work_pose(&town.map), Some(WorkPose::Build(_))));
            }
            if step == 2 && !stages[2] {
                let saved: Map =
                    serde_json::from_str(&serde_json::to_string(&town.map).unwrap()).unwrap();
                assert_eq!(saved.plan.blueprints[0].build_step, Some(2));
            }
            stages[step] = true;
        }
        assert_eq!(stages, [true; 4]);
        assert!(town.map.plan.blueprints.is_empty());
        assert_eq!(town.map.objects[1].kind, "Floor");
        assert_eq!(town.map.colony.stock[0], 2);
    }

    #[test]
    fn build_now_saves_blueprint_and_spends_exact_materials_across_strikes() {
        let mut town = Town {
            map: Map::blank(24),
            ..default()
        };
        let m = &mut town.map;
        m.objects.push(Object::at("Villager", -2, 0, 0));
        queue_blueprint(m, Object::at("Fence", 2, 0, 0)).unwrap();
        assert_eq!(m.objects.len(), 1);
        assert_eq!(blueprint_at(m, [2, 0]), Some(0));
        assert!(direct_build(m, 0, 0).is_err());
        assert!(m.objects[0].person.is_none());

        let mut map: Map = serde_json::from_str(&serde_json::to_string(m).unwrap()).unwrap();
        town_harvest::product(&mut map, vec3(-1.5, 0., 0.5), STICK, 5, 0);
        assert!(direct_build(&mut map, 0, 0).is_err());
        storage::store_sticks(&mut map, 5);
        assert!(direct_build(&mut map,0,0).is_err());
        give_hammer(&mut map);
        direct_build(&mut map, 0, 0).unwrap();
        assert_eq!(map.drops[0].loot.qty, 5);
        assert!(map.objects[0].person.as_ref().unwrap().issued);
        town.map = map;
        test_advance(&mut town, &mut Edit::default(), 180);

        let m = &town.map;
        assert!(m.plan.blueprints.is_empty());
        assert!(!m.plan.plans.contains(&[2, 0]));
        assert_eq!(m.objects[1].kind, "Fence");
        assert_eq!(m.drops[0].loot.qty, 5);
        assert_eq!(storage::ingredient_count(m, storage::Place::Base, STICK), 1);
    }

    #[test]
    fn cancellation_refunds_only_spent_materials_once_after_reload() {
        let mut m = Map::blank(24);
        town_harvest::product(&mut m, vec3(-1.5, 0., 0.5), STICK, 4, 0);
        queue_blueprint(&mut m, Object::at("Fence", 2, 0, 0)).unwrap();
        cancel_blueprint(&mut m, 0).unwrap();
        assert_eq!(m.drops.len(), 1);
        queue_blueprint(&mut m, Object::at("Fence", 2, 0, 0)).unwrap();
        storage::store_sticks(&mut m, 4);
        pay_strike(&mut m, 0, 2).unwrap();
        let mut m: Map = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(m.drops[0].loot.qty, 4);
        assert_eq!(storage::ingredient_count(&m, storage::Place::Base, STICK), 2);
        assert!(build_blocker(&m, 0).is_none());
        cancel_blueprint(&mut m, 0).unwrap();
        assert!(cancel_blueprint(&mut m, 0).is_none());
        assert_eq!(m.drops.len(), 2);
        assert_eq!(m.drops[1].loot.item, STICK);
        assert_eq!(m.drops[1].loot.qty, 2);
        assert_eq!(tile(Vec3::from_array(m.drops[1].at)), ivec2(2, 0));
        assert!(!m.plan.plans.contains(&[2, 0]));
    }

    #[test]
    fn station_and_unpaid_builder_share_one_bill_until_cancel() {
        use crate::town_pack::book::kitchen;
        let mut m = Map::blank(24);
        m.objects.push(Object::at("Villager", 1, 0, 0));
        give_hammer(&mut m);
        queue_blueprint(&mut m, Object::at("Fence", 2, 0, 0)).unwrap();
        storage::store_sticks(&mut m, 4);
        let mut stove = Object::at("Stove", -3, 0, 0);
        stove.batches = 1;
        m.objects.push(stove);
        town_harvest::product(&mut m, Vec3::Z, crate::inventory::FLOUR, 1, 0);
        assert!(kitchen::ready(&m, 1));
        direct_build(&mut m, 0, 0).unwrap();
        assert!(!kitchen::ready(&m, 1));
        pay_strike(&mut m, 0, 1).unwrap();
        assert_eq!(storage::ingredient_count(&m, storage::Place::Base, STICK), 3);
        assert_eq!(tools::Claims::read(&m).held(tools::Source::Store(storage::Place::Base),STICK), 3);
        assert!(!kitchen::ready(&m, 1));
        m.objects[0].person.as_mut().unwrap().cancel();
        assert!(kitchen::ready(&m, 1));
        assert_eq!(m.plan.blueprints[0].build_paid, [(STICK, 1)]);
    }

    #[test]
    fn construction_cancels_cleanly_and_rechecks_supplies() {
        let mut m = Map::blank(24);
        m.objects.push(Object::at("Villager", 1, 0, 0));
        queue_blueprint(&mut m, Object::at("Fence", 2, 0, 0)).unwrap();
        storage::store_sticks(&mut m, 4);
        give_hammer(&mut m);
        direct_build(&mut m, 0, 0).unwrap();
        queue_blueprint(&mut m, Object::at("Fence", 3, 0, 0)).unwrap();
        assert!(build_blocker(&m, 1).is_some());
        assert!(blocker_for(&m, 1, Some(0)).is_none());
        direct_build(&mut m, 0, 1).unwrap();
        assert_eq!(m.objects[0].person.as_ref().unwrap().job().unwrap().at, ivec2(3, 0));
        direct_build(&mut m, 0, 0).unwrap();
        cancel_blueprint(&mut m, 1).unwrap();
        storage::spend_ingredient(&mut m, storage::Place::Base, STICK, 1);
        assert!(pay_strike(&mut m, 0, 1).is_err());
        let mut p = m.objects[0].person.take().unwrap();
        p.cancel();
        assert!(
            complete(
                &mut m,
                ivec2(2, 0),
                p.position,
                &mut None,
                &mut Edit::default()
            )
            .is_err()
        );
        assert_eq!(m.objects.len(), 1);
        assert_eq!(storage::ingredient_count(&m, storage::Place::Base, STICK), 3);
        assert!(p.job().is_none());
        assert_eq!(blueprint_at(&m, [2, 0]), Some(0));
        m.objects[0].person = Some(p);
        storage::store_sticks(&mut m, 1);
        direct_build(&mut m, 0, 0).unwrap();
        cancel_builds(&mut m, |at| at == [2, 0]);
        assert!(m.objects[0].person.as_ref().unwrap().job().is_none());
        assert!(m.plan.blueprints.is_empty());
    }
}
