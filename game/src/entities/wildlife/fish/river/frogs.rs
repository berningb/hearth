use super::*;

#[derive(Clone, Copy)]
enum Site {
    Log(IVec2),
    Bank(Perch),
    Water(Vec3),
}
pub(super) struct Frog {
    pub(super) root: Entity,
    pub(super) home: Perch,
    site: Site,
    at: Vec3,
    start: Vec3,
    yaw: f32,
    elapsed: f32,
    duration: f32,
    wait: f32,
    jump: bool,
    turn: u32,
}

fn on_log(log: Find) -> Vec3 {
    log.at + Vec3::Y * (0.13 * log.size + 0.075)
}

impl Frog {
    pub(super) fn new(root: Entity, home: Perch, m: &Map) -> Self {
        let (site, at) = if let Some(log) = find(m, home.cell).filter(|f| f.item == LOG) {
            (Site::Log(log.cell), on_log(log))
        } else if wet(
            m,
            home.rest.xz().floor().as_ivec2(),
            m.tile(home.cell.x, home.cell.y).height,
        ) {
            (Site::Water(home.dive), home.dive)
        } else {
            (Site::Bank(home), home.rest)
        };
        Self {
            root,
            home,
            site,
            at,
            start: at,
            yaw: home.yaw,
            elapsed: 0.,
            duration: 0.,
            wait: 6. + 4. * home.yaw.cos(),
            jump: false,
            turn: seed(m, home.cell),
        }
    }

    fn depart(&mut self, site: Site, target: Vec3, jump: bool) {
        self.start = self.at;
        self.site = site;
        self.jump = jump;
        self.elapsed = 0.;
        self.duration = if jump {
            0.45
        } else {
            (self.at.distance(target) / 0.65).max(0.35)
        };
        let delta = target - self.at;
        if delta.xz().length_squared() > 0.001 {
            self.yaw = delta.x.atan2(delta.z);
        }
        self.wait = if matches!(site, Site::Water(_)) {
            0.35
        } else {
            4. + (self.turn % 50) as f32 * 0.1
        };
    }

    fn step(
        &mut self,
        m: &Map,
        dt: f32,
        near: bool,
        logs: &[Find],
        taken: &mut Vec<IVec2>,
    ) -> Transform {
        let level = m.tile(self.home.cell.x, self.home.cell.y).height;
        let cell = self.at.xz().floor().as_ivec2();
        let mut target = match self.site {
            Site::Log(id) => logs.iter().find(|l| l.cell == id).copied().map(on_log),
            Site::Bank(b) => Some(b.rest),
            Site::Water(at) => Some(at),
        };
        let settled = self.elapsed >= self.duration;
        if settled {
            self.wait -= dt;
        }
        if target.is_none()
            || (settled && (near || self.wait <= 0.) && !matches!(self.site, Site::Water(_)))
        {
            let mut dive = match self.site {
                Site::Bank(b) => b.dive,
                _ => surface(cell, level) - Vec3::Y * 0.12,
            };
            if let Site::Log(id) = self.site {
                taken.retain(|v| *v != id);
                if let Some(log) = logs.iter().find(|l| l.cell == id) {
                    let side = vec3(log.yaw.cos(), 0., -log.yaw.sin()) * 0.43;
                    for point in [log.at + side, log.at - side] {
                        if room(m, point.xz(), level, 0.13) {
                            dive = point.with_y(dive.y);
                            break;
                        }
                    }
                }
            }
            if !wet(m, dive.xz().floor().as_ivec2(), level) {
                dive = self.home.dive;
            }
            self.depart(Site::Water(dive), dive, true);
            target = Some(dive);
        } else if settled && self.wait <= 0. && matches!(self.site, Site::Water(_)) {
            self.turn = self.turn.wrapping_mul(1664525).wrapping_add(1013904223);
            let roll = self.turn >> 8;
            let open = |p: IVec2| {
                wet(m, p, level)
                    && !m
                        .objects
                        .iter()
                        .any(|o| o.kind == "Bridge" && o.contains(p))
            };
            let log = logs
                .iter()
                .filter(|l| {
                    let p = l.at.xz().floor().as_ivec2();
                    self.at.xz().distance_squared(l.at.xz()) < 1.55 * 1.55
                        && (p - cell).abs().element_sum() <= 1
                        && open(p)
                        && !taken.contains(&l.cell)
                })
                .min_by_key(|l| seed(m, l.cell).wrapping_mul(self.turn | 1));
            let shore = bank(m, cell, level);
            let (site, end, jump) = if !near
                && roll % 3 != 0
                && let Some(l) = log.filter(|_| shore.is_none() || roll % 2 == 0)
            {
                taken.push(l.cell);
                (Site::Log(l.cell), on_log(*l), true)
            } else if !near
                && roll % 3 != 0
                && let Some(b) = shore
            {
                (Site::Bank(b), b.rest, true)
            } else {
                let dirs = [IVec2::X, IVec2::Y, -IVec2::X, -IVec2::Y];
                let next = (0..4)
                    .map(|i| cell + dirs[(roll as usize + i) % 4])
                    .find(|&q| open(q))
                    .unwrap_or(cell);
                let angle = roll as f32 * 0.013;
                let end = surface(next, level)
                    + vec3(
                        angle.sin() * 0.22,
                        if near { -0.13 } else { -0.025 },
                        angle.cos() * 0.22,
                    );
                (Site::Water(end), end, false)
            };
            self.depart(site, end, jump);
            target = Some(end);
        }
        self.elapsed = (self.elapsed + dt).min(self.duration);
        let t = if self.duration > 0. {
            self.elapsed / self.duration
        } else {
            1.
        };
        let arc = if self.jump { 4. * t * (1. - t) } else { 0. };
        self.at = self.start.lerp(target.unwrap(), t) + Vec3::Y * (0.36 * arc);
        Transform::from_translation(self.at)
            .with_rotation(Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x((t - 0.5) * arc))
            .with_scale(Vec3::splat(1.12))
    }
}

impl River {
    pub(super) fn animate_frogs(
        &mut self,
        m: &Map,
        dt: f32,
        player: Option<Vec3>,
        transforms: &mut Query<&mut Transform>,
        perched: &mut Query<&mut super::super::Perched>,
    ) {
        let logs: Vec<_> = self
            .roots
            .values()
            .filter(|(f, _)| f.item == LOG && !m.gathered.contains(&f.cell.to_array()))
            .map(|(f, _)| f.drifting(m))
            .collect();
        let mut taken: Vec<_> = self
            .frogs
            .iter()
            .filter_map(|f| match f.site {
                Site::Log(id) if !m.caught.contains(&[f.home.cell.x, f.home.cell.y, 6]) => Some(id),
                _ => None,
            })
            .collect();
        for f in &mut self.frogs {
            let key = [f.home.cell.x, f.home.cell.y, 6];
            if m.caught.contains(&key) {
                continue;
            }
            let radius = crate::town_fauna::creatures::aquatic_traits(m, key).alarm_range_squared();
            let near = player.is_some_and(|at| at.distance_squared(f.at) < 3.24 * radius);
            if let Ok(mut tr) = transforms.get_mut(f.root) {
                let sleep = !near
                    && crate::town_fauna::creatures::aquatic_sleep(m, key)
                    && f.elapsed >= f.duration
                    && !matches!(f.site, Site::Water(_));
                *tr = f.step(m, if sleep { 0. } else { dt }, near, &logs, &mut taken);
                if let Ok(mut state) = perched.get_mut(f.root) {
                    state.0 = !near && f.elapsed >= f.duration && !matches!(f.site, Site::Water(_));
                }
                if let Some(life) = crate::town_fauna::creatures::aquatic(m, key) {
                    tr.scale *= life.scale();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frog_leaves_bank_swims_rides_another_log_and_survives_pickup() {
        let mut m = Map::blank(48);
        let cell = IVec2::ZERO;
        m.cell(cell).kind = "Water".into();
        let home = bank(&m, cell, 0).unwrap();
        let mut frog = Frog::new(Entity::PLACEHOLDER, home, &m);
        let mut taken = vec![];
        assert_eq!(
            frog.step(&m, 0.05, false, &[], &mut taken).translation,
            home.rest
        );
        assert!(frog.step(&m, 0.05, true, &[], &mut taken).translation.y > home.rest.y);
        for _ in 0..12 {
            frog.step(&m, 0.05, true, &[], &mut taken);
        }
        assert!(matches!(frog.site, Site::Water(_)));
        let start = frog.at;
        for _ in 0..25 {
            frog.step(&m, 0.05, true, &[], &mut taken);
        }
        assert!(frog.at.xz().distance(start.xz()) > 0.1);
        let mut log = Find {
            cell: IVec2::X,
            at: surface(cell, 0),
            item: LOG,
            yaw: 0.,
            size: 1.,
            variant: 1,
        };
        frog.turn = (0..100)
            .find(|i| ((i * 1664525u32 + 1013904223) >> 8) % 6 == 2)
            .unwrap();
        frog.wait = 0.;
        for _ in 0..12 {
            frog.step(&m, 0.05, false, &[log], &mut taken);
        }
        assert_eq!(taken, vec![log.cell]);
        log.at.x += 0.1;
        assert!(
            frog.step(&m, 0.05, false, &[log], &mut taken)
                .translation
                .distance(on_log(log))
                < 0.001
        );
        for _ in 0..12 {
            frog.step(&m, 0.05, false, &[], &mut taken);
        }
        assert!(matches!(frog.site, Site::Water(_)));
        assert!(taken.is_empty());
        assert_eq!(frog.home.cell, cell);
    }
}
