use super::*;
use crate::{town_fauna as fauna, town_storage as storage};

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Needs {
    pub water: f32,
    // Fraction of sustained exhaustion from each empty reserve. Saved with the pawn.
    pub food_exhaustion: f32,
    pub water_exhaustion: f32,
    pub bladder: f32,
    pub comfort: f32,
    pub fun: f32,
    pub hygiene: f32,
    pub company: f32,
    pub stamina: f32,
    pub priorities: [u8; 4],
    pub game: [bool; 4],
}
impl Default for Needs {
    fn default() -> Self {
        Self {
            water: 82.,
            food_exhaustion: 0.,
            water_exhaustion: 0.,
            bladder: 90.,
            comfort: 75.,
            fun: 78.,
            hygiene: 88.,
            company: 80.,
            stamina: 100.,
            priorities: [2, 2, 2, 2],
            game: [false, false, false, true],
        }
    }
}
impl Person {
    pub(super) fn sleep_time(&self, m: &Map) -> bool {
        let minutes = m.colony.minutes;
        match self.routine((minutes / 60.) as usize) {
            1 => false,
            2 => true,
            _ => !m.colony.watch_mode && !(360. ..1320.).contains(&minutes),
        }
    }

    pub(super) fn recover_seated(&mut self, dt: f32) {
        self.needs.comfort = (self.needs.comfort + 12. * dt).min(100.);
        self.needs.stamina = (self.needs.stamina + 6. * dt).min(100.);
    }
    pub(super) fn decay(&mut self, dt: f32, wave_arena: bool, room: [f32; 5]) {
        let [comfort, fun, company, hygiene, stamina] = room;
        let active = self.pace > 0. || self.job().is_some_and(|j| j.action.skill().is_some());
        let sleeping = self.resting() && !self.controlled;
        let n = &mut self.needs;
        let drain = |v: &mut f32, rate: f32| *v = (*v - rate * dt).clamp(0., 100.);
        let food_water_rate = if wave_arena { 0.5 } else { 1. };
        let appetite = 1.;
        let old_food = self.hunger;
        let old_water = n.water;
        // A settler eats about twice per day. Two grain plots yield 6 bread
        // every four days, so hunting or extra planting still matters.
        let base_food_rate = if wave_arena || self.contestant.is_some() {
            0.48
        } else {
            150. / DAY_SECONDS
        };
        let food_rate = base_food_rate * food_water_rate * appetite;
        drain(&mut self.hunger, food_rate);
        if sleeping {
            // Restore the remaining deficit over the remaining action time.
            let left = Rest.seconds() * (1. - self.actions.front().unwrap().fraction());
            if left > 0. {
                self.energy += (100. - self.energy) * (dt / left).min(1.);
            }
        } else {
            drain(&mut self.energy, if active { 0.39 } else { 0.28 });
        }
        let water_rate = food_water_rate * if active { 0.75 } else { 0.52 };
        drain(&mut n.water, water_rate);
        if !wave_arena && self.contestant.is_none() && dt > 0. {
            // Count only the portion of this step spent at zero. Drinking and eating
            // restore capacity over 30 simulation seconds, even while resting.
            let strain = |level: f32, rate: f32, duration: f32, current: f32| {
                let fed = (level / rate).clamp(0., dt);
                ((current - fed / 30.).max(0.) + (dt - fed) / duration).min(1.)
            };
            n.food_exhaustion = strain(old_food, food_rate, 180., n.food_exhaustion);
            n.water_exhaustion = strain(old_water, water_rate, 90., n.water_exhaustion);
        }
        drain(&mut n.bladder, 0.44);
        let damp=self.care.wet.max(self.equipment.clothing_wetness() as f32)/100.;
        drain(&mut n.comfort, ((if active { 0.43 } else { 0.22 }) + 0.45*damp) * (1. - comfort));
        drain(&mut n.fun, 0.40 * (1. - fun));
        drain(&mut n.hygiene, (if active { 0.36 } else { 0.18 }) * (1. - hygiene));
        drain(&mut n.company, 0.32 * (1. - company));
        drain(&mut n.stamina, if active { 0.95 * (1. - stamina) } else { -3. });
    }
    pub(crate) fn efficiency(&self) -> f32 {
        let n = &self.needs;
        let low = [
            self.hunger,
            self.energy,
            n.water,
            n.bladder,
            n.fun,
            n.hygiene,
            n.company,
            n.stamina,
        ]
        .into_iter()
        .filter(|v| *v < 20.)
        .count();
        (1. - 0.12 * low as f32).max(0.4)
    }
    pub(crate) fn work_efficiency(&self) -> f32 {
        // Comfort affects productive work, not route speed or recovery.
        let comfort = self.needs.comfort.clamp(0., 100.);
        let factor = if comfort < 50. { 0.8 + comfort * 0.004 } else { 1. + (comfort - 50.) * 0.002 };
        self.efficiency() * factor * self.reserve_factor()
    }
    pub(super) fn reserve_factor(&self) -> f32 {
        1. - 0.15 * self.needs.food_exhaustion.clamp(0., 1.)
            - 0.25 * self.needs.water_exhaustion.clamp(0., 1.)
    }
    pub(super) fn permits(&self, a: Action) -> bool {
        match a {
            Hunt => self.needs.game[3],
            Track => self.needs.game[..3].contains(&true),
            _ => true,
        }
    }
    pub(super) fn wild(&self) -> [bool; 3] {
        let [a, b, c, _] = self.needs.game;
        [a, b, c]
    }
}
pub(crate) fn sow_zone(m: &mut Map, cells: &[IVec2]) -> usize {
    let mut count = 0;
    for &at in cells {
        if !m.inside(at) || !matches!(m.tile(at.x, at.y).kind.as_str(), "" | "Grass") {
            continue;
        }
        let mut plot = Object::at("Grain", at.x, at.y, 0);
        if m.objects
            .iter()
            .any(|o| o.level == 0 && m.intersects(o, &plot))
        {
            continue;
        }
        plot.work_order = Some(0.);
        m.objects.push(plot);
        count += 1;
    }
    count
}
pub(super) fn grow(o: &mut Object, dt: f32) {
    if let Some(g) = &mut o.work_order
        && *g > 0.
        && *g < 1.
    {
        let limit = match o.tended {
            0 => 0.33,
            1 => 0.67,
            _ => 1.0,
        };
        let days = match o.kind.as_str() {
            "Cotton" => 6.,
            "Healwort" => 5.,
            _ => 4.,
        };
        if *g < limit {
            *g = (*g + dt / (days * DAY_SECONDS)).min(limit);
        }
    }
}
fn covered_water(m: &Map) -> impl Iterator<Item = IVec2> + '_ {
    m.objects.iter().filter(|o| {
        o.mine_floor.is_none() && (o.kind == "Floor" || crate::town::home(o))
    }).flat_map(move |o| {
        let frame = m.frame(o);
        (o.x..o.x + o.w).flat_map(move |x| {
            (o.z..o.z + o.d).filter_map(move |z| {
                let at = ivec2(x, z);
                let cell = tile(frame.transform_point(vec3(x as f32 + 0.5, 0., z as f32 + 0.5)));
                (m.inside(cell) && m.tile(cell.x, cell.y).kind == "Water" && o.contains(at)
                    && (o.level == 0 || !crate::construction::access_opening(m, o, at, o.level)))
                    .then_some(cell)
            })
        })
    })
}

pub(super) fn source(m: &Map, at: IVec2) -> bool {
    (m.inside(at) && m.tile(at.x, at.y).kind == "Water" && !covered_water(m).any(|cell| cell == at))
        || m.objects
            .iter()
            .any(|o| crate::capabilities::has(&o.kind, "refill") && o.level == 0 && o.contains(at))
}
fn outhouse(o: &Object) -> bool {
    crate::capabilities::has(&o.kind, "use_privy")
        && o.level == 0
        && o.group == 0
        && o.elevation == 0.
}
pub(super) fn toilet_at(m: &Map, at: IVec2) -> bool {
    m.objects.iter().any(|o| o.pos() == at && outhouse(o))
}
fn is_seat(o: &Object) -> bool {
    o.level == 0 && crate::capabilities::has(&o.kind, "sit")
}
pub(crate) fn seat_tile(m: &Map, o: &Object) -> Option<IVec2> {
    is_seat(o).then(|| tile(m.frame(o).transform_point(o.center())))
}
pub(crate) fn seat_at(m: &Map, at: IVec2) -> Option<&Object> {
    m.objects.iter().find(|o| seat_tile(m, o) == Some(at))
}
pub(super) fn water_sources(m: &Map) -> Vec<IVec2> {
    let mut spots = Vec::new();
    for o in &m.objects {
        if crate::capabilities::has(&o.kind, "refill") && o.level == 0 {
            spots.push(o.pos());
            spots.push(o.pos() + IVec2::ONE);
        }
    }
    let covered: HashSet<_> = covered_water(m).collect();
    for (i, v) in m.tiles.iter().enumerate() {
        if v.kind != "Water" {
            continue;
        }
        let at = m.world_center + ivec2(i as i32 % m.size, i as i32 / m.size) - IVec2::splat(m.size / 2);
        if !covered.contains(&at) && [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
            .iter()
            .any(|&d| m.inside(at + d) && m.tile((at + d).x, (at + d).y).kind != "Water")
        {
            spots.push(at);
        }
    }
    spots
}

pub(super) fn choices(m: &Map, p: &Person, action: Action) -> Vec<Job> {
    choices_with_routes(m, p, action, None)
}

fn choices_with_routes(m: &Map, p: &Person, action: Action, routes: Option<&Routes>) -> Vec<Job> {
    let here = tile(p.position);
    let mut spots = Vec::new();
    match action {
        Eat => {
            let mut jobs:Vec<_>=m.drops.iter().filter(|d| d.valid() && d.embedded.is_none()
                && d.loot.qty>0 && diet::cooked(d.loot.item) && !crate::items::spoiled(d.loot.item,d.loot.wear))
                .map(|d|tile(Vec3::from_array(d.at))).filter(|&at|m.inside(at)&&!crate::settlement::forbidden(m,at.to_array()))
                .filter(|at|p.meal_policy()==diet::MealPolicy::CookedOnly||(*at-here).length_squared()<=if p.hunger<10.{9}else{256})
                .collect();
            jobs.sort_by_key(|s|(*s-here).length_squared());jobs.dedup();jobs.truncate(6);
            if p.has_food(){if p.meal_policy()==diet::MealPolicy::Anything{jobs.insert(0,here);}else{jobs.push(here);}}
            if p.meal_policy()!=diet::MealPolicy::CookedOnly{jobs.extend(storage::food_sources(m,here));}
            return jobs.into_iter().map(|at|Job{action,at}).collect();
        }
        Drink | Wash => {
            if let Some(routes) = routes {
                spots.extend_from_slice(routes.water_sources.get_or_init(|| water_sources(m)));
            } else {
                spots = water_sources(m);
            }
        }
        Privy => {
            let occupied: HashSet<_> = m.objects.iter()
                .filter_map(|o| o.person.as_ref()?.job())
                .filter(|j| j.action == Privy)
                .map(|j| j.at)
                .collect();
            spots.extend(m.objects.iter()
                .filter(|o| outhouse(o) && !occupied.contains(&o.pos()))
                .map(Object::pos));
        }
        Sit => {
            for o in &m.objects {
                if is_seat(o) {
                    spots.push(tile(m.frame(o).transform_point(o.center())));
                }
            }
        }
        Chat => {
            for friend in m
                .objects
                .iter()
                .filter(|o| !o.dead())
                .filter_map(|o| o.person.as_ref())
            {
                if friend.sleeping_bed().is_none() && friend.origin != p.origin && (!m.colony.fauna.wilderness||friend.position.distance(p.position)<14.) {
                    spots.push(tile(friend.position));
                }
            }
        }
        _ => spots.push(here),
    }
    // Keep the original encounter order on ties, including equal-distance banks.
    if spots.len() > 16 {
        let mut ranked: Vec<_> = spots.into_iter().enumerate().collect();
        let rank = |&(i, s): &(usize, IVec2)| ((s - here).length_squared(), i);
        ranked.select_nth_unstable_by_key(8, rank);
        ranked.truncate(8);
        ranked.sort_unstable_by_key(rank);
        return ranked.into_iter().map(|(_, at)| Job { action, at }).collect();
    }
    spots.sort_by_key(|s| (*s - here).length_squared());
    spots.truncate(8);
    spots.into_iter().map(|at| Job { action, at }).collect()
}
pub(super) fn satisfy(m: &mut Map, p: &mut Person, j: Job) {
    let n = &mut p.needs;
    match j.action {
        Drink if source(m, j.at) => {
            p.equipment.refill_canteens();
            n.water = 100.;
            n.bladder = (n.bladder - 13.).max(0.);
        }
        Wash if source(m, j.at) => n.hygiene = 100.,
        Privy if privy::in_front(m, p.position, j.at) => {
            n.bladder = 100.;
            n.hygiene = (n.hygiene - 15.).max(0.);
        }
        Play => {
            n.fun = n.fun.max(95.);
            n.stamina = (n.stamina - 18.).max(0.);
        }
        Chat => {
            if let Some(other) = m
                .objects
                .iter_mut()
                .filter(|o| !o.dead())
                .filter_map(|o| o.person.as_mut())
                .find(|other| {
                    other.sleeping_bed().is_none() && other.position.distance(p.position) < 2.6
                })
            {
                for v in [n, &mut other.needs] {
                    v.fun = (v.fun + 48.).min(100.);
                    v.company = 100.;
                }
            } else {
                n.fun = (n.fun + 20.).min(100.);
                p.delay = 1.;
            }
        }
        Rest => {
            p.energy = 100.;
            n.comfort = if p.bed.is_some(){95.}else{n.comfort.max(40.)};
            n.stamina = 100.;
        }
        Feed => {
            let grain = p.bag[1] > 0 || p.equipment.has_food(0) || storage::totals(m)[1] > 0;
            if fauna::tend(m, j.at, grain) && grain {
                if p.bag[1] > 0 {
                    p.bag[1] -= 1;
                } else if !p.equipment.spend_food(0) {
                    storage::take_grain(m);
                }
            }
        }
        _ => {}
    }
}
pub(super) fn schedule(m: &Map, p: &Person, taken: &HashSet<IVec2>) -> Vec<Job> {
    schedule_with_routes(m, p, taken, None)
}

pub(super) fn schedule_with_routes(m: &Map, p: &Person, taken: &HashSet<IVec2>, routes: Option<&Routes>) -> Vec<Job> {
    let hour = m.colony.minutes as i32 / 60;
    let at = tile(p.position);
    let n = &p.needs;
    let mut jobs = vec![];
    let night = p.sleep_time(m);
    let mut needs = [
        (p.hunger, Eat),
        (n.water, Drink),
        (n.bladder, Privy),
        (p.energy, Rest),
        (n.hygiene, Wash),
        (n.comfort.min(n.stamina), Sit),
        (n.fun, Play),
        (n.company, Chat),
    ];
    needs.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (value, a) in needs {
        if value
            >= if night {
                18.
            } else if !m.colony.watch_mode && (18..20).contains(&hour) {
                55.
            } else {
                30.
            }
        {
            continue;
        }
        if a == Play {
            jobs.extend(choices_with_routes(m, p, Chat, routes));
        }
        jobs.extend(choices_with_routes(m, p, a, routes));
    }
    if night {
        if !p.rested_this_shift && p.energy < 100. {
            jobs.push(Job { action: Rest, at });
        }
        return jobs;
    }
    if p.bag != [0; 3] {
        jobs.extend(
            storage::destinations(m, at, p.bag)
                .into_iter()
                .map(|at| Job { action: Haul, at }),
        );
    }
    if p.bag.iter().sum::<u32>() < 10 {
        let mut orders: Vec<_> = m
            .objects
            .iter()
            .filter(|o| o.work_order.is_some() && (!crate::settlement::is_crop(&o.kind) || !o.zone_crop && !crate::settlement::in_growing_zone(m, [o.x,o.z])))
            .filter_map(work)
            .collect();
        if !m.plan.enabled && p.permits(Track) && n.priorities[2] != 0 {
            orders.extend(
                fauna::targets(m, p.wild())
                    .into_iter()
                    .map(|at| Job { action: Track, at }),
            );
        }
        if let Some(at) = fauna::keeper(m) {
            orders.push(Job { action: Feed, at });
        }
        let role = |j: &Job| j.action.skill().unwrap_or(3);
        orders
            .retain(|j| !taken.contains(&j.at) && n.priorities[role(j)] > 0 && p.permits(j.action));
        orders.sort_by_key(|j| {
            let r = role(j);
            (
                n.priorities[r],
                match j.action {
                    Feed | Harvest => 0,
                    Tend => 1,
                    _ => 2,
                },
                (at - j.at).length_squared() - p.skills[r] as i32 * 8,
            )
        });
        jobs.extend(orders.into_iter().take(12));
    }
    jobs
}
#[cfg(test)]
mod tests {
    use super::*;
    fn worker(m: &Map) -> Person {
        Person::new(m, &Object::at("Villager", 0, 0, 0), 0)
    }
    #[test]
    fn empty_reserves_reduce_work_and_recover_after_food_and_water() {
        let mut p = worker(&Map::blank(16));
        p.hunger = 0.;
        p.needs.water = 0.;
        p.decay(45., false, [0.; 5]);
        assert!((p.reserve_factor() - 0.8375).abs() < 0.0001);
        let saved = serde_json::to_string(&p.needs).unwrap();
        let restored: Needs = serde_json::from_str(&saved).unwrap();
        assert_eq!(restored, p.needs);
        p.decay(180., false, [0.; 5]);
        assert!((p.reserve_factor() - 0.6).abs() < 0.0001);
        p.hunger = 90.;
        p.needs.water = 90.;
        p.decay(30., false, [0.; 5]);
        assert_eq!(p.reserve_factor(), 1.);
        let legacy: Needs = serde_json::from_str("{}").unwrap();
        assert_eq!((legacy.food_exhaustion, legacy.water_exhaustion), (0., 0.));
    }
    #[test]
    fn urgent_privy_requires_an_outhouse_even_on_arrival() {
        let mut m = Map::blank(16);
        let mut p = worker(&m);
        p.needs.bladder = 0.;
        m.objects.push(Object::at("Bush", -1, 0, 0));
        m.objects.push(Object::at("Bowl", 0, 1, 0));
        assert!(choices(&m, &p, Privy).is_empty());

        let mut toilet = Object::at("Outhouse", 2, 0, 3);
        toilet.group = 1;
        assert!(!m.allowed(&toilet));
        toilet.group = 0;
        assert!(m.allowed(&toilet));
        m.objects.push(toilet);
        let mut r = Routes::default();
        r.rebuild(&m, 1);
        plan(&m, &mut p, &r, &default(), 0, &[]);
        let job = p.job().unwrap();
        assert_eq!(job.action, Privy);
        assert_eq!(job.at, ivec2(2, 0));
        assert_eq!(p.path.len(), 1);
        p.position.x += 1.;
        let toilet = m.objects.pop().unwrap();
        finish(&mut m, &mut p, job);
        assert_eq!(p.needs.bladder, 0.);
        m.objects.push(toilet);
        finish(&mut m, &mut p, job);
        assert_eq!(p.needs.bladder, 100.);
    }

    #[test]
    fn comfort_is_passive_and_sitting_requires_furniture() {
        let mut t = Town {
            map: Map::blank(16),
            ..default()
        };
        let mut p = worker(&t.map);
        p.controlled = true;
        p.needs.comfort = 5.;
        let pos = p.position;
        assert!(choices(&t.map, &p, Sit).is_empty());
        assert!(ACTIONS[4].is_none() && ACTIONS[8].is_none());
        let mut o = Object::at("Villager", 0, 0, 0);
        o.person = Some(Box::new(p));
        t.map.objects.push(o);
        assert_eq!(manual(&mut t, 0, pos, tile(pos), true), None);
        t.map.objects.push(Object::at("Chair", 1, 0, 0));
        assert_eq!(manual(&mut t, 0, pos, IVec2::X, true), Some("Sit"));
        let p = t.map.objects[0].person.as_mut().unwrap();
        assert_eq!(p.seated_at(), Some(IVec2::X));
        assert_eq!(p.needs.comfort, 5.);
        p.recover_seated(0.5);
        assert_eq!(p.needs.comfort, 11.);
        assert_eq!(manual(&mut t, 0, pos, IVec2::X, true), Some("Stand up"));
        assert!(t.map.objects[0].person.as_ref().unwrap().job().is_none());
    }

    #[test]
    fn controlled_hunger_cannot_offer_eating_on_self() {
        let mut t = Town {
            map: Map::blank(16),
            ..default()
        };
        let mut p = worker(&t.map);
        p.controlled = true;
        p.hunger = 5.;
        p.bag[1] = 1;
        let pos = p.position;
        let mut o = Object::at("Villager", 0, 0, 0);
        o.person = Some(Box::new(p));
        t.map.objects.push(o);
        assert_ne!(manual(&mut t, 0, pos, tile(pos), true), Some(Eat.label()));
        assert_ne!(request(&mut t.map, 0, Eat), Eat.label());
        let p = t.map.objects[0].person.as_ref().unwrap();
        assert!(!p.job().as_ref().is_some_and(|j| j.action == Eat));
        assert_eq!((p.hunger, p.bag[1]), (5., 1));
    }

    #[test]
    fn manual_jobs_offer_toilets_but_leave_hare_orders_to_workers() {
        let mut t = Town {
            map: Map::blank(16),
            ..default()
        };
        let mut p = worker(&t.map);
        p.needs.bladder = 1.;
        p.controlled = true;
        let pos = p.position;
        let mut villager = Object::at("Villager", 0, 0, 0);
        villager.person = Some(Box::new(p));
        t.map.objects.push(villager);
        let mut hare = Object::at("Hare", 1, 0, 0);
        hare.work_order = Some(1.);
        assert_eq!(work(&hare).unwrap().action, Hunt);
        t.map.objects.push(hare);
        assert_eq!(manual(&mut t, 0, pos, IVec2::X, true), None);
        assert_ne!(request(&mut t.map, 0, Privy), Privy.label());
        t.map.objects.push(Object::at("Outhouse", 0, 1, 2));
        assert_eq!(manual(&mut t, 0, pos + Vec3::Y * 3., IVec2::Y, false), None);
        assert_eq!(manual(&mut t, 0, pos, IVec2::Y, true), Some(Privy.label()));
        assert_eq!(request(&mut t.map, 0, Privy), Privy.label());
    }

    #[test]
    fn field_skips_water_and_structures_tends_twice_and_replants() {
        let mut m = Map::blank(16);
        let mut p = worker(&m);
        let mut equipment = crate::Fighter::new(0.);
        equipment.bag.fill(None);
        assert!(equipment.store(crate::inventory::WHEAT_SEED, 2, None, 0).is_some());
        assert!(equipment.store(crate::inventory::HOE, 1, None, 0).is_some());
        p.equipment.sync(&equipment);
        m.cell(ivec2(2, 0)).kind = "Water".into();
        m.objects.push(Object::at("Crate", 3, 0, 0));
        assert_eq!(
            sow_zone(
                &mut m,
                &[ivec2(1, 0), ivec2(1, 0), ivec2(2, 0), ivec2(3, 0)]
            ),
            1
        );
        for action in [Plant, Tend, Tend, Harvest, Plant] {
            let j = work(&m.objects[1]).unwrap();
            assert_eq!(j.action, action);
            finish(&mut m, &mut p, j);
            grow(&mut m.objects[1], 2. * DAY_SECONDS);
        }
        assert_eq!(p.bag, [0, 3, 0]);
        assert_eq!(m.objects[1].work_order, Some(0.33));
    }
    #[test]
    fn timed_action_water_trip_chains_only_while_safe() {
        for outcome in ["normal", "dry", "covered", "urgent", "cancel"] {
            let mut m = Map::blank(16);
            let mut p = worker(&m);
            p.needs.water = 5.;
            p.needs.hygiene = 10.;
            let at = ivec2(2, 0);
            m.cell(at).kind = "Water".into();
            let mut routes = Routes::default();
            routes.rebuild(&m, 1);
            plan(&m, &mut p, &routes, &default(), 0, &[]);
            assert_eq!(p.actions.len(), 2);
            assert_eq!(p.job().unwrap().action, Drink);
            assert_eq!(p.actions.front().unwrap().fraction(), 0.);
            p.position = vec3(1.5, 0., 0.5);
            p.path.clear();
            assert!(p.actions.advance(0.8).is_none());
            if outcome == "cancel" {
                p.cancel();
                assert_eq!(p.actions.len(), 0);
                assert_eq!(p.needs.water, 5.);
                continue;
            }
            if outcome == "dry" {
                m.cell(at).dry();
            }
            if outcome == "covered" {
                m.objects.push(Object::at("Floor", at.x, at.y, 0));
            }
            if outcome == "urgent" {
                p.hunger = 2.;
            }
            let drink = p.actions.advance(0.8).unwrap();
            finish(&mut m, &mut p, drink);
            assert_eq!(p.needs.water, if matches!(outcome, "dry" | "covered") { 5. } else { 100. });
            if outcome == "normal" {
                assert_eq!(p.job().unwrap().action, Wash);
                let wash = p.actions.advance(Wash.seconds()).unwrap();
                finish(&mut m, &mut p, wash);
                assert_eq!(p.needs.hygiene, 100.);
            } else {
                assert_eq!(p.needs.hygiene, 10.);
            }
            assert!(p.job().is_none());
        }
    }
    #[test]
    fn urgent_thirst_routes_to_bank_and_checks_source_on_arrival() {
        let mut m = Map::blank(16);
        let mut p = worker(&m);
        p.needs.water = 5.;
        m.cell(ivec2(2, 0)).kind = "Water".into();
        let mut r = Routes::default();
        r.rebuild(&m, 1);
        plan(&m, &mut p, &r, &default(), 0, &[]);
        let drink = p.job().unwrap();
        assert_eq!(drink.action, Drink);
        assert_eq!(p.path.len(), 1);
        m.cell(drink.at).dry();
        finish(&mut m, &mut p, drink);
        assert_eq!(p.needs.water, 5.);
        m.cell(drink.at).kind = "Water".into();
        finish(&mut m, &mut p, drink);
        assert_eq!(p.needs.water, 100.);
        assert!(p.needs.bladder < 90.);
    }
    #[test]
    fn priorities_permissions_and_old_saves() {
        let mut m = Map::blank(16);
        let mut p = worker(&m);
        for (k, x) in [("Hare", 1), ("Tree", 2), ("Grain", 4)] {
            let mut o = Object::at(k, x, 0, 0);
            o.work_order = Some(1.);
            m.objects.push(o);
        }
        p.needs.priorities = [1, 2, 1, 0];
        p.needs.game = [false; 4];
        assert_eq!(schedule(&m, &p, &default())[0].action, Chop);
        p.needs.priorities[0] = 0;
        assert_eq!(schedule(&m, &p, &default())[0].action, Harvest);
        let mut json = serde_json::to_value(&p).unwrap();
        let loaded: Person = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(loaded.needs, p.needs);
        json.as_object_mut().unwrap().remove("needs");
        let old: Person = serde_json::from_value(json).unwrap();
        assert_eq!(old.needs, Needs::default());
    }
    #[test]
    fn nearby_social_recovery_helps_both_and_effort_costs_stamina() {
        let mut m = Map::blank(16);
        let mut p = worker(&m);
        let mut o = Object::at("Villager", 1, 0, 0);
        o.person = Some(Box::new(Person::new(&m, &o, 1)));
        m.objects.push(o);
        let j = choices(&m, &p, Chat)[0];
        satisfy(&mut m, &mut p, j);
        assert_eq!(p.needs.company, 100.);
        assert_eq!(m.objects[0].person.as_ref().unwrap().needs.company, 100.);
        satisfy(
            &mut m,
            &mut p,
            Job {
                action: Play,
                at: IVec2::ZERO,
            },
        );
        assert!(p.needs.stamina < 100.);
    }
}
