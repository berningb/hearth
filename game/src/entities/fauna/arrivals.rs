//! New arrivals use the normal herd and roaming animal simulations.
use super::*;
use crate::town::Object;
use crate::town_land::scatter;

const LIMIT: usize = 36;
const HERD: [Kind; 6] = [Deer, Turkey, Chicken, Horse, Wolf, Bear];

fn count(m: &Map) -> usize {
    m.colony.fauna.animals.len()
        + m.objects
            .iter()
            .filter(|o| creature(o) && o.kind != BIRD)
            .count()
}

pub(crate) fn advance(m: &mut Map, previous_day: f64, next_day: f64) {
    // Half-day crossings survive save/load and do not depend on frame rate.
    let event = (next_day * 2.).floor() as i32;
    if event <= (previous_day * 2.).floor() as i32 || m.size < 12 || !m.colony.fauna.seeded {
        return;
    }
    let bits = scatter(event, m.seed.unwrap_or_default() as i32 ^ 0x2a9141);
    if bits % 4 == 0 || count(m) >= LIMIT {
        return;
    }
    arrive(m, bits);
}

fn arrive(m: &mut Map, bits: u32) {
    let bodies = wildlife::BODIES.snapshot();
    let mut walkers = vec!["Hare", CAT, SQUIRREL];
    for (key, body) in bodies.iter() {
        if !key.starts_with("Workshop/Game/assets/")
            || matches!(key.as_str(), CAT | EEL | "Workshop/Game/assets/ashfall")
            || !matches!(
                body.family.as_str(),
                "serpent" | "feline" | "quadruped" | "canine" | "generic"
            )
            || !crate::templates::flag(key, "roam", true)
            || matches!(
                key.rsplit('/').next(),
                Some(
                    "bird"
                        | "wildlife"
                        | "courser"
                        | "hen"
                        | "stag"
                        | "gobbler"
                        | "hare"
                        | "hawk"
                        | "fish"
                        | "perch"
                        | "koi"
                        | "frog"
                        | "turtle"
                )
            )
        {
            continue;
        }
        walkers.push(key.as_str());
    }
    walkers.sort_unstable();
    let pick = bits.rotate_right(7) as usize % (HERD.len() + walkers.len());
    if m.colony.fauna.wilderness && matches!(HERD.get(pick), Some(Horse)) {
        return;
    }
    let visitor = if pick < HERD.len() {
        None
    } else {
        Some(walkers[pick - HERD.len()])
    };
    let radius = visitor
        .and_then(|k| bodies.get(k))
        .map_or(0.5, |b| b.half[0].max(b.half[1]) * 1.2);
    let inset = (radius + 0.5).floor() as i32;
    let low = -m.size / 2 + inset;
    let high = (m.size - 1) / 2 - inset;
    if high - low < 5 {
        return;
    }
    let directions = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X];
    for attempt in 0..40 {
        let seed = scatter(attempt, bits as i32);
        let yaw = (seed % 4) as usize;
        let dir = directions[yaw];
        let along = low + 1 + (seed.rotate_left(9) % (high - low - 1) as u32) as i32;
        let p = m.world_center + match yaw {
            0 => ivec2(along, low),
            1 => ivec2(low, along),
            2 => ivec2(along, high),
            _ => ivec2(high, along),
        };
        let point = |q: IVec2| vec3(q.x as f32 + 0.5, 0., q.y as f32 + 0.5);
        let Some(start) = ground(m, point(p)) else {
            continue;
        };
        let clear = |at: IVec2| {
            m.tile(at.x, at.y).kind != "Water"
                && ground(m, point(at)).is_some_and(|f| (f.y - start.y).abs() <= 0.25)
                && !m.objects.iter().any(|o| {
                    o.level == 0
                        && !o.decor
                        && (o.contains(at)
                            || (creature(o) || o.person.is_some())
                                && o.center().xz().distance(point(at).xz()) < radius + 1.)
                })
                && m.colony
                    .fauna
                    .animals
                    .iter()
                    .map(|a| a.position)
                    .chain(m.colony.fauna.carts.iter().map(|a| a.position))
                    .chain(m.colony.fauna.troughs.iter().copied())
                    .all(|v| v.xz().distance(point(at).xz()) > radius + 1.1)
        };
        if !(0..=3).all(|i| clear(p + dir * i)) {
            continue;
        }
        let heading = yaw as f32 * std::f32::consts::FRAC_PI_2;
        if let Some(kind) = visitor {
            let mut o = Object::at(kind, p.x, p.y, 0);
            o.yaw = yaw as i32;
            o.animal_life = Some(Box::new(creatures::Life::founder(p)));
            if !wildlife::valid(m, &o) {
                continue;
            }
            let mut dest = o.clone();
            dest.x += dir.x;
            dest.z += dir.y;
            if !wildlife::valid(m, &dest) {
                continue;
            }
            o.hop = Some(Box::new(Hop {
                position: start,
                heading,
                dest: p + dir,
                turn: seed as usize,
                duration: match kind {
                    "Hare" => 0.36,
                    CAT => 0.85,
                    SQUIRREL => 0.58,
                    _ => crate::templates::number(kind, "step_seconds", 0.98),
                },
                ..default()
            }));
            m.objects.push(o);
        } else {
            let kind = HERD[pick];
            let variant = if kind == Horse && bits.rotate_left(5) % 4 == 0 {
                ASHFALL
            } else {
                bits.rotate_left(9) as usize % 3
            };
            let mut a = new_animal(kind, variant, start, heading, 0.);
            life::founder(&mut a, &m.colony.fauna.animals);
            a.home = ground(m, point(p + dir * 3)).unwrap();
            a.returning = true;
            m.colony.fauna.animals.push(a);
        }
        m.colony.fauna.creature_revision += 1;
        return;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dry_edge_only_and_bounded_clock_arrivals() {
        let mut m = Map::blank(32);
        m.colony.fauna.seeded = true;
        for t in &mut m.tiles {
            t.height = 0;
            t.kind = "Water".into();
        }
        arrive(&mut m, 0);
        assert_eq!(count(&m), 0);
        for t in &mut m.tiles {
            t.kind.clear();
        }
        advance(&mut m, 0., 0.49);
        assert_eq!(count(&m), 0);
        arrive(&mut m, 0);
        let a = &m.colony.fauna.animals[0];
        assert!(a.home.xz().abs().max_element() < a.position.xz().abs().max_element());
        let copy = a.clone();
        m.colony.fauna.animals.resize(LIMIT, copy);
        advance(&mut m, 0.49, 0.51);
        assert_eq!(count(&m), LIMIT);
    }
}
