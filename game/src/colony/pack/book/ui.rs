use super::*;
use crate::hud::{frame, label, rect};
use bevy::ui::FocusPolicy;
const PAPER: Color = Color::srgb(240. / 255., 232. / 255., 215. / 255.);
const GOLD: Color = Color::srgb(212. / 255., 174. / 255., 104. / 255.);
const QUIET: Color = Color::srgb(157. / 255., 168. / 255., 162. / 255.);
const READY: Color = Color::srgb(0.57, 0.91, 0.61);
const NO: Color = Color::srgb(1., 0.55, 0.43);
const INK: Color = Color::srgb(23. / 255., 29. / 255., 27. / 255.);
const EDGE: Color = Color::srgb(54. / 255., 62. / 255., 56. / 255.);
const PANEL: Color = Color::srgb(32. / 255., 40. / 255., 37. / 255.);
#[derive(Component, Copy, Clone, PartialEq)]
pub(crate) enum Act {
    Open,
    Panel,
    Back,
    Search,
    Clear,
    Section(usize),
    Sort,
    Favorite,
    Close,
    Filter,
    Source,
    Prev,
    Next,
    Row(usize),
    Less,
    More,
    Make,
    Urgent,
    HoldAll,
    Max,
    QueuePrev,
    QueueNext,
    Hold,
    First,
    Remove,
    Handoff,
}
#[derive(Component, Copy, Clone)]
pub(crate) enum Line {
    Button(Act),
    Name(usize),
    Cost(usize),
    Status(usize),
    Page,
    Heading,
    Owner,
    Description,
    Weight,
    Title,
    Material(usize),
    Ingredient(usize),
    Station,
    Info,
    Qty,
    Message,
}
#[derive(Component)]
pub(crate) struct Icon(usize);
fn text(p: &mut ChildSpawnerCommands, l: Line, x: f32, y: f32, w: f32, h: f32, size: f32) {
    p.spawn((l, label("", size, PAPER), rect(x, y, w, h)));
}
fn button(p: &mut ChildSpawnerCommands, a: Act, x: f32, y: f32, w: f32, h: f32) {
    p.spawn((
        Button,
        a,
        frame(x, y, w, h),
        BorderRadius::all(Val::Px(4.)),
        BackgroundColor(PANEL),
        BorderColor(EDGE),
    ))
    .with_child((Line::Button(a), label("", 14., PAPER)));
}
pub(crate) fn setup(p: &mut ChildSpawnerCommands) {
    use Act::*;
    p.spawn((
        Button,
        Open,
        ZIndex(15),
        Node {
            display: Display::None,
            ..frame(468., 16., 117., 34.)
        },
        BackgroundColor(PANEL),
        BorderColor(GOLD),
    ))
    .with_child(label("Craft book", 15., PAPER));
    p.spawn((
        Panel,
        Interaction::None,
        FocusPolicy::Block,
        GlobalZIndex(80),
        Node {
            display: Display::None,
            ..rect(-244., -53., 894., 573.)
        },
        BackgroundColor(INK),
        Outline::new(Val::Px(2.), Val::Px(0.), EDGE),
    ))
    .with_children(|p| {
        text(p, Line::Heading, 20., 13., 180., 34., 25.);
        text(p, Line::Owner, 205., 19., 277., 28., 16.);
        button(p, Back, 759., 10., 78., 34.);
        button(p, Close, 844., 10., 36., 34.);
        button(p, Search, 14., 61., 277., 33.);
        button(p, Clear, 292., 61., 32., 33.);
        button(p, Filter, 337., 61., 161., 33.);
        button(p, Sort, 511., 61., 158., 33.);
        button(p, Source, 682., 61., 198., 33.);
        for y in [52., 102.] {
            p.spawn((rect(14., y, 866., 1.), BackgroundColor(EDGE)));
        }
        for (x, w) in [(14., 152.), (174., 320.), (502., 378.)] {
            p.spawn((
                frame(x, 112., w, 448.),
                BorderRadius::all(Val::Px(5.)),
                BackgroundColor(PANEL),
                BorderColor(EDGE),
                FocusPolicy::Pass,
            ));
        }
        for (i, group) in GROUPS.iter().enumerate() {
            let y = 119. + i as f32 * 39.5;
            p.spawn((
                Button,
                Section(i),
                frame(19., y, 142., 37.),
                BorderRadius::all(Val::Px(4.)),
                BackgroundColor(PANEL),
                BorderColor(EDGE),
            ))
            .with_children(|row| {
                row.spawn((
                    Icon(ROWS + 1 + MATERIAL_ROWS + i),
                    ImageNode::default(),
                    rect(4., 5., 29., 29.),
                    FocusPolicy::Pass,
                ));
                row.spawn((label(group, 14., PAPER), rect(39., 10., 101., 24.)));
            });
        }
        button(p, QueuePrev, 19., 480., 34., 32.);
        button(p, Hold, 55., 480., 70., 32.);
        button(p, QueueNext, 127., 480., 34., 32.);
        button(p, First, 19., 516., 68., 33.);
        button(p, Remove, 90., 516., 71., 33.);
        button(p, Handoff, 485., 11., 261., 31.);
        text(p, Line::Page, 185., 122., 302., 25., 16.);
        for k in 0..ROWS {
            p.spawn((
                Button,
                Row(k),
                frame(181., 152. + k as f32 * 51., 306., 48.),
                BorderRadius::all(Val::Px(4.)),
                BackgroundColor(PANEL),
                BorderColor(EDGE),
            ))
            .with_children(|p| {
                p.spawn((
                    Icon(k),
                    ImageNode::default(),
                    rect(3., 1., 44., 44.),
                    FocusPolicy::Pass,
                ));
                text(p, Line::Name(k), 52., 3., 175., 21., 15.);
                text(p, Line::Cost(k), 52., 25., 249., 18., 12.);
                text(p, Line::Status(k), 230., 4., 76., 19., 12.);
            });
        }
        button(p, Prev, 182., 516., 144., 33.);
        button(p, Next, 341., 516., 144., 33.);
        text(p, Line::Title, 516., 123., 239., 30., 20.);
        button(p, Favorite, 759., 120., 110., 30.);
        p.spawn((
            town_icons::DisplayModel,
            Icon(ROWS),
            ImageNode::default(),
            rect(516., 153., 134., 134.),
            FocusPolicy::Pass,
        ));
        text(p, Line::Description, 662., 159., 200., 91., 15.);
        text(p, Line::Weight, 662., 252., 200., 36., 14.);
        for y in [290., 318., 414., 455.] {
            p.spawn((rect(516., y, 348., 1.), BackgroundColor(EDGE)));
        }
        p.spawn((
            label("Required materials", 15., PAPER),
            rect(518., 295., 170., 22.),
        ));
        p.spawn((label("Have / Need", 13., GOLD), rect(768., 297., 98., 22.)));
        for i in 0..MATERIAL_ROWS {
            let y = 319. + i as f32 * 24.;
            p.spawn((
                Icon(ROWS + i + 1),
                ImageNode::default(),
                rect(518., y, 23., 23.),
                FocusPolicy::Pass,
            ));
            text(p, Line::Ingredient(i), 547., y + 2., 217., 21., 14.);
            text(p, Line::Material(i), 750., y + 2., 118., 21., 13.);
        }
        text(p, Line::Station, 518., 418., 345., 29., 15.);
        button(p, Less, 516., 465., 33., 36.);
        p.spawn((frame(549., 465., 55., 36.), FocusPolicy::Pass))
            .with_child((Line::Qty, label("", 15., PAPER)));
        button(p, More, 604., 465., 33., 36.);
        button(p, Make, 646., 465., 77., 36.);
        button(p, Urgent, 727., 465., 76., 36.);
        button(p, Max, 807., 465., 60., 36.);
        text(p, Line::Message, 517., 506., 347., 24., 14.);
        text(p, Line::Info, 517., 529., 347., 28., 12.);
        button(p, HoldAll, 764., 530., 104., 28.);
    });
}
pub(crate) fn input(
    time: Res<Time>,
    mut s: ResMut<Session>,
    mut t: ResMut<Town>,
    mut e: ResMut<Edit>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    buttons: Query<(&Act, &Interaction)>,
    mut keyboard: EventReader<bevy::input::keyboard::KeyboardInput>,
) {
    let Some(index) = s.owner else { return };
    let s = &mut *s;
    let b = &mut s.book;
    let y = &mut s.yard;
    if !s.active || y.f[0].hp <= 0 || e.player.as_ref().is_none_or(|p| p.index != index) {
        *b = Book::default();
        return;
    }
    let previous = b.orders.len();
    let was_paused = b.paused;
    let was_handoff = b.handoff;
    let mut changed = false;
    (|| {
    if !y.inventory || y.health_tab {
        b.open = false;
        b.typing = false;
    }
    let click = y.inventory && !y.health_tab && mouse.just_pressed(MouseButton::Left);
    let act = click
        .then(|| {
            buttons
                .iter()
                .find_map(|(a, i)| (*i == Interaction::Pressed && *a != Act::Panel).then_some(*a))
        })
        .flatten();
    if !b.open {
        if act == Some(Act::Open) && y.drag.is_none() && s.menu.is_none() {
            if s.controlled { b.arena_catalog(); }
            if b.orders.len() == 0 { b.production = None; }
            b.open = true;
            if b.category >= 9 { b.category = 0; }
            b.qty = 1;
            b.message.clear();
            b.source = super::Filter::All;
            s.bulk = None;
            s.action = None;
            y.claim = None;
        } else if b.orders.len() == 0 {
            return;
        }
    }
    let cancel = keys.just_pressed(KeyCode::Escape) || mouse.just_pressed(MouseButton::Right);
    if b.open && (cancel || matches!(act, Some(Act::Back | Act::Close)) || keys.just_pressed(KeyCode::Tab)) {
        keys.clear_just_pressed(KeyCode::Escape);
        keys.clear_just_pressed(KeyCode::Tab);
        if cancel && b.orders.len() > 0 && !b.typing {
            b.orders.cancel();
            b.paused = false;
            b.cursor = 0;
            b.message = "Craft queue canceled".into();
            return;
        }
        if act == Some(Act::Close) { y.inventory = false; }
        if b.orders.len() == 0 { b.production = None; }
        b.open = false;
        b.typing = false;
        return;
    }
    if b.open && b.orders.len() > 0 {
        let at = y.f[0].p;
        match act {
            Some(Act::QueuePrev) => b.select_order(-1),
            Some(Act::QueueNext) => b.select_order(1),
            Some(Act::Remove) => b.remove_selected(at),
            Some(Act::First) => b.prioritize(at),
            Some(Act::Handoff) => b.handoff = !b.handoff,
            Some(Act::Hold) => b.toggle_selected(at),
            Some(Act::HoldAll) => {
                b.paused = !b.paused;
                b.message.clear();
                if !b.paused {
                    b.reset_walk(at);
                    if let Some(task) = b.orders.current_mut() { task.hp = y.f[0].hp; }
                }
            }
            _ => {}
        }
        if matches!(act,Some(Act::First | Act::Remove | Act::Hold)) { changed = true; }
    }
    if !b.open && (s.bulk.is_some() || y.drag.is_some() || s.action.is_some() || e.delivery.is_some() || y.health_tab && y.inventory) { return; }
    let dt = time.delta_secs().min(0.1) * f32::from(t.map.colony.speed.min(5));
    if b.fetching(y, &mut t, index, dt) {
        if dt > 0. {
            if let Some(player) = e.player.as_mut()
                && let Some(p) = t.map.objects[index].person.as_ref()
            {
                player.follow_crafter(&t.map, p);
            }
            e.dirty = true;
        }
        return;
    }
    let p = y.f[0].p;
    let clear = |m: &Map, at| {
        s.scene
            .as_ref()
            .is_some_and(|(_, v)| v.loot_path(m, p, at, e.player.as_ref()))
    };
    if b.production.is_some_and(|(i, key, pos)| {
        !s.controlled || !t.map.objects.get(i).is_some_and(|o|
            o.kind == key && o.pos() == pos && production_in_reach(&t.map, o, p, clear))
    }) {
        *b = Book::default();
        y.inventory = false;
        t.notice = "Station out of reach".into();
        return;
    }
    if b.advance(y, &mut t.map, index, dt, clear, |m, at| {
        e.player
            .as_ref()
            .is_some_and(|player| player.can_place_from(m, p, at))
    }) {
        if let Some(person) = t.map.objects[index].person.as_mut() {
            person.equipment = Equipment::capture(&y.f[0], y.selected);
        }
        t.revision += 1;
        e.dirty = true;
        y.nearby.clear();
        return;
    }
    if !b.open { return; }
    let stations = reachable_stations(&t.map, p, clear);
    let drying = rack_progress(b, &t.map);
    let opts = sources(y);
    if !opts.contains(&b.source) {
        b.source = super::Filter::All;
        b.message = "Nearby source unavailable".into();
        return;
    }
    if !click && !b.typing {
        keyboard.clear();
        return;
    }
    let stock = b.available_stock(y, &t, b.source);
    let stock = b.free_stock(stock);
    let list = visible(b, y, &stock, stations, s.controlled);
    if click {
        b.typing = act == Some(Act::Search);
        b.message.clear();
    }
    if b.typing {
        for ev in keyboard.read().filter(|v| v.state.is_pressed()) {
            if ev.key_code == KeyCode::Backspace {
                b.query.pop();
            } else if ev.key_code == KeyCode::Enter {
                b.typing = false;
            } else if let Some(txt) = &ev.text {
                for c in txt
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == ' ')
                {
                    if b.query.len() < 20 {
                        b.query.push(c);
                    }
                }
            }
            b.page = 0;
        }
    } else {
        keyboard.clear();
    }
    use Act::*;
    match act {
        Some(Source) => {
            b.source =
                opts[(opts.iter().position(|x| *x == b.source).unwrap_or(0) + 1) % opts.len()];
            if opts.len() == 1 {
                b.message = "No eligible loot in reach".into();
            }
        }
        Some(Sort) => {
            b.sort = (b.sort + 1) % 3;
            b.page = 0;
        }
        Some(Favorite) if !list.is_empty() => {
            if let Some(k) = b.pinned.iter().position(|&id| id == b.selected) {
                b.pinned.remove(k);
            } else {
                b.pinned.push(b.selected);
            }
        }
        Some(Section(group)) => {
            b.category = group;
            b.page = 0;
        }
        Some(Filter) => {
            b.filter = (b.filter + 1) % 3;
            b.page = 0;
        }
        Some(Clear) => {
            b.query.clear();
            b.page = 0;
        }
        Some(Prev) => b.page = b.page.saturating_sub(1),
        Some(Next) => b.page = (b.page + 1).min(list.len().saturating_sub(1) / ROWS),
        Some(Row(k)) => {
            if let Some(&(id, _)) = list.get(b.page * ROWS + k) {
                b.selected = id;
                b.qty = 1;
            }
        }
        Some(More) => {
            b.qty = b
                .qty
                .saturating_add(1)
                .min(stock.limit(&b.recipes()[b.selected]).max(1))
        }
        Some(Less) => b.qty = b.qty.saturating_sub(1).max(1),
        Some(Make | Max | Urgent) if drying.is_some() => {}
        Some(Make | Max | Urgent) if !list.is_empty() => {
            let r = &b.recipes()[b.selected];
            if act == Some(Max) {
                let mut lo = 0u16;
                let mut hi = stock.limit(r);
                while lo < hi {
                    let mid = lo + (hi - lo).div_ceil(2);
                    if availability(y, &stock, r, stations, s.controlled, mid).is_ok()
                    {
                        lo = mid
                    } else {
                        hi = mid - 1
                    }
                }
                b.qty = lo.max(1);
            }
            let r = &b.recipes()[b.selected];
            if let Err(why) = availability(y, &stock, r, stations, s.controlled, b.qty) {
                b.message = why.into();
            } else if b.includes(r) {
                b.enqueue_ready(y, &t.map, act == Some(Urgent));
            }
        }
        _ => {}
    }
    })();
    if changed || b.orders.len() != previous || was_paused != b.paused || was_handoff != b.handoff
        || b.orders.len() > 0 && !b.paused && t.map.colony.speed > 0
    {
        if let Some(person) = t.map.objects.get_mut(index).and_then(|o| o.person.as_mut()) {
            person.saved_book = b.snapshot();
            e.dirty = true;
        }
    }
}

fn rack_progress(b: &Book, m: &Map) -> Option<u32> {
    let (i, "Tanning Rack", at) = b.production? else { return None };
    let rack = m.objects.get(i)?;
    (rack.pos() == at && rack.tan_remaining > 0.).then(|| {
        (100. * (1. - rack.tan_remaining / kitchen::TAN_SECONDS)).floor() as u32
    })
}

pub(crate) fn draw(
    mut s: ResMut<Session>,
    t: Res<Town>,
    e: Res<Edit>,
    atlas: Res<town_icons::Icons>,
    mut buttons: Query<(
        &Act,
        &Interaction,
        &mut Node,
        &mut BackgroundColor,
        Option<&mut BorderColor>,
    )>,
    mut labels: Query<(&Line, &mut Text, &mut TextColor)>,
    mut images: Query<(&Icon, &mut ImageNode)>,
) {
    let s = &mut *s;
    let b = &mut s.book;
    let y = &s.yard;
    let show = t.active && s.active && y.inventory && !y.health_tab && y.f[0].hp > 0;
    let display = |v| if v { Display::Flex } else { Display::None };
    for (a, _, mut n, _, _) in &mut buttons {
        if *a == Act::Open {
            n.display = display(show && !b.open);
        }
        if *a == Act::Panel {
            n.display = display(show && b.open);
        }
    }
    if !show || !b.open {
        return;
    }
    let p = y.f[0].p;
    let stations = reachable_stations(&t.map, p, |m, at| {
        s.scene
            .as_ref()
            .is_some_and(|(_, v)| v.loot_path(m, p, at, e.player.as_ref()))
    });
    let stock = b.available_stock(y, &t, b.source);
    let stock = b.free_stock(stock);
    let list = visible(b, y, &stock, stations, s.controlled);
    b.page = b.page.min(list.len().saturating_sub(1) / ROWS);
    let row = |k: usize| list.get(b.page * ROWS + k).copied();
    if let Some((i, _)) = row(0)
        && !(0..ROWS).any(|k| row(k).is_some_and(|x| x.0 == b.selected))
    {
        b.selected = i;
        b.qty = 1;
    }
    let r = &b.recipes()[b.selected];
    let drying = rack_progress(b, &t.map);
    let enabled = if drying.is_some() { Err("Rack busy") }
        else { availability(y, &stock, r, stations, s.controlled, b.qty) };
    let empty = list.is_empty();
    for (a, i, mut node, mut bg, border) in &mut buttons {
        if matches!(a, Act::Panel | Act::Open) {
            continue;
        }
        if matches!(a, Act::QueuePrev | Act::QueueNext | Act::Hold | Act::HoldAll | Act::Remove | Act::First | Act::Handoff) {
            node.display = display(b.orders.len() > 0 && (*a != Act::Handoff || b.production.is_none()));
        }
        if let Act::Section(group) = *a {
            let visible = |g| g < 2 || b.recipes().iter().any(|r| b.includes(r) && r.section() == g);
            node.display = display(visible(group));
            let slot = (0..group).filter(|&g| visible(g)).count();
            node.top = Val::Px(119. + slot as f32 * 39.5);
        }
        if matches!(a, Act::Make | Act::Urgent | Act::Max | Act::Less | Act::More) {
            node.display = display(!empty && (*a != Act::Urgent || b.orders.len() > 0));
        }
        if let Act::Row(k) = *a {
            node.display = display(row(k).is_some());
        }
        let selected = matches!(*a,Act::Row(k) if row(k).is_some_and(|v|v.0==b.selected))
            || *a == Act::Search && b.typing
            || matches!(*a,Act::Section(k) if k==b.category)
            || *a == Act::Filter && b.filter != 0
            || *a == Act::Favorite && b.pinned.contains(&b.selected);
        if *a == Act::Favorite {
            node.display = display(!empty);
        }
        let action = matches!(a, Act::Make | Act::Urgent | Act::Max);
        let disabled = action && (empty || enabled.is_err());
        let hover = *i != Interaction::None;
        bg.0 = if disabled {
            INK
        } else if hover && *a == Act::Make {
            Color::srgb(0.97, 0.82, 0.51)
        } else if hover {
            Color::srgb(0.38, 0.29, 0.19)
        } else if selected {
            Color::srgb(0.30, 0.24, 0.17)
        } else if *a == Act::Make {
            GOLD
        } else {
            PANEL
        };
        if let Some(mut edge) = border {
            edge.0 = if selected || hover || action || *a == Act::Back {
                GOLD
            } else {
                EDGE
            };
        }
    }
    for (line, mut text, mut color) in &mut labels {
        color.0 = PAPER;
        let val = match *line {
            Line::Button(a) => match a {
                Act::Source if b.production.is_none() && b.source == super::Filter::All => "Pack + storage  >".into(),
                Act::Source => format!("Nearby    {}  >", source_name(b.source, &t.map)),
                Act::Back => if s.controlled { "Back" } else { "Done" }.into(),
                Act::Clear => "×".into(),
                Act::Search => {
                    if b.typing {
                        format!("{}|", b.query)
                    } else if b.query.is_empty() {
                        "Search items or materials".into()
                    } else {
                        b.query.clone()
                    }
                }
                Act::Sort => ["Name  (A-Z)", "Name  (Z-A)", "Ready first"][b.sort as usize].into(),
                Act::Favorite => if b.pinned.contains(&b.selected) {
                    "Saved"
                } else {
                    "+ Favorite"
                }
                .into(),
                Act::Close => "X".into(),
                Act::QueuePrev => "<".into(),
                Act::QueueNext => ">".into(),
                Act::Hold => if b.selected_held() { "Resume" } else { "Pause" }.into(),
                Act::HoldAll => if b.paused { "Run queue" } else { "Pause queue" }.into(),
                Act::Urgent => "Urgent".into(),
                Act::First => "Do first".into(),
                Act::Remove => "Cancel".into(),
                Act::Handoff => if b.handoff { "On exit: continue in settlement" } else { "On exit: keep for direct control" }.into(),
                Act::Filter => format!(
                    "{}  >",
                    ["Show all", "Craftable only", "Missing only"][b.filter]
                ),
                Act::Prev => "< Previous".into(),
                Act::Next => "Next >".into(),
                Act::More => "+".into(),
                Act::Less => "−".into(),
                Act::Make => {
                    if enabled.is_ok() {
                        color.0 = INK;
                    }
                    if b.orders.len() > 0 { "Queue" } else { "Craft" }.into()
                }
                Act::Max => "Max".into(),
                _ => String::new(),
            },
            Line::Heading => if b.production.is_some() { "Production" } else { "Hand crafting" }.into(),
            Line::Owner if b.production.is_some() => crate::town_ui::card_name(b.production.unwrap().1).into(),
            Line::Owner => s.name.clone(),
            Line::Page => {
                if empty {
                    "No matching recipes".into()
                } else {
                    format!(
                        "{} ({})       Page {} / {}",
                        GROUPS[b.category],
                        list.len(),
                        b.page + 1,
                        list.len().div_ceil(ROWS)
                    )
                }
            }
            Line::Name(k) => row(k).map(|(id, ready)| {
                if !ready { color.0 = QUIET; }
                b.recipes()[id].title()
            }).unwrap_or_default(),
            Line::Cost(k) => {
                color.0 = QUIET;
                row(k).map(|v| b.recipes()[v.0].cost()).unwrap_or_default()
            }
            Line::Status(k) => {
                if let Some((id, ok)) = row(k) {
                    color.0 = if ok { READY } else { NO };
                    if ok {
                        "Ready"
                    } else if stock.limit(&b.recipes()[id]) == 0 {
                        "Missing"
                    } else if !stations.has(b.recipes()[id].station) {
                        "Need station"
                    } else {
                        "Blocked"
                    }
                    .into()
                } else {
                    String::new()
                }
            }
            Line::Message if b.orders.len() > 0 && t.map.colony.speed == 0 => {
                "Paused   •   Esc cancels all".into()
            }
            Line::Message if empty => b.status(),
            _ if empty => String::new(),
            Line::Title => {
                color.0 = GOLD;
                r.title()
            }
            Line::Description => match r.out {
                Item(MEAT, n) if r.station == Station::Butcher => {
                    let mut text = format!("Up to {n} meat");
                    for &(id, qty) in crate::town_harvest::butcher_yield(r.inputs[0].0, 0).2 {
                        text.push_str(&format!(" + {qty} {}", items::NAMES[id]));
                    }
                    text
                }
                Item(STICK, _) if r.station == Station::Saw => "Split a spare plank into kindling and crafting sticks.".into(),
                Item(CUP, _) if r.station == Station::Well => "Fill a cup at this well for three drinks.".into(),
                Item(i, _) => items::CATALOG[i].inspect.into(),
                Prop(_) => String::new(),
            },
            Line::Weight => {
                color.0 = GOLD;
                match r.out {
                    Item(MEAT, n) if r.station == Station::Butcher => {
                        let extra: f32 = crate::town_harvest::butcher_yield(r.inputs[0].0, 0).2
                            .iter().map(|&(i, qty)| carry::mass(i, qty)).sum();
                        format!("Up to {:.2} kg", carry::mass(MEAT, n) + extra)
                    }
                    Item(i, n) => format!("Weight   {:.2} kg", carry::mass(i, n) + carry::mass(STICK, r.offcuts())),
                    _ => CATEGORIES[r.category].into(),
                }
            }
            Line::Station => {
                color.0 = if !stations.has(r.station) { NO } else { PAPER };
                format!(
                    "{}  /  {:.2} s",
                    r.station.label(),
                    r.seconds() * f32::from(b.qty)
                )
            }
            Line::Ingredient(i) | Line::Material(i) => {
                if let Some(&(item, n)) = r.inputs.get(i) {
                    let owned = stock.counts[item];
                    let need = u32::from(n) * u32::from(b.qty);
                    if matches!(line, Line::Ingredient(_)) {
                        items::NAMES[item].into()
                    } else {
                        color.0 = if owned >= need { READY } else { NO };
                        let held = b.reserved(item);
                        if held > 0 { format!("{owned} / {need}  (+{held})") } else { format!("{owned} / {need}") }
                    }
                } else {
                    String::new()
                }
            }
            Line::Info if b.orders.len() > 0 => {
                "Select with arrows. Urgent goes first.".into()
            }
            Line::Info => {
                color.0 = QUIET;
                if r.station == Station::Tan {
                    "One hide per rack. Collect leather here after drying."
                } else if matches!(r.out,Item(i,_) if matches!(carry::bag_slot(i),BACKPACK|WAIST)) {
                    "Collect the new bag from Nearby."
                } else if b.production.is_none() && b.source == super::Filter::All {
                    "Use pack, then fetch from storage."
                } else {
                    "Nearby first, then pack. Favorites stay put."
                }
                .into()
            }
            Line::Qty => b.qty.to_string(),
            Line::Message if drying.is_some() => {
                color.0 = GOLD;
                format!("Drying hide  {}%   ·   Free to leave", drying.unwrap())
            }
            Line::Message if b.orders.len() > 0 => {
                color.0 = GOLD;
                b.status()
            }
            Line::Message => {
                color.0 = if b.message.is_empty() && enabled.is_err() {
                    NO
                } else {
                    GOLD
                };
                if b.message.is_empty() {
                    enabled.err().unwrap_or("Ready to craft").into()
                } else {
                    b.message.clone()
                }
            }
        };
        if text.0 != val {
            text.0 = val;
        }
    }
    for (Icon(k), mut img) in &mut images {
        let id = if *k == ROWS {
            (!empty).then_some(b.selected)
        } else {
            row(*k).map(|v| v.0)
        };
        let tile = id.and_then(|id| match b.recipes()[id].out {
            Item(i, _) => atlas.item(i),
            Prop(name) => atlas.build(name),
        });
        let tile = if *k > ROWS + MATERIAL_ROWS {
            let group = *k - ROWS - 1 - MATERIAL_ROWS;
            atlas.item(
                [
                    PLANK, RING, 0, SWORD, BACKPACK, 7, RATION, LOG, BANDAGE, STICK, PLANK,
                ][group],
            )
        } else if *k > ROWS {
            r.inputs
                .get(*k - ROWS - 1)
                .filter(|_| !empty)
                .and_then(|&(item, _)| atlas.item(item))
        } else {
            tile
        };
        if let Some((handle, rect)) = tile {
            img.image = handle;
            img.rect = Some(rect);
            img.color = if *k < ROWS && row(*k).is_some_and(|(_, ready)| !ready) {
                Color::srgba(0.65, 0.65, 0.65, 0.65)
            } else { Color::WHITE };
        } else {
            img.color = Color::NONE;
        }
    }
}

#[test]
fn book_shows_costs_and_refreshes_after_a_bag_changes() {
    let mut app = App::new();
    app.init_resource::<Town>()
        .init_resource::<Edit>()
        .init_resource::<Session>()
        .init_resource::<town_icons::Icons>()
        .add_systems(Startup, |mut c: Commands| {
            c.spawn(Node::default()).with_children(setup);
        })
        .add_systems(Update, draw);
    app.world_mut().resource_mut::<Town>().active = true;
    {
        let mut s = app.world_mut().resource_mut::<Session>();
        s.active = true;
        s.yard.inventory = true;
        s.book.open = true;
        s.book.qty = 1;
        s.book.query = "bandages".into();
        s.yard.f[0].pack = carry::starter();
    }
    for (expected, amount) in [("Missing", "0 / 1"), ("Ready", "1 / 1")] {
        app.update();
        let w = app.world_mut();
        assert!(
            w.query::<(&Line, &Text)>()
                .iter(w)
                .any(|(l, t)| matches!(l, Line::Status(0)) && t.0 == expected)
        );
        assert!(
            w.query::<(&Line, &Text)>()
                .iter(w)
                .any(|(l, t)| matches!(l, Line::Material(0)) && t.0.contains(amount))
        );
        w.resource_mut::<Session>().yard.f[0]
            .put_in(
                0,
                Loot {
                    fish: None,
                    item: CLOTH,
                    qty: 1,
                    origin: 0,
                    wear: 0,
                    pack: None,
                },
            )
            .unwrap();
    }
}
