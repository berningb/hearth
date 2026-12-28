use super::*;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Resident {
    home: [i32; 2],
    item: usize,
    stats: FishStats,
    since: f64,
}
impl Resident {
    // Native slots 0..7 stay reserved. Low byte stores the adult clearance
    // so movement and hook queries can still work without borrowing Map.
    fn catch(self, i: usize) -> Catch {
        Catch {
            key: [
                self.home[0],
                self.home[1],
                256 * (i as i32 + 1) + i32::from(self.stats.adult_cm),
            ],
            item: self.item,
        }
    }
    pub(super) fn grown(self, now: f64) -> FishStats {
        let mut s = self.stats;
        let days = (now - self.since).max(0.);
        let old = f64::from(s.length_cm.max(1));
        let cm = old + (f64::from(s.adult_cm) - old).max(0.) * days / (days + 36.);
        s.length_cm = cm.round() as u16;
        s.weight_g = (s.weight_g as f64 * (s.length_cm as f64 / old).powi(3)).round() as u32;
        s.age_months = s.age_months.saturating_add(days.floor() as u16);
        s
    }
}
pub(super) fn lookup(m: &Map, c: Catch) -> Option<Resident> {
    let i = (c.key[2] / 256 - 1) as usize;
    m.pond_fish.get(i).copied().filter(|r| r.catch(i) == c)
}
fn add(m: &mut Map, p: IVec2, item: usize, stats: FishStats) {
    let r = Resident {
        home: p.to_array(),
        item,
        stats,
        since: m.colony.fish_growth_days,
    };
    for (i, old) in m.pond_fish.iter_mut().enumerate() {
        if m.caught.remove(&old.catch(i).key) {
            *old = r;
            return;
        }
    }
    m.pond_fish.push(r);
}
fn fits(m: &Map, p: IVec2, adult: u16) -> Option<i32> {
    if !m.inside(p) {
        return None;
    }
    let h = m.tile(p.x, p.y).height;
    let center = p.as_vec2() + Vec2::splat(0.5);
    (wet(m, p, h)
        && if adult == 138 {
            eel::clear(m, center, h)
        } else {
            room(m, center, h, adult as f32 * 0.0058)
        })
    .then_some(h)
}
pub(super) fn living(m: &Map) -> impl Iterator<Item = (IVec2, i32, Catch)> + '_ {
    m.pond_fish.iter().enumerate().filter_map(|(i, r)| {
        let c = r.catch(i);
        let p = IVec2::from_array(r.home);
        if m.caught.contains(&c.key) || !matches!(c.item, FISH | PERCH | KOI) {
            return None;
        }
        Some((p, fits(m, p, r.stats.adult_cm)?, c))
    })
}
pub(crate) fn release(
    m: &mut Map,
    at: Vec3,
    item: usize,
    mut s: FishStats,
) -> Result<(), &'static str> {
    if !matches!(item, FISH | PERCH | KOI) {
        return Err("Only whole fish can swim");
    }
    if s.adult_cm == 0 {
        // Early saves stored eels under Fish. Their mass per cm cubed
        // lies well below even the leanest round-bodied catch.
        s.adult_cm = if item == FISH && (s.weight_g as f64) < 0.005 * (s.length_cm as f64).powi(3) {
            138
        } else if s.length_cm > 86 {
            128
        } else {
            86
        };
    }
    let base = at.xz().floor().as_ivec2();
    let (p, _) = (-3..=3)
        .flat_map(|x| (-3..=3).map(move |z| base + ivec2(x, z)))
        .filter_map(|p| {
            let h = fits(m, p, s.adult_cm)?;
            let d = at.distance_squared(vec3(p.x as f32 + 0.5, h as f32 * 0.25, p.y as f32 + 0.5));
            (d <= 9.).then_some((p, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .ok_or("Move closer to open water")?;
    add(m, p, item, s);
    Ok(())
}
pub(super) fn school_size(p: IVec2) -> i32 {
    3 + (p.x + p.y * 11).rem_euclid(3)
}

#[derive(Default)]
struct Pond {
    cells: usize,
    native: usize,
    count: usize,
    pairs: BTreeMap<(usize, bool), Vec<Catch>>,
}
pub(crate) fn breed(m: &mut Map) {
    let water = water_cells(m);
    let mut ids = HashMap::new();
    let mut ponds = Vec::new();
    for &(p, h) in &water {
        if ids.contains_key(&p) {
            continue;
        }
        let mut pond = Pond::default();
        let mut todo = vec![p];
        ids.insert(p, ponds.len());
        while let Some(q) = todo.pop() {
            pond.cells += 1;
            for d in [IVec2::X, IVec2::Y, -IVec2::X, -IVec2::Y] {
                let next = q + d;
                if wet(m, next, h) && !ids.contains_key(&next) {
                    ids.insert(next, ponds.len());
                    todo.push(next);
                }
            }
        }
        ponds.push(pond);
    }
    let mut record = |p: IVec2, c: Catch, native: bool| {
        let Some(&id) = ids.get(&p) else { return };
        let pond = &mut ponds[id];
        pond.native += native as usize;
        if m.caught.contains(&c.key) {
            return;
        }
        pond.count += 1;
        if c.stats_at(m).age_months >= 12 {
            pond.pairs.entry((c.item, c.is_eel())).or_default().push(c);
        }
    };
    for (i, (p, _)) in sites(m, &water).into_iter().enumerate() {
        let item = [FISH, PERCH, KOI][(i + m.seed.unwrap_or_default() as usize) % 3];
        for slot in 0..school_size(p) {
            let c = Catch {
                key: [p.x, p.y, slot],
                item,
            };
            if fits(m, p, c.adult_length() as u16).is_some() {
                record(p, c, true)
            }
        }
    }
    for (p, _) in eel::sites(m, &water) {
        record(
            p,
            Catch {
                key: [p.x, p.y, eel::SLOT],
                item: FISH,
            },
            true,
        )
    }
    for (p, _, c) in living(m) {
        record(p, c, false)
    }
    let season = (m.colony.fish_growth_days / 3.) as usize;
    for pond in ponds {
        let cap = (pond.native + pond.cells.div_ceil(24)).max(4);
        if pond.count >= cap {
            continue;
        }
        let pairs: Vec<_> = pond.pairs.into_values().filter(|v| v.len() >= 2).collect();
        if pairs.is_empty() {
            continue;
        }
        let parents = &pairs[season % pairs.len()];
        let parent = parents[season % parents.len()];
        let [x, z, _] = parent.key;
        let adult_cm = parent.stats_at(m).adult_cm;
        let weight_g = if parent.is_eel() {
            3
        } else if parent.item == KOI {
            28
        } else if parent.item == PERCH {
            21
        } else {
            23
        };
        add(
            m,
            ivec2(x, z),
            parent.item,
            FishStats {
                length_cm: 12,
                weight_g,
                age_months: 0,
                adult_cm,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separated_pairs_restock_without_overcrowding() {
        let mut m = Map::blank(32);
        for x in [-4, 4] {
            m.cell(ivec2(x, 0)).kind = "Water".into();
        }
        let adult = Catch {
            key: [0, 0, 1],
            item: KOI,
        }
        .stats();
        for x in [-4, 4] {
            add(&mut m, ivec2(x, 0), KOI, adult)
        }
        breed(&mut m);
        assert_eq!(m.pond_fish.len(), 2);
        add(&mut m, ivec2(4, 0), KOI, adult);
        breed(&mut m);
        let fry = m.pond_fish[3];
        assert_eq!(fry.home, [4, 0]);
        assert_eq!(fry.stats.age_months, 0);
        for _ in 0..10 {
            m.colony.fish_growth_days += 3.;
            breed(&mut m)
        }
        assert_eq!(m.pond_fish.len(), 5);
        assert!(fry.catch(3).stats_at(&m).length_cm > 12);
        m.caught.insert(fry.catch(3).key);
        breed(&mut m);
        assert_eq!(living(&m).count(), 5);
        assert_eq!(m.pond_fish[3].since, 30.);
    }
    #[test]
    fn released_eel_keeps_traits_and_grows_after_reload() {
        let mut m = Map::blank(32);
        let original = Catch {
            key: [1, 2, 7],
            item: FISH,
        }
        .stats();
        assert!(release(&mut m, Vec3::ZERO, FISH, original).is_err());
        assert!(m.pond_fish.is_empty());
        for x in -2..=2 {
            for z in -2..=2 {
                let t = m.cell(ivec2(x, z));
                t.kind = "Water".into();
                t.depth = 6;
            }
        }
        m.colony.fish_growth_days = 64.;
        release(&mut m, Vec3::ZERO, FISH, original).unwrap();
        let mut m: Map = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        let c = living(&m).next().unwrap().2;
        assert!(c.is_eel());
        assert_eq!(c.loot(&m).fish, Some(original));
        m.colony.fish_growth_days += 24.;
        let grown = c.loot(&m).fish.unwrap();
        assert_eq!(grown.age_months, original.age_months + 24);
        assert!(grown.weight_g > original.weight_g && grown.length_cm > original.length_cm);
    }
}
