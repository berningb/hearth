use super::*;
use ops::{Command, Source};

#[derive(Component, Copy, Clone, PartialEq)]
pub(in crate::settlement_ui::pawns) enum Hit {
    Figure,
    Drop,
    Row(usize),
    Tile(usize),
    Option(usize),
}
#[derive(Component)]
pub(in crate::settlement_ui::pawns) enum Overlay {
    Ghost,
    Menu,
    Title,
    Label(usize),
}
pub(in crate::settlement_ui::pawns) struct Gesture {
    actor: usize,
    key: crate::town_health::Key,
    source: Source,
    loot: Loot,
    worn: bool,
    popup: Option<Vec2>,
}
impl Gesture {
    fn options(&self) -> Vec<(&'static str, Command)> {
        let mut rows = vec![];
        if self.worn {
            rows.push(("Unequip", Command::Unequip));
        } else if let Some(slot) = ops::destination(self.loot.item) {
            rows.push(("Equip", Command::Equip(slot)));
        }
        if self.loot.qty > 1 {
            rows.push(("Drop one", Command::Drop(true)));
            rows.push(("Drop stack", Command::Drop(false)));
        } else {
            rows.push(("Drop", Command::Drop(false)));
        }
        rows
    }
}
pub(super) fn setup(p: &mut ChildSpawnerCommands) {
    p.spawn((
        Overlay::Ghost,
        rect(0., 0., 44., 44.),
        ImageNode::default(),
        FocusPolicy::Pass,
        ZIndex(15),
    ));
    p.spawn((
        Overlay::Menu,
        Panel,
        Interaction::None,
        Node {
            border: UiRect::all(Val::Px(1.)),
            ..rect(0., 0., 190., 135.)
        },
        BackgroundColor(Color::srgb_u8(20, 28, 23)),
        BorderColor(GOLD),
        BorderRadius::all(Val::Px(7.)),
        FocusPolicy::Block,
        ZIndex(14),
    ))
    .with_children(|b| {
        b.spawn((
            Overlay::Title,
            rect(12., 7., 168., 23.),
            words("", 14., GOLD),
        ));
        for i in 0..3 {
            b.spawn((
                Hit::Option(i),
                Panel,
                Interaction::None,
                rect(5., 33. + 32. * i as f32, 178., 29.),
                BackgroundColor(SHADE),
                BorderRadius::all(Val::Px(4.)),
                FocusPolicy::Block,
            ))
            .with_children(|row| {
                row.spawn((
                    Overlay::Label(i),
                    rect(9., 5., 159., 21.),
                    words("", 14., INK),
                ));
            });
        }
    });
}
pub(in crate::settlement_ui::pawns) fn cancel(
    mut state: ResMut<State>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
) {
    if state.gesture.is_some() && keys.clear_just_pressed(KeyCode::Escape) {
        state.gesture = None;
    }
}

pub(in crate::settlement_ui::pawns) fn manage(
    mut state: ResMut<State>,
    mut t: ResMut<Town>,
    mut edit: ResMut<Edit>,
    mouse: Res<ButtonInput<MouseButton>>,
    menu: Res<crate::menu::Menu>,
    session: Res<crate::town_pack::Session>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    hits: Query<(&Hit, &Interaction)>,
) {
    let mut pending = state.gesture.take();
    if edit.watch {
        state.gesture = None;
        return;
    }
    let (Some(actor), Ok(win)) = (t.selected, windows.single()) else {
        return;
    };
    if !win.focused
        || !t.active
        || t.editor_only
        || menu.open
        || t.items_open
        || session.active
        || t.dock != Dock::Closed
        || state.selected != Some(actor)
        || state.tab != Some(1)
        || state.map.0 != t.map.slot
        || state.map.1 != t.map.name
    {
        return;
    }
    let Some(o) = t
        .map
        .objects
        .get(actor)
        .filter(|o| o.person.is_some() && !o.dead() && o.resident())
    else {
        return;
    };
    let key = crate::town_health::key(o);
    if pending
        .as_ref()
        .is_some_and(|g| g.actor != actor || g.key != key)
    {
        return;
    }
    let left = mouse.just_pressed(MouseButton::Left);
    let right = mouse.just_pressed(MouseButton::Right);
    let release = mouse.just_released(MouseButton::Left);
    if !left && !right && !release {
        state.gesture = pending;
        return;
    }
    let hit = hits
        .iter()
        .find(|(_, i)| **i != Interaction::None)
        .map(|(h, _)| *h);
    let action = if let Some(g) = pending.as_ref().filter(|g| g.popup.is_some()) {
        if !left && !right {
            state.gesture = pending;
            return;
        }
        if let Some(Hit::Option(i)) = hit.filter(|_| left) {
            g.options().get(i).map(|r| r.1)
        } else {
            return;
        }
    } else if left || right {
        let view = View::new(o, &t.map, win.width());
        let item = match hit {
            Some(Hit::Row(i)) => view.gear.equipment[i].as_ref(),
            Some(Hit::Tile(i)) => view.tile(state.page * view.page_size() + i),
            _ => None,
        };
        let Some(item) = item else { return };
        let Some((source, loot)) = item.origin.clone() else {
            t.notice = "This item is reserved for work".into();
            return;
        };
        let popup = if right { Some(local(win)) } else { None };
        state.gesture = Some(Gesture {
            actor,
            key,
            source,
            loot,
            worn: matches!(hit, Some(Hit::Row(_))),
            popup,
        });
        return;
    } else if let Some(g) = pending.as_ref() {
        match hit {
            Some(Hit::Row(i)) if !g.worn => EQUIPMENT[i].1.map(Command::Equip),
            Some(Hit::Figure) if !g.worn => ops::destination(g.loot.item).map(Command::Equip),
            Some(Hit::Drop) => Some(Command::Drop(false)),
            Some(Hit::Tile(_)) if g.worn => Some(Command::Unequip),
            Some(Hit::Tile(i)) => {
                let view = View::new(o, &t.map, win.width());
                let to = state.page * view.page_size() + i;
                if let Some(from) = (0..view.gear.grid.len()).find(|&cell| {
                    view.tile(cell)
                        .and_then(|item| item.origin.as_ref())
                        .is_some_and(|(source, loot)| *source == g.source && loot == &g.loot)
                }) && from != to
                    && to < view.pages() * view.page_size()
                    && !view.tile(to).is_some_and(|item| item.origin.is_none())
                {
                    view.swap(&mut t.map.objects[actor], from, to);
                    edit.dirty = true;
                }
                return;
            }
            _ => None,
        }
    } else {
        None
    };
    if let (Some(g), Some(cmd)) = (pending.take(), action) {
        let placement = match (cmd, hit) {
            (Command::Unequip, Some(Hit::Tile(i))) => {
                let before = View::new(o, &t.map, win.width());
                let known: Vec<_> = before.gear.items.iter().filter_map(Item::address).collect();
                Some((state.page * before.page_size() + i, known))
            }
            _ => None,
        };
        match ops::apply(&mut t.map, actor, g.source, &g.loot, cmd) {
            Ok(()) => {
                edit.dirty = true;
                if let Some((to, known)) = placement {
                    let after = View::new(&t.map.objects[actor], &t.map, win.width());
                    if let Some(from) = (0..after.gear.grid.len()).find(|&cell| {
                        after.tile(cell).is_some_and(|item| {
                            item.id == g.loot.item
                                && item.address().is_some_and(|key| !known.contains(&key))
                        })
                    }) {
                        after.swap(&mut t.map.objects[actor], from, to);
                    }
                }
                t.revision += 1;
                t.notice.clear();
            }
            Err(reason) => t.notice = reason,
        }
    }
}
fn local(win: &Window) -> Vec2 {
    let scale = crate::town_ui::scale(win);
    win.cursor_position().unwrap_or_default() / scale - vec2(12., win.height() / scale - 480.)
}
pub(in crate::settlement_ui::pawns) fn draw(
    state: Res<State>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    icons: Res<crate::town_icons::Icons>,
    mut visuals: Query<
        (
            &Overlay,
            &mut Node,
            Option<&mut Text>,
            Option<&mut ImageNode>,
        ),
        Without<Hit>,
    >,
    mut hits: Query<(&Hit, &Interaction, &mut BackgroundColor, &mut Node), Without<Overlay>>,
) {
    let Ok(win) = windows.single() else { return };
    let gesture = state.gesture.as_ref();
    let menu = gesture.filter(|g| g.popup.is_some());
    let drag = gesture.filter(|g| g.popup.is_none());
    let options = menu.map(Gesture::options).unwrap_or_default();
    let height = 37. + 32. * options.len() as f32;
    let target = drag
        .filter(|g| !g.worn)
        .and_then(|g| ops::destination(g.loot.item));
    for (hit, interaction, mut bg, mut node) in &mut hits {
        if let Hit::Option(i) = hit {
            node.display = if *i < options.len() {
                Display::Flex
            } else {
                Display::None
            };
        }
        let compatible = match hit {
            Hit::Row(i) => target.is_some() && EQUIPMENT[*i].1 == target,
            Hit::Tile(_) => drag.is_some_and(|g| g.worn),
            _ => false,
        };
        bg.0 = if matches!(hit, Hit::Drop) && drag.is_some() {
            Color::srgb_u8(128, 56, 38)
        } else if compatible {
            Color::srgb_u8(61, 94, 58)
        } else if *interaction != Interaction::None {
            Color::srgb_u8(79, 69, 44)
        } else {
            SHADE
        };
    }
    for (kind, mut node, text, image) in &mut visuals {
        match kind {
            Overlay::Ghost => {
                node.display = Display::None;
                if let Some((handle, uv)) = drag.and_then(|g| icons.item(g.loot.item)) {
                    let mut image = image.unwrap();
                    image.image = handle;
                    image.rect = Some(uv);
                    let pos = local(win);
                    node.left = Val::Px(pos.x - 22.);
                    node.top = Val::Px(pos.y - 22.);
                    node.display = Display::Flex;
                }
            }
            Overlay::Menu => {
                node.display = Display::None;
                if let Some(pos) = menu.and_then(|g| g.popup) {
                    node.display = Display::Flex;
                    node.left = Val::Px(
                        pos.x
                            .clamp(5., (win.width() - 24.).clamp(715., 1040.) - 200.),
                    );
                    node.top = Val::Px(pos.y.clamp(5., 368. - height));
                    node.height = Val::Px(height);
                }
            }
            Overlay::Title => {
                if let Some(g) = menu {
                    text.unwrap().0 = crate::items::NAMES[g.loot.item].into();
                }
            }
            Overlay::Label(i) => {
                if let Some((label, _)) = options.get(*i) {
                    text.unwrap().0 = (*label).into();
                }
            }
        }
    }
}
