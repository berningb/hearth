mod creature;
mod gear;
use crate::{editor::targets::Target, settlement::animals::{self, Order::{self, Slaughter, Tame}}};
use super::*;
use crate::town_colony::{LABELS, values};
use std::collections::{HashMap, VecDeque};

const TABS: [&str; 6] = ["Log", "Gear", "Social", "Bio", "Needs", "Health"];
const MOSS: Color = Color::srgb_u8(147, 196, 128);
const SKY: Color = Color::srgb_u8(123, 186, 200);
const CORAL: Color = Color::srgb_u8(236, 122, 93);
const SHADE: Color = Color::srgb_u8(38, 48, 42);
const WIDTH: f32 = 486.;
#[derive(Resource, Default)]
pub(crate) struct State {
    selected: Option<usize>,
    creature: Option<(crate::editor::targets::Target, String)>,
    recent: VecDeque<(u32, &'static str)>,
    gesture: Option<gear::input::Gesture>,
    tack: gear::horse::PanelState,
    tab: Option<usize>,
    page: usize,
    joint: Option<usize>,
    map: (u8, String),
    history: HashMap<usize, VecDeque<(u32, &'static str)>>,
}
impl State {
    pub(crate) fn health_for(&self, selected: Option<usize>) -> bool {
        selected.is_some() && self.selected == selected && self.tab == Some(5)
    }

    fn select(&mut self, pawn: Option<usize>) {
        if self.selected != pawn {
            self.selected = pawn;
            self.page = 0;
            self.joint = None;
            self.tab = pawn.map(|_| 0);
        }
    }
}

#[test]
fn selection_opens_log_without_overriding_manual_tabs_or_collapse() {
    let mut state = State::default();
    state.select(Some(2));
    assert_eq!(state.tab, Some(0));
    state.tab = Some(1);
    state.select(Some(2));
    assert_eq!(state.tab, Some(1));
    state.select(Some(4));
    assert_eq!(state.tab, Some(0));
    state.tab = None;
    state.select(Some(4));
    assert_eq!(state.tab, None);
    state.select(None);
    state.select(Some(4));
    assert_eq!(state.tab, Some(0));
}

#[derive(Component, Clone, Copy)]
enum Part {
    Base,
    Detail,
    Gear(gear::Part),
    Name,
    Heading,
    Aside,
    Portrait,
    Diagnosis,
    Row(usize),
    Key(usize),
    Value(usize),
    Track(usize),
    Fill(usize),
    Glyph(usize),
    CommandText,
    CommandIcon(bool),
}
#[derive(Component)]
enum Action {
    Tab(usize),
    Command,
    Control,
    TameAnimal,
    GearPage(bool),
    Anatomy(bool),
}
#[derive(Resource)]
struct Art {
    hunt: Handle<Image>,
    tame: Handle<Image>,
    slaughter: Handle<Image>,
    atlas: Handle<Image>,
    needs: Vec<Handle<Image>>,
}
#[derive(Component)]
struct OrderIcon;

impl Art {
    // Queued actions always use the same symbol on the button and above the animal.
    fn animal_icon(&self, order: Order) -> (&Handle<Image>, Color) {
        match order {
            Order::Hunt => (&self.hunt, Color::srgb_u8(255, 181, 91)),
            Tame => (&self.tame, Color::srgb_u8(98, 207, 179)),
            Slaughter => (&self.slaughter, CORAL),
        }
    }
}

fn order_icons(
    mut commands: Commands,
    town: Res<Town>,
    art: Res<Art>,
    root: Single<&Visibility, With<Root>>,
    win: Single<&Window>,
    camera: Single<
        (&Camera, &GlobalTransform),
        (With<Camera3d>, Without<crate::viewer::PortraitCamera>, Without<crate::town_icons::Studio>),
    >,
    creatures: Query<(&crate::town_land::CreatureRoot, &GlobalTransform, &InheritedVisibility)>,
    actors: Query<(&crate::town_fauna_art::PickRoot, &GlobalTransform, &InheritedVisibility)>,
    mut pool: Query<(&mut Node, &mut ImageNode, &mut BorderColor), With<OrderIcon>>,
) {
    use crate::town_fauna::Kind::{Horse, Deer};
    let mut slots = pool.iter_mut();
    if **root == Visibility::Visible && town.dock != Dock::Build && town.map.view_floor.is_none() {
        let (cam, view) = *camera;
        let scale = crate::town_ui::scale(&win);
        let screen = Rect::from_corners(Vec2::ZERO, win.size());
        let mut draw = |order, anchor| {
            let (icon, color) = art.animal_icon(order);
            let Ok(point) = cam.world_to_viewport(view, anchor) else { return };
            if !screen.contains(point) { return; }
            let origin = point / scale;
            let node = Node {
                position_type: PositionType::Absolute,
                left: Val::Px(origin.x - 14.),
                top: Val::Px(origin.y - 34.),
                width: Val::Px(28.),
                height: Val::Px(28.),
                border: UiRect::all(Val::Px(1.)),
                ..default()
            };
            if let Some((mut slot, mut image, mut border)) = slots.next() {
                *slot = node;
                image.image = icon.clone();
                *border = BorderColor(color);
            } else {
                commands.spawn((
                    OrderIcon, node, ImageNode::new(icon.clone()), BackgroundColor(SHADE),
                    BorderColor(color), BorderRadius::all(Val::Px(14.)),
                    FocusPolicy::Pass, GlobalZIndex(2),
                ));
            }
        };
        for (id, pose, visible) in &actors {
            let Some(a) = town.map.colony.fauna.animals.get(id.0) else { continue };
            let Some(mark) = a.order else { continue };
            if !visible.get() || a.wounds >= crate::town_fauna::life::hp(a) {
                continue;
            }
            let height = if matches!(a.kind, Horse | Deer) { 2.15 } else { 0.85 };
            draw(mark.order, pose.transform_point(Vec3::Y * height));
        }
        for (root, pose, visible) in &creatures {
            if visible.get() && let Some(o) = root.object(&town.map)
                && let Some(mark) = o.animal_order {
                draw(mark.order, pose.translation() + Vec3::Y * root.1 * crate::town_fauna::creatures::scale(o));
            }
        }
    }
    for (mut node, ..) in slots {
        node.display = Display::None;
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<State>()
        .add_systems(Update, order_icons.after(click))
        .add_systems(
            PreUpdate,
            gear::input::cancel
                .after(bevy::ui::UiSystem::Focus)
                .before(crate::menu::input),
        )
        .add_systems(
            Update,
            (click, gear::input::manage, sync, gear::input::draw)
                .chain()
                .after(super::click)
                .before(crate::town_pack::prepare),
        );
}
fn action(p: &mut ChildSpawnerCommands, node: Node, act: Action, title: &str) {
    let tame = matches!(act, Action::TameAnimal);
    let command = matches!(act, Action::Command);
    let control = matches!(act, Action::Control);
    p.spawn((
        Panel,
        act,
        Interaction::None,
        Node {
            border: UiRect::top(Val::Px(2.)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(4.),
            ..node
        },
        BorderColor(Color::NONE),
        BackgroundColor(Color::NONE),
        FocusPolicy::Block,
    ))
    .with_children(|b| {
        if control {
            b.spawn((
                Node {
                    width: Val::Px(16.),
                    height: Val::Px(11.),
                    border: UiRect::all(Val::Px(2.)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BorderColor(Color::srgb_u8(249, 226, 174)),
                BorderRadius::all(Val::Percent(100.)),
                FocusPolicy::Pass,
            ))
            .with_child((
                Node {
                    width: Val::Px(4.),
                    height: Val::Px(4.),
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(249, 226, 174)),
                BorderRadius::all(Val::Percent(100.)),
                FocusPolicy::Pass,
            ));
        }
        if command || tame {
            b.spawn((
                Part::CommandIcon(tame),
                ImageNode::default(),
                Node {
                    width: Val::Px(29.),
                    height: Val::Px(29.),
                    ..default()
                },
                FocusPolicy::Pass,
            ));
        }
        let mut label = b.spawn(words(title, 14., INK));
        if command {
            label.insert(Part::CommandText);
        }
    });
}
fn stripe(p: &mut ChildSpawnerCommands, node: Node, color: Color) {
    p.spawn((node, BackgroundColor(color), FocusPolicy::Pass));
}
pub(super) fn setup(
    root: &mut ChildSpawnerCommands,
    imgs: &mut Assets<Image>,
    atlas: Handle<Image>,
) {
    root.commands().insert_resource(Art {
        hunt: icons::icon(imgs, "Hunt"),
        tame: icons::icon(imgs, "Tame"),
        slaughter: icons::icon(imgs, "Slaughter"),
        atlas,
        needs: (0..11)
            .map(|k| imgs.add(crate::town_colony::moodles::symbol(k)))
            .collect(),
    });
    root.spawn((Part::Base, panel(bottom(0., 44., WIDTH + 211., 54.))))
        .with_children(|p| {
            p.spawn((Part::Name, rect(13., 14., 93., 28.), words("", 19., GOLD)));
            stripe(p, rect(101., 10., 1., 32.), RULE);
            for (i, title) in TABS.iter().enumerate() {
                action(
                    p,
                    rect(106. + 62. * i as f32, 0., 62., 51.),
                    Action::Tab(i),
                    title,
                );
            }
            stripe(p, rect(WIDTH, 7., 1., 38.), RULE);
            action(p, rect(WIDTH + 2., 0., 102., 51.), Action::Command, "Draft");
            action(p, rect(WIDTH + 2., 0., 102., 51.), Action::Control, "Control");
            action(p, rect(WIDTH + 106., 0., 102., 51.), Action::TameAnimal, "Tame");
        });
    gear::setup(root);
    root.spawn((Part::Detail, panel(bottom(0., 98., WIDTH, 250.))))
        .with_children(|p| {
            stripe(p, rect(0., 0., WIDTH - 2., 3.), GOLD);
            p.spawn((
                Part::Heading,
                rect(17., 13., 245., 28.),
                words("", 19., INK),
            ));
            p.spawn((
                Part::Aside,
                rect(234., 16., 232., 23.),
                words("", 14., GOLD),
                TextLayout::new_with_justify(JustifyText::Right),
            ));
            action(
                p,
                rect(352., 8., 118., 30.),
                Action::Anatomy(true),
                "Body parts",
            );
            action(
                p,
                rect(352., 8., 118., 30.),
                Action::Anatomy(false),
                "Overview",
            );
            p.spawn((
                Part::Diagnosis,
                rect(16., 0., 455., 23.),
                words("", 14., GOLD),
            ));
            p.spawn((
                Part::Portrait,
                Interaction::None,
                bevy::ui::RelativeCursorPosition::default(),
                ImageNode::default(),
                rect(9., 46., 128., 142.),
                FocusPolicy::Pass,
            ));
            for i in 0..14 {
                p.spawn((
                    Part::Row(i),
                    Interaction::None,
                    rect(0., 0., 0., 0.),
                    BackgroundColor(if i % 2 == 0 { SHADE } else { Color::NONE }),
                    FocusPolicy::Pass,
                ))
                .with_children(|row| {
                    row.spawn((
                        Part::Glyph(i),
                        ImageNode::default(),
                        rect(2., 1., 28., 28.),
                        FocusPolicy::Pass,
                    ));
                    row.spawn((Part::Key(i), words("", 14., INK), rect(0., 0., 240., 21.)));
                    row.spawn((
                        Part::Track(i),
                        BackgroundColor(Color::srgb_u8(12, 20, 17)),
                        rect(0., 0., 205., 8.),
                        BorderRadius::all(Val::Px(3.)),
                        FocusPolicy::Pass,
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            Part::Fill(i),
                            rect(0., 0., 0., 8.),
                            BackgroundColor(MOSS),
                            BorderRadius::all(Val::Px(3.)),
                            FocusPolicy::Pass,
                        ));
                    });
                    row.spawn((
                        Part::Value(i),
                        words("", 14., MUTED),
                        rect(0., 0., 240., 21.),
                        TextLayout::new_with_justify(JustifyText::Right),
                    ));
                });
            }
        });
}
fn animal_action(m: &crate::town::Map, target: Option<Target>, tame: bool) -> Option<(Target, Order, bool)> {
    let target = target?;
    match target {
        Target::Object(i) if !tame => {
            let o = m.objects.get(i)?;
            animals::prey(o).then_some((target, Order::Hunt, o.animal_order.is_some()))
        }
        Target::Animal(i) => {
            let a = m.colony.fauna.animals.get(i)?;
            if a.wounds >= crate::town_fauna::life::hp(a) {
                return None;
            }
            if let Some(mark) = a.order {
                return (!tame).then_some((target, mark.order, true));
            }
            if crate::town_fauna::ridden(m) == Some(i) {
                return None;
            }
            let order = if tame { Tame } else if animals::herd_eligible(a, Slaughter) {
                Slaughter
            } else {
                Order::Hunt
            };
            animals::herd_eligible(a, order).then_some((target, order, false))
        }
        _ => None,
    }
}

fn click(
    mut state: ResMut<State>,
    q: Query<(&Action, &Interaction)>,
    targets: Query<(
        &Part,
        &Interaction,
        Option<&bevy::ui::RelativeCursorPosition>,
    )>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut t: ResMut<Town>,
    mut edit: ResMut<Edit>,
) {
    if !t.active || t.dock != Dock::Closed || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    if t.selected.is_none() && edit.single_world().is_none() {
        return;
    }
    if !edit.watch && state.tab == Some(1) && t.selected.is_none()
        && let Some(Target::Animal(h)) = edit.single_world()
        && let Some((Part::Row(row), _, _)) = targets.iter().find(|(p, i, _)| matches!(p, Part::Row(_)) && **i == Interaction::Pressed)
    {
        if state.tack.click(&mut t.map, h, *row, keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight)) {
            edit.dirty = true;
        }
        return;
    }
    if state.tab == Some(5) {
        for (part, interaction, pos) in &targets {
            if *interaction != Interaction::Pressed {
                continue;
            }
            match part {
                Part::Portrait => state.joint = pos.and_then(|p| p.normalized).map(portrait_joint),
                Part::Row(i) if state.joint.is_some() => state.joint = Some(*i),
                _ => {}
            }
        }
    }
    for (a, i) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        if edit.watch && matches!(*a, Action::Command | Action::Control | Action::TameAnimal) {
            continue;
        }
        match *a {
            Action::Tab(n) => {
                state.page = 0;
                state.joint = None;
                state.tab = if state.tab == Some(n) { None } else { Some(n) };
            }
            Action::Control => {
                if !edit.watch
                    && edit.player.is_none()
                    && !t.editor_only
                    && t.selected.is_some_and(|idx| {
                        t.map.objects.get(idx).is_some_and(|o| o.kind == "Villager" && !o.dead() && o.resident())
                    })
                {
                    t.command = Some("Control".into());
                }
            }
            Action::Command | Action::TameAnimal => {
                let tame = matches!(a, Action::TameAnimal);
                let target = t.selected.map(Target::Object).or_else(|| edit.single_world());
                if let Some((target, order, cancel)) = animal_action(&t.map, target, tame) {
                    let mark = (!cancel).then(|| {
                        let herd = &mut t.map.colony.fauna;
                        herd.next_order += 1;
                        animals::Mark { id: herd.next_order, order }
                    });
                    match target {
                        Target::Animal(i) => t.map.colony.fauna.animals[i].order = mark,
                        Target::Object(i) => t.map.objects[i].animal_order = mark,
                        _ => return,
                    }
                    edit.dirty = true;
                    return;
                }
                if tame { return; }
                let Some(idx) = t.selected else { return };
                if t.map
                    .objects
                    .get_mut(idx)
                    .is_some_and(crate::town_fauna::wildlife::toggle_dog)
                    || crate::town_colony::toggle_draft(&mut t.map, idx).is_some()
                {
                    edit.dirty = true;
                    t.notice.clear();
                }
            }
            Action::GearPage(next) => {
                state.page = if next {
                    state.page + 1
                } else {
                    state.page.saturating_sub(1)
                }
            }
            Action::Anatomy(open) => state.joint = open.then_some(0),
        }
    }
}
// The roster atlas faces the viewer. Left and right refer to the pawn.
fn portrait_joint(pos: Vec2) -> usize {
    let left = pos.x >= 0.5;
    let side = if left { 0 } else { 3 };
    if pos.y < 0.36 {
        return 1;
    }
    if (pos.x - 0.5).abs() > 0.137 && pos.y < 0.73 {
        return side
            + if pos.y < 0.49 {
                2
            } else if pos.y < 0.59 {
                3
            } else {
                4
            };
    }
    if pos.y < 0.63 {
        return 0;
    }
    side + if pos.y < 0.77 {
        8
    } else if pos.y < 0.89 {
        9
    } else {
        10
    }
}

#[test]
fn portrait_has_a_target_for_every_joint() {
    assert_eq!(portrait_joint(vec2(0.5, 0.2)), 1);
    assert_eq!(portrait_joint(vec2(0.5, 0.5)), 0);
    for (x, side) in [(0.7, 0), (0.3, 3)] {
        for (y, joint) in [
            (0.42, 2),
            (0.55, 3),
            (0.65, 4),
            (0.74, 8),
            (0.83, 9),
            (0.94, 10),
        ] {
            assert_eq!(portrait_joint(vec2(x, y)), joint + side);
        }
    }
}
#[derive(Clone)]
enum Icon {
    Item(usize),
    Need(usize),
    Face(usize),
}
#[derive(Clone)]
struct Line {
    key: String,
    value: String,
    icon: Option<Icon>,
    meter: Option<(f32, Color)>,
}
impl Line {
    fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
            icon: None,
            meter: None,
        }
    }
    fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    fn bar(mut self, v: f32, c: Color) -> Self {
        self.meter = Some((v.clamp(0., 100.), c));
        self
    }
}
fn portrait(slot: usize) -> Rect {
    let x = 192. * slot as f32;
    Rect::new(x + 24., 0., x + 168., 160.)
}
fn sync(
    t: Res<Town>,
    edit: Res<Edit>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut state: ResMut<State>,
    art: Res<Art>,
    icons: Res<crate::town_icons::Icons>,
    row_hover: Query<(&Part, &Interaction)>,
    mut parts: Query<(
        &Part,
        &mut Node,
        Option<&mut Text>,
        Option<&mut BackgroundColor>,
        Option<&mut ImageNode>,
        Option<&mut TextColor>,
    )>,
    mut buttons: Query<
        (
            &Action,
            &Interaction,
            &mut BorderColor,
            &mut BackgroundColor,
            &mut Node,
        ),
        Without<Part>,
    >,
) {
    if !t.active {
        state.select(None);
        state.creature = None;
        return;
    }
    let m = &t.map;
    if state.map.0 != m.slot || state.map.1 != m.name {
        state.map = (m.slot, m.name.clone());
        state.history.clear();
        state.creature = None;
        state.select(None);
    }
    let mut people = vec![];
    for (idx, o) in m.objects.iter().enumerate() {
        if let Some(p) = o.person.as_ref().filter(|p| !o.dead() && (o.resident() || p.bandit.is_some())) {
            if o.resident() { people.push((idx, p)); }
            let log = state.history.entry(idx).or_default();
            let activity = if p.bandit.is_some() {
                crate::town_colony::bandit_activity(m, o, p)
            } else {
                p.activity()
            };
            if log.front().map(|v| v.1) != Some(activity) {
                log.push_front((m.colony.minutes as u32, activity));
                log.truncate(9);
            }
        }
    }
    // Keep resident atlas slots stable even when raiders arrive first.
    if let Some(idx) = t.selected
        && let Some(o) = m.objects.get(idx)
        && let Some(p) = o.person.as_ref().filter(|p| p.bandit.is_some() && !o.dead())
    {
        people.push((idx, p));
    }
    let selected = people
        .iter()
        .enumerate()
        .find(|(_, (idx, _))| t.dock == Dock::Closed && t.selected == Some(*idx));
    let creature = (t.dock == Dock::Closed && selected.is_none())
        .then(|| creature::View::selected(&t, &edit))
        .flatten();
    state.select(selected.map(|(_, (idx, _))| *idx));
    let key = creature.as_ref().map(|v| (v.id, v.name.clone()));
    if state.creature != key {
        let continuing = matches!((&state.creature, &key),
            (Some((Target::Animal(_) | Target::Object(_), old)), Some((Target::Fallen, new))) if old == new);
        state.creature = key;
        state.tack = default();
        if !continuing {
            state.recent.clear();
        }
        state.joint = None;
        state.page = 0;
        state.tab = (creature.is_some() || selected.is_some()).then_some(0);
    }
    let (slot, name, draft, history) = if let Some((slot, &(idx, p))) = selected {
        (
            if p.bandit.is_some() { 12 } else { slot },
            p.name.as_str(),
            m.objects[idx].resident().then_some(p.drafted),
            &state.history[&idx],
        )
    } else if let Some(v) = &creature {
        if state.recent.front().map(|row| row.1) != Some(v.activity) {
            state
                .recent
                .push_front((v.died_at.unwrap_or(m.colony.minutes as u32), v.activity));
            state.recent.truncate(9);
        }
        if state.tab.is_some_and(|n| !v.tab(n)) {
            state.tab = Some(0);
        }
        (usize::MAX, v.name.as_str(), v.draft, &state.recent)
    } else {
        for (part, mut node, ..) in &mut parts {
            if matches!(
                part,
                Part::Base | Part::Detail | Part::Gear(gear::Part::Panel)
            ) {
                node.display = Display::None;
            }
        }
        return;
    };
    let tab = state.tab.unwrap_or(6);
    let mut lines = vec![];
    let mut aside = String::new();
    let mut diagnosis = String::new();
    let anatomy = selected.is_some() && tab == 5 && state.joint.is_some();
    let mut gear = None;
    let title = if tab == 0 {
        for (i, &(at, act)) in history.iter().enumerate() {
            let time = format!("{:02}:{:02}", at / 60, at % 60);
            let label = if creature.as_ref().is_some_and(|v| matches!(v.id, Target::Debris(_)) && v.died_at.is_none()) {
                "Unknown time".into()
            } else if i == 0 && creature.as_ref().is_none_or(|v| v.died_at.is_none()) {
                format!("Now  ·  {time}")
            } else {
                time
            };
            lines.push(Line::new(label, act));
        }
        "Recent activity"
    } else if let Some((_, &(idx, p))) = selected {
        let o = &m.objects[idx];
        gear = (tab == 1)
            .then(|| gear::View::new(o, m, windows.single().map_or(1280., Window::width)));
        let needs = values(p);
        match tab {
            1 => {
                state.page = state.page.min(gear.as_ref().unwrap().pages() - 1);
                ""
            }
            2 => {
                aside = format!("Social need   {:.0}%", needs[6]);
                let mut near = people
                    .iter()
                    .enumerate()
                    .filter(|(_, (i, _))| *i != idx)
                    .map(|(k, (_, other))| (p.position.distance(other.position), k, other))
                    .collect::<Vec<_>>();
                near.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (d, k, other) in near.into_iter().take(9) {
                    lines.push(
                        Line::new(
                            &other.name,
                            format!("{}      {:.0} tiles", other.activity(), d),
                        )
                        .icon(Icon::Face(k)),
                    );
                }
                if lines.is_empty() {
                    lines.push(Line::new("No other villagers", ""));
                }
                "Nearby villagers"
            }
            3 => {
                aside = if p.bandit.is_some() { "Bandit camp".into() } else { m.name.clone() };
                for ((name, icon), skill) in [
                    ("Logging", 0),
                    ("Farming", 17),
                    ("Hunting", 1),
                    ("Hauling", 13),
                    ("Fishing", crate::inventory::ROD),
                    ("Crafting", crate::inventory::PLANK),
                ]
                .into_iter()
                .zip(p.skills.into_iter().chain([p.fishing_skill, p.crafting]))
                {
                    lines.push(
                        Line::new(name, format!("{skill}/20"))
                            .icon(Icon::Item(icon))
                            .bar(skill as f32 * 5., GOLD),
                    );
                }
                "Work skills"
            }
            4 => {
                for (i, (&label, value)) in LABELS.iter().zip(needs).enumerate() {
                    let tint = if value < 25. {
                        CORAL
                    } else if value < 50. {
                        GOLD
                    } else {
                        [MOSS, SKY, GOLD, GOLD, MOSS, SKY, MOSS, SKY, GOLD][i]
                    };
                    lines.push(
                        Line::new(label, format!("{value:.0}%"))
                            .icon(Icon::Need(i))
                            .bar(value, tint),
                    );
                }
                "Daily needs"
            }
            5 if anatomy => {
                let j = state.joint.unwrap();
                let f = crate::town_health::fighter(o);
                for (i, &name) in crate::health::LABEL.iter().enumerate() {
                    let max = crate::health::MAX[i];
                    let hp = f.parts[i];
                    let tint = if hp < max { CORAL } else { MOSS };
                    lines.push(
                        Line::new(name, format!("{hp}/{max}"))
                            .bar(100. * hp as f32 / max as f32, tint),
                    );
                }
                let protection = if f.protected(j) {
                    "Armored"
                } else {
                    "Unarmored"
                };
                let detail = crate::town_health::inspect(o, Some(j)).unwrap_or_else(|| {
                    format!("{}  ·  {} HP", crate::health::LABEL[j], f.parts[j])
                });
                diagnosis = format!("{detail}   ·   {protection}");
                "Body parts"
            }
            5 => {
                aside = if crate::town_health::urgency(o) {
                    "Urgent care"
                } else if o.hp() < 100 {
                    "Injured"
                } else {
                    "Stable"
                }
                .into();
                for (name, value, icon, tint) in [
                    ("Health", o.hp() as f32, 9, MOSS),
                    (
                        "Blood",
                        o.injuries.as_ref().map_or(100., |v| v.blood),
                        10,
                        CORAL,
                    ),
                    (
                        "Mobility",
                        100. * crate::town_health::animal_speed(o),
                        4,
                        SKY,
                    ),
                    ("Stamina", needs[8], 8, GOLD),
                ] {
                    lines.push(
                        Line::new(name, format!("{value:.0}%"))
                            .icon(Icon::Need(icon))
                            .bar(value, tint),
                    );
                }
                if let Some(wound) = crate::town_health::inspect(o, None) {
                    diagnosis = wound;
                }
                "Condition"
            }
            _ => "",
        }
    } else if let Some(v) = &creature {
        match tab {
            1 => {
                if let Target::Animal(h) = v.id {
                    state.tack.draw(m, h, &mut lines, &mut aside, &mut diagnosis);
                }
                "Horse gear"
            }
            3 => {
                lines = v.bio.clone();
                "Biography"
            }
            4 => {
                for ((label, tint), value) in [("Food", MOSS), ("Water", SKY), ("Rest", GOLD)]
                    .into_iter()
                    .zip(v.needs.unwrap_or_default())
                {
                    lines.push(
                        Line::new(label, format!("{value:.0}%"))
                            .bar(value, if value < 25. { CORAL } else { tint }),
                    );
                }
                if v.died_at.is_some() { "Needs at death" } else { "Daily needs" }
            }
            5 => {
                lines = v.health.clone();
                diagnosis.clone_from(&v.diagnosis);
                "Condition"
            }
            _ => "",
        }
    } else {
        ""
    };
    let dead_name;
    let name = if creature.as_ref().is_some_and(|v| v.died_at.is_some() || matches!(v.id, Target::Debris(_))) {
        dead_name = format!("{name} · Dead");
        dead_name.as_str()
    } else {
        name
    };
    let target = creature.as_ref().map(|v| v.id);
    let animal = animal_action(m, target, false);
    let show_tame = animal_action(m, target, true).is_some();
    let command = draft.or(animal.map(|(_, _, marked)| marked));
    let show_control = selected.is_some_and(|(_, (idx, _))| m.objects[*idx].resident())
        && edit.player.is_none()
        && !edit.watch
        && !t.editor_only
;
    let command_width = if animal.is_some() && !show_tame { 116. } else { 102. };
    let actions_width = command_width
        + if show_tame { 104. } else { 0. }
        + if show_control { 104. } else { 0. };
    let tab_visible = |&n: &usize| n != 2 && creature.as_ref().is_none_or(|v| v.tab(n)); // Hide Social for now.
    let tab_count = (0..TABS.len()).filter(tab_visible).count();
    for (a, interaction, mut edge, mut bg, mut node) in &mut buttons {
        let active = match *a {
            Action::Tab(k) => {
                let visible = tab_visible(&k);
                node.display = if visible {
                    Display::Flex
                } else {
                    Display::None
                };
                let offset = (0..k).filter(tab_visible).count();
                let width = 372. / tab_count as f32;
                node.left = Val::Px(106. + width * offset as f32);
                node.width = Val::Px(width);
                k == tab
            }
            Action::Control => {
                node.display = if show_control { Display::Flex } else { Display::None };
                node.left = Val::Px(WIDTH + command_width + if show_tame { 104. } else { 0. } + 2.);
                false
            }
            Action::TameAnimal => {
                node.display = if show_tame { Display::Flex } else { Display::None };
                false
            }
            Action::Command => {
                node.width = Val::Px(command_width);
                node.display = if command.is_some() {
                    Display::Flex
                } else {
                    Display::None
                };
                command == Some(true)
            }
            Action::GearPage(next) => {
                node.display = Display::None;
                if let Some(view) = &gear {
                    if if next {
                        state.page + 1 < view.pages()
                    } else {
                        state.page > 0
                    } {
                        view.button(next, &mut node);
                        node.display = Display::Flex;
                    }
                }
                false
            }
            Action::Anatomy(open) => {
                node.display = if selected.is_some() && tab == 5 && open != anatomy {
                    Display::Flex
                } else {
                    Display::None
                };
                false
            }
        };
        if edit.watch && matches!(a, Action::Command | Action::Control | Action::TameAnimal) {
            edge.0 = Color::NONE;
            bg.0 = Color::srgb_u8(54, 55, 52);
            continue;
        }
        let hover = *interaction != Interaction::None;
        edge.0 = if active { GOLD } else { Color::NONE };
        bg.0 = if active && matches!(a, Action::Command) {
            Color::srgb_u8(137, 54, 38)
        } else if active {
            Color::srgb_u8(108, 82, 41)
        } else if hover {
            Color::srgb_u8(64, 76, 58)
        } else if matches!(a, Action::GearPage(_) | Action::Anatomy(_)) {
            SHADE
        } else {
            Color::NONE
        };
    }
    let large = matches!(tab, 1 | 3 | 5) && slot < 12;
    let left = if large { 140. } else { 12. };
    let width = WIDTH - left - 14.;
    let step = match tab {
        2 => 44.,
        5 if anatomy => 23.,
        3 | 5 => 37.,
        0 => 30.,
        _ => 32.,
    };
    let hover = (tab == 1 && creature.is_some()).then(|| {
        row_hover.iter().find_map(|(part, interaction)| match part {
            Part::Row(i) if *interaction != Interaction::None => Some(*i),
            _ => None,
        })
    }).flatten();
    let row_count = lines.len();
    let height = (row_count as f32 * step).max(if large { 148. } else { 0. });
    let show = |b| if b { Display::Flex } else { Display::None };
    for (part, mut node, text, bg, img, ink) in &mut parts {
        let val = match *part {
            Part::Base => {
                node.width = Val::Px(if command.is_some() { WIDTH + actions_width + 5. } else { WIDTH });
                node.display = Display::Flex;
                continue;
            }
            Part::Detail => {
                node.display = show(tab < 6 && gear.is_none());
                node.height = Val::Px(height + 59. + if diagnosis.is_empty() { 0. } else { 28. });
                continue;
            }
            Part::Gear(part) => {
                if let Some(view) = &gear {
                    view.render(
                        part, &mut node, text, img, ink, &art, &icons, name, slot, state.page,
                    );
                } else if matches!(part, gear::Part::Panel) {
                    node.display = Display::None;
                }
                continue;
            }
            Part::Name => name,
            Part::Heading => title,
            Part::Aside => {
                node.left = Val::Px(if tab == 5 { 100. } else { 234. });
                aside.as_str()
            }
            Part::Diagnosis => {
                node.top = Val::Px(height + 51.);
                diagnosis.as_str()
            }
            Part::CommandText => {
                if let Some((_, order, marked)) = animal {
                    if marked { "Cancel" } else if order == Order::Hunt { "Hunt" } else { "Slaughter" }
                } else if draft == Some(true) {
                    "Undraft"
                } else {
                    "Draft"
                }
            }
            Part::CommandIcon(tame) => {
                let mut image = img.unwrap();
                let order = if tame { Some(Tame) } else { animal.map(|(_, order, _)| order) };
                if let Some(order) = order {
                    image.image = art.animal_icon(order).0.clone();
                    image.rect = None;
                } else if let Some((handle, tile)) = icons.item(11) {
                    image.image = handle;
                    image.rect = Some(tile);
                }
                continue;
            }
            Part::Portrait => {
                node.display = show(large);
                let scale = if anatomy { 1.65 } else { 1. };
                node.width = Val::Px(128. * scale);
                node.height = Val::Px(142. * scale);
                node.left = Val::Px(73. - 64. * scale);
                node.top = Val::Px(45. + (height - 142. * scale) * 0.5);
                let mut image = img.unwrap();
                image.image = art.atlas.clone();
                image.rect = Some(portrait(slot));
                continue;
            }
            Part::Row(i) => {
                node.display = show(i < lines.len());
                bg.unwrap().0 = if hover == Some(i) {
                    Color::srgb_u8(64, 76, 58)
                } else if anatomy && state.joint == Some(i) {
                    Color::srgb_u8(108, 82, 41)
                } else if i % 2 == 0 {
                    SHADE
                } else {
                    Color::NONE
                };
                node.left = Val::Px(left);
                node.top = Val::Px(45. + step * i as f32);
                node.width = Val::Px(width);
                node.height = Val::Px(step);
                continue;
            }
            Part::Key(i) | Part::Value(i) | Part::Track(i) | Part::Fill(i) | Part::Glyph(i) => {
                let Some(row) = lines.get(i) else { continue };
                match *part {
                    Part::Key(_) => {
                        node.left = Val::Px(if tab == 2 {
                            50.
                        } else if row.icon.is_some() {
                            40.
                        } else {
                            12.
                        });
                        node.top = Val::Px(step * 0.5 - 9.);
                        ink.unwrap().0 = if tab == 0 { GOLD } else { INK };
                        row.key.as_str()
                    }
                    Part::Value(_) => {
                        node.left = Val::Px(width - 252.);
                        node.top = Val::Px(step * 0.5 - 9.);
                        ink.unwrap().0 = row
                            .meter
                            .map_or(if tab == 1 { GOLD } else if tab == 0 && i == 0 { MOSS } else { INK }, |v| v.1);
                        row.value.as_str()
                    }
                    Part::Glyph(_) => {
                        let graphic = match row.icon {
                            Some(Icon::Item(k)) => icons.item(k).map(|(h, r)| (h, Some(r))),
                            Some(Icon::Face(k)) if k < 12 => {
                                Some((art.atlas.clone(), Some(portrait(k))))
                            }
                            Some(Icon::Need(k)) => Some((art.needs[k].clone(), None)),
                            _ => None,
                        };
                        node.display = show(graphic.is_some());
                        if let Some((h, r)) = graphic {
                            let mut image = img.unwrap();
                            image.image = h;
                            image.rect = r;
                            let size = if tab == 2 { 40. } else { 28. };
                            node.width = Val::Px(size);
                            node.height = Val::Px(size);
                            node.top = Val::Px(
                                (step - size) * 0.5
                                    + if matches!(row.icon, Some(Icon::Need(_))) {
                                        3.
                                    } else {
                                        0.
                                    },
                            );
                            node.left = Val::Px(5.);
                        }
                        continue;
                    }
                    Part::Track(_) => {
                        node.display = show(row.meter.is_some());
                        node.left = Val::Px(124.);
                        node.width = Val::Px(width - if anatomy { 207. } else { 195. });
                        node.top = Val::Px(step * 0.5 - 4.);
                        continue;
                    }
                    Part::Fill(_) => {
                        if let Some((amount, tint)) = row.meter {
                            node.width = Val::Percent(amount);
                            bg.unwrap().0 = tint;
                        }
                        continue;
                    }
                    _ => unreachable!(),
                }
            }
        };
        let mut line = text.unwrap();
        if line.0 != val {
            line.0 = val.into();
        }
    }
}
