//! Persistent bandit custody. Orders refer to a bandit's serial and a physical
//! bed anchor, never an object index that can change after demolition.
use super::*;
use crate::town_health::clinical;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Blocker {
    Food, Water, Supplies, Patient, Cell, Bucket, Pack, Doctor, Warden,
}

impl Blocker {
    fn advice(self) -> &'static str {
        match self {
            Self::Food => "Stock fresh food or clear pantry access",
            Self::Water => "Build a well or open a route to water",
            Self::Supplies => "Stock bandages and splint sticks",
            Self::Patient => "Clear a route to the prisoner",
            Self::Cell => "Open a route to the prison bed",
            Self::Bucket => "Clear access to the bucket",
            Self::Pack => "Free space in the doctor's bag",
            Self::Doctor => "Enable Doctor for a skilled worker",
            Self::Warden => "Enable Warden in Work priorities",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Retry {
    service: Service,
    reason: Blocker,
    remaining: f32,
}

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Custody {
    down: f32,
    cell: Option<[i32; 4]>,
    jailed: bool,
    recruit: bool,
    trust: u8,
    unrest: f32,
    visit: f32,
    carrying: bool,
    duty: Option<u32>,
    #[serde(skip)]
    retry: f32,
    task: Option<Service>,
    carried: Option<(usize, u8)>,
    filled: bool,
    target: [i32; 2],
    #[serde(skip)]
    local: Option<(Service, IVec2)>,
    #[serde(skip)]
    plan_in: f32,
    #[serde(skip)]
    room: HashSet<IVec2>,
    #[serde(skip)]
    blocked: Vec<Retry>,
    #[serde(skip)]
    requested: Option<Service>,
    #[serde(skip)]
    paused: Option<Blocker>,
    step: Option<clinical::Procedure>,
    #[serde(skip)]
    progress: f32,
    #[serde(skip)]
    failure: Option<Blocker>,
}

impl Custody {
    pub(crate) fn warding(&self) -> bool { self.duty.is_some() }
    pub(super) fn job_label(&self) -> Option<&'static str> {
        match self.task? {
            Service::Treat => Some(self.step.map_or("Prison medical care", clinical::Procedure::label)),
            _ => Some("Warden duty"),
        }
    }
    pub(super) fn duty_rank(&self, worker: &Person) -> u8 {
        self.task.map_or(0, |task| task.rank(worker))
    }

    fn defer(&mut self, task: Service, reason: Blocker) {
        self.blocked.retain(|b| !b.service.same_need(task));
        self.blocked.push(Retry { service: task, reason, remaining: 16. });
        self.requested = None;
        self.plan_in = 0.;
    }

    fn status(&self, o: &Object, p: &Person) -> &'static str {
        if let Some(reason) = self.paused { return reason.advice(); }
        if let Some(failure) = self.blocked.first() { return failure.reason.advice(); }
        if let Some((job, _)) = self.local { return job.label(); }
        if let Some(job) = self.requested { return job.label(); }
        demands(o, p).first().copied().map_or("Settled", Service::label)
    }
    pub(super) fn ordered(&self) -> bool { self.cell.is_some() }
    pub(crate) fn detained(&self) -> bool { self.down > 0. || self.cell.is_some() }
    pub(crate) fn busy(&self) -> bool { self.detained() || self.duty.is_some() }

    pub(crate) fn knock_out(&mut self) {
        self.down = DAY_SECONDS * 0.35;
    }
}

pub(crate) fn button(o: &Object) -> Option<&'static str> {
    if beds::is_bed(o) {
        return Some(if o.prison_bed { "Regular bed" } else { "Prison bed" });
    }
    let p = o.person.as_ref()?;
    if o.dead() { return None; }
    if p.custody.jailed {
        return Some(if p.custody.recruit { "Stop recruiting" } else { "Recruit" });
    }
    if p.custody.cell.is_some() && !p.custody.carrying { return Some("Cancel capture"); }
    if p.custody.down > 0. && p.custody.cell.is_none() { return Some("Capture"); }
    None
}

pub(crate) fn label(o: &Object) -> Option<String> {
    if beds::is_bed(o) {
        return Some(if o.prison_bed { "Prison bed\nNearby prison bars slow unrest." }
                    else { "Bed\nReserve for captured bandits." }.into());
    }
    let p = o.person.as_ref()?;
    if o.dead() { return None; }
    let c = &p.custody;
    let status = if c.jailed {
        format!("{} · Trust {}% · Unrest {:.0}%\n{}",
            if c.recruit { "Recruiting" } else { "Held" }, c.trust, c.unrest,
            c.status(o, p))
    } else if c.cell.is_some() {
        if c.carrying { "Being carried to prison" } else { c.status(o, p) }.into()
    } else if c.down > 0. {
        format!("Downed · {0} HP\nNeeds warden and prison bed", o.hp())
    } else if p.bandit.is_some() {
        "Hostile · Capture when downed".into()
    } else { return None };
    let (k, value) = p.skills.iter().enumerate().max_by_key(|(_, v)| **v)?;
    Some(format!("{} · {} {}\n{status}", p.name, ["Woodcut","Growing","Hunting","Building"][k], value))
}

fn cell(m: &Map, key: [i32; 4]) -> Option<&Object> {
    m.objects.iter().find(|o| o.prison_bed && beds::is_bed(o) && anchor(o) == key)
}

pub(crate) fn bed_for<'a>(m: &'a Map, p: &Person) -> Option<&'a Object> {
    cell(m, p.custody.cell?)
}

pub(crate) fn action(m: &mut Map, index: usize) -> String {
    let Some(o) = m.objects.get(index) else { return "Selection expired".into() };
    if button(o).is_none() { return "No custody action available".into(); }
    if beds::is_bed(o) {
        if m.objects.iter().filter_map(|a| a.person.as_ref())
            .any(|p| p.custody.cell == Some(anchor(o)) || p.bed == Some(index))
        { return "Bed occupied or reserved".into(); }
        if !o.prison_bed && cell::tiles(m, o).is_empty() {
            return "Enclose the bed in a room with a door first.".into();
        }
        let bed = &mut m.objects[index];
        bed.prison_bed = !bed.prison_bed;
        if bed.prison_bed {
            bed.medical = false;
            bed.bed_owner = None;
            return "Prison bed reserved. Set Warden in work priorities for captures.".into();
        }
        return "Bed returned to the settlement".into();
    }
    if o.person.as_ref().is_some_and(|p| p.custody.ordered() && !p.custody.jailed) {
        let c = &mut m.objects[index].person.as_mut().unwrap().custody;
        *c = Custody { down: c.down, ..default() };
        return "Capture cancelled.".into();
    }
    if o.person.as_ref().is_some_and(|p| p.custody.down > 0. && !p.custody.jailed) {
        if !m.objects.iter().filter_map(beds::eligible).any(|p| p.warden_priority() > 0) {
            return "Enable Warden in work priorities first".into();
        }
        let Some(key) = m.objects.iter().filter(|b| b.prison_bed && beds::is_bed(b) && !cell::tiles(m, b).is_empty())
            .map(anchor).find(|key| !m.objects.iter().any(|v| v.person.as_ref().is_some_and(|p| p.custody.cell == Some(*key))))
        else { return "Reserve an empty prison bed first".into() };
        m.objects[index].person.as_mut().unwrap().custody.cell = Some(key);
        return "Capture ordered. Doctors treat wounds and wardens carry prisoners.".into();
    }
    let p = m.objects[index].person.as_mut().unwrap();
    if p.custody.jailed {
        p.custody.recruit = !p.custody.recruit;
        return if p.custody.recruit { "Warden will build trust over repeated visits" }
            else { "Recruitment paused. Care continues." }.into();
    }
    "Set Warden in work priorities".into()
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
enum Service {
    Capture, Meal, Drink, Wash, EmptyPot, Refill([i32; 4]), Treat, Talk, Rest, Play, Company,
}

impl Service {
    fn label(self) -> &'static str {
        match self {
            Self::Capture => "Waiting for transport",
            Self::Meal => "Needs a meal",
            Self::Drink => "Needs drinking water",
            Self::Wash => "Needs wash water",
            Self::EmptyPot => "Needs sanitation",
            Self::Refill(_) => "Needs bucket refilled",
            Self::Treat => "Needs wound care",
            Self::Talk => "Waiting for a recruitment talk",
            Self::Rest => "Resting",
            Self::Play => "Recreation",
            Self::Company => "Needs company",
        }
    }
    fn rank(self, worker: &Person) -> u8 {
        if self == Self::Treat {
            if worker.care.skill == 0 { 0 } else { worker.care.doctor }
        } else {
            worker.warden_priority()
        }
    }
    fn same_need(self, other: Self) -> bool {
        self == other || self.water() && other.water()
    }
    fn water(self) -> bool { matches!(self, Self::Drink | Self::Wash | Self::Refill(_)) }
}

// A missing pantry must not starve the rest of the plan. Keep independent
// jobs separate from outstanding requests and rank critical needs first.
fn demands(o: &Object, p: &Person) -> Vec<Service> {
    use Service::*;
    let c = &p.custody;
    let wounded = o.injuries.as_ref().is_some_and(|v| clinical::procedure(v).is_some());
    if !c.jailed { return if wounded { vec![Treat, Capture] } else { vec![Capture] }; }
    let n = &p.needs;
    let mut jobs = Vec::new();
    if wounded && c.visit <= 0. { jobs.push(Treat); }
    let mut needs = [
        (n.water, 32., Drink),
        (p.hunger, 30., Meal),
        (n.bladder, 26., EmptyPot),
        (p.energy.min(n.comfort), 24., Rest),
        (n.hygiene, 28., Wash),
        (n.company, 28., Company),
        (n.fun, 28., Play),
    ];
    needs.sort_by(|a,b| a.0.total_cmp(&b.0));
    jobs.extend(needs.into_iter().filter_map(|(level, threshold, job)| (level < threshold).then_some(job)));
    if c.recruit && c.visit <= 0. && o.hp() >= 80 && p.hunger > 25. && n.water > 25. {
        jobs.push(Talk);
    }
    jobs
}

fn patient(m: &Map, id: u32) -> Option<usize> {
    m.objects.iter().position(|o| !o.dead() && o.person.as_ref().is_some_and(|p|
        p.bandit == Some(id) && p.custody.cell.is_some()))
}

fn local_food(m: &Map, at: IVec2) -> Option<usize> {
    m.drops.iter().position(|d| d.embedded.is_none() && d.loot.qty > 0
        && tile(Vec3::from_array(d.at)) == at && diet::human_food(d.loot.item)
        && !crate::items::spoiled(d.loot.item, d.loot.wear)
        && !crate::settlement::forbidden(m, at.to_array()))
}

fn take(m: &mut Map, at: IVec2) -> Option<(usize,u8)> {
    if let Some(i) = local_food(m, at) {
        let loot = &mut m.drops[i].loot;
        let food = (loot.item, loot.wear);
        loot.qty -= 1;
        if loot.qty == 0 { m.drops.remove(i); }
        return Some(food);
    }
    storage::eat(m, at).map(|item| (item, 0))
}

fn recover(p: &mut Person, task: Service) {
    match task {
        Service::Drink => p.needs.water = 100.,
        Service::Wash => p.needs.hygiene = 100.,
        Service::EmptyPot => {
            p.needs.bladder = 100.;
            p.needs.hygiene = (p.needs.hygiene - 12.).max(0.);
        }
        Service::Rest => {
            p.energy = 100.;
            p.needs.comfort = 95.;
            p.needs.stamina = 100.;
        }
        Service::Play => p.needs.fun = 95.,
        Service::Company => p.needs.company = 100.,
        _ => {}
    }
}

fn bucket(m: &Map, key: [i32; 4]) -> Option<usize> {
    m.objects.iter().position(|o| o.kind == "Water Bucket" && anchor(o) == key)
}

// Reachability, not a room's furniture count, decides whether a visit is needed.
fn independent(m: &Map, routes: &Routes, i: usize, room: &HashSet<IVec2>, task: Service)
    -> Option<(IVec2, VecDeque<nav::Step>)>
{
    use Service::*;
    let p = m.objects[i].person.as_ref()?;
    let bed = bed_for(m, p)?;
    let here = cell::tile_at(m, bed, p.position);
    let mut targets = Vec::new();
    if task == Meal {
        targets.extend(m.drops.iter().filter_map(|d| {
            let at = tile(Vec3::from_array(d.at));
            (room.contains(&at) && diet::human_food(d.loot.item) && d.embedded.is_none()
                && d.loot.qty > 0 && !crate::items::spoiled(d.loot.item, d.loot.wear)).then_some(at)
        }));
        targets.extend(storage::food_sources(m, here).into_iter().filter(|a| room.contains(a)));
    } else if task == Rest {
        targets.push(bed.pos());
    } else {
        for o in &m.objects {
            if o.level != bed.level || o.mine_floor != bed.mine_floor || o.build_step.is_some()
                || !room.contains(&o.pos()) { continue; }
            let can_use = match task {
                Drink | Wash => o.kind == "Water Bucket" && o.bucket_water > 0
                    || crate::capabilities::has(&o.kind, "refill") && o.kind != "Water Bucket",
                EmptyPot => o.kind == "Outhouse" && !privy::occupied(m, o.pos(), None),
                Play => matches!(o.kind.as_str(), "Table" | "Bench" | "Chair" | "Bookshelf" | "Chess Table"),
                Company => o.person.as_ref().is_some_and(|q| q.custody.jailed
                    && q.bandit != p.bandit && room.contains(&cell::tile_at(m, bed, q.position))),
                _ => false,
            };
            if can_use { targets.push(o.pos()); }
        }
    }
    targets.sort_by_key(|at| (*at - here).length_squared());
    targets.dedup();
    targets.into_iter().find_map(|at| cell::route(m, routes, p.position, room, at).map(|path| (at, path)))
}

fn self_care(m: &mut Map, i: usize, task: Service, at: IVec2) {
    let mut p = m.objects[i].person.take().unwrap();
    if task == Service::Meal {
        if let Some((id, wear)) = take(m, at) { p.eat_portion(id, wear); m.colony.custody_counts[2] += 1; }
    } else if task.water() {
        if let Some(o) = m.objects.iter_mut().find(|o| o.kind == "Water Bucket" && o.pos() == at
            && o.level == p.custody.cell.unwrap()[2]) {
            if o.bucket_water > 0 {
                o.bucket_water -= 1;
                m.colony.custody_counts[1] += 1;
                recover(&mut p, task);
            }
        } else if needs::source(m, at) { recover(&mut p, task); }
    } else {
        recover(&mut p, task);
    }
    p.custody.local = None;
    p.custody.plan_in = 0.;
    p.pace = 0.;
    m.objects[i].person = Some(p);
}

fn end_duty(m: &mut Map, p: &mut Person) {
    if let Some((item, wear)) = p.custody.carried.take() {
        crate::town_harvest::product(m, p.position, item, 1, wear);
    }
    if let Some(id) = p.custody.duty.take() {
        if let Some(j) = patient(m, id) {
            let c = &mut m.objects[j].person.as_mut().unwrap().custody;
            c.carrying = false;
            c.plan_in = 0.;
        }
        p.custody = Custody::default();
        p.cancel();
        p.pace = 0.;
    }
}

fn serve(m: &mut Map, index: usize, w: &mut Person, task: Service) -> Option<String> {
    use Service::*;
    if let Refill(key) = task {
        let i = bucket(m, key)?;
        m.objects[i].bucket_water = crate::town::BUCKET_CAPACITY;
        return Some(format!("{} refilled the prison bucket.", w.name));
    }

    let healthy = m.objects[index].hp() >= 80;
    let p = m.objects[index].person.as_mut()?;
    let c = &mut p.custody;
    // Direct contact also satisfies company. Don't immediately send another
    // worker for a social visit after a meal or hygiene assistance.
    p.needs.company = (p.needs.company + 38.).min(100.);
    match task {
        Capture => {
            c.jailed = true;
            c.carrying = false;
            c.down = 0.;
            c.visit = 0.;
            return Some(format!("{} is in custody.", p.name));
        }
        Meal => {
            if let Some((item, wear)) = w.custody.carried.take() {
                p.eat_portion(item, wear);
            }
        }
        Treat => unreachable!("Medical duties use the clinical treatment path"),
        Talk => {
            if !c.recruit || !healthy { return None; }
            c.visit = DAY_SECONDS * 0.45;
            c.trust = c.trust.saturating_add(20);
            p.needs.company = 100.;
            if c.trust >= 100 {
                let serial = p.bandit.take().unwrap_or_default() as usize;
                p.custody = Custody::default();
                p.cancel();
                p.bed_resident = None;
                p.name = format!("{} of the Outpost", NAMES[serial % NAMES.len()]);
                return Some(format!("{} joined the settlement.", p.name));
            }
            return Some(format!("{} - Trust {}%", p.name, c.trust));
        }
        Company => { recover(p, Company); p.needs.fun = (p.needs.fun + 40.).min(100.); }
        _ => recover(p, task),
    }
    None
}


/// A worker picks up the item at its real location. A cancelled delivery
/// releases the carried item at the worker's feet, including after a reload.
fn delivery(m: &mut Map, r: &Routes, w: &mut Person, dt: f32) -> Option<String> {
    let id = w.custody.duty?;
    let j = patient(m, id)?;
    let q = m.objects[j].person.as_ref()?;
    let bed = bed_for(m, q)?;
    let task = w.custody.task.unwrap_or(Service::Capture);
    let carrying = q.custody.carrying;
    let destination = q.position;
    let at = tile(destination);
    w.custody.failure = Some(Blocker::Patient);
    if task == Service::Treat {
        return treat(m, r, w, j, dt);
    }
    let pickup = task == Service::Meal && w.custody.carried.is_none();
    let draw = task.water() && !w.custody.filled;
    let collect = task == Service::Capture && !carrying;
    if w.custody.retry <= 0. || w.path.is_empty() {
        let mut reached = HashSet::new();
        let (goal, path) = if pickup {
            w.custody.failure = Some(Blocker::Food);
            let mut sources = storage::food_sources(m, tile(w.position));
            sources.extend(m.drops.iter().filter_map(|d| {
                let pos = tile(Vec3::from_array(d.at));
                (diet::human_food(d.loot.item) && d.embedded.is_none() && d.loot.qty > 0
                    && !crate::items::spoiled(d.loot.item, d.loot.wear)).then_some(pos)
            }));
            sources.sort_by_key(|a| (*a - tile(w.position)).length_squared());
            sources.dedup();
            sources.into_iter().filter(|a| local_food(m, *a).is_some() || storage::totals(m)[2] > 0)
                .find_map(|a| r.storage_route(m, w.position, a, &mut reached).map(|path| (a, path)))?
        } else if draw {
            w.custody.failure = Some(Blocker::Water);
            r.watch_water(m, w.position)?
        } else if collect {
            (at, r.storage_route(m, w.position, at, &mut reached)?)
        } else if let Service::Refill(key) = task {
            w.custody.failure = Some(Blocker::Bucket);
            let o = &m.objects[bucket(m, key)?];
            (o.pos(), r.fixture_path(m, w.position, o, |_| true)?)
        } else if task == Service::Capture {
            w.custody.failure = Some(Blocker::Cell);
            (bed.pos(), r.fixture_path(m, w.position, bed, |_| true)?)
        } else {
            // Approach the actual person, even if they've just used a bench.
            let target = cooking::position(m, bed);
            let path = if destination.distance_squared(target) <= 2.25 {
                r.fixture_path(m, w.position, bed, |v| v.distance_squared(destination) <= 2.6 * 2.6)
            } else {
                r.adjacent_person(m, w.position, destination)
            };
            (at, path?)
        };
        w.custody.target = goal.to_array();
        w.path = path;
        w.custody.retry = 3.;
    }
    w.custody.retry -= dt;
    nav::advance(w, dt, if carrying { 0.65 } else { 1. });
    if carrying { m.objects[j].person.as_mut()?.position = w.position + Vec3::Y * 0.55; }
    if !w.path.is_empty() { return Some(String::new()); }
    let target = IVec2::from_array(w.custody.target);
    w.pace = 0.;
    if pickup {
        w.custody.failure = Some(Blocker::Food);
        w.custody.carried = Some(take(m, target)?);
    } else if draw {
        w.custody.failure = Some(Blocker::Water);
        if !needs::source(m, target) { return None; }
        w.custody.filled = true;
    } else if collect {
        if (tile(w.position) - at).length_squared() > 1 { return None; }
        m.objects[j].person.as_mut()?.custody.carrying = true;
    } else {
        if task == Service::Capture {
            w.custody.failure = Some(Blocker::Cell);
            let bed = bed_for(m, m.objects[j].person.as_ref()?)?;
            let room = cell::tiles(m, bed);
            if !room.contains(&cell::tile_at(m, bed, w.position)) { return None; }
            m.objects[j].person.as_mut()?.position = w.position;
        } else if !matches!(task, Service::Refill(_)) && w.position.distance_squared(destination) > 2.6 * 2.6 {
            return None;
        }
        let msg = serve(m, j, w, task);
        m.colony.custody_counts[0] += 1;
        end_duty(m, w);
        return Some(msg.unwrap_or_default());
    }
    w.custody.retry = 0.;
    Some(String::new())
}

fn escort(m: &mut Map, r: &Routes, i: usize, dt: f32) -> Option<String> {
    let mut w = m.objects[i].person.take()?;
    w.decay(dt, false, crate::town_rooms::benefits(m, w.position));
    let mut msg = None;
    if w.custody.duty_rank(&w) == 0 || w.controlled || w.drafted || w.issued || w.stay
        || w.hunger.min(w.energy).min(w.needs.water) <= 8. || m.objects[i].dead()
    {
        end_duty(m, &mut w);
    } else if let Some(message) = delivery(m, r, &mut w, dt) {
        if !message.is_empty() { msg = Some(message); }
    } else {
        if let Some(index) = w.custody.duty.and_then(|id| patient(m, id)) {
            let c = &mut m.objects[index].person.as_mut()?.custody;
            if let Some(job) = w.custody.task {
                c.defer(job, w.custody.failure.unwrap_or(Blocker::Patient));
            }
        }
        end_duty(m, &mut w);
    }
    m.objects[i].person = Some(w);
    msg
}

// Physicians use the same inventory claims, clinical ordering, wound
// transactions and consumables as settlement patients. Skill affects time
// spent at the bedside, never the amount of healing granted by a visit.
fn treat(m: &mut Map, routes: &Routes, doctor: &mut Person, j: usize, dt: f32) -> Option<String> {
    let o = &m.objects[j];
    let q = o.person.as_ref()?;
    let Some(step) = o.injuries.as_deref().and_then(clinical::procedure) else {
        end_duty(m, doctor);
        return Some(String::new());
    };
    let position = q.position;
    if doctor.custody.step != Some(step) || doctor.custody.retry <= 0. {
        doctor.custody.failure = Some(Blocker::Supplies);
        let mut gear = crate::Fighter::new(0.);
        gear.wear(0);
        doctor.equipment.apply(&mut gear);
        let missing = step.supplies().iter().copied()
            .filter(|&id| !gear.bag.contains(&Some(id)) && gear.packed_count(id) == 0)
            .collect::<Vec<_>>();
        let (stops, from) = tools::prepare(m, routes, doctor.position, &mut gear, missing)?;
        if step == clinical::Procedure::RemoveArrow
            && !gear.receive(crate::inventory::ARROWS, 1, None)
        {
            doctor.custody.failure = Some(Blocker::Pack);
            return None;
        }
        doctor.custody.failure = Some(Blocker::Patient);
        let path = routes.adjacent_person(m, from, position)?;
        // Give the supply reservation the same owner as a normal medical job.
        doctor.assign(Job { at: tile(position), action: Clinic(medicine::Task::Wound(q.origin, step)) });
        stops.start(doctor, path);
        doctor.custody.step = Some(step);
        doctor.custody.retry = f32::INFINITY;
    }
    nav::advance(doctor, dt, 1.);
    if !doctor.path.is_empty() { return Some(String::new()); }
    if !doctor.pickups.is_empty() {
        doctor.custody.failure = Some(Blocker::Supplies);
        return tools::collect(m, doctor).then(String::new);
    }
    if doctor.position.distance_squared(position) > 2.6 * 2.6 { return None; }
    doctor.pace = 0.;
    doctor.custody.progress += dt * (1. + f32::from(doctor.care.skill) * 0.25);
    if doctor.custody.progress < medicine::Task::Wound(q.origin, step).seconds() {
        return Some(String::new());
    }
    let mut gear = crate::Fighter::new(0.);
    gear.wear(0);
    doctor.equipment.apply(&mut gear);
    doctor.custody.failure = Some(Blocker::Supplies);
    if !clinical::bedside(m.objects[j].injuries.as_mut()?, &mut gear, step) { return None; }
    doctor.equipment.sync(&gear);
    m.colony.custody_counts[0] += 1;
    if m.objects[j].injuries.as_deref().and_then(clinical::procedure).is_some() {
        doctor.custody.retry = 0.;
        doctor.custody.progress = 0.;
        return Some(String::new());
    }
    end_duty(m, doctor);
    Some(format!("{} completed prisoner wound care.", doctor.name))
}

/// The caller owns the current worker outside the map. Once it puts them
/// back, the serial reservation excludes every subsequent worker that tick.
pub(super) fn plan(m: &Map, p: &mut Person, rank: u8) -> bool {
    if !(1..=3).contains(&rank) || p.custody.busy()
        || (p.warden_priority() != rank && p.care.doctor != rank)
        || !p.can_do_custody() || p.sleep_time(m) { return false; }
    for o in &m.objects {
        let Some(q) = o.person.as_deref() else { continue };
        let Some(task) = q.custody.requested else { continue };
        let Some(id) = q.bandit else { continue };
        if task.rank(p) != rank || o.dead() || q.custody.cell.is_none()
            || m.objects.iter().any(|other| !other.dead()
                && other.person.as_ref().is_some_and(|actor| actor.custody.duty == Some(id)))
        { continue; }
        p.cancel();
        p.custody.duty = Some(id);
        p.custody.task = Some(task);
        p.custody.retry = 0.;
        return true;
    }
    false
}

fn release(m: &mut Map, i: usize, id: u32) {
    let p = m.objects[i].person.as_mut().unwrap();
    p.custody = Custody::default();
    p.cancel();
    p.equipment.ready_staff();
    bandits::escape(&mut m.colony, id);
}

pub(crate) fn tick(m: &mut Map, r: &Routes, dt: f32, changed: bool) -> Option<String> {
    if dt <= 0. { return None; }
    let mut message = None;
    let mut reserved = HashSet::new();
    for i in 0..m.objects.len() {
        let Some(q) = m.objects[i].person.as_ref() else { continue };
        if let Some(serial) = q.custody.duty {
            if changed { m.objects[i].person.as_mut()?.custody.retry = 0.; }
            if let Some(msg) = escort(m, r, i, dt) { message = Some(msg); }
            if m.objects[i].person.as_ref()?.custody.duty.is_some() { reserved.insert(serial); }
        }
    }
    for i in 0..m.objects.len() {
        let Some(p) = m.objects[i].person.as_ref() else { continue };
        if !p.custody.detained() { continue; }
        if m.objects[i].dead() || p.bandit.is_none() {
            m.objects[i].person.as_mut()?.custody = Custody::default();
            continue;
        }
        let id = p.bandit?;
        if p.custody.cell.is_none() {
            let p = m.objects[i].person.as_mut()?;
            if p.custody.down == DAY_SECONDS * 0.35 {
                message = Some(format!("{} down. Reserve a prison bed and enable Warden to capture.", p.name));
            }
            p.custody.down = (p.custody.down - dt).max(0.);
            continue;
        }
        let Some(bed) = bed_for(m, p) else {
            release(m, i, id);
            message = Some("Prisoner broke free after losing the prison bed.".into());
            continue;
        };
        let jailed = p.custody.jailed;
        let refresh = changed || p.custody.room.is_empty();
        let new_room = refresh.then(|| cell::tiles(m, bed));
        if new_room.as_ref().is_some_and(HashSet::is_empty)
            || jailed && !new_room.as_ref().unwrap_or(&p.custody.room).contains(&cell::tile_at(m, bed, p.position))
        {
            release(m, i, id);
            message = Some("Prison breached. A captive broke free.".into());
            continue;
        }
        let position = p.position;
        let mut p = m.objects[i].person.take().unwrap();
        if let Some(room) = new_room {
            p.custody.room = room;
            p.custody.local = None;
            p.path.clear();
            p.custody.plan_in = 0.;
        }
        let c = &mut p.custody;
        c.plan_in -= dt;
        c.blocked.retain_mut(|entry| {
            entry.remaining -= dt;
            entry.remaining > 0.
        });
        if !jailed {
            if !c.carrying {
                c.down = (c.down - dt).max(0.);
                if c.down <= 0. {
                    p.custody = Custody::default();
                    m.objects[i].person = Some(p);
                    message = Some("Capture failed. The wounded bandit recovered.".into());
                    continue;
                }
            }
        } else {
            c.visit -= dt;
            let urgent = p.needs.water.min(p.hunger) < 14.;
            let upset = p.needs.bladder.min(p.needs.hygiene).min(p.needs.company)
                .min(p.needs.fun).min(p.needs.comfort) < 13.;
            let secured = m.objects.iter().filter(|o| o.kind == "Prison Bars" && o.build_step.is_none()
                && o.level == c.cell.unwrap()[2] && [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
                    .iter().any(|dir| c.room.contains(&(o.pos() + *dir)))
                && (o.pos() - ivec2(c.cell.unwrap()[0], c.cell.unwrap()[1])).length_squared() <= 9)
                .take(3).count() == 3;
            let strain = if urgent { 0.24 } else if upset { 0.10 } else { -0.10 };
            c.unrest = (c.unrest + dt * strain * if secured { 0.5 } else { 1. }).clamp(0., 100.);
            p.decay(dt, false, crate::town_rooms::benefits(m, position));
            if p.custody.unrest >= 100. {
                m.objects[i].person = Some(p);
                release(m, i, id);
                message = Some("Prison break! An angry captive turned hostile.".into());
                continue;
            }
        }
        let local = p.custody.local;
        if local.is_some() {
            nav::advance(&mut p, dt, 1.);
        }
        m.objects[i].person = Some(p);
        if let Some((task, at)) = local {
            if m.objects[i].person.as_ref()?.path.is_empty() {
                self_care(m, i, task, at);
            }
            continue;
        }
        if reserved.contains(&id) {
            m.objects[i].person.as_mut()?.custody.requested = None;
            continue;
        }
        if m.objects[i].person.as_ref()?.custody.plan_in > 0. { continue; }
        let p = m.objects[i].person.as_ref()?;
        let mut needed = None;
        let mut paused = None;
        let jobs = demands(&m.objects[i], p);
        for &job in &jobs {
            if jailed && let Some((at, path)) = independent(m, r, i, &p.custody.room, job) {
                let q = m.objects[i].person.as_mut()?;
                q.custody.requested = None;
                q.custody.paused = None;
                q.custody.local = Some((job, at));
                q.path = path;
                break;
            }
            if p.custody.blocked.iter().any(|b| b.service.same_need(job)) { continue; }
            if !m.objects.iter().filter_map(beds::eligible).any(|actor| job.rank(actor) > 0) {
                paused.get_or_insert(if job == Service::Treat { Blocker::Doctor } else { Blocker::Warden });
                continue;
            }
            needed = Some(job);
            break;
        }
        let p = m.objects[i].person.as_ref()?;
        if p.custody.local.is_some() { continue; }
        if needed.is_some_and(Service::water) {
            // Fill the reachable bucket instead of returning for each sip.
            if let Some(key) = m.objects.iter().filter(|o| o.kind == "Water Bucket"
                && o.bucket_water == 0 && o.level == p.custody.cell.unwrap()[2]
                && p.custody.room.contains(&o.pos())).find(|o| {
                    cell::route(m, r, p.position, &p.custody.room, o.pos()).is_some()
                }).map(anchor) {
                needed = Some(Service::Refill(key));
            }
        }
        let p = m.objects[i].person.as_mut()?;
        p.custody.plan_in = if needed.is_some() { 3. } else { 2. };
        p.custody.blocked.retain(|b| jobs.iter().any(|job| b.service.same_need(*job)));
        p.custody.requested = needed;
        p.custody.paused = paused;
    }
    message
}

/// Disposable map used by the headless priority gauntlet immediately after the
/// capture order. Use the real planner disjointly from the live simulation.
pub(super) fn exercise(m: &mut Map, routes: &Routes) -> Result<(), String> {
    let i = m.objects.iter().position(|o| o.person.as_ref().is_some_and(|p| p.custody.ordered()))
        .ok_or("Missing custody order")?;
    let mut worker = Object::at("Villager", 0, 0, 0);
    let mut p = Person::new(m, &worker, 0);
    p.hunger = 90.;
    p.energy = 90.;
    p.needs.water = 90.;
    p.set_warden_priority(1);
    p.care.skill = 10;
    p.care.doctor = 0;
    if !demands(&m.objects[i], m.objects[i].person.as_ref().unwrap()).contains(&Service::Treat) {
        return Err("Wound did not generate a request".into());
    }
    m.objects[i].person.as_mut().unwrap().custody.requested = Some(Service::Capture);
    super::work_gauntlet::care_conflict(m, false)?;
    p.set_warden_priority(0);
    if (1..=3).any(|rank| plan(m, &mut p, rank)) {
        return Err("Warden Off accepted a transport".into());
    }
    for rank in 1..=3 {
        p.set_warden_priority(rank);
        if (1..=3).find(|&pass| plan(m, &mut p, pass)) != Some(rank) {
            return Err(format!("Capture bypassed Warden rank {rank}"));
        }
        p.custody = Custody::default();
    }
    p.set_warden_priority(1);
    m.objects[i].person.as_mut().unwrap().custody.requested = Some(Service::Treat);
    super::work_gauntlet::care_conflict(m, true)?;
    if (0..=3).any(|rank| plan(m, &mut p, rank)) { return Err("Warden treated without Doctor".into()); }
    p.set_warden_priority(0);
    p.care.doctor = 1;
    p.care.skill = 0;
    if plan(m, &mut p, 1) { return Err("Unskilled physician accepted prisoner treatment".into()); }
    p.care.skill = 10;
    if plan(m, &mut p, 2) || !plan(m, &mut p, 1) || p.custody.task != Some(Service::Treat) {
        return Err("Prison care ignored medical rank".into());
    }
    let mut extra = p.clone();
    extra.custody = Custody::default();
    worker.person = Some(Box::new(p));
    m.objects.push(worker);
    if plan(m, &mut extra, 1) { return Err("Two workers reserved the same prisoner".into()); }
    let w = m.objects.len() - 1;
    {
        let p = m.objects[w].person.as_mut().unwrap();
        p.care.doctor = 0;
        p.set_warden_priority(1);
    }
    let before = m.objects[i].injuries.clone();
    escort(m, routes, w, 0.1);
    if m.objects[w].person.as_ref().unwrap().custody.busy() || m.objects[i].injuries != before {
        return Err("Disabled Doctor retained or completed prisoner treatment".into());
    }
    let bed = bed_for(m, m.objects[i].person.as_ref().unwrap()).ok_or("Missing case bed")?;
    let location = cooking::position(m, bed);
    {
        let p = m.objects[i].person.as_mut().unwrap();
        p.position = location;
        p.custody.jailed = true;
        p.custody.down = 0.;
        p.custody.visit = 90.;
        p.needs = default();
        p.energy = 90.;
        p.hunger = 90.;
        p.needs.water = 90.;
        p.custody.plan_in = 0.;
    }
    tick(m, routes, 0.1, true);
    extra.set_warden_priority(1);
    if plan(m, &mut extra, 1) { return Err("Unnecessary visit to a settled prisoner".into()); }
    // Block an actual food pickup with an empty map. No fake path solver:
    // the original job must fail and a new assignment must be possible.
    m.drops.clear();
    m.colony.stock[2] = 0;
    let p = m.objects[i].person.as_mut().unwrap();
    p.hunger = 1.;
    p.needs.water = 6.;
    p.custody.plan_in = 0.;
    tick(m, routes, 0.1, false);
    let mut guard = m.objects[w].person.take().unwrap();
    if !plan(m, &mut guard, 1) || guard.custody.task != Some(Service::Meal) {
        return Err("Hungry prisoner did not request a meal".into());
    }
    m.objects[w].person = Some(guard);
    tick(m, routes, 0.1, false);
    let c = &m.objects[i].person.as_ref().unwrap().custody;
    if !c.blocked.iter().any(|entry| entry.reason == Blocker::Food)
        || !c.requested.is_some_and(Service::water)
        || !label(&m.objects[i]).is_some_and(|v| v.contains(Blocker::Food.advice()))
    {
        return Err(format!("Unreachable meal failed to yield to water: {:?}", c.requested));
    }
    Ok(())
}
