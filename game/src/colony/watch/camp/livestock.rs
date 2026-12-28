use super::*;
use crate::settlement::animals::{self, Mark, Order};
use crate::town_fauna::{Animal, Kind};

const BUFFER_TILES: f32 = 10.;
const GRAZE_RADIUS: i32 = 24;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(in crate::town_colony) enum Step {
    CollectFeed,
    Tame,
    Retreat,
}

impl Step {
    pub(in crate::town_colony) fn label(self) -> &'static str {
        match self {
            Self::CollectFeed => "Collecting animal feed",
            Self::Tame => "Taming wild deer",
            Self::Retreat => "Retreating from predator",
        }
    }

    pub(in crate::town_colony) fn goal(self) -> &'static str {
        match self {
            Self::CollectFeed | Self::Tame => "Establish a grazing herd",
            Self::Retreat => "Keep clear of dangerous wildlife",
        }
    }

    pub(in crate::town_colony) fn seconds(self) -> f32 {
        match self {
            Self::CollectFeed | Self::Retreat => 0.7,
            Self::Tame => 3.,
        }
    }

    pub(in crate::town_colony) fn item(self) -> Option<usize> {
        match self {
            Self::CollectFeed | Self::Tame => Some(GRAIN),
            Self::Retreat => None,
        }
    }
}

fn predators(m: &Map) -> impl Iterator<Item = Vec2> + '_ {
    m.colony
        .fauna
        .animals
        .iter()
        .filter(|a| a.kind.predator() && !a.tamed)
        .map(|a| a.position.xz())
}

fn clearance(m: &Map, at: Vec2) -> f32 {
    predators(m)
        .map(|predator| at.distance(predator))
        .fold(f32::INFINITY, f32::min)
}

pub(in crate::town_colony) fn retreat(m: &Map, p: &mut Person, r: &Routes) -> bool {
    let here = p.position.xz();
    let nearby: Vec<_> = predators(m)
        .filter(|at| at.distance_squared(here) < 20. * 20.)
        .collect();
    if nearby.is_empty() {
        return false;
    }
    let nearest = |point: Vec2| {
        nearby
            .iter()
            .map(|a| a.distance(point))
            .fold(f32::INFINITY, f32::min)
    };
    let distance = nearest(here);
    let fleeing = p
        .job()
        .is_some_and(|job| job.action == Camp(Livestock(Step::Retreat)));
    if fleeing
        && !p.path.is_empty()
        && nearest(p.path.front().unwrap().dest.xz()) >= distance - 0.25
    {
        return true;
    }
    let approaching = p.path.front().is_some_and(|step| {
        let distance_ahead = nearest(step.dest.xz());
        distance_ahead < BUFFER_TILES && distance_ahead < distance
    });
    if distance >= 6. && !approaching {
        return false;
    }
    let away = (here
        - nearby
            .iter()
            .min_by(|a, b| {
                a.distance_squared(here)
                    .total_cmp(&b.distance_squared(here))
            })
            .copied()
            .unwrap())
    .normalize_or(Vec2::X);
    let offsets = [
        away,
        (away + away.perp()).normalize(),
        (away - away.perp()).normalize(),
        away.perp(),
        -away.perp(),
    ];
    for offset in offsets {
        let at = (here + offset * 7.).floor().as_ivec2();
        if !m.inside(at) || m.water_depth(at) > 0 || nearest(center(at)) < distance + 2. {
            continue;
        }
        let job = Job { action: Walk, at };
        let Some(path) = r.find(m, p.position, job) else {
            continue;
        };
        if path
            .iter()
            .any(|step| nearest(step.dest.xz()) < distance - 0.75)
        {
            continue;
        }
        p.assign(Job {
            action: Camp(Livestock(Step::Retreat)),
            at,
        });
        p.path = path;
        return true;
    }
    false
}

fn deer(a: &Animal) -> bool {
    a.kind == Kind::Deer
        && a.wounds == 0.
        && !a.swimming
        && a.order.is_none()
        && animals::herd_eligible(a, Order::Tame)
}

fn grain_reserve(m: &Map) -> u32 {
    let living = m.objects.iter().filter_map(beds::eligible).count() as u32 + 1;
    living * 6 + 4
}

pub(super) fn assign(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>) -> bool {
    if !Livestock(Step::Tame).permitted(p)
        || busy(m, Livestock(Step::Tame))
        || busy(m, Livestock(Step::CollectFeed))
    {
        return false;
    }
    let living = m.objects.iter().filter_map(beds::eligible).count() + 1;
    let herd = m
        .colony
        .fauna
        .animals
        .iter()
        .filter(|a| a.kind == Kind::Deer && a.tamed)
        .count();
    if pile(m, GRAIN) <= grain_reserve(m) || herd >= 2 * living.div_ceil(4) {
        return false;
    }
    let job = m
        .colony
        .fauna
        .animals
        .iter()
        .filter(|a| deer(a))
        .map(|a| tile(a.position))
        .filter(|at| !taken.contains(at) && (*at - base(m)).length_squared() <= GRAZE_RADIUS.pow(2))
        .filter(|&at| clearance(m, center(at)) >= BUFFER_TILES)
        .min_by_key(|at| (*at - tile(p.position)).length_squared());
    let Some(at) = job else { return false };
    if !p.equipment.has_loose(GRAIN) {
        return local(m, p, r, Livestock(Step::CollectFeed));
    }
    let job = Job {
        action: Camp(Livestock(Step::Tame)),
        at,
    };
    let Some(path) = r.find(m, p.position, job) else {
        return false;
    };
    if path
        .iter()
        .any(|step| clearance(m, step.dest.xz()) < BUFFER_TILES)
    {
        return false;
    }
    p.assign(job);
    p.path = path;
    true
}

pub(super) fn finish(m: &mut Map, p: &mut Person, at: IVec2, task: Step) {
    match task {
        Step::Retreat => {}
        Step::CollectFeed => {
            if (tile(p.position) - base(m)).length_squared() > 1
                || pile(m, GRAIN) <= grain_reserve(m)
            {
                return;
            }
            let mut fighter = crate::Fighter::new(0.);
            p.equipment.apply(&mut fighter);
            if fighter.store(GRAIN, 1, None, 0).is_some() {
                spend(m, GRAIN, 1);
                p.equipment.sync(&fighter);
            }
        }
        Step::Tame => {
            if clearance(m, p.position.xz()) < BUFFER_TILES {
                return;
            }
            let Some(index) = m.colony.fauna.animals.iter().position(|a| {
                deer(a)
                    && (tile(a.position) - at).length_squared() <= 1
                    && a.position.distance(p.position) <= 2.4
            }) else {
                return;
            };
            let mut fighter = crate::Fighter::new(0.);
            p.equipment.apply(&mut fighter);
            if fighter.carried(&[GRAIN]).is_none() {
                return;
            }
            m.colony.fauna.next_order += 1;
            let id = m.colony.fauna.next_order;
            m.colony.fauna.animals[index].order = Some(Mark {
                id,
                order: Order::Tame,
            });
            if animals::finish(m, id).0 {
                p.equipment.sync(&fighter);
            } else {
                m.colony.fauna.animals[index].order = None;
            }
        }
    }
}
