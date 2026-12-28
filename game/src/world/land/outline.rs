// Project the animated mesh into a small mask. Only pixels outside the union of
// the pieces get color, so the face, clothing, armor and hit flash stay intact.
use super::Villager;
use crate::{
    editor::Edit,
    hit::{HitTest, TownSurface},
    menu::Menu,
    town::Town,
    town_health, town_icons, viewer,
};
use bevy::{
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

#[derive(Component)]
pub(super) struct Rim;
const RED: [u8; 3] = [255, 67, 52];
const GREEN: [u8; 3] = [99, 255, 143];

fn color(hovered: bool, range: Option<bool>) -> Option<[u8; 3]> {
    match range {
        Some(true) => Some(GREEN),
        _ if hovered => Some(RED),
        _ => None,
    }
}

// Scan convert the projected triangle at pixel centers.
fn fill(mask: &mut [u8], width: usize, mut v: [Vec2; 3]) {
    v.sort_by(|a, b| a.y.total_cmp(&b.y));
    let [a, b, c] = v;
    let start = (a.y - 0.5).ceil() as usize;
    let end = ((c.y - 0.5).ceil() as usize).min(mask.len() / width);
    for y in start..end {
        let row = y as f32 + 0.5;
        let edge = |p: Vec2, q: Vec2| p.x + (row - p.y) * (q.x - p.x) / (q.y - p.y);
        let x = edge(a, c);
        let z = if row < b.y { edge(a, b) } else { edge(b, c) };
        let l = (((x.min(z) - 0.5).ceil() as usize).min(width)) + y * width;
        let r = (((x.max(z) - 0.5).ceil() as usize).min(width)) + y * width;
        mask[l..r].fill(1);
    }
}

fn halo(mask: &[u8], w: usize, rgb: [u8; 3], data: &mut [u8]) {
    data.fill(0);
    for i in 3 * w..mask.len() - 3 * w {
        if mask[i] == 0 {
            continue;
        }
        for offset in [1, w] {
            for edge in [i - offset, i + offset] {
                if mask[edge] != 0 {
                    continue;
                }
                for (idx, alpha) in [(edge, 166), (2 * edge - i, 85), (3 * edge - 2 * i, 32)] {
                    if mask[idx] == 0 && data[4 * idx + 3] < alpha {
                        data[4 * idx..4 * idx + 3].copy_from_slice(&rgb);
                        data[4 * idx + 3] = alpha;
                    }
                }
            }
        }
    }
}

pub(super) fn update(
    mut c: Commands,
    t: Res<Town>,
    edit: Res<Edit>,
    menu: Res<Menu>,
    win: Single<&Window>,
    scale: Res<UiScale>,
    camera: Single<
        (&Camera, &GlobalTransform),
        (
            With<Camera3d>,
            Without<viewer::PortraitCamera>,
            Without<town_icons::Studio>,
        ),
    >,
    picker: HitTest,
    actors: Query<(Entity, &Villager, &InheritedVisibility)>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, &GlobalTransform, &InheritedVisibility)>,
    meshes: Res<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut pool: Query<(Entity, &mut Node, &mut ImageNode), With<Rim>>,
    mut tris: Local<Vec<[Vec2; 3]>>,
    mut mask: Local<Vec<u8>>,
) {
    let mut slots = pool.iter_mut();
    if t.active
        && !menu.open
        && !t.items_open
        && !t.map.colony.open
        && !t.map.colony.storage.open
        && t.map.colony.waves.enabled
    {
        let (cam, view) = *camera;
        let player = edit.player.as_ref();
        let skip = player
            .and_then(|a| t.map.objects.get(a.index))
            .map(town_health::key)
            .unwrap_or((i32::MIN, 0, 0, false));
        let hover = win
            .cursor_position()
            .filter(|_| !t.over_ui)
            .and_then(|pos| cam.viewport_to_world(view, pos).ok())
            .and_then(|ray| picker.town_surface(ray, f32::INFINITY, skip))
            .and_then(|(point, s, _)| {
                if let TownSurface::Actor(b, _) = s {
                    Some((b.key, point))
                } else {
                    None
                }
            });
        let Some(size) = cam.logical_viewport_size() else {
            return;
        };
        let vp = cam.clip_from_view() * view.compute_matrix().inverse();
        for (root, v, visible) in &actors {
            if !visible.get() {
                continue;
            }
            let key = (v.key.0, v.key.1, v.key.2, false);
            let aim = hover.filter(|(k, _)| *k == key).map(|(_, point)| point);
            let hovered = aim.is_some();
            if !hovered && player.is_none() {
                continue;
            }
            let Some(o) = t
                .map
                .objects
                .iter()
                .find(|o| o.undead() && town_health::key(o) == key && !o.dead())
            else {
                continue;
            };
            let Some(rgb) = color(
                hovered,
                player.map(|p| p.can_reach_zombie(&t, o, aim, &picker)),
            ) else {
                continue;
            };
            tris.clear();
            let mut lo = Vec2::splat(f32::INFINITY);
            let mut hi = -lo;
            for id in children.iter_descendants(root) {
                let Ok((mesh, world, vis)) = parts.get(id) else {
                    continue;
                };
                if !vis.get() {
                    continue;
                }
                let Some(faces) = meshes.get(&mesh.0).and_then(|m| m.triangles().ok()) else {
                    continue;
                };
                let m = vp * world.compute_matrix();
                for face in faces {
                    let points = face.vertices.map(|p| {
                        let q = m * p.extend(1.);
                        (q.xy() / q.w * vec2(0.5, -0.5) + Vec2::splat(0.5)) * size
                    });
                    for pt in points {
                        lo = lo.min(pt);
                        hi = hi.max(pt);
                    }
                    tris.push(points);
                }
            }
            if tris.is_empty() || hi.min_element() < 0. || lo.x >= size.x || lo.y >= size.y {
                continue;
            }
            let step = ((hi - lo).max_element() / 320.).max(1.);
            let origin = lo.floor() - Vec2::splat(4. * step);
            let dims = (((hi - origin) / step).ceil().as_uvec2() + UVec2::splat(19)) / 16 * 16;
            let count = (dims.x * dims.y) as usize;
            mask.clear();
            mask.resize(count, 0);
            for tri in tris.iter() {
                fill(&mut mask, dims.x as usize, tri.map(|p| (p - origin) / step));
            }
            let node = Node {
                position_type: PositionType::Absolute,
                left: Val::Px(origin.x / scale.0),
                top: Val::Px(origin.y / scale.0),
                width: Val::Px(dims.x as f32 * step / scale.0),
                height: Val::Px(dims.y as f32 * step / scale.0),
                ..default()
            };
            let mut slot = slots.next();
            if let Some((_, n, img)) = slot.as_mut() {
                **n = node.clone();
                if let Some(image) = images.get_mut(&img.image)
                    && image.size() == dims
                {
                    halo(&mask, dims.x as usize, rgb, image.data.as_mut().unwrap());
                    continue;
                }
            }
            let mut data = vec![0; count * 4];
            halo(&mask, dims.x as usize, rgb, &mut data);
            let handle = images.add(Image::new(
                Extent3d {
                    width: dims.x,
                    height: dims.y,
                    ..default()
                },
                TextureDimension::D2,
                data,
                TextureFormat::Rgba8UnormSrgb,
                default(),
            ));
            if let Some((_, _, mut img)) = slot {
                img.image = handle;
            } else {
                c.spawn((
                    Rim,
                    node,
                    ImageNode::new(handle),
                    bevy::ui::FocusPolicy::Pass,
                    GlobalZIndex(-1),
                ));
            }
        }
    }
    for (id, _, _) in slots {
        c.entity(id).despawn();
    }
}

#[test]
fn only_hovered_unreachable_targets_are_red() {
    assert_eq!(color(true, Some(true)), Some(GREEN));
    assert_eq!(color(true, Some(false)), Some(RED));
    assert_eq!(color(true, None), Some(RED));
    assert_eq!(color(false, Some(true)), Some(GREEN));
    assert_eq!(color(false, Some(false)), None);
    assert_eq!(color(false, None), None);
}

#[test]
fn mask_keeps_interior_clear() {
    let mut mask = vec![0; 256];
    fill(&mut mask, 16, [vec2(4., 4.), vec2(12., 4.), vec2(4., 12.)]);
    let mut data = vec![0; 1024];
    halo(&mask, 16, GREEN, &mut data);
    assert_eq!(data[4 * (5 * 16 + 5) + 3], 0);
    assert_eq!(data[4 * (5 * 16 + 3) + 3], 166);
    assert_eq!(data[4 * (5 * 16) + 3], 0);
}
