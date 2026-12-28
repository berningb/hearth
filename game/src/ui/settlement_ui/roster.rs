use super::*;
use std::collections::HashMap;

#[derive(Component)]
struct Card(usize);
#[derive(Component)]
pub(crate) struct RosterCamera;
#[derive(Component)]
pub(crate) struct CargoOwner(pub usize);
#[derive(Component)]
struct Name(usize);
const SLOTS: usize = 12;

pub(super) fn install(app: &mut App) {
    app.add_systems(
        Update,
        (click, sync)
            .chain()
            .after(super::click)
            .before(super::overhead::update)
            .before(crate::town_pack::prepare),
    );
    app.add_systems(
        PostUpdate,
        mirror.before(bevy::transform::TransformSystem::TransformPropagate),
    );
}
pub(super) fn setup(root: &mut ChildSpawnerCommands, atlas: Handle<Image>) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(7.),
            left: Val::Percent(50.),
            margin: UiRect::left(Val::Px(-480.)),
            width: Val::Px(960.),
            height: Val::Px(101.),
            padding: UiRect::axes(Val::Px(5.), Val::Px(4.)),
            column_gap: Val::Px(5.),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        FocusPolicy::Pass,
    ))
    .with_children(|row| {
        for i in 0..SLOTS {
            row.spawn((
                Card(i),
                Panel,
                Interaction::None,
                Node {
                    width: Val::Px(76.),
                    height: Val::Px(94.),
                    padding: UiRect::all(Val::Px(3.)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(1.),
                    border: UiRect::all(Val::Px(1.)),
                    ..default()
                },
                BackgroundColor(TILE),
                BorderColor(RULE),
                BorderRadius::all(Val::Px(5.)),
                FocusPolicy::Block,
            ))
            .with_children(|card| {
                card.spawn((
                    ImageNode {
                        image: atlas.clone(),
                        rect: Some(Rect::new(
                            i as f32 * 192. + 24.,
                            0.,
                            i as f32 * 192. + 168.,
                            160.,
                        )),
                        ..default()
                    },
                    Node {
                        width: Val::Px(65.),
                        height: Val::Px(72.),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(5.)),
                    FocusPolicy::Pass,
                ));
                card.spawn((Name(i), words("", 13., INK)));
            });
        }
    });
}

fn click(
    mut edit: ResMut<crate::editor::Edit>,
    mut t: ResMut<Town>,
    mouse: Res<ButtonInput<MouseButton>>,
    cards: Query<(&Card, &Interaction)>,
) {
    if !mouse.just_pressed(MouseButton::Left) || !t.active || t.dock == Dock::Build {
        return;
    }
    for (Card(slot), state) in &cards {
        if *state != Interaction::Pressed {
            continue;
        }
        let mut pawns = t
            .map
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.person.is_some() && !o.dead() && o.resident());
        if let Some((index, pawn)) = pawns.nth(*slot) {
            if edit.watch {
                edit.focus = pawn.person.as_ref().unwrap().position;
            }
            let crafting = t.dock == Dock::Crafting;
            edit.inspect_target(&mut t, crate::editor::targets::Target::Object(index));
            t.dock = if crafting { Dock::Crafting } else { Dock::Closed };
            t.tool = "Select".into();
            t.zone = None;
            t.zone_drag = None;
            t.zone_brush = None;
            t.command = None;
            t.notice.clear();
        }
    }
}

fn sync(
    t: Res<Town>,
    mut cards: Query<
        (
            &Card,
            &Interaction,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut Node,
        ),
        With<Card>,
    >,

    mut names: Query<(&Name, &mut Text, &mut Node), Without<Card>>,
) {
    let pawns: Vec<_> = t
        .map
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.person.is_some() && !o.dead() && o.resident())
        .collect();
    for (Card(slot), interaction, mut bg, mut border, mut node) in &mut cards {
        let Some((idx, _)) = pawns.get(*slot) else {
            bg.0 = Color::NONE;
            border.0 = Color::NONE;
            node.display = Display::None;
            continue;
        };
        node.display = if t.dock == Dock::Build {
            Display::None
        } else {
            Display::Flex
        };
        let selected = t.selected == Some(*idx) && t.dock == Dock::Closed;
        bg.0 = if selected {
            Color::srgb_u8(48, 52, 43)
        } else if *interaction == Interaction::Hovered {
            Color::srgb_u8(58, 64, 52)
        } else {
            PAPER
        };
        border.0 = if selected {
            GOLD
        } else if *interaction == Interaction::Hovered {
            MUTED
        } else {
            RULE
        };
    }
    for (Name(slot), mut text, mut node) in &mut names {
        if let Some((_, o)) = pawns.get(*slot) {
            node.display = Display::Flex;
            text.0 = o.person.as_ref().map_or(String::new(), |p| p.name.clone());
        } else {
            node.display = Display::None;
        }
    }
}

use bevy::render::{
    render_asset::RenderAssetUsages,
    render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
    view::RenderLayers,
};
const LAYER: usize = 27;
pub(super) fn studio(c: &mut Commands, images: &mut Assets<Image>) -> Handle<Image> {
    let mut image = Image::new_fill(
        Extent3d {
            width: 192 * SLOTS as u32,
            height: 160,
            ..default()
        },
        TextureDimension::D2,
        &[0; 4],
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
    let atlas = images.add(image);
    c.spawn((
        RosterCamera,
        crate::town_icons::Studio,
        Camera3d::default(),
        Camera {
            order: -8,
            target: atlas.clone().into(),
            clear_color: Color::NONE.into(),
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: bevy::render::camera::ScalingMode::FixedVertical {
                viewport_height: 2.0,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(0., 1.8, 8.).looking_at(vec3(0., 0.9, 0.), Vec3::Y),
        RenderLayers::layer(LAYER),
    ));
    c.spawn((
        DirectionalLight {
            illuminance: 14500.,
            ..default()
        },
        Transform::from_xyz(-2., 4., 5.).looking_at(Vec3::ZERO, Vec3::Y),
        RenderLayers::layer(LAYER),
    ));
    atlas
}

// Mirror only rendered pieces. The simulation, equipment and pose stay on the world rig.
fn mirror(
    mut c: Commands,
    t: Res<Town>,
    mut camera: Single<&mut Camera, With<RosterCamera>>,
    actors: Query<(Entity, &crate::town_land::Villager, &GlobalTransform)>,
    cargo: Query<(Entity, &CargoOwner)>,
    children: Query<&Children>,
    sources: Query<(
        &Mesh3d,
        &MeshMaterial3d<StandardMaterial>,
        &GlobalTransform,
        &InheritedVisibility,
    )>,
    mut copies: Local<HashMap<Entity, Entity>>,
) {
    camera.is_active = t.active && t.dock != Dock::Build && !t.items_open && !actors.is_empty();
    let mut live = std::collections::HashSet::new();
    if camera.is_active {
        for (slot, (idx, o)) in t
            .map
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.person.is_some() && !o.dead() && o.resident())
            .take(SLOTS)
            .enumerate()
        {
            let Some((root, _, world)) =
                actors.iter().find(|(_, v, _)| v.key == (o.x, o.z, o.level))
            else {
                continue;
            };
            let anchor =
                Transform::from_xyz((slot as f32 - (SLOTS - 1) as f32 * 0.5) * 2.4, 0., 0.)
                    .with_rotation(Quat::from_rotation_y(-0.38))
                    .compute_affine()
                    * world.affine().inverse();
            for origin in std::iter::once(root).chain(
                cargo
                    .iter()
                    .filter(|(_, owner)| owner.0 == idx)
                    .map(|(entity, _)| entity),
            ) {
                for source in children.iter_descendants(origin) {
                    let Ok((mesh, mat, tr, visible)) = sources.get(source) else {
                        continue;
                    };
                    if !visible.get() {
                        continue;
                    }
                    live.insert(source);
                    let pose = Transform::from_matrix(Mat4::from(anchor * tr.affine()));
                    let entity = *copies
                        .entry(source)
                        .or_insert_with(|| c.spawn(RenderLayers::layer(LAYER)).id());
                    c.entity(entity).insert((mesh.clone(), mat.clone(), pose));
                }
            }
        }
    }
    copies.retain(|id, entity| {
        if live.contains(id) {
            true
        } else {
            c.entity(*entity).try_despawn();
            false
        }
    });
}
