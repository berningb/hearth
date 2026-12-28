use super::*;
use crate::town_health::Injury;
pub const LABEL: [&str; 14] = [
    "Torso",
    "Head",
    "L upper arm",
    "L forearm",
    "L hand",
    "R upper arm",
    "R forearm",
    "R hand",
    "L thigh",
    "L shin",
    "L foot",
    "R thigh",
    "R shin",
    "R foot",
];
pub const MAX: [i32; 14] = [100, 60, 40, 36, 26, 40, 36, 26, 48, 40, 30, 48, 40, 30];
impl Fighter {
    fn severity(&self, start: usize) -> f32 {
        (start..start + 3)
            .fold(0., |s, k| {
                s + 1. - self.parts[k] as f32 / MAX[k] as f32 + self.fractures[k]
            })
            .min(1.)
    }
    pub fn leg(&self, left: bool) -> f32 {
        self.severity(if left { 8 } else { 11 })
    }
    pub fn arm(&self, left: bool) -> f32 {
        self.severity(if left { 2 } else { 5 })
    }
    pub fn walk_factor(&self) -> f32 {
        let a = self.leg(true);
        let b = self.leg(false);
        1. - 0.58 * a.max(b).sqrt() - 0.24 * a.min(b)
    }
    pub fn draw_strength(&self) -> f32 {
        (1. - 0.56 * self.arm(false) - 0.44 * self.arm(true)).max(0.18)
    }
    pub fn melee_strength(&self) -> f32 {
        1. - 0.61 * self.arm(false) - 0.20 * self.arm(true)
    }
    pub fn armor_slot(k: usize) -> usize {
        match k {
            1 => 0,
            0 | 2 | 3 | 5 | 6 => 1,
            4 | 7 => 4,
            8 | 11 => 2,
            _ => 3,
        }
    }
    pub fn protected(&self, k: usize) -> bool {
        let slot = Self::armor_slot(k);
        self.gear & (1 << slot) != 0
    }
    pub fn wound(&mut self, k: usize, raw: f32) -> i32 {
        let slot = Self::armor_slot(k);
        let (multiplier, soft) = match (self.protected(k), self.bag[20 + slot]) {
            (true, Some(items::LEATHER_VEST)) => (0.86, true),
            (true, Some(items::LINEN_SHIRT)) => (0.93, true),
            (true, _) => (0.72, false),
            (false, _) => (1., false),
        };
        if soft {
            self.durability[slot] = self.durability[slot].saturating_sub(1);
            if self.durability[slot] == 0 {
                self.gear &= !(1 << slot);
                self.bag[20 + slot] = None;
                self.garment_water[slot] = 0;
            }
        }
        let damage = (raw * multiplier)
            .round()
            .max(1.) as i32;
        self.parts[k] = (self.parts[k] - damage).max(0);
        self.hp = (self.hp - damage).max(0);
        if self.parts[0] == 0 || self.parts[1] == 0 {
            self.hp = 0;
        }
        self.last = Some((k, damage));
        self.hurt = 1.;
        damage
    }
    pub fn summary(&self) -> String {
        let mut s = String::new();
        for (k, n) in self.parts.iter().enumerate() {
            if *n < MAX[k] {
                s.push_str(&format!("\n{}  {}/{}", LABEL[k], n, MAX[k]));
            }
        }
        if let Some((k, d)) = self.last {
            s = format!("{}  -{} HP{}", LABEL[k], d, s);
            if self.walk_factor() < 1. {
                s.push_str(&format!("\nMove  {:0.0}%", 100. * self.walk_factor()));
            }
            if self.draw_strength() < 1. {
                s.push_str(&format!(
                    "\nSwing {:0.0}%  Draw {:0.0}%",
                    100. * self.melee_strength(),
                    100. * self.draw_strength()
                ));
            }
        }
        s
    }
}
#[derive(Component)]
pub struct Bleed {
    pub bone: Entity,
    pub at: Vec3,
    pub owner: usize,
    pub joint: usize,
    pub arrow: Option<Entity>,
    pub treated: bool,
    pub normal: Vec3,
    pub timer: f32,
    pub intensity: f32,
    pub kind: Injury,
    pub stitched: bool,
    pub recovery: f32,
}
pub(crate) fn fracture(
    commands: &mut Commands,
    fighter: &mut Fighter,
    owner: usize,
    joint: usize,
    bone: Entity,
    at: Vec3,
    damage: f32,
) {
    if fighter.hp == 0 || fighter.fractures[joint] > 0. || !Injury::fractures(joint, damage) {
        return;
    }
    fighter.fractures[joint] = 0.55;
    commands.spawn(Bleed {
        bone,
        at,
        owner,
        joint,
        arrow: None,
        treated: false,
        normal: Vec3::Z,
        timer: 0.,
        intensity: 0.,
        kind: Injury::Fracture,
        stitched: false,
        recovery: 0.,
    });
}

pub(crate) fn bleed_rate(power: f32) -> f32 {
    0.65 + 1.25 * power
}
impl Bleed {
    pub fn rate(&self) -> f32 {
        if self.treated {
            0.
        } else {
            self.kind.rate(self.intensity) * if self.stitched { 0.3 } else { 1. }
        }
    }

    pub fn needs_stitch(&self) -> bool {
        self.kind.needs_stitch() && !self.stitched
    }

    pub fn heals_naturally(&self) -> bool {
        self.kind.natural() && self.arrow.is_none()
    }

    fn recover(&mut self, fighter: &mut Fighter, dt: f32) -> bool {
        if !self.heals_naturally() || fighter.hp == 0 {
            return false;
        }
        if self.kind == Injury::Cut && self.recovery >= 10. {
            return false;
        }
        self.recovery += dt;
        let duration = if matches!(self.kind, Injury::Bruise) {
            20.
        } else {
            10.
        };
        if self.recovery < duration {
            return false;
        }
        if self.kind == Injury::Cut && !town_health::cut_clots() {
            return false;
        }
        let restored = (self.intensity * 32.).round() as i32;
        fighter.hp = (fighter.hp + restored).min(100);
        fighter.parts[self.joint] = (fighter.parts[self.joint] + restored).min(MAX[self.joint]);
        true
    }
}
impl Fighter {
    fn lose_blood(&mut self, dt: f32) {
        self.blood = (self.blood - dt * self.loss).max(0.);
        if self.blood == 0. {
            self.hp = 0;
        }
    }
}
#[derive(Component)]
pub struct Drop {
    floor: f32,
    speed: f32,
    amount: f32,
}
#[derive(Component)]
pub struct CorpsePool {
    age: f32,
}
#[derive(Clone, Copy, Hash, Eq, PartialEq)]
pub enum BodyId {
    Yard(usize),
    Actor(town_health::Key),
    Remains([u32; 3]),
}

// Rebuild from the actual bodies on load. Only the spread animation is transient.
pub fn corpse_pools(
    mut c: Commands,
    time: Res<Time>,
    art: Res<art::BloodKit>,
    t: Res<town::Town>,
    edit: Option<Res<editor::Edit>>,
    y: Res<Yard>,
    mut pools: Query<(&mut CorpsePool, &mut Transform, &mut Visibility)>,
    mut previous: Local<std::collections::HashMap<BodyId, Entity>>,
) {
    let mut current = std::collections::HashMap::with_capacity(previous.len());
    let dt = time.delta_secs().min(0.05);
    let mut place = |key: BodyId, p: Vec3, yaw: f32, size: Vec2, visible: bool| {
        if current.contains_key(&key) {
            return;
        }
        let vis = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let angle = yaw + 0.17 * (p.x * 13. + p.z * 23.).sin();
        let pose = |age: f32| {
            let spread = 0.12 + 0.88 * (1. - (-age * 0.86).exp());
            Transform::from_translation(p + Vec3::Y * 0.005)
                .with_rotation(Quat::from_rotation_y(angle))
                .with_scale(vec3(size.x * spread, 1., size.y * spread))
        };
        if let Some(id) = previous.remove(&key)
            && let Ok((mut pool, mut tr, mut visibility)) = pools.get_mut(id)
        {
            if pool.age < 7. {
                pool.age = (pool.age + dt).min(7.);
            }
            tr.set_if_neq(pose(pool.age));
            visibility.set_if_neq(vis);
            current.insert(key, id);
        } else {
            let id = c.spawn((CorpsePool { age: 0. }, pose(0.), vis)).id();
            if t.active {
                c.entity(id).insert(town::TownRoot);
            }
            art.place(&mut c, id, "pool");
            current.insert(key, id);
        }
    };
    if t.active {
        let player = edit.as_ref().and_then(|e| e.player.as_ref());
        let visible = |at, level| t.map.fog.live(at) && player.map_or(level <= t.cut, |a| a.sees(at, level));
        for o in t.map.objects.iter().filter(|o| o.dead()) {
            let key = BodyId::Actor(town_health::key(o));
            if let Some(p) = &o.person {
                // Town root is at the feet, pitched backwards around X on death.
                let at = p.position - Quat::from_rotation_y(p.heading) * Vec3::Z * 0.83;
                place(
                    key,
                    at,
                    p.heading,
                    vec2(1.49, 1.96),
                    visible(p.position, t.map.live_level(o)),
                );
            } else if let Some(h) = &o.hop {
                let size = town_fauna::wildlife::BODIES.snapshot().get(&o.kind).map_or(
                    vec2(0.67, 0.82),
                    |b| {
                        vec2(3.3 * b.half[0], 3.2 * b.half[1])
                            .clamp(Vec2::splat(0.5), Vec2::splat(2.6))
                    },
                );
                let at =
                    town_fauna::footing(&t.map, h.position, None).map_or(h.position, |(p, _)| p);
                place(key, at, h.heading, size, visible(at, 0));
            }
        }
        for d in &t.map.debris {
            if let Some((at, yaw, size)) = d.blood_footprint() {
                place(
                    BodyId::Remains(d.position().to_array().map(f32::to_bits)),
                    at,
                    yaw,
                    size,
                    visible(d.position(), 0),
                );
            }
        }
    } else if !y.clear_arrows {
        for (i, f) in
            y.f.iter()
                .enumerate()
                .filter(|(_, f)| f.active && f.hp == 0)
        {
            let (yaw, offset) = if i < 2 {
                (f.yaw, 0.)
            } else if f.crawl > 0. {
                (f.yaw, 0.37)
            } else {
                let side = if f.variant % 2 == 0 { 1. } else { -1. };
                let dir = if f.variant % 4 < 2 { 1. } else { -1. };
                (f.yaw + 0.45 * side, dir * 0.73)
            };
            let at = f.p.with_y(0.) + Quat::from_rotation_y(yaw) * Vec3::Z * offset;
            place(BodyId::Yard(i), at, yaw, vec2(1.49, 1.96), true);
        }
    }
    for (_, id) in previous.drain() {
        c.entity(id).try_despawn();
    }
    *previous = current;
}

#[derive(Component)]
pub struct Pool {
    age: f32,
    size: f32,
}
pub fn bleed(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<art::BloodKit>,
    bones: Query<&GlobalTransform>,
    mut wounds: Query<(Entity, &mut Bleed)>,
    mut y: ResMut<Yard>,
    patch: Res<art::BandageKit>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let dt = time.delta_secs().min(0.05);
    let clear = y.clear_arrows || keys.just_pressed(KeyCode::KeyR);

    for f in &mut y.f {
        f.loss = 0.;
        f.fractures.fill(0.);
    }
    for (id, mut w) in &mut wounds {
        if clear {
            commands.entity(id).despawn();
            continue;
        }
        if w.kind == Injury::Fracture {
            let f = &mut y.f[w.owner];
            if w.treated && w.recovery >= 30. {
                commands.entity(id).despawn();
                continue;
            }
            f.fractures[w.joint] = f.fractures[w.joint].max(if w.treated { 0.15 } else { 0.55 });
            if w.treated {
                if w.recovery == 0. && w.is_changed() {
                    patch.place(&mut commands, id, &w);
                }
                if f.hp > 0 {
                    w.recovery += dt;
                }
            }
            continue;
        }
        if w.treated {
            if w.is_changed() {
                patch.place(&mut commands, id, &w);
            }
            continue;
        }
        let f = &mut y.f[w.owner];
        if w.recover(f, dt) {
            commands.entity(id).despawn();
            continue;
        }
        let loss = w.rate();
        f.loss += loss;
        if f.hp == 0 || loss == 0. {
            continue;
        }
        w.timer -= dt;
        if w.timer <= 0. {
            let Ok(bone) = bones.get(w.bone) else {
                continue;
            };
            let origin = bone.transform_point(w.at);
            w.timer = interval(loss, w.intensity) + 0.087 * (time.elapsed_secs() * 9.).sin();
            drip(&mut commands, &art, origin, None, w.intensity);
        }
    }

    for f in &mut y.f {
        f.lose_blood(dt);
    }
}
pub fn interval(loss: f32, power: f32) -> f32 {
    (0.62 - 0.37 * power.clamp(0., 1.)) * bleed_rate(power) / loss.max(0.01)
}
pub fn drip(c: &mut Commands, art: &art::BloodKit, origin: Vec3, floor: Option<f32>, power: f32) {
    let id = c
        .spawn((
            Transform::from_translation(origin).with_scale(Vec3::splat(1. + power * 0.38)),
            Visibility::default(),
            Drop {
                floor: floor.unwrap_or(0.),
                speed: 0.06,
                amount: 0.012 + 0.023 * power,
            },
        ))
        .id();
    if floor.is_some() {
        c.entity(id).insert(town::TownRoot);
    }
    art.place(c, id, "drop");
}
pub fn particles(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<art::BloodKit>,
    mut drops: Query<(Entity, &mut Transform, &mut Drop, Has<town::TownRoot>), Without<Pool>>,
    mut pools: Query<(Entity, &mut Transform, &mut Pool, Has<town::TownRoot>), Without<Drop>>,
    y: Res<Yard>,
    keys: Res<ButtonInput<KeyCode>>,
    t: Res<town::Town>,
) {
    let dt = time.delta_secs().min(0.05);
    let clear = !t.active && (y.clear_arrows || keys.just_pressed(KeyCode::KeyR));
    for (id, mut tr, mut pool, town) in &mut pools {
        if town != t.active {
            continue;
        }
        pool.age += dt;
        if clear || pool.age > 45. {
            commands.entity(id).despawn();
            continue;
        }
        if (pool.size - tr.scale.x).abs() < 0.001 {
            continue;
        }
        pool.size = pool.size.min(0.78);
        let size = tr.scale.x + (pool.size - tr.scale.x) * (dt * 6.).min(1.);
        tr.scale = vec3(size, 1., size);
    }
    for (id, mut tr, mut d, town) in &mut drops {
        if town != t.active {
            continue;
        }
        d.speed += 9.81 * dt;
        tr.translation.y -= d.speed * dt;
        if clear || tr.translation.y <= d.floor + 0.01 {
            commands.entity(id).despawn();
            if clear {
                continue;
            }
            let p = tr.translation.with_y(d.floor + 0.004);
            if let Some((_, _, mut pool, _)) = pools.iter_mut().find(|(_, t, s, world)| {
                *world == town && t.translation.distance(p) < (0.16 + s.size * 0.33)
            }) {
                pool.age = 0.;
                pool.size += d.amount;
            } else {
                let e = commands
                    .spawn((
                        Visibility::default(),
                        Transform::from_translation(p)
                            .with_scale(vec3(0.04, 1., 0.04))
                            .with_rotation(Quat::from_rotation_y(p.x * 49. + p.z * 66.)),
                        Pool {
                            age: 0.,
                            size: 0.09 + d.amount,
                        },
                    ))
                    .id();
                if town {
                    commands.entity(e).insert(town::TownRoot);
                }
                art.place(&mut commands, e, "pool");
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bleeding_stops_only_after_dressing() {
        let mut f = Fighter::new(1.);
        let mut wound = Bleed {
            bone: Entity::PLACEHOLDER,
            owner: 0,
            joint: 3,
            normal: Vec3::Z,
            at: Vec3::ZERO,
            timer: 0.,
            intensity: 1.,
            arrow: Some(Entity::PLACEHOLDER),
            treated: false,
            kind: Injury::Puncture,
            stitched: false,
            recovery: 0.,
        };
        f.loss = wound.rate();
        f.lose_blood(10.);
        assert_eq!(f.blood, 100. - 10. * wound.rate());
        let after_arrow = f.blood;
        wound.arrow = None;
        f.loss = wound.rate();
        f.lose_blood(10.);
        assert_eq!(f.blood, after_arrow - 10. * wound.rate());
        let before_dressing = f.blood;
        wound.treated = true;
        f.loss = wound.rate();
        f.lose_blood(60.);
        assert_eq!(f.blood, before_dressing);
        f.loss = 1.;
        f.lose_blood(100.);
        assert_eq!((f.blood, f.hp), (0., 0));
    }
    #[test]
    fn soft_garments_reduce_damage_without_stopping_hits() {
        for (item, expected) in [(items::LEATHER_VEST, 43), (items::LINEN_SHIRT, 47)] {
            let mut f = Fighter::new(0.);
            f.bag[21] = Some(item);
            f.set_wear(21, 3);
            assert!(!f.absorb_arrow(0));
            assert_eq!(f.wound(0, 50.), expected);
            assert_eq!(f.durability[1], 2);
            f.wound(0, 1.);
            f.wound(0, 1.);
            assert_eq!(f.bag[21], None);
            assert!(!f.protected(0));
        }
    }

    #[test]
    fn injury_is_local() {
        let mut a = Fighter::new(1.);
        a.wound(9, 22.);
        assert!(a.walk_factor() < 0.75 && a.leg(true) > 0. && a.leg(false) == 0.);
        assert_eq!(a.draw_strength(), 1.);
        a.wound(6, 22.);
        assert!(a.arm(true) == 0. && a.draw_strength() < 0.75 && a.melee_strength() < 0.75);
    }
}
