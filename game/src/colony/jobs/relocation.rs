use super::*;
use crate::town::home;

fn placed_prop(o: &Object) -> bool {
    let kind = o.kind.as_str();
    if !crate::town_land::PROPS.snapshot().contains(&kind)
        || home(o)
        || crate::town::fixture(kind)
        || crate::construction::access_piece(o)
        || crate::town_species::for_placement(kind).is_some()
        || crate::town_fauna::creature_kind(kind)
        || crate::settlement::is_crop(kind)
        || crate::town_harvest::fruit_plant(kind)
        || crate::town_harvest::tree(o)
        || o.wild_crop
        || o.zone_crop
        || matches!(
            kind,
            "Fence" | "Fence Gate" | "Palisade" | "Gate" | "Stakes" | "Wood"
        )
        || kind.starts_with("Studio ")
    {
        return false;
    }

    // Native and Workshop props share the placement catalog. Structural library
    // pieces have a model too, but cannot be removed from a building by hauling.
    let anchored = |category| {
        matches!(
            category,
            "Buildings"
                | "Rooms"
                | "Floors"
                | "Walls"
                | "Doors"
                | "Roofs"
                | "Supports"
                | "Defense"
                | "Scenes"
                | "Kits"
                | "People"
                | "Animals"
                | "Trees"
                | "Plants"
                | "Rocks"
                | "Water"
                | "Terrain"
                | "Timber"
        )
    };
    !anchored(crate::town_ui::categories::category(kind))
        && !crate::workshop::card_metadata(kind).is_some_and(|row| anchored(row[1].as_str()))
}

fn movable(m: &Map, o: &Object) -> bool {
    o.mine_floor.is_none()
        && o.elevation == 0.
        && o.build_step.is_none()
        && o.work_order.is_none()
        && m.frame(o) == Transform::IDENTITY
        && o.person.is_none()
        && placed_prop(o)
}

fn privy_front(m: &Map, target: &Object) -> Option<IVec2> {
    let directions = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X];
    let facing = directions[target.yaw.rem_euclid(4) as usize];
    let front = tile(target.center()) + facing;
    if !m.inside(front) || m.water_depth(front) > 0 || m.tile(front.x, front.y).kind == "Water" {
        return None;
    }
    let at = center(front);
    let ground = m.tile(front.x, front.y).height as f32 * 0.25;
    if !within_reach(m, vec3(at.x, ground, at.y), target.pos()) {
        return None;
    }
    let threshold = target.pos() * 2 + facing;
    let closed_edge = |o: &Object| {
        o.level == 0
            && o.mine_floor.is_none()
            && crate::town::fixture(&o.kind)
            && !matches!(o.kind.as_str(), "Opening" | "Gap")
            && m.frame(o) == Transform::IDENTITY
            && o.pos() * 2 + directions[o.yaw.rem_euclid(4) as usize] == threshold
    };
    if m.objects
        .iter()
        .chain(m.plan.blueprints.iter())
        .any(closed_edge)
    {
        return None;
    }
    Some(front)
}

fn cells(o: &Object) -> impl Iterator<Item = IVec2> + '_ {
    let last = o.last_cell();
    (o.x..=last.x).flat_map(move |x| (o.z..=last.y).map(move |z| ivec2(x, z)))
}

fn occupies(o: &Object, at: IVec2) -> bool {
    let last = o.last_cell();
    at.cmpge(o.pos()).all() && at.cmple(last).all()
}

fn at_destination(source: &Object, destination: IVec2, level: i32) -> Object {
    let mut target = source.clone();
    target.x = destination.x;
    target.z = destination.y;
    target.level = level;
    target.relocate_to = None;
    target.relocate_level = None;
    target
}

pub(super) fn destination_object_on_floor(
    m: &Map,
    index: usize,
    destination: IVec2,
    level: i32,
) -> Option<Object> {
    let source = m.objects.get(index)?;
    if !movable(m, source)
        || source.pos() == destination && source.level == level
        || !m.inside(destination)
    {
        return None;
    }
    let mut target = at_destination(source, destination, level);
    let room = m.objects.iter().find(|o| {
        home(o)
            && o.mine_floor.is_none()
            && o.level == level
            && o.build_step.is_none()
            && m.frame(o) == Transform::IDENTITY
            && cells(&target).all(|at| o.contains(at))
    });
    if level != 0 && room.is_none() {
        return None;
    }
    target.group = room.map_or(0, |o| o.group);
    if !m.allowed(&target) {
        return None;
    }
    let front = if target.kind == "Outhouse" {
        Some(privy_front(m, &target)?)
    } else {
        None
    };
    let height = m.tile(destination.x, destination.y).height;
    if cells(&target).any(|at| {
        !m.inside(at)
            || room.is_none() && (m.water_depth(at) > 0 || m.tile(at.x, at.y).height != height)
            || room.is_some_and(|room| crate::construction::access_opening(m, room, at, level))
    }) {
        return None;
    }
    if m.objects.iter().enumerate().any(|(i, o)| {
        if i == index || o.mine_floor.is_some() {
            return false;
        }
        if crate::construction::access_piece(o)
            && let Some(link) = crate::construction::access(m, o)
        {
            let frame = m.frame(o);
            if link.lower == level && occupies(&target, tile(frame.transform_point(link.foot)))
                || link.upper == level && occupies(&target, tile(frame.transform_point(link.head)))
            {
                return true;
            }
        }
        o.level == level
            && o.kind != "Villager"
            && !room.is_some_and(|b| std::ptr::eq(o, b))
            && (m.intersects(&target, o)
                || m.frame(o) == Transform::IDENTITY
                    && (cells(&target).any(|at| occupies(o, at))
                        || front
                            .is_some_and(|at| !crate::town::fixture(&o.kind) && occupies(o, at))))
    }) {
        return None;
    }
    if m.plan.blueprints.iter().any(|o| {
        o.level == level
            && o.mine_floor.is_none()
            && !matches!(o.kind.as_str(), "Floor" | "Wall" | "Ceiling")
            && (m.intersects(&target, o)
                || m.frame(o) == Transform::IDENTITY
                    && (cells(&target).any(|at| occupies(o, at))
                        || front
                            .is_some_and(|at| !crate::town::fixture(&o.kind) && occupies(o, at))))
    }) {
        return None;
    }
    if m.objects.iter().enumerate().any(|(i, o)| {
        i != index
            && o.relocate_level.unwrap_or(0) == level
            && o.relocate_to.is_some_and(|at| {
                // Reservations keep the source footprint, including half-cell placement.
                let pending = at_destination(o, IVec2::from_array(at), level);
                cells(&target).any(|cell| occupies(&pending, cell))
                    || front.is_some_and(|at| occupies(&pending, at))
                    || pending.kind == "Outhouse"
                        && privy_front(m, &pending).is_some_and(|at| occupies(&target, at))
            })
    }) {
        return None;
    }
    Some(target)
}

#[cfg(test)]
pub(crate) fn designate_relocate(
    map: &mut Map,
    object_index: usize,
    destination: IVec2,
) -> Result<String, String> {
    designate_relocate_on_floor(map, object_index, destination, 0)
}

pub(crate) fn designate_relocate_on_floor(
    map: &mut Map,
    object_index: usize,
    destination: IVec2,
    level: i32,
) -> Result<String, String> {
    designate_checked(map, object_index, destination, level, &mut nav::RelocationChecks::default())
}

// Discard checks after the first successful order or any other map mutation.
pub(super) fn designate_checked(
    map: &mut Map,
    object_index: usize,
    destination: IVec2,
    level: i32,
    checks: &mut nav::RelocationChecks,
) -> Result<String, String> {
    let source = map
        .objects
        .get(object_index)
        .ok_or("Select a prop to relocate")?;
    if !movable(map, source) {
        return Err("Choose a finished prop on an aligned floor".into());
    }
    if source.relocate_to.is_some() {
        return Err("This prop already has a relocation order".into());
    }
    if source.kind == "Outhouse" && privy::occupied(map, source.pos(), None) {
        return Err("Wait until the outhouse is free".into());
    }
    let target = destination_object_on_floor(map, object_index, destination, level)
        .ok_or("Choose a clear destination on this floor")?;
    if !checks.can_move(map, source, &target)
        || target.kind == "Outhouse"
            && delivery_path(
                map,
                checks.routes.get().expect("validated relocation routes"),
                source
                    .center()
                    .with_y(crate::town_land::placement_y(map, source)),
                &target,
            )
            .is_none()
    {
        return Err("Villagers need a clear path to the destination".into());
    }
    let source = &mut map.objects[object_index];
    source.relocate_to = Some(destination.to_array());
    source.relocate_level = (level != 0).then_some(level);
    map.colony.requests.push(Request::Move(source.pos()));
    Ok(format!("{} queued for relocation", source.kind))
}

pub(crate) fn relocation_target(map: &Map, index: usize) -> Option<IVec2> {
    map.objects.get(index)?.relocate_to.map(IVec2::from_array)
}

pub(crate) fn relocation_level(map: &Map, index: usize) -> Option<i32> {
    let source = map.objects.get(index)?;
    source
        .relocate_to
        .map(|_| source.relocate_level.unwrap_or(0))
}

pub(crate) fn relocation_destination(map: &Map, index: usize) -> Option<Object> {
    destination_object_on_floor(
        map,
        index,
        relocation_target(map, index)?,
        relocation_level(map, index)?,
    )
}

pub(crate) fn can_relocate(map: &Map, index: usize) -> bool {
    map.objects.get(index).is_some_and(|o| movable(map, o))
}

pub(super) fn task(o: &Object, picked_up: bool) -> Option<Job> {
    let source = o.pos();
    let destination = IVec2::from_array(o.relocate_to?);
    Some(Job {
        action: Relocate {
            source,
            source_level: o.level,
            destination,
            destination_level: o.relocate_level.unwrap_or(0),
            picked_up,
        },
        at: if picked_up { destination } else { source },
    })
}

fn object_index(m: &Map, action: Action) -> Option<usize> {
    let Relocate { picked_up, .. } = action else {
        return None;
    };
    m.objects
        .iter()
        .position(|o| task(o, picked_up).is_some_and(|j| j.action == action))
}

pub(crate) fn relocation_carriers(map: &Map) -> impl Iterator<Item = (usize, &Person)> {
    map.objects.iter().filter_map(|o| {
        let p = o.person.as_deref().filter(|_| !o.dead() && !o.undead())?;
        if p.stay || p.drafted || p.controlled {
            return None;
        }
        let job = p.job()?;
        let Relocate {
            picked_up: true, ..
        } = job.action
        else {
            return None;
        };
        Some((object_index(map, job.action)?, p))
    })
}

fn order(m: &Map, action: Action) -> Option<(usize, Object)> {
    let index = object_index(m, action)?;
    Some((index, relocation_destination(m, index)?))
}

pub(super) fn valid(m: &Map, j: Job) -> bool {
    order(m, j.action).is_some_and(|(i, _)| {
        !matches!(
            j.action,
            Relocate {
                picked_up: true,
                ..
            }
        ) || !source_in_use(m, i)
    })
}

pub(super) fn reserved_by_worker(m: &Map, object: &Object, actor: Option<usize>) -> bool {
    let pickup = task(object, false);
    let carry = task(object, true);
    m.objects.iter().enumerate().any(|(index, worker)| {
        actor != Some(index)
            && worker.person.as_ref().and_then(|p| p.job())
                .is_some_and(|job| Some(job) == pickup || Some(job) == carry)
            && !worker.dead()
    })
}

fn source_in_use(m: &Map, index: usize) -> bool {
    let o = &m.objects[index];
    (o.kind == "Outhouse" && privy::occupied(m, o.pos(), None))
        || m.objects.iter().any(|worker| {
            worker.person.as_ref().is_some_and(|p| p.bed == Some(index)) && !worker.dead()
        })
}

fn delivery_path(
    m: &Map,
    routes: &Routes,
    start: Vec3,
    target: &Object,
) -> Option<VecDeque<nav::Step>> {
    if target.kind != "Outhouse" {
        return routes.relocation_path(m, start, target);
    }
    let front = privy_front(m, target)?;
    if !routes.clear_spawn(front) {
        return None;
    }
    let at = center(front);
    let ground = m.tile(front.x, front.y).height as f32 * 0.25;
    routes.chase(m, start, vec3(at.x, ground, at.y))
}

pub(super) fn pickup_path(
    m: &Map,
    routes: &Routes,
    from: Vec3,
    index: usize,
    target: &Object,
) -> Option<VecDeque<nav::Step>> {
    if source_in_use(m, index) {
        return None;
    }
    let path = routes.relocation_path(m, from, m.objects.get(index)?)?;
    delivery_path(
        m,
        routes,
        path.back().map_or(from, |step| step.dest),
        target,
    )?;
    Some(path)
}

pub(super) fn plan(m: &Map, p: &mut Person, routes: &Routes) -> bool {
    p.allows(p.priorities()[3]) && plan_at(m, p, routes, None)
}

pub(super) fn plan_at(m: &Map, p: &mut Person, routes: &Routes, at: Option<IVec2>) -> bool {
    for (i, object) in m.objects.iter().enumerate() {
        if at.is_some_and(|at| object.pos() != at) { continue; }
        let Some(job) = task(object, false) else {
            continue;
        };
        // A reserved move cannot accept an automatic worker. Validate the
        // full footprint only after confirming the order is still available.
        if reserved_by_worker(m, object, None) {
            continue;
        }
        let Some(target) = relocation_destination(m, i) else {
            continue;
        };
        let Some(path) = pickup_path(m, routes, p.position, i, &target) else {
            continue;
        };
        p.assign(job);
        p.path = path;
        return true;
    }
    false
}

pub(super) fn refresh(m: &Map, p: &mut Person, routes: &Routes) {
    let Some(j) = p.job() else { return };
    let path = order(m, j.action).and_then(|(index, target)| {
        if matches!(
            j.action,
            Relocate {
                picked_up: true,
                ..
            }
        ) {
            delivery_path(m, routes, p.position, &target)
        } else {
            pickup_path(m, routes, p.position, index, &target)
        }
    });
    if let Some(path) = path {
        p.path = path;
    } else {
        p.cancel();
    }
}

pub(super) fn finish(m: &mut Map, p: &mut Person, routes: &Routes, j: Job) -> Option<String> {
    let issued = p.issued;
    p.cancel();
    let Relocate { picked_up, .. } = j.action else {
        return None;
    };
    let (index, target) = order(m, j.action)?;
    if source_in_use(m, index) {
        p.delay = 0.5;
        return None;
    }
    if !picked_up {
        let path = delivery_path(m, routes, p.position, &target)?;
        p.assign(task(&m.objects[index], true)?);
        p.issued = issued;
        p.path = path;
        return None;
    }
    if !delivery_path(m, routes, p.position, &target).is_some_and(|path| path.is_empty())
        || m.objects.iter().any(|o| {
            !o.dead()
                && o.person.as_ref().is_some_and(|other| {
                    (other.position.y - crate::town_land::placement_y(m, &target)).abs() < 0.5
                        && occupies(&target, tile(other.position))
                })
        })
    {
        p.delay = 0.5;
        return None;
    }
    let object = &mut m.objects[index];
    object.x = target.x;
    object.z = target.z;
    object.group = target.group;
    object.level = target.level;
    object.decor = false;
    object.relocate_to = None;
    object.relocate_level = None;
    p.skills[3] = (p.skills[3] + 1).min(20);
    Some(object.kind.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relocation_survives_interruption_and_save_then_moves_original() {
        let mut town = Town {
            map: Map::blank(20),
            ..default()
        };
        let mut chair = Object::at("Chair", -4, 0, 1);
        chair.color = 2;
        town.map.objects.push(chair.clone());
        let worker = Object::at("Villager", -7, 0, 0);
        town.map.objects.push(worker);
        let destination = ivec2(4, 0);
        assert!(designate_relocate(&mut town.map, 0, destination).is_ok());
        let mut edit = Edit::default();
        let mut routes = Routes::default();
        let mut reached_pickup = false;
        for _ in 0..200 {
            simulate(&mut town, &mut edit, &mut routes, 0.1);
            let p = town.map.objects[1].person.as_ref().unwrap();
            if p.job().is_some_and(|j| {
                matches!(
                    j.action,
                    Relocate {
                        picked_up: true,
                        ..
                    }
                )
            }) {
                assert!(tile(p.position).distance_squared(ivec2(-4, 0)) <= 1);
                reached_pickup = true;
                break;
            }
        }
        assert!(reached_pickup);
        assert_eq!(town.map.objects[0].pos(), chair.pos());
        assert_eq!(relocation_target(&town.map, 0), Some(destination));
        let saved = serde_json::to_string(&town.map).unwrap();
        town.map = serde_json::from_str(&saved).unwrap();
        town.revision += 1;
        for _ in 0..400 {
            simulate(&mut town, &mut edit, &mut routes, 0.1);
            if relocation_target(&town.map, 0).is_none() {
                break;
            }
        }
        chair.x = destination.x;
        chair.z = destination.y;
        assert_eq!(town.map.objects[0], chair);
        let worker = town.map.objects[1].person.as_ref().unwrap();
        assert!(tile(worker.position).distance_squared(destination) <= 1);
    }

    #[test]
    fn queued_upper_bed_preserves_ownership_and_uses_the_stairs_after_reload() {
        let mut map = Map::blank(24);
        map.place(Object::at("Inn", -3, -5, 0)).unwrap();
        map.objects.retain(|o| home(o) || o.kind == "Stairs");
        let group = map.objects[0].group;
        let upper_target = ivec2(0, -3);
        let outdoor = Object::at("Bed", 5, 2, 0);
        let index = map.objects.len();
        map.objects.push(outdoor);
        map.objects[index].bed_owner = Some(17);
        assert!(designate_relocate_on_floor(&mut map, index, upper_target, 1).is_ok());

        // A different bed may reserve exactly the same horizontal footprint downstairs.
        let other = map.objects.len();
        map.objects.push(Object::at("Bed", 7, 2, 0));
        assert!(designate_relocate(&mut map, other, upper_target).is_ok());
        let mut map: Map = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
        assert_eq!(relocation_level(&map, index), Some(1));
        assert_eq!(relocation_level(&map, other), Some(0));

        let start = Object::at("Villager", 5, 5, 0);
        let mut worker = Person::new(&map, &start, 0);
        let mut routes = Routes::default();
        routes.rebuild(&map, 1);
        let pickup = task(&map.objects[index], false).unwrap();
        let destination = relocation_destination(&map, index).unwrap();
        let path = pickup_path(&map, &routes, worker.position, index, &destination).unwrap();
        worker.position = path.back().map_or(worker.position, |step| step.dest);
        assert!(finish(&mut map, &mut worker, &routes, pickup).is_none());
        let carry = worker.job().unwrap();
        let landing = worker.path.back().unwrap().dest;
        assert!((landing.y - crate::town::LEVEL - 0.12).abs() < 0.01);

        let mut disconnected = map.clone();
        disconnected.objects.retain(|o| o.kind != "Stairs");
        let index_after_removal = index - 1;
        let disconnected_job = task(&disconnected.objects[index_after_removal], true).unwrap();
        let mut interrupted = worker.clone();
        interrupted.assign(disconnected_job);
        let mut blocked = Routes::default();
        blocked.rebuild(&disconnected, 2);
        refresh(&disconnected, &mut interrupted, &blocked);
        assert!(interrupted.job().is_none());
        assert_eq!(disconnected.objects[index_after_removal].pos(), ivec2(5, 2));

        worker.position = landing;
        assert_eq!(
            finish(&mut map, &mut worker, &routes, carry).as_deref(),
            Some("Bed")
        );
        let bed = &map.objects[index];
        assert_eq!(
            (bed.pos(), bed.level, bed.group, bed.bed_owner),
            (upper_target, 1, group, Some(17))
        );
        assert_eq!(bed.relocate_to, None);
        assert_eq!(bed.relocate_level, None);
        routes.rebuild(&map, 3);
        assert_eq!(
            routes.bed(&map, vec3(5.5, 0., 5.5), Some(17)).unwrap().0,
            index
        );
    }

    #[test]
    fn native_utility_and_decor_props_are_movable_without_a_separate_allowlist() {
        for kind in [
            "Outhouse",
            "Well",
            "Bird feeder",
            "Scarecrow",
            "Bar counter",
            "Training dummy",
            "Vase",
        ] {
            assert!(placed_prop(&Object::at(kind, 0, 0, 0)), "{kind}");
        }
        for kind in [
            "Cottage",
            "Keep",
            "Floor",
            "Door",
            "Stairs",
            "Bridge",
            "Palisade",
            "Villager",
            "Hare",
            "Pine",
            "Blueberry bush",
            "Rock",
            "Grain",
        ] {
            assert!(!placed_prop(&Object::at(kind, 0, 0, 0)), "{kind}");
        }
    }

    #[test]
    fn relocated_outhouse_keeps_a_usable_entrance_and_waits_for_occupants() {
        let mut map = Map::blank(20);
        let mut original = Object::at("Outhouse", -3, 0, 1);
        original.color = 2;
        map.objects.push(original.clone());
        let destination = ivec2(3, 0);
        let front = destination + IVec2::X;

        map.cell(front).kind = "Water".into();
        assert!(designate_relocate(&mut map, 0, destination).is_err());
        map.cell(front).kind = "Grass".into();
        map.cell(front).height = 4;
        assert!(designate_relocate(&mut map, 0, destination).is_err());
        map.cell(front).height = 0;
        map.objects.push(Object::at("Bench", front.x, front.y, 0));
        assert!(designate_relocate(&mut map, 0, destination).is_err());
        map.objects.pop();

        let mut visitor = Object::at("Villager", -2, 0, 0);
        let mut person = Person::new(&map, &visitor, 0);
        person.assign(Job {
            action: Privy,
            at: original.pos(),
        });
        visitor.person = Some(Box::new(person));
        map.objects.push(visitor);
        assert_eq!(
            designate_relocate(&mut map, 0, destination).unwrap_err(),
            "Wait until the outhouse is free"
        );
        map.objects.pop();

        let mut worker = Person::new(&map, &Object::at("Villager", -5, 0, 0), 0);
        designate_relocate(&mut map, 0, destination).unwrap();
        let mut routes = Routes::default();
        routes.rebuild(&map, 1);
        assert!(plan(&map, &mut worker, &routes));
        let pickup = worker.job().unwrap();
        worker.position = worker.path.back().unwrap().dest;
        assert!(finish(&mut map, &mut worker, &routes, pickup).is_none());
        let carry = worker.job().unwrap();
        worker.position = worker.path.back().unwrap().dest;
        assert_eq!(tile(worker.position), front);
        assert_eq!(
            finish(&mut map, &mut worker, &routes, carry).as_deref(),
            Some("Outhouse")
        );

        original.x = destination.x;
        assert_eq!(map.objects[0], original);
        routes.rebuild(&map, 2);
        let visit = routes
            .find(
                &map,
                vec3(0.5, 0., 0.5),
                Job {
                    action: Privy,
                    at: destination,
                },
            )
            .unwrap();
        assert_eq!(tile(visit.back().unwrap().dest), front);
        assert_eq!(privy::entrance(&map, ivec2(-3, 0)), None);
    }

    #[test]
    fn relocation_rejects_occupied_and_reserved_footprints() {
        let mut map = Map::blank(20);
        map.objects.push(Object::at("Bed", -4, 0, 0));
        map.objects.push(Object::at("Chair", 0, 0, 0));
        map.objects.push(Object::at("Table", 2, 1, 0));
        assert!(designate_relocate(&mut map, 0, ivec2(2, 0)).is_err());
        assert!(designate_relocate(&mut map, 0, ivec2(4, 0)).is_ok());
        assert!(designate_relocate(&mut map, 1, ivec2(4, 1)).is_err());
        map.objects.remove(1);
        assert_eq!(relocation_target(&map, 0), Some(ivec2(4, 0)));
    }
}
