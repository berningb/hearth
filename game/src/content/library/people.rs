use super::*;
use bevy::render::mesh::MeshAabb;
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};

fn model(key: &str, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) -> Vec<Piece> {
    let path = crate::workshop::LIBRARY
        .snapshot()
        .iter()
        .find(|(id, _)| id == key)
        .map(|(_, path)| path.clone());
    path.and_then(|p| crate::workshop::read_local(&p, 16 * 1024 * 1024))
        .map(|bytes| crate::town_species::load_model(&bytes, meshes, mats))
        .unwrap_or_default()
}

fn gear_key(key: &str) -> &str {
    match key {
        "Pickup Backpack" => "Workshop/Game/assets/backpack",
        "Pickup Waist pack" => "Workshop/Game/assets/beltbag",
        "Pickup Scout pack" => "Workshop/Game/assets/scoutbag",
        "Pickup Trail pack" => "Workshop/Game/assets/trailbag",
        "Pickup Ranger pack" => "Workshop/Game/assets/rangerbag",
        "Pickup Porter pack" => "Workshop/Game/assets/porterbag",
        _ => key,
    }
}

fn bounds(parts: &[Piece], meshes: &Assets<Mesh>) -> Option<(Vec3, Vec3)> {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for p in parts {
        let aabb = meshes.get(&p.m)?.compute_aabb()?;
        let center = Vec3::from(aabb.center);
        let span = Vec3::from(aabb.half_extents);
        for i in 0..8 {
            let sign = |b| if i & (1 << b) == 0 { -1. } else { 1. };
            let v =
                p.t.transform_point(center + span * vec3(sign(0), sign(1), sign(2)));
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    lo.is_finite().then_some((lo, hi))
}

// Place the cloth condition on the closest existing garment surface and bind it to that joint.
fn mark_condition(
    fitted: &mut [Piece],
    condition: &str,
    spot: Vec3,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) {
    use bevy::render::mesh::VertexAttributeValues;
    let nearest = fitted
        .iter_mut()
        .filter(|p| {
            p.name
                .splitn(4, '_')
                .nth(3)
                .is_some_and(|n| !n.chars().all(|c| c.is_ascii_digit()))
        })
        .filter_map(|p| {
            let (lo, hi) = bounds(std::slice::from_ref(p), meshes)?;
            Some((spot.distance_squared(spot.clamp(lo, hi)), p))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, part)) = nearest else {
        return;
    };
    let Some(mut mesh) = meshes.get(&part.m).cloned() else {
        return;
    };
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };
    let world: Vec<_> = positions
        .iter()
        .map(|p| part.t.transform_point(Vec3::from_array(*p)))
        .collect();
    let Some(nearest) = world.iter().min_by(|a, b| {
        a.distance_squared(spot)
            .total_cmp(&b.distance_squared(spot))
    }) else {
        return;
    };
    let Some(mat) = mats.get(&part.mat) else {
        return;
    };
    let base = mat.base_color.to_linear();
    let base = [base.red, base.green, base.blue, base.alpha];
    let tint = match condition {
        "Bleeding" => [0.45, 0.03, 0.025, 1.],
        "Ripped" => [0.17, 0.12, 0.095, 1.],
        "Repaired" => [1., 0.77, 0.51, 1.],
        _ => return,
    };
    let colors: Vec<[f32; 4]> = world
        .iter()
        .map(|&v| {
            let t = (1. - v.distance(*nearest) / 0.18).clamp(0., 1.);
            std::array::from_fn(|i| base[i].lerp(tint[i], t))
        })
        .collect();
    let mut mat = mat.clone();
    mat.base_color = Color::WHITE;
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    part.m = meshes.add(mesh);
    part.mat = mats.add(mat);
}

pub(crate) fn build(
    key: &str,
    action: &str,
    options: &BTreeMap<String, String>,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) -> Vec<Piece> {
    let opt = |label: &str| options.get(label).map(String::as_str).unwrap_or("");
    let resident = crate::town_species::for_placement(key);
    let human = include_bytes!("../../../assets/models/characters/villager/villager.glb").as_slice();
    let weapon = match key {
        "Pickup Axe" => Some("axe"),
        _ if key.starts_with("Workshop/Wardrobe/Weapons/") => None,
        "Pickup Staff" => Some("staff"),
        "Pickup Sword" => Some("sword"),
        "Pickup Bow" | "Workshop/Game/assets/longbow" => Some("bow"),
        _ if action == "Sword strike" => Some("sword"),
        _ if action == "Draw bow" => Some("bow"),
        _ => None,
    };
    let mut parts = if let Some(profile) = resident {
        if key == "Villager" {
            art::read(human, meshes, mats)
        } else if let Some(bytes) = profile.embedded_model {
            crate::town_species::load_model(bytes, meshes, mats)
        } else {
            model(key, meshes, mats)
        }
    } else if matches!(
        key,
        "Chair"
            | "Sofa"
            | "Bed"
            | "Bench"
            | "Pickup Bow"
            | "Workshop/Game/assets/longbow"
            | "Pickup Sword"
            | "Pickup Axe"
            | "Pickup Staff"
    ) {
        art::read(human, meshes, mats)
    } else {
        let mut fitted = model(gear_key(key), meshes, mats);
        if fitted.is_empty() {
            let slot = match key {
                "Pickup Helmet" => "helmet",
                "Pickup Chest" => "chest",
                "Pickup Legs" => "legs",
                "Pickup Boots" => "boots",
                "Pickup Gloves" => "gloves",
                _ => "",
            };
            if slot.is_empty() {
                return vec![];
            }
            fitted = art::read(include_bytes!("../../../assets/models/equipment/armor/armor.glb"), meshes, mats);
            fitted.retain(|p| p.name.split('_').nth(3) == Some(slot));
        }
        if fitted.is_empty()
            || !fitted
                .iter()
                .all(|p| p.name.starts_with("villager_") || p.name.starts_with("armor_"))
        {
            return vec![];
        }
        fn skin(p: &Piece) -> bool {
            let stem = p.name.splitn(4, '_').nth(3).unwrap_or("");
            stem.chars().all(|c| c.is_ascii_digit())
                || [
                    "Braided",
                    "Crop",
                    "CurlyBob",
                    "HighKnot",
                    "LionMane",
                    "LongPonytail",
                    "Mohawk",
                    "MonkTonsure",
                    "Pageboy",
                    "SideShave",
                    "SweptFringe",
                    "TwinBraids",
                    "Duelist",
                    "ForkedBeard",
                    "Handlebar",
                    "Horseshoe",
                    "Imperial",
                    "Pencil",
                    "Walrus",
                ]
                .iter()
                .any(|kind| stem.starts_with(kind))
        }
        if opt("Condition") != "" && opt("Condition") != "Intact" {
            let spot = match opt("Location") {
                "Right chest" => vec3(-0.145, 1.012, 0.25),
                "Abdomen" => vec3(0.025, 0.841, 0.25),
                "Left sleeve" => vec3(0.34, 1.034, 0.2),
                "Right sleeve" => vec3(-0.34, 1.034, 0.2),
                "Front" | "Crown" => vec3(0.12, 1.75, 0.25),
                "Band" | "Side" => vec3(-0.313, 1.47, 0.2),
                "Upper" => vec3(0.125, 0.97, -0.23),
                "Lower" => vec3(-0.123, 0.61, -0.23),
                "Left" | "Right" => {
                    let x = if opt("Location") == "Left" { 1. } else { -1. };
                    if key.contains("/Boots/") {
                        vec3(x * 0.132, 0.22, 0.14)
                    } else {
                        vec3(x * 0.34, 0.718, 0.2)
                    }
                }
                _ => vec3(0.145, 1.012, 0.25),
            };
            mark_condition(&mut fitted, opt("Condition"), spot, meshes, mats);
        }
        if fitted.iter().any(skin) {
            if matches!(opt("View"), "Outfit only" | "Pack only") {
                fitted.retain(|p| !skin(p));
            }
        } else if !matches!(opt("View"), "Outfit only" | "Pack only") {
            fitted.extend(art::read(human, meshes, mats));
        }
        let selected_pack = opt("Pack");
        let pack = match (key, selected_pack) {
            ("Pickup Backpack", _) | (_, "Backpack") => Some(crate::inventory::BACKPACK),
            ("Pickup Scout pack", _) | (_, "Scout pack") => Some(crate::inventory::SCOUT),
            ("Pickup Trail pack", _) | (_, "Trail pack") => Some(crate::inventory::TRAIL),
            ("Pickup Ranger pack", _) | (_, "Ranger pack") => Some(crate::inventory::RANGER),
            ("Pickup Porter pack", _) | (_, "Porter pack") => Some(crate::inventory::PORTER),
            _ => None,
        };
        if !matches!(selected_pack, "" | "No pack" | "Original gear") {
            fitted.extend(model(
                gear_key(&format!("Pickup {selected_pack}")),
                meshes,
                mats,
            ));
        }
        if let Some(pack) = pack {
            let mounts: &[(&str, usize)] = match opt("Attachments") {
                "Water cup" => &[("watercup", 23)],
                "Water" | "Canteen" => &[("canteen", crate::inventory::CANTEEN)],
                "Trail gear" => &[
                    ("canteen", crate::inventory::CANTEEN),
                    ("torch", crate::inventory::TORCH),
                ],
                "Fully loaded" => &[
                    ("canteen", crate::inventory::CANTEEN),
                    ("torch", crate::inventory::TORCH),
                    ("bedroll", crate::inventory::BEDROLL),
                ],
                _ => &[],
            };
            for (side, &(name, item)) in mounts.iter().enumerate() {
                let mut parts = model(&format!("Workshop/Game/assets/{name}"), meshes, mats);
                if let Some((lo, hi)) = bounds(&parts, meshes) {
                    let center = (lo + hi) * 0.5;
                    let socket = strap_transform(side, item, pack);
                    let scale = (0.24 / (hi - lo).max_element().max(0.01)).min(1.);
                    for p in &mut parts {
                        p.name = format!("mount_body_{}", p.name);
                        p.t.translation = (p.t.translation - center) * scale;
                        p.t.scale *= scale;
                        p.t = socket.mul_transform(p.t);
                    }
                    fitted.extend(parts);
                }
            }
        }
        fitted
    };

    if let Some(weapon) = weapon {
        let mut held = match weapon {
            "axe" => art::read(include_bytes!("../../../assets/models/equipment/axe/axe.glb"), meshes, mats),
            "sword" => art::read(include_bytes!("../../../assets/models/equipment/sword/sword.glb"), meshes, mats),
            "staff" => {
                let mut parts = crate::town_species::load_model(
                    include_bytes!("../../../assets/models/characters/goblin/goblin.glb"),
                    meshes,
                    mats,
                );
                parts.retain(|p| p.name.split('_').nth(1) == Some("staff"));
                parts
            }
            _ => {
                let tools = art::read(include_bytes!("../../../assets/models/equipment/longbow/longbow.glb"), meshes, mats);
                art::LootKit::preview_bow(&tools)
            }
        };
        for part in &mut held {
            part.name = format!("grip_{weapon}_{}", part.name);
        }
        parts.extend(held);
    }
    if matches!(action, "Riding" | "Mounted jump") {
        parts.extend(crate::town_species::load_model(
            include_bytes!("../../../assets/models/creatures/courser/courser.glb"),
            meshes,
            mats,
        ));
    } else if matches!(action, "Sitting" | "Seated") || key == "Bed" {
        let kind = match key {
            "Sofa" => "sofa_",
            "Bench" => "bench_",
            "Bed" => "bed_",
            _ => "chair_",
        };
        let mut chair = art::read(include_bytes!("../../../assets/models/kits/kit/kit.glb"), meshes, mats);
        chair.retain(|p| p.name.starts_with(kind));
        if kind != "bed_" {
            // Rigid lower-leg pieces hinge at the knee, above the front edge of the seat.
            for p in &mut parts {
                if matches!(p.name.split('_').nth(1), Some("legL" | "legR"))
                    && let Some((lo, hi)) = bounds(std::slice::from_ref(p), meshes)
                    && (lo.y + hi.y) * 0.5 < 0.345
                {
                    p.name.push_str("_shin");
                }
            }
        }
        parts.extend(chair);
    }
    parts
}

pub(crate) fn pose(parts: &[Piece], action: &str, seconds: f32) -> Vec<Transform> {
    let period = match action {
        "Walk" | "Walk equipped" | "Vault" | "Undead walk" => 1.,
        "Run" => 0.56,
        "Jump" | "Sword strike" | "Swing" | "Undead lunge" => 0.8,
        "Punch" => 0.6,
        "Mounted jump" => 1.1,
        "Draw bow" | "Hit reaction" => 1.5,
        _ => 1.4,
    };
    let u = (seconds / period).rem_euclid(1.);
    let h = if action == "Jump" {
        3. * u * (1. - u)
    } else {
        0.
    };
    let mut joints = match action {
        "Walk" | "Walk equipped" | "Undead walk" => ground_pose(seconds, u, 1., 0.),
        "Run" => ground_pose(seconds, u, 1., 1.),
        "Sleep" | "Sleeping" => sleeping_pose(seconds),
        "Crouch" | "Jump" => movement_pose(
            seconds,
            u,
            0.,
            0.,
            if action == "Crouch" { 1. } else { 0. },
            h,
            4. - 8. * u,
            0.,
            1.,
        ),
        _ => walk_pose(seconds, 0., 0.),
    };

    let mut root = Transform::from_translation(Vec3::Y * h);
    let mount = parts
        .iter()
        .position(|p| p.name.starts_with("courser_"))
        .map(|start| {
            let horse = &parts[start..];
            let clip = if action == "Mounted jump" {
                "Jump"
            } else {
                "Walk"
            };
            let frames = crate::town_fauna_art::library_animals::pose(
                horse,
                "Workshop/Game/assets/courser",
                clip,
                seconds,
            );
            let mut seat = Vec3::Y * 1.49;
            if let Some(i) = horse
                .iter()
                .position(|p| p.name.starts_with("courser_body_"))
            {
                seat = (frames[i].compute_matrix() * horse[i].t.compute_matrix().inverse())
                    .transform_point3(seat);
            }
            (start, frames, seat)
        });
    let mut wrist = Quat::IDENTITY;
    match action {
        "Vault" => vault_pose(&mut joints, u, vec3(0., 0.9, 0.)),
        "Swim" => swim_pose(&mut joints, u * TAU, 1., 1.),
        "Guard" => {
            wrist = guard_pose(&mut joints, (u * PI).sin(), wrist);
        }
        "Sword strike" | "Punch" | "Swing" | "Undead lunge" | "Attack" => {
            let weapon = if parts
                .iter()
                .any(|p| p.name.starts_with("grip_staff_") || p.name.starts_with("goblin_staff_"))
            {
                crate::inventory::STAFF
            } else if action == "Sword strike"
                || parts
                    .iter()
                    .any(|p| p.name.starts_with("grip_sword_") || p.name.contains("Sword"))
            {
                crate::inventory::SWORD
            } else {
                0
            };
            wrist = attack_pose(&mut joints, weapon, 1. - u, 0., 0.);
        }
        "Draw bow" => {
            let power = (u * PI).sin();
            joints[2].rotation = Quat::from_rotation_x(-FRAC_PI_2) * Quat::from_rotation_z(-0.5);
            joints[3].rotation =
                Quat::from_rotation_x(-1.22 + 0.55 * power) * Quat::from_rotation_z(0.84);
        }
        "Riding" | "Mounted jump" | "Riding pose" | "Sitting" | "Seated" | "Sitting pose" => {
            let bench = matches!(action, "Sitting" | "Seated" | "Sitting pose");
            joints = JOINTS.map(|(_, p)| Transform::from_translation(p));
            for (i, side) in [1., -1.].into_iter().enumerate() {
                joints[4 + i].translation.x = side * if bench { 0.15 } else { 0.345 };
                joints[4 + i].rotation = Quat::from_rotation_x(if bench { -1.53 } else { -0.32 })
                    * Quat::from_rotation_z(if bench { 0. } else { side * 0.29 });
                joints[2 + i].rotation =
                    Quat::from_rotation_x(-1.08) * Quat::from_rotation_z(-side * 0.33);
            }
            let lean = mount
                .as_ref()
                .map_or(0., |(_, _, seat)| (seat.y - 1.49).clamp(0., 1.));
            joints[0].rotation = Quat::from_rotation_x(0.065 + 0.31 * lean);
            if matches!(action, "Sitting" | "Seated") {
                root.translation.y = 0.59 - JOINTS[0].1.y;
                root.translation.z = 0.095;
            }
            if matches!(action, "Riding" | "Mounted jump") {
                root.translation =
                    mount.as_ref().map_or(Vec3::Y * 1.49, |(_, _, seat)| *seat) - JOINTS[0].1;
            }
        }
        "Sleep" | "Sleeping" | "Fallen" | "Collapse" => {
            let phase = if action == "Collapse" {
                (u * 2.).min(1.)
            } else {
                1.
            };
            root.translation.y = 0.22 * phase;
            if parts.iter().any(|p| p.name.starts_with("bed_")) {
                root.translation += vec3(0., 0.7, 0.83);
            }
            root.rotation = Quat::from_rotation_x(-FRAC_PI_2 * phase);
        }
        "Hit reaction" => {
            let recoil = (u * TAU).sin().max(0.).powi(2);
            root.rotation = Quat::from_rotation_x(0.24 * recoil);
            root.translation.z -= 0.12 * recoil;
        }
        "Undead walk" => {
            joints[0].rotation *= Quat::from_rotation_x(0.26);
            joints[1].translation += vec3(0., -0.06, 0.15);
            joints[1].rotation *= Quat::from_rotation_z(0.24 + (u * TAU).sin() * 0.10);
            for arm in &mut joints[2..4] {
                arm.translation.z += 0.12;
                arm.rotation *= Quat::from_rotation_x(-0.82);
            }
        }
        _ => {}
    }
    parts
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if ["chair_", "bed_", "bench_", "sofa_"]
                .iter()
                .any(|prefix| p.name.starts_with(prefix))
            {
                return p.t;
            }
            if let Some((start, frames, _)) = &mount
                && i >= *start
            {
                return frames[i - start];
            }
            if let Some(kind) = p
                .name
                .strip_prefix("grip_")
                .and_then(|s| s.split('_').next())
            {
                let joint = if kind == "bow" { 2 } else { 3 };
                if kind == "bow" && action == "Draw bow" {
                    let hand = joints[2].transform_point(vec3(0., -0.46, 0.));
                    let orient = Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_y(0.4);
                    return Transform::from_translation(hand)
                        .with_rotation(orient)
                        .mul_transform(p.t);
                }
                let grip = match kind {
                    "bow" => Transform::from_translation(vec3(0.09, -0.46, 0.08))
                        .with_rotation(carried_bow()),
                    "staff" => Transform::from_translation(-JOINTS[joint].1),
                    _ => Transform::from_xyz(-0.011, -0.465, 0.011)
                        .with_rotation(Quat::from_rotation_x(1.50)),
                };
                return root
                    .mul_transform(joints[joint])
                    .mul_transform(grip.with_rotation(wrist * grip.rotation))
                    .mul_transform(p.t);
            }
            let label = p.name.split('_').nth(1).unwrap_or("body");
            let label = if p.name.starts_with("goblin_staff_") {
                "armR"
            } else {
                crate::town_species::town_joint(label)
            };
            let j = JOINTS.iter().position(|(k, _)| *k == label).unwrap_or(0);
            let mut local = p.t;
            local.translation -= JOINTS[j].1;
            if p.name.ends_with("_shin") && matches!(action, "Sitting" | "Seated") {
                let pivot = Vec3::NEG_Y * 0.31;
                let q = Quat::from_rotation_x(1.47);
                local.translation = pivot + q * (local.translation - pivot);
                local.rotation = q * local.rotation;
            }
            if matches!(label, "hemL" | "hemR") {
                let i = usize::from(label == "hemR");
                let angle = if matches!(
                    action,
                    "Sitting"
                        | "Seated"
                        | "Sitting pose"
                        | "Riding"
                        | "Riding pose"
                        | "Mounted jump"
                ) {
                    -0.93
                } else {
                    (joints[4 + i].rotation.to_euler(EulerRot::XYZ).0.min(0.) * 0.73 - 0.06)
                        .max(-1.1)
                };
                let pivot = vec3(if i == 0 { 0.106 } else { -0.106 }, 0.644, 0.233) - JOINTS[0].1;
                local = Transform::from_translation(pivot)
                    .with_rotation(Quat::from_rotation_x(angle))
                    .mul_transform(local.with_translation(local.translation - pivot));
            }
            root.mul_transform(joints[j]).mul_transform(local)
        })
        .collect()
}

#[test]
fn preview_seat_preserves_hip_and_moves_legs() {
    let mut meshes = Assets::<Mesh>::default();
    let mut mats = Assets::<StandardMaterial>::default();
    let parts = build(
        "Villager",
        "Riding",
        &BTreeMap::new(),
        &mut meshes,
        &mut mats,
    );
    assert!(parts.iter().any(|p| p.name.starts_with("courser_")));
    let leg = parts
        .iter()
        .position(|p| p.name.starts_with("villager_legL_"))
        .unwrap();
    let base = pose(&parts, "Standing", 0.)[leg];
    let rider = pose(&parts, "Riding pose", 0.)[leg];
    let mounted = pose(&parts, "Riding", 0.)[leg];
    assert!(base.rotation.angle_between(rider.rotation) > 0.25);
    assert!((mounted.translation.y - rider.translation.y - 0.87).abs() < 0.13);
    let chair = build(
        "Villager",
        "Sitting",
        &BTreeMap::new(),
        &mut meshes,
        &mut mats,
    );
    assert!(chair.iter().any(|p| p.name.starts_with("chair_")));
    assert!(
        pose(&chair, "Sitting", 0.)
            .iter()
            .all(|p| p.translation.is_finite())
    );
}

#[test]
fn bow_and_seated_preview_use_local_anchors() {
    let mut meshes = Assets::default();
    let mut mats = Assets::default();
    let parts = build(
        "Pickup Bow",
        "Draw bow",
        &Default::default(),
        &mut meshes,
        &mut mats,
    );
    let bow: Vec<_> = parts
        .iter()
        .filter(|p| p.name.starts_with("grip_bow_"))
        .cloned()
        .collect();
    let (lo, hi) = bounds(&bow, &meshes).unwrap();
    assert!(((lo + hi) * 0.5).length() < 0.24);
    let parts = build(
        "Bench",
        "Sitting",
        &Default::default(),
        &mut meshes,
        &mut mats,
    );
    assert!(parts.iter().any(|p| p.name.ends_with("_shin")));
}
