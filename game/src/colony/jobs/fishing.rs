use super::*;
use crate::{Fighter, inventory, town_fish::Catch};

const REEL_AT: f32 = 2.6;
const LAND_AT: f32 = 3.6;
const BANK_DIRECTIONS: [IVec2; 4] = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Target {
    pub(super) catch: Catch,
    pub(super) position: Vec3,
}

impl Target {
    pub(super) fn new(catch: Catch, position: Vec3) -> Option<Self> {
        catch.rod_target().then_some(Self { catch, position })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Trip {
    target: Target,
    elapsed: Option<f32>,
}

impl Trip {
    pub(super) fn resumable(self, m: &Map) -> bool {
        self.target.catch.rod_target() && self.target.position.is_finite()
            && m.inside(tile(self.target.position))
            && !m.caught.contains(&self.target.catch.key)
            && self.elapsed.is_none_or(|elapsed| elapsed.is_finite() && elapsed >= 0.)
    }
}

impl Person {
    pub(crate) fn cancel_fishing_order(&mut self, key: [i32; 3]) {
        if self
            .fishing
            .is_some_and(|trip| trip.target.catch.key == key)
            && !self.issued
        {
            finish_trip(self);
        }
    }

    pub(crate) fn fishing_pose(&self) -> Option<(Vec3, f32, bool)> {
        let trip = self.fishing?;
        let elapsed = trip.elapsed?;
        Some((trip.target.position, elapsed, elapsed >= REEL_AT))
    }
}

fn is_water(m: &Map, at: IVec2) -> bool {
    m.inside(at) && m.tile(at.x, at.y).kind == "Water"
}

fn is_bank(m: &Map, at: IVec2) -> bool {
    m.inside(at)
        && !is_water(m, at)
        && BANK_DIRECTIONS
            .iter()
            .any(|&direction| is_water(m, at + direction))
}

pub(super) fn clear_cast(m: &Map, routes: &Routes, bank: Vec3, target: Target, reach: f32) -> bool {
    m.held_fish != Some(target.catch.key)
        && !m.caught.contains(&target.catch.key)
        && is_bank(m, tile(bank))
        && is_water(m, tile(target.position))
        && bank.distance_squared(target.position) <= reach * reach
        && (bank.y - target.position.y).abs() <= 1.8
        && routes.firing_lane(m, bank, target.position)
}

fn gear(p: &Person) -> Fighter {
    let mut f = Fighter::new(0.);
    f.wear(0);
    p.equipment.apply(&mut f);
    f
}

pub(super) fn can_continue(m: &Map, p: &Person, index: usize) -> bool {
    (360.0..1320.0).contains(&m.colony.minutes)
        && p.hunger
            .min(p.energy)
            .min(p.needs.water)
            .min(p.needs.bladder)
            >= 25.
        && !fauna::mounted(m, index)
        && !fauna::cart_seated(m, index)
        && p.fishing
            .is_some_and(|trip| !m.caught.contains(&trip.target.catch.key))
}

pub(super) fn scheduled(m: &Map, p: &mut Person, routes: &Routes, fish: &[Target]) -> bool {
    if !p.allows(p.fish_priority) || !(360.0..1320.0).contains(&m.colony.minutes) {
        return false;
    }
    if m.plan.fishing.is_empty() {
        let nearby: Vec<_> = fish
            .iter()
            .copied()
            .filter(|target| target.position.distance_squared(p.position) <= 24. * 24.)
            .collect();
        return plan(m, p, routes, &nearby);
    }
    let marked: Vec<_> = fish
        .iter()
        .copied()
        .filter(|t| m.plan.fishing.contains(&t.catch.key))
        .collect();
    plan(m, p, routes, &marked)
}

pub(super) fn plan(m: &Map, p: &mut Person, routes: &Routes, fish: &[Target]) -> bool {
    if !p.allows(p.fish_priority) || fish.is_empty()
        || p.fishing_skill == 0
        || p.hunger
            .min(p.energy)
            .min(p.needs.water)
            .min(p.needs.bladder)
            < 30.
    {
        return false;
    }
    let mut targets: Vec<_> = fish
        .iter()
        .copied()
        .filter(|target| {
            !m.caught.contains(&target.catch.key)
                && !m
                    .objects
                    .iter()
                    .filter_map(|o| o.person.as_ref()?.fishing)
                    .any(|trip| trip.target.catch.key == target.catch.key)
        })
        .collect();
    if targets.is_empty() {
        return false;
    }
    let mut gear = gear(p);
    let missing = [
        (!inventory::has_rod(&gear)).then_some(inventory::ROD),
        (!inventory::has_bait(&gear)).then_some(inventory::BAIT),
    ];
    let missing:Vec<_>=missing.into_iter().flatten().collect();
    let lit = if lighting::needs(m,p,Fish) {
        tools::prepare_lit(m,p,routes,&missing,&mut gear)
    } else {None};
    let Some((supplies, from)) = lit.or_else(||tools::prepare(
        m, routes, p.position, &mut gear, missing,
    )) else {
        return false;
    };
    targets.sort_by(|a, b| {
        a.position
            .distance_squared(p.position)
            .total_cmp(&b.position.distance_squared(p.position))
            .then_with(|| a.catch.key.cmp(&b.catch.key))
    });
    let mut destinations = HashMap::new();
    for target in targets.into_iter().take(12) {
        let mut test_pack = gear.clone();
        if !inventory::use_bait(&mut test_pack)
            || crate::town_pack::receive_ground(&mut test_pack, target.catch.loot(m), None)
                .is_none()
        {
            continue;
        }
        let water = tile(target.position);
        for dx in -6..=6 {
            for dz in -6..=6 {
                let at = water + ivec2(dx, dz);
                if !is_bank(m, at) || destinations.contains_key(&at) {
                    continue;
                }
                let y = m.tile(at.x, at.y).height as f32 * 0.25;
                let bank = Vec3::new(at.x as f32 + 0.5, y, at.y as f32 + 0.5);
                if clear_cast(m, routes, bank, target, 6.) {
                    destinations.insert(at, target);
                }
            }
        }
    }
    if destinations.is_empty() {
        return false;
    }
    let Some(path) = routes.fishing_bank(m, from, &destinations) else {
        return false;
    };
    let at = tile(path.back().map_or(from, |step| step.dest));
    p.assign(Job { action: Fish, at });
    supplies.start(p, path);
    p.fishing = Some(Trip {
        target: destinations[&at],
        elapsed: None,
    });
    true
}

pub(super) fn cast(m: &mut Map, p: &mut Person, routes: &Routes, fish: &[Target], dt: f32) {
    let Some(mut trip) = p.fishing else { return };
    let reach = if trip.elapsed.is_some() { 7. } else { 6. };
    let Some(target) = fish
        .iter()
        .copied()
        .find(|target| target.catch == trip.target.catch)
    else {
        finish_trip(p);
        return;
    };
    if !clear_cast(m, routes, p.position, target, reach) {
        // A swimmer can leave the original casting lane during the supply trip.
        let issued = p.issued;
        if trip.elapsed.is_none() && plan(m, p, routes, &[target]) {
            p.issued = issued;
        } else {
            finish_trip(p);
        }
        return;
    }
    trip.target = target;
    let mut f = gear(p);
    if !inventory::has_rod(&f) {
        finish_trip(p);
        return;
    }
    let delta = target.position - p.position;
    p.heading = delta.x.atan2(delta.z);
    if let Some(elapsed) = trip.elapsed {
        trip.elapsed = Some(elapsed + dt);
        if elapsed + dt
            >= LAND_AT
                + 4. * target.catch.stats_at(m).power()
                    / (1. + 0.05 * f32::from(p.fishing_skill.saturating_sub(1)))
        {
            if crate::town_pack::receive_ground(&mut f, target.catch.loot(m), None).is_some() {
                p.equipment.sync(&f);
                p.fishing_skill = p.fishing_skill.saturating_add(1).min(20);
                m.caught.insert(target.catch.key);
                m.plan.fishing.remove(&target.catch.key);
            }
            finish_trip(p);
            return;
        }
    } else {
        // Stage the cost and check space before spending bait. Recheck at landing.
        if !inventory::use_bait(&mut f) {
            finish_trip(p);
            return;
        }
        let mut test_pack = f.clone();
        if crate::town_pack::receive_ground(&mut test_pack, target.catch.loot(m), None).is_none() {
            finish_trip(p);
            return;
        }
        p.equipment.sync(&f);
        trip.elapsed = Some(0.);
    }
    p.fishing = Some(trip);
}

fn finish_trip(p: &mut Person) {
    p.cancel();
    p.delay = 2.;
}

const STRIKE: f32 = 4.;

fn eel(target: Target) -> bool {
    target.catch.is_eel()
}

fn reserved(m: &Map, key: [i32; 3]) -> bool {
    m.objects.iter().any(|object| {
        object.person.as_ref().is_some_and(|person| {
            person.eel_hunt.is_some_and(|(hunt, _)| hunt == key)
                || person.fishing.is_some_and(|trip| trip.target.catch.key == key)
        })
    })
}

fn clear_strike(m: &Map, routes: &Routes, bank: Vec3, target: Target, reach: f32) -> bool {
    !m.caught.contains(&target.catch.key)
        && is_bank(m, tile(bank))
        && is_water(m, tile(target.position))
        && bank.distance_squared(target.position) <= reach * reach
        && (bank.y - target.position.y).abs() <= 1.8
        && routes.firing_lane(m, bank, target.position)
}

pub(super) fn swimming(m: &Map, p: &Person) -> bool {
    let at = tile(p.position);
    m.inside(at)
        && m.tile(at.x, at.y).kind == "Water"
        && p.position.y <= m.tile(at.x, at.y).height as f32 * 0.25
}

fn live_eel(fish: &[Target], key: [i32; 3]) -> Option<Target> {
    fish.iter().copied().find(|target| target.catch.key == key && eel(*target))
}

fn hunt_path(
    m: &Map,
    routes: &Routes,
    from: Vec3,
    target: Target,
) -> Option<(Job, VecDeque<nav::Step>)> {
    let water = tile(target.position);
    let mut banks = Vec::new();
    for dx in -4..=4 {
        for dz in -4..=4 {
            let at = water + ivec2(dx, dz);
            if !is_bank(m, at) {
                continue;
            }
            let y = m.tile(at.x, at.y).height as f32 * 0.25;
            let bank = Vec3::new(at.x as f32 + 0.5, y, at.y as f32 + 0.5);
            if clear_strike(m, routes, bank, target, STRIKE) {
                banks.push(at);
            }
        }
    }
    banks.sort_by_key(|at| (*at - tile(from)).length_squared());
    banks.into_iter().find_map(|at| {
        let job = Job { action: Hunt, at };
        routes.find(m, from, job).filter(|path| {
            tile(path.back().map_or(from, |step| step.dest)) == at
        }).map(|path| (job, path))
    })
}

pub(super) fn hunt_plan(m: &Map, p: &mut Person, routes: &Routes, fish: &[Target]) -> bool {
    let mut targets: Vec<_> = fish
        .iter()
        .copied()
        .filter(|target| eel(*target) && !m.caught.contains(&target.catch.key) && !reserved(m, target.catch.key))
        .collect();
    if targets.is_empty() {
        return false;
    }
    let Some((supplies, from)) = tools::trip(m, p, routes, Hunt) else {
        return false;
    };
    targets.sort_by(|a, b| {
        a.position
            .distance_squared(p.position)
            .total_cmp(&b.position.distance_squared(p.position))
            .then_with(|| a.catch.key.cmp(&b.catch.key))
    });
    for target in targets.into_iter().take(8) {
        let Some((job, path)) = hunt_path(m, routes, from, target) else {
            continue;
        };
        p.assign(job);
        supplies.start(p, path);
        p.eel_hunt = Some((target.catch.key, target.position));
        return true;
    }
    false
}

pub(super) fn hunt_scheduled(m: &Map, p: &mut Person, routes: &Routes, fish: &[Target]) -> bool {
    let defend = swimming(m, p)
        && fish.iter().any(|target| {
            eel(*target) && target.position.xz().distance_squared(p.position.xz()) <= 25.
        });
    if !defend && (!p.allows(p.needs.priorities[2]) || !p.permits(Hunt)) {
        return false;
    }
    hunt_plan(m, p, routes, fish)
}

pub(super) fn issue_hunt(m: &Map, p: &mut Person, routes: &Routes, target: Target) -> Result<(), String> {
    if !eel(target) || m.caught.contains(&target.catch.key) {
        return Err("Eel unavailable".into());
    }
    if hunt_plan(m, p, routes, &[target]) {
        Ok(())
    } else {
        Err("Need a spear, sword, axe or bow with arrows and a reachable bank".into())
    }
}

pub(super) fn hunt_continue(m: &Map, p: &Person, index: usize, fish: &[Target]) -> bool {
    let Some((key, _)) = p.eel_hunt else {
        return true;
    };
    p.job().is_some_and(|job| job.action == Hunt)
        && !m.caught.contains(&key)
        && live_eel(fish, key).is_some()
        && !fauna::mounted(m, index)
        && !fauna::cart_seated(m, index)
        && (p.issued
            || swimming(m, p)
            || p.needs.priorities[2] > 0 && p.permits(Hunt))
}

pub(super) fn refresh_hunt(m: &Map, p: &mut Person, routes: &Routes, fish: &[Target]) {
    if !p.pickups.is_empty() {
        return;
    }
    let Some((key, _)) = p.eel_hunt else {
        return;
    };
    let Some(target) = live_eel(fish, key).filter(|_| !m.caught.contains(&key)) else {
        p.cancel();
        return;
    };
    p.eel_hunt = Some((key, target.position));
    if p.path.is_empty()
        && p.job().is_some_and(|job| {
            job.action == Hunt && clear_strike(m, routes, p.position, target, STRIKE + 0.4)
        })
    {
        return;
    }
    let issued = p.issued;
    let Some((supplies, from)) = tools::trip(m, p, routes, Hunt) else {
        p.cancel();
        p.delay = 0.5;
        return;
    };
    let Some((job, path)) = hunt_path(m, routes, from, target) else {
        p.cancel();
        p.delay = 0.5;
        return;
    };
    if p.job() == Some(job) && !p.path.is_empty() {
        return;
    }
    p.assign(job);
    p.issued = issued;
    p.eel_hunt = Some((key, target.position));
    supplies.start(p, path);
}

pub(super) fn finish_hunt(m: &mut Map, p: &mut Person, j: Job, routes: &Routes) {
    let Some((key, position)) = p.eel_hunt else {
        p.cancel();
        return;
    };
    let target = Target { catch: Catch { key, item: crate::inventory::FISH }, position };
    if m.caught.contains(&key) || !clear_strike(m, routes, p.position, target, STRIKE + 0.4) {
        p.cancel();
        p.delay = 0.5;
        return;
    }
    tools::hunt_use(p);
    let first = m.drops.len();
    crate::town_harvest::product(m, p.position, crate::inventory::FISH, 1, 0);
    m.caught.insert(key);
    m.plan.fishing.remove(&key);
    designated::collect_kill(m, p, first, j.at);
    p.skills[2] = (p.skills[2] + 1).min(20);
    p.cancel();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shore() -> (Town, Target) {
        let mut t = Town {
            map: Map::blank(24),
            ..default()
        };
        // Keep ambient wildlife from stepping onto the timed supply routes.
        t.map.colony.fauna = crate::town_fauna::wilderness();
        for x in 0..7 {
            for z in -4..5 {
                t.map.cell(ivec2(x, z)).kind = "Water".into();
            }
        }
        let mut object = Object::at("Villager", -3, 0, 0);
        let mut person = Person::new(&t.map, &object, 0);
        person.equipment.outfit(1);
        let mut f = gear(&person);
        for _ in 0..4 {
            assert!(inventory::use_bait(&mut f));
        }
        person.equipment.sync(&f);
        object.person = Some(Box::new(person));
        t.map.objects.push(object);
        let target = Target::new(
            Catch {
                key: [2, 0, 0],
                item: inventory::PERCH,
            },
            vec3(2.5, -0.22, 0.5),
        )
        .unwrap();
        (t, target)
    }

    fn supply(m: &mut Map, x: i32, item: usize, qty: u16) {
        let place = storage::Place::Furn(m.objects.len());
        m.objects.push(Object::at("Desk", x, 0, 0));
        assert_eq!(
            storage::stow_loot(
                m,
                place,
                inventory::Loot {
                    item,
                    qty,
                    wear: 0,
                    origin: 0,
                    pack: None,
                    fish: None
                }
            ),
            Some(qty)
        );
    }

    #[test]
    fn fishing_off_allows_direct_order_and_walks_to_both_stores_before_cast() {
        use super::super::context;
        let (mut t, target) = shore();
        let p = t.map.objects[0].person.as_mut().unwrap();
        p.equipment = default();
        p.fish_priority = 0;
        supply(&mut t.map, -7, inventory::ROD, 1);
        supply(&mut t.map, -9, inventory::BAIT, 3);
        t.map.plan.fishing.insert(target.catch.key);
        let mut edit = Edit::default();
        let mut routes = Routes::default();
        simulate_with_fish(&mut t, &mut edit, &mut routes, 0.1, &[target]);
        assert!(t.map.objects[0].person.as_ref().unwrap().fishing.is_none());
        context::issue(
            &mut t.map,
            0,
            context::Target::Fish(target.catch, target.position),
            context::Command::Fish,
        )
        .unwrap();
        assert_eq!(storage::occupancy(&t.map, 1), 1);
        assert_eq!(t.map.objects[0].person.as_ref().unwrap().pickups.len(), 2);
        let mut visits = [false; 2];
        for _ in 0..300 {
            simulate_with_fish(&mut t, &mut edit, &mut routes, 0.1, &[target]);
            let p = t.map.objects[0].person.as_ref().unwrap();
            if !visits[0] && inventory::has_rod(&gear(p)) {
                assert!(storage::access(&t.map, 1, p.position).is_some());
                visits[0] = true;
            }
            if !visits[1] && inventory::has_bait(&gear(p)) {
                assert!(storage::access(&t.map, 2, p.position).is_some());
                visits[1] = true;
            }
            if p.fishing_pose().is_some() {
                assert_eq!(visits, [true, true]);
            }
            if t.map.caught.contains(&target.catch.key) {
                break;
            }
        }
        let worker = t.map.objects[0].person.as_ref().unwrap();
        assert_eq!(visits, [true, true], "position {:?}, job {:?}, pending stops {}, path {}, delay {}", worker.position, worker.job(), worker.pickups.len(), worker.path.len(), worker.delay);
        assert!(t.map.caught.contains(&target.catch.key));
        assert_eq!(storage::occupancy(&t.map, 1), 0);
        assert_eq!(storage::contents(&t.map, 2)[0].1.qty, 2);
        let p = t.map.objects[0].person.as_ref().unwrap();
        assert_eq!((p.fish_priority, p.fishing_skill), (0, 2));
        assert!(!inventory::has_bait(&gear(p)));
        let mut save = serde_json::to_value(p).unwrap();
        save.as_object_mut().unwrap().remove("fish_priority");
        save.as_object_mut().unwrap().remove("fishing_skill");
        let legacy: Person = serde_json::from_value(save).unwrap();
        assert_eq!((legacy.fish_priority, legacy.fishing_skill), (2, 1));
    }

    #[test]
    fn fishing_does_not_take_rod_if_no_bait_or_duplicate_removed_supplies() {
        let (mut t, target) = shore();
        t.map.objects[0].person.as_mut().unwrap().equipment = default();
        supply(&mut t.map, -8, inventory::ROD, 1);
        let mut routes = Routes::default();
        routes.rebuild(&t.map, 0);
        let mut p = t.map.objects[0].person.take().unwrap();
        assert!(!plan(&t.map, &mut p, &routes, &[target]));
        supply(&mut t.map, -6, inventory::BAIT, 1);
        routes.rebuild(&t.map, 1);
        assert!(plan(&t.map, &mut p, &routes, &[target]));
        let rod = storage::contents(&t.map, 1)[0].1.clone();
        assert!(storage::take_gear(
            &mut t.map,
            storage::Place::Furn(1),
            &rod
        ));
        p.position = p.path.back().unwrap().dest;
        assert!(!tools::collect(&mut t.map, &mut p));
        assert!(!inventory::has_rod(&gear(&p)));
        assert_eq!(storage::occupancy(&t.map, 2), 1);
    }

    #[test]
    fn assigned_fisher_restocks_only_bait_from_a_stockpile() {
        use crate::settlement::{Tool, deposit, paint};
        let (mut t, target) = shore();
        let p = t.map.objects[0].person.as_mut().unwrap();
        let mut f = gear(p);
        assert!(inventory::use_bait(&mut f));
        p.equipment.sync(&f);
        p.fish_priority = 1;
        let at = [-7, 0];
        paint(&mut t.map, Tool::Stockpile, None, at, at);
        deposit(
            &mut t.map,
            at,
            inventory::Loot {
                item: inventory::BAIT,
                qty: 3,
                wear: 0,
                origin: 0,
                pack: None,
                fish: None,
            },
        )
        .unwrap();
        let mut edit = Edit::default();
        let mut routes = Routes::default();
        for _ in 0..240 {
            simulate_with_fish(&mut t, &mut edit, &mut routes, 0.1, &[target]);
            if t.map.caught.contains(&target.catch.key) {
                break;
            }
        }
        let worker = t.map.objects[0].person.as_ref().unwrap();
        assert!(t.map.caught.contains(&target.catch.key), "position {:?}, job {:?}, pending stops {}, path {}, bait {}, delay {}", worker.position, worker.job(), worker.pickups.len(), worker.path.len(), inventory::has_bait(&gear(worker)), worker.delay);
        assert_eq!(t.map.drops[0].loot.qty, 2);
        assert_eq!(t.map.objects[0].person.as_ref().unwrap().fishing_skill, 2);
    }

    #[test]
    fn single_tile_fishing_click_marks_one_of_two_overlapping_swimmers() {
        use crate::settlement::{paint_swimmers, Tool};
        let (mut t, target) = shore();
        let mut other = target.catch;
        other.key[2] += 1;
        let swimmers = [(target.catch, target.position), (other, target.position)];
        for pointed in [None, Some(other.key)] {
            t.map.plan.fishing.clear();
            paint_swimmers(&mut t.map, Tool::Fish, None, [2,0], [2,0], swimmers.into_iter(), pointed);
            assert_eq!(t.map.plan.fishing.len(), 1);
            assert!(t.map.plan.fishing.contains(&pointed.unwrap_or(target.catch.key)));
        }
    }

    #[test]
    fn right_click_fish_menu_assigns_selected_fisher_and_rejects_stale_catch() {
        use crate::town_colony::context;
        let (mut town, target) = shore();
        let m = &mut town.map;
        let mut bystander = Object::at("Villager", -5, 3, 0);
        bystander.person = Some(Box::new(Person::new(m, &bystander, 1)));
        m.objects.insert(0, bystander);
        let catch = target.catch;
        let clicked = context::Target::Fish(catch, target.position);
        let (title, choices) = context::options(m, 1, clicked).unwrap();
        assert_eq!(title, crate::items::NAMES[inventory::PERCH]);
        let fish = choices
            .iter()
            .find(|entry| entry.label == "Fish here")
            .unwrap();
        assert!(fish.blocked.is_none());
        let notice = context::issue(m, 1, clicked, fish.command).unwrap();
        assert!(notice.contains("Fish here"));
        assert!(m.objects[0].person.as_ref().unwrap().fishing.is_none());
        let person = m.objects[1].person.as_ref().unwrap();
        assert!(person.issued);
        assert!(
            person
                .fishing
                .is_some_and(|trip| trip.target.catch == catch)
        );
        m.caught.insert(catch.key);
        assert!(context::issue(m, 1, clicked, fish.command).is_err());
        assert!(context::options(m, 1, clicked).is_none());
    }

    #[test]
    fn right_click_eel_menu_assigns_selected_hunter_and_rejects_stale_catch() {
        use crate::town_colony::context;
        let (mut town, _) = shore();
        let m = &mut town.map;
        let catch = Catch { key: [2, 0, 7], item: inventory::FISH };
        let clicked = context::Target::Fish(catch, vec3(2.5, -0.22, 0.5));
        let (title, choices) = context::options(m, 0, clicked).unwrap();
        assert_eq!(title, "Eel");
        assert!(choices.iter().any(|entry| entry.label == "Fish here"));
        let hunt = choices.iter().find(|entry| entry.label == "Hunt now").unwrap();
        assert!(hunt.blocked.is_none());
        let perch = context::Target::Fish(
            Catch { key: [2, 0, 0], item: inventory::PERCH },
            vec3(2.5, -0.22, 0.5),
        );
        assert!(context::options(m, 0, perch).unwrap().1.iter().all(|entry| entry.label != "Hunt now"));
        context::issue(m, 0, clicked, hunt.command).unwrap();
        let person = m.objects[0].person.as_ref().unwrap();
        assert!(person.issued);
        assert_eq!(person.job().unwrap().action, Hunt);
        assert_eq!(person.eel_hunt.map(|(key, _)| key), Some(catch.key));
        let bank = person.job().unwrap().at;
        let y = m.tile(bank.x, bank.y).height as f32 * 0.25;
        m.objects[0].person.as_mut().unwrap().position = vec3(bank.x as f32 + 0.5, y, bank.y as f32 + 0.5);
        let job = m.objects[0].person.as_ref().unwrap().job().unwrap();
        let mut person = m.objects[0].person.take().unwrap();
        let mut routes = Routes::default();
        routes.rebuild(m, 0);
        finish_hunt(m, &mut person, job, &routes);
        assert!(m.caught.contains(&catch.key));
        assert!(person.eel_hunt.is_none());
        m.objects[0].person = Some(person);
        assert!(context::issue(m, 0, clicked, hunt.command).is_err());
        assert!(context::options(m, 0, clicked).is_none());
    }

    #[test]
    fn fishing_orders_follow_saved_catches_cancel_and_show_cast_and_reel() {
        use crate::settlement::{Tool, paint_swimmers};
        let (mut t, target) = shore();
        assert_eq!(Tool::parse("Plan:Fish"), Some(Tool::Fish));
        let mut nearby = target;
        nearby.catch.key = [1, 0, 1];
        nearby.position.x = 1.5;
        let fish = [nearby, target];
        let paint = |m: &mut Map, tool| {
            paint_swimmers(
                m,
                tool,
                None,
                [1, 0],
                [2, 0],
                fish.iter().map(|x| (x.catch, x.position)),
                Some(target.catch.key),
            )
        };
        paint(&mut t.map, Tool::Fish);
        paint(&mut t.map, Tool::Fish);
        assert_eq!(t.map.plan.fishing.len(), 1);
        t.map = serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
        let mut edit = Edit::default();
        let mut routes = Routes::default();
        simulate_with_fish(&mut t, &mut edit, &mut routes, 0.1, &fish);
        let worker = t.map.objects[0].person.as_ref().unwrap();
        assert_eq!(worker.fishing.unwrap().target.catch, target.catch);
        paint(&mut t.map, Tool::Cancel);
        assert!(t.map.plan.fishing.is_empty());
        assert!(t.map.objects[0].person.as_ref().unwrap().fishing.is_none());
        paint_swimmers(
            &mut t.map,
            Tool::Fish,
            None,
            [2, 1],
            [2, -1],
            fish.iter().map(|x| (x.catch, x.position)),
            None,
        );
        assert_eq!(t.map.plan.fishing.len(), 1);
        let mut phases = [false; 2];
        for _ in 0..140 {
            simulate_with_fish(&mut t, &mut edit, &mut routes, 0.1, &fish);
            if let Some((pos, _, reel)) = t.map.objects[0].person.as_ref().unwrap().fishing_pose() {
                assert_eq!(pos, target.position);
                phases[reel as usize] = true;
            }
            if t.map.caught.contains(&target.catch.key) {
                break;
            }
        }
        assert_eq!(phases, [true, true]);
        assert!(t.map.caught.contains(&target.catch.key));
        assert!(!t.map.caught.contains(&nearby.catch.key));
        assert!(t.map.plan.fishing.is_empty());
    }

    #[test]
    fn idle_fisher_walks_to_bank_casts_and_keeps_one_catch_after_reload() {
        let (mut t, target) = shore();
        let mut edit = Edit::default();
        let mut routes = Routes::default();
        let mut cast = false;
        let mut reel = false;
        for _ in 0..110 {
            simulate_with_fish(&mut t, &mut edit, &mut routes, 0.1, &[target]);
            let p = t.map.objects[0].person.as_ref().unwrap();
            if let Some((position, _, reeling)) = p.fishing_pose() {
                assert!(is_bank(&t.map, tile(p.position)));
                assert_eq!(position, target.position);
                cast = true;
                reel |= reeling;
            }
        }
        assert!(cast && reel);
        let mut loaded: Map = serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
        let p = loaded.objects[0].person.as_ref().unwrap();
        let mut f = gear(p);
        assert!(inventory::has_rod(&f));
        assert!(!inventory::has_bait(&f));
        assert_eq!(f.carried(&[inventory::PERCH]).unwrap().qty, 1);
        assert!(f.carried(&[inventory::PERCH]).is_none());
        assert!(p.fishing_pose().is_none());
        assert_eq!(target.catch.collect(&mut loaded, 0), "Already caught");
    }

    #[test]
    fn losing_the_fish_after_cast_clears_pose_without_granting_a_catch() {
        let (mut t, target) = shore();
        let mut edit = Edit::default();
        let mut routes = Routes::default();
        for _ in 0..50 {
            simulate_with_fish(&mut t, &mut edit, &mut routes, 0.1, &[target]);
            if t.map.objects[0]
                .person
                .as_ref()
                .unwrap()
                .fishing_pose()
                .is_some()
            {
                break;
            }
        }
        assert!(
            t.map.objects[0]
                .person
                .as_ref()
                .unwrap()
                .fishing_pose()
                .is_some()
        );
        simulate_with_fish(&mut t, &mut edit, &mut routes, 0.1, &[]);
        let p = t.map.objects[0].person.as_ref().unwrap();
        assert!(p.fishing_pose().is_none());
        assert!(!inventory::has_bait(&gear(p)));
        assert!(!t.map.caught.contains(&target.catch.key));
    }
}
