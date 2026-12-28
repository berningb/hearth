//! Library previews reuse the game's sampled poses and local creature tracks.
use super::*;
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Deserialize)]
struct Clip<F> {
    period: f32,
    frames: F,
}
#[derive(Deserialize)]
struct FaunaFrame {
    j: [[f32; 16]; 15],
    seat: [f32; 3],
}
type NamedFrame = HashMap<String, [f32; 16]>;
type Tracks = HashMap<String, Clip<HashMap<String, Vec<[f32; 10]>>>>;
static FAUNA: LazyLock<HashMap<String, HashMap<String, Clip<Vec<FaunaFrame>>>>> =
    LazyLock::new(|| {
        serde_json::from_value(
            workshop_motion::clips()
                .as_object()
                .unwrap()
                .iter()
                .filter(|(name, _)| name.as_str() != "eel_swim")
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<serde_json::Map<_, _>>()
                .into(),
        )
        .unwrap()
    });
static SMALL: LazyLock<HashMap<String, HashMap<String, Clip<Vec<NamedFrame>>>>> =
    LazyLock::new(|| serde_json::from_value(crate::town_land::workshop_people::clips()).unwrap());
pub(crate) fn reload() {
    RESIDENT.reload();
}
static RESIDENT: crate::vault::Live<HashMap<String, Tracks>> = crate::vault::Live::new(|| {
    let Some(root) = crate::workshop::library_root() else {
        return HashMap::new();
    };
    ["ashfall", "truffle", "dunecoil", "piplet", "morel"]
        .into_iter()
        .filter_map(|stem| {
            let bytes = crate::workshop::read_local(
                &root.join("Game/motion").join(format!("{stem}.json")),
                16 * 1024 * 1024,
            )?;
            let mut fields: serde_json::Map<String, serde_json::Value> =
                serde_json::from_slice(&bytes).ok()?;
            fields.retain(|_, v| v.is_object() && v.get("frames").is_some());
            let tracks: Tracks = serde_json::from_value(fields.into()).ok()?;
            Some((stem.to_owned(), tracks))
        })
        .collect()
});

fn stem(key: &str) -> &str {
    match key.rsplit('/').next().unwrap_or(key) {
        "Hare" | "rabbit" => "hare",
        n => n,
    }
}
fn model(key: &str) -> Option<&'static [u8]> {
    Some(match stem(key) {
        "courser" => include_bytes!("../../../assets/models/creatures/courser/courser.glb"),
        "stag" => include_bytes!("../../../assets/models/creatures/stag/stag.glb"),
        "hen" => include_bytes!("../../../assets/models/creatures/hen/hen.glb"),
        "gobbler" => include_bytes!("../../../assets/models/creatures/gobbler/gobbler.glb"),
        "cat" => include_bytes!("../../../assets/models/creatures/cat/cat.glb"),
        "hare" | "bird" => include_bytes!("../../../assets/models/creatures/wildlife/wildlife.glb"),
        "pond_frog" => include_bytes!("../../../assets/models/fishing/catches/pond_frog/pond_frog.glb"),
        "pond_turtle" => include_bytes!("../../../assets/models/fishing/catches/pond_turtle/pond_turtle.glb"),
        "pond_perch" => include_bytes!("../../../assets/models/fishing/catches/pond_perch/pond_perch.glb"),
        "pond_koi" => include_bytes!("../../../assets/models/fishing/catches/pond_koi/pond_koi.glb"),
        "eel" => include_bytes!("../../../assets/models/fishing/catches/eel/eel.glb"),
        _ => return None,
    })
}
pub(crate) fn build(
    key: &str,
    action: &str,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) -> Vec<Piece> {
    let name = stem(key);
    if let Some(kind) = predators::kind(name) {
        return predators::model(kind, 0, meshes, mats);
    }
    let local = crate::workshop::LIBRARY
        .snapshot()
        .iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, path)| crate::workshop::read_local(path, 16 * 1024 * 1024));
    let Some(bytes) = local.as_deref().or_else(|| model(key)) else {
        return vec![];
    };
    let Ok(parts) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        crate::town_species::load_model(bytes, meshes, mats)
    })) else {
        return vec![];
    };
    let mut parts = parts
        .into_iter()
        .filter(|p| !matches!(name, "hare" | "bird") || p.name.split('_').next() == Some(name))
        .collect::<Vec<_>>();
    let riding = matches!(action, "With rider" | "Mounted jump");
    if name == "courser" && !riding {
        parts.retain(|p| !crate::town_fauna_art::saddle_piece(p));
    }
    if name == "ashfall" && riding {
        parts.extend(crate::art::read(include_bytes!("../../../assets/models/creatures/courser/courser.glb"), meshes, mats)
            .into_iter().filter(crate::town_fauna_art::saddle_piece));
    }
    if name == "courser" && action == "Pull cart" {
        let cart =
            crate::town_species::load_model(include_bytes!("../../../assets/models/transport/dray/dray.glb"), meshes, mats);
        parts.extend(cart);
    }
    if matches!(name, "courser" | "ashfall") && riding {
        let rider = crate::town_land::library_people::build(
            "Villager",
            "Riding pose",
            &Default::default(),
            meshes,
            mats,
        );
        parts.extend(rider);
    }
    parts
}
fn indices(seconds: f32, period: f32, len: usize, single: bool) -> (usize, usize, f32) {
    if len < 2 || !period.is_finite() || period <= 0. {
        return (0, 0, 0.);
    }
    let frac = if single {
        (seconds / period).clamp(0., 1.)
    } else {
        (seconds / period).rem_euclid(1.)
    };
    let at = frac * (len - 1) as f32;
    let i = (at as usize).min(len - 1);
    (i, (i + 1).min(len - 1), at - i as f32)
}
fn interpolate(a: Transform, b: Transform, t: f32) -> Transform {
    Transform {
        translation: a.translation.lerp(b.translation, t),
        rotation: a.rotation.slerp(b.rotation, t),
        scale: a.scale.lerp(b.scale, t),
    }
}
fn matrix(v: &[f32; 16]) -> Transform {
    Transform::from_matrix(Mat4::from_cols_array(v))
}
fn packed(v: &[f32; 10]) -> Option<Transform> {
    let q = Quat::from_xyzw(v[3], v[4], v[5], v[6]);
    (q.length_squared() > f32::EPSILON && v.iter().all(|x| x.is_finite() && x.abs() < 1000.)).then(
        || Transform {
            translation: vec3(v[0], v[1], v[2]),
            rotation: q.normalize(),
            scale: vec3(v[7], v[8], v[9]),
        },
    )
}
fn turn(pivot: Vec3, q: Quat) -> Transform {
    Transform::from_translation(pivot - q * pivot).with_rotation(q)
}
fn smooth(x: f32) -> f32 {
    let u = x.clamp(0., 1.);
    u * u * (3. - 2. * u)
}
fn pulse(t: f32, period: f32) -> f32 {
    (std::f32::consts::PI * (t / period).clamp(0., 1.))
        .sin()
        .powi(2)
}
fn height(name: &str) -> f32 {
    match name {
        "courser" => 1.8,
        "ashfall" => 2.12,
        "dunecoil" => 0.67,
        "morel" => 1.2,
        "piplet" => 0.72,
        "truffle" => 0.81,
        "cat" => 0.65,
        "hare" => 0.53,
        _ => 0.36,
    }
}
fn study(p: &Piece, name: &str, action: &str, t: f32) -> Transform {
    let part = p.name.split('_').nth(1).unwrap_or("");
    let h = height(name);
    let wave = (t * TAU).sin();
    let pivot = vec3(0., h * 0.35, 0.);
    let mut tr = Transform::IDENTITY;
    match action {
        "Hit reaction" => {
            let u = pulse(t, 0.85);
            tr = turn(
                pivot,
                Quat::from_euler(EulerRot::XYZ, -0.17 * u, 0., 0.12 * u),
            );
            tr.translation.z -= h * 0.13 * u;
        }
        "Collapse" => {
            let u = smooth(t / 1.1);
            tr = loose_pose(name, &p.name, u);
        }
        "Sleep" => {
            let u = smooth(t / 0.75);
            tr.scale.y = 1. - u * (0.34 + 0.025 * wave);
            if part == "head" {
                tr = tr.mul_transform(turn(
                    vec3(0., h * 0.5, h * 0.12),
                    Quat::from_rotation_x(0.42 * u),
                ));
            }
        }
        "Rest" if name != "dunecoil" => {
            let u = smooth(t / 0.55);
            tr.scale.y = 1. - u * (0.25 + 0.02 * wave);
        }
        "Graze" if part == "head" => {
            tr = turn(
                vec3(0., h * 0.56, h * 0.25),
                Quat::from_rotation_x(1.3 * (0.5 - 0.5 * (t * 1.5).cos())),
            );
        }
        "Flight" => {
            tr.translation.y = h * (0.8 + 0.13 * wave);
            if part.starts_with("wing") || part.starts_with("tip") {
                let s = if part.ends_with('L') { 1. } else { -1. };
                tr = tr.mul_transform(turn(
                    vec3(s * 0.073, h * 0.54, 0.),
                    Quat::from_rotation_z(s * 0.91 * (9. * t).sin()),
                ));
            }
        }
        "Surface" | "Dive" => {
            let u = if action == "Dive" {
                pulse(t, 1.8)
            } else {
                0.5 + 0.5 * (t * 2.5).sin()
            };
            tr.translation.y = if action == "Dive" {
                -0.28 * u
            } else {
                0.10 * u
            };
            tr.rotation = Quat::from_rotation_x(if action == "Dive" {
                0.48 * u
            } else {
                -0.14 * u
            });
        }
        "Swim" | "Startled" if name.starts_with("pond_") || name == "shoal" => {
            let amplitude = if action == "Startled" { 0.8 } else { 0.31 };
            tr.rotation = Quat::from_rotation_y(
                amplitude * (if action == "Startled" { 17. } else { 6. } * t).sin(),
            );
            if p.name.starts_with("tail_") {
                tr = tr.mul_transform(turn(
                    vec3(0., 0., -0.135),
                    Quat::from_rotation_y(amplitude * (11. * t).sin()),
                ));
            }
        }
        "Land flop" | "Return to water" => {
            let u = (t / 2.4).clamp(0., 1.);
            let jump = if action == "Return to water" {
                pulse((t - 0.57).max(0.), 0.95)
            } else {
                0.
            };
            let kick = (t * 19.).sin() * (1. - u);
            tr = turn(
                pivot,
                Quat::from_rotation_z((1.57 + 0.3 * kick) * (1. - jump)),
            );
            tr.translation += vec3(
                u * if action == "Return to water" {
                    0.26
                } else {
                    0.
                },
                0.28 * jump + 0.08 * kick.abs(),
                0.,
            );
        }
        "Squash" => {
            let y = 1. - 0.51 * pulse(t, 1.4);
            tr.scale = vec3(1. / y.sqrt(), y, 1. / y.sqrt());
        }
        "Headbutt" | "Spore burst" => {
            let cast = action == "Spore burst";
            let a = pulse(t, if cast { 2.1 } else { 1.13 });
            tr = turn(
                pivot,
                Quat::from_rotation_x(if cast { -0.21 * a } else { 0.59 * a }),
            );
            tr.translation.z += h * if cast { 0. } else { 0.14 * a };
            if cast && matches!(part, "armL" | "armR") {
                let s = if part.ends_with('L') { 1. } else { -1. };
                tr = tr.mul_transform(turn(
                    vec3(s * 0.234, 0.486, 0.),
                    Quat::from_euler(EulerRot::XYZ, -1.44 * a, 0., s * 0.41 * a),
                ));
            }
        }
        _ => {}
    }
    tr.mul_transform(p.t)
}
pub(crate) fn pose(parts: &[Piece], key: &str, action: &str, seconds: f32) -> Vec<Transform> {
    let name = stem(key);
    let t = if seconds.is_finite() {
        seconds.max(0.)
    } else {
        0.
    };
    if let Some(kind) = predators::kind(name) {
        let (root, joints) = if action == "Collapse" {
            let mut fall = Fall::from_rest();
            fall.elapsed = t.rem_euclid(duration(kind) + 0.9);
            collapse(kind, 0, Some(&fall))
        } else {
            let pace = match action {
                "Walk" => 1.15,
                "Run" => 4.3,
                _ => 0.,
            };
            let strike = if action == "Strike" {
                (t.rem_euclid(1.5) / 0.45).min(1.)
            } else {
                1.
            };
            (Transform::IDENTITY, predators::pose(kind, t, t * pace, pace, strike))
        };
        return parts
            .iter()
            .map(|p| root.mul_transform(joints[joint(p)]).mul_transform(p.t))
            .collect();
    }
    if name == "ashfall" && action == "Collapse" {
        let mut f = Fall::from_rest();
        f.elapsed = t;
        let (root, joints) = collapse(Kind::Horse, crate::town_fauna::ASHFALL, Some(&f));
        return parts
            .iter()
            .map(|p| root.mul_transform(joints[joint(p)]).mul_transform(p.t))
            .collect();
    }
    if name == "hare" && action == "Collapse" {
        let pose = crate::town_fauna_art::hare_collapse(t / crate::town_fauna_art::HARE_DURATION);
        return parts
            .iter()
            .map(|p| pose[crate::town_fauna_art::joint(p)].mul_transform(p.t))
            .collect();
    }
    let single = matches!(
        action,
        "Jump" | "Mounted jump" | "Hit reaction" | "Collapse" | "Strike"
    );
    let action_for_clip = match action {
        "Mounted jump" => "Jump",
        "With rider" | "Pull cart" => "Walk",
        "Sleep" => "Rest",
        n => n,
    };
    let rider_start = parts
        .iter()
        .position(|p| p.name.starts_with("villager_"))
        .filter(|_| matches!(action, "With rider" | "Mounted jump"));
    let mut seat = Vec3::Y * 1.49;
    let mut motion = Vec::with_capacity(parts.len());
    if let Some(clip) = FAUNA
        .get(name)
        .and_then(|a| a.get(action_for_clip))
        .filter(|c| !c.frames.is_empty())
    {
        let (i, j, u) = indices(t, clip.period, clip.frames.len(), single);
        let (a, b) = (&clip.frames[i], &clip.frames[j]);
        seat = Vec3::from_array(a.seat).lerp(Vec3::from_array(b.seat), u);
        motion.extend(parts[..rider_start.unwrap_or(parts.len())].iter().map(|p| {
            if p.name.starts_with("dray_") {
                let mut local = p.t;
                if p.name.split('_').nth(1) == Some("wheel") {
                    local =
                        turn(Vec3::Y * 0.48, Quat::from_rotation_x(t * 2.7)).mul_transform(local);
                }
                local.translation.z -= 2.25;
                return local;
            }
            let k = joint(p).min(a.j.len() - 1);
            interpolate(matrix(&a.j[k]), matrix(&b.j[k]), u).mul_transform(p.t)
        }));
    } else if let Some(clip) = SMALL
        .get(name)
        .and_then(|a| a.get(action))
        .filter(|c| !c.frames.is_empty())
    {
        let (i, j, u) = indices(t, clip.period, clip.frames.len(), single);
        motion.extend(parts.iter().map(|p| {
            let k = p.name.split('_').nth(1).unwrap_or("");
            match (clip.frames[i].get(k), clip.frames[j].get(k)) {
                (Some(a), Some(b)) => interpolate(matrix(a), matrix(b), u).mul_transform(p.t),
                _ => p.t,
            }
        }));
    } else {
        let track = match action_for_clip {
            "Standing" => "idle",
            "Rest" if name == "dunecoil" => "idle",
            "Walk" | "Run" | "Trot" | "Gallop" | "Hop" | "Slither" => "travel",
            "Jump" => "jump",
            "Swim" => "swim",
            "Strike" => "strike",
            "Hit reaction" => "hit",
            "Collapse" => "collapse",
            _ => "",
        };
        let resident = RESIDENT.snapshot();
        let clip = resident.get(name).and_then(|a| a.get(track));
        let pace = match action_for_clip {
            "Gallop" => 2.1,
            "Trot" | "Run" => 1.55,
            _ => 1.,
        };
        motion.extend(parts[..rider_start.unwrap_or(parts.len())].iter().map(|p| {
            let k = p.name.split('_').nth(1).unwrap_or("");
            let Some((c, f)) = clip
                .and_then(|c| Some((c, c.frames.get(k)?)))
                .filter(|(_, f)| !f.is_empty())
            else {
                return study(p, name, action, t);
            };
            let (i, j, u) = indices(t * pace, c.period, f.len(), single);
            match (packed(&f[i]), packed(&f[j])) {
                (Some(a), Some(b)) => interpolate(a, b, u).mul_transform(p.t),
                _ => p.t,
            }
        }));
        if name == "ashfall" {
            seat = vec3(0., 1.39, -0.1);
            if let (Some(c), Some(index)) = (
                clip,
                parts
                    .iter()
                    .position(|p| p.name.split('_').nth(1) == Some("body")),
            ) {
                let _ = c;
                if let Some(world) = motion.get(index) {
                    seat = (world.compute_matrix() * parts[index].t.compute_matrix().inverse())
                        .transform_point3(seat)
                }
            }
        }
    }
    if let Some(i) = rider_start {
        let rider = crate::town_land::library_people::pose(&parts[i..], "Riding pose", t);
        motion.extend(rider.into_iter().map(|mut tr| {
            tr.translation += seat - Vec3::Y * 0.62;
            tr
        }));
    }
    motion
}
type EelFrame = [[f32; 12]; 14];
#[derive(Deserialize)]
struct EelClip {
    frames: Vec<EelFrame>,
}
#[derive(Deserialize)]
struct EelMotion {
    weights: HashMap<String, Vec<(usize, usize, f32)>>,
    clips: Vec<EelClip>,
    seconds: f32,
}
struct EelRest {
    bind: Mat4,
    vertices: Vec<(Vec3, Vec3, usize, usize, f32)>,
}
static EEL: LazyLock<(EelMotion, HashMap<String, EelRest>)> = LazyLock::new(|| {
    let data: EelMotion = serde_json::from_str(include_str!("../../../assets/models/fishing/catches/eel/animation/eel-swim.json")).unwrap();
    let doc = gltf::Gltf::from_slice(include_bytes!("../../../assets/models/fishing/catches/eel/eel.glb")).unwrap();
    let rest = doc
        .nodes()
        .map(|node| {
            let name = node.name().unwrap();
            let bind = Mat4::from_cols_array_2d(&node.transform().matrix());
            let mesh = node.mesh().unwrap();
            let part = mesh.primitives().next().unwrap();
            let reader = part.reader(|_| doc.blob.as_deref());
            let vertices = reader
                .read_positions()
                .unwrap()
                .zip(reader.read_normals().unwrap())
                .zip(&data.weights[name])
                .map(|((p, n), &(i, j, w))| {
                    (
                        (bind.transform_point3(p.into())),
                        bind.transform_vector3(n.into()),
                        i,
                        j,
                        w,
                    )
                })
                .collect();
            (name.to_owned(), EelRest { bind, vertices })
        })
        .collect();
    (data, rest)
});
pub(crate) fn deform(
    parts: &[Piece],
    key: &str,
    action: &str,
    seconds: f32,
    meshes: &mut Assets<Mesh>,
) {
    if stem(key) != "eel" {
        return;
    }
    let slot = match action {
        "Slow glide" => 0,
        "Steady swim" => 1,
        "Burst and coast" => 2,
        _ => return,
    };
    let (data, rest) = &*EEL;
    let frames = &data.clips[slot].frames;
    let phase = (seconds / data.seconds).rem_euclid(1.);
    let frame = &frames[(phase * frames.len() as f32) as usize];
    let transforms = frame.map(|a| {
        Mat4::from_cols(
            vec4(a[0], a[4], a[8], 0.),
            vec4(a[1], a[5], a[9], 0.),
            vec4(a[2], a[6], a[10], 0.),
            vec4(a[3], a[7], a[11], 1.),
        )
    });
    for p in parts {
        let (Some(base), Some(mesh)) = (rest.get(&p.name), meshes.get_mut(&p.m)) else {
            continue;
        };
        let inv = base.bind.inverse();
        let mut pos = Vec::with_capacity(base.vertices.len());
        let mut norm = Vec::with_capacity(base.vertices.len());
        for &(p, n, i, j, w) in &base.vertices {
            let (a, b) = (transforms[i], transforms[j]);
            pos.push(
                inv.transform_point3(a.transform_point3(p).lerp(b.transform_point3(p), w))
                    .to_array(),
            );
            norm.push(
                inv.transform_vector3(a.transform_vector3(n).lerp(b.transform_vector3(n), w))
                    .normalize_or_zero()
                    .to_array(),
            );
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    }
}

#[test]
fn library_animals_use_rig_tracks_and_same_part_order() {
    let mut meshes = Assets::default();
    let mut mats = Assets::default();
    for (key, action, t) in [
        ("Workshop/Game/assets/courser", "Gallop", 0.2),
        ("Hare", "Hop", 0.2),
        ("Hare", "Collapse", 0.37),
        ("Workshop/Game/assets/cat", "Collapse", 0.6),
        ("Workshop/Game/assets/pond_frog", "Collapse", 0.6),
        ("Workshop/Game/assets/pond_turtle", "Collapse", 0.6),
        ("Workshop/Game/assets/courser", "Collapse", 0.6),
        ("Workshop/Game/assets/cat", "Walk", 0.2),
        ("Workshop/Game/assets/courser", "Mounted jump", 0.35),
    ] {
        let parts = build(key, action, &mut meshes, &mut mats);
        assert!(!parts.is_empty(), "{key} {action}");
        let start = pose(&parts, key, action, 0.);
        let next = pose(&parts, key, action, t);
        assert_eq!(next.len(), parts.len());
        assert!(next.iter().all(|p| p.compute_matrix().is_finite()));
        assert_ne!(start, next, "{key} {action}");
    }
    let key = "Workshop/Game/assets/eel";
    let parts = build(key, "Slow glide", &mut meshes, &mut mats);
    assert!(!parts.is_empty());
    let geometry = |meshes: &Assets<Mesh>| match meshes
        .get(&parts[0].m)
        .unwrap()
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
    {
        bevy::render::mesh::VertexAttributeValues::Float32x3(v) => v.clone(),
        _ => panic!("eel positions"),
    };
    let start = geometry(&meshes);
    deform(&parts, key, "Slow glide", 0.37, &mut meshes);
    let changed = geometry(&meshes);
    assert_ne!(start, changed);
    assert!(changed.iter().flatten().all(|v| v.is_finite()));
}

// Smaller Library rigs use named hinges in model coordinates. Authored
// resident tracks still take precedence over these fallback poses.
fn loose_pose(name: &str, node: &str, u: f32) -> Transform {
    let part = node
        .strip_prefix(name)
        .unwrap_or(node)
        .trim_start_matches('_')
        .split('_')
        .next()
        .unwrap_or("");
    let late = smooth((u - 0.24) / 0.76);
    let fold = smooth(u / 0.76);
    let x = Quat::from_rotation_x;
    let z = Quat::from_rotation_z;
    let side = if part.ends_with('L') { 1. } else { -1. };
    match name {
        "piplet" => Transform::from_scale(vec3(1. + 0.42 * u, 1. - 0.65 * u, 1. + 0.42 * u)),
        "bird" | "hawk" => {
            let mut body = turn(Vec3::ZERO, x(0.18 * fold) * z(0.12 * late));
            body.translation.y -= 0.27 * fold;
            let wing = turn(vec3(side * 0.13, 0.04, 0.), z(-side * 0.31 * fold));
            body.mul_transform(match part {
                "wingL" | "wingR" => wing,
                "tipL" | "tipR" => {
                    wing.mul_transform(turn(vec3(side * 0.49, 0.04, 0.), z(side * 0.64 * late)))
                }
                "head" => turn(vec3(0., 0.05, 0.16), x(0.62 * late)),
                "tail" => turn(vec3(0., 0., -0.22), x(-0.26 * late)),
                _ => Transform::IDENTITY,
            })
        }
        "pond_frog" | "pond_turtle" => {
            let body = turn(Vec3::ZERO, x(0.14 * fold) * z(-0.17 * u));
            if part == "head" {
                body.mul_transform(turn(vec3(0., 0., 0.09), x(0.55 * late)))
            } else {
                body
            }
        }
        "morel" => {
            let mut body = turn(Vec3::Y * 0.34, x(0.58 * fold) * z(-0.21 * u));
            body.translation.y -= 0.12 * fold;
            body.mul_transform(match part {
                "head" | "cap" => turn(Vec3::Y * 0.5, x(0.28 * late)),
                "armL" | "armR" => turn(
                    vec3(side * 0.23, 0.49, 0.),
                    x(-0.96 * late) * z(side * 0.48 * u),
                ),
                "legL" | "legR" => {
                    turn(vec3(side * 0.15, 0.31, 0.), x(0.9 * fold + side * 0.14 * u))
                }
                _ => Transform::IDENTITY,
            })
        }
        "cat" | "truffle" => {
            let mut body = turn(Vec3::Y * 0.29, x(0.24 * (fold - late)) * z(-0.18 * late));
            body.translation.y -= 0.12 * fold;
            let local = match part {
                "head" => turn(vec3(0., 0.39, 0.20), x(0.93 * late)),
                "tail" => turn(
                    vec3(0., 0.32, -0.23),
                    x(if name == "cat" {
                        -0.94 * late
                    } else {
                        0.31 * late
                    }),
                ),
                _ => {
                    let n = match part {
                        "fr" => 0,
                        "fl" => 1,
                        "br" => 2,
                        "bl" => 3,
                        _ => match part.chars().last().and_then(|c| c.to_digit(10)) {
                            Some(n) => n,
                            None => return body,
                        },
                    };
                    let dir = if n < 2 { 1. } else { -1. };
                    let pin = vec3(
                        if n % 2 == 0 { 0.09 } else { -0.09 },
                        0.275,
                        if n < 2 { 0.158 } else { -0.187 },
                    );
                    let bend = dir * smooth((u - 0.055 * n as f32) / 0.73);
                    let thigh = turn(pin, x(-bend));
                    if part.starts_with("shin") || part.starts_with("foot") {
                        let shin = thigh.mul_transform(turn(pin - Vec3::Y * 0.15, x(1.98 * bend)));
                        if part.starts_with("foot") {
                            shin.mul_transform(turn(pin - Vec3::Y * 0.225, x(-0.6 * bend)))
                        } else {
                            shin
                        }
                    } else {
                        thigh
                    }
                }
            };
            body.mul_transform(local)
        }
        _ => turn(Vec3::Y * 0.18, x(0.35 * fold) * z(-0.23 * late)),
    }
}
