use super::*;
use crate::town_pack::book::{construction_cost, prop_craft_cost};
use crate::town_colony::BuildStock;
use crate::town_ui::{card_name, categories::GROUPS};

const GROUPINGS: &[(&str, &[&str])] = &[
    ("Structures", &["Walls", "Doors", "Supports", "Roofs"]),
    ("Floors", &["Floors"]),
    ("Furniture", &["Furniture"]),
    ("Production", &[]),
    ("Storage", &["Storage", "Containers"]),
    ("Kitchen", &["Kitchen"]),
    ("Lighting", &["Lighting"]),
    ("Utilities", &["Utilities", "Carts"]),
    ("Defense", &["Defense"]),
    ("Decor", &["Decor"]),
    ("Farming", &[]),
    (
        "Landscape",
        &["Water", "Terrain", "Trees", "Plants", "Rocks", "Farming"],
    ),
    ("Buildings", &["Buildings", "Scenes", "Kits", "Studio"]),
    ("Rooms", &["Rooms"]),
];
const FARMING: &[&str] = &["Bird feeder", "Scarecrow", "Seed basket"];
pub(super) const ADMIN_START: usize = 11; // Landscape, Buildings, Rooms and Free items
pub(super) const ITEMS: usize = GROUPINGS.len();
const SLOTS: usize = 26;
// Section 5 (clothing) is made at a station.
const CRAFT_GROUPS: [(&str, usize); 8] = [
    ("All", 0), ("", 1), ("Tools", 2), ("Weapons", 3),
    ("Equipment", 4), ("Food", 6), ("Materials", 7), ("Medical", 8),
];
pub(super) fn category_title(dock: Dock, i: usize) -> Option<&'static str> {
    if dock == Dock::Crafting { CRAFT_GROUPS.get(i).map(|g| g.0) }
    else { GROUPINGS.get(i).map(|g| g.0) }
}
const COST_TOOLTIP_WIDTH: f32 = 310.;
const FREE_PLACEMENT: &str = "Placement is free";
#[derive(Resource, Default)]
pub(super) struct Shelf {
    pub query: String,
    pub typing: bool,
    pub ready_only: bool,
    pub category: usize,
    pub page: usize,
    pub keys: Vec<&'static str>,
    pub recipes: Vec<usize>,
    pub recipe: Option<usize>,
    pub(super) unavailable: [bool; SLOTS],
    build_position: Option<(usize, usize)>,
}
impl Shelf {
    pub fn start_crafting(&mut self) {
        self.ready_only = false;
        self.build_position = Some((self.category, self.page));
        self.clear_search();
        self.category = 0;
        self.page = 0;
        self.recipe = None;
        self.keys.clear();
    }
    fn leave_crafting(&mut self) {
        if let Some((category, page)) = self.build_position.take() {
            self.clear_search();
            self.category = category;
            self.page = page;
            self.recipes.clear();
            self.recipe = None;
        }
    }

    pub fn clear_search(&mut self) {
        self.typing = false;
        if !self.query.is_empty() {
            self.query.clear();
            self.page = 0;
        }
    }

    pub fn search_label(&self) -> String {
        if self.query.is_empty() && !self.typing {
            return "Search all".into();
        }
        let mut label: String = self.query.chars().skip(self.query.chars().count().saturating_sub(12)).collect();
        if self.typing {
            label.push('|');
        }
        label
    }
}

pub(super) fn type_search(
    t: Res<Town>,
    mut shelf: ResMut<Shelf>,
    mut events: EventReader<bevy::input::keyboard::KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    window: Single<&Window>,
    library: Res<Library>,
    menu: Res<crate::menu::Menu>,
) {
    if !t.active || !matches!(t.dock, Dock::Catalog | Dock::Crafting) || t.editor_only {
        if shelf.typing || !shelf.query.is_empty() {
            shelf.clear_search();
        }
    } else if menu.open || !window.focused || t.items_open || library.maps_open || library.help_open {
        shelf.typing = false;
    }
    if !shelf.typing {
        events.clear();
        return;
    }
    keys.reset_all();
    for event in events.read().filter(|e| e.state.is_pressed()) {
        match event.key_code {
            KeyCode::Escape => shelf.clear_search(),
            KeyCode::Enter | KeyCode::NumpadEnter => shelf.typing = false,
            KeyCode::Backspace => {
                shelf.query.pop();
                shelf.page = 0;
            }
            _ => if let Some(text) = &event.text {
                for ch in text.chars().filter(|c| !c.is_control()) {
                    if shelf.query.chars().count() < 48 {
                        shelf.query.push(ch);
                        shelf.page = 0;
                    }
                }
            },
        }
        if !shelf.typing {
            break;
        }
    }
}

#[derive(Component)]
pub(super) enum Part {
    Actor,
    Switch,
    Result,
    Heading,
    Name(usize),
    Preview(usize),
    CostTooltip,
    CostTitle,
    CostDetails,
    Recipe,
    Ingredients,
    Progress,
    Quantity,
}
pub(super) fn setup(root: &mut ChildSpawnerCommands, imgs: &mut Assets<Image>) {
    root.spawn((Row::Tools(Dock::Crafting), panel(Node {
        width: Val::Percent(100.), ..bottom(0., 148., 0., 76.)
    }))).with_children(|p| {
        p.spawn((ImageNode::new(icons::icon(imgs, "Handcraft")), rect(10., 6., 28., 28.), FocusPolicy::Pass));
        label(p, 47., 7., 108., "Crafting", 20., INK);
        p.spawn((rect(156., 9., 1., 22.), BackgroundColor(GOLD)));
        label(p, 178., 11., 80., "By hand", 14., INK);
        p.spawn((Part::Actor, rect(257., 11., 230., 23.), words("", 14., GOLD)));
        let right = |x, w| Node { left: Val::Auto, right: Val::Px(x), ..rect(0., 7., w, 26.) };
        button(p, imgs, right(276., 174.), "Search...", "", Button::BuildSearch);
        button(p, imgs, right(246., 27.), "x", "", Button::ClearSearch);
        p.spawn((right(154., 56.), words("Ready", 14., INK)));
        p.spawn((Button::Category(1), Interaction::None, FocusPolicy::Block,
            Node { border: UiRect::all(Val::Px(1.)), top: Val::Px(9.), height: Val::Px(22.), ..right(107., 42.) },
            BackgroundColor(TILE), BorderColor(RULE), BorderRadius::all(Val::Px(12.))))
            .with_children(|p| {
                p.spawn((Part::Switch, rect(2., 2., 16., 16.), BackgroundColor(INK),
                    BorderRadius::all(Val::Px(8.)), FocusPolicy::Pass));
            });
        button(p, imgs, right(20., 28.), "X", "", Button::FreeSelect);
        p.spawn((Node { width: Val::Percent(100.), ..rect(0., 40., 0., 1.) }, BackgroundColor(RULE)));
        let mut x = 10.;
        for (i, w) in [(0, 50.), (2, 68.), (3, 87.), (4, 104.), (5, 63.), (6, 93.), (7, 80.)] {
            button(p, imgs, rect(x, 41., w, 33.), CRAFT_GROUPS[i].0, "", Button::Category(i));
            x += w + 6.;
        }
    });
    root.spawn((Row::Tools(Dock::Crafting), Node {
        border: UiRect::all(Val::Px(1.)), ..bottom(30., 235., 670., 104.)
    }, Panel, BackgroundColor(PAPER), BorderColor(GOLD), BorderRadius::all(Val::Px(11.)),
        Interaction::None, FocusPolicy::Block))
        .with_children(|p| {
            p.spawn((Part::Result, ImageNode::default(), rect(10., 9., 80., 80.), FocusPolicy::Pass));
            p.spawn((Part::Recipe, rect(99., 7., 292., 24.), words("", 16., INK)));
            p.spawn((Part::Ingredients, rect(99., 32., 292., 38.), words("", 13., MUTED)));
            p.spawn((Part::Progress, rect(99., 72., 559., 28.), words("", 13., GOLD)));
            p.spawn((rect(395., 10., 1., 56.), BackgroundColor(RULE)));
            button(p, imgs, rect(408., 9., 28., 29.), "-", "", Button::CraftQty(false));
            p.spawn((Part::Quantity, rect(436., 13., 38., 22.),
                TextLayout::new_with_justify(JustifyText::Center), words("", 15., INK)));
            button(p, imgs, rect(474., 9., 28., 29.), "+", "", Button::CraftQty(true));
            button(p, imgs, rect(512., 9., 72., 29.), "Craft", "", Button::CraftMake);
            button(p, imgs, rect(591., 9., 68., 29.), "Cancel", "", Button::CraftCancel);
            button(p, imgs, rect(408., 42., 205., 26.), "Nearby", "", Button::CraftSource);
        });
    root.spawn((Row::BuildMenu, panel(Node {
        width: Val::Percent(100.), ..bottom(0., 148., 0., 76.)
    }))).with_children(|p| {
        p.spawn((ImageNode::new(icons::icon(imgs, "BarBuild")), rect(10., 6., 28., 28.), FocusPolicy::Pass));
        label(p, 46., 7., 60., "Build", 20., INK);
        p.spawn((rect(108., 9., 1., 22.), BackgroundColor(GOLD)));
        p.spawn((Part::Heading, rect(120., 12., 142., 22.), words("", 12., GOLD)));
        let right = |x, w| Node { left: Val::Auto, right: Val::Px(x), ..rect(0., 7., w, 26.) };
        button(p, imgs, right(280., 65.), "Select", "", Button::FreeSelect);
        button(p, imgs, right(129., 144.), "Search all", "", Button::BuildSearch);
        button(p, imgs, right(99., 26.), "x", "", Button::ClearSearch);
        button(p, imgs, right(9., 82.), "Admin", "", Button::BuildAdmin);
        p.spawn((Node { width: Val::Percent(100.), ..rect(0., 40., 0., 1.) }, BackgroundColor(RULE)));
        let mut x = 7.;
        for (i, w) in [100., 68., 92., 101., 80., 79., 82., 79., 84., 64., 86.].into_iter().enumerate() {
            button(p, imgs, rect(x, 41., w, 33.), GROUPINGS[i].0, "", Button::Category(i));
            x += w + 3.;
        }
        // Keep admin tools in the header so normal categories never move.
        let mut x = 264.;
        for (i, w) in [(ADMIN_START, 95.), (ADMIN_START + 1, 87.), (ADMIN_START + 2, 67.), (ITEMS, 93.)] {
            let title = GROUPINGS.get(i).map_or("Free items", |g| g.0);
            button(p, imgs, rect(x, 4., w, 32.), title, "", Button::Category(i));
            x += w + 3.;
        }
    });
    root.spawn((Row::Tools(Dock::Catalog), panel(Node {
        width: Val::Percent(100.), ..bottom(0., 44., 0., 104.)
    }))).with_children(|p| {
        p.spawn((
            Part::CostTooltip,
            GlobalZIndex(120),
            Node {
                display: Display::None,
                padding: UiRect::axes(Val::Px(11.), Val::Px(7.)),
                border: UiRect::all(Val::Px(1.)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.),
                height: Val::Auto,
                ..bottom(0., 131., COST_TOOLTIP_WIDTH, 0.)
            },
            BackgroundColor(PAPER),
            BorderColor(RULE),
            BorderRadius::all(Val::Px(5.)),
            FocusPolicy::Pass,
        ))
        .with_children(|tooltip| {
            tooltip.spawn((Part::CostTitle, words("", 14., GOLD)));
            tooltip.spawn((Part::CostDetails, words("", 13., INK)));
        });
        for (delta, title, y) in [(-1, "<", 8.), (1, ">", 54.)] {
            button(p, imgs, Node {
                left: Val::Auto, right: Val::Px(6.), ..rect(0., y, 24., 40.)
            }, title, "", Button::Page(delta));
        }
        for i in 0..SLOTS {
            p.spawn((
                Button::Piece(i),
                Interaction::None,
                FocusPolicy::Block,
                BackgroundColor(TILE),
                BorderColor(RULE),
                BorderRadius::all(Val::Px(5.)),
                Node {
                    border: UiRect::all(Val::Px(1.)),
                    overflow: Overflow::clip(),
                    ..rect(7. + 94. * i as f32, 7., 89., 88.)
                },
            ))
            .with_children(|tile| {
                tile.spawn((
                    Part::Preview(i),
                    ImageNode::default(),
                    rect(13., 0., 60., 60.),
                    FocusPolicy::Pass,
                ));
                tile.spawn((
                    Part::Name(i),
                    rect(1., 57., 85., 30.),
                    TextLayout::new_with_justify(JustifyText::Center),
                    words("", 12., INK),
                ));
            });
        }
    });
}
pub(crate) fn survival_pieces() -> impl Iterator<Item = &'static str> {
    let mut seen = std::collections::HashSet::new();
    (0..ADMIN_START).flat_map(pieces).filter(move |&key| seen.insert(key))
}

fn pieces(category: usize) -> Vec<&'static str> {
    if category == ITEMS {
        use crate::items;
        let quick = ["Pickup Bow", "Pickup Fishing rod", "Pickup Fishing bait", "Pickup Arrows"];
        return quick
            .into_iter()
            .chain(items::PICKUP_KEYS.iter().enumerate().filter_map(|(id, &key)| {
                (items::portable(id) && !quick.contains(&key)).then_some(key)
            }))
            .collect();
    }
    // Only buildable fixtures belong here. Planting stays in Growing zones.
    if GROUPINGS[category].0 == "Farming" {
        return FARMING.to_vec();
    }
    let groups = GROUPS.snapshot();
    let mut result = Vec::new();
    // Procedural gate variants use live previews instead of the fixed atlas.
    if category == 0 {
        result.push("Prison Bars");
    }
    // Preserve the existing Utilities shortcuts.
    if GROUPINGS[category].0 == "Utilities" {
        result.extend(["Sawbench", "Butcher Table"]);
    }
    let production = GROUPINGS[category].0 == "Production";
    let shelves = if production { &GROUPINGS[..ADMIN_START] } else { &GROUPINGS[category..=category] };
    for &group in shelves.iter().flat_map(|(_, names)| names.iter()) {
        if let Some((_, keys)) = groups.iter().find(|(name, _)| *name == group) {
            // The full Library keeps the raw meshes. Build uses the playable owner.
            result.extend(keys.iter().copied().filter(|key| {
                if production && !crate::town_pack::book::production_station(key) { return false; }
                // Portable pickups belong to Craft or the explicit admin item shelf.
                if crate::items::pickup(key).is_some() { return false; }
                crate::capabilities::alias_of(key).is_none_or(|owner| {
                    !groups.iter().any(|(_, cards)| cards.contains(&owner))
                })
            }));
        }
    }
    // Some legacy Parts have a visual-only profile instead of an alias record.
    // Only suppress a matching native tool on this shelf, never a named variant.
    let native: Vec<_> = result.iter().copied().filter(|k| !k.starts_with("Workshop/")).collect();
    result.retain(|key| !(key.starts_with("Workshop/Parts/")
        && crate::capabilities::has(key, "place_model")
        && native.iter().any(|tool| tool.eq_ignore_ascii_case(card_name(key)))));
    if category == 0 {
        let first = [
            "Wall",
            "Door",
            "Fence",
            "Fence Gate",
            "Window",
            "Open wall",
            "Railing",
            "Opening",
            "Casement",
            "Curtains",
        ];
        result.sort_by_key(|k| first.iter().position(|v| v == k).unwrap_or(first.len()));
    }
    result
}
#[derive(Default)]
pub(super) struct Matches {
    query: String,
    generation: u64,
    admin: bool,
    keys: Vec<&'static str>,
}

impl Matches {
    fn find(&mut self, query: &str, admin: bool) -> Vec<&'static str> {
        let generation = crate::vault::generation();
        if self.query != query || self.admin != admin || self.generation != generation {
            self.generation = generation;
            self.query = query.to_owned();
            self.admin = admin;
            let needle = query.to_lowercase();
            let end = if admin { ITEMS + 1 } else { ADMIN_START };
            let mut seen = std::collections::HashSet::new();
            self.keys = (0..end).flat_map(pieces).filter(|&key| {
                seen.insert(key) && (card_name(key).to_lowercase().contains(&needle)
                    || key.to_lowercase().contains(&needle)
                    || FARMING.contains(&key) && matches!(needle.as_str(), "farm" | "farming")
                    || key == "Butcher Table" && "butchering butcher block carcass meat fish cleaver skinning".contains(&needle)
                    || key == "Tanning Rack" && "tan hide leather skin pelts drying rack".contains(&needle)
                    || key == "Sawbench" && "saw bench sawmill lumber timber woodworking logs planks sticks".contains(&needle))
            }).collect();
            self.keys.sort_by_key(|key| {
                let name = card_name(key).to_lowercase();
                (name != needle, !name.starts_with(&needle), name)
            });
        }
        self.keys.clone()
    }
}

fn cart_model(key: &str) -> bool {
    matches!(key, "Workshop/Game/assets/coveredwagon" | "Workshop/Game/assets/dray"
        | "Workshop/Game/assets/ironwheel" | "Workshop/Game/assets/leadline" | "Workshop/Game/assets/yoke")
}

fn cost_details(key: &str) -> String {
    if key == "Open wall" { return "Removes a wall".into(); }
    prop_craft_cost(key).map_or_else(
        || "Admin only".into(),
        |cost| format!("{cost}\n{}", if cart_model(key) { "Decoration only" } else { "Paid on completion" }),
    )
}

fn stock_details(key: &str, stock: &BuildStock) -> String {
    let Some(cost) = construction_cost(key) else { return cost_details(key) };
    let mut lines = vec!["Free in storage / required".to_string()];
    for &(id, n) in cost {
        let free = stock.available(id);
        let missing = u32::from(n).saturating_sub(free);
        let mut line = format!("{}   {free} / {n}", crate::items::NAMES[id]);
        if missing > 0 { line.push_str(&format!("   (need {missing})")); }
        lines.push(line);
    }
    if !stock.allows(key) { lines.push("Plan now · Waiting for stock".into()); }
    if cart_model(key) { lines.push("Decoration only".into()); }
    lines.join("\n")
}

pub(super) fn refresh(
    t: Res<Town>,
    win: Single<&Window>,
    scale: Res<UiScale>,
    mut shelf: ResMut<Shelf>,
    mut results: Local<Matches>,
    craft: Res<overhead::Overhead>,
    icons: Res<crate::town_icons::Icons>,
    interactions: Query<(&Button, &Interaction)>,
    mut q: Query<
        (
            Option<&Part>,
            Option<&Button>,
            &mut Node,
            Option<&mut Text>,
            Option<&mut ImageNode>,
            Option<&mut TextFont>,
        ),
        Or<(With<Part>, With<Button>)>,
    >,
) {
    let crafting = t.dock == Dock::Crafting;
    if !crafting { shelf.leave_crafting(); }
    if !t.active || !matches!(t.dock, Dock::Catalog | Dock::Crafting) {
        return;
    }
    if !crafting && !t.build_admin && shelf.category >= ADMIN_START {
        shelf.category = 0;
        shelf.page = 0;
    }
    let query = shelf.query.trim();
    let searching = !query.is_empty();
    let mut recipes = Vec::new();
    let mut all = if crafting {
        let needle = query.to_lowercase();
        recipes = craft.rows.iter().filter(|r| {
            if shelf.ready_only && !r.ready { return false; }
            if searching {
                r.title.to_lowercase().contains(&needle) || r.cost.to_lowercase().contains(&needle)
            } else {
                match shelf.category {
                    0 => true,
                    group => CRAFT_GROUPS.get(group).is_some_and(|g| r.group == g.1),
                }
            }
        }).collect();
        recipes.iter().map(|r| crate::items::NAMES[r.item]).collect()
    } else if searching {
        results.find(query, t.build_admin)
    } else {
        pieces(shelf.category)
    };
    if !crafting && t.map.view_floor.is_some() {
        all.retain(|s| crate::town::Map::mine_piece(s));
    }
    let width = win.width() / scale.0;
    let available = width - 42.;
    let capacity = ((available / if crafting { 76. } else { 94. }).floor() as usize).clamp(1, SLOTS);
    let stride = (available / capacity as f32).floor().min(110.);
    let pages = all.len().div_ceil(capacity).max(1);
    shelf.page = shelf.page.min(pages - 1);
    let start = shelf.page * capacity;
    let keys = &all[start..(start + capacity).min(all.len())];
    let cards = if crafting { &recipes[start..start + keys.len()] } else { &[] };
    if crafting {
        shelf.recipes.clear();
        shelf.recipes.extend(cards.iter().map(|r| r.id));
        if !cards.iter().any(|r| Some(r.id) == shelf.recipe) {
            shelf.recipe = shelf.recipes.first().copied();
        }
    } else if shelf.keys != keys {
        shelf.keys = keys.to_vec();
    }
    let selected = cards.iter().copied().find(|r| Some(r.id) == shelf.recipe);
    let stock = (!crafting && !t.build_admin).then(|| BuildStock::read(&t.map, keys));
    shelf.unavailable.fill(false);
    for (i, key) in keys.iter().enumerate() {
        shelf.unavailable[i] = if crafting {
            !cards[i].ready
        } else {
            stock.as_ref().is_some_and(|stock| !stock.allows(key))
        };
    }

    let hover = interactions.iter().find_map(|(button, state)| {
        let Button::Piece(slot) = *button else {
            return None;
        };
        if *state == Interaction::None {
            return None;
        }
        keys.get(slot).map(|&key| (slot, key))
    });
    for (part, button, mut node, text, image, font) in &mut q {
        let show = match button {
            Some(Button::BuildAdmin) => !crafting,
            Some(Button::Category(i)) if crafting => *i < CRAFT_GROUPS.len(),
            Some(Button::Category(i)) if *i >= ADMIN_START => t.build_admin,
            Some(Button::Piece(i)) => *i < keys.len(),
            Some(Button::Page(-1)) => shelf.page > 0,
            Some(Button::Page(_)) => shelf.page + 1 < pages,
            _ => true,
        };
        if !show {
            node.display = Display::None;
            continue;
        }
        if matches!(button, Some(Button::Page(_) | Button::Piece(_) | Button::Category(_) | Button::BuildAdmin)) {
            node.display = Display::Flex;
        }
        match button {
            Some(Button::Category(i)) if !crafting || *i != 1 => {
                node.border = UiRect::bottom(Val::Px(2.));
            }
            Some(Button::Piece(i)) => {
                node.left = Val::Px(7. + stride * *i as f32);
                node.width = Val::Px(stride - 5.);
                node.border = UiRect::all(Val::Px(if crafting && shelf.recipes.get(*i).copied() == shelf.recipe { 2. } else { 1. }));
            }
            _ => {}
        }
        match part {
            Some(Part::Actor) => {
                let mut line = text.unwrap();
                if line.0 != craft.actor { line.0.clone_from(&craft.actor); }
            }
            Some(Part::Switch) => node.left = Val::Px(if shelf.ready_only { 22. } else { 2. }),
            Some(Part::Result) => {
                let mut img = image.unwrap();
                if let Some((handle, tile)) = selected.and_then(|r| icons.item(r.item)) {
                    img.image = handle;
                    img.rect = Some(tile);
                    img.color = Color::WHITE;
                } else { img.color = Color::NONE; }
            }
            Some(Part::Recipe | Part::Ingredients | Part::Progress | Part::Quantity) if crafting => {
                let value = match part {
                    Some(Part::Recipe) => selected.map_or_else(|| "No matching recipes".into(), |r| r.title.clone()),
                    Some(Part::Ingredients) => selected.map_or_else(String::new, |r| r.cost.clone()),
                    Some(Part::Quantity) => craft.qty.to_string(),
                    _ if !craft.status.is_empty() => craft.status.replace('\n', "  "),
                    _ => selected.map_or_else(String::new, |r| if r.ready { "Ready to craft".into() } else { r.reason.clone() }),
                };
                let mut line = text.unwrap();
                if line.0 != value { line.0 = value; }
            }
            Some(Part::CostTooltip) => {
                node.bottom = Val::Px(if crafting || t.game_only { 301. } else { 188. });
                node.display = if let Some((slot, _)) = hover {
                    let bounds = width - 10.;
                    let width = COST_TOOLTIP_WIDTH.min(bounds.max(1.));
                    node.width = Val::Px(width);
                    let rightmost = (bounds - width).max(0.);
                    node.left = Val::Px((7. + stride * slot as f32).min(rightmost));
                    Display::Flex
                } else {
                    Display::None
                };
            }
            Some(Part::CostTitle | Part::CostDetails) => {
                if let Some((slot, key)) = hover {
                    let value = match part {
                        Some(Part::CostTitle) if crafting => cards[slot].title.clone(),
                        _ if crafting => {
                            let r = cards[slot];
                            format!("{}\n{}", r.cost, if r.ready { "Ready to craft" } else { r.reason.as_str() })
                        }
                        Some(Part::CostTitle) => card_name(key).into(),
                        _ => match &stock {
                            Some(stock) => stock_details(key, stock),
                            None => FREE_PLACEMENT.into(),
                        },
                    };
                    let mut line = text.unwrap();
                    if line.0 != value {
                        line.0 = value;
                    }
                }
            }
            Some(Part::Heading) if !crafting => {
                let mut heading: String = if searching {
                    match all.len() {
                        0 => "No matches".into(),
                        1 => "1 match".into(),
                        n => format!("{n} matches"),
                    }
                } else if shelf.category == ITEMS {
                    "Free items".into()
                } else {
                    GROUPINGS[shelf.category].0.into()
                };
                if pages > 1 {
                    heading.push_str(&format!("    {} / {}", shelf.page + 1, pages));
                }
                let mut line = text.unwrap();
                if line.0 != heading {
                    line.0 = heading;
                }
            }
            Some(Part::Name(i)) if *i < keys.len() => {
                let mut font = font.unwrap();
                let size = if crafting { 10.5 } else { 12. };
                if font.font_size != size { font.font_size = size; }
                node.width = Val::Px(stride - 11.);
                node.top = Val::Px(if crafting { 51. } else { 57. });
                let title = if crafting {
                    let card = cards[*i];
                    if card.title.chars().count() > 22 { keys[*i] } else { card.title.as_str() }
                } else { card_name(keys[*i]) };
                let mut line = text.unwrap();
                if line.0 != title {
                    line.0 = title.into();
                }
            }
            Some(Part::Preview(i)) if *i < keys.len() => {
                let mut img = image.unwrap();
                let size = if crafting { 51. } else { 60. };
                node.left = Val::Px((stride - 8. - size) / 2.);
                node.width = Val::Px(size);
                node.height = Val::Px(size);
                let icon = if crafting { icons.item(cards[*i].item) } else { icons.build(keys[*i]) };
                if let Some((handle, tile)) = icon {
                    img.image = handle;
                    img.rect = Some(tile);
                    img.color = if shelf.unavailable[*i] {
                        Color::srgba(0.68, 0.68, 0.68, 0.65)
                    } else { Color::WHITE };
                } else {
                    img.color = Color::NONE;
                }
            }
            _ => {}
        }
    }
}
#[test]
fn build_shelves_include_live_construction_tools() {
    for i in 0..GROUPINGS.len() {
        assert!(!pieces(i).is_empty(), "{}", GROUPINGS[i].0);
    }
    for key in (0..ADMIN_START).flat_map(pieces).filter(|&key| key != "Open wall") {
        assert!(crate::town_pack::book::construction_cost(key)
            .is_some_and(|cost| !cost.is_empty() && cost.iter().all(|&(_, n)| n > 0)), "{key}");
    }
    for key in ["Wall", "Door", "Fence", "Fence Gate", "Window"] {
        assert!(pieces(0).contains(&key));
    }
    assert!(pieces(3).contains(&"Tanning Rack"));
    for kind in ["Bed", "Crafting Bench", "Spinner", "Tanning Rack", "Sawbench"] {
        assert!(pieces(2).contains(&kind), "{kind} missing from Furniture");
    }
}

#[test]
fn admin_shelf_uses_real_pickups_and_leaves_stock_unspent() {
    use crate::{inventory::ROD, town::{Map, Object}};
    let mut map = Map::blank(20);
    let stock = map.colony.stock;
    let keys = pieces(ITEMS);
    assert_eq!(&keys[..3], &["Pickup Bow", "Pickup Fishing rod", "Pickup Fishing bait"]);
    assert_eq!(keys.len(), crate::items::CARDS.len());
    assert!(keys.iter().all(|key| crate::items::pickup(key).is_some()));
    map.place(Object::at(keys[1], 0, 0, 0));
    assert_eq!(map.drops.len(), 1);
    assert_eq!(map.drops[0].loot.item, ROD);
    assert_eq!(map.colony.stock, stock);
}

#[test]
fn build_hover_matches_material_charges() {
    assert_eq!(cost_details("Wall"), "2 Plank\nPaid on completion");
    assert_eq!(
        cost_details("Bench"),
        "3 Plank + 2 Stick\nPaid on completion"
    );
    assert_eq!(cost_details("Rock"), "Admin only");
}
