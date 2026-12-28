//! A gate closes the perimeter to roaming stock but admits assigned animals.
use crate::{settlement::Zone, town::Map};
use bevy::prelude::*;
use std::collections::{HashSet, VecDeque};

pub(crate) fn enclosed(m: &Map, zone: &Zone) -> bool {
    if !zone.pasture {
        return false;
    }
    let mut blocked = HashSet::new();
    let mut lo = IVec2::splat(i32::MAX);
    let mut hi = IVec2::splat(i32::MIN);
    for o in &m.objects {
        if o.level != 0
            || o.mine_floor.is_some()
            || o.decor
            || !matches!(
                o.kind.as_str(),
                "Gate" | "Fence Gate" | "Fence" | "Palisade" | "Wall"
            )
        {
            continue;
        }
        for x in o.x..o.x + o.w {
            for z in o.z..o.z + o.d {
                let p = ivec2(x, z);
                if o.contains(p) {
                    blocked.insert(p);
                    lo = lo.min(p);
                    hi = hi.max(p);
                }
            }
        }
    }
    let mut floor = zone
        .cells
        .iter()
        .map(|&p| IVec2::from_array(p))
        .filter(|p| !blocked.contains(p));
    let Some(start) = floor.next() else {
        return false;
    };
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(p) = queue.pop_front() {
        if !m.inside(p) || p.cmple(lo).any() || p.cmpge(hi).any() {
            return false;
        }
        for d in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            let n = p + d;
            if !blocked.contains(&n) && seen.insert(n) {
                queue.push_back(n);
            }
        }
    }
    floor.all(|p| seen.contains(&p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        settlement::{Tool, paint},
        town::Object,
        town_fauna::{self as fauna, Kind},
    };
    #[test]
    fn poultry_cross_gate_and_detect_breach() {
        let mut m = Map::blank(24);
        m.colony.minutes = 720.;
        m.colony.fauna.seeded = true;
        m.colony.fauna.animals.push(fauna::new_animal(
            Kind::Chicken,
            0,
            vec3(1.5, 0., -3.5),
            0.,
            0.,
        ));
        let (id, _) = paint(&mut m, Tool::Pasture, None, [0, 0], [2, 1]);
        for x in [-1, 3] {
            m.objects
                .extend((0..2).map(|z| Object::at("Fence", x, z, 1)));
        }
        for x in 0..3 {
            m.objects.push(Object::at("Palisade", x, 2, 0));
        }
        assert!(!enclosed(&m, &m.plan.zones[0]));
        m.objects.push(Object::at("Gate", 0, -1, 0));
        assert!(enclosed(&m, &m.plan.zones[0]));
        assert!(fauna::pasture::cycle_zone(&mut m, 0));
        fauna::tick(&mut m, 12.);
        let a = &m.colony.fauna.animals[0];
        assert_eq!(a.zone, id);
        assert!(
            m.plan.zones[0]
                .cells
                .contains(&fauna::cell(a.position).to_array())
        );
        m.objects.pop();
        fauna::tick(&mut m, 1.2);
        assert_eq!(m.colony.fauna.animals[0].zone_activity(), Some("Pen open"));
    }
}
