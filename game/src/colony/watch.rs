use super::*;
#[path = "watch/camp.rs"]
mod camp;
pub(super) use camp::{personal, idle};
#[path = "watch/record.rs"]
mod record;
#[path = "watch/townscape.rs"]
mod townscape;
#[path = "watch/defenses.rs"]
mod defenses;
#[path = "watch/defense_check.rs"]
mod defense_check;
pub(crate) use defense_check::check;
pub(super) use camp::{STONE, Task, assign, finish, migrate, pile, retreat, wake_for_need};
pub(crate) use record::Recorder;

/// Run the normal Watch clock without opening a renderer or loading a save.
pub(crate) fn headless() -> Result<(), String> {
    let mut args = std::env::args().skip(2);
    let days = args
        .next()
        .and_then(|v| v.parse::<u32>().ok())
        .filter(|v| (1..=3650).contains(v))
        .ok_or("Expected 1 to 3650 days")?;
    let seed = args
        .next()
        .unwrap_or_else(|| "731".into())
        .parse::<u16>()
        .map_err(|_| "Expected seed 0 to 65535")? as u32;
    let scenario = args.next();
    if args.next().is_some() {
        return Err("Usage: --watch-days DAYS [SEED] [depleted|solo|bandits|peaceful|custody|escape|stocked|bare|priorities]".into());
    }
    run_days(days, seed, scenario.as_deref())
}
fn prepare_custody(m: &mut Map, scenario: &str) -> Result<(), String> {
    // Use the same on-duty team for the paired room comparison. One
    // sleeping or occupied worker must not invalidate the comparison.
    let mut wardens = 0;
    for p in m.objects.iter_mut().filter_map(|o| o.person.as_mut()) {
        p.set_warden_priority(0);
    }
    for p in m.objects.iter_mut().filter(|o| o.resident() && !o.dead()).filter_map(|o| o.person.as_mut()) {
        p.set_warden_priority(1);
        p.care.doctor = 1;
        p.care.skill = 10;
        let mut kit = crate::Fighter::new(0.);
        p.equipment.apply(&mut kit);
        kit.store(crate::care::BANDAGE, 2, None, 0).ok_or("Could not store bandages")?;
        p.equipment.sync(&kit);
        wardens += 1;
    }
    if wardens == 0 { return Err("No warden".into()); }
    let bed = cell::demo(m);
    if scenario == "stocked" {
        let mut bucket = Object::at("Water Bucket", 11, 9, 0);
        bucket.group = m.objects[bed].group;
        bucket.bucket_water = crate::town::BUCKET_CAPACITY;
        m.objects.push(bucket);
        crate::town_harvest::product(m, Vec3::new(11.5, 0., 11.5), crate::inventory::BREAD, 18, 0);
    }
    let mut actor = Object::at("Villager", -4, 1, 0);
    let mut guest = Person::new(m, &actor, 4);
    guest.bandit = Some(1);
    guest.name = "Rowan".into();
    guest.skills[2] = 17;
    actor.person = Some(Box::new(guest));
    // Split damage across torso and head. A single 79-point head hit is lethal.
    let torso = crate::town_health::Bone { key: crate::town_health::key(&actor), part: 0 };
    crate::town_health::hit(&mut actor, torso, Vec3::ZERO, 45., crate::town_health::Injury::Bite);
    crate::town_health::hurt(&mut actor, 34.);
    m.objects.push(actor);
    let index = m.objects.len() - 1;
    let msg = captivity::action(m, index);
    if !m.objects[index].person.as_ref().unwrap().custody.ordered() { return Err(msg); }
    Ok(())
}

fn run_days(days: u32, seed: u32, scenario: Option<&str>) -> Result<(), String> {
    let mut t = Town::default();
    let mut e = Edit::default();
    crate::editor::open_watch_seed(&mut t, &mut e, seed);
    if scenario == Some("priorities") {
        super::work_gauntlet::run(&mut t, &mut e, seed)?;
        let mut cases = world(seed);
        cases.colony.minutes = 720.;
        prepare_custody(&mut cases, "custody")?;
        let mut routes = Routes::default();
        routes.rebuild(&cases, 0);
        captivity::exercise(&mut cases, &routes)?;
        println!("PASS prison care: Doctor Off, medical skill, rank, reservation, blocked supply fallback");
        return Ok(());
    }
    match scenario {
        None | Some("bandits") => {}
        Some("peaceful") => t.map.colony.bandits.disabled = true,
        Some("custody" | "escape" | "stocked" | "bare") => {
            let m = &mut t.map;
            m.colony.bandits.disabled = true;
        }
        Some("solo") => {
            let m = &mut t.map;
            m.objects.retain(|o| o.kind != "Villager");
            arrive(m, 0, 0, 0);
            m.colony.watch_arrivals = 1;
            m.colony.solo_start = Some(true);
        }
        Some("depleted") => {
            let m = &mut t.map;
            for i in 3..26 {
                arrive(m, i, (i % 5) as i32 - 2, (i / 5) as i32 - 2);
            }
            let exhausted = [
                crate::inventory::ROCK,
                crate::inventory::GRAIN,
                crate::inventory::COOKED_MEAT,
                crate::inventory::BREAD,
            ];
            m.drops.retain(|drop| !exhausted.contains(&drop.loot.item));
            m.colony.stock = [0; 3];
            m.colony.solo_start = Some(false);
        }
        Some(_) => return Err("Expected depleted, solo, bandits, peaceful, custody or escape".into()),
    }
    simulate(&mut t, &mut e, days * DAY_SECONDS as u32, 20, scenario.unwrap_or("standard"))
}

/// Run a bounded slice on an in-memory copy. This path never publishes a save.
pub(crate) fn slot_sample() -> Result<(), String> {
    let mut args = std::env::args().skip(2);
    let slot = args.next().and_then(|s| s.parse::<u8>().ok()).ok_or("Expected slot")?;
    let seconds = args.next().and_then(|s| s.parse::<u32>().ok())
        .filter(|v| (1..=DAY_SECONDS as u32).contains(v)).ok_or("Expected 1 second to one day")?;
    let speed = args.next().and_then(|s| s.parse::<u8>().ok())
        .filter(|v| matches!(v, 1 | 5 | 10 | 20)).ok_or("Expected 1, 5, 10 or 20")?;
    let shortage = match args.next().as_deref() {
        None => false,
        Some("shortage") => true,
        _ => return Err("Expected shortage or no modifier".into()),
    };
    if args.next().is_some() { return Err("Usage: --watch-slot SLOT SECONDS SPEED [shortage]".into()); }
    let mut map = crate::editor::read(slot).ok_or("Cannot load Watch checkpoint")?;
    restore_orders(&mut map);
    if shortage {
        // Retain beds, crops and workshops. Exhaust only the camp's immediate supplies.
        map.colony.stock[2] = 0;
        map.drops.retain(|d| !matches!(d.loot.item, crate::inventory::BREAD | crate::inventory::COOKED_MEAT
            | crate::inventory::HOE | crate::inventory::ROCK | crate::inventory::FLOUR));
        for o in &mut map.objects {
            if let Some(p) = o.person.as_deref_mut() {
                p.hunger = p.hunger.min(12.);
            }
        }
    }
    let mut t = Town {
        size: map.size, seed: map.seed.unwrap_or_default(), map,
        active: true, game_only: true, ..default()
    };
    let mut e = Edit::default();
    e.watch = true;
    take_over(&mut t);
    simulate(&mut t, &mut e, seconds, speed, if shortage { "shortage" } else { "checkpoint" })
}

fn simulate(t: &mut Town, e: &mut Edit, seconds: u32, speed: u8, scenario: &str) -> Result<(), String> {
    t.map.colony.speed = speed;
    let survey = matches!(scenario, "bandits" | "peaceful" | "custody" | "escape" | "stocked" | "bare");
    // Avoid per-pawn event logging for paired balance runs. Keep the live simulation steps.
    t.map.colony.events.autopilot = survey;
    let mut handled = false;
    let mut samples = 0u64;
    let mut empty = 0u64;
    let mut dry = 0u64;
    let mut report = if survey {
        let folder = crate::stash::folder().join("Watch Runs");
        std::fs::create_dir_all(&folder).map_err(|err| err.to_string())?;
        let path = folder.join(format!("{scenario}-{}-{}.csv", t.seed, std::process::id()));
        let mut file = std::fs::File::create_new(path).map_err(|err| err.to_string())?;
        use std::io::Write;
        writeln!(file, "seed,scenario,day,built,arrivals,alive,raids,stolen,residents,dead,meals,grain,hungry,empty_pct,dry_pct,raw_meat,wells,offers,joins,held,recruits,escaped,bucket,water_low,food_low,visits,drinks,meals_taken,elapsed_ms")
            .map_err(|err| err.to_string())?;
        Some(file)
    } else {
        e.watch_run = Some(Recorder::start_scenario(t, scenario));
        None
    };
    let mut routes = Routes::default();
    let mut costs = Vec::new();
    let start = std::time::Instant::now();
    // Keep the same 50 ms frame as live headless Watch, including at 1x.
    let frames = u64::from(seconds) * 20 / u64::from(speed);
    for tick in 0..frames {
        let sample = std::time::Instant::now();
        if fauna::awaken(&mut t.map) {
            t.revision += 1;
        }
        advance_clock(t, e, &mut routes, 0.05, &[]);
        fauna::traits::assign(&mut t.map);
        if matches!(scenario, "checkpoint" | "shortage") {
            costs.push(sample.elapsed().as_secs_f64() * 1000.);
        }
        if matches!(scenario, "custody" | "escape" | "stocked" | "bare") && tick == DAY_SECONDS as u64 {
            // First establish the kitchen. Capture during the founding rush can
            // interrupt the only worker with the tool needed to make meals.
            let m = &mut t.map;
            prepare_custody(m, scenario)?;
            t.revision += 1;
        }
        if matches!(scenario, "custody" | "escape" | "stocked" | "bare") && !handled
            && let Some(i) = t.map.objects.iter().position(|o| captivity::button(o) == Some("Recruit"))
        {
            if scenario == "custody" {
                captivity::action(&mut t.map, i);
            } else if scenario == "escape" {
                for p in t.map.objects.iter_mut().filter_map(|o| o.person.as_mut()) {
                    p.set_warden_priority(0);
                }
            }
            handled = true;
        }
        if let Some(file) = &mut report {
            let steps_per_day = DAY_SECONDS as u64 * 20 / u64::from(speed);
            // Sample all living residents every ten simulated seconds. Corpses can decay
            // between days, so the daily dead column only counts bodies still present.
            if (tick + 1) % (steps_per_day / 100) == 0 {
                for o in &t.map.objects {
                    if !o.resident() || o.dead() { continue; }
                    if let Some(p) = &o.person {
                        samples += 1;
                        empty += u64::from(p.hunger <= 0.);
                        dry += u64::from(p.needs.water <= 0.);
                    }
                }
            }
            if (tick + 1) % steps_per_day == 0 {
                use std::io::Write;
                let m = &t.map;
                let b = &m.colony.bandits;
                let villagers = m.objects.iter().filter(|o| o.resident());
                let dead = villagers.clone().filter(|o| o.dead()).count();
                let meals = camp::pile(m, crate::inventory::COOKED_MEAT) + camp::pile(m, crate::inventory::BREAD);
                let hungry = villagers.clone().filter(|o| !o.dead() && o.person.as_ref().is_some_and(|p| p.hunger <= 0.)).count();
                let held = m.objects.iter().filter(|o| o.person.as_ref().is_some_and(|p| p.custody.detained())).count();
                let recruited = m.objects.iter().filter(|o| o.resident() && o.person.as_ref().is_some_and(|p| p.name.ends_with("of the Outpost") && p.skills[2] == 17)).count();
                let escaped = handled && m.objects.iter().any(|o| o.person.as_ref().is_some_and(|p|
                    p.bandit == Some(1) && !p.custody.detained()));
                let water = m.objects.iter().filter(|o| o.kind == "Water Bucket").map(|o| u32::from(o.bucket_water)).sum::<u32>();
                let held_pawns = m.objects.iter().filter_map(|o| o.person.as_ref()).filter(|p| p.custody.ordered());
                let low_water = held_pawns.clone().filter(|p| p.needs.water <= 0.).count();
                let low_food = held_pawns.filter(|p| p.hunger <= 0.).count();
                let [visits, drinks, meals_taken] = m.colony.custody_counts;
                writeln!(file, "{},{scenario},{},{},{},{},{},{},{},{dead},{meals},{},{hungry},{:.1},{:.1},{},{},{},{},{held},{recruited},{escaped},{water},{low_water},{low_food},{visits},{drinks},{meals_taken},{}",
                    t.seed, (tick + 1) / steps_per_day, b.built, b.arrivals, b.alive, b.raids, b.stolen,
                    villagers.count() - dead, camp::pile(m, crate::inventory::GRAIN),
                    empty as f64 * 100. / samples.max(1) as f64, dry as f64 * 100. / samples.max(1) as f64,
                    crate::town_storage::totals(m)[2], m.objects.iter().filter(|o| o.kind == "Well").count(),
                    m.colony.events.offers, m.colony.events.joined, start.elapsed().as_millis())
                    .map_err(|err| err.to_string())?;
                samples = 0;
                empty = 0;
                dry = 0;
            }
            continue;
        }
        if tick % DAY_SECONDS as u64 == 0 && !e.watch_run.as_ref().is_some_and(Recorder::saving) {
            return Err("Unable to write Watch log".into());
        }
    }

    if survey {
        return Ok(());
    }
    if scenario == "checkpoint" {
        let m = &t.map;
        let count = |kind: &str| m.objects.iter().filter(|o| o.kind == kind).count();
        println!("Watch perimeter {:?} lanes {:?} gates={} palisades={} plans={:?} stock={} logs={} sticks={} homes={} orders={}",
            m.colony.watch_perimeter, m.colony.watch_lanes, count("Gate"), count("Palisade"),
            m.plan.blueprints.iter().map(|b| b.kind.as_str()).take(4).collect::<Vec<_>>(),
            m.colony.stock[0], camp::pile(m, crate::inventory::LOG), camp::pile(m, crate::inventory::STICK),
            camp::rooms::homes(m).count(), m.plan.orders.len());
    }
    if let Some(run) = e.watch_run.as_mut() {
        // Emit final needs even when a short scenario ends between hourly samples.
        run.final_sample(t);
    }
    if !e.watch_run.as_ref().is_some_and(Recorder::saving) {
        return Err("Watch log closed before completion".into());
    }
    if !costs.is_empty() {
        crate::frame_stats::checkpoint_metrics();
        costs.sort_by(f64::total_cmp);
        println!("Headless step ms p95={:.3} p99={:.3} max={:.3} over50={} elapsed={:.3}s",
            costs[(costs.len()-1)*95/100], costs[(costs.len()-1)*99/100], costs.last().unwrap(),
            costs.iter().filter(|&&v| v > 50.).count(), start.elapsed().as_secs_f64());
    }
    let m = &t.map;
    let residents = m.objects.iter().filter(|o| o.resident() && !o.dead()).count();
    let meal_count = camp::pile(m, crate::inventory::COOKED_MEAT) + camp::pile(m, crate::inventory::BREAD);
    println!(
        "Watch scenario={} seed={} seconds={} residents={} meals={} grain={} rock={} hoe={} hunger_zero={}",
        scenario, t.seed, seconds, residents, meal_count,
        camp::pile(m, crate::inventory::GRAIN), camp::pile(m, crate::inventory::ROCK),
        camp::pile(m, crate::inventory::HOE),
        m.objects.iter().filter_map(|o| o.person.as_deref()).filter(|p| p.hunger <= 0.).count()
    );
    Ok(())
}

#[test]
#[ignore = "Long Watch balance run. Use an isolated LOCALAPPDATA."]
fn medical_watch_fifty_days() {
    let start = std::time::Instant::now();
    run_days(50, 731, None).unwrap();
    println!(
        "Watch seed 731, 50 days in {:.2}s",
        start.elapsed().as_secs_f64()
    );
}

#[cfg(test)]
mod regression {
    use super::*;
    #[test]
    fn assigned_sleep_and_clothing_are_individual() {
        let mut t = Town::default();
        t.map = world(731);
        let m = &mut t.map;
        for x in -2..=0 {
            m.objects.push(Object::at("Bed", x, 2, 0));
        }
        plan(&mut t);
        let m = &t.map;
        let owners: HashSet<_> = m.objects.iter().filter_map(|o| o.bed_owner).collect();
        assert_eq!(owners.len(), 3);
        for p in m.objects.iter().filter_map(beds::eligible) {
            assert!(owners.contains(&p.bed_resident.unwrap()));
            assert_eq!(p.equipment.gear, 0);
        }
    }
}
#[test]
fn new_settlements_preserve_the_chosen_founders() {
    for (alone, expected) in [(true, 1), (false, 3)] {
        let map = settlement(731, alone);
        let saved = serde_json::to_vec(&map).unwrap();
        let restored: Map = serde_json::from_slice(&saved).unwrap();
        let people: Vec<_> = restored.objects.iter().filter_map(|o| o.person.as_ref()).collect();
        assert_eq!(people.len(), expected);
        assert_eq!(restored.colony.watch_arrivals, expected);
        assert_eq!(restored.colony.solo_start, Some(alone));
        assert!(people.iter().all(|p| {
            let mut f = crate::Fighter::new(-1.);
            p.equipment.apply(&mut f);
            p.arena_survivor && f.gear == 0 && f.bag.iter().all(Option::is_none)
                && f.pack.is_none() && f.waist.is_none()
        }));
        let mut t = Town { map: restored, game_only: true, active: true, ..default() };
        let mut edit = Edit::default();
        assert!(t.map.plan.zones.is_empty());
        test_advance(&mut t, &mut edit, 1);
        assert!(t.map.plan.zones.is_empty());
        assert!(t.map.objects.iter().filter_map(beds::eligible)
            .any(|p| matches!(p.job().map(|j| j.action), Some(Camp(Task::MarkStockpile)))));
        test_advance(&mut t, &mut edit, 300);
        assert!(stocked_site(&t.map));
        assert_eq!(t.map.plan.zones.iter().filter(|z| z.growing.is_some())
            .map(|z| z.cells.len()).sum::<usize>(), 2 * expected + 2);
    }
}

#[test]
fn solo_naked_autopilot_progresses_from_gathering_to_farming_and_building() {
    let map = if let Some(path) = std::env::var_os("HEARTH_SOLO_FIXTURE") {
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    } else {
        settlement(29984, true)
    };
    let mut t = Town { seed: map.seed.unwrap_or(29984), map, active: true, game_only: true, ..default() };
    let mut edit = Edit::default();
    edit.control_resident(&mut t);
    assert!(edit.player.is_some());
    let (mut t, mut edit) = crate::settlement_ui::press_in_direct_control(t, edit);
    assert!(edit.player.is_none() && edit.watch && edit.autopilot);
    let mut routes = Routes::default();
    let mut planted = false;
    let mut crafted = false;
    let mut built = false;
    let mut last = None;
    let mut history = VecDeque::new();
    for step in 0..80000 {
        if fauna::awaken(&mut t.map) { t.revision += 1; }
        advance_elapsed(&mut t, &mut edit, &mut routes, 0.1, false, &[]);
        if step % 10 != 0 { continue; }
        let m = &t.map;
        let p = m.objects.iter().find_map(beds::eligible).expect("founder survived");
        let job = p.job();
        if job != last || step % 500 == 0 {
            history.push_back((step/10, job, tile(p.position), m.colony.stock, p.equipment.weapon));
            if history.len() > 20 { history.pop_front(); }
            last = job;
        }
        planted |= m.objects.iter().any(|o| o.kind == "Grain" && o.work_order.is_some_and(|v| v > 0.));
        crafted |= p.crafting > 10 || p.equipment.has_loose(crate::inventory::HOE);
        built |= m.objects.iter().any(|o| o.kind == "Room" && o.build_step.is_none());
        if step == 24000 {
            assert!(planted && crafted && m.objects.iter().any(|o| matches!(o.kind.as_str(), "Floor" | "Room")),
                "No early progress: planted={planted} crafted={crafted} recent={history:?}");
        }
        if planted && crafted && built { return; }
    }
    panic!("planted={planted} crafted={crafted} built={built} recent={history:?}");
}

#[test]
fn live_takeover_starts_watch_work_without_replacing_the_settlement() {
    let mut t = Town { map: settlement(731, true), active: true, game_only: true, ..default() };
    t.map.colony.fish_growth_days = 0.01;
    t.map.colony.speed = 0;
    let (field, _) = crate::settlement::paint(&mut t.map, crate::settlement::Tool::Growing,
        None, [1, 1], [3, 1]);
    assert!(field.is_some());
    take_over(&mut t);
    assert_eq!(t.map.colony.speed, 1);
    assert!(crate::settlement::in_growing_zone(&t.map, [2, 1]));
    assert_eq!(t.map.plan.zones.len(), 1);
    assert!(!stocked_site(&t.map));
    let mut edit = Edit::default();
    edit.watch = true;
    edit.autopilot = true;
    test_advance(&mut t, &mut edit, 5);
    assert_eq!(t.map.objects.iter().filter_map(beds::eligible).count(), 1);
    assert!(t.map.objects.iter().filter_map(beds::eligible).any(|p| p.job().is_some()));
    test_advance(&mut t, &mut edit, 300);
    assert!(stocked_site(&t.map));
    assert!(crate::settlement::in_growing_zone(&t.map, [2, 1]));
    release(&mut t.map);
    assert!(!t.map.colony.watch_mode);
}

#[test]
fn watch_zones_require_a_worker_and_recheck_the_ground() {
    let mut t = Town { map: world(731), active: true, game_only: true, ..default() };
    let actor = t.map.objects.iter().position(|o| beds::eligible(o).is_some()).unwrap();
    let job = founding_job(&t.map).unwrap();
    let target = context::Target::Ground(job.at.to_array());
    let cmd = context::Command::MarkStockpile;
    assert!(context::options(&t.map, actor, target).unwrap().1.iter().any(|e| e.command == cmd));
    context::issue(&mut t.map, actor, target, cmd).unwrap();
    assert_eq!(t.map.objects[actor].person.as_ref().unwrap().job(), Some(job));
    assert!(t.map.plan.zones.is_empty());
    let mut edit = Edit::default();
    edit.watch = true;
    test_advance(&mut t, &mut edit, 300);
    assert!(stocked_site(&t.map));
    assert!(t.map.plan.zones.iter().any(|z| z.growing.is_some()));
    assert!(context::issue(&mut t.map, actor, target, cmd).is_err());
}

pub(crate) fn take_over(t: &mut Town) {
    let m = &mut t.map;
    // Autopilot may resume a paused settlement. Ordinary loads preserve pause.
    m.colony.speed = m.colony.speed.max(1);
    prepare_camp(m);
    if m.colony.fish_growth_days > 0. { plan(t); }
}

pub(super) fn prepare_camp(m: &mut Map) {
    m.colony.watch_mode = true;
    for o in &mut m.objects {
        if !o.resident() || o.dead() { continue; }
        let Some(p) = o.person.as_mut() else { continue };
        if !p.issued && !p.requested && !p.drafted && !p.stay && !p.care.resting {
            // Drop idle walks and cooldowns without interrupting player orders.
            if p.job().is_none() {
                p.delay = 0.;
            } else if p.job().is_some_and(|job| job.action == Walk)
                || (p.resting() && p.energy >= 30. && p.routine((m.colony.minutes / 60.) as usize) != 2) {
                p.cancel();
            }
        }
    }
    choose_store(m);
    if m.settlement_terrain == crate::town_maps::DRY_PLAINS && m.colony.fish_growth_days == 0. {
        // Transfer the founders' actual kit into Watch's designated stores.
        let mut kit = Vec::new();
        m.drops.retain(|d| {
            let item = d.loot.item;
            if matches!(item, crate::inventory::PLANK | crate::inventory::ROCK | crate::inventory::HAMMER)
                && matches!(tile(Vec3::from_array(d.at)).to_array(), [2,2] | [3,2]) {
                kit.push(d.loot.clone());
                return false;
            }
            true
        });
        for loot in kit { camp::put(m, loot.item, loot.qty, loot.wear); }
    }
}

fn open_ground(m: &Map, at: [i32; 2]) -> bool {
    let cell = IVec2::from_array(at);
    m.inside(cell) && m.water_depth(cell) == 0 && m.plan.area_at(at).is_none()
        && !townscape::reserved(m, cell)
        && !m.plan.blueprints.iter().any(|site| site.contains(cell))
        && crate::settlement::available(m, at)
}

fn stocked_site(m: &Map) -> bool {
    let [x,z] = m.colony.store;
    m.plan.zone_at([x,z]).is_some_and(|zone|
        zone.cells.contains(&[x-1,z]) && zone.cells.contains(&[x+1,z]))
}

fn choose_store(m: &mut Map) {
    if stocked_site(m) { return; }
    let row = |[x,z]: [i32;2]| [[x-1,z],[x,z],[x+1,z]];
    let mut existing = Vec::new();
    for zone in m.plan.zones.iter().filter(|z| z.stockpile()) {
        let cells: HashSet<_> = zone.cells.iter().copied().collect();
        existing.extend(zone.cells.iter().copied().filter(|&center|
            row(center).iter().all(|at| cells.contains(at))));
    }
    existing.sort_by_key(|&center| (center != m.colony.store,
        (IVec2::from_array(center) - ivec2(2, 1)).length_squared()));
    let existing = existing.into_iter().find(|&center| row(center).into_iter().all(|at| !crate::settlement::forbidden(m, at)));
    if let Some(base) = existing {
        m.colony.store = base;
        return;
    }
    // A player field or a narrow stockpile can occupy the normal Watch start.
    // Find a free strip without painting over an existing designation.
    let mut candidates = (-8..=8).flat_map(|z| (-8..=8).map(move |x| [x,z])).collect::<Vec<_>>();
    candidates.sort_by_key(|&[x,z]| (x-2)*(x-2)+(z-1)*(z-1));
    if let Some(base) = candidates.into_iter().find(|&center|
        row(center).into_iter().all(|at| open_ground(m, at))) {
        m.colony.store = base;
    }
}

// Select a patch only. The worker must reach it and finish marking it before
// the same zone tool used by the player can publish a designation.
fn field_site(m: &Map) -> Option<(IVec2, IVec2)> {
    let zoned: usize = m.plan.zones.iter()
        .filter(|z| z.growing.as_ref().is_some_and(|g| g.crop == crate::settlement::Crop::Grain))
        .map(|z| z.cells.len()).sum();
    // The active worker's Person is borrowed out of its object during planning.
    let pop = m.objects.iter().filter(|o| o.resident() && !o.dead()).count();
    let target = 2 * pop + 2;
    if zoned >= target { return None; }
    let old = m.objects.iter().filter(|o| o.kind == "Grain" && !o.zone_crop
        && o.work_order.is_some() && m.plan.area_at([o.x,o.z]).is_none()).count();
    let need = target.saturating_sub(zoned + old);
    if need == 0 { return None; }
    let width = need.min(4) as i32;
    let height = (need / width as usize).min(2) as i32;
    for z in 3..m.size / 2 {
        for x in 3..=6 {
            let end = ivec2(x + width - 1, z + height - 1);
            if (z..=end.y).all(|j| (x..=end.x).all(|i| open_ground(m, [i,j])
                && matches!(m.tile(i,j).kind.as_str(), "" | "Grass"))) {
                return Some((ivec2(x,z), end));
            }
        }
    }
    None
}

pub(super) fn founding_job(m: &Map) -> Option<Job> {
    if !m.colony.watch_mode { return None; }
    if !stocked_site(m) {
        let [x,z] = m.colony.store;
        return (x-1..=x+1).all(|i| open_ground(m, [i,z]))
            .then_some(Job { at: ivec2(x,z), action: Camp(Task::MarkStockpile) });
    }
    let (at, _) = field_site(m)?;
    Some(Job { at, action: Camp(Task::MarkField) })
}

pub(crate) fn release(m: &mut Map) {
    m.colony.watch_mode = false;
    if m.colony.speed > 5 { m.colony.speed = 1; }
    for p in m.objects.iter_mut().filter_map(|o| o.person.as_mut()) {
        if matches!(p.job().map(|j| j.action), Some(Camp(_))) { p.cancel(); }
    }
}

pub(crate) fn world(seed: u32) -> Map {
    let mut m = settlement_on(seed, false, crate::town_maps::default_landscape(seed));
    m.name = "Watch".into();
    m.colony.store = [2, 1];
    prepare_camp(&mut m);
    m
}

pub(crate) fn settlement(seed: u32, alone: bool) -> Map {
    settlement_on(seed, alone, 0)
}

pub(crate) fn settlement_on(seed: u32, alone: bool, terrain: usize) -> Map {
    let terrain = if terrain < crate::town_maps::LANDSCAPES.len() { terrain } else { 0 };
    let mut m = Map::settlement_land(seed, terrain);
    m.name = if terrain == 0 { "River Valley" } else { crate::town_maps::LANDSCAPES[terrain] }.into();
    m.plan.enabled = true;
    m.colony.stock = [0; 3];
    m.colony.solo_start = Some(alone);
    m.colony.fauna = crate::town_fauna::wilderness();
    // Reserve the meadow for the founders, fields and building sites.
    m.objects.retain(|o| o.pos().abs().max_element() > 9);
    for (x, z) in [(-8, 0), (-8, 3), (-7, 6), (0, 8), (3, 8), (-8, -4)] {
        m.place(Object::at("Pine", x, z, 0));
    }
    camp::scatter(&mut m, seed);
    if terrain == crate::town_maps::DRY_PLAINS {
        // Dry founders bring a well kit, still requiring a site and real labor.
        // The camp stockpile location is chosen when Watch takes over.
        for &(item, qty) in crate::town_pack::book::construction_cost("Well").unwrap() {
            crate::town_harvest::product(&mut m, vec3(2.5, 0., 2.5), item, qty, 0);
        }
        crate::town_harvest::product(&mut m, vec3(3.5, 0., 2.5), crate::inventory::HAMMER, 1, 0);
    }
    camp::migrate(&mut m, 0);
    let positions: &[i32] = if alone { &[0] } else { &[-1, 0, 1] };
    for (i, &x) in positions.iter().enumerate() {
        arrive(&mut m, i, x, 0);
    }
    m
}

fn arrive(m: &mut Map, i: usize, x: i32, z: i32) {
    let mut bare = crate::Fighter::new(-1.);
    bare.bag.fill(None);
    bare.durability.fill(0);
    bare.gear = 0;
    bare.weapon = 3;
    bare.arrows = 0;
    bare.bandages = 0;
    bare.pack = None;
    bare.waist = None;

    let mut pawn = Object::at("Villager", x, z, 0);
    let mut p = Person::new(m, &pawn, i);
    // The standard villager mesh includes a tunic and boots even with empty slots.
    if i >= NAMES.len() {
        p.name = format!("{} {}", p.name, 1 + i / NAMES.len());
    }
    p.arena_survivor = true;
    if m.settlement_terrain == crate::town_maps::DRY_PLAINS {
        bare.bag[0] = Some(crate::inventory::CANTEEN);
        bare.pack_wear[0] = 2;
    }
    p.equipment = crate::town_pack::Equipment::capture(&bare, 0);
    p.skills.fill(10);
    p.cooking = 10;
    p.crafting = 10;
    p.fishing_skill = 10;
    pawn.person = Some(Box::new(p));
    m.colony.watch_arrivals = m.colony.watch_arrivals.max(i + 1);
    m.objects.push(pawn);
}

fn describe(m: &Map, o: &Object, p: &Person) -> (&'static str, &'static str) {
    if o.dead() {
        ("Dead", "No active goal")
    } else if let Some(j) = p.job() {
        let goal = match j.action {
            Camp(task) => task.goal(),
            Clinic(task) => task.label(),
            Drink => "Quench thirst",
            Wash => "Clean up",
            Eat => "Satisfy hunger",
            Rest if p.care.resting => "Recover under medical care",
            Rest => "Recover energy",
            Sit => "Regain stamina",
            Chat => "Find company",
            Play => "Have fun",
            Privy => "Use the outhouse",
            Chop | FellMarked => "Stock wood for building",
            Plant | SowGrowing | Tend | TendGrowing => "Grow food",
            Harvest | HarvestGrowing | PickMarked | GatherMarked => "Collect food",
            Track | Hunt | HuntMarked | Fish | SlaughterMarked => "Obtain food",
            BuildAt => match m
                .plan
                .blueprints
                .iter()
                .find(|b| b.pos() == j.at)
                .map(|b| b.kind.as_str())
            {
                Some("Floor") => "Lay a house floor",
                Some("Wall") => "Enclose a house",
                _ => "Build shelter",
            },
            Haul if p.bag[1] > 0 && j.at != IVec2::from_array(m.colony.store) => {
                "Store grain in a chest"
            }
            Haul | LoadStockpile | UnloadStockpile => "Store supplies",
            Walk => "Await available work",
            TakeLoose => "Collect supplies",
            Cook { .. } => "Prepare food",
            Craft { .. } => "Make supplies",
            Feed | TameMarked | Lead { .. } => "Care for animals",
            SiteWork(_) => "Prepare the site",
            Relocate { source, .. }
                if m.objects
                    .iter()
                    .any(|o| o.pos() == source && beds::is_bed(o)) =>
            {
                "Move bed indoors"
            }
            Relocate { .. } => "Move item",
        };
        let activity = if !p.pickups.is_empty() {
            "Fetching supplies"
        } else if !p.path.is_empty() && j.action != Walk {
            "Travelling"
        } else {
            p.activity()
        };
        (activity, goal)
    } else {
        (
            p.activity(),
            if p.treating {
                "Heal wounds"
            } else if p.defending {
                "Protect the colony"
            } else if !m.plan.blueprints.is_empty()
                && m.plan.blueprints.iter().all(|b| b.build_paid.is_empty())
            {
                "Waiting for plank delivery"
            } else if !m.plan.blueprints.is_empty()
                && !p.equipment.has_loose(crate::inventory::HAMMER)
            {
                "Waiting for a builder with a hammer"
            } else {
                "Await available work"
            },
        )
    }
}

// Use a local view because jobs can move a bed between planning passes.
fn indoor_beds(m: &Map) -> impl Iterator<Item = (usize, &Object)> {
    let rooms: Vec<_> = m.objects.iter().filter(|o| o.kind == "Room").collect();
    let mut floors = HashMap::new();
    m.objects.iter().enumerate().filter(move |(_, bed)| {
        bed.kind == "Bed"
            && !bed.medical && !bed.prison_bed
            && bed.group != 0
            && bed.relocate_to.is_none()
            && (bed.level == 0 || floors.entry(bed.group)
                .or_insert_with(|| crate::town_rooms::accessible_storeys(m, bed.group))
                .contains(&bed.level))
            && rooms.iter().any(|room| {
                room.group == bed.group && room.level == bed.level
                    && bed.tiles().all(|at| room.contains(at) && room.roof_at(at) != 3)
            })
    })
}

// One physical bed per living resident, one meal per mouth and four users per privy.
// Keep the logged decision and the actual invitation on the same rules.
pub(super) fn provisions(m: &mut Map) {
    camp::put(m, crate::inventory::BREAD, 4, 0);
}

pub(super) use camp::prepared;
pub(super) fn admission(m: &Map, pop: usize) -> Result<usize, &'static str> {
    // Most settlements have no spare. Skip ownership checks entirely then.
    let beds: Vec<_> = indoor_beds(m).collect();
    let count = beds.len();
    if count <= pop {
        return Err("Need another indoor bed");
    }
    let mut residents = HashSet::new();
    let mut occupied = HashSet::new();
    for p in m.objects.iter().filter_map(beds::eligible) {
        residents.extend(p.bed_resident);
        occupied.extend(p.bed);
    }
    let (index, _) = beds.into_iter().rev().find(|(i, bed)| {
        !occupied.contains(i) && !bed.bed_owner.is_some_and(|id| residents.contains(&id))
    }).ok_or("Spare bed occupied")?;
    if m.objects.iter().filter(|o| o.kind == "Outhouse").count() * 4 <= pop {
        return Err("Need another outhouse");
    }
    // Keep two prepared portions per current resident after an arrival. The
    // previous one-per-mouth gate allowed recruitment to consume the entire
    // reserve before Watch could restore farming and cooking supply.
    if camp::prepared(m) < pop as u32 * 2 + 2 {
        return Err("Need more prepared meals");
    }
    Ok(index)
}

pub(super) fn weather(t: &mut Town) {
    let days = t.map.colony.fish_growth_days;
    let day = days.floor() as u32;
    let pattern = day
        .wrapping_mul(2654435761)
        .wrapping_add(t.seed.wrapping_mul(7919))
        .rotate_left(9);
    let hour = days.fract() * 24.;
    let onset = 5. + (pattern % 13) as f64;
    t.weather = if day > 0 && pattern % 5 <= 1 && (onset..onset + 4.).contains(&hour) {
        [
            35,
            65 + (pattern % 30) as i32,
            5 + ((pattern >> 8) % 13) as i32,
        ]
    } else {
        [15, 0, 20]
    };
}

// Watch, Colony Manager and live Autopilot share fields, construction and recruitment.
pub(super) fn plan(t: &mut Town) {
    let _timing = crate::frame_stats::measure(crate::frame_stats::Work::Planning);
    let m = &mut t.map;
    let mut residents = HashSet::new();
    let mut occupied = HashSet::new();
    let mut assigned = HashSet::new();
    let mut pop = 0;
    for o in &m.objects {
        if let Some(p) = beds::eligible(o) {
            pop += 1;
            residents.extend(p.bed_resident);
            occupied.extend(p.bed);
        }
        if let Some(id) = o.bed_owner && !o.medical && beds::is_bed(o) {
            assigned.insert(id);
        }
    }
    if pop == 0 { return; }
    let mut unassigned = Vec::new();
    let mut free = Vec::new();
    for (i, o) in m.objects.iter().enumerate() {
        if o.kind == "Bed" && !o.medical && !o.prison_bed && !occupied.contains(&i)
            && !o.bed_owner.is_some_and(|id| residents.contains(&id)) {
            free.push(i);
        }
        if o.kind == "Villager"
            && let Some(p) = beds::eligible(o).filter(|p| !p.controlled && !p.issued && !p.drafted && !p.stay)
            && !p.bed_resident.is_some_and(|id| assigned.contains(&id))
        {
            unassigned.push(i);
        }
    }
    for (bed, person) in free.into_iter().zip(unassigned) {
        beds::assign(m, bed, Some(person));
    }
    // A half-built house may be waiting for planks for several days.
    // Let the camp start one independent section using surplus roundwood.
    let housed = camp::rooms::homes(m).count();
    if (housed > 0 || m.colony.watch_perimeter.is_some())
        && defenses::plan(m)
    {
        t.revision += 1;
    }
    if !stocked_site(m) {
        choose_store(m);
        if !stocked_site(m) { return; }
    }
    // A newly loaded town or freshly built floor can lack the index. Build
    // once before the first storey query instead of once for each upstairs bed.
    crate::town_rooms::refresh(m, t.revision);
    {
        let _housing = crate::frame_stats::measure(crate::frame_stats::Work::Housing);
        camp::move_bedding(m);
        camp::rooms::plan(m);
    }
    // Finish the shared facilities, then give each resident privacy and
    // leave one home available for growth. Never abandon a paid lot.
    if !m.plan.blueprints.is_empty() {
        if camp::supply_defense(m) { t.revision += 1; }
        return;
    }
    if m.colony.watch_lot.is_none() {
        if housed >= pop && !townscape::needs_chapel(m) { return; }
    }
    if townscape::build(m) {
        t.revision += 1;
    }
}

pub(super) use townscape::open_entry;
