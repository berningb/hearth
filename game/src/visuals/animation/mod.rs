pub(crate) use hearth_rendering::gait;
use super::*;
use art::{Gear, Part};

pub(crate) const MELEE_CONTACT: f32 = 0.45;
pub(crate) fn melee_period(weapon: usize) -> f32 {
    match weapon {
        inventory::STAFF => 0.52,
        inventory::SWORD => 0.39,
        inventory::KNIFE => 0.34,
        inventory::SPEAR => 0.55,
        _ => 0.49,
    }
}

fn attack_profile(weapon: usize, x: f32) -> (f32, f32) {
    if weapon == 1 { return (0., 0.); }
    let (wind_end, hit_end) = match weapon {
        inventory::KNIFE => (0.25, 0.52),
        inventory::SPEAR => (0.38, 0.70),
        inventory::AXE => (0.42, 0.76),
        inventory::SWORD => (0.30, 0.62),
        _ => (0.30, 0.62),
    };
    (ramp(0., wind_end, x) * (1. - ramp(wind_end, wind_end + 0.20, x)),
     ramp(wind_end, hit_end, x) * (1. - ramp(hit_end, 1., x)))
}

pub fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let u = ((x - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
pub fn animate(
    y: Res<Yard>,
    mut roots: Query<
        (&Part, &mut Visibility),
        (With<art::RigRoot>, Without<Gear>, Without<art::HeldRoll>),
    >,
    mut parts: Query<(&Part, &mut Transform)>,
    mut gear: Query<(&Gear, &mut Visibility, Option<&art::ClothingItem>)>,
    mut rolls: Query<(&art::HeldRoll, &mut Visibility), Without<Gear>>,
) {
    for (Part(i, _), mut vis) in &mut roots {
        vis.set_if_neq(if y.f[*i].active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (&art::HeldRoll(i, left), mut vis) in &mut rolls {
        let f = &y.f[i];
        if !f.active {
            continue;
        }
        let shown = f.bandages > 0
            && f.hp > 0
            && match y.care.actions[i] {
                Some(a) => !a.pull && left == a.use_left_hand(),
                None => f.weapon == care::BANDAGE && !left,
            };
        vis.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (Gear(i, k), mut v, garment) in &mut gear {
        let f = &y.f[*i];
        if !f.active {
            continue;
        }
        let on = if *k < 5 {
            f.gear & (1 << k) != 0
                && (*i >= 2 || *k != 1 || garment.is_none_or(|item| f.bag[21] == Some(item.0)))
        } else {
            f.weapon == *k - 5 && y.care.actions[*i].is_none()
        };
        v.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let mut chain = [[Quat::IDENTITY; 18]; COUNT];
    let mut roots_pos = [Vec3::ZERO; COUNT];
    for (i, f) in y.f.iter().enumerate().skip(2) {
        if f.active {
            roots_pos[i] = undead_pose(f, y.clock, &mut chain[i]);
        }
    }
    let mut offsets = [[Vec3::ZERO; 14]; 2];
    for (Part(i, j), mut t) in &mut parts {
        if !y.f[*i].active {
            continue;
        }
        if *i >= 2 {
            if *j == 14 && t.translation != roots_pos[*i] {
                t.translation = roots_pos[*i];
            }
            if t.rotation != chain[*i][*j] {
                t.rotation = chain[*i][*j];
            }
            continue;
        }
        if *j < 14 && y.care.actions[*i].is_some() {
            offsets[*i][*j] = t.translation;
        }
        let f = &y.f[*i];
        let speed = f.v.length();
        let run = ramp(1.9, 4., speed);
        let weight = ramp(0.01, 1.6, speed);
        let breath = (y.clock * 2.75 + *i as f32).sin();
        let phase = f.phase;
        let stride = phase.sin() * weight;
        let left = f.leg(true);
        let right = f.leg(false);
        // Sag when the injured leg takes weight, then lean onto the sound side.
        let support = phase.cos() * weight;
        let load = left * support.max(0.) + right * (-support).max(0.);
        let shift = (left - right) * (0.075 + 0.11 * load);
        let x = 1. - f.swing;
        let strength = 1. - 0.72 * f.arm(false);
        let (wind, hit) = attack_profile(f.weapon, x);
        let wind = strength * wind;
        let hit = strength * hit;
        let bow = f.weapon == 1;
        let punch = f.weapon == 3;
        let b = f.guard;
        let crouch =
            0.038 * b + 0.075 * ramp(0.44, 0.67, f.step) + if f.hp == 0 { 0.16 } else { 0. };
        let (lift, bob) = gait::bounce(phase, weight, run);
        let shot = archery::Shot::new(f);
        let aimed = if bow && *i == 0 && y.aiming {
            1.
        } else {
            shot.active
        };

        // Drop the hips at maximum reach so the stance leg can still plant.
        let bob = bob + aimed * (-0.022 - 0.012 * weight - 0.020 * lift - bob) - crouch;
        let bob = bob - 0.017 * left.max(right) - 0.052 * load;
        let lean = 0.04 * weight + 0.16 * run + 0.1 * b + 0.18 * hit - 0.14 * wind - 0.21 * f.hurt;
        let twist = -0.13 * stride + 0.52 * wind - 0.58 * hit + 0.27 * b;
        let twist = (if bow { 0.14 + twist * 0.35 } else { twist }) * (1. - shot.active)
            + shot.active * -1.38;
        let lean = lean - shot.draw * 0.095;
        let mut angles = Vec3::ZERO;
        match *j {
            14 => {
                t.translation = f.p + Vec3::Y * bob;
                t.rotation = Quat::from_rotation_y(f.yaw);
                continue;
            }
            0 => {
                angles = vec3(
                    lean + 0.012 * breath,
                    twist,
                    -0.043 * stride + 0.12 * f.hurt + shift,
                )
            }
            1 => {
                angles = vec3(
                    -lean * 0.72 + 0.025 * breath + if f.hp == 0 { 0.6 } else { 0. },
                    -twist * (0.78 + 0.20 * shot.active),
                    0.032 * stride - 0.55 * shift,
                )
            }
            2..=7 => {
                let right = *j >= 5;
                let s = if right { -1. } else { 1. };
                let active = wind + hit;
                let [mut shoulder, mut elbow, mut spread] = gait::arm(s, stride, weight, run, lean, breath);
                let mut inward = 0.;
                if right && f.weapon == care::BANDAGE {
                    shoulder = -0.13 - lean + 0.19 * stride;
                    elbow = -0.87 - 0.16 * run;
                    spread = 0.16;
                    inward = 0.16;
                } else if right && bow {
                    // Hang beside the thigh, countering the torso's running lean.
                    shoulder = 0.085 - lean + (0.16 + 0.09 * run) * stride + 0.014 * breath;
                    elbow = -0.16 - 0.12 * run;
                    spread = 0.26 + 0.045 * run + 0.01 * breath;
                } else if right && !punch {
                    shoulder = shoulder * 0.45 + 0.16;
                    elbow = -0.49 - 0.49 * run;
                    spread += 0.13;
                }
                let (a, e, yaw) = if right {
                    if punch {
                        (
                            -0.7 * wind - 1.56 * hit,
                            -1.4 * wind - 0.04 * hit,
                            0.55 * hit,
                        )
                    } else {
                        (
                            -1.94 * wind - 0.73 * hit,
                            -0.76 * wind - 0.29 * hit,
                            0.12 * wind + 0.98 * hit,
                        )
                    }
                } else {
                    (-0.49, -0.62, -0.4)
                };
                let mix = if bow || !right { active } else { 1. };
                shoulder = shoulder * (1. - active) + a * mix;
                elbow = elbow * (1. - active) + e * mix;
                inward += yaw * mix;
                shoulder += (-0.79 - shoulder) * b;
                elbow += (-1.34 - elbow) * b;
                inward -= s * b * 0.53;
                spread *= 1. - active * 0.8;
                match (*j - 2) % 3 {
                    0 => angles = vec3(shoulder, inward, s * spread),
                    1 => angles.x = elbow,
                    _ => angles.z = -s * 0.055,
                }
            }
            8..=13 => {
                // Solve the two segments to a planted sole during stance and a lifted toe in recovery.
                let q = phase + if *j >= 11 { PI } else { 0. };
                let local = Quat::from_rotation_y(-f.yaw) * f.v.normalize_or_zero();
                let (side, injury) = if *j >= 11 { (-1., right) } else { (1., left) };
                t.rotation = gait::leg(q, weight, run, bob, aimed, local, side, injury, 0.285, 0.205)[(*j-8)%3];
                chain[*i][*j] = t.rotation;
                continue;
            }
            15 | 17 => {
                let tilt = 1.22 + 1.28 * wind + 1.18 * hit;
                angles = vec3(tilt + 0.95 * b, 0., -0.24 - 0.76 * b);
            }
            _ => (),
        }
        t.rotation = Quat::from_euler(EulerRot::YXZ, angles.y, angles.x, angles.z);

        chain[*i][*j] = t.rotation;
    }
    archery::arms(&y, &mut chain, &mut parts);
    for (i, action) in y.care.actions.iter().enumerate() {
        if y.f[i].active
            && let Some(a) = action
        {
            let walking = a.allows_walking() && y.f[i].v.length() > 0.1;
            let gait = chain[i];
            tend(&mut chain[i], &offsets[i], *a);
            if walking {
                chain[i][8..14].copy_from_slice(&gait[8..14]);
                chain[i][0] = gait[0].slerp(chain[i][0], 0.35);
            }
            for (Part(owner, j), mut t) in &mut parts {
                if *owner == i && *j < 14 {
                    t.rotation = chain[i][*j];
                }
            }
        }
    }
}

fn undead_pose(f: &Fighter, clock: f32, q: &mut [Quat; 18]) -> Vec3 {
    let mirror = if f.variant % 2 == 0 { 1. } else { -1. };
    let gait = ramp(0., 0.55, f.v.length());
    let sway = gait * f.phase.cos();
    let twitch = (clock * 2.3 + f.variant as f32).sin();
    let x = 1. - f.swing;
    let grab = ramp(0.22, 0.53, x) * (1. - ramp(0.63, 1., x));
    let lean = 0.28 + 0.06 * twitch + 0.26 * grab - 0.3 * f.hurt;
    let bob = -0.057 - 0.02 * mirror * sway - 0.024 * grab;
    q[0] = Quat::from_euler(EulerRot::YXZ, 0.14 * sway, lean, -0.13 * sway);
    q[1] = Quat::from_euler(EulerRot::YXZ, -0.16 * sway, -0.54 * lean, 0.21 * mirror);
    for (arm, leg, side) in [(2, 8, 1.), (5, 11, -1.)] {
        let drag = side == mirror;
        let reach = if drag { 0.7 } else { 1.18 };
        let pitch = reach + (1.53 - reach) * grab + 0.15 * side * sway;
        q[arm] = Quat::from_euler(
            EulerRot::YXZ,
            -side * 0.29 * grab,
            -lean - pitch,
            side * 0.18,
        );
        q[arm + 1] = Quat::from_rotation_x(-0.28 + 0.23 * grab);
        q[arm + 2] = Quat::from_rotation_x(0.53 - 0.47 * grab);

        // Stance cancels controller travel at nine radians per metre.
        let phase = f.phase + if side < 0. { PI } else { 0. };
        let lift = (-phase.cos()).max(0.).powi(2) * gait * if drag { 0.022 } else { 0.088 };
        let dz = -phase.sin().asin() * gait / 9.;
        let dy = 0.49 + bob - lift;
        let knee = ((dy * dy + dz * dz - 0.285 * 0.285 - 0.205 * 0.205) / (2. * 0.285 * 0.205))
            .clamp(-1., 1.)
            .acos();
        let hip = (-dz).atan2(dy) - (0.205 * knee.sin()).atan2(0.285 + 0.205 * knee.cos());
        q[leg] = Quat::from_rotation_x(hip);
        q[leg + 1] = Quat::from_rotation_x(knee);
        q[leg + 2] = Quat::from_rotation_x(-hip - knee);
    }
    q[14] = Quat::from_rotation_y(f.yaw);
    if f.crawl > 0. {
        return crawl_pose(f, q, bob, grab, mirror);
    }
    if f.fall <= 0. {
        return f.p + Vec3::Y * bob;
    }
    // Fold at the knees, then pitch over the feet. Arms settle last.
    let forward = if f.variant % 4 < 2 { 1. } else { -1. };
    let t = f.fall / (0.72 + 0.08 * (f.variant % 3) as f32);
    let land = ramp(0.08, 1., t * t);
    let buckle = ramp(0., 0.38, t) * (1. - ramp(0.38, 0.92, t));
    let loose = ramp(0., 0.84, t);
    let pitch = forward * FRAC_PI_2 * land;
    let facing = q[14] * Quat::from_rotation_y(0.45 * mirror * land);
    q[14] = facing * Quat::from_rotation_x(pitch);
    q[0] = q[0].slerp(Quat::from_rotation_x(-forward * 0.12), loose);
    q[1] = q[1].slerp(Quat::from_rotation_y(mirror * 0.45), loose);
    let mut height = 0.62 + bob * (1. - loose) - 0.14 * buckle;
    height = height * pitch.cos() + 0.215 * pitch.sin().abs();
    for (arm, leg, side) in [(2, 8, 1.), (5, 11, -1.)] {
        let spread = 1.07 + side * mirror * 0.46;
        let settle = ramp(0.07, 1.11, t);
        q[arm] = q[arm].slerp(Quat::from_rotation_z(side * spread), settle);
        q[arm + 1] = q[arm + 1].slerp(Quat::from_rotation_x(-0.08), settle);
        q[arm + 2] = q[arm + 2].slerp(Quat::IDENTITY, settle);
        let bend = 1.65 * buckle;
        q[leg] = q[leg].slerp(
            Quat::from_rotation_z(side * (0.25 + 0.15 * side * mirror)),
            loose,
        ) * Quat::from_rotation_x(-0.4 * bend);
        q[leg + 1] = q[leg + 1].slerp(Quat::IDENTITY, loose) * Quat::from_rotation_x(bend);
        q[leg + 2] = q[leg + 2].slerp(Quat::from_rotation_x(0.42 * forward), loose)
            * Quat::from_rotation_x(-0.6 * bend);
    }
    f.p + Vec3::Y * height + facing * Vec3::Z * (0.46 * pitch.sin()) - q[14] * Vec3::Y * 0.62
}

// The root pitches over the hips. In the prone frame local Y points ahead,
// and local Z points down. Continue a knockdown even if the hit was fatal.
fn crawl_pose(f: &Fighter, q: &mut [Quat; 18], bob: f32, grab: f32, mirror: f32) -> Vec3 {
    let t = f.crawl + f.fall;
    let down = ramp(0.04, 0.66, t);
    let fold = ramp(0., 0.22, t) * (1. - ramp(0.22, 0.63, t));
    let limp = ramp(0., 0.46, f.fall);
    let live = 1. - limp;
    let reach = grab * live;
    let yaw = q[14];
    q[14] = yaw * Quat::from_rotation_x(FRAC_PI_2 * down);
    let height = (0.62 + bob) * (1. - down) + 0.215 * down - 0.11 * fold;
    let hips = f.p + Vec3::Y * height + yaw * Vec3::Z * (0.09 + 0.08 * reach) * down;
    let roll = 0.09 * f.phase.cos() * live;
    q[0] = q[0].slerp(
        Quat::from_euler(EulerRot::YXZ, roll, -0.12 - 0.18 * live - 0.11 * reach, 0.),
        down,
    );
    q[1] = q[1].slerp(
        Quat::from_euler(EulerRot::YXZ, 0.55 * mirror * limp, -0.82 * live, 0.),
        down,
    );
    for (arm, leg, side) in [(2, 8, 1.), (5, 11, -1.)] {
        let phase = f.phase + if side < 0. { PI } else { 0. };
        let lift = (-phase.cos()).max(0.).powi(2);
        let bend = 1.45 * fold;
        let drag = 0.13 * live * (1. + phase.cos());
        q[leg] = q[leg].slerp(Quat::from_rotation_z(side * (0.21 + drag)), down)
            * Quat::from_rotation_x(-0.33 * bend);
        q[leg + 1] =
            q[leg + 1].slerp(Quat::from_rotation_x(drag), down) * Quat::from_rotation_x(bend);
        q[leg + 2] = q[leg + 2].slerp(Quat::from_rotation_x(0.42), down)
            * Quat::from_rotation_x(-0.67 * bend);

        // Alternate fixed palm contacts with a lifted recovery. Lunge at the ankles.
        let plant = vec3(
            side * 0.41,
            1.16 - phase.sin().asin() / 9.,
            0.13 - 0.14 * lift,
        );
        let strike = vec3(side * 0.21, 1.49, 0.01);
        let rest = vec3(side * (0.68 + 0.07 * mirror * side), 1.03, 0.13);
        let goal = plant.lerp(strike, reach).lerp(rest, limp);
        archery::solve(q, arm, goal, vec3(side, -0.8, -0.25), ramp(0.15, 0.64, t));
    }
    hips - q[14] * Vec3::Y * 0.62
}

#[test]
fn crawl_plants_alternate_hands_and_dies_prone() {
    let mut f = Fighter::new(0.);
    f.yaw = 0.;
    f.crawl = 1.;
    let mut q = [Quat::IDENTITY; 18];
    let palm = |root: Vec3, q: &[Quat; 18], i: usize, side: f32| {
        root + q[14]
            * (Vec3::Y * 0.62
                + q[0]
                    * (vec3(side * 0.328, 0.47, 0.)
                        + q[i]
                            * (vec3(side * 0.011, -0.2, 0.) + q[i + 1] * vec3(0., -0.265, 0.011))))
    };
    for (arm, side, start) in [(2, 1., 0.), (5, -1., PI)] {
        for frame in -15..=15 {
            let travel = frame as f32 * PI / 30.;
            f.phase = start + travel;
            f.p.z = travel / 9.;
            let root = undead_pose(&f, 0., &mut q);
            let hand = palm(root, &q, arm, side);
            assert!((hand.y - 0.085).abs() < 0.001);
            assert!((hand.z - 0.63).abs() < 0.001);
        }
    }
    f.swing = 0.45;
    let root = undead_pose(&f, 0., &mut q);
    assert!(palm(root, &q, 2, 1.).z - f.p.z > 0.94);
    f.fall = 1.;
    let landed = undead_pose(&f, 1., &mut q);
    let rest = q;
    f.fall = 2.;
    f.phase += PI;
    let end = undead_pose(&f, 2., &mut q);
    assert!(end.distance(landed) < 0.001);
    assert!(q.iter().zip(rest).all(|(a, b)| a.dot(b).abs() > 0.99999));
    assert!((q[14] * Vec3::Y).dot(Vec3::Z) > 0.999);
}

#[test]
fn undead_stance_and_landing() {
    let mut f = Fighter::new(0.);
    f.yaw = 0.;
    f.v = Vec3::Z;
    let mut q = [Quat::IDENTITY; 18];
    for variant in 0..4 {
        f.variant = variant;
        f.fall = 0.;
        for (leg, start) in [(8, -FRAC_PI_2), (11, FRAC_PI_2)] {
            for frame in 0..=60 {
                let travel = PI * frame as f32 / 60.;
                f.phase = start + travel;
                f.p.z = travel / 9.;
                let root = undead_pose(&f, 0., &mut q);
                let ankle = root + Vec3::from(art::BONES[leg].2)
                    - q[leg] * (Vec3::Y * 0.285 + q[leg + 1] * Vec3::Y * 0.205);
                assert!((ankle.y - 0.13).abs() < 0.001);
                assert!((ankle.z - FRAC_PI_2 / 9.).abs() < 0.001);
            }
        }
        f.fall = 1.;
        let landed = undead_pose(&f, 1., &mut q);
        let rest = q;
        f.fall = 2.;
        let end = undead_pose(&f, 2., &mut q);
        assert!(end.distance(landed) < 0.001);
        assert!(q.iter().zip(rest).all(|(a, b)| a.dot(b).abs() > 0.99999));
        let hips = end + q[14] * Vec3::Y * 0.62;
        assert!((hips.y - 0.215).abs() < 0.001);
    }
}

fn tend(q: &mut [Quat; 18], offsets: &[Vec3; 14], a: care::Action) {
    let t = a.progress;
    // The torso leads the hands into position and starts unwinding before release.
    let reach = if a.pull {
        ramp(0., 0.29, t) * (1. - ramp(0.70, 1., t))
    } else {
        ramp(0., 0.21, t) * (1. - ramp(0.77, 1., t))
    };
    let grip = if a.pull {
        ramp(0.04, 0.36, t) * (1. - ramp(0.86, 1., t))
    } else {
        ramp(0.03, 0.25, t) * (1. - ramp(0.81, 1., t))
    };
    let brace = ramp(0.19, 0.42, t) * (1. - ramp(0.66, 0.82, t));
    let limb = if a.pull {
        ramp(0., 0.29, t) * (1. - ramp(0.82, 1., t))
    } else {
        reach
    };
    let pull = if a.pull { ramp(0.45, 0.86, t) } else { 0. };
    let leg = a.joint >= 8;
    let arm = (2..8).contains(&a.joint);
    let left = a.left_side();
    let side = if left { 1. } else { -1. };
    let near = if left { 2 } else { 5 };
    let far = 7 - near;
    let bend = if leg { 0.88 } else { 0.11 };
    q[0] = q[0].slerp(
        Quat::from_euler(
            EulerRot::YXZ,
            -0.12 * side,
            bend + 0.10 * brace - 0.14 * pull,
            -0.07 * side,
        ),
        reach,
    );
    q[1] = q[1].slerp(
        Quat::from_euler(EulerRot::YXZ, 0.32 * side, 0.26 + 0.08 * brace, 0.),
        reach,
    );
    if leg {
        // Bring the injured shin up to the hands while the other boot stays planted.
        let hip = if left { 8 } else { 11 };
        for (j, angle) in [(hip, -1.55), (hip + 1, 1.09), (hip + 2, 0.38)] {
            q[j] = q[j].slerp(Quat::from_rotation_x(angle), limb);
        }
    } else if arm {
        // Fold the hurt arm across the chest before locating the wound.
        q[near] = q[near].slerp(
            Quat::from_euler(EulerRot::YXZ, -side * 1.06, -0.84, -side * 0.13),
            limb,
        );
        q[near + 1] = q[near + 1].slerp(Quat::from_rotation_x(-0.92), limb);
        q[near + 2] = q[near + 2].slerp(Quat::IDENTITY, limb);
    }

    // Resolve the wound after posing its limb, without using last frame's world transforms.
    let mut j = a.joint;
    let mut wound = a.at;
    let mut normal = a.normal.try_normalize().unwrap_or(Vec3::Z);
    // Keep the wrap plane attached to the limb through changes in orientation.
    let mut tangent = normal.any_orthonormal_vector();
    loop {
        wound = offsets[j] + q[j] * wound;
        normal = q[j] * normal;
        tangent = q[j] * tangent;
        j = match j {
            0 | 8 | 11 => break,
            1 | 2 | 5 => 0,
            _ => j - 1,
        };
    }
    let across = normal.cross(tangent);
    let goal = if a.pull {
        wound + normal * (0.085 + 0.26 * pull)
    } else {
        let wrap = ramp(0.24, 0.64, t);
        let (sin, cos) = (wrap * TAU).sin_cos();
        let press = ramp(0.61, 0.71, t);
        wound
            + normal * (0.084 - 0.042 * press)
            + (tangent * sin + across * cos) * (0.082 * (1. - press))
    };
    let hand = if a.use_left_hand() { 2 } else { 5 };
    let sign = if hand == 2 { 1. } else { -1. };
    archery::solve(q, hand, goal, vec3(sign, -1., 0.15), grip);
    if !arm {
        let support = wound + normal * 0.04 + vec3(-side * 0.18, -0.09, 0.);
        archery::solve(q, far, support, vec3(-side, -1., 0.), reach);
    }
}

impl care::Action {
    fn left_side(self) -> bool {
        match self.joint {
            0 | 1 => self.at.x > 0.,
            2..=4 | 8..=10 => true,
            _ => false,
        }
    }
    fn use_left_hand(self) -> bool {
        self.left_side() != (2..8).contains(&self.joint)
    }
}
