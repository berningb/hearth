use super::*;
use crate::{
    inventory::DEER,
    town_fauna::{self, Kind},
    town_harvest::{self, Carcass},
};

// A small migrating herd enters from the wooded edge. Never restock a kill directly.
pub(in crate::town_colony) fn migrate(m: &mut Map, day: usize) {
    let local = m
        .colony
        .fauna
        .animals
        .iter()
        .filter(|a| {
            a.kind == Kind::Deer && !a.tamed && a.position.xz().length_squared() < 28. * 28.
        })
        .count();
    let count = if day == 0 {
        4
    } else {
        2.min(5usize.saturating_sub(local))
    };
    for k in 0..count {
        let at = ivec2(
            -11 - ((day + k * 3) % 6) as i32,
            ((day * 7 + k * 11) % 19) as i32 - 9,
        );
        if !m.inside(at) || m.water_depth(at) > 0 || m.objects.iter().any(|o| o.contains(at)) {
            continue;
        }
        let where_ = pos(m, at);
        m.colony
            .fauna
            .animals
            .push(town_fauna::new_animal(Kind::Deer, 0, where_, 0., 10.));
    }
}
fn safe_trip(m: &Map, at: IVec2) -> bool {
    (at - base(m)).length_squared() < 28 * 28
        && !(m.colony.bandits.alive > 0 && m.colony.bandits.anchor.is_some_and(|home| {
            (at - home).length_squared() <= 7 * 7
        }))
        && !m.colony.fauna.animals.iter().any(|a| {
            !a.tamed
                && matches!(a.kind, Kind::Bear | Kind::Wolf)
                && (tile(a.position) - at).length_squared() < 12 * 12
        })
}
fn carcasses(m: &Map) -> impl Iterator<Item = (Carcass, IVec2)> + '_ {
    (0..m.debris.len()).filter_map(|i| {
        let c = Carcass::Animal(i);
        let at = tile(m.debris[i].position());
        (c.loot(m)?.item == DEER && safe_trip(m, at)).then_some((c, at))
    })
}
fn prey(a: &town_fauna::Animal) -> bool {
    a.kind == Kind::Deer && !a.tamed && a.order.is_none()
}
pub(super) fn assign(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>) -> bool {
    if p.needs.priorities[2] == 0 {
        return false;
    }
    if !busy(m, Butcher)
        && let Some((_, at)) = carcasses(m)
            .filter(|(_, at)| !taken.contains(at))
            .min_by_key(|(_, at)| (*at - tile(p.position)).length_squared())
    {
        if !held(p, KNIFE) {
            return request(m, p, r, taken, KNIFE);
        }
        return Butcher.permitted(p) && tools::equip_tool(p, KNIFE)
            && order(
                m,
                p,
                r,
                Job {
                    action: Camp(Butcher),
                    at,
                },
            );
    }
    if busy(m, Stalk) || busy(m, Butcher) || carcasses(m).next().is_some() {
        return false;
    }
    // Stop automatic hide hunting once the larder holds two days of meat.
    // Explicit orders and butchering an existing carcass remain available.
    let residents = m.objects.iter().filter_map(beds::eligible).count() as u32;
    if m.colony.stock[2] >= 4 * residents.max(1) { return false; }
    if m.colony.stock[2] + bakery::portions(m)
        >= (residents + 1) * 2
        && (pile(m, HIDE) + pile(m, LEATHER) >= 6
            || p.equipment.gear & 6 == 6
                && m.objects
                    .iter()
                    .filter_map(beds::eligible)
                    .all(|q| q.equipment.gear & 6 == 6))
    {
        return false;
    }
    let Some(at) = m
        .colony
        .fauna
        .animals
        .iter()
        .filter(|a| prey(a))
        .map(|a| tile(a.position))
        .filter(|at| !taken.contains(at) && safe_trip(m, *at))
        .min_by_key(|at| (*at - tile(p.position)).length_squared())
    else {
        return false;
    };
    if !held(p, SPEAR) {
        return request(m, p, r, taken, SPEAR);
    }
    Stalk.permitted(p) && tools::equip_tool(p, SPEAR)
        && order(
            m,
            p,
            r,
            Job {
                action: Camp(Stalk),
                at,
            },
        )
}
pub(super) fn finish(m: &mut Map, p: &mut Person, at: IVec2, task: Task) {
    if (tile(p.position) - at).length_squared() > 1 {
        return;
    }
    if task == Stalk {
        if let Some(i) = m.colony.fauna.animals.iter().position(|a| {
            prey(a)
                && (tile(a.position) - at).length_squared() <= 1
                && a.position.xz().distance(p.position.xz()) <= 2.
        }) && p.equipment.work_use(SPEAR)
        {
            town_harvest::fallen_from(m, i, town_fauna::death::Cause::Hunted);
            p.skills[2] = (p.skills[2] + 1).min(20);
        }
    } else {
        let Some((c, _)) = carcasses(m).find(|(_, a)| *a == at) else {
            return;
        };
        let (meat, age, extras) = town_harvest::butcher_yield(DEER, c.loot(m).unwrap().wear);
        let mut f = crate::Fighter::new(0.);
        p.equipment.apply(&mut f);
        if !f.work_use(KNIFE) {
            return;
        }
        let mut ground_goods = Vec::new();
        for (id, n, wear) in
            std::iter::once((MEAT, meat, age)).chain(extras.iter().map(|&(k, n)| (k, n, 0)))
        {
            if f.store(id, n, None, wear).is_none() {
                ground_goods.push((id, n, wear));
            }
        }
        c.consume(m);
        p.equipment.sync(&f);
        for (id, n, wear) in ground_goods {
            town_harvest::product(m, p.position, id, n, wear);
        }
    }
}
