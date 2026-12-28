use super::*;
#[test]
fn two_doctors_one_dose_interrupted_fetch_and_disabled_doctor() {
    let mut t = ward();
    let m = &mut t.map;
    m.colony.fauna = crate::town_fauna::wilderness();
    m.colony.watch_mode = true;
    m.colony.store = [0, 2];
    let q = m.objects[0].person.as_mut().unwrap();
    q.care.resting = true;
    q.assign(Job {
        action: Rest,
        at: IVec2::ZERO,
    });
    m.objects[0].injuries.as_mut().unwrap().clinical.infection = 55.;
    crate::town_harvest::product(m, vec3(0.5, 0., 2.5), MEDICINE, 1, 0);
    let mut r = Routes::default();
    r.rebuild(m, 1);
    let mut p = m.objects[1].person.take().unwrap();
    assert!(rounds(m, &mut p, &r, false));
    assert!(!p.pickups.is_empty());
    m.objects[1].person = Some(p);
    let mut other = m.objects[2].person.take().unwrap();
    assert!(!rounds(m, &mut other, &r, false));
    m.objects[1].person.as_mut().unwrap().cancel();
    assert_eq!(m.drops[0].loot.qty, 1);
    other.care.doctor = 0;
    assert!(!rounds(m, &mut other, &r, false));
    other.care.doctor = 2;
    assert!(rounds(m, &mut other, &r, false));
    assert_eq!(task(&other), Some(Dose(anchor(&m.objects[0]), MEDICINE)));
}
#[test]
fn cooked_stock_beats_carried_raw_and_strict_meals_wait() {
    let mut t = ward();
    let m = &mut t.map;
    let mut p = m.objects[0].person.take().unwrap();
    p.hunger = 20.;
    p.bag[2] = 1;
    crate::town_harvest::product(m, vec3(1.5, 0., 0.5), COOKED_MEAT, 1, 0);
    let j = needs::choices(m, &p, Eat)[0];
    assert_eq!(j.at, ivec2(1, 0));
    finish_with_routes(m, &mut p, j, &Routes::default());
    assert_eq!((p.bag[2], p.care.cooked), (1, 1));
    p.meals = diet::MealPolicy::CookedOnly;
    p.hunger = 5.;
    assert!(!p.eat_carried_meal());
    p.care.emergency_raw = true;
    assert!(p.eat_carried_meal());
    assert_eq!(p.care.raw, 1);
}
#[test]
fn damp_garment_keeps_water_and_condition_through_handoff() {
    let mut a = crate::town_pack::Equipment::default();
    let mut f = crate::Fighter::new(-1.);
    f.wear(31);
    a.sync(&f);
    a.wet_clothing(64);
    a.apply(&mut f);
    let coat = f.take_slot(21).unwrap();
    a.sync(&f);
    assert_eq!(a.moisture[1], 0);
    let coat: crate::inventory::Loot =
        serde_json::from_str(&serde_json::to_string(&coat).unwrap()).unwrap();
    let mut b = crate::Fighter::new(-1.);
    b.wear(0);
    let pocket = b.receive_loot(coat, None).unwrap();
    b.swap_slots(pocket, 21);
    let mut eq = crate::town_pack::Equipment::capture(&b, 0);
    assert_eq!(eq.moisture[1], 64);
    assert_eq!(b.wear_at(21), 3);
    eq.dry_clothing(64);
    eq.apply(&mut b);
    assert_eq!(b.wear_at(21), 3);
}
#[test]
fn comfort_increases_work_without_changing_walk_rate() {
    let mut t = ward();
    let p = t.map.objects[0].person.as_mut().unwrap();
    let base = p.efficiency();
    for (comfort, factor) in [(0., 0.8), (50., 1.), (100., 1.1)] {
        p.needs.comfort = comfort;
        assert!((p.work_efficiency() - base * factor).abs() < 0.0001);
        assert_eq!(base, p.efficiency());
    }
}
#[test]
fn poured_water_is_charged_once_and_roof_blocks_rain() {
    let mut t = ward();
    let m = &mut t.map;
    let mut room = Object::at("Room", 0, 0, 0);
    room.roof = 0;
    m.objects.push(room);
    m.objects.push(Object::at("Firepit", 1, 0, 0));
    t.weather = [0, 100, 4];
    fire::advance(&mut t, 22.);
    let m = &mut t.map;
    assert!(fire::lit(m.objects.last().unwrap()));
    let mut p = m.objects[1].person.take().unwrap();
    let mut f = crate::Fighter::new(-1.);
    p.equipment.apply(&mut f);
    f.store(crate::inventory::CUP, 1, None, 2).unwrap();
    p.equipment.sync(&f);
    for _ in 0..2 {
        finish(m, &mut p, &Routes::default(), Fire(1), ivec2(1, 0));
    }
    assert!(!fire::lit(m.objects.last().unwrap()));
    assert!(p.equipment.take_water());
    assert!(!p.equipment.take_water());
}
fn ward() -> Town {
    let mut t = Town::default();
    t.map = Map::blank(32);
    t.weather = [15, 0, 20];
    let m = &mut t.map;
    for x in [0, 1, 2] {
        let mut o = Object::at("Villager", x, 0, 0);
        let mut p = Person::new(m, &o, x as usize);
        p.delay = 0.;
        p.needs.water = 95.;
        p.hunger = 95.;
        let mut f = crate::Fighter::new(-1.);
        f.bag.fill(None);
        f.bandages = 0;
        f.gear = 0;
        f.durability.fill(0);
        f.pack = None;
        f.waist = None;
        p.equipment = crate::town_pack::Equipment::capture(&f, 0);
        o.person = Some(Box::new(p));
        m.objects.push(o);
    }
    let mut bed = Object::at("Bed", -3, 0, 0);
    bed.medical = true;
    m.objects.push(bed);
    crate::town_health::expose(&mut m.objects[0], 0.01);
    t
}
fn give(o: &mut Object, id: usize, n: u16) {
    let q = o.person.as_mut().unwrap();
    let mut f = crate::Fighter::new(0.);
    q.equipment.apply(&mut f);
    assert!(f.store(id, n, None, 0).is_some());
    q.equipment.sync(&f);
}
#[test]
fn rescue_and_tend_critical_patient_once() {
    let mut t = ward();
    let v = t.map.objects[0].injuries.as_mut().unwrap();
    v.clinical.infection = 85.;
    give(&mut t.map.objects[1], MEDICINE, 1);
    give(&mut t.map.objects[2], MEDICINE, 1);
    let mut r = Routes::default();
    let mut e = Edit::default();
    for _ in 0..165 {
        simulate(&mut t, &mut e, &mut r, 0.1);
    }
    let m = &t.map;
    let q = m.objects[0].person.as_ref().unwrap();
    let total = |count: fn(&Care) -> u32| {
        m.objects
            .iter()
            .filter_map(beds::eligible)
            .map(|q| count(&q.care))
            .sum::<u32>()
    };
    assert_eq!(q.sleeping_bed(), Some(3));
    assert_eq!(total(|a| a.rescues), 1);
    assert_eq!(total(|a| a.doses), 1);
    assert!(m.objects[0].injuries.as_ref().unwrap().clinical.infection < 80.);
    assert_eq!(m.objects[3].bed_owner, None);
}
#[test]
fn operation_interruption_preserves_materials_and_exact_side() {
    let mut t = ward();
    let m = &mut t.map;
    m.objects[0].injuries.as_mut().unwrap().parts[10] = 3;
    let k = anchor(&m.objects[0]);
    let at = ivec2(0, 0);
    let q = m.objects[0].person.as_mut().unwrap();
    q.assign(Job { action: Rest, at });
    q.care.resting = true;
    q.bed = Some(3);
    q.care.order = Some((10, 0));
    give(&mut m.objects[1], MEDKIT, 2);
    give(&mut m.objects[1], KNIFE, 1);
    give(&mut m.objects[1], PEG_LEG, 1);
    let mut p = m.objects[1].person.take().unwrap();
    let r = Routes::default();
    finish(m, &mut p, &r, Operate(k, 10, 0), at);
    assert!(!m.objects[0].injuries.as_ref().unwrap().clinical.missing[10]);
    finish(m, &mut p, &r, Prepare(k, 10, 0), at);
    assert!(m.objects[0].person.as_ref().unwrap().care.anaesthesia > 0.);
    let saved = serde_json::to_string(&m.objects[0].person.as_ref().unwrap().care).unwrap();
    let mut restored: Care = serde_json::from_str(&saved).unwrap();
    assert_eq!(restored.order, Some((10, 0)));
    assert_eq!(restored.anaesthesia, 30.);
    restored.resting = true;
    m.objects[0].person.as_mut().unwrap().care = restored;
    finish(m, &mut p, &r, Prepare(k, 10, 0), at);
    assert!(p.equipment.has_loose(MEDKIT));
    m.objects[0].person.as_mut().unwrap().care.order = None;
    finish(m, &mut p, &r, Operate(k, 10, 0), at);
    assert!(!m.objects[0].injuries.as_ref().unwrap().clinical.missing[10]);
    m.objects[0].person.as_mut().unwrap().care.order = Some((10, 0));
    finish(m, &mut p, &r, Operate(k, 10, 0), at);
    assert_eq!(m.objects[0].person.as_ref().unwrap().care.anaesthesia, 0.);
    let v = m.objects[0].injuries.as_ref().unwrap();
    assert!(v.clinical.missing[10] && !v.clinical.missing[13]);
    let slow = c::body_function(v).walk;
    m.objects[0].person.as_mut().unwrap().care.order = Some((10, PEG_LEG));
    finish(m, &mut p, &r, Prepare(k, 10, PEG_LEG), at);
    finish(m, &mut p, &r, Operate(k, 10, PEG_LEG), at);
    let v = m.objects[0].injuries.as_ref().unwrap();
    assert!(c::body_function(v).walk > slow && c::body_function(v).walk < 1.);
    assert!(!p.equipment.has_loose(PEG_LEG));
    assert!(!p.equipment.has_loose(MEDKIT));
    let saved = serde_json::to_string(v).unwrap();
    let restored: crate::town_health::Vitals = serde_json::from_str(&saved).unwrap();
    assert_eq!(restored.clinical.implants[10], 1);
}
#[test]
fn clock_pauses_and_cold_exposure_recovers_faster_in_bed() {
    let mut t = ward();
    let o = &mut t.map.objects[0];
    crate::town_health::expose(o, 80.);
    let mut other = t.map.clone();
    let q = t.map.objects[0].person.as_mut().unwrap();
    q.assign(Job {
        action: Rest,
        at: IVec2::ZERO,
    });
    q.bed = Some(3);
    let state = t.map.objects[0].injuries.clone();
    crate::town_health::advance(&mut t.map, 0.);
    assert_eq!(state, t.map.objects[0].injuries);
    for _ in 0..100 {
        crate::town_health::advance(&mut t.map, 0.1);
        crate::town_health::advance(&mut other, 0.1);
    }
    let illness = |m: &Map| m.objects[0].injuries.as_ref().unwrap().clinical.wet_illness;
    assert!(illness(&t.map) < illness(&other));
}

#[test]
fn bedside_menu_reserves_exact_patient_and_spends_one_bandage_at_completion() {
    use super::super::context::{Command, Target, issue, options};
    use crate::{care::BANDAGE, town_health as health};
    let mut town = ward();
    let m = &mut town.map;
    let bone = health::Bone {
        key: health::key(&m.objects[0]),
        part: 0,
    };
    assert!(health::hit(
        &mut m.objects[0],
        bone,
        Vec3::ZERO,
        10.,
        health::Injury::Laceration
    ));
    let key = anchor(&m.objects[0]);
    let q = m.objects[0].person.as_mut().unwrap();
    q.position = vec3(-2.5, 0., 0.5);
    q.assign(Job {
        action: Rest,
        at: ivec2(-3, 0),
    });
    q.bed = Some(3);
    q.care.resting = true;
    q.care.medicine = false;
    let clicked = Target::Object(3);
    let entry = |m: &Map, actor, target| {
        options(m, actor, target)
            .unwrap()
            .1
            .into_iter()
            .find(|e| matches!(e.command, Command::Care(..)))
            .unwrap()
    };
    assert!(entry(m, 1, clicked).blocked.is_some());
    give(&mut m.objects[1], BANDAGE, 1);
    let command = entry(m, 1, clicked).command;
    assert_eq!(command, entry(m, 1, Target::Object(0)).command);
    issue(m, 1, clicked, command).unwrap();
    assert!(entry(m, 2, clicked).blocked.is_some());
    let mut worker = m.objects[1].person.take().unwrap();
    let job = worker.job().unwrap();
    assert_eq!(job.action, Clinic(Wound(key, c::Procedure::Bandage)));
    worker.position = worker.path.back().map_or(worker.position, |s| s.dest);
    let mut r = Routes::default();
    r.rebuild(m, 1);
    finish_with_routes(m, &mut worker, job, &r);
    assert!(!c::needs(m.objects[0].injuries.as_ref().unwrap()).treatment);
    let mut f = crate::Fighter::new(0.);
    worker.equipment.apply(&mut f);
    assert!(f.carried(&[BANDAGE]).is_none());
    m.objects[1].person = Some(worker);
    assert!(issue(m, 1, clicked, command).is_err());
    assert!(m.objects[1].person.as_ref().unwrap().job().is_none());
}

#[test]
fn rescue_permission_interrupts_ordinary_work_without_doctor_rank() {
    let mut town = ward();
    let m = &mut town.map;
    let mut routes = Routes::default();
    routes.rebuild(m, 1);
    let q = m.objects[0].person.as_mut().unwrap();
    q.assign(Job { action: Rest, at: IVec2::ZERO });
    q.care.resting = true;
    m.objects[0].injuries.as_mut().unwrap().clinical.infection = 85.;
    let mut helper = m.objects[1].person.take().unwrap();
    helper.assign(Job { action: Walk, at: ivec2(3, 0) });
    helper.care.doctor = 0;
    helper.care.rescue = 0;
    assert!(!respond(m, &mut helper, &routes, 1.));
    helper.care.rescue = 1;
    assert!(respond(m, &mut helper, &routes, 1.));
    assert_eq!(task(&helper), Some(Rescue(anchor(&m.objects[0]))));
}

#[test]
fn bedridden_patient_gets_fruit_and_a_single_drink_without_wasting_supplies() {
    use crate::inventory::{APPLE, CUP};
    let mut town = ward();
    let m = &mut town.map;
    let key = anchor(&m.objects[0]);
    let q = m.objects[0].person.as_mut().unwrap();
    q.assign(Job { action: Rest, at: IVec2::ZERO });
    q.care.resting = true;
    q.meals = diet::MealPolicy::CookedOnly;
    q.hunger = 30.;
    q.needs.water = 20.;
    give(&mut m.objects[1], APPLE, 2);
    give(&mut m.objects[1], CUP, 1);
    let mut worker = m.objects[1].person.take().unwrap();
    let mut f = crate::Fighter::new(0.);
    worker.equipment.apply(&mut f);
    let slot = f.bag.iter().position(|&v| v == Some(CUP)).unwrap();
    f.set_wear(slot, 2);
    worker.equipment.sync(&f);
    let mut routes = Routes::default();
    routes.rebuild(m, 1);
    for _ in 0..2 {
        finish(m, &mut worker, &routes, Water(key), IVec2::ZERO);
    }
    assert_eq!(m.objects[0].person.as_ref().unwrap().needs.water, 45.);
    assert!(worker.equipment.has_water());
    finish(m, &mut worker, &routes, Serve(key, APPLE), IVec2::ZERO);
    assert_eq!(m.objects[0].person.as_ref().unwrap().hunger, 30.);
    m.objects[0].person.as_mut().unwrap().meals = diet::MealPolicy::PreferCooked;
    assert!(rounds(m, &mut worker, &routes, false));
    assert_eq!(task(&worker), Some(Serve(key, APPLE)));
    finish(m, &mut worker, &routes, Serve(key, APPLE), IVec2::ZERO);
    assert!(m.objects[0].person.as_ref().unwrap().hunger > 35.);
    assert!(worker.equipment.has_loose(APPLE));
}

#[test]
fn ill_sole_doctor_gets_an_ordinary_bed_and_awaits_a_qualified_replacement() {
    let mut town = ward();
    let m = &mut town.map;
    m.colony.minutes = 720.;
    m.objects[3].medical = false;
    m.objects[0].injuries.as_mut().unwrap().clinical.infection = 87.;
    for index in [1, 2] {
        m.objects[index].person.as_mut().unwrap().care.doctor = 0;
        give(&mut m.objects[index], MEDICINE, 1);
    }
    let mut routes = Routes::default();
    let mut edit = Edit::default();
    for _ in 0..165 {
        simulate(&mut town, &mut edit, &mut routes, 0.1);
    }
    let m = &mut town.map;
    let patient = m.objects[0].person.as_ref().unwrap();
    assert_eq!(patient.sleeping_bed(), Some(3));
    assert!(!m.objects[3].medical);
    assert_eq!(m.objects.iter().filter_map(beds::eligible).map(|q| q.care.doses).sum::<u32>(), 0);
    assert!(m.objects[0].injuries.as_ref().unwrap().clinical.infection >= 80.);
    let mut replacement = m.objects[1].person.take().unwrap();
    replacement.cancel();
    replacement.care.doctor = 2;
    assert!(rounds(m, &mut replacement, &routes, true));
    assert_eq!(task(&replacement), Some(Dose(anchor(&m.objects[0]), MEDICINE)));
}

#[test]
fn stale_dose_cannot_charge_an_unrelated_item_or_repeat_during_cooldown() {
    let mut town = ward();
    let m = &mut town.map;
    let key = anchor(&m.objects[0]);
    m.objects[0].injuries.as_mut().unwrap().clinical.infection = 55.;
    let patient = m.objects[0].person.as_mut().unwrap();
    patient.assign(Job { action: Rest, at: IVec2::ZERO });
    patient.care.resting = true;
    give(&mut m.objects[1], MEDICINE, 2);
    give(&mut m.objects[1], KNIFE, 1);
    let mut helper = m.objects[1].person.take().unwrap();
    let routes = Routes::default();
    finish(m, &mut helper, &routes, Dose(key, KNIFE), IVec2::ZERO);
    assert_eq!(helper.care.doses, 0);
    assert!(helper.equipment.has_loose(KNIFE));
    for _ in 0..2 {
        finish(m, &mut helper, &routes, Dose(key, MEDICINE), IVec2::ZERO);
    }
    assert_eq!(helper.care.doses, 1);
    assert!(helper.equipment.has_loose(MEDICINE));
    assert_eq!(m.objects[0].person.as_ref().unwrap().care.next, 20.);
}
