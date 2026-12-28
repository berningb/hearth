use crate::{
    editor::Edit,
    menu::Menu,
    town::{Map, Object, Town},
    town_ui::{FloatingPanel, TownLabel},
};
use bevy::prelude::*;

#[path = "watch.rs"]
pub(crate) mod watch;
#[path = "jobs/work_gauntlet.rs"]
mod work_gauntlet;
#[path = "defense/bandits.rs"]
mod bandits;
pub(crate) use bandits::activity as bandit_activity;
#[path = "people/visitors.rs"]
pub(crate) mod visitors;

impl Object {
    pub(crate) fn resident(&self) -> bool {
        self.kind == "Villager" && !self.undead() && !self.person.as_ref().is_some_and(|p| p.traveler)
    }
}
#[path = "people/cell.rs"]
pub(crate) mod cell;
#[path = "people/captivity.rs"]
pub(crate) mod captivity;
#[path = "life/diet.rs"]
pub(crate) mod diet;
#[path = "life/lighting.rs"]
mod lighting;
#[path = "jobs/fishing.rs"]
mod fishing;
#[path = "jobs/dispatch.rs"]
mod dispatch;
pub(crate) use dispatch::Request;
#[path = "jobs/tools.rs"]
pub(crate) mod tools;
#[path = "life/privy.rs"]
mod privy;
pub(crate) use privy::{privy_door, privy_odor};
pub(crate) fn privy_busy(m: &Map, at: IVec2) -> bool {
    privy::occupied(m, at, None)
}
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

pub(crate) const BUILD_HITS: [f32; 3] = [0.25, 0.55, 0.85];
pub(crate) const DAY_SECONDS: f32 = 1_000.;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Colony {
    pub(crate) waves: raids::Waves,
    pub(crate) bandits: bandits::Camp,
    pub(crate) events: visitors::Events,
    #[serde(skip)]
    custody_counts: [u32; 3],
    #[serde(skip)]
    pub(crate) arena_kills: u32,
    #[serde(skip)]
    pub open: bool,
    pub fauna: crate::town_fauna::Fauna,
    pub storage: crate::town_storage::Storage,
    #[serde(skip)]
    pub(crate) duties: bool,
    pub(crate) stock: [u32; 3],
    pub(crate) store: [i32; 2],
    pub(crate) minutes: f32,
    pub(crate) fish_growth_days: f64,
    pub(crate) speed: u8,
    #[serde(default)]
    watch_arrivals:usize,
    // Camp planning is independent of the read-only Watch interface.
    #[serde(skip)]
    pub(crate) watch_mode: bool,
    #[serde(skip)]
    pub(crate) requests: Vec<Request>,
    #[serde(skip_serializing_if = "Option::is_none")]
    solo_start: Option<bool>,
    pub(crate) watch_lot: Option<[i32; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) watch_perimeter: Option<[i32; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) watch_lanes: Option<[i32; 4]>,
    #[serde(skip)]
    current: usize,
}
impl Colony {
    // Situation maps keep running the camp economy while the player gives orders.
    pub(crate) fn founder_settlement(&self) -> bool {
        self.solo_start.is_some() || self.watch_arrivals > 0
    }
    pub(crate) fn started_alone(&self) -> bool {
        // Early situation saves recorded arrivals but not the original selection.
        self.solo_start.unwrap_or(self.watch_arrivals == 1)
    }
}
impl Default for Colony {
    fn default() -> Self {
        Self {
            waves: default(),
            bandits: default(),
            events: default(),
            custody_counts: [0; 3],
            arena_kills: 0,
            open: false,
            stock: [0, 8, 0],
            fauna: default(),
            storage: default(),
            duties: false,
            store: [0, 0],
            minutes: 480.,
            fish_growth_days: 0.,
            speed: 1,
            watch_arrivals:0,
            watch_mode: false,
            requests: Vec::new(),
            solo_start: None,
            watch_lot: None,
            watch_perimeter: None,
            watch_lanes: None,
            current: 0,
        }
    }
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Person {
    #[serde(skip)]
    pub(crate) contestant: Option<usize>,
    #[serde(default)]
    undead: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) bandit: Option<u32>,
    #[serde(default)]
    pub(crate) traveler: bool,
    #[serde(default)]
    pub(crate) custody: captivity::Custody,
    #[serde(default, alias = "warden", deserialize_with = "read_warden_priority")]
    warden_priority: u8,
    // Nonzero only inside one automatic planning pass. Never saved with a job.
    #[serde(skip)]
    planning_rank: u8,
    #[serde(skip)]
    custody_check: f32,
    // Arena runs are discarded at Home. Saved settlement raiders retain their loadouts.
    #[serde(skip)]
    arena_role: Option<raids::Role>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) arena_survivor: bool,
    #[serde(skip)]
    arena_pack: Option<IVec2>,
    #[serde(skip)]
    kill_counted: bool,
    #[serde(skip)]
    alert: f32,
    #[serde(skip)]
    burst_clock: f32,
    #[serde(skip)]
    drawing_bow: bool,
    #[serde(default)]
    pub(crate) crawl: f32,
    #[serde(skip)]
    defending: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) drafted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    draft_gear: Option<raids::DraftGear>,
    #[serde(skip)]
    pub(crate) defense_arrow: Option<Vec3>,
    #[serde(default)]
    pub equipment: crate::town_pack::Equipment,
    // Gear grid cells refer to real pocket and bag stacks. No duplicate inventory.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) gear_grid: Vec<Option<(usize, usize, usize)>>,
    pub(crate) name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bed_resident: Option<u64>,
    #[serde(default)]
    pub(crate) care: medicine::Care,
    origin: [i32; 4],
    #[serde(with = "vector")]
    pub position: Vec3,
    pub heading: f32,
    #[serde(default)]
    needs: Needs,
    #[serde(default)]
    routine: [u8; 24],
    pub(crate) bag: [u32; 3],
    #[serde(default)]
    pub(crate) supplies: crate::town_harvest::Supplies,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stock_carry: Option<designated::Cargo>,
    #[serde(skip)]
    stock_trip: Option<designated::Trip>,
    #[serde(skip)]
    collection: Option<designated::Collection>,
    // Delivery instructions only. The items themselves stay in saved equipment.
    #[serde(skip)]
    harvest_load: Vec<(usize, u16)>,
    #[serde(skip)]
    pub(crate) animal_order: Option<u64>,
    // Active work belongs to a save snapshot only. Older towns hold a simple order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    saved_work: Option<Box<saved_work::Work>>,
    #[serde(skip)]
    resumed_work: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    saved_order: Option<crate::settlement::Order>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) saved_book: Option<crate::town_pack::book::SavedBook>,
    #[serde(skip)]
    issued: bool,
    #[serde(skip)]
    requested: bool,
    hunger: f32,
    energy: f32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    rested_this_shift: bool,
    pub(crate) stay: bool,
    pub(crate) skills: [u8; 4],
    #[serde(default = "initial_skill")]
    pub(crate) cooking: u8,
    #[serde(default)]
    pub(crate) meals: diet::MealPolicy,
    #[serde(default = "normal_priority")]
    pub(crate) cook_priority: u8,
    #[serde(default = "initial_skill")]
    pub(crate) crafting: u8,
    #[serde(default = "normal_priority")]
    pub(crate) craft_priority: u8,
    #[serde(default = "initial_skill")]
    pub(crate) fishing_skill: u8,
    #[serde(default = "normal_priority")]
    pub(crate) fish_priority: u8,
    #[serde(default = "normal_priority")]
    pub(crate) mine_priority: u8,
    #[serde(default = "normal_priority")]
    pub(crate) build_priority: u8,
    #[serde(skip)]
    pickups: VecDeque<tools::Pickup>,
    #[serde(skip)]
    torch_target: Option<context::torch::Target>,
    #[serde(skip)]
    light_check: f32,
    #[serde(skip)]
    dim_work: bool,
    #[serde(skip)]
    pub distance: f32,
    #[serde(skip)]
    pub pace: f32,
    #[serde(skip)]
    path: VecDeque<nav::Step>,
    #[serde(skip)]
    bed: Option<usize>,
    #[serde(skip)]
    pub(crate) door: Option<crate::town_light::Key>,
    #[serde(skip)]
    actions: crate::timed_action::Actions<Job>,
    // Combat swing phase is independent of timed work.
    #[serde(skip)]
    pub(crate) progress: f32,
    // Eating already paid for the portion. Resume the visible bite without
    // re-issuing the meal or charging a second portion after reload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    gesture: Option<(bool, f32)>,
    #[serde(skip)]
    delay: f32,
    // Consecutive unsuccessful automatic searches. Direct assignment and
    // critical needs bypass this transient backoff, even after a reload.
    #[serde(skip)]
    idle_searches: u8,
    #[serde(skip)]
    haul_retry: f32,
    #[serde(skip)]
    pickup_cursor: [usize; 3],
    #[serde(skip)]
    mark_cursor: [usize; 2],
    #[serde(skip)]
    pub(crate) controlled: bool,
    #[serde(skip)]
    pub(crate) return_control: bool,
    #[serde(skip)]
    treating: bool,
    #[serde(skip)]
    fishing: Option<fishing::Trip>,
    #[serde(skip)]
    eel_hunt: Option<([i32; 3], Vec3)>,
}
mod vector {
    use super::*;
    pub fn serialize<S: serde::Serializer>(v: &Vec3, s: S) -> Result<S::Ok, S::Error> {
        v.to_array().serialize(s)
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec3, D::Error> {
        Ok(Vec3::from_array(<[f32; 3]>::deserialize(d)?))
    }
}
fn initial_skill() -> u8 {
    1
}
fn normal_priority() -> u8 {
    2
}

// Legacy saves held a per-person checkbox. Preserve the assignment without
// volunteering the entire settlement for an existing prison.
fn read_warden_priority<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum SavedRank { Legacy(bool), Rank(u8) }
    Ok(match SavedRank::deserialize(d)? {
        SavedRank::Legacy(true) => normal_priority(),
        SavedRank::Legacy(false) => 0,
        SavedRank::Rank(rank) => rank.min(3),
    })
}

const NAMES: [&str; 12] = [
    "Rowan", "Mira", "Aster", "Bryn", "Fenn", "Iris", "Lark", "Oren", "Pip", "Reed", "Sage", "Wren",
];
pub(crate) const CHOPPING_AXE: usize = 0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum WorkPose {
    Chop(f32),
    Strike(f32),
    Build(f32),
    Saw(f32),
    Forage { progress: f32, apples: bool },
}

impl Person {
    pub(crate) fn cooking_at(&self) -> Option<usize> {
        match self.job()?.action {
            Cook { station } | Craft { station } => Some(station),
            _ => None,
        }
    }

    pub(crate) fn route_points(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.path.iter().map(|step| step.dest)
    }

    pub(crate) fn priorities(&self) -> [u8; 4] {
        self.needs.priorities
    }

    pub(crate) fn warden_priority(&self) -> u8 {
        self.warden_priority
    }

    pub(crate) fn set_warden_priority(&mut self, rank: u8) {
        self.warden_priority = rank.min(3);
    }

    // Only autonomous work has a rank. Direct orders, personal needs and
    // finishing a delivery already in hand remain outside ordinary dispatch.
    fn work_rank(&self, job: Job) -> Option<u8> {
        Some(match job.action {
            Camp(step) => return step.work_rank(self),
            Clinic(medicine::Task::Rescue(_) | medicine::Task::Carry(..)) => self.care.rescue,
            Clinic(task) if task.doctor() => self.care.doctor,
            Clinic(medicine::Task::Fire(2)) => self.priorities()[3],
            Clinic(_) => return None,
            Cook { .. } => self.cook_priority,
            Craft { .. } => self.craft_priority,
            Fish => self.fish_priority,
            BuildAt => self.build_priority,
            UnloadStockpile | Lead { attached: true, .. } | Relocate { picked_up: true, .. } => return None,
            Haul if self.bag != [0; 3] => return None,
            _ if designated::is_mining(job) => self.mine_priority,
            _ => self.priorities()[job.action.skill()?],
        })
    }

    fn allows(&self, rank: u8) -> bool {
        rank > 0 && (self.planning_rank == 0 || rank == self.planning_rank)
    }

    fn permits_job(&self, job: Job) -> bool {
        self.work_rank(job).is_none_or(|rank| self.allows(rank))
    }

    pub(crate) fn can_do_custody(&self) -> bool {
        !self.controlled && !self.drafted && !self.defending && !self.issued && !self.requested
            && !self.stay && !self.care.resting && !self.treating
            && self.hunger.min(self.needs.water).min(self.energy) >= 18.
            && self.stock_carry.is_none() && self.harvest_load.is_empty() && !self.holds_furniture()
            && self.pickups.is_empty() && self.bag == [0; 3]
    }

    pub(crate) fn cycle_priority(&mut self, index: usize) {
        if let Some(priority) = self.needs.priorities.get_mut(index) {
            *priority = (*priority % 4 + 1) % 4;
        }
    }

    pub(crate) fn routine(&self, hour: usize) -> u8 {
        self.routine.get(hour).copied().unwrap_or_default().min(2)
    }

    pub(crate) fn cycle_hour(&mut self, hour: usize) {
        if let Some(slot) = self.routine.get_mut(hour) {
            *slot = (*slot % 3 + 1) % 3;
        }
    }

    pub(crate) fn build_progress(&self) -> Option<(IVec2, f32)> {
        let (work, fraction) = self.active_work()?;
        (work.task.action == BuildAt).then_some((work.task.at, fraction))
    }

    fn active_work(&self) -> Option<(&crate::timed_action::Timed<Job>, f32)> {
        if self.controlled || self.stay || !self.path.is_empty() {
            return None;
        }
        let work = self.actions.front()?;
        let progress = work.fraction();
        (progress > 0.).then_some((work, progress))
    }

    pub(crate) fn work_pose(&self, map: &Map) -> Option<WorkPose> {
        let (work, progress) = self.active_work()?;
        Some(match work.task.action {
            Chop | FellMarked => {
                use crate::pose::{MELEE_CONTACT, melee_period};
                // Match the direct-control axe tempo. Land the last swing when the job commits.
                let contact = 1. - MELEE_CONTACT;
                let cycles =
                    (work.task.action.seconds() / melee_period(CHOPPING_AXE) - contact).round();
                WorkPose::Chop(1. - (progress * (cycles + contact)).fract())
            }
            Camp(watch::Task::Stalk)=>WorkPose::Strike(1.-progress*(1.-crate::pose::MELEE_CONTACT)),
            Camp(watch::Task::Butcher)=>WorkPose::Strike(1.-(progress*(3.-crate::pose::MELEE_CONTACT)).fract()),
            Camp(watch::Task::SetUp(_) | watch::Task::SetUpFloor)=>WorkPose::Build(progress),
            Camp(_) | GatherMarked | PickMarked | Harvest | Plant | Tend | SowGrowing | TendGrowing | HarvestGrowing => WorkPose::Forage {
                progress,
                apples: designated::picking_apples(map, work.task),
            },
            Clinic(t) if t.doctor() => WorkPose::Forage { progress, apples: false },
            BuildAt => WorkPose::Build(progress),
            Craft { station } if map.objects.get(station).is_some_and(|o| o.kind == "Sawbench") => WorkPose::Saw(progress),
            Cook { station } if map.objects.get(station).is_some_and(|o| o.kind == "Butcher Table") =>
                WorkPose::Chop(1. - (progress * (3. - crate::pose::MELEE_CONTACT)).fract()),
            Cook { .. } | Craft { .. } => WorkPose::Forage { progress, apples: false },
            _ => return None,
        })
    }

    pub(crate) fn holds_stock(&self) -> bool {
        self.stock_carry.is_some()
    }

    pub(crate) fn holds_furniture(&self) -> bool {
        self.job().is_some_and(|job| matches!(job.action, Relocate { picked_up: true, .. }))
    }

    pub(crate) fn stock_reach(&self) -> Option<f32> {
        let (work, progress) = self.active_work()?;
        matches!(work.task.action, TakeLoose | LoadStockpile | UnloadStockpile | Relocate { .. })
            .then(|| crate::pose::ramp(0.08, 0.94, progress))
    }

    pub(crate) fn stock_grip(reach: f32) -> Vec3 {
        vec3(0., 0.77, 0.33).lerp(vec3(0., 0.30, 0.52), reach)
    }

    pub(super) fn show_bite(&mut self, drink: bool) {
        self.gesture = Some((drink, 0.));
    }
    pub(crate) fn need_pose(&self) -> Option<(&'static str, f32)> {
        if let Some((drink, t)) = self.gesture {
            return Some((if drink { "Drink" } else { "Eat" }, t));
        }
        if !self.path.is_empty() {
            return None;
        }
        let a = self.actions.front()?;
        Some((
            match a.task.action {
                Eat => "Eat",
                Drink => "Drink",
                Wash => "Wash",
                Chat => "Chat",
                Play => "Play",
                _ => return None,
            },
            a.fraction(),
        ))
    }
    pub(crate) fn activity(&self) -> &'static str {
        if self.custody.warding() { return self.custody.job_label().unwrap_or("Warden duty"); }
        match self.job() {
            Some(_) if self.torch_target.is_some() => "Placing torch",
            Some(_) if self.dim_work => "Working in darkness",
            Some(_) if !self.pickups.is_empty() => "Fetching supplies",
            Some(_) if self.sleeping_bed().is_some() => "Sleeping",
            Some(job) if job.action == Rest && !self.path.is_empty() => "Going to bed",
            Some(job) => job.action.label(),
            None if self.controlled => "Controlled",
            None if self.treating => "Treating wound",
            None if self.defending && self.drafted => "Defending",
            None if self.drafted => "Holding position",
            None if self.stay => "Staying",
            None => "Idle",
        }
    }

    pub(crate) fn hunting_rank(&self) -> u8 {
        self.skills[2]
    }

    pub(crate) fn treating_wound(&self) -> bool {
        self.treating
    }

    pub(crate) fn eat_carried_meal(&mut self) -> bool {
        self.eat_carried_meal_with(self.meal_policy())
    }
    fn meal_policy(&self)->diet::MealPolicy{
        if self.hunger<10. && self.care.emergency_raw {diet::MealPolicy::Anything}else{self.meals}
    }

    pub(crate) fn eat_carried_meal_with(&mut self, policy: diet::MealPolicy) -> bool {
        if self.hunger < 100. && let Some(item) = self.eat_carried(policy) {
            return self.eat_portion(item, 0);
        }
        false
    }

    fn has_food(&self) -> bool {
        (self.meal_policy()!=diet::MealPolicy::CookedOnly && self.bag[2] > 0)
            || (0..crate::inventory::FOOD_ITEMS.len()).any(|k| self.equipment.has_food(k)&&diet::may_eat(self.meal_policy(),crate::inventory::FOOD_ITEMS[k]))
    }
    fn eat_carried(&mut self, policy: diet::MealPolicy) -> Option<usize> {
        let bag_food = (self.bag[2] > 0)
            .then(|| (diet::preference(policy, crate::inventory::MEAT), 2, false))
            .into_iter();
        let equipped_food = crate::inventory::FOOD_ITEMS.iter().enumerate()
            .filter(|(k, item)| self.equipment.has_food(*k) && diet::may_eat(policy, **item))
            .map(|(k, item)| (diet::preference(policy, *item), k, true));
        let (_, slot, equipped) = bag_food.chain(equipped_food)
            .filter(|(score, _, _)| *score > 0)
            .max_by_key(|(score, _, is_equipped)| (*score, *is_equipped))?;
        if equipped {
            crate::inventory::FOOD_ITEMS.get(slot).copied()
                .filter(|_| self.equipment.spend_food(slot))
        } else {
            self.bag[slot] -= 1;
            Some(crate::inventory::MEAT)
        }
    }

    pub(crate) fn pack_ration(&mut self, f: &mut crate::Fighter) -> bool {
        if let Some(k) = (1..f.food.len()).find(|&k| f.food[k] > 0) {
            return f.make_ration(crate::inventory::GRAIN + k);
        }
        let mut next = f.clone();
        if let Some(l) = next.carried(crate::inventory::RATION_INPUTS) {
            if next
                .store(crate::inventory::RATION, 1, None, l.wear.min(2))
                .is_none()
            {
                return false;
            }
            *f = next;
            return true;
        }
        let Some(stock) = [
            &mut self.bag[2..],
            std::slice::from_mut(&mut self.supplies.apples),
        ]
        .into_iter()
        .flatten()
        .find(|n| **n > 0) else {
            return false;
        };
        if f.store(crate::inventory::RATION, 1, None, 0).is_none() {
            return false;
        }
        *stock -= 1;
        true
    }

    pub(crate) fn drink_cup(&mut self) -> bool {
        if self.needs.water >= 100. {
            return false;
        }
        self.show_bite(true);
        self.needs.water = (self.needs.water + 25.).min(100.);
        true
    }
    pub(crate) fn admire(&mut self) -> bool {
        if self.needs.fun >= 100. {
            return false;
        }
        self.needs.fun = (self.needs.fun + 10.).min(100.);
        true
    }
    pub(crate) fn eat_portion(&mut self, item: usize, state: u8) -> bool {
        if self.hunger >= 100. || !diet::human_food(item) || crate::items::spoiled(item, state) {
            return false;
        }
        self.show_bite(false);
        let state = if item == crate::inventory::COOKED_MEAT { 0 } else { state };
        let amount = meal_value(item);
        self.hunger = (self.hunger
            + amount
                * match state {
                    1 => 0.75,
                    2 => 0.4,
                    3 => 1.25,
                    _ => 1.,
                })
        .min(100.);
        self.needs.comfort = (self.needs.comfort + diet::comfort_bonus(item)).min(100.);
        if diet::cooked(item){self.care.cooked+=1;}else{self.care.raw+=1;}
        true
    }
    pub(crate) fn eat_ration(&mut self) -> bool {
        if self.hunger >= 100. || !self.equipment.take_ration() {
            return false;
        }
        self.eat_portion(
            crate::inventory::RATION,
            self.equipment.selected_condition(),
        );
        true
    }

    pub(crate) fn replay_thirst(&mut self) {
        self.needs.water = 9.;
        self.hunger = 22.;
        self.energy = 42.;
        self.needs.hygiene = 33.;
        self.needs.bladder = 28.;
        self.needs.company = 45.;
    }
    pub(crate) fn new(m: &Map, o: &Object, n: usize) -> Self {
        let mut skills = [1; 4];
        skills[n % 3] = 3;
        Self {
            undead: 0,
            bandit: None,
            traveler: false,
            custody: default(),
            warden_priority: 0,
            planning_rank: 0,
            custody_check: 0.,
            arena_role: None,
            arena_survivor: false,
            contestant: None,
            arena_pack: None,
            kill_counted: false,
            alert: 0.,
            burst_clock: 0.,
            drawing_bow: false,
            crawl: 0.,
            defending: false,
            drafted: false,
            draft_gear: Some(raids::DraftGear::tracked()),
            defense_arrow: None,
            name: NAMES[n % 12].into(),
            bed_resident: None,
            care: Default::default(),
            equipment: default(),
            gear_grid: Vec::new(),
            origin: anchor(o),
            position: m
                .frame(o)
                .transform_point(o.center() + Vec3::Y * crate::town_land::placement_y(m, o)),
            heading: o.yaw as f32 * std::f32::consts::FRAC_PI_2,
            bag: [0; 3],
            supplies: default(),
            stock_carry: None,
            routine: [0; 24],
            stock_trip: None,
            collection: None,
            harvest_load: Vec::new(),
            animal_order: None,
            saved_order: None,
            saved_work: None,
            resumed_work: false,
            saved_book: None,
            issued: false,
            requested: false,
            needs: default(),
            hunger: 85.,
            energy: 90.,
            rested_this_shift: false,
            stay: false,
            skills,
            cooking: initial_skill(),
            meals: diet::MealPolicy::default(),
            cook_priority: normal_priority(),
            crafting: initial_skill(),
            craft_priority: normal_priority(),
            fishing_skill: initial_skill(),
            fish_priority: normal_priority(),
            mine_priority: normal_priority(),
            build_priority: normal_priority(),
            pickups: default(),
            torch_target: None,
            light_check: 0.,
            dim_work: false,
            distance: 0.,
            pace: 0.,
            path: default(),
            bed: None,
            door: None,
            actions: default(),
            progress: 0.,
            gesture: None,
            delay: 0.,
            idle_searches: 0,
            haul_retry: 0.,
            pickup_cursor: [0; 3],
            mark_cursor: [0; 2],
            controlled: false,
            return_control: false,
            treating: false,
            fishing: None,
            eel_hunt: None,
        }
    }
    pub(crate) fn warming(&self)->bool{self.path.is_empty()&&self.job().is_some_and(|j|j.action==Clinic(medicine::Task::Warm))}
    pub(crate) fn seated_at(&self) -> Option<IVec2> {
        self.job()
            .filter(|j| j.action == Sit && self.path.is_empty())
            .map(|j| j.at)
    }
    fn resting(&self) -> bool {
        self.path.is_empty() && self.job().is_some_and(|j| j.action == Rest)
    }

    fn autonomous_rest(&self) -> bool {
        self.resting()
            && !self.controlled
            && !self.issued
            && !self.drafted
            && !self.stay
            && !self.care.resting
    }

    fn replan_if_awake(&mut self) {
        if !self.issued && !self.controlled && !self.resting() {
            self.cancel();
        }
    }

    pub(crate) fn sleeping_bed(&self) -> Option<usize> {
        self.bed
            .filter(|_| self.resting() && !self.care.carried)
    }
    pub(crate) fn player_sleeping(&self) -> bool {
        self.controlled && self.sleeping_bed().is_some()
    }

    pub(crate) fn wake(&mut self) {
        if self.player_sleeping() {
            self.cancel();
        }
    }

    pub(crate) fn river_reservation(&self) -> Option<IVec2> {
        self.stock_trip.as_ref()?.river_cell()
    }
    fn job(&self) -> Option<Job> {
        self.actions.front().map(|a| a.task)
    }
    pub(crate) fn cancel(&mut self) {
        self.defending = false;
        self.bed = None;
        self.door = None;
        self.path.clear();
        self.actions.cancel();
        self.resumed_work = false;
        self.progress = 0.;
        self.fishing = None;
        self.eel_hunt = None;
        self.pickups.clear();
        self.torch_target = None;
        self.light_check = 0.;
        self.dim_work = false;
        self.stock_trip = None;
        self.collection = None;
        self.harvest_load.clear();
        self.animal_order = None;
        self.issued = false;
        self.requested = false;
        self.delay = 0.;
        self.idle_searches = 0;
    }

    fn wait_for_work(&mut self) {
        self.idle_searches = (self.idle_searches + 1).min(4);
        // Different residents should not rerun every failed job on precisely
        // the same tick. This is simulation time, independent of frame cost.
        let phase = (self.bed_resident.unwrap_or_default() % 11) as f32 * 0.07;
        self.delay = f32::from(self.idle_searches) + phase;
    }

    fn assign(&mut self, job: Job) {
        self.cancel();
        self.actions.push(job, job.action.seconds());
    }
}
fn anchor(o: &Object) -> [i32; 4] {
    [o.x, o.z, o.level, o.yaw]
}
fn tile(p: Vec3) -> IVec2 {
    p.xz().floor().as_ivec2()
}
fn center(p: IVec2) -> Vec2 {
    p.as_vec2() + Vec2::splat(0.5)
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
enum Action {
    Clinic(medicine::Task),
    Camp(watch::Task),
    Drink,
    Wash,
    Privy,
    Sit,
    Chat,
    Play,
    Tend,
    Track,
    HuntMarked,
    SiteWork(crate::settlement::Kind),
    TameMarked,
    SlaughterMarked,
    Lead { animal: usize, zone: u32, attached: bool },
    Feed,
    Chop,
    FellMarked,
    GatherMarked,
    PickMarked,
    BuildAt,
    TakeLoose,
    LoadStockpile,
    UnloadStockpile,
    Hunt,
    Plant,
    Harvest,
    SowGrowing,
    TendGrowing,
    HarvestGrowing,
    Haul,
    Cook { station: usize },
    Craft { station: usize },
    Relocate {
        source: IVec2,
        source_level: i32,
        destination: IVec2,
        destination_level: i32,
        picked_up: bool,
    },
    Eat,
    Rest,
    Walk,
    Fish,
}
use Action::*;
impl Action {
    fn label(self) -> &'static str {
        match self {
            Camp(task) => task.label(),
            Clinic(task)=>task.label(),
            Drink => "Drinking",
            Wash => "Washing",
            Privy => "Bathroom",
            Sit => "Sitting",
            Chat => "Socializing",
            Play => "Exercising",
            Tend | TendGrowing => "Tending crops",
            Track => "Tracking game",
            Feed => "Filling trough",
            Chop | FellMarked => "Chopping",
            GatherMarked => "Gathering",
            PickMarked => "Harvesting",
            BuildAt => "Building",
            TakeLoose => "Picking up",
            LoadStockpile => "Collecting goods",
            UnloadStockpile => "Hauling to stockpile",
            Hunt | HuntMarked => "Hunting",
            TameMarked => "Taming",
            Lead { attached: false, .. } => "Fetching animal",
            Lead { attached: true, .. } => "Leading to pasture",
            SiteWork(crate::settlement::Kind::Stairs(_)|crate::settlement::Kind::Shaft(_,_)) => "Carving stairs",
            SiteWork(crate::settlement::Kind::Tunnel(_)|crate::settlement::Kind::Slice(_,_)) => "Mining rock",
            SiteWork(crate::settlement::Kind::Mine|crate::settlement::Kind::Cut(_)) => "Mining",
            SiteWork(_) => "Working designation",
            SlaughterMarked => "Slaughtering",
            Plant | SowGrowing => "Planting",
            Harvest | HarvestGrowing => "Harvesting",
            Haul => "Hauling",
            Cook { .. } => "Cooking",
            Craft { .. } => "Crafting",
            Relocate { picked_up: false, .. } => "Picking up furniture",
            Relocate { picked_up: true, .. } => "Relocating furniture",
            Eat => "Eating",
            Rest => "Resting",
            Walk => "Walking",
            Fish => "Fishing",
        }
    }
    fn crop(self) -> Option<crate::settlement::CropWork> {
        use crate::settlement::CropWork;
        match self {
            SowGrowing => Some(CropWork::Sow),
            TendGrowing => Some(CropWork::Tend),
            HarvestGrowing => Some(CropWork::Harvest),
            _ => None,
        }
    }
    fn seconds(self) -> f32 {
        match self {
            Drink => 1.6,
            Privy => privy::DURATION,
            Wash | Tend | TendGrowing | Feed => 2.5,
            Sit | Chat | Play => 4.,
            SiteWork(crate::settlement::Kind::Cut(n)) => 1.5+f32::from(n)*0.65,
            SiteWork(_) => 2.2,
            Camp(task) => task.seconds(),
            Clinic(task)=>task.seconds(),
            BuildAt | Track | HuntMarked | TameMarked | SlaughterMarked => 3.,
            Chop | FellMarked => 3.2,
            GatherMarked | PickMarked => 1.8,
            TakeLoose | LoadStockpile | UnloadStockpile => 0.7,
            Hunt => 1.6,
            Plant | Harvest | SowGrowing | HarvestGrowing => 2.,
            Haul | Relocate { .. } => 0.7,
            Cook { .. } | Craft { .. } => 2.,
            Eat => 1.4,
            Rest => 9.,
            Walk | Fish | Lead { .. } => 0.,
        }
    }
    fn skill(self) -> Option<usize> {
        match self {
            Camp(watch::Task::Stalk|watch::Task::Butcher)=>Some(2),
            Camp(watch::Task::Downtime(_)) => None,
            Camp(_) => Some(3),
            Chop | FellMarked => Some(0),
            GatherMarked | PickMarked => Some(1),
            TakeLoose | LoadStockpile | UnloadStockpile => Some(3),
            Plant | Harvest | Tend | SowGrowing | TendGrowing | HarvestGrowing => Some(1),
            Hunt | Track | HuntMarked => Some(2),
            BuildAt | TameMarked | SlaughterMarked | SiteWork(_) => Some(3),
            Haul | Feed | Relocate { .. } | Lead { .. } => Some(3),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Job {
    action: Action,
    at: IVec2,
}
#[path = "jobs/cooking.rs"]
mod cooking;
pub(crate) use cooking::at_station;
pub(crate) use cooking::{cook_blocker, direct_cook};
#[path = "jobs/designated.rs"]
mod designated;
pub(crate) use designated::claimed_drop;
#[path = "jobs/build_now.rs"]
mod build_now;
#[path = "context.rs"]
pub(crate) mod context;
pub(crate) use build_now::{BuildStock, cancel_blueprint, pay_build, cancel_builds, blueprint_at, build_blocker, direct_build, queue_blueprint};
pub(crate) use designated::{assign_nearby, target as harvest_target, LooseTarget, LooseSnapshot, pickup_snapshot, direct_pickup};
#[path = "jobs/animal_work.rs"]
mod animal_work;
#[path = "jobs/escort.rs"]
pub(crate) mod escort;
#[path = "jobs/relocation.rs"]
mod relocation;
pub(crate) use relocation::{
    can_relocate, designate_relocate_on_floor, relocation_carriers,
    relocation_destination, relocation_level, relocation_target,
};
#[path = "jobs/saved_work.rs"]
mod saved_work;
pub(crate) fn snapshot_orders(map: &mut Map) {
    use crate::settlement::{Kind, Order};
    for actor in &mut map.objects {
        let Some(p) = actor.person.as_mut() else { continue };
        // Map switching republishes the pending slot to autosave before activation.
        // A preview has no live actions yet. Keep its unconsumed snapshot intact.
        if p.saved_work.is_some() { continue; }
        p.saved_work = saved_work::Work::capture(p);
        if !p.issued || p.stock_carry.is_some() || p.saved_work.is_some() { continue; }
        let Some(job) = p.job() else { continue };
        let kind = match job.action {
            FellMarked => Kind::Chop,
            GatherMarked => Kind::Gather,
            PickMarked => Kind::Harvest,
            SiteWork(kind) => kind,
            _ => continue,
        };
        p.saved_order = Some(Order { kind, at: job.at.to_array() });
    }
}

pub(crate) fn restore_orders(map: &mut Map) {
    use crate::settlement::{Kind, work};
    saved_work::restore(map);
    for index in 0..map.objects.len() {
        let actor = &mut map.objects[index];
        let origin = anchor(actor);
        let Some(p) = actor.person.as_mut() else { continue };
        let Some(order) = p.saved_order.take() else { continue };
        let at = IVec2::from_array(order.at);
        if p.stay || p.drafted || p.stock_carry.is_some() || p.origin != origin
            || !p.position.is_finite() || at.x.abs_diff(map.world_center.x) > map.size as u32
            || at.y.abs_diff(map.world_center.y) > map.size as u32
            || !map.inside(at)
        {
            continue;
        }
        // Gather also picks up loose goods. Never substitute a nearby drop for
        // a plant that has disappeared since the order was issued.
        if matches!(order.kind, Kind::Chop | Kind::Gather | Kind::Harvest) {
            if designated::target(map, order).is_none()
                || order.kind == Kind::Gather && crate::town_fish::river::find(map, at).is_some()
            {
                continue;
            }
        } else if !work::is_site_work(order.kind) || !work::valid(map, order) {
            continue;
        }
        designated::direct(map, index, order.at, Some(order.kind));
    }
}

pub(crate) fn direct(
    map: &mut Map,
    index: usize,
    at: [i32; 2],
    kind: Option<crate::settlement::Kind>,
) -> String {
    let drafted = map.objects.get(index)
        .and_then(|object| object.person.as_ref())
        .is_some_and(|person| person.drafted);
    designated::direct(map, index, at, if drafted { None } else { kind })
}

pub(crate) fn walk_floor(map: &mut Map, actor: usize, index: usize) -> String {
    let at = crate::settlement::work::anchor(map, &map.objects[index]);
    designated::direct_to(map, actor, at, None, Some(index))
}

/// Drafting cancels work and equips gear the villager already owns.
pub(crate) fn toggle_draft(map: &mut Map, index: usize) -> Option<bool> {
    let object = map.objects.get(index)?;
    if object.kind != "Villager" || object.dead() || object.undead() {
        return None;
    }
    let current = object.person.as_ref()?;
    if current.controlled {
        return None;
    }
    let mut person = map.objects[index].person.take()?;
    person.cancel();
    person.drafted = !person.drafted;
    if person.drafted {
        designated::drop_cargo(map, &mut person);
        person.gesture = None;
        person.treating = false;
        raids::arm(&mut person);
    } else {
        raids::stow_draft_gear(&mut person);
    }
    let drafted = person.drafted;
    map.objects[index].person = Some(person);
    Some(drafted)
}
#[path = "life/needs.rs"]
mod needs;
#[path = "life/roof.rs"]
mod roof;
pub(crate) use roof::RainCover;
use crate::{town_fauna as fauna, town_storage as storage};
use needs::Needs;
pub(crate) use needs::sow_zone;
pub(crate) use needs::{seat_at, seat_tile};
fn work(o: &Object) -> Option<Job> {
    if o.dead()
        || o.harvest.as_ref().is_some_and(|s| s.fall > 0.)
        || o.group != 0
        || o.level != 0
        || o.elevation != 0.
    {
        return None;
    }
    Some(Job {
        at: o.pos(),
        action: match o.kind.as_str() {
            kind if crate::capabilities::has(kind, "fell") => Chop,
            _ if crate::settlement::animals::prey(o) => Hunt,
            "Grain" if o.work_order == Some(0.) => Plant,
            "Grain" if o.work_order.unwrap_or(1.) >= 1. => Harvest,
            "Grain"
                if o.work_order
                    .is_some_and(|g| g >= 0.33 && o.tended == 0 || g >= 0.67 && o.tended == 1) =>
            {
                Tend
            }
            _ => return None,
        },
    })
}
fn meal_value(item: usize) -> f32 {
    let default = match item {
        crate::inventory::APPLE => 30.,
        crate::inventory::EGG => 12.,
        crate::inventory::BREAD => 80.,
        crate::inventory::COOKED_MEAT => 90.,
        crate::inventory::BERRIES..=crate::inventory::BLACKBERRIES => 18.,
        _ => 65.,
    };
    crate::items::PICKUP_KEYS.get(item).map_or(default, |key| {
        crate::templates::number(key, "hunger_restore", default)
    })
}
#[cfg(test)]
fn finish(m: &mut Map, p: &mut Person, j: Job) -> Option<usize> {
    let mut routes = Routes::default();
    routes.rebuild(m, 0);
    finish_with_routes(m, p, j, &routes)
}

// Older field plots and wild grain use the ten-unit work bag.
fn next_grain(m: &Map, p: &mut Person, routes: &Routes, last: Job) {
    if p.controlled || p.drafted || p.stay { return; }
    let wild = last.action == Camp(watch::Task::WildGrain);
    let yield_count = if wild { 3 } else { 5 };
    let here = tile(p.position);
    if p.bag.iter().sum::<u32>() + yield_count <= 10 && !p.sleep_time(m)
        && p.hunger.min(p.energy).min(p.needs.water) > 15.
        && (wild || p.needs.priorities[1] != 0 && p.permits(Harvest))
    {
        let taken: HashSet<_> = m.objects.iter().filter_map(|o| o.person.as_ref()?.job().map(|j| j.at)).collect();
        let mut ready: Vec<_> = m.objects.iter().filter(|o| o.kind == "Grain"
            && o.work_order.is_none() == wild && !o.zone_crop && !o.decor
            && o.pos() != last.at && (o.pos() - last.at).length_squared() <= 64
            && !taken.contains(&o.pos()) && !crate::settlement::forbidden(m, o.pos().to_array())
            && !crate::settlement::in_growing_zone(m, o.pos().to_array())
            && work(o).is_some_and(|j| j.action == Harvest)).map(Object::pos).collect();
        ready.sort_by_key(|at| (*at - here).length_squared());
        for at in ready {
            let job = Job { action: last.action, at };
            if let Some(path) = routes.find(m, p.position, job) {
                p.assign(job);
                p.path = path;
                return;
            }
        }
    }
    for at in storage::destinations(m, here, p.bag) {
        if m.colony.watch_mode && at != IVec2::from_array(m.colony.store)
            && (p.bag[0] > 0 || p.bag[2] > 0
                || !m.objects.iter().any(|o| o.kind == "Chest" && o.relocate_to.is_none() && o.contains(at))) {
            continue;
        }
        let job = Job { action: Haul, at };
        if let Some(path) = routes.find(m, p.position, job) {
            p.assign(job);
            p.path = path;
            return;
        }
    }
}

fn finish_with_routes(m: &mut Map, p: &mut Person, j: Job, routes: &Routes) -> Option<usize> {
    if let Clinic(task) = j.action {
        let issued = p.issued;
        p.cancel();
        medicine::finish(m, p, routes, task, j.at);
        if issued && medicine::task(p).is_some() {
            p.issued = true;
        }
        return None;
    }
    if let Camp(task) = j.action {
        p.cancel();
        if task==watch::STONE {
            let index=m.objects.iter().position(|o|o.kind=="Rock" && o.group==0 && o.pos()==j.at)?;
            if (tile(p.position)-j.at).length_squared()>1{return None;}
            let mut f=crate::Fighter::new(0.);
            p.equipment.apply(&mut f);
            f.store(crate::inventory::ROCK,4,None,0)?;
            p.equipment.sync(&f);
            return Some(index);
        }
        if task==watch::Task::WildGrain {
            let index=m.objects.iter().position(|o| o.kind=="Grain" && o.pos()==j.at && o.work_order.is_none())?;
            p.bag[1]+=3;
            next_grain(m, p, routes, j);
            p.equipment.work_use(crate::inventory::BASKET);
            return Some(index);
        }
        watch::finish(m,p,j.at,task);
        return None;
    }
    if let Cook { station } | Craft { station } = j.action {
        cooking::finish(m, p, station);
        return None;
    }
    // Stockpile unloading also handles fruit held in the worker's real pack.
    // The generic cargo handler cancels before checking for stock_carry.
    if matches!(j.action, Haul | UnloadStockpile) && !p.harvest_load.is_empty() {
        designated::deliver_harvest(m, p, routes, j);
        return None;
    }
    if designated::handles(j.action) {
        let (done, removed) = designated::finish(m, p, j, routes);
        if done && let Some(skill) = j.action.skill() {
            if let Some(id)=tools::required(j.action,p) {p.equipment.work_use(id);}
            p.skills[skill] = (p.skills[skill] + 1).min(20);
        }
        return removed;
    }
    if j.action == HarvestGrowing {
        if designated::finish_field(m, p, routes, j) {
            p.equipment.work_use(crate::inventory::SICKLE);
            p.skills[1] = (p.skills[1] + 1).min(20);
        }
        return None;
    }
    if let Some(action) = j.action.crop() {
        p.cancel();
        let mut seed_pack = None;
        if action == crate::settlement::CropWork::Sow {
            let Some(seed) = crate::settlement::sow_seed(m, j.at.to_array()) else {
                return None;
            };
            let mut fighter = crate::Fighter::new(0.);
            p.equipment.apply(&mut fighter);
            if fighter.carried(&[seed]).is_none() {
                return None;
            }
            seed_pack = Some(fighter);
        }
        if !crate::settlement::forbidden(m,j.at.to_array())
            && crate::settlement::finish_crop(m,j.at.to_array(),action)
        {
            if let Some(fighter) = seed_pack {
                p.equipment.sync(&fighter);
            }
            if let Some(id)=tools::required(j.action,p){p.equipment.work_use(id);}
            p.skills[1] = (p.skills[1] + 1).min(20);
        }
        return None;
    }
    if let Some(id) = p.animal_order {
        p.cancel();
        let first = m.drops.len();
        let (done, removed) = crate::settlement::animals::finish(m, id);
        if done && matches!(j.action, HuntMarked | SlaughterMarked) {
            tools::hunt_use(p);
            designated::collect_kill(m, p, first, j.at);
        }
        if done && let Some(skill) = j.action.skill() {
            p.skills[skill] = (p.skills[skill] + 1).min(20);
        }
        return removed;
    }
    if j.action == Walk && p.torch_target.is_some() {
        context::torch::finish(m,p);
    }
    let follow = p.actions.front().map(|a| a.task);
    let issued = p.issued;
    let bed_comfort = (j.action == Rest && p.path.is_empty() && p.bed.is_some())
        .then(|| roof::bed_comfort(m, p));
    p.cancel();
    let mut remove = None;
    match j.action {
        Rest => {
            needs::satisfy(m, p, j);
            if let Some(comfort) = bed_comfort {
                p.needs.comfort = comfort;
            }
        }
        Chop | Hunt | Plant | Harvest | Tend => {
            if j.action == Hunt && p.eel_hunt.is_some() {
                fishing::finish_hunt(m, p, j, routes);
                return None;
            }
            let i = m.objects.iter().position(|o| work(o) == Some(j))?;
            match j.action {
                Chop => {
                    if !p.equipment.work_use(0) {return None}
                    crate::town_harvest::fell_for_stockpile(&mut m.objects[i],p.heading);
                }
                Hunt => {
                    tools::hunt_use(p);
                    let first = m.drops.len();
                    crate::town_harvest::wild_products(m, i);
                    designated::collect_kill(m, p, first, j.at);
                    remove = Some(i);
                }
                Tend => m.objects[i].tended += 1,
                Harvest => {
                    if p.equipment.weapon==crate::inventory::SICKLE {p.equipment.work_use(crate::inventory::SICKLE);}
                    p.bag[1] += u32::from(crate::town_harvest::GRAIN_YIELD);
                    m.objects[i].work_order = Some(0.);
                    m.objects[i].tended = 0;
                    next_grain(m, p, routes, j);
                }
                _ => {
                    let mut f=crate::Fighter::new(0.);
                    p.equipment.apply(&mut f);
                    if f.carried(&[crate::inventory::WHEAT_SEED]).is_none()
                        || !f.work_use(tools::required(Plant,p)?){return None;}
                    p.equipment.sync(&f);
                    m.objects[i].work_order = Some(0.001);
                }
            }
        }
        Track => {
            let first = m.drops.len();
            let yield_count = fauna::hunt(m, j.at, p.wild());
            if yield_count == 0 {
                return None;
            }
            tools::hunt_use(p);
            crate::town_harvest::product(m, p.position, crate::inventory::MEAT, yield_count as u16, 0);
            m.drops[first..].rotate_right(1);
            designated::collect_kill(m, p, first, j.at);
        }
        Haul if designated::returning(p) => designated::finish_return(m, p, j.at),
        Haul => storage::deposit(m, j.at, &mut p.bag),
        Eat => {
            let cooked_drop = (p.hunger<100. && (tile(p.position)-j.at).length_squared()<=1).then(|| m.drops.iter().position(|d| {
                d.valid() && d.embedded.is_none() && !crate::items::spoiled(d.loot.item,d.loot.wear) && d.loot.qty > 0 && diet::cooked(d.loot.item) && tile(Vec3::from_array(d.at)) == j.at
            })).flatten();
            if let Some(index) = cooked_drop {
                let item = m.drops[index].loot.item;
                m.drops[index].loot.qty -= 1;
                if m.drops[index].loot.qty == 0 { m.drops.remove(index); }
                p.eat_portion(item, 0);
            } else if !p.eat_carried_meal() && p.hunger < 100.
                && p.meal_policy() != diet::MealPolicy::CookedOnly
                && let Some(item) = storage::eat(m, j.at) {
                p.eat_portion(item, 0);
            }
        }
        Walk => p.delay = if issued { 6. } else { 2. },
        _ => needs::satisfy(m, p, j),
    }
    if matches!(j.action, Drink | Wash)
        && let Some(next) = follow
        && matches!((j.action, next.action), (Drink, Wash) | (Wash, Drink))
        && next.at == j.at
        && needs::source(m, j.at)
        && p.hunger.min(p.energy).min(p.needs.bladder) >= 18.
    {
        p.assign(next);
    }
    if let Some(i) = j.action.skill() {
        p.skills[i] = (p.skills[i] + 1).min(20);
    }
    remove
}

pub(crate) const WALK_SPEED: f32 = 2.0;
fn within_reach(m: &Map, pos: Vec3, at: IVec2) -> bool {
    pos.xz().distance(center(at)) <= 1.45
        && (m.tile(at.x, at.y).height as f32 * 0.25 - pos.y).abs() < 0.8
}

pub fn manual(
    t: &mut Town,
    index: usize,
    pos: Vec3,
    at: IVec2,
    execute: bool,
) -> Option<&'static str> {
    let m = &mut t.map;
    let Some(p) = m.objects.get(index).and_then(|o| o.person.as_ref()) else {
        return None;
    };

    if !within_reach(m, pos, at) {
        return None;
    }
    let self_care = [(p.needs.water, Drink), (p.needs.hygiene, Wash)]
        .into_iter()
        .filter(|(v, _)| *v < 65.)
        .find_map(|(_, action)| {
            needs::choices(m, p, action)
                .into_iter()
                .find(|j| j.at == at)
        });
    let job = if needs::toilet_at(m, at) {
        if !privy::ready(m, index, pos, at) { return None; }
        if p.privy_at() == Some(at) { return Some(Privy.label()); }
        Some(Job { action: Privy, at })
    } else if needs::seat_at(m, at).is_some() && !fauna::mounted(m, index) {
        if p.seated_at() == Some(at) {
            if execute {
                m.objects[index].person.as_mut().unwrap().cancel();
            }
            return Some("Stand up");
        }
        Some(Job { action: Sit, at })
    } else if self_care.is_some() {
        self_care
    } else if p.bag != [0; 3]
        && let Some(at) = storage::destinations(m, tile(pos), p.bag)
            .into_iter()
            .find(|v| *v == at)
    {
        Some(Job { action: Haul, at })
    } else {
        m.objects
            .iter()
            .filter_map(work)
            .find(|j| !matches!(j.action, Hunt | Track | Chop) && j.at == at)
    };
    let j = job?;
    if execute {
        let p = m.objects[index].person.as_mut().unwrap();
        p.assign(j);
    }
    Some(if j.action == Sit {
        "Sit"
    } else {
        j.action.label()
    })
}

#[path = "nav.rs"]
mod nav;
#[path = "life/beds.rs"]
pub(crate) mod beds;
#[path = "defense/raids.rs"]
mod raids;
pub(crate) use raids::populate_regions;
#[path = "defense/breach.rs"]
mod breach;
#[path = "triage.rs"]
mod triage;
#[path = "medicine.rs"]
pub(crate) mod medicine;
#[path = "medical_ui.rs"]
mod medical_ui;
pub(crate) use nav::Routes;
fn plan(
    m: &Map,
    p: &mut Person,
    r: &Routes,
    taken: &HashSet<IVec2>,
    n: usize,
    fish: &[fishing::Target],
) {
    if designated::continue_haul(m,p,r) { return; }
    if p.stock_carry.is_none() && r.return_to_bank(m, p) { return; }
    // Compare the next available jobs on the same scale in both planners.
    // A blocked job at an earlier rank must let the worker fall through.
    let watch_mode = m.colony.watch_mode;
    if watch_mode && watch::personal(m, p, r, taken) { return; }
    if !watch_mode && m.colony.fauna.wilderness && watch::retreat(m, p, r) { return; }
    let jobs = if watch_mode { Vec::new() } else {
        needs::schedule_with_routes(m, p, taken, Some(r))
    };
    let night = p.sleep_time(m);
    if !watch_mode {
        for &j in &jobs {
            if p.work_rank(j).is_some() { continue; }
            if j.action == Privy && taken.contains(&j.at) { continue; }
            if start_scheduled(m, p, r, j) { return; }
        }
        if night { p.delay = 1.; return; }
    }
    let mut stations = 0;
    for rank in 1..=3 {
        p.planning_rank = rank;
        let assigned = ranked_work(m, p, r, taken, fish, &jobs, &mut stations, rank);
        p.planning_rank = 0;
        if assigned { return; }
        if night { break; }
    }
    if night { return; }
    if watch_mode {
        watch::idle(m, p, r, taken);
        return;
    }
    // Outside founder settlements, idle villagers can stroll between player projects.
    let seed = (m.colony.minutes as usize / 5 + n * 17) % 49;
    let wander = Job {
        action: Walk,
        at: ivec2(p.origin[0], p.origin[1]) + ivec2(seed as i32 % 7 - 3, seed as i32 / 7 - 3),
    };
    if let Some(path) = r.find(m, p.position, wander) {
        p.assign(wander);
        p.path = path;
    } else {
        p.delay = 1.5;
    }
}

fn ranked_work(
    m: &Map, p: &mut Person, r: &Routes, taken: &HashSet<IVec2>, fish: &[fishing::Target],
    jobs: &[Job], stations: &mut u8, rank: u8,
) -> bool {
    if !p.sleep_time(m) {
        if p.care.doctor == rank && medicine::rounds(m, p, r, false) { return true; }
        if captivity::plan(m, p, rank) || medicine::fuel(m, p, r, taken) { return true; }
    }
    if m.colony.watch_mode {
        watch::assign(m, p, r, taken, fish);
        if p.job().is_some() { lighting::camp_supplies(m, p, r); return true; }
        return p.custody.busy();
    }
    if build_now::plan(m, p, r, taken)
        || cooking::plan(m, p, r, stations, rank)
        || designated::mining_pass(m, p, r, taken, rank)
        || relocation::plan(m, p, r)
        || animal_work::plan(m, p, r, taken)
        || fishing::hunt_scheduled(m, p, r, fish)
        || designated::plan(m, p, r, taken, rank)
        || plan_crop(m, p, r, taken)
        || fishing::scheduled(m, p, r, fish)
    {
        return true;
    }
    jobs.iter().any(|&j| p.work_rank(j) == Some(rank) && start_scheduled(m, p, r, j))
}

fn start_scheduled(m: &Map, p: &mut Person, r: &Routes, j: Job) -> bool {
    if j.action == Rest {
        p.assign(j);
        if let Some((bed, path)) = r.bed(m, p.position, p.bed_resident) {
            p.bed = Some(bed);
            p.path = path;
        }
        return true;
    }
    if (j.action == Eat && p.has_food() || matches!(j.action, Play | Sit))
        && j.at == tile(p.position)
    {
        p.assign(j);
        return true;
    }
    let Some((supplies, from)) = tools::trip(m, p, r, j.action) else { return false };
    let Some(path) = r.find(m, from, j) else { return false };
    p.assign(j);
    if let Some(action) = match j.action {
        Drink if p.needs.hygiene < 30. => Some(Wash),
        Wash if p.needs.water < 30. => Some(Drink),
        _ => None,
    } {
        p.actions.push(Job { action, at: j.at }, action.seconds());
    }
    supplies.start(p, path);
    true
}

fn crop_action(task: crate::settlement::CropWork) -> Action {
    use crate::settlement::CropWork;
    match task {
        CropWork::Sow => SowGrowing,
        CropWork::Tend => TendGrowing,
        CropWork::Harvest => HarvestGrowing,
    }
}

fn assign_crop(m:&Map,p:&mut Person,routes:&Routes,job:Job)->Result<(),String>{
    try_crop(m,p,routes,job,&mut [false;crate::inventory::SEEDS.len()])
}

fn try_crop(m:&Map,p:&mut Person,routes:&Routes,job:Job,missing:&mut [bool;crate::inventory::SEEDS.len()])->Result<(),String>{
    if crate::settlement::forbidden(m, job.at.to_array()) {
        return Err("This plot is forbidden".into());
    }
    let mut route = tools::SupplyRoute::default();
    let mut from = p.position;
    if job.action == SowGrowing {
        let seed = crate::settlement::sow_seed(m, job.at.to_array()).ok_or("No crop selected")?;
        let mut fighter = crate::Fighter::new(0.);
        p.equipment.apply(&mut fighter);
        let mut need=Vec::new();
        if fighter.clone().carried(&[seed]).is_none() {need.push(seed);}
        if let Some(id)=tools::required(job.action,p) && !tools::has_tool(p,id){need.push(id);}
        if lighting::needs(m,p,job.action) && let Some(trip)=tools::light_trip_with(m,p,routes,&need) {
            (route, from) = trip;
        } else if !need.is_empty() {
            (route, from) = tools::prepare_for_work(m, routes, from, &mut fighter, &need)
                .ok_or_else(|| {
                    missing[crate::inventory::SEEDS.iter().position(|&k|k==seed).unwrap()]=true;
                    format!("Need reachable {} and a hoe or digging stick",crate::items::NAMES[seed])
                })?;
        }
    } else if lighting::needs(m,p,job.action) && let Some(trip)=tools::light_trip_with(m,p,routes,&[]) {
        (route, from) = trip;
    }
    let path = routes.find(m, from, job).ok_or("No route to plot")?;
    let area = (job.action == HarvestGrowing)
        .then(|| designated::field_collection(m, p, job.at)).transpose()?;
    p.assign(job);
    p.collection = area;
    route.start(p, path);
    Ok(())
}

fn plan_crop(m: &Map, p: &mut Person, routes: &Routes, taken: &HashSet<IVec2>) -> bool {
    use crate::settlement::CropWork;
    if !p.allows(p.needs.priorities[1]) {
        return false;
    }
    let here = tile(p.position);
    let mut tasks: Vec<_> = crate::settlement::crop_jobs(m)
        .filter(|job| !taken.contains(&IVec2::from_array(job.at)))
        .collect();
    tasks.sort_by_key(|job| {
        let priority = match job.action {
            CropWork::Harvest => 0,
            // Establish the extension before recycling the nearest tilled rows.
            CropWork::Sow if job.new_ground => 1,
            CropWork::Tend => 2,
            CropWork::Sow => 3,
        };
        (priority, (IVec2::from_array(job.at) - here).length_squared())
    });
    // The same worker and supply stops apply across all cells of a crop.
    // Avoid probing every empty plot again after a failed supply search.
    let mut missing = [false; crate::inventory::SEEDS.len()];
    for task in tasks {
        let seed = (task.action==CropWork::Sow)
            .then(||crate::settlement::sow_seed(m,task.at)).flatten();
        if seed.is_some_and(|id|missing[crate::inventory::SEEDS.iter().position(|&k|k==id).unwrap()]) {continue;}
        let action = crop_action(task.action);
        let job = Job { at: IVec2::from_array(task.at), action };
        if try_crop(m,p,routes,job,&mut missing).is_ok(){return true;}
    }
    false
}

pub(crate) fn sleep(m: &mut Map, index: usize, bed: usize, position: Vec3) -> bool {
    if beds::sleep_denial(m, index, bed).is_some() {
        return false;
    }
    let Some(p) = m.objects[index].person.as_mut() else {
        return false;
    };
    p.controlled = true;
    p.assign(Job {
        action: Rest,
        at: tile(position),
    });
    p.bed = Some(bed);
    p.position = position;
    p.pace = 0.;
    true
}

pub(crate) fn tick(
    mut town: ResMut<Town>,
    menu: Res<Menu>,
    mut edit: ResMut<Edit>,
    time: Res<Time>,
    mut routes: Local<Routes>,
    lights: Query<
        (
            &GlobalTransform,
            Option<&crate::town_light::Source>,
            Option<&PointLight>,
        ),
        Or<(With<crate::town_light::Source>, With<PointLight>)>,
    >,
    fish: Query<(
        &crate::town_fish::Catch,
        &GlobalTransform,
        Option<&crate::town_fish::Perched>,
        &InheritedVisibility,
    )>,
    mut fishing_targets: Local<Vec<fishing::Target>>,
    mut watch_clock: Local<(u8, f64)>,
) {
    let t = &mut *town;
    if !t.active || t.choosing_map || t.editor_only || menu.open || edit.moving_objects() || t.map.colony.storage.open {
        *watch_clock = (0, 0.);
        return;
    }
    let _timing = crate::frame_stats::measure(crate::frame_stats::Work::Colony);
    let _phase = crate::frame_stats::phase(1);
    if fauna::awaken(&mut t.map) {
        t.revision += 1;
    }
    routes.lights.clear();
    if t.map.colony.waves.enabled {
        routes
            .lights
            .extend(lights.iter().filter_map(|(tr, src, light)| {
                Some((
                    tr.translation().xz(),
                    src.map(|s| s.1).or_else(|| light.map(|l| l.range))?,
                ))
            }));
    }
    fishing_targets.clear();
    fishing_targets.extend(
        fish.iter()
            .filter(|(_, _, _, visible)| visible.get())
            .filter_map(|(&fish, transform, _, _)| {
                fishing::Target::new(fish, transform.translation())
            }),
    );
    let before = t.map.colony.fish_growth_days;
    let speed = t.map.colony.speed.min(20);
    if speed >= 10 {
        // Accumulate fractional ticks instead of rounding up every rendered frame.
        // Keep transient debt, but never chain a long frame into unbounded catch-up.
        let start = std::time::Instant::now();
        if watch_clock.0 != speed {
            *watch_clock = (speed, 0.);
        }
        watch_clock.1 = (watch_clock.1 + time.delta_secs_f64().min(0.1) * f64::from(speed)).min(2.);
        while watch_clock.1 >= 0.1 {
            advance_elapsed(t, &mut edit, &mut routes, 0.1, false, &fishing_targets);
            watch_clock.1 -= 0.1;
            if start.elapsed() >= std::time::Duration::from_millis(14) {
                break;
            }
        }
    } else {
        *watch_clock = (0, 0.);
        advance_clock(t, &mut edit, &mut routes, time.delta_secs(), &fishing_targets);
    }
    let elapsed = ((t.map.colony.fish_growth_days-before)*f64::from(DAY_SECONDS)) as f32;
    let lure = edit.player.as_ref().and_then(|p|p.lure_motion()).map(|(c,_,_)|c.key);
    let swimmers = fish.iter().map(|(c, _, perch, _)| {
        (c.key, c.rod_target() || perch.is_some_and(|p| p.0))
    });
    fauna::creatures::tick_water(&mut t.map, swimmers, elapsed, lure);
    fauna::traits::assign(&mut t.map);
}

fn advance_clock(
    t: &mut Town,
    edit: &mut Edit,
    routes: &mut Routes,
    delta: f32,
    fish: &[fishing::Target],
) {
    let sleeping = edit.player.as_ref().is_some_and(|v| v.sleeping(&t.map));
    let rate = if sleeping {
        30.
    } else {
        t.map.colony.speed.min(20) as f32
    };
    advance_elapsed(t, edit, routes, delta.min(0.1) * rate, sleeping, fish);
}

fn advance_elapsed(
    t: &mut Town,
    edit: &mut Edit,
    routes: &mut Routes,
    elapsed: f32,
    sleeping: bool,
    fish: &[fishing::Target],
) {
    // Keep path following, crops and needs in sync with the clock.
    let settlement = t.game_only;
    let steps = if sleeping || settlement {
        (elapsed / 0.1).ceil().max(1.) as usize
    } else {
        1
    };
    if settlement {
        if let Some(run) = &mut edit.watch_run { run.speed(t.map.colony.speed); }
        if elapsed <= 0. { return; }
        let seconds = t.map.colony.fish_growth_days * f64::from(DAY_SECONDS);
        let starting = !t.map.colony.watch_mode && (edit.watch || t.map.colony.founder_settlement());
        if starting {
            watch::prepare_camp(&mut t.map);
            t.revision += 1;
        }
        if starting || seconds == 0. || (seconds / 2.).floor() < ((seconds + f64::from(elapsed)) / 2.).floor() {
            watch::weather(t);
            if t.map.colony.watch_mode { watch::plan(t); }
        }
    }
    for _ in 0..steps {
        simulate_with_fish(t, edit, routes, elapsed / steps as f32, fish);
        if let Some(run) = &mut edit.watch_run {
            let _record = crate::frame_stats::measure(crate::frame_stats::Work::Record);
            run.observe(t);
        }
    }
}

#[cfg(test)]
pub(crate) fn test_advance(t: &mut Town, edit: &mut Edit, frames: usize) {
    let mut routes = Routes::default();
    for _ in 0..frames {
        advance_clock(t, edit, &mut routes, 0.1, &[]);
    }
}

#[cfg(test)]
fn simulate(t: &mut Town, edit: &mut Edit, routes: &mut Routes, dt: f32) {
    simulate_with_fish(t, edit, routes, dt, &[]);
}

fn simulate_with_fish(
    t: &mut Town,
    edit: &mut Edit,
    routes: &mut Routes,
    dt: f32,
    fish: &[fishing::Target],
) {
    t.refresh_rain_cover();
    crate::town_rooms::refresh(&mut t.map, t.revision);
    crate::town_fire::advance(t,dt);
    crate::town_health::advance(&mut t.map,dt);
    let m = &mut t.map;
    let changed = routes.revision != Some(t.revision);
    if changed {
        lighting::check_support(m);
        routes.rebuild(m, t.revision);
    }
    let mut completions = Vec::new();
    let mut people = Vec::new();
    let mut taken = HashSet::new();
    let mut meet = HashSet::new();
    for (i, o) in m.objects.iter_mut().enumerate() {
        // Credit each corpse once before raid cleanup, including roaming packs.
        if o.kind == "Villager" {
            people.push(i);
            if let Some(j) = o.person.as_ref().and_then(|p| p.job())
                && j.action == Chat
            {
                meet.insert(j.at);
            }
            if let Some(j) = o.person.as_ref().and_then(|p| p.job())
                && matches!(
                    j.action,
                    Camp(_) | Privy | Chop | Hunt | Harvest | Plant | Tend | Track | Feed | HuntMarked | TameMarked | SlaughterMarked | SiteWork(_)
                        | BuildAt | FellMarked | GatherMarked | PickMarked | TakeLoose | LoadStockpile | UnloadStockpile
                        | SowGrowing | TendGrowing | HarvestGrowing
                )
            {
                taken.insert(j.at);
            }
        } else if crate::settlement::is_crop(&o.kind) {
            needs::grow(o, dt);
        }
    }
    fauna::reserve_all(m, &taken);
    if m.colony.fauna.wilderness {
        if routes.footing_index.as_ref().is_none_or(|x|x.len!=m.objects.len()){
            routes.footing_index=Some(std::sync::Arc::new(fauna::FootingIndex::new(m)));
        }
        m.footing_index=routes.footing_index.clone();
    }
    crate::town_pack::book::kitchen::advance_racks(m, dt);
    fauna::tick(m, dt);
    fauna::advance_creatures(m, &taken, dt);
    m.footing_index=None;
    let now = m.colony.minutes;
    let wave_arena = false;
    let end = now + dt * (1440. / DAY_SECONDS);
    for hour in (now / 60.) as u32 + 1..=(end / 60.) as u32 {
        crate::town_storage::age_supplies(m, hour % 12 == 0);
    }
    m.colony.minutes = end.rem_euclid(1440.);
    let season = (m.colony.fish_growth_days / 3.).floor();
    let previous_day = m.colony.fish_growth_days;
    m.colony.fish_growth_days += f64::from(dt) / f64::from(DAY_SECONDS);
    if t.game_only
        && previous_day.floor()<m.colony.fish_growth_days.floor(){
        watch::migrate(m,m.colony.fish_growth_days as usize);
    }
    fauna::arrivals::advance(m, previous_day, m.colony.fish_growth_days);
    if (m.colony.fish_growth_days / 3.).floor() > season {
        crate::town_fish::breed(m);
    }
    let (mut removed, resized) = crate::town_harvest::advance_growth(m, dt);
    if resized {
        t.revision += 1;
    }
    if raids::tick(m, edit, routes, dt, changed, &mut removed) {
        t.revision += 1;
        let wave = m.colony.waves.night;
        t.notice = match m.objects.last().and_then(|o| o.person.as_ref()?.arena_name()) {
            Some(name) => format!("Wave {wave}   Â·   {name}"),
            None => format!("Zombie wave {wave}"),
        };
    }
    if m.colony.waves.enabled {
        removed.extend(m.objects.iter().enumerate().filter_map(|(i, o)| (o.breach_hits >= 3).then_some(i)));
    }
    if people.is_empty() && removed.is_empty() {
        edit.sync_herd(&mut m.colony.fauna);
        edit.dirty |= dt > 0.;
        return;
    }
    if t.game_only
        && (m.colony.founder_settlement() || edit.watch) && dt > 0.
    {
        if visitors::tick(m, routes, dt, &mut removed) {
            t.revision += 1;
        }
        if let Some(message) = captivity::tick(m, routes, dt, changed) {
            t.notice = message;
        }
        if let Some(message) = bandits::tick(m, routes, edit, dt, changed) {
            t.notice = message;
            t.revision += 1;
        }
    }
    if changed {
        // Keep reservations for work that survives a navigation rebuild.
        taken = m.objects.iter().filter_map(|o| {
            let person = o.person.as_ref()?;
            let job = person.job()?;
            (!person.harvest_load.is_empty() || person.bag[1] > 0 && matches!(job.action, Harvest | Camp(watch::Task::WildGrain))
                || matches!(job.action, BuildAt | LoadStockpile | TakeLoose | Camp(watch::Task::MarkStockpile | watch::Task::MarkField))
                || ((person.issued || person.requested || person.controlled) && taken.contains(&job.at)))
                .then_some(job.at)
        }).collect();
    }
    designated::prune_collections(m);
    if dt > 0. && !m.colony.requests.is_empty() {
        let requests = std::mem::take(&mut m.colony.requests);
        if !edit.watch {
            let occupied = t.crafting_actor.or_else(|| t.items_open.then_some(t.selected).flatten());
            dispatch::start(m, routes, &mut taken, &people, occupied, fish, requests);
        }
    }
    let marked_haul: HashSet<_> = m.plan.orders.iter()
        .filter(|o| matches!(o.kind, crate::settlement::Kind::Haul | crate::settlement::Kind::Collect(_)))
        .map(|o| o.at)
        .collect();
    for (n, i) in people.into_iter().enumerate() {
        if m.objects[i].person.as_ref().is_some_and(|p| p.traveler || p.custody.busy()) { continue; }
        if m.objects[i].undead() {
            continue;
        }
        if m.objects[i].dead() {
            if let Some(mut p) = m.objects[i].person.take() {
                designated::drop_cargo(m, &mut p);
                p.cancel();
                p.pace = 0.;
                m.objects[i].person = Some(p);
            }
            continue;
        }
        let saved = m.objects[i].person.take();
        let o = &m.objects[i];
        let built_in_staff = crate::town_species::of(o).built_in_staff;
        let mut p = saved.unwrap_or_else(|| {
            let mut person = Person::new(m, o, n);
            person.equipment.outfit(n % 3);
            Box::new(person)
        });
        if built_in_staff {
            p.equipment.ready_staff();
        }
        if p.origin != anchor(o) {
            let fresh = Person::new(m, o, n);
            p.position = fresh.position;
            p.heading = fresh.heading;
            p.origin = fresh.origin;
            p.cancel();
        }
        let dt = if (t.items_open && t.selected == Some(i) || t.crafting_actor == Some(i)) && p.contestant.is_none() {
            0.
        } else {
            dt
        };
        if let Some((drink, u)) = p.gesture {
            let u = u + dt / 1.8;
            p.gesture = (u < 1.).then_some((drink, u));
        }
        if !p.sleep_time(m) {
            p.rested_this_shift = false;
        }
        p.decay(dt, wave_arena, crate::town_rooms::benefits(m, p.position));
        let smell = privy_odor(m, p.position);
        p.needs.comfort = (p.needs.comfort - 0.4 * smell * dt).max(0.);
        // Contestants share pawn upkeep. Match AI supplies their movement and goals.
        if p.contestant.is_some_and(|seat| seat != 0) {
            p.treating = false;
            m.objects[i].person = Some(p);
            if dt > 0. && triage::treat(&mut m.objects[i], dt) {
                m.objects[i].person.as_mut().unwrap().pace = 0.;
            } else {
                crate::town_health::reset_auto_care(&mut m.objects[i]);
            }
            continue;
        }
        if edit
            .player
            .as_ref()
            .is_some_and(|v| v.index == i && v.speed > 3.5)
        {
            p.needs.fun = (p.needs.fun + dt * 0.9).min(100.);
        }
        p.pace = 0.;
        if dt > 0. {
            p.door = None;
        }
        let player = edit.player.as_ref().filter(|v| v.index == i);
        // A loaded graph starts without a revision. A map edit still invalidates
        // subsequent routes, but the first rebuild must preserve timed work.
        let resumed = std::mem::take(&mut p.resumed_work);
        let changed = changed && !resumed;
        if player.is_some() != p.controlled {
            p.cancel();
        } else if changed
            && !p.controlled
            && p.job().is_some_and(|j| j.action == BuildAt)
            && !((p.issued || p.requested) && !p.pickups.is_empty())
        {
            build_now::refresh(m, &mut p, routes);
        } else if changed && !p.controlled && p.job().is_some_and(|j| matches!(j.action, Relocate { .. })) {
            relocation::refresh(m, &mut p, routes);
        } else if changed && !p.controlled
            && let Some(job @ Job { action: Camp(watch::Task::MarkStockpile | watch::Task::MarkField), .. }) = p.job()
        {
            // Keep marking progress through unrelated map revisions.
            if watch::founding_job(m) != Some(job) {
                p.cancel();
            } else if !p.path.is_empty() {
                if let Some(path) = routes.find(m, p.position, job) { p.path = path; }
                else { p.cancel(); }
            }
        } else if changed && !p.controlled && !p.issued && let Some(job) = p.job()
            && (!p.harvest_load.is_empty() || p.bag[1] > 0 && matches!(job.action, Harvest | Haul | Camp(watch::Task::WildGrain)))
        {
            if let Some(path) = routes.find(m, p.position, job) { p.path = path; }
            else { p.cancel(); }
        } else if changed && !p.controlled && !p.issued && !p.requested && p.privy_at().is_none() {
            // A route rebuild invalidates a walk, but an occupied bed needs no route.
            if p.bed.is_some_and(|i| !m.objects.get(i).is_some_and(beds::is_bed)) {
                p.cancel();
            } else {
                // Idle workers have no path to invalidate. Preserve their pending
                // retry instead of waking the whole settlement on every edit.
                if p.job().is_some() || p.delay <= 0. || !m.colony.watch_mode {
                    p.replan_if_awake();
                }
            }
        }
        p.controlled = player.is_some();
        if p.controlled || p.stay {
            designated::drop_cargo(m, &mut p);
        }
        if p.job().is_some_and(|job| {
            job.action == Privy && (!needs::toilet_at(m, job.at) || changed && !p.issued && !p.path.is_empty())
                || !designated::valid(m, &p, job)
                || job.action == BuildAt && !build_now::valid(m, &p, job.at)
                || matches!(job.action, Cook { station } | Craft { station }
                    if !cooking::valid(m, &p, station))
                || matches!(job.action, Relocate { .. })
                    && (p.drafted || p.controlled || p.stay || !relocation::valid(m, job))
                || job.action.crop().is_some_and(|action| crate::settlement::crop_work(m,job.at.to_array()) != Some(action))
                || matches!(job.action, Plant | Tend | Harvest) && crate::settlement::in_growing_zone(m,job.at.to_array())
        }) {
            p.cancel();
        }
        // The simulation still updates needs and health while the player owns the action.
        if p.controlled || p.issued {
            p.care.resting = false;
            p.care.carried = false;
        } else if dt > 0. && !p.drafted && !p.stay && p.needs.water < 12. && p.equipment.take_water() {
            p.needs.water = 100.;
        } else if dt > 0. && !p.drafted && !p.stay {
            medicine::patient(m, i, &mut p, routes, dt);
        }
        // Leave time for the trip back from distant logging and hunting work.
        // Avoid abandoning drafted orders, carrying jobs, and urgent treatment.
        if dt > 0. && m.colony.watch_mode && !p.controlled && !p.issued && !p.drafted
            && !p.requested && !p.stay && p.needs.water < 20. && !p.care.resting
            && !p.defending && !p.treating && medicine::task(&p).is_none()
            && p.stock_carry.is_none() && p.harvest_load.is_empty() && !p.holds_furniture()
            && p.pickups.is_empty() && p.bag == [0; 3]
            && p.job().is_some_and(|j| p.work_rank(j).is_some() || j.action == Walk)
            && let Some((at, path)) = routes.watch_water(m, p.position)
        {
            designated::drop_cargo(m, &mut p);
            p.cancel();
            p.assign(Job { action: Drink, at });
            p.path = path;
        }
        if dt > 0. && p.autonomous_rest()
            && p.delay <= 0.
            && !watch::wake_for_need(m, &mut p, routes, &taken)
        {
            p.delay = 1.;
        }
        if p.issued || p.resting() || p.drafted || !triage::eligible(&m.objects[i], &p) {
            crate::town_health::reset_auto_care(&mut m.objects[i]);
            p.treating = false;
        } else if dt > 0. {
            // Treatment uses the same attached inventory as player care.
            m.objects[i].person = Some(p);
            if triage::treat(&mut m.objects[i], dt) {
                continue;
            }
            p = m.objects[i].person.take().unwrap();
            p.treating = false;
        }
        if let Some(v) = player {
            p.position = v.position;
            p.heading = v.heading;
            p.distance = v.distance;
            p.pace = (v.speed / WALK_SPEED).clamp(0., 1.);
            if let Some(j) = p.job()
                && p.position.xz().distance(center(j.at)) > 1.45
            {
                p.cancel();
            }
        } else if dt > 0.
            && !p.issued
            && !p.resting()
            && raids::defend(m, &mut p, routes, edit, dt)
        {
            m.objects[i].person = Some(p);
            continue;
        } else if !p.stay && m.objects[i].elevation == 0. && dt > 0. {
            if p.idle_searches > 0 && (p.hunger.min(p.needs.water).min(p.energy) < 30.
                || p.needs.bladder < 18. || !m.colony.watch_mode || !m.plan.orders.is_empty())
            {
                p.delay = p.delay.min(1.);
                p.idle_searches = 0;
            }
            p.delay -= dt;
            if !p.issued && p.care.doctor == 0 && p.job().is_some_and(|j| matches!(j.action, Clinic(t) if t.doctor())) {
                p.cancel();
            }
            // A role switched off must also stop autonomous travel to that work.
            // Finish actual cargo, rescue and explicit orders without losing items.
            if !p.issued && !p.requested && !p.controlled && !p.drafted
                && p.stock_carry.is_none() && p.harvest_load.is_empty() && !p.holds_furniture()
                && p.job().is_some_and(|j| {
                    p.work_rank(j) == Some(0)
                        && !(j.action == Hunt && p.eel_hunt.is_some() && fishing::swimming(m, &p))
                }) {
                p.cancel();
            }
            if p.fishing.is_some() && ((!p.issued && p.fish_priority == 0) || !fishing::can_continue(m, &p, i)) {
                p.cancel();
            }
            if p.eel_hunt.is_some() && !fishing::hunt_continue(m, &p, i, fish) {
                p.cancel();
            }
            if !p.drafted && !p.issued && p.job().is_none() && p.needs.water < 30. {
                crate::town_pack::drink_carried(&mut p);
            }
            let at = tile(p.position);
            if !p.drafted && !p.issued && meet.contains(&at)
                && p.job().is_none_or(|j| j.action == Walk)
                && p.hunger.min(p.needs.water) > 15.
            {
                p.cancel();
                p.delay = 0.4;
            }
            if !p.drafted && !p.issued && !p.requested
                && p.routine((m.colony.minutes / 60.) as usize) == 2
                && p.job().is_some_and(|job| p.work_rank(job).is_some())
            {
                designated::drop_cargo(m, &mut p);
                p.cancel();
            }
            animal_work::refresh(m, &mut p, routes);
            fishing::refresh_hunt(m, &mut p, routes, fish);
            escort::refresh(m, &mut p, routes, changed);
            if p.job().is_some() && !p.sleep_time(m) && p.can_do_custody()
                && (p.warden_priority > 0 || p.care.doctor > 0)
            {
                p.custody_check -= dt;
                if p.custody_check <= 0. {
                    p.custody_check = 2.;
                    let ceiling = p.job().and_then(|j| p.work_rank(j))
                        .unwrap_or_else(|| if matches!(p.job().map(|j| j.action), Some(Walk | Chat | Sit | Play)) { 4 } else { 1 });
                    if (1..ceiling).any(|rank| captivity::plan(m, &mut p, rank)) {
                        m.objects[i].person = Some(p);
                        continue;
                    }
                }
            }
            if medicine::respond(m, &mut p, routes, dt) {
                taken.insert(p.job().unwrap().at);
            }
            if !p.issued && !p.requested && m.inside(at)
                && !p.care.resting && medicine::task(&p).is_none()
                && designated::interrupt_for_haul(m, &mut p, routes, &taken, &marked_haul, dt)
            {
                taken.insert(p.job().unwrap().at);
            }
            if !p.drafted && p.job().is_none() && p.delay <= 0. && m.inside(at) {
                let targets = if fauna::mounted(m, i) || fauna::cart_seated(m, i) {
                    &[]
                } else {
                    fish
                };
                let _jobs = crate::frame_stats::measure(crate::frame_stats::Work::Jobs);
                let continuing_order = p.issued && designated::continue_haul(m, &mut p, routes);
                if !continuing_order && !medicine::plan(m, &mut p, routes, &taken) {
                    plan(m, &mut p, routes, &taken, n, targets);
                }
                if !designated::returning(&p) && p.job().is_none_or(|job| job.action != UnloadStockpile) {
                    designated::drop_cargo(m, &mut p);
                }
                if let Some(j) = p.job() {
                    taken.insert(j.at);
                }
            }
            let mobility = if m.objects[i].injuries.is_some() {
                crate::town_health::fighter(&m.objects[i]).walk_factor()
            } else {
                1.
            };
            let carrying = if p.holds_furniture() { 0.78 } else { 1. };
            let pace = p.efficiency() * p.equipment.carry_speed() * mobility * carrying;
            let pace = escort::pace(m, &p, pace);
            let pace = if m.water_depth(tile(p.position)) > 0
                && p.position.y < m.tile(at.x, at.y).height as f32 * 0.25
            { pace * 0.56 } else { pace };
            if p.path.front().is_some_and(|step| {
                let next = p.position.move_towards(step.dest, WALK_SPEED * dt * pace);
                crate::editor::yard_blocks(&m.colony.fauna, p.position, next)
            }) {
                p.cancel();
                p.delay = 0.25;
            } else {
                nav::advance(&mut p, dt, pace);
                medicine::follow(m,&p);
            }
            if !p.pickups.is_empty() && p.path.is_empty() && !tools::collect(m, &mut p) {
                p.cancel();
                p.delay = 0.5;
            }
            if p.pickups.is_empty() && let Some(j) = p.job() {
                lighting::prepare(m, &mut p, j.action, dt);
            }
            if p.fishing.is_some() && p.job().is_some_and(|j| j.action == Fish) && p.path.is_empty() && p.pickups.is_empty() {
                let elapsed = dt * lighting::rate(&p);
                fishing::cast(m, &mut p, routes, fish, elapsed);
            }
        } else if dt > 0. && p.fishing.is_some() {
            p.cancel();
        }
        if let Some(at) = p.privy_at()
            && (!privy::in_front(m, p.position, at) || p.controlled && p.pace > 0.05)
        {
            p.cancel();
        }
        if let Some(at) = p.seated_at()
            && (needs::seat_at(m, at).is_none()
                || (p.controlled
                    && (p.pace > 0. || fauna::mounted(m, i) || !within_reach(m, p.position, at))))
        {
            p.cancel();
        }
        if p.warming() && crate::town_fire::warmth_at(m,p.position)<=0. {p.cancel();}
        if p.warming() || p.seated_at().is_some() || fauna::cart_seated(m, i) {
            p.recover_seated(dt);
        }
        if let Some(j) = p.job()
            && p.pickups.is_empty()
            && !matches!(j.action, Fish | Lead { .. })
            && !(p.controlled && j.action == Sit)
            && p.path.is_empty()
            && dt > 0.
        {
            if let Some(id)=tools::required(j.action,&p) && !tools::equip_tool(&mut p,id) {
                p.cancel();
                p.delay=1.;
                m.objects[i].person=Some(p);
                continue;
            }
            if let Some(visit) = p.visit(m) {
                p.heading = visit.root.rotation.to_euler(EulerRot::YXZ).0;
            } else if !p.controlled && !matches!(j.action, Walk | Rest) {
                let d = if j.action == BuildAt {
                    build_now::face(m, j.at, p.position)
                } else { center(j.at) - p.position.xz() };
                p.heading = d.x.atan2(d.y);
            }
            let skill = match j.action {
                Clinic(t) if t.doctor() => Some(p.care.skill),
                Cook { .. } => Some(p.cooking),
                Craft { .. } => Some(p.crafting),
                action => action.skill().map(|index| p.skills[index]),
            };
            let work_dt = skill.map_or(dt, |skill| dt * p.work_efficiency() * (1. + f32::from(skill) * 0.04)) * tools::work_speed(j.action,&p);
            let work_dt=if skill.is_some(){work_dt*m.objects[i].injuries.as_ref().map_or(1.,|v| {let b=crate::town_health::clinical::body_function(v);b.work*b.manipulation.max(0.15)})}else{work_dt};
            let recovery_rate = if j.action == Rest { roof::rest_rate(m, &p, t.weather) } else { 1. };
            let work_dt = work_dt * lighting::rate(&p) * recovery_rate * roof::production_rate(m, &p, j, t.weather);
            if p.player_sleeping() || p.resting() && p.care.resting {
                let gain = dt * recovery_rate * 1.5;
                let comfort = roof::bed_comfort(m, &p);
                p.energy = (p.energy + gain).min(100.);
                p.needs.comfort += gain.min((comfort - p.needs.comfort).max(0.));
                p.needs.stamina = 100.;
            } else if p.actions.advance(work_dt).is_some() {
                if let Some(run) = &mut edit.watch_run {
                    run.elapsed(m, &p, j);
                }
                if j.action == Rest {
                    p.rested_this_shift = p.sleep_time(m);
                }
                let count = m.objects.len();
                if matches!(j.action, HuntMarked | Track) {
                    let id = p.animal_order;
                    let allowed = p.wild();
                    let skill = p.skills[2];
                    // Attach the hunter so equipment and wound handling use the actual pawn.
                    m.objects[i].person = Some(p);
                    let result = fauna::alarm::exchange(m, i, id, j.at, allowed, skill);
                    p = m.objects[i].person.take().unwrap();
                    if let Some((kind, hit, alive)) = result {
                        if hit { t.notice = format!("{kind:?} fought back against {}", p.name); }
                        if alive {
                            if m.objects[i].dead() { p.cancel(); }
                            else { p.actions.push(j, 1.45); }
                            m.objects[i].person = Some(p);
                            continue;
                        }
                    }
                }
                if j.action == BuildAt {
                    // Closing a room can replace several objects. Finish after the actor loop.
                    completions.push((j.at, p.position, p.name.clone(),p.origin));
                    p.cancel();
                } else if let Camp(task @ (watch::Task::Stalk|watch::Task::Butcher|watch::Task::Wear(_)|watch::Task::Deposit(crate::inventory::MEAT)))=j.action {
                    let count=|m:&Map,p:&Person|match task{
                        watch::Task::Stalk=>m.colony.fauna.animals.len(),
                        watch::Task::Butcher=>m.debris.len(),
                        watch::Task::Wear(_)=>p.equipment.gear.count_ones() as usize,
                        _=>m.colony.stock[2] as usize,
                    };
                    let before=count(m,&p);
                    finish_with_routes(m,&mut p,j,routes);
                    if let Some(run)=&mut edit.watch_run{run.livelihood(&p,task,before.abs_diff(count(m,&p)));}
                } else if let Camp(task @ (watch::Task::Make(_)|watch::Task::SetUp(_)|watch::Task::SetUpFloor))=j.action {
                    let quantity=|m:&Map|match task{watch::Task::Make(id)=>watch::pile(m,id),_=>m.objects.len() as u32};
                    let before=quantity(m);
                    finish_with_routes(m,&mut p,j,routes);
                    if let Some(run)=&mut edit.watch_run{run.result(&p,task,before,quantity(m));}
                } else if matches!(j.action, Relocate { .. }) {
                    if let Some(name) = relocation::finish(m, &mut p, routes, j) {
                        t.revision += 1;
                        t.notice = format!("{name} relocated");
                    }
                } else if let Some(index) = finish_with_routes(m, &mut p, j, routes) {
                    if t.selected == Some(index) && matches!(j.action, Hunt | HuntMarked) {
                        edit.inspect_death(fauna::death::Death::object(m, &m.objects[index]));
                    }
                    removed.push(index);
                } else if let Some(next) = p.job() {
                    taken.insert(next.at);
                }
                if m.objects.len() != count || matches!(j.action, SiteWork(_) | Camp(watch::Task::Improve(_) | watch::Task::MarkStockpile | watch::Task::MarkField)) {
                    t.revision += 1;
                }
            }
        }
        if let Some((at, fraction)) = p.build_progress()
            && let Some(index) = blueprint_at(m, at.to_array()) {
            let stage = BUILD_HITS.iter().filter(|&&hit| fraction >= hit).count() as u8;
            if let Err(reason) = build_now::pay_strike(m, index, stage) {
                if let Some(run) = &mut edit.watch_run {
                    run.build(m, at, false, &reason);
                }
                p.cancel();
            }
        }
        m.objects[i].person = Some(p);
    }
    if dt > 0. || edit.player.is_some() {
        fauna::adopt_horses(m, &mut removed);
    }
    removed.sort_unstable();
    removed.dedup();
    edit.sync_herd(&mut m.colony.fauna);
    for i in removed.into_iter().rev() {
        if t.selected == Some(i) && m.objects[i].dead() && fauna::creature_kind(&m.objects[i].kind)
        {
            edit.inspect_death(fauna::death::Death::object(m, &m.objects[i]));
        }
        let lost = m.objects.remove(i);
        if lost.breach_hits >= 3 && matches!(lost.kind.as_str(), "Gate" | "Palisade" | "Fence Gate") {
            // Rebuild the original footprint and orientation through regular
            // labor and material checks. Never copy damage or paid inputs.
            let mut replacement = Object::at(&lost.kind, lost.x, lost.z, lost.yaw);
            replacement.level = lost.level;
            replacement.mine_floor = lost.mine_floor;
            if queue_blueprint(m, replacement).is_ok() {
                t.notice = format!("{} breached - Rebuild planned", lost.kind);
            }
        }
        for person in m.objects.iter_mut().filter_map(|o| o.person.as_mut()) {
            // Removing an unrelated tree or crop shifts the station index.
            // Retain the route, order and elapsed work unless the station itself vanished.
            if let Some(Job { action: Cook { station } | Craft { station }, .. }) = person.actions.current_mut() {
                if *station == i {
                    person.cancel();
                } else if *station > i {
                    *station -= 1;
                }
            }
            match person.bed {
                Some(bed) if bed == i => person.cancel(),
                Some(bed) if bed > i => person.bed = Some(bed - 1),
                _ => {}
            }
        }
        t.selected = t
            .selected
            .filter(|&k| k != i)
            .map(|k| k - usize::from(k > i));
        if let Some(v) = &mut edit.player
            && v.index > i
        {
            v.index -= 1;
        }
        if let Some(v) = &edit.player {
            fauna::reindex(m, v.index);
        }
        edit.multi.retain_mut(|k| {
            if *k == i {
                return false;
            }
            *k -= usize::from(*k > i);
            true
        });
        edit.section = None;
        edit.wall = None;
        edit.corner = None;
        t.revision += 1;
    }
    for (at, position, builder, origin) in completions {
        match build_now::complete(m, at, position, &mut t.selected, edit) {
            Ok(name) => {
                if let Some(p)=m.objects.iter_mut().filter_map(|o|o.person.as_mut())
                    .find(|p|p.name==builder && p.origin==origin) {p.equipment.work_use(crate::inventory::HAMMER);}
                if let Some(run) = &mut edit.watch_run { run.build(m, at, true, &name); }
                // Only the automatic planner's lot gets its prescribed entrance and roof.
                if m.colony.watch_mode && m.colony.watch_lot.is_some_and(|[x, z, w, d]| {
                    (x..x + w).contains(&at.x) && (z..z + d).contains(&at.y)
                }) {
                    watch::open_entry(m, at);
                }
                t.revision += 1;
                t.notice = format!("Built {name}");
            }
            Err(reason) => {
                if let Some(run) = &mut edit.watch_run { run.build(m, at, false, &reason); }
                t.notice = reason;
            }
        }
    }
    edit.dirty |= dt > 0. || edit.player.is_some();
}

#[derive(Component)]
struct Pack;
#[derive(Component, Clone, Copy)]
enum Control {
    Speed,
    Next,
    Stay,
    Order,
    Store,
    Change,
    Field,
    Slot(usize),
}
#[derive(Component)]
struct Readout;
#[path = "life/moodles.rs"]
pub(crate) mod moodles;
#[derive(Component)]
struct DutyRow;
fn setup(mut c: Commands) {
    let teal = Color::srgb_u8(35, 100, 83);
    c.spawn((
        Pack,
        bevy::ui::FocusPolicy::Block,
        FloatingPanel,
        Interaction::None,
        Visibility::Hidden,
        GlobalZIndex(110),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(82.),
            top: Val::Px(100.),
            width: Val::Px(354.),
            height: Val::Auto,
            padding: UiRect::all(Val::Px(16.)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8.),
            ..default()
        },
        BackgroundColor(Color::srgb_u8(255, 254, 248)),
        BorderRadius::all(Val::Px(15.)),
        BoxShadow::new(
            Color::srgba(0.12, 0.22, 0.18, 0.24),
            Val::Px(0.),
            Val::Px(3.),
            Val::Px(0.),
            Val::Px(10.),
        ),
    ))
    .with_children(|root| {
        root.spawn((
            Readout,
            TownLabel,
            Node {
                min_height: Val::Px(92.),
                ..default()
            },
            Text::default(),
            TextColor(Color::srgb_u8(39, 62, 55)),
            TextFont {
                font_size: 14.,
                ..default()
            },
        ));
        use Control::*;
        for row in 0..7 {
            let actions = match row {
                0..=2 => (row * 3..row * 3 + 3).map(Slot).collect::<Vec<_>>(),
                3 => vec![Next, Change],
                4 => vec![Stay, Speed],
                5 => vec![Order, Field],
                _ => vec![Store],
            };
            let mut line = root.spawn(Node {
                column_gap: Val::Px(6.),
                ..default()
            });
            if row < 3 {
                line.insert(DutyRow);
            }
            line.with_children(|buttons| {
                for action in actions {
                    let small = matches!(action, Slot(_)) || row == 3;
                    buttons
                        .spawn((
                            Button,
                            action,
                            BackgroundColor(teal),
                            BorderRadius::all(Val::Px(8.)),
                            Node {
                                width: Val::Px(if small { 103. } else { 158. }),
                                height: Val::Px(if row < 3 { 48. } else { 32. }),
                                column_gap: Val::Px(4.),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                        ))
                        .with_children(|b| {
                            b.spawn((
                                TownLabel,
                                Text::default(),
                                TextColor(Color::WHITE),
                                TextFont {
                                    font_size: if small { 13. } else { 14. },
                                    ..default()
                                },
                            ));
                        });
                }
            });
        }
    });
}

const ACTIONS: [Option<Action>; 9] = [
    Some(Eat),
    Some(Drink),
    Some(Rest),
    Some(Privy),
    None,
    Some(Play),
    Some(Chat),
    Some(Wash),
    None,
];
pub(crate) const LABELS: [&str; 9] = [
    "Food", "Water", "Sleep", "Toilet", "Comfort", "Fun", "Social", "Clean", "Stamina",
];
const DUTIES: [&str; 4] = ["Logging", "Farming", "Hunting", "Herd care"];
const GAME: [&str; 4] = ["Deer", "Chicken", "Turkey", "Hare"];
pub(crate) fn values(p: &Person) -> [f32; 9] {
    let n = &p.needs;
    [
        p.hunger, n.water, p.energy, n.bladder, n.comfort, n.fun, n.company, n.hygiene, n.stamina,
    ]
}
fn request(m: &mut Map, index: usize, action: Action) -> String {
    if m.objects[index].dead() {
        return "This villager has died.".into();
    }
    if m.objects[index].person.as_ref().is_some_and(|p| p.drafted) {
        return "Undraft this villager to resume civilian work.".into();
    }
    if action == Eat
        && m.objects[index]
            .person
            .as_ref()
            .is_some_and(|p| p.controlled)
    {
        return "Tab > F to pack food, then select a ration and left-click.".into();
    }
    if action == Privy && m.objects[index].person.as_ref().is_some_and(|p| p.privy_at().is_some()) {
        return action.label().into();
    }
    let mut p = m.objects[index].person.take().unwrap();
    let mut routes = Routes::default();
    routes.rebuild(m, 0);
    let mut result = match action {
        Drink | Wash => "Place a well or reach a shoreline.",
        Chat => "Find an awake companion nearby.",
        Privy => "Stand in front of an available outhouse.",
        Eat => "No food in reach. Check stores.",
        _ => "No route available.",
    };
    for job in needs::choices(m, &p, action) {
        let local = matches!(action, Rest | Play)
            || action == Eat && p.has_food() && job.at==tile(p.position)
            || job.at == tile(p.position);
        let mut bed = None;
        let path = if p.controlled || p.stay {
            if action == Privy && !privy::ready(m, index, p.position, job.at) {
                continue;
            }
            if !local && p.position.xz().distance(center(job.at)) > 1.45 {
                continue;
            }
            VecDeque::new()
        } else if action == Rest {
            if let Some((i, path)) = routes.bed(m, p.position, p.bed_resident) {
                bed = Some(i);
                path
            } else {
                default()
            }
        } else if local && action != Privy {
            default()
        } else if let Some(path) = routes.find(m, p.position, job) {
            path
        } else {
            continue;
        };
        p.assign(job);
        p.issued = true;
        p.path = path;
        p.bed = bed;
        result = action.label();
        break;
    }
    m.objects[index].person = Some(p);
    result.to_string()
}
fn focus(t: &Town, e: &Edit) -> Option<usize> {
    let people: Vec<_> = t
        .map
        .objects
        .iter()
        .enumerate()
        .filter_map(|(i, o)| (o.person.is_some() && !o.undead()).then_some(i))
        .collect();
    e.player.as_ref().map(|v| v.index).or_else(|| {
        people
            .get(t.map.colony.current % people.len().max(1))
            .copied()
    })
}
fn buttons(
    mut town: ResMut<Town>,
    mut edit: ResMut<Edit>,
    menu: Res<Menu>,
    library: Res<crate::town_ui::Library>,
    mut last_selection: Local<Option<usize>>,
    q: Query<(&Control, &Interaction), Changed<Interaction>>,
) {
    let t = &mut *town;
    if !t.active
        || t.editor_only
        || t.items_open
        || !t.map.colony.open
        || edit.watch
        || t.map.colony.storage.open
        || menu.open
        || library.maps_open
        || library.help_open
    {
        *last_selection = None;
        return;
    }
    if *last_selection != t.selected {
        *last_selection = t.selected;
        if let Some(i) = t.selected
            && t.map
                .objects
                .get(i)
                .is_some_and(|o| o.kind == "Villager" && !o.undead())
        {
            t.map.colony.current = t.map.objects[..i]
                .iter()
                .filter(|o| o.kind == "Villager" && !o.undead())
                .count();
        }
    }
    for (&ctrl, interaction) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let current = focus(t, &edit);
        let m = &mut t.map;
        match ctrl {
            Control::Next => {
                if edit.player.is_none() {
                    m.colony.current = m.colony.current.wrapping_add(1);
                } else {
                    t.notice = "Press K to leave direct control first.".into();
                }
            }
            Control::Speed => {
                m.colony.speed = match m.colony.speed {
                    1 => 3,
                    3 => 5,
                    5 => 0,
                    _ => 1,
                }
            }
            Control::Order => {
                if let Some(o) = t.selected.and_then(|i| m.objects.get_mut(i))
                    && (work(o).is_some() || o.work_order.is_some())
                {
                    if o.kind=="Grain" {t.revision+=1;}
                    o.work_order = if o.work_order.is_some() {
                        None
                    } else if o.kind == "Grain" {
                        o.wild_crop = false;
                        o.tended = 0;
                        Some(0.)
                    } else {
                        Some(1.)
                    };
                    for p in m
                        .objects
                        .iter_mut()
                        .filter_map(|o| o.person.as_mut())
                        .filter(|p| !p.controlled)
                    {
                        p.replan_if_awake();
                    }
                } else {
                    t.notice = "Select a tree, hare or outdoor grain plot".into();
                }
            }
            Control::Store => {
                if let Some(o) = t.selected.and_then(|i| m.objects.get(i))
                    && o.level == 0
                    && o.group == 0
                {
                    m.colony.store = o
                        .person
                        .as_ref()
                        .map_or(o.pos(), |p| tile(p.position))
                        .to_array();
                    for p in m.objects.iter_mut().filter_map(|o| o.person.as_mut()) {
                        p.replan_if_awake();
                    }
                } else {
                    t.notice = "Select an outdoor object for storage".into();
                }
            }
            Control::Change => {
                m.colony.duties = !m.colony.duties;
            }
            Control::Field => {
                if edit.player.is_some() {
                    t.notice = "Leave direct control with K to mark fields.".into();
                } else {
                    t.tool = if t.tool == "Grow" { "Select" } else { "Grow" }.into();
                    t.selected = None;
                    t.brush = if t.tool == "Grow" { 3 } else { 1 };
                    t.notice = "Drag to sow grain on open land. Alt + wheel changes size.".into();
                }
            }
            Control::Stay | Control::Slot(_) => {
                if let Some(i) = current {
                    let p = m.objects[i].person.as_mut().unwrap();
                    match ctrl {
                        Control::Stay => {
                            p.stay = !p.stay;
                            if p.stay && !p.controlled { p.cancel(); }
                        }
                        Control::Slot(k) if m.colony.duties => {
                            match k {
                                0..=3 => {
                                    let v = &mut p.needs.priorities[k];
                                    *v = (*v + 1) % 4;
                                }
                                4..=7 => p.needs.game[k - 4] ^= true,
                                _ => {
                                    p.needs.priorities = [2; 4];
                                    p.needs.game = [false, false, false, true];
                                }
                            }
                            p.replan_if_awake();
                        }

                        _ => {}
                    }
                }
            }
        }
        edit.dirty = true;
    }
}
fn display(
    t: Res<Town>,
    e: Res<Edit>,
    menu: Res<Menu>,
    library: Res<crate::town_ui::Library>,
    mut panel: Single<&mut Visibility, With<Pack>>,
    mut buttons: Query<(&Control, &Children, &Interaction, &mut BackgroundColor)>,
    mut texts: Query<&mut Text>,
    readout: Single<Entity, With<Readout>>,
    mut rows: Query<&mut Node, With<DutyRow>>,
) {
    let c = &t.map.colony;
    let show = t.active
        && !t.editor_only
        && !t.items_open
        && !menu.open
        && c.open
        && !library.maps_open
        && !library.help_open
        && !library.weather_open
        && !library.layers_open;
    **panel = if show {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    if !show {
        return;
    }
    let selected = t.selected.and_then(|i| t.map.objects.get(i));
    let person = focus(&t, &e)
        .and_then(|i| t.map.objects.get(i))
        .and_then(|o| o.person.as_ref());
    let [wood, grain, meat] = storage::totals(&t.map);
    let clock = c.minutes as i32;
    let mut info = format!(
        "{}        {:02}:{:02}       {}x\nWood {wood}      Grain {grain}      Meat {meat}\n",
        if c.duties { "DUTIES" } else { "COLONY" },
        clock / 60,
        clock % 60,
        c.speed
    );
    for mut row in &mut rows {
        row.display = if c.duties {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Some(p) = person {
        let task = p.activity();
        let activity = match p.actions.front() {
            Some(a)
                if p.path.is_empty()
                    && a.task.action.seconds() > 0.
                    && !p.player_sleeping()
                    && !(p.controlled && a.task.action == Sit) =>
            {
                format!(
                    "{} {:.0}%{}",
                    task,
                    100. * a.fraction(),
                    if p.actions.len() > 1 { " +1" } else { "" }
                )
            }
            _ => task.to_owned(),
        };
        let [w, g, m] = p.bag;
        let hp = focus(&t, &e).map_or(0, |i| t.map.objects[i].hp());
        let [a, b, d, h] = p.skills;
        info += &format!(
            "{}  /  {}    HP {hp}   Work {:.0}%\n",
            p.name,
            if hp == 0 { "Dead" } else { &activity },
            p.efficiency() * 100.
        );
        if c.duties {
            info += &format!(
                "Chop {a}   Farm {b}   Hunt {d}   Haul {h}   Fish {}\n\n1 first   /   2 normal   /   3 last   /   Off\nChoose permitted game below.\nOther wildlife needs a hunt order.", p.fishing_skill
            );
        } else {
            info += &format!("Pack    Wood {w}    Grain {g}    Meat {m}\n");
            info += &match selected {
                Some(o) if o.kind == "Grain" && o.work_order.is_some() => format!(
                    "Grain   {:.0}%   /   Tended {} of 2",
                    o.work_order.unwrap() * 100.,
                    o.tended
                ),
                Some(o) if work(o).is_some() => format!(
                    "{}   /   {}",
                    o.kind,
                    if o.work_order.is_some() {
                        "Assigned"
                    } else {
                        "Available"
                    }
                ),
                _ if t.tool == "Grow" => "Drag on soil   /   Alt + wheel for size".into(),
                _ => format!("Main store   ({}, {})", c.store[0], c.store[1]),
            };
        }
    } else {
        info += "\nPlace a villager from the NPC library.";
    }
    let mut text = texts.get_mut(*readout).unwrap();
    if text.0 != info {
        text.0 = info;
    }
    for (ctrl, children, interaction, mut bg) in &mut buttons {
        bg.0 = if *interaction == Interaction::None {
            Color::srgb_u8(35, 100, 83)
        } else {
            Color::srgb_u8(57, 133, 110)
        };
        let label = match ctrl {
            Control::Next => {
                if e.player.is_some() {
                    "Controlling"
                } else {
                    "Next villager"
                }
            }
            Control::Stay => {
                if person.is_some_and(|p| p.stay) {
                    "Resume work"
                } else {
                    "Stay here"
                }
            }
            Control::Change => {
                if c.duties {
                    "Back to colony"
                } else {
                    "Work priorities"
                }
            }
            Control::Field => {
                if t.tool == "Grow" {
                    "Finish field"
                } else {
                    "Grow field"
                }
            }
            Control::Slot(k) => {
                let k = *k;
                let mut label = String::from("-");
                if let Some(p) = person {
                    if c.duties {
                        label = match k {
                            0..=3 => format!(
                                "{}   {}",
                                DUTIES[k],
                                ["Off", "1", "2", "3"][p.needs.priorities[k].min(3) as usize]
                            ),
                            4..=7 => format!(
                                "{}   {}",
                                GAME[k - 4],
                                if p.needs.game[k - 4] { "Yes" } else { "No" }
                            ),
                            _ => "Reset".into(),
                        };
                        if k < 4 && p.needs.priorities[k] == 0
                            || (4..8).contains(&k) && !p.needs.game[k - 4]
                        {
                            bg.0 = Color::srgb_u8(94, 104, 103);
                        }
                    }
                    if *interaction != Interaction::None {
                        bg.0 = Color::srgb_u8(56, 105, 130);
                    }
                }
                let mut text = texts.get_mut(children[0]).unwrap();
                if text.0 != label {
                    text.0 = label;
                }
                continue;
            }
            Control::Store => "Set store here",
            Control::Speed => match c.speed {
                1 => "Speed 3x",
                3 => "Speed 5x",
                5 => "Pause",
                _ => "Play",
            },
            Control::Order => match selected {
                Some(o) if o.work_order.is_some() => "Cancel order",
                Some(o) => match work(o).map(|j| j.action) {
                    Some(Chop) => "Chop tree",
                    Some(Hunt) => "Hunt animal",
                    Some(Harvest) => "Farm grain",
                    _ => "Assign work",
                },
                _ => "Assign work",
            },
        };
        let mut text = texts.get_mut(children[0]).unwrap();
        if text.0 != label {
            text.0 = label.into();
        }
    }
}
fn shortcut(
    mut t: ResMut<Town>,
    e: Res<Edit>,
    menu: Res<Menu>,
    mut library: ResMut<crate::town_ui::Library>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
) {
    if !t.active
        || t.editor_only
        || t.items_open
        || e.player.is_some()
        || menu.open
        || e.watch
        || !keys.just_pressed(KeyCode::Tab)
    {
        return;
    }
    keys.clear_just_pressed(KeyCode::Tab);
    if library.maps_open
        || library.panels_open
        || library.help_open
        || library.weather_open
        || library.layers_open
        || e.dragging()
    {
        return;
    }
    if t.selected
        .and_then(|i| t.map.objects.get(i))
        .is_some_and(|o| o.kind == "Villager" && !o.undead())
    {
        // Selecting a villager should not turn Tab into an inventory shortcut.
        return;
    } else if t.map.colony.open {
        t.map.colony.open = false;
    } else if !t.map.colony.storage.open && t.dock == crate::settlement_ui::Dock::Build {
        library.toggle_assets();
    }
}
pub fn install(app: &mut App) {
    medical_ui::install(app);
    crate::town_fauna_art::install(app);
    crate::town_harvest::install(app);
    app.add_systems(
        Update,
        shortcut
            .before(crate::town_ui::input)
            .before(crate::inventory::input::<false>),
    );
    app.add_systems(Startup, (setup, moodles::setup))
        .add_systems(
            Update,
            (buttons, tick, display, moodles::update, designated::render_cargo)
                .chain()
                .after(crate::town_land::render),
        );
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sleeping_town() -> Town {
        let mut town = Town { map: Map::blank(24), ..default() };
        // Predator retreats legitimately interrupt sleep. Only rebuild navigation here.
        town.map.colony.fauna = crate::town_fauna::wilderness();
        town.map.colony.minutes = 1321.;
        let mut actor = Object::at("Villager", 0, 0, 0);
        let mut p = Person::new(&town.map, &actor, 0);
        p.energy = 5.;
        p.assign(Job { action: Rest, at: IVec2::ZERO });
        p.bed = Some(1);
        actor.person = Some(Box::new(p));
        town.map.objects.push(actor);
        town.map.objects.push(Object::at("Bed", 1, 0, 0));
        town
    }

    #[test]
    fn uninterrupted_sleep_survives_rebuilds_and_does_not_restart() {
        let mut town = sleeping_town();
        let mut routes = Routes::default();
        let mut edit = Edit::default();
        for tick in 1..=100 {
            town.revision += 1;
            let rate = roof::rest_rate(&town.map, town.map.objects[0].person.as_ref().unwrap(), town.weather);
            simulate(&mut town, &mut edit, &mut routes, 0.125 / rate);
            let p = town.map.objects[0].person.as_ref().unwrap();
            if tick < 72 {
                assert_eq!(p.sleeping_bed(), Some(1), "tick {tick}, job {:?}, energy {}, weather {:?}, care {}", p.job(), p.energy, town.weather, p.care.resting);
                assert_eq!(p.actions.front().unwrap().fraction(), tick as f32 / 72.);
                assert!(p.energy > 5. && p.energy < 100.);
            } else {
                assert!(!p.resting());
                if tick == 72 {
                    assert_eq!(p.energy, 100.);
                }
            }
        }
    }

    #[test]
    fn uninterrupted_sleep_yields_to_draft_and_forced_work() {
        let mut town = sleeping_town();
        direct(&mut town.map, 0, [-2, 0], None);
        let walker = town.map.objects[0].person.as_ref().unwrap();
        assert!(walker.issued && walker.bed.is_none());
        assert_eq!(walker.job().unwrap().action, Walk);
        assert_eq!(toggle_draft(&mut town.map, 0), Some(true));
        assert!(!town.map.objects[0].person.as_ref().unwrap().resting());

        let mut town = sleeping_town();
        let order = Some(crate::settlement::Kind::Gather);
        direct(&mut town.map, 0, [3, -4], order);
        assert_eq!(town.map.objects[0].person.as_ref().unwrap().sleeping_bed(), Some(1));
        town.map.objects.push(Object::at("Red berry bush", 3, -4, 0));
        direct(&mut town.map, 0, [3, -4], order);
        let p = town.map.objects[0].person.as_ref().unwrap();
        assert!(p.issued && p.bed.is_none());
        assert_eq!(p.job().unwrap().action, GatherMarked);
    }

    #[test]
    fn fish_growth_clock_respects_pause_speed_and_midnight() {
        let mut town = Town {
            map: Map::blank(8),
            ..default()
        };
        let mut edit = Edit::default();
        let mut routes = Routes::default();
        town.map.colony.minutes = 1439.75;
        town.map.colony.speed = 0;
        advance_clock(&mut town, &mut edit, &mut routes, 0.1, &[]);
        assert_eq!(town.map.colony.fish_growth_days, 0.);
        town.map.colony.speed = 3;
        advance_clock(&mut town, &mut edit, &mut routes, 0.1, &[]);
        assert!(town.map.colony.minutes < 1.);
        assert!((town.map.colony.fish_growth_days * f64::from(DAY_SECONDS) - 0.3).abs() < 1e-6);
    }

    #[test]
    fn village_has_two_workers_and_legacy_maps_default_to_empty_colony() {
        let m = Map::village();
        assert_eq!(
            m.objects
                .iter()
                .filter(|o| o.kind == "Villager" && !o.undead())
                .count(),
            2
        );
        let mut old = serde_json::to_value(Map::blank(8)).unwrap();
        old.as_object_mut().unwrap().remove("colony");
        let restored: Map = serde_json::from_value(old).unwrap();
        assert_eq!(restored.colony.stock, [0, 8, 0]);
        assert!(restored.objects.is_empty());
    }
    #[test]
    fn retired_roadmap_fields_load_without_restoring_retired_state() {
        let mut map = Map::blank(16);
        let mut villager = Object::at("Villager", 0, 0, 0);
        villager.person = Some(Box::new(Person::new(&map, &villager, 1)));
        map.objects.push(villager);
        let mut save = serde_json::to_value(&map).unwrap();
        save["colony"]["planning"] = serde_json::json!(true);
        save["objects"][0]["person"]["shift"] = serde_json::json!({"hours": ["Work"]});
        save["objects"][0]["person"]["roles"] = serde_json::json!([3, 3, 3, 3, 3, 3, 3]);

        let restored: Map = serde_json::from_value(save).unwrap();
        assert!(restored == map);
        let saved = serde_json::to_value(&restored).unwrap();
        assert!(saved["colony"].get("planning").is_none());
        assert!(saved["objects"][0]["person"].get("shift").is_none());
        assert!(saved["objects"][0]["person"].get("roles").is_none());
    }

    #[test]
    fn route_avoids_water_steep_steps_and_crates() {
        let mut m = Map::blank(16);
        m.cell(ivec2(1, 0)).kind = "Water".into();
        m.cell(ivec2(2, 0)).height = 3;
        m.objects.push(Object::at("Crate", 3, 0, 0));
        let mut r = Routes::default();
        r.rebuild(&m, 1);
        let route = r
            .find(
                &m,
                vec3(0.5, 0., 0.5),
                Job {
                    action: Chop,
                    at: ivec2(4, 0),
                },
            )
            .unwrap();
        assert_eq!(route.len(), 5);
        assert!(route.iter().all(|v| tile(v.dest).y != 0));
        for z in -8..8 {
            m.cell(ivec2(1, z)).kind = "Water".into();
            // Swimmers still cannot climb a full tile onto the opposite bank.
            m.cell(ivec2(2, z)).height = 4;
        }
        r.rebuild(&m, 2);
        assert!(
            r.find(
                &m,
                vec3(0.5, 0., 0.5),
                Job {
                    action: Chop,
                    at: ivec2(4, 0)
                }
            )
            .is_none()
        );
    }
    #[test]
    fn jobs_reserve_targets_then_haul_and_feed() {
        let mut m = Map::blank(16);
        let mut o = Object::at("Villager", 0, 0, 0);
        let mut p = Person::new(&m, &o, 0);
        let mut tree = Object::at("Tree", 2, 0, 0);
        tree.work_order = Some(1.);
        m.objects.push(tree);
        let mut r = Routes::default();
        r.rebuild(&m, 1);
        plan(&m, &mut p, &r, &HashSet::from([ivec2(2, 0)]), 0, &[]);
        assert!(!p.job().is_some_and(|j| j.action == Chop));
        plan(&m, &mut p, &r, &default(), 0, &[]);
        let j = p.job().unwrap();
        assert_eq!(j.action, Chop);
        p.position.x += 1.;
        assert_eq!(finish(&mut m, &mut p, j), None);
        assert!(work(&m.objects[0]).is_none());
        assert_eq!(p.bag, [0;3]);
        assert_eq!(crate::town_harvest::advance(&mut m,1.),vec![0]);
        assert_eq!(m.drops.iter().filter(|d|d.loot.item==crate::inventory::LOG).map(|d|d.loot.qty).sum::<u16>(),2);
        m.objects.remove(0);
        // Test hauling independently with planks already split by a worker.
        p.bag[0]=4;
        assert_eq!(p.bag, [4, 0, 0]);
        plan(&m, &mut p, &r, &default(), 0, &[]);
        let j = p.job().unwrap();
        assert_eq!(j.action, Haul);
        finish(&mut m, &mut p, j);
        assert_eq!(m.colony.stock, [4, 8, 0]);
        assert_eq!(p.bag, [0; 3]);
        // Grain is reserved for planting and milling. Feed the worker meat.
        m.colony.stock[2] = 1;
        p.hunger = 13.;
        plan(&m, &mut p, &r, &default(), 0, &[]);
        let j = p.job().unwrap();
        assert_eq!(j.action, Eat);
        finish(&mut m, &mut p, j);
        assert_eq!(p.hunger, 78.);
        assert_eq!(m.colony.stock, [4, 8, 0]);
        o.person = Some(Box::new(p));
        m.objects.push(o);
        let restored: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        assert!(restored == m);
    }
    #[test]
    fn grain_cannot_be_harvested_twice() {
        let mut m = Map::blank(16);
        let mut p = Person::new(&m, &Object::at("Villager", 0, 0, 0), 1);
        m.objects.push(Object::at("Grain", 1, 0, 0));
        let j = work(&m.objects[0]).unwrap();
        finish(&mut m, &mut p, j);
        finish(&mut m, &mut p, j);
        assert_eq!(p.bag, [0, 3, 0]);
        let j = work(&m.objects[0]).unwrap();
        assert_eq!(j.action, Plant);
        // Exclude starter supplies from the missing-seed check.
        p.equipment.sync(&crate::Fighter::new(0.));
        finish(&mut m, &mut p, j);
        assert_eq!(work(&m.objects[0]),Some(j));
        let mut f=crate::Fighter::new(0.);
        p.equipment.apply(&mut f);
        f.store(crate::inventory::HOE,1,None,0).unwrap();
        f.store(crate::inventory::WHEAT_SEED,1,None,0).unwrap();
        p.equipment.sync(&f);
        finish(&mut m,&mut p,j);
        assert!(!p.equipment.has_loose(crate::inventory::WHEAT_SEED));
        assert!(work(&m.objects[0]).is_none());
    }
}

