use crate::town::Map;
use serde::{Deserialize, Serialize};

pub(crate) const PROJECTS: &[(&str, &str)] = &[
    (
        "Crop cultivation",
        "Harvest one extra grain from each growing-zone crop.",
    ),
    (
        "Field care",
        "Tending advances a crop by 12% of its full growth.",
    ),
    ("Seed selection", "New sowings start at 10% growth."),
];

const CULTIVATION: usize = 0;
const FIELD_CARE: usize = 1;
const SEED_SELECTION: usize = 2;
const STUDY_MINUTES: [f64; 3] = [45., 75., 90.];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Research {
    active: Option<usize>,
    minutes: [f64; 3],
    #[serde(skip)]
    last_day: Option<f64>,
}

impl PartialEq for Research {
    fn eq(&self, other: &Self) -> bool {
        self.active == other.active && self.minutes == other.minutes
    }
}

impl Research {
    pub(crate) fn is_empty(&self) -> bool {
        self.active.is_none() && self.minutes == [0.; 3]
    }

    fn complete(&self, i: usize) -> bool {
        self.minutes
            .get(i)
            .zip(STUDY_MINUTES.get(i))
            .is_some_and(|(progress, duration)| progress >= duration)
    }

    fn available(&self, i: usize) -> bool {
        i < PROJECTS.len() && (i == CULTIVATION || self.complete(CULTIVATION))
    }

    pub(crate) fn select(&mut self, i: usize) {
        if self.available(i) && !self.complete(i) {
            self.active = (self.active != Some(i)).then_some(i);
            self.last_day = None;
        }
    }

    pub(crate) fn status(&self, i: usize) -> String {
        if i >= PROJECTS.len() {
            return String::new();
        }
        if !self.available(i) {
            return "Requires Crop cultivation".into();
        }
        if self.complete(i) {
            return "Completed".into();
        }
        let percent = (100. * self.minutes[i] / STUDY_MINUTES[i]).floor() as u32;
        let action = if self.active == Some(i) {
            "Pause"
        } else if self.minutes[i] > 0. {
            "Resume"
        } else {
            "Study"
        };
        format!("{action} · {percent}%")
    }

    pub(super) fn grain_yield(&self) -> u16 {
        crate::town_harvest::GRAIN_YIELD + u16::from(self.complete(CULTIVATION))
    }

    pub(super) fn tending_progress(&self) -> f32 {
        if self.complete(FIELD_CARE) { 0.12 } else { 0. }
    }

    pub(super) fn sowing_progress(&self) -> f32 {
        if self.complete(SEED_SELECTION) {
            0.1
        } else {
            0.001
        }
    }
}

/// Reports changes to saved progress so the caller can schedule an autosave.
pub(crate) fn advance(map: &mut Map) -> bool {
    let research = &mut map.plan.research;
    let Some(active) = research.active else {
        return false;
    };
    if !research.available(active) || research.complete(active) {
        research.active = None;
        research.last_day = None;
        return true;
    }
    // This clock measures elapsed simulation days without wrapping at midnight.
    let day = map.colony.fish_growth_days;
    let Some(previous) = research.last_day.replace(day) else {
        return false;
    };
    if day <= previous
        || !map
            .objects
            .iter()
            .any(|o| o.kind == "Villager" && !o.dead() && !o.undead())
    {
        return false;
    }
    research.minutes[active] =
        (research.minutes[active] + (day - previous) * 1440.).min(STUDY_MINUTES[active]);
    if research.complete(active) {
        research.active = None;
        research.last_day = None;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::town::Object;

    #[test]
    fn research_respects_prerequisites_pause_save_and_living_population() {
        let mut map = Map::blank(16);
        assert!(map.plan.research.is_empty());
        map.plan.research.select(FIELD_CARE);
        assert!(map.plan.research.is_empty());
        map.plan.research.select(CULTIVATION);
        advance(&mut map);
        map.colony.fish_growth_days += 0.125;
        advance(&mut map);
        assert_eq!(map.plan.research.status(CULTIVATION), "Pause · 0%");

        map.objects.push(Object::at("Villager", 0, 0, 0));
        map.colony.fish_growth_days += 1. / 64.;
        advance(&mut map);
        assert_eq!(map.plan.research.status(CULTIVATION), "Pause · 50%");
        map.plan.research.select(CULTIVATION);
        map.colony.fish_growth_days += 0.125;
        advance(&mut map);
        assert_eq!(map.plan.research.status(CULTIVATION), "Resume · 50%");

        map.plan.research.select(CULTIVATION);
        advance(&mut map);
        let mut loaded: Map = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
        assert_eq!(loaded.plan.research, map.plan.research);
        advance(&mut loaded);
        assert_eq!(loaded.plan.research.status(CULTIVATION), "Pause · 50%");
        loaded.colony.fish_growth_days += 1. / 64.;
        advance(&mut loaded);
        assert_eq!(loaded.plan.research.status(CULTIVATION), "Completed");
        assert_eq!(loaded.plan.research.status(FIELD_CARE), "Study · 0%");
        assert_eq!(loaded.plan.research.grain_yield(), 4);
    }
}
