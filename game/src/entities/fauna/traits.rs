//! Individual preferences persist on the animal. Commands and survival needs take priority.
use super::*;
use std::hash::BuildHasher;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
enum People {
    Shy,
    #[default]
    Neutral,
    Curious,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
enum Temper {
    Friendly,
    #[default]
    Calm,
    Aggressive,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
enum Rhythm {
    Early,
    #[default]
    Day,
    Night,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Personality {
    people: People,
    temper: Temper,
    rhythm: Rhythm,
}

impl Personality {
    fn random() -> Self {
        let n = std::hash::RandomState::new().hash_one("animal");
        Self {
            people: match n % 5 {
                0 | 1 => People::Shy,
                2 => People::Curious,
                _ => People::Neutral,
            },
            temper: match (n / 5) % 6 {
                0 | 1 => Temper::Friendly,
                2 => Temper::Aggressive,
                _ => Temper::Calm,
            },
            rhythm: match (n / 30) % 6 {
                0 => Rhythm::Night,
                1 => Rhythm::Early,
                _ => Rhythm::Day,
            },
        }
    }

    pub(crate) fn labels(self) -> [&'static str; 3] {
        [
            match self.people {
                People::Shy => "Shy",
                People::Curious => "Likes people",
                People::Neutral => "Neutral",
            },
            match self.temper {
                Temper::Friendly => "Friendly",
                Temper::Calm => "Calm",
                Temper::Aggressive => "Aggressive",
            },
            match self.rhythm {
                Rhythm::Early => "Early riser",
                Rhythm::Day => "Day active",
                Rhythm::Night => "Night owl",
            },
        ]
    }
    pub(crate) fn shy(self) -> bool {
        self.people == People::Shy
    }
    pub(crate) fn curious(self) -> bool {
        self.people == People::Curious
    }
    pub(crate) fn friendly(self) -> bool {
        self.temper == Temper::Friendly
    }
    pub(crate) fn aggressive(self) -> bool {
        self.temper == Temper::Aggressive
    }

    pub(super) fn clock(self, minutes: f32) -> f32 {
        (minutes
            + match self.rhythm {
                Rhythm::Early => 120.,
                Rhythm::Day => 0.,
                Rhythm::Night => 720.,
            })
        .rem_euclid(1440.)
    }

    pub(crate) fn alarm_range_squared(self) -> f32 {
        let tolerance = if self.shy() {
            1.8
        } else if self.curious() {
            0.45
        } else {
            1.
        };
        tolerance * if self.aggressive() { 0.8 } else { 1. }
    }

    pub(crate) fn nearest(self, at: Vec3, people: &[Vec3]) -> Option<Vec3> {
        people
            .iter()
            .copied()
            .filter(|p| (p.y - at.y).abs() < 1.6 && at.distance_squared(*p) < 81.)
            .min_by(|a, b| at.distance_squared(*a).total_cmp(&at.distance_squared(*b)))
    }

    /// Return a preferred direction. Movement code still checks footing, reservations and collisions.
    pub(crate) fn steer(self, m: &Map, kind: &str, at: Vec3, people: &[Vec3]) -> Option<Vec2> {
        if let Some(p) = self.nearest(at, people) {
            let toward = (p - at).xz();
            if self.shy() && toward.length_squared() < 30.25 {
                return Some(-toward);
            }
            if self.curious() && toward.length_squared() > 4. {
                return Some(toward);
            }
        }
        if !self.friendly() && !self.aggressive() {
            return None;
        }
        let other = m
            .objects
            .iter()
            .filter(|o| o.kind == kind && creature(o))
            .map(|o| o.hop.as_ref().map_or(o.center(), |h| h.position))
            .map(|p| (p - at).xz())
            .filter(|d| d.length_squared() > 0.25 && d.length_squared() < 49.)
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))?;
        if self.friendly() && other.length_squared() > 6.25 {
            Some(other)
        } else if self.aggressive() && other.length_squared() < 6.25 {
            Some(-other)
        } else {
            None
        }
    }
}

pub(crate) fn of(o: &crate::town::Object) -> Personality {
    o.animal_life
        .as_ref()
        .and_then(|l| l.personality)
        .unwrap_or_default()
}

/// Applied to every live animal after births, placement and loading old saves.
/// Species registration supplies eligibility. No species-specific trait list is needed.
pub(crate) fn assign(m: &mut Map) {
    for a in &mut m.colony.fauna.animals {
        a.personality.get_or_insert_with(Personality::random);
    }
    for o in &mut m.objects {
        if creature(o) {
            let at = o.pos();
            let life = o
                .animal_life
                .get_or_insert_with(|| Box::new(creatures::Life::founder(at)));
            life.personality.get_or_insert_with(Personality::random);
        }
    }
    for (_, life) in &mut m.colony.fauna.aquatic {
        life.personality.get_or_insert_with(Personality::random);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_registered_animals_keep_personality_after_reload() {
        let mut m = Map::blank(32);
        m.colony.fauna = populate(&m);
        let bodies = wildlife::BODIES.snapshot();
        for kind in [BIRD, CAT, "Hare", SQUIRREL]
            .into_iter()
            .chain(bodies.keys().map(String::as_str))
        {
            m.objects.push(crate::town::Object::at(kind, 1, 1, 0));
        }
        m.objects.push(crate::town::Object::at("Tree", 0, 0, 0));
        creatures::tick_water(&mut m, [([0, 0, 5], false)].into_iter(), 0.1, None);
        assign(&mut m);
        assert!(
            m.colony
                .fauna
                .animals
                .iter()
                .all(|a| a.personality.is_some())
        );
        assert!(
            m.objects.iter().filter(|o| creature(o)).all(|o| o
                .animal_life
                .as_ref()
                .unwrap()
                .personality
                .is_some())
        );
        assert!(m.objects.last().unwrap().animal_life.is_none());
        assert!(m.colony.fauna.aquatic[0].1.personality.is_some());
        let bytes = serde_json::to_vec(&m).unwrap();
        let mut saved: Map = serde_json::from_slice(&bytes).unwrap();
        assign(&mut saved);
        for (old, new) in m.objects.iter().zip(&saved.objects) {
            assert_eq!(of(old), of(new));
        }
        for (old, new) in m
            .colony
            .fauna
            .animals
            .iter()
            .zip(&saved.colony.fauna.animals)
        {
            assert_eq!(old.personality, new.personality);
        }
        assert_eq!(m.colony.fauna.aquatic, saved.colony.fauna.aquatic);
    }

    #[test]
    fn clock_and_people_preferences_change_behavior() {
        let map = Map::blank(12);
        let p = [Vec3::X * 3.];
        let shy = Personality {
            people: People::Shy,
            ..default()
        };
        let owl = Personality {
            people: People::Curious,
            rhythm: Rhythm::Night,
            ..default()
        };
        assert!(shy.steer(&map, BIRD, Vec3::ZERO, &p).unwrap().x < 0.);
        assert!(owl.steer(&map, BIRD, Vec3::ZERO, &p).unwrap().x > 0.);
        assert!(creatures::should_sleep(100., false, owl.clock(720.), false));
        assert!(!creatures::should_sleep(100., false, owl.clock(0.), false));
    }
}
