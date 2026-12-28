use bevy::prelude::*;

// Arena and town share phase, support, recovery and joint angles.
pub fn cycles(travel: f32, speed: f32) -> f32 {
    travel * (4.1 / speed.max(4.1)) / (1.14 + speed * 0.24)
}
pub fn bounce(phase: f32, weight: f32, run: f32) -> (f32, f32) {
    let lift = (0.5 - 0.5 * (2. * phase).cos()) * weight;
    (lift, -0.022 - 0.026 * weight + lift * (0.046 + 0.065 * run))
}
pub fn arm(s: f32, stride: f32, weight: f32, run: f32, lean: f32, breath: f32) -> [f32; 3] {
    [
        -s * stride * (0.5 + 0.26 * run) - lean + 0.095 + 0.018 * breath,
        -0.19 - 0.85 * run - 0.17 * weight,
        0.105 + 0.016 * breath + 0.09 * run,
    ]
}
pub fn leg(
    q: f32,
    weight: f32,
    run: f32,
    bob: f32,
    aimed: f32,
    local: Vec3,
    side: f32,
    injury: f32,
    upper: f32,
    lower: f32,
) -> [Quat; 3] {
    let reach = (0.215 + 0.085 * run) * weight;

    let step = 1. - 0.56 * injury;
    // Widen before stepping sideways. The returning boot never crosses its hip.
    let dx = aimed * weight * 0.084 * (side * local.x.abs() - step * q.sin() * local.x);
    let forward = 1. + aimed * (local.z - 1.);
    let dz =
        -q.sin() * step * (reach * (1. - aimed) + aimed * weight * local.z * (0.178 + 0.042 * run));
    let recovery = (-q.cos()).max(0.).powi(2) * weight;
    let raise = recovery * (0.115 + 0.135 * run) * (1. - 0.62 * injury);
    let dy = upper + lower + bob - raise;
    let roll = Quat::from_rotation_z(dx.atan2(dy));
    let knee = ((dx * dx + dy * dy + dz * dz - upper * upper - lower * lower)
        / (2. * upper * lower))
        .clamp(-1., 1.)
        .acos();
    let hip = (-dz).atan2(dy.hypot(dx)) - (lower * knee.sin()).atan2(upper + lower * knee.cos());
    let toe = -raise * q.sin() * 1.75 * forward + 0.13 * injury * recovery;
    [
        roll * Quat::from_rotation_x(hip),
        Quat::from_rotation_x(knee),
        Quat::from_rotation_x(-hip - knee) * roll.inverse() * Quat::from_rotation_x(toe),
    ]
}
