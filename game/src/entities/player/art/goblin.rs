use bevy::prelude::*;
use std::f32::consts::TAU;
pub(super) const PARTS: [&str; 9] = [
    "body", "head", "hood", "armL", "armR", "legL", "legR", "skull", "staff",
];

fn joint(p: Vec3, q: Quat) -> Transform {
    Transform::from_translation(p - q * p).with_rotation(q)
}

pub(super) fn pose(t: f32, walk: Option<f32>) -> [Transform; 9] {
    let a = walk.unwrap_or(t / 3.2) * TAU;
    let bob = if walk.is_some() {
        0.012 * (2. * a).sin()
    } else {
        0.006 * a.sin()
    };
    let mut pose = [Transform::IDENTITY; 9];
    pose[0].translation.y = bob;
    pose[1] = joint(
        vec3(0., 0.93, 0.),
        Quat::from_rotation_y(if walk.is_some() { 0.05 } else { 0.12 } * a.sin()),
    );
    pose[1].translation.y += bob;
    pose[2] = pose[1];
    let swing = if walk.is_some() {
        0.35 * a.sin()
    } else {
        0.04 * a.sin()
    };
    pose[3] = joint(
        vec3(0.23, 0.90, 0.),
        Quat::from_rotation_z(-1.15) * Quat::from_rotation_x(-swing),
    );
    pose[4] = joint(
        vec3(-0.24, 0.90, 0.),
        Quat::from_rotation_z(1.15) * Quat::from_rotation_x(swing),
    );
    pose[3].translation.y += bob;
    pose[4].translation.y += bob;
    if walk.is_some() {
        pose[5] = joint(vec3(0.11, 0.50, 0.), Quat::from_rotation_x(-0.38 * a.cos()));
        pose[6] = joint(vec3(-0.11, 0.50, 0.), Quat::from_rotation_x(0.38 * a.cos()));
    }
    pose[7] = pose[0];
    pose[8] = pose[4];
    pose
}

pub(super) fn strike(u: f32) -> [Transform; 9] {
    let mut pose = pose(u * 3.2, None);
    let ease = |a: f32, b: f32| {
        let x = ((u - a) / (b - a)).clamp(0., 1.);
        x * x * (3. - 2. * x)
    };
    let wind = ease(0., 0.29) * (1. - ease(0.29, 0.56));
    let hit = ease(0.29, 0.56) * (1. - ease(0.64, 1.));
    let follow = ease(0.55, 0.72) * (1. - ease(0.72, 1.));
    pose[0].rotation *= Quat::from_rotation_y(-0.22 * wind + 0.18 * hit + 0.34 * follow)
        * Quat::from_rotation_x(0.12 * hit - 0.06 * wind);
    pose[7] = pose[0];
    pose[3] = joint(
        vec3(0.23, 0.90, 0.),
        Quat::from_rotation_z(-0.55 - 0.35 * wind)
            * Quat::from_rotation_x(-1.05 * wind - 1.18 * hit)
            * Quat::from_rotation_y(0.42 * follow),
    );
    pose[4] = joint(
        vec3(-0.24, 0.90, 0.),
        Quat::from_rotation_z(0.42 + 0.18 * wind)
            * Quat::from_rotation_x(-0.28 - 0.55 * wind - 1.22 * hit)
            * Quat::from_rotation_y(-0.12 * wind + 0.22 * hit + 0.92 * follow),
    );
    pose[8] = pose[4];
    pose
}

#[test]
fn goblin_walk_wraps_and_alternates_legs() {
    let a = pose(0., Some(0.));
    let b = pose(0., Some(0.5));
    let c = pose(0., Some(1.));
    assert!((a[5].rotation.x + b[5].rotation.x).abs() < 1e-5);
    assert!((a[5].rotation.x - c[5].rotation.x).abs() < 1e-5);
    assert!((a[5].rotation.x + a[6].rotation.x).abs() < 1e-5);
}

#[test]
fn goblin_staff_strike_thrusts_then_returns() {
    let ready = strike(0.);
    let hit = strike(0.56);
    let done = strike(1.);
    assert_eq!(hit[8], hit[4]);
    assert!(hit[4].rotation.angle_between(ready[4].rotation) > 0.4);
    assert!(done[4].rotation.angle_between(ready[4].rotation) < 0.001);
    for parts in [ready, hit, done] {
        for (child, parent) in [(2, 1), (7, 0), (8, 4)] {
            assert_eq!(parts[child], parts[parent]);
        }
    }
}

#[test]
fn goblin_profile_keeps_attachments_and_closes_both_loops() {
    for walking in [false, true] {
        let sample = |u: f32| pose(u * 3.2, walking.then_some(u));
        let first = sample(0.);
        for frame in 0..=48 {
            let parts = sample(frame as f32 / 48.);
            for (child, parent) in [(2, 1), (7, 0), (8, 4)] {
                assert_eq!(
                    parts[child], parts[parent],
                    "{} drifted at {frame}",
                    PARTS[child]
                );
            }
            for (i, part) in parts.iter().enumerate() {
                let m = part.compute_matrix();
                assert!(m.is_finite());
                if frame == 48 {
                    assert!(
                        m.abs_diff_eq(first[i].compute_matrix(), 1e-5),
                        "{} loop",
                        PARTS[i]
                    );
                }
            }
        }
    }
}
