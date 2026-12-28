//! Secondary tasks available once the colony's immediate work is covered.
use super::*;
use crate::{Fighter, items};

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(in crate::town_colony) enum Step {
    Repair(usize),
    Practice(usize),
}

impl Step {
    pub(in crate::town_colony) fn label(self) -> &'static str {
        match self {
            Self::Repair(_) => "Maintaining a tool",
            Self::Practice(_) => "Practicing a skill",
        }
    }

    pub(in crate::town_colony) fn goal(self) -> &'static str {
        match self {
            Self::Repair(_) => "Keep tools usable",
            Self::Practice(AXE) => "Improve woodcutting",
            Self::Practice(HOE) => "Improve farming",
            Self::Practice(SPEAR) => "Improve hunting",
            Self::Practice(_) => "Improve building",
        }
    }

    pub(in crate::town_colony) fn seconds(self) -> f32 {
        match self {
            Self::Repair(_) => 3.,
            Self::Practice(_) => 6.,
        }
    }

    pub(in crate::town_colony) fn item(self) -> Option<usize> {
        match self {
            Self::Repair(id) | Self::Practice(id) => Some(id),
        }
    }
}

const TOOLS: [usize; 9] = [AXE, HAMMER, HOE, SPEAR, KNIFE, SAW, SICKLE, NEEDLE, BASKET];
const PRACTICE: [(usize, usize); 4] = [(AXE, 0), (HOE, 1), (SPEAR, 2), (HAMMER, 3)];
const PRACTICE_CAP: u8 = 16;

fn repair_parts(id: usize) -> &'static [usize] {
    match id {
        KNIFE | NEEDLE => &[ROCK],
        BASKET => &[STICK, STRING],
        _ => &[ROCK, STRING],
    }
}

fn can_repair(m: &Map, p: &Person, id: usize) -> bool {
    p.equipment.work_uses(id).is_some_and(|n| n <= 10)
        && repair_parts(id).iter().all(|&part| pile(m, part) > 0)
}

fn can_practice(p: &Person, id: usize, skill: usize) -> bool {
    p.needs.stamina >= 45.
        && p.energy >= 45.
        && p.skills[skill] < PRACTICE_CAP
        && Downtime(Step::Practice(id)).work_rank(p).is_some_and(|rank| rank > 0)
        && p.equipment.work_uses(id).is_some_and(|n| n > 1)
}

pub(super) fn assign(m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>) -> bool {
    if p.hunger.min(p.needs.water) < 25. {
        return false;
    }
    for id in TOOLS {
        if can_repair(m, p, id)
            && !taken.contains(&base(m))
            && local(m, p, r, Downtime(Step::Repair(id)))
        {
            return true;
        }
    }

    let here = tile(p.position);
    if p.needs.comfort.min(p.needs.stamina) < 56.
        && needs::choices(m, p, Sit).into_iter().any(|j| {
            let distance = (j.at - here).length_squared();
            (distance <= 64 || distance <= 24 * 24
                && rooms::chapel(m).is_some_and(|room| room.contains(j.at)))
                && !m
                    .objects
                    .iter()
                    .filter_map(beds::eligible)
                    .any(|other| other.job() == Some(j))
                && order(m, p, r, j)
        })
    {
        return true;
    }
    if p.needs.fun.min(p.needs.company) < 54.
        && needs::choices(m, p, Chat).into_iter().any(|j| {
            (j.at - here).length_squared() <= 36 && !taken.contains(&j.at) && order(m, p, r, j)
        })
    {
        return true;
    }

    if !taken.contains(&here) && m.water_depth(here) == 0 && (here - base(m)).length_squared() <= 64
    {
        let mut drills = PRACTICE;
        drills.sort_by_key(|&(id, skill)| (Downtime(Step::Practice(id)).work_rank(p), p.skills[skill]));
        for (id, skill) in drills {
            if can_practice(p, id, skill)
                && order(
                    m,
                    p,
                    r,
                    Job {
                        action: Camp(Downtime(Step::Practice(id))),
                        at: here,
                    },
                )
            {
                return true;
            }
        }
    }
    false
}

pub(super) fn finish(m: &mut Map, p: &mut Person, at: IVec2, step: Step) {
    if (tile(p.position) - at).length_squared() > 1 {
        return;
    }
    match step {
        Step::Repair(id) => {
            if at != base(m) || !can_repair(m, p, id) {
                return;
            }
            let mut fighter = Fighter::new(0.);
            p.equipment.apply(&mut fighter);
            let Some(slot) = fighter.bag.iter().position(|&item| item == Some(id)) else {
                return;
            };
            let wear = fighter.wear_at(slot);
            let grade = wear & items::REINFORCED;
            fighter.set_wear(slot, grade | (wear & !items::REINFORCED).saturating_sub(12));
            for &part in repair_parts(id) {
                spend(m, part, 1);
            }
            p.equipment.sync(&fighter);
        }
        Step::Practice(id) => {
            let Some((_, skill)) = PRACTICE.into_iter().find(|&(tool, _)| tool == id) else {
                return;
            };
            if can_practice(p, id, skill) && p.equipment.work_use(id) {
                p.skills[skill] += 1;
                p.needs.stamina -= 12.;
            }
        }
    }
}
