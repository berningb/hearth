use super::*;
use crate::{inventory::*, settlement, town_harvest as harvest};

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum Source {
    Feeder,
    Crop([i32; 2]),
    Field([i32; 2]),
    Plant([i32; 2], usize),
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Cargo {
    pub food: usize,
    pub seed: usize,
    release_at: f32,
}

pub(super) fn seed(item: usize) -> Option<usize> {
    Some(match item {
        APPLE => APPLE_SEED,
        BERRIES => BERRY_SEED,
        BLUEBERRIES => BLUEBERRY_SEED,
        BLACKBERRIES => BLACKBERRY_SEED,
        GRAIN => WHEAT_SEED,
        seed if SEEDS.contains(&seed) => seed,
        _ => return None,
    })
}

impl Flight {
    pub(crate) fn species(&self) -> &'static str {
        match self.id % 3 {
            0 => "Thrush",
            1 => "Sparrow",
            _ => "Jay",
        }
    }

    fn foods(&self) -> &'static [usize] {
        match self.id % 3 {
            0 => &[
                BERRIES,
                BLUEBERRIES,
                BLACKBERRIES,
                APPLE,
                BERRY_SEED,
                BLUEBERRY_SEED,
                BLACKBERRY_SEED,
                APPLE_SEED,
                GRAIN,
                WHEAT_SEED,
            ],
            1 => &[
                GRAIN,
                WHEAT_SEED,
                COTTON_SEED,
                BERRIES,
                BLUEBERRIES,
                BLACKBERRIES,
                APPLE,
            ],
            _ => &[
                ACORN,
                PINECONE,
                APPLE,
                BLACKBERRIES,
                BLUEBERRIES,
                BERRIES,
                APPLE_SEED,
                GRAIN,
                WHEAT_SEED,
            ],
        }
    }

    pub(super) fn forage_trip(
        &self,
        m: &Map,
        start: Vec3,
        free: impl Fn(Vec3) -> bool,
    ) -> Option<(Vec3, Source)> {
        let foods = self.foods();
        let mut best = None;
        let mut best_score = f32::INFINITY;
        let deterrents: Vec<_> = m
            .objects
            .iter()
            .filter(|o| crate::ecology::scarecrow(o))
            .map(|o| o.center().xz())
            .collect();
        let mut consider = |pos: Vec3, kind: Source, food: usize| {
            let start_distance = start.xz().distance_squared(pos.xz());
            if !(4. ..=24. * 24.).contains(&start_distance)
                || deterrents
                    .iter()
                    .any(|p| crate::ecology::protected(*p, pos.xz()))
            {
                return;
            }
            let Some(priority) = foods.iter().position(|&f| f == food) else {
                return;
            };
            let score = start_distance + 20. * priority as f32
                - if kind == Source::Feeder { 60. } else { 0. };
            if score >= best_score {
                return;
            }
            let at = if kind == Source::Feeder {
                free(pos).then_some(pos + Vec3::Y * (0.15 * SCALE))
            } else {
                [Vec2::ZERO, Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
                    .into_iter()
                    .filter_map(|off| ground_roost(m, pos + vec3(off.x, 0., off.y)))
                    .find(|&at| free(at))
            };
            let Some(at) = at else { return };
            best_score = score;
            best = Some((at, kind));
        };
        if let Some(pos) = crate::ecology::feeder(m, start, foods) {
            consider(pos, Source::Feeder, foods[0]);
        }
        for object in &m.objects {
            if object.dead() || object.decor || object.level != 0 || object.group != 0 {
                continue;
            }
            if let Some(food) = plant_food(object) {
                consider(
                    object.center(),
                    Source::Plant(object.pos().to_array(), food),
                    food,
                );
            }
        }
        // Visit actual planted/harvested plots once. A large empty zone has no food.
        for plot in m
            .objects
            .iter()
            .filter(|o| o.zone_crop && settlement::is_crop(&o.kind))
        {
            let at = plot.pos().to_array();
            if !settlement::in_growing_zone(m, at) || plot.dead() || plot.decor || plot.level != 0 {
                continue;
            }
            let seed = if plot.kind == "Cotton" {
                COTTON_SEED
            } else {
                WHEAT_SEED
            };
            match plot.work_order {
                Some(0.) => consider(plot.center(), Source::Field(at), seed),
                Some(g) if g > 0. && g <= 0.18 => consider(plot.center(), Source::Crop(at), seed),
                _ => {}
            }
        }
        best
    }

    pub(super) fn forage_landed(&mut self, m: &mut Map) -> bool {
        if !self.perch || !self.ground || self.elapsed < self.duration + 0.45 {
            return false;
        }
        let Some(source) = self.foraging.take() else {
            return false;
        };
        if crate::ecology::scared(m, self.to) {
            return false;
        }
        let food = match source {
            Source::Feeder => crate::ecology::feed(m, self.to, self.foods()),
            Source::Crop(at) => settlement::steal_seed(m, at),
            Source::Field(at) => take_field_seed(m, at, self.foods()),
            Source::Plant(at, food) => take_plant_food(m, at, food),
        };
        if let Some(food) = food
            && let Some(seed) = seed(food)
        {
            self.cargo = Some(Cargo {
                food,
                seed,
                release_at: 0.24 + roll(&mut self.seed) * 0.6,
            });
            return true;
        }
        false
    }

    pub(super) fn release_in_flight(&mut self, map: &mut Map, people: &[Vec3], dt: f32) -> bool {
        let pos = self.position();
        let air = !self.perch || self.elapsed < self.duration;
        if !air || !map.inside(pos.xz().floor().as_ivec2()) {
            return false;
        }
        let startled = self.taking_off
            && self.elapsed < 0.5
            && people.iter().any(|p| p.distance_squared(pos) < 12.25);
        let hit = roll(&mut self.seed) < dt * if startled { 1.7 } else { 0.035 };
        if hit && let Some(material) = self.lose_material() {
            crate::ecology::spill(map, pos, material);
            return true;
        }
        if self
            .cargo
            .is_some_and(|c| hit || self.elapsed / self.duration.max(0.1) >= c.release_at)
        {
            let cargo = self.cargo.take().unwrap();
            crate::ecology::spill(map, pos, cargo.seed);
            return true;
        }
        if roll(&mut self.seed) < 0.003 * dt
            && map.drops.iter().filter(|d| d.loot.item == FEATHERS).count() < 24
        {
            crate::ecology::spill(map, pos, FEATHERS);
            return true;
        }
        false
    }
}

fn plant_food(object: &crate::town::Object) -> Option<usize> {
    if harvest::bush_size(object) < 1.
        || object.build_step.is_some()
        || object.harvest.as_ref().is_some_and(|h| h.fall > 0.)
    {
        return None;
    }
    if harvest::ripe_apples(object) {
        Some(APPLE)
    } else if harvest::bush_ready(object) && harvest::fruit(object) == harvest::Fruit::Ripe {
        Some(harvest::berry_item(object))
    } else if matches!(object.kind.as_str(), "Pine" | "Fir") {
        Some(PINECONE)
    } else if object.kind == "Tree" {
        Some(ACORN)
    } else {
        None
    }
}

fn take_plant_food(map: &mut Map, at: [i32; 2], item: usize) -> Option<usize> {
    let index = map.objects.iter().position(|o| {
        o.pos().to_array() == at
            && !o.dead()
            && o.level == 0
            && !o.decor
            && plant_food(o) == Some(item)
    })?;
    let (food, quantity) = match item {
        APPLE => harvest::take_apples(map, index)?,
        BERRIES | BLUEBERRIES | BLACKBERRIES => harvest::take_bush(map, index, 0)?,
        ACORN | PINECONE => return Some(item),
        _ => return None,
    };
    if quantity > 1 {
        let object = &map.objects[index];
        let at = object.center().with_y(map.base(object) + 0.02);
        let qty = quantity - 1;
        // Leave claimed pickups untouched. Haul jobs hold an exact snapshot.
        let stack = map.drops.iter().rposition(|d| {
            d.at == at.to_array() && d.loot.item == food
                && crate::items::CATALOG[food].stack && d.embedded.is_none()
                && d.loot.wear == 0 && d.loot.origin == 0
                && d.loot.fish.is_none() && d.loot.pack.is_none()
                && d.loot.qty.checked_add(qty).is_some_and(|n| n <= 75)
                && !crate::town_colony::claimed_drop(map, d)
        });
        if let Some(i) = stack {
            map.drops[i].loot.qty += qty;
        } else {
            harvest::product(map, at, food, qty, 0);
        }
    }
    Some(food)
}

fn take_field_seed(map: &mut Map, at: [i32; 2], foods: &[usize]) -> Option<usize> {
    if !settlement::harvested_field(map, at) || settlement::forbidden(map, at) {
        return None;
    }
    let index = map.drops.iter().position(|d| {
        let pos = Vec3::from_array(d.at);
        matches!(d.loot.item, WHEAT_SEED | COTTON_SEED)
            && foods.contains(&d.loot.item)
            && d.valid()
            && d.embedded.is_none()
            && pos.xz().floor().as_ivec2().to_array() == at
            && !crate::town_colony::claimed_drop(map, d)
    })?;
    let drop = &mut map.drops[index];
    let item = drop.loot.item;
    drop.loot.qty -= 1;
    if drop.loot.qty == 0 {
        map.drops.remove(index);
    }
    Some(item)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn berry_foraging_consumes_ripe_crop_and_releases_one_seed() {
        let mut map = Map::blank(32);
        map.objects
            .push(crate::town::Object::at("Blueberry bush", 0, 0, 0));
        let mut bird = Flight::settled(3, Vec3::splat(0.5), 17, 0.);
        bird.foraging = Some(Source::Plant([0, 0], BLUEBERRIES));
        assert!(bird.forage_landed(&mut map));
        assert_eq!(bird.cargo.unwrap().seed, BLUEBERRY_SEED);
        assert_eq!(map.drops[0].loot.qty, 1);
        assert!(take_plant_food(&mut map, [0, 0], BLUEBERRIES).is_none());
        let mut bird: Flight = serde_json::from_slice(&serde_json::to_vec(&bird).unwrap()).unwrap();
        bird.perch = false;
        bird.duration = 2.;
        bird.elapsed = 1.9;
        assert!(bird.release_in_flight(&mut map, &[], 0.));
        assert!(bird.cargo.is_none());
        assert!(!bird.release_in_flight(&mut map, &[], 0.));
    }
}
