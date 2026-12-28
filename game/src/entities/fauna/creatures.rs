use super::*;

const ADULT_DAY: f32 = 1.;
const ELDER_DAY: f32 = 10.;
const OLD_AGE: f32 = 15.;
const LIMIT: usize = 24;
const BIRTH_INTERVAL: f32 = 2.;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Life {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) personality: Option<traits::Personality>,
    #[serde(default = "life::random_size")]
    size: f32,
    age: f32,
    female: bool,
    food: f32,
    water: f32,
    rest: f32,
    fertile_at: f32,
    deprivation: f32,
    #[serde(default)]
    asleep: bool,
}

impl Life {
    pub(crate) fn natural_death(&self) -> Option<super::death::Cause> {
        use super::death::Cause;
        if self.age >= OLD_AGE {
            Some(Cause::Age)
        } else if self.deprivation >= crate::town_colony::DAY_SECONDS * 0.25 {
            Some(Cause::deprived(self.food, self.water))
        } else {
            None
        }
    }

    pub(crate) fn need_levels(&self) -> [f32; 3] {
        [self.food, self.water, self.rest]
    }

    pub(crate) fn scale(&self) -> f32 {
        self.size * life::growth(self.age, ADULT_DAY)
    }
    pub(super) fn herd_growth(&self, mature: f32, lifespan: f32) -> (f32, f32) {
        let elder = 0.8 * lifespan;
        let days = if self.age < ADULT_DAY {
            mature * self.age / ADULT_DAY
        } else if self.old() {
            elder + (lifespan - elder) * (self.age - ELDER_DAY) / (OLD_AGE - ELDER_DAY)
        } else {
            mature + (elder - mature) * (self.age - ADULT_DAY) / (ELDER_DAY - ADULT_DAY)
        };
        (days, self.size)
    }
    pub(crate) fn old(&self) -> bool {
        self.age >= ELDER_DAY
    }
    pub(crate) fn label(&self) -> String {
        let stage = life::stage(self.age, ADULT_DAY, ELDER_DAY);
        let sex = if self.female { "F" } else { "M" };
        format!("{stage} {sex}  {:.1}d", self.age)
    }
    pub(super) fn founder(at: IVec2) -> Self {
        Self::new(at, life::founder_age(ADULT_DAY, ELDER_DAY, None))
    }

    pub(crate) fn bird(at: IVec2, age: f32, female: bool) -> Self {
        let mut life = Self::new(at, age);
        life.female = female;
        life.fertile_at = ADULT_DAY;
        life
    }
    pub(crate) fn nesting(&self, female: bool) -> bool {
        self.female == female
            && (ADULT_DAY..ELDER_DAY).contains(&self.age)
            && (!female || self.age >= self.fertile_at)
            && self.food.min(self.water).min(self.rest) >= 55.
    }
    pub(crate) fn brood(&mut self) {
        self.fertile_at = self.age + BIRTH_INTERVAL;
    }
    fn new(at: IVec2, age: f32) -> Self {
        let seed =
            (at.x as u32).wrapping_mul(0x85eb_ca6b) ^ (at.y as u32).wrapping_mul(0xc2b2_ae35);
        Self {
            personality: None,
            size: life::random_size(),
            age,
            female: (seed ^ (seed >> 16)) & 1 == 0,
            food: 100.,
            water: 100.,
            rest: 100.,
            fertile_at: ADULT_DAY + BIRTH_INTERVAL,
            deprivation: 0.,
            asleep: false,
        }
    }
}

fn breeder(o: &crate::town::Object) -> bool {
    creature(o)
        && o.hp() * 3 >= o.max_hp() * 2
        && o.animal_order.is_none()
        && o.dog_order.is_none()
        && !crate::town_health::urgency(o)
}

pub(super) fn metabolism(food: &mut f32, water: &mut f32, dt: f32, forage: bool) {
    *food = (*food + dt * if forage { 2. } else { -0.27 }).clamp(0., 100.);
    *water = (*water + dt * if forage { 2. } else { -0.39 }).clamp(0., 100.);
}

pub(super) fn energy(rest: &mut f32, asleep: bool, recover: bool, dt: f32) {
    *rest = (*rest
        + dt * if asleep {
            2.
        } else if recover {
            0.48
        } else {
            -0.21
        })
    .clamp(0., 100.);
}

impl Life {
    fn tick(&mut self, dt: f32, minutes: f32, idle: bool, alert: bool, injured: bool, can_sleep: bool) {
        self.age += dt / crate::town_colony::DAY_SECONDS;
        self.asleep = can_sleep && idle && !alert && should_sleep(self.rest, self.asleep, minutes, injured);
        let forage = idle && !alert && !self.asleep;
        metabolism(&mut self.food, &mut self.water, dt, forage);
        energy(&mut self.rest, self.asleep, !can_sleep && idle && !alert, dt);
        if self.food == 0. || self.water == 0. {
            self.deprivation += dt;
        } else {
            self.deprivation = (self.deprivation - dt).max(0.);
        }
    }
}

// Catch keys already identify spawned and released aquatic animals across saves.
pub(crate) fn aquatic(map: &Map, key: [i32; 3]) -> Option<&Life> {
    let animals = &map.colony.fauna.aquatic;
    animals
        .binary_search_by_key(&key, |a| a.0)
        .ok()
        .map(|i| &animals[i].1)
}

pub(crate) fn aquatic_traits(map: &Map, key: [i32; 3]) -> traits::Personality {
    aquatic(map, key)
        .and_then(|life| life.personality)
        .unwrap_or_default()
}

pub(crate) fn aquatic_sleep(map: &Map, key: [i32; 3]) -> bool {
    aquatic(map, key).is_some_and(|l| l.asleep)
}

pub(crate) fn tick_water(
    map: &mut Map,
    keys: impl Iterator<Item = ([i32; 3], bool)>,
    dt: f32,
    lure: Option<[i32; 3]>,
) {
    if dt <= 0. {
        return;
    }
    let rows = &mut map.colony.fauna.aquatic;
    rows.retain(|(key, _)| !map.caught.contains(key));
    for (key, can_sleep) in keys {
        if map.caught.contains(&key) {
            continue;
        }
        let i = rows
            .binary_search_by_key(&key, |a| a.0)
            .unwrap_or_else(|i| {
                rows.insert(i, (key, Life::founder(ivec2(key[0], key[1]))));
                i
            });
        let life = &mut rows[i].1;
        let forage = life.food < 75. || life.water < 75.;
        let minutes = life
            .personality
            .unwrap_or_default()
            .clock(map.colony.minutes);
        let resting = should_sleep(life.rest, life.asleep, minutes, false);
        life.tick(dt, minutes, resting || forage, lure == Some(key), false, can_sleep);
    }
}

pub(super) fn should_sleep(energy: f32, asleep: bool, minutes: f32, injured: bool) -> bool {
    injured || !(360.0..1320.).contains(&minutes) || energy < 18. || (asleep && energy < 90.)
}

pub(crate) fn sleeping(o: &crate::town::Object) -> bool {
    !o.dead()
        && o.animal_life.as_ref().is_some_and(|life| life.asleep)
        && o.hop
            .as_ref()
            .is_none_or(|h| !h.air && !h.swimming && h.duration == 0.)
}

pub(super) fn update(m: &mut Map, i: usize, danger: bool, dt: f32) -> bool {
    let dry = super::dry_rest(m, m.objects[i].pos());
    let o = &mut m.objects[i];
    let idle = o
        .hop
        .as_ref()
        .is_none_or(|h| h.duration == 0. && !h.swimming && !h.air && h.hit <= 0. && h.strike <= 0.);
    let at = o.pos();
    let injured = crate::town_health::urgency(o);
    let life = o
        .animal_life
        .get_or_insert_with(|| Box::new(Life::founder(at)));
    life.tick(
        dt,
        life.personality.unwrap_or_default().clock(m.colony.minutes),
        idle,
        danger || o.dog_order.is_some_and(|goal| goal != at.to_array()),
        injured,
        dry,
    );
    if life.natural_death().is_some() {
        let hp = o.max_hp() as f32;
        crate::town_health::hurt(o, hp);
        o.animal_order = None;
        m.colony.fauna.creature_revision += 1;
        return true;
    }
    life.asleep
}

pub(super) fn breed(m: &mut Map, previous_day: f32, next_day: f32) {
    if previous_day.floor() == next_day.floor() {
        return;
    }
    let mut counts = HashMap::<String, usize>::new();
    for o in m.objects.iter().filter(|o| creature(o)) {
        *counts.entry(o.kind.clone()).or_default() += 1;
    }
    let count = m.objects.len();
    for i in 0..count {
        let mother = &m.objects[i];
        let limit = if mother.kind == "Hare" { LIMIT } else { 14 };
        if mother.kind == BIRD || !breeder(mother) || counts[&mother.kind] >= limit {
            continue;
        }
        let Some(life) = &mother.animal_life else {
            continue;
        };
        if !life.female
            || life.age < life.fertile_at
            || life.age >= ELDER_DAY
            || life.food.min(life.water).min(life.rest) < 60.
        {
            continue;
        }
        let at = mother.pos();
        let mate = m.objects.iter().any(|o| {
            o.kind == mother.kind
                && breeder(o)
                && (o.pos() - at).length_squared() <= 64
                && o.animal_life
                    .as_ref()
                    .is_some_and(|mate| !mate.female && (ADULT_DAY..ELDER_DAY).contains(&mate.age))
        });
        if !mate {
            continue;
        }
        let Some(dest) = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
            .into_iter()
            .map(|offset| at + offset)
            .find(|dest| {
                let p = vec3(dest.x as f32 + 0.5, m.base(mother), dest.y as f32 + 0.5);
                m.inside(*dest)
                    && footing(m, p, None).is_some_and(|(floor, _)| {
                        (floor.y - p.y).abs() <= 0.5 && m.tile(dest.x, dest.y).kind != "Water"
                    })
                    && !m.objects.iter().any(|o| {
                        o.level == 0
                            && (o.contains(*dest)
                                || o.hop.as_ref().is_some_and(|hop| hop.dest == *dest))
                    })
                    && !m
                        .colony
                        .fauna
                        .animals
                        .iter()
                        .any(|a| cell(a.position) == *dest)
            })
        else {
            continue;
        };
        let mut young = crate::town::Object::at(&mother.kind, dest.x, dest.y, 0);
        if !wildlife::valid(m, &young) {
            continue;
        }
        *counts.get_mut(&mother.kind).unwrap() += 1;
        let life = m.objects[i].animal_life.as_mut().unwrap();
        life.fertile_at = life.age + BIRTH_INTERVAL;
        young.animal_life = Some(Box::new(Life::new(dest, 0.)));
        m.objects.push(young);
        m.colony.fauna.creature_revision += 1;
    }
}

pub(crate) fn scale(o: &crate::town::Object) -> f32 {
    o.animal_life.as_deref().map_or(1., Life::scale)
}
pub(crate) fn status(o: &crate::town::Object) -> (String, String, &'static str) {
    let fallback;
    let life = if let Some(life) = o.animal_life.as_deref() {
        life
    } else {
        fallback = Life::new(o.pos(), ADULT_DAY);
        &fallback
    };
    let activity = match o.hop.as_deref() {
        _ if sleeping(o) => "Sleeping",
        Some(h) if h.strike > 0. => "Attacking",
        Some(h) if h.swimming => "Swimming",
        Some(h) if h.air && o.kind == BIRD => "Flying",
        Some(h) if h.air => "Jumping",
        Some(h) if h.duration > 0. && o.kind == "Hare" => "Hopping",
        Some(h) if h.duration > 0. => "Walking",
        _ if o.kind == BIRD => o.flight.as_deref().map_or("Perched", |f| f.activity()),
        _ if o.kind == SQUIRREL => {
            if o.squirrel_seed.is_some() {
                "Caching seed"
            } else {
                "Exploring"
            }
        }
        _ if o.dog_order.is_some() => "Drafted",
        _ => "Idle",
    };
    (
        life.label(),
        format!(
            "Food {:.0}   Water {:.0}   Rest {:.0}",
            life.food, life.water, life.rest
        ),
        activity,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::town::Object;

    #[test]
    fn water_wakes_land_animals_and_only_fish_sleep_while_swimming() {
        let mut m = Map::blank(16);
        m.colony.minutes = 1380.;
        m.objects.push(Object::at("Hare", 0, 0, 0));
        assert!(update(&mut m, 0, false, 0.1));
        m.cell(IVec2::ZERO).kind = "Water".into();
        assert!(!update(&mut m, 0, false, 0.1));
        assert!(!sleeping(&m.objects[0]));
        let fish = [0, 0, 0];
        let turtle = [0, 0, 5];
        let frog = [0, 0, 6];
        tick_water(&mut m, [(fish, true), (turtle, false), (frog, true)].into_iter(), 0.1, None);
        assert!(aquatic_sleep(&m, fish) && aquatic_sleep(&m, frog));
        assert!(!aquatic_sleep(&m, turtle));
        tick_water(&mut m, [(frog, false)].into_iter(), 0.1, None);
        assert!(!aquatic_sleep(&m, frog));
    }

    #[test]
    fn registered_animals_inherit_needs_sleep_and_hunt_eligibility() {
        let mut m = Map::blank(32);
        m.colony.minutes = 1380.;
        for kind in ["Hare", BIRD, CAT, SQUIRREL]
            .into_iter()
            .chain(wildlife::BODIES.snapshot().keys().map(String::as_str))
        {
            let mut o = Object::at(kind, 1, 1, 0);
            assert!(crate::settlement::animals::prey(&o), "{kind}");
            o.decor = true;
            assert!(!creature(&o));
            o.decor = false;
            m.objects.push(o);
            assert!(update(&mut m, 0, false, 1.));
            let mut saved: Object =
                serde_json::from_str(&serde_json::to_string(&m.objects[0]).unwrap()).unwrap();
            assert!(sleeping(&saved));
            assert!(saved.animal_life.as_ref().unwrap().food < 100.);
            saved.hop = Some(Box::new(Hop {
                air: true,
                ..default()
            }));
            assert!(!sleeping(&saved));
            m.objects.clear();
        }
    }

    #[test]
    fn hare_flees_and_cannot_jump_into_the_pawn() {
        let mut m = Map::blank(24);
        m.colony.minutes = 720.;
        m.objects.push(Object::at("Hare", 0, 0, 0));
        let mut pawn = Object::at("Villager", 0, -2, 0);
        pawn.person = Some(Box::new(crate::town_colony::Person::new(&m, &pawn, 0)));
        m.objects.push(pawn);
        for _ in 0..25 {
            advance_creatures(&mut m, &HashSet::new(), 0.04);
        }
        assert!(m.objects[0].pos().y > 0);
    }

    #[test]
    fn hare_pair_birth_load_and_old_age_preserve_object_indices() {
        let mut m = Map::blank(24);
        m.objects.push(Object::at("Hare", 0, 0, 0));
        m.objects.push(Object::at("Hare", 2, 0, 0));
        for (i, o) in m.objects.iter_mut().enumerate() {
            let mut life = Life::new(o.pos(), 4.);
            life.female = i == 0;
            o.animal_life = Some(Box::new(life));
        }
        breed(&mut m, 0.9, 1.);
        assert_eq!(m.objects.len(), 3);
        let mut m: Map = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(m.objects[2].animal_life.as_ref().unwrap().age, 0.);
        m.objects[0].animal_life.as_mut().unwrap().age = OLD_AGE;
        assert!(update(&mut m, 0, false, 0.02));
        assert!(m.objects[0].dead());
        assert_eq!(m.objects.len(), 3);
    }
}
