//! Quiet zone interiors. The selection overlay draws the bright perimeter.
//! One translucent mesh per palette entry keeps the ground readable and avoids
//! hundreds of separate UI or gizmo primitives.
use super::Dock;
use crate::town::Town;
use bevy::{
    prelude::*,
    render::{mesh::Indices, render_asset::RenderAssetUsages, render_resource::PrimitiveTopology},
};
use std::hash::{Hash, Hasher};

const PALETTE: [Color; 6] = [
    Color::srgb_u8(52, 223, 204),
    Color::srgb_u8(255, 219, 57),
    Color::srgb_u8(126, 240, 81),
    Color::srgb_u8(88, 169, 255),
    Color::srgb_u8(207, 146, 255),
    Color::srgb_u8(255, 117, 100),
];

#[derive(Default)]
struct Cache {
    signature: u64,
    pieces: Vec<(Entity, Handle<Mesh>, Handle<StandardMaterial>)>,
}

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, refresh);
}

fn refresh(
    mut commands: Commands,
    town: Res<Town>,
    mut cache: Local<Cache>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let show_hidden = town.dock == Dock::Zones && town.tool == "Plan:Select";
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    town.active.hash(&mut hasher);
    show_hidden.hash(&mut hasher);
    let visible: Vec<_> = if town.active {
        town.map
            .plan
            .zones
            .iter()
            .filter(|zone| !zone.hidden || show_hidden)
            .collect()
    } else {
        Vec::new()
    };
    for zone in &visible {
        zone.color.hash(&mut hasher);
        for &[x, z] in &zone.cells {
            x.hash(&mut hasher);
            z.hash(&mut hasher);
            town.map.tile(x, z).height.hash(&mut hasher);
        }
        usize::MAX.hash(&mut hasher);
    }
    let signature = hasher.finish();
    if signature == cache.signature {
        return;
    }
    cache.signature = signature;
    for (entity, mesh, material) in cache.pieces.drain(..) {
        commands.entity(entity).despawn();
        meshes.remove(mesh.id());
        materials.remove(material.id());
    }
    let mut cells: [Vec<[i32; 2]>; 6] = std::array::from_fn(|_| Vec::new());
    for zone in visible {
        cells[zone.color as usize % PALETTE.len()].extend(zone.cells.iter().copied());
    }
    for (color_index, painted) in cells.into_iter().enumerate() {
        if painted.is_empty() {
            continue;
        }
        let mut positions = Vec::with_capacity(painted.len() * 4);
        let mut normals = Vec::with_capacity(painted.len() * 4);
        let mut indices = Vec::with_capacity(painted.len() * 6);
        for [x, z] in painted {
            let ground_y = town.map.tile(x, z).height as f32 * 0.25 + 0.026;
            let base = positions.len() as u32;
            positions.extend_from_slice(&[
                [x as f32, ground_y, z as f32],
                [x as f32 + 1., ground_y, z as f32],
                [x as f32 + 1., ground_y, z as f32 + 1.],
                [x as f32, ground_y, z as f32 + 1.],
            ]);
            normals.extend_from_slice(&[[0., 1., 0.]; 4]);
            indices.extend_from_slice(&[base, base + 3, base + 1, base + 1, base + 3, base + 2]);
        }
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        mesh.insert_indices(Indices::U32(indices));
        let mesh = meshes.add(mesh);
        let material = materials.add(StandardMaterial {
            base_color: PALETTE[color_index].with_alpha(0.14),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        let entity = commands
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::IDENTITY,
                bevy::pbr::NotShadowCaster,
                bevy::pbr::NotShadowReceiver,
            ))
            .id();
        cache.pieces.push((entity, mesh, material));
    }
}

#[derive(Default)]
pub(super) struct HeatView {
    entity: Option<Entity>,
    samples: Vec<(Vec3, f32)>,
    next: f64,
    level: i32,
    surface: Option<i32>,
}

#[derive(Component)]
pub(super) struct Degrees;

fn heat_color(temp: f32) -> [f32; 4] {
    let cold = LinearRgba::from(Color::srgb(0.16, 0.18, 0.96));
    let mild = LinearRgba::from(Color::srgb(0.12, 0.78, 0.58));
    let hot = LinearRgba::from(Color::srgb(1., 0.27, 0.08));
    let color = if temp < 12. {
        cold.mix(&mild, ((temp - 4.) / 8.).clamp(0., 1.))
    } else {
        mild.mix(&hot, ((temp - 12.) / 18.).clamp(0., 1.))
    };
    color.with_alpha(0.46).to_f32_array()
}

pub(super) fn temperature(
    mut commands: Commands,
    t: Res<Town>,
    edit: Res<crate::editor::Edit>,
    layers: Res<super::Overlays>,
    root: Single<&Visibility, With<super::Root>>,
    time: Res<Time<Real>>,
    mut view: Local<HeatView>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    cameras: Query<
        (&Camera, &GlobalTransform),
        (
            With<Camera3d>,
            Without<crate::viewer::PortraitCamera>,
            Without<crate::town_icons::Studio>,
        ),
    >,
    mut labels: Query<(&mut Node, &mut Text), With<Degrees>>,
) {
    let active = layers.temperature && **root == Visibility::Visible;
    let level = t
        .room_hover
        .map(|h| h.1)
        .unwrap_or(if t.cut == 99 { 0 } else { t.cut });
    if !active
        || time.elapsed_secs_f64() >= view.next
        || level != view.level
        || view.surface != t.map.view_floor
    {
        if let Some(e) = view.entity.take() {
            commands.entity(e).despawn();
        }
        view.samples.clear();
        view.next = 0.;
        if active {
            view.next = time.elapsed_secs_f64() + 0.35;
            view.level = level;
            view.surface = t.map.view_floor;
            // One translucent surface follows the camera even while the cursor is over UI.
            let thermal = crate::town_fire::HeatMap::new(&t);
            let center = edit.focus.xz().floor().as_ivec2();
            let radius = (edit.zoom * 1.55).ceil().clamp(18., 64.) as i32;
            let mut positions = Vec::new();
            let mut colors = Vec::new();
            let mut indices = Vec::new();
            for z in center.y - radius..=center.y + radius {
                for x in center.x - radius..=center.x + radius {
                    let cell = ivec2(x, z);
                    if !t.map.inside(cell) {
                        continue;
                    }
                    let (height, temp) = thermal.sample(cell);
                    let base = positions.len() as u32;
                    let a = vec3(x as f32, height + 0.04, z as f32);
                    positions.extend(
                        [a, a + Vec3::X, a + Vec3::X + Vec3::Z, a + Vec3::Z].map(|p| p.to_array()),
                    );
                    colors.extend([heat_color(temp); 4]);
                    indices.extend([base, base + 3, base + 1, base + 1, base + 3, base + 2]);
                }
            }
            for o in t.map.objects.iter().filter(|o| {
                crate::town::home(o)
                    && o.level == level
                    && o.mine_floor == t.map.view_floor
                    && o.build_step.is_none()
            }) {
                let frame = t.map.frame(o);
                let Some(cell) = o.tiles().min_by_key(|p| {
                    (p.as_vec2() + Vec2::splat(0.5)).distance_squared(o.center().xz()) as i32
                }) else {
                    continue;
                };
                let anchor = frame.transform_point(vec3(
                    cell.x as f32 + 0.5,
                    t.map.base(o) + 0.25,
                    cell.y as f32 + 0.5,
                ));
                let at = anchor.xz().floor().as_ivec2();
                if t.map.inside(at) && (at - center).abs().max_element() <= radius {
                    view.samples.push((anchor, thermal.sample(at).1));
                }
            }
            if !positions.is_empty() {
                let mut mesh = Mesh::new(
                    PrimitiveTopology::TriangleList,
                    RenderAssetUsages::default(),
                );
                mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; positions.len()]);
                mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
                mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
                mesh.insert_indices(Indices::U32(indices));
                view.entity = Some(
                    commands
                        .spawn((
                            Mesh3d(meshes.add(mesh)),
                            MeshMaterial3d(materials.add(StandardMaterial {
                                unlit: true,
                                alpha_mode: AlphaMode::Blend,
                                ..default()
                            })),
                            bevy::pbr::NotShadowCaster,
                            bevy::pbr::NotShadowReceiver,
                        ))
                        .id(),
                );
            }
        }
    }
    let mut pool = labels.iter_mut();
    if active
        && let Ok(win) = windows.single()
        && let Ok((cam, transform)) = cameras.single()
    {
        let scale = crate::town_ui::scale(win);
        let mut occupied = Vec::new();
        for &(anchor, temp) in &view.samples {
            let Ok(pos) = cam.world_to_viewport(transform, anchor) else {
                continue;
            };
            let pos = pos / scale;
            if !Rect::from_corners(Vec2::splat(24.), win.size() / scale - vec2(24., 64.))
                .contains(pos)
                || occupied
                    .iter()
                    .any(|p: &Vec2| (p.x - pos.x).abs() < 52. && (p.y - pos.y).abs() < 22.)
            {
                continue;
            }
            occupied.push(pos);
            let node = super::rect(pos.x - 24., pos.y - 9., 48., 18.);
            let value = format!("{temp:.0} °C");
            if let Some((mut n, mut text)) = pool.next() {
                *n = node;
                if text.0 != value {
                    text.0 = value;
                }
            } else {
                commands.spawn((
                    Degrees,
                    GlobalZIndex(85),
                    node,
                    super::words(&value, 13., super::INK),
                    TextLayout::new_with_justify(JustifyText::Center),
                    BackgroundColor(Color::srgba(0.03, 0.05, 0.1, 0.68)),
                    BorderRadius::all(Val::Px(4.)),
                ));
            }
        }
    }
    for (mut node, _) in pool {
        node.display = Display::None;
    }
}
