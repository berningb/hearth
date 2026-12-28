use crate::art::Part;
use bevy::{
    ecs::system::SystemParam,
    math::bounding::{Aabb3d, RayCast3d},
    prelude::*,
    render::primitives::Aabb,
};

#[derive(Clone, Copy)]
pub struct Hit {
    pub owner: usize,
    pub point: Vec3,
    pub joint: usize,
    pub entity: Entity,
}

#[derive(Component, Clone, Copy, PartialEq)]
pub enum TownSurface {
    Shield,
    Ground,
    Scenery,
    Container(IVec2, i32, u64),
    Vegetation(Vec3, i32, u64),
    Actor(crate::town_health::Bone, Entity),
}

#[derive(SystemParam)]
pub struct HitTest<'w, 's> {
    meshes: Res<'w, Assets<Mesh>>,
    blueprints: Query<'w, 's, (
        &'static Mesh3d, &'static GlobalTransform, &'static InheritedVisibility,
        &'static Aabb, &'static crate::editor::BlueprintKey,
    )>,
    town: Query<
        'w,
        's,
        (
            &'static Mesh3d,
            &'static GlobalTransform,
            &'static InheritedVisibility,
            &'static Aabb,
            &'static TownSurface,
        ),
    >,
    pub(crate) river_finds: Query<'w, 's, (&'static crate::town_fish::river::Find, &'static InheritedVisibility)>,
    pub(crate) catches: Query<'w, 's, (&'static crate::town_fish::Catch, &'static GlobalTransform, &'static InheritedVisibility)>,
    animals: Query<'w, 's, &'static crate::town_fauna_art::PickRoot>,
    parents: Query<'w, 's, &'static ChildOf>,
    joints: Query<'w, 's, &'static Part>,
    pieces: Query<
        'w,
        's,
        (
            &'static Mesh3d,
            &'static ChildOf,
            &'static GlobalTransform,
            &'static InheritedVisibility,
            &'static Aabb,
            Has<crate::art::Solid>,
        ),
    >,
}

impl HitTest<'_, '_> {
    pub fn owner(&self, bone: Entity) -> usize {
        self.joints.get(bone).unwrap().0
    }
    pub fn cast(&self, ray: Ray3d) -> Option<Hit> {
        self.first_contact(1, ray, f32::INFINITY)
    }
    pub fn first_contact(&self, who: usize, ray: Ray3d, limit: f32) -> Option<Hit> {
        self.first_matching(who, ray, limit, |_| true)
    }
    pub fn first_matching(
        &self,
        who: usize,
        ray: Ray3d,
        limit: f32,
        eligible: impl Fn(usize) -> bool,
    ) -> Option<Hit> {
        let mut nearest = limit;
        let mut hit = None;
        self.trace(ray, who, None, |contact, start, _| {
            if start < nearest && eligible(contact.owner) {
                nearest = start;
                hit = Some(contact);
            }
        });
        hit
    }

    pub(crate) fn blueprint(&self, ray: Ray3d, mut limit: f32) -> Option<&crate::editor::BlueprintKey> {
        let mut hit = None;
        for (mesh, world, visible, bounds, key) in &self.blueprints {
            if visible.get()
                && let Some((near, _)) = self.span(ray, limit, mesh, world, bounds)
                && near < limit
            {
                limit = near;
                hit = Some(key);
            }
        }
        hit
    }

    pub fn town_surface(
        &self,
        ray: Ray3d,
        limit: f32,
        shooter: crate::town_health::Key,
    ) -> Option<(Vec3, TownSurface, f32)> {
        let mut nearest = limit;
        let mut hit = None;
        for (mesh, world, visible, bounds, surface) in &self.town {
            // Only the outward face guards. Flanking shots pass behind the board.
            if matches!(surface, TownSurface::Shield) && ray.direction.dot(*world.back()) >= -0.35 {
                continue;
            }
            if matches!(surface, TownSurface::Actor(b, _) if b.key == shooter) {
                continue;
            }
            if visible.get()
                && let Some((near, far)) = self.span(ray, nearest, mesh, world, bounds)
                && near <= nearest
            {
                nearest = near;
                hit = Some((ray.get_point(near), *surface, far - near));
            }
        }
        hit
    }

    // The animated joint or crate is between the mesh and its world root.
    pub fn fauna_hit(&self, ray: Ray3d) -> Option<(usize, f32)> {
        let mut best = 4096.;
        let mut result = None;
        for (mesh, parent, world, visible, bounds, _) in &self.pieces {
            if !visible.get() {
                continue;
            }
            let Ok(root) = self.parents.get(parent.parent()) else {
                continue;
            };
            let Ok(id) = self.animals.get(root.parent()) else {
                continue;
            };
            if let Some((d, _)) = self.span(ray, best, mesh, world, bounds)
                && d < best
            {
                best = d;
                result = Some((id.0, d));
            }
        }
        result
    }
    pub fn scenery(&self, ray: Ray3d, limit: f32) -> Option<Vec3> {
        let mut nearest = limit;
        let mut hit = None;
        for (mesh, _, world, visible, bounds, solid) in &self.pieces {
            if !solid || !visible.get() {
                continue;
            }
            if let Some((near, _)) = self.span(ray, nearest, mesh, world, bounds)
                && near <= nearest
            {
                nearest = near;
                hit = Some(ray.get_point(near));
            }
        }
        hit
    }

    // The camera may have selected the far side. Approach from the arrow's side.
    pub fn entry(&self, who: usize, bone: Entity, at: Vec3, dir: Vec3) -> (Vec3, f32) {
        let Ok(forward) = Dir3::new(dir) else {
            return (at, 0.);
        };
        let (u, v) = forward.any_orthonormal_pair();
        let mut spans = Vec::new();
        let mut best = (at, 0.);
        // Only shift a grazing contact, by at most one shaft radius.
        for offset in [Vec3::ZERO, u, -u, v, -v] {
            let ray = Ray3d::new(at + offset * 0.004 - *forward, forward);
            spans.clear();
            self.trace(ray, who, Some(bone), |_, start, end| {
                spans.push((start, end))
            });
            spans.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            let Some(&(start, mut end)) = spans.first() else {
                continue;
            };
            // Only touching or overlapping pieces contribute to penetration.
            for &(near, far) in &spans[1..] {
                if near > end + 0.0001 {
                    break;
                }
                end = end.max(far);
            }
            if end - start > best.1 {
                best = (ray.get_point(start), end - start);
            }
            if best.1 >= 0.01 {
                break;
            }
        }
        best
    }

    fn trace(
        &self,
        ray: Ray3d,
        who: usize,
        filter: Option<Entity>,
        mut visit: impl FnMut(Hit, f32, f32),
    ) {
        for (mesh, parent, world, visible, bounds, _) in &self.pieces {
            // Body and armor attach directly to bones 0..14. Weapons use holders.
            let entity = parent.parent();
            let Ok(&Part(person, joint @ 0..=13)) = self.joints.get(entity) else {
                continue;
            };
            if (person != who && !(who == 1 && person >= 2 && filter.is_none()))
                || filter.is_some_and(|e| e != entity)
                || !visible.get()
            {
                continue;
            }
            // Each body or armor mesh is a convex beveled piece.
            if let Some((near, far)) = self.span(ray, f32::INFINITY, mesh, world, bounds) {
                visit(
                    Hit {
                        owner: person,
                        point: ray.get_point(near),
                        joint,
                        entity,
                    },
                    near,
                    far,
                );
            }
        }
    }

    fn span(
        &self,
        ray: Ray3d,
        limit: f32,
        mesh: &Mesh3d,
        world: &GlobalTransform,
        bounds: &Aabb,
    ) -> Option<(f32, f32)> {
        let inverse = world.affine().inverse();
        let origin = inverse.transform_point3(ray.origin);
        let (dir, scale) = Dir3::new_and_length(inverse.transform_vector3(*ray.direction)).ok()?;
        let local = RayCast3d::new(origin, dir, limit * scale);
        let bounds = Aabb3d {
            min: bounds.min(),
            max: bounds.max(),
        };
        local.aabb_intersection_at(&bounds)?;
        let triangles = self.meshes.get(&mesh.0)?.triangles().ok()?;
        let mut near = f32::INFINITY;
        let mut far = 0.0_f32;
        for triangle in triangles {
            let Some(distance) = intersect(origin, *dir, triangle.vertices) else {
                continue;
            };
            // Compare in world units even when pieces have different scales.
            let distance = distance / scale;
            near = near.min(distance);
            far = far.max(distance);
        }
        near.is_finite().then_some((near, far))
    }
}

// Two-sided Möller–Trumbore intersection in mesh space.
fn intersect(origin: Vec3, dir: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (ab, ac) = (b - a, c - a);
    let p = dir.cross(ac);
    let det = ab.dot(p);
    if det.abs() <= f32::EPSILON * ab.length() * ac.length() {
        return None;
    }
    let offset = origin - a;
    let u = offset.dot(p) / det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = offset.cross(ab);
    let v = dir.dot(q) / det;
    let t = ac.dot(q) / det;
    (v >= 0.0 && u + v <= 1.0 && t >= 0.0).then_some(t)
}
