use super::{Animal, creatures, life, traits};
use crate::{
    town::{Map, Object},
    town_health::Injury,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Cause {
    Age,
    Hunger,
    Thirst,
    Deprivation,
    BloodLoss,
    Hunted,
    Slaughter,
    Injury(Injury),
    Unknown,
}

impl Cause {
    pub fn deprived(food: f32, water: f32) -> Self {
        match (food <= 0., water <= 0.) {
            (true, false) => Self::Hunger,
            (false, true) => Self::Thirst,
            _ => Self::Deprivation,
        }
    }

    pub fn log(self) -> &'static str {
        match self {
            Self::Age => "Died of old age",
            Self::Hunger => "Starved to death",
            Self::Thirst => "Died of dehydration",
            Self::Deprivation => "Died of hunger and thirst",
            Self::BloodLoss => "Bled to death",
            Self::Hunted => "Killed by a hunter",
            Self::Slaughter => "Slaughtered",
            Self::Injury(Injury::Bite) => "Died from a bite",
            Self::Injury(Injury::Bruise | Injury::Fracture) => "Died from blunt trauma",
            Self::Injury(Injury::Puncture) => "Died from a puncture wound",
            Self::Injury(Injury::Deep) => "Died from a deep wound",
            Self::Injury(_) => "Died from a cut",
            Self::Unknown => "Died (cause unknown)",
        }
    }
}

// Only the details shown by the inspector survive removal from the simulation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Death {
    pub name: String,
    pub minute: u32,
    pub cause: Cause,
    pub stage: String,
    pub size: f32,
    pub needs: [f32; 3],
    pub personality: Option<traits::Personality>,
    pub max_hp: f32,
    pub herd: Option<(bool, bool, f32)>,
}

impl Death {
    pub fn object(m: &Map, o: &Object) -> Self {
        let life = o.animal_life.as_deref();
        let cause = if !o.dead() {
            Cause::Hunted
        } else {
            life.and_then(creatures::Life::natural_death)
                .or_else(|| o.injuries.as_ref().map(|v| v.animal_death()))
                .unwrap_or(Cause::Unknown)
        };
        Self {
            name: crate::town_ui::card_name(&o.kind).into(),
            minute: m.colony.minutes as u32,
            cause,
            stage: creatures::status(o).0,
            size: creatures::scale(o),
            needs: life.map_or([100.; 3], |l| l.need_levels()),
            personality: life.and_then(|l| l.personality),
            max_hp: o.max_hp() as f32,
            herd: None,
        }
    }

    pub fn herd(m: &Map, a: &Animal, cause: Cause) -> Self {
        Self {
            name: format!("{:?}", a.kind),
            minute: m.colony.minutes as u32,
            cause,
            stage: life::label(a),
            size: life::scale(a),
            needs: a.need_levels(),
            personality: a.personality,
            max_hp: life::hp(a),
            herd: Some((a.tamed, a.kind.domestic(), life::attack(a))),
        }
    }
}

pub(crate) fn remove(m: &mut Map, i: usize, cause: Cause) -> Animal {
    let record = Death::herd(m, &m.colony.fauna.animals[i], cause);
    super::remove_with_record(m, i, Some(record))
}
