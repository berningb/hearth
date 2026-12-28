use super::*;

// Reuse the kit's timber and the gatehouse's oak and iron swatches.
pub(super) fn prepare(models: &mut HashMap<String, Vec<Piece>>, meshes: &mut Assets<Mesh>) {
    let cube = meshes.add(Cuboid::default());
    let build = |name: &str, pieces: &mut Vec<Piece>| {
        let source = pieces.clone();
        if name == "fence" {
            pieces.clear();
        }
        let mut add = |label: &str, color: &str, pos: Vec3, size: Vec3| {
            let material = source
                .iter()
                .find(|p| p.name.contains(color))
                .unwrap_or(&source[0]);
            pieces.push(Piece {
                name: label.into(),
                m: cube.clone(),
                mat: material.mat.clone(),
                t: Transform::from_translation(pos).with_scale(size),
            });
        };
        if name == "gate" {
            for (side, label) in [(-1., "gate_left"), (1., "gate_right")] {
                for i in 0..5 {
                    let x = side * (0.105 + 0.197 * i as f32);
                    add(
                        label,
                        if i % 2 == 0 { "995f3a" } else { "885132" },
                        vec3(x, 1.47, 0.),
                        vec3(0.19, 2.82, 0.12),
                    );
                }
                for y in [0.46, 2.46] {
                    add(
                        label,
                        "41424a",
                        vec3(side * 0.51, y, 0.),
                        vec3(0.98, 0.13, 0.16),
                    );
                    for x in [0.17, 0.87] {
                        add(
                            label,
                            "73757b",
                            vec3(x * side, y, 0.),
                            Vec3::new(0.06, 0.06, 0.19),
                        );
                    }
                }
                add(
                    label,
                    "41424a",
                    vec3(side * 0.13, 1.22, 0.),
                    vec3(0.07, 0.26, 0.23),
                );
            }
        } else {
            // First two pieces are the rails, followed by the two terminal posts.
            for y in [0.34, 0.76] {
                add("rail", "8b5437", vec3(0., y, 0.), vec3(1., 0.13, 0.10));
            }
            for x in [-0.42, 0.42] {
                add("post", "dba56f", vec3(x, 0.49, 0.), vec3(0.16, 0.98, 0.16));
            }
        }
    };
    // A single braced leaf fits between two fixed posts at the fence rail heights.
    let oak = &models["fence"];
    let iron = &models["gate"];
    let mut gate = Vec::new();
    let mut timber = |label: &str, color: &str, at: Vec3, size: Vec3, roll: f32| {
        let source = oak
            .iter()
            .chain(iron)
            .find(|p| p.name.contains(color))
            .unwrap_or(&oak[0]);
        gate.push(Piece {
            name: label.into(),
            m: cube.clone(),
            mat: source.mat.clone(),
            t: Transform::from_translation(at)
                .with_scale(size)
                .with_rotation(Quat::from_rotation_z(roll)),
        });
    };
    for side in [-1., 1.] {
        timber(
            "jamb",
            "dba56f",
            vec3(side * 0.45, 0.51, 0.),
            vec3(0.10, 1.02, 0.14),
            0.,
        );
        timber(
            "gate_left",
            "8b5437",
            vec3(side * 0.34, 0.55, 0.),
            vec3(0.08, 0.67, 0.08),
            0.,
        );
    }
    for y in [0.34, 0.76] {
        timber(
            "gate_left",
            "8b5437",
            vec3(0., y, 0.),
            vec3(0.79, 0.13, 0.10),
            0.,
        );
        timber(
            "gate_left",
            "41424a",
            vec3(-0.33, y, 0.),
            vec3(0.15, 0.055, 0.116),
            0.,
        );
    }
    timber(
        "gate_left",
        "dba56f",
        vec3(0., 0.55, 0.),
        vec3(0.77, 0.072, 0.071),
        0.58,
    );
    timber(
        "gate_left",
        "41424a",
        vec3(0.33, 0.84, 0.),
        vec3(0.12, 0.052, 0.13),
        0.,
    );
    models.insert("fence gate".into(), gate);

    // A full-height grille keeps a clear sightline through the cell front.
    // Reuse gate iron and its lighter rivets, with oak sill and lintel.
    let mut bars = Vec::new();
    let mut add_bar = |swatch: &str, at: Vec3, size: Vec3| {
        let source = models["gate"].iter().chain(&models["fence"])
            .find(|p| p.name.contains(swatch)).unwrap_or(&models["gate"][0]);
        bars.push(Piece {
            name: format!("cell_{swatch}"),
            m: cube.clone(),
            mat: source.mat.clone(),
            t: Transform::from_translation(at).with_scale(size),
        });
    };
    for y in [0.09, 2.19] {
        add_bar("8b5437", vec3(0., y, 0.), vec3(1., 0.18, 0.22));
    }
    for x in [-0.4, -0.2, 0., 0.2, 0.4] {
        add_bar("41424a", vec3(x, 1.14, 0.), vec3(0.068, 1.92, 0.068));
        add_bar("73757b", vec3(x, 0.95, 0.), Vec3::splat(0.12));
    }
    add_bar("41424a", vec3(0., 0.95, 0.), vec3(1., 0.085, 0.09));
    models.insert("prison bars".into(), bars);
    build("fence", models.get_mut("fence").unwrap());
    build("gate", models.get_mut("gate").unwrap());
}

// Half rails terminate at the shared edge. A single post carries every branch.
pub(crate) fn arms(mask: u8) -> Vec<Transform> {
    let mut arms = Vec::new();
    for (i, &(x, z)) in palisade::STEPS.iter().enumerate() {
        if mask & (1 << i) == 0 {
            continue;
        }
        let end = vec3(x as f32, 0., z as f32) * 0.5;
        arms.push(
            Transform::from_translation(end * 0.5)
                .with_rotation(Quat::from_rotation_y((-end.z).atan2(end.x)))
                .with_scale(vec3(end.length(), 1., 1.)),
        );
    }
    if arms.len() == 1 {
        let outer = -arms[0].translation.normalize() * 0.25;
        arms.push(
            Transform::from_translation(outer)
                .with_rotation(Quat::from_rotation_y((-outer.z).atan2(outer.x)))
                .with_scale(vec3(0.5, 1., 1.)),
        );
    }
    arms
}

// Old paint strokes placed a two-cell mesh at *every* tile. Keep each anchor
// once. Never extend a dense stroke into a gap left by a previous deletion.
// Spaced runs have no predecessor one tile behind, so keep their second tile.
pub(crate) fn migrate(map: &mut Map) {
    use std::collections::HashSet;
    let key = |o: &Object, at: IVec2| {
        (
            at,
            o.group,
            o.level,
            o.mine_floor,
            o.half,
            o.elevation.to_bits(),
        )
    };
    let mut occupied: HashSet<_> = map
        .objects
        .iter()
        .filter(|o| matches!(o.kind.as_str(), "Fence" | "Fence Gate" | "Gate"))
        .flat_map(|o| {
            let n = if o.kind == "Gate" { 3 } else { 1 };
            let dir = if o.yaw % 2 == 0 { IVec2::X } else { IVec2::Y };
            (0..n).map(move |i| key(o, o.pos() + dir * i))
        })
        .collect();
    let original = occupied.clone();
    let mut extra = Vec::new();
    for o in &mut map.objects {
        if o.kind != "Fence" || !matches!((o.w, o.d), (2, 1) | (1, 2)) {
            continue;
        }
        let axis = ivec2(o.w - 1, o.d - 1);
        let end = o.pos() + axis;
        o.w = 1;
        o.d = 1;
        if !original.contains(&key(o, o.pos() - axis)) && occupied.insert(key(o, end)) {
            let mut tail = o.clone();
            tail.x = end.x;
            tail.z = end.y;
            extra.push(tail);
        }
    }
    // Append only so saved worker and storage indices stay valid.
    map.objects.extend(extra);
    for o in &mut map.plan.blueprints {
        if o.kind == "Fence" {
            o.w = 1;
            o.d = 1;
        }
    }
}

pub(super) fn spawn(c: &mut Commands, parent: Entity, parts: &[Piece], mask: u8, preview: bool) {
    let mut place = |p: &Piece, t: Transform| {
        let mut part = p.clone();
        part.t = t;
        let e = part.place(c, parent, Vec3::ZERO);
        if !preview {
            c.entity(e).insert(crate::hit::TownSurface::Scenery);
        }
    };
    let post = &parts[2];
    let mut center = post.t;
    center.translation.x = 0.;
    place(post, center);
    for (i, arm) in arms(mask).into_iter().enumerate() {
        if i == 1 && mask.count_ones() == 1 {
            let mut end = center;
            end.translation += arm.translation.normalize() * 0.42;
            place(post, end);
        }
        for rail in &parts[..2] {
            place(rail, arm.mul_transform(rail.t));
        }
    }
}

#[test]
fn fence_corners_share_post_and_stop_at_edges() {
    let mut map = Map::blank(16);
    let a = Object::at("Fence", 0, 0, 1);
    assert_eq!((a.w, a.d), (1, 1));
    map.objects.extend([
        a.clone(),
        Object::at("Fence", 1, 0, 1),
        Object::at("Fence", 0, 1, 0),
    ]);
    let mask = palisade::links(&map, &a);
    assert_eq!(mask, 5);
    assert_eq!(palisade::links(&map, &map.objects[1]), 16);
    for arm in arms(mask) {
        assert!(arm.transform_point(Vec3::NEG_X * 0.5).length() < 0.0001);
        let tip = arm.transform_point(Vec3::X * 0.5);
        assert!((tip.length() - 0.5).abs() < 0.0001);
    }
    map.objects.pop();
    map.objects.push(Object::at("Gate", -3, 0, 0));
    assert_eq!(palisade::links(&map, &a), 17);
    map.objects[2].level = 1;
    assert_eq!(palisade::links(&map, &a), 1);

    let mut old = Object::at("Fence", 0, 0, 0);
    old.w = 2;
    map.objects = vec![old.clone(), Object::at("Fence", 1, 1, 1)];
    migrate(&mut map);
    assert_eq!(map.objects.len(), 3);
    assert!(map.objects.iter().all(|o| (o.w, o.d) == (1, 1)));
    assert_eq!(palisade::links(&map, &map.objects[1]), 64);
}
