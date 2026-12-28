use super::*;
use art::Part;
use pose::ramp;
#[derive(Component)]
pub struct Strand(pub usize, pub f32);
#[derive(Component)]
pub struct Arrow(pub usize);
pub struct Shot {
    pub active: f32,
    pub draw: f32,
    t: f32,
}
impl Shot {
    pub fn new(f: &Fighter) -> Self {
        let t = (1. - f.swing) * 0.75;
        Self {
            t,
            active: if f.weapon == 1 {
                ramp(0., 0.21, t) * (1. - ramp(0.55, 0.75, t))
            } else {
                0.
            },
            draw: (0.33 + 0.67 * f.charge)
                * f.draw_strength()
                * ramp(0.08, 0.30, t)
                * (1. - ramp(0.35, 0.387, t)),
        }
    }
    fn string(&self) -> f32 {
        REST + (0.57 - REST) * self.draw
    }
    fn tilt(&self) -> f32 {
        0.035 * self.draw
            + 0.055
                * (self.t * 160.).sin()
                * ramp(0.35, 0.37, self.t)
                * (1. - ramp(0.37, 0.46, self.t))
    }
}
// Solve both segments in torso space. The third joint follows the forearm through the palm.
pub(super) fn solve(q: &mut [Quat; 18], i: usize, goal: Vec3, pole: Vec3, mix: f32) {
    let side = if i == 5 { -1. } else { 1. };
    let upper = vec3(side * 0.011, -0.20, 0.);
    let lower = vec3(0., -0.265, 0.011);
    let inv = q[0].inverse();
    let v = inv * (goal - Vec3::Y * 0.62) - vec3(side * 0.328, 0.47, 0.);
    let d = v.length().clamp(0.069, 0.465);
    let axis = v.normalize_or_zero();
    let along = (d * d + upper.length_squared() - lower.length_squared()) / (2. * d);
    let bend = (inv * pole)
        .reject_from_normalized(axis)
        .normalize_or_zero();
    let joint = axis * along + bend * (upper.length_squared() - along * along).max(0.).sqrt();
    let a = Quat::from_rotation_arc(upper.normalize(), joint.normalize());
    let e = Quat::from_rotation_arc(
        lower.normalize(),
        a.inverse() * (axis * d - joint).normalize(),
    );
    q[i] = q[i].slerp(a, mix);
    q[i + 1] = q[i + 1].slerp(e, mix);
    q[i + 2] = q[i + 2].slerp(Quat::IDENTITY, mix);
}
const REST: f32 = 0.22446;
const TIP: f32 = 0.68145;
fn palm(q: &[Quat; 18]) -> Vec3 {
    Vec3::Y * 0.62
        + q[0]
            * (vec3(0.328, 0.47, 0.)
                + q[2] * (vec3(0.011, -0.2, 0.) + q[3] * vec3(0., -0.265, 0.011)))
}
pub fn arms(
    y: &Yard,
    chains: &mut [[Quat; 18]; COUNT],
    parts: &mut Query<(&Part, &mut Transform)>,
) {
    for (who, (f, q)) in y.f.iter().zip(chains.iter_mut()).enumerate() {
        if who >= 2 || !f.active || f.weapon != 1 {
            continue;
        }
        let s = Shot::new(f);
        let pace = ramp(0., 2., f.v.length());
        let sway = (f.phase - 0.32).sin() * pace;
        // The bow's local X spans the tips and Z runs from the grip to the string.
        let across = vec3(-1., -0.265 + sway * 0.045, -0.04).normalize();
        let forward = vec3(0., 0.35, 1.)
            .reject_from_normalized(across)
            .normalize();
        let carry = Quat::from_mat3(&Mat3::from_cols(across, forward, across.cross(forward)));
        let holder = Quat::from_rotation_z(-FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2);
        let pitch = y
            .target
            .filter(|_| who == 0)
            .map(|m| {
                let d = m.point - f.p;
                (1.04 - d.y).atan2(d.with_y(0.).length()).clamp(-0.45, 0.65)
            })
            .unwrap_or(0.);
        let firing = Quat::from_rotation_y(0.12)
            * Quat::from_rotation_x(s.tilt() + pitch * s.draw)
            * Quat::from_rotation_y(-FRAC_PI_2)
            * holder;
        let orient = carry.slerp(firing, s.active);
        let low = vec3(
            0.065 + 0.014 * sway,
            0.746 + 0.04 * pace,
            0.263 + 0.051 * pace,
        );
        let up = vec3(-0.155, 1.04 + 0.045 * s.draw, 0.542 + 0.135 * s.draw)
            + (Quat::from_rotation_x(pitch * s.draw) * Vec3::Z - Vec3::Z) * s.string();
        let grip = low.lerp(up, s.active);
        solve(q, 2, grip, vec3(0.7, -1., -0.14), 1.);
        let nock = palm(q) + orient * vec3(0.045 * (1. - s.active), 0.048, s.string());
        // Keep the draw elbow low at rest. Recoil runs along the outside of the cheek.
        let recoil = vec3(-0.34, 1.09, -0.15);
        let high = vec3(-0.42, 1.21, -0.12);
        let hand = nock
            .lerp(recoil, ramp(0.35, 0.414, s.t))
            .lerp(high, ramp(0.49, 0.58, s.t))
            .lerp(nock, ramp(0.58, 0.745, s.t));
        solve(
            q,
            5,
            hand,
            vec3(-1.1, -0.8, 0.9).lerp(vec3(-0.65, -0.07, -0.93), s.active),
            1.,
        );
        let wrist = q[0] * q[2] * q[3] * q[4];
        q[16] = wrist.inverse() * orient * holder.inverse();
    }
    for (Part(i, j), mut tr) in parts.iter_mut() {
        if *i < 2 && y.f[*i].active && matches!(j, 2..=7 | 16) {
            tr.rotation = chains[*i][*j];
        }
    }
}
pub fn tackle(
    y: Res<Yard>,
    mut strands: Query<(&Strand, &mut Transform)>,
    mut arrows: Query<(&Arrow, &mut Transform, &mut Visibility), Without<Strand>>,
) {
    for (Strand(i, side), mut t) in &mut strands {
        let s = Shot::new(&y.f[*i]);
        let a = vec3(side * TIP, 0.004, REST);
        let b = vec3(0., 0.004, s.string());
        t.translation = (a + b) * 0.5;
        t.rotation = Quat::from_rotation_arc(Vec3::X, ((a - b) * *side).normalize());
        t.scale.x = a.distance(b) / 0.826;
    }
    for (Arrow(i), mut tr, mut visible) in &mut arrows {
        let s = Shot::new(&y.f[*i]);
        let t = s.t;
        *visible = if y.f[*i].arrows == 0 || (0.35..0.58).contains(&t) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        let load = ramp(0.58, 0.59, t) * (1. - ramp(0.59, 0.745, t));
        tr.rotation = Quat::from_rotation_y(load * 1.64);
        tr.translation = vec3(0., 0.055, s.string()).lerp(vec3(-0.12, 0.26, 0.79), load);
    }
}
#[derive(Component)]
pub struct Flying(pub usize);
#[derive(Clone, Copy)]
pub struct Target {
    pub point: Vec3,
    pub attachment: Option<(Entity, Vec3, usize)>,
}
#[derive(Component)]
pub struct Embedded;
#[test]
fn partial_draw_lands_on_ground_without_following_the_target() {
    let start = vec3(2., 1., -1.);
    let target = Target {
        point: vec3(8., 1.4, 7.),
        attachment: Some((Entity::PLACEHOLDER, Vec3::ZERO, 1)),
    };
    for (power, expected) in [
        (0., vec3(2., 0., -1.)),
        (0.25, vec3(3.5, 0., 1.)),
        (0.5, vec3(5., 0., 3.)),
    ] {
        let shot = Flight::new(start, target, power);
        assert!(shot.target.attachment.is_none());
        assert!(shot.target.point.distance(expected) < 0.001);
        if power > 0. {
            assert!(shot.position(0.5).y > 0.5);
        }
    }
}
#[test]
fn full_draw_stays_straight_with_an_injured_arm() {
    let start = Vec3::Y;
    let target = Target {
        point: vec3(5., 1., 0.),
        attachment: Some((Entity::PLACEHOLDER, Vec3::ZERO, 1)),
    };
    let mut fighter = Fighter::new(0.);
    fighter.charge = 1.;
    fighter.parts[5] = 0;
    let shot = Flight::from_fighter(start, target, &fighter);
    assert!(shot.power > 0. && shot.power < 1.);
    assert_eq!(shot.target.attachment, target.attachment);
    assert_eq!(shot.position(0.), start);
    assert_eq!(shot.position(0.5), vec3(2.5, 1., 0.));
    assert_eq!(shot.position(1.), target.point);
}
pub struct Flight {
    pub(crate) power: f32,
    pub(crate) start: Vec3,
    pub(crate) tip: Vec3,
    pub(crate) dir: Vec3,
    pub(crate) target: Target,
    pub(crate) progress: f32,
    rise: f32,
}
pub(crate) const SHAFT: f32 = 0.873;
impl Flight {
    pub fn from_fighter(start: Vec3, target: Target, fighter: &Fighter) -> Self {
        let mut shot = Self::new(start, target, fighter.charge);
        shot.power *= fighter.draw_strength();
        shot
    }
    pub fn new(start: Vec3, mut target: Target, charge: f32) -> Self {
        let charge = charge.clamp(0., 1.);
        if charge < 1. {
            target.point = start.lerp(target.point, charge).with_y(0.);
            target.attachment = None;
        }
        let delta = target.point - start;
        Self {
            power: charge,
            start,
            tip: start,
            dir: delta.try_normalize().unwrap_or(Vec3::NEG_Y),
            target,
            progress: 0.,
            rise: if charge < 1. {
                (delta.with_y(0.).length() * 0.065).min(0.58)
            } else {
                0.
            },
        }
    }
    pub(crate) fn sweep(&mut self, dt: f32) -> (Vec3, Ray3d, f32) {
        let end = self.target.point;
        let step = (11. + 11. * self.power) * dt.min(0.05);
        // Include the nocked shaft once, then sweep only the new path of the tip.
        let travel = if self.progress == 0. {
            SHAFT + step
        } else {
            step
        };
        self.progress = (self.progress + travel / self.start.distance(end).max(0.001)).min(1.);
        let next = self.position(self.progress);
        let delta = next - self.tip;
        self.dir = delta.try_normalize().unwrap_or(self.dir);
        let ray = Ray3d::new(self.tip, Dir3::new_unchecked(self.dir));
        (next, ray, delta.length())
    }
    pub(crate) fn position(&self, t: f32) -> Vec3 {
        self.start.lerp(self.target.point, t) + Vec3::Y * (4. * self.rise * t * (1. - t))
    }
}
pub fn projectile(y: Res<Yard>, mut arrows: Query<(&Flying, &mut Transform, &mut Visibility)>) {
    for (Flying(owner), mut tr, mut v) in &mut arrows {
        let flight = if *owner == 0 { &y.shot } else { &y.enemy_shot };
        if let Some(f) = flight {
            *v = Visibility::Inherited;
            tr.translation = f.tip - SHAFT * f.dir;
            tr.rotation = Quat::from_rotation_arc(Vec3::NEG_Z, f.dir);
        } else {
            *v = Visibility::Hidden;
        }
    }
}
fn depth(power: f32, protected: bool) -> f32 {
    (0.042 + 0.49 * power.powf(1.4)) * if protected { 0.70 } else { 1. }
}
pub fn advance(
    mut c: Commands,
    mut yard: ResMut<Yard>,
    time: Res<Time>,
    mut lines: Gizmos,
    globals: Query<&GlobalTransform>,
    kit: Res<art::ArrowKit>,
    picker: hit::HitTest,
    stuck: Query<Entity, With<Embedded>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let y = &mut *yard;
    if keys.just_pressed(KeyCode::KeyR) || y.clear_arrows {
        for e in &stuck {
            c.entity(e).despawn();
        }
    }

    if y.aiming
        && let Some(t) = y.target
    {
        let start =
            y.f[0].p + Vec3::Y * 1.02 + Quat::from_rotation_y(y.f[0].yaw) * vec3(-0.26, 0., 0.09);
        let color = if t.attachment.is_some() {
            Color::srgb(1., 0.54, 0.17)
        } else {
            Color::srgb(1., 0.93, 0.7)
        };
        let guide = Flight::from_fighter(start, t, &y.f[0]);
        let distance = start.distance(guide.target.point);
        if y.f[0].charge >= 1. {
            lines.line(start, guide.target.point, color);
        } else {
            let mut l = SHAFT;
            while l < distance {
                lines.line(
                    guide.position(l / distance),
                    guide.position(((l + 0.09) / distance).min(1.)),
                    color,
                );
                l += 0.22;
            }
        }
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            lines.line(t.point - axis * 0.045, t.point + axis * 0.045, color);
        }
    }
    for owner in 0..2 {
        let slot = if owner == 0 {
            &mut y.shot
        } else {
            &mut y.enemy_shot
        };
        let Some(mut f) = slot.take() else { continue };
        if let Some((e, local, _)) = f.target.attachment {
            f.target.point = globals.get(e).unwrap().transform_point(local);
        }
        let end = f.target.point;
        let (next, ray, distance) = f.sweep(time.delta_secs());
        let contact = picker.first_contact(1 - owner, ray, distance + 0.001);
        let limit = contact.map(|h| f.tip.distance(h.point)).unwrap_or(distance);
        let prop = picker.scenery(ray, limit);
        if prop.is_none() && contact.is_none() && f.progress < 1. {
            f.tip = next;
            *slot = Some(f);
            continue;
        }
        let mut entry = end;

        let mut penetration = surface_depth(f.power, false);
        let mut parent = None;
        let impact = contact
            .map(|h| (h.entity, h.point, h.joint, h.owner))
            .or_else(|| {
                f.target
                    .attachment
                    .map(|(bone, _, joint)| (bone, end, joint, picker.owner(bone)))
            });
        if let Some(surface) = prop {
            entry = surface;
            penetration = surface_depth(f.power, true);
        } else if let Some((bone, point, joint, victim_id)) = impact {
            let victim = &mut y.f[victim_id];
            y.flash = 0.19;
            y.to = end;
            y.blocked = victim.guard > 0.5;
            if !y.blocked && victim.hp > 0 && victim.absorb_arrow(joint) {
                y.blocked = true;
                y.armor_notice = victim.wear_message(victim_id, joint);
                y.armor_timer = 1.6;
            }
            if y.blocked || victim.hp == 0 {
                // A deflection drops at the defender's feet.
                let tr = Transform::from_translation(
                    point.with_y(0.035) - f.dir.with_y(0.).normalize_or_zero() * 0.87,
                )
                .with_rotation(Quat::from_rotation_arc(
                    Vec3::NEG_Z,
                    f.dir.with_y(0.).try_normalize().unwrap_or(Vec3::Z),
                ));
                let id = c.spawn((Embedded, tr, Visibility::default())).id();
                kit.place(&mut c, id);
                continue;
            }
            let (surface, thickness) = picker.entry(victim_id, bone, point, f.dir);
            entry = surface;
            y.to = entry;
            penetration = lodged_depth(f.power, victim.protected(joint), thickness);
            let local = globals
                .get(bone)
                .unwrap()
                .affine()
                .inverse()
                .transform_point3(entry);
            let hp = victim.hp;
            if victim_id >= 2 {
                victim.zombie_hit(joint, f.power);
            } else {
                victim.wound(joint, 7. + 26. * f.power);
            }
            let damage = (hp - victim.hp) as f32;
            health::fracture(&mut c, victim, victim_id, joint, bone, local, damage);
            victim.v += f.dir.with_y(0.) * (1.1 + 2.6 * f.power);
            parent = Some((bone, local, joint, victim_id));
        }
        let mut tr = embedded_pose(entry, f.dir, penetration);
        if let Some((e, _, _, _)) = parent {
            tr = GlobalTransform::from(tr).reparented_to(globals.get(e).unwrap());
        }
        let id = c.spawn((Embedded, tr, Visibility::default())).id();
        if let Some((bone, at, joint, victim_id)) = parent {
            c.entity(id).insert(ChildOf(bone));
            c.spawn(health::Bleed {
                bone,
                at,
                joint,
                owner: victim_id,
                normal: tr.rotation * Vec3::Z,
                arrow: Some(id),
                treated: false,
                timer: 0.,
                intensity: f.power,
                kind: if f.power >= 0.75 {
                    town_health::Injury::Deep
                } else {
                    town_health::Injury::Puncture
                },
                stitched: false,
                recovery: 0.,
            });
        }
        kit.place(&mut c, id);
    }
}
pub(crate) fn surface_depth(power: f32, scenery: bool) -> f32 {
    if scenery {
        0.012 + 0.018 * power
    } else {
        depth(power, false).min(0.17)
    }
}
pub(crate) fn embedded_pose(entry: Vec3, dir: Vec3, penetration: f32) -> Transform {
    Transform::from_translation(entry - dir * (0.831 - penetration))
        .with_rotation(Quat::from_rotation_arc(Vec3::NEG_Z, dir))
}
pub(crate) fn lodged_depth(power: f32, protected: bool, thickness: f32) -> f32 {
    depth(power, protected).min(thickness * 0.72)
}
#[test]
fn depth_scales_with_draw() {
    for thickness in [0., 0.003, 0.08, 0.16, 0.35] {
        for armor in [true, false] {
            assert!(lodged_depth(1., armor, thickness) <= thickness * 0.72);
        }
    }
    assert!(lodged_depth(0., false, 0.16) < lodged_depth(1., false, 0.16));
    assert!(depth(0., false) < 0.05);
    assert!(depth(1., false) > 0.5);
    assert!(depth(1., true) < depth(1., false));
}
pub fn preview(
    wounds: Query<&health::Bleed>,
    pools: Query<&health::Pool>,
    embedded: Query<&ChildOf, With<Embedded>>,
    joints: Query<&Part>,
    mut c: Commands,
    mut n: Local<u32>,
    mut y: ResMut<Yard>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: EventWriter<AppExit>,
) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    *n += 1;
    match *n {
        1 => {
            y.zoom = 4.65;
            y.f[0].yaw = 0.28;
            y.scripted = Some(vec3(1.55, 1.38, 0.));
        }
        47 => keys.press(KeyCode::KeyJ),
        82 => keys.release_all(),
        145 | 225 => {
            y.scripted = Some(
                y.f[1].p
                    + if *n == 145 {
                        vec3(0., 0.94, 0.37)
                    } else {
                        vec3(0., 0.22, 0.14)
                    },
            );
            keys.press(KeyCode::KeyJ);
        }
        196 | 273 => keys.release_all(),
        300 => {
            y.live = true;
        }
        301 => {
            assert!(!pools.is_empty());
            assert!(y.f[1].walk_factor() < 0.6 && y.f[1].draw_strength() < 0.7);
            let ids: Vec<_> = embedded
                .iter()
                .map(|p| joints.get(p.parent()).unwrap().1)
                .collect();
            eprintln!("Attached joint indices: {:?}", ids);
            assert!(
                ids.contains(&1)
                    && ids.iter().any(|k| (2..=7).contains(k))
                    && ids.iter().any(|k| (8..=13).contains(k))
            );
        }
        330 => {
            assert!(y.care.actions[1].is_some_and(|a| a.pull));
            assert_eq!(embedded.iter().count(), 3);
        }
        380 => {
            assert!(y.care.actions[1].is_some_and(|a| !a.pull));
            assert_eq!(embedded.iter().count(), 2);
            assert_eq!(y.f[1].bandages, 8);
        }
        465 => {
            assert!(y.care.actions[1].is_some_and(|a|a.stitch));
            assert_eq!(y.f[1].bandages,8);
        }
        650 => {
            assert_eq!(y.f[1].bandages, 7);
            assert_eq!(
                wounds.iter().filter(|w| w.treated && w.owner == 1).count(),
                1
            );
            assert_eq!(
                wounds.iter().filter(|w| w.rate()>0. && w.owner == 1).count(),
                2
            );
            assert!(y.f[1].blood < 100. && y.f[1].loss > 0.);
            eprintln!(
                "First aid passed, remaining blood {} loss {}",
                y.f[1].blood, y.f[1].loss
            );
        }
        805 => {
            assert!(y.f[0].hp < 100, "Bot should return to combat");
            eprintln!("Bot resumed combat, player HP {}", y.f[0].hp);
            exit.write(AppExit::Success);
        }
        _ => (),
    }
    if (24..790).contains(&*n) && *n % 2 == 0 {
        c.spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("shot{:04}.png", (*n - 24) / 2)));
    }
}
