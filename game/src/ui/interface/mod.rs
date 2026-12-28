#[path = "workspace.rs"]
pub(crate) mod workspace;
use workspace::Pane;
use super::*;
use crate::town::{Town, TownUi};
use crate::town_colony::beds;
#[path = "labels.rs"]
pub(crate) mod labels;
#[path = "snooze.rs"]
pub(crate) mod snooze;

use crate::town_maps::{self, Atlas, ROWS};
use bevy::ui::FocusPolicy;

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::ui::ScrollPosition;

const EDGE: f32 = 20.;
const LEFT: f32 = 284.;
const TOP: f32 = 90.;
const GRID_TOP: f32 = 222.;
const ROW: f32 = 124.;
const GOLD: u32 = 0xd4ae68;
const INK: u32 = 0xf0e8d7;
const MUTED: u32 = 0x9da8a2;
const RULE: u32 = 0x363e38;
const PAPER: u32 = 0x171d1b;
const TILE: u32 = 0x202825;
const BED_ROWS: usize = 6;

fn bed_candidates(t: &Town) -> impl Iterator<Item = (usize, &crate::town_colony::Person)> {
    t.map.objects.iter().enumerate()
        .filter_map(|(i, o)| beds::eligible(o).map(|p| (i, p)))
}

fn selected_bed(t: &Town, edit: &editor::Edit, library: &Library) -> Option<usize> {
    t.selected.filter(|&i| {
        t.tool == "Select" && edit.multi.len() <= 1 && edit.player.is_none()
            && !t.items_open && !t.map.colony.open && !t.map.colony.storage.open
            && !library.maps_open && !library.help_open && !library.panels_open
            && t.map.objects.get(i).is_some_and(beds::is_bed)
    })
}

fn bed_page_count(t: &Town) -> usize {
    bed_candidates(t).count().div_ceil(BED_ROWS).max(1)
}

fn bed_page(t: &Town, library: &Library, bed: usize) -> usize {
    library.bed_roster.filter(|(i, _)| *i == bed)
        .map_or(0, |(_, page)| page.min(bed_page_count(t) - 1))
}

fn change_bed_page(t: &Town, library: &mut Library, bed: usize, next: bool) {
    let page = bed_page(t, library, bed);
    let next_page = if next {
        (page + 1).min(bed_page_count(t) - 1)
    } else {
        page.saturating_sub(1)
    };
    library.bed_roster = Some((bed, next_page));
}

#[cfg(test)]
mod bed_panel_tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use crate::town::{Map, Object};
    use crate::town_colony::Person;

    #[test]
    fn bed_panel_is_independent_of_editor_visibility() {
        let mut world = World::new();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<Font>>();
        world.run_system_once(setup).unwrap();

        let parent = world.query::<(&Popup, &ChildOf)>().iter(&world)
            .find_map(|(popup, parent)| matches!(popup, Popup::BedOwners).then(|| parent.parent()))
            .expect("bed panel exists");
        assert!(world.get::<TownUi>(parent).is_some(), "Game needs the bed panel outside the editor subtree");
    }

    #[test]
    fn selecting_a_bed_exposes_the_entire_resident_roster() {
        let mut town = Town { map: Map::blank(16), tool: "Select".into(), ..default() };
        town.map.objects.push(Object::at("Bed", 0, 0, 0));
        town.map.objects.push(Object::at("Bed", 2, 0, 0));
        for i in 0..=BED_ROWS {
            let mut resident = Object::at("Villager", i as i32, 3, 0);
            resident.person = Some(Box::new(Person::new(&town.map, &resident, i)));
            town.map.objects.push(resident);
        }
        let edit = editor::Edit::default();
        let mut library = Library::default();
        assert_eq!(selected_bed(&town, &edit, &library), None);
        town.selected = Some(0);
        assert_eq!(selected_bed(&town, &edit, &library), Some(0));
        assert_eq!(bed_page_count(&town), 2);
        assert_eq!(bed_page(&town, &library, 0), 0);

        change_bed_page(&town, &mut library, 0, true);
        let page = bed_page(&town, &library, 0);
        let (last_resident, _) = bed_candidates(&town).nth(page * BED_ROWS).unwrap();
        assert!(beds::assign(&mut town.map, 0, Some(last_resident)));
        let owner = beds::owner(&town.map, &town.map.objects[0]).unwrap();
        assert!(std::ptr::eq(owner, town.map.objects[last_resident].person.as_deref().unwrap()));
        assert_eq!(selected_bed(&town, &edit, &library), Some(0));

        town.selected = Some(1);
        assert_eq!(bed_page(&town, &library, 1), 0);
        town.selected = Some(last_resident);
        assert_eq!(selected_bed(&town, &edit, &library), None);
    }
}

fn panel() -> impl Bundle {
    (
        FloatingPanel,
        Interaction::None,
        BackgroundColor(rgb(PAPER)),
        BorderRadius::all(Val::Px(8.)),
        BoxShadow::new(
            Color::srgba(0.12, 0.22, 0.18, 0.24),
            Val::Px(0.),
            Val::Px(3.),
            Val::Px(0.),
            Val::Px(10.),
        ),
    )
}

fn rgb(c: u32) -> Color {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

pub(crate) fn scale(win: &Window) -> f32 {
    (win.width() / 1140.)
        .min(win.height() / 700.)
        .clamp(0.1, 1.)
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x),
        top: Val::Px(y),
        width: Val::Px(w),
        height: Val::Px(h),
        ..default()
    }
}

fn text(s: &str, size: f32, color: u32) -> impl Bundle {
    (
        TownLabel,
        Text::new(s),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(rgb(color)),
        FocusPolicy::Pass,
    )
}

#[derive(Component, Clone, Copy)]
pub enum Action {
    PaintTarget(usize),
    PaintColor(usize),
    PaintFinish(usize),
    HeightSlider(bool),
    TerrainMode(&'static str),
    EditFloor(i32),
    Textures(usize),
    Help,
    Layers,
    Collapse,
    Panels, TogglePane(&'static str),
    Search, ClearSearch, Filter, ResizeCards(i8), Sidebar,
    Section(usize),
    Tab(usize),
    Reseed,
    Wallpaper,
    SurfaceTab(usize),
    Surface(usize, usize),
    Tool(&'static str),
    Command(&'static str),
    BedPage(bool),
    BedOwner(Option<usize>),
    Maps,
    Weather,
    Preset(usize),
    WeatherCycle,
    WeatherMotion,
    Biome(usize),
    Size(i32),
    SizeTrack,
    Seed,
    Density(usize, i32),
    Defaults,
    Slot(usize),
    Name(usize),
    Page(bool),
    NewMap,
    Home,
    Situation(bool),
    BackToMap,
    ResetMap,
    ConfirmReset,
    CancelReset,
    Play,
    SaveMap,
}

fn button(p: &mut ChildSpawnerCommands, node: Node, action: Action, label: &str) {
    p.spawn((
        Button,
        action,
        Node {
            border: UiRect::all(Val::Px(1.)),
            align_items: AlignItems::Center,
            justify_content: if matches!(action,Action::Section(_) | Action::Tab(_) | Action::Wallpaper | Action::Search) && node.position_type==PositionType::Relative {JustifyContent::FlexStart} else {JustifyContent::Center},
            ..node
        },
        BorderRadius::all(Val::Px(5.)),
        BackgroundColor(rgb(TILE)),
        BorderColor(rgb(RULE)),
    ))
    .with_children(|row| {
    let mut caption = row.spawn(text(
        label,
        match action {
            Action::Section(_) if label.len() >= 10 => 11.,
            Action::Tab(_) if label.len() >= 10 => 11.,
            Action::Tab(_) | Action::Wallpaper => 12.,
            _ => 14.,
        },
        INK,
    ));
    match action {
        Action::Search => {caption.insert(Line::Search);},
        Action::Filter => {caption.insert(Line::Filter);},
        Action::Sidebar => {caption.insert(Line::Sidebar);},
        Action::BedOwner(Some(i)) => {caption.insert(Line::BedOwnerName(i));},
        _ => {}
    }
    if matches!(action, Action::Command("Waves")) {
        caption.insert(Line::Waves);
    }
    });
}

#[path = "../../editor/build/categories.rs"]
pub(crate) mod categories;
use categories::{MenuCard, MENU_PAGES, MENU_SECTIONS as SECTIONS, MENU_TERRAIN as TERRAIN_TAB, MENU_WALLPAPER as WALLPAPER};

fn library_section(library:&Library)->usize {
    MENU_PAGES.snapshot()[if library.wallpaper { WALLPAPER } else { library.tab }].section
}

pub(crate) fn card_label(name:&str)->&str {
    match name {
        "Inn" => "Village inn",
        "Tower" => "Watchtower",
        "Shelf" => "Bookcase",
        "Hare" => "Rabbit",
        "Flowers" => "Wildflowers",
        "Chest" => "Oak chest",
        "Bowl" => "Fruit bowl",
        "Lily" => "Lily pad",
        "Keep" => "Stone keep",
        "Pickup Grain" => "Loose grain",
        "Pickup Chest" => "Chest armor",
        _ => card_name(name),
    }
}

pub(crate) fn card_name(name:&str)->&str {
    if name == "Workshop/Game/assets/orchardbed" { return "Orchard blossom bed"; }
    if name == "Workshop/Game/assets/piplet" { return "Piplet"; }
    if name == "Workshop/Game/assets/morel" { return "Mushroom monster"; }
    if name == "Workshop/Game/assets/mossring" { return "Woodland mushroom ring"; }
    if let Some(path)=name.strip_prefix("Workshop/") {
        let mut parts=path.rsplit('/');
        let stem=parts.next().unwrap();
        return if stem=="Scene" {parts.next().unwrap_or(stem)} else {match stem {
            "cat"=>"Ginger cat","goblin"=>"Goblin warrior","scoutbag"=>"Scout pack","trailbag"=>"Trail pack","rangerbag"=>"Ranger pack",
            "porterbag"=>"Porter pack","backpack"=>"Backpack","beltbag"=>"Waist pack",
            "watercup"=>"Water cup","jewelcase"=>"Jewelry box","pixchest"=>"Oak chest",
            "bedroll"=>"Bedroll","torch"=>"Torch","canteen"=>"Canteen",_=>stem
        }};
    }
    name.strip_prefix("Pickup ").unwrap_or(name)
}

#[derive(Component)]
pub(crate) struct ToolbarIcon;
#[derive(Component)]
pub struct TownLabel;
#[derive(Resource)]
pub struct TownTypeface(Handle<Font>);
#[derive(Component)]
pub struct FloatingPanel;
#[derive(Component)]
pub(crate) struct UseLine;
pub(crate) fn use_lines(mut lines:Query<(&Text,&mut Node),With<UseLine>>){
    for (label,mut node) in &mut lines{
        node.display=if label.0.is_empty(){Display::None}else{Display::Flex};
    }
}
#[derive(Component)]
pub struct LibraryShell;
#[derive(Component)]
pub struct LibraryBody;

fn icon(atlas: &Handle<Image>, index: usize) -> impl Bundle {
    let x = index as f32 * 48.;
    (
        ToolbarIcon,
        ImageNode {
            image: atlas.clone(),
            rect: Some(Rect::new(x, 0., x + 48., 48.)),
            color: rgb(INK),
            ..default()
        },
        Node {
            width: Val::Px(19.),
            height: Val::Px(19.),
            ..default()
        },
        FocusPolicy::Pass,
    )
}
fn tool(
    p: &mut ChildSpawnerCommands,
    atlas: &Handle<Image>,
    node: Node,
    action: Action,
    index: usize,
    label: &str,
) {
    p.spawn((
        Button,
        action,
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(6.),
            border:UiRect::all(Val::Px(1.)),
            ..node
        },
        BorderRadius::all(Val::Px(5.)),
        BackgroundColor(rgb(PAPER)),
        BorderColor(rgb(PAPER)),
    ))
    .with_children(|b| {
        b.spawn(icon(atlas, index));
        if !label.is_empty() {
            b.spawn(text(label, 14., INK));
        }
    });
}
fn center(bottom: f32, width: f32, h: f32) -> Node {
    Node {
        left: Val::Percent(50.),
        margin: UiRect::left(Val::Px(-width / 2.)),
        top: Val::Auto,
        bottom: Val::Px(bottom),
        ..rect(0., 0., width, h)
    }
}
fn corner(bottom: f32, w: f32, h: f32) -> Node {
    Node {
        left: Val::Auto,
        right: Val::Px(EDGE),
        top: Val::Auto,
        bottom: Val::Px(bottom),
        ..rect(0., 0., w, h)
    }
}

#[derive(Component)]
pub struct Thumbnail(&'static str);

#[derive(Resource, Default)]
pub struct Library {
    desk: workspace::Desk,
    pub moving_panel: bool,
    alt_held: bool,
    collapsed: bool,
    clearing_restore: Option<bool>,
    tab: usize,
    catalog_revision: u64,
    query: String,
    pub(crate) typing: bool,
    filter: usize,
    zoom: i8,
    narrow: bool,
    folded: bool,
    wallpaper: bool,
    surface_tab: usize,
    surface_choice: Option<(usize, usize)>,
    bed_roster: Option<(usize, usize)>,
    pub panels_open: bool,
    pub help_open: bool,
    pub layers_open: bool,
    pub maps_open: bool,
    pub weather_open: bool,
    weather_capture: bool,
    cycle: bool,
    cycle_stage: usize,
    cycle_elapsed: f32,
    weather_drag: Option<usize>,
    editing_seed: bool,
    replace_seed: bool,
    atlas: Atlas,
}

#[derive(Component)]
pub struct MapPanel;
#[derive(Component)]
pub enum Popup {
    FenceUpgrade,
    FenceGate,
    RemoveProp,
    Categories(usize),
    BedOwners,
    BedOwnerRow(usize),
    WindowActions,
    Recovery, RecoveryFill, Search, SearchFill, Fishing, Tension, Landed,
    Editor,
    Walking,
    ArenaHud,
    ArenaPip(usize, usize),
    Creating,
    CurrentMap,
    Chosen(bool),
    Browser,
    Overview,
    Launch,
    Valley,
    Situation,
    Clearing,
    MapSize,
    Generated,
    MapRow(usize),
    PaintPanel,
    Handle(usize),
    RoofBadge,
    CornerBadge,
    Terrain,
    Thumb(bool),
    Help,
    Layers,
}

#[derive(Component)]
pub struct Gauge(usize);
#[derive(Component)]
pub enum Page { Navigation, Results }
#[derive(Component)]
pub enum Line {
    Waves,
    PanePrevious,
    PaneAction,
    PaneHint,
    Walk,
    ArenaKills,
    Clock,
    MapName(usize),
    Saved(usize),
    MapTitle,
    Subtitle(usize),
    SaveCount,
    Status,
    Play,
    Page,
    PaintStatus,
    BrushWidth,
    LevelHandle,
    Dimensions,
    HeightLabel(bool),
    Zoom,
    Info,
    BedOwnerStatus,
    BedOwnerName(usize),
    BedOwnerPage,
    Hint,
    Floor,
    Notice,
    ScrollHint, Search, Filter, Sidebar, ThumbSize,
    SurfaceHint,
    Size,
    Seed,
    Density(usize),
    Weather(usize),
}
#[derive(Component, PartialEq, Clone, Copy)]
pub enum Context {
    Fence,
    Corner,
    Section,
    Wall,
    Fixture,
    Window,
    Group,
    World,
    Building,
    Stove,
    Villager,
    Bed,
    Prop,
    Terrain,
    Default,
}

#[derive(Component)]
pub struct FloorPicker(i32);
#[derive(Component)]
pub struct DragThumbnail;

fn roof_options(row: &mut ChildSpawnerCommands, x: f32) {
    row.spawn((text("Roof", 13., MUTED), rect(x, 15., 38., 20.)));
    for (k, label) in ["Hip", "Gable", "Flat", "Terrace"].into_iter().enumerate() {
        button(
            row,
            rect(x + 39. + 59. * k as f32, 7., 58., 34.),
            Action::Command(label),
            label,
        );
    }
}

fn building_controls(root: &mut ChildSpawnerCommands, atlas: &Handle<Image>) {
    // Separate the floor/roof controls from the selected object's actions.
    root.spawn((Pane::new("building"),
        Context::Building,
        center(EDGE, 540., 160.),
        FocusPolicy::Pass,
    ))
    .with_children(|dock| {
        dock.spawn((rect(0., 0., 540., 48.), panel()))
            .with_children(|row| {
                row.spawn((text("Floor", 13., MUTED), rect(13., 15., 42., 20.)));
                for level in 0..16 {
                    row.spawn((
                        FloorPicker(level),
                        rect(54., 7., 32., 34.),
                        FocusPolicy::Pass,
                    ))
                    .with_children(|slot| {
                        button(
                            slot,
                            rect(0., 0., 32., 34.),
                            Action::EditFloor(level),
                            &(level + 1).to_string(),
                        );
                    });
                }
                roof_options(row, 258.);
            });
        dock.spawn((rect(0., 56., 540., 48.), panel()))
            .with_children(|row| {
                let mut x = 6.;
                for (cmd, label, w) in [
                    ("Inside", "Inside", 57.),
                    ("Contents", "Contents", 72.),
                    ("Posts", "Posts", 57.),
                    ("Down", "Remove floor", 98.),
                    ("Up", "Add floor", 74.),
                    ("Width-", "W -", 38.),
                    ("Width+", "W +", 38.),
                    ("Depth-", "D -", 38.),
                    ("Depth+", "D +", 38.),
                ] {
                    button(row, rect(x, 6., w, 36.), Action::Command(cmd), label);
                    x += w + 2.;
                }
            });
        dock.spawn((rect(0., 112., 540., 48.), panel()))
            .with_children(|row| {
                row.spawn((Line::Info, text("", 14., INK), rect(14., 15., 139., 23.)));
                tool(
                    row,
                    atlas,
                    rect(155., 6., 36., 36.),
                    Action::Textures(0),
                    27,
                    "",
                );
                for (i, cmd) in ["Finish", "Color", "Smoke"].into_iter().enumerate() {
                    button(
                        row,
                        rect(193. + 55. * i as f32, 6., 54., 36.),
                        Action::Command(cmd),
                        cmd,
                    );
                }
                for (i, cmd) in ["Rotate", "Copy", "Paste", "Delete"]
                    .into_iter()
                    .enumerate()
                {
                    tool(
                        row,
                        atlas,
                        rect(359. + 35. * i as f32, 6., 34., 36.),
                        Action::Command(cmd),
                        22 + i,
                        "",
                    );
                }
                button(
                    row,
                    rect(501., 6., 32., 36.),
                    Action::Command("Deselect"),
                    "×",
                );
            });
    });

    for (ctx, actions) in [
        (
            Context::Corner,
            &[
                ("Corner", "Next shape · Y", 130.),
                ("Whole", "Whole building", 130.),
            ][..],
        ),
        (
            Context::Section,
            &[
                ("Up", "Raise", 71.),
                ("Down", "Lower", 71.),
                ("Whole", "Whole building", 129.),
            ][..],
        ),
        (
            Context::Window,
            &[
                ("WindowClosed", "Closed", 55.),
                ("WindowOpen", "Open", 48.),
                ("Curtains", "Curtains", 70.),
                ("Whole", "Building", 70.),
                ("Delete", "Delete", 55.),
            ][..],
        ),
        (
            Context::Fixture,
            &[
                ("Whole", "Select building", 132.),
                ("Delete", "Delete", 71.),
            ][..],
        ),
        (
            Context::Fence,
            &[
                ("UpgradeFence", "Upgrade to gate", 132.),
                ("Copy", "Copy", 58.),
                ("Delete", "Delete", 62.),
            ][..],
        ),
        (
            Context::Wall,
            &[
                ("AllWalls", "All walls", 94.),
                ("Copy", "Copy", 64.),
                ("Delete", "Delete", 71.),
            ][..],
        ),
        (
            Context::World, &[("Delete", "Delete", 71.)][..],
        ),
        (
            Context::Group,
            &[
                ("Copy", "Copy group", 104.),
                ("Delete", "Delete group", 110.),
            ][..],
        ),
    ] {
        let section = ctx == Context::Section;
        root.spawn((Pane::new("context"),
            ctx,
            center(EDGE, 500., if section { 104. } else { 48. }),
            FocusPolicy::Pass,
        ))
        .with_children(|dock| {
            if section {
                dock.spawn((rect(102., 0., 296., 48.), panel()))
                    .with_children(|row| roof_options(row, 13.));
            }
            dock.spawn((rect(0., if section { 56. } else { 0. }, 500., 48.), panel()))
                .with_children(|row| {
                    row.spawn((Line::Info, text("", 14., INK), rect(14., 15., 168., 22.)));
                    let mut x = 455. - actions.iter().map(|(_, _, w)| w + 3.).sum::<f32>();
                    for &(cmd, label, w) in actions {
                        button(row, rect(x, 6., w, 36.), Action::Command(cmd), label);
                        x += w + 3.;
                    }
                    button(
                        row,
                        rect(461., 6., 32., 36.),
                        Action::Command("Deselect"),
                        "×",
                    );
                });
        });
    }
}

fn scene_badges(root: &mut ChildSpawnerCommands, atlas: &Handle<Image>) {
    for (k, cmd) in ["Handle 0", "Handle 1", "Handle 2", "Handle 3", "Handle 4"]
        .into_iter()
        .enumerate()
    {
        let (w, h) = if k == 4 { (110., 34.) } else { (26., 26.) };
        root.spawn((
            Popup::Handle(k),
            Button,
            Action::Command(cmd),
            FloatingPanel,
            Node {
                display: Display::None,
                border: UiRect::all(Val::Px(2.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..rect(0., 0., w, h)
            },
            BorderRadius::all(Val::Px(17.)),
            BackgroundColor(rgb(GOLD)),
            BorderColor(Color::WHITE),
            BoxShadow::new(
                Color::srgba(0., 0., 0., 0.3),
                Val::Px(0.),
                Val::Px(2.),
                Val::Px(0.),
                Val::Px(5.),
            ),
        ))
        .with_children(|button| {
            if k == 4 {
                button
                    .spawn((
                        Node {
                            width: Val::Px(22.),
                            height: Val::Px(22.),
                            ..default()
                        },
                        FocusPolicy::Pass,
                    ))
                    .with_children(|arrows| {
                        for (i, top) in [(14, -3.), (15, 7.)] {
                            let x = i as f32 * 48.;
                            arrows.spawn((
                                rect(1., top, 18., 18.),
                                ImageNode {
                                    image: atlas.clone(),
                                    rect: Some(Rect::new(x, 0., x + 48., 48.)),
                                    ..default()
                                },
                                FocusPolicy::Pass,
                            ));
                        }
                    });
                button.spawn((Line::LevelHandle, text("", 13., 0xffffff)));
            } else {
                button.spawn(text("‹ ›", 18., 0xffffff));
            }
        });
    }
    root.spawn((Popup::RoofBadge, rect(0., 0., 58., 100.), FocusPolicy::Pass))
        .with_children(|row| {
            for (cmd, index, y) in [("Up", 14, 0.), ("Down", 15, 66.)] {
                row.spawn((rect(12., y, 34., 34.), panel()))
                    .with_children(|p| {
                        tool(
                            p,
                            atlas,
                            rect(0., 0., 34., 34.),
                            Action::Command(cmd),
                            index,
                            "",
                        );
                    });
            }
            row.spawn((
                Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..rect(0., 38., 58., 24.)
                },
                BackgroundColor(rgb(TILE)),
                BorderRadius::all(Val::Px(5.)),
                FocusPolicy::Pass,
            ))
            .with_child((Line::Dimensions, text("", 13., 0xffffff)));
        });
    root.spawn((Popup::CornerBadge, rect(0., 0., 104., 38.), panel()))
        .with_children(|p| {
            button(
                p,
                rect(2., 2., 100., 34.),
                Action::Command("Corner"),
                "Next shape",
            );
        });
}

fn paint_panel(root: &mut ChildSpawnerCommands) {
    root.spawn((Pane::new("paint"),
        Popup::PaintPanel,
        Node {
            left: Val::Percent(50.),
            margin: UiRect::left(Val::Px(20.)),
            ..rect(0., 86., 284., 419.)
        },
        panel(),
        ZIndex(2),
    ))
    .with_children(|p| {
        p.spawn((text("Paint", 18., INK), rect(15., 12., 200., 28.)));
        button(p, rect(238., 8., 32., 29.), Action::Tool("Select"), "×");
        for (i, label) in ["Auto", "Walls", "Roof", "Props", "Bucket", "Ground"]
            .into_iter()
            .enumerate()
        {
            button(
                p,
                rect(
                    13. + 87. * (i % 3) as f32,
                    45. + 33. * (i / 3) as f32,
                    84.,
                    31.,
                ),
                Action::PaintTarget(i),
                label,
            );
        }
        p.spawn((
            Line::BrushWidth,
            text("", 14., INK),
            rect(15., 122., 165., 24.),
        ));
        button(
            p,
            rect(192., 115., 38., 31.),
            Action::Command("Brush-"),
            "−",
        );
        button(
            p,
            rect(234., 115., 37., 31.),
            Action::Command("Brush+"),
            "+",
        );
        p.spawn((
            Line::PaintStatus,
            text("", 13., MUTED),
            rect(15., 151., 254., 40.),
        ));
        for i in 1..town::COLORS.len() {
            p.spawn((
                Button,
                Action::PaintColor(i),
                Node {
                    border: UiRect::all(Val::Px(3.)),
                    ..rect(13. + 32.6 * (i - 1) as f32, 195., 30., 30.)
                },
                BackgroundColor(rgb(town::COLORS[i])),
                BorderColor(rgb(PAPER)),
                BorderRadius::all(Val::Px(8.)),
            ))
            .with_child(text("", 1., INK));
        }
        p.spawn((text("Wall finish", 14., INK), rect(15., 236., 200., 24.)));
        for i in 0..12 {
            p.spawn((
                Button,
                Action::PaintFinish(i),
                Node {
                    border: UiRect::all(Val::Px(2.)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..rect(
                        13. + 43.4 * (i % 6) as f32,
                        260. + 44. * (i / 6) as f32,
                        40.,
                        40.,
                    )
                },
                BackgroundColor(rgb(TILE)),
                BorderColor(rgb(RULE)),
                BorderRadius::all(Val::Px(5.)),
            ))
            .with_child((
                Swatch(i),
                ImageNode::default(),
                Node {
                    width: Val::Px(32.),
                    height: Val::Px(32.),
                    ..default()
                },
                BorderRadius::all(Val::Px(6.)),
                FocusPolicy::Pass,
            ));
        }
        button(
            p,
            rect(14., 354., 121., 31.),
            Action::PaintColor(0),
            "Original color",
        );
        button(
            p,
            rect(140., 354., 131., 31.),
            Action::PaintFinish(12),
            "Original finish",
        );
        p.spawn((
            text("Middle-click to sample a surface", 12., MUTED),
            rect(19., 392., 254., 22.),
        ));
    });
}
fn terrain_panel(root: &mut ChildSpawnerCommands) {
    root.spawn((Pane::new("terrain"),
        Popup::Terrain,
        Node {
            top: Val::Px(86.),
            bottom: Val::Auto,
            left: Val::Percent(50.),
            margin: UiRect::left(Val::Px(99.)),
            ..rect(0., 0., 274., 221.)
        },
        panel(),
        ZIndex(2),
    ))
    .with_children(|p| {
        p.spawn((text("Terrain", 17., INK), rect(15., 12., 130., 25.)));
        button(p, rect(229., 7., 34., 30.), Action::Tool("Select"), "×");
        for (k, label) in ["Raise", "Dig", "Flatten"].into_iter().enumerate() {
            button(
                p,
                rect(13. + 83. * k as f32, 42., 81., 34.),
                Action::TerrainMode(label),
                label,
            );
        }
        for (height, y) in [(false, 86.), (true, 138.)] {
            p.spawn((
                text(if height { "Height step" } else { "Brush width" }, 14., INK),
                rect(14., y, 135., 21.),
            ));
            p.spawn((
                Line::HeightLabel(height),
                text("", 14., GOLD),
                rect(163., y, 96., 21.),
                TextLayout::new_with_justify(JustifyText::Right),
            ));
            p.spawn((
                Action::HeightSlider(height),
                rect(18., y + 19., 238., 26.),
                bevy::ui::RelativeCursorPosition::default(),
                Interaction::None,
                FocusPolicy::Block,
            ))
            .with_children(|track| {
                track.spawn((
                    Node { width: Val::Percent(100.), ..rect(0., 11., 238., 5.) },
                    BackgroundColor(rgb(RULE)),
                    BorderRadius::all(Val::Px(4.)),
                    FocusPolicy::Pass,
                ));
                track.spawn((
                    Popup::Thumb(height),
                    rect(-7., 6., 15., 15.),
                    BackgroundColor(rgb(GOLD)),
                    BorderRadius::all(Val::Px(8.)),
                    FocusPolicy::Pass,
                ));
            });
        }
        p.spawn((
            text("Alt + scroll to resize the brush", 12., MUTED),
            rect(14., 192., 244., 21.),
        ));
    });
}

const RECOVERY_WIDTH: f32 = 108.;
const RECOVERY_BOTTOM: f32 = 88.;
const RECOVERY_HEIGHT: f32 = 18.;
const ACTIONS_BOTTOM: f32 = RECOVERY_BOTTOM + RECOVERY_HEIGHT + 20.;

fn recovery_width(swing: f32) -> Option<f32> {
    (swing > 0.).then(|| RECOVERY_WIDTH * (1. - swing).max(0.))
}

#[test]
fn recovery_tracks_swing_until_ready() {
    assert_eq!(recovery_width(1.), Some(0.));
    assert_eq!(recovery_width(0.5), Some(54.));
    assert_eq!(recovery_width(0.), None);
}

fn arena_hud(root: &mut ChildSpawnerCommands, images: &mut Assets<Image>) {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    // Two pixels per texel at native HUD scale. Empty slots retain the silhouette.
    let apple = [
        "....s..gg.", "....sggg..", "..rrrsrr..", ".raarrrro.",
        "rawwrrrrro", "rarrrrrrro", "rrrrrrrroo", ".rrrrrroo.",
        ".orrrrooo.", "..ooo.oo..",
    ];
    let drop = [
        "....bb....", "....hb....", "...hhbb...", "..hhbbbb..",
        "..hwbbbd..", ".hwwbbbbd.", ".hwbbbbbd.", ".hbbbbbbd.",
        "..bbbddd..", "...dddd...",
    ];
    let mut icon = |rows: [&str; 10]| {
        let pixels = rows.iter().flat_map(|row| row.bytes()).flat_map(|pixel| match pixel {
            b's' => [205, 141, 72, 255],
            b'g' => [151, 213, 84, 255],
            b'r' => [251, 83, 58, 255],
            b'o' => [181, 43, 48, 255],
            b'b' => [53, 174, 255, 255],
            b'd' => [40, 100, 201, 255],
            b'a' => [255, 158, 96, 255],
            b'h' => [117, 224, 255, 255],
            b'w' => [255, 248, 223, 255],
            _ => [0; 4],
        }).collect();
        let mut image = Image::new(Extent3d { width: 10, height: 10, ..default() },
            TextureDimension::D2, pixels, TextureFormat::Rgba8UnormSrgb, default());
        image.sampler = bevy::image::ImageSampler::nearest();
        images.add(image)
    };
    root.spawn((
        Popup::ArenaHud,
        Node { display: Display::None, ..center(6., 560., 32.) },
        BackgroundColor(Color::srgba_u8(18, 25, 28, 238)),
        BorderRadius::all(Val::Px(8.)), FocusPolicy::Pass,
    )).with_children(|bar| {
        bar.spawn((Line::ArenaKills, text("", 16., INK),
            TextLayout::new_with_justify(JustifyText::Center), rect(225., 6., 110., 22.)));
        for (need, image, x) in [(0, icon(apple), 8.), (1, icon(drop), 334.)] {
            for i in 0..10 {
                let slot = if need == 0 { 9 - i } else { i };
                bar.spawn((
                    rect(x + slot as f32 * 22., 6., 20., 20.),
                    ImageNode { color: Color::srgba(1., 1., 1., 0.24), ..ImageNode::new(image.clone()) },
                    FocusPolicy::Pass,
                )).with_children(|cell| {
                    // Clip the full-size sprite from above so partial icons never stretch.
                    let anchored = Node { top: Val::Auto, bottom: Val::Px(0.), ..rect(0., 0., 20., 20.) };
                    cell.spawn((Popup::ArenaPip(need, i), FocusPolicy::Pass,
                        Node { overflow: Overflow::clip(), ..anchored.clone() }))
                        .with_child((ImageNode::new(image.clone()), anchored, FocusPolicy::Pass));
                });
            }
        }
    });
}

fn recovery_meter(root: &mut ChildSpawnerCommands) {
    let white = Color::srgba(1., 1., 1., 0.62);
    root.spawn((
        Popup::Recovery,
        Node { display: Display::None, ..center(RECOVERY_BOTTOM, 128., RECOVERY_HEIGHT) },
        FocusPolicy::Pass,
    )).with_children(|meter| {
        // Pixel bolt avoids a dependency on symbol coverage in the UI font.
        for (row, (x, w)) in [(4, 3), (3, 3), (2, 4), (1, 4), (0, 7),
                              (2, 4), (2, 3), (1, 3), (1, 2)].into_iter().enumerate() {
            meter.spawn((
                rect(2. * x as f32, 2. * row as f32, 2. * w as f32, 2.),
                BackgroundColor(white),
                FocusPolicy::Pass,
            ));
        }
        meter.spawn((
            rect(20., 6., RECOVERY_WIDTH, 6.),
            BackgroundColor(Color::srgba(1., 1., 1., 0.18)),
            BorderRadius::MAX,
            FocusPolicy::Pass,
        )).with_children(|track| {
            track.spawn((
                Popup::RecoveryFill,
                rect(0., 0., 0., 6.),
                BackgroundColor(white),
                BorderRadius::MAX,
                FocusPolicy::Pass,
            ));
        });
    });
}

fn build_library_body(side: &mut ChildSpawnerCommands) {
    let pages = MENU_PAGES.snapshot();
    let right = |x, w| Node { left: Val::Auto, right: Val::Px(x), ..rect(0., 11., w, 31.) };
    button(side, rect(191.,11.,104.,31.), Action::Sidebar, "");
    button(side, Node {width:Val::Auto, right:Val::Px(335.), overflow:Overflow::clip(),
        ..rect(306.,11.,0.,31.)}, Action::Search, "");
    button(side, right(298.,32.), Action::ClearSearch, "×");
    button(side, right(181.,108.), Action::Filter, "");
    button(side, right(144.,32.), Action::ResizeCards(-1), "−");
    side.spawn((Line::ThumbSize, text("",13.,MUTED),Node{top:Val::Px(18.),..right(99.,40.)},TextLayout::new_with_justify(JustifyText::Center)));
    button(side, right(65.,32.), Action::ResizeCards(1), "+");
    side.spawn((Node{width:Val::Percent(100.),..rect(0.,51.,0.,1.)},BackgroundColor(rgb(RULE))));
    side.spawn((Page::Navigation,Node{height:Val::Auto,bottom:Val::Px(6.),overflow:Overflow::scroll_y(),
        flex_direction:FlexDirection::Column, ..rect(8.,58.,176.,0.)},ScrollPosition::default()))
        .with_children(|nav| {
        let row = |indent| Node{width:Val::Px(170.-indent),height:Val::Px(26.),flex_shrink:0.,
            margin:UiRect{left:Val::Px(indent),bottom:Val::Px(2.),..default()},
            padding:UiRect::left(Val::Px(10.)),..default()};
        for (i,label) in SECTIONS.iter().enumerate() {
            let tabs = categories::menu_tabs(i).collect::<Vec<_>>();
            if tabs.is_empty(){continue}
            let label = if *label=="Furniture & fixtures" {"Furnishings"} else {label};
            button(nav,row(0.),Action::Section(i), &format!("›   {label}"));
            nav.spawn((Popup::Categories(i),Node{flex_direction:FlexDirection::Column,flex_shrink:0.,..default()}))
                .with_children(|panel| for k in tabs {
                    button(panel,row(18.),if k==WALLPAPER {Action::Wallpaper} else {Action::Tab(k)},pages[k].title);
                });
        }
    });
    surfaces(side);
    side.spawn((Line::ScrollHint,text("",12.,MUTED),Node{top:Val::Auto,bottom:Val::Px(5.),
        right:Val::Px(14.),width:Val::Auto,..rect(190.,0.,0.,18.)},
        TextLayout::new_with_justify(JustifyText::Center)));
    side.spawn((Page::Results,Node{height:Val::Auto,bottom:Val::Px(27.),overflow:Overflow::scroll_y(),
            ..rect(194.,60.,232.,0.)},ScrollPosition::default(),FocusPolicy::Pass))
        .with_children(|shelf| {
        for (k,page) in pages.iter().enumerate() {
            for (index, &card) in page.cards.iter().enumerate() {
                if let MenuCard::Variants(key, family) = card {
                    let total=pages[family].cards.len();
                    shelf.spawn((Button,Action::Tab(family),workspace::Card::new(k,index,key,page),
                        Node{align_items:AlignItems::Center,justify_content:JustifyContent::Center,
                            border:UiRect::all(Val::Px(1.)),..rect(0.,0.,34.,21.)},
                        ZIndex(1),BorderRadius::all(Val::Px(4.)),BackgroundColor(rgb(PAPER)),BorderColor(rgb(RULE))))
                        .with_child(text(&format!("{total} ›"),12.,GOLD));
                    continue;
                }
                let (name, action, caption) = match card {
                    MenuCard::Asset(key) => (key, Action::Tool(key), None),
                    MenuCard::Variants(..) => unreachable!(),
                    MenuCard::Back(key, tab) => (key, Action::Tab(tab), Some("Back to family")),
                };
                shelf
                    .spawn((
                        Button,
                        action,
                        workspace::Card::new(k, index, name, page),
                        Node {
                            border: UiRect::all(Val::Px(1.)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            flex_direction: FlexDirection::Column,
                            overflow: Overflow::clip(),
                            row_gap: Val::Px(1.),
                            ..rect(
                                121. * (index % 2) as f32,
                                ROW * (index / 2) as f32,
                                111.,
                                ROW - 8.,
                            )
                        },
                        BackgroundColor(rgb(TILE)),
                        BorderColor(rgb(RULE)),
                        BorderRadius::all(Val::Px(5.)),
                    ))
                    .with_children(|tile| {
                        let kind = if caption.is_some() {
                            caption
                        } else if crate::capabilities::variant_of(name).is_some() {
                            Some("Variant")
                        } else if name.starts_with("Workshop/") {
                            Some("Scenery")
                        } else if items::pickup(name).is_some() {
                            Some("Pickup")
                        } else {
                            None
                        };
                        let size = (if kind.is_some() { 66. } else { 88. })
                            * crate::templates::number(name, "icon_scale", 1.);
                        tile.spawn((
                            Thumbnail(name),
                            ImageNode {
                                color: Color::NONE,
                                ..default()
                            },
                            Node {
                                width: Val::Px(size),
                                height: Val::Px(size),
                                ..default()
                            },
                            FocusPolicy::Pass,
                        ));
                        let title = crate::vault::label(name).or_else(|| crate::templates::title(name))
                            .or_else(|| crate::capabilities::display(name))
                            .unwrap_or_else(|| card_label(name));
                        let mut title=title.replace('_'," ");
                        if let Some(first)=title.get_mut(..1) {first.make_ascii_uppercase();}
                        tile.spawn(text(&title, if title.len() > 15 { 10. } else { 13. }, INK))
                            .insert(TextLayout::new_with_justify(JustifyText::Center));
                        if let Some(kind) = kind {
                            tile.spawn(text(kind, 11., MUTED));
                        }
                    });
            }
        }
    });
}

fn matching_tab(old: &categories::MenuPage, pages: &[categories::MenuPage]) -> usize {
    let family = |page: &categories::MenuPage| match page.cards.first() {
        Some(MenuCard::Back(parent, _)) => Some(*parent),
        _ => None,
    };
    pages
        .iter()
        .position(|page| {
            page.section == old.section && page.title == old.title && family(page) == family(old)
        })
        .or_else(|| pages.iter().position(|p|p.visible && p.section==old.section && p.title==old.title))
        .unwrap_or(0)
}
#[test]
fn build_tab_tracks_variant_family_across_catalog_changes(){
    let make=|key| categories::MenuPage{section:0,title:"Animals",visible:false,cards:vec![MenuCard::Back(key,0)]};
    assert_eq!(matching_tab(&make("Hare"),&[make("Bird"),make("Hare")]),1);
}
pub(crate) fn reload_catalog(world:&mut World){
    let old_pages=MENU_PAGES.snapshot();
    categories::GROUPS.reload();
    MENU_PAGES.reload();
    let pages=MENU_PAGES.snapshot();
    if let Some(mut library)=world.get_resource_mut::<Library>(){
        library.tab=old_pages.get(library.tab).map_or(0,|old|matching_tab(old,&pages));
        library.catalog_revision=library.catalog_revision.wrapping_add(1);
    }
    let assets=workshop::LIBRARY.snapshot();
    let contains=|key:&str| assets.iter().any(|(name,_)|name==key);
    let mut removed_tool=false;
    if let Some(mut town)=world.get_resource_mut::<Town>(){
        if town.tool.starts_with("Workshop/") && !contains(&town.tool){
            town.tool="Select".into();
            removed_tool=true;
        }
        if town.command.as_deref()
        .is_some_and(|key| key.starts_with("Workshop/") && !contains(key))
        {
            town.command = None;
        }
    }

    if removed_tool && let Some(mut edit) = world.get_resource_mut::<crate::editor::Edit>() {
        edit.library_drag = false;
    }

    let bodies: Vec<_> = world
        .query_filtered::<Entity, With<LibraryBody>>()
        .iter(world)
        .collect();
    for body in bodies {
        world.entity_mut(body).despawn_related::<Children>();
        world
            .commands()
            .entity(body)
            .with_children(build_library_body);
    }
    world.flush();
}

pub fn setup(mut c: Commands, mut images: ResMut<Assets<Image>>, mut fonts: ResMut<Assets<Font>>) {
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    let atlas = images.add(
        Image::from_buffer(
            include_bytes!("../../../assets/icons/ui/town-actions.png"),
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::linear(),
            default(),
        )
        .unwrap(),
    );
    c.insert_resource(TownTypeface(fonts.add(
        Font::try_from_bytes(include_bytes!("../../../assets/icons/ui/town-type.ttf").to_vec()).unwrap(),
    )));
    let tab=categories::menu_tabs(0).find(|&k|MENU_PAGES.snapshot()[k].title=="Animals").unwrap_or(0);
    c.insert_resource(Library{tab,..default()});
    c.spawn((
        TownUi,
        Visibility::Hidden,
        GlobalZIndex(100),
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            ..default()
        },
        FocusPolicy::Pass,
    ))
    .with_children(|root| {
        root.spawn((
            Popup::Walking,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(20.),
                top: Val::Px(20.),
                width: Val::Px(156.),
                height: Val::Px(48.),
                ..default()
            },
            BackgroundColor(rgb(PAPER)),
            BorderRadius::all(Val::Px(8.)),
            FocusPolicy::Pass,
        ))
        .with_children(|p| {
            for k in 0..=12 {
                let (x, y) = orbit(k as f32 / 12.);
                p.spawn((
                    rect(x - 1., y - 1., 2., 2.),
                    BackgroundColor(rgb(0x889ba9)),
                    BorderRadius::MAX,
                    FocusPolicy::Pass,
                ));
            }
            p.spawn((
                SkyDot(false),
                rect(0., 0., 13., 13.),
                BackgroundColor(rgb(GOLD)),
                BorderRadius::MAX,
                FocusPolicy::Pass,
            ));
            p.spawn((
                SkyDot(true),
                rect(0., 0., 11., 11.),
                BackgroundColor(rgb(PAPER)),
                BorderRadius::MAX,
                FocusPolicy::Pass,
            ));
            p.spawn((Line::Clock, text("", 18., INK), rect(91., 12., 64., 26.)));
        });
        root.spawn((
            Popup::WindowActions,
            Node { height:Val::Auto,flex_direction:FlexDirection::Column,align_items:AlignItems::Center,row_gap:Val::Px(4.),..center(ACTIONS_BOTTOM,210.,0.) },
            FocusPolicy::Pass,
        ))
        .with_children(|p| {
            for (line, active) in [
                (Line::PanePrevious, false),
                (Line::PaneAction, true),
                (Line::PaneHint, false),
            ] {
                p.spawn((
                    line,
                    text(
                        "",
                        if active { 18. } else { 14. },
                        if active { GOLD } else { INK },
                    ),
                    TextLayout::new_with_justify(JustifyText::Center),
                    BackgroundColor(if active {Color::srgba_u8(20,33,41,245)} else {Color::srgba_u8(20,33,41,202)}),
                    BorderRadius::all(Val::Px(8.)),
                    Node{padding:UiRect::axes(Val::Px(12.),Val::Px(5.)),..default()},
                    UseLine,
                ));
            }
        });
        arena_hud(root, &mut images);
        recovery_meter(root);
        root.spawn((
            Popup::Search,
            Node { display: Display::None, ..center(ACTIONS_BOTTOM - 17., 184., 12.) },
            BackgroundColor(Color::srgba_u8(20, 33, 41, 245)),
            BorderRadius::MAX, FocusPolicy::Pass,
        )).with_children(|bar| {
            bar.spawn((Popup::SearchFill, rect(3., 3., 0., 6.),
                BackgroundColor(rgb(GOLD)), BorderRadius::MAX, FocusPolicy::Pass));
        });
        root.spawn((
            Popup::Fishing,
            Node { display: Display::None, top: Val::Px(18.), bottom: Val::Auto, ..center(0., 228., 44.) },
            BackgroundColor(Color::srgba_u8(20,33,41,246)), BorderRadius::all(Val::Px(9.)), FocusPolicy::Pass,
        )).with_children(|bar| {
            bar.spawn((rect(14., 11., 200., 12.), BackgroundColor(Color::srgb_u8(255,64,58)), FocusPolicy::Pass));
            bar.spawn((rect(14., 11., 164., 12.), BackgroundColor(Color::srgb_u8(255,174,68)), FocusPolicy::Pass));
            bar.spawn((rect(14., 11., 120., 12.), BackgroundColor(Color::srgb_u8(66,175,123)), FocusPolicy::Pass));
            bar.spawn((Popup::Tension, rect(0., 7., 4., 20.), BackgroundColor(Color::WHITE), FocusPolicy::Pass));
            bar.spawn((rect(14., 32., 200., 6.), BackgroundColor(Color::srgb_u8(69,83,92)), FocusPolicy::Pass));
            bar.spawn((Popup::Landed, rect(14., 32., 0., 6.), BackgroundColor(rgb(GOLD)), FocusPolicy::Pass));
        });
        // Transient results and sleep status only. No panel or hit box over the world.
        root.spawn((
            Popup::Walking, Line::Walk, text("", 16., INK),
            TextLayout::new_with_justify(JustifyText::Center),
            TextShadow::default(), center(38., 390., 42.),
        ));
        root.spawn((
            Popup::Editor,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
            FocusPolicy::Pass,
        ))
        .with_children(|root| {
            root.spawn((Pane::new("home"), rect(EDGE, EDGE, 54., 54.), panel()))
                .with_children(|bar| tool(bar,&atlas,rect(8.,8.,38.,38.),Action::Maps,19,""));
            root.spawn((Pane::new("tools"),
                Node {
                    top: Val::Px(EDGE),
                    bottom: Val::Auto,
                    ..center(0., 670., 54.)
                },
                panel(),
            ))
            .with_children(|bar| {
                for (x, i, a) in [
                    (7., 1, Action::Tool("Select")),
                    (49., 2, Action::Tool("Pan")),
                    (91., 3, Action::Tool("Orbit")),
                    (145., 4, Action::Command("Undo")),
                    (187., 5, Action::Command("Redo")),
                    (241., 6, Action::Tool("Door")),
                    (331., 7, Action::Command("Grid")),
                    (373., 8, Action::Command("Dusk")),
                    (535., 9, Action::Tool("Paint")),
                    (577., 10, Action::Tool("Erase")),
                    (619., 26, Action::Tab(TERRAIN_TAB)),
                ] {
                    tool(
                        bar,
                        &atlas,
                        rect(x, 8., if i == 6 { 84. } else { 39. }, 38.),
                        a,
                        i,
                        if i == 6 { "Door" } else { "" },
                    );
                }
                button(bar, rect(415.,8.,116.,38.), Action::Command("Save"), "Save map");
                for x in [137., 233.] {
                    bar.spawn((rect(x, 15., 1., 23.), BackgroundColor(rgb(RULE))));
                }
            });
            root.spawn((Pane::new("options"),Node{right:Val::Px(84.),left:Val::Auto,..rect(0.,EDGE,54.,54.)},panel()))
                .with_children(|bar| tool(bar,&atlas,rect(8.,8.,38.,38.),Action::Weather,11,""));
            workspace::chooser(root,&atlas);
            root.spawn((Pane::new("assets"),
                LibraryShell,
                Node {
                    height: Val::Auto,
                    bottom: Val::Px(EDGE),
                    overflow: Overflow::clip(),
                    ..rect(EDGE, TOP, 860., 0.)
                },
                panel(),
            ))
            .with_children(|side| {
                side.spawn((text("Asset library", 19., INK), rect(16., 15., 185., 30.)));
                tool(
                    side,
                    &atlas,
                    rect(214., 12., 36., 32.),
                    Action::Collapse,
                    14,
                    "",
                );
                side.spawn((
                    LibraryBody,
                    Node {
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        ..default()
                    },
                    FocusPolicy::Pass,
                ))
                .with_children(build_library_body);
            });

            root.spawn((Pane::new("floor"), corner(82., 162., 46.), panel()))
                .with_children(|cut| {
                    cut.spawn((
                        Button,
                        Action::Layers,
                        Node {
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceEvenly,
                            ..rect(5., 5., 152., 36.)
                        },
                        BorderRadius::all(Val::Px(10.)),
                        BackgroundColor(rgb(PAPER)),
                        BorderColor(rgb(PAPER)),
                    ))
                    .with_children(|b| {
                        b.spawn(icon(&atlas, 21));
                        b.spawn((Line::Floor, text("", 14., INK)));
                        b.spawn(icon(&atlas, 15));
                    });
                });
            root.spawn((Pane::new("layers"), Popup::Layers, corner(134., 162., 300.), panel(), ZIndex(4)))
                .with_children(|p| {
                    for (k, (label, cmd)) in [
                        ("Auto floors", "Auto"),
                        ("Roofs", "Layer 99"),
                        ("Floor 6", "Layer 5"),
                        ("Floor 5", "Layer 4"),
                        ("Floor 4", "Layer 3"),
                        ("Floor 3", "Layer 2"),
                        ("Floor 2", "Layer 1"),
                        ("Ground", "Layer 0"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        button(
                            p,
                            rect(6., 7. + 36. * k as f32, 150., 34.),
                            Action::Command(cmd),
                            label,
                        );
                    }
                });
            root.spawn((Pane::new("zoom"), corner(EDGE, 274., 52.), panel()))
                .with_children(|z| {
                    for (x, i, cmd) in [
                        (6., 16, "Zoom-"),
                        (101., 17, "Zoom+"),
                        (151., 18, "Plan"),
                        (191., 19, "Overview"),
                        (231., 20, "ResetView"),
                    ] {
                        tool(
                            z,
                            &atlas,
                            rect(x, 7., 37., 38.),
                            Action::Command(cmd),
                            i,
                            "",
                        );
                    }
                    z.spawn((rect(144., 15., 1., 23.), BackgroundColor(rgb(RULE))));
                    z.spawn((
                        Button,
                        Action::Command("Zoom100"),
                        Node {
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..rect(46., 7., 53., 38.)
                        },
                        BackgroundColor(rgb(PAPER)),
                        BorderColor(rgb(PAPER)),
                        BorderRadius::all(Val::Px(5.)),
                    ))
                    .with_child((Line::Zoom, text("", 14., INK)));
                });
            scene_badges(root, &atlas);
            terrain_panel(root);
            paint_panel(root);
            building_controls(root, &atlas);
            for (ctx, actions) in [
                (Context::Villager, &[("Pack", "Colony")][..]),
                (Context::Prop, &[("Color", "Color")][..]),
                (Context::Bed, &[("Color", "Color")][..]),
                (
                    Context::Stove,
                    &[("Color", "Color"), ("Smoke", "Smoke")][..],
                ),
                (
                    Context::Terrain,
                    &[("Brush-", "Smaller"), ("Brush+", "Larger")][..],
                ),
                (Context::Default, &[][..]),
            ] {
                let width = if ctx == Context::Villager { 510. } else { 490. };
                root.spawn((Pane::new("actions"), ctx, center(EDGE, width, 50.), FocusPolicy::Pass))
                    .with_children(|dock| {
                        let y = 0.;
                        if ctx == Context::Default {
                            dock.spawn((
                                Node {
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..rect(20., 4., 450., 42.)
                                },
                                BackgroundColor(rgb(PAPER)),
                                BorderRadius::all(Val::Px(8.)),
                                FocusPolicy::Pass,
                            ))
                            .with_child((Line::Hint, text("", 13., 0xffffff)));

                        } else {
                            dock.spawn((rect(0., y, width, 50.), panel()))
                                .with_children(|row| {
                                    row.spawn((
                                        Line::Info,
                                        text("", 14., INK),
                                        rect(14., 16., 176., 23.),
                                    ));
                                    let mut x = 188.;
                                    if matches!(
                                        ctx,
                                        Context::Prop | Context::Stove | Context::Villager | Context::Bed
                                    ) {
                                        for (i, cmd) in ["Rotate", "Copy", "Paste", "Delete"]
                                            .into_iter()
                                            .enumerate()
                                        {
                                            tool(
                                                row,
                                                &atlas,
                                                rect(x, 6., 39., 38.),
                                                Action::Command(cmd),
                                                22 + i,
                                                "",
                                            );
                                            x += 42.;
                                        }
                                    }
                                    {
                                        for &(cmd, label) in actions {
                                            let w = if matches!(
                                                ctx,
                                                Context::Prop | Context::Stove | Context::Villager | Context::Bed
                                            ) {
                                                61.
                                            } else {
                                                94.
                                            };
                                            button(
                                                row,
                                                rect(x, 6., w, 38.),
                                                Action::Command(cmd),
                                                label,
                                            );
                                            x += w + 3.;
                                        }
                                    }
                                });
                        }
                    });
            }
            root.spawn((
                Line::Notice,
                text("", 14., 0xffffff),
                TextLayout::new_with_justify(JustifyText::Center),
                Node {
                    top: Val::Px(108.),
                    bottom: Val::Auto,
                    ..center(0., 450., 26.)
                },
                TextShadow::default(),
            ));
            root.spawn((
                DragThumbnail,
                Thumbnail(""),
                Node {
                    display: Display::None,
                    ..rect(0., 0., 78., 78.)
                },
                ImageNode::default(),
                FocusPolicy::Pass,
                ZIndex(9),
            ));
            field_guide(root);
            weather_popup(root);
        });
        root.spawn((
            Popup::FenceUpgrade,
            Node { display: Display::None, ..center(64., 424., 50.) },
            ZIndex(5), panel(),
        )).with_children(|row| {
            row.spawn((text("Fence", 15., INK), rect(15., 15., 72., 22.)));
            button(row, rect(90., 7., 166., 36.), Action::Command("UpgradeFence"), "Upgrade to gate");
            button(row, rect(262., 7., 112., 36.), Action::Command("RemoveFence"), "Deconstruct");
            button(row, rect(381., 7., 36., 36.), Action::Command("Deselect"), "×");
        });
        root.spawn((
            Popup::FenceGate,
            Node { display: Display::None, ..center(64., 304., 50.) },
            ZIndex(5), panel(),
        )).with_children(|row| {
            row.spawn((text("Fence Gate", 15., INK), rect(15., 15., 106., 22.)));
            button(row, rect(126., 7., 125., 36.), Action::Command("RemoveFence"), "Deconstruct");
            button(row, rect(261., 7., 36., 36.), Action::Command("Deselect"), "×");
        });
        root.spawn((
            Popup::RemoveProp,
            Node { display: Display::None, ..center(64., 182., 50.) },
            ZIndex(5), panel(),
        )).with_children(|row| {
            button(row, rect(7., 7., 125., 36.), Action::Command("DeconstructSelected"), "Deconstruct");
            button(row, rect(139., 7., 36., 36.), Action::Command("Deselect"), "×");
        });
        bed_owner_panel(root);
        maps_popup(root, &mut images);
    });
}

fn bed_owner_panel(root: &mut ChildSpawnerCommands) {
    root.spawn((
        Popup::BedOwners,
        Node { display: Display::None, ..center(76., 344., 206.) },
        ZIndex(5),
        panel(),
    )).with_children(|p| {
        p.spawn((Line::BedOwnerStatus, text("", 16., INK), rect(14., 13., 207., 23.)));
        button(p, rect(227., 8., 105., 30.), Action::BedOwner(None), "Unassign");
        for i in 0..BED_ROWS {
            let x = 12. + 162. * (i % 2) as f32;
            let y = 47. + 38. * (i / 2) as f32;
            p.spawn((Popup::BedOwnerRow(i), rect(x, y, 158., 34.), FocusPolicy::Pass))
                .with_children(|cell| {
                    button(cell, rect(0., 0., 158., 34.), Action::BedOwner(Some(i)), "");
                });
        }
        button(p, rect(12., 164., 78., 30.), Action::BedPage(false), "Previous");
        p.spawn((
            Line::BedOwnerPage,
            text("", 13., MUTED),
            TextLayout::new_with_justify(JustifyText::Center),
            rect(91., 171., 162., 18.),
        ));
        button(p, rect(254., 164., 78., 30.), Action::BedPage(true), "Next");
    });
}

// Shared HouseKit order is walls, floors, roofs. The interface lists roofs second.
const SURFACES: [(&str, &str, usize, usize); 3] = [
    ("Walls", "wall", 0, 12),
    ("Roof", "roof", 21, 9),
    ("Floor", "floor", 12, 9),
];
#[derive(Component)]
pub struct Swatch(usize);
#[derive(Component)]
pub struct SurfacePage(Option<usize>);

fn surfaces(side: &mut ChildSpawnerCommands) {
    side.spawn((SurfacePage(None), rect(14., GRID_TOP, 236., 376.)))
        .with_children(|panel| {
            for (kind, &(label, _, start, count)) in SURFACES.iter().enumerate() {
                button(
                    panel,
                    rect(80. * kind as f32, 0., 76., 32.),
                    Action::SurfaceTab(kind),
                    label,
                );
                panel
                    .spawn((SurfacePage(Some(kind)), rect(0., 78., 236., 298.)))
                    .with_children(|grid| {
                        for index in 0..count {
                            let (col, row, title) = if kind == 0 {
                                let family = ["Plaster", "Timber", "Stone", "Clay"][index % 4];
                                (index / 4, index % 4, format!("{family} {}", index / 4 + 1))
                            } else {
                                (index % 3, index / 3, format!("{label} {}", index + 1))
                            };
                            grid.spawn((
                                Button,
                                Action::Surface(kind, index),
                                Node {
                                    border: UiRect::all(Val::Px(2.)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(2.),
                                    ..rect(80. * col as f32, 75. * row as f32, 76., 70.)
                                },
                                BackgroundColor(rgb(TILE)),
                                BorderColor(rgb(RULE)),
                                BorderRadius::all(Val::Px(5.)),
                            ))
                            .with_children(|card| {
                                card.spawn((
                                    Swatch(start + index),
                                    ImageNode::default(),
                                    Node {
                                        width: Val::Px(46.),
                                        height: Val::Px(46.),
                                        ..default()
                                    },
                                    BorderRadius::all(Val::Px(5.)),
                                    FocusPolicy::Pass,
                                ));
                                card.spawn(text(&title, 12., INK));
                            });
                        }
                    });
            }
            panel.spawn((
                Line::SurfaceHint,
                text("", 13., MUTED),
                rect(1., 38., 234., 38.),
            ));
        });
}

// Match the web builder's wind, precipitation and temperature presets.
const PRESETS: [(&str, [i32; 3]); 9] = [
    ("Clear", [0, 0, 22]),
    ("Breeze", [22, 0, 16]),
    ("Windy", [87, 0, 10]),
    ("Drizzle", [16, 22, 9]),
    ("Rain", [36, 56, 7]),
    ("Downpour", [89, 100, 5]),
    ("Flurries", [14, 26, -2]),
    ("Snow", [30, 63, -6]),
    ("Blizzard", [94, 100, -14]),
];
const WEATHER_WIDTH: f32 = 310.;
const WEATHER_TOP: f32 = 84.;
const WEATHER_HEIGHT: f32 = 395.;
const WEATHER_SEQUENCE: [usize; 12] = [1, 2, 3, 4, 5, 3, 0, 6, 7, 8, 6, 0];
impl Library {
    fn advance_weather(&mut self, t: &mut Town, dt: f32) {
        if t.weather_paused {
            return;
        }
        let dt = dt.min(0.25);
        t.weather_time += dt;
        t.map.drift.advance(t.weather_time, t.weather[0].clamp(0, 100) as f32 * 0.01, dt);
        if self.cycle && self.weather_drag.is_none() {
            self.cycle_elapsed += dt;
            if self.cycle_elapsed >= 40. {
                self.cycle_elapsed -= 40.;
                self.cycle_stage = (self.cycle_stage + 1) % WEATHER_SEQUENCE.len();
                t.weather = PRESETS[WEATHER_SEQUENCE[self.cycle_stage]].1;
            }
        }
    }
}

const TRACK: f32 = WEATHER_WIDTH - 40.;
const RANGES: [(i32, i32); 3] = [(0, 100), (0, 100), (-20, 40)];
fn track_y(i: usize) -> f32 {
    207. + i as f32 * 54.
}

#[derive(Component)]
pub enum WeatherPart {
    Panel,
    Fill(usize),
}

fn weather_popup(root: &mut ChildSpawnerCommands) {
    root.spawn((Pane::new("weather"),
        WeatherPart::Panel,
        Node {
            display: Display::None,
            right: Val::Px(EDGE),
            left: Val::Auto,
            ..rect(0., WEATHER_TOP, WEATHER_WIDTH, WEATHER_HEIGHT)
        },
        panel(),
        ZIndex(3),
        FocusPolicy::Block,
    ))
    .with_children(|p| {
        p.spawn((text("Weather", 21., INK), rect(16., 13., 160., 28.)));
        button(p, rect(229., 11., 65., 30.), Action::Weather, "Close");
        for (i, (name, _)) in PRESETS.iter().enumerate() {
            button(
                p,
                rect(
                    16. + 94. * (i % 3) as f32,
                    52. + 37. * (i / 3) as f32,
                    90.,
                    32.,
                ),
                Action::Preset(i),
                name,
            );
        }
        p.spawn((rect(16., 168., 278., 1.), BackgroundColor(rgb(RULE))));
        p.spawn((rect(16., 336., 278., 1.), BackgroundColor(rgb(RULE))));
        button(
            p,
            rect(16., 348., 136., 33.),
            Action::WeatherCycle,
            "Auto cycle",
        );
        button(
            p,
            rect(158., 348., 136., 33.),
            Action::WeatherMotion,
            "Motion",
        );
        for (i, name) in ["Wind", "Precipitation", "Temperature"]
            .into_iter()
            .enumerate()
        {
            let y = track_y(i);
            p.spawn((text(name, 14., INK), rect(18., y - 29., 160., 22.)));
            p.spawn((
                Line::Weather(i),
                text("", 14., GOLD),
                TextLayout::new_with_justify(JustifyText::Right),
                rect(205., y - 29., 87., 22.),
            ));
            let radius = BorderRadius::all(Val::Px(8.));
            p.spawn((
                rect(20., y - 3., TRACK, 6.),
                BackgroundColor(rgb(RULE)),
                radius,
            ));
            p.spawn((
                WeatherPart::Fill(i),
                rect(20., y - 3., TRACK, 6.),
                BackgroundColor(rgb(GOLD)),
                radius,
            ))
            .with_child((
                Node {
                    left: Val::Auto,
                    right: Val::Px(-8.),
                    border: UiRect::all(Val::Px(2.)),
                    ..rect(0., -5., 16., 16.)
                },
                radius,
                BorderColor(rgb(GOLD)),
                BackgroundColor(rgb(PAPER)),
            ));
        }
    });
}

const GUIDE: [(&str, &str); 6] = [
    (
        "Move the camera",
        "Right-drag to pan, middle-drag to orbit, scroll to zoom. Drag a panel by its top grip or pull either side to resize. F8 resets the layout.",
    ),
    (
        "Build a town",
        "Drag an asset onto the map or select it and click to place it. Press R to turn it or Alt+R for a 45° turn. Press V to return to Select.",
    ),
    (
        "Edit a building",
        "Select a building to change its roof, size or floors. Choose a floor from the layers menu to see inside. Use Wallpaper to change finishes.",
    ),
    (
        "Shape the land",
        "Open the mountain tool to raise or dig ground and lay paths. Adjust the brush size, then drag across the map. Press G to toggle the grid.",
    ),
    (
        "Edit and undo",
        "Use Ctrl+C and Ctrl+V to copy and paste. Press X to delete a selection. Undo with Ctrl+Z and redo with Ctrl+Y.",
    ),
    (
        "Save and share",
        "Use Maps to save or load a town. Export writes a JSON map to Downloads. Drop an exported map file into this window to import it.",
    ),
];

fn field_guide(root: &mut ChildSpawnerCommands) {
    root.spawn((
        Popup::Help,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        ZIndex(6),
        Interaction::None,
        FocusPolicy::Block,
        BackgroundColor(Color::srgba(0.02, 0.035, 0.05, 0.62)),
    ))
    .with_children(|shade| {
        shade
            .spawn((
                Node {
                    width: Val::Px(724.),
                    height: Val::Px(524.),
                    ..default()
                },
                panel(),
                FocusPolicy::Block,
            ))
            .with_children(|p| {
                p.spawn((
                    text("Hearth field guide", 25., INK),
                    rect(25., 19., 420., 36.),
                ));
                button(p, rect(624., 16., 76., 37.), Action::Help, "Close");
                for (i, (topic, details)) in GUIDE.into_iter().enumerate() {
                    let y = 69. + 74. * i as f32;
                    p.spawn((rect(24., y, 676., 1.), BackgroundColor(rgb(RULE))));
                    p.spawn((text(topic, 16., GOLD), rect(25., y + 15., 163., 48.)));
                    p.spawn((text(details, 14., INK), rect(198., y + 10., 498., 62.)));
                }
            });
    });
}

#[derive(Component)]
pub(crate) struct SaveThumb(usize);
#[derive(Component)]
pub(crate) struct WorldValue(usize);

fn illustration(sheet: &Handle<Image>, [x, y, r, b]: [f32; 4]) -> ImageNode {
    ImageNode {
        image: sheet.clone(),
        rect: Some(Rect::new(x, y, r, b)),
        ..default()
    }
}

#[derive(Component)]
pub(crate) struct SituationItem(usize);

fn situation_cards(p: &mut ChildSpawnerCommands, sheet: &Handle<Image>) {
    p.spawn((Line::MapTitle, text("", 17., GOLD), rect(26., 20., 880., 32.)));
    p.spawn((text("Choose your starting situation", 28., INK), rect(24., 77., 796., 42.)));
    for (alone, x, region, title, count, story) in [
        (
            true, 24., [99., 223., 614., 499.],
            "Naked and alone", "1 settler",
            "Forage for your first meal and put up shelter before nightfall.",
        ),
        (
            false, 430., [717., 218., 1266., 512.],
            "Naked with friends", "3 settlers",
            "Send one settler to gather food while the others build your first shelter.",
        ),
    ] {
        p.spawn((
            Button,
            Action::Situation(alone),
            Node {
                border: UiRect::all(Val::Px(2.)),
                overflow: Overflow::clip(),
                ..rect(x, 128., 390., 314.)
            },
            BorderRadius::all(Val::Px(8.)),
            BorderColor(rgb(RULE)),
            BackgroundColor(rgb(TILE)),
        ))
        .with_children(|card| {
            card.spawn((illustration(sheet, region), rect(0., 0., 386., 207.), FocusPolicy::Pass));
            card.spawn((rect(0., 206., 386., 1.), BackgroundColor(rgb(0x74684f)), FocusPolicy::Pass));
            card.spawn((
                Popup::Chosen(alone),
                illustration(sheet, [617., 226., 661., 270.]),
                rect(340., 10., 36., 36.),
                BorderRadius::all(Val::Px(7.)),
                FocusPolicy::Pass,
            ));
            card.spawn((text(title, 23., INK), rect(15., 218., 254., 34.)));
            card.spawn((
                rect(272., 219., 100., 29.),
                BackgroundColor(rgb(PAPER)),
                BorderRadius::all(Val::Px(5.)),
                FocusPolicy::Pass,
            )).with_child((
                text(count, 15., GOLD),
                TextLayout::new_with_justify(JustifyText::Center),
                rect(0., 4., 100., 23.),
            ));
            card.spawn((rect(15., 255., 356., 49.), FocusPolicy::Pass))
                .with_child((text(story, 15., INK), rect(0., 0., 356., 49.)));
        });
    }

    // Both parties arrive empty-handed. Keep the common conditions together.
    p.spawn((rect(24., 455., 796., 59.), BackgroundColor(rgb(TILE)),
        BorderRadius::all(Val::Px(7.)), FocusPolicy::Pass))
        .with_children(|row| {
            row.spawn((text("Both starts", 17., GOLD), rect(17., 18., 142., 26.)));
            for (i, (id, label)) in [
                (inventory::CLOTH, "No clothing"),
                (inventory::AXE, "No tools"),
                (inventory::BACKPACK, "No supplies"),
            ].into_iter().enumerate() {
                let x = 164. + 209. * i as f32;
                row.spawn((rect(x, 11., 1., 37.), BackgroundColor(rgb(RULE)), FocusPolicy::Pass));
                row.spawn((SituationItem(id), ImageNode::default(), rect(x + 22., 9., 41., 41.), FocusPolicy::Pass));
                row.spawn((text(label, 16., INK), rect(x + 76., 18., 130., 26.)));
            }
        });

    p.spawn((rect(840., 128., 234., 386.), BackgroundColor(rgb(TILE)),
        BorderRadius::all(Val::Px(8.)), FocusPolicy::Pass))
        .with_children(|panel| {
            panel.spawn((text("Settlement map", 19., GOLD), rect(13., 10., 210., 29.)));
            panel.spawn((rect(11., 45., 212., 212.), BackgroundColor(rgb(0x74684f)), FocusPolicy::Pass));
            for (i, label) in ["Size", "Seed"].into_iter().enumerate() {
                let y = 301. + 40. * i as f32;
                panel.spawn((rect(12., y, 210., 1.), BackgroundColor(rgb(RULE)), FocusPolicy::Pass));
                panel.spawn((text(label, 15., MUTED), rect(13., y + 9., 60., 25.)));
                panel.spawn((WorldValue(i), text("", 15., INK),
                    TextLayout::new_with_justify(JustifyText::Right), rect(77., y + 9., 144., 25.)));
            }
        });
    p.spawn((rect(24., 534., 1050., 1.), BackgroundColor(rgb(0x635d48))));
    button(p, rect(24., 545., 166., 46.), Action::BackToMap, "Back to map");
}

fn maps_popup(root: &mut ChildSpawnerCommands, images: &mut Assets<Image>) {
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    let mut sheet = |bytes: &[u8]| {
        images.add(
            Image::from_buffer(
                bytes,
                ImageType::Extension("png"),
                CompressedImageFormats::NONE,
                true,
                ImageSampler::linear(),
                default(),
            )
            .unwrap(),
        )
    };
    let maps = sheet(include_bytes!("../../../assets/icons/ui/maps-atlas.png"));
    let situations = sheet(include_bytes!("../../../assets/icons/ui/situations-atlas.png"));
    root.spawn((
        MapPanel,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        GlobalZIndex(500),
        Interaction::None,
        FocusPolicy::Block,
        BackgroundColor(rgb(0x10191d)),
    ))
    .with_children(|shade| {
        // Stretch the woodland to the panel edges, overlapping under its rounded corners.
        let margin = Node { flex_grow: 1., flex_basis: Val::Px(0.), min_width: Val::Px(0.),
            min_height: Val::Px(0.), ..default() };
        let strip = Node { width: Val::Percent(100.), ..margin.clone() };
        let side = Node { height: Val::Percent(100.), ..margin };
        shade.spawn((Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            flex_direction: FlexDirection::Column,
            ..default()
        }, FocusPolicy::Pass)).with_children(|frame| {
            frame.spawn((illustration(&situations, [0., 0., 1672., 54.]), strip.clone(), FocusPolicy::Pass));
            frame.spawn((Node { width: Val::Percent(100.), height: Val::Px(602.), flex_shrink: 0., ..default() }, FocusPolicy::Pass))
                .with_children(|sides| {
                    sides.spawn((illustration(&situations, [0., 54., 45., 889.]), side.clone(), FocusPolicy::Pass));
                    sides.spawn((Node { width: Val::Px(1080.), flex_shrink: 0., ..default() }, FocusPolicy::Pass));
                    sides.spawn((illustration(&situations, [1630., 54., 1672., 889.]), side.clone(), FocusPolicy::Pass));
                });
            frame.spawn((illustration(&situations, [0., 889., 1672., 941.]), strip, FocusPolicy::Pass));
        });
        shade
            .spawn((
                Node {
                    width: Val::Px(1100.),
                    height: Val::Px(622.),
                    border: UiRect::all(Val::Px(1.)),
                    ..default()
                },
                FocusPolicy::Block,
                panel(),
                BorderColor(rgb(0x74684f)),
            ))
            .with_children(|p| {
                p.spawn((rect(0., 63., 1098., 1.), BackgroundColor(rgb(0x70654e))));
                button(p,rect(950.,13.,124.,38.),Action::Maps,"Close");
                button(p,rect(950.,13.,124.,38.),Action::Home,"Main menu");
                let field = |p: &mut ChildSpawnerCommands, node: Node, a: Action, l: Line| {
                    p.spawn((
                        Button,
                        a,
                        Node {
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            overflow: Overflow::clip(),
                            border: UiRect::all(Val::Px(1.)),
                            ..node
                        },
                        BackgroundColor(rgb(TILE)),
                        BorderColor(rgb(RULE)),
                        BorderRadius::all(Val::Px(8.)),
                    ))
                    .with_child((
                        l,
                        text("", if matches!(a, Action::Play) { 17. } else { 15. }, INK),
                        TextLayout::new_with_no_wrap(),
                    ));
                };
                p.spawn((Popup::Browser, rect(0.,0.,1098.,620.),FocusPolicy::Pass)).with_children(|p| {
                    p.spawn((illustration(&maps,[315.,23.,1188.,114.]),rect(164.,1.,620.,62.),FocusPolicy::Pass));
                    p.spawn((illustration(&maps,[51.,23.,137.,113.]),rect(20.,1.,60.,62.),FocusPolicy::Pass));
                    p.spawn((text("Maps", 31., INK), rect(91., 11., 150., 44.)));
                    button(p,rect(796.,13.,140.,38.),Action::NewMap,"+   New map");
                    p.spawn((rect(359.,64.,1.,556.),BackgroundColor(rgb(0x575341))));
                    p.spawn((Popup::Launch, rect(20.,78.,320.,76.))).with_children(|p| {
                        p.spawn((Line::SaveCount,text("",22.,GOLD),rect(0.,0.,320.,32.)));
                        p.spawn((text("Continue a save or start a settlement.",14.,INK),rect(0.,37.,320.,40.)));
                    });
                    p.spawn((Popup::CurrentMap, rect(20.,74.,320.,82.), FocusPolicy::Pass)).with_children(|p| {
                        field(p,rect(0.,0.,174.,34.),Action::Name(0),Line::MapName(0));
                        button(p,rect(180.,0.,66.,34.),Action::SaveMap,"Save");
                        button(p,rect(252.,0.,68.,34.),Action::Command("Export"),"Export");
                        p.spawn((Line::SaveCount,text("",19.,GOLD),rect(0.,44.,320.,30.)));
                    });
                    for i in 0..ROWS {
                        p.spawn((Popup::MapRow(i),rect(20.,157.+i as f32*66.,320.,61.))).with_children(|r| {
                            r.spawn((Button,Action::Slot(i),Node { border:UiRect::all(Val::Px(1.5)),overflow:Overflow::clip(),..rect(0.,0.,320.,61.) },
                                BorderRadius::all(Val::Px(6.)),BackgroundColor(rgb(TILE)),BorderColor(rgb(RULE))))
                            .with_children(|row|{
                                row.spawn((SaveThumb(i),ImageNode::default(),rect(7.,5.,52.,48.),FocusPolicy::Pass,BorderRadius::all(Val::Px(4.))));
                                row.spawn((Line::Saved(i),text("",17.,INK),TextLayout::new_with_no_wrap(),rect(72.,6.,234.,25.)));
                                row.spawn((rect(72.,32.,234.,22.),FocusPolicy::Pass)).with_child((
                                    Line::Subtitle(i),text("",13.,0xc9c6b8),rect(0.,0.,234.,22.)));
                            });
                        });
                    }
                    button(p,rect(20.,564.,55.,36.),Action::Page(false),"<");
                    p.spawn((Line::Page,text("",15.,MUTED),TextLayout::new_with_justify(JustifyText::Center),rect(76.,571.,208.,25.)));
                    button(p,rect(285.,564.,55.,36.),Action::Page(true),">");
                });
                p.spawn((Popup::Overview,rect(380.,75.,694.,460.),FocusPolicy::Pass)).with_children(|p|{
                    p.spawn((Line::MapTitle,text("",25.,INK),TextLayout::new_with_no_wrap(),rect(0.,0.,680.,36.)));
                    p.spawn((text("World details",21.,GOLD),rect(442.,42.,252.,31.)));
                    for (i,(label,cy)) in [("Size",274.),("Seed",327.),("Villagers",380.),("Buildings",433.),("Trees",485.),("Rocks",539.),("Water tiles",592.),("Animals",645.)].into_iter().enumerate(){
                        p.spawn((Node{border:UiRect::all(Val::Px(1.)),..rect(442.,82.+i as f32*44.,252.,40.)},
                            BackgroundColor(rgb(0x1b231f)),BorderRadius::all(Val::Px(5.)),BorderColor(rgb(0x43483b))))
                        .with_children(|row|{
                            row.spawn((illustration(&maps,[1291.,cy-20.,1331.,cy+20.]),rect(8.,5.,28.,28.)));
                            row.spawn((text(label,15.,INK),rect(44.,9.,100.,22.)));
                            row.spawn((WorldValue(i),text("",15.,INK),TextLayout::new_with_justify(JustifyText::Right),rect(134.,9.,106.,22.)));
                        });
                    }
                });
                p.spawn((Popup::Valley, rect(380., 99., 694., 431.), FocusPolicy::Pass)).with_children(|p| {
                    p.spawn((text("New settlement",23.,INK),rect(0.,-25.,400.,37.)));
                    p.spawn((rect(420., 17., 246., 368.), BackgroundColor(rgb(TILE)),
                        BorderRadius::all(Val::Px(8.)))).with_children(|r| {
                        r.spawn((text("Terrain", 19., GOLD), rect(16., 12., 214., 28.)));
                        for (slot, kind) in [0, 2, 3, 1, town_maps::DRY_PLAINS].into_iter().enumerate() {
                            let x = 16. + (slot % 2) as f32 * 110.;
                            let y = 44. + (slot / 2) as f32 * 42.;
                            button(r, rect(x, y, 104., 36.), Action::Biome(kind), town_maps::LANDSCAPES[kind]);
                        }
                        r.spawn((text("Needs a well", 14., MUTED), rect(128., 136., 108., 24.)));
                        r.spawn((text("Map name", 15., MUTED), rect(16., 171., 214., 24.)));
                        field(r, rect(16., 195., 214., 40.), Action::Name(1), Line::MapName(1));
                        r.spawn((text("Seed", 15., MUTED), rect(16., 239., 214., 24.)));
                        field(r, rect(16., 263., 214., 40.), Action::Seed, Line::Seed);
                        button(r, rect(16., 313., 214., 40.), Action::Reseed, "Reroll seed");
                    });
                });
                p.spawn((Popup::Situation, rect(0., 0., 1098., 620.), FocusPolicy::Pass))
                    .with_children(|p| situation_cards(p, &situations));
                p.spawn((Preview, ImageNode::default(), rect(266., 117., 368., 368.)));
                p.spawn((Summary, text("", 14., INK), rect(266., 490., 632., 40.)));
                p.spawn((
                    Line::Status,
                    text("", 13., MUTED),
                    rect(380., 593., 694., 24.),
                ));
                button(p, rect(380., 545., 125., 39.), Action::ResetMap, "Reset map");
                button(p, rect(380., 545., 125., 39.), Action::CancelReset, "Cancel");
                button(p, rect(520., 545., 150., 39.), Action::ConfirmReset, "Confirm reset");
                field(p, rect(850., 545., 224., 46.), Action::Play, Line::Play);
                p.spawn((
                    Popup::Creating,
                    rect(380., 65., 632., 513.),
                    FocusPolicy::Pass,
                ))
                .with_children(|p| {
                    for (i, k) in [town_maps::CLEARING, 4, 3, 1, 0, 2, 5].into_iter().enumerate() {
                        button(
                            p,
                            rect(91. * i as f32, 0., 86., 35.),
                            Action::Biome(k),
                            town_maps::KINDS[k],
                        );
                    }
                    field(
                        p,
                        rect(0., 476., 252., 37.),
                        Action::Name(1),
                        Line::MapName(1),
                    );
                    p.spawn((
                        Popup::Clearing,
                        rect(386., 57., 246., 170.),
                        FocusPolicy::Pass,
                    ))
                    .with_children(|p| {
                        p.spawn((text("Alder Clearing", 20., GOLD), rect(0., 0., 246., 30.)));
                        p.spawn((text(
                            "Three villagers in a woodland clearing.\n\nPaint a stockpile in Zones. Mark trees, bushes and loose supplies with Orders.",
                            15., INK,
                        ), rect(0., 39., 240., 124.)));
                    });
                    p.spawn((
                        Popup::MapSize,
                        rect(0., 0., 632., 150.),
                        FocusPolicy::Pass,
                    ))
                    .with_children(|p| {
                        p.spawn((text("Generation", 16., GOLD), rect(386., 56., 145., 25.)));
                        button(p, rect(556., 51., 76., 30.), Action::Defaults, "Reset");
                        p.spawn((text("Map size", 14., MUTED), rect(386., 99., 80., 24.)));
                        button(p, rect(386., 119., 26., 24.), Action::Size(-2), "-");
                        p.spawn((
                            Action::SizeTrack,
                            Interaction::None,
                            bevy::ui::RelativeCursorPosition::default(),
                            FocusPolicy::Block,
                            rect(418., 116., 182., 30.),
                        ))
                        .with_children(|track| {
                            track.spawn((
                                rect(0., 11., 182., 8.),
                                BackgroundColor(rgb(RULE)),
                                FocusPolicy::Pass,
                            ));
                            track.spawn((
                                Gauge(5),
                                rect(0., 11., 91., 8.),
                                BackgroundColor(rgb(GOLD)),
                                FocusPolicy::Pass,
                            ));
                        });
                        p.spawn((
                            Line::Size,
                            text("", 14., INK),
                            TextLayout::new_with_justify(JustifyText::Center),
                            rect(532., 99., 100., 24.),
                        ));
                        button(p, rect(606., 119., 26., 24.), Action::Size(2), "+");
                    });
                    p.spawn((
                        Popup::Generated,
                        rect(386., 151., 246., 362.),
                        FocusPolicy::Pass,
                    ))
                    .with_children(|p| {
                        field(p, rect(63., 0., 183., 32.), Action::Seed, Line::Seed);
                        p.spawn((text("Seed", 14., MUTED), rect(0., 6., 60., 22.)));
                        button(p, rect(-122., 325., 104., 37.), Action::Reseed, "Reroll");
                        for (i, label) in ["Trees", "Rocks", "Hills", "Water", "Animals"]
                            .into_iter()
                            .enumerate()
                        {
                            let y = 40. + 46. * i as f32;
                            p.spawn((text(label, 14., INK), rect(0., y, 86., 23.)));
                            button(
                                p,
                                rect(0., y + 19., 26., 24.),
                                Action::Density(i, if i == 4 { -1 } else { -5 }),
                                "-",
                            );
                            p.spawn((
                                Action::Density(i, 0),
                                Interaction::None,
                                bevy::ui::RelativeCursorPosition::default(),
                                FocusPolicy::Block,
                                rect(32., y + 16., 182., 30.),
                            ))
                            .with_children(|track| {
                                track.spawn((
                                    rect(0., 11., 182., 8.),
                                    BackgroundColor(rgb(RULE)),
                                    FocusPolicy::Pass,
                                ));
                                track.spawn((
                                    Gauge(i),
                                    rect(0., 11., 91., 8.),
                                    BackgroundColor(rgb(GOLD)),
                                    FocusPolicy::Pass,
                                ));
                                track.spawn((
                                    rect(90., 7., 2., 16.),
                                    BackgroundColor(rgb(INK)),
                                    FocusPolicy::Pass,
                                ));
                            });
                            button(
                                p,
                                rect(220., y + 19., 26., 24.),
                                Action::Density(i, if i == 4 { 1 } else { 5 }),
                                "+",
                            );
                            p.spawn((
                                Line::Density(i),
                                text("", 14., GOLD),
                                TextLayout::new_with_justify(JustifyText::Right),
                                rect(184., y, 62., 23.),
                            ));
                        }
                    });
                });
            });
    });
}

pub fn input(
    mut edit: ResMut<crate::editor::Edit>,
    mut menu: ResMut<crate::menu::Menu>,
    mut keyboard: EventReader<bevy::input::keyboard::KeyboardInput>,
    mut t: ResMut<Town>,
    time: Res<Time>,
    win: Single<&Window>,
    mut ui_scale: ResMut<UiScale>,
    mut library: ResMut<Library>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    wheel: Res<AccumulatedMouseScroll>,
    panels: Query<(&ComputedNode, &GlobalTransform, &InheritedVisibility, Option<&Popup>), With<FloatingPanel>>,
    mut pages: Query<(&Page, &mut ScrollPosition)>,
    buttons: Query<(
        &Interaction,
        &Action,
        Option<&bevy::ui::RelativeCursorPosition>,
    )>,
    mut mode_buttons: Query<(&Action, &mut Node)>,
) {
    if !t.active {
        return;
    }
    if t.choosing_map && !library.maps_open {
        library.maps_open = true;
        library.atlas.open(&mut t);
        if !library.atlas.slots.is_empty() {
            library.atlas.select(0);
            library.atlas.status = "New map starts a separate settlement.".into();
        }
    }
    for (action, mut node) in &mut mode_buttons {
        let pending = library.atlas.pending_reset.is_some();
        let show = match action {
            Action::Maps => !t.choosing_map,
            Action::Home => t.choosing_map,
            Action::ResetMap => !t.choosing_map && library.atlas.selected.is_some() && !pending,
            Action::ConfirmReset | Action::CancelReset => pending,
            Action::Play => !pending,
            _ => continue,
        };
        node.display = if show { Display::Flex } else { Display::None };
    }
    if t.game_only && t.command.as_deref() == Some("Maps") {
        t.command = None;
        library.maps_open = true;
        library.atlas.open(&mut t);
        library.atlas.select(0);
    }
    if !t.editor_only && t.map.plan.enabled && library.clearing_restore.is_none() {
        library.clearing_restore=Some(library.collapsed);
        library.collapsed=true;
    } else if (t.editor_only || !t.map.plan.enabled) && let Some(restore)=library.clearing_restore.take() {
        library.collapsed=restore;
    }
    if !t.choosing_map && (!t.game_only || t.map.colony.speed != 0) {
        library.advance_weather(&mut t, time.delta_secs());
    }
    library.alt_held = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    let factor = if library.maps_open {
        (win.width() / 1160.).min(win.height() / 676.).clamp(0.1, 2.5)
    } else { scale(&win) };
    if !t.items_open && ui_scale.0 != factor {
        ui_scale.0 = factor;
    }
    if edit.watch {
        t.over_ui = false;
        return;
    }
    let pointer_hits = |node: &ComputedNode, transform: &GlobalTransform, visible: &InheritedVisibility| {
        win.physical_cursor_position().is_some_and(|point| {
            visible.get() && node.size().min_element() > 0.
                && Rect::from_center_size(transform.translation().truncate(), node.size()).contains(point)
        })
    };
    t.over_ui = library.maps_open
        || library.help_open
        // A pressed library tile can retain its Interaction during a drag into the scene.
        // Compare the pointer and laid-out panels in physical pixels, including UI scale.
        || win.physical_cursor_position().is_none()
        || panels.iter().any(|(node, transform, visible, _)| pointer_hits(node, transform, visible));
    if library.collapsed || !library.pane_enabled("assets") || library.maps_open || library.help_open
        || !win.focused || edit.player.is_some() || t.items_open || mouse.just_pressed(MouseButton::Left) {
        library.typing=false;
    }
    if library.typing {
        for event in keyboard.read().filter(|e|e.state.is_pressed()) {
            match event.key_code {
                KeyCode::Escape => {library.query.clear(); library.typing=false;},
                KeyCode::Enter | KeyCode::NumpadEnter => library.typing=false,
                KeyCode::Backspace => {library.query.pop();},
                _ => if let Some(chars)=&event.text {
                    for c in chars.chars().filter(|c|!c.is_control()) {
                        if library.query.chars().count()<48 { library.query.push(c); }
                    }
                }
            }
        }
        keys.reset_all();
    }
    if library.moving_panel { t.over_ui = true; return; }
    let clicked = mouse.just_pressed(MouseButton::Left);
    if let Some(bed) = selected_bed(&t, &edit, &library) {
        if wheel.delta.y != 0. && !clicked && panels.iter().any(|(node, transform, visible, popup)| {
            matches!(popup, Some(Popup::BedOwners)) && pointer_hits(node, transform, visible)
        }) {
            change_bed_page(&t, &mut library, bed, wheel.delta.y < 0.);
            return;
        }
    } else {
        library.bed_roster = None;
    }
    if library.panels_open {
        t.over_ui=true;
        if keys.just_pressed(KeyCode::Escape) {keys.clear_just_pressed(KeyCode::Escape);library.panels_open=false;}
        if clicked {
            let mut keep=false;
            for (&state,&action,_) in &buttons {
                if state==Interaction::Pressed && let Action::TogglePane(id)=action {
                    library.toggle_pane(id); keep=true;
                }
            }
            library.panels_open=keep;
            library.weather_capture=true;
        }
        if !mouse.pressed(MouseButton::Left){library.weather_capture=false;}
        return;
    }
    if (library.help_open || library.layers_open) && keys.just_pressed(KeyCode::Escape) {
        keys.clear_just_pressed(KeyCode::Escape);
        library.help_open = false;
        library.layers_open = false;
        t.over_ui = true;
        return;
    }
    if library.layers_open && clicked && !t.over_ui {
        library.layers_open = false;
        library.weather_capture = true;
        t.over_ui = true;
        return;
    }
    if library.weather_capture {
        t.over_ui = true;
        if !mouse.pressed(MouseButton::Left) {
            library.weather_capture = false;
            library.weather_drag = None;
        }
    }
    if library.weather_open {
        if keys.just_pressed(KeyCode::Escape) {
            keys.clear_just_pressed(KeyCode::Escape);
            library.weather_open = false;
            return;
        }
        if let Some(cursor) = win.cursor_position() {
            let local =
                cursor / factor - library.desk.weather.min;
            if library.desk.hover == Some("weather")
            {
                t.over_ui = true;
                if clicked {
                    library.weather_capture = true;
                    library.weather_drag = (0..3).find(|&i| (local.y - track_y(i)).abs() <= 13.);
                }
            } else if clicked && !library.weather_capture && !t.over_ui {
                // Consume the dismissal press through release, including paint strokes.
                library.weather_open = false;
                library.weather_capture = true;
                t.over_ui = true;
                return;
            }
            if let Some(i) = library.weather_drag {
                let (min, max) = RANGES[i];
                let progress = ((local.x - 20.) / (library.desk.weather.width()-40.).max(1.)).clamp(0., 1.);
                library.cycle_elapsed = 0.;
                t.weather[i] = min + (progress * (max - min) as f32).round() as i32;
                return;
            }
        }
    }
    for event in keyboard.read() {
        if library.maps_open {
            library.atlas.type_key(event);
        }
    }
    if library.maps_open {
        if keys.just_pressed(KeyCode::Escape) {
            keys.clear_just_pressed(KeyCode::Escape);
            library.editing_seed = false;
            if library.atlas.pending_reset.is_some() {
                library.atlas.cancel_reset();
                return;
            }
            if library.atlas.situation {
                library.atlas.situation = false;
                library.atlas.status.clear();
                return;
            }
            t.size = t.map.size;
            t.seed = t.map.seed.unwrap_or(t.seed);
            if t.choosing_map { *menu = crate::menu::Menu::new(true); }
            library.maps_open = false;
            return;
        }
        if library.editing_seed {
            use KeyCode::*;
            if keys.just_pressed(Enter) || keys.just_pressed(NumpadEnter) {
                library.editing_seed = false;
            }
            if keys.just_pressed(Backspace) {
                t.seed /= 10;
                library.atlas.seed_label(&t);
                library.replace_seed = false;
            }
            let digits = [
                Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
            ];
            let pad = [
                Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8,
                Numpad9,
            ];
            for (digit, (key, num)) in digits.into_iter().zip(pad).enumerate() {
                if keys.just_pressed(key) || keys.just_pressed(num) {
                    let prev = if library.replace_seed { 0 } else { t.seed };
                    if let Some(seed) = prev
                        .checked_mul(10)
                        .and_then(|n| n.checked_add(digit as u32))
                    {
                        t.seed = seed;
                        library.atlas.seed_label(&t);
                    }
                    library.replace_seed = false;
                }
            }
        }
    }
    if !library.maps_open
        && !library.collapsed
        && wheel.delta.y != 0.
        && win.cursor_position().is_some_and(|cursor| {
            let p = cursor / factor;
            library.desk.hover == Some("assets") && library.desk.assets.contains(p)
        })
    {
        let nav = !library.narrow && win.cursor_position().unwrap().x / factor - library.desk.assets.min.x < 187.;
        let step = match wheel.unit {
            MouseScrollUnit::Line => if nav { 56. } else { workspace::row(win.height()/factor,library.zoom)*0.5 },
            MouseScrollUnit::Pixel => 1. / factor,
        };
        for (page, mut scroll) in &mut pages {
            if matches!(page,Page::Navigation)==nav {
                scroll.offset_y = (scroll.offset_y-step*wheel.delta.y).max(0.);
            }
        }
    }
    if clicked {
        library.atlas.focus = None;
        library.editing_seed = false;
    }
    if clicked || mouse.pressed(MouseButton::Left) {
        for (&state, &action, pos) in &buttons {
            if state != Interaction::Pressed {
                continue;
            }
            if let Action::HeightSlider(height) = action {
                if let Some(p) = pos.and_then(|v| v.normalized) {
                    let x = p.x.clamp(0., 1.);
                    if height {
                        if t.tool != "Flatten" {
                            t.step = 1 + (x * 3.).round() as i32;
                        }
                    } else {
                        t.brush = 1 + (x * 8.).round() as i32;
                    }
                    t.over_ui = true;
                }
                break;
            }
            if let Action::SizeTrack = action {
                if let Some(p) = pos.and_then(|pos| pos.normalized) {
                    t.size = 44 + 2 * (p.x.clamp(0., 1.) * 78.).round() as i32;
                }
                break;
            }
            if let Action::Density(i, 0) = action {
                if let Some(p) = pos.and_then(|pos| pos.normalized) {
                    t.density[i] =
                        (p.x.clamp(0., 1.) * if i == 4 { 24. } else { 200. }).round() as i32;
                }
                break;
            }
            if !clicked {
                continue;
            }
            t.over_ui = true;
            if !matches!(
                action,
                Action::Panels | Action::Weather | Action::Preset(_) | Action::WeatherCycle | Action::WeatherMotion
            ) {
                library.weather_open = false;
            }
            if !matches!(action, Action::Layers) {
                library.layers_open = false;
            }
            if matches!(action,Action::Section(_) | Action::Tab(_) | Action::Wallpaper | Action::Textures(_)) {
                library.query.clear();
                library.filter=0;
            }
            if !matches!(action, Action::ConfirmReset) {
                library.atlas.cancel_reset();
            }
            match action {
                Action::ResetMap => library.atlas.preview_reset(&t),
                Action::CancelReset => {},
                Action::ConfirmReset => {
                    let result = editor::reset_map(&mut t, &mut edit, &mut library.atlas);
                    library.atlas.cancel_reset();
                    library.atlas.status = result.map_or_else(|err| err, |_| "Map reset.".into());
                }
                Action::BedPage(next) => {
                    if let Some(bed) = selected_bed(&t, &edit, &library) {
                        change_bed_page(&t, &mut library, bed, next);
                    }
                }
                Action::BedOwner(row) => {
                    if let Some(bed) = selected_bed(&t, &edit, &library) {
                        let page = bed_page(&t, &library, bed);
                        let candidate = row.and_then(|row| {
                            bed_candidates(&t).nth(page * BED_ROWS + row).map(|(i, _)| i)
                        });
                        if row.is_none() || candidate.is_some() {
                            edit.dirty |= beds::assign(&mut t.map, bed, candidate);
                        }
                    }
                }
                Action::Search => { library.typing=true; library.wallpaper=false; },
                Action::ClearSearch => { library.query.clear(); library.filter=0; },
                Action::Sidebar => library.narrow=!library.narrow,
                Action::Filter => {library.wallpaper=false; library.filter=(library.filter+1)%4;},
                Action::ResizeCards(delta) => library.zoom=(library.zoom+delta).clamp(-1,2),
                Action::PaintTarget(i) => t.command = Some(format!("PaintTarget {i}")),
                Action::PaintColor(i) => t.command = Some(format!("PaintColor {i}")),
                Action::PaintFinish(i) => t.command = Some(format!("PaintFinish {i}")),
                Action::HeightSlider(_) | Action::SizeTrack => {}
                Action::TerrainMode(name) => t.command = Some(name.into()),
                Action::EditFloor(level) => t.command = Some(format!("EditFloor {level}")),
                Action::Textures(kind) => {
                    library.desk.hidden.remove("assets");
                    library.wallpaper = true;
                    library.collapsed = false;
                    library.surface_tab = kind;
                }
                Action::Panels=>library.panels_open=true,
                Action::TogglePane(_)=>{},
                Action::Help => library.help_open = !library.help_open,
                Action::Layers => library.layers_open = !library.layers_open,
                Action::Collapse => library.collapsed = !library.collapsed,
                Action::Weather => {
                    library.weather_open = !library.weather_open;
                    library.weather_capture = true;
                }
                Action::Preset(i) => {
                    t.weather = PRESETS[i].1;
                    library.cycle_elapsed = 0.;
                }
                Action::WeatherCycle => {
                    if !t.weather_paused {
                        library.cycle = !library.cycle;
                        library.cycle_elapsed = 0.;
                    }
                }
                Action::WeatherMotion => {
                    t.weather_paused = !t.weather_paused;
                    library.cycle_elapsed = 0.;
                }
                Action::Command("Posts")
                    if !t
                        .selected
                        .and_then(|id| t.map.objects.get(id))
                        .is_some_and(|o| o.level > 0) => {}
                Action::Wallpaper => library.wallpaper = !library.wallpaper,
                Action::SurfaceTab(k) => library.surface_tab = k,
                Action::Surface(kind, index) => {
                    library.surface_choice = Some((kind, index));
                    t.command = Some(format!("Surface {} {index}", SURFACES[kind].1));
                }
                Action::Reseed => library.atlas.roll(&mut t),
                Action::Section(i) => {
                    library.collapsed=false;
                    library.folded=library_section(&library)==i && !library.folded && !library.wallpaper;
                    if library_section(&library)!=i || library.wallpaper {
                        library.wallpaper=false;
                        library.tab=categories::menu_tabs(i).find(|&k|k!=WALLPAPER).unwrap_or(TERRAIN_TAB);
                    }
                }
                Action::Tab(k) => {
                    library.desk.hidden.remove("assets");
                    library.folded=false;
                    library.wallpaper = false;
                    library.collapsed = false;
                    library.tab = k;
                    if k == TERRAIN_TAB && !matches!(t.tool.as_str(), "Raise" | "Dig" | "Flatten") {
                        t.command = Some("Raise".into());
                    }
                }
                Action::Command("Pack") => t.map.colony.open = !t.map.colony.open,
                Action::Maps => {
                    library.maps_open = !library.maps_open;
                    if library.maps_open {
                        library.atlas.open(&mut t);
                    } else {
                        t.size = t.map.size;
                        t.seed = t.map.seed.unwrap_or(t.seed);
                    }
                }
                Action::Home => {
                    t.size = t.map.size;
                    t.seed = t.map.seed.unwrap_or(t.seed);
                    library.maps_open = false;
                    *menu = crate::menu::Menu::new(true);
                }
                Action::BackToMap => {
                    library.atlas.situation = false;
                    library.atlas.status.clear();
                }
                Action::Situation(alone) => library.atlas.alone = alone,
                Action::Play if t.game_only && library.atlas.selected.is_none() && !library.atlas.situation => {
                    if library.atlas.names[1].trim().is_empty() {
                        library.atlas.status = "Enter a map name first.".into();
                    } else {
                        library.atlas.situation = true;
                        library.atlas.status.clear();
                    }
                }
                Action::Play => match editor::play_map(&mut t, &mut edit, &library.atlas) {
                    Ok(()) => {
                        t.size = t.map.size;
                        t.seed = t.map.seed.unwrap_or(t.seed);
                        t.choosing_map = false;
                        t.no_autosave = false;
                        library.maps_open = false;
                    }
                    Err(err) => library.atlas.status = err,
                },
                Action::SaveMap => {
                    library.atlas.status =
                        editor::save_named(&mut t, &edit, library.atlas.names[0].clone())
                            .unwrap_or_else(|err| err);
                    library.atlas.refresh(&t);
                }
                Action::Page(next) => {
                    let a = &mut library.atlas;
                    if next && (a.page + 1) * ROWS < a.slots.len() {
                        a.page += 1
                    }
                    if !next {
                        a.page = a.page.saturating_sub(1)
                    }
                }
                Action::Name(i) => {
                    library.atlas.focus = Some(i);
                    library.atlas.replace = true;
                }
                Action::NewMap => library.atlas.new_map(&mut t),
                Action::Size(delta) => t.size = (t.size + delta).clamp(44, 200),
                Action::Seed => {
                    library.editing_seed = true;
                    library.replace_seed = true;
                }
                Action::Biome(i) if t.game_only => {
                    t.biome = i;
                    library.atlas.seed_label(&t);
                }
                Action::Biome(i) => {
                    let was_clearing = t.biome == town_maps::CLEARING;
                    if t.density[3] == town_maps::water(t.biome) {
                        t.density[3] = town_maps::water(i);
                    }
                    t.biome = i;
                    if was_clearing || i == town_maps::CLEARING {
                        library.atlas.reset(&mut t);
                    }
                    library.atlas.roll(&mut t);
                }
                Action::Slot(i) => library.atlas.select(i),
                Action::Density(i, delta) => {
                    t.density[i] = (t.density[i] + delta).clamp(0, if i == 4 { 24 } else { 200 })
                }
                Action::Defaults => library.atlas.reset(&mut t),
                Action::Command(s) | Action::Tool(s) => {
                    if matches!(action, Action::Tool(_)) {
                        library.wallpaper = false;
                        library.surface_choice = None;
                    }
                    t.command = Some(s.into());
                    library.maps_open = false;
                }
            }
            break;
        }
    }
}

pub fn update(
    t: Res<Town>,
    edit: Res<crate::editor::Edit>,
    camera: Single<
        (&Camera, &GlobalTransform),
        (
            With<Camera3d>,
            Without<viewer::PortraitCamera>,
            Without<crate::town_icons::Studio>,
        ),
    >,
    typeface: Res<TownTypeface>,
    mut fonts: Query<&mut TextFont, With<TownLabel>>,
    library: Res<Library>,
    mut sections: Query<
        (
            Has<DragThumbnail>,
            Option<&FloorPicker>,
            Has<LibraryShell>,
            Has<LibraryBody>,
            Option<&Page>,
            Option<&SurfacePage>,
            Option<&Context>,
            Has<MapPanel>,
            Option<&Popup>,
            Option<&WeatherPart>,
            Option<&Gauge>,
            &mut Node,
            &mut Transform,
        ),
        Or<(
            With<DragThumbnail>,
            With<FloorPicker>,
            With<LibraryShell>,
            With<LibraryBody>,
            With<Page>,
            With<SurfacePage>,
            With<Context>,
            With<MapPanel>,
            With<Popup>,
            With<WeatherPart>,
            With<Gauge>,
        )>,
    >,
    mut buttons: Query<(
        &Action,
        &Interaction,
        &mut BackgroundColor,
        &mut BorderColor,
        &Children,
    )>,
    mut labels: Query<(&Line, &mut Text)>,
    icons: Res<crate::town_icons::Icons>,
    win: Single<&Window>,
    kit: Res<crate::town_buildings::HouseKit>,
    mut thumbnails: Query<
        (Option<&Thumbnail>, Option<&Swatch>, &mut ImageNode),
        Or<(With<Thumbnail>, With<Swatch>)>,
    >,
    mut colors: Query<&mut TextColor>,
    mut glyphs: Query<&mut ImageNode, (With<ToolbarIcon>, Without<Thumbnail>, Without<Swatch>)>,
) {
    if !t.active {
        return;
    }
    for mut f in &mut fonts {
        if f.font != typeface.0 {
            f.font = typeface.0.clone();
        }
    }
    let selected = t.selected.and_then(|id| t.map.objects.get(id));
    let pane_state = selected
        .and_then(|f| crate::town_buildings::pane_owner(&t.map, f))
        .map(|(i, p, s)| t.map.objects[i].window_state(p, s));
    let wall = edit.wall.filter(|(id, _, _, _)| Some(*id) == t.selected);
    let corner = edit.corner.filter(|(id, _, _)| Some(*id) == t.selected);
    let section = edit.section.filter(|(id, _, _)| Some(*id) == t.selected);
    let terrain = matches!(t.tool.as_str(), "Raise" | "Dig" | "Flatten");
    let context = match t.tool.as_str() {
        "Paint" => Context::Default,
        "Grow" | "Grass" | "Path" | "Water" | "Sand" => Context::Terrain,
        _ if edit.world_selection_info(&t).is_some()=>Context::World,
        _ if corner.is_some() => Context::Corner,
        _ if section.is_some() => Context::Section,
        _ if selected.is_some_and(town::home) => Context::Building,
        _ if selected.is_some() && edit.multi.len() > 1 => Context::Group,
        _ if selected
            .is_some_and(|o| matches!(o.kind.as_str(), "Window" | "Casement" | "Curtains")) =>
        {
            Context::Window
        }
        _ if selected.is_some_and(|o| o.kind == "Fence") => Context::Fence,
        _ if selected.is_some_and(|o| {
            matches!(o.kind.as_str(), "Wall" | "Palisade" | "Stakes")
        }) =>
        {
            Context::Wall
        }
        _ if selected.is_some_and(|o| o.group != 0 && town::fixture(&o.kind)) => Context::Fixture,
        _ if selected.is_some_and(|o| o.kind == "Stove") => Context::Stove,
        _ if selected.is_some_and(|o| o.kind == "Villager") => Context::Villager,
        _ if selected.is_some_and(beds::is_bed) => Context::Bed,
        _ if selected.is_some() => Context::Prop,
        _ => Context::Default,
    };
    let selected_bed = selected_bed(&t, &edit, &library);
    let owner_page = selected_bed.map(|i| bed_page(&t, &library, i));
    let bed_owner = selected_bed.and_then(|i| beds::owner(&t.map, &t.map.objects[i]));
    let mut owner_rows = [None; BED_ROWS];
    let mut owner_pages = 1;
    if let Some(page) = owner_page {
        owner_pages = bed_page_count(&t);
        for (slot, (_, person)) in owner_rows.iter_mut().zip(bed_candidates(&t).skip(page * BED_ROWS)) {
            *slot = Some((person.name.as_str(), bed_owner.is_some_and(|p| std::ptr::eq(p, person))));
        }
    }
    let mut floors = [false; 16];
    let mut first = 0;
    if context == Context::Building
        && let Some(o) = selected
    {
        for sibling in &t.map.objects {
            if sibling.group == o.group
                && town::home(sibling)
                && let Some(present) = floors.get_mut(sibling.level as usize)
            {
                *present = true;
            }
        }
        // Keep the current floor in view on towers taller than six floors.
        let top = floors.iter().rposition(|v| *v).unwrap_or_default() as i32;
        first = (o.level - 2).clamp(0, (top - 5).max(0));
    }
    let arena_needs = edit.player.as_ref()
        .filter(|_| false && !t.items_open && !t.map.colony.open && !t.map.colony.storage.open)
        .and_then(|player| t.map.objects.get(player.index))
        .and_then(|o| o.person.as_ref())
        .map(|p| crate::town_colony::values(p));
    let dragging = edit.library_drag && t.over_ui && icons.rect(&t.tool).is_some();
    for (
        ghost,
        picker,
        shell,
        body,
        tab,
        surface,
        ctx,
        popup,
        overlay,
        weather,
        gauge,
        mut n,
        mut transform,
    ) in &mut sections
    {
        if matches!(overlay, Some(Popup::ArenaHud)) {
            n.display = if arena_needs.is_some() { Display::Flex } else { Display::None };
            continue;
        }
        if let Some(Popup::ArenaPip(need, i)) = overlay {
            if let Some(values) = arena_needs {
                let fraction = (values[*need] / 10. - *i as f32).clamp(0., 1.);
                n.height = Val::Px(20. * fraction);
            }
            continue;
        }
        if let Some(Popup::Handle(k)) = overlay {
            let (cam, pose) = *camera;
            let factor = scale(&win);
            let viewport = vec2(win.width(), win.height()) / factor;
            let project = |p| cam.world_to_viewport(pose, p).ok().map(|v| v / factor);
            let pos = selected
                .filter(|o| {
                    (library.alt_held || *k == 4 && wall.is_some())
                        && t.tool == "Select"
                        && (context == Context::Building
                            || (*k < 4
                                && matches!(
                                    o.kind.as_str(),
                                    "Bridge"
                                        | "Bench"
                                        | "Table"
                                        | "Desk"
                                        | "Rug"
                                        | "Palisade"
                                        | "Counter"
                                )))
                })
                .and_then(|o| {
                    if *k == 4 {
                        if let Some((_, _, side, _)) = wall {
                            let pt = project(crate::editor::side_handle(&t.map, o, side))?;
                            let x = pt.x.clamp(
                                if library.collapsed { 70. } else { LEFT + 63. },
                                viewport.x - 68.,
                            );
                            let y = (pt.y - 36.).clamp(100., viewport.y - 210.);
                            return Some(vec2(x - 55., y - 17.));
                        }
                        let center = t
                            .map
                            .frame(o)
                            .transform_point(o.center() + Vec3::Y * (t.map.base(o) + town::LEVEL));
                        let mut pt = project(center)?;
                        pt.y -= 68.;
                        return Some(pt - vec2(55., 17.));
                    }
                    let point = crate::editor::side_handle(&t.map, o, *k);
                    let pt = project(point)?;
                    let axis =
                        t.map.frame(o).rotation * if *k % 2 == 0 { Vec3::Z } else { Vec3::X };
                    let dir = project(point + axis)? - pt;
                    let rotation = Quat::from_rotation_z(dir.y.atan2(dir.x));
                    if transform.rotation != rotation {
                        transform.rotation = rotation;
                    }
                    Some(pt - Vec2::splat(13.))
                });
            if let Some(pt) = pos.filter(|v| {
                v.is_finite()
                    && v.x > if library.collapsed { 5. } else { LEFT }
                    && v.x < viewport.x - 30.
                    && v.y > 77.
                    && v.y < viewport.y - 80.
            }) {
                n.display = Display::Flex;
                n.left = Val::Px(pt.x);
                n.top = Val::Px(pt.y);
            } else if n.display != Display::None {
                n.display = Display::None;
            }
            continue;
        }
        if let Some(Popup::Thumb(height)) = overlay {
            let progress = if *height {
                (t.step.clamp(1, 4) - 1) as f32 / 3.
            } else {
                (t.brush.clamp(1, 9) - 1) as f32 / 8.
            };
            let left = Val::Px(progress * (library.desk.span("terrain", 274., win.width()/scale(&win)) - 36.) - 7.);
            if n.left != left {
                n.left = left;
            }
            continue;
        }
        if let Some(which @ (Popup::RoofBadge | Popup::CornerBadge)) = overlay {
            let (cam, pose) = *camera;
            let factor = scale(&win);
            let xy = selected
                .filter(|_| !library.alt_held && !edit.dragging())
                .and_then(|o| {
                    let frame = t.map.frame(o);
                    let y = t.map.base(o) + town::LEVEL;
                    let project = |u: f32, v: f32| {
                        cam.world_to_viewport(pose, frame.transform_point(vec3(u, y, v)))
                            .ok()
                            .map(|v| v / factor)
                    };
                    if matches!(which, Popup::CornerBadge) {
                        let (_, p, k) = corner?;
                        let (x, z) = [(1., 1.), (1., 0.), (0., 0.), (0., 1.)][k % 4];
                        project(p.x as f32 + x, p.y as f32 + z).map(|pt| pt + vec2(14., -19.))
                    } else {
                        let (_, a, b) = section?;
                        let lo = a.min(b).as_vec2();
                        let hi = a.max(b).as_vec2() + Vec2::ONE;
                        let mut right = f32::NEG_INFINITY;
                        for x in [lo.x, hi.x] {
                            for z in [lo.y, hi.y] {
                                right = right.max(project(x, z)?.x);
                            }
                        }
                        let mid = (lo + hi) * 0.5;
                        Some(vec2(right - 4., project(mid.x, mid.y)?.y - 50.))
                    }
                });
            if let Some(pt) = xy.filter(|p| {
                p.is_finite()
                    && p.x > -100.
                    && p.x < win.width() / factor
                    && p.y > 0.
                    && p.y < win.height() / factor
            }) {
                n.display = Display::Flex;
                n.left = Val::Px(pt.x.clamp(
                    if library.collapsed { 14. } else { 292. },
                    win.width() / factor - 116.,
                ));
                n.top = Val::Px(pt.y.clamp(88., win.height() / factor - 244.));
            } else if n.display != Display::None {
                n.display = Display::None;
            }
            continue;
        }
        if ghost {
            if dragging && let Some(pos) = win.cursor_position() {
                let cursor = pos / scale(&win);
                n.display = Display::Flex;
                n.left = Val::Px(cursor.x - 39.);
                n.top = Val::Px(cursor.y - 52.);
            } else if n.display != Display::None {
                n.display = Display::None;
            }
            continue;
        }
        if let Some(FloorPicker(level)) = picker {
            let slot = level - first;
            let display = if (0..6).contains(&slot) && floors[*level as usize] {
                Display::Flex
            } else {
                Display::None
            };
            let left = Val::Px(54. + 33. * slot as f32);
            if n.display != display {
                n.display = display
            }
            if n.left != left {
                n.left = left
            }
            continue;
        }
        if shell {
            let h = library.desk.height(&library, win.height() / scale(&win));
            if n.height != Val::Px(h) {
                n.height = Val::Px(h);
            }
            continue;
        }
        if let Some(WeatherPart::Fill(i)) = weather {
            let (min, max) = RANGES[*i];
            let width = Val::Px((library.desk.span("weather", WEATHER_WIDTH, win.width()/scale(&win)) - 40.) * (t.weather[*i] - min) as f32 / (max - min) as f32);
            if n.width != width {
                n.width = width;
            }
            continue;
        }
        if let Some(Gauge(i)) = gauge {
            let fraction = match *i {
                5 => (t.size - 44) as f32 / 156.,
                4 => t.density[4] as f32 / 24.,
                _ => t.density[*i] as f32 / 200.,
            };
            let width = Val::Px(182. * fraction.clamp(0., 1.));
            if n.width != width {
                n.width = width;
            }
            continue;
        }
        if let Some(kind @ (Popup::Fishing | Popup::Tension | Popup::Landed)) = overlay {
            let meter = edit.player.as_ref().and_then(|p| p.fishing_meter());
            n.display = if meter.is_some() && !t.items_open && !t.map.colony.open { Display::Flex } else { Display::None };
            if let Some((tension, landed)) = meter {
                match kind {
                    Popup::Tension => n.left = Val::Px(12. + 200. * tension),
                    Popup::Landed => n.width = Val::Px(200. * landed),
                    _ => {}
                }
            }
            continue;
        }
        if matches!(overlay, Some(Popup::Search | Popup::SearchFill)) {
            let progress = edit.player.as_ref().and_then(|p| p.search_progress());
            n.display = if progress.is_some() && !t.items_open && !t.map.colony.open && !t.map.colony.storage.open {
                Display::Flex
            } else { Display::None };
            if matches!(overlay, Some(Popup::SearchFill)) {
                n.width = Val::Px(178. * progress.unwrap_or_default());
            }
            continue;
        }
        if matches!(overlay,Some(Popup::Recovery | Popup::RecoveryFill)) {
            let size=edit.player.as_ref().and_then(|p|recovery_width(p.swing));
            n.display=if size.is_some() && !t.items_open && !t.map.colony.open {Display::Flex} else {Display::None};
            if matches!(overlay,Some(Popup::RecoveryFill)){n.width=Val::Px(size.unwrap_or_default());}
            continue;
        }
        if matches!(overlay, Some(Popup::WindowActions)) {
            let fishing = edit.player.as_ref().and_then(|p| p.fishing_pose()).is_some();
            n.top = if fishing { Val::Px(66.) } else { Val::Auto };
            n.bottom = if fishing { Val::Auto } else { Val::Px(ACTIONS_BOTTOM) };
        }
        let visible = (matches!(overlay, Some(Popup::WindowActions))
            && !t.items_open
            && !t.map.colony.open
            && edit.player.as_ref().is_some_and(|p| p.has_target())
            && !t.map.colony.storage.open)
            || ((matches!(overlay, Some(Popup::FenceUpgrade)) && context == Context::Fence
                || matches!(overlay, Some(Popup::FenceGate)) && context == Context::Prop
                    && selected.is_some_and(|o| o.kind == "Fence Gate")
                || matches!(overlay, Some(Popup::RemoveProp)) && context == Context::Prop
                    && selected.is_some_and(|o| (o.kind == "Outhouse" || o.kind.starts_with("Workshop/"))
                        && crate::settlement::work::removable_prop(o)))
                && t.game_only && edit.player.is_none() && !t.items_open
                && !t.map.colony.open && !t.map.colony.storage.open
                && t.dock == crate::settlement_ui::Dock::Closed && t.tool == "Select")
            || matches!(overlay,Some(Popup::Editor) if !t.game_only && edit.player.is_none() && !t.items_open && (t.dock==crate::settlement_ui::Dock::Build || library.maps_open || library.layers_open || library.help_open || library.panels_open || library.weather_open))
            || matches!(overlay,Some(Popup::Walking) if edit.player.is_some() && !t.items_open)
            || matches!(overlay,Some(Popup::Chosen(alone)) if *alone==library.atlas.alone)
            || matches!(overlay,Some(Popup::Browser) if !library.atlas.situation)
            || matches!(overlay,Some(Popup::Overview) if library.atlas.selected.is_some())
            || matches!(overlay,Some(Popup::Launch) if t.choosing_map)
            || matches!(overlay,Some(Popup::CurrentMap) if !t.choosing_map)
            || matches!(overlay,Some(Popup::Valley) if t.game_only && library.atlas.selected.is_none() && !library.atlas.situation)
            || matches!(overlay,Some(Popup::Situation) if t.game_only && library.atlas.situation)
            || matches!(overlay,Some(Popup::Creating) if !t.game_only && library.atlas.selected.is_none())
            || matches!(overlay,Some(Popup::Clearing) if !t.game_only && t.biome == town_maps::CLEARING)
            || matches!(overlay,Some(Popup::MapSize) if !t.game_only && t.biome != town_maps::CLEARING)
            || matches!(overlay,Some(Popup::Generated) if !t.game_only && t.biome < 5)
            || matches!(overlay,Some(Popup::MapRow(i)) if library.atlas.page*ROWS+i<library.atlas.slots.len())
            || (matches!(overlay, Some(Popup::Terrain)) && terrain && !library.weather_open)
            || (matches!(overlay, Some(Popup::PaintPanel))
                && t.tool == "Paint"
                && !library.weather_open)
            || matches!(overlay,Some(Popup::Categories(i)) if !library.folded && *i==library_section(&library))
            || (body && !library.collapsed)
            || (popup && library.maps_open)
            || (matches!(overlay, Some(Popup::Help)) && library.help_open)
            || (matches!(overlay, Some(Popup::Layers)) && library.layers_open)
            || (matches!(overlay, Some(Popup::BedOwners)) && owner_page.is_some())
            || matches!(overlay, Some(Popup::BedOwnerRow(i)) if owner_rows[*i].is_some())
            || (weather.is_some() && library.weather_open)
            || surface
                .is_some_and(|p| library.wallpaper && p.0.is_none_or(|k| k == library.surface_tab))
            || tab.is_some_and(|p| match p { Page::Navigation=>!library.narrow,Page::Results=>!library.wallpaper })
            || ctx == Some(&context);
        let display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if n.display != display {
            n.display = display;
        }
    }
    for (thumbnail, swatch, mut image) in &mut thumbnails {
        if let Some(Swatch(i)) = swatch {
            let handle = &kit.textures[*i];
            if &image.image != handle {
                image.image = handle.clone();
            }
            continue;
        }
        let Some(Thumbnail(name)) = thumbnail else {
            continue;
        };
        let ghost = name.is_empty();
        if ghost && !dragging {
            continue;
        }
        let name = if ghost { t.tool.as_str() } else { *name };
        if let Some((handle, tile)) = icons.build(name) {
            let rect = Some(tile);
            if image.image != handle || image.rect != rect {
                image.image = handle;
                image.rect = rect;
                image.color = if ghost {
                    Color::srgba(1., 1., 1., 0.78)
                } else {
                    Color::WHITE
                };
            }
        }
    }
    let mut tooltip: Option<&str> = None;
    for (&a, &state, mut bg, mut edge, children) in &mut buttons {
        if state == Interaction::Hovered {
            tooltip = match a {
                Action::Tool("Select") => Some("Select and move"),
                Action::Tool("Pan") => Some("Pan"),
                Action::Tool("Orbit") => Some("Orbit and tilt"),
                Action::Tool("Paint") => Some("Paint"),
                Action::Tool("Erase") => Some("Erase"),
                Action::Tool(name) if name.starts_with("Workshop/") => name.strip_prefix("Workshop/"),
                Action::Tool(name) if items::pickup(name).is_some() => Some("Place a pickup for Nearby"),
                Action::Command("Undo") => Some("Undo  (Ctrl+Z)"),
                Action::Command("Redo") => Some("Redo  (Ctrl+Y)"),
                Action::Command("Grid") => Some("Toggle grid"),
                Action::Command("Waves") => Some(if t.map.colony.waves.enabled { "Stop nightly zombie waves" } else { "Start nightly zombie waves at 22:00" }),
                Action::Command("Dusk") => Some("Skip to night or morning"),
                Action::Textures(_) => Some("Open wallpaper"),
                Action::Command("Handle 4") => Some("Drag up to add floors or down to remove them"),
                Action::Command(s) if s.starts_with("Handle ") => Some("Drag to resize this side"),
                Action::Command("Deselect") => Some("Deselect"),
                Action::Command("Posts") => selected.map(|o| {
                    if o.level == 0 {
                        "Select an upper floor to toggle support posts"
                    } else if o.hide_posts {
                        "Show support posts on this floor"
                    } else {
                        "Hide support posts on this floor"
                    }
                }),
                Action::WeatherCycle if t.weather_paused => Some("Enable Motion to cycle weather"),
                Action::WeatherCycle => Some("Change weather every 40 seconds"),
                Action::WeatherMotion => Some("Animate wind, water and precipitation"),
                Action::Command("Smoke") => selected.map(|o| {
                    [
                        "Smoke · Auto",
                        "Smoke · Light",
                        "Smoke · Heavy",
                        "Smoke · Off",
                    ][o.smoke % 4]
                }),
                Action::Help => Some("Hearth field guide"),
                Action::Tab(TERRAIN_TAB) => Some("Terrain"),
                Action::Tab(tab) if !MENU_PAGES.snapshot()[tab].visible => Some("Browse model variants"),
                Action::Command("Zoom100") => Some("Zoom to 100%"),
                Action::Command("Plan") => Some("Toggle plan view"),
                Action::Command("Overview") => Some("Map overview"),
                Action::Command("ResetView") => Some("Reset view"),
                Action::Command("Rotate") => Some("Rotate  (R)"),
                Action::Command(cmd @ ("Copy" | "Paste" | "Delete")) => Some(cmd),
                _ => None,
            }
        }

        let active = match a {
            Action::BedOwner(Some(i)) => owner_rows[i].is_some_and(|(_, owns_bed)| owns_bed),
            Action::PaintTarget(i) => t.paint_target == i,
            Action::PaintColor(i) => t.palette == i,
            Action::PaintFinish(i) => t.paint_finish.unwrap_or(12) == i,
            Action::EditFloor(level) => selected.is_some_and(|o| o.level == level),
            Action::Command("WindowClosed") => selected.is_some_and(|o| {
                matches!(o.kind.as_str(), "Window" | "Casement")
                    && pane_state.map_or(o.kind == "Window", |s| s == 0)
            }),
            Action::Command("WindowOpen") => pane_state.map_or_else(
                || selected.is_some_and(|o| o.kind == "Casement"),
                |s| s == 1,
            ),
            Action::Command("Curtains") => {
                selected.is_some_and(|o| o.kind == "Curtains") && pane_state.unwrap_or(0) == 0
            }
            Action::Tool(name) | Action::TerrainMode(name) => t.tool == name,
            Action::Search=>library.typing,
            Action::Filter=>library.filter!=0,
            Action::Section(i) => library_section(&library)==i && library.query.is_empty() && library.filter==0,
            Action::Tab(k) => !library.wallpaper && library.query.is_empty() && library.filter==0 && library.tab == k,
            Action::Wallpaper => library.wallpaper,
            Action::SurfaceTab(k) => library.surface_tab == k,
            Action::Surface(k, i) => library.surface_choice == Some((k, i)),
            Action::Slot(k) => library.atlas.selected == Some(library.atlas.page * ROWS + k),
            Action::Name(i) => library.atlas.focus == Some(i),
            Action::Situation(alone) => library.atlas.alone == alone,
            Action::Play | Action::SaveMap => true,
            Action::Command("Pack") => t.map.colony.open,
            Action::Biome(k) => t.biome == k,
            Action::Seed => library.editing_seed,
            Action::Maps => library.maps_open,
            Action::Weather => library.weather_open,
            Action::WeatherCycle => library.cycle && !t.weather_paused,
            Action::WeatherMotion => !t.weather_paused,
            Action::Command("Posts") => selected.is_some_and(|o| o.level > 0 && !o.hide_posts),
            Action::Preset(i) => t.weather == PRESETS[i].1,
            Action::Command("Plan") => edit.plan,
            Action::Command("Grid") => t.grid,
            Action::Command("Waves") => t.map.colony.waves.enabled,
            Action::Command("Dusk") => t.night_factor() >= 0.5,
            Action::Command("Auto") => edit.auto,
            Action::Layers => library.layers_open,
            Action::Panels=>library.panels_open,
            Action::TogglePane(id)=>library.pane_enabled(id),
            Action::Help => library.help_open,
            Action::Command(cmd) if cmd.starts_with("Layer ") => {
                !edit.auto && cmd[6..].parse::<i32>().ok() == Some(t.cut)
            }
            Action::Command(cmd @ ("Hip" | "Gable" | "Flat" | "Terrace")) => {
                selected.is_some_and(|o| {
                    let chosen = edit
                        .section
                        .filter(|q| Some(q.0) == t.selected)
                        .map_or(o.roof, |(_, a, _)| o.roof_at(a));
                    let style = match chosen {
                        1 => "Flat",
                        2 => "Terrace",
                        4 => "Hip",
                        5 => "Gable",
                        0 if matches!(o.kind.as_str(), "Tower" | "Keep") => "Hip",
                        0 => "Gable",
                        _ => "",
                    };
                    style == cmd
                })
            }
            _ => false,
        };
        let disabled = matches!(a, Action::WeatherCycle) && t.weather_paused
            || matches!(a, Action::BedPage(false)) && owner_page == Some(0)
            || matches!(a, Action::BedPage(true)) && owner_page == Some(owner_pages - 1)
            || matches!(a, Action::BedOwner(None)) && bed_owner.is_none()
            || matches!(a, Action::Command("Posts")) && !selected.is_some_and(|o| o.level > 0);
        let hover = state != Interaction::None && !disabled;
        if let Action::PaintColor(i @ 1..) = a {
            bg.0 = rgb(town::COLORS[i]);
            edge.0 = rgb(if active {
                0x172429
            } else if hover {
                GOLD
            } else {
                PAPER
            });
            continue;
        }
        let handle = matches!(a,Action::Command(s) if s.starts_with("Handle "));
        let fill = match (active,hover,a) {
            (_,true,Action::Play | Action::NewMap) => 0x94672d,
            (_,_,Action::Play | Action::NewMap) => 0x775024,
            (false,false,Action::Slot(_)) => 0x1b231f,
            (true,true,_) => 0x4c422f,
            (true,_,_) => 0x413928,
            (_,true,_) => 0x3b3e33,
            (_,_,Action::Command("Delete") | Action::Tool("Erase")) => 0x482f27,
            (_,_,Action::Section(_)) => PAPER,
            _ => TILE,
        };
        bg.0 = rgb(fill);
        edge.0 = rgb(if active || handle || matches!(a, Action::NewMap) { GOLD } else if hover {0xab9262}
            else if matches!(a,Action::Section(_)) {PAPER} else {RULE});
        for &child in children {
            let target = rgb(if matches!(a, Action::Play | Action::NewMap) {0xffefd1} else if disabled {0x89988e} else if active {GOLD} else {INK});
            if let Ok(mut img) = glyphs.get_mut(child) {
                if img.color != target {
                    img.color = target;
                }
                if matches!(a, Action::Collapse) {
                    let x = if library.collapsed { 720. } else { 672. };
                    img.rect = Some(Rect::new(x, 0., x + 48., 48.));
                }
            }
            if let Ok(mut color) = colors.get_mut(child) {
                if color.0 != target {
                    color.0 = target;
                }
            }
        }
    }
    for (line, mut text) in &mut labels {
        let value = match line {
            Line::LevelHandle => selected.map_or_else(String::new, |o| {
                format!(
                    "Floor {} / {}",
                    o.level + 1,
                    floors.iter().filter(|v| **v).count()
                )
            }),
            Line::Dimensions => section.map_or_else(String::new, |(_, a, b)| {
                let size = (a - b).abs() + IVec2::ONE;
                format!("{} × {}", size.x, size.y)
            }),
            Line::BrushWidth => format!("Brush · {} × {}", t.brush, t.brush),
            Line::PaintStatus => match t.paint_target {
                1 => "Drag to paint wall tiles. Hold Shift to fill a wall.",
                2 => "Drag to paint roof tiles.",
                3 => "Click or drag across individual props.",
                4 => "Click a building to fill it.",
                5 => "Drag across the ground to paint tiles.",
                _ => "Click a surface to paint it.",
            }
            .into(),
            Line::HeightLabel(true) if t.tool == "Flatten" => "Level".into(),
            Line::HeightLabel(true) => format!("{:.2} m", t.step.clamp(1, 4) as f32 * 0.25),
            Line::HeightLabel(false) => format!("{} × {}", t.brush, t.brush),
            Line::Zoom => format!("{:.0}%", 2100. / edit.zoom),
            Line::Floor if edit.auto => "Auto floors".into(),
            Line::Floor if t.cut == 99 => "Roofs".into(),
            Line::Floor if t.cut == 0 => "Ground".into(),
            Line::Floor => format!("Floor {}", t.cut + 1),
            Line::SurfaceHint if selected.is_some_and(town::home) => {
                "Choose a finish to apply it to the selected building.".into()
            }
            Line::SurfaceHint => "Choose a finish, then click buildings to apply it.".into(),
            Line::Search => if library.query.is_empty() && !library.typing {"Search all assets...".into()}
                else {format!("{}{}",library.query.chars().rev().take(22).collect::<String>().chars().rev().collect::<String>(), if library.typing {"|"} else {""})},
            Line::Sidebar => if library.narrow {"› Categories"} else {"‹ Categories"}.into(),
            Line::Filter => ["Filter  ·  All","Pickups","Scenery","Variants"][library.filter].into(),
            Line::ThumbSize => format!("{}%", 100+15*i32::from(library.zoom)),
            Line::ScrollHint if library.wallpaper => String::new(),
            Line::ScrollHint if library.desk.count==0 => "No matches   ·   Clear search or change filter".into(),
            Line::ScrollHint => format!("{}   ·   {} asset{}   ·   Drag to place",
                if library.query.is_empty() && library.filter==0 {MENU_PAGES.snapshot()[library.tab].title} else {"All categories"}, library.desk.count,if library.desk.count==1 {""}else{"s"}),
            Line::Waves => {
                let w = &t.map.colony.waves;
                if !w.enabled { "Initiate waves".into() }
                else if (360.0..1320.0).contains(&t.map.colony.minutes) { format!("Wave {} at dusk", w.night.saturating_add(1)) }
                else { format!("Stop wave {}", w.night.max(1)) }
            }
            Line::Clock => {
                let m = t.map.colony.minutes as u32;
                format!("{:02}:{:02}", m / 60, m % 60)
            }
            Line::PanePrevious => edit
                .player
                .as_ref()
                .map_or_else(String::new, |p| p.use_label(-1)),
            Line::PaneAction => edit
                .player
                .as_ref()
                .map_or_else(String::new, |p| p.use_label(0)),
            Line::PaneHint => edit
                .player
                .as_ref()
                .map_or_else(String::new, |p| p.use_label(1)),
            Line::ArenaKills => String::new(),
            Line::Walk if edit.player.as_ref().is_some_and(|p| p.sleeping(&t.map)) => {
                let m = t.map.colony.minutes as u32;
                format!(
                    "Sleeping   |   {:02}:{:02}   |   30x speed\nE  Wake up",
                    m / 60,
                    m % 60
                )
            }
            Line::Walk => edit.player.as_ref().map_or_else(String::new, |p| {
                if let Some((message,_))=&p.feedback {
                    message.clone()
                } else if let Some((_,_,_,age)) = p.landing() {
                    if age >= 0.62 && p.release_toss().is_none() {
                        "LMB   Keep          RMB   Release".into()
                    } else { String::new() }
                } else if t.map.objects[p.index].person.as_ref().is_some_and(|v| v.equipment.weapon == crate::care::BANDAGE) {
                    "LMB   Bandage worst bleed".into()
                } else if p.draw.is_some() || p.swim>0.5 || p.has_target() {
                    p.prompt.clone()
                } else {
                    String::new()
                }
            }),
            Line::MapName(i) => library.atlas.label(*i),
            Line::Page => format!(
                "{} / {}",
                library.atlas.page + 1,
                library.atlas.slots.len().div_ceil(ROWS).max(1)
            ),
            Line::Saved(i) => library
                .atlas
                .slots
                .get(library.atlas.page * ROWS + i)
                .map_or(String::new(), |(_, n)| town_maps::short(n, 19)),
            Line::Status => library.atlas.status.clone(),
            Line::Subtitle(i) => library.atlas.subtitles.get(library.atlas.page*ROWS+i).cloned().unwrap_or_default(),
            Line::SaveCount if library.atlas.slots.is_empty() => "No saved maps".into(),
            Line::SaveCount => format!("Saved maps   ·   {}", library.atlas.slots.len()),
            Line::MapTitle if library.atlas.situation => format!("Maps    /    {}    /    Situation",town_maps::short(&library.atlas.names[1], 28)),
            Line::MapTitle => library
                .atlas
                .selected
                .and_then(|i| library.atlas.slots.get(i))
                .map_or("Terraformer".into(), |(_, n)| town_maps::short(n, 28)),
            Line::Play => {
                if t.game_only && library.atlas.selected.is_none() && !library.atlas.situation {
                    "Choose situation".into()
                } else if library.atlas.situation {
                    "Start settlement".into()
                } else if library.atlas.current_selected() && !t.choosing_map {
                    "Resume".into()
                } else {
                    if t.editor_only { "Open".into() } else { "Play settlement".into() }
                }
            }
            Line::Density(4) => t.density[4].to_string(),
            Line::Size => format!("{} × {}", t.size, t.size),
            Line::Seed if library.editing_seed => format!("{}|", t.seed),
            Line::Seed => format!("{}   ·   Edit", t.seed),
            Line::Weather(2) => format!("{} °C", t.weather[2]),
            Line::Weather(i) => format!("{}%", t.weather[*i]),
            Line::Density(i) => format!("{}%", t.density[*i]),
            Line::Notice if wall.is_some() && tooltip.is_none() && !edit.dragging() => {
                "Drag the floor handle up to add a storey or down to remove it".into()
            }
            Line::Notice => tooltip.unwrap_or(&t.notice).to_string(),
            Line::BedOwnerStatus => bed_owner
                .map_or_else(|| "Bed · Unassigned".into(), |p| format!("Owner · {}", p.name)),
            Line::BedOwnerName(i) => match owner_rows[*i] {
                Some((name, true)) => format!("{name} · Owner"),
                Some((name, false)) => name.into(),
                None => String::new(),
            },
            Line::BedOwnerPage => match owner_page {
                Some(0) if owner_rows[0].is_none() => "No villagers".into(),
                Some(page) if owner_pages > 1 => format!("{} / {owner_pages}", page + 1),
                _ => String::new(),
            },
            Line::Info => match (context, selected) {
                (Context::Corner, Some(o)) => {
                    let style = corner.map_or(0, |(_, p, k)| o.corner_at(p, k));
                    format!(
                        "Corner · {}",
                        match style {
                            1 => "Rounded",
                            2 => "Diagonal",
                            _ => "Square",
                        }
                    )
                }
                (Context::Section, Some(o)) => {
                    let (_, a, b) = section.unwrap();
                    let size = (a - b).abs() + IVec2::ONE;
                    let name = if o.roof_at(a) == 2 { "Terrace" } else { "Roof" };
                    format!("{name} · {} × {}", size.x, size.y)
                }
                (Context::Window, Some(o)) => format!("Window · Floor {}", o.level + 1),
                (Context::Bed, _) => "Bed".into(),
                (Context::Building, Some(o)) if wall.is_some() => {
                    format!("Wall · Floor {}", o.level + 1)
                }
                (Context::Building, Some(o)) => format!("{} · {} × {} m", o.kind, o.w, o.d),
                (Context::World,_)=>edit.world_selection_info(&t).unwrap_or_default(),
                (Context::Group, _) => format!("{} selected",edit.multi.len()),
                (Context::Terrain, _) => {
                    format!("{}    ·    Brush {}", t.tool, t.brush)
                }
                (_, Some(o)) if o.kind == "Villager" || crate::town_fauna::creature(o) => {
                    format!("{}   {} HP", card_name(&o.kind), o.hp())
                }
                (_, Some(o)) => format!(
                    "{}    ·    {} × {}    ·    Floor {}",
                    card_name(&o.kind),
                    o.w,
                    o.d,
                    o.level + 1
                ),
                _ => format!("{}    ·    {}°", card_name(&t.tool), t.rotation.rem_euclid(4) * 90),
            },
            Line::Hint if matches!(t.tool.as_str(),"Plan:Stockpile"|"Plan:Pasture"|"Plan:Expand"|"Plan:Shrink") => "Drag to paint   ·   Shift-drag rectangle   ·   Right-click to finish".into(),
            Line::Hint if t.tool.starts_with("Plan:") => "Left drag to mark   ·   Right-click or Esc to finish".into(),
            Line::Hint if terrain => "Drag to sculpt terrain   ·   Ctrl+Z to undo".into(),
            Line::Hint if edit.library_drag => "Release to place   ·   R to rotate".into(),
            Line::Hint => match t.tool.as_str() {
                "Paint" => "Paint surfaces   ·   Middle-click to sample   ·   Ctrl+Z to undo",
                "Select" => "Select and move   ·   Right drag to pan   ·   Wheel to zoom",
                "Pan" => "Drag to pan   ·   Esc to select",
                "Orbit" => "Drag to orbit and tilt   ·   Esc to select",
                "Erase" => "Click to erase   ·   Ctrl+Z to undo",
                "Floor" | "Balcony" => {
                    "Choose a floor above, then drag tiles. Shift removes tiles."
                }
                "Railing" => "Drag along a floor edge. Shift removes rails.",
                "Wall" => "Drag edges to enclose a room. Shift opens walls.",
                "Open wall" => "Click a wall or drag along its base. Wall restores it.",
                "Door" | "Window" | "Opening" | "Casement" => {
                    "Click a building wall to change it   ·   Ctrl+Z to undo"
                }
                _ => "Click to place   ·   R to rotate   ·   Ctrl+Z to undo",
            }
            .into(),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}

#[derive(Component)]
pub(crate) struct Preview;
#[derive(Component)]
pub(crate) struct Summary;
pub fn map_preview(
    t: Res<Town>,
    library: Res<Library>,
    mut last: Local<Option<(i32, u32, usize, [i32; 5], Option<usize>, u64, bool, bool, bool)>>,
    mut image: Single<(&mut ImageNode, &mut Node), With<Preview>>,
    mut caption: Single<(&mut Text, &mut Node), (With<Summary>, Without<Preview>)>,
    mut details: Query<(&WorldValue, &mut Text), Without<Summary>>,
    mut thumbs: Query<(&SaveThumb, &mut ImageNode), Without<Preview>>,
    icons: Res<crate::town_icons::Icons>,
    mut supplies: Query<(&SituationItem, &mut ImageNode), (Without<Preview>, Without<SaveThumb>)>,
    mut thumb_page: Local<Option<(usize, usize, u64)>>,
    mut images: ResMut<Assets<Image>>,
) {
    if !library.maps_open {
        *last = None;
        *thumb_page = None;
        return;
    }
    let a = &library.atlas;
    let page = (a.page, a.slots.len(), t.revision);
    if *thumb_page != Some(page) {
        for (row, mut node) in &mut thumbs {
            if let Some(thumb) = a.thumbnails.get(a.page * ROWS + row.0) {
                node.image = images.add(thumb.clone());
            }
        }
        *thumb_page = Some(page);
    }
    let key = (
        t.size,
        t.seed,
        t.biome,
        t.density,
        a.selected,
        t.revision,
        a.pending_reset.is_some(),
        a.alone,
        a.situation,
    );
    if *last == Some(key) {
        return;
    }
    *last = Some(key);
    let generated;
    let m = match a.selected {
        None => {
            generated = a.generate(&t);
            &generated
        }
        Some(_) => a.pending_reset.as_deref().or(a.saved.as_ref()).unwrap_or(&t.map),
    };
    let saved = a.selected.is_some();
    let (png, mut summary, values) = town_maps::preview_layout(m);
    image.0.image = images.add(png);
    for (i, mut value) in &mut details {
        value.0 = values[i.0].clone();
    }
    (*image.1, *caption.1) = if saved {
        (
            rect(380., 115., 418., 418.),
            Node {
                display: Display::None,
                ..default()
            },
        )
    } else if a.situation {
        for (item, mut node) in &mut supplies {
            if let Some((handle, tile)) = icons.item(item.0) {
                node.image = handle;
                node.rect = Some(tile);
            }
        }
        summary = format!("Terrain    ·    {}", town_maps::LANDSCAPES[t.biome]);
        (rect(852., 174., 210., 210.), rect(853., 396., 210., 26.))
    } else if t.game_only {
        if t.biome == town_maps::DRY_PLAINS {
            summary = format!("{} × {}   ·   Seed {}   ·   No surface water\nBuild a well under Utilities for drinking and washing.", m.size, m.size, t.seed);
        }
        (rect(380., 116., 368., 368.), rect(380., 496., 694., 46.))
    } else {
        (rect(380., 117., 368., 368.), rect(380., 490., 632., 40.))
    };
    *caption.0 = Text::new(summary);
}

#[test]
fn cycle_follows_web_presets_and_pauses_with_motion() {
    let mut library = Library {
        cycle: true,
        ..default()
    };
    let mut t = Town {
        weather: PRESETS[1].1,
        ..default()
    };
    for next in [2, 3, 4, 5, 3, 0, 6, 7, 8, 6, 0, 1] {
        let current = t.weather;
        for _ in 0..159 {
            library.advance_weather(&mut t, 0.25);
        }
        assert_eq!(current, t.weather);
        t.weather_paused = true;
        let at = t.weather_time;
        library.advance_weather(&mut t, 0.25);
        assert_eq!((t.weather_time, t.weather), (at, current));
        t.weather_paused = false;
        library.advance_weather(&mut t, 0.25);
        assert_eq!(PRESETS[next].1, t.weather);
    }
}

#[derive(Component)]
pub(crate) struct SkyDot(bool);
fn orbit(phase: f32) -> (f32, f32) {
    let (s, c) = (phase * std::f32::consts::PI).sin_cos();
    (46. - 30. * c, 34. - 20. * s)
}
pub(crate) fn sky_clock(t: Res<Town>, mut dots: Query<(&SkyDot, &mut Node, &mut BackgroundColor)>) {
    let m = t.map.colony.minutes;
    let day = (360.0..1080.0).contains(&m);
    let (x, y) = orbit((m - 360.).rem_euclid(720.) / 720.);
    for (dot, mut n, mut color) in &mut dots {
        if dot.0 {
            n.display = if day { Display::None } else { Display::Flex };
            n.left = Val::Px(x - 2.);
            n.top = Val::Px(y - 8.);
        } else {
            n.left = Val::Px(x - 6.5);
            n.top = Val::Px(y - 6.5);
            color.0 = rgb(if day { GOLD } else { 0xd7ebff });
        }
    }
}
