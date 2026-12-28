use super::*;
use crate::town_pack::book::kitchen;

const HEIGHT: f32 = 250.;
const ROWS: usize = 6;
const FIRST: f32 = 49.;
const STEP: f32 = 64.;
#[derive(Component)]
pub(super) struct Kitchen;
#[derive(Component)]
pub(super) struct Icon(usize);
#[derive(Component)]
pub(super) enum Line {
    Title,
    Page,
    Output(usize),
    Cost(usize),
    Quantity(usize),
    Mode(usize),
    Stock(usize),
    Hint,
    Status,
}
#[derive(Component, Copy, Clone)]
pub(super) enum Action {
    Drag(usize),
    Adjust(usize, bool),
    Mode(usize),
    Page(bool),
    Clear,
    Close,
}

fn control(a: Action, mut node: Node) -> impl Bundle {
    node.border = UiRect::all(Val::Px(1.));
    node.align_items = AlignItems::Center;
    node.justify_content = JustifyContent::Center;
    (
        Panel,
        a,
        Interaction::None,
        node,
        BackgroundColor(TILE),
        BorderColor(RULE),
        BorderRadius::all(Val::Px(4.)),
        FocusPolicy::Block,
    )
}

pub(super) fn setup(root: &mut ChildSpawnerCommands) {
    root.spawn((Kitchen, panel(bottom(10., 54., 532., HEIGHT))))
        .with_children(|p| {
            p.spawn((Line::Title, rect(14., 10., 285., 30.), words("", 19., INK)));
            p.spawn((
                Line::Hint,
                bottom(16., 39., 395., 30.),
                words("", 13., MUTED),
            ));
            p.spawn((
                Line::Status,
                bottom(16., 7., 500., 30.),
                words("", 14., INK),
            ));
            p.spawn((
                Line::Page,
                rect(340., 13., 60., 22.),
                TextLayout::new_with_justify(JustifyText::Center),
                words("", 14., INK),
            ));
            for (next, x, label) in [(false, 304., "<"), (true, 403., ">")] {
                p.spawn(control(Action::Page(next), rect(x, 7., 35., 31.)))
                    .with_children(|b| {
                        b.spawn(words(label, 18., INK));
                    });
            }
            p.spawn(control(Action::Close, rect(450., 7., 68., 31.)))
                .with_children(|b| {
                    b.spawn(words("Close", 14., INK));
                });
            p.spawn(control(Action::Clear, bottom(423., 46., 95., 27.)))
                .with_children(|b| {
                    b.spawn(words("Cancel all", 13., INK));
                });
            for slot in 0..ROWS {
                let y = FIRST + STEP * slot as f32;
                p.spawn(control(Action::Drag(slot), rect(13., y, 505., 58.)))
                    .with_children(|r| {
                        for i in 0..6 {
                            r.spawn((
                                rect(8. + (i % 2) as f32 * 5., 20. + (i / 2) as f32 * 6., 3., 3.),
                                BackgroundColor(MUTED),
                                FocusPolicy::Pass,
                            ));
                        }
                        r.spawn((
                            Icon(slot),
                            ImageNode::default(),
                            rect(23., 6., 44., 44.),
                            FocusPolicy::Pass,
                        ));
                        r.spawn((
                            Line::Output(slot),
                            rect(74., 3., 188., 21.),
                            words("", 15., INK),
                        ));
                        r.spawn((
                            Line::Cost(slot),
                            rect(74., 23., 188., 33.),
                            words("", 12., MUTED),
                        ));
                        r.spawn((
                            Line::Quantity(slot),
                            rect(292., 16., 60., 26.),
                            TextLayout::new_with_justify(JustifyText::Center),
                            words("", 17., GOLD),
                        ));
                    });
                p.spawn(control(Action::Mode(slot), rect(411., y + 5., 101., 48.)))
                    .with_children(|b| {
                        for (line, top, size, color) in [
                            (Line::Mode(slot), 4., 14., INK),
                            (Line::Stock(slot), 25., 12., MUTED),
                        ] {
                            b.spawn((
                                line,
                                rect(0., top, 99., 19.),
                                TextLayout::new_with_justify(JustifyText::Center),
                                words("", size, color),
                            ));
                        }
                    });
                for (up, x, label) in [(false, 268., "<"), (true, 369., ">")] {
                    p.spawn(control(
                        Action::Adjust(slot, up),
                        rect(x, y + 10., 36., 38.),
                    ))
                    .with_children(|b| {
                        b.spawn(words(label, 21., INK));
                    });
                }
            }
        });
}

fn drop_slot(win: &Window, height: f32, rows: usize) -> Option<usize> {
    let scale = crate::town_ui::scale(win);
    let xy =
        win.cursor_position()? / scale - vec2(10., win.height() / scale - 54. - height + FIRST);
    if !win.focused || !(13. ..518.).contains(&xy.x) || !(0. ..STEP * rows as f32).contains(&xy.y) {
        return None;
    }
    Some((xy.y / STEP) as usize)
}

pub(super) fn update(
    mut t: ResMut<Town>,
    mut edit: ResMut<Edit>,
    mouse: Res<ButtonInput<MouseButton>>,
    root: Single<&Visibility, With<Root>>,
    win: Single<&Window>,
    icons: Res<crate::town_icons::Icons>,
    mut panel: Single<&mut Node, (With<Kitchen>, Without<Action>)>,
    mut buttons: Query<(
        &Action,
        &Interaction,
        &mut BorderColor,
        &mut BackgroundColor,
        &mut Node,
    )>,
    mut lines: Query<(&Line, &mut Text, &mut TextColor)>,
    mut images: Query<(&Icon, &mut ImageNode)>,
    mut drag: Local<Option<(usize, usize)>>,
    mut page: Local<(Option<usize>, usize)>,
) {
    panel.display = Display::None;
    let previous = drag.take();
    if **root != Visibility::Visible || !t.game_only || t.dock != Dock::Closed || t.tool != "Select"
    {
        return;
    }
    let Some(i) = t.selected else { return };
    let Some(o) = t.map.objects.get(i) else {
        return;
    };
    let mut order = kitchen::order(o);
    if order.is_empty() {
        return;
    }
    if page.0 != Some(i) {
        *page = (Some(i), 0);
    }
    let pages = order.len().div_ceil(ROWS);
    page.1 = page.1.min(pages - 1);
    let mut start = page.1 * ROWS;
    let mut visible = (order.len() - start).min(ROWS);
    let multiple = order.len() > 1;
    let height = HEIGHT + STEP * (order.len().clamp(2, ROWS) - 2) as f32;
    panel.height = Val::Px(height);
    let left = MouseButton::Left;
    if !edit.watch
        && let Some((owner, from)) = previous
        && owner == i
        && multiple
        && win.focused
    {
        if mouse.just_released(left) {
            if let Some(to) = drop_slot(&win, height, visible) {
                let promote = from == order[start + to] && pages > 1;
                let target = if promote { order[0] } else { order[start + to] };
                if kitchen::reorder(&mut t.map.objects[i], from, target) {
                    edit.dirty = true;
                    order = kitchen::order(&t.map.objects[i]);
                    if promote {
                        page.1 = 0;
                        start = 0;
                        visible = ROWS;
                    }
                }
            }
        } else if mouse.pressed(left) {
            *drag = previous;
        }
    }
    let show = &order[start..start + visible];
    let ready: Vec<_> = show
        .iter()
        .map(|&row| kitchen::available(&t.map, i, row))
        .collect();
    let mut next_page = page.1;
    for (&action, state, mut border, mut fill, mut node) in &mut buttons {
        let station = &t.map.objects[i];
        let hidden = match action {
            Action::Drag(s) | Action::Mode(s) | Action::Adjust(s, _) => s >= visible,
            Action::Page(_) => pages <= 1,
            Action::Clear => station.batches == 0,
            _ => false,
        };
        node.display = if hidden { Display::None } else { Display::Flex };
        if hidden {
            continue;
        }
        let preview = matches!(action,Action::Drag(s) if drag.is_some() && drop_slot(&win, height, visible)==Some(s));
        let active = matches!(action,Action::Drag(s) if kitchen::count(station,show[s])>0)
            || matches!(action, Action::Mode(s) if kitchen::keep(station, show[s]));
        let disabled = edit.watch && !matches!(action, Action::Close | Action::Page(_))
            || matches!(action,Action::Adjust(s,false) if kitchen::count(station,show[s])==0);
        border.0 = if preview || (!disabled && *state != Interaction::None && drag.is_none()) {
            GOLD
        } else {
            RULE
        };
        fill.0 = if preview {
            Color::srgb_u8(83, 69, 43)
        } else if active {
            Color::srgb_u8(46, 59, 44)
        } else if matches!(action, Action::Drag(s) | Action::Adjust(s, true) if !ready[s]) {
            Color::srgb_u8(46, 46, 46)
        } else if matches!(action, Action::Adjust(_, true)) {
            Color::srgb_u8(65, 98, 56)
        } else {
            TILE
        };
        if disabled || *state != Interaction::Pressed || !mouse.just_pressed(left) {
            continue;
        }
        if edit.watch && !matches!(action, Action::Close | Action::Page(_)) {
            continue;
        }
        match action {
            Action::Page(forward) => {
                next_page = if forward {
                    (page.1 + 1) % pages
                } else {
                    (page.1 + pages - 1) % pages
                };
            }
            Action::Close => {
                t.selected = None;
                return;
            }
            Action::Drag(slot) => {
                if multiple {
                    *drag = Some((i, show[slot]));
                }
            }
            Action::Mode(slot) => {
                if kitchen::toggle_keep(&mut t.map.objects[i], show[slot]) {
                    edit.dirty = true;
                }
            }
            Action::Adjust(slot, up) => {
                if kitchen::adjust(&mut t.map.objects[i], show[slot], up) {
                    if up {
                        let at = t.map.objects[i].pos();
                        t.map.colony.requests.push(crate::town_colony::Request::Station(at));
                    }
                    edit.dirty = true;
                }
            }
            Action::Clear => {
                kitchen::clear(&mut t.map.objects[i]);
                edit.dirty = true;
            }
        }
    }
    panel.display = Display::Flex;
    let current_page = page.1;
    page.1 = next_page;
    let station = &t.map.objects[i];
    for (icon, mut img) in &mut images {
        let Some(&row) = show.get(icon.0) else {
            continue;
        };
        img.color = if ready[icon.0] {
            Color::WHITE
        } else {
            Color::srgba(0.65, 0.65, 0.65, 0.65)
        };
        if let Some((image, region)) = kitchen::item(station, row).and_then(|id| icons.item(id)) {
            if img.image != image || img.rect != Some(region) {
                img.image = image;
                img.rect = Some(region);
            }
        }
    }
    let crafting = kitchen::crafting(station);
    let role = if crafting { "Crafting" } else { "Cooking" };
    let level = |p: &crate::town_colony::Person| if crafting { p.crafting } else { p.cooking };
    let workers = t
        .map
        .objects
        .iter()
        .filter(|o| !o.dead() && o.resident())
        .filter_map(|o| o.person.as_deref())
        .filter(|p| level(p) > 0);
    let stocks: Vec<_> = show
        .iter()
        .map(|&row| kitchen::keep(station, row).then(|| kitchen::stock(&t.map, station, row)))
        .collect();
    let rows: Vec<_> = show
        .iter()
        .map(|&row| kitchen::row_details(station, row))
        .collect();
    let status = if station.work_order.is_some() {
        "Waiting for construction".into()
    } else if station.tan_remaining > 0. {
        let percent = 100. * (1. - station.tan_remaining / kitchen::TAN_SECONDS);
        format!("Drying hide  {:.0}%   ·   Leather will drop at the rack", percent.floor())
    } else if station.relocate_to.is_some() {
        "Waiting for relocation".into()
    } else if station.kind == "Tanning Rack" && station.batches == 0 {
        "Auto-loads loose hides. Queue orders to use storage.".into()
    } else if station.batches == 0 && pages > 1 {
        "Use arrows to queue. Grey recipes wait for supplies.".into()
    } else if station.batches == 0 {
        "Use arrows to set batches or a Keep target in items".into()
    } else if kitchen::satisfied(&t.map, station) {
        if order.iter().any(|&r| {
            kitchen::keep(station, r)
                && kitchen::count(station, r) > 0
                && kitchen::stock(&t.map, station, r).0 < u32::from(kitchen::count(station, r))
        }) {
            "Waiting for finished items to reach storage".into()
        } else {
            "Stock target met. Work resumes when supplies drop.".into()
        }
    } else if let Some(reason) = kitchen::shortage(&t.map, i) {
        reason
    } else if let Some(p) = workers.clone().find(|p| p.cooking_at() == Some(i)) {
        format!("Assigned to {}   ·   {role} level {}", p.name, level(p))
    } else if !workers.into_iter().any(|p| {
        if crafting {
            p.craft_priority > 0
        } else {
            p.cook_priority > 0
        }
    }) {
        format!("Enable {role} for a villager in Work")
    } else if crafting {
        "Waiting for a crafter".into()
    } else {
        "Waiting for an available cook".into()
    };
    for (line, mut text, mut color) in &mut lines {
        if let Line::Output(s) | Line::Cost(s) | Line::Quantity(s) | Line::Mode(s) | Line::Stock(s) =
            *line
            && s >= visible
        {
            continue;
        }
        if let Line::Output(s) = *line {
            color.0 = if ready[s] { INK } else { MUTED };
        }
        let value = match *line {
            Line::Page => {
                if pages > 1 {
                    format!("{} / {pages}", current_page + 1)
                } else {
                    String::new()
                }
            }
            Line::Title if pages > 1 => {
                format!("{}   ·   {} ordered", station.kind, station.batches)
            }
            Line::Title => format!("{}   /   Orders", station.kind),
            Line::Hint => {
                if drag.is_some() {
                    "Release over a row to move it".into()
                } else if pages > 1 {
                    "Click recipe for first priority  ·  Drag to reorder".into()
                } else if multiple {
                    "Drag to reorder  ·  Click Make / Keep to switch".into()
                } else {
                    "Ingredients shown per batch".into()
                }
            }
            Line::Status => status.clone(),
            Line::Output(s) if station.kind == "Butcher Table" && stocks[s].is_some() => {
                if show[s] == 0 {
                    "Game to meat"
                } else {
                    "Catch to meat"
                }
                .into()
            }
            Line::Output(s) => rows[s].as_ref().map(|r| r.0.clone()).unwrap_or_default(),
            Line::Cost(s) => rows[s].as_ref().map(|r| r.1.clone()).unwrap_or_default(),
            Line::Mode(s) => if stocks[s].is_some() { "Keep" } else { "Make" }.into(),
            Line::Stock(s) => match stocks[s] {
                Some((n, _)) => format!("{n} stored"),
                None => "Batches".into(),
            },
            Line::Quantity(s) => kitchen::count(station, show[s]).to_string(),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}
