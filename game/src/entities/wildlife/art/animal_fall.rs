// Joint transforms operate on points in the original Sculta rest frame.
use super::*;
use std::sync::LazyLock;

type Pose = [Transform; 15];
type Contact = [Vec<Vec3>; 15];

fn support(bytes: &[u8], prefix: &str) -> Contact {
    let scene = gltf::Gltf::from_slice(bytes).unwrap();
    let mut out: Contact = default();
    for node in scene
        .nodes()
        .filter(|n| n.name().unwrap().starts_with(prefix))
    {
        let m = Mat4::from_cols_array_2d(&node.transform().matrix());
        let joint = joint_index(node.name().unwrap());
        let prim = node.mesh().unwrap().primitives().next().unwrap();
        let reader = prim.reader(|_| scene.blob.as_deref());
        out[joint].extend(
            reader
                .read_positions()
                .unwrap()
                .map(|p| m.transform_point3(p.into())),
        );
    }
    out
}

static GROUND: LazyLock<[Contact; 4]> = LazyLock::new(|| {
    [
        support(include_bytes!("../../../../assets/models/creatures/courser/courser.glb"), ""),
        support(include_bytes!("../../../../assets/models/creatures/stag/stag.glb"), ""),
        support(include_bytes!("../../../../assets/models/creatures/hen/hen.glb"), ""),
        support(include_bytes!("../../../../assets/models/creatures/gobbler/gobbler.glb"), ""),
    ]
});
static ASH: LazyLock<Option<Contact>> = LazyLock::new(|| {
    let bytes = crate::workshop::vault_model("ashfall.glb")?;
    gltf::Gltf::from_slice(&bytes).ok()?;
    Some(support(&bytes, ""))
});
static HARE: LazyLock<Contact> =
    LazyLock::new(|| support(include_bytes!("../../../../assets/models/creatures/wildlife/wildlife.glb"), "hare_"));

// Project the ground normal into each limb once. Contact migrates from
// planted feet to knees and rib cage without scaling any of the bones.
fn ground(root: &mut Transform, joints: &Pose, points: &Contact) {
    let mut bottom = f32::INFINITY;
    for (j, vertices) in joints.iter().zip(points) {
        if vertices.is_empty() {
            continue;
        }
        let world = root.mul_transform(*j);
        let up = (world.rotation.inverse() * Vec3::Y) * world.scale;
        let y = vertices
            .iter()
            .map(|p| up.dot(*p))
            .fold(f32::INFINITY, f32::min);
        bottom = bottom.min(world.translation.y + y);
    }
    root.translation.y -= bottom;
}

fn hinge(pin: Vec3, q: Quat) -> Transform {
    pivot(pin, pin, q)
}
fn ramp(t: f32, a: f32, b: f32) -> f32 {
    smooth((t - a) / (b - a))
}

fn leg_pin(k: Kind, n: usize) -> Vec3 {
    let sign = if n % 2 == 0 { 1. } else { -1. };
    let dir = if n < 2 { 1. } else { -1. };
    let hip = vec3(
        sign * if k == Kind::Horse { 0.21 } else { 0.158 },
        1.,
        dir * 0.492,
    );
    hip
}

pub(crate) fn collapse(k: Kind, variant: usize, fall: Option<&Fall>) -> (Transform, Pose) {
    if k.predator() { return predators::collapse(k, variant, fall); }
    let t = fall.map_or(1., |f| (f.elapsed / duration(k)).clamp(0., 1.));
    if t == 0. {
        return (Transform::IDENTITY, *fall.unwrap().start);
    }
    let e = |a, b| ramp(t, a, b);
    let bird = matches!(k, Kind::Chicken | Kind::Turkey);
    let rear_first = (variant % 3 == 1) ^ matches!(k, Kind::Deer);
    let side = if variant % 2 == 0 { 1. } else { -1. };
    let impact = e(0.39, 0.62) - e(0.62, 0.79);
    let settle = e(0.19, 0.73);
    let pitch = if bird {
        0.22 * settle + 0.24 * impact
    } else {
        (if rear_first { -0.30 } else { 0.30 }) * (e(0., 0.38) - e(0.38, 0.72)) + 0.015 * settle
    };
    let lean = match k {
        Kind::Turkey => 0.12,
        Kind::Chicken => 0.40,
        _ => [0.24, 0.55, 1.23][variant % 3],
    };
    let center = Vec3::Y * if bird { 0.29 } else { 1.1 };
    let mut root = hinge(
        center,
        Quat::from_euler(
            EulerRot::YXZ,
            side * 0.13 * settle,
            pitch,
            -side * (lean * settle + 0.11 * impact),
        ),
    );
    root.translation.z += if bird { 0.07 } else { 0.19 } * e(0., 0.68);
    let mut j = [Transform::IDENTITY; 15];
    let neck = if bird {
        vec3(0., 0.32, 0.09)
    } else {
        vec3(0., 1.16, 0.44)
    };
    let tail = if bird {
        vec3(0., 0.21, -0.2)
    } else {
        vec3(0., 1.27, -0.78)
    };
    let nod = (if bird { 1.07 } else { 1.025 }) * e(0.22, 0.79) - 0.12 * e(0.79, 0.92)
        + 0.045 * e(0.92, 1.);
    j[1] = hinge(
        neck,
        Quat::from_rotation_y(-side * 0.16 * e(0.3, 0.94)) * Quat::from_rotation_x(nod),
    );
    j[2] = hinge(
        tail,
        Quat::from_rotation_x((if bird { -0.40 } else { 0.95 }) * e(0.14, 0.72))
            * Quat::from_rotation_z(side * 0.32 * e(0.43, 0.98)),
    );
    for n in 0..if bird { 2 } else { 4 } {
        let fore = n < 2;
        let sign = if n % 2 == 0 { 1. } else { -1. };
        let lag =
            if fore == rear_first { 0.18 } else { 0. } + if sign == side { 0. } else { 0.055 };
        let fold = e(lag, lag + 0.45);
        let loose = e(0.48 + lag, 0.96);
        if bird {
            j[3 + n] = hinge(
                vec3(-sign * 0.072, 0.18, 0.),
                Quat::from_rotation_z(-sign * 0.38 * fold)
                    * Quat::from_rotation_x(-1.38 * fold + sign * 0.21 * loose),
            );
            continue;
        }
        let dir = if fore { 1. } else { -1. };
        let hip = leg_pin(k, n);
        let knee = hip - Vec3::Y * 0.45;
        let ankle = knee - Vec3::Y * 0.45;
        let bend = (1.44 + sign * side * 0.045) * fold;
        let upper = hinge(
            hip,
            Quat::from_rotation_z(sign * (0.22 * fold + 0.22 * loose))
                * Quat::from_rotation_x(-dir * bend),
        );
        let shin = upper.mul_transform(hinge(
            knee,
            Quat::from_rotation_x(dir * (2. * bend + 0.16 * loose)),
        ));
        let hoof = shin.mul_transform(hinge(
            ankle,
            Quat::from_rotation_x(-dir * (bend - 0.54 * loose)),
        ));
        j[3 + n] = upper;
        j[7 + n] = shin;
        j[11 + n] = hoof;
    }
    if let Some(f) = fall.filter(|_| t < 0.25) {
        let w = e(0., 0.25);
        for (end, start) in j.iter_mut().zip(f.start.iter()) {
            end.translation = start.translation.lerp(end.translation, w);
            end.rotation = start.rotation.slerp(end.rotation, w);
            end.scale = start.scale.lerp(end.scale, w);
        }
        // Slerping rotations and offsets separately opens gaps at the pins.
        // Reconnect in parent order while the last live stride blends away.
        let mut pin = |parent: usize, child: usize, at: Vec3| {
            let correction = j[parent].transform_point(at) - j[child].transform_point(at);
            j[child].translation += correction;
        };
        pin(0, 1, neck);
        pin(0, 2, tail);
        if !bird {
            for n in 0..4 {
                let hip = leg_pin(k, n);
                pin(0, 3 + n, hip);
                pin(3 + n, 7 + n, hip - Vec3::Y * 0.45);
                pin(7 + n, 11 + n, hip - Vec3::Y * 0.90);
            }
        }
    }
    let points = &GROUND[k as usize];
    let points = if k == Kind::Horse && variant == crate::town_fauna::ASHFALL {
        ASH.as_ref().unwrap_or(points)
    } else {
        points
    };
    ground(&mut root, &j, points);
    (root, j)
}

pub(crate) const HARE_DURATION: f32 = 0.52;
pub(crate) fn hare_collapse(t: f32) -> Pose {
    let e = |a, b| ramp(t, a, b);
    let mut j = [Transform::IDENTITY; 15];
    let pins = crate::town_land::PIVOTS.map(|(_, v)| v);
    let mut root = hinge(
        pins[0],
        Quat::from_rotation_x(0.32 * (e(0., 0.43) - e(0.43, 0.77)))
            * Quat::from_rotation_z(-0.43 * e(0.17, 0.74)),
    );
    j[1] = hinge(
        pins[1],
        Quat::from_rotation_x(0.91 * e(0.25, 0.8) - 0.09 * e(0.8, 1.)),
    );
    j[2] = hinge(pins[2], Quat::from_rotation_x(0.56 * e(0.14, 0.72)));
    for (i, s) in [1., -1.].into_iter().enumerate() {
        let lag = i as f32 * 0.08;
        j[3 + i] = j[1].mul_transform(hinge(
            pins[3 + i],
            Quat::from_rotation_x(-1.62 * e(0.36 + lag, 1.))
                * Quat::from_rotation_z(s * 0.48 * e(0.3, 0.96)),
        ));
        j[5 + i] = hinge(
            pins[5 + i],
            Quat::from_rotation_x((-1.21 + s * 0.14) * e(lag, 0.48 + lag)),
        );
        j[7 + i] = hinge(
            pins[7 + i],
            Quat::from_rotation_z(s * 0.49 * e(0.22, 0.69))
                * Quat::from_rotation_x(-0.47 * e(0.23 + lag, 0.78)),
        );
    }
    ground(&mut root, &j, &HARE);
    j.map(|p| root.mul_transform(p))
}

#[test]
fn collapse_contact_and_links() {
    for k in [Kind::Horse, Kind::Deer, Kind::Chicken, Kind::Turkey] {
        for variant in 0..3 {
            let mut f = Fall {
                elapsed: 0.,
                start: Box::new([Transform::IDENTITY; 15]),
            };
            for frame in 0..=48 {
                f.elapsed = duration(k) * frame as f32 / 48.;
                let (root, j) = collapse(k, variant, Some(&f));
                let mut check = root;
                ground(&mut check, &j, &GROUND[k as usize]);
                assert!((root.translation.y - check.translation.y).abs() < 0.001);
                if matches!(k, Kind::Horse | Kind::Deer) {
                    for n in 0..4 {
                        let knee = leg_pin(k, n) - Vec3::Y * 0.45;
                        let ankle = knee - Vec3::Y * 0.45;
                        for (i, p) in [(3 + n, knee), (7 + n, ankle)] {
                            assert!(
                                j[i].transform_point(p)
                                    .distance(j[i + 4].transform_point(p))
                                    < 0.001
                            );
                        }
                    }
                }
                if frame == 48 {
                    assert!(
                        root.transform_point(Vec3::Y * if (k as usize) < 2 { 1.1 } else { 0.29 })
                            .y
                            < if (k as usize) < 2 { 0.64 } else { 0.29 },
                        "{k:?} {variant} {root:?}"
                    );
                }
            }
        }
    }
    assert_ne!(hare_collapse(0.5)[3], hare_collapse(0.5)[4]);
    assert_eq!(hare_collapse(1.), hare_collapse(2.));
}
