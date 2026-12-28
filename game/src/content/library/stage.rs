use super::*;
use crate::{
    art::Piece, library::Preview, town_fauna_art::library_animals as animals,
    town_land::library_people as people,
};
use bevy::render::mesh::MeshAabb;
type Models =
    std::collections::HashMap<usize, Vec<(Transform, Mesh3d, MeshMaterial3d<StandardMaterial>)>>;
pub(super) struct Stage {
    pub root: Entity,
    pub request: Preview,
    parts: Vec<Piece>,
    entities: Vec<Entity>,
    centers: Vec<Vec3>,
    time: f32,
    rig: bool,
    base: usize,
}
fn atlas(models: &Models, id: usize) -> Vec<Piece> {
    models
        .get(&id)
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, (t, m, mat))| Piece {
            name: i.to_string(),
            m: m.0.clone(),
            mat: mat.0.clone(),
            t: *t,
        })
        .collect()
}
fn id_for(name: &str) -> Option<usize> {
    let r = Icons::default().rect(name)?;
    Some((r.min.y as usize / TILE as usize) * COLS + r.min.x as usize / TILE as usize)
}
fn bounds(parts: &[Piece], meshes: &Assets<Mesh>, poses: &[Transform]) -> (Vec3, Vec3, Vec<Vec3>) {
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    let mut centers = vec![];
    for (p, t) in parts.iter().zip(poses) {
        let Some(b) = meshes.get(&p.m).and_then(|m| m.compute_aabb()) else {
            centers.push(t.translation);
            continue;
        };
        let center = t.transform_point(b.center.into());
        let h = Vec3::from(b.half_extents) * t.scale.abs();
        let size = (t.rotation * Vec3::X).abs() * h.x
            + (t.rotation * Vec3::Y).abs() * h.y
            + (t.rotation * Vec3::Z).abs() * h.z;
        centers.push(center);
        lo = lo.min(center - size);
        hi = hi.max(center + size);
    }
    (lo, hi, centers)
}
impl Stage {
    pub fn new(
        c: &mut Commands,
        req: &Preview,
        models: &Models,
        id: usize,
        meshes: &mut Assets<Mesh>,
        mats: &mut Assets<StandardMaterial>,
    ) -> Self {
        let a = req.action.as_str();
        let mut parts = if req.actor {
            people::build(&req.key, a, &req.options, meshes, mats)
        } else if req.animal {
            animals::build(&req.key, a, meshes, mats)
        } else {
            vec![]
        };
        let rig = !parts.is_empty();
        if !rig {
            let substitute = match (req.key.as_str(), a) {
                ("Wall", "Doorway") => Some("Door"),
                ("Wall", "Curtains" | "Window" | "Casement" | "Railing" | "Fence" | "Opening") => {
                    Some(a)
                }
                (_, "Logs") => Some("Log"),
                (_, "Sticks") => Some("Stick"),
                _ => None,
            };
            parts = atlas(models, substitute.and_then(id_for).unwrap_or(id));
            if parts.is_empty() {
                parts = atlas(models, id);
            }
        }
        if req.key == "Fence Gate" && a == "Open" {
            let pivot = Vec3::NEG_X * 0.395;
            let rotation = Quat::from_rotation_y(-1.52);
            for part in &mut parts {
                if part.t.scale.y > 1. { continue; } // fixed jambs
                part.t.translation = pivot + rotation * (part.t.translation - pivot);
                part.t.rotation = rotation * part.t.rotation;
            }
        }
        if crate::town_harvest::bush(&req.key) {
            use crate::town_harvest::{Fruit, SEEDLING_SCALE, YOUNG_SCALE};
            let variety = crate::town_harvest::variety(&req.key);
            // Build thumbnails already carry fruit. Start stage previews with bare foliage.
            if let Some(id) = id_for("Bush") { parts = atlas(models, id); }
            let size = match a {
                "Seedling" => SEEDLING_SCALE,
                "Young bush" => YOUNG_SCALE,
                _ => 1.,
            };
            for part in &mut parts {
                part.t.translation *= size;
                part.t.scale *= size;
            }
            let stage = match a {
                "Placed" if variety.is_some() => Fruit::Ripe,
                "Small berries" => Fruit::Small,
                "Growing berries" => Fruit::Growing,
                "Ripe berries" | "Ripe blueberries" | "Ripe blackberries" => Fruit::Ripe,
                _ => Fruit::Bare,
            };
            if stage != Fruit::Bare && let Some(core) = parts.iter().max_by(|a,b| a.t.scale.y.total_cmp(&b.t.scale.y)) {
                let scale = core.t.scale.y;
                let base = Transform::from_translation(core.t.translation - Vec3::Y * (0.35 * scale))
                    .with_scale(Vec3::splat(scale));
                let bytes: &[u8] = match (a, variety, stage) {
                    ("Ripe blueberries", _, _) | (_, Some(1), Fruit::Ripe) => include_bytes!("../../../assets/models/forage/blueberries/blueberries.glb"),
                    ("Ripe blackberries", _, _) | (_, Some(2), Fruit::Ripe) => include_bytes!("../../../assets/models/forage/blackberries/blackberries.glb"),
                    _ => include_bytes!("../../../assets/models/forage/berries/berries.glb"),
                };
                let berries = crate::art::read(bytes, meshes, mats);
                let berries = crate::town_land::berry_parts(stage, &berries, mats);
                for at in crate::town_land::berry_clusters(stage) {
                    for mut p in berries.iter().cloned() {
                        p.t = base.mul_transform(at).mul_transform(p.t);
                        parts.push(p);
                    }
                }
            }
        }
        let burning = a != "Placed" && matches!(req.key.as_str(), "Firepit" | "Fireplace");
        if burning {
            let (file, bytes): (_, &'static [u8]) = if req.key == "Fireplace" {
                ("fireplace.glb", include_bytes!("../../../assets/models/furnishings/fireplace/fireplace.glb"))
            } else {
                ("firepit.glb", include_bytes!("../../../assets/models/furnishings/firepit/firepit.glb"))
            };
            parts = crate::art::read(&crate::workshop::native(file, bytes), meshes, mats);
            for p in &parts { crate::town_fire::prepare(p, mats); }
        }
        let clearing = a == "Search" && crate::town_harvest::bush(&req.key);
        if clearing || req.key == crate::town_harvest::APPLE_TREE {
            use crate::town_harvest::{Fruit, SEEDLING_SCALE, YOUNG_SCALE};
            let prefix = if clearing { "bush_" } else { "tree_" };
            parts = crate::art::read(include_bytes!("../../../assets/models/kits/kit/kit.glb"), meshes, mats)
                .into_iter().filter(|p| p.name.starts_with(prefix)).collect();
            if clearing {
                parts = crate::town_land::brush_fall::pieces(&parts, meshes, mats);
            } else {
                let stage = match a {
                    "Seedling" | "Young tree" | "Mature tree" => Fruit::Bare,
                    "Small apples" => Fruit::Small,
                    "Growing apples" => Fruit::Growing,
                    _ => Fruit::Ripe,
                };
                if stage != Fruit::Bare {
                    let src = crate::art::read(include_bytes!("../../../assets/models/forage/apple/apple.glb"), meshes, mats);
                    let apples = crate::town_land::apple_parts(stage, &src, mats);
                    for at in crate::town_land::apple_clusters(stage) {
                        for mut p in apples.iter().cloned() {
                            p.t = at.mul_transform(p.t);
                            parts.push(p);
                        }
                    }
                }
                let size = 1.8 * match a { "Seedling" => SEEDLING_SCALE, "Young tree" => YOUNG_SCALE, _ => 1. };
                for p in &mut parts {
                    p.t.translation = p.t.translation * size - Vec3::Y * 1.9 * size;
                    p.t.scale *= size;
                }
            }
        }
        let base = parts.len();
        if matches!(a, "Loaded" | "Load crates")
            && let Some(i) = id_for("Crate")
        {
            for z in [-1., 1.] {
                for mut p in atlas(models, i) {
                    p.t = Transform::from_xyz(0., 0.7, z)
                        .with_scale(Vec3::splat(0.24))
                        .mul_transform(p.t);
                    parts.push(p);
                }
            }
        }
        let opt = |k: &str| req.options.get(k).map(String::as_str).unwrap_or("");
        if !rig && a == "Wind" && matches!(opt("Precipitation"), "Rain" | "Snow") {
            let rain = opt("Precipitation") == "Rain";
            let m = meshes.add(Cuboid::new(0.035, if rain { 0.32 } else { 0.055 }, 0.035));
            let mat = mats.add(StandardMaterial {
                base_color: if rain {
                    Color::srgb(0.47, 0.76, 1.)
                } else {
                    Color::WHITE
                },
                unlit: true,
                ..default()
            });
            for i in 0..58 {
                parts.push(Piece {
                    name: "weather".into(),
                    m: m.clone(),
                    mat: mat.clone(),
                    t: Transform::from_xyz(
                        (i as f32 * 7.34).sin() * 3.8,
                        0.,
                        (i as f32 * 2.18).cos() * 2.5,
                    ),
                });
            }
        }
        let rest: Vec<_> = parts.iter().map(|p| p.t).collect();
        let (mut lo, mut hi, centers) = bounds(&parts, meshes, &rest);
        if rig {
            for t in [0., 0.22, 0.44, 0.64, 0.84, 1.2] {
                let poses = if req.actor {
                    people::pose(&parts, a, t)
                } else {
                    animals::pose(&parts, &req.key, a, t)
                };
                let (l, h, _) = bounds(&parts, meshes, &poses);
                if t == 0. {
                    lo = l;
                    hi = h;
                } else {
                    lo = lo.min(l);
                    hi = hi.max(h);
                }
            }
        }
        let mut frame = Transform::IDENTITY;
        if lo.is_finite() && hi.is_finite() {
            let size = (hi - lo).max(Vec3::splat(0.001));
            let scale = if burning { 6.5 / size.max_element() } else if clearing { 3.4 } else if rig {
                8.0 / size.max_element()
            } else {
                match a {
                    "Drop" | "Fell" | "Break apart" | "Snap" | "Wheel fails"
                    | "Rear wheel fails" => 0.72,
                    _ => 0.99,
                }
            };
            let rotation = if rig {
                view().rotation * Quat::from_rotation_x(0.16) * Quat::from_rotation_y(-0.59)
            } else {
                Quat::IDENTITY
            };
            let rotation = if req.reverse {
                rotation * Quat::from_rotation_y(PI)
            } else {
                rotation
            };
            frame = Transform::from_translation(rotation * (-(lo + hi) * 0.5 * scale))
                .with_rotation(rotation)
                .with_scale(Vec3::splat(scale));
        }
        let layer = RenderLayers::layer(24);
        let root = c.spawn((frame, Visibility::Inherited, layer.clone())).id();
        if burning {
            crate::town_fire::spawn(c, root, &parts, req.key == "Fireplace", 0., true);
            parts.retain(|p| !crate::town_fire::moving(&p.name));
        }
        let mut entities = vec![];
        for (i, p) in parts.iter_mut().enumerate() {
            if matches!(a, "Lit" | "Unlit")
                && let Some(old) = mats.get(&p.mat)
            {
                let mut mat = old.clone();
                if a == "Lit" {
                    mat.emissive =
                        LinearRgba::rgb(1.8, 0.58, 0.045) * if i % 3 == 0 { 1. } else { 0.18 };
                } else {
                    mat.emissive = LinearRgba::BLACK;
                    mat.base_color = mat.base_color.darker(0.24);
                }
                p.mat = mats.add(mat);
            }
            let e = p.place(c, root, Vec3::ZERO);
            c.entity(e).insert(layer.clone());
            entities.push(e);
        }
        Self {
            root,
            request: req.clone(),
            parts,
            entities,
            centers,
            time: 0.,
            rig,
            base,
        }
    }
    pub fn animate(
        &mut self,
        query: &mut Query<&mut Transform>,
        dt: f32,
        meshes: &mut Assets<Mesh>,
    ) {
        self.time += dt.min(0.1);
        let t = self.time;
        let a = &self.request.action;
        let poses = if self.rig && self.request.actor {
            people::pose(&self.parts, a, t)
        } else if self.rig && self.request.animal {
            animals::deform(&self.parts, &self.request.key, a, t, meshes);
            animals::pose(&self.parts, &self.request.key, a, t)
        } else {
            vec![]
        };
        for (i, e) in self.entities.iter().enumerate() {
            if let Ok(mut tr) = query.get_mut(*e) {
                let next = poses.get(i).copied().unwrap_or_else(|| self.prop(i));
                if next.translation.is_finite()
                    && next.scale.is_finite()
                    && next.rotation.is_finite()
                {
                    *tr = next;
                }
            }
        }
    }
    fn prop(&self, i: usize) -> Transform {
        let mut tr = self.parts[i].t;
        let p = self.centers.get(i).copied().unwrap_or(tr.translation);
        let phase = self.time;
        let a = self.request.action.as_str();
        let k = self.request.key.as_str();
        if a == "Search" && crate::town_harvest::bush(k) {
            return crate::town_land::brush_fall::pose(i, &self.parts[i], (phase % 2.4 - 0.25).max(0.));
        }
        let u = (phase % 2.5 / 1.45).min(1.);
        let fall = u * u * (3. - 2. * u);
        let cycle = 0.5 - 0.5 * (phase * 2.65).cos();
        let opt = |k: &str| {
            self.request
                .options
                .get(k)
                .map(String::as_str)
                .unwrap_or("")
        };
        let side = if p.x < 0. { -1. } else { 1. };
        let f = i as f32;
        let hide = |tr: &mut Transform| tr.scale = Vec3::splat(0.00001);
        let spin = |tr: &mut Transform, pivot: Vec3, q: Quat| {
            tr.translation = pivot + q * (tr.translation - pivot);
            tr.rotation = q * tr.rotation;
        };
        match a {
            "Drop" | "Dropped" => {
                let v = if a == "Dropped" {
                    1.
                } else {
                    (u * 1.55).min(1.)
                };
                let y = if v < 0.7 {
                    4. - 6. * (v / 0.7).powi(2)
                } else {
                    -2. + 0.72 * ((v - 0.7) * PI / 0.3).sin()
                };
                spin(&mut tr, Vec3::ZERO, Quat::from_rotation_z(-1.25 * v));
                tr.translation.y += y;
            }
            "Wind" => {
                let strength = match opt("Wind strength") {
                    "Still air" => 0.,
                    "Breeze" => 0.07,
                    "Storm gusts" => 0.34,
                    _ => 0.16,
                };
                let axis = match opt("Wind direction") {
                    "Westward" => Vec3::Z,
                    "Southward" => Vec3::X,
                    "Northward" => Vec3::NEG_X,
                    _ => Vec3::NEG_Z,
                };
                if i >= self.base {
                    let speed = if opt("Precipitation") == "Rain" {
                        12.
                    } else {
                        2.
                    };
                    tr.translation.y = 4.6 - (phase * speed + f * 1.37) % 9.2;
                    tr.translation.x += strength * (phase + f).sin();
                } else {
                    spin(
                        &mut tr,
                        Vec3::NEG_Y * 3.,
                        Quat::from_axis_angle(
                            axis,
                            strength
                                * (0.55
                                    + (phase * 2.4).sin() * 0.46
                                    + (phase * 5. + p.y).sin() * 0.23),
                        ),
                    );
                }
            }
            "Fell" | "Clear" => {
                spin(
                    &mut tr,
                    Vec3::NEG_Y * 2.5,
                    Quat::from_rotation_z(-fall * FRAC_PI_2),
                );
                tr.translation.x -= 2. * fall;
                if a == "Clear" {
                    tr.scale *= 1. - fall * 0.999;
                }
            }
            "Cutaway" => {
                if p.y > 0.8 + cycle * 0.7 || p.z > 0.55 && p.y > -1.3 {
                    hide(&mut tr)
                }
            }
            "Low" => tr.scale.y *= 0.45,
            "Half width" => tr.scale.x *= 0.5,
            "Diagonal" => spin(&mut tr, Vec3::ZERO, Quat::from_rotation_y(FRAC_PI_4)),
            "Cut corner" | "Rounded corner" => {
                let bend = if a == "Cut corner" {
                    FRAC_PI_4
                } else {
                    FRAC_PI_2
                };
                spin(&mut tr, Vec3::ZERO, Quat::from_rotation_y(bend));
                tr.scale.x *= 0.79;
                tr.translation.z += p.x.abs() * 0.3;
            }
            "Open" | "Open & close" | "Slide open" | "Drawer" => {
                let amount = if a == "Open" { 1. } else { cycle };
                if matches!(k, "Window" | "Curtains" | "Casement") {
                    tr.translation.x += side * amount * 1.3;
                } else if a == "Drawer" {
                    if p.z >= 0. || i % 4 == 0 {
                        tr.translation.z += amount * 1.8;
                    }
                } else if matches!(k, "Cabinet" | "Closet" | "Door") {
                    if k == "Door" || p.z > 0. {
                        let d = if k == "Door" { -1. } else { side };
                        spin(
                            &mut tr,
                            vec3(d * 1.65, 0., 1.),
                            Quat::from_rotation_y(d * amount * 1.35),
                        );
                    }
                } else if p.y > 0.35 || self.base == 1 {
                    spin(
                        &mut tr,
                        vec3(0., 1., -1.5),
                        Quat::from_rotation_x(-amount * 1.25),
                    );
                }
            }
            "Snap" | "Break apart" | "Break glass" | "Broken" | "Broken blade" => {
                let v = if a.starts_with("Broken") { 1. } else { fall };
                let angle = f * 2.4 + 0.5;
                spin(
                    &mut tr,
                    p,
                    Quat::from_rotation_z(v * angle.sin() * 1.8)
                        * Quat::from_rotation_x(v * angle.cos()),
                );
                tr.translation += vec3(
                    angle.cos() * 1.9,
                    -2.5 - p.y + (1. - v) * 3.,
                    angle.sin() * 1.8,
                ) * v;
                tr.scale *= 1. - v * 0.38;
            }
            "Load crates" => {
                if i >= self.base {
                    tr.translation.y += 5. * (1. - fall);
                }
            }
            "Rolling" | "Wheel fails" | "Rear wheel fails" | "Broken wheel"
            | "Broken rear wheel" => {
                if k.ends_with("ironwheel") || p.y < 0. {
                    let rear = a.contains("rear") || a.contains("Rear");
                    if a == "Rolling" {
                        spin(
                            &mut tr,
                            vec3(p.x, -1., p.z.signum() * 1.55),
                            Quat::from_rotation_x(phase * 3.6),
                        );
                    } else if k.ends_with("ironwheel") || p.x > 0. && (p.z < 0.) == rear {
                        let v = if a.starts_with("Broken") { 1. } else { fall };
                        tr.translation.x += v * 2.;
                        spin(&mut tr, p, Quat::from_rotation_z(-1.3 * v));
                    }
                }
            }
            "Land flop" | "Return to water" => {
                spin(
                    &mut tr,
                    Vec3::ZERO,
                    Quat::from_rotation_z((phase * 9.).sin() * 0.7),
                );
                tr.translation.y += (phase * 5.).sin().abs() * 1.6;
                if a == "Return to water" {
                    tr.translation.y -= 3. * fall;
                }
            }
            "Lit" => tr.translation.y += (phase * 7.).sin() * 0.025,
            "Swing" | "Held" | "Worn" | "Walk equipped" | "Run" | "Guard" => {
                spin(
                    &mut tr,
                    Vec3::ZERO,
                    Quat::from_rotation_z((phase * 4.).sin() * 0.42),
                );
                tr.translation.y += (phase * 5.).sin() * 0.42;
            }
            _ => {}
        }
        tr
    }
}
