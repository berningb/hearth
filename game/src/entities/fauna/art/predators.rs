// Procedural rigid-part recipes in metres. +Z is forward and the bind paws sit on Y=0.
use super::*;

#[derive(Clone, Copy)]
struct Body {
    width: f32,
    front: f32,
    rear: f32,
    shoulder: f32,
    hip: f32,
    ankle: f32,
    head: Vec3,
    tail: Vec3,
    stride: f32,
}

fn body(kind: Kind) -> Body {
    if kind == Kind::Bear {
        Body {
            width: 0.31,
            front: 0.44,
            rear: -0.47,
            shoulder: 0.88,
            hip: 0.74,
            ankle: 0.085,
            head: vec3(0., 1.03, 0.50),
            tail: vec3(0., 0.86, -0.79),
            stride: 0.86,
        }
    } else {
        Body {
            width: 0.133,
            front: 0.31,
            rear: -0.40,
            shoulder: 0.59,
            hip: 0.55,
            ankle: 0.054,
            head: vec3(0., 0.70, 0.35),
            tail: vec3(0., 0.60, -0.56),
            stride: 0.76,
        }
    }
}

impl Body {
    fn leg(self, leg: usize) -> (Vec3, Vec3, Vec3) {
        let front = leg < 2;
        let sign = if leg % 2 == 0 { -1. } else { 1. };
        let x = sign * self.width;
        let z = if front { self.front } else { self.rear };
        let top = vec3(x, if front { self.shoulder } else { self.hip }, z);
        let paw = vec3(x, self.ankle, z);
        (top, top.lerp(paw, 0.52), paw)
    }
}

pub(crate) fn kind(key: &str) -> Option<Kind> {
    match key {
        "Wolf" => Some(Kind::Wolf),
        "Bear" => Some(Kind::Bear),
        _ => None,
    }
}

pub(crate) fn model(
    kind: Kind,
    variant: usize,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Piece> {
    let bear = kind == Kind::Bear;
    let palette = if bear {
        [
            ["69503b", "775740", "4a362a", "b38d64"],
            ["534138", "61483a", "382c29", "937253"],
            ["856849", "967654", "604733", "c29e73"],
        ]
    } else {
        [
            ["6e7779", "879095", "4d575d", "c8c5b5"],
            ["575d63", "737982", "383f48", "aaa99e"],
            ["85877d", "96988f", "666963", "d9d5be"],
        ]
    };
    let colors = [palette[variant % 3].as_slice(), &["222629", "bb9149"]].concat();
    let mats = colors
        .iter()
        .map(|hex| {
            materials.add(StandardMaterial {
                base_color: Srgba::hex(hex).unwrap().into(),
                perceptual_roughness: 0.92,
                ..default()
            })
        })
        .collect::<Vec<_>>();
    let mut oval = shape(false);
    oval.duplicate_vertices();
    oval.compute_flat_normals();
    let mut ear = shape(true);
    ear.duplicate_vertices();
    ear.compute_flat_normals();
    let meshes = [meshes.add(oval), meshes.add(ear)];
    let stem = if bear { "bear" } else { "wolf" };
    recipe(kind)
        .into_iter()
        .enumerate()
        .map(|(i, part)| Piece {
            name: format!("{stem}_{}_{i}", part.joint),
            m: meshes[part.pointed as usize].clone(),
            mat: mats[part.coat].clone(),
            t: part.transform,
        })
        .collect()
}

fn shape(pointed: bool) -> Mesh {
    if pointed {
        Cone::new(1., 2.).mesh().resolution(5).build()
    } else {
        Sphere::new(1.).mesh().uv(8, 6)
    }
}

struct Part {
    joint: String,
    transform: Transform,
    coat: usize,
    pointed: bool,
}

fn recipe(kind: Kind) -> Vec<Part> {
    let b = body(kind);
    let bear = kind == Kind::Bear;
    let mut parts = Vec::new();
    let mut oval = |joint: &str, at: Vec3, radii: Vec3, pitch: f32, coat: usize| {
        // For a wolf, the raised ear layers use pointed silhouettes and
        // continue to share the head joint during a turn or a strike.
        let pointed = !bear && joint == "head" && at.y >= 0.85;
        parts.push(Part {
            joint: joint.to_owned(),
            transform: Transform::from_translation(at)
                .with_scale(radii)
                .with_rotation(Quat::from_rotation_x(pitch)),
            coat,
            pointed,
        });
    };
    if bear {
        oval("body", vec3(0., 0.81, -0.12), vec3(0.48, 0.43, 0.78), 0., 0);
        oval(
            "body",
            vec3(0., 0.96, 0.31),
            vec3(0.47, 0.43, 0.51),
            -0.12,
            1,
        );
        oval("body", vec3(0., 0.70, -0.51), vec3(0.45, 0.37, 0.40), 0., 0);
        oval(
            "head",
            vec3(0., 1.04, 0.72),
            vec3(0.31, 0.29, 0.37),
            0.10,
            0,
        );
        oval(
            "head",
            vec3(0., 0.92, 0.96),
            vec3(0.22, 0.16, 0.22),
            0.10,
            3,
        );
        oval(
            "head",
            vec3(0., 0.98, 1.13),
            vec3(0.124, 0.080, 0.067),
            0.20,
            4,
        );
        oval(
            "tail",
            b.tail - Vec3::Z * 0.065,
            vec3(0.13, 0.13, 0.16),
            0.,
            2,
        );
    } else {
        oval(
            "body",
            vec3(0., 0.59, -0.04),
            vec3(0.217, 0.253, 0.59),
            -0.13,
            0,
        );
        oval(
            "body",
            vec3(0., 0.62, 0.29),
            vec3(0.225, 0.28, 0.33),
            -0.36,
            1,
        );
        oval(
            "body",
            vec3(0., 0.55, 0.39),
            vec3(0.173, 0.22, 0.23),
            -0.42,
            3,
        );
        oval(
            "body",
            vec3(0., 0.51, -0.38),
            vec3(0.192, 0.21, 0.26),
            0.,
            2,
        );
        oval(
            "head",
            vec3(0., 0.75, 0.53),
            vec3(0.146, 0.148, 0.226),
            -0.19,
            0,
        );
        oval(
            "head",
            vec3(0., 0.704, 0.695),
            vec3(0.102, 0.077, 0.156),
            0.20,
            3,
        );
        oval(
            "head",
            vec3(0., 0.733, 0.81),
            vec3(0.067, 0.045, 0.055),
            -0.04,
            4,
        );
        oval(
            "tail",
            vec3(0., 0.47, -0.78),
            vec3(0.096, 0.109, 0.312),
            -0.61,
            2,
        );
        oval(
            "tail",
            vec3(0., 0.34, -0.96),
            vec3(0.079, 0.078, 0.168),
            -0.61,
            0,
        );
    }
    for sign in [-1., 1.] {
        if bear {
            let ear = vec3(sign * 0.211, 1.29, 0.65);
            oval("head", ear, vec3(0.105, 0.112, 0.062), 0., 2);
            oval(
                "head",
                ear + Vec3::Z * 0.034,
                vec3(0.065, 0.071, 0.039),
                0.,
                3,
            );
            oval(
                "head",
                vec3(sign * 0.163, 1.092, 0.964),
                vec3(0.030, 0.029, 0.022),
                0.,
                4,
            );
        } else {
            let ear = vec3(sign * 0.099, 0.885, 0.496);
            oval("head", ear, vec3(0.060, 0.128, 0.061), 0.23, 2);
            oval(
                "head",
                ear + vec3(0., -0.008, 0.035),
                vec3(0.035, 0.085, 0.032),
                0.23,
                3,
            );
            oval(
                "head",
                vec3(sign * 0.098, 0.772, 0.686),
                vec3(0.023, 0.020, 0.024),
                0.,
                4,
            );
            oval(
                "head",
                vec3(sign * 0.104, 0.774, 0.705),
                vec3(0.011, 0.011, 0.009),
                0.,
                5,
            );
        }
    }
    for leg in 0..4 {
        let (hip, knee, paw) = b.leg(leg);
        let fore = leg < 2;
        let thigh = if bear {
            if fore { 0.16 } else { 0.19 }
        } else if fore {
            0.065
        } else {
            0.10
        };
        let shin = if bear { 0.113 } else { 0.041 };
        let toe = if bear { 0.164 } else { 0.094 };
        oval(
            &format!("leg{leg}"),
            hip.lerp(knee, 0.35),
            vec3(thigh, (hip.y - knee.y) * 0.77, thigh * 1.25),
            if fore { -0.12 } else { 0.19 },
            if fore { 0 } else { 2 },
        );
        oval(
            &format!("shin{leg}"),
            knee.lerp(paw, 0.45),
            vec3(shin, (knee.y - paw.y) * 0.72, shin * 1.13),
            0.,
            2,
        );
        oval(
            &format!("foot{leg}"),
            paw + Vec3::Z * (toe * 0.38),
            vec3(shin * 1.15, b.ankle, toe),
            0.,
            2,
        );
    }
    parts
}

pub(super) fn strike_progress(kind: Kind, cooldown: f32) -> f32 {
    let since = (if kind == Kind::Bear { 2.4 } else { 1.6 }) - cooldown;
    (since / if kind == Kind::Bear { 0.47 } else { 0.36 }).clamp(0., 1.)
}

pub(super) fn pose(kind: Kind, t: f32, distance: f32, pace: f32, strike: f32) -> [Transform; 15] {
    let b = body(kind);
    let mut joints = [Transform::IDENTITY; 15];
    let bear = kind == Kind::Bear;
    let moving = (pace / 0.8).clamp(0., 1.);
    let phase = distance / b.stride;
    let (sin, cos) = (TAU * phase).sin_cos();
    let dip = (PI * strike).sin().max(0.).powi(2);
    let rise = -moving * (0.055 + 0.016 * cos * cos);
    joints[0].translation.y = rise;
    joints[1] = pivot(
        b.head,
        b.head + vec3(0., rise - 0.03 * dip, 0.10 * dip),
        Quat::from_rotation_y(0.072 * (t * 1.16).sin())
            * Quat::from_rotation_x(0.027 * (t * 2.2).sin() + 0.064 * sin * moving + 0.28 * dip),
    );
    joints[2] = pivot(
        b.tail,
        b.tail + Vec3::Y * rise,
        Quat::from_rotation_y((t * 2.6).sin() * if bear { 0.07 } else { 0.15 }),
    );
    for leg in 0..4 {
        let (hip, knee, paw) = b.leg(leg);
        let offset = if leg % 2 == 0 { 0. } else { 0.5 };
        let lag = if leg < 2 {
            0.
        } else {
            0.25 + 0.25 * ((pace - 1.1) / 1.9).clamp(0., 1.)
        };
        let (swing, lift) = step(phase + offset + lag, b.stride);
        let root = hip + Vec3::Y * rise;
        let wanted = paw
            + vec3(
                0.,
                lift * moving * if bear { 0.13 } else { 0.11 },
                swing * moving,
            );
        let upper = hip.y - knee.y;
        let lower = knee.y - paw.y;
        let delta = wanted - root;
        let axis = delta.normalize_or(-Vec3::Y);
        let distance = delta.length().clamp(0.001, upper + lower);
        let point = root + axis * distance;
        let along = (upper * upper - lower * lower + distance * distance) / (2. * distance);
        let bend = (upper * upper - along * along).max(0.).sqrt();
        let side = vec3(0., -axis.z, axis.y) * if leg < 2 { 1. } else { -1. };
        let joint = root + axis * along + side * bend;
        joints[3 + leg] = pivot(
            hip,
            root,
            Quat::from_rotation_arc(-Vec3::Y, (joint - root).normalize_or(-Vec3::Y)),
        );
        joints[7 + leg] = pivot(
            knee,
            joint,
            Quat::from_rotation_arc(-Vec3::Y, (point - joint).normalize_or(-Vec3::Y)),
        );
        joints[11 + leg].translation = point - paw;
    }
    joints
}

pub(super) fn collapse(
    kind: Kind,
    variant: usize,
    fall: Option<&Fall>,
) -> (Transform, [Transform; 15]) {
    let t = fall
        .map_or(1., |f| f.elapsed / duration(kind))
        .clamp(0., 1.);
    let b = body(kind);
    let side = if variant % 2 == 0 { -1. } else { 1. };
    let roll = smooth(t) * side * 1.56;
    let start = fall.map_or([Transform::IDENTITY; 15], |f| *f.start);
    let mut joints = [Transform::IDENTITY; 15];
    for (joint, from) in joints.iter_mut().zip(start) {
        let settle = smooth(t / 0.60);
        joint.translation = from.translation * (1. - settle);
        joint.rotation = from.rotation.slerp(Quat::IDENTITY, settle);
    }
    let pin = vec3(0., b.shoulder, 0.);
    let mut root = pivot(pin, pin, Quat::from_rotation_z(roll));
    ground(&mut root, &joints, kind);
    (root, joints)
}

// Use the same vertices and bind transforms as the renderer to settle the
// carcass on its actual supporting shoulder, flank or feet.
fn ground(root: &mut Transform, joints: &[Transform; 15], kind: Kind) {
    type Points = [Vec<Vec3>; 15];
    static CONTACTS: std::sync::LazyLock<[Points; 2]> = std::sync::LazyLock::new(|| {
        let shapes = [shape(false), shape(true)];
        [Kind::Wolf, Kind::Bear].map(|kind| {
            let mut contacts: Points = default();
            for part in recipe(kind) {
                let index = joint_index(&format!("animal_{}", part.joint));
                let verts = shapes[part.pointed as usize]
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .and_then(|v| v.as_float3())
                    .expect("predator primitive positions");
                contacts[index].extend(
                    verts
                        .iter()
                        .map(|&p| part.transform.transform_point(p.into())),
                );
            }
            contacts
        })
    });
    let mut bottom = f32::INFINITY;
    for (joint, vertices) in joints.iter().zip(&CONTACTS[(kind == Kind::Bear) as usize]) {
        let world = root.mul_transform(*joint);
        let up = world.rotation.inverse() * Vec3::Y;
        for &p in vertices {
            bottom = bottom.min(world.translation.y + up.dot(world.scale * p));
        }
    }
    root.translation.y -= bottom;
}
