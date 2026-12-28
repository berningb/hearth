//! River eels use the same 30 Hz skinning matrices exported to Workshop.
//! One movable, non-blocking swimmer per habitat, independent of the fish schools.
use super::*;
use bevy::render::{
    mesh::Indices, render_asset::RenderAssetUsages, render_resource::PrimitiveTopology,
};
use serde::Deserialize;
#[cfg(test)]
const SCALE: f32 = 0.78;
pub(super) const SLOT: i32 = 7;
type Frame = [[f32; 12]; 14];
#[derive(Deserialize)]
struct Clip {
    frames: Vec<Frame>,
}
#[derive(Deserialize)]
struct Data {
    weights: std::collections::HashMap<String, Vec<(usize, usize, f32)>>,
    clips: Vec<Clip>,
    seconds: f32,
}
struct Vertex {
    p: Vec3,
    n: Vec3,
    bind: (usize, usize, f32),
}
pub(super) struct Rig {
    data: Data,
    vertices: Vec<Vertex>,
    mesh: Mesh,
    material: Handle<StandardMaterial>,
}
impl Rig {
    pub(super) fn load(mats: &mut Assets<StandardMaterial>) -> Self {
        let data: Data = serde_json::from_str(include_str!("../../../../assets/models/fishing/catches/eel/animation/eel-swim.json")).unwrap();
        let doc = gltf::Gltf::from_slice(include_bytes!("../../../../assets/models/fishing/catches/eel/eel.glb")).unwrap();
        let mut vertices = vec![];
        let mut colors = vec![];
        let mut indices = vec![];
        for node in doc.nodes() {
            let transform = Mat4::from_cols_array_2d(&node.transform().matrix());
            let src = node.mesh().unwrap();
            let prim = src.primitives().next().unwrap();
            let color = prim.material().pbr_metallic_roughness().base_color_factor();
            let r = prim.reader(|_| doc.blob.as_deref());
            let start = vertices.len() as u32;
            let weights = &data.weights[node.name().unwrap()];
            for ((p, n), &bind) in r
                .read_positions()
                .unwrap()
                .zip(r.read_normals().unwrap())
                .zip(weights)
            {
                vertices.push(Vertex {
                    p: transform.transform_point3(Vec3::from_array(p)),
                    n: transform.transform_vector3(Vec3::from_array(n)),
                    bind,
                });
                colors.push(color);
            }
            assert_eq!(vertices.len() - start as usize, weights.len());
            if let Some(idx) = r.read_indices() {
                indices.extend(idx.into_u32().map(|i| start + i));
            } else {
                indices.extend(start..vertices.len() as u32);
            }
        }
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_indices(Indices::U32(indices));
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vertices.iter().map(|v| v.p.to_array()).collect::<Vec<_>>(),
        );
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_NORMAL,
            vertices.iter().map(|v| v.n.to_array()).collect::<Vec<_>>(),
        );
        let material = mats.add(StandardMaterial {
            perceptual_roughness: 0.84,
            ..default()
        });
        Self {
            data,
            vertices,
            mesh,
            material,
        }
    }
    fn frame(&self, k: usize, t: f32) -> Frame {
        let frames = &self.data.clips[k].frames;
        frames[((t / self.data.seconds * frames.len() as f32) as usize) % frames.len()]
    }
    fn skin(&self, mesh: &mut Mesh, frame: &Frame) {
        let transforms = frame.map(|a| {
            Mat4::from_cols(
                vec4(a[0], a[4], a[8], 0.),
                vec4(a[1], a[5], a[9], 0.),
                vec4(a[2], a[6], a[10], 0.),
                vec4(a[3], a[7], a[11], 1.),
            )
        });
        let mut positions = Vec::with_capacity(self.vertices.len());
        let mut normals = Vec::with_capacity(self.vertices.len());
        for v in &self.vertices {
            let (i, j, w) = v.bind;
            let a = transforms[i];
            let b = transforms[j];
            positions.push(
                a.transform_point3(v.p)
                    .lerp(b.transform_point3(v.p), w)
                    .to_array(),
            );
            normals.push(
                a.transform_vector3(v.n)
                    .lerp(b.transform_vector3(v.n), w)
                    .normalize_or_zero()
                    .to_array(),
            );
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    }
}
pub(super) struct Eel {
    pub(super) entity: Entity,
    mesh: Handle<Mesh>,
    home: Vec2,
    pos: Vec2,
    level: i32,
    yaw: f32,
    clip: usize,
    elapsed: f32,
    last: Frame,
    from: Frame,
    wait: f32,
    pub(super) bite_delay: f32,
    escape: Vec2,
    pub(super) key: [i32; 3],
    stats: FishStats,
}
// Enclose every pose, including the swinging tail, in a water-only square.
pub(super) fn clear(m: &Map, pos: Vec2, h: i32) -> bool {
    let lo = (pos - Vec2::splat(0.83)).floor().as_ivec2();
    let hi = (pos + Vec2::splat(0.83)).floor().as_ivec2();
    (lo.x..=hi.x).all(|x| {
        (lo.y..=hi.y).all(|y| {
            let p = ivec2(x, y);
            wet(m, p, h) && m.water_depth(p) >= 2
        })
    })
}
pub(super) fn sites(m: &Map, water: &[(IVec2, i32)]) -> Vec<(IVec2, i32)> {
    let mut result:Vec<_>=m.objects.iter().filter(|o|super::placed_eel(m,o)).map(|o|(o.pos(),m.tile(o.x,o.z).height)).collect();
    result.sort_by_key(|(p,_)|(p.x,p.y));result.dedup();
    let mut choices = water.to_vec();
    choices.sort_by_key(|(p, _)| crate::town_land::scatter(p.x, p.y));
    for (cell, h) in choices {
        let center = cell.as_vec2() + Vec2::splat(0.5);
        if result
            .iter()
            .any(|(other, _): &(IVec2, i32)| (*other - cell).length_squared() < 81)
            || !clear(m, center, h)
            || river::occupied(m, cell, h)
        {
            continue;
        }
        result.push((cell, h));
        if result.len() >= 10 {
            break;
        }
    }
    result
}
pub(super) fn spawn(
    c: &mut Commands,
    m: &Map,
    water: &[(IVec2, i32)],
    rig: &Rig,
    meshes: &mut Assets<Mesh>,
) -> Vec<Eel> {
    let native = sites(m, water)
        .into_iter()
        .map(|(p,h)| (p,h,Catch {key:[p.x,p.y,SLOT], item:FISH}));
    spawn_at(c,m,native,rig,meshes)
}
pub(super) fn spawn_at(c:&mut Commands,m:&Map,fish:impl Iterator<Item=(IVec2,i32,Catch)>,rig:&Rig,meshes:&mut Assets<Mesh>)->Vec<Eel>{
    fish.enumerate()
        .filter_map(|(i, (cell, level, catch))| {
            let key = catch.key;
            let stats = catch.stats_at(m);
            if m.caught.contains(&key) {
                return None;
            }
            let pos = cell.as_vec2() + Vec2::splat(0.5);
            let yaw =
                (cell.x as f32 * 2.51 + cell.y as f32 * 0.64).rem_euclid(std::f32::consts::TAU);
            let clip = i % 2;
            let elapsed = (i as f32 * 1.37) % rig.data.seconds;
            let last = rig.frame(clip, elapsed);
            let mut mesh = rig.mesh.clone();
            rig.skin(&mut mesh, &last);
            let mesh = meshes.add(mesh);
            let entity = c
                .spawn((
                    TownRoot,
                    WaterCreature("Eel"),
                    catch, stats,
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(rig.material.clone()),
                    Visibility::Inherited,
                    Transform::from_xyz(pos.x, level as f32 * 0.25 - 0.19, pos.y)
                        .with_rotation(Quat::from_rotation_y(yaw))
                        .with_scale(Vec3::splat(catch.model_scale_at(m))),
                ))
                .id();
            Some(Eel {
                entity,
                mesh,
                home: pos,
                pos,
                level,
                yaw,
                clip,
                elapsed,
                last,
                from: last,
                wait: 0.,
                bite_delay: 0.,
                escape: Vec2::ZERO,
                key,
                stats,
            })
        })
        .collect()
}
impl Eel {
    pub(super) fn refresh_growth(&mut self, m: &Map, tr: &mut Transform) -> Option<FishStats> {
        let catch = Catch { key: self.key, item: FISH };
        let stats = catch.stats_at(m);
        if stats == self.stats || m.caught.contains(&self.key) { return None; }
        self.stats = stats;
        tr.scale = Vec3::splat(catch.scale_for(stats));
        Some(stats)
    }

    fn change(&mut self, clip: usize) {
        self.from = self.last;
        self.clip = clip;
        self.elapsed = 0.;
    }
    fn step(&mut self, m: &Map, dt: f32, now: f32, scare: Option<Vec2>) {
        if let Some(at) = scare
            && self.clip != 2
        {
            self.escape = (self.pos - at).normalize_or(Vec2::X);
            self.change(2);
        }
        self.elapsed += dt;
        if self.elapsed >= 4. {
            self.change(if self.clip == 0 { 1 } else { 0 });
        }
        let delta = self.home - self.pos;
        let wave = now * 0.61 + self.home.x;
        let burst = self.clip == 2;
        let speed = match self.clip {
            0 => 0.34,
            1 => 0.74,
            _ => 0.48 + 1.45 * (self.elapsed * std::f32::consts::FRAC_PI_4).sin().powi(4),
        };
        let dir = if burst && self.elapsed < 2.7 {
            self.escape
        } else {
            delta * 0.48 + vec2(wave.cos(), wave.sin())
        };
        let angle = dir.x.atan2(dir.y) - self.yaw;
        let turn = if burst { 5.6 } else { 2.3 } * dt;
        self.yaw += angle.sin().atan2(angle.cos()).clamp(-turn, turn);
        let ahead = |a: f32| vec2(a.sin(), a.cos());
        let next = self.pos + ahead(self.yaw) * speed * dt;
        if clear(m, next, self.level) {
            self.pos = next;
        } else {
            let sign = if clear(m, self.pos + ahead(self.yaw + 1.0) * 0.15, self.level) {
                1.
            } else {
                -1.
            };
            self.yaw += sign * 4.0 * dt;
            self.escape = ahead(self.yaw + sign);
        }
    }
    fn follow_lure(&mut self, m: &Map, dt: f32, target: Vec2, hooked: bool) {
        let clip = if hooked { 2 } else { 1 };
        if clip != self.clip {
            self.change(clip);
        }
        self.elapsed += dt;
        let movement = super::lure_velocity(self.pos, target, hooked) * dt;
        let next = self.pos + movement;
        let next = [next, vec2(next.x, self.pos.y), vec2(self.pos.x, next.y)]
            .into_iter()
            .find(|&position| clear(m, position, self.level))
            .unwrap_or(self.pos);
        let travel = next - self.pos;
        if travel.length_squared() > 1.0e-8 {
            let angle = travel.x.atan2(travel.y) - self.yaw;
            self.yaw += angle.sin().atan2(angle.cos()).clamp(-8. * dt, 8. * dt);
        }
        self.pos = next;
    }

    pub(super) fn return_at(&mut self, at:Vec2, dir:Vec2, tr:&mut Transform) {
        self.pos = at;
        self.escape = dir;
        self.yaw = dir.x.atan2(dir.y);
        self.change(2);
        self.elapsed = 1.6;
        tr.translation = vec3(at.x, self.level as f32 * 0.25 - 0.19, at.y);
        tr.rotation = Quat::from_rotation_y(self.yaw);
    }
    pub(super) fn update(
        &mut self,
        m: &Map,
        rig: &Rig,
        now: f32,
        dt: f32,
        prey: Option<Vec2>,
        scare: Option<Vec2>,
        lure: Option<(Catch, Vec3, bool)>,
        meshes: &mut Assets<Mesh>,
        tr: &mut Transform,
    ) {
        if m.caught.contains(&self.key) {
            return;
        }
        if let Some((catch, target, hooked)) = lure.filter(|(catch, _, _)| catch.key == self.key) {
            let target = if hooked { target.xz() } else {
                catch.approach(m, self.pos, target.xz(), self.level).unwrap_or(self.pos)
            };
            self.follow_lure(m, dt, target, hooked);
        } else if let Some(target) = prey {
            self.follow_lure(m, dt, target, true);
        } else {
            let rest = scare.is_none() && crate::town_fauna::creatures::aquatic_sleep(m,self.key);
            self.step(m, if rest {dt*0.04} else {dt}, now, scare);
        }
        tr.translation = vec3(
            self.pos.x,
            self.level as f32 * 0.25 - 0.19 + 0.012 * (now * 1.7).sin(),
            self.pos.y,
        );
        tr.rotation = Quat::from_rotation_y(self.yaw);
        self.wait -= dt;
        if self.wait > 0. {
            return;
        }
        self.wait = (self.wait + 1. / 30.).max(0.);
        self.last = rig.frame(self.clip, self.elapsed);
        let t = (self.elapsed / 0.24).min(1.);
        if t < 1. {
            for (row, old) in self.last.iter_mut().zip(self.from) {
                for (v, u) in row.iter_mut().zip(old) {
                    *v = u + (*v - u) * t;
                }
            }
        }
        if let Some(mesh) = meshes.get_mut(&self.mesh) {
            rig.skin(mesh, &self.last);
        }
    }
    pub(super) fn level(&self) -> i32 {
        self.level
    }
    pub(super) fn pos(&self) -> Vec2 {
        self.pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eel_swims_three_clips_inside_real_water_and_avoids_dry_maps() {
        assert!(sites(&Map::blank(24), &[]).is_empty());
        let rig = Rig::load(&mut Assets::default());
        assert_eq!(rig.data.clips.len(), 3);
        for clip in &rig.data.clips {
            assert_eq!(clip.frames.len(), 120);
            assert_ne!(clip.frames[0], clip.frames[14]);
        }
        let mut mesh = rig.mesh.clone();
        for k in 0..3 {
            assert_eq!(rig.frame(k, 0.), rig.frame(k, 4.));
            for frame in &rig.data.clips[k].frames {
                rig.skin(&mut mesh, frame);
                for a in mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap()
                {
                    let v = Vec3::from_array(*a) * SCALE;
                    assert!(v.is_finite() && v.xz().length() < 0.77 && v.y.abs() < 0.17);
                }
            }
        }
        let m = Map::generate(64, 42, 2, [100; 5]);
        let water: Vec<_> = (-32..32)
            .flat_map(|x| (-32..32).map(move |y| ivec2(x, y)))
            .filter_map(|p| {
                let t = m.tile(p.x, p.y);
                (t.kind == "Water").then_some((p, t.height))
            })
            .collect();
        let mut world = World::new();
        let mut meshes = Assets::default();
        let mut eels = spawn(&mut world.commands(), &m, &water, &rig, &mut meshes);
        world.flush();
        assert!(!eels.is_empty());
        let e = &mut eels[0];
        assert_eq!(world.get::<Catch>(e.entity).unwrap().label(), "Catch eel");
        let mut seen = [false; 3];
        let mut far = 0f32;
        for i in 0..900 {
            let at = (i == 345).then_some(e.pos + Vec2::X);
            e.step(&m, 1. / 30., i as f32 / 30., at);
            seen[e.clip] = true;
            far = far.max(e.pos.distance(e.home));
            assert!(clear(&m, e.pos, e.level));
        }
        assert!(seen.into_iter().all(|v| v) && far > 0.4);
    }
}

#[cfg(test)]
#[test]
fn custom_eel_requires_room_and_survives_reload(){
 let mut m=Map::blank(24);
 let o=crate::town::Object::at(crate::town_fauna::EEL,2,1,0);
 assert!(!super::placed_eel(&m,&o));
 for x in -3..6{for z in -3..6{let t=m.cell(ivec2(x,z));t.kind="Water".into();t.depth=5;}}
 assert!(super::placed_eel(&m,&o));m.objects.push(o);
 let mut m:Map=serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
 assert_eq!(sites(&m,&[]),vec![(ivec2(2,1),0)]);
 m.objects.clear();assert!(sites(&m,&[]).is_empty());
}
