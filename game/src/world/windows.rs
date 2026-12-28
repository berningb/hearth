use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Kind {
    Pane,
    Entry,
    Passage,
    Solid,
}

#[derive(Clone, Copy)]
pub(super) struct Edge {
    pub room: usize,
    pub key: Door,
    pub center: Vec3,
    pub normal: Vec3,
    pub kind: Kind,
}
impl Edge {
    pub(super) fn state(self, map: &Map) -> usize {
        map.objects[self.room].window_state(self.key.2, self.key.3)
    }
    // Cutaway rendering can omit entire wall faces. Test the real wall
    // plane too, so the camera angle cannot let a projectile bypass a pane.
    fn barrier(self, map: &Map, doors: &HashSet<Door>, ray: Ray3d, limit: f32) -> Option<f32> {
        let denom = ray.direction.dot(self.normal);
        if denom.abs() < 0.00001 {
            return None;
        }
        let distance = (self.center - ray.origin).dot(self.normal) / denom;
        if !(0.0..=limit).contains(&distance) {
            return None;
        }
        let offset = ray.get_point(distance) - self.center;
        let x = offset.dot(self.normal.cross(Vec3::Y)).abs();
        if self.key.3 == crate::town_light::FENCE_GATE {
            return (x <= 0.5 && (0.0..=0.98).contains(&offset.y)
                && (x >= 0.4 || !doors.contains(&self.key))).then_some(distance);
        }
        if self.key.3 == usize::MAX {
            return (x <= 1.5 && (0.0..=3.0).contains(&offset.y)
                && (x >= 1.0 || !doors.contains(&self.key))).then_some(distance);
        }
        if x > 0.5 || !(0.09..=2.58).contains(&offset.y) {
            return None;
        }
        let clear = match self.kind {
            Kind::Pane => self.state(map) != 0 && x < 0.39 && (0.94..2.10).contains(&offset.y),
            Kind::Entry => doors.contains(&self.key) && x < 0.42 && offset.y < 2.19,
            Kind::Passage => x < 0.45 && offset.y < 2.2,
            Kind::Solid => false,
        };
        (!clear).then_some(distance)
    }
}

pub(super) fn blocker(
    edges: &[Edge],
    map: &Map,
    doors: &HashSet<Door>,
    ray: Ray3d,
    limit: f32,
) -> Option<f32> {
    edges
        .iter()
        .filter_map(|e| e.barrier(map, doors, ray, limit))
        .min_by(f32::total_cmp)
}

#[derive(Default)]
pub(super) struct Menu {
    pub pending: Option<Edge>,
}
impl Player {
    fn start_vault(&mut self, t: &Town, edge: Edge) {
        if self.air > 0.
            || self.spring > 0.
            || self.swim > 0.1
            || self.swing > 0.
            || self.draw.is_some()
            || self.velocity.y.abs() > 0.01
        {
            self.feedback = Some(("Stand still on solid ground to vault".into(), 1.2));
            return;
        }
        let side = (edge.center - self.position).dot(edge.normal);
        let forward = edge.normal * side.signum();
        let approach = edge.center - forward * 0.49;
        let mut to = edge.center + forward * 0.72;
        // Only bypass the selected wall. Require a clear approach and a supported exit on this floor.
        let safe = |pos: Vec3| {
            let (y, water) = self.scene.floor_surface(&t.map, pos, self.level)?;
            if water || (y - edge.center.y).abs() > 0.38 || self.blocked(pos.with_y(y), self.level)
            {
                return None;
            }
            Some(y)
        };
        let clear = side.abs() > 0.18
            && (self.position.y - edge.center.y).abs() < 0.4
            && (1..=6).all(|i| safe(self.position.lerp(approach, i as f32 / 6.)).is_some())
            && safe(edge.center + forward * 0.40).is_some()
            && !t.map.objects.iter().enumerate().any(|(i, o)| {
                i != self.index
                    && o.person
                        .as_ref()
                        .is_some_and(|p| p.position.distance(to) < 0.5)
            });
        let Some(y) = safe(to).filter(|_| clear) else {
            self.feedback = Some(("No clear landing for vault".into(), 1.5));
            return;
        };
        to.y = y;
        self.heading = forward.x.atan2(forward.z);
        self.velocity = Vec3::ZERO;
        self.landing = 0.;
        self.climb = Some(Climb {
            from: self.position,
            to,
            level: self.level,
            progress: 0.,
            vault: Some((edge.center, forward)),
            corner: None,
            terrain: false,
        });
        self.pane = default();
        self.prompt.clear();
    }

    pub(crate) fn vault_phase(&self) -> Option<f32> {
        let link = self.climb.as_ref()?;
        link.vault.map(|_| link.progress)
    }

    pub(crate) fn vault_sill(&self) -> Option<Vec3> {
        let (center, _) = self.climb.as_ref()?.vault?;
        Some(Quat::from_rotation_y(-self.heading) * (center - self.position))
    }

    #[cfg(test)]
    pub(super) fn nearest_pane(&self, map: &Map) -> Option<Edge> {
        let mut best = self
            .scene
            .blocks
            .iter()
            .filter(|b| b.level == self.level && b.door.is_some())
            .map(|b| b.center.xz().distance(self.position.xz()))
            .fold(1.45, f32::min);
        for link in &self.scene.links {
            if let Some(up) = link.going_up(self.position, self.level) {
                let landing = if up { link.foot } else { link.head };
                best = best.min(landing.xz().distance(self.position.xz()));
            }
        }
        let mut chosen = None;
        for &edge in &self.scene.edges {
            if edge.kind != Kind::Pane || edge.key.1 != self.level {
                continue;
            }
            let d = edge.center - self.position;
            if d.y.abs() > 1.28
                || d.xz().length() >= best
                || d.dot(edge.normal.cross(Vec3::Y)).abs() > 0.85
            {
                continue;
            }
            let ray = Ray3d::new(self.position + Vec3::Y, Dir3::new(d.with_y(0.)).ok()?);
            if blocker(
                &self.scene.edges,
                map,
                &self.doors,
                ray,
                d.xz().length() - 0.02,
            )
            .is_some()
            {
                continue;
            }
            chosen = Some(edge);
            best = d.xz().length();
        }
        chosen
    }
    fn change_pane(&mut self, t: &mut Town, edge: Edge, state: usize) {
        // Arrows embedded in the glass lose their support when it opens.
        // Leave hits on the sill and jambs alone.
        if state != 0 && edge.state(&t.map) == 0 {
            for drop in &mut t.map.drops {
                let d = Vec3::from_array(drop.at) - edge.center;
                if let Some([x, _, z, _]) = drop.embedded
                    && d.dot(edge.normal).abs() < 0.30
                    && d.dot(edge.normal.cross(Vec3::Y)).abs() < 0.39
                    && (0.94..2.10).contains(&d.y)
                {
                    let side = vec3(x, 0., z).dot(edge.normal).signum();
                    drop.at = (edge.center + d.with_y(0.04) - edge.normal * side * 0.37).to_array();
                    drop.embedded = None;
                }
            }
        }
        let o = &mut t.map.objects[edge.room];
        o.set_window_state(edge.key.2, edge.key.3, state);

        t.revision += 1;
        self.scene = Scene::build(t);
    }
    pub(super) fn use_window(&mut self, t: &mut Town, edge: Edge, choice: usize, dirty: &mut bool) {
        let state = edge.state(&t.map);
        let delta = edge.center - self.position;
        self.heading = delta.x.atan2(delta.z);
        if state == 2 || (state == 1 && choice == 1) {
            self.start_vault(t, edge);
        } else if choice != 0 {
            let weapon = t.map.objects[self.index]
                .person
                .as_ref()
                .map_or(3, |p| p.equipment.weapon);
            if !crate::capabilities::item_has(weapon, "break_window") {
                self.feedback = Some(("Equip an axe or sword to break glass".into(), 1.6));
            } else if self.swing <= 0. && self.swim < 0.4 {
                self.chain = default();
                self.swing = 1.;
                self.swing_weapon = weapon;
                self.bearing = self.heading;
                self.pane.pending = Some(edge);
            }
        } else {
            self.change_pane(t, edge, 1 - state);
            *dirty = true;
        }
    }
    pub(super) fn break_at_contact(&mut self, t: &mut Town, dirty: &mut bool) -> bool {
        let Some(edge) = self.pane.pending.take() else {
            return false;
        };
        if t.map
            .objects
            .get(edge.room)
            .is_some_and(|o| o.group == edge.key.0)
            && edge.center.xz().distance(self.position.xz()) < 1.65
        {
            self.change_pane(t, edge, 2);
            self.feedback = Some(("Window broken".into(), 1.2));
            *dirty = true;
        }
        true
    }
}
