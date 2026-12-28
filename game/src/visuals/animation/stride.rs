use super::*;
use crate::pose::{gait, ramp};
use bevy::render::mesh::MeshAabb;

// All child frames keep the original limb origin at rest. Switching to
// swimming, archery or sleeping only requires clearing the hinge rotations.
pub(super) struct Limbs {
    pub ids: [Entity; 6], // elbows, knees, ankles
    small: bool,
}
impl Limbs {
    pub fn spawn(c: &mut Commands, joints: [Entity; 6], small: bool) -> Self {
        let mut ids = [Entity::PLACEHOLDER; 6];
        for i in 0..6 {
            let parent = if i < 4 { joints[i + 2] } else { ids[i - 2] };
            ids[i] = c
                .spawn((ChildOf(parent), Visibility::Inherited, Transform::IDENTITY))
                .id();
        }
        Self { ids, small }
    }
    pub fn parent(
        &self,
        joints: [Entity; 6],
        j: usize,
        piece: &Piece,
        meshes: &Assets<Mesh>,
    ) -> Entity {
        if j < 2 {
            return joints[j];
        }
        let Some(bounds) = meshes.get(&piece.m).and_then(|m| m.compute_aabb()) else {
            return joints[j];
        };
        let y = piece.t.transform_point(bounds.center.into()).y;
        let scale = if self.small { 0.76 } else { 1. };
        let h = y / scale;
        if j < 4 {
            if h < 0.90 || piece.name.split('_').nth(1) == Some("staff") {
                return self.ids[j - 2];
            }
        } else if h < 0.14 {
            return self.ids[j];
        } else if h < 0.35 {
            return self.ids[j - 2];
        }
        joints[j]
    }
    pub fn part(&self, parent: Entity, primary: usize) -> usize {
        self.ids
            .iter()
            .position(|&id| id == parent)
            .map_or(primary, |i| town_health::HINGE + i)
    }
    fn pivot(&self, j: usize) -> Vec3 {
        if !self.small {
            return JOINTS[j].1;
        }
        let side = if j % 2 == 0 { 1. } else { -1. };
        match j {
            0 => vec3(0., 0.48, 0.),
            1 => vec3(0., 0.93, 0.),
            2 | 3 => vec3(side * 0.24, 0.86, 0.),
            _ => vec3(side * 0.11, 0.48, 0.),
        }
    }
    pub fn pose(
        &self,
        base: &mut [Transform; 6],
        phase: f32,
        speed: f32,
        local: Vec3,
        time: f32,
        blend: f32,
        arms: [f32; 2],
    ) -> [Transform; 6] {
        let mut hinges = [Transform::IDENTITY; 6];
        if blend <= 0. {
            return hinges;
        }
        let weight = ramp(0.01, 1.6, speed);
        let run = ramp(1.9, 4., speed);
        let stride = phase.sin() * weight;
        let breath = (time * 2.75).sin();
        let aimed = ramp(0.12, 0.95, local.x.abs());
        let (lift, bounce) = gait::bounce(phase, weight, run);
        let bob = bounce + aimed * (-0.022 - 0.012 * weight - 0.020 * lift - bounce);
        let lean = 0.04 * weight + 0.16 * run;
        let twist = -0.13 * stride;
        let torso = Quat::from_euler(EulerRot::YXZ, twist, lean + 0.012 * breath, -0.043 * stride);
        let scale = if self.small { 0.76 } else { 1. };
        let hip = self.pivot(0) + Vec3::Y * bob * scale;
        let apply = |base: &mut Transform, j: usize, at: Vec3, rot: Quat, w: f32| {
            let pos = at + rot * (JOINTS[j].1 - self.pivot(j));
            base.translation = base.translation.lerp(pos, w);
            base.rotation = base.rotation.slerp(rot, w);
        };
        apply(&mut base[0], 0, hip, torso, blend);
        apply(
            &mut base[1],
            1,
            hip + torso * (self.pivot(1) - self.pivot(0)),
            torso
                * Quat::from_euler(
                    EulerRot::YXZ,
                    -twist * 0.78,
                    -lean * 0.72 + 0.025 * breath,
                    0.032 * stride,
                ),
            blend,
        );
        for (i, s) in [1., -1.].into_iter().enumerate() {
            let a = 2 + i;
            let l = 4 + i;
            let [shoulder, elbow, spread] = gait::arm(s, stride, weight, run, lean, breath);
            let rot = torso * Quat::from_euler(EulerRot::YXZ, 0., shoulder, s * spread);
            apply(
                &mut base[a],
                a,
                hip + torso * (self.pivot(a) - self.pivot(0)),
                rot,
                blend,
            );
            let elbow_at = if self.small { 0.68 } else { 0.89 };
            hinges[i] = hinge(
                elbow_at - JOINTS[a].1.y,
                Quat::from_rotation_x(elbow * blend * arms[i]),
            );
            let q = phase + i as f32 * std::f32::consts::PI;
            let knee_at = if self.small { 0.24 } else { 0.31 };
            let ankle_at = if self.small { 0.085 } else { 0.105 };
            let upper = self.pivot(l).y - knee_at;
            let lower = knee_at - ankle_at;
            let [thigh, knee, ankle] = gait::leg(
                q,
                weight,
                run,
                bob,
                aimed,
                local,
                s,
                0.,
                upper / scale,
                lower / scale,
            );
            apply(
                &mut base[l],
                l,
                self.pivot(l) + Vec3::Y * bob * scale,
                thigh,
                blend,
            );
            hinges[2 + i] = hinge(knee_at - JOINTS[l].1.y, Quat::IDENTITY.slerp(knee, blend));
            hinges[4 + i] = hinge(ankle_at - JOINTS[l].1.y, Quat::IDENTITY.slerp(ankle, blend));
        }
        hinges
    }
}
// Set the hips down first, brace on alternating hands, then drag both legs.
// The same transforms drive the visible meshes, hit bones and lodged arrows.
pub(super) fn crawl(
    pose: &mut [Transform; 6], hinges: &mut [Transform; 6],
    blend: f32, distance: f32, swing: f32, swim: f32,
) {
    let weight = blend * (1. - swim);
    let phase = distance * 1.8 * std::f32::consts::TAU;
    let pull = phase.sin();
    let bite = (swing * std::f32::consts::PI).sin().max(0.);
    let hip = vec3(0.035 * pull, 0.205 + 0.014 * pull.abs(), -0.17 + 0.14 * bite);
    let chest = Quat::from_euler(EulerRot::YXZ, 0.10 * pull, 1.18 + 0.12 * bite, -0.07 * pull);
    let mut target = JOINTS.map(|(_, p)| Transform::from_translation(hip + chest * (p - JOINTS[0].1)));
    target[0].rotation = chest;
    target[1].rotation = Quat::from_euler(EulerRot::XYZ, 0.23 + 0.26 * bite, -0.08 * pull, 0.08);
    for (i, side) in [1., -1.].into_iter().enumerate() {
        let lift = (side * phase.cos()).max(0.);
        // Two-link arm in the sagittal plane. Plant the palm on the pull
        // and lift it on recovery. The elbow bends toward the trailing leg.
        let shoulder = target[2+i].translation;
        let down = shoulder.y - 0.045 - 0.095 * lift;
        let forward = 0.075 + 0.17 * side * pull;
        let bend = ((down*down + forward*forward - 0.20*0.20 - 0.28*0.28)
            / (2. * 0.20 * 0.28)).clamp(-1., 1.).acos();
        let upper = (0.28 * bend.sin()).atan2(0.20 + 0.28 * bend.cos()) - forward.atan2(down);
        target[2+i].rotation = Quat::from_rotation_x(upper);
        target[4+i].translation = hip + Vec3::X * (0.133 * side);
        target[4+i].rotation = Quat::from_rotation_y(-0.14 * side)
            * Quat::from_rotation_x(1.36 + 0.035 * side * pull);
        for (j, pin, angle) in [(i, -0.20, -bend), (2+i, -0.31, 0.22), (4+i, -0.515, -0.48)] {
            let rot = hinges[j].rotation.slerp(Quat::from_rotation_x(angle), weight);
            hinges[j] = hinge(pin, rot);
        }
    }
    for (joint, goal) in pose.iter_mut().zip(target) {
        joint.translation = joint.translation.lerp(goal.translation, weight);
        joint.rotation = joint.rotation.slerp(goal.rotation, weight);
    }
}

fn hinge(y: f32, rot: Quat) -> Transform {
    let pin = Vec3::Y * y;
    Transform::from_translation(pin - rot * pin).with_rotation(rot)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn articulated_contact_recovery_and_reset() {
        for small in [false, true] {
            let rig = Limbs {
                ids: [Entity::PLACEHOLDER; 6],
                small,
            };
            for speed in [1.15, 2.85, 5.1] {
                for n in 0..120 {
                    let phase = std::f32::consts::TAU * n as f32 / 120.;
                    let mut base = walk_pose(0., 0., 0.);
                    let h = rig.pose(&mut base, phase, speed, Vec3::Z, 0., 1., [1.; 2]);
                    for i in 0..2 {
                        let leg = base[4 + i] * h[2 + i] * h[4 + i];
                        let sole = leg.transform_point(-Vec3::Y * 0.62);
                        assert!(sole.y >= -0.0001, "{small} {speed} {n} {sole:?}");
                        if n == 60 * i {
                            assert!(sole.y.abs() < 0.0001);
                            assert!(h[2 + i].rotation.x > 0.);
                            assert!(h[i].rotation.x < -0.1);
                        }
                        if n == 60 * (1 - i) {
                            assert!(sole.y > 0.04)
                        }
                    }
                    let before = base;
                    assert_eq!(
                        rig.pose(&mut base, phase, speed, Vec3::Z, 0., 0., [1.; 2]),
                        [Transform::IDENTITY; 6]
                    );
                    assert_eq!(base, before);
                }
            }
        }
    }
    #[test]
    fn actual_body_and_armor_drive_all_segments() {
        for (small, bytes) in [
            (false, include_bytes!("../../../assets/models/characters/villager/villager.glb").as_slice()),
            (true, include_bytes!("../../../assets/models/characters/goblin/goblin.glb").as_slice()),
            (false, include_bytes!("../../../assets/models/equipment/armor/armor.glb").as_slice()),
        ] {
            let mut meshes = Assets::default();
            let parts = art::read(bytes, &mut meshes, &mut Assets::default());
            let mut world = World::new();
            let joints = JOINTS.map(|_| world.spawn_empty().id());
            let rig = Limbs::spawn(&mut world.commands(), joints, small);
            let mut counts = [0; 6];
            for p in parts {
                let label = p.name.split('_').nth(1).unwrap();
                let Some(j) = JOINTS.iter().position(|x| x.0 == label) else {
                    continue;
                };
                let parent = rig.parent(joints, j, &p, &meshes);
                if let Some(i) = rig.ids.iter().position(|&id| id == parent) {
                    counts[i] += 1;
                    let part = rig.part(parent, j);
                    assert_eq!(town_health::base_joint(part), town_health::base_joint(j));
                }
            }
            assert!(counts.iter().all(|&n| n > 0), "{small}: {counts:?}");
        }
    }
}
