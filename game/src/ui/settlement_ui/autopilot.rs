use super::*;

#[derive(Component, Copy, Clone, PartialEq)]
pub(super) enum Toggle {
    Rooms,
    Temperature,
    Roofs,
    Autopilot,
}

#[derive(Component)]
struct Autopilot;
#[derive(Component)]
pub(super) struct Tip(bool);

#[derive(Component)]
pub(super) struct Badge {
    direct: bool,
    right: f32,
    entity: Entity,
    on: Handle<Image>,
    off: Handle<Image>,
}

pub(super) fn setup(c: &mut Commands, images: &mut Assets<Image>) {
    // Direct control hides the manager bar, so give its Autopilot button a viewport too.
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            ..default()
        },
        FocusPolicy::Pass,
    ))
    .with_children(|p| controls(p, images, true));
}

pub(super) fn controls(c: &mut ChildSpawnerCommands, images: &mut Assets<Image>, direct: bool) {
    let on = icons::icon(images, "ToggleOn");
    let off = icons::icon(images, "ToggleOff");
    for (i, (kind, icon)) in [
        (Toggle::Autopilot, "Autopilot"),
        (Toggle::Roofs, "RoofView"),
        (Toggle::Temperature, "Temperature"),
        (Toggle::Rooms, "Rooms"),
    ]
    .into_iter()
    .enumerate()
    {
        if direct && i != 0 {
            continue;
        }
        let mut entity = c.spawn((
            kind,
            bevy::prelude::Button,
            GlobalZIndex(120),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(32.),
                height: Val::Px(32.),
                bottom: Val::Px(52.),
                right: Val::Px(5. + 34. * i as f32),
                border: UiRect::all(Val::Px(1.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                display: if direct { Display::None } else { Display::Flex },
                ..default()
            },
            BorderRadius::all(Val::Px(5.)),
            BackgroundColor(PAPER),
            BorderColor(RULE),
        ));
        if direct {
            entity.insert(Autopilot);
        }
        entity.with_child((
            ImageNode::new(icons::icon(images, icon)),
            Node {
                width: Val::Px(26.),
                height: Val::Px(26.),
                ..default()
            },
            FocusPolicy::Pass,
        ));
        let id = entity
            .commands()
            .spawn((
                ImageNode::new(off.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(-2.),
                    right: Val::Px(-2.),
                    width: Val::Px(14.),
                    height: Val::Px(14.),
                    ..default()
                },
                FocusPolicy::Pass,
            ))
            .id();
        entity.add_child(id);
        entity.insert(Badge {
            direct,
            right: 5. + 34. * i as f32,
            entity: id,
            on: on.clone(),
            off: off.clone(),
        });
    }
    c.spawn((
        Tip(direct),
        GlobalZIndex(121),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(8.),
            display: Display::None,
            padding: UiRect::axes(Val::Px(10.), Val::Px(6.)),
            ..default()
        },
        BorderRadius::all(Val::Px(4.)),
        BackgroundColor(PAPER),
        words("", 14., INK),
    ));
}

pub(super) fn controls_position(t: &Town, edit: &Edit) -> (f32, f32) {
    let direct = edit.player.is_some();
    let mut bottom = if direct {
        12.
    } else if edit.watch {
        96.
    } else {
        52.
    };
    if !direct {
        let zone = t
            .zone
            .and_then(|id| t.map.plan.zones.iter().find(|z| z.id == id))
            .filter(|_| t.dock == Dock::Zones);
        let inspecting = t.tool == "Plan:Select";
        if crate_panel::selected(&t).is_some() || zone.is_some_and(|z| z.stockpile()) {
            // The expanded stock rules can fill the height at minimum UI scale.
            if t.filters_open {
                return (505., 166.);
            }
            bottom = filters::height(t.filters_open)
                + if t.dock == Dock::Zones && !inspecting {
                    166.
                } else {
                    52.
                };
        } else if zone.is_some_and(|z| z.growing.is_some()) {
            bottom = GROW_HEIGHT + 52.;
        } else if matches!(t.dock, Dock::Catalog | Dock::Crafting) {
            bottom = 232.;
        } else if matches!(t.dock, Dock::Orders | Dock::Zones) {
            bottom = 166.;
        }
    }
    (0., bottom)
}

pub(super) fn update(
    mut t: ResMut<Town>,
    mut edit: ResMut<Edit>,
    mut layers: ResMut<Overlays>,
    menu: Res<crate::menu::Menu>,
    lib: Res<Library>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut held: Local<bool>,
    mut floor: Local<i32>,
    mut buttons: Query<(
        &Toggle,
        &Badge,
        &Interaction,
        &ComputedNode,
        &GlobalTransform,
        &InheritedVisibility,
        &mut Node,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut tips: Query<(&Tip, &mut Node, &mut Text), Without<Toggle>>,
    mut icons: Query<&mut ImageNode>,
) {
    let direct_visible = t.active
        && (!t.editor_only || edit.player.is_some())
        && !t.choosing_map
        && !menu.open
        && !t.items_open
        && !t.map.colony.storage.open
        && !lib.maps_open
        && !lib.help_open
        && !lib.weather_open
        && !lib.layers_open
        && !lib.panels_open;
    let pilot = edit.can_autopilot(&t);
    let direct = edit.player.is_some();
    let visible = !direct || direct_visible;
    let clicked = !*held && mouse.just_pressed(MouseButton::Left);
    *held = mouse.pressed(MouseButton::Left);
    let mut hint = None;
    let (offset, bottom) = controls_position(&t, &edit);
    for (&kind, badge, state, layout, transform, inherited, mut node, mut bg, mut border) in
        &mut buttons
    {
        if badge.direct != direct || !visible || (direct && !pilot) {
            node.display = Display::None;
            continue;
        }
        let disabled = kind == Toggle::Autopilot && !pilot;
        node.display = Display::Flex;
        node.right = Val::Px(offset + badge.right);
        node.bottom = Val::Px(bottom);
        // The direct control HUD can intercept Bevy focus. Keep its physical hit test.
        let inside = direct
            && inherited.get()
            && layout.size().min_element() > 0.
            && windows.single().ok().is_some_and(|win| {
                win.focused
                    && win.physical_cursor_position().is_some_and(|p| {
                        Rect::from_center_size(transform.translation().truncate(), layout.size())
                            .contains(p)
                    })
            });
        let hover = inside || *state != Interaction::None;
        if hover {
            t.zone_ui = true;
            t.over_ui = true;
            if !disabled && clicked && (inside || *state == Interaction::Pressed) {
                match kind {
                    Toggle::Autopilot => edit.toggle_autopilot(&mut t),
                    Toggle::Rooms => layers.rooms = !layers.rooms,
                    Toggle::Temperature => layers.temperature = !layers.temperature,
                    Toggle::Roofs => {
                        if edit.auto {
                            edit.auto = false;
                            if t.cut == 99 {
                                let top = t
                                    .map
                                    .objects
                                    .iter()
                                    .filter(|o| crate::town::home(o))
                                    .map(|o| o.level)
                                    .max()
                                    .unwrap_or(0);
                                t.cut = (*floor).clamp(0, top.max(0));
                            }
                            t.revision += 1;
                        } else {
                            *floor = t.cut;
                            crate::editor::command(&mut t, &mut edit, "Auto");
                        }
                    }
                }
            }
        }
        let (on, name) = match kind {
            Toggle::Rooms => (layers.rooms, "Rooms"),
            Toggle::Temperature => (layers.temperature, "Temperature"),
            Toggle::Roofs => (edit.auto, "Roofs"),
            Toggle::Autopilot => (edit.autopilot, "Autopilot"),
        };
        if hover {
            hint = Some(format!(
                "{name}  ·  {}",
                if disabled {
                    "Unavailable"
                } else if on {
                    "On"
                } else {
                    "Off"
                }
            ));
        }
        if let Ok(mut image) = icons.get_mut(badge.entity) {
            let handle = if on { &badge.on } else { &badge.off };
            if image.image != *handle {
                image.image = handle.clone();
            }
        }
        bg.0 = if on {
            Color::srgb_u8(94, 74, 38)
        } else if hover {
            TILE
        } else {
            PAPER
        };
        border.0 = if hover {
            INK
        } else if on {
            GOLD
        } else {
            RULE
        };
    }
    for (tip, mut node, mut text) in &mut tips {
        node.right = Val::Px(offset + if direct { 44. } else { 146. });
        node.bottom = Val::Px(bottom);
        if tip.0 == direct
            && let Some(value) = &hint
        {
            node.display = Display::Flex;
            if text.0 != *value {
                text.0.clone_from(value);
            }
        } else {
            node.display = Display::None;
        }
    }
}

#[cfg(test)]
pub(crate) fn press_in_direct_control(t: Town, edit: Edit) -> (Town, Edit) {
    let mut app = App::new();
    app.insert_resource(t)
        .insert_resource(edit)
        .insert_resource(crate::menu::Menu::new(false))
        .init_resource::<Library>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Overlays>()
        .add_systems(Startup, |mut commands: Commands| {
            setup(&mut commands, &mut Assets::default())
        })
        .add_systems(Update, update);
    let mut window = Window::default();
    window.focused = true;
    window.set_physical_cursor_position(Some(vec2(1100., 94.).as_dvec2()));
    app.world_mut().spawn((window, bevy::window::PrimaryWindow));
    app.update();
    let world = app.world_mut();
    let mut q = world.query_filtered::<(
        &mut ComputedNode,
        &mut GlobalTransform,
        &mut InheritedVisibility,
        &Node,
    ), With<Autopilot>>();
    let (mut layout, mut transform, mut visible, node) = q
        .iter_mut(world)
        .find(|(_, _, _, n)| n.width == Val::Px(32.))
        .unwrap();
    assert_eq!(node.display, Display::Flex);
    layout.size = vec2(32., 32.);
    *transform = GlobalTransform::from_translation(vec3(1100., 94., 0.));
    *visible = InheritedVisibility::VISIBLE;
    world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    app.update();
    let world = app.world_mut();
    assert!(world.resource::<Edit>().watch_run.is_some());
    (
        world.remove_resource::<Town>().unwrap(),
        world.remove_resource::<Edit>().unwrap(),
    )
}
