use bevy::prelude::*;
use std::f32::consts::TAU;
pub(super) const PARTS: [&str; 7] = ["body", "head", "tail", "fl", "fr", "bl", "br"];

fn swing(phase: f32, leg: usize) -> f32 {
    let contact = [0.25, 0.75, 0., 0.5][leg];
    -0.38 * ((phase - contact) * TAU).cos()
}

pub(super) fn pose(t: f32, walk: Option<f32>) -> [Transform; 7] {
    let a = walk.unwrap_or(t / 3.2) * TAU;
    let joint = |p: Vec3, q: Quat| Transform::from_translation(p - q * p).with_rotation(q);
    let mut pose = [Transform::IDENTITY; 7];
    let bob = if walk.is_some() {
        0.009 * (2. * a).sin()
    } else {
        0.005 * a.sin()
    };
    pose[0].translation.y = bob;
    pose[1] = joint(
        vec3(0., 0.43, 0.2),
        Quat::from_rotation_y(if walk.is_some() { 0.04 } else { 0.18 } * a.sin())
            * Quat::from_rotation_x(0.045 * (2. * a).sin()),
    );
    pose[1].translation.y += bob;
    pose[2] = joint(
        vec3(0., 0.32, -0.229),
        Quat::from_rotation_z(0.22 * a.sin()) * Quat::from_rotation_x(0.08 * a.cos()),
    );
    if let Some(u) = walk {
        for i in 0..4 {
            let pivot = vec3(0., 0.275, if i < 2 { 0.158 } else { -0.187 });
            pose[i + 3] = joint(pivot, Quat::from_rotation_x(swing(u, i)));
        }
    }
    pose
}
#[test]
fn cat_walk_wraps_and_alternates_paws() {
    for (i, leg) in [2, 0, 3, 1].into_iter().enumerate() {
        let u = i as f32 / 4.;
        assert!((swing(u, leg) + 0.38).abs() < 1e-5);
        assert!((swing(u, leg) + swing(u, leg ^ 1)).abs() < 1e-5);
        assert!((swing(u, leg) - swing(u + 1., leg)).abs() < 1e-5);
    }
}
