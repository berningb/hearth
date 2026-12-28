//! Patient orders are saved. Walking and reservations are rebuilt from live jobs.
#[cfg(test)]
#[path = "medicine/medical_emergency.rs"]
mod medical_emergency;
use super::*;
use crate::{
    inventory::{
        BREAD, COOKED_MEAT, HOOK, KNIFE, MEDICINE, MEDKIT, PEG_LEG, PROSTHETIC,
        RATION, STICK, WOOD_ARM, WOOD_LEG,
    },
    town_fire as fire,
    town_health::clinical as c,
};
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub(crate) struct Care {
    pub wet: f32,
    pub moisture_change: f32,
    pub doctor: u8,
    pub patient: u8,
    pub rest: u8,
    pub rescue: u8,
    pub skill: u8,
    pub medicine: bool,
    pub order: Option<(usize, usize)>,
    pub anaesthesia: f32,
    pub aftercare: f32,
    pub next: f32,
    pub doses: u32,
    pub operations: u32,
    pub rescues: u32,
    pub cooked: u32,
    pub raw: u32,
    pub emergency_raw: bool,
    #[serde(skip)]
    pub resting: bool,
    #[serde(skip)]
    pub carried: bool,
    #[serde(skip)]
    pub check_in: f32,
}
impl Default for Care {
    fn default() -> Self {
        Self {
            wet: 0.,
            moisture_change: 0.,
            cooked: 0,
            raw: 0,
            emergency_raw: false,
            doctor: 2,
            patient: 1,
            rest: 2,
            rescue: 1,
            skill: 10,
            medicine: true,
            order: None,
            anaesthesia: 0.,
            aftercare: 0.,
            next: 0.,
            doses: 0,
            operations: 0,
            rescues: 0,
            resting: false,
            carried: false,
            check_in: 0.,
        }
    }
}
type Key = [i32; 4];
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Task {
    Dose(Key, usize),
    Wound(Key, c::Procedure),
    Rescue(Key),
    Carry(Key, usize),
    Serve(Key, usize),
    Water(Key),
    Fill(Option<Key>),
    Prepare(Key, usize, usize),
    Operate(Key, usize, usize),
    Fire(u8),
    Warm,
}
use Task::*;
impl Task {
    pub(super) fn label(self) -> &'static str {
        match self {
            Fill(_) => "Filling a water vessel",
            Wound(_, step) => step.label(),
            Dose(..) => "Tending with medicine",
            Rescue(_) => "Going to rescue patient",
            Carry(..) => "Carrying patient to bed",
            Serve(..) => "Feeding patient",
            Water(_) => "Bringing patient water",
            Prepare(..) => "Preparing surgery",
            Operate(..) => "Operating",
            Fire(1) => "Dousing fire",
            Fire(2) => "Adding fuel",
            Fire(_) => "Relighting fire",
            Warm => "Drying by fire",
        }
    }
    pub(super) fn seconds(self) -> f32 {
        match self {
            Operate(..) => 6.,
            Warm => 8.,
            Wound(_, c::Procedure::Stitch) => 3.,
            Wound(..) | Dose(..) => 2.,
            _ => 1.,
        }
    }
    pub(super) fn doctor(self) -> bool {
        matches!(
            self,
            Fill(Some(_)) | Wound(..) | Dose(..) | Prepare(..) | Operate(..) | Water(_) | Serve(..)
        )
    }
    pub(super) fn target(self) -> Option<Key> {
        match self {
            Fill(Some(k))
            | Wound(k, _)
            | Dose(k, _)
            | Rescue(k)
            | Carry(k, _)
            | Serve(k, _)
            | Water(k)
            | Prepare(k, ..)
            | Operate(k, ..) => Some(k),
            _ => None,
        }
    }
}
pub(super) fn task(p: &Person) -> Option<Task> {
    if let Clinic(t) = p.job()?.action {
        Some(t)
    } else {
        None
    }
}
fn water_trip(m: &Map, p: &mut Person, r: &Routes, patient: Option<&Person>) -> bool {
    use crate::inventory::{CANTEEN, CUP};
    for id in [CUP, CANTEEN] {
        let mut f = crate::Fighter::new(0.);
        p.equipment.apply(&mut f);
        let missing = (!f.bag.contains(&Some(id))).then_some(id);
        let Some((sup, from)) = tools::prepare(m, r, p.position, &mut f, missing) else {
            continue;
        };
        if !f.bag.contains(&Some(id)) {
            continue;
        }
        for source in needs::choices(m, p, Drink) {
            if let Some(path) = r.find(m, from, source) {
                let end = path.back().map_or(from, |s| s.dest);
                if let Some(q) = patient
                    && approach(
                        m,
                        r,
                        end,
                        Job {
                            at: tile(q.position),
                            action: Clinic(Water(q.origin)),
                        },
                        q,
                    )
                    .is_none()
                {
                    continue;
                }
                p.assign(Job {
                    at: source.at,
                    action: Clinic(Fill(patient.map(|q| q.origin))),
                });
                sup.start(p, path);
                return true;
            }
        }
    }
    false
}
fn down(o: &Object) -> bool {
    o.injuries
        .as_ref()
        .is_some_and(|v| c::status(v).critical || c::body_function(v).walk < 0.2 || v.blood < 32.)
}
fn bed(m: &Map, r: &Routes, pos: Vec3, id: Option<u64>) -> Option<(usize, VecDeque<nav::Step>)> {
    r.bed_route(m, pos, id, true).or_else(|| r.bed(m, pos, id))
}
pub(super) fn patient(m: &Map, i: usize, p: &mut Person, r: &Routes, dt: f32) {
    let o = &m.objects[i];
    if p.care.carried {
        if m.objects
            .iter()
            .filter_map(beds::eligible)
            .any(|a| matches!(task(a),Some(Carry(k,_)) if k==p.origin))
        {
            return;
        }
        p.care.carried = false;
        p.bed = None;
    }
    let a = &mut p.care;
    a.next = (a.next - dt).max(0.);
    a.aftercare = (a.aftercare - dt).max(0.);
    a.anaesthesia = (a.anaesthesia - dt).max(0.);
    let critical = down(o) || a.anaesthesia > 0.;
    let sick = o.injuries.as_ref().is_some_and(|v| {
        let n = c::needs(v);
        (a.patient > 0 && n.treatment)
            || (a.rest > 0
                && (n.bed_rest
                    || n.medicine
                    || v.clinical.sick
                        > match a.rest {
                            1 => 1.,
                            2 => 3.,
                            _ => 8.,
                        }
                    || v.hp < 70 && v.blood < 95.))
    });
    let rest = critical || a.order.is_some() || a.aftercare > 0. || sick;
    if !rest || (!critical && p.hunger.min(p.needs.water) < 13. && a.order.is_none()) {
        if a.resting {
            p.cancel();
            p.care.resting = false;
        }
        return;
    }
    if p.care.resting && p.job().is_some_and(|j| j.action == Rest) {
        if p.bed.is_none()
            && !critical
            && let Some((idx, path)) = bed(m, r, p.position, p.bed_resident)
        {
            p.bed = Some(idx);
            p.path = path;
        }
        return;
    }
    p.care.resting = true;
    p.assign(Job {
        action: Rest,
        at: tile(p.position),
    });
    if !critical && let Some((idx, path)) = bed(m, r, p.position, p.bed_resident) {
        p.bed = Some(idx);
        p.path = path;
    }
}
fn approach(m: &Map, r: &Routes, from: Vec3, j: Job, q: &Person) -> Option<VecDeque<nav::Step>> {
    if let Some(i) = q.bed {
        return r.fixture_path(m, from, m.objects.get(i)?, |pos| {
            pos.distance(q.position) <= 2.6
        });
    }
    r.find(m, from, j)
        .filter(|path| path.back().map_or(from, |s| s.dest).distance(q.position) <= 2.6)
}
fn route(m: &Map, p: &mut Person, r: &Routes, t: Task, at: IVec2, items: &[usize]) -> bool {
    let mut f = crate::Fighter::new(0.);
    p.equipment.apply(&mut f);
    let missing: Vec<_> = items
        .iter()
        .copied()
        .filter(|id| f.packed_count(*id) == 0 && !f.bag.contains(&Some(*id)))
        .collect();
    let Some((sup, from)) = tools::prepare(m, r, p.position, &mut f, missing) else {
        return false;
    };
    let j = Job {
        at,
        action: Clinic(t),
    };
    let path = if let Some(k) = t.target() {
        m.objects
            .iter()
            .filter_map(beds::eligible)
            .find(|q| q.origin == k)
            .and_then(|q| approach(m, r, from, j, q))
    } else {
        r.find(m, from, j)
    };
    let Some(path) = path else { return false };
    if matches!(t, Wound(_, c::Procedure::RemoveArrow))
        && !f.receive(crate::inventory::ARROWS, 1, None)
    {
        return false;
    }
    p.assign(j);
    sup.start(p, path);
    true
}
fn available(q: &Person) -> bool {
    q.care.resting && q.resting() && !q.care.carried && !q.issued && !q.controlled && !q.drafted
}

pub(super) fn patient_at(m: &Map, i: usize) -> Option<&Object> {
    let o = m.objects.get(i)?;
    if beds::is_bed(o) {
        m.objects.iter().find(|o| {
            beds::eligible(o).is_some_and(|q| q.sleeping_bed() == Some(i) && available(q))
        })
    } else {
        beds::eligible(o).filter(|q| available(q)).map(|_| o)
    }
}

// Include the actual owner on a player's failed care order. Automatic
// rounds keep the cheap static reason and never allocate feedback text.
pub(super) fn care_blocker(m: &Map, actor: usize, patient: &Object, reason: &str) -> String {
    let Some(q) = beds::eligible(patient) else { return reason.into() };
    if reason == "Another caregiver is attending"
        && let Some(other) = m.objects.iter().filter_map(beds::eligible)
            .find(|p| task(p).and_then(Task::target) == Some(q.origin))
    {
        let at = tile(other.position);
        return format!("{} caring at {}, {}", other.name, at.x, at.y);
    }
    let mut supplies = vec![];
    match reason {
        "Need reachable medicine or medkit" => supplies.extend([MEDICINE, MEDKIT]),
        "Need reachable bandage and patient" | "Need reachable stick, bandage and patient" => {
            if let Some(step) = patient.injuries.as_ref().and_then(|v| c::procedure(v)) {
                supplies.extend_from_slice(step.supplies());
            }
        }
        "Check surgery supplies and route" => {
            supplies.push(KNIFE);
            if let Some((_, id)) = q.care.order.filter(|&(_, id)| id != 0) { supplies.push(id); }
            if q.care.anaesthesia <= 7. { supplies.push(MEDKIT); }
        }
        _ => return reason.into(),
    }
    let claims = tools::Claims::except(m, None, None, Some(actor));
    for id in supplies {
        if let Some(detail) = claims.describe(id, claims.free_units(m, id)) {
            return format!("{} / {detail}", crate::items::NAMES[id]);
        }
    }
    reason.into()
}

// Only commit a route after all supplies and the final approach have been checked.
pub(super) fn visit_patient(
    m: &Map,
    p: &mut Person,
    r: &Routes,
    o: &Object,
    direct: bool,
) -> Result<(), &'static str> {
    let q = beds::eligible(o)
        .filter(|q| available(q))
        .ok_or("Patient no longer resting")?;
    let k = q.origin;
    if k == p.origin
        || p.drafted
        || p.controlled
        || p.care.resting
        || p.stock_carry.is_some()
        || p.hunger.min(p.needs.water) < 12.
    {
        return Err("Caregiver unavailable");
    }
    if m.objects
        .iter()
        .filter_map(beds::eligible)
        .any(|a| a.origin != p.origin && task(a).and_then(Task::target) == Some(k))
    {
        return Err("Another caregiver is attending");
    }
    let at = tile(q.position);
    let urgent = down(o);
    if urgent
        && q.bed.is_none()
        && (direct || p.care.rescue > 0)
        && bed(m, r, q.position, q.bed_resident).is_some()
        && route(m, p, r, Rescue(k), at, &[])
    {
        return Ok(());
    }
    if !direct && p.care.doctor == 0 {
        return Err("Doctor disabled");
    }
    let mut reason = "No care due";
    if let Some(v) = &o.injuries
        && (q.care.patient > 0 || urgent)
    {
        if let Some(step) = c::procedure(v) {
            if route(m, p, r, Wound(k, step), at, step.supplies()) {
                return Ok(());
            }
            reason = match step {
                c::Procedure::Bandage => "Need reachable bandage and patient",
                c::Procedure::Splint => "Need reachable stick, bandage and patient",
                c::Procedure::RemoveArrow => "Check route and space for arrow",
                _ => "Cannot reach patient",
            };
        }
        if q.care.next <= 0. && (c::needs(v).medicine || v.clinical.sick > 10.) {
            if q.care.medicine {
                for id in [MEDICINE, MEDKIT] {
                    if route(m, p, r, Dose(k, id), at, &[id]) {
                        return Ok(());
                    }
                }
                reason = "Need reachable medicine or medkit";
            } else {
                reason = "Medicine disabled for patient";
            }
        }
    }
    if q.needs.water < 35. {
        if p.equipment.has_water() {
            if route(m, p, r, Water(k), at, &[]) {
                return Ok(());
            }
        } else if water_trip(m, p, r, Some(q)) {
            return Ok(());
        }
        reason = "Need water and a cup or canteen";
    }
    if q.hunger < 35. {
        let raw = crate::inventory::FOOD_ITEMS.into_iter().filter(|&id| !diet::cooked(id));
        for id in [COOKED_MEAT, BREAD, RATION].into_iter().chain(raw) {
            if diet::may_eat(q.meal_policy(), id) && route(m, p, r, Serve(k, id), at, &[id]) {
                return Ok(());
            }
        }
        reason = "Need reachable permitted food";
    }
    if let Some((part, id)) = q.care.order
        && q.sleeping_bed().is_some()
    {
        if p.care.skill < 8 {
            return Err("Surgery needs medical skill 8");
        }
        if !q.care.medicine {
            return Err("Medicine disabled for patient");
        }
        let mut items = vec![KNIFE];
        if id != 0 {
            items.push(id);
        }
        let t = if q.care.anaesthesia > 7. {
            Operate(k, part, id)
        } else {
            items.push(MEDKIT);
            Prepare(k, part, id)
        };
        if route(m, p, r, t, at, &items) {
            return Ok(());
        }
        reason = "Check surgery supplies and route";
    }
    Err(reason)
}

fn emergency(o: &Object) -> bool {
    down(o) || crate::town_health::urgency(o)
}

// Check between ordinary work steps. Never abandon cargo, player orders or another patient.
pub(super) fn respond(m: &Map, p: &mut Person, r: &Routes, dt: f32) -> bool {
    if p.drafted
        || p.issued
        || p.requested
        || p.care.resting
        || (p.care.doctor == 0 && p.care.rescue == 0)
        || !p.harvest_load.is_empty()
        || p.stock_carry.is_some()
        || p.holds_furniture()
        || p.job().is_none_or(|j| {
            !matches!(
                j.action,
                Rest | Walk
                    | Play
                    | Sit
                    | Chat
                    | Chop
                    | Plant
                    | Harvest
                    | Tend
                    | SowGrowing
                    | TendGrowing
                    | HarvestGrowing
                    | BuildAt
                    | Cook { .. }
                    | Craft { .. }
            )
        })
    {
        return false;
    }
    p.care.check_in -= dt;
    if p.care.check_in > 0. {
        return false;
    }
    p.care.check_in = 1.;
    rounds(m, p, r, true)
}

pub(super) fn rounds(m: &Map, p: &mut Person, r: &Routes, urgent_only: bool) -> bool {
    if p.care.resting
        || p.stock_carry.is_some()
        || p.hunger.min(p.needs.water) < 12.
        || (p.care.doctor == 0 && p.care.rescue == 0)
    {
        return false;
    }
    let mut patients: Vec<_> = m
        .objects
        .iter()
        .filter_map(|o| {
            let q = beds::eligible(o)?;
            if !available(q) || (urgent_only && !emergency(o)) {
                return None;
            }
            Some((o, q))
        })
        .collect();
    patients.sort_by_key(|(o, q)| {
        (
            !emergency(o),
            !down(o),
            std::cmp::Reverse(o.injuries.as_ref().map_or(0, |v| {
                let status = c::status(v);
                status.infection.max(status.local_infection).max(100. - v.blood) as u32
            })),
            !o.injuries.as_ref().is_some_and(|v| c::needs(v).treatment),
            q.care.patient,
            q.hunger.min(q.needs.water) as i32,
        )
    });
    patients
        .into_iter()
        .any(|(o, _)| visit_patient(m, p, r, o, false).is_ok())
}

pub(super) fn plan(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>) -> bool {
    if p.hunger.min(p.needs.water) < 12. || p.care.resting || p.stock_carry.is_some() {
        return false;
    }
    if rounds(m, p, r, true) {
        return true;
    }
    for o in m
        .objects
        .iter()
        .filter(|o| matches!(o.kind.as_str(), "Firepit" | "Fireplace"))
    {
        let at = o.pos();
        if taken.contains(&at) {
            continue;
        }
        let s = o.fire.unwrap_or_default();
        let order = if o.fire_order != 0 {
            o.fire_order
        } else if m.colony.watch_mode && !s.lit && s.wet < 0.15 {
            if s.fuel <= 0. { 2 } else { 3 }
        } else {
            0
        };
        if order == 1 && !p.equipment.has_water() && water_trip(m, p, r, None) {
            return true;
        }
        if order == 2 { continue; }
        if order > 0
            && (order != 1 || p.equipment.has_water())
            && route(
                m,
                p,
                r,
                Fire(order),
                at,
                &[],
            )
        {
            return true;
        }
        if fire::lit(o)
            && p.hunger.min(p.needs.water) > 30.
            && (p.care.wet > 45. || p.equipment.clothing_wetness() > 45)
            && route(m, p, r, Warm, at, &[])
        {
            return true;
        }
    }
    false
}
// Routine refuelling belongs to hauling. Dousing a fire and warming up
// are immediate safety responses and remain in the emergency pass.
pub(super) fn fuel(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>) -> bool {
    if !p.allows(p.priorities()[3]) { return false; }
    m.objects.iter().any(|o| {
        matches!(o.kind.as_str(), "Firepit" | "Fireplace") && !taken.contains(&o.pos())
            && (o.fire_order == 2 || o.fire_order == 0 && m.colony.watch_mode && {
                let fire = o.fire.unwrap_or_default();
                !fire.lit && fire.wet < 0.15 && fire.fuel <= 0.
            })
            && route(m, p, r, Fire(2), o.pos(), &[STICK])
    })
}

pub(super) fn follow(m: &mut Map, p: &Person) {
    if let Some(Carry(k, _)) = task(p)
        && let Some(q) = m
            .objects
            .iter_mut()
            .filter_map(|o| o.person.as_deref_mut())
            .find(|q| q.origin == k && q.care.resting && !q.issued && !q.controlled && !q.drafted)
    {
        q.position = p.position;
    }
}
pub(super) fn replacement(part: usize) -> usize {
    match part {
        2 | 3 | 5 | 6 => WOOD_ARM,
        4 | 7 => HOOK,
        8 | 11 => WOOD_LEG,
        _ => PEG_LEG,
    }
}
pub(super) fn operation(part: usize, id: usize) -> c::Operation {
    if id == 0 {
        c::Operation::Amputate(part)
    } else {
        c::Operation::Install {
            joint: part,
            implant: match id {
                PROSTHETIC => c::PROSTHETIC,
                HOOK => c::HOOK,
                WOOD_ARM => c::WOOD_ARM,
                WOOD_LEG => c::WOOD_LEG,
                PEG_LEG => c::PEG_LEG,
                _ => 0,
            },
        }
    }
}
pub(super) fn finish(m: &mut Map, p: &mut Person, r: &Routes, t: Task, at: IVec2) {
    let mut f = crate::Fighter::new(0.);
    p.equipment.apply(&mut f);
    if let Fill(patient) = t {
        if needs::source(m, at)
            && (tile(p.position) - at).length_squared() <= 4
            && let Some(slot) = f.bag.iter().position(|id| {
                matches!(id, Some(crate::inventory::CUP | crate::inventory::CANTEEN))
            })
        {
            f.set_wear(slot, 3);
            p.equipment.sync(&f);
            if let Some(k) = patient
                && let Some(q) = m
                    .objects
                    .iter()
                    .filter_map(beds::eligible)
                    .find(|q| q.origin == k && available(q) && q.needs.water < 35.)
            {
                route(m, p, r, Water(k), tile(q.position), &[]);
            }
        }
        return;
    }
    if let Fire(order) = t {
        if (tile(p.position) - at).length_squared() > 1 {
            return;
        }
        if let Some(o) = m
            .objects
            .iter_mut()
            .find(|o| o.pos() == at && matches!(o.kind.as_str(), "Firepit" | "Fireplace"))
        {
            if o.fire_order != 0 && o.fire_order != order {
                return;
            }
            match order {
                1 if fire::lit(o) && p.equipment.take_water() => {
                    fire::douse(o, 1.);
                }
                2 if f.carried(&[STICK]).is_some() => {
                    fire::refuel(o, 1800.);
                    p.equipment.sync(&f);
                }
                3 => {
                    fire::relight(o);
                }
                _ => {}
            }
            o.fire_order = 0;
        }
        return;
    }
    let Some(k) = t.target() else { return };
    let Some(i) = m.objects.iter().position(|o| {
        beds::eligible(o).is_some_and(|q| {
            q.origin == k
                && q.care.resting
                && !q.issued
                && !q.controlled
                && !q.drafted
                && q.position.distance(p.position) <= 2.6
        })
    }) else {
        return;
    };
    let q = m.objects[i].person.as_ref().unwrap();
    if t.doctor()
        && (!available(q)
            || (matches!(t, Wound(..) | Dose(..)) && q.care.patient == 0 && !down(&m.objects[i])))
    {
        return;
    }
    if t == Rescue(k) {
        if available(q)
            && down(&m.objects[i])
            && q.bed.is_none()
            && let Some((idx, path)) = bed(m, r, p.position, q.bed_resident)
        {
            p.assign(Job {
                action: Clinic(Carry(k, idx)),
                at: m.objects[idx].pos(),
            });
            p.path = path;
            let passenger = m.objects[i].person.as_mut().unwrap();
            passenger.bed = Some(idx);
            passenger.care.carried = true;
        }
        return;
    }
    let lit = (360. ..1200.).contains(&m.colony.minutes) || fire::warmth_at(m, q.position) > 0.;
    let quality = 1.
        + p.care.skill as f32 * 0.25
        + if q
            .bed
            .and_then(|b| m.objects.get(b))
            .is_some_and(|o| o.medical)
        {
            3.
        } else {
            0.
        }
        + p.needs.hygiene / 100.
        + if lit { 1. } else { 0. };
    let in_bed = q.sleeping_bed().is_some_and(|idx| m.objects.get(idx).is_some_and(beds::is_bed));
    let o = &mut m.objects[i];
    let q = o.person.as_mut().unwrap();
    match t {
        Carry(_, idx) => {
            q.position = p.position;
            q.care.carried = false;
            q.bed = Some(idx);
            p.care.rescues += 1;
        }
        Water(_) => {
            if q.needs.water < 35. && p.equipment.take_water() {
                q.drink_cup();
            }
        }
        Serve(_, id) => {
            if q.hunger < 35.
                && diet::may_eat(q.meal_policy(), id)
                && let Some(l) = f.carried(&[id])
                && q.eat_portion(id, l.wear)
            {
                p.equipment.sync(&f);
            }
        }
        Wound(_, step) => {
            let Some(v) = o.injuries.as_mut() else { return };
            if c::bedside(v, &mut f, step) {
                p.equipment.sync(&f);
                // Keep the reservation through extraction, stitching and dressing.
                if let Some(next) = c::procedure(v) {
                    let at = tile(q.position);
                    route(m, p, r, Wound(k, next), at, next.supplies());
                }
            }
        }
        Dose(_, id) => {
            let Some(v) = o.injuries.as_mut() else { return };
            if !matches!(id, MEDICINE | MEDKIT)
                || q.care.next > 0.
                || !q.care.medicine
                || !(c::needs(v).medicine || v.clinical.sick > 10.)
                || f.carried(&[id]).is_none()
            {
                return;
            }
            p.equipment.sync(&f);
            p.care.doses += 1;
            c::give_dose(v, quality * if id == MEDKIT { 2. } else { 1. });
            q.care.next = 20.;
        }
        Prepare(_, part, id) | Operate(_, part, id) => {
            if q.care.order != Some((part, id))
                || !in_bed
                || !q.care.medicine
                || !tools::has_tool(p, KNIFE)
                || p.care.skill < 8
            {
                return;
            }
            let Some(v) = o.injuries.as_mut() else { return };
            let mut result = v.clone();
            if c::operate(&mut result, operation(part, id)).is_err() {
                q.care.order = None;
                return;
            }
            if matches!(t, Prepare(..)) {
                if q.care.anaesthesia > 7. || f.carried(&[MEDKIT]).is_none() {
                    return;
                }
                p.equipment.sync(&f);
                q.care.anaesthesia = 30.;
            } else {
                if q.care.anaesthesia <= 0. || id != 0 && f.carried(&[id]).is_none() {
                    return;
                }
                p.equipment.sync(&f);
                p.equipment.work_use(KNIFE);
                *v = result;
                q.care.order = None;
                q.care.anaesthesia = 0.;
                q.care.aftercare = 60.;
                p.care.operations += 1;
                if quality < 4. {
                    v.clinical.infection = (v.clinical.infection + 12.).min(100.);
                }
            }
        }
        _ => {}
    }
}
