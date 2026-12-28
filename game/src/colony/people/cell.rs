//! The prison boundary is derived from finished walls and bars, not a saved rectangle.
//! Cells retain the bed's local tile coordinates on rotated and stacked floors.
use super::*;

const SIDES: [IVec2; 4] = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X];

pub(super) fn tile_at(m: &Map, bed: &Object, world: Vec3) -> IVec2 {
    let frame = m.frame(bed);
    tile(frame.rotation.inverse() * (world - frame.translation))
}

pub(crate) fn tiles(m: &Map, bed: &Object) -> HashSet<IVec2> {
    let mut walls = HashSet::new();
    let mut solid = HashSet::new();
    let mut floor = HashSet::new();
    let frame = m.frame(bed);
    let mut edge = |at: IVec2, other: IVec2| {
        walls.insert((at, other));
        walls.insert((other, at));
    };
    for o in &m.objects {
        if o.level != bed.level || o.mine_floor != bed.mine_floor || o.build_step.is_some() {
            continue;
        }
        if o.group != bed.group && (o.diagonal || frame.rotation != Quat::IDENTITY) {
            continue;
        }
        if crate::town::home(o) {
            for at in o.tiles() {
                floor.insert(at);
                // Rounded or chamfered corners replace both ordinary wall faces.
                for side in 0..4 {
                    if matches!(o.corner_at(at, side), 1 | 2) {
                        edge(at, at + SIDES[side]);
                        edge(at, at + SIDES[(side + 1) % 4]);
                    }
                }
            }
            // The same renderer callback owns both faces of a shared wall.
            // Only a permanent open passage joins cells. A door seals its edge
            // for inmates even while a warden is walking through it.
            crate::town_buildings::barriers(m, o, |at, side, fixture, kind| {
                if !matches!(kind, "Opening" | "Gap") && fixture.is_none_or(|f| f.build_step.is_none()) {
                    edge(at, at + SIDES[side]);
                }
            });
        } else if o.kind == "Wall" && o.group == 0 {
            edge(o.pos(), o.pos() + SIDES[o.yaw.rem_euclid(4) as usize]);
        } else if matches!(o.kind.as_str(), "Prison Bars" | "Palisade" | "Fence Gate" | "Gate") {
            solid.extend(o.tiles());
        }
    }
    let start = bed.pos();
    let indoors = floor.contains(&start);
    if !indoors && (bed.level != 0 || bed.mine_floor.is_some() || solid.is_empty() && walls.is_empty()) {
        return HashSet::new();
    }
    // Stop at the outermost obstacle when the player tries to designate
    // an unprotected outdoor bed in an otherwise populated world.
    let mut low = start;
    let mut high = start;
    if !indoors {
        for &at in solid.iter().chain(walls.iter().map(|(at, _)| at)) {
            low = low.min(at);
            high = high.max(at);
        }
    }
    let mut seen = HashSet::from([start]);
    let mut frontier = VecDeque::from([start]);
    while let Some(at) = frontier.pop_front() {
        for side in SIDES {
            let next = at + side;
            if walls.contains(&(at, next)) || solid.contains(&next) || seen.contains(&next) {
                continue;
            }
            // Reaching open land through a breach invalidates the cell.
            // An adjacent house's exterior cannot turn a yard into a prison.
            if floor.contains(&next) != indoors || !m.inside(next)
                || !indoors && (next.cmplt(low).any() || next.cmpgt(high).any())
            {
                return HashSet::new();
            }
            seen.insert(next);
            frontier.push_back(next);
        }
    }
    seen
}

pub(super) fn route(
    m: &Map,
    r: &Routes,
    start: Vec3,
    tiles: &HashSet<IVec2>,
    at: IVec2,
) -> Option<VecDeque<nav::Step>> {
    r.prison_path(m, start, tiles, at)
}

/// Headless custody runs use the same closed room, auto door and bed as gameplay.
pub(super) fn demo(m: &mut Map) -> usize {
    let mut room = Object::at("Room", 8, 8, 2);
    room.w = 5;
    room.d = 5;
    room.group = m.next_id();
    m.objects.retain(|o| !o.overlaps(&room) || o.person.is_some());
    let mut bed = Object::at("Bed", 9, 9, 0);
    bed.group = room.group;
    bed.prison_bed = true;
    m.objects.push(room);
    m.objects.push(bed);
    m.objects.len() - 1
}
