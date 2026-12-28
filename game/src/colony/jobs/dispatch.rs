//! A new settlement order gets one immediate assignment pass using the live routes.
//! The normal planner owns any remainder, including work waiting on resources.
use super::*;

#[derive(Clone, PartialEq)]
pub(crate) enum Request {
    Build(Vec<IVec2>),
    Station(IVec2),
    Marks(Vec<IVec2>),
    Move(IVec2),
    Animals,
    Fish,
}

pub(super) fn start(
    m: &mut Map,
    routes: &Routes,
    taken: &mut HashSet<IVec2>,
    people: &[usize],
    occupied: Option<usize>,
    fish: &[fishing::Target],
    requests: Vec<Request>,
) {
    let mut assigned = HashSet::new();
    for request in requests.into_iter().rev() {
        // Increasing an order must not restart a worker already at the station.
        if let Request::Station(at) = &request
            && people.iter().any(|&i| {
                m.objects[i]
                    .person
                    .as_ref()
                    .and_then(|p| p.cooking_at())
                    .and_then(|index| m.objects.get(index))
                    .is_some_and(|o| o.pos() == *at)
            })
        {
            continue;
        }
        let at = match &request {
            Request::Build(cells) | Request::Marks(cells) => cells.first().copied(),
            Request::Station(at) | Request::Move(at) => Some(*at),
            _ => None,
        };
        let mut workers: Vec<_> = people
            .iter()
            .copied()
            .filter_map(|i| {
                let o = &m.objects[i];
                let p = o.person.as_deref()?;
                if Some(i) == occupied
                    || assigned.contains(&i)
                    || o.dead()
                    || o.undead()
                    || p.controlled
                    || p.drafted
                    || p.stay
                    || p.issued
                    || p.treating
                    || p.defending
                    || p.care.carried
                    || p.care.resting
                    || p.holds_furniture()
                    || p.holds_stock()
                    || !p.harvest_load.is_empty()
                    || p.contestant.is_some()
                    || o.elevation != 0.
                    || matches!(
                        p.job().map(|j| j.action),
                        Some(Clinic(_) | Lead { attached: true, .. })
                    )
                {
                    return None;
                }
                let distance = at.map_or(0, |a| (tile(p.position) - a).length_squared());
                Some((p.job().is_some(), p.requested, distance, i))
            })
            .collect();
        workers.sort_unstable();
        let mut blocked = taken.clone();
        match &request {
            Request::Build(cells) => {
                let wanted: HashSet<_> = cells.iter().copied().collect();
                blocked.extend(
                    m.plan
                        .blueprints
                        .iter()
                        .map(Object::pos)
                        .filter(|at| !wanted.contains(at)),
                );
            }
            Request::Marks(cells) => {
                let wanted: HashSet<_> = cells.iter().copied().collect();
                blocked.extend(
                    m.plan
                        .orders
                        .iter()
                        .map(|o| IVec2::from_array(o.at))
                        .filter(|at| !wanted.contains(at)),
                );
            }
            _ => {}
        }
        for (_, _, _, i) in workers {
            let mut p = m.objects[i].person.take().unwrap();
            let started = match &request {
                Request::Build(_) => build_now::plan(m, &mut p, routes, &blocked),
                Request::Marks(_) => designated::requested_marks(m, &mut p, routes, &blocked),
                Request::Station(at) => cooking::requested(m, &mut p, routes, *at),
                Request::Move(at) => {
                    p.priorities()[3] != 0 && relocation::plan_at(m, &mut p, routes, Some(*at))
                }
                Request::Animals => animal_work::plan(m, &mut p, routes, &blocked),
                Request::Fish => {
                    !m.plan.fishing.is_empty()
                        && !fauna::mounted(m, i)
                        && !fauna::cart_seated(m, i)
                        && fishing::scheduled(m, &mut p, routes, fish)
                }
            };
            if started {
                p.requested = true;
                assigned.insert(i);
                if let Some(job) = p.job() {
                    blocked.insert(job.at);
                    taken.insert(job.at);
                }
            }
            m.objects[i].person = Some(p);
            if started && matches!(request, Request::Station(_) | Request::Move(_)) {
                break;
            }
        }
    }
}
