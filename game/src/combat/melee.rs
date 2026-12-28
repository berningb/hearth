use super::*;

pub fn pick(
    picker: &hit::HitTest,
    fighters: &[Fighter; COUNT],
    camera: &Camera,
    view: &GlobalTransform,
    window: &Window,
    scripted: Option<Vec3>,
) -> Option<hit::Hit> {
    let screen = match scripted {
        Some(point) => camera.world_to_viewport(view, point).ok()?,
        None => window.cursor_position()?,
    };
    let ray = camera.viewport_to_world(view, screen).ok()?;
    pick_ray(picker, fighters, ray)
}

fn pick_ray(picker: &hit::HitTest, fighters: &[Fighter; COUNT], ray: Ray3d) -> Option<hit::Hit> {
    let hit = picker.first_matching(1, ray, f32::INFINITY, |owner| {
        fighters[owner].active && fighters[owner].hp > 0
    })?;
    picker
        .scenery(ray, ray.origin.distance(hit.point))
        .is_none()
        .then_some(hit)
}

pub fn in_reach(player: &Fighter, point: Vec3) -> bool {
    let reach = match player.weapon {
        0 => 1.62,
        2 => 1.69,
        3 => 1.04,
        _ => return false,
    };
    let offset = point - (player.p + Vec3::Y);
    offset.length_squared() <= reach * reach
        && player.dir().dot(offset.with_y(0.).normalize_or_zero()) > 0.55
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{ecs::system::SystemState, render::primitives::Aabb};

    #[test]
    fn reach_depends_on_the_weapon_and_the_point_struck() {
        let mut player = Fighter::new(0.);
        player.yaw = 0.;
        let limb = vec3(0., 1., 1.4);
        player.weapon = 0;
        assert!(in_reach(&player, limb));
        assert!(!in_reach(&player, vec3(0., 1., 2.)));
        assert!(!in_reach(&player, vec3(0., 1., -1.)));
        player.weapon = 3;
        assert!(!in_reach(&player, limb));
        assert!(in_reach(&player, vec3(0., 1., 0.8)));
        player.weapon = 1;
        assert!(!in_reach(&player, limb));
    }

    #[test]
    fn cursor_selects_the_visible_limb_through_a_corpse_but_not_a_wall() {
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let cube = meshes.add(Cuboid::default());
        world.insert_resource(meshes);
        let mut fighters = std::array::from_fn::<_, COUNT, _>(|_| Fighter::new(0.));
        fighters[1].hp = 0;
        fighters[2].active = false;
        for (owner, joint, z) in [(1, 0, 1.), (2, 3, 3.), (3, 6, 5.), (4, 1, 7.)] {
            let bone = world.spawn(art::Part(owner, joint)).id();
            world.spawn((
                Mesh3d(cube.clone()),
                ChildOf(bone),
                GlobalTransform::from_translation(Vec3::Z * z),
                InheritedVisibility::VISIBLE,
                Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5)),
            ));
        }
        let mut state = SystemState::<hit::HitTest>::new(&mut world);
        let ray = Ray3d::new(Vec3::ZERO, Dir3::Z);
        let picker = state.get(&world);
        let h = pick_ray(&picker, &fighters, ray).unwrap();
        assert_eq!((h.owner, h.joint), (3, 6));
        assert!((h.point.z - 4.5).abs() < 0.001);
        assert!(pick_ray(&picker, &fighters, Ray3d::new(Vec3::X, Dir3::Z)).is_none());
        let prop = world.spawn_empty().id();
        world.spawn((
            Mesh3d(cube),
            ChildOf(prop),
            GlobalTransform::from_translation(Vec3::Z * 2.),
            InheritedVisibility::VISIBLE,
            Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5)),
            art::Solid,
        ));
        assert!(pick_ray(&state.get(&world), &fighters, ray).is_none());
    }
}
