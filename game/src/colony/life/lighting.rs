use super::*;
use crate::{
    Fighter, carry,
    inventory::{BACKPACK, CLOTH, FAT, HAND, Loot, STICK, TORCH},
    town_pack::Drop,
};

pub(super) fn carried(p: &Person) -> bool {
    p.equipment.has_loose(TORCH)
        || [&p.equipment.pack, &p.equipment.waist]
            .into_iter()
            .flatten()
            .any(|bag| bag.rows().any(|(_, l)| l.item == TORCH))
}

fn mounted(p: &Person) -> bool {
    p.equipment
        .pack
        .as_ref()
        .is_some_and(|bag| bag.mounts().contains(&Some(TORCH)))
}

pub(super) fn needs(m: &Map, p: &Person, a: Action) -> bool {
    !(360.0..1080.0).contains(&m.colony.minutes)
        && !p.controlled
        && !p.drafted
        && p.contestant.is_none()
        && (a.skill().is_some() || matches!(a, Cook { .. } | Craft { .. } | Fish | Feed))
        && !matches!(
            a,
            Lead { .. } | Camp(watch::Task::Wear(_) | watch::Task::Deposit(_))
        )
}

// Watch uses special approach cells for gathering, benches and hunting.
// Only insert stops if the original work position can still be reached.
pub(super) fn camp_supplies(m: &Map, p: &mut Person, r: &Routes) {
    let Some(j) = p.job() else {
        return;
    };
    if !matches!(j.action, Camp(_)) || !needs(m, p, j.action) || !p.pickups.is_empty() || carried(p)
    {
        return;
    }
    let goal = p.path.back().map_or(p.position, |step| step.dest);
    if let Some((supplies, from)) = tools::light_trip_with(m, p, r, &[])
        && let Some(path) = r.find(
            m,
            from,
            Job {
                at: tile(goal),
                action: Walk,
            },
        )
        && path.back().map_or(from, |step| step.dest).distance(goal) < 0.35
    {
        supplies.start(p, path);
    }
}

fn commit(p: &mut Person, f: &mut Fighter) {
    f.weapon = f.bag[HAND].unwrap_or(3);
    p.equipment.sync(f);
}

pub(super) fn take(p: &mut Person) -> Option<Loot> {
    let mut f = Fighter::new(0.);
    p.equipment.apply(&mut f);
    let torch = f.carried(&[TORCH])?;
    commit(p, &mut f);
    Some(torch)
}

fn light_site(m: &Map, at: Vec3) -> bool {
    let near = |v: Vec3| {
        (v.y - at.y).abs() < 2.
            && v.xz().distance_squared(at.xz()) <= 16.
            && crate::town_fire::light_reaches(m, at, v)
    };
    m.drops
        .iter()
        .any(|d| d.loot.item == TORCH && d.embedded.is_some() && d.valid()
            && near(Vec3::from_array(d.at)) && m.torch_lit(Vec3::from_array(d.at)))
        || m.objects.iter().any(|o| {
            if let Some(other) = o.person.as_deref() {
                return !o.dead()
                    && (other.equipment.weapon == TORCH || mounted(other))
                    && near(other.position) && m.torch_lit(other.position);
            }
            (crate::town_fire::lit(o)
                || matches!(o.kind.as_str(), "Lamp" | "Lantern") && o.build_step.is_none())
                && near(cooking::position(m, o))
        })
}

fn needs_hands(a: Action, p: &Person) -> bool {
    tools::required(a, p).is_some()
        || matches!(
            a,
            Fish | Camp(watch::Task::Stalk | watch::Task::Make(_) | watch::Task::Butcher)
        )
}

// Stage every removal until the output has a real socket, hand or ground position.
fn equip(m: &mut Map, p: &mut Person, a: Action, arrived: bool) -> bool {
    if mounted(p) {
        return true;
    }
    let free_hand = !needs_hands(a, p) || (!arrived && !matches!(a, Camp(_)));
    if p.equipment.weapon == TORCH && free_hand && p.equipment.pack.is_none() {
        return true;
    }
    if !carried(p)
        && (!tools::has_tool(p, STICK) || !(tools::has_tool(p, FAT) || tools::has_tool(p, CLOTH)))
    {
        return false;
    }
    let mut f = Fighter::new(0.);
    p.equipment.apply(&mut f);
    let torch = if let Some(l) = f.carried(&[TORCH]) {
        l
    } else {
        if f.carried(&[STICK]).is_none()
            || f.carried(&[FAT]).or_else(|| f.carried(&[CLOTH])).is_none()
        {
            return false;
        }
        Loot {
            item: TORCH,
            qty: 1,
            wear: 0,
            origin: 0,
            pack: None,
            fish: None,
        }
    };
    if f.wearing_bag(BACKPACK)
        && let Some(k) = (carry::MOUNT..carry::STRIDE).find(|&k| {
            f.pack
                .as_ref()
                .is_some_and(|b| b.accepts(0, k, TORCH, 1) && b.entry(k).is_none())
        })
        && f.put_at(0, Some(k), torch.clone()).is_some()
    {
        commit(p, &mut f);
        return true;
    }
    if free_hand {
        if f.bag[HAND].is_none() {
            f.bag[HAND] = Some(TORCH);
            f.set_wear(HAND, torch.wear);
        } else if let Some(slot) = f.receive_loot(torch, None) {
            f.swap_slots(slot, HAND);
        } else {
            return false;
        }
    } else {
        let at = tile(p.position);
        if !arrived || !m.inside(at) || m.water_depth(at) > 0 {
            return false;
        }
        m.drops.push(Drop {
            loot: torch,
            at: p.position.to_array(),
            embedded: Some([0.; 4]),
        });
    }
    commit(p, &mut f);
    true
}

pub(super) fn prepare(m: &mut Map, p: &mut Person, a: Action, dt: f32) {
    if !needs(m, p, a) {
        p.light_check = 0.;
        p.dim_work = false;
        return;
    }
    // A negative timer marks travel. Check again immediately when the job needs the hand.
    let arrived = p.path.is_empty();
    if !arrived && p.light_check < 0. {
        return;
    }
    if arrived && p.light_check > 0. {
        p.light_check -= dt;
        return;
    }
    p.light_check = if arrived { 1. } else { -1. };
    // Do not spend materials planting more torches where rain will put them out.
    let dry = m.torch_lit(p.position);
    let lit = dry && (mounted(p) || (p.equipment.weapon == TORCH && arrived && !needs_hands(a, p)))
        || (arrived && light_site(m, p.position))
        || dry && equip(m, p, a, arrived);
    p.dim_work = arrived && !lit;
}

pub(super) fn rate(p: &Person) -> f32 {
    if p.dim_work { 0.25 } else { 1. }
}

pub(super) fn check_support(m: &mut Map) {
    for i in 0..m.drops.len() {
        let d = &m.drops[i];
        if d.loot.item != TORCH {
            continue;
        }
        let Some([x, _, z, _]) = d.embedded else {
            continue;
        };
        let at = Vec3::from_array(d.at);
        let cell = tile(at);
        if x == 0. && z == 0. && m.inside(cell) && m.water_depth(cell) == 0 {
            // A ground stake follows ordinary terrain edits.
            m.drops[i].at[1] = m.tile(cell.x, cell.y).height as f32 * 0.25;
            continue;
        }
        if m.inside(cell) && !context::torch::supported(m, at, vec3(x, 0., z)) {
            m.drops[i].at[1] = m.tile(cell.x, cell.y).height as f32 * 0.25;
            m.drops[i].embedded = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rain_changes_work_light_and_shared_sight_on_the_correct_wall_face() {
        let mut t = Town { map: Map::blank(40), weather: [0, 100, 12], ..default() };
        let mut room = Object::at("Room", 0, 0, 0);
        room.roof = 1;
        t.map.objects.push(room);
        t.map.objects.push(Object::at("Wall", 0, -1, 0));
        t.refresh_rain_cover();
        let inside = vec3(0.5, 0.85, 0.12);
        let outside = vec3(0.5, 0.85, -0.12);
        let mut torch = Drop {
            at: inside.to_array(),
            embedded: Some([0., 0., 1., 0.]),
            loot: Loot { item: TORCH, qty: 1, wear: 0, origin: 0, pack: None, fish: None },
        };
        t.map.drops.push(torch.clone());
        check_support(&mut t.map);
        t.map.update_fog(true);
        assert!(light_site(&t.map, inside) && t.map.fog.visible(ivec2(0, 9)));
        assert!(!light_site(&t.map, outside));
        torch.at = outside.to_array();
        torch.embedded = Some([0., 0., -1., 0.]);
        t.map.drops[0] = torch;
        check_support(&mut t.map);
        assert!(t.map.drops[0].embedded.is_some());
        t.map.update_fog(true);
        assert!(!light_site(&t.map, outside) && !t.map.fog.visible(ivec2(0, 0)));
        t.weather[1] = 0;
        t.refresh_rain_cover();
        t.map.update_fog(true);
        assert!(light_site(&t.map, outside) && t.map.fog.visible(ivec2(0, -10)));
        t.map.objects.pop();
        check_support(&mut t.map);
        t.map.update_fog(true);
        assert!(!light_site(&t.map, outside) && !t.map.fog.visible(ivec2(0, -10)));
    }

    #[test]
    fn night_worker_collects_a_stocked_torch_only_when_it_can_burn() {
        let mut t = Town { map: Map::blank(24), weather: [0, 100, 12], ..default() };
        t.map.colony.minutes = 1200.;
        t.map.colony.watch_mode = true;
        t.map.colony.store = [2, 0];
        let mut worker = Person::new(&t.map, &Object::at("Villager", 0, 0, 0), 0);
        worker.position = vec3(0.5, 0., 0.5);
        t.map.drops.push(Drop {
            at: [2.5, 0., 0.5],
            embedded: None,
            loot: Loot { item: TORCH, qty: 1, wear: 0, origin: 0, pack: None, fish: None },
        });
        let mut routes = Routes::default();
        routes.rebuild(&t.map, 1);
        t.refresh_rain_cover();
        assert!(tools::light_trip_with(&t.map, &worker, &routes, &[]).is_none());
        t.weather[1] = 0;
        t.refresh_rain_cover();
        let (trip, dest) = tools::light_trip_with(&t.map, &worker, &routes, &[]).unwrap();
        trip.start(&mut worker, Default::default());
        assert!(!carried(&worker) && t.map.drops.len() == 1);
        worker.path.clear();
        worker.position = dest;
        assert!(tools::collect(&mut t.map, &mut worker));
        assert!(carried(&worker) && t.map.drops.is_empty());
        prepare(&mut t.map, &mut worker, Tend, 0.1);
        assert_eq!(rate(&worker), 1.);
    }

    #[test]
    fn wet_workers_keep_their_supplies_and_recover_under_a_completed_floor() {
        let mut t = Town { map: Map::blank(24), weather: [0, 100, 12], ..default() };
        t.map.colony.minutes = 1200.;
        let mut worker = Person::new(&t.map, &Object::at("Villager", 0, 0, 0), 0);
        worker.position = vec3(0.5, 0., 0.5);
        let mut f = Fighter::new(0.);
        f.wear(0);
        f.pack = None;
        f.waist = None;
        f.store(STICK, 1, None, 0).unwrap();
        f.store(CLOTH, 1, None, 0).unwrap();
        commit(&mut worker, &mut f);
        let mut floor = Object::at("Floor", 0, 0, 0);
        floor.level = 1;
        floor.build_step = Some(0);
        t.map.objects.push(floor);
        t.refresh_rain_cover();
        prepare(&mut t.map, &mut worker, Tend, 0.1);
        assert_eq!(rate(&worker), 0.25);
        assert!(tools::has_tool(&worker, STICK) && tools::has_tool(&worker, CLOTH));
        t.map.objects[0].build_step = None;
        t.revision += 1;
        t.refresh_rain_cover();
        worker.light_check = 0.;
        prepare(&mut t.map, &mut worker, Tend, 0.1);
        assert_eq!(rate(&worker), 1.);
        assert_eq!(worker.equipment.weapon, TORCH);
        assert!(!tools::has_tool(&worker, STICK) && !tools::has_tool(&worker, CLOTH));
        assert!(!t.map.torch_lit(worker.position + Vec3::Y * crate::town::LEVEL));
        t.map.objects.clear();
        t.revision += 1;
        t.refresh_rain_cover();
        worker.light_check = 0.;
        prepare(&mut t.map, &mut worker, Tend, 0.1);
        assert_eq!(rate(&worker), 0.25);
        assert!(carried(&worker));
    }

    #[test]
    fn workers_spend_one_recipe_and_free_their_hand_for_tools() {
        let mut m = Map::blank(24);
        let o = Object::at("Villager", 0, 0, 0);
        for fuel in [FAT, CLOTH] {
            let mut p = Person::new(&m, &o, 0);
            let mut f = Fighter::new(0.);
            f.wear(0);
            f.pack = None;
            f.waist = None;
            f.store(STICK, 1, None, 0).unwrap();
            f.store(fuel, 1, None, 0).unwrap();
            commit(&mut p, &mut f);
            m.colony.minutes = 720.;
            prepare(&mut m, &mut p, Tend, 0.1);
            assert!(!carried(&p));
            m.colony.minutes = 1200.;
            prepare(&mut m, &mut p, Tend, 0.1);
            assert_eq!(p.equipment.weapon, TORCH);
            assert!(!tools::has_tool(&p, fuel));
            p.cancel();
            prepare(&mut m, &mut p, BuildAt, 0.1);
            assert!(!carried(&p));
            assert_eq!(m.drops.len(), 1);
            assert_eq!(m.drops[0].embedded, Some([0.; 4]));
            assert_eq!(rate(&p), 1.);
            check_support(&mut m);
            assert!(m.drops.pop().unwrap().embedded.is_some());
            p.cancel();
            prepare(&mut m, &mut p, Tend, 0.1);
            assert_eq!(rate(&p), 0.25);
            prepare(&mut m, &mut p, Rest, 0.1);
            assert_eq!(rate(&p), 1.);
        }
    }

    #[test]
    fn night_worker_prefers_a_backpack_and_keeps_one_torch_after_reload() {
        let mut m = Map::blank(24);
        m.colony.minutes = 0.;
        let mut p = Person::new(&m, &Object::at("Villager", 0, 0, 0), 0);
        let mut f = Fighter::new(0.);
        p.equipment.apply(&mut f);
        f.put_in(
            0,
            Loot {
                item: TORCH,
                qty: 1,
                origin: 0,
                wear: 0,
                pack: None,
                fish: None,
            },
        )
        .unwrap();
        commit(&mut p, &mut f);
        prepare(&mut m, &mut p, Chop, 0.1);
        assert!(mounted(&p));
        let mut p: Person = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert!(mounted(&p));
        assert!(take(&mut p).is_some());
        assert!(take(&mut p).is_none());
    }
}
