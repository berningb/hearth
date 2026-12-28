use super::*;
use serde_json::{Value, json};
pub(crate) fn clips() -> Value {
    let mut out = json!({});
    for (action, period) in [
        ("Standing", 3.),
        ("Walk", 1.),
        ("Run", 0.56),
        ("Crouch", 1.4),
        ("Jump", 0.8),
        ("Swim", 1.4),
        ("Sleep", 3.),
        ("Guard", 1.4),
        ("Sword strike", 0.8),
        ("Punch", 0.6),
        ("Vault", 1.),
    ] {
        let frames: Vec<_> = (0..=48)
            .map(|i| {
                let u = i as f32 / 48.;
                let t = u * period;
                let h = if action == "Jump" {
                    3. * u * (1. - u)
                } else {
                    0.
                };
                let mut p = match action {
                    "Walk" | "Run" => ground_pose(t, u, 1., (action == "Run") as u8 as f32),
                    "Sleep" => sleeping_pose(t),
                    "Crouch" | "Jump" => movement_pose(
                        t,
                        u,
                        0.,
                        0.,
                        (action == "Crouch") as u8 as f32,
                        h,
                        4. - 8. * u,
                        0.,
                        1.,
                    ),
                    _ => walk_pose(t, 0., 0.),
                };
                match action {
                    "Swim" => swim_pose(&mut p, u * std::f32::consts::TAU, 1., 1.),
                    "Guard" => {
                        guard_pose(&mut p, (u * std::f32::consts::PI).sin(), Quat::IDENTITY);
                    }
                    "Sword strike" | "Punch" => {
                        attack_pose(
                            &mut p,
                            if action == "Sword strike" {
                                crate::inventory::SWORD
                            } else {
                                0
                            },
                            1. - u,
                            0.,
                            0.,
                        );
                    }
                    "Vault" => vault_pose(&mut p, u, vec3(0., 0.9, 0.)),
                    _ => {}
                }
                let mut j = json!({});
                for ((k, v), tr) in JOINTS.into_iter().zip(p) {
                    j[k] = json!(
                        (Mat4::from_translation(Vec3::Y * h)
                            * tr.compute_matrix()
                            * Mat4::from_translation(-v))
                        .to_cols_array()
                    );
                }
                j
            })
            .collect();
        out["villager"][action] = json!({"period":period,"frames":frames});
    }
    for (action, period) in [("Standing", 2.8), ("Hop", 0.56), ("Swim", 1.1424)] {
        let frames: Vec<_> = (0..=48)
            .map(|i| {
                let u = i as f32 / 48.;
                let h = if action == "Hop" {
                    1.1 * u * (1. - u)
                } else {
                    0.
                };
                let mut j = json!({});
                for ((k, v), tr) in PIVOTS.into_iter().zip(hare_pose(
                    u * period,
                    if action == "Hop" { u } else { 0. },
                    action == "Swim",
                )) {
                    j[k] = json!(
                        (Mat4::from_translation(Vec3::Y * h)
                            * tr.compute_matrix()
                            * Mat4::from_translation(-v))
                        .to_cols_array()
                    );
                }
                j
            })
            .collect();
        out["hare"][action] = json!({"period":period,"frames":frames});
    }
    for (action, period) in [("Standing", 3.2f32), ("Walk", 0.425)] {
        let frames: Vec<_> = (0..=48)
            .map(|i| {
                let u = i as f32 / 48.;
                let mut j = json!({});
                for (key, tr) in cat::PARTS
                    .into_iter()
                    .zip(cat::pose(u * period, (action == "Walk").then_some(u)))
                {
                    j[key] = json!(tr.compute_matrix().to_cols_array());
                }
                j
            })
            .collect();
        out["cat"][action] = json!({"period":period,"frames":frames});
    }
    for (action, period) in [("Standing", 3.2f32), ("Walk", 0.72), ("Attack", 0.8)] {
        let frames: Vec<_> = (0..=48)
            .map(|i| {
                let u = i as f32 / 48.;
                let mut j = json!({});
                let pose = if action == "Attack" {
                    goblin::strike(u)
                } else {
                    goblin::pose(u * period, (action == "Walk").then_some(u))
                };
                for (key, tr) in goblin::PARTS.into_iter().zip(pose) {
                    j[key] = json!(tr.compute_matrix().to_cols_array());
                }
                j
            })
            .collect();
        out["goblin"][action] = json!({"period":period,"frames":frames});
    }
    out
}
