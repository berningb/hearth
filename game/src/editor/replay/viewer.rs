use super::*;
use bevy::render::{
    render_asset::RenderAssetUsages,
    render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
    view::RenderLayers,
};
use hearth_materials::Surface;

const HEIGHT: f32 = 2.16;
const ASPECT: f32 = 280. / 370.;

#[derive(Component)]
pub struct PortraitCamera;

#[derive(Resource)]
pub struct Portrait {
    image: Handle<Image>,
    yaw: f32,
    pitch: f32,
    dragging: Option<Vec2>,
    pressed: Option<Vec2>,
    reviewing: bool,
    pub sample_arrow: Option<(Entity, Vec2)>,
}

#[derive(Component)]
pub struct Lodged(pub Entity, Entity);

#[derive(Component)]
pub(super) struct Piece {
    joint: usize,
    slot: Option<usize>,
    arrow: Option<Entity>,
    rest: Transform,
    color: Color,
    species: Option<crate::town_species::Species>,
    accessory: Option<PortraitAccessory>,
    clothing: Option<usize>,
}

#[derive(Clone, Copy)]
enum PortraitAccessory {
    Hood,
    Staff,
}

#[derive(Component)]
struct WrappedPart {
    owner: usize,
    joint: usize,
    band: Vec4,
}

#[derive(Component, Clone)]
struct Wear {
    slot: usize,
    stage: u8,
    finish: art::ArmorFinish,
}

// Keep the linen extension intact and change the underlying armor only on wear
// transitions. The portrait applies its inspection tints to this new base color.
fn armor_wear(
    y: Res<Yard>,
    mut armor: Query<(
        &WrappedPart,
        &mut Wear,
        &MeshMaterial3d<Surface>,
        Option<&mut Piece>,
    )>,
    materials: Res<Assets<StandardMaterial>>,
    mut surfaces: ResMut<Assets<Surface>>,
) {
    for (part, mut wear, handle, portrait) in &mut armor {
        let stage = y.f[part.owner].durability[wear.slot];
        if stage == 0 || stage == wear.stage {
            continue;
        }
        let finish = materials.get(wear.finish.material(stage)).unwrap();
        let base = &mut surfaces.get_mut(&handle.0).unwrap().base;
        base.base_color = finish.base_color;
        base.perceptual_roughness = finish.perceptual_roughness;
        if let Some(mut piece) = portrait {
            piece.color = finish.base_color;
        }
        wear.stage = stage;
    }
}

fn wraps(
    wounds: Query<&health::Bleed>,
    town: Res<town::Town>,
    session: Res<town_pack::Session>,
    parts: Query<(&WrappedPart, &MeshMaterial3d<Surface>, Has<Piece>)>,
    mut surfaces: ResMut<Assets<Surface>>,
) {
    let mut dressed = [[false; 14]; 2];
    for w in &wounds {
        if w.treated && w.owner < 2 {
            dressed[w.owner][w.joint] = true;
        }
    }
    let states = town_health::limb_states(Some(&town), &session, &wounds);
    for (part, handle, portrait) in &parts {
        let wrapped = if portrait {
            states[part.joint].dressed
        } else {
            dressed[part.owner][part.joint]
        };
        let band = if wrapped {
            part.band
        } else {
            Vec4::ZERO
        };
        if surfaces
            .get(&handle.0)
            .is_some_and(|s| s.extension.band != band)
        {
            surfaces.get_mut(&handle.0).unwrap().extension.band = band;
        }
    }
}

pub fn install(app: &mut App) {
    hearth_materials::install_cloth(app);
    app.add_systems(PostStartup, setup).add_systems(
        Update,
        (armor_wear, wraps, sync_arrows, show, show_pack)
            .chain()
            .run_if(menu::playing)
            .after(art::armor_wear)
            .before(hud::update),
    );
}

fn setup(
    mut c: Commands,
    mut images: ResMut<Assets<Image>>,
    land: Res<town_land::Landscape>,
    materials: Res<Assets<StandardMaterial>>,
    mut surfaces: ResMut<Assets<Surface>>,
    joints: Query<&art::Part>,
    source: Query<(
        Entity,
        &ChildOf,
        &Mesh3d,
        &MeshMaterial3d<StandardMaterial>,
        &Transform,
        Option<&art::Gear>,
        Option<&art::ArmorFinish>,
        Option<&art::ClothingItem>,
    )>,
) {
    let mut image = Image::new_fill(
        Extent3d {
            width: 560,
            height: 740,
            ..default()
        },
        TextureDimension::D2,
        &[0; 4],
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
    let image = images.add(image);
    let layer = RenderLayers::layer(17);
    c.spawn((
        PortraitCamera,
        Camera3d::default(),
        Camera {
            order: -1,
            target: image.clone().into(),
            clear_color: Color::NONE.into(),
            is_active: false,
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: bevy::render::camera::ScalingMode::FixedVertical {
                viewport_height: HEIGHT,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(0., 0., 4.),
        layer.clone(),
    ));
    c.spawn((
        DirectionalLight {
            illuminance: 14500.,
            ..default()
        },
        Transform::from_xyz(-3., 5., 5.).looking_at(Vec3::ZERO, Vec3::Y),
        layer.clone().with(18),
    ));
    // Reuse the player's mesh handles. Independent materials keep inspection tints
    // out of the yard, and the neutral pose leaves all fourteen joints accessible.
    for (entity, parent, mesh, material, local, gear, finish, clothing) in &source {
        let Ok(&art::Part(owner @ 0..=1, joint @ 0..=13)) = joints.get(parent.parent()) else {
            continue;
        };
        // Rest heights keep the cloth clear of eyes, joints and boot soles.
        // All pieces (including armor) share the same joint-space pattern.
        let (height, width) = match joint {
            0 => (0.95, 0.17),
            1 => (1.56, 0.12),
            2 | 5 => (1.01, 0.115),
            3 | 6 => (0.79, 0.11),
            4 | 7 => (0.63, 0.078),
            8 | 11 => (0.46, 0.14),
            9 | 12 => (0.235, 0.105),
            _ => (0.09, 0.068),
        };
        let center = height - art::BONES[joint].2[1];
        let band = (local.translation - Vec3::Y * center).extend(width);
        let mat = materials.get(&material.0).unwrap().clone();
        let surface = |base| Surface {
            base,
            extension: default(),
        };
        let wear = gear.zip(finish).map(|(gear, finish)| Wear {
            slot: gear.1,
            stage: 3,
            finish: finish.clone(),
        });
        if let Some(wear) = &wear {
            c.entity(entity)
                .remove::<art::ArmorFinish>()
                .insert(wear.clone());
        }
        c.entity(entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert((
                WrappedPart { owner, joint, band },
                MeshMaterial3d(surfaces.add(surface(mat.clone()))),
            ));
        if owner != 0 {
            continue;
        }
        let mut rest = *local;
        rest.translation += Vec3::from(art::BONES[joint].2) - Vec3::Y * 0.94;
        let mut portrait = c.spawn((
            WrappedPart { owner, joint, band },
            Piece {
                joint,
                rest,
                color: mat.base_color,
                slot: gear.map(|g| g.1),
                arrow: None,
                species: gear.is_none().then_some(crate::town_species::Species::Human),
                accessory: None,
                clothing: clothing.map(|item| item.0),
            },
            mesh.clone(),
            MeshMaterial3d(surfaces.add(surface(mat))),
            rest,
            layer.clone(),
        ));
        if let Some(wear) = wear {
            portrait.insert(wear);
        }
    }

    for profile in town_species::PROFILES.iter().filter(|p| p.species != town_species::Species::Human) {
        for part in land.actor_model(profile) {
            let label = part.name.split('_').nth(1).unwrap_or("body");
            let bone = town_species::town_joint(label);
            let joint = art::BONES.iter().position(|b| b.0 == bone).unwrap_or(0);
            let mat = materials.get(&part.mat).unwrap().clone();
            let mut rest = part.t;
            rest.translation.y -= 0.94;
            c.spawn((
                Piece {
                    joint,
                    rest,
                    color: mat.base_color,
                    slot: None,
                    arrow: None,
                    species: Some(profile.species),
                    clothing: None,
                    accessory: match label {
                        "hood" => Some(PortraitAccessory::Hood),
                        "staff" => Some(PortraitAccessory::Staff),
                        _ => None,
                    },
                },
                Mesh3d(part.m.clone()),
                MeshMaterial3d(surfaces.add(Surface { base: mat, extension: default() })),
                rest,
                layer.clone(),
                Visibility::Hidden,
            ));
        }
    }
    c.insert_resource(Portrait {
        image,
        yaw: -0.32,
        pitch: 0.08,
        dragging: None,
        pressed: None,
        reviewing: std::env::args().any(|arg| arg == "--test-yard" || arg == "--test-town"),
        sample_arrow: None,
    });
}

pub(crate) fn sync_arrows(
    town: Res<town::Town>,
    edit: Res<editor::Edit>,
    session: Res<town_pack::Session>,
    local_arrows: Query<(Entity, &town_health::Lodged)>,
    mut c: Commands,
    y: Res<Yard>,
    wounds: Query<&health::Bleed>,
    embedded: Query<
        (&Transform, &Children),
        Or<(With<archery::Embedded>, With<town_health::Lodged>)>,
    >,
    source: Query<(&Transform, &Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    mut copies: Query<(Entity, &Lodged, &mut Piece)>,
    materials: Res<Assets<StandardMaterial>>,
    mut surfaces: ResMut<Assets<Surface>>,
) {
    let mut live = Vec::new();
    let mut visible = Vec::new();
    if session.active {
        if session.yard.inventory
            && let Some(o) = edit
                .player
                .as_ref()
                .map(|p| p.index)
                .or(town.selected)
                .and_then(|i| town.map.objects.get(i))
        {
            for (id, a) in &local_arrows {
                if a.bone.key == town_health::key(o) && !a.bone.key.3 {
                    visible.push((id, a.joint, town_health::base_joint(a.bone.part)));
                }
            }
        }
    } else if y.inventory {
        for w in &wounds {
            if let Some(id) = w.arrow.filter(|_| w.owner == 0) {
                visible.push((id, w.joint, w.joint));
            }
        }
    }
    for (id, joint, pivot) in visible {
        let Ok((arrow, children)) = embedded.get(id) else {
            continue;
        };
        live.push(id);
        for &child in children {
            let Ok((local, mesh, mat)) = source.get(child) else {
                continue;
            };
            let mut rest = *arrow * *local;
            rest.translation += Vec3::from(art::BONES[pivot].2) - Vec3::Y * 0.94;
            if let Some((_, _, mut piece)) =
                copies.iter_mut().find(|(_, source, _)| source.1 == child)
            {
                piece.rest = rest;
                continue;
            }
            let material = materials.get(&mat.0).unwrap().clone();
            c.spawn((
                Lodged(id, child),
                Piece {
                    joint,
                    slot: None,
                    arrow: Some(id),
                    species: None,
                    accessory: None,
                    clothing: None,
                    rest,
                    color: material.base_color,
                },
                mesh.clone(),
                MeshMaterial3d(surfaces.add(Surface {
                    base: material,
                    extension: default(),
                })),
                rest,
                RenderLayers::layer(17),
            ));
        }
    }
    for (e, source, _) in &copies {
        if !live.contains(&source.0) {
            c.entity(e).despawn();
        }
    }
}

// Orthographic camera looks down -Z. Test actual triangles, including armor,
// and keep the frontmost surface when a hand overlaps the torso.
fn depth(mesh: &Mesh, transform: &Transform, p: Vec2) -> Option<f32> {
    let matrix = transform.compute_matrix();
    mesh.triangles()
        .ok()?
        .filter_map(|tri| {
            let [a, b, c] = tri.vertices.map(|v| matrix.transform_point3(v));
            let u = (b - a).truncate();
            let v = (c - a).truncate();
            let w = p - a.truncate();
            let area = u.perp_dot(v);
            if area.abs() < 1e-9 {
                return None;
            }
            let x = w.perp_dot(v) / area;
            let y = u.perp_dot(w) / area;
            (x >= 0. && y >= 0. && x + y <= 1.).then_some(a.z + x * (b.z - a.z) + y * (c.z - a.z))
        })
        .max_by(f32::total_cmp)
}

pub(super) fn show(
    wounds: Query<&health::Bleed>,
    town: Res<town::Town>,
    mut y: ResMut<Yard>,
    mut session: ResMut<town_pack::Session>,
    mut portrait: ResMut<Portrait>,
    mut camera: Single<&mut Camera, With<PortraitCamera>>,
    window: Single<&Window>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut panel: Query<(&ComputedNode, &GlobalTransform, &mut ImageNode), With<hud::Viewer>>,
    mut pieces: Query<(
        &Piece,
        &Mesh3d,
        &MeshMaterial3d<Surface>,
        &mut Transform,
        &mut Visibility,
    )>,
    meshes: Res<Assets<Mesh>>,
    mut materials: ResMut<Assets<Surface>>,
) {
    let states = town_health::limb_states(Some(&town), &session, &wounds);
    let town_view = session.active;
    let species = session.owner.filter(|_| town_view)
        .and_then(|i| town.map.objects.get(i))
        .map_or(town_species::Species::Human, |o| town_species::of(o).species);
    let profile = town_species::profile(species);
    let y = if town_view {
        &mut session.yard
    } else {
        &mut *y
    };
    y.hover_part = None;
    y.hover_arrow = None;
    portrait.sample_arrow = None;
    camera.is_active = y.inventory;
    if !camera.is_active {
        portrait.dragging = None;
        portrait.pressed = None;
        return;
    }
    let Ok((node, ui, mut image)) = panel.single_mut() else {
        return;
    };
    if image.image != portrait.image {
        image.image = portrait.image.clone();
    }
    if y.open_bag.is_some() && !y.health_tab {
        portrait.dragging = None;
        portrait.pressed = None;
        return;
    }
    // The UI transform and computed size are already in physical pixels.
    // Rotation gestures and arrow snap distances use logical window pixels.
    let cursor = window.physical_cursor_position();
    let logical = window.scale_factor().recip();
    let size = node.size() * ui.compute_transform().scale.truncate();
    let world = vec2(ASPECT, -1.) * HEIGHT;
    let point = cursor.and_then(|p| {
        let uv = (p - ui.translation().truncate()) / size;
        (uv.abs().max_element() <= 0.5).then_some(uv * world)
    });
    if buttons.just_pressed(MouseButton::Left) && point.is_some() && y.drag.is_none() {
        portrait.dragging = cursor;
        portrait.pressed = cursor;
    }
    if y.drag.is_some() || y.pending_dress || cursor.is_none() {
        portrait.dragging = None;
        portrait.pressed = None;
    }
    if let (Some(last), Some(now)) = (portrait.dragging, cursor) {
        if portrait
            .pressed
            .is_some_and(|start| start.distance(now) * logical > 4.)
        {
            portrait.pressed = None;
        }
        if portrait.pressed.is_none() {
            let d = (now - last) * logical;
            portrait.yaw += d.x * 0.016;
            portrait.pitch = (portrait.pitch + d.y * 0.009).clamp(-0.55, 0.55);
            portrait.dragging = Some(now);
        }
    }
    let click =
        buttons.just_released(MouseButton::Left) && portrait.pressed.is_some() && point.is_some();
    if !buttons.pressed(MouseButton::Left) || cursor.is_none() {
        portrait.dragging = None;
        portrait.pressed = None;
    }
    let rotation = Quat::from_rotation_x(portrait.pitch) * Quat::from_rotation_y(portrait.yaw);
    let player = y.f[0].clone();
    let mut closest = f32::NEG_INFINITY;
    for (piece, mesh, _, mut tr, mut vis) in &mut pieces {
        if piece.species.is_some_and(|body| body != species)
            || piece.slot.is_some_and(|k| !profile.capabilities.armor || player.gear & (1 << k) == 0)
            || piece.clothing.is_some_and(|item| {
                crate::items::armor_slot(item).is_some_and(|slot| player.bag.get(20 + slot).copied().flatten() != Some(item))
            })
            || match piece.accessory {
                Some(PortraitAccessory::Hood) => player.gear & 1 != 0,
                Some(PortraitAccessory::Staff) => player.weapon != inventory::STAFF,
                None => false,
            }
        {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let mut rest = piece.rest;
        if piece.slot.is_some() {
            let ground = Vec3::Y * 0.94;
            rest.translation = (rest.translation + ground) * profile.armor_scale() - ground;
            rest.scale *= profile.armor_scale();
        }
        tr.translation = rotation * rest.translation;
        tr.rotation = rotation * rest.rotation;
        tr.scale = rest.scale;
        if piece.arrow.is_none()
            && let Some(z) = point.and_then(|p| depth(meshes.get(&mesh.0)?, &tr, p))
        {
            if z > closest {
                closest = z;
                y.hover_part = Some(piece.joint);
            }
        }
    }
    if y.pending_dress {
        y.dress_request = y.hover_part;
    }
    if y.drag.is_none() && !y.pending_dress && size.min_element() > 0. {
        let mut body = Vec::new();
        let mut shafts = Vec::new();
        for (piece, mesh, _, tr, vis) in &pieces {
            if *vis == Visibility::Hidden {
                continue;
            }
            let Some(m) = meshes.get(&mesh.0) else {
                continue;
            };
            if let Some(id) = piece.arrow {
                shafts.push((id, piece.joint, m, tr));
            } else {
                body.push((m, tr));
            }
        }
        // Snap only to fragments visible at the sampled point. A buried or
        // back-facing shaft cannot be selected through the body or armor.
        let hit = |p: Vec2| {
            if (p / world).abs().max_element() > 0.5 {
                return None;
            }
            let (id, j, z) = shafts
                .iter()
                .filter_map(|&(id, j, m, tr)| Some((id, j, depth(m, tr, p)?)))
                .max_by(|a, b| a.2.total_cmp(&b.2))?;
            (!body
                .iter()
                .any(|&(m, tr)| depth(m, tr, p).is_some_and(|d| d > z)))
            .then_some((id, j))
        };
        if !shafts.is_empty() {
            if let Some(p) = point {
                let pixel = world / (size * logical);
                let selected = hit(p).or_else(|| {
                    (1..=3).find_map(|ring| {
                        (0..12).find_map(|k| {
                            let offset =
                                Vec2::from_angle(k as f32 * TAU / 12.) * (ring as f32 * 1.75);
                            hit(p + offset * pixel)
                        })
                    })
                });
                if let Some((id, j)) = selected {
                    y.hover_arrow = Some(id);
                    y.hover_part = Some(j);
                }
            }
            if portrait.reviewing {
                portrait.sample_arrow = shafts.iter().find_map(|&(_, _, mesh, tr)| {
                    mesh.triangles().ok()?.find_map(|triangle| {
                        let [a, b, c] = triangle.vertices;
                        let p = tr.transform_point((a + b + c) / 3.).truncate();
                        let (id, _) = hit(p)?;
                        let pos = ui.translation().truncate() + p / world * size;
                        Some((id, pos * logical))
                    })
                });
            }
        }
    }
    if click && !y.needs_tab {
        if y.health_tab {
            if let Some(id) = y.hover_arrow {
                y.pull_request = Some(id);
            }
        } else {
            y.health_tab = true;
        }
    }
    for (piece, _, mat, _, _) in &mut pieces {
        let j = piece.joint;
        let damage = (1. - player.parts[j] as f32 / health::MAX[j] as f32).clamp(0., 1.);
        let mut color = piece.color;
        if y.health_tab && !y.needs_tab && piece.arrow.is_none() {
            if states[j].bleeding {
                color = color.mix(&Color::srgb(1., 0.035, 0.05), 0.8 + 0.16 * damage);
            } else if states[j].hurt || (damage > 0. && !states[j].dressed) {
                color = color.mix(&Color::srgb(1., 0.62, 0.08), 0.65 + 0.25 * damage);
            }
        }
        if piece.arrow.is_some() && piece.arrow == y.hover_arrow {
            color = Color::srgb(1., 0.87, 0.33);
        } else if piece.arrow.is_none() && y.hover_part == Some(j) {
            color = color.mix(&Color::srgb(1., 0.81, 0.32), 0.54);
        }
        if materials
            .get(&mat.0)
            .is_some_and(|m| m.base.base_color != color)
        {
            materials.get_mut(&mat.0).unwrap().base.base_color = color;
        }
    }
}


#[derive(Component)]
pub(crate) struct PackPreview(Option<usize>, [Option<usize>;6],usize);

// Share the portrait target and the same Sculta meshes and strap sockets as dress().
pub(crate) fn show_pack(
    mut c: Commands, session: Res<town_pack::Session>, portrait: Res<Portrait>,
    models: Res<town_harvest::Models>, mut camera: Single<&mut RenderLayers,With<PortraitCamera>>,
    mut existing: Query<(Entity,&PackPreview,&mut Transform)>,
) {
    let y = &session.yard;
    let bag = y.open_bag;
    let focused = session.active && y.inventory && !y.health_tab && bag.is_some();
    let layers = RenderLayers::layer(if focused {18} else {17});
    if **camera != layers { **camera = layers.clone(); }
    let visible = session.active && y.inventory && !y.health_tab
        && (focused || y.f[0].wearing_bag(inventory::BACKPACK));
    let id=bag.filter(|&id|carry::bag_type(id)==0).unwrap_or(0);
    let kind=y.f[0].bag_icon(id);
    let mounts = y.f[0].pocket(id).map(|p|p.mounts()).unwrap_or_default();
    let (rotation,offset,scale) = if focused && bag.map(carry::bag_type)!=Some(0) {
        let waist=bag.map(carry::bag_type)==Some(1);
        (Quat::from_rotation_x(0.32)*Quat::from_rotation_y(if waist {2.88} else {-0.3}),
            Vec3::Y*if waist {0.138} else {0.08},if waist {3.2} else {3.65})
    } else if focused {
        (Quat::from_rotation_x(-0.16)*Quat::from_rotation_y(std::f32::consts::PI),
         vec3(0.,0.9,-0.35),if kind>=inventory::RANGER {1.12}else{1.43})
    } else {
        (Quat::from_rotation_x(portrait.pitch)*Quat::from_rotation_y(portrait.yaw), Vec3::Y*0.94,1.)
    };
    let pose = Transform::from_translation(rotation*(-offset*scale))
        .with_scale(Vec3::splat(scale)).with_rotation(rotation);
    for (e,prev,mut t) in &mut existing {
        if visible && prev.0==bag && prev.1==mounts && prev.2==kind { *t=pose; return; }
        c.entity(e).despawn();
    }
    if !visible { return; }
    let root=c.spawn((PackPreview(bag,mounts,kind),pose,Visibility::Inherited)).id();
    if let Some(id)=bag.map(carry::bag_type).filter(|&id|id!=0) {
        if let Some(parts)=models.preview(carry::name(id)) {
            for part in parts {
                let id=part.place(&mut c,root,Vec3::ZERO);
                c.entity(id).insert(layers.clone());
            }
        }
        return;
    }
    for part in models.worn(kind) {
        let id=part.place(&mut c,root,Vec3::ZERO);
        c.entity(id).insert(layers.clone());
    }
    for (side,item) in mounts.into_iter().enumerate() {
        let Some(item)=item else {continue};
        let Some(parts)=models.preview(items::NAMES[item]) else {continue};
        let socket=c.spawn((ChildOf(root),Visibility::Inherited,town_land::strap_transform(side,item,kind))).id();
        for part in parts {
            let id=part.place(&mut c,socket,Vec3::ZERO);
            c.entity(id).insert(layers.clone());
        }
    }
}


#[test]
fn town_container_camera_excludes_character_and_restores_it_on_back() {
    let mut app = App::new();
    app.init_resource::<town_pack::Session>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .insert_resource(Portrait {
            image: default(), yaw: 0., pitch: 0., dragging: None, pressed: None,
            reviewing: false, sample_arrow: None,
        })
        .add_systems(Startup, town_harvest::setup)
        .add_systems(Update, show_pack);
    let character = RenderLayers::layer(17);
    let camera = app.world_mut().spawn((PortraitCamera,character.clone())).id();
    for (bag,kind) in [(None,21),(Some(0),29),(Some(0),30),(Some(0),31),(Some(0),32),(Some(1),32),(Some(7),32),(None,32)] {
        let mut s = app.world_mut().resource_mut::<town_pack::Session>();
        s.active = true;
        s.yard.inventory = true;
        s.yard.f[0].pack = Some(carry::Pack::new(kind));
        if kind==inventory::PORTER {
            for (k,item) in [inventory::TORCH,inventory::CANTEEN,inventory::BEDROLL,inventory::ROCK,inventory::CLOTH,inventory::APPLE].into_iter().enumerate(){
                s.yard.f[0].put_at(0,Some(carry::MOUNT+k),inventory::Loot{ fish: None,item,qty:1,wear:0,pack:None,origin:0}).unwrap();
            }
        }
        s.yard.open_bag = bag;
        app.update();
        let w = app.world_mut();
        let mask = w.get::<RenderLayers>(camera).unwrap().clone();
        assert_eq!(mask.intersects(&character),bag.is_none());
        let preview = w.query::<&PackPreview>().single(w).unwrap();
        assert_eq!(preview.0,bag);
        assert_eq!(preview.2,kind);
        if kind==inventory::PORTER {assert!(preview.1.iter().all(Option::is_some));}
        let meshes = w.query_filtered::<&RenderLayers,With<Mesh3d>>().iter(w).collect::<Vec<_>>();
        assert!(!meshes.is_empty() && meshes.iter().all(|layer|mask.intersects(layer)));
    }
    let s=app.world_mut().resource_mut::<town_pack::Session>().into_inner();
    s.yard.f[0].put_in(0,inventory::Loot{ fish: None,item:inventory::SCOUT,qty:1,origin:0,wear:0,pack:Some(carry::Pack::new(inventory::SCOUT))}).unwrap();
    s.yard.open_inner(0,0,inventory::SCOUT).unwrap();
    app.update();
    let w=app.world_mut();
    let preview=w.query::<&PackPreview>().single(w).unwrap();
    assert_eq!(preview.2,inventory::SCOUT);
    assert_eq!(preview.1,[None;6]);
    w.resource_mut::<town_pack::Session>().yard.back_container();
    app.update();
    let w=app.world_mut();
    let preview=w.query::<&PackPreview>().single(w).unwrap();
    assert_eq!(preview.2,inventory::PORTER);
    assert!(preview.1.iter().all(Option::is_some));
}
