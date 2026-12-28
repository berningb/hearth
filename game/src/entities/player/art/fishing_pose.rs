use super::*;

// Sculta mesh origin at the right palm. Exported tip lies on local +Y.
pub(super) const COUNT: usize = 13;

pub(super) fn parent(name: &str) -> usize {
    match name.split('_').next().unwrap_or("") {
        "tip" => 12,
        "lash" => 6,
        "wrap" if name.starts_with("wrap_23847b") => 8,
        part => part
            .strip_prefix("flex")
            .and_then(|n| n.parse::<usize>().ok())
            .filter(|&i| i < 10)
            .map_or(0, |i| i + 3),
    }
}

const TIP: f32 = 1.8775;
fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
pub(super) fn sample(
    pose: &mut [Transform; 6],
    target: Vec3,
    t: f32,
    reel: bool,
    lean: f32,
    carrying: bool,
    right: Vec3,
    guard: f32,
) -> [Transform; COUNT] {
    let wind = ease(t / 0.24) - ease((t - 0.24) / 0.22);
    let snap = ease((t - 0.24) / 0.22) - ease((t - 0.46) / 0.34);
    let tug = if reel { 0.5 + 0.5 * (t * 9.).sin() } else { 0. };
    let pitch = if carrying {
        0.48
    } else {
        1.08 - 1.72 * wind + 0.43 * snap - 0.48 * tug + 0.026 * (t * 3.).sin()
    };
    pose[0].rotation = Quat::from_rotation_x(0.08 + 0.16 * snap - 0.13 * (wind + tug));
    pose[1].rotation = Quat::from_rotation_x(0.19 - 0.23 * wind);
    let swing = 1.17 + 0.38 * guard + 1.29 * wind + 0.35 * snap + 0.29 * tug;
    // Open the casting elbow on the backswing so the grip clears the hat brim.
    let backswing = if carrying { 0. } else { wind };
    pose[3].rotation =
        Quat::from_rotation_y(0.33 - 0.94 * backswing) * Quat::from_rotation_x(-swing);
    let palm = pose[3].transform_point(Vec3::NEG_Y * 0.465);
    let rest = Quat::from_rotation_z(if carrying {
        0.21 + guard * 1.12
    } else {
        0.22 * backswing
    }) * Quat::from_rotation_x(pitch);
    // Hands steer the grip. The taut line draws the flexible tip back toward the fish.
    let pressure = lean.abs();
    let neutral = rest * Vec3::Y;
    let shaft =
        (neutral * (1. - 0.72 * pressure) + right * lean * 1.08 + Vec3::Y * (0.48 * pressure))
            .normalize_or(neutral);
    let rod = Transform::from_translation(palm)
        .with_rotation(Quat::from_rotation_arc(neutral, shaft) * rest);
    let mut frames = [rod; COUNT];
    let line_dir = (target + Vec3::Y * 0.25 - palm - shaft * TIP).normalize_or(shaft);
    // Close to shore the line can point straight down the shaft. Keep the
    // bow above the water instead of flipping its plane as the fish crosses.
    let bank = ease((-shaft.dot(line_dir) - 0.76) / 0.21);
    let axis = shaft
        .cross(line_dir + Vec3::Y * (bank * 0.86))
        .normalize_or_zero();
    let load = (pressure + if reel { 0.28 } else { 0. }).min(1.);
    let flex = shaft.angle_between(line_dir).min(1.55) * load;
    let mut joint = rod.transform_point(Vec3::Y * 0.165);
    for (i, frame) in frames[3..].iter_mut().enumerate() {
        let u = (i as f32 + 0.5) / 10.;
        let bend = flex * u.powf(2.05);
        let rotation = Quat::from_scaled_axis(axis * bend) * rod.rotation;
        let direction = rotation * Vec3::Y;
        *frame = Transform::from_translation(joint - direction * (0.165 + i as f32 * 0.169))
            .with_rotation(rotation);
        joint += direction * 0.169;
    }
    let tip = frames[12].transform_point(Vec3::Y * TIP);
    let crank = if reel {
        vec3(0., (t * 14.).cos(), (t * 14.).sin()) * 0.065
    } else {
        Vec3::ZERO
    };
    let left = rod.transform_point(vec3(0.11, 0.18, 0.09)) + crank - pose[2].translation;
    pose[2].rotation = Quat::from_rotation_arc(Vec3::NEG_Y, left.normalize_or_zero());
    let flight = ((t - 0.39) / 0.41).clamp(0., 1.);
    let water = target + Vec3::Y * (0.25 + 0.027 * (t * 6.).sin() - 0.08 * tug);
    let float =
        (tip - Vec3::Y * 0.32).lerp(water, flight) + Vec3::Y * (3.5 * flight * (1. - flight));
    let cord = float - tip;
    let line = Transform::from_translation((tip + float) / 2.)
        .with_rotation(Quat::from_rotation_arc(
            Vec3::Y,
            cord.normalize_or(Vec3::NEG_Y),
        ))
        .with_scale(vec3(1., cord.length(), 1.));
    frames[1] = line;
    frames[2] = Transform::from_translation(float);
    frames
}

#[test]
fn casting_line_stays_attached_to_palm_tip_and_float() {
    for frame in 0..180 {
        let mut pose = walk_pose(0., 0., 0.);
        let frames = sample(
            &mut pose,
            vec3(0., -0.25, 5.),
            frame as f32 / 60.,
            frame > 120,
            0.,
            false,
            Vec3::X,
            0.,
        );
        let [rod, line, float, ..] = frames;
        assert!(
            rod.translation
                .distance(pose[3].transform_point(Vec3::NEG_Y * 0.465))
                < 0.001
        );
        assert!(
            line.transform_point(Vec3::NEG_Y * 0.5)
                .distance(frames[12].transform_point(Vec3::Y * TIP))
                < 0.001
        );
        assert!(
            line.transform_point(Vec3::Y * 0.5)
                .distance(float.translation)
                < 0.001
        );
        if (12..=17).contains(&frame) {
            assert!(rod.translation.x < -0.43);
            assert!(rod.transform_point(Vec3::Y * 0.4).x < -0.48);
        }
        if frame >= 48 {
            assert!((float.translation.z - 5.).abs() < 0.001);
        }
    }
}

#[test]
fn grip_follows_mouse_and_tip_flexes_back_toward_line() {
    for right in [Vec3::X, Vec3::NEG_X, Vec3::Z] {
        for lean in [-1., 1.] {
            let mut pose = walk_pose(0., 0., 0.);
            let f = sample(&mut pose, Vec3::Z * 4., 2., true, lean, false, right, 0.);
            let tip = f[12].transform_point(Vec3::Y * TIP);
            let grip = f[0].rotation * Vec3::Y;
            let end = f[12].rotation * Vec3::Y;
            let line = (f[2].translation - tip).normalize();
            assert!(grip.dot(right) * lean > 0.45);
            assert!(end.dot(line) > grip.dot(line));
            assert!((tip - f[0].translation).dot(right) * lean > 0.35);
            assert!(tip.distance(f[1].transform_point(Vec3::NEG_Y * 0.5)) < 0.001);
            for i in 3..12 {
                let joint = Vec3::Y * (0.165 + (i - 2) as f32 * 0.169);
                assert!(
                    f[i].transform_point(joint)
                        .distance(f[i + 1].transform_point(joint))
                        < 0.001
                );
            }
        }
    }
}

// Launch at the last swimmer position, turn to camera, then cradle the catch.
pub(super) fn present(pose: &mut [Transform; 6], from: Vec3, age: f32, scale: f32) -> Transform {
    let u = (age / 0.62).clamp(0., 1.);
    let lift = ease(age / 0.52);
    let bob = 0.025 * (age * 6.).sin() - 0.055 * (1. - ease((age - 0.62) / 0.22));
    // Small fish sit between close palms. Wide bodies need support below
    // the belly and a lower hold so the angler can see over the catch.
    let bulk = ease((scale - 1.1) / 1.65);
    let span = (0.118 * scale).clamp(0.058, 0.26);
    let mut center = Vec3::ZERO;
    for (i, side) in [(2, 1.), (3, -1.)] {
        let arm = &mut pose[i];
        let palm = vec3(side * span, 1.16 + bob - 0.265 * bulk, 0.435);
        let reach = Quat::from_rotation_arc(Vec3::NEG_Y, (palm - arm.translation).normalize());
        arm.rotation = arm.rotation.slerp(reach, lift);
        center += arm.transform_point(Vec3::NEG_Y * 0.485) * 0.5;
    }
    center.y += (scale * 0.053).clamp(0.028, 0.16);
    let at = from.lerp(center, u) + Vec3::Y * (4.25 * u * (1. - u));
    let kick = (age * 23.).sin() * (0.29 - 0.21 * u);
    Transform::from_translation(at)
        .with_rotation(
            Quat::from_rotation_z(1.1 * (1. - u) + kick)
                * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 + kick),
        )
        .with_scale(Vec3::splat(scale))
}

#[test]
fn catch_arcs_from_water_into_both_hands() {
    let from = vec3(0., -0.36, 1.2);
    let sample = |age| present(&mut walk_pose(0., 0., 0.), from, age, 1.1).translation;
    assert_eq!(sample(0.), from);
    assert!(sample(0.36).y > sample(0.7).y + 0.25);
    let mut pose = walk_pose(0., 0., 0.);
    let at = present(&mut pose, from, 1., 1.1).translation;
    for arm in &pose[2..4] {
        assert!(arm.transform_point(Vec3::NEG_Y * 0.485).distance(at) < 0.18);
    }
}

#[test]
fn heavier_catch_widens_grip_and_sits_below_face() {
    let hold = |scale| {
        let mut pose = walk_pose(0., 0., 0.);
        let fish = present(&mut pose, Vec3::ZERO, 1., scale);
        let palms = [2, 3].map(|i| pose[i].transform_point(Vec3::NEG_Y * 0.485));
        (palms[0].distance(palms[1]), fish.translation.y)
    };
    let (small, high) = hold(0.65);
    let (large, low) = hold(2.85);
    assert!(large > small * 2. && low < high);
}

pub(super) const RELEASE_IMPACT: f32 = 0.85;
const LET_GO: f32 = 0.30;

// The fish stays in the hands through the windup. Once the arms reach
// extension, it travels independently while the arms settle.
pub(super) fn release(
    pose: &mut [Transform; 6],
    target: Vec3,
    seconds: f32,
    age: f32,
    scale: f32,
) -> Option<Transform> {
    let idle = *pose;
    let held = present(pose, Vec3::ZERO, age, scale);
    let forward = target.with_y(0.).normalize_or(Vec3::Z);
    let right = Vec3::Y.cross(forward);
    let windup = ease(seconds / 0.14);
    let throw = ease((seconds - 0.14) / (LET_GO - 0.14));
    let recover = ease((seconds - LET_GO) / 0.42);
    let span = (scale * 0.11).clamp(0.075, 0.23);
    let palm_offset = Vec3::Y * (scale * 0.053).clamp(0.028, 0.16);

    let mut fish = Vec3::ZERO;
    let mut launch = Vec3::ZERO;
    for (i, side) in [(2, 1.), (3, -1.)] {
        let arm = &mut pose[i];
        let spread = right * (span * side);
        let down = forward * 0.25 + spread + Vec3::Y * 0.89;
        let out = forward * 0.70 + spread + Vec3::Y * 1.35;
        let aim = |p: Vec3| Quat::from_rotation_arc(Vec3::NEG_Y, (p - arm.translation).normalize());
        let extend = aim(out);
        launch += (arm.translation + extend * Vec3::NEG_Y * 0.485) * 0.5;
        arm.rotation = arm.rotation.slerp(aim(down), windup).slerp(extend, throw);
        fish += arm.transform_point(Vec3::NEG_Y * 0.485) * 0.5;
        arm.rotation = arm.rotation.slerp(idle[i].rotation, recover);
    }

    pose[0].rotation *= Quat::from_rotation_x((-0.07 * windup + 0.23 * throw) * (1. - recover));
    if seconds >= RELEASE_IMPACT {
        return None;
    }

    let u = ((seconds - LET_GO) / (RELEASE_IMPACT - LET_GO)).clamp(0., 1.);
    let at = if seconds < LET_GO {
        fish + palm_offset
    } else {
        (launch + palm_offset).lerp(target, u) + Vec3::Y * (2.8 * u * (1. - u))
    };
    let yaw = forward.x.atan2(forward.z);
    let swim = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.84 * u - 0.15);
    Some(
        Transform::from_translation(at)
            .with_rotation(held.rotation.slerp(swim, ease(u * 1.75)))
            .with_scale(held.scale),
    )
}

#[test]
fn released_catch_leaves_palms_continuously_and_hits_water() {
    let target = vec3(0.5, -0.2, 3.5);
    let sample = |seconds| release(&mut walk_pose(0., 0., 0.), target, seconds, 1.5, 2.8);
    let held = present(&mut walk_pose(0., 0., 0.), Vec3::ZERO, 1.5, 2.8);
    assert!(sample(0.).unwrap().translation.distance(held.translation) < 0.001);
    let before = sample(LET_GO - 0.0001).unwrap().translation;
    let launch = sample(LET_GO).unwrap().translation;
    assert!(before.distance(launch) < 0.001);
    assert!(sample(LET_GO + 0.15).unwrap().translation.y > launch.y);
    assert!(
        sample(RELEASE_IMPACT - 0.001)
            .unwrap()
            .translation
            .distance(target)
            < 0.014
    );
    assert!(sample(RELEASE_IMPACT).is_none());
}
