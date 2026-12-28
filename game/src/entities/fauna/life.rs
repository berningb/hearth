//! Age and breeding use settlement days, independent of render and simulation speed.
use super::*;
use crate::town_colony::DAY_SECONDS;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Life {
    #[serde(default = "random_size")]
    size: f32,
    days: f64,
    male: Option<bool>,
    due: Option<f64>,
    fertile: f64,
    deprived: f64,
    #[serde(skip)]
    companion: Option<Vec3>,
}
impl Default for Life {
    fn default() -> Self {
        Self {
            days: 6.,
            size: random_size(),
            male: None,
            due: None,
            fertile: 0.,
            deprived: 0.,
            companion: None,
        }
    }
}

fn roll() -> f32 {
    use std::hash::BuildHasher;
    (std::hash::RandomState::new().hash_one("growth") % 10000) as f32 / 10000.
}
pub(super) fn random_size() -> f32 {
    0.80 + 0.40 * roll()
}

pub(super) fn founder_age(mature: f32, elder: f32, cohort: Option<usize>) -> f32 {
    let t = roll();
    match cohort.unwrap_or_else(|| (roll() * 6.) as usize) {
        2 => mature * (0.18 + t * 0.64),
        3 => elder + mature * t,
        _ => mature + (elder - mature) * t * 0.8,
    }
}
pub(super) fn founder(a: &mut Animal, existing: &[Animal]) {
    let mut peers = existing.iter().filter(|b| b.kind == a.kind);
    let cohort = peers.clone().count();
    // Keep the first two working adults visibly distinct even on a small map.
    if cohort < 2 {
        let sign = peers.next().map_or_else(
            || if a.life.size < 1. { -1. } else { 1. },
            |first| if first.life.size < 1. { 1. } else { -1. },
        );
        a.life.size = 1. + sign * (0.14 + 0.06 * roll());
    }
    let s = stats(a.kind);
    a.life.days = founder_age(s.mature as f32, (s.lifespan * 0.8) as f32, Some(cohort)) as f64;
}
pub(super) fn adopt(a: &mut Animal, previous: &creatures::Life) {
    let s = stats(a.kind);
    let (days, size) = previous.herd_growth(s.mature as f32, s.lifespan as f32);
    a.life.days = days as f64;
    a.life.size = size;
}
pub(crate) fn stage(age: f32, mature: f32, elder: f32) -> &'static str {
    if age < mature {
        "Young"
    } else if age >= elder {
        "Old"
    } else {
        "Adult"
    }
}
pub(super) fn growth(age: f32, mature: f32) -> f32 {
    0.48 + 0.52 * (age / mature).clamp(0., 1.)
}
pub(crate) fn size_label(scale: f32) -> String {
    format!("{:.0}% of typical adult", 100. * scale)
}

struct Stats {
    mature: f64,
    lifespan: f64,
    gestation: f64,
    health: f32,
    damage: f32,
    portions: u32,
}
fn stats(kind: Kind) -> Stats {
    let (mature, lifespan, gestation, health, damage, portions) = match kind {
        Horse => (5., 72., 5., 145., 18., 9),
        Wolf => (3., 42., 2., 72., 10., 5),
        Bear => (5., 64., 4., 160., 21., 10),
        Deer => (4., 48., 3., 78., 13., 7),
        Turkey => (2., 28., 2., 35., 6., 4),
        Chicken => (1.5, 20., 1., 22., 3., 2),
    };
    Stats {
        mature,
        lifespan,
        gestation,
        health,
        damage,
        portions,
    }
}
pub(crate) fn grown(a: &Animal) -> bool {
    a.life.days >= stats(a.kind).mature
}
pub(crate) fn old(a: &Animal) -> bool {
    a.life.days >= stats(a.kind).lifespan * 0.8
}
pub(crate) fn scale(a: &Animal) -> f32 {
    let size = if a.kind == Horse {
        1. + (a.life.size - 1.) * 0.5
    } else {
        a.life.size
    };
    size * maturity(a)
}
fn maturity(a: &Animal) -> f32 {
    growth(a.life.days as f32, stats(a.kind).mature as f32)
}
fn vigor(a: &Animal) -> f32 {
    if old(a) { 0.75 } else { maturity(a) }
}
pub(crate) fn hp(a: &Animal) -> f32 {
    (stats(a.kind).health * vigor(a)).round()
}
pub(crate) fn attack(a: &Animal) -> f32 {
    (stats(a.kind).damage * vigor(a)).round()
}
pub(crate) fn meat(a: &Animal) -> u32 {
    (stats(a.kind).portions as f32 * maturity(a).powi(2))
        .round()
        .max(1.) as u32
}
pub(crate) fn label(a: &Animal) -> String {
    let s = stats(a.kind);
    let stage = stage(
        a.life.days as f32,
        s.mature as f32,
        (s.lifespan * 0.8) as f32,
    );
    let pregnancy = if a.life.due.is_some() {
        " Expecting"
    } else {
        ""
    };
    let sex = match a.life.male {
        Some(true) => "M",
        Some(false) => "F",
        None => "?",
    };
    format!("{stage} {sex}  {:.1}d{pregnancy}", a.life.days)
}
fn fit(a: &Animal) -> bool {
    grown(a)
        && (a.zone.is_none() && !(a.needs_pen() && (a.kind.domestic() || a.tamed))
            || a.zone_state == pasture::State::Inside)
        && !old(a)
        && !a.hitched
        && a.tether.is_none()
        && !a.swimming
        && a.order.is_none()
        && a.food.min(a.water).min(a.energy) > 35.
        && a.wounds == 0.
        && a.alarm <= 0.
}
pub(super) fn companion(a: &Animal) -> Option<Vec3> {
    a.life.companion
}
pub(super) fn tick(m: &mut Map, dt: f32) {
    if dt <= 0. {
        return;
    }
    let days = f64::from(dt) / f64::from(DAY_SECONDS);
    let f = &mut m.colony.fauna;
    let mut counts = [0usize; Kind::Bear as usize + 1];
    for a in &mut f.animals {
        let count = &mut counts[a.kind as usize];
        a.life.male.get_or_insert(*count % 2 == 1);
        *count += 1;
        a.life.days += days;
        a.life.deprived = if a.food.min(a.water) <= 0. {
            a.life.deprived + days
        } else {
            (a.life.deprived - days * 2.).max(0.)
        };
    }
    for i in (0..m.colony.fauna.animals.len()).rev() {
        let a = &m.colony.fauna.animals[i];
        if a.life.days >= stats(a.kind).lifespan || a.life.deprived >= 1.5 || a.wounds >= hp(a) {
            use super::death::Cause;
            let cause = if a.life.days >= stats(a.kind).lifespan {
                Cause::Age
            } else if a.life.deprived >= 1.5 {
                Cause::deprived(a.food, a.water)
            } else {
                Cause::Hunted
            };
            crate::town_harvest::fallen_from(m, i, cause);
        }
    }
    let f = &m.colony.fauna;
    // Update social decisions once per simulated second. Offspring stay near adults and prospective mates seek company.
    if (f.elapsed + dt).floor() == f.elapsed.floor() {
        return;
    }
    for i in 0..m.colony.fauna.animals.len() {
        let f = &m.colony.fauna;
        let a = &f.animals[i];
        let age = a.life.days;
        let spec = stats(a.kind);
        let space = f.animals.len() < 48 && counts[a.kind as usize] < 14;
        if a.life.due.is_some_and(|due| age >= due)
            && space
            && !a.swimming
            && a.rise == 0.
            && let Some(pos) = spawn_in(m, f, cell(a.position), a.assigned(m))
        {
            let mut baby = new_animal(a.kind, a.variant, pos, a.heading, 2.);
            baby.tamed = a.tamed;
            baby.zone = a.zone;
            baby.life.days = 0.;
            baby.life.male = Some(counts[a.kind as usize] % 2 == 1);
            counts[a.kind as usize] += 1;
            let f = &mut m.colony.fauna;
            f.animals[i].life.due = None;
            f.animals[i].life.fertile = age + spec.gestation;
            f.animals.push(baby);
            continue;
        }
        let mate = space
            && a.life.due.is_none()
            && age >= a.life.fertile
            && a.life.male == Some(false)
            && fit(a)
            && ridden(m) != Some(i);
        let nearby = if mate || !grown(a) || a.personality.is_some_and(|p| p.friendly()) {
            f.animals
                .iter()
                .enumerate()
                .filter(|(j, b)| {
                    *j != i
                        && b.kind == a.kind
                        && b.tamed == a.tamed
                        && b.zone == a.zone
                        && grown(b)
                        && (!mate || b.life.male == Some(true) && fit(b) && ridden(m) != Some(*j))
                })
                .map(|(_, b)| (a.position.distance(b.position), b.position))
                .filter(|(d, _)| *d < 24.)
                .min_by(|x, y| x.0.total_cmp(&y.0))
        } else {
            None
        };
        let stock = a.kind.domestic() || a.tamed;
        let life = &mut m.colony.fauna.animals[i].life;
        life.companion = None;
        if let Some((distance, pos)) = nearby {
            // Livestock pair within the yard. Keep adult stock near their home
            // instead of sending them through work areas in pursuit of a mate.
            if distance > (if stock && mate { 5. } else { 2.5 }) {
                if stock && mate {
                    continue;
                }
                life.companion = Some(pos);
            } else if mate {
                life.due = Some(age + spec.gestation);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pair_birth_growth_death_and_reload() {
        let mut m = Map::blank(32);
        for x in [0.5, 2.5] {
            m.colony
                .fauna
                .animals
                .push(new_animal(Deer, 0, vec3(x, 0., 0.5), 0., 0.));
        }
        tick(&mut m, 1.);
        assert!(m.colony.fauna.animals[0].life.due.is_some());
        m = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        tick(&mut m, 3. * DAY_SECONDS);
        assert_eq!(m.colony.fauna.animals.len(), 3);
        let baby = &m.colony.fauna.animals[2];
        assert!(meat(baby) < 7 && hp(baby) < 78. && attack(baby) < 13.);
        tick(&mut m, 4. * DAY_SECONDS);
        assert_eq!(meat(&m.colony.fauna.animals[2]), 7);
        m.colony.fauna.animals[0].life.days = 48.;
        m.colony.fauna.animals[1].water = 0.;
        tick(&mut m, 1.6 * DAY_SECONDS);
        assert_eq!(m.debris.len(), 2);
    }
}
