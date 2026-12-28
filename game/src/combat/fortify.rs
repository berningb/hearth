use super::*;

pub const LIMIT: Vec3 = vec3(7., 0., 5.5);
const GRID_X: i32 = LIMIT.x as i32 - 1;
const GRID_Z: i32 = LIMIT.z as i32;

#[derive(Default)]
pub struct Fort {
    pub active: bool,
    brush: Plan,
    last: Option<(IVec2, bool)>,
    preview: Option<(Plan, bool)>,
    walls: Vec<(Plan, u8)>,
}

#[derive(Component, Clone, Copy, Default, PartialEq)]
pub struct Plan {
    cell: IVec2,
    turned: bool,
    kind: usize,
}
#[derive(Component)]
pub struct Ghost(bool);

impl Plan {
    fn center(self) -> Vec3 {
        vec3(self.cell.x as f32, 0., self.cell.y as f32)
    }
    fn cells(self) -> impl Iterator<Item = IVec2> {
        let r = i32::from(self.kind == 2);
        let axis = if self.turned { IVec2::Y } else { IVec2::X };
        (-r..=r).map(move |i| self.cell + axis * i)
    }
    fn hits(self) -> u8 {
        [2, 4, 5][self.kind]
    }

    // Bounds expanded by fighter radius. The gate has two independent posts.
    fn boxes(self) -> impl Iterator<Item = (Vec2, Vec2)> {
        let gate = self.kind == 2;
        let orient = move |v: Vec2| if self.turned { v.yx() } else { v };
        let half = orient(if gate {
            vec2(0.25, 0.5)
        } else {
            vec2(0.5, 0.18)
        }) + Vec2::splat(0.3);
        (0..if gate { 2 } else { 1 }).map(move |i| {
            let x = if gate { i as f32 * 2.5 - 1.25 } else { 0. };
            (self.cell.as_vec2() + orient(vec2(x, 0.)), half)
        })
    }
    fn push(self, p: Vec2) -> Option<Vec2> {
        self.boxes().find_map(|(center, half)| {
            let d = p - center;
            let depth = half - d.abs();
            if depth.min_element() <= 0. {
                return None;
            }
            Some(if depth.x < depth.y {
                Vec2::X * depth.x.copysign(d.x)
            } else {
                Vec2::Y * depth.y.copysign(d.y)
            })
        })
    }
}

impl Fort {
    pub fn arena() -> Self {
        let mut fort = Self::default();
        // Two short runs on each flank. Keep both central lanes clear.
        for sign in [-1, 1] {
            for i in 0..2 {
                for (cell, turned) in [
                    (IVec2::new(sign * (3 + i), -sign * 3), false),
                    (IVec2::new(sign * 4, sign * (1 + i)), true),
                ] {
                    let plan = Plan { cell, turned, kind: 1 };
                    fort.walls.push((plan, plan.hits()));
                }
            }
        }
        fort
    }

    pub fn clear_spawn(&self, p: Vec3) -> bool {
        self.walls.iter().all(|(plan, _)| plan.push(p.xz()).is_none())
    }

    pub fn label(&self) -> &'static str {
        ["Stakes", "Braced wall", "Open gate"][self.brush.kind]
    }

    fn allowed(&self, plan: Plan, fighters: &[Fighter]) -> bool {
        plan.cells().all(|cell| {
            cell.x.abs() <= GRID_X
                && cell.y.abs() <= GRID_Z
                && !self.walls.iter().any(|(w, _)| w.cells().any(|p| p == cell))
        }) && !fighters
            .iter()
            .any(|f| f.active && f.hp > 0 && plan.push(f.p.xz()).is_some())
    }

    pub fn obstacle(&self, from: Vec3, target: Vec3) -> Option<usize> {
        self.intersection(from, (target - from).xz().clamp_length_max(0.65), 0.)
    }

    pub fn cover(&self, from: Vec3, target: Vec3) -> Option<usize> {
        self.intersection(from, (target - from).xz(), 0.3)
    }

    fn intersection(&self, from: Vec3, delta: Vec2, inset: f32) -> Option<usize> {
        // Melee sight lines use the physical wall, pursuit includes fighter clearance.
        self.walls
            .iter()
            .enumerate()
            .filter_map(|(i, (plan, _))| {
                plan.boxes()
                    .filter_map(|(center, half)| {
                        let half = half - Vec2::splat(inset);
                        let diff = center - from.xz();
                        let (mut near, mut far) = (0f32, 1f32);
                        for k in 0..2 {
                            if delta[k].abs() < 0.00001 {
                                if diff[k].abs() >= half[k] {
                                    return None;
                                }
                            } else {
                                let t = diff[k] / delta[k];
                                let r = half[k] / delta[k].abs();
                                near = near.max(t - r);
                                far = far.min(t + r);
                            }
                        }
                        (near < far).then_some((i, near))
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|v| v.0)
    }
    pub fn strike(&mut self, i: usize) {
        self.walls[i].1 -= 1;
        if self.walls[i].1 == 0 {
            self.walls.swap_remove(i);
        }
    }

    fn paint(&mut self, fighters: &[Fighter], erase: bool) {
        let end = self.brush.cell;
        let start = self.last.filter(|(_, e)| *e == erase).map_or(end, |v| v.0);
        self.last = Some((end, erase));
        let steps = (end - start).abs().max_element().max(1);
        for i in 0..=steps {
            let cell = start
                .as_vec2()
                .lerp(end.as_vec2(), i as f32 / steps as f32)
                .round()
                .as_ivec2();
            let plan = Plan { cell, ..self.brush };
            if erase {
                self.walls.retain(|(p, _)| !p.cells().any(|c| c == cell));
            } else if self.allowed(plan, fighters) {
                self.walls.push((plan, plan.hits()));
            }
        }
    }
}

pub fn input(
    mut yard: ResMut<Yard>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Single<&Window>,
    view: Single<
        (&Camera, &GlobalTransform),
        (
            With<Camera3d>,
            Without<viewer::PortraitCamera>,
            Without<crate::town_icons::Studio>,
        ),
    >,
    mut lines: Gizmos,
) {
    use KeyCode::*;
    let y = &mut *yard;
    let enabled = !y.care.capture && !y.over() && win.focused;
    let fort = &mut y.fort;
    fort.preview = None;
    if fort.active && keys.clear_just_pressed(Escape) {
        fort.active = false;
    } else if enabled && keys.just_pressed(KeyF) {
        fort.active = !fort.active;
    }
    let rotate = fort.active && keys.clear_just_pressed(KeyR);
    if !fort.active || !enabled {
        fort.last = None;
        return;
    }
    y.care.capture = true;
    if rotate {
        fort.brush.turned = !fort.brush.turned;
        fort.last = None;
    }
    if keys.just_pressed(KeyC) {
        fort.brush.kind = (fort.brush.kind + 1) % 3;
        fort.last = None;
    }
    let grid = Color::srgba(0.98, 0.93, 0.65, 0.34);
    let width = GRID_X as f32 + 0.5;
    let depth = GRID_Z as f32 + 0.5;
    for x in -GRID_X..=GRID_X + 1 {
        let a = x as f32 - 0.5;
        lines.line(vec3(a, 0.012, -depth), vec3(a, 0.012, depth), grid);
    }
    for z in -GRID_Z..=GRID_Z + 1 {
        let a = z as f32 - 0.5;
        lines.line(vec3(-width, 0.012, a), vec3(width, 0.012, a), grid);
    }
    let ground = win
        .cursor_position()
        .and_then(|cursor| view.0.viewport_to_world(view.1, cursor).ok())
        .and_then(|ray| {
            ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))
                .map(|d| ray.get_point(d))
        });
    let Some(p) = ground.filter(|p| p.x.abs() < width + 1. && p.z.abs() < depth + 1.) else {
        fort.last = None;
        return;
    };
    fort.brush.cell = p.xz().round().as_ivec2();
    let erase = keys.pressed(KeyX) || keys.just_pressed(KeyX);
    if erase || mouse.pressed(MouseButton::Left) || mouse.just_pressed(MouseButton::Left) {
        fort.paint(&y.f, erase);
    } else {
        fort.last = None;
    }
    let valid = fort.allowed(fort.brush, &y.f);
    let color = if valid && !erase {
        Color::srgb(0.35, 1., 0.65)
    } else {
        Color::srgb(1., 0.3, 0.18)
    };
    for cell in fort.brush.cells() {
        lines.cuboid(
            Transform::from_xyz(cell.x as f32, 0.03, cell.y as f32).with_scale(vec3(1., 0.03, 1.)),
            color,
        );
    }
    if !erase
        && !fort
            .walls
            .iter()
            .any(|(w, _)| w.cells().any(|c| c == fort.brush.cell))
    {
        fort.preview = Some((fort.brush, valid));
    }
}

pub fn resolve(
    mut yard: ResMut<Yard>,
    mut c: Commands,
    kit: Res<art::Palisade>,
    pieces: Query<(Entity, &Plan, Option<&Ghost>)>,
    mut lines: Gizmos,
) {
    let y = &mut *yard;
    let fort = &y.fort;
    for f in y.f.iter_mut().filter(|f| f.active && f.hp > 0) {
        for (plan, _) in &fort.walls {
            if let Some(push) = plan.push(f.p.xz()) {
                let n = vec3(push.x, 0., push.y);
                f.p += n;
                let unit = n.normalize_or_zero();
                f.v -= unit * f.v.dot(unit).min(0.);
            }
        }
    }
    // Reconcile roots after placement, destruction or a complete yard reset.
    let mut wanted: Vec<_> = fort.walls.iter().map(|(p, _)| (*p, None)).collect();
    if let Some((p, valid)) = fort.preview {
        wanted.push((p, Some(valid)));
    }
    for (id, plan, ghost) in &pieces {
        if let Some(i) = wanted
            .iter()
            .position(|v| *v == (*plan, ghost.map(|g| g.0)))
        {
            wanted.swap_remove(i);
        } else {
            c.entity(id).despawn();
        }
    }
    for (plan, ghost) in wanted {
        let mut root = c.spawn((
            plan,
            Transform::from_translation(plan.center()).with_rotation(Quat::from_rotation_y(
                if plan.turned { FRAC_PI_2 } else { 0. },
            )),
            Visibility::Inherited,
        ));
        if let Some(ok) = ghost {
            root.insert(Ghost(ok));
        }
        let id = root.id();
        kit.place(&mut c, id, plan.kind, ghost);
    }
    for (plan, hp) in &fort.walls {
        if *hp < plan.hits() {
            let axis = Quat::from_rotation_y(y.orbit) * Vec3::X * 0.8;
            let a = plan.center() + Vec3::Y * [2.45, 2.75, 4.12][plan.kind] - axis * 0.5;
            lines.line(a, a + axis, Color::BLACK);
            lines.line(
                a,
                a + axis * (*hp as f32 / plan.hits() as f32) + Vec3::Y * 0.02,
                Color::srgb(1., 0.55, 0.16),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yard_cover_blocks_both_axes_and_leaves_clear_spawns() {
        let mut y = Yard::default();
        assert_eq!(y.fort.walls.len(), 8);
        for (i, &(plan, hits)) in y.fort.walls.iter().enumerate() {
            let axis = if plan.turned { Vec3::X } else { Vec3::Z };
            let p = plan.center();
            assert_eq!(hits, 4);
            assert!(plan.push((p + axis * 0.45).xz()).is_some());
            assert!(plan.push((p + axis * 0.51).xz()).is_none());
            assert_eq!(y.fort.cover(p - axis, p + axis), Some(i));
            assert!(!y.fort.allowed(plan, &[]));
        }
        assert!(y.fort.cover(-Vec3::X * LIMIT.x, Vec3::X * LIMIT.x).is_none());
        assert!(y.fort.cover(-Vec3::Z * LIMIT.z, Vec3::Z * LIMIT.z).is_none());
        y.start_waves();
        for f in y.f.iter().filter(|f| f.active) {
            assert!(y.fort.walls.iter().all(|(p, _)| p.push(f.p.xz()).is_none()));
        }
        for _ in 0..4 { y.fort.strike(0); }
        y.change_mode(false);
        assert_eq!(y.fort.walls.len(), 7);
    }

    #[test]
    fn fast_drag_fills_and_erases_only_available_cells() {
        let mut fort = Fort::default();
        let player = Fighter::new(0.);
        fort.brush.cell.x = -GRID_X - 1;
        fort.paint(&[player.clone()], false);
        fort.brush.cell.x = GRID_X + 1;
        fort.paint(&[player], false);
        assert_eq!(fort.walls.len(), 12);
        assert!(
            fort.walls
                .iter()
                .all(|(p, _)| (1..=GRID_X).contains(&p.cell.x.abs()))
        );
        fort.paint(&[], true);
        fort.brush.cell.x = -GRID_X - 1;
        fort.paint(&[], true);
        assert!(fort.walls.is_empty());
    }

    #[test]
    fn rotated_gate_leaves_passage_and_reserves_three_cells() {
        let mut fort = Fort::default();
        fort.brush.kind = 2;
        fort.brush.turned = true;
        fort.paint(&[], false);
        assert!(fort.brush.push(Vec2::ZERO).is_none());
        assert!(fort.brush.push(vec2(0.7, 1.25)).unwrap().x > 0.);
        assert_eq!(fort.obstacle(Vec3::X, -Vec3::X), None);
        assert_eq!(
            fort.obstacle(vec3(1., 0., 1.25), vec3(-1., 0., 1.25)),
            Some(0)
        );
        fort.brush.kind = 0;
        fort.brush.cell.y = 1;
        assert!(!fort.allowed(fort.brush, &[]));
        fort.paint(&[], true);
        assert!(fort.walls.is_empty());
    }

    #[test]
    fn barricade_survives_mode_change_until_last_hit() {
        let mut y = Yard::default();
        y.fort = Fort::default();
        y.fort.paint(&[], false);
        y.change_mode(true);
        let from = Vec3::Z * 0.5;
        assert_eq!(y.fort.obstacle(from, Vec3::Z), None);
        assert_eq!(y.fort.obstacle(from, -Vec3::Z), Some(0));
        y.fort.strike(0);
        y.change_mode(false);
        assert_eq!(y.fort.obstacle(from, -Vec3::Z), Some(0));
        y.fort.strike(0);
        assert_eq!(y.fort.obstacle(from, -Vec3::Z), None);
    }
}
