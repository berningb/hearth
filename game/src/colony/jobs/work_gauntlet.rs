use super::*;
use std::collections::HashSet;

/// Check the real dispatch path with each work tier in Watch and in a
/// player-run settlement. This stays headless and runs on in-memory maps.
pub(super) fn run(_t: &mut Town, _e: &mut Edit, seed: u32) -> Result<(), String> {
    for watch_mode in [false, true] {
        let label = if watch_mode { "Watch" } else { "Manual" };
        for rank in 0..=3 {
            let mut map = watch::world(seed);
            let station = make_kitchen(&mut map, watch_mode)?;
            let mut routes = Routes::default();
            routes.rebuild(&map, 0);
            let mut taken = HashSet::new();
            let mut work = 0usize;
            let mut off_leaks = Vec::new();
            let mut wrong_rank = Vec::new();

            for index in 0..map.objects.len() {
                if !map.objects[index].resident() || map.objects[index].dead() { continue; }
                let Some(mut p) = map.objects[index].person.take() else { continue; };
                p.cancel();
                set_rank(&mut p, rank);
                p.hunger = 100.;
                p.energy = 100.;
                p.needs.water = 100.;
                p.position = station + Vec3::X;
                if rank == 0 {
                    p.care.doctor = 0;
                    p.care.rescue = 0;
                    p.set_warden_priority(0);
                }
                super::plan(&map, &mut p, &routes, &taken, index, &[]);
                if let Some(job) = p.job() {
                    if let Some(actual_rank) = p.work_rank(job) {
                        work += 1;
                        if rank == 0 {
                            off_leaks.push(format!("{}:{}", p.name, job.action.label()));
                        } else if actual_rank != rank {
                            wrong_rank.push(format!("{}:{} expected={rank} got={actual_rank}", p.name, job.action.label()));
                        }
                        taken.insert(job.at);
                    }
                }
                map.objects[index].person = Some(p);
            }

            if !off_leaks.is_empty() {
                return Err(format!("FAIL {label} Off assigned work: {}", off_leaks.join(", ")));
            }
            if !wrong_rank.is_empty() {
                return Err(format!("FAIL {label} rank={rank} assignments bypassed configured tier: {}", wrong_rank.join(", ")));
            }
            if rank > 0 && work == 0 {
                return Err(format!("FAIL {label} rank={rank} had no eligible work assignment despite seeded kitchen"));
            }
            println!("PASS priorities {label} rank={rank}: {work} work assignments, Off leaks={}", off_leaks.len());
        }
    }
    kitchen_watch(seed)?;
    mixed_rank_competition(seed, false)?;
    mixed_rank_competition(seed, true)?;
    for watch_mode in [false, true] {
        for rank in [0, 1, 3] {
            let mut map = watch::world(seed);
            let station = make_kitchen(&mut map, watch_mode)?;
            let mut routes = Routes::default();
            routes.rebuild(&map, 0);
            let mut active = 0;
            for i in 0..map.objects.len() {
                if !map.objects[i].resident() { continue; }
                let Some(mut p) = map.objects[i].person.take() else { continue };
                p.cancel();
                set_rank(&mut p, 0);
                p.cook_priority = rank;
                p.position = station + Vec3::X;
                p.needs.water = 90.;
                p.hunger = 90.;
                p.energy = 95.;
                p.care.doctor = 0;
                p.care.rescue = 0;
                p.set_warden_priority(0);
                super::plan(&map, &mut p, &routes, &HashSet::new(), i, &[]);
                if p.job().is_some_and(is_cook) { active += 1; }
                map.objects[i].person = Some(p);
            }
            if (active > 0) != (rank != 0) {
                return Err(format!("Kitchen-only dispatch failed mode={watch_mode}, rank={rank}: {active}"));
            }
        }
    }
    println!("PASS isolated kitchen Off, 1 and 3 in both modes");
    Ok(())
}

pub(super) fn care_conflict(m: &Map, medical: bool) -> Result<(), String> {
    for watch_mode in [true, false] {
        let mut map = m.clone();
        let station = make_kitchen(&mut map, watch_mode)?;
        let mut routes = Routes::default();
        routes.rebuild(&map, 0);
        let villager = Object::at("Villager", 1, 0, 0);
        for (care, cooking, expect_care) in [(3, 1, false), (1, 3, true), (0, 1, false), (3, 0, true)] {
            let mut p = Person::new(&map, &villager, 0);
            set_rank(&mut p, 0);
            p.set_warden_priority(if medical { 0 } else { care });
            p.care.doctor = if medical { care } else { 0 };
            p.care.skill = 10;
            p.care.rescue = 0;
            p.cook_priority = cooking;
            p.position = station + Vec3::Z;
            p.energy = 90.;
            p.hunger = 90.;
            p.needs.water = 90.;
            super::plan(&map, &mut p, &routes, &HashSet::new(), 0, &[]);
            if p.custody.warding() != expect_care
                || !expect_care && !p.job().is_some_and(is_cook)
            {
                return Err(format!("FAIL care priority: Watch={watch_mode} medical={medical} care={care} cooking={cooking} got {}", p.activity()));
            }
        }
    }
    println!("PASS {} vs cooking: 1 beats 3 in either direction, Off yields in both modes",
        if medical { "Doctor" } else { "Warden" });
    Ok(())
}

fn set_rank(p: &mut Person, rank: u8) {
    p.cook_priority = rank;
    p.craft_priority = rank;
    p.fish_priority = rank;
    p.mine_priority = rank;
    p.build_priority = rank;
    for i in 0..4 {
        let mut current = p.priorities()[i];
        while current != rank {
            p.cycle_priority(i);
            current = p.priorities()[i];
        }
    }
}

fn kitchen_watch(seed: u32) -> Result<(), String> {
    let mut counts = [0usize; 2];
    for enabled in [false, true] {
        let mut map = watch::world(seed);
        map.colony.watch_mode = true;
        let station = make_kitchen(&mut map, true)?;
        let mut routes = Routes::default();
        routes.rebuild(&map, 0);
        let taken = HashSet::new();
        for index in 0..map.objects.len() {
            if !map.objects[index].resident() || map.objects[index].dead() { continue; }
            let Some(mut p) = map.objects[index].person.take() else { continue; };
            p.cancel();
            set_rank(&mut p, 0);
            p.cook_priority = u8::from(enabled);
            p.hunger = 100.;
            p.energy = 100.;
            p.needs.water = 100.;
            p.position = station + Vec3::X;
            super::plan(&map, &mut p, &routes, &taken, index, &[]);
            if let Some(job) = p.job().filter(|j| p.work_rank(*j).is_some()) {
                if is_cook(job) {
                    counts[usize::from(enabled)] += 1;
                    if !enabled {
                        return Err(format!("FAIL Watch kitchen Off assigned {}", job.action.label()));
                    }
                }
            }
            map.objects[index].person = Some(p);
        }
    }
    if counts[1] == 0 {
        return Err("FAIL Watch kitchen priority 1 produced no work assignment".into());
    }
    println!("PASS Watch kitchen: Off={} work jobs, priority 1={} work jobs", counts[0], counts[1]);
    Ok(())
}

fn mixed_rank_competition(seed: u32, watch_mode: bool) -> Result<(), String> {
    let label = if watch_mode { "Watch" } else { "Manual" };
    let mut observed = [0usize; 2];
    for cook_rank in [0, 1] {
        let mut map = watch::world(seed);
        map.colony.watch_mode = watch_mode;
        let station = make_kitchen(&mut map, watch_mode)?;
        let tree_at = ivec2(2, 1);
        map.objects.push(Object::at("Pine", tree_at.x, tree_at.y, 0));
        map.plan.orders.push(crate::settlement::Order { kind: crate::settlement::Kind::Chop, at: tree_at.to_array() });

        let mut routes = Routes::default();
        routes.rebuild(&map, 0);
        let taken = HashSet::new();
        let mut observed_jobs = Vec::new();
        for index in 0..map.objects.len() {
            if !map.objects[index].resident() || map.objects[index].dead() { continue; }
            let Some(mut p) = map.objects[index].person.take() else { continue; };
            p.cancel();
            set_rank(&mut p, 2);
            p.cook_priority = cook_rank;
            p.care.doctor = 0;
            p.care.rescue = 0;
            p.set_warden_priority(0);
            p.hunger = 100.;
            p.energy = 100.;
            p.needs.water = 100.;
            p.position = station + Vec3::X;
            let mut fighter = crate::Fighter::new(-1.);
            fighter.bag.fill(None);
            fighter.bag[crate::inventory::HAND] = Some(crate::inventory::AXE);
            fighter.durability.fill(0);
            fighter.gear = 0;
            p.equipment = crate::town_pack::Equipment::capture(&fighter, 0);
            super::plan(&map, &mut p, &routes, &taken, index, &[]);
            if let Some(job) = p.job() {
                observed_jobs.push(format!("{}:{}:{:?}", p.name, job.action.label(), p.work_rank(job)));
                if p.work_rank(job) == Some(1) && is_cook(job) { observed[usize::from(cook_rank)] += 1; }
                if cook_rank == 0 && p.work_rank(job) == Some(2) && matches!(job.action, FellMarked | Chop) { observed[0] += 1; }
            }
            map.objects[index].person = Some(p);
        }
        if observed[usize::from(cook_rank)] == 0 {
            println!("DIAG priorities {label} cook={cook_rank}: {}", observed_jobs.join(", "));
        }
    }
    if observed[1] == 0 {
        return Err(format!("FAIL {label} mixed-rank conflict never selected rank-1 cooking; rank-2/off run work={}", observed[0]));
    }
    if observed[0] == 0 {
        return Err(format!("FAIL {label} competing rank-2 fallback was not available when cooking was Off"));
    }
    println!("PASS priorities {label} mixed conflict: rank-1 cooking={}; rank-2 marked chopping with cooking Off={}", observed[1], observed[0]);
    Ok(())
}

fn is_cook(job: Job) -> bool {
    matches!(job.action, Cook { .. } | Camp(watch::Task::Bakery(_)))
}

fn make_kitchen(m: &mut Map, watch_mode: bool) -> Result<Vec3, String> {
    // Prepare a usable camp stockpile before dispatch; fresh Watch maps may
    // otherwise spend the entire probe on their one-time founding guard.
    watch::prepare_camp(m);
    m.colony.watch_mode = watch_mode;
    m.colony.minutes = 720.;
    m.colony.stock[2] = 12;
    m.drops.retain(|d| !matches!(d.loot.item, crate::inventory::BREAD | crate::inventory::COOKED_MEAT));
    let index = if let Some(index) = m.objects.iter().position(|o| o.kind == "Stove") {
        crate::town_pack::book::kitchen::clear(&mut m.objects[index]);
        index
    } else {
        let mut stove = Object::at("Stove", 0, 0, 0);
        m.objects.push(stove);
        m.objects.len() - 1
    };
    if !crate::town_pack::book::kitchen::adjust(&mut m.objects[index], 1, true) {
        return Err("FAIL kitchen fixture could not schedule cooked-meat batch".into());
    }
    let station = crate::town_colony::cooking::position(m, &m.objects[index]);
    let store = m.colony.store;
    crate::town_harvest::product(
        m,
        Vec3::new(store[0] as f32 + 0.5, 0., store[1] as f32 + 0.5),
        crate::inventory::MEAT,
        12,
        0,
    );
    Ok(station)
}
