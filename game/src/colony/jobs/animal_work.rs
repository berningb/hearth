use super::*;
use crate::settlement::animals::{self, Mark, Order};

pub(super) fn action(mark: Mark) -> Action {
    order_action(mark.order)
}

pub(super) fn order_action(order: Order) -> Action {
    match order {
        Order::Hunt => HuntMarked,
        Order::Tame => TameMarked,
        Order::Slaughter => SlaughterMarked,
    }
}

pub(super) fn plan(m: &Map, p: &mut Person, routes: &Routes, taken: &HashSet<IVec2>) -> bool {
    if p.allows(p.needs.priorities[3]) && escort::plan(m,p,routes) { return true; }
    let Some((mark, job, path,trip)) = animals::jobs(m)
        .filter_map(|(mark, at)| {
            let action = action(mark);
            (!taken.contains(&at)
                && p.allows(p.needs.priorities[action.skill()?])
                && !m.objects.iter().any(|object| {
                    object
                        .person
                        .as_ref()
                        .is_some_and(|other| other.animal_order == Some(mark.id))
                }))
            .then_some((mark, Job { action, at }))
        })
        .filter_map(|(mark, job)| {let (trip,from)=tools::trip(m,p,routes,job.action)?;Some((mark,job,routes.find(m,from,job)?,trip))})
        .min_by_key(|(_, job, path,_)| (p.needs.priorities[job.action.skill().unwrap()], path.len()))
    else {
        return false;
    };
    p.assign(job);
    p.animal_order = Some(mark.id);
    trip.start(p,path);
    true
}

pub(super) fn refresh(m: &Map, p: &mut Person, routes: &Routes) {
    if !p.pickups.is_empty(){return;}
    let Some(id) = p.animal_order else { return };
    let Some((mark, at)) = animals::jobs(m).find(|(mark, _)| mark.id == id) else {
        p.cancel();
        return;
    };
    let job = Job {
        action: action(mark),
        at,
    };
    if p.job() == Some(job) {
        return;
    }
    let Some(path) = routes.find(m, p.position, job) else {
        p.cancel();
        p.delay = 0.5;
        return;
    };
    let issued = p.issued;
    p.assign(job);
    p.issued = issued;
    p.animal_order = Some(id);
    p.path = path;
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{inventory, settlement::Tool, town_fauna};

    #[test]
    fn hunter_tracks_the_designation_and_releases_cancelled_targets() {
        let mut map = Map::blank(32);
        let actor = Object::at("Villager", 0, 0, 0);
        let mut person = Person::new(&map, &actor, 0);
        map.colony.fauna.animals.push(town_fauna::new_animal(
            town_fauna::Kind::Deer,
            0,
            vec3(2.5, 0., 0.5),
            0.,
            0.,
        ));
        assert_eq!(animals::paint(&mut map, Tool::Hunt, [2, 0], [2, 0]), 1);
        let mut routes = Routes::default();
        routes.rebuild(&map, 0);
        assert!(plan(&map, &mut person, &routes, &HashSet::new()));
        let id = person.animal_order.unwrap();
        map.colony.fauna.animals[0].position.x = 3.5;
        refresh(&map, &mut person, &routes);
        assert_eq!(person.animal_order, Some(id));
        assert_eq!(person.job().unwrap().at, ivec2(3, 0));
        assert_eq!(animals::paint(&mut map, Tool::Cancel, [3, 0], [3, 0]), 1);
        refresh(&map, &mut person, &routes);
        assert!(person.job().is_none());
        assert_eq!(map.colony.fauna.animals.len(), 1);
        assert_eq!(animals::paint(&mut map, Tool::Hunt, [3, 0], [3, 0]), 1);
        assert!(plan(&map, &mut person, &routes, &HashSet::new()));
        let job = person.job().unwrap();
        super::super::finish(&mut map, &mut person, job);
        assert!(map.colony.fauna.animals.is_empty());
        assert!(designated::returning(&person));
        assert!(map.drops.is_empty());
        super::super::plan(&map, &mut person, &routes, &HashSet::new(), 0, &[]);
        let delivery = person.job().unwrap();
        assert_eq!(delivery.action, Haul);
        assert_eq!(delivery.at, ivec2(0, 0));
        let before = map.colony.stock[2];
        super::super::finish(&mut map, &mut person, delivery);
        assert_eq!(map.colony.stock[2], before + 7);
        assert_eq!(map.drops.len(), 3);
        assert!(!designated::returning(&person));
    }

    #[test]
    fn hunter_stores_whole_kill_before_second_mark_even_after_reload() {
        let mut map = Map::blank(32);
        map.plan.zones.push(crate::settlement::Zone {
            id: 1, name: "Store".into(), cells: [[-5,0],[-5,1],[-5,2],[-5,3]].into(),
            priority: 2, color: 0, allow: [true;5], allow_items: None,
            pasture: false, growing: None, hidden: false,
        });
        let mut p = Person::new(&map, &Object::at("Villager", 0, 0, 0), 0);
        p.needs.priorities[3] = 0;
        for x in [2, 5] {
            map.colony.fauna.animals.push(town_fauna::new_animal(
                town_fauna::Kind::Deer, 0, vec3(x as f32 + 0.5, 0., 0.5), 0., 0.,
            ));
            assert_eq!(animals::paint(&mut map, Tool::Hunt, [x, 0], [x, 0]), 1);
        }
        let mut routes = Routes::default();
        routes.rebuild(&map, 0);
        assert!(plan(&map, &mut p, &routes, &HashSet::new()));
        let hunt = p.job().unwrap();
        super::super::finish(&mut map, &mut p, hunt);
        p = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        let mut interrupted = p.clone();
        let mut ground = Map::blank(32);
        designated::drop_cargo(&mut ground, &mut interrupted);
        designated::drop_cargo(&mut ground, &mut interrupted);
        assert_eq!(ground.drops.len(), 4);
        for _ in 0..4 {
            super::super::plan(&map, &mut p, &routes, &HashSet::new(), 0, &[]);
            let job = p.job().unwrap();
            assert_eq!(job.action, UnloadStockpile);
            assert!(map.plan.zone_at(job.at.to_array()).is_some());
            if let Some(step) = p.path.back() { p.position = step.dest; }
            super::super::finish(&mut map, &mut p, job);
        }
        for (item, qty) in [(inventory::MEAT,7),(inventory::HIDE,1),(inventory::FAT,1),(inventory::BONE,3)] {
            assert_eq!(map.drops.iter().filter(|d| d.loot.item == item).map(|d| d.loot.qty).sum::<u16>(), qty);
        }
        assert!(!designated::returning(&p));
        super::super::plan(&map, &mut p, &routes, &HashSet::new(), 0, &[]);
        assert_eq!(p.job().unwrap().action, HuntMarked);
    }

    #[test]
    fn rest_override_suppresses_daytime_orders() {
        let map = Map::blank(32);
        let actor = Object::at("Villager", 0, 0, 0);
        let mut person = Person::new(&map, &actor, 0);
        let hour = (map.colony.minutes / 60.) as usize;
        person.cycle_hour(hour);
        person.cycle_hour(hour);
        assert_eq!(person.routine(hour), 2);
        assert_eq!(
            needs::schedule(&map, &person, &HashSet::new())
                .last()
                .unwrap()
                .action,
            Rest
        );
        let data = serde_json::to_string(&person).unwrap();
        assert_eq!(
            serde_json::from_str::<Person>(&data).unwrap().routine(hour),
            2
        );
    }
}
