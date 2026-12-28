//! The source cell is a permanent pickup ID. The world position is independent.
use super::*;

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Wood {
    at: [f32; 2],
    branch: bool,
}

fn key(p: IVec2) -> i64 {
    ((p.x as i64) << 32) | p.y as u32 as i64
}

pub(super) fn moving(m: &Map, p: IVec2) -> bool {
    m.driftwood.contains_key(&key(p))
}

pub(crate) fn remove(m: &mut Map, p: IVec2) {
    m.driftwood.remove(&key(p));
    m.gathered.insert(p.to_array());
}

pub(super) fn branch(m: &Map, p: IVec2) -> Option<Find> {
    if !m.driftwood.get(&key(p))?.branch {
        return None;
    }
    let h = m.tile(p.x, p.y).height;
    Some(Find {
        cell: p,
        item: STICK,
        at: surface(p, h) - Vec3::Y * 0.012,
        yaw: (seed(m, p) % 628) as f32 * 0.01,
        size: 0.7,
        variant: 2,
    })
}

impl Find {
    pub(super) fn drifting(mut self, m: &Map) -> Self {
        if self.item != ROCK
            && let Some(wood) = m.driftwood.get(&key(self.cell))
        {
            self.at.x = wood.at[0];
            self.at.z = wood.at[1];
        }
        self
    }
}

pub(crate) fn within<'a>(
    m: &'a Map,
    inside: impl Fn(IVec2) -> bool + 'a,
) -> impl Iterator<Item = Find> + 'a {
    m.driftwood.iter().filter_map(move |(&id, wood)| {
        let p = Vec2::from_array(wood.at).floor().as_ivec2();
        if !inside(p) {
            return None;
        }
        find(m, ivec2((id >> 32) as i32, id as i32))
    })
}

fn drop_wood(m: &mut Map, item: usize, at: Vec3) {
    m.drops.push(crate::town_pack::Drop {
        loot: crate::inventory::Loot {
            item,
            qty: 1,
            wear: 0,
            origin: 0,
            pack: None,
            fish: None,
        },
        at: at.to_array(),
        embedded: None,
    });
}

pub(crate) fn land_branch(m: &mut Map, at: Vec3) {
    let p = at.xz().floor().as_ivec2();
    let tile = m.tile(p.x, p.y);
    if tile.kind == "Water" {
        // A second stick can land on already occupied water. Allocate a
        // spare identity at the same elevation without moving its mesh.
        let h = tile.height;
        for r in 0i32..=3 {
            for x in -r..=r {
                for y in -r..=r {
                    let q = p + ivec2(x, y);
                    if x.abs().max(y.abs()) != r
                        || !wet(m, q, h)
                        || moving(m, q)
                        || anchored(m, q).is_some()
                        || m.objects
                            .iter()
                            .any(|o| o.kind == "Bridge" && o.contains(q))
                    {
                        continue;
                    }
                    m.gathered.remove(&q.to_array());
                    m.driftwood.insert(
                        key(q),
                        Wood {
                            at: at.xz().to_array(),
                            branch: true,
                        },
                    );
                    return;
                }
            }
        }
    }
    // Move a stick just outside the trunk if it landed inside the collider.
    let mut landing = at;
    if tile.kind != "Water" {
        for i in 0..=16 {
            let ring = if i == 0 {
                0.
            } else if i <= 8 {
                0.48
            } else {
                0.94
            };
            let shift = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * ring;
            if let Some((floor, _)) =
                crate::town_fauna::footing(m, at + vec3(shift.x, 0., shift.y), None)
                && (floor.y - at.y).abs() < 0.36
            {
                landing = floor;
                break;
            }
        }
    }
    drop_wood(m, STICK, landing);
}

impl River {
    pub(in crate::town_fish) fn transport(
        &self,
        m: &mut Map,
        dt: f32,
        bridges: &[(IVec2, IVec2)],
    ) -> bool {
        if self.roots.is_empty() || dt <= 0. {
            return false;
        }
        let reserved: std::collections::HashSet<_> = m
            .objects
            .iter()
            .filter_map(|o| o.person.as_ref()?.river_reservation())
            .chain(m.plan.orders.iter().map(|o| IVec2::from_array(o.at)))
            .collect();
        let mut landed = false;
        for &(base, _) in self.roots.values() {
            if base.item == ROCK
                || reserved.contains(&base.cell)
                || m.gathered.contains(&base.cell.to_array())
            {
                continue;
            }
            let f = base.drifting(m);
            let flow = if f.item==LEAF { m.drift.stick*1.75 } else if f.item == LOG {
                m.drift.log
            } else {
                m.drift.stick
            };
            let step = flow * dt * (1.1 - 0.14 * f.size);
            if step.length_squared() < 1e-12 {
                continue;
            }
            let h = m.tile(f.cell.x, f.cell.y).height;
            let mut at = f.at.xz();
            let mut beach = None;
            for d in [vec2(step.x, 0.), vec2(0., step.y)] {
                let next = at + d;
                let q = next.floor().as_ivec2();
                if !m.inside(q)
                    || bridges
                        .iter()
                        .any(|(lo, hi)| q.cmpge(*lo).all() && q.cmple(*hi).all())
                {
                    continue;
                }
                let tile = m.tile(q.x, q.y);
                if tile.kind == "Water" {
                    if tile.height == h {
                        at = next;
                    }
                } else if (tile.height - h).abs() <= 1
                    && !m
                        .objects
                        .iter()
                        .any(|o| o.level == 0 && !o.decor && o.contains(q))
                {
                    let center = q.as_vec2()
                        + (next - q.as_vec2()).clamp(Vec2::splat(0.28), Vec2::splat(0.72));
                    beach = Some(vec3(center.x, tile.height as f32 * 0.25, center.y));
                    break;
                }
            }
            if let Some(pos) = beach {
                remove(m, f.cell);
                drop_wood(m, f.item, pos);
                landed = true;
            } else if at != f.at.xz() {
                m.driftwood
                    .entry(key(f.cell))
                    .or_insert(Wood {
                        at: at.to_array(),
                        branch: false,
                    })
                    .at = at.to_array();
            }
        }
        landed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallen_stick_crosses_cells_saves_and_beaches_once() {
        let mut m = Map::blank(32);
        for t in &mut m.tiles {
            t.height = 0;
        }
        for x in -5..3 {
            m.cell(ivec2(x, 0)).kind = "Water".into();
        }
        land_branch(&mut m, vec3(-4.5, -0.1, 0.5));
        let f = within(&m, |_| true).next().unwrap();
        let mut river = River::default();
        river.roots.insert(f.cell, (f, Entity::PLACEHOLDER));
        m.drift.stick = Vec2::X;
        for _ in 0..45 {
            river.transport(&mut m, 0.1, &[]);
        }
        let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        let live = find(&m, f.cell).unwrap();
        assert!(live.at.x > -1.);
        assert!(nearby(&m, live.at).any(|v| v.cell == f.cell));
        assert!(!nearby(&m, f.at).any(|v| v.cell == f.cell));
        m.drift.stick = Vec2::X;
        for _ in 0..60 {
            river.transport(&mut m, 0.1, &[]);
        }
        assert!(find(&m, f.cell).is_none());
        assert_eq!(m.drops.len(), 1);
        assert_eq!(m.drops[0].loot.item, STICK);
        assert!(m.drops[0].at[0] >= 3.);
        land_branch(&mut m, vec3(4.5, 0., 0.5));
        assert_eq!(m.drops.len(), 2);
        assert!(m.drops.iter().all(|d| d.valid()));
    }
}
