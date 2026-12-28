use super::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::FocusPolicy;

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup)
        .add_systems(Update, update.after(crate::town_colony::tick));
}

const SIDE: f32 = 148.;
const FRAME: f32 = 7.;
const TOP: f32 = 20.;

#[derive(Component)]
pub(super) struct Overview;

#[derive(Component)]
pub(super) struct SurvivorCount;

#[derive(Component)]
pub(super) struct OverviewTexture;

#[derive(Component, PartialEq, Eq)]
pub(super) enum Mark {
    Zone,
    Player,
    Direction,
}

pub(super) fn setup(mut commands: Commands) {
    commands
        .spawn((
            Overview,
            crate::town::TownUi,
            Visibility::Hidden,
            FocusPolicy::Pass,
            GlobalZIndex(20),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                right: Val::Px(18.),
                top: Val::Px(76.),
                width: Val::Px(SIDE + FRAME * 2.),
                height: Val::Px(SIDE + TOP + FRAME),
                ..default()
            },
            BackgroundColor(Color::srgba_u8(20, 29, 27, 245)),
            BorderRadius::all(Val::Px(7.)),
        ))
        .with_children(|panel| {
            panel.spawn((
                SurvivorCount,
                Text::new(""),
                TextFont {
                    font_size: 13.,
                    ..default()
                },
                TextColor(Color::srgb_u8(249, 210, 127)),
                box_at(vec2(FRAME, 2.), vec2(124., 17.)),
                FocusPolicy::Pass,
            ));
            panel.spawn((
                Text::new("N ↑"),
                TextFont {
                    font_size: 10.,
                    ..default()
                },
                TextColor(Color::srgb_u8(228, 219, 193)),
                box_at(vec2(136., 4.), vec2(22., 14.)),
                FocusPolicy::Pass,
            ));
            panel
                .spawn((
                    OverviewTexture,
                    ImageNode::default(),
                    Node {
                        overflow: Overflow::clip(),
                        ..box_at(vec2(FRAME, TOP), Vec2::splat(SIDE))
                    },
                    FocusPolicy::Pass,
                ))
                .with_children(|map| {
                    map.spawn((
                        Mark::Zone,
                        Node {
                            border: UiRect::all(Val::Px(1.)),
                            ..box_at(Vec2::ZERO, Vec2::ZERO)
                        },
                        BorderColor(Color::srgb_u8(249, 210, 127)),
                        BorderRadius::MAX,
                        FocusPolicy::Pass,
                    ));
                    map.spawn(dot(Mark::Direction, 5., Color::srgb_u8(201, 245, 255)));
                    map.spawn(dot(Mark::Player, 9., Color::srgb_u8(251, 255, 252)));
                });
        });
}

fn dot(mark: Mark, size: f32, color: Color) -> impl Bundle {
    (
        mark,
        Node {
            border: UiRect::all(Val::Px(1.)),
            ..box_at(Vec2::ZERO, Vec2::splat(size))
        },
        BackgroundColor(color),
        BorderColor(Color::srgb_u8(15, 35, 33)),
        BorderRadius::MAX,
        FocusPolicy::Pass,
    )
}

fn box_at(point: Vec2, size: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(point.x),
        top: Val::Px(point.y),
        width: Val::Px(size.x),
        height: Val::Px(size.y),
        ..default()
    }
}

fn key_color(kind: &str, height: i32) -> [u8; 4] {
    let base = match kind {
        "Water" => return [74, 120, 142, 255],
        "Path" => [148_u8, 139, 105, 255],
        "Sand" => [164, 150, 107, 255],
        _ => [101, 119, 77, 255],
    };
    let shade = (height.clamp(0, 16) * 2) as u8;
    [
        base[0].saturating_add(shade),
        base[1].saturating_add(shade),
        base[2],
        255,
    ]
}

fn image(map: &Map) -> Image {
    let side = map.size as usize;
    let origin = map.world_center - IVec2::splat(map.size / 2);
    let mut pixels = Vec::with_capacity(side * side * 4);
    for z in 0..side {
        for x in 0..side {
            let cell = origin + ivec2(x as i32, z as i32);
            let tile = map.tile(cell.x, cell.y);
            pixels.extend_from_slice(&key_color(&tile.kind, tile.height));
        }
    }
    for object in &map.objects {
        let (radius, color) = match object.kind.as_str() {
            "Fir" | "Pine" => (2, [46, 73, 54, 255]),
            "Tree" | "Maple" => (2, [62, 86, 58, 255]),
            "Bush" => (1, [78, 99, 62, 255]),
            _ => continue,
        };
        let at = object.pos() - origin;
        paint(&mut pixels, side, at, radius, color);
    }
    for (tile, pixel) in map.fog.pixels.iter().zip(pixels.chunks_exact_mut(4)) {
        if *tile == 0 {
            pixel.copy_from_slice(&[12, 19, 24, 255]);
        } else if *tile < 255 {
            for channel in &mut pixel[..3] {
                *channel /= 2;
            }
        }
    }
    Image::new(
        Extent3d {
            width: side as u32,
            height: side as u32,
            ..default()
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    )
}

fn paint(pixels: &mut [u8], side: usize, at: IVec2, radius: i32, color: [u8; 4]) {
    for z in -radius..=radius {
        for x in -radius..=radius {
            let p = at + ivec2(x, z);
            if x * x + z * z > radius * radius
                || p.min_element() < 0
                || p.max_element() >= side as i32
            {
                continue;
            }
            let i = 4 * (p.y as usize * side + p.x as usize);
            pixels[i..i + 4].copy_from_slice(&color);
        }
    }
}

fn set_box(node: &mut Mut<'_, Node>, point: Vec2, size: f32) {
    let left = Val::Px(point.x - size * 0.5);
    let top = Val::Px(point.y - size * 0.5);
    if node.left != left || node.top != top || node.width != Val::Px(size) {
        node.left = left;
        node.top = top;
        node.width = Val::Px(size);
        node.height = Val::Px(size);
    }
}

pub(super) fn update(
    town: Res<Town>,
    edit: Res<Edit>,
    menu: Res<menu::Menu>,
    mut panel: Single<&mut Node, (With<Overview>, Without<Mark>)>,
    mut count: Single<&mut Text, With<SurvivorCount>>,
    mut map_image: Single<&mut ImageNode, With<OverviewTexture>>,
    mut marks: Query<(&Mark, &mut Node), Without<Overview>>,
    mut images: ResMut<Assets<Image>>,
    mut cache: Local<Option<(u64, usize, u32)>>,
    time: Res<Time>,
    mut refresh: Local<f32>,
) {
    let map = &town.map;
    let settlement = town.game_only && !map.fog.pixels.is_empty();
    if !town.active || menu.open || town.choosing_map || map.size <= 0
        || !settlement
    {
        if panel.display != Display::None {
            panel.display = Display::None;
        }
        *cache = None;
        return;
    }
    let session = {
        if count.0 != "Settlement" {
            count.0 = "Settlement".into();
        }
        (map.fog.sight, map.objects.len(), map.seed.unwrap_or_default())
    };
    *refresh -= time.delta_secs();
    if *cache != Some(session) && (cache.is_none() || *refresh <= 0.) {
        *refresh = 0.25;
        map_image.image = images.add(image(map));
        *cache = Some(session);
    }
    let loc = edit
        .player
        .as_ref()
        .map(|p| (p.position, p.heading))
        .or_else(|| {
            if settlement { return Some((edit.focus, town.yaw + std::f32::consts::PI)); }
            None
        });
    let scale = SIDE / town.map.size as f32;
    let center = Vec2::splat(SIDE * 0.5) - town.map.world_center.as_vec2() * scale;
    for (mark, mut node) in &mut marks {
        if *mark == Mark::Zone {
            if node.display != Display::None { node.display = Display::None; }
        } else if let Some((position, heading)) = loc {
            let player =
                (center + position.xz() * scale).clamp(Vec2::splat(5.), Vec2::splat(SIDE - 5.));
            let direction = vec2(heading.sin(), heading.cos());
            let (point, size) = if *mark == Mark::Player {
                (player, 9.)
            } else {
                (player + direction * 7., 5.)
            };
            set_box(&mut node, point, size);
            if node.display != Display::Flex {
                node.display = Display::Flex;
            }
        } else if node.display != Display::None {
            node.display = Display::None;
        }
    }
    if panel.display != Display::Flex {
        panel.display = Display::Flex;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settlement_minimap_masks_unseen_land_and_dims_memory() {
        let mut map = Map::blank(16);
        map.fog.pixels = vec![0; 256];
        map.fog.pixels[1] = 96;
        map.fog.pixels[2] = 255;
        let rendered = image(&map);
        let pixels = rendered.data.as_ref().unwrap();
        assert_eq!(&pixels[..4], &[12, 19, 24, 255]);
        assert_eq!(&pixels[4..7], &[pixels[8] / 2, pixels[9] / 2, pixels[10] / 2]);
        assert_eq!(&pixels[8..12], &key_color(&map.tiles[2].kind, map.tiles[2].height));
        assert_eq!(&pixels[136 * 4..137 * 4], &pixels[..4]);
    }
}
