use super::*;
use crate::settlement::filters::{self, FilterState};

const ITEM_PAGE: usize = 8;

#[derive(Resource, Default)]
struct State {
    target: Option<Target>,
    selected: Option<usize>,
    item_page: usize,
    rows: [Option<usize>; ITEM_PAGE],
}

impl State {
    fn set_page(&mut self, items: impl ExactSizeIterator<Item = usize>) -> usize {
        let pages = items.len().div_ceil(ITEM_PAGE).max(1);
        self.item_page = self.item_page.min(pages - 1);
        let mut items = items.skip(self.item_page * ITEM_PAGE);
        self.rows = std::array::from_fn(|_| items.next());
        pages
    }
}

#[derive(Component)]
enum Part {
    Zone,
    GroupName(usize),
    GroupState(usize),
    GroupKnob(usize),
    Amount(usize),
    Track(usize),
    Knob(usize),
    ItemHeading,
    Empty,
    ItemName(usize),
    ItemState(usize),
    ItemIcon(usize),
    ItemPage,
}

#[derive(Component, Copy, Clone)]
enum Action {
    Group(usize),
    GroupToggle(usize),
    Item(usize),
    Clear,
    All,
    Contents,
    ItemPage(isize),
}

const ON: Color = Color::srgb_u8(159, 218, 111);
const MIXED: Color = Color::srgb_u8(219, 178, 88);
const OFF: Color = Color::srgb_u8(232, 142, 119);

pub(super) fn install(app: &mut App) {
    app.add_systems(PostStartup, typography.after(crate::inventory::fonts))
        .init_resource::<State>()
        .add_systems(
            Update,
            (click, sync)
                .chain()
                .after(super::click)
                .before(crate::town_pack::prepare),
        );
}

pub(super) const SWATCHES: [Color; 6] = [
    Color::srgb_u8(61, 132, 124),
    Color::srgb_u8(188, 143, 57),
    Color::srgb_u8(123, 150, 84),
    Color::srgb_u8(81, 120, 151),
    Color::srgb_u8(149, 95, 135),
    Color::srgb_u8(175, 96, 69),
];
const AMBER: Color = Color::srgb_u8(241, 177, 75);
const LINE: Color = Color::srgb_u8(88, 89, 62);
const TRACK: Color = Color::srgb_u8(67, 109, 53);
const TABLE: Color = Color::srgb_u8(26, 36, 27);
const FOOT: f32 = 138.;
pub(super) fn height(open: bool) -> f32 {
    FOOT + if open { 354. } else { 0. }
}

#[derive(Component)]
pub(super) struct Control;
#[derive(Component)]
struct Serif;
pub(super) fn copy(s: &str, size: f32, c: Color) -> impl Bundle {
    (
        Serif,
        Text::new(s),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(c),
        FocusPolicy::Pass,
    )
}
fn typography(
    fonts: Option<Res<crate::library::Type>>,
    mut labels: Query<&mut TextFont, With<Serif>>,
) {
    if let Some(fonts) = fonts
        && fonts.0 != Handle::default()
    {
        for mut f in &mut labels {
            f.font = fonts.0.clone();
        }
    }
}
fn caption(p: &mut ChildSpawnerCommands, x: f32, y: f32, w: f32, s: &str, size: f32, c: Color) {
    p.spawn((rect(x, y, w, size + 6.), copy(s, size, c)));
}
fn line(p: &mut ChildSpawnerCommands, n: Node) {
    p.spawn((n, BackgroundColor(LINE), FocusPolicy::Pass));
}
pub(super) fn colors(active: bool, hover: bool) -> (Color, Color) {
    match (active, hover) {
        (true, true) => (Color::srgb_u8(139, 100, 45), INK),
        (true, false) => (Color::srgb_u8(112, 82, 38), AMBER),
        (false, true) => (Color::srgb_u8(58, 68, 52), MUTED),
        _ => (TILE, LINE),
    }
}
fn key(p: &mut ChildSpawnerCommands, mut n: Node, title: &str, action: impl Component, size: f32) {
    n.align_items = AlignItems::Center;
    n.justify_content = JustifyContent::Center;
    n.border = UiRect::all(Val::Px(1.3));
    p.spawn((
        Control,
        Panel,
        action,
        Interaction::None,
        n,
        BackgroundColor(TILE),
        BorderColor(LINE),
        BorderRadius::all(Val::Px(5.)),
        FocusPolicy::Block,
    ))
    .with_child(copy(title, size, INK));
}

pub(super) fn setup(root: &mut ChildSpawnerCommands, imgs: &mut Assets<Image>) {
    let mut n = zone_panel(44., height(true));
    n.width = Val::Px(668.);
    n.border = UiRect::all(Val::Px(1.5));
    root.spawn((
        Row::StockOnly,
        Panel,
        n,
        Interaction::None,
        BackgroundColor(Color::srgba_u8(21, 27, 22, 253)),
        BorderColor(LINE),
        BorderRadius::all(Val::Px(7.)),
        FocusPolicy::Block,
    ))
    .with_children(|p| {
        key(p, rect(622., 10., 30., 28.), "X", Button::Close, 16.);
        p.spawn((Row::Rules, rect(0., 0., 664., 354.), FocusPolicy::Pass))
            .with_children(rules);
        p.spawn((bottom(0., 0., 664., 135.), FocusPolicy::Pass))
            .with_children(|p| {
                p.spawn((Label::Zone, rect(24., 3., 394., 24.), copy("", 18., INK)));
                p.spawn((
                    Label::StorageCapacity,
                    rect(47., 26., 260., 19.),
                    copy("", 12., MUTED),
                ));
                caption(p, 355., 51., 73., "Priority", 14., INK);
                key(p, rect(430., 46., 37., 28.), "−", Button::Priority(-1), 17.);
                p.spawn((
                    Label::Priority,
                    rect(469., 51., 130., 21.),
                    TextLayout::new_with_justify(JustifyText::Center),
                    copy("", 14., AMBER),
                ));
                key(p, rect(601., 46., 37., 28.), "+", Button::Priority(1), 17.);
                p.spawn((Row::CrateOnly, rect(0., 0., 664., 135.), FocusPolicy::Pass))
                    .with_children(crate_panel::setup);
                for i in 0..=3 {
                    let d = i as f32 * 4.;
                    for n in [rect(26. + d, 28., 1., 13.), rect(26., 28. + d, 13., 1.)] {
                        p.spawn((n, BackgroundColor(MUTED), FocusPolicy::Pass));
                    }
                }
                p.spawn((Row::StockZone, rect(0., 0., 664., 135.), FocusPolicy::Pass))
                    .with_children(|p| {
                        key(
                            p,
                            rect(428., 6., 90., 28.),
                            "Expand",
                            Button::Mode("Expand"),
                            14.,
                        );
                        key(
                            p,
                            rect(526., 6., 90., 28.),
                            "Shrink",
                            Button::Mode("Shrink"),
                            14.,
                        );
                        p.spawn((
                            Label::Stacks,
                            rect(151., 26., 180., 19.),
                            copy("", 12., MUTED),
                        ));
                        for i in 0..3 {
                            let mut n = rect(129., 28. + i as f32 * 4., 15., 5.);
                            n.border = UiRect::all(Val::Px(1.));
                            p.spawn((
                                n,
                                BorderColor(MUTED),
                                BorderRadius::all(Val::Px(1.5)),
                                FocusPolicy::Pass,
                            ));
                        }
                        caption(p, 24., 51., 56., "Color", 14., INK);
                        for i in 0..6 {
                            let mut n = rect(91. + i as f32 * 33., 51., 22., 22.);
                            n.border = UiRect::all(Val::Px(1.7));
                            p.spawn((
                                Control,
                                Panel,
                                Button::Swatch(i),
                                Interaction::None,
                                n,
                                BackgroundColor(TILE),
                                BorderColor(LINE),
                                BorderRadius::MAX,
                                FocusPolicy::Block,
                            ));
                        }
                        key(
                            p,
                            rect(509., 87., 139., 36.),
                            "Visible",
                            Button::Visible,
                            15.,
                        );
                    });
                key(
                    p,
                    rect(20., 87., 158., 36.),
                    "      Storage",
                    Button::Storage,
                    15.,
                );
                p.spawn((
                    rect(45., 94., 22., 22.),
                    ImageNode::new(icons::icon(imgs, "Storage")),
                    FocusPolicy::Pass,
                ));
                key(
                    p,
                    rect(188., 87., 150., 36.),
                    "Copy rules",
                    Button::CopySettings,
                    15.,
                );
                key(
                    p,
                    rect(348., 87., 151., 36.),
                    "Paste rules",
                    Button::PasteSettings,
                    15.,
                );
            });
    });
}

fn rules(p: &mut ChildSpawnerCommands) {
    caption(p, 22., 4., 300., "Storage rules", 22., INK);
    p.spawn((
        Part::Zone,
        rect(23., 33., 550., 21.),
        copy("", 14., Color::srgb_u8(205, 193, 165)),
    ));
    line(p, rect(19., 56., 629., 1.3));
    key(p, rect(21., 66., 97., 27.), "Clear all", Action::Clear, 14.);
    key(p, rect(128., 66., 99., 27.), "Allow all", Action::All, 14.);
    key(
        p,
        rect(238., 66., 111., 27.),
        "Contents",
        Action::Contents,
        14.,
    );
    caption(p, 21., 102., 180., "Groups", 16., AMBER);
    line(p, rect(238., 105., 1., 236.));
    line(p, rect(19., 351., 629., 1.3));
    p.spawn((
        Part::ItemHeading,
        rect(254., 102., 173., 23.),
        copy("", 16., AMBER),
    ));
    key(
        p,
        rect(469., 101., 54., 22.),
        "Prev",
        Action::ItemPage(-1),
        12.,
    );
    p.spawn((
        Part::ItemPage,
        rect(525., 104., 60., 18.),
        TextLayout::new_with_justify(JustifyText::Center),
        copy("", 12., MUTED),
    ));
    key(
        p,
        rect(588., 101., 59., 22.),
        "Next",
        Action::ItemPage(1),
        12.,
    );
    for i in 0..filters::GROUPS.len() {
        let y = 131. + i as f32 * 35.;
        key(p, rect(22., y, 204., 30.), "", Action::Group(i), 13.);
        p.spawn((
            Part::GroupName(i),
            rect(30., y + 5., 123., 21.),
            copy("", 14., INK),
        ));
        p.spawn((
            Panel,
            Action::GroupToggle(i),
            Interaction::None,
            rect(161., y + 5., 58., 20.),
            BackgroundColor(TRACK),
            BorderColor(Color::NONE),
            BorderRadius::MAX,
            FocusPolicy::Block,
        ));
        p.spawn((
            Part::GroupState(i),
            rect(166., y + 7., 39., 17.),
            copy("", 12., ON),
        ));
        p.spawn((
            Part::GroupKnob(i),
            rect(202., y + 8., 14., 14.),
            BackgroundColor(INK),
            BorderRadius::MAX,
            FocusPolicy::Pass,
        ));
    }
    p.spawn((
        rect(254., 125., 393., 20.),
        BackgroundColor(TILE),
        BorderRadius::top(Val::Px(4.)),
        FocusPolicy::Pass,
    ));
    for (x, w, s) in [
        (265., 190., "Item"),
        (469., 88., "Amount"),
        (576., 70., "Accepted"),
    ] {
        caption(p, x, 126., w, s, 12., INK);
    }
    p.spawn((
        Part::Empty,
        rect(265., 156., 350., 22.),
        copy("", 13., MUTED),
    ));
    for i in 0..ITEM_PAGE {
        let y = 145. + i as f32 * 23.5;
        let mut n = rect(254., y, 393., 23.5);
        n.border = UiRect::bottom(Val::Px(1.));
        p.spawn((
            Action::Item(i),
            Panel,
            Interaction::None,
            n,
            BackgroundColor(TABLE),
            BorderColor(RULE),
            FocusPolicy::Block,
        ));
        p.spawn((
            Part::ItemIcon(i),
            rect(268., y + 1., 22., 22.),
            ImageNode::default(),
            FocusPolicy::Pass,
        ));
        p.spawn((
            Part::ItemName(i),
            rect(305., y + 3., 160., 19.),
            copy("", 13., INK),
        ));
        p.spawn((
            Part::Amount(i),
            rect(475., y + 3., 88., 19.),
            copy("", 13., INK),
        ));
        p.spawn((
            Part::ItemState(i),
            rect(580., y + 4., 24., 18.),
            copy("", 12., ON),
        ));
        p.spawn((
            Part::Track(i),
            rect(604., y + 4., 30., 15.),
            BackgroundColor(TRACK),
            BorderRadius::MAX,
            FocusPolicy::Pass,
        ));
        p.spawn((
            Part::Knob(i),
            rect(621., y + 6., 11., 11.),
            BackgroundColor(INK),
            BorderRadius::MAX,
            FocusPolicy::Pass,
        ));
    }
}
use crate::{settlement::Zone, town_storage as storage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    Stockpile(usize, u32),
    Crate(usize),
}

impl Target {
    pub(super) fn selected(t: &Town) -> Option<Self> {
        if let Some(i) = crate_panel::selected(t) {
            return Some(Self::Crate(i));
        }
        let id = t.zone.filter(|_| t.dock == Dock::Zones)?;
        let index = t
            .map
            .plan
            .zones
            .iter()
            .position(|z| z.id == id && z.stockpile())?;
        Some(Self::Stockpile(index, id))
    }

    pub(super) fn rules(self, t: &Town) -> &Zone {
        static DEFAULT: std::sync::LazyLock<Zone> =
            std::sync::LazyLock::new(storage::default_crate_rules);
        match self {
            Self::Stockpile(i, _) => &t.map.plan.zones[i],
            Self::Crate(i) => storage::crate_rules(&t.map, i).unwrap_or(&DEFAULT),
        }
    }

    pub(super) fn rules_mut(self, t: &mut Town) -> &mut Zone {
        match self {
            Self::Stockpile(i, _) => &mut t.map.plan.zones[i],
            Self::Crate(i) => storage::crate_rules_mut(&mut t.map, i),
        }
    }

    fn counts(self, t: &Town) -> std::collections::BTreeMap<usize, u32> {
        let mut stored = std::collections::BTreeMap::new();
        match self {
            Self::Crate(i) => {
                for (_, loot) in storage::contents(&t.map, i) {
                    *stored.entry(loot.item).or_default() += u32::from(loot.qty);
                }
            }
            Self::Stockpile(i, _) => {
                let z = &t.map.plan.zones[i];
                for (cell, item, qty) in crate::town_harvest::ground_stacks(&t.map) {
                    if z.cells.contains(&cell) {
                        *stored.entry(item).or_default() += u32::from(qty);
                    }
                }
            }
        }
        stored
    }
}

fn click(
    mut t: ResMut<Town>,
    mut edit: ResMut<Edit>,
    mouse: Res<ButtonInput<MouseButton>>,
    q: Query<(&Action, &Interaction)>,
    mut state: ResMut<State>,
) {
    if !mouse.just_pressed(MouseButton::Left) || !t.active || !t.filters_open {
        return;
    }
    let Some(target) = Target::selected(&t) else {
        return;
    };
    if state.target != Some(target) {
        return;
    }
    for (action, interaction) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        if edit.watch && matches!(action,
            Action::GroupToggle(_) | Action::Item(_) | Action::Clear | Action::All
        ) {
            continue;
        }
        let groups = &filters::GROUPS;

        match *action {
            Action::Group(i) => {
                state.selected = Some(i);
                state.item_page = 0;
            }
            Action::Contents => {
                state.selected = None;
                state.item_page = 0;
            }
            Action::GroupToggle(i) => {
                let index = i;
                if let Some(group) = groups.get(index) {
                    let zone = target.rules_mut(&mut t);
                    let accept = filters::state(zone, group.items) != FilterState::All;
                    filters::set_group(zone, index, accept);
                    edit.dirty = true;
                }
            }
            Action::Item(i) => {
                if let Some(id) = state.rows[i].filter(|&id| crate::items::portable(id)) {
                    let zone = target.rules_mut(&mut t);
                    let value = !zone.accepts(id);
                    filters::set_item(zone, id, value);
                    edit.dirty = true;
                }
            }
            Action::Clear => {
                let zone = target.rules_mut(&mut t);
                zone.allow = [false; 5];
                zone.allow_items = None;
                edit.dirty = true;
            }
            Action::All => {
                let zone = target.rules_mut(&mut t);
                zone.allow = [true; 5];
                zone.allow_items = None;
                edit.dirty = true;
            }
            Action::ItemPage(delta) => {
                state.item_page = state.item_page.saturating_add_signed(delta)
            }
        }
    }
}

fn sync(
    t: Res<Town>,
    mut state: ResMut<State>,

    icons: Res<crate::town_icons::Icons>,
    mut parts: Query<(
        &Part,
        &mut Node,
        Option<&mut Text>,
        Option<&mut ImageNode>,
        Option<&mut TextColor>,
        Option<&mut BackgroundColor>,
    )>,
    mut buttons: Query<
        (
            &Action,
            &Interaction,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut Node,
        ),
        Without<Part>,
    >,
) {
    let target = Target::selected(&t);
    let show = t.active && t.filters_open && target.is_some();
    if !show {
        state.target = None;
        return;
    }
    let target = target.unwrap();
    let z = target.rules(&t);
    if state.target != Some(target) {
        *state = State {
            target: Some(target),
            ..default()
        };
    }
    let groups = &filters::GROUPS;
    let stored = target.counts(&t);
    let group = state.selected.map(|i| &groups[i]);
    let pages = if let Some(group) = group {
        state.set_page(group.items.iter().copied())
    } else {
        state.set_page(stored.keys().copied())
    };
    let paging = pages > 1;
    for (part, mut node, text, image, color, track) in &mut parts {
        let mut visible = true;
        let value = match part {
            Part::Zone => Some(format!(
                "{} stored     /     {} types accepted",
                stored.values().sum::<u32>(),
                groups
                    .iter()
                    .flat_map(|g| g.items)
                    .filter(|&&id| z.accepts(id))
                    .count()
            )),
            Part::GroupName(i) => {
                let index = *i;
                visible = index < groups.len();
                groups.get(index).map(|g| match g.key {
                    "food" => "Food".to_string(),
                    "gear" => "Gear".to_string(),
                    _ => g.label.to_string(),
                })
            }
            Part::GroupKnob(i) => {
                let off = filters::state(z, groups[*i].items) == FilterState::None;
                node.left = Val::Px(if off { 164. } else { 202. });
                None
            }
            Part::GroupState(i) => {
                node.left = Val::Px(
                    if filters::state(z, groups[*i].items) == FilterState::None {
                        186.
                    } else {
                        166.
                    },
                );
                let index = *i;
                visible = index < groups.len();
                groups
                    .get(index)
                    .map(|g| state_mark(filters::state(z, g.items)).into())
            }
            Part::ItemHeading => Some(
                if group.is_some() {
                    "Items"
                } else {
                    "Stored items"
                }
                .into(),
            ),
            Part::Empty => {
                visible = group.is_none() && stored.is_empty();
                Some(
                    match target {
                        Target::Crate(_) => "Storage is empty",
                        _ => "Stockpile is empty",
                    }
                    .into(),
                )
            }
            Part::ItemName(i) => {
                let item = state.rows[*i];
                visible = item.is_some();
                item.map(|id| filters::item_name(id).into())
            }
            Part::Amount(i) => {
                let item = state.rows[*i];
                visible = item.is_some();
                item.map(|id| format!("x{}", stored.get(&id).copied().unwrap_or(0)))
            }
            Part::Track(i) | Part::Knob(i) => {
                let item = state.rows[*i];
                visible = item.is_some_and(crate::items::portable);
                let on = visible && item.is_some_and(|id| z.accepts(id));
                if matches!(part, Part::Knob(_)) {
                    node.left = Val::Px(if on { 621. } else { 606. });
                } else if let Some(mut track) = track {
                    track.0 = if on {
                        TRACK
                    } else {
                        Color::srgb_u8(115, 61, 50)
                    };
                }
                None
            }
            Part::ItemState(i) => {
                let item = state.rows[*i];
                visible = item.is_some();
                item.map(|id| if !crate::items::portable(id) { "World" } else if z.accepts(id) { "On" } else { "Off" }.into())
            }
            Part::ItemIcon(i) => {
                let item = state.rows[*i];
                visible = item.is_some();
                if let (Some(id), Some(mut image)) = (item, image) {
                    if let Some((handle, rect)) = icons.item(id) {
                        image.image = handle;
                        image.rect = Some(rect);
                    } else {
                        visible = false;
                    }
                }
                None
            }
            Part::ItemPage => Some(format!("{} / {pages}", state.item_page + 1)),
        };
        if matches!(part, Part::ItemPage) {
            visible = paging;
        }
        if matches!(part, Part::ItemState(_) | Part::GroupState(_))
            && let Some(mut color) = color
        {
            color.0 = match value.as_deref() {
                Some("On") => ON,
                Some("Some") => MIXED,
                _ => OFF,
            };
        }
        node.display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if let (Some(value), Some(mut text)) = (value, text) {
            if text.0 != value {
                text.0 = value;
            }
        }
    }
    for (action, interaction, mut bg, mut border, mut node) in &mut buttons {
        let hover = *interaction != Interaction::None;
        let visible = match *action {
            Action::Item(i) => state.rows[i].is_some(),
            Action::ItemPage(delta) => {
                paging
                    && if delta < 0 {
                        state.item_page > 0
                    } else {
                        state.item_page + 1 < pages
                    }
            }
            _ => true,
        };
        node.display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        (bg.0, border.0) = match *action {
            Action::Group(i) => colors(state.selected == Some(i), hover),
            Action::Contents => colors(state.selected.is_none(), hover),
            Action::GroupToggle(i) => {
                let shade = match filters::state(z, groups[i].items) {
                    FilterState::All => TRACK,
                    FilterState::None => Color::srgb_u8(115, 61, 50),
                    FilterState::Mixed => Color::srgb_u8(110, 81, 34),
                };
                (if hover { shade.lighter(0.08) } else { shade }, Color::NONE)
            }
            Action::Item(_) => (
                if hover {
                    Color::srgb_u8(51, 63, 47)
                } else {
                    TABLE
                },
                Color::srgb_u8(57, 62, 46),
            ),
            _ => colors(false, hover),
        };
    }
}

fn state_mark(state: FilterState) -> &'static str {
    match state {
        FilterState::All => "On",
        FilterState::None => "Off",
        FilterState::Mixed => "Some",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{APPLE, LOG, ROCK};

    #[test]
    fn crate_uses_stockpile_buttons_and_retains_disabled_contents_after_reload() {
        use crate::{
            Fighter,
            inventory::PLANK,
            town::{Map, Object},
        };
        let mut t = Town {
            active: true,
            game_only: true,
            tool: "Select".into(),
            dock: Dock::Closed,
            map: Map::blank(24),
            selected: Some(1),
            filters_open: true,
            ..default()
        };
        t.map.objects.push(Object::at("Crate", -1, 0, 0));
        t.map.objects.push(Object::at("Crate", 1, 0, 0));
        let target = Target::selected(&t).unwrap();
        assert_eq!(target, Target::Crate(1));
        assert!(target.rules(&t).accepts(APPLE));
        assert!(t.map.objects[1].bin.is_none());
        let mut f = Fighter::new(0.);
        f.bag = vec![None; 26];
        let slot = f.store(APPLE, 3, Some(8), 0).unwrap();
        assert_eq!(
            storage::stow(&mut t.map, 1, &mut f, slot, false),
            Some(true)
        );
        let mut state = State {
            target: Some(target),
            ..default()
        };
        state.set_page(target.counts(&t).keys().copied());
        assert_eq!(state.rows[0], Some(APPLE));
        let mut mouse = ButtonInput::default();
        mouse.press(MouseButton::Left);
        let mut app = App::new();
        app.insert_resource(t)
            .insert_resource(mouse)
            .insert_resource(state)
            .init_resource::<Edit>()
            .add_systems(Update, click);
        app.world_mut()
            .spawn((Action::Item(0), Interaction::Pressed));
        app.update();
        let mut t = app.world_mut().remove_resource::<Town>().unwrap();
        assert!(app.world().resource::<Edit>().dirty);
        t.map = serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
        t.map.objects.remove(0);
        let target = Target::Crate(0);
        assert_eq!(target.counts(&t).get(&APPLE), Some(&3));
        assert!(!target.rules(&t).accepts(APPLE));
        let place = storage::Place::Furn(0);
        assert_eq!(storage::stow_room(&t.map, place, APPLE), None);
        target.rules_mut(&mut t).allow = [false; 5];
        assert_eq!(storage::stow_room(&t.map, place, PLANK), None);
        filters::set_item(target.rules_mut(&mut t), APPLE, true);
        assert!(storage::stow_room(&t.map, place, APPLE).is_some());
        filters::set_item(target.rules_mut(&mut t), APPLE, false);
        let k = storage::contents(&t.map, place)[0].0;
        storage::withdraw(
            &mut t.map,
            place,
            k,
            &mut f,
            (APPLE, 3, 0),
            false,
            Some(slot),
        )
        .unwrap();
        assert_eq!(f.food[2], 3);
        assert!(target.counts(&t).is_empty());
    }

    #[test]
    fn contents_rows_cover_mixed_items_and_clamp_after_hauling() {
        let mut state = State::default();
        assert_eq!(state.selected, None);
        assert_eq!(state.set_page([LOG, APPLE, ROCK].into_iter()), 1);
        assert_eq!(state.rows[..4], [Some(LOG), Some(APPLE), Some(ROCK), None]);

        state.item_page = 1;
        assert_eq!(state.set_page(12..13 + ITEM_PAGE), 2);
        assert_eq!(state.rows[0], Some(12 + ITEM_PAGE));
        assert_eq!(state.rows[1], None);

        assert_eq!(state.set_page([ROCK].into_iter()), 1);
        assert_eq!(state.item_page, 0);
        assert_eq!(state.rows[0], Some(ROCK));
        assert_eq!(state.rows[1], None);
    }
}
