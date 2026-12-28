//! Persist unfinished transactions, never a second copy of committed inventory.
//! A supply stop is removed as soon as its transfer commits. Only the remaining
//! stops and the current timed stage travel with a save.
use super::*;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Work {
    job: Job,
    fraction: f32,
    issued: bool,
    requested: bool,
    path: VecDeque<nav::Step>,
    pickups: VecDeque<tools::Pickup>,
    trip: Option<designated::Trip>,
    collection: Option<designated::Collection>,
    deliveries: Vec<(usize, u16)>,
    bed: Option<usize>,
    resting: bool,
    carried: bool,
    follow_up: Option<Action>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fishing: Option<fishing::Trip>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    eel_hunt: Option<([i32; 3], Vec3)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    animal_order: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    torch_target: Option<context::torch::Target>,
}

fn supported(p: &Person, action: Action) -> bool {
    // Unmarked prey and escorts have no stable target ID. Let their planner
    // choose again instead of trusting an obsolete array index.
    if action == Hunt {
        return p.eel_hunt.is_some();
    }
    !matches!(action, Camp(watch::Task::Stalk | watch::Task::Butcher) | Lead { .. } | Track | Hunt)
}

pub(super) fn safe_path(m: &Map, path: &VecDeque<nav::Step>) -> bool {
    path.len() <= 65_536 && path.iter().all(|s| {
        s.dest.is_finite() && s.dest.y.abs() <= 2048. && m.inside(tile(s.dest))
    })
}

impl Work {
    pub(super) fn capture(p: &Person) -> Option<Box<Self>> {
        let front = p.actions.front()?;
        if p.controlled
            || !supported(p, front.task.action)
        {
            return None;
        }
        Some(Box::new(Self {
            job: front.task,
            fishing: p.fishing,
            eel_hunt: p.eel_hunt,
            animal_order: p.animal_order,
            torch_target: p.torch_target,
            fraction: front.fraction(),
            issued: p.issued,
            requested: p.requested,
            path: p.path.clone(),
            pickups: p.pickups.clone(),
            trip: p.stock_trip.clone(),
            collection: p.collection,
            deliveries: p.harvest_load.clone(),
            bed: p.bed,
            resting: p.care.resting,
            carried: p.care.carried,
            follow_up: p.actions.iter().nth(1).map(|a| a.task.action)
                .filter(|a| matches!(a, Drink | Wash)),
        }))
    }

    fn valid(&self, m: &Map, p: &Person) -> bool {
        let j = self.job;
        if !(if j.action == Hunt { self.eel_hunt.is_some() } else { supported(p, j.action) })
            || p.stay || (p.drafted && j.action != Walk)
            || !p.position.is_finite() || !m.inside(tile(p.position)) || !m.inside(j.at)
            || !(0.0..=1.0).contains(&self.fraction)
            || !safe_path(m, &self.path)
            || !self.pickups.iter().all(|s| s.resumable(m))
            || self.bed.is_some_and(|i| j.action != Rest || !m.objects.get(i).is_some_and(beds::is_bed))
            || self.collection.is_some_and(|area| !area.resumable(m))
            || self.deliveries.iter().any(|&(item, _)| item >= crate::items::NAMES.len())
            || self.trip.as_ref().is_some_and(|trip| !trip.resumable(m))
        {
            return false;
        }
        match j.action {
            Cook { station } | Craft { station } => m.objects.get(station).is_some_and(|o|
                tile(cooking::position(m, o)) == j.at && cooking::station_action(o, station) == j.action
                    && cooking::valid(m, p, station)),
            Walk if self.torch_target.is_some() => self.torch_target.is_some_and(|t|
                t.approach == j.at && t.base.is_finite() && t.normal.is_finite()
                    && m.inside(tile(t.base)) && context::torch::supported(m, t.base, t.normal)),
            Fish => self.fishing.is_some_and(|trip| trip.resumable(m)),
            Hunt => self.eel_hunt.is_some_and(|(key, pos)| {
                pos.is_finite() && m.inside(tile(pos)) && !m.caught.contains(&key)
            }),
            HuntMarked | TameMarked | SlaughterMarked => self.animal_order.is_some_and(|id|
                crate::settlement::animals::jobs(m).any(|(mark, _)| {
                    mark.id == id && animal_work::action(mark) == j.action
                })),
            Camp(t) => t.item().is_none_or(|item| item < crate::items::NAMES.len()),
            Relocate { source, destination, .. } => m.inside(source) && m.inside(destination)
                && relocation::valid(m, j),
            BuildAt => build_now::valid(m, p, j.at),
            UnloadStockpile => p.stock_carry.is_some() || !self.deliveries.is_empty(),
            Clinic(t) => {
                use medicine::Task::*;
                let patient = t.target().and_then(|key| m.objects.iter().filter_map(beds::eligible)
                    .find(|q| q.origin == key));
                if t.target().is_some() && patient.is_none() {
                    return false;
                }
                match t {
                    Carry(_, i) => m.objects.get(i).is_some_and(beds::is_bed),
                    Dose(_, id) | Serve(_, id) => id < crate::items::NAMES.len(),
                    Prepare(_, part, id) | Operate(_, part, id) => part < 14 && id < crate::items::NAMES.len()
                        && patient.is_some_and(|q| q.care.order == Some((part, id))
                            && (!matches!(t, Operate(..)) || q.care.anaesthesia > 0.)),
                    _ => true,
                }
            }
            _ => true,
        }
    }

    fn resume(self, p: &mut Person) {
        p.assign(self.job);
        if self.job.action == Walk { p.torch_target = self.torch_target; }
        if self.job.action == Fish { p.fishing = self.fishing; }
        if self.job.action == Hunt { p.eel_hunt = self.eel_hunt; }
        if matches!(self.job.action, HuntMarked | TameMarked | SlaughterMarked) {
            p.animal_order = self.animal_order;
        }
        p.actions.restore_progress(self.fraction);
        if let Some(next) = self.follow_up
            && matches!((self.job.action, next), (Drink, Wash) | (Wash, Drink))
        {
            p.actions.push(Job { action: next, at: self.job.at }, next.seconds());
        }
        p.issued = self.issued;
        p.requested = self.requested;
        p.path = self.path;
        p.pickups = self.pickups;
        p.stock_trip = self.trip;
        p.collection = self.collection;
        p.harvest_load = self.deliveries;
        p.bed = self.bed;
        p.care.resting = self.resting && self.job.action == Rest;
        p.care.carried = p.care.resting && self.carried;
        p.resumed_work = true;
    }
}

pub(super) fn restore(m: &mut Map) {
    for i in 0..m.objects.len() {
        let o = &m.objects[i];
        let Some(p) = o.person.as_deref() else { continue };
        let Some(work) = p.saved_work.as_ref() else {
            // There may be one tick between taking the last stack and choosing
            // its storage cell. Resume with the committed cargo even for old saves.
            if p.stock_carry.is_some() && !p.stay && !p.drafted && !o.dead() && !o.undead() {
                m.objects[i].person.as_mut().unwrap().issued = true;
            }
            continue;
        };
        let valid = !o.dead() && !o.undead() && anchor(o) == p.origin && work.valid(m, p);
        let mut p = m.objects[i].person.take().unwrap();
        let work = p.saved_work.take().unwrap();
        p.saved_order = None;
        if valid {
            let job = work.job;
            work.resume(&mut p);
            if !designated::valid(m, &p, job) {
                p.cancel();
            }
        }
        if p.stock_carry.is_some() && p.job().is_none() && valid {
            p.issued = true;
        }
        m.objects[i].person = Some(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn villager_map() -> Map {
        let mut m = Map::blank(24);
        for x in [0, 1] {
            let mut o = Object::at("Villager", x, 0, 0);
            o.person = Some(Box::new(Person::new(&m, &o, x as usize)));
            m.objects.push(o);
        }
        m
    }

    fn round_trip(mut m: Map) -> Map {
        snapshot_orders(&mut m);
        let mut loaded: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        loaded.colony.watch_mode = m.colony.watch_mode;
        restore_orders(&mut loaded);
        loaded
    }

    #[test]
    fn moving_a_chair_resumes_the_carry_or_rejects_a_cancelled_destination() {
        let mut m = villager_map();
        let mut chair = Object::at("Chair", -1, 0, 0);
        chair.relocate_to = Some([3, 1]);
        let j = relocation::task(&chair, true).unwrap();
        m.objects.push(chair);
        let p = m.objects[0].person.as_mut().unwrap();
        p.assign(j);
        p.issued = true;
        p.actions.restore_progress(0.375);
        let mut m = round_trip(m);
        let p = m.objects[0].person.as_ref().unwrap();
        assert_eq!(p.job(), Some(j));
        assert!((p.actions.front().unwrap().fraction() - 0.375).abs() < 0.0001);
        m.objects[2].relocate_to = None;
        assert!(round_trip(m).objects[0].person.as_ref().unwrap().job().is_none());
    }

    #[test]
    fn saved_hunt_follows_the_mark_when_the_animal_moves_and_drops_cancelled_claims() {
        use crate::{settlement::{animals, Tool}, town_fauna};
        let mut m = villager_map();
        m.colony.fauna.animals.push(town_fauna::new_animal(
            town_fauna::Kind::Deer, 0, vec3(2.5, 0., 0.5), 0., 0.,
        ));
        assert_eq!(animals::paint(&mut m, Tool::Hunt, [2, 0], [2, 0]), 1);
        let mut routes = Routes::default();
        routes.rebuild(&m, 0);
        let mut p = m.objects[0].person.take().unwrap();
        assert!(animal_work::plan(&m, &mut p, &routes, &HashSet::new()));
        let key = p.animal_order.unwrap();
        m.objects[0].person = Some(p);
        m.colony.fauna.animals[0].position.x = 3.5;
        let mut m = round_trip(m);
        let mut p = m.objects[0].person.take().unwrap();
        animal_work::refresh(&m, &mut p, &routes);
        assert_eq!(p.animal_order, Some(key));
        assert_eq!(p.job().unwrap().at, ivec2(3, 0));
        m.objects[0].person = Some(p);
        animals::paint(&mut m, Tool::Cancel, [3, 0], [3, 0]);
        let m = round_trip(m);
        assert!(m.objects[0].person.as_ref().unwrap().job().is_none());
    }

    #[test]
    fn saved_camp_load_and_supply_commit_planks_only_once() {
        let mut m = villager_map();
        m.colony.store = [0, 0];
        m.colony.stock[0] = 2;
        let p = m.objects[0].person.as_mut().unwrap();
        p.bag[0] = 0;
        p.assign(Job { action: Camp(watch::Task::Load), at: IVec2::ZERO });
        p.actions.restore_progress(0.6);
        let mut m = round_trip(m);
        let mut p = m.objects[0].person.take().unwrap();
        assert_eq!(m.colony.stock[0] + p.bag[0], 2);
        assert!(p.actions.front().unwrap().fraction() > 0.59);
        let j = p.actions.advance(1.).unwrap();
        finish_with_routes(&mut m, &mut p, j, &Routes::default());
        m.objects[0].person = Some(p);
        let m = round_trip(m);
        assert_eq!((m.colony.stock[0], m.objects[0].person.as_ref().unwrap().bag[0]), (0, 2));
        let fixture = Action::Camp(watch::Task::SetUp("Bed"));
        assert_eq!(serde_json::from_slice::<Action>(&serde_json::to_vec(&fixture).unwrap()).unwrap(), fixture);
    }

    #[test]
    fn handoff_between_pickup_and_unload_delivers_exactly_once() {
        use crate::inventory::STICK;
        let mut m = villager_map();
        m.plan.zones.push(crate::settlement::Zone {
            id: 1, name: "Storage".into(), cells: [[3, 2]].into(), priority: 2,
            color: 0, allow: [true; 5], allow_items: None,
            pasture: false, growing: None, hidden: false,
        });
        crate::town_harvest::product(&mut m, vec3(-1.5, 0., 0.5), STICK, 7, 0);
        direct(&mut m, 0, [-2, 0], Some(crate::settlement::Kind::Haul));
        let mut t = Town { map: round_trip(m), ..default() };
        let mut e = Edit::default();
        for _ in 0..40 {
            test_advance(&mut t, &mut e, 1);
            if t.map.objects[0].person.as_ref().unwrap().stock_carry.is_some() { break; }
        }
        let worker = t.map.objects[0].person.as_ref().unwrap();
        assert!(worker.stock_carry.is_some() && t.map.drops.is_empty());
        t.map = round_trip(t.map);
        test_advance(&mut t, &mut e, 100);
        let m = round_trip(t.map);
        assert!(m.objects.iter().all(|o| o.person.as_ref().is_none_or(|p| p.stock_carry.is_none())));
        assert_eq!(m.drops.iter().filter(|d| d.loot.item == STICK).map(|d| d.loot.qty).sum::<u16>(), 7);
        assert!(m.drops.iter().all(|d| tile(Vec3::from_array(d.at)) == ivec2(3, 2)));
    }

    #[test]
    fn nested_equipment_and_loose_goods_keep_ownership_across_repeated_loads() {
        use crate::inventory::{CASE, RING, ROCK};
        let mut m = villager_map();
        let loot = |item, qty| crate::inventory::Loot {
            item, qty, wear: 0, origin: 0, fish: None, pack: None,
        };
        let mut f = crate::Fighter::new(-1.);
        f.pack = crate::carry::starter();
        f.put_in(0, loot(CASE, 1)).unwrap();
        f.put_in(22, loot(RING, 1)).unwrap();
        f.put_in(22, loot(RING, 1)).unwrap();
        m.objects[0].person.as_mut().unwrap().equipment.sync(&f);
        crate::town_harvest::product(&mut m, vec3(-2.5, 0., 0.5), ROCK, 5, 0);
        let gear = m.objects[0].person.as_ref().unwrap().equipment.clone();
        let drops = m.drops.clone();
        let m = round_trip(round_trip(m));
        assert_eq!(m.objects[0].person.as_ref().unwrap().equipment, gear);
        assert_eq!(m.drops, drops);
        let f = crate::town_health::fighter(&m.objects[0]);
        assert_eq!(f.contents(22).len(), 2);
    }

    #[test]
    fn walking_keeps_destination_across_first_navigation_rebuild() {
        let mut t = Town { map: villager_map(), ..default() };
        direct(&mut t.map, 0, [4, 0], None);
        let p = t.map.objects[0].person.as_ref().unwrap();
        assert!(p.issued && !p.path.is_empty());
        let route = p.path.clone();
        t.map = round_trip(t.map);
        assert_eq!(t.map.objects[0].person.as_ref().unwrap().path, route);
        test_advance(&mut t, &mut Edit::default(), 1);
        let p = t.map.objects[0].person.as_ref().unwrap();
        assert!(p.issued && p.job().is_some_and(|j| j.action == Walk && j.at == ivec2(4, 0)));
    }

    #[test]
    fn load_mid_surgery_keeps_the_bed_and_unspent_operation_time() {
        let mut m = villager_map();
        crate::town_health::expose(&mut m.objects[0], 0.01);
        m.objects[0].injuries.as_mut().unwrap().clinical.missing[10] = true;
        m.objects[0].injuries.as_mut().unwrap().parts[10] = 0;
        m.objects.push(Object::at("Bed", -1, 0, 0));
        let key = anchor(&m.objects[0]);
        let q = m.objects[0].person.as_mut().unwrap();
        q.assign(Job { action: Rest, at: IVec2::ZERO });
        q.bed = Some(2);
        q.care.resting = true;
        q.care.medicine = true;
        q.care.order = Some((10, crate::inventory::PEG_LEG));
        q.care.anaesthesia = 25.;
        let doctor = m.objects[1].person.as_mut().unwrap();
        doctor.care.skill = 8;
        let mut f = crate::Fighter::new(0.);
        f.store(crate::inventory::KNIFE, 1, None, 0).unwrap();
        f.store(crate::inventory::PEG_LEG, 1, None, 0).unwrap();
        doctor.equipment.sync(&f);
        let job = Job {
            action: Clinic(medicine::Task::Operate(key, 10, crate::inventory::PEG_LEG)),
            at: IVec2::ZERO,
        };
        doctor.assign(job);
        doctor.actions.restore_progress(0.5);
        let m = round_trip(round_trip(m));
        let q = m.objects[0].person.as_ref().unwrap();
        assert!(q.care.resting && q.bed == Some(2));
        assert_eq!((q.care.order, q.care.anaesthesia),
            (Some((10, crate::inventory::PEG_LEG)), 25.));
        let mut m = m;
        let doctor = m.objects[1].person.as_mut().unwrap();
        assert_eq!(doctor.job(), Some(job));
        assert_eq!(doctor.actions.front().unwrap().fraction(), 0.5);
        assert_eq!(doctor.care.operations, 0);

        let mut doctor = m.objects[1].person.take().unwrap();
        assert_eq!(doctor.actions.advance(job.action.seconds()).unwrap(), job);
        finish_with_routes(&mut m, &mut doctor, job, &Routes::default());
        m.objects[1].person = Some(doctor);
        let patient = m.objects[0].person.as_ref().unwrap();
        assert_eq!(patient.care.order, None);
        assert_eq!(patient.care.anaesthesia, 0.);
        assert!(!m.objects[0].injuries.as_ref().unwrap().clinical.missing[10]);
        assert_eq!(m.objects[0].injuries.as_ref().unwrap().clinical.implants[10],
            crate::town_health::clinical::PEG_LEG);
        assert_eq!(m.objects[1].person.as_ref().unwrap().care.operations, 1);
        assert!(!m.objects[1].person.as_ref().unwrap().equipment.has_loose(crate::inventory::PEG_LEG));
        assert!(m.objects[1].person.as_ref().unwrap().equipment.has_loose(crate::inventory::KNIFE));
        let m = round_trip(m);
        assert_eq!(m.objects[1].person.as_ref().unwrap().care.operations, 1);
        assert!(!m.objects[0].injuries.as_ref().unwrap().clinical.missing[10]);
    }

    #[test]
    fn crafting_progress_survives_a_reload_while_station_materials_are_short() {
        let mut m = villager_map();
        let mut station = Object::at("Sawbench", -1, 0, 0);
        station.batches = 1;
        m.objects.push(station);
        let at = tile(cooking::position(&m, &m.objects[2]));
        assert!(crate::town_pack::book::kitchen::missing(&m, 2).is_some());
        let worker = m.objects[0].person.as_mut().unwrap();
        worker.crafting = 1;
        worker.craft_priority = 1;
        let job = Job { action: Craft { station: 2 }, at };
        worker.assign(job);
        worker.actions.restore_progress(0.4);

        let mut m = round_trip(round_trip(m));
        let worker = m.objects[0].person.as_ref().unwrap();
        assert_eq!(worker.job(), Some(job));
        assert!((worker.actions.front().unwrap().fraction() - 0.4).abs() < 0.0001);
        assert!(crate::town_pack::book::kitchen::missing(&m, 2).is_some());

        let station_at = cooking::position(&m, &m.objects[2]);
        crate::town_harvest::product(
            &mut m,
            station_at,
            crate::inventory::LOG,
            1,
            0,
        );
        assert!(crate::town_pack::book::kitchen::missing(&m, 2).is_none());
        m = round_trip(m);
        let mut worker = m.objects[0].person.take().unwrap();
        assert_eq!(worker.job(), Some(job));
        assert!((worker.actions.front().unwrap().fraction() - 0.4).abs() < 0.0001);
        assert_eq!(worker.actions.advance(job.action.seconds()).unwrap(), job);
        finish_with_routes(&mut m, &mut worker, job, &Routes::default());
        m.objects[0].person = Some(worker);
        assert_eq!(m.objects[2].batches, 0);
        assert_eq!(m.drops.iter().filter(|d| d.loot.item == crate::inventory::PLANK)
            .map(|d| d.loot.qty).sum::<u16>(), 4);
        let m = round_trip(m);
        assert_eq!(m.objects[2].batches, 0);
        assert_eq!(m.drops.iter().filter(|d| d.loot.item == crate::inventory::PLANK)
            .map(|d| d.loot.qty).sum::<u16>(), 4);
    }

    #[test]
    fn saved_medical_pickup_claim_releases_on_cancel_and_resumes_once() {
        use crate::inventory::MEDICINE;
        let mut m = Map::blank(32);
        for x in [0, 1, 2] {
            let mut o = Object::at("Villager", x, 0, 0);
            o.person = Some(Box::new(Person::new(&m, &o, x as usize)));
            m.objects.push(o);
        }
        let mut bed = Object::at("Bed", -3, 0, 0);
        bed.medical = true;
        m.objects.push(bed);
        m.colony.watch_mode = true;
        m.colony.store = [0, 2];
        crate::town_health::expose(&mut m.objects[0], 0.01);
        m.objects[0].injuries.as_mut().unwrap().clinical.infection = 55.;
        let patient = m.objects[0].person.as_mut().unwrap();
        patient.assign(Job { action: Rest, at: IVec2::ZERO });
        patient.bed = Some(3);
        patient.care.resting = true;
        patient.care.medicine = true;
        patient.hunger = 95.;
        patient.needs.water = 95.;
        crate::town_harvest::product(&mut m, vec3(0.5, 0., 2.5), MEDICINE, 1, 0);
        let mut routes = Routes::default();
        routes.rebuild(&m, 1);

        let mut first = m.objects[1].person.take().unwrap();
        assert!(medicine::rounds(&m, &mut first, &routes, false));
        assert!(first.pickups.len() == 1);
        let source = first.pickups[0].source;
        m.objects[1].person = Some(first);
        m = round_trip(m);
        let claims = tools::Claims::read(&m);
        assert_eq!(claims.held(source, MEDICINE), 1);
        let owner = m.objects[1].person.as_ref().unwrap().name.clone();
        assert!(claims.describe(MEDICINE, claims.free_units(&m, MEDICINE))
            .is_some_and(|detail| detail.contains(owner.as_str())));
        assert_eq!(m.drops[0].loot.qty, 1);

        let mut second = m.objects[2].person.take().unwrap();
        assert!(!medicine::rounds(&m, &mut second, &routes, false));
        m.objects[2].person = Some(second);
        let mut first = m.objects[1].person.take().unwrap();
        first.cancel();
        m.objects[1].person = Some(first);
        assert_eq!(tools::Claims::read(&m).held(source, MEDICINE), 0);

        let mut second = m.objects[2].person.take().unwrap();
        assert!(medicine::rounds(&m, &mut second, &routes, false));
        let job = second.job().unwrap();
        assert_eq!(job.action, Clinic(medicine::Task::Dose(anchor(&m.objects[0]), MEDICINE)));
        m.objects[2].person = Some(second);
        m = round_trip(m);
        assert_eq!(tools::Claims::read(&m).held(source, MEDICINE), 1);
        assert_eq!(m.drops[0].loot.qty, 1);

        let mut second = m.objects[2].person.take().unwrap();
        second.position = vec3(0.5, 0., 2.5);
        assert!(tools::collect(&mut m, &mut second));
        m.objects[2].person = Some(second);
        m = round_trip(m);
        assert_eq!(tools::Claims::read(&m).held(source, MEDICINE), 0);
        let mut second = m.objects[2].person.take().unwrap();
        let job = second.actions.advance(medicine::Task::Dose(anchor(&m.objects[0]), MEDICINE).seconds()).unwrap();
        finish_with_routes(&mut m, &mut second, job, &routes);
        assert_eq!(second.care.doses, 1);
        assert!(!second.equipment.has_loose(MEDICINE));
        m.objects[2].person = Some(second);
        assert!(m.drops.is_empty());
        let m = round_trip(m);
        assert_eq!(m.objects[2].person.as_ref().unwrap().care.doses, 1);
        assert!(m.drops.is_empty());
    }

    #[test]
    fn pickup_after_a_reload_commits_once_and_ignores_a_deleted_target() {
        let mut m = villager_map();
        crate::town_harvest::product(&mut m, vec3(-1.5, 0., 0.5), crate::inventory::STICK, 1, 0);
        designated::direct_pickup(&mut m, 0, designated::LooseTarget::Drop(0), false).unwrap();
        let p = m.objects[0].person.as_mut().unwrap();
        assert_eq!(p.job().unwrap().action, TakeLoose);
        let mut missing = m.clone();
        missing.drops.clear();
        assert!(round_trip(missing).objects[0].person.as_ref().unwrap().job().is_none());
        let mut t = Town { map: round_trip(m), ..default() };
        let p = t.map.objects[0].person.as_ref().unwrap();
        assert!(p.stock_trip.is_some() && p.issued);
        test_advance(&mut t, &mut Edit::default(), 25);
        assert!(t.map.drops.is_empty());
        let reloaded = round_trip(t.map);
        assert!(reloaded.drops.is_empty());
        assert!(reloaded.objects[0].person.as_ref().unwrap().stock_trip.is_none());
        let mut inventory = crate::town_health::fighter(&reloaded.objects[0]);
        let sticks: u16 = std::iter::from_fn(|| inventory.carried(&[crate::inventory::STICK]))
            .map(|loot| loot.qty).sum();
        assert_eq!(sticks, 1);
    }

    #[test]
    fn legacy_save_with_committed_cargo_resumes_delivery_without_recreating_work() {
        let mut m = villager_map();
        // Use the former on-disk representation, before optional hunt
        // products and extra stacks were introduced.
        let cargo: designated::Cargo = serde_json::from_value(serde_json::json!({
            "origin":[0,0],
            "loot":{"item":crate::inventory::STICK, "qty":3, "wear":0,
                    "origin":0, "fish":null, "pack":null}
        })).unwrap();
        let p = m.objects[0].person.as_mut().unwrap();
        p.stock_carry = Some(cargo.clone());
        // A legacy save has cargo but no active-work snapshot or old order.
        p.saved_work = None;
        p.saved_order = None;

        let mut m = round_trip(m);
        let p = m.objects[0].person.as_ref().unwrap();
        assert!(p.issued);
        assert_eq!(p.stock_carry.as_ref(), Some(&cargo));

        m = round_trip(m);
        let p = m.objects[0].person.as_ref().unwrap();
        assert!(p.issued);
        assert_eq!(p.stock_carry.as_ref(), Some(&cargo));
        assert_eq!(m.drops.iter().filter(|d| d.loot.item == crate::inventory::STICK)
            .map(|d| d.loot.qty).sum::<u16>(), 0);
    }
}
