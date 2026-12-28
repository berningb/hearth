//! A bounded in-memory run of the settlement clock. Never open a player slot.
use super::*;
use crate::inventory::{HAMMER, LOG, STICK};

fn tick(t: &mut Town, edit: &mut Edit, routes: &mut Routes) {
    advance_clock(t, edit, routes, 0.1, &[]);
}

pub(crate) fn check() -> Result<(), String> {
    let mut m = Map::blank(48);
    // Use a founder map without the sandbox's automatic carts and livestock.
    m.colony.fauna = crate::town_fauna::wilderness();
    m.colony.store = [4, 4];
    crate::settlement::paint(&mut m, crate::settlement::Tool::Stockpile, None, [3,4], [5,4]);
    m.colony.watch_mode = true;
    m.colony.stock[0] = 36;
    camp::put(&mut m, STICK, 14, 0);
    camp::put(&mut m, LOG, 170, 0);
    // Start at the fortified stage. Use the game's planner and placement
    // rules, skipping only the time spent hammering the initial ring.
    for _ in 0..56 {
        if !defenses::plan(&mut m) { return Err(format!("Stopped at piece {}", m.objects.len())); }
        let site = m.plan.blueprints.remove(0);
        m.plan.plans.remove(&site.pos().to_array());
        m = crate::editor::building::assemble(&m, &site)?;
    }
    let mut actor = Object::at("Villager", 4, -4, 0);
    let mut p = Person::new(&m, &actor, 0);
    p.position = vec3(0.5, 0., 4.5);
    let mut f = crate::Fighter::new(0.);
    p.equipment.apply(&mut f);
    for i in 0..20 { f.take_slot(i); }
    f.store(HAMMER, 1, None, 0).ok_or("Hammer unavailable")?;
    p.equipment.sync(&f);
    actor.person = Some(Box::new(p));
    m.objects.insert(0, actor);
    m.colony.watch_mode = false;
    let mut town = Town { map: m, ..default() };
    let mut edit = Edit::default();
    let mut routes = Routes::default();
    let mut frames = 0;
    tick(&mut town, &mut edit, &mut routes);
    town.map.objects[0].person.as_mut().unwrap().cancel();
    for at in [[0,10], [0,4], [0,-10], [0,4], [10,1], [0,4], [-10,1], [0,4]] {
        let status = direct(&mut town.map, 0, at, None);
        let path = &town.map.objects[0].person.as_ref().unwrap().path;
        if !path.iter().any(|step| step.door.is_some()) {
            println!("start {:?} blockers {:?}",town.map.objects[0].person.as_ref().unwrap().position,town.map.objects.iter().filter(|o|o.contains(IVec2::from_array(at))).map(|o|&o.kind).collect::<Vec<_>>());
            return Err(format!("Missing gate on route {at:?}: {status}"));
        }
        for _ in 0..140 {
            tick(&mut town, &mut edit, &mut routes);
            frames += 1;
            let p = town.map.objects[0].person.as_ref().unwrap();
            if tile(p.position).to_array() == at && p.path.is_empty() { break; }
            if !p.issued { return Err(format!("Order interrupted at {:?} toward {at:?}: {}", p.position,town.notice)); }
        }
        let p = town.map.objects[0].person.as_ref().unwrap();
        if tile(p.position).to_array() != at {
            return Err(format!("Walk {at:?} failed at {:?}, {status}", p.position));
        }
        println!("Villager reached {at:?}");
    }

    town.map.objects[0].person.as_mut().unwrap().cancel();
    town.game_only = true;
    town.map.colony.watch_mode = true;
    town.map.colony.waves.enabled = true;
    town.map.colony.waves.timer = 999.;
    for kind in ["Gate", "Palisade"] {
        let m = &mut town.map;
        let piece = m.objects.iter_mut().find(|o| o.kind == kind && o.z == 8)
            .ok_or("Missing south defense")?;
        let at = piece.pos();
        piece.breach_hits = 3;
        tick(&mut town, &mut edit, &mut routes);
        let m = &mut town.map;
        if !m.plan.blueprints.iter().any(|b| b.kind == kind && b.pos() == at && b.build_paid.is_empty()) {
            return Err(format!("No unpaid rebuild order for {kind}"));
        }

        for _ in 0..400 {
            tick(&mut town, &mut edit, &mut routes);
            frames += 1;
            if town.map.objects.iter().any(|o| o.kind == kind && o.pos() == at) { break; }
        }
        if !town.map.objects.iter().any(|o| o.kind == kind && o.pos() == at && o.breach_hits == 0) {
            return Err(format!("{kind} still breached after 40s: {}", town.notice));
        }
        println!("Worker rebuilt {kind} at {at:?}");
    }
    if town.map.colony.stock[0] != 6 || camp::pile(&town.map, LOG) != 11 || camp::pile(&town.map, STICK) != 4 {
        return Err("Reconstruction cost mismatch".into());
    }
    println!("Defense check passed in {:.1} simulated seconds", frames as f32 / 10.);
    Ok(())
}

#[test]
fn game_clock_crossings_and_repairs() {
    check().unwrap();
}
