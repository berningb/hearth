//! Keep a walkable aisle in every Watch room. Native relocation carries the
//! original object, including storage contents and ownership.
use super::*;

pub(in crate::town_colony) fn role(m: &Map, room: &Object) -> &'static str {
    let owner = m
        .objects
        .iter()
        .find(|o| o.kind == "Room" && o.group == room.group && o.level == 0)
        .unwrap_or(room);
    let index = m
        .objects
        .iter()
        .filter(|o| o.kind == "Room" && o.level == 0)
        .position(|o| o.group == owner.group)
        .unwrap_or(0);
    purpose(index, owner)
}

fn purpose(index: usize, room: &Object) -> &'static str {
    if room.room_goal.as_deref() == Some("Chapel") {
        return "Chapel";
    }
    match index {
        0 => "Barracks",
        1 => "Kitchen",
        2 => "Workshop",
        3 => "Storeroom",
        4 => "Clinic",
        _ => "Private home",
    }
}

fn ranked(m: &Map) -> impl Iterator<Item = (&Object, &'static str)> {
    m.objects
        .iter()
        .filter(|o| o.kind == "Room" && o.level == 0)
        .enumerate()
        .map(|(i, o)| (o, purpose(i, o)))
}
pub(in crate::town_colony) fn homes(m: &Map) -> impl Iterator<Item = &Object> {
    ranked(m).filter_map(|(o, name)| (name == "Private home").then_some(o))
}
pub(super) fn barracks(m: &Map) -> Option<&Object> {
    ranked(m).find_map(|(o, name)| (name == "Barracks").then_some(o))
}

/// Floors above the role's ground room count only when a fitted connector links
/// them to the ground storey. Stair landings may be offset from the room body.
fn reachable_floors(m: &Map, group: u64) -> HashSet<i32> {
    crate::town_rooms::accessible_storeys(m, group)
}
pub(super) fn bunks(m: &Map) -> usize {
    let Some(hall) = barracks(m) else { return 0 };
    let floors = reachable_floors(m, hall.group);
    m.objects
        .iter()
        .filter(|o| {
            o.kind == "Bed"
                && !o.medical
                && o.group == hall.group
                && floors.contains(&o.level)
                && m.objects.iter().any(|r| {
                    r.kind == "Room"
                        && r.group == hall.group
                        && r.level == o.level
                        && o.tiles().all(|p| r.contains(p))
                })
        })
        .count()
}
pub(super) fn sleeping_rooms<'a>(m: &'a Map, base: &Object) -> Vec<&'a Object> {
    let floors = reachable_floors(m, base.group);
    m.objects
        .iter()
        .filter(|o| o.kind == "Room" && o.group == base.group && floors.contains(&o.level))
        .collect()
}

fn room_id(m: &Map, name: &str) -> Option<u64> {
    ranked(m)
        .find(|(_, role)| *role == name)
        .map(|(o, _)| o.group)
}

fn side_cells(room: &Object, opposite: bool) -> impl Iterator<Item = IVec2> {
    let edge = room.w - 1;
    let offsets = if opposite { [edge, 0] } else { [0, edge] };
    let depth = room.d;
    let at = room.pos();
    offsets
        .into_iter()
        .flat_map(move |x| (0..depth).map(move |z| at + ivec2(x, z)))
}

pub(in crate::town_colony) fn stove_site(m: &Map) -> Option<Object> {
    let id = room_id(m, "Kitchen")?;
    let floors = sleeping_rooms(
        m,
        m.objects
            .iter()
            .find(|o| o.kind == "Room" && o.group == id && o.level == 0)?,
    );
    floors
        .into_iter()
        .filter(|room| {
            !m.objects.iter().any(|o| {
                o.group == id
                    && o.level == room.level
                    && matches!(o.kind.as_str(), "Stove" | "Fireplace")
            })
        })
        .find_map(|room| {
            side_cells(room, true).find_map(|at| {
                let mut stove = Object::at("Stove", at.x, at.y, 0);
                stove.group = id;
                stove.level = room.level;
                let clear = m.allowed(&stove)
                    && !m.objects.iter().any(|o| {
                        o.group == id
                            && o.level == room.level
                            && o.kind != "Room"
                            && !matches!(o.kind.as_str(), "Wall" | "Floor" | "Door")
                            && o.overlaps(&stove)
                            || o.relocate_to == Some(at.to_array())
                    });
                clear.then_some(stove)
            })
        })
}

pub(super) fn chapel(m: &Map) -> Option<&Object> {
    m.objects.iter().find(|o| {
        o.kind == "Room"
            && o.level == 0
            && o.mine_floor.is_none()
            && o.room_goal.as_deref() == Some("Chapel")
            && o.build_step.is_none()
            && o.w >= 5
            && o.d >= 4
    })
}

// Measure rows from the altar wall, leaving the doorway and a central aisle free.
fn chapel_slots(m: &Map, room: &Object, kind: &str) -> Vec<Object> {
    let mut sites = Vec::new();
    let mid = room.w / 2;
    let rows = if room.d >= 6 { 2 } else { 1 };
    let offsets: &[(i32, i32)] = match kind {
        "Altar" => &[(mid - 1, 0)],
        "Lamp" => &[(0, 0), (room.w - 1, 0)],
        "Bench" => &[(mid - 2, 2), (mid + 1, 2), (mid - 2, 4), (mid + 1, 4)][..rows * 2],
        _ => return sites,
    };
    let existing = m
        .objects
        .iter()
        .filter(|o| {
            o.level == 0
                && o.group == room.group
                && (o.kind == kind
                    || kind == "Lamp" && matches!(o.kind.as_str(), "Lantern" | "Candle" | "Torch"))
        })
        .count();
    if existing >= offsets.len() {
        return sites;
    }
    for &(dx, row) in offsets {
        let dz = if room.yaw == 2 { room.d - 1 - row } else { row };
        let yaw = if kind == "Bench" {
            (room.yaw + 2) % 4
        } else {
            room.yaw
        };
        let mut site = Object::at(kind, room.x + dx, room.z + dz, yaw);
        site.group = room.group;
        if site
            .tiles()
            .all(|at| room.contains(at) && !crate::construction::access_opening(m, room, at, 0))
            && !m.objects.iter().any(|o| {
                o.level == 0
                    && !matches!(o.kind.as_str(), "Room" | "Wall" | "Floor")
                    && o.overlaps(&site)
                    || o.relocate_to
                        .is_some_and(|a| site.contains(IVec2::from_array(a)))
            })
            && !m.plan.blueprints.iter().any(|b| b.overlaps(&site))
            && m.allowed(&site)
        {
            sites.push(site);
        }
    }
    sites
}

pub(super) fn chapel_site(m: &Map, kind: &str) -> Option<Object> {
    let room = chapel(m)?;
    if kind == "Bench" {
        // Let the normal hauling job finish before buying more seating.
        if m.objects
            .iter()
            .any(|o| o.kind == kind && o.relocate_to.is_some())
        {
            return None;
        }
        let benches = m
            .objects
            .iter()
            .filter(|o| o.kind == kind && o.level == 0 && o.group == room.group)
            .count();
        let pop = m
            .objects
            .iter()
            .filter(|o| o.kind == "Villager" && !o.dead() && !o.undead())
            .count();
        if benches >= pop.div_ceil(3).clamp(2, 4) {
            return None;
        }
    }
    // The move planner runs before setup and rechecks routes. An unreachable
    // outdoor bench must not prevent the chapel from getting seats.
    chapel_slots(m, room, kind).into_iter().next()
}

pub(in crate::town_colony) fn plan(m: &mut Map) {
    let mut checks = nav::RelocationChecks::default();
    // Keep one autonomous furnishing move in flight so every open room retains
    // a route and multiple workers don't choose the same destination.
    if m.objects.iter().any(|o| o.relocate_to.is_some()) {
        return;
    }
    if let Some(room) = chapel(m)
        && m.objects.iter().any(|o| o.kind == "Bench" && o.group == 0)
    {
        let sites = chapel_slots(m, room, "Bench");
        let id = room.group;
        for index in 0..m.objects.len() {
            let source = &m.objects[index];
            if source.kind != "Bench"
                || source.group != 0
                || source.level != 0
                || source.half != [false, false]
                || source.w != 2
                || m.objects
                    .iter()
                    .filter_map(|o| o.person.as_ref())
                    .any(|p| p.job().is_some_and(|j| source.contains(j.at)))
            {
                continue;
            }
            for site in &sites {
                if relocation::destination_object_on_floor(m, index, site.pos(), 0)
                    .is_some_and(|o| o.group == id)
                    && relocation::designate_checked(m, index, site.pos(), 0, &mut checks).is_ok()
                {
                    return;
                }
            }
        }
    }
    for (purpose, furniture) in [
        ("Kitchen", &["Grain Grinder"][..]),
        ("Workshop", &["Table"][..]),
        ("Workshop", &["Crafting Bench"][..]),
        ("Storeroom", &["Chest"][..]),
        ("Clinic", &["Hospital bed"][..]),
    ] {
        let Some(id) = room_id(m, purpose) else {
            continue;
        };
        if !matches!(purpose, "Storeroom" | "Clinic")
            && m.objects
                .iter()
                .any(|o| o.group == id && furniture.contains(&o.kind.as_str()))
        {
            continue;
        }
        let Some(room) = m
            .objects
            .iter()
            .find(|o| o.kind == "Room" && o.group == id && o.level == 0)
        else {
            continue;
        };
        let Some((index, source)) = m.objects.iter().enumerate().find_map(|(i, o)| {
            (o.group == 0
                && o.work_order.is_none()
                && furniture.contains(&o.kind.as_str())
                && !m.objects.iter().any(|p| {
                    p.person.as_ref().is_some_and(|p| {
                        p.bed == Some(i)
                            || p.cooking_at() == Some(i)
                            || p.issued && p.job().is_some_and(|j| o.contains(j.at))
                    })
                }))
            .then(|| (i, o.clone()))
        }) else {
            continue;
        };
        let floors: Vec<_> = sleeping_rooms(m, room).into_iter().cloned().collect();
        let mut targets = Vec::new();
        for floor in floors {
            let aisle = floor.x + floor.w / 2;
            for at in side_cells(&floor, false) {
                let width = source.w + i32::from(source.half[0]);
                if !(at.x..at.x + width).contains(&aisle)
                    && relocation::destination_object_on_floor(m, index, at, floor.level)
                        .is_some_and(|o| o.group == id && o.level == floor.level)
                {
                    targets.push((at, floor.level));
                }
            }
        }
        for (at, level) in targets {
            if relocation::designate_checked(m, index, at, level, &mut checks).is_ok() {
                return;
            }
        }
    }
}

pub(super) fn assign(m: &Map, p: &mut Person, r: &Routes, _taken: &HashSet<IVec2>) -> bool {
    m.objects.iter().any(|o| o.relocate_to.is_some()) && relocation::plan(m, p, r)
}

#[test]
fn watch_pews_need_a_chapel_and_keep_the_aisle_open() {
    for yaw in [0, 2] {
        let mut m = Map::blank(32);
        assert!(campsite(&m, "Bench").is_none());
        let mut room = Object::at("Room", -2, -3, yaw);
        room.w = 5;
        room.d = 6;
        room.group = 1;
        room.room_goal = Some("Chapel".into());
        m.objects.push(room.clone());
        assert_eq!(homes(&m).count(), 0);
        for kind in ["Altar", "Lamp", "Lamp", "Bench", "Bench"] {
            let site = campsite(&m, kind).unwrap();
            assert_eq!(site.group, room.group);
            assert!(site.tiles().all(|at| room.contains(at)));
            if kind == "Bench" {
                assert!(!site.tiles().any(|at| at.x == 0));
                assert_eq!(site.yaw, (yaw + 2) % 4);
            }
            assert!(m.place(site).is_some());
        }
        assert!(campsite(&m, "Bench").is_none());
        assert!(campsite(&m, "Altar").is_none());
        assert!(chapel_site(&m, "Lamp").is_none());
        m.objects.push(Object::at("Bench", 7, 7, 0));
        plan(&mut m);
        let at = IVec2::from_array(m.objects.last().unwrap().relocate_to.unwrap());
        assert!(room.contains(at));
        assert!(at.x == -2 || at.x == 1);
    }
}
