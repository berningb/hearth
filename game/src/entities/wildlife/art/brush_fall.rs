use super::*;

#[derive(Component)]
pub(super) struct Clearing(f32);

pub(crate) fn pieces(
    bush: &[Piece],
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) -> Vec<Piece> {
    let mut parts = bush.to_vec();
    let boards = art::read(include_bytes!("../../../../assets/models/construction/boards/boards.glb"), meshes, mats);
    let apple = art::read(include_bytes!("../../../../assets/models/forage/apple/apple.glb"), meshes, mats);
    let stick = boards
        .iter()
        .find(|p| p.name == "boards_stick_92542d_2")
        .unwrap();
    let leaves: Vec<_> = apple
        .iter()
        .filter(|p| p.name.ends_with("_11") || p.name.ends_with("_12"))
        .collect();
    for i in 0..17 {
        let mut p = if i < 3 {
            stick.clone()
        } else {
            leaves[i % 2].clone()
        };
        // Recenter existing pieces around their spin axes.
        p.t.translation -= if i < 3 {
            vec3(0.16, 0.046, 0.025)
        } else if p.name.ends_with("_11") {
            vec3(0.024, 0.138, 0.)
        } else {
            vec3(0.048, 0.15, 0.)
        };
        parts.push(p);
    }
    parts
}

pub(crate) fn pose(i: usize, p: &Piece, time: f32) -> Transform {
    if p.name.starts_with("bush_") {
        let u = (time / 0.47).clamp(0., 1.);
        let size = (1. - u.powi(3)).max(0.0001);
        return Transform::from_xyz(0.38 * u * u, 0., 0.)
            .with_rotation(Quat::from_rotation_z(-1.45 * u * u))
            .with_scale(Vec3::splat(size))
            .mul_transform(p.t);
    }
    let stick = p.name.starts_with("boards_");
    let f = i as f32;
    let angle = f * 2.4;
    let seed = (f * 0.618).fract();
    let u =
        ((time - 0.09 - 0.12 * seed) / if stick { 0.39 } else { 0.48 + 0.21 * seed }).clamp(0., 1.);
    let radius = (0.32 + 0.66 * seed) * (1. - (1. - u).powi(2));
    let y = 0.035 + (1. - u) * (0.32 + u * if stick { 0.65 } else { 1.48 });
    let size = if stick {
        0.45 + 0.3 * seed
    } else {
        3.4 + seed * 2.
    };
    let fade = (u * 7.).min(1.) * ((1.78 - time) * 5.).clamp(0., 1.);
    Transform::from_xyz(0.18 + radius * angle.cos(), y, radius * angle.sin())
        .with_rotation(
            Quat::from_rotation_y(angle + 2.5 * u)
                * Quat::from_rotation_x((1. - u) * if stick { 3. } else { 8. }),
        )
        .with_scale(Vec3::splat((size * fade).max(0.0001)))
        .mul_transform(p.t)
}

pub(super) fn animate(
    mut c: Commands,
    mut town: ResMut<Town>,
    land: Res<Landscape>,
    time: Res<Time>,
    mut effects: Query<(Entity, &mut Clearing, &Children)>,
    mut poses: Query<&mut Transform>,
) {
    let parts = &land.models["bush_clear"];
    if town.brush_fall.is_some()
        && let Some(tr) = town.brush_fall.take()
        && town.active
    {
        let root = c
            .spawn((TownRoot, tr, Visibility::Inherited, Clearing(0.)))
            .id();
        for (i, p) in parts.iter().enumerate() {
            let id = p.place(&mut c, root, Vec3::ZERO);
            c.entity(id).insert(pose(i, p, 0.));
        }
    }
    for (root, mut timer, children) in &mut effects {
        timer.0 += time.delta_secs();
        if timer.0 >= 1.78 || !town.active {
            c.entity(root).try_despawn();
            continue;
        }
        for (i, id) in children.iter().enumerate() {
            if let Ok(mut tr) = poses.get_mut(id) {
                *tr = pose(i, &parts[i], timer.0);
            }
        }
    }
}

#[test]
fn debris_settles_then_disappears() {
    let mut meshes = Assets::default();
    let mut mats = Assets::default();
    let bush: Vec<_> = art::read(include_bytes!("../../../../assets/models/kits/kit/kit.glb"), &mut meshes, &mut mats)
        .into_iter()
        .filter(|p| p.name.starts_with("bush_"))
        .collect();
    let parts = pieces(&bush, &mut meshes, &mut mats);
    assert_eq!(parts.len(), bush.len() + 17);
    for (i, p) in parts.iter().enumerate() {
        let rest = pose(i, p, 1.);
        if i < bush.len() {
            assert!(pose(i, p, 0.3).rotation != p.t.rotation);
            assert!(rest.scale.length() < 0.001);
        } else {
            assert_eq!(rest, pose(i, p, 1.5));
            assert!(rest.scale.length() > 0.1);
        }
        assert!(pose(i, p, 1.8).scale.length() < 0.001);
    }
}
