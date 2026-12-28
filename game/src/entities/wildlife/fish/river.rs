use super::*;
use crate::inventory::{LOG, ROCK, STICK, LEAF};
use crate::town_land::scatter;

#[derive(Component, Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Find {
    pub cell: IVec2,
    pub item: usize,
    pub at: Vec3,
    pub yaw: f32,
    pub size: f32,
    variant: usize,
}
impl Find {
    // Keep reservations stable as the same piece moves under the cursor.
    pub(crate) fn same_source(self, other: Self) -> bool {
        Self { at: other.at, ..self } == other && self.at.y == other.at.y
    }

    pub(crate) fn in_reach(self, from: Vec3) -> bool {
        self.closest(from).distance_squared(from) <= 2.25 * 2.25
    }

    pub(crate) fn closest(self, from: Vec3) -> Vec3 {
        if self.item != LOG { return self.aim(); }
        let axis = vec3(self.yaw.sin(), 0., self.yaw.cos());
        let half = 0.63 * self.size;
        self.at + axis * (from - self.at).dot(axis).clamp(-half, half)
    }

    pub fn store(self, m: &mut Map, f: &mut crate::Fighter, dst: Option<usize>) -> Option<usize> {
        if !find(m, self.cell).is_some_and(|live| live.same_source(self)) {
            return None;
        }
        let slot = f.store(self.item, 1, dst, 0)?;
        remove(m, self.cell);
        Some(slot)
    }
    pub fn aim(self) -> Vec3 {
        self.at
            + Vec3::Y
                * if self.item == ROCK {
                    0.22 * self.size
                } else {
                    0.
                }
    }
}

fn seed(m: &Map, p: IVec2) -> u32 {
    scatter(p.x ^ m.seed.unwrap_or_default() as i32, p.y ^ 0x51f8)
}
fn surface(p: IVec2, h: i32) -> Vec3 {
    vec3(p.x as f32 + 0.5, h as f32 * 0.25 - 0.1, p.y as f32 + 0.5)
}
pub(crate) fn find(m: &Map, p: IVec2) -> Option<Find> {
    anchored(m, p).map(|f| f.drifting(m))
}

#[path = "river/transport.rs"]
mod transport;
pub(crate) use transport::{Wood, land_branch, remove, within};

fn anchored(m: &Map, p: IVec2) -> Option<Find> {
    if !m.inside(p) || m.tile(p.x, p.y).kind != "Water" || m.gathered.contains(&p.to_array()) {
        return None;
    }
    if let Some(branch) = transport::branch(m, p) { return Some(branch); }
    natural(m, p)
}

fn natural(m: &Map, p: IVec2) -> Option<Find> {
    let roll = seed(m, p);
    let h = m.tile(p.x, p.y).height;
    let shore = [IVec2::X, IVec2::Y]
        .into_iter()
        .any(|d| !wet(m, p + d, h) || !wet(m, p - d, h));
    let item = match roll % 1000 {
        0..=135 => ROCK,
        136..=183 => STICK,
        184..=200 => LOG,
        201..=241 if shore => LOG,
        242..=277 if shore => STICK,
        278..=343 => LEAF,
        _ => return None,
    };
    if m.objects
        .iter()
        .any(|o| o.kind == "Bridge" && o.contains(p))
    {
        return None;
    }
    let mut v = roll;
    let mut rand = || {
        v = v.wrapping_mul(1664525).wrapping_add(1013904223);
        (v >> 8) as f32 / 16777216.
    };
    let yaw = rand() * std::f32::consts::TAU;
    let (variant, size, dy) = match item {
        ROCK => (
            3,
            0.32 + 0.32 * rand(),
            -0.25 - 0.066 * m.water_depth(p).clamp(1, 8) as f32,
        ),
        LEAF => (4,1.,0.004),
        STICK => (2, 0.62 + 0.37 * rand(), -0.012),
        _ => {
            let mut size = 0.61 + rand() * 0.70;
            let dir = vec2(yaw.sin(), yaw.cos());
            let center = p.as_vec2() + Vec2::splat(0.5);
            if [-1., 1.]
                .into_iter()
                .any(|s| !clearance(m, center + dir * size * 0.63 * s, h))
            {
                size = size.min(0.69)
            }
            ((roll.rotate_right(16) & 1) as usize, size, -0.046 * size)
        }
    };
    let jitter = if item == LOG {
        0.035
    } else if item == ROCK {
        0.15
    } else {
        0.075
    };
    let at = surface(p, h) + vec3((rand() * 2. - 1.) * jitter, dy, (rand() * 2. - 1.) * jitter);
    Some(Find {
        cell: p,
        item,
        at,
        yaw,
        size,
        variant,
    })
}
pub(crate) fn nearby(m: &Map, from: Vec3) -> impl Iterator<Item = Find> + '_ {
    let cell = from.xz().floor().as_ivec2();
    (-3..=3)
        .flat_map(move |x| (-3..=3).map(move |y| cell + ivec2(x, y)))
        .filter(|p| !transport::moving(m, *p))
        .filter_map(|p| find(m, p))
        .chain(within(m, move |p| (p-cell).abs().max_element() <= 3))
        .filter(move |r| r.in_reach(from))
}

#[derive(Clone, Copy, PartialEq)]
struct Perch {
    cell: IVec2,
    rest: Vec3,
    dive: Vec3,
    yaw: f32,
}
#[path = "river/frogs.rs"]
mod frogs;
use frogs::Frog;
pub(super) fn occupied(m: &Map, p: IVec2, h: i32) -> bool {
    let r = find(m, p);
    r.is_some() || perch(m, p, h, r).is_some()
}
fn perch(m: &Map, p: IVec2, h: i32, r: Option<Find>) -> Option<Perch> {
    // Home identifies the animal across saves, even after its original log is taken.
    let r = if m.gathered.contains(&p.to_array()) { natural(m, p) } else { r };
    let bits = seed(m, p).rotate_left(13);
    let center = surface(p, h);
    if let Some(log) = r.filter(|r| r.item == LOG && bits % 3 != 0) {
        let yaw = log.yaw + std::f32::consts::FRAC_PI_2;
        let side = vec3(yaw.sin(), 0., yaw.cos());
        return Some(Perch {
            cell: p,
            rest: log.at + Vec3::Y * (0.13 * log.size + 0.067),
            dive: center + side * 0.34 - Vec3::Y * 0.207,
            yaw,
        });
    }
    if r.is_some()
        || bits % 23 != 0
        || m.objects
            .iter()
            .any(|o| o.kind == "Bridge" && o.contains(p))
    {
        return None;
    }
    bank(m, p, h)
}
fn bank(m: &Map, p: IVec2, h: i32) -> Option<Perch> {
    for d in [IVec2::X, IVec2::Y, -IVec2::X, -IVec2::Y] {
        let q = p + d;
        if !m.inside(q) { continue; }
        let t = m.tile(q.x, q.y);
        if t.kind == "Water" || (t.height - h).abs() > 1
            || m.objects.iter().any(|o| o.contains(q)) { continue; }
        let dir = vec3(d.x as f32, 0., d.y as f32);
        return Some(Perch {
            cell: p,
            rest: surface(q, t.height) + Vec3::Y * 0.177 - dir * 0.18,
            dive: surface(p, h) - Vec3::Y * 0.12,
            yaw: (-dir.x).atan2(-dir.z),
        });
    }
    None
}
#[derive(Default)]
pub(super) struct River {
    roots: std::collections::HashMap<IVec2, (Find, Entity)>,
    frogs: Vec<Frog>,
    pub(super) gathered: std::collections::BTreeSet<[i32; 2]>,
}
impl River {
    pub(super) fn refresh(&mut self, c: &mut Commands, m: &Map, water: &[(IVec2, i32)], kit: &Kit) {
        let mut old_roots = std::mem::take(&mut self.roots);
        let mut places = vec![];
        for &(p, h) in water {
            let r = anchored(m, p);
            if let Some(f) = r {
                let root = if let Some((_, root)) = old_roots.get(&p).filter(|(prev, _)| *prev == f)
                {
                    let root = *root;
                    old_roots.remove(&p);
                    root
                } else {
                    let pose = Transform::from_translation(f.at)
                        .with_rotation(Quat::from_rotation_y(f.yaw))
                        .with_scale(Vec3::splat(f.size));
                    let root = c.spawn((TownRoot, Visibility::Inherited, pose, f)).id();
                    let parts=if f.item==LEAF { &kit.surface[1] } else { &kit.river[f.variant] };
                    for piece in parts {
                        piece.place(c, root, Vec3::ZERO);
                    }
                    root
                };
                self.roots.insert(p, (f, root));
            }
            if places.len() < 64
                && let Some(place) = perch(m, p, h, r)
            {
                places.push(place)
            }
        }
        self.gathered.clone_from(&m.gathered);
        for (_, root) in old_roots.into_values() {
            c.entity(root).despawn();
        }
        if self
            .frogs
            .iter()
            .map(|f| f.home)
            .ne(places.iter().copied())
        {
            let mut old = std::mem::take(&mut self.frogs);
            for perch in places {
                if let Some(i) = old.iter().position(|f| f.home == perch) {
                    self.frogs.push(old.swap_remove(i));
                    continue;
                }
                let root = c
                    .spawn((
                        TownRoot,
                        Visibility::Inherited,
                        Transform::from_translation(perch.rest),
                    ))
                    .id();
                c.entity(root).insert((WaterCreature("Frog"), super::Perched(true), super::Catch {
                    key: [perch.cell.x, perch.cell.y, 6], item: crate::inventory::FROG,
                }));
                for piece in &kit.frog {
                    piece.place(c, root, Vec3::ZERO);
                }
                self.frogs.push(Frog::new(root, perch, m));
            }
            for f in old {
                c.entity(f.root).despawn();
            }
        }
    }
    pub(super) fn animate(
        &mut self,
        m: &Map,
        dt: f32,
        player: Option<Vec3>,
        transforms: &mut Query<&mut Transform>,
        targets: &mut Query<&mut Find>,
        perched: &mut Query<&mut super::Perched>,
    ) {
        for &(base, root) in self.roots.values() {
            if base.item == ROCK { continue; }
            if m.gathered.contains(&base.cell.to_array()) { continue; }
            let live = base.drifting(m);
            if let Ok(mut tr) = transforms.get_mut(root) { tr.translation = live.at; }
            if let Ok(mut target) = targets.get_mut(root) { *target = live; }
        }
        self.animate_frogs(m, dt, player, transforms, perched);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn log_reach_includes_both_ends_and_rotates() {
        let log = Find { cell: IVec2::ZERO, at: Vec3::ZERO, item: LOG, size: 1.,
            yaw: std::f32::consts::FRAC_PI_2, variant: 0 };
        assert!(log.in_reach(Vec3::X * 2.75));
        assert!(log.in_reach(Vec3::NEG_X * 2.75));
        assert!(!log.in_reach(Vec3::Z * 2.75));
    }
    #[test]
    fn river_wood_varies_with_seed_and_avoids_bridges() {
        let mut m = Map::blank(48);
        for t in &mut m.tiles {
            t.kind = "Water".into();
        }
        let logs: Vec<_> = (-24..24)
            .flat_map(|x| (-24..24).map(move |y| ivec2(x, y)))
            .filter_map(|p| find(&m, p))
            .filter(|r| r.item == LOG)
            .collect();
        assert!(logs.iter().any(|l| l.variant == 0));
        assert!(logs.iter().any(|l| l.variant == 1));
        assert!(logs.iter().any(|l| l.size > 1.));
        assert!(
            logs.iter()
                .any(|l| perch(&m, l.cell, 0, Some(*l)).is_some())
        );
        let l = logs[0];
        m.objects
            .push(crate::town::Object::at("Bridge", l.cell.x, l.cell.y, 0));
        assert!(find(&m, l.cell).is_none());
        m.objects.clear();
        m.seed = Some(97);
        assert_ne!(find(&m, l.cell), Some(l));
    }
}
