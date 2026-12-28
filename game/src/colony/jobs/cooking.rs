use super::*;
use crate::town_pack::book::kitchen;

pub(super) fn position(m: &Map, station: &Object) -> Vec3 {
    m.frame(station).transform_point(
        station
            .center()
            .with_y(crate::town_land::placement_y(m, station)),
    )
}

pub(super) fn within_reach(station: Vec3, worker: Vec3) -> bool {
    (station.y - worker.y).abs() < 0.4 && station.xz().distance_squared(worker.xz()) <= 2.25
}

pub(crate) fn at_station(m: &Map, station: &Object, at: Vec3) -> bool {
    within_reach(position(m, station), at)
}

pub(super) fn station_action(o: &Object, station: usize) -> Action {
    if kitchen::crafting(o) { Craft { station } } else { Cook { station } }
}

fn priority(p: &Person, o: &Object) -> u8 {
    if kitchen::crafting(o) { p.craft_priority } else { p.cook_priority }
}

fn skill(p: &Person, o: &Object) -> u8 {
    if kitchen::crafting(o) { p.crafting } else { p.cooking }
}

pub(super) fn valid(m: &Map, p: &Person, station: usize) -> bool {
    let Some(o) = m.objects.get(station) else { return false };
    (!matches!(o.kind.as_str(),"Firepit"|"Fireplace")||crate::town_fire::lit(o)) && !p.controlled && !p.drafted && !p.stay && skill(p,o)>0
        && (p.issued || priority(p,o)>0)
        && o.tan_remaining <= 0. && (o.batches > 0 || o.kind == "Tanning Rack")
        && o.work_order.is_none() && o.relocate_to.is_none()
}

pub(crate) fn cook_blocker(m: &Map, actor: usize, station: usize) -> Option<String> {
    let Some(p) = m
        .objects
        .get(actor)
        .filter(|o| o.kind == "Villager" && !o.dead() && !o.undead())
        .and_then(|o| o.person.as_ref())
    else {
        return Some("Select a living villager".into());
    };
    let Some(o) = m
        .objects
        .get(station)
        .filter(|o| kitchen::details(o).is_some())
    else {
        return Some("Station unavailable".into());
    };
    if let Some(v) = &m.objects[actor].injuries {
        let mobility = crate::town_health::clinical::body_function(v);
        if mobility.manipulation <= 0. { return Some("Needs a usable arm and hand".into()); }
        if mobility.walk <= 0. && !at_station(m, o, p.position) {
            return Some(format!("Cannot walk to {}, {}", o.x, o.z));
        }
    }
    let reason = if o.work_order.is_some() {
        "Finish construction first"
    } else if o.relocate_to.is_some() {
        "Waiting for relocation"
    } else if o.tan_remaining > 0. {
        "Hide already drying"
    } else if o.batches == 0 && o.kind != "Tanning Rack" {
        "No orders queued"
    } else if kitchen::satisfied(m, o) {
        "Stock target covered"
    } else if p.controlled {
        "Leave direct control first"
    } else if p.drafted {
        "Undraft first"
    } else if skill(p,o) == 0 {
        if kitchen::crafting(o) { "Requires Crafting skill" } else { "Requires Cooking skill" }
    } else if p.cooking_at() == Some(station) && p.issued {
        "Already assigned"
    } else if o.kind == "Tanning Rack" && has_hide(p) {
        return None;
    } else if let Some(reason) = kitchen::shortage(m, station) {
        return Some(reason);
    } else {
        return None;
    };
    Some(reason.into())
}

pub(crate) fn direct_cook(m: &mut Map, actor: usize, station: usize) -> Result<String, String> {
    if let Some(reason) = cook_blocker(m, actor, station) {
        return Err(reason);
    }
    let mut routes = Routes::default();
    routes.rebuild(m, 0);
    let worker = m.objects[actor].person.as_ref().unwrap();
    let target = &m.objects[station];
    let at = tile(position(m, target));
    let (trip,from)=station_trip(m,worker,&routes,station)
        .ok_or_else(|| if target.kind == "Tanning Rack" { "Need a reachable hide and carrying space".to_owned() } else { format!("Need reachable {}",kitchen::tool(m,station).map_or("tool",|id|crate::items::NAMES[id])) })?;
    let path = routes
        .cooking_path(m, from, target)
        .ok_or("No route to station")?;
    let action = if target.kind == "Tanning Rack" { "Hang hide" } else { "Work now" };
    let mut notice = format!("{} · {action} · {}", worker.name, target.kind);

    // Commit the handoff only after validation. Keep progress if this worker already owns it.
    for (i, o) in m.objects.iter_mut().enumerate() {
        if i != actor
            && let Some(p) = o.person.as_mut()
            && p.cooking_at() == Some(station)
        {
            notice.push_str(&format!(" / Reassigned from {}", p.name));
            p.cancel();
        }
    }
    let mut p = m.objects[actor].person.take().unwrap();
    if p.cooking_at() != Some(station) {
        designated::drop_cargo(m, &mut p);
        p.assign(Job {
            action: station_action(&m.objects[station],station),
            at,
        });
        trip.start(&mut p,path);
    }
    p.stay = false;
    p.issued = true;
    m.objects[actor].person = Some(p);
    Ok(notice)
}

pub(in crate::town_colony) fn plan_rack(m: &Map, p: &mut Person, routes: &Routes) -> bool {
    plan_at(m, p, routes, &mut 0, 3, None, true)
}

fn has_hide(p: &Person) -> bool {
    let mut f = crate::Fighter::new(0.);
    p.equipment.apply(&mut f);
    f.carried(&[crate::inventory::HIDE]).is_some()
}

pub(super) fn plan(m: &Map, p: &mut Person, routes: &Routes, tested: &mut u8, through: u8) -> bool {
    plan_at(m, p, routes, tested, through, None, false)
}

pub(super) fn requested(m: &Map, p: &mut Person, routes: &Routes, at: IVec2) -> bool {
    plan_at(m, p, routes, &mut 0, 3, Some(at), false)
}

fn plan_at(m: &Map, p: &mut Person, routes: &Routes, tested: &mut u8, through: u8, target: Option<IVec2>, racks_only: bool) -> bool {
    if through <= *tested {return false;}
    let range = if p.planning_rank == 0 {
        (*tested+1)..=through
    } else {
        p.planning_rank..=p.planning_rank.min(through)
    };
    *tested=through;
    if ![p.cook_priority,p.craft_priority].iter().any(|v|range.contains(v))
        || !m.objects.iter().any(|o| o.batches > 0 || o.kind == "Tanning Rack")
    { return false; }
    let claimed: HashSet<_> = m
        .objects
        .iter()
        .filter(|o| !o.undead() && !o.dead())
        .filter_map(|o| o.person.as_ref())
        .filter_map(|other| other.cooking_at())
        .collect();
    let mut candidates: Vec<_> = m
        .objects
        .iter()
        .enumerate()
        .filter(|(index, o)| target.is_none_or(|at| o.pos() == at) && (!racks_only || o.kind == "Tanning Rack")
            && (o.batches > 0 || o.kind == "Tanning Rack") && range.contains(&priority(p,o)) && !claimed.contains(index) && valid(m, p, *index))
        .map(|(index, o)| (index, position(m, o), o))
        .collect();
    candidates.sort_by(|(_, a, first), (_, b, second)| {
        priority(p,first).cmp(&priority(p,second)).then_with(||a.distance_squared(p.position)
            .total_cmp(&b.distance_squared(p.position)))
    });
    for (station, at, o) in candidates {
        if (o.kind == "Tanning Rack" || kitchen::ready(m, station))
            && let Some((trip,from)) = station_trip(m,p,routes,station)
            && let Some(path) = routes.cooking_path(m, from, o)
        {
            p.assign(Job {
                action: station_action(o,station),
                at: tile(at),
            });
            trip.start(p,path);
            return true;
        }
    }
    false
}

fn station_trip(m: &Map, p: &Person, r: &Routes, i: usize) -> Option<(tools::SupplyRoute, Vec3)> {
    let mut gear = crate::Fighter::new(0.);
    p.equipment.apply(&mut gear);
    if m.objects[i].kind == "Tanning Rack" {
        if kitchen::satisfied(m, &m.objects[i]) { return None; }
        if gear.carried(&[crate::inventory::HIDE]).is_some() {
            return Some((tools::SupplyRoute::default(), p.position));
        }
        return tools::prepare_sources(m, r, p.position, &mut gear, [crate::inventory::HIDE], m.objects[i].batches > 0);
    }
    kitchen::plan_worker(m, i, |tool| {
        let need = tool.filter(|&id| !tools::has_tool(p, id));
        if lighting::needs(m,p,station_action(&m.objects[i],i))
            && let Some(trip)=tools::light_trip_with(m,p,r,need.as_slice()) {
            return Some(trip);
        }
        tools::prepare(m, r, p.position, &mut gear.clone(), need)
    })
}

pub(super) fn finish(m: &mut Map, p: &mut Person, station: usize) {
    if m.objects.get(station).is_some_and(|o| o.kind == "Tanning Rack") {
        use crate::inventory::HIDE;
        let mut gear = crate::Fighter::new(0.);
        p.equipment.apply(&mut gear);
        if valid(m, p, station)
            && within_reach(position(m, &m.objects[station]), p.position)
            && gear.carried(&[HIDE]).is_some()
            && kitchen::load_rack(m, station)
        {
            p.equipment.sync(&gear);
            p.crafting = p.crafting.saturating_add(1).min(20);
        }
        p.cancel();
        return;
    }
    if valid(m, p, station)
        && within_reach(position(m, &m.objects[station]), p.position)
        && let Some(tool) = kitchen::finish_worker(m, station, p.position, |tool| {
            tool.is_none_or(|id| tools::equip_tool(p, id))
        })
    {
        if let Some(id) = tool {
            p.equipment.work_use(id);
        }
        let level = if kitchen::crafting(&m.objects[station]) { &mut p.crafting } else { &mut p.cooking };
        *level = level.saturating_add(1).min(20);
    }
    p.cancel();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        inventory::{BREAD, FLOUR, Loot, STICK},
        town_pack::Drop,
    };

    fn ingredient(item: usize) -> Drop {
        Drop {
            loot: Loot {
                item,
                qty: 1,
                wear: 0,
                origin: 0,
                fish: None,
                pack: None,
            },
            at: [0.5, 0.0, 2.5],
            embedded: None,
        }
    }

    #[test]
    fn sawbench_context_assigns_the_clicked_station_and_rejects_missing_logs() {
        use crate::{inventory::{LOG, PLANK}, town_colony::context};
        let mut t = Town { map: Map::blank(24), ..default() };
        let mut o = Object::at("Villager", -3, 0, 0);
        o.person = Some(Box::new(Person::new(&t.map, &o, 0)));
        t.map.objects.push(o);
        t.map.objects.push(Object::at("Sawbench", 2, 0, 0));
        kitchen::adjust(&mut t.map.objects[1], 0, true);
        let target = context::Target::Object(1);
        assert!(context::issue(&mut t.map, 0, target, context::Command::Cook).is_err());
        t.map.drops.push(ingredient(LOG));
        let (_, rows) = context::options(&t.map, 0, target).unwrap();
        let row = rows.iter().find(|r| r.label == "Work now").unwrap();
        assert!(row.blocked.is_none());
        context::issue(&mut t.map, 0, target, row.command).unwrap();
        assert_eq!(t.map.objects[0].person.as_ref().unwrap().cooking_at(), Some(1));
        test_advance(&mut t, &mut Edit::default(), 120);
        assert_eq!(t.map.objects[1].batches, 0);
        assert!(t.map.drops.iter().any(|d| d.loot.item == PLANK && d.loot.qty == 4));
        assert!(t.map.drops.iter().any(|d| d.loot.item == STICK && d.loot.qty == 4));
    }

    #[test]
    fn spinner_and_bench_share_materials_and_use_crafting_priority() {
        use crate::inventory::{COTTON, STRING, ROD};
        use crate::town_colony::context;
        let mut t = Town { map: Map::blank(24), ..default() };
        t.map.colony.fauna = crate::town_fauna::wilderness();
        for (kind,x) in [("Spinner",-3),("Crafting Bench",3)] {
            let mut o=Object::at(kind,x,0,0);
            o.batches=1;
            t.map.objects.push(o);
        }
        let mut o=Object::at("Villager",0,0,0);
        let mut person=Person::new(&t.map,&o,0);
        person.cook_priority=0;
        person.craft_priority=1;
        o.person=Some(Box::new(person));
        t.map.objects.push(o);
        let mut sticks=ingredient(STICK);
        sticks.loot.qty=5;
        t.map.drops.extend([sticks,ingredient(COTTON)]);
        let bench=context::Target::Object(1);
        assert!(context::issue(&mut t.map,2,bench,context::Command::Cook).is_err());
        assert_eq!(t.map.drops[0].loot.qty,5);
        let mut edit=Edit::default();
        test_advance(&mut t,&mut edit,200);
        assert_eq!(t.map.objects[0].batches,0);
        assert_eq!(t.map.objects[1].batches,0);
        assert!(t.map.drops.iter().any(|d|d.loot.item==1 && d.valid()));
        assert!(t.map.drops.iter().any(|d|d.loot.item==STRING && d.loot.qty==1));
        t.map.objects[1].craft_rod=true;
        t.map.objects[1].batches=1;
        t.map.objects[2].person.as_mut().unwrap().craft_priority=0;
        t.map=serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
        let actor = t.map.objects.iter().position(|o| o.kind == "Villager").unwrap();
        let station = t.map.objects.iter().position(|o| o.kind == "Crafting Bench").unwrap();
        let bench = context::Target::Object(station);
        let (_,entries)=context::options(&t.map,actor,bench).unwrap();
        let entry=entries.iter().find(|row|row.label=="Work now").unwrap();
        assert!(entry.blocked.is_none(), "{:?}", entry.blocked);
        context::issue(&mut t.map,actor,bench,entry.command).unwrap();
        assert_eq!(t.map.objects[actor].person.as_ref().unwrap().activity(),"Crafting");
        test_advance(&mut t,&mut edit,140);
        let p=t.map.objects[actor].person.as_ref().unwrap();
        assert_eq!((p.crafting,p.cooking,p.craft_priority),(4,1,0));
        assert_eq!(t.map.drops.len(),2);
        assert!(t.map.drops.iter().any(|d|d.loot.item==ROD && d.valid()));
    }

    #[test]
    fn idle_rack_fetches_loose_hide_without_an_order() {
        let mut t = Town { map: Map::blank(24), ..default() };
        let mut o = Object::at("Villager", -3, 0, 0);
        let mut p = Person::new(&t.map, &o, 0);
        t.map.objects.push(Object::at("Tanning Rack", 2, 0, 0));
        t.map.drops.push(ingredient(crate::inventory::HIDE));
        let mut routes = Routes::default();
        routes.rebuild(&t.map, 0);
        assert!(plan_rack(&t.map, &mut p, &routes));
        assert_eq!(p.cooking_at(), Some(0));
        assert_eq!(p.pickups.len(), 1);
        assert_eq!(t.map.drops.len(), 1);
        o.person = Some(Box::new(p));
        t.map.objects.push(o);
        test_advance(&mut t, &mut Edit::default(), 160);
        assert!(t.map.objects[0].tan_remaining > 0.);
        assert!(!t.map.drops.iter().any(|d| d.loot.item == crate::inventory::HIDE));
        assert!(t.map.objects[1].person.as_ref().unwrap().cooking_at().is_none());
    }

    #[test]
    fn tanning_rack_requires_hide_and_fulfills_the_clicked_order() {
        use crate::{inventory::{HIDE, LEATHER}, town_colony::context};
        let mut t = Town { map: Map::blank(24), ..default() };
        let mut o = Object::at("Villager", -3, 0, 0);
        o.person = Some(Box::new(Person::new(&t.map, &o, 0)));
        t.map.objects.push(o);
        t.map.objects.push(Object::at("Tanning Rack", 2, 0, 0));
        kitchen::adjust(&mut t.map.objects[1], 0, true);
        let target = context::Target::Object(1);
        assert!(context::issue(&mut t.map, 0, target, context::Command::Cook).is_err());
        t.map.drops.push(ingredient(HIDE));
        let (_, rows) = context::options(&t.map, 0, target).unwrap();
        let row = rows.iter().find(|r| r.label == "Hang hide").unwrap();
        assert!(row.blocked.is_none());
        context::issue(&mut t.map, 0, target, row.command).unwrap();
        assert_eq!(t.map.objects[0].person.as_ref().unwrap().cooking_at(), Some(1));
        test_advance(&mut t, &mut Edit::default(), 120);
        assert_eq!(t.map.objects[1].batches, 0);
        assert!(t.map.objects[1].tan_remaining > 0.);
        assert!(context::issue(&mut t.map, 0, target, context::Command::Cook).is_err());
        assert!(!t.map.drops.iter().any(|d| d.loot.item == LEATHER));
        kitchen::advance_racks(&mut t.map, kitchen::TAN_SECONDS);
        assert!(t.map.drops.iter().any(|d| d.loot.item == LEATHER && d.loot.qty == 1));
        assert!(!t.map.drops.iter().any(|d| d.loot.item == HIDE && d.valid()));
    }

    #[test]
    fn a_single_flour_cannot_supply_a_haul_and_a_stove() {
        use crate::town_colony::tools::{Claims, Source, Lot};
        let mut m = Map::blank(16);
        let mut stove = Object::at("Stove", 3, 0, 0);
        stove.batches = 1;
        m.objects.push(stove);
        for n in 0..2 {
            let mut v = Object::at("Villager", n, -1, 0);
            v.person = Some(Box::new(Person::new(&m, &v, n as usize)));
            m.objects.push(v);
        }
        m.drops.extend([ingredient(FLOUR), ingredient(STICK)]);
        let at = ivec2(0, 2);
        let target = designated::LooseTarget::Drop(0);
        designated::direct_pickup(&mut m, 1, target, false).unwrap();
        assert!(!kitchen::ready(&m, 0));
        assert_eq!(Claims::read(&m).locked(Lot::Drop(0), FLOUR), 1);
        m.objects[1].person.as_mut().unwrap().cancel();
        direct_cook(&mut m, 2, 0).unwrap();
        let reason = designated::direct_pickup(&mut m, 1, target, false).unwrap_err();
        assert!(reason.contains("0 free") && reason.contains("0, 2"), "{reason}");
        assert_eq!(Claims::read(&m).held(Source::Stockpile(at), FLOUR), 1);
        m.objects[2].person.as_mut().unwrap().cancel();
        assert_eq!(Claims::read(&m).held(Source::Stockpile(at), FLOUR), 0);
        assert_eq!(m.drops[0].loot.qty, 1);
    }

    #[test]
    fn two_stations_cannot_promise_one_flour_and_releasing_work_unblocks_the_other() {
        let mut town = Town { map: Map::blank(16), ..default() };
        town.map.colony.fauna = crate::town_fauna::wilderness();
        for x in [3, -3] {
            let mut o = Object::at("Stove", x, 0, 0);
            o.batches = 1;
            town.map.objects.push(o);
        }
        for x in [0,1] {
            let mut o = Object::at("Villager", x, -2, 0);
            o.person = Some(Box::new(Person::new(&town.map, &o, x as usize)));
            town.map.objects.push(o);
        }
        let mut sticks = ingredient(STICK);
        sticks.loot.qty = 2;
        town.map.drops.extend([ingredient(FLOUR), sticks]);
        direct_cook(&mut town.map, 2, 0).unwrap();
        assert!(direct_cook(&mut town.map, 3, 1).is_err());
        assert_eq!(town.map.drops[0].loot.qty, 1);
        town.map.objects[2].person.as_mut().unwrap().cancel();
        direct_cook(&mut town.map, 3, 1).unwrap();
        assert_eq!(town.map.objects[3].person.as_ref().unwrap().cooking_at(), Some(1));
        assert_eq!(town.map.drops[0].loot.qty, 1);
    }

    #[test]
    fn cooking_work_reserves_station_and_reassigns_interrupted_batch() {
        let mut town = Town {
            map: Map::blank(16),
            ..default()
        };
        let mut pit = Object::at("Firepit", 3, 0, 0);
        pit.batches = 1;
        town.map.objects.push(pit);
        town.map.objects.push(Object::at("Villager", -2, 0, 0));
        town.map.objects.push(Object::at("Villager", -2, -1, 0));
        town.map
            .drops
            .extend([ingredient(FLOUR), ingredient(STICK)]);

        let mut edit = Edit::default();
        test_advance(&mut town, &mut edit, 1);
        let first = town.map.objects[1].person.as_mut().unwrap();
        assert_eq!(first.cooking_at(), Some(0));
        assert!(!first.path.is_empty());
        assert_eq!(
            town.map.objects[2].person.as_ref().unwrap().cooking_at(),
            None
        );
        assert_eq!(town.map.objects[0].batches, 1);

        town.map.objects[1].person.as_mut().unwrap().cook_priority = 0;
        test_advance(&mut town, &mut edit, 1);
        assert_eq!(
            town.map.objects[1].person.as_ref().unwrap().cooking_at(),
            None
        );
        assert_eq!(town.map.objects[0].batches, 1);
        assert_eq!(town.map.drops.len(), 2);

        test_advance(&mut town, &mut edit, 200);
        assert_eq!(town.map.objects[0].batches, 0);
        assert_eq!(town.map.objects[1].person.as_ref().unwrap().cooking, 1);
        assert_eq!(town.map.objects[2].person.as_ref().unwrap().cooking, 2);
        assert_eq!(town.map.drops.len(), 1);
        assert_eq!(town.map.drops[0].loot.item, BREAD);
        assert_eq!(town.map.drops[0].loot.qty, 2);
    }

    #[test]
    fn cooking_work_defaults_legacy_workers_and_excludes_workers_without_skill() {
        let mut map = Map::blank(16);
        let villager = Object::at("Villager", 0, 0, 0);
        let worker = Person::new(&map, &villager, 0);
        let mut legacy = serde_json::to_value(worker).unwrap();
        legacy.as_object_mut().unwrap().remove("cooking");
        legacy.as_object_mut().unwrap().remove("cook_priority");
        let mut worker: Person = serde_json::from_value(legacy).unwrap();
        assert_eq!((worker.cooking, worker.cook_priority), (1, 2));
        assert_eq!((worker.crafting,worker.craft_priority),(1,2));

        let mut pit = Object::at("Firepit", 2, 0, 0);
        pit.batches = 1;
        map.objects.push(pit);
        map.drops.extend([ingredient(FLOUR), ingredient(STICK)]);
        let mut routes = Routes::default();
        routes.rebuild(&map, 0);
        worker.cooking = 0;
        assert!(!plan(&map, &mut worker, &routes, &mut 0, 3));
        assert_eq!(worker.cooking_at(), None);
    }

    #[test]
    fn direct_grinder_handoff_respects_queue_and_restores_normal_priority() {
        let mut town = Town {
            map: Map::blank(16),
            ..default()
        };
        let mut grinder = Object::at("Grain Grinder", 3, 0, 0);
        grinder.batches = 1;
        town.map.objects.extend([
            grinder,
            Object::at("Villager", -2, 0, 0),
            Object::at("Villager", -2, -1, 0),
            Object::at("Grain Grinder", 0, 3, 0),
        ]);
        town.map.colony.stock[1] = 2;
        let mut edit = Edit::default();
        test_advance(&mut town, &mut edit, 1);
        let m = &mut town.map;
        m.objects[2].person.as_mut().unwrap().cook_priority = 0;
        assert!(direct_cook(m, 2, 3).is_err());
        m.colony.stock[1] = 0;
        assert!(direct_cook(m, 2, 0).is_err());
        assert_eq!(m.objects[1].person.as_ref().unwrap().cooking_at(), Some(0));
        m.colony.stock[1] = 2;
        direct_cook(m, 2, 0).unwrap();
        assert_eq!(m.objects[1].person.as_ref().unwrap().cooking_at(), None);
        assert_eq!(m.objects[2].person.as_ref().unwrap().cooking_at(), Some(0));
        assert_eq!(m.objects[0].batches, 1);
        test_advance(&mut town, &mut edit, 200);
        let m = &town.map;
        let worker = m.objects[2].person.as_ref().unwrap();
        assert_eq!(
            (worker.cooking, worker.cook_priority, worker.issued),
            (2, 0, false)
        );
        assert_eq!((m.objects[0].batches, m.colony.stock[1]), (0, 0));
        assert_eq!(m.drops[0].loot.item, FLOUR);
    }
}
