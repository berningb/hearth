//! Ambient animal sleep cues, independent of the nameplate toggle.
use super::*;
use town_fauna_art::{AnimalHead, PickRoot};

#[derive(Component)]
pub(crate) struct SleepZ;

pub(crate) fn update(
    mut commands: Commands,
    town: Res<Town>,
    menu: Res<menu::Menu>,
    time: Res<Time>,
    win: Single<&Window>,
    camera: Single<
        (&Camera, &GlobalTransform),
        (
            With<Camera3d>,
            Without<viewer::PortraitCamera>,
            Without<town_icons::Studio>,
        ),
    >,
    heads: Query<(&GlobalTransform, &InheritedVisibility, &ChildOf), With<AnimalHead>>,
    roots: Query<&PickRoot>,
    creatures: Query<(&GlobalTransform, &InheritedVisibility, &town_land::CreatureRoot)>,
    swimmers: Query<(&GlobalTransform, &InheritedVisibility, &crate::town_fish::Catch)>,
    mut parts: Local<Vec<Entity>>,
    mut pool: Query<(&mut Node, &mut TextColor, &mut TextShadow), With<SleepZ>>,
) {
    let mut used = 0;
    if town.active
        && !menu.open
        && town.map.view_floor.is_none()
        && !town.items_open
        && !town.map.colony.open
        && !town.map.colony.storage.open
    {
        let (cam, view) = *camera;
        let factor = scale(&win);
        let screen = Rect::from_corners(Vec2::ZERO, win.size());
        let mut draw = |head: Vec3, seed: f32| {
            let Ok(point) = cam.world_to_viewport(view, head) else {
                return;
            };
            if !screen.contains(point) {
                return;
            }
            let origin = point / factor;
            let t = time.elapsed_secs() + seed;
            for i in 0..2 {
                let u = (t / 2.8 + i as f32 * 0.5).fract();
                let drift = 14. * u + 4. * (u * std::f32::consts::TAU).sin();
                let alpha = (u * 7.).min((1. - u) * 4.).min(1.);
                let pos = origin + vec2(7. + drift, -18. - 46. * u) - Vec2::splat(10.);
                let node = Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(pos.x),
                    top: Val::Px(pos.y),
                    width: Val::Px(20.),
                    height: Val::Px(20.),
                    ..default()
                };
                let tint = TextColor(Color::srgba(0.91, 0.98, 1., alpha));
                let shadow = TextShadow {
                    offset: vec2(1., 1.5),
                    color: Color::srgba(0.04, 0.10, 0.19, alpha * 0.9),
                };
                if let Some(&id) = parts.get(used)
                    && let Ok((mut n, mut ink, mut shade)) = pool.get_mut(id)
                {
                    *n = node;
                    *ink = tint;
                    *shade = shadow;
                } else {
                    let id = commands
                        .spawn((
                            SleepZ,
                            node,
                            FocusPolicy::Pass,
                            GlobalZIndex(2),
                            Text::new("Z"),
                            TextFont {
                                font_size: 14.,
                                ..default()
                            },
                            TextLayout::new_with_justify(JustifyText::Center).with_no_wrap(),
                            tint,
                            shadow,
                        ))
                        .id();
                    if used == parts.len() {
                        parts.push(id);
                    } else {
                        parts[used] = id;
                    }
                }
                used += 1;
            }
        };
        for (tr, visible, parent) in &heads {
            if !visible.get() {
                continue;
            }
            let Ok(id) = roots.get(parent.parent()) else {
                continue;
            };
            let Some(a) = town.map.colony.fauna.animals.get(id.0) else {
                continue;
            };
            if !a.sleeping() {
                continue;
            }
            let nose = match a.kind {
                town_fauna::Kind::Horse | town_fauna::Kind::Deer => vec3(0., 1.77, 1.46),
                _ => vec3(0., 0.52, 0.33),
            };
            draw(tr.transform_point(nose), id.0 as f32 * 2.17);
        }
        for (tr, visible, animal) in &swimmers {
            if visible.get() && town_fauna::creatures::aquatic_sleep(&town.map,animal.key) {
                draw(tr.translation()+Vec3::Y*0.4,tr.translation().z.abs());
            }
        }
        for (tr, visible, root) in &creatures {
            if visible.get() && let Some(o) = root.object(&town.map) && town_fauna::sleeping(o) {
                draw(tr.translation() + Vec3::Y * root.1 * town_fauna::creatures::scale(o), tr.translation().x.abs());
            }
        }
    }
    for &id in &parts[used..] {
        if let Ok((mut node, ..)) = pool.get_mut(id)
            && node.display != Display::None
        {
            node.display = Display::None;
        }
    }
}
