use super::*;
use crate::inventory::{BREAD, COOKED_MEAT, FLOUR};

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(in crate::town_colony) enum Step {
    Cook,
    Mill,
    Bake,
}

impl Step {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Cook => "Cooking meat",
            Self::Mill => "Grinding grain",
            Self::Bake => "Baking bread",
        }
    }

    pub(super) fn output(self) -> (usize, u16) {
        match self {
            Self::Cook => (COOKED_MEAT, 1),
            Self::Mill => (FLOUR, 1),
            Self::Bake => (BREAD, 2),
        }
    }

    fn station(self, object: &Object) -> bool {
        object.work_order.is_none()
            && object.relocate_to.is_none()
            && match self {
                Self::Mill => object.kind == "Grain Grinder",
                Self::Cook | Self::Bake => object.kind == "Stove" || crate::town_fire::lit(object),
            }
    }
}

fn living(m: &Map) -> u32 {
    m.objects.iter().filter_map(beds::eligible).count() as u32
}

fn mill_reserve(m: &Map, pop: u32) -> u32 {
    let seeds = pile(m, WHEAT_SEED);
    let usual = (pop * 2).saturating_sub(seeds).div_ceil(2) + 2;
    // A shortage must be allowed to restart the kitchen while preserving a
    // seed when one is already available.
    if portions(m) + 2 * pile(m, FLOUR) < pop.max(1) {
        u32::from(seeds == 0)
    } else {
        usual
    }
}

fn claimed(m: &Map, step: Step) -> u32 {
    m.objects
        .iter()
        .filter_map(|o| o.person.as_ref()?.job())
        .filter(|job| job.action == Camp(Bakery(step)))
        .count() as u32
}

fn enough_batches(m: &Map, step: Step, pop: u32, batches: u32) -> bool {
    match step {
        Step::Cook => m.colony.stock[2] >= batches,
        Step::Mill => pile(m, GRAIN) >= mill_reserve(m, pop) + 2 * batches,
        Step::Bake => pile(m, FLOUR) >= batches && pile(m, STICK) >= batches,
    }
}

fn ingredients(m: &Map, step: Step, pop: u32) -> bool {
    enough_batches(m, step, pop, 1)
}

pub(super) fn portions(m: &Map) -> u32 {
    pile(m, BREAD) + pile(m, COOKED_MEAT)
}

pub(super) fn mill_target(pop: u32) -> usize {
    pop.div_ceil(12).max(1) as usize
}

pub(super) fn meal(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>, j: Job) -> bool {
    let at = base(m);
    let eat_claimed = m
        .objects
        .iter()
        .filter_map(|o| beds::eligible(o)?.job())
        .filter(|job| job.action == Eat && job.at == at)
        .count() as u32;
    if portions(m) > eat_claimed && order(m, p, r, Job { at, action: Eat }) {
        return true;
    }
    if p.hunger > 14. && start_batch(m, p, r, taken, living(m) + 1, &[Step::Bake, Step::Cook]) {
        return true;
    }
    // Give active cooks a short window to finish before using raw food.
    if p.cook_priority > 0 && p.hunger > 14.
        && [Step::Bake, Step::Cook].into_iter().any(|step| {
            claimed(m, step) > 0
                && ingredients(m, step, 0)
                && m.objects.iter().any(|o| step.station(o))
        })
    {
        return false;
    }
    if p.has_food() {
        p.assign(Job {
            at: tile(p.position),
            action: Eat,
        });
        return true;
    }
    if p.meal_policy() != diet::MealPolicy::CookedOnly
        && j.at == at
        && m.colony.stock[2] > 0
        && order(m, p, r, j)
    {
        return true;
    }
    if j.at != at && order(m, p, r, j) {
        return true;
    }
    // An exhausted cook still needs to be able to turn supplies into meals
    // when everyone is below the usual cooking threshold and no fallback is reachable.
    p.hunger <= 14. && start_batch(m, p, r, taken, living(m) + 1,
        &[Step::Bake, Step::Cook, Step::Mill])

}

fn start_batch(
    m: &Map,
    p: &mut Person,
    r: &Routes,
    taken: &HashSet<IVec2>,
    pop: u32,
    steps: &[Step],
) -> bool {
    if !p.allows(p.cook_priority) { return false; }
    for &step in steps {
        // Reserve every active batch's inputs before assigning another worker.
        // Distinct stations can work in parallel when stock supports it.
        if !enough_batches(m, step, pop, claimed(m, step) + 1) {
            continue;
        }
        if step == Step::Mill && pile(m, FLOUR) >= pop {
            continue;
        }
        let mut stations: Vec<_> = m
            .objects
            .iter()
            .filter(|o| step.station(o) && !taken.contains(&o.pos()))
            .collect();
        stations.sort_by_key(|o| {
            (
                o.kind != "Stove",
                (o.pos() - tile(p.position)).length_squared(),
            )
        });
        for station in stations.into_iter().filter(|station| {
            !m.objects.iter().filter_map(|o| o.person.as_ref()?.job())
                .any(|job| job.action == Camp(Bakery(step)) && job.at == station.pos())
        }) {
            let Some(path) = r.cooking_path(m, p.position, station) else {
                continue;
            };
            p.assign(Job {
                at: station.pos(),
                action: Camp(Bakery(step)),
            });
            p.path = path;
            return true;
        }
    }
    false
}

pub(super) fn assign(
    m: &Map,
    p: &mut Person,
    r: &Routes,
    taken: &HashSet<IVec2>,
    pop: u32,
) -> bool {
    if portions(m) >= 2 * pop {
        return false;
    }
    if start_batch(m, p, r, taken, pop, &[Step::Bake, Step::Cook, Step::Mill]) {
        return true;
    }
    if pile(m, FLOUR) > 0
        && pile(m, STICK) == 0
        && !busy(m, Gather(STICK))
        && !busy(m, Deposit(STICK))
        && gather(m, p, r, taken, STICK)
    {
        return true;
    }
    let mills = m.objects.iter().filter(|o| o.kind == "Grain Grinder").count();
    mills < mill_target(pop) && setup(m, p, r, taken, "Grain Grinder")
}

pub(super) fn finish(m: &mut Map, p: &mut Person, at: IVec2, step: Step) {
    let pop = living(m) + 1; // The active worker is temporarily out of the map.
    if !ingredients(m, step, pop)
        || !m.objects.iter().any(|o| {
            o.pos() == at
                && step.station(o)
                && cooking::within_reach(cooking::position(m, o), p.position)
        })
    {
        return;
    }
    match step {
        Step::Cook => m.colony.stock[2] -= 1,
        Step::Mill => spend(m, GRAIN, 2),
        Step::Bake => {
            spend(m, FLOUR, 1);
            spend(m, STICK, 1);
        }
    }
    let (item, count) = step.output();
    put(m, item, count, 0);
    p.cooking = p.cooking.saturating_add(1).min(20);
}

#[test]
fn emergency_milling_keeps_seed_for_recovery() {
    let mut m = Map::blank(24);
    m.colony.stock[1] = 3;
    assert!(ingredients(&m, Step::Mill, 26));
    m.colony.stock[1] = 2;
    assert!(!ingredients(&m, Step::Mill, 26));
    put(&mut m, WHEAT_SEED, 2, 0);
    assert!(ingredients(&m, Step::Mill, 26));
    put(&mut m, BREAD, 2, 0);
    assert!(ingredients(&m, Step::Mill, 26));
    put(&mut m, BREAD, 24, 0);
    assert!(!ingredients(&m, Step::Mill, 26));
}

#[test]
fn parallel_food_batches_reserve_inputs_before_claiming_station() {
    let mut m = Map::blank(24);
    m.colony.stock[1] = 7;
    // With no seed, emergency milling retains one grain and can fund three
    // two-grain batches, but a fourth worker must not claim a phantom batch.
    assert!(enough_batches(&m, Step::Mill, 26, 3));
    assert!(!enough_batches(&m, Step::Mill, 26, 4));
    put(&mut m, FLOUR, 2, 0);
    put(&mut m, STICK, 1, 0);
    assert!(!enough_batches(&m, Step::Bake, 26, 2));
}

#[test]
fn mill_capacity_scales_with_food_demand() {
    assert_eq!(mill_target(0), 1);
    assert_eq!(mill_target(12), 1);
    assert_eq!(mill_target(13), 2);
    assert_eq!(mill_target(27), 3);
}
