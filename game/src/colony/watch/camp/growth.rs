use super::*;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(in crate::town_colony) enum Step {
    Pave,
    Stone,
}
use Step::*;
impl Step {
    pub(super) fn label(self) -> &'static str {
        match self {
            Pave => "Laying path",
            Stone => "Collecting stone",
        }
    }
    pub(super) fn goal(self) -> &'static str {
        match self {
            Pave => "Connect homes to camp",
            Stone => "Replenish stone for tools",
        }
    }
    pub(super) fn seconds(self) -> f32 {
        match self {
            Pave => 2.,
            Stone => 4.,
        }
    }
    pub(super) fn item(self) -> Option<usize> {
        match self {
            Pave => Some(PLANK),
            Stone => Some(ROCK),
        }
    }
}
pub(super) fn inside_bed(m: &Map, moving: bool) -> Option<Object> {
    bed_slot(m, moving, |_| true)
}

pub(super) fn bed_slot(m: &Map, moving: bool, mut accepts: impl FnMut(&Object) -> bool) -> Option<Object> {
    let hall = rooms::barracks(m)?;
    let homes = rooms::homes(m).count();
    let bunks = rooms::bunks(m);
    let floors = rooms::sleeping_rooms(m, &hall).len().max(1);
    let limit = ((hall.w as usize - 1) * floors)
        .saturating_sub(homes.div_ceil(2))
        .max(1);
    let mut openings = Vec::new();
    let mut landings = Vec::new();
    let mut reservations = HashSet::new();
    for o in &m.objects {
        if let Some(at) = o.relocate_to {
            reservations.insert((o.relocate_level.unwrap_or(0), IVec2::from_array(at)));
        }
        if o.access_top.is_some() { openings.push(o); }
        if crate::construction::access_piece(o)
            && let Some(link) = crate::construction::access(m, o)
        {
            landings.push((link.upper, tile(link.head)));
        }
    }
    for base in rooms::homes(m).chain([hall]) {
        let shared = base.group == hall.group;
        if shared && bunks >= limit {
            continue;
        }
        for room in rooms::sleeping_rooms(m, base) {
            if !shared
                && !moving
                && m.objects
                    .iter()
                    .any(|o| o.kind == "Bed" && o.group == base.group && o.level == room.level)
            {
                continue;
            }
            for dx in 0..room.w {
                if dx == room.w / 2 {
                    continue;
                }
                let mut bed = Object::at("Bed", room.x + dx, room.z + i32::from(room.yaw == 2), 0);
                bed.group = room.group;
                bed.level = room.level;
                if !reservations.contains(&(bed.level, bed.pos()))
                    && bed.tiles().all(|p| {
                        room.contains(p)
                            && !crate::construction::opening_in(m, room, p, room.level, openings.iter().copied())
                    })
                    && !landings.iter().any(|&(level, at)| level == bed.level && bed.contains(at))
                    && !m.objects.iter().any(|o| {
                        o.level == bed.level
                            && o.group == bed.group
                            && !matches!(o.kind.as_str(), "Room" | "Floor" | "Wall")
                            && o.overlaps(&bed)
                    })
                    && m.allowed(&bed)
                    && accepts(&bed)
                {
                    return Some(bed);
                }
            }
        }
    }
    None
}
pub(super) fn furnish(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>) -> bool {
    if pile(m, PLANK) < 6 {
        return false;
    }
    ["Bench", "Altar", "Chest", "Crafting Bench", "Lamp"]
        .into_iter()
        .any(|kind| setup(m, p, r, taken, kind))
}
pub(super) fn assign(
    m: &Map,
    p: &mut Person,
    r: &Routes,
    taken: &HashSet<IVec2>,
    pop: u32,
) -> bool {
    for (id, target) in [(ROCK, pop + 4), (LEAF, 12 + pop * 2), (STICK, 6 + pop * 2)] {
        if pile(m, id) >= target || busy(m, Gather(id)) || busy(m, Deposit(id)) {
            continue;
        }
        if gather(m, p, r, taken, id) {
            return true;
        }
        if id == ROCK && Improve(Stone).permitted(p) && !busy(m, Improve(Stone)) {
            let spots: HashSet<_> = m
                .objects
                .iter()
                .filter(|o| {
                    o.kind == "Rock"
                        && o.group == 0
                        && !taken.contains(&o.pos())
                        && m.water_depth(o.pos()) == 0
                })
                .map(Object::pos)
                .collect();
            // Search all reachable faces together. Five nearer sealed rocks must
            // not prevent the settlement from replacing its last farming tool.
            if let Some((at, path)) = r.nearest_work(m, p.position, &spots) {
                p.assign(Job { at, action: Camp(Improve(Stone)) });
                p.path = path;
                return true;
            }
        }
    }
    if Improve(Pave).permitted(p) && pile(m, PLANK) > 4 && !busy(m, Improve(Pave)) {
        for room in m
            .objects
            .iter()
            .filter(|o| o.kind == "Room" && o.level == 0)
        {
            let mut at = room.pos() + ivec2(room.w / 2, if room.yaw == 2 { -1 } else { room.d });
            // The street meets at the origin. Include the junction itself.
            loop {
                if m.inside(at)
                    && m.water_depth(at) == 0
                    && matches!(m.tile(at.x, at.y).kind.as_str(), "" | "Grass")
                    && !taken.contains(&at)
                    && !m
                        .objects
                        .iter()
                        .any(|o| o.level == 0 && o.person.is_none() && o.contains(at))
                    && order(
                        m,
                        p,
                        r,
                        Job {
                            at,
                            action: Camp(Improve(Pave)),
                        },
                    )
                {
                    return true;
                }
                if at == IVec2::ZERO {
                    break;
                }
                if at.x != 0 {
                    at.x -= at.x.signum();
                } else {
                    at.y -= at.y.signum();
                }
            }
        }
    }
    let rocks = pile(m, ROCK);
    if pile(m, STICK) > 3 && pile(m, LEAF) > 6 {
        for id in [AXE, HAMMER, HOE, SPEAR, KNIFE, SAW, SICKLE] {
            let n = pile(m, id)
                + u32::from(held(p, id))
                + m.objects
                    .iter()
                    .filter_map(beds::eligible)
                    .filter(|q| held(q, id))
                    .count() as u32;
            let essential = matches!(id, HAMMER | HOE | SICKLE);
            let missing_essential = essential && n == 0;
            let enough_rock_for_reserve = rocks > 4 || missing_essential && rocks > 0;
            if n < 1 + pop.div_ceil(5)
                && enough_rock_for_reserve
                && make(m, p, r, taken, id)
            {
                return true;
            }
        }
    }
    false
}
pub(super) fn finish(m: &mut Map, p: &mut Person, at: IVec2, s: Step) {
    if (tile(p.position) - at).length_squared() > 1 {
        return;
    }
    match s {
        Pave => {
            if pile(m, PLANK) > 0
                && matches!(m.tile(at.x, at.y).kind.as_str(), "" | "Grass")
                && m.water_depth(at) == 0
                && !m
                    .objects
                    .iter()
                    .any(|o| o.level == 0 && o.person.is_none() && o.contains(at))
            {
                spend(m, PLANK, 1);
                m.cell(at).kind = "Path".into();
            }
        }
        Stone => {}
    }
}
