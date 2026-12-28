//! Watch lots face the common or a cross street. Keep a lot through all
//! construction batches so freshly cleared ground cannot divert the builders.
use super::*;

pub(super) fn reserved(m: &Map, at: IVec2) -> bool {
    super::defenses::reserved(m, at) || m.colony
        .watch_lot
        .is_some_and(|[x, z, w, d]| (x..x + w).contains(&at.x) && (z - 1..=z + d).contains(&at.y))
}

// Width, depth, roof profile, roof material, wall and floor finishes.
// A long bunkhouse precedes the kitchen, workshop, stores and clinic.
fn design(index: usize) -> (i32, i32, usize, usize, usize, usize) {
    match index {
        0 => (7, 3, 5, 0, 0, 0),
        1 => (3, 4, 4, 2, 4, 3),
        2 => (5, 4, 5, 5, 5, 4),
        3 => (3, 4, 5, 6, 9, 2),
        4 => (5, 3, 4, 8, 8, 5),
        _ => [
            (3, 4, 5, 1, 4, 2),
            (5, 3, 4, 3, 3, 0),
            (3, 3, 4, 6, 1, 1),
            (5, 4, 5, 7, 0, 2),
        ][index % 4],
    }
}

// A distinct footprint also identifies a paid, unfinished chapel after reload.
// Never change the role of a cottage already occupied in an older settlement.
pub(super) fn needs_chapel(m: &Map) -> bool {
    let mut rooms = 0;
    for o in &m.objects {
        if o.kind == "Room" && o.level == 0 {
            if o.room_goal.as_deref() == Some("Chapel") {
                return false;
            }
            rooms += 1;
        }
    }
    rooms >= 5
}

fn choose(m: &Map) -> Option<[i32; 4]> {
    let (width, depth, ..) = design(
        m.objects
            .iter()
            .filter(|o| o.kind == "Room" && o.level == 0)
            .count(),
    );
    let mut blocked: HashSet<_> = super::defenses::lanes(m).collect();
    let mut lanes = HashSet::new();
    for o in &m.objects {
        if matches!(o.kind.as_str(), "Flowers" | "Grass") {
            continue;
        }
        for cell in o.tiles() {
            blocked.insert(cell);
            if o.kind == "Outhouse" {
                for dz in -3..=3 {
                    for dx in -3..=3 {
                        if dx * dx + dz * dz < 16 {
                            lanes.insert(cell + ivec2(dx, dz));
                        }
                    }
                }
            }
            if o.kind == "Room" {
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        lanes.insert(cell + ivec2(dx, dz));
                    }
                }
            }
        }
    }
    // Reserve the north-south path at x=0 and the fields east of it.
    // Prefer a smaller nearby cottage over a long commute into the forest.
    // Search the whole town for a chapel before falling back to cottages.
    let chapel_needed = needs_chapel(m);
    for chapel in [true, false] {
        if chapel && !chapel_needed {
            continue;
        }
        if !chapel && chapel_needed {
            let population = m.objects.iter().filter_map(beds::eligible).count();
            if camp::rooms::homes(m).count() >= population {
                return None;
            }
        }
        let normal = [(width, depth), (width.min(5), depth), (3, depth), (3, 3)];
        let sizes: &[(i32, i32)] = if chapel { &[(5, 6)] } else { &normal };
        for radius in (8..m.size / 2 + 8).step_by(8) {
            for &(w, d) in sizes {
                for row in 0..=radius / 5 {
                    for offset in 1..=radius - w + 1 {
                        for x in [offset, -offset - w + 1] {
                            if x + w > 8 {
                                continue;
                            }
                            for z in [-2 - d - row * 5, 4 + row * 5] {
                                if z > 0 && x > 0 {
                                    continue;
                                }
                                let door = ivec2(x + w / 2, if z < 0 { z + d } else { z - 1 });
                                if !m.inside(door) || blocked.contains(&door) {
                                    continue;
                                }
                                if (z - 1..=z + d).any(|j| {
                                    (x - 1..=x + w).any(|i| {
                                        let at = ivec2(i, j);
                                        !m.inside(at)
                                            || m.water_depth(at) > 0
                                            || ((x..x + w).contains(&i)
                                                && (z..z + d).contains(&j)
                                                && (blocked.contains(&at)
                                                    || lanes.contains(&at)
                                                    || m.plan.area_at(at.to_array()).is_some()
                                                    || crate::settlement::forbidden(
                                                        m,
                                                        at.to_array(),
                                                    )))
                                    })
                                }) {
                                    continue;
                                }
                                return Some([x, z, w, d]);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

pub(super) fn build(m: &mut Map) -> bool {
    let Some([x, z, w, d]) = m.colony.watch_lot.or_else(|| choose(m)) else {
        return false;
    };
    let mut sites = Vec::new();
    for j in z..z + d {
        for i in x..x + w {
            sites.push(Object::at("Floor", i, j, 0));
        }
    }
    for i in x..x + w {
        sites.push(Object::at("Wall", i, z, 2));
        sites.push(Object::at("Wall", i, z + d - 1, 0));
    }
    for j in z..z + d {
        sites.push(Object::at("Wall", x, j, 3));
        sites.push(Object::at("Wall", x + w - 1, j, 1));
    }
    // Finish the deck before enclosing it. A room has one finish per surface,
    // so keep the first paid choice across batches and save/reload.
    sites.retain(|site| crate::construction::needed(m, site));
    let Some(first) = sites.first() else {
        m.colony.watch_lot = None;
        return false;
    };
    let floors = first.kind == "Floor";
    let (rock, rock_cost) = crate::town_pack::book::masonry_cost(&first.kind).unwrap()[0];
    let (_, plank_cost) = crate::town_pack::book::construction_cost(&first.kind).unwrap()[0];
    sites.retain(|o| (o.kind == "Floor") == floors);
    let (_, _, _, _, wall, floor) = design(
        m.objects
            .iter()
            .filter(|o| o.kind == "Room" && o.level == 0)
            .count(),
    );
    let existing = m.objects.iter().find(|o| {
        o.level == 0
            && o.mine_floor.is_none()
            && o.kind == if floors { "Floor" } else { "Wall" }
            && (x..x + w).contains(&o.x)
            && (z..z + d).contains(&o.z)
    });
    let wood = m.colony.stock[0] / u32::from(plank_cost);
    let enough_rock = camp::pile(m, rock) >= sites.len() as u32 * u32::from(rock_cost);
    let prefer_stone = if floors { floor >= 3 } else { wall % 4 != 1 };
    let stone = existing.map_or(enough_rock && (prefer_stone || wood == 0), |o| {
        if floors {
            matches!(o.floor_finish, Some(3..=5))
        } else {
            o.finish % 4 == 2
        }
    });
    let limit = if stone {
        if !enough_rock {
            return false;
        }
        sites.len()
    } else {
        wood.min(3) as usize
    };
    if limit == 0 {
        return false;
    }
    for mut site in sites.into_iter().take(limit) {
        site.build_brush = true;
        if floors {
            site.floor_finish = Some(floor % 3 + if stone { 3 } else { 0 });
        } else {
            site.finish = wall / 4 * 4 + if stone { 2 } else { 1 };
        }
        if queue_blueprint(m, site).is_ok() && stone {
            // Reserve now so tool crafting cannot consume a later tile's stone.
            camp::spend(m, rock, rock_cost);
            m.plan
                .blueprints
                .last_mut()
                .unwrap()
                .build_paid
                .push((rock, rock_cost));
        }
    }
    let queued = !m.plan.blueprints.is_empty();
    m.colony.watch_lot = queued.then_some([x, z, w, d]);
    queued
}

// The last paid wall closes the room. Use the same door and window layout
// as native houses so navigation and the rendered entrance agree.
pub(in crate::town_colony) fn open_entry(m: &mut Map, at: IVec2) {
    let Some((index, room)) = m
        .objects
        .iter_mut()
        .filter(|o| o.kind == "Room" && o.level == 0)
        .enumerate()
        .find(|(_, o)| o.custom_room && o.contains(at))
    else {
        return;
    };
    let (_, _, roof, cover, ..) = design(index);
    if index >= 5 && (room.w, room.d) == (5, 6) {
        room.room_goal = Some("Chapel".into());
    }
    room.custom_room = false;
    room.yaw = if room.z < 0 { 0 } else { 2 };
    room.roof = roof;
    room.roof_finish = Some(cover);
    m.colony.watch_lot = None;
}

#[test]
fn watch_requires_paid_floors_and_walls() {
    use crate::inventory::ROCK;
    let mut m = Map::blank(24);
    m.colony.store = [0, 1];
    m.colony.watch_lot = Some([2, 2, 3, 3]);
    assert!(!build(&mut m));
    m.colony.stock[0] = 2;
    assert!(build(&mut m));
    assert_eq!(m.plan.blueprints.len(), 1);
    assert_eq!(m.plan.blueprints[0].floor_finish, Some(0));
    cancel_blueprint(&mut m, 0).unwrap();
    m.colony.stock[0] = 0;
    let at = vec3(-0.5, 0., 1.5);
    crate::town_harvest::product(&mut m, at, ROCK, 8, 0);
    assert!(!build(&mut m));
    crate::town_harvest::product(&mut m, at, ROCK, 1, 0);
    for (kind, count, price) in [("Floor", 9, 1), ("Wall", 12, 2)] {
        if kind == "Wall" {
            assert!(!build(&mut m));
            crate::town_harvest::product(&mut m, at, ROCK, 24, 0);
        }
        assert!(build(&mut m));
        assert_eq!(m.plan.blueprints.len(), count);
        assert_eq!(camp::pile(&m, ROCK), 0);
        for site in std::mem::take(&mut m.plan.blueprints) {
            assert_eq!(site.kind, kind);
            assert_eq!(site.build_paid, vec![(ROCK, price)]);
            m = crate::editor::building::assemble(&m, &site).unwrap();
        }
    }
    open_entry(&mut m, ivec2(2, 2));
    let room = m.objects.iter().find(|o| o.kind == "Room").unwrap();
    assert_eq!((room.floor_finish, room.finish), (Some(3), 2));
}
