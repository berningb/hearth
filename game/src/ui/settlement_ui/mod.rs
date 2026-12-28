mod autopilot;
#[cfg(test)] pub(crate) use autopilot::press_in_direct_control;
mod catalog;
use crate::town_pack::book::overhead;
pub(crate) use catalog::survival_pieces;
mod inspection;
mod filters;
use hearth_ui::icons;
mod management;
mod pawns;
pub(crate) use pawns::State as PawnInspector;
mod kitchen;
mod crate_panel;
pub(crate) use crate_panel::selected as selected_storage;
mod work_menu;
pub(crate) use work_menu::WorkMenu;
mod roster;
mod community;
mod stocktree;
pub(crate) use stocktree::StockList;
mod tint;
use crate::{
    editor::Edit,
    settlement::Kind,
    town::Town,
    town_ui::{Library, TownLabel},
};
use bevy::{prelude::*, ui::FocusPolicy};
pub(crate) use roster::{CargoOwner, RosterCamera};
#[derive(Component)]
struct Root;
#[derive(Component)]
pub(crate) struct Panel;
#[derive(Component)]
struct SeedCount;
// Watch owns the history so collapsing the panel never interrupts recording.
const GROW_HEIGHT: f32 = 371.;
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dock {
    #[default]
    Build,
    Catalog,
    Crafting,
    Closed,
    Zones,
    Orders,
    Work,
    People,
    Animals,
    Storage,
}
#[derive(Component)]
enum Row {
    ManagerBar,
    BuildMenu,
    WatchBar,
    Playback,
    WatchBuilding,
    WatchLog,
    Projects,
    Tools(Dock),
    Settings,
    StockOnly,
    Rules,
    StockZone,
    PastureOnly,
    ZoneOnly,
    CrateOnly,
    GrowOnly,
    Feedback,
    Inspection,
    RoomCard,
    Building,
}
#[derive(Component, Copy, Clone)]
enum Label {
    WatchStatus,
    WatchLogText,
    Clock,
    Zone,
    Capacity,
    StorageCapacity,
    Stacks,
    PastureInfo,
    Priority,
    Selected,
    Hint,
    RoomChoice,
    RoomInfo,
    RoomCard,
    BuildingInfo,
    OverlayFloor,
}
#[derive(Component, Copy, Clone)]
enum Button {
    InspectAction(inspection::Action),
    CloneBuild,
    CancelBuild,
    FreeSelect,
    BuildSearch,
    ClearSearch,
    Floor(bool),
    BuildingFloor(&'static str),
    Tab(Dock),
    Crafting,
    CraftQty(bool),
    CraftMake,
    CraftSource,
    CraftCancel,
    Mode(&'static str),
    Shape(bool),
    Category(usize),
    BuildAdmin,
    Page(isize),
    Piece(usize),
    Priority(i8),
    Storage,
    CopySettings,
    PasteSettings,
    Visible,
    Sow,
    Crop(crate::settlement::Crop),
    Harvest,
    Swatch(u8),
    Speed(u8),
    WatchLog,
    Close,
    BuildingDetails,
    RoomPrevious,
    RoomNext,
    SetRoom,
    AutoRoom,
    WatchFloorStep(i8),
    WatchShowAll,
    BuildingOverview,
    DoubleHeight,
}
fn watch_read_only_button(button: Button) -> bool {
    matches!(button,
        Button::Close | Button::FreeSelect | Button::Storage | Button::BuildingFloor(_)
        | Button::Tab(_) | Button::Category(_) | Button::Page(_) | Button::Speed(_) | Button::WatchLog
        | Button::BuildingDetails | Button::WatchFloorStep(_)
        | Button::WatchShowAll | Button::BuildingOverview | Button::RoomPrevious | Button::RoomNext
    )
}
const COLORS: [(&str, Color); 6] = [
    ("Teal", Color::srgb_u8(52, 223, 204)),
    ("Yellow", Color::srgb_u8(255, 219, 57)),
    ("Green", Color::srgb_u8(126, 240, 81)),
    ("Blue", Color::srgb_u8(88, 169, 255)),
    ("Violet", Color::srgb_u8(207, 146, 255)),
    ("Coral", Color::srgb_u8(255, 117, 100)),
];
pub(crate) const GOLD: Color = Color::srgb_u8(222, 179, 94);
pub(crate) const PAPER: Color = Color::srgba_u8(24, 30, 26, 250);
pub(crate) const TILE: Color = Color::srgb_u8(36, 43, 36);
pub(crate) const INK: Color = Color::srgb_u8(246, 237, 215);
const MUTED: Color = Color::srgb_u8(192, 197, 174);
pub(crate) const RULE: Color = Color::srgb_u8(76, 82, 65);
#[derive(Default, Resource)]
struct ZoneClipboard(Option<crate::settlement::Zone>);
#[derive(Default, Resource)]
struct Overlays {
    open: bool,
    rooms: bool,
    temperature: bool,
    room_offset: i32,
    overview: bool,
}
pub fn install(app: &mut App) {
    app.init_resource::<ZoneClipboard>();
    app.init_resource::<Overlays>();
    tint::install(app);
    app.add_systems(Update, tint::temperature.after(sync));
    stocktree::install(app);
    management::install(app);
    filters::install(app);
    roster::install(app);
    community::install(app);
    pawns::install(app);
    app.init_resource::<overhead::Overhead>().init_resource::<catalog::Shelf>()
        .add_systems(PreUpdate, catalog::type_search
            .after(bevy::input::InputSystem)
            .before(crate::menu::input))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (click, autopilot::update, overhead::update, catalog::refresh, sync, work_menu::update, kitchen::update, overlay)
                .chain()
                .after(crate::town_ui::input)
                .before(crate::town_pack::prepare),
        );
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
fn words(s: &str, size: f32, c: Color) -> impl Bundle {
    (
        TownLabel,
        Text::new(s),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(c),
        FocusPolicy::Pass,
    )
}
fn label(p: &mut ChildSpawnerCommands, x: f32, y: f32, w: f32, s: &str, size: f32, c: Color) {
    p.spawn((rect(x, y, w, size + 8.), words(s, size, c)));
}
fn field(p: &mut ChildSpawnerCommands, x: f32, y: f32, w: f32, key: Label, size: f32, c: Color) {
    p.spawn((key, rect(x, y, w, 56.), words("", size, c)));
}
fn panel(mut node: Node) -> impl Bundle {
    node.border = UiRect::all(Val::Px(1.));
    (
        Panel,
        node,
        BackgroundColor(PAPER),
        BorderColor(RULE),
        BorderRadius::all(Val::Px(4.)),
        Interaction::None,
        FocusPolicy::Block,
    )
}
fn button(
    p: &mut ChildSpawnerCommands,
    imgs: &mut Assets<Image>,
    mut node: Node,
    title: &str,
    icon: &str,
    b: Button,
) {
    let order = !matches!(b, Button::CraftCancel) && matches!(
        title,
        "Deconstruct"
            | "Mine"
            | "Chop"
            | "Cut plants"
            | "Harvest"
            | "Hunt"
            | "Fish"
            | "Slaughter"
            | "Tame"
            | "Haul"
            | "Allow"
            | "Forbid"
            | "Claim"
            | "Smooth"
            | "Floor"
            | "Plan"
            | "Clear"
            | "Gather"
            | "Cancel"
    );
    let card = order || matches!(b, Button::Mode(_) | Button::Shape(_));
    if card {
        node.flex_direction = FlexDirection::Column;
        node.row_gap = Val::Px(3.);
    }
    node.border = UiRect::all(Val::Px(1.));
    node.align_items = AlignItems::Center;
    node.justify_content = JustifyContent::Center;
    let manager_tab = matches!(b, Button::Tab(_) | Button::Crafting | Button::BuildingDetails);
    node.column_gap = Val::Px(6.);
    p.spawn((
        b,
        Interaction::None,
        node,
        BackgroundColor(TILE),
        BorderColor(RULE),
        BorderRadius::all(Val::Px(5.)),
        FocusPolicy::Block,
    ))
    .with_children(|r| {
        if !icon.is_empty() {
            r.spawn((
                ImageNode {
                    image: icons::icon(imgs, icon),
                    color: Color::WHITE,
                    ..default()
                },
                Node {
                    width: Val::Px(if order {
                        25.
                    } else if card {
                        37.
                    } else if manager_tab {
                        24.
                    } else {
                        21.
                    }),
                    height: Val::Px(if order {
                        25.
                    } else if card {
                        37.
                    } else if manager_tab {
                        24.
                    } else {
                        21.
                    }),
                    ..default()
                },
                FocusPolicy::Pass,
            ));
        }
        if !title.is_empty() {
            r.spawn(words(
                title,
                if order {
                    10.5
                } else if card {
                    13.
                } else {
                    14.
                },
                INK,
            ));
        }
    });
}
fn bottom(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        top: Val::Auto,
        bottom: Val::Px(y),
        ..rect(x, 0., w, h)
    }
}
pub(crate) fn close_zone(t: &mut Town) {
    if crate_panel::selected(t).is_some() { t.selected = None; }
    t.zone = None;
    t.filters_open = false;
    t.zone_drag = None;
    t.zone_brush = None;
    t.zone_hover = None;
    t.dock = Dock::Closed;
    t.tool = "Select".into();
    t.notice.clear();
}
fn selected_room(t:&Town)->Option<(IVec2,i32)> {
    let o = t.map.objects.get(t.selected?)?;
    if !crate::town::home(o) {return None}
    Some((o.tiles().next()?,o.level))
}
fn current_room(t: &Town) -> Option<(IVec2, i32)> { t.room_hover.or_else(||selected_room(t)) }
fn room_target(t:&Town, offset:i32)->Option<usize>{
    let (p,level)=current_room(t)?;
    Some(crate::town_rooms::browse(&t.map,p,level,offset)?.index)
}

fn zone_panel(y: f32, h: f32) -> Node {
    Node {
        left: Val::Auto,
        right: Val::Px(6.),
        ..bottom(0., y, 493., h)
    }
}
fn setup(mut c: Commands, mut images: ResMut<Assets<Image>>) {
    autopilot::setup(&mut c, &mut images);
    let imgs = &mut *images;
    c.insert_resource(inspection::Symbols::new(imgs));
    let portraits = roster::studio(&mut c, imgs);
    c.spawn((
        Root,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            ..default()
        },
        GlobalZIndex(110),
        Visibility::Hidden,
        FocusPolicy::Pass,
    ))
    .with_children(|root| {
        community::setup(root);
        root.spawn((Row::WatchBar, panel(Node {
            width: Val::Percent(100.), ..bottom(0., 44., 0., 44.)
        }))).with_children(|p| {
            button(p, imgs, rect(10., 6., 68., 30.), "Log", "", Button::WatchLog);
            field(p, 92., 12., 580., Label::WatchStatus, 15., GOLD);
            for (i, (title, speed)) in [("10x", 10), ("20x", 20)].into_iter().enumerate() {
                let node = Node { left: Val::Auto, right: Val::Px(10. + (1-i) as f32 * 68.),
                    ..rect(0., 6., 62., 30.) };
                button(p, imgs, node, title, "", Button::Speed(speed));
            }
        });
        root.spawn((Row::WatchBuilding, panel(bottom(10., 96., 370., 244.))))
            .with_children(|p| {
                label(p, 10., 8., 348., "Building details", 15., GOLD);
                button(p, imgs, rect(239., 4., 109., 25.), "Auto floors", "", Button::BuildingFloor("Auto"));
                button(p, imgs, rect(10., 36., 95., 30.), "Floor -", "", Button::WatchFloorStep(-1));
                button(p, imgs, rect(112., 36., 95., 30.), "Floor +", "", Button::WatchFloorStep(1));
                button(p, imgs, rect(214., 36., 134., 30.), "Show all", "", Button::WatchShowAll);
                p.spawn((Label::OverlayFloor, rect(10., 71., 338., 24.), words("", 12., INK)));
                button(p, imgs, rect(10., 102., 170., 30.), "Building overview", "", Button::BuildingOverview);
                p.spawn((Label::BuildingInfo,
                    Node {position_type:PositionType::Absolute,left:Val::Px(10.),top:Val::Px(136.),width:Val::Px(338.),height:Val::Px(76.),overflow:Overflow::scroll_y(),..default()},
                    bevy::ui::ScrollPosition::default(), words("", 11., INK)));
                label(p, 10., 217., 338., "Green complete   /   Amber incomplete   /   Gold hover", 10., INK);
            });
        root.spawn((Row::WatchLog, panel(Node {
            position_type: PositionType::Absolute, width: Val::Px(418.), left: Val::Px(10.), bottom: Val::Px(50.),
            padding: UiRect::all(Val::Px(12.)), flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8.), display: Display::None, ..default()
        }))).with_children(|p| {
            p.spawn(words("Colony log", 16., GOLD));
            p.spawn((Label::WatchLogText, Node { width: Val::Percent(100.), ..default() }, words("", 13., INK)));
        });
        autopilot::controls(root, imgs, false);
        root.spawn((Row::ManagerBar, panel(Node {
            width: Val::Percent(100.),
            ..bottom(0., 0., 0., 44.)
        })))
        .with_children(|p| {
            p.spawn((Node {
                position_type: PositionType::Absolute, left: Val::Px(3.), right: Val::Px(3.),
                top: Val::Px(3.), bottom: Val::Px(3.), column_gap: Val::Px(2.), ..default()
            }, FocusPolicy::Pass)).with_children(|tabs| {
                for (name, action, width, icon) in [
                    ("Build", Button::Tab(Dock::Catalog), 68., "BarBuild"),
                    ("Crafting", Button::Crafting, 86., "BarCrafting"),
                    ("Orders", Button::Tab(Dock::Orders), 75., "BarOrders"),
                    ("Zones", Button::Tab(Dock::Zones), 71., "BarZones"),
                    ("Work", Button::Tab(Dock::Work), 65., "BarWork"),
                    ("People", Button::Tab(Dock::People), 72., "BarPeople"),
                    ("Animals", Button::Tab(Dock::Animals), 81., "BarAnimals"),
                    ("Storage", Button::Tab(Dock::Storage), 79., "BarStorage"),
                    ("Building", Button::BuildingDetails, 92., "BarBuilding"),
                ] {
                    button(tabs, imgs, Node {
                        flex_basis: Val::Px(width), flex_grow: 1., height: Val::Percent(100.),
                        ..default()
                    }, name, icon, action);
                }
            });
        });
        root.spawn((
            Row::Playback,
            Node { left: Val::Auto, right: Val::Px(5.), ..bottom(0., 88., 134., 26.) },
            GlobalZIndex(119), FocusPolicy::Pass,
        )).with_children(|p| {
            p.spawn((
                Label::Clock,
                Node { left: Val::Auto, right: Val::Px(2.), height: Val::Auto,
                    ..bottom(0., 31., 176., 0.) },
                TextLayout::new_with_justify(JustifyText::Right),
                TextShadow::default(), words("", 14., Color::WHITE),
            ));
            for (i, (icon, speed)) in [("PauseTime",0), ("PlayTime",1), ("FastTime",3), ("FastestTime",5)]
                .into_iter().enumerate()
            {
                button(p, imgs, rect(i as f32 * 34., 0., 32., 26.), "", icon, Button::Speed(speed));
            }
        });
        stocktree::setup(root, imgs);
        management::setup(root, portraits.clone());

        catalog::setup(root, imgs);
        root.spawn((Row::Projects, panel(bottom(30., 235., 620., 100.))))
            .with_children(|p| {
                label(p, 12., 7., 70., "ORDERS", 14., GOLD);
                field(p, 84., 7., 526., Label::Hint, 13., MUTED);
                for (i, (name, icon, mode)) in [
                    ("Relocate", "Haul", "Relocate"),
                    ("Deconstruct", "Deconstruct", "Deconstruct"),
                    ("Plan", "Plan", "Plan"),
                    ("Clear plan", "RemovePlan", "RemovePlan"),
                    ("Cancel", "Cancel", "Cancel"),
                ].into_iter().enumerate() {
                    button(p, imgs, rect(7. + i as f32 * 122., 29., 117., 65.), name, icon, Button::Mode(mode));
                }
            });
        roster::setup(root, portraits.clone());
        pawns::setup(root, imgs, portraits);
        kitchen::setup(root);

        work_menu::setup(root);
        // Both categories use the same baseline and hit targets. No intermediate menu.
        for (tab, tools) in [
            (
                Dock::Zones,
                vec![
                    ("Stockpile", "Storage", Button::Mode("Stockpile")),
                    ("Growing", "Growing", Button::Mode("Growing")),
                    ("Animals", "Tame", Button::Mode("Pasture")),
                    ("Inspect", "Inspect", Button::Mode("Select")),
                    ("Expand", "Add", Button::Mode("Expand")),
                    ("Shrink", "Subtract", Button::Mode("Shrink")),
                    ("Remove", "Delete", Button::Mode("Delete")),
                    ("Freehand", "Freehand", Button::Shape(false)),
                    ("Rectangle", "Rectangle", Button::Shape(true)),
                ],
            ),
            (
                Dock::Orders,
                vec![
                    ("Cancel", "Cancel", Button::Mode("Cancel")),
                    ("Deconstruct", "Deconstruct", Button::Mode("Deconstruct")),
                    ("Chop", "Chop", Button::Mode("Chop")),
                    ("Mine", "Mine", Button::Mode("Mine")),
                    ("Cut plants", "CutPlants", Button::Mode("CutPlants")),
                    ("Harvest", "Harvest", Button::Mode("Harvest")),
                    ("Hunt", "Hunt", Button::Mode("Hunt")),
                    ("Haul", "Haul", Button::Mode("Haul")),
                    ("Allow", "Allow", Button::Mode("Allow")),
                    ("Forbid", "Forbid", Button::Mode("Forbid")),
                    ("Plan", "Plan", Button::Mode("Plan")),
                    ("Clear", "RemovePlan", Button::Mode("RemovePlan")),
                    ("Gather", "Gather", Button::Mode("Gather")),
                    ("Fish", "Fish", Button::Mode("Fish")),
                ],
            ),
        ] {
            let width = if tab == Dock::Zones {
                714.
            } else {
                10. + tools.len() as f32 * 76.
            };
            root.spawn((Row::Tools(tab), panel(bottom(0., 44., width, 114.))))
                .with_children(|q| {
                    label(
                        q,
                        12.,
                        7.,
                        77.,
                        if tab == Dock::Zones {
                            "ZONES"
                        } else {
                            "ORDERS"
                        },
                        14.,
                        GOLD,
                    );
                    field(q, 90., 7., width - 101., Label::Hint, 13., MUTED);
                    if tab==Dock::Orders {
                        button(q,imgs,rect(width-171.,4.,76.,24.),"Up","",Button::Floor(false));
                        button(q,imgs,rect(width-90.,4.,82.,24.),"Down","",Button::Floor(true));
                    }
                    for (i, (name, key, action)) in tools.into_iter().enumerate() {
                        let (x, w) = if tab == Dock::Zones {
                            (7. + i as f32 * 77. + if i >= 7 { 8. } else { 0. }, 73.)
                        } else {
                            (6. + i as f32 * 76., 72.)
                        };
                        button(q, imgs, rect(x, 32., w, 73.), name, key, action);
                    }
                });
        }
        root.spawn((Row::Settings, panel(zone_panel(44., 114.))))
            .with_children(|p| {
                field(p, 12., 6., 124., Label::Zone, 16., INK);
                field(p, 138., 8., 158., Label::Capacity, 13., MUTED);
                button(p, imgs, rect(457., 4., 28., 24.), "X", "", Button::Close);
                p.spawn((Row::ZoneOnly, rect(0.,0.,490.,110.), FocusPolicy::Pass))
                    .with_children(|p| {
                button(p, imgs, rect(300., 4., 75., 25.), "Expand", "", Button::Mode("Expand"));
                button(p, imgs, rect(380., 4., 71., 25.), "Shrink", "", Button::Mode("Shrink"));
                label(p, 12., 40., 50., "Color", 13., MUTED);
                for i in 0..6 {
                    button(
                        p,
                        imgs,
                        rect(59. + i as f32 * 29., 35., 25., 26.),
                        "",
                        "",
                        Button::Swatch(i),
                    );
                }
                button(
                    p,
                    imgs,
                    rect(371., 72., 110., 32.),
                    "Visible",
                    "",
                    Button::Visible,
                );
                });
                p.spawn((Row::PastureOnly, rect(0., 0., 490., 69.), FocusPolicy::Pass))
                    .with_children(|p| {
                        field(p, 251., 41., 215., Label::PastureInfo, 13., GOLD);
                        label(p, 12., 79., 350., "Assign livestock in Animals > Herd.", 14., INK);
                    });
                p.spawn((Row::GrowOnly, rect(0., 0., 490., GROW_HEIGHT - 2.), FocusPolicy::Pass))
                    .with_children(|p| {
                        button(
                            p,
                            imgs,
                            rect(10., 72., 171., 32.),
                            "Allow sowing",
                            "Growing",
                            Button::Sow,
                        );
                        button(
                            p,
                            imgs,
                            rect(187., 72., 178., 32.),
                            "Allow harvest",
                            "Harvest",
                            Button::Harvest,
                        );
                        for (i, crop) in crate::settlement::Crop::ALL.into_iter().enumerate() {
                            let mut row = rect(10. + (i % 2) as f32 * 239., 111. + (i / 2) as f32 * 64., 232., 58.);
                            row.border = UiRect::all(Val::Px(1.));
                            p.spawn((
                                Button::Crop(crop), Interaction::None, row,
                                BackgroundColor(TILE), BorderColor(RULE),
                                BorderRadius::all(Val::Px(5.)), FocusPolicy::Block,
                            )).with_children(|r| {
                                r.spawn((ImageNode::default(), rect(7., 6., 44., 44.), FocusPolicy::Pass));
                                r.spawn((rect(59., 6., 166., 23.), words(crop.name(), 17., INK)));
                                r.spawn((SeedCount, rect(59., 30., 166., 21.), words("", 13., MUTED)));
                            });
                        }
                    });
            });
        filters::setup(root, imgs);
        root.spawn((Row::Inspection, panel(bottom(10., 54., 382., 0.))));
        root.spawn((Row::RoomCard, panel(Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.),
            right: Val::Px(12.),
            width: Val::Px(310.),
            min_height: Val::Px(44.),
            padding: UiRect::all(Val::Px(10.)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(3.),
            display: Display::None,
            ..default()
        }))).with_children(|p| {
            p.spawn((Label::RoomCard, words("", 14., INK)));
        });
        root.spawn((Row::Building, panel(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(10.),
            bottom: Val::Px(52.),
            width: Val::Px(360.),
            height: Val::Px(298.),
            padding: UiRect::all(Val::Px(10.)),
            flex_direction: FlexDirection::Column,
            display: Display::None,
            ..default()
        }))).with_children(|p| {
            p.spawn((rect(10., 7., 320., 22.), words("Building details", 16., GOLD)));
            button(p, imgs, rect(239., 4., 109., 25.), "Auto floors", "", Button::BuildingFloor("Auto"));
            button(p, imgs, rect(10., 34., 34., 30.), "<", "", Button::RoomPrevious);
            p.spawn((
                Node { align_items: AlignItems::Center, justify_content: JustifyContent::Center,
                    ..rect(50., 34., 258., 30.) },
                BackgroundColor(PAPER), BorderRadius::all(Val::Px(5.)), FocusPolicy::Pass,
            )).with_child((Label::RoomChoice, words("", 15., GOLD)));
            button(p, imgs, rect(314., 34., 34., 30.), ">", "", Button::RoomNext);
            button(p, imgs, rect(10., 70., 165., 28.), "Use type", "", Button::SetRoom);
            button(p, imgs, rect(183., 70., 165., 28.), "Auto", "", Button::AutoRoom);
            button(p, imgs, rect(10., 105., 72., 28.), "Floor -", "", Button::WatchFloorStep(-1));
            p.spawn((Label::OverlayFloor, rect(87., 105., 110., 28.), words("", 12., INK)));
            button(p, imgs, rect(202., 105., 70., 28.), "Floor +", "", Button::WatchFloorStep(1));
            button(p, imgs, rect(277., 105., 71., 28.), "Show all", "", Button::WatchShowAll);
            button(p, imgs, rect(10., 139., 160., 28.), "Building overview", "", Button::BuildingOverview);
            button(p, imgs, rect(178., 139., 170., 28.), "Double height", "", Button::DoubleHeight);
            p.spawn((Label::RoomInfo, rect(10., 173., 338., 112.), words("", 12., INK)));
            p.spawn((Label::BuildingInfo,
                Node {position_type:PositionType::Absolute,left:Val::Px(10.),top:Val::Px(173.),width:Val::Px(338.),height:Val::Px(112.),overflow:Overflow::scroll_y(),..default()},
                bevy::ui::ScrollPosition::default(), words("", 12., INK)));
        });
        root.spawn((
            Row::Feedback,
            Label::Selected,
            Node {
                left: Val::Percent(50.),
                margin: UiRect::left(Val::Px(-280.)),
                ..bottom(0., 170., 560., 25.)
            },
            TextLayout::new_with_justify(JustifyText::Center),
            TextShadow::default(),
            words("", 15., INK),
        ));
    });
}
pub(crate) fn change_floor(t:&mut Town,e:&mut Edit,down:bool) {
        let at = e.focus.xz().floor().as_ivec2();
        let mut floors = crate::town_land::TerrainPeel::nearby_floors(&t.map, at);
        floors.sort_unstable_by(|a,b| b.cmp(a));
        floors.dedup();
        let old=t.map.view_floor;
        let next=if down {
            floors.into_iter().find(|&h|old.is_none_or(|v|h<v)).or(old)
        } else {
            floors.into_iter().rev().find(|&h|old.is_some_and(|v|h>v))
        };
        if down && next.is_none() {
            t.notice = "No cave floor near the camera".into();
            return;
        }
        e.auto = false;
        t.map.mine_top=None;
        t.mine_view_origin=None;
        t.map.view_floor=next;
        t.terrain_peel = next.map(|floor| {
            crate::town_land::TerrainPeel::for_floor(at, floor, t.terrain_peel)
        });
        e.focus.y=next.unwrap_or(0) as f32*0.25;
        t.zone_drag=None;
        t.zone_hover=None;
        t.revision+=1;
        t.notice=next.map_or_else(|| "Surface".into(), |h|format!("Underground   {:.2} m",h as f32*0.25));
}

pub(crate) fn change_mine_layer(t: &mut Town, e: &mut Edit, steps: i32) {
    if steps < 0 && t.map.view_floor.is_none() {
        return;
    }
    let current = t.map.view_floor.map(|h| h+1).or(t.map.mine_top)
        .unwrap_or_else(|| (e.focus.y * 4.).round() as i32);
    if t.map.view_floor.is_none() {
        t.mine_view_origin = Some(current);
    }
    let origin = *t.mine_view_origin.get_or_insert(current);
    t.terrain_peel = None;
    let top = (current - steps).max(-119);
    if steps < 0 && top >= origin {
        t.map.view_floor = None;
        t.map.mine_top = None;
        t.mine_view_origin = None;
        e.focus.y += (origin - current) as f32 * 0.25;
    } else {
        t.map.view_floor = Some(top - 1);
        t.map.mine_top = Some(top);
        e.focus.y += (top - current) as f32 * 0.25;
    }
    t.revision += 1;
}

#[test]
fn mining_layer_buttons_step_without_existing_tunnels() {
    let mut t = Town { map: crate::town::Map::blank(8), ..default() };
    let mut edit = Edit::default();
    t.map.mine_top = Some(2);
    t.map.cut_steps = 3;
    change_mine_layer(&mut t, &mut edit, 1);
    assert_eq!(t.map.mine_band(), Some((-2, 1)));
    change_mine_layer(&mut t, &mut edit, 1);
    assert_eq!(t.map.mine_band(), Some((-3, 0)));
    assert_eq!(t.map.view_floor, Some(-1));
    change_mine_layer(&mut t, &mut edit, -1);
    assert_eq!(t.map.mine_band(), Some((-2, 1)));
    change_mine_layer(&mut t, &mut edit, -1);
    assert_eq!(t.map.view_floor, None);
    assert_eq!(t.map.cut_steps, 3);
}

fn click(
    mut t: ResMut<Town>,
    mut edit: ResMut<Edit>,
    mut overlays: ResMut<Overlays>,
    mouse: Res<ButtonInput<MouseButton>>,
    panels: Query<&Interaction, With<Panel>>,
    q: Query<(&Button, &Interaction)>,

    mut shelf: ResMut<catalog::Shelf>,
    mut craft: ResMut<overhead::Overhead>,
    mut clipboard: ResMut<ZoneClipboard>,
) {
    if t.editor_only { t.zone_ui = false; return; }
    let storage_crate = crate_panel::selected(&t);
    if storage_crate.is_none() && t.filters_open && (t.zone.is_none() || t.dock != Dock::Zones) {
        t.filters_open = false;
    }
    if mouse.just_pressed(MouseButton::Left) || mouse.just_pressed(MouseButton::Right) {
        shelf.typing = false;
    }
    t.zone_ui = panels.iter().any(|s| *s != Interaction::None);
    for (action, state) in &q {
        if *state != Interaction::None {
            t.zone_ui = true;
        }
        if *state != Interaction::Pressed || !mouse.just_pressed(MouseButton::Left) {
            continue;
        }
        if edit.watch && !watch_read_only_button(*action) { continue; }
        if matches!(action, Button::Tab(_) | Button::Crafting | Button::Mode(_) | Button::Close) {
            overlays.open=false;
            t.filters_open = false;
        }
        t.zone_drag = None;
        t.zone_brush = None;
        match *action {
            Button::InspectAction(a) => inspection::run(&mut t, &mut edit, a),
            Button::CloneBuild | Button::CancelBuild => {
                inspection::act(&mut t, &mut edit, matches!(action, Button::CloneBuild));
            }
            Button::BuildSearch | Button::ClearSearch => {
                if matches!(action, Button::ClearSearch) {
                    shelf.clear_search();
                }
                shelf.typing = matches!(action, Button::BuildSearch);
                t.tool = "Select".into();
                t.command = None;
                t.notice.clear();
            }
            Button::FreeSelect if t.dock == Dock::Crafting => t.dock = Dock::Closed,
            Button::FreeSelect => {
                crate::editor::command(&mut t, &mut edit, "Deselect");
                t.dock = Dock::Closed;
            }
            Button::BuildingDetails => {
                overlays.open = !overlays.open;
                if edit.watch {
                    edit.watch_log_open = false;
                } else if overlays.open {
                    t.dock = Dock::Closed;
                    t.tool = "Select".into();
                    t.filters_open = false;
                    overlays.room_offset=0;
                }
            },
            Button::BuildingOverview => overlays.overview = !overlays.overview,
            Button::WatchShowAll => { edit.auto = false; t.cut = 99; },
            Button::WatchFloorStep(step) => {
                if t.map.view_floor.is_some() || t.terrain_peel.is_some_and(crate::town_land::TerrainPeel::is_cave) {
                    change_floor(&mut t, &mut edit, step < 0);
                    continue;
                }
                edit.auto = false;
                let selected = current_room(&t).and_then(|(cell, level)|
                    crate::town_rooms::inspect(&t.map,cell,level).map(|r|r.index));
                let group = selected.and_then(|i|t.map.objects.get(i)).map(|o|o.group);
                let top = group.map_or_else(
                    || t.map.objects.iter().filter(|o|crate::town::home(o)).map(|o|o.level).max().unwrap_or(0),
                    |group| t.map.objects.iter().filter(|o|crate::town::home(o)&&o.group==group).map(|o|o.level).max().unwrap_or(0));
                t.cut = if step>0 {
                    if t.cut==99 { top.min(15) } else {(t.cut+1).min(top)}
                } else if t.cut==99 { (top-1).max(0) } else { (t.cut-1).max(0) };
                overlays.room_offset=0;
            }
            Button::DoubleHeight if !edit.watch => {
                if let Some(index)=room_target(&t,overlays.room_offset) {
                    match crate::town_rooms::toggle_height(&mut t,index) {
                        Ok(message)=>{edit.dirty=true;t.notice=message.into();},
                        Err(message)=>t.notice=message.into(),
                    }
                }
            }
            Button::RoomPrevious => overlays.room_offset = overlays.room_offset.saturating_sub(1),
            Button::RoomNext => overlays.room_offset = overlays.room_offset.saturating_add(1),
            Button::SetRoom | Button::AutoRoom => {
                if let Some(index) = room_target(&t, overlays.room_offset) {
                    let choice = if matches!(*action, Button::SetRoom) || t.map.objects[index].room_goal.is_none() {
                        Some(overlays.room_offset)
                    } else { None };
                    crate::town_rooms::designate(&mut t, index, choice);
                    edit.dirty = true;
                    overlays.room_offset = 0;
                }
            }
            Button::Floor(down) => change_floor(&mut t,&mut edit,down),
            Button::BuildingFloor("Auto") if edit.auto && t.map.view_floor.is_none() => {
                // Keep the current cutaway when leaving automatic floor tracking.
                edit.auto = false;
                t.revision += 1;
            }
            Button::BuildingFloor(cmd) => {
                if cmd != "Auto" && (t.map.view_floor.is_some()
                    || t.terrain_peel.is_some_and(crate::town_land::TerrainPeel::is_cave))
                {
                    change_floor(&mut t, &mut edit, cmd == "Floor-");
                    continue;
                }
                if t.map.view_floor.take().is_some() {
                    t.map.mine_top = None;
                    t.mine_view_origin = None;
                    t.terrain_peel = None;
                    edit.focus.y = 0.;
                    t.zone_hover = None;
                    t.notice.clear();
                }
                crate::editor::command(&mut t, &mut edit, cmd);
            }
            Button::CraftQty(more) => {
                craft.qty = if more { craft.qty.saturating_add(1) } else { craft.qty.saturating_sub(1).max(1) };
            }
            Button::CraftSource => craft.cycle_source = true,
            Button::CraftCancel => craft.cancel = craft.busy,
            Button::CraftMake => {
                craft.request = shelf.recipe.filter(|id| craft.rows.iter().any(|r| r.id == *id && r.ready));
            }
            Button::Crafting => {
                if t.dock == Dock::Crafting {
                    t.dock = Dock::Closed;
                    continue;
                }
                let available = |o: &crate::town::Object| o.kind == "Villager" && o.person.is_some() && !o.dead() && !o.undead();
                let actor = t.selected.filter(|&i| t.map.objects.get(i).is_some_and(available))
                    .or_else(|| t.map.objects.iter().position(available));
                let Some(i) = actor else {
                    t.notice = "No villager available to craft".into();
                    continue;
                };
                t.selected = Some(i);
                t.dock = Dock::Crafting;
                t.tool = "Select".into();
                t.zone = None;
                t.notice.clear();
                t.map.colony.open = false;
                t.map.colony.storage.open = false;
                t.command = None;
                craft.qty = 1;
                shelf.start_crafting();
            }
            Button::Tab(tab) => {
                t.selected = None;
                if tab == Dock::Zones
                    && t.dock == tab
                    && t.zone.is_some()
                    && t.tool == "Plan:Select"
                {
                    t.tool = "Select".into();
                    t.notice.clear();
                    continue;
                }
                t.dock = if t.dock == tab { Dock::Closed } else { tab };
                t.tool = "Select".into();
                t.zone = None;
                t.notice.clear();
                t.command = None;
                t.map.colony.open = false;
            }
            Button::BuildAdmin => {
                shelf.clear_search();
                t.build_admin = !t.build_admin;
                shelf.category = if t.build_admin { catalog::ITEMS } else { 0 };
                shelf.page = 0;
                shelf.keys.clear();
                t.tool = "Select".into();
                t.command = None;
                t.notice = if t.build_admin {
                    "Admin enabled Ã‚Â· Place build pieces instantly or pick a free item.".into()
                } else {
                    "Admin disabled".into()
                };
            }
            Button::Category(1) if t.dock == Dock::Crafting => {
                shelf.ready_only = !shelf.ready_only;
                shelf.page = 0;
                shelf.typing = false;
            }
            Button::Category(i) if i >= catalog::ADMIN_START && !t.build_admin => {}
            Button::Category(i) => {
                shelf.clear_search();
                shelf.category = i;
                shelf.page = 0;
                t.tool = "Select".into();
                t.notice.clear();
            }
            Button::Page(delta) => shelf.page = shelf.page.saturating_add_signed(delta),
            Button::Piece(i) if t.dock == Dock::Crafting => {
                shelf.recipe = shelf.recipes.get(i).copied();
                craft.qty = 1;
            }
            Button::Piece(i) => {
                if let Some(&key) = shelf.keys.get(i) {
                    if t.game_only {
                        crate::editor::command(&mut t, &mut edit, key);
                    } else {
                        t.command = Some(key.into());
                    }
                    t.notice.clear();
                }
            }
            Button::Shape(rect) => {
                t.zone_rect = rect;
                if !matches!(
                    t.tool.as_str(),
                    "Plan:Stockpile" | "Plan:Pasture" | "Plan:Growing" | "Plan:Expand" | "Plan:Shrink"
                ) {
                    t.tool = if t.zone.is_some() {
                        "Plan:Expand"
                    } else {
                        "Plan:Stockpile"
                    }
                    .into();
                }
            }
            Button::Mode(mode) => {
                t.notice.clear();
                if matches!(mode, "Stockpile" | "Pasture" | "Growing") {
                    t.zone = None;
                }
                if mode == "Expand" && t.zone.is_none() {
                    t.notice = "Inspect a zone first".into();
                    t.tool = "Plan:Select".into();
                } else {
                    t.tool = format!("Plan:{mode}");
                }
                t.selected = None;
            }
            Button::Close => close_zone(&mut t),
            Button::Storage => {
                t.filters_open = !t.filters_open;
                if storage_crate.is_none() { t.tool = "Plan:Select".into(); }
                t.notice.clear();
            }
            Button::CopySettings => {
                clipboard.0 = filters::Target::selected(&t).map(|target| target.rules(&t).clone());
                t.notice = "Storage rules copied".into();
            }
            Button::PasteSettings => {
                let Some(from) = clipboard.0.as_ref() else {
                    t.notice = "Copy storage rules first".into();
                    continue;
                };
                if let Some(target) = filters::Target::selected(&t) {
                    let z = target.rules_mut(&mut t);
                    z.priority = from.priority;
                    z.allow = from.allow;
                    z.allow_items = from.allow_items.clone();
                    edit.dirty = true;
                    t.notice = "Storage rules applied".into();
                }
            }
            Button::Priority(d) => {
                if let Some(target) = filters::Target::selected(&t) {
                    let z = target.rules_mut(&mut t);
                    z.priority = z.priority.saturating_add_signed(d).min(4);
                    edit.dirty = true;
                }
            }
            Button::Speed(n) => t.map.colony.speed = n,
            Button::WatchLog => {
                edit.watch_log_open = !edit.watch_log_open;
                overlays.open = false;
            },
            Button::Crop(crop) => {
                if crate::settlement::seed_stock(&t.map, crop) == 0 {
                    t.notice = format!("Need {} in a pack, basket or stockpile", crate::items::NAMES[crop.seed()]);
                    continue;
                }
                let id = t.zone;
                if let Some(growing) = t.map.plan.zones.iter_mut().find(|z| Some(z.id) == id)
                    .and_then(|z| z.growing.as_mut())
                {
                    growing.crop = crop;
                    t.notice = format!("Next sowings: {}", crop.name());
                    edit.dirty = true;
                }
            }
            other => {
                let Some(id) = t.zone else { continue };
                if matches!(other,Button::Sow)
                    && let Some(g)=t.map.plan.zones.iter().find(|z|z.id==id).and_then(|z|z.growing.as_ref())
                    && !g.sow && crate::settlement::seed_stock(&t.map,g.crop)==0 {
                    t.notice=format!("Collect {} before enabling sowing",crate::items::NAMES[g.crop.seed()]);
                    continue;
                }
                if let Some(z) = t.map.plan.zones.iter_mut().find(|z| z.id == id) {
                    match other {
                        Button::Visible => z.hidden = !z.hidden,
                        Button::Sow => {
                            if let Some(g) = &mut z.growing {
                                g.sow = !g.sow;
                            }
                        }
                        Button::Harvest => {
                            if let Some(g) = &mut z.growing {
                                g.harvest = !g.harvest;
                            }
                        }
                        Button::Swatch(i) => z.color = i,
                        _ => {}
                    }
                    edit.dirty = true;
                }
            }
        }
    }
}
fn sync(
    mut commands: Commands,
    mut last_view: Local<Option<inspection::View>>,
    (item_icons, symbols): (Res<crate::town_icons::Icons>, Res<inspection::Symbols>),
    mut t: ResMut<Town>,
    edit: Res<Edit>,
    overlays: Res<Overlays>,
    menu: Res<crate::menu::Menu>,
    lib: Res<Library>,
    shelf: Res<catalog::Shelf>,
    craft: Res<overhead::Overhead>,
    mut root: Single<&mut Visibility, With<Root>>,
    mut pages: Query<(Entity, &mut Node, &Row)>,
    mut buttons: Query<(
        &Button,
        &Interaction,
        &mut BackgroundColor,
        &mut BorderColor,
        Option<&Children>,
        Has<filters::Control>,
    )>,
    mut texts: Query<(&Label, &mut Text)>,
    mut colors: Query<(&mut TextColor, &mut Text, Has<SeedCount>), Without<Label>>,
    mut crop_images: Query<&mut ImageNode>,
) {
    let revision = t.revision;
    t.track_rooms = overlays.open || overlays.rooms || overlays.temperature;
    crate::town_rooms::refresh(&mut t.map, revision);
    let visible = t.active && !t.editor_only
        && !menu.open
        && edit.player.is_none()
        && !t.items_open
        && !t.map.colony.storage.open
        && !(lib.maps_open
            || lib.weather_open
            || lib.help_open
            || lib.layers_open
            || lib.panels_open);
    **root = if visible {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    if !visible {
        return;
    }
    let mode = t.tool.strip_prefix("Plan:");
    let storage_crate = crate_panel::selected(&t);
    let zone = storage_crate.map(|i| filters::Target::Crate(i).rules(&t)).or_else(|| t
        .zone
        .and_then(|id| t.map.plan.zones.iter().find(|z| z.id == id))
        .filter(|_| t.dock == Dock::Zones));
    let inspecting = zone.is_some() && mode == Some("Select");
    let view = inspection::View::selected(&t, &edit);
    let watch_info = edit.watch && t.dock == Dock::Closed && t.selected.is_none()
        && edit.single_world().is_none() && view.is_none();
    for (entity, mut n, row) in &mut pages {
        let show = match row {
            Row::ManagerBar => true,
            Row::BuildMenu => t.dock == Dock::Catalog && !inspecting,
            Row::Playback => {
                let (offset, bottom) = autopilot::controls_position(&t, &edit);
                n.right = Val::Px(5. + offset);
                n.bottom = Val::Px(bottom + 36.);
                true
            }
            Row::WatchBar => watch_info,
            Row::WatchLog => {
                n.bottom = Val::Px(96.);
                watch_info && edit.watch_log_open
            }
            Row::Projects => t.game_only && t.dock == Dock::Catalog,
            Row::Tools(Dock::Catalog) if t.dock == Dock::Crafting => true,
            Row::Tools(tab) => t.dock == *tab && !inspecting,
            Row::Settings => {
                n.height = Val::Px(if zone.is_some_and(|z| z.growing.is_some()) { GROW_HEIGHT } else { 114. });
                zone.is_some_and(|z| !z.stockpile())
            }
            Row::ZoneOnly => storage_crate.is_none(),
            Row::CrateOnly => storage_crate.is_some(),
            Row::StockOnly => {
                n.height = Val::Px(filters::height(t.filters_open));
                n.bottom = Val::Px(if t.dock == Dock::Zones && !inspecting {158.} else {44.});
                zone.is_some_and(|z| z.stockpile())
            }
            Row::Rules => t.filters_open,
            Row::StockZone => storage_crate.is_none(),
            Row::PastureOnly => zone.is_some_and(|z| z.pasture),
            Row::GrowOnly => zone.is_some_and(|z| z.growing.is_some()),
            Row::Inspection => {
                if view != *last_view {
                    if let Some(info) = &view {
                        info.draw(&mut commands, entity, &mut n, &item_icons, &symbols);
                    }
                    last_view.clone_from(&view);
                }
                view.is_some() && !overlays.open
            }
            Row::Building => overlays.open && !edit.watch,
            Row::WatchBuilding => overlays.open && edit.watch,
            Row::RoomCard => {
                let room=if overlays.rooms { t.room_hover.or_else(||selected_room(&t)) } else { selected_room(&t) };
                room.is_some()
            }
            Row::Feedback => {
                n.bottom = Val::Px(match t.dock {
                    Dock::Catalog | Dock::Crafting => 351.,
                    _ => 170.,
                });
                !overlays.open && !edit.watch && view.is_none() && !inspecting
                    && !management::active(t.dock)
                    && t.dock != Dock::Build
                    && !(t.dock == Dock::Closed && (t.selected.is_some() || matches!(edit.single_world(),
                        Some(crate::editor::targets::Target::Animal(_) | crate::editor::targets::Target::Catch(..)))))
            }
        };
        n.display = if show { Display::Flex } else { Display::None };
    }
    let seed_stock = zone.and_then(|z| z.growing.as_ref()).map(|_| {
        crate::settlement::Crop::ALL.map(|crop| crate::settlement::seed_stock(&t.map, crop))
    });
    let room = current_room(&t).filter(|_| overlays.open && !edit.watch)
        .and_then(|(cell, level)| crate::town_rooms::browse(&t.map, cell, level, overlays.room_offset));
    let room_object = room.as_ref().and_then(|r| t.map.objects.get(r.index));
    let mut hover_speed = None;
    for (a, state, mut bg, mut border, kids, storage_control) in &mut buttons {
        let seed_count = if let Button::Crop(crop) = *a {
            seed_stock.map(|n| n[crop as usize])
        } else { None };
        let disabled = room.is_none() && matches!(a, Button::SetRoom | Button::AutoRoom | Button::RoomPrevious | Button::RoomNext)
            || matches!(a, Button::CraftCancel) && !craft.busy
            || matches!(a, Button::CraftQty(false)) && craft.qty <= 1
            || matches!(a, Button::CraftMake) && !shelf.recipe.is_some_and(|id| craft.rows.iter().any(|r| r.id == id && r.ready))
            || edit.watch && !watch_read_only_button(*a) || seed_count == Some(0) || matches!(*a,Button::Sow)
            && zone.and_then(|z|z.growing.as_ref()).is_some_and(|g|!g.sow && seed_stock.is_some_and(|n|n[g.crop as usize]==0));
        let waiting = matches!(*a, Button::Piece(i) if shelf.unavailable[i]);
        let hover = *state != Interaction::None && !disabled;
        if hover && let Button::Speed(speed) = *a { hover_speed = Some(speed); }
        let active = match *a {
            Button::WatchLog => edit.watch_log_open,
            Button::Tab(tab) => tab == t.dock,
            Button::Crafting => t.dock == Dock::Crafting,
            Button::Piece(i) if t.dock == Dock::Crafting => shelf.recipe.is_some() && shelf.recipes.get(i).copied() == shelf.recipe,
            Button::CraftMake => !disabled,
            Button::Category(1) if t.dock == Dock::Crafting => shelf.ready_only,
            Button::Category(i) => shelf.query.trim().is_empty() && shelf.category == i,
            Button::BuildSearch => shelf.typing || !shelf.query.is_empty(),
            Button::BuildAdmin => t.build_admin,
            Button::Piece(i) => shelf.keys.get(i).is_some_and(|&key| key == t.tool),

            Button::Mode(name) => mode == Some(name),
            Button::Storage => t.filters_open,
            Button::BuildingDetails => overlays.open,
            Button::BuildingOverview => overlays.overview,
            Button::DoubleHeight => room_object.is_some_and(|o|o.double_height),
            Button::AutoRoom => room_object.is_some_and(|o| o.room_goal.is_none()),
            Button::SetRoom => room_object.and_then(|o| o.room_goal.as_deref())
                .is_some_and(|goal| room.as_ref().is_some_and(|r| r.name == goal)),
            Button::WatchFloorStep(_) | Button::WatchShowAll => false,
            Button::Visible => zone.is_some_and(|z| !z.hidden),
            Button::Crop(crop) => zone.and_then(|z| z.growing.as_ref()).is_some_and(|g| g.crop == crop),
            Button::Sow => zone.and_then(|z| z.growing.as_ref()).is_some_and(|g| g.sow),
            Button::Harvest => zone
                .and_then(|z| z.growing.as_ref())
                .is_some_and(|g| g.harvest),
            Button::Swatch(i) => {
                bg.0 = if storage_control { filters::SWATCHES[i as usize] } else { COLORS[i as usize].1 };
                border.0 = if zone.is_some_and(|z| z.color == i) {
                    if storage_control { INK } else { Color::WHITE }
                } else if hover {
                    INK
                } else {
                    PAPER
                };
                continue;
            }
            Button::Speed(n) => t.map.colony.speed == n,
            Button::BuildingFloor("Auto") => edit.auto && t.map.view_floor.is_none(),
            Button::Shape(rect) => t.zone_rect == rect,
            _ => false,
        };
        let accent = active && matches!(a, Button::AutoRoom | Button::SetRoom | Button::BuildingFloor("Auto") | Button::Crafting | Button::CraftMake | Button::Tab(_) | Button::Category(_) | Button::BuildAdmin | Button::BuildingDetails | Button::WatchFloorStep(_) | Button::WatchShowAll | Button::BuildingOverview);
        bg.0 = if disabled {
            PAPER
        } else if waiting {
            if active || hover { Color::srgb_u8(53, 55, 52) } else { Color::srgb_u8(34, 36, 34) }
        } else if accent {
            GOLD
        } else if active {
            Color::srgb_u8(82, 69, 41)
        } else if hover {
            Color::srgb_u8(64, 72, 55)
        } else {
            TILE
        };
        border.0 = if active || hover { GOLD } else { RULE };
        if matches!(a, Button::Speed(0 | 1 | 3 | 5)) {
            bg.0 = if active { Color::srgba_u8(41, 72, 88, 225) }
                else if hover { Color::srgba_u8(50, 64, 69, 215) }
                else { Color::srgba_u8(18, 25, 29, 128) };
            border.0 = if active { Color::srgb_u8(161, 213, 236) }
                else if hover { Color::WHITE } else { Color::NONE };
        }
        let category_tab = matches!(a, Button::Category(i) if t.dock != Dock::Crafting || *i != 1);
        let nav = matches!(a, Button::Tab(_) | Button::Crafting | Button::BuildingDetails);
        if matches!(a, Button::Piece(_)) && !waiting {
            bg.0 = if active { Color::srgb_u8(72, 54, 28) }
                else if hover { Color::srgb_u8(49, 55, 41) }
                else { Color::srgb_u8(26, 31, 24) };
        } else if category_tab {
            bg.0 = if hover { TILE } else { Color::NONE };
            border.0 = if active { GOLD } else { Color::NONE };
        } else if t.dock == Dock::Crafting && matches!(a, Button::Category(1)) {
            bg.0 = if active { Color::srgb_u8(94, 117, 65) } else { TILE };
        } else if nav && !disabled {
            bg.0 = match (*state, active) {
                (Interaction::Pressed, _) => Color::srgb_u8(182, 137, 66),
                (Interaction::Hovered, true) => Color::srgb_u8(239, 199, 120),
                (_, true) => Color::srgb_u8(213, 165, 80),
                (Interaction::Hovered, _) => Color::srgb_u8(53, 61, 46),
                _ => Color::srgb_u8(32, 38, 29),
            };
        }
        if storage_control { (bg.0, border.0) = filters::colors(active, hover); }
        if let Some(kids) = kids {
            for child in kids.iter() {
                if nav && let Ok(mut img) = crop_images.get_mut(child) {
                    img.color = if active || *state == Interaction::Pressed {
                        Color::srgb_u8(64, 51, 36)
                    } else { Color::WHITE };
                }
                if let Button::Crop(crop) = *a
                    && let Ok(mut img) = crop_images.get_mut(child)
                    && let Some((image, region)) = item_icons.item(crop.seed())
                {
                    let tint = if disabled { Color::srgba(0.83, 0.83, 0.83, 0.65) } else { Color::WHITE };
                    if img.image != image || img.rect != Some(region) || img.color != tint {
                        img.image = image;
                        img.rect = Some(region);
                        img.color = tint;
                    }
                }
                if let Ok((mut ink, mut caption, count_line)) = colors.get_mut(child) {
                    if matches!(a, Button::CraftSource) {
                        let title = format!("Nearby: {} >", craft.source.chars().take(13).collect::<String>());
                        if caption.0 != title { caption.0 = title; }
                    }
                    if matches!(a, Button::BuildSearch) {
                        let label = if t.dock == Dock::Crafting && !active { "Search...".into() } else { shelf.search_label() };
                        if caption.0 != label {
                            caption.0 = label;
                        }
                    }
                    let toggle = match a {
                        Button::AutoRoom => Some(if active { "Auto on" } else { "Auto" }),
                        Button::SetRoom => Some(if active { "Type locked" } else { "Use type" }),
                        Button::CraftMake => Some(if craft.busy { "Queue" } else { "Craft" }),
                        Button::FreeSelect => Some(if t.dock == Dock::Crafting { "X" } else { "Select" }),
                        Button::Category(i) => catalog::category_title(t.dock, *i),
                        Button::BuildAdmin => Some(if active { "Admin on" } else { "Admin" }),
                        Button::Sow => Some(if active { "Sowing on" } else { "Sowing off" }),
                        Button::Harvest => Some(if active { "Harvest on" } else { "Harvest off" }),
                        Button::BuildingOverview => Some(if active { "Overview on" } else { "Building overview" }),
                        Button::Visible => Some(if active { "Visible" } else { "Hidden" }),
                        _ => None,
                    };
                    if let Some(title) = toggle {
                        if caption.0 != title {
                            caption.0 = title.into();
                        }
                    }
                    if count_line && let Button::Crop(crop) = *a {
                        let count = seed_count.unwrap_or_default();
                        let title = format!("{} \u{d7} {}", crate::items::NAMES[crop.seed()], count);
                        if caption.0 != title { caption.0 = title; }
                        ink.0 = MUTED;
                        continue;
                    }
                    ink.0 = if waiting {
                        Color::srgb_u8(173, 177, 170)
                    } else if disabled {
                        MUTED
                    } else if storage_control {
                        INK
                    } else if category_tab {
                        if active || hover { GOLD } else { INK }
                    } else if nav && *state == Interaction::Pressed {
                        PAPER
                    } else if accent {
                        PAPER
                    } else if active {
                        GOLD
                    } else {
                        INK
                    };
                }
            }
        }
    }
    let filled = zone.map_or(0, |z| crate::town_harvest::ground_stacks(&t.map)
        .filter(|(cell, _, _)| z.cells.contains(cell)).count());
    for (key, mut text) in &mut texts {
        let value = match *key {
            Label::WatchLogText => {
                if !edit.watch || !edit.watch_log_open { continue; }
                edit.watch_run.as_ref().map_or_else(String::new, |run| run.text(&t.map))
            }
            Label::RoomChoice => room.as_ref().map_or_else(
                || "Select a room".into(),
                |r| {
                    let count = r.options.max(1);
                    let current = overlays.room_offset.rem_euclid(count as i32) + 1;
                    format!("{}    {current}/{count}", r.name)
                },
            ),
            Label::RoomInfo => {
                if !overlays.open || overlays.overview { String::new() } else {
                    room.as_ref().map_or_else(
                        || "Click a room to see its requirements.".into(),
                        |r| r.lines.join("\n"),
                    )
                }
            }
            Label::RoomCard => {
                let at=if overlays.rooms {t.room_hover.or_else(||selected_room(&t))}else{selected_room(&t)};
                let mut parts=Vec::new();
                if let Some(r)=at.and_then(|(p,l)|crate::town_rooms::inspect(&t.map,p,l)) {
                    parts.push(format!("{}  ·  {}",r.name,if r.complete{"Bonus active"}else{"No bonus"}));
                    parts.extend(r.lines);
                }
                parts.join("\n")
            }
            Label::OverlayFloor => {
                if !overlays.open {continue;}
                match (t.map.view_floor, t.cut) {
                    (Some(h), _) => format!("{:.2} m", h as f32 * 0.25),
                    (None, 99) => "All floors".into(),
                    (None, level) => format!("Floor {}", level + 1),
                }
            }
            Label::BuildingInfo => {
                if !overlays.open || !overlays.overview {String::new()} else {
                    let index=current_room(&t).and_then(|(cell,level)|crate::town_rooms::inspect(&t.map,cell,level)).map(|r|r.index);
                    index.map_or_else(||"Hover or select a room to see its building.".into(),
                        |index|crate::town_rooms::overview(&t.map,index,t.weather[2]).join("\n"))
                }
            }
            Label::WatchStatus if !edit.watch => continue,
            Label::WatchStatus => {
                let minutes = t.map.colony.minutes as u32;
                let people = t.map.objects.iter().filter(|o| o.kind == "Villager" && !o.dead()).count();
                if edit.autopilot {
                    let plots = t.map.objects.iter().filter(|o| o.kind == "Grain" && o.work_order.is_some()).count();
                    let work = if t.map.colony.speed == 0 { "Paused" }
                        else if let Some(person) = t.map.objects.iter().filter_map(crate::town_colony::beds::eligible)
                            .find(|p| p.activity() != "Idle") { person.activity() }
                        else { "Planning" };
                    format!("Watch AI    {work}    {plots} plots    {} planks    {} sites",
                        t.map.colony.stock[0], t.map.plan.blueprints.len())
                } else {
                    format!("Day {}    {:02}:{:02}    {people} settlers    {} planks    {} grain    {}",
                        (t.map.colony.fish_growth_days + 1./3.).floor() as u32 + 1,
                        minutes / 60, minutes % 60, t.map.colony.stock[0], crate::town_storage::totals(&t.map)[1],
                        if edit.watch_run.as_ref().is_some_and(|run| run.saving()) { "REC" } else { "LOG ERROR" })
                }
            }
            Label::Clock => {
                let minutes = t.map.colony.minutes as u32;
                let day = (t.map.colony.fish_growth_days + 1./3.).floor() as u32 + 1;
                let (rain, snow) = crate::town_weather::precipitation(t.weather);
                let weather = match (rain > 0., snow > 0.) {
                    (true, true) => "Sleet",
                    (true, false) => "Rain",
                    (false, true) => "Snow",
                    _ if t.weather[0] >= 65 => "Windy",
                    _ => "Clear",
                };
                let speed = match (hover_speed, t.map.colony.speed) {
                    (Some(0), _) => "Pause".into(),
                    (Some(n), _) => format!("Play at {n}×"),
                    (_, 0) => "Paused".into(),
                    (_, n) => format!("{n}×"),
                };
                let mut info = format!("Outdoors {} °C\n{weather}\nDay {day}\n{:02}:{:02}   {speed}",
                    t.weather[2], minutes / 60, minutes % 60);
                if overlays.temperature && let Some(cell) = t.cursor_cell.filter(|&c|t.map.inside(c)) {
                    let (_, temp) = crate::town_fire::HeatMap::new(&t).sample(cell);
                    info = format!("Feels like {temp:.1} °C\n{info}");
                }
                info
            }
            Label::Zone if let Some(i) = storage_crate => t.map.objects[i].kind.clone(),
            Label::StorageCapacity if storage_crate.is_some() => storage_crate.map(|i| format!("{} / {} used",
                crate::town_storage::occupancy(&t.map, i), crate::town_storage::capacity(&t.map.objects[i]))).unwrap_or_default(),
            Label::Zone => zone.map(|z| z.name.clone()).unwrap_or_default(),
            Label::Stacks => format!("{filled} stack{}", if filled == 1 { "" } else { "s" }),
            Label::StorageCapacity | Label::Capacity => zone
                .map(|z| {
                    if z.pasture {
                        let state = if crate::town_fauna::pens::enclosed(&t.map,z) { "Pen" } else { "Open" };
                        format!("{state}   /   {} tiles",z.cells.len())
                    } else {
                        format!("{} tile{}", z.cells.len(), if z.cells.len() == 1 { "" } else { "s" })
                    }
                })
                .unwrap_or_default(),
            Label::PastureInfo => zone.filter(|z| z.pasture).map(|z| {
                let count = t.map.colony.fauna.animals.iter().filter(|a| a.zone == Some(z.id)).count();
                format!("{count} animals assigned")
            }).unwrap_or_default(),
            Label::Priority => zone
                .map(|z| {
                    ["Low", "Normal", "Preferred", "Important", "Critical"]
                        [z.priority.min(4) as usize]
                        .to_string()
                })
                .unwrap_or_default(),
            Label::Selected => t.notice.clone(),
            Label::Hint if mode==Some("Mine") => {
                let size = crate::settlement::mining::size_steps(&t.map) as f32 * 0.25;
                let hint = if t.mine_hover.is_some_and(|order| !crate::settlement::mining::can_break(&t.map, order)) {
                    "Protected terrain"
                } else {
                    "Click to mark"
                };
                format!("{size:.2} m  /  Alt + wheel to resize  /  {hint}")
            }
            Label::Hint => format!("{}   |   {}", t.map.view_floor.map_or_else(|| "Surface".into(),|h|format!("Elevation {:.2} m",h as f32*0.25)), match mode {
                Some("Relocate") if t.selected.is_some() => "Choose a destination. Right-click to stop.",
                Some("Relocate") => "Choose an item to move. A villager will carry it.",
                None if t.dock == Dock::Catalog && t.build_admin => "Admin on. Click to place instantly. Turn off to plan construction.",
                None if t.dock == Dock::Catalog => "Place a plan. Workers build it, or select a villager and right-click the site.",
                Some("Chop") => "Drag over trees to mark them for felling.",
                Some("Gather") => "Mark bushes or loose goods. Delivery needs storage.",
                Some("Harvest") => "Drag over ripe bushes and apple trees.",
                Some("Haul") => "Move loose goods to the front of the hauling queue.",
                Some("Cancel") => "Drag across marks to cancel work.",
                Some("Deconstruct") => {
                    "Mark owned structures for dismantling and material recovery."
                }
                Some("Mine") => "Click a visible block to mark it for mining.",
                Some("CutPlants") => "Mark trees and plants for cutting.",
                Some("Fish") => "Click a fish or drag across water. Villagers need a rod, bait and a reachable bank.",
                Some("Hunt") => "Mark visible wild animals for hunting.",
                Some("Slaughter") => "Mark an owned animal for slaughter.",
                Some("Tame") => "Mark a wild animal for taming.",
                Some("Allow") => "Allow selected ground items to be used and hauled.",
                Some("Forbid") => "Keep selected ground items untouched.",
                Some("Claim") => "Reclaim forbidden goods and queue them for hauling.",
                Some("Smooth") => "Level uneven, unoccupied ground.",
                Some("PaintFloor") => "Paint a floor with Hearth ochre.",
                Some("Plan") => "Mark a site. Select a villager and right-click it to build.",
                Some("RemovePlan") => "Remove blueprint markers from the selected area.",
                Some("Select") => "Click a stockpile or growing zone to edit its settings.",
                Some("Delete") => "Click the zone to remove it. Goods stay in place.",
                Some("Shrink") => "Paint over tiles to remove them from the zone.",
                Some("Expand") => "Paint more tiles for the selected zone.",
                Some("Pasture") => "Paint pasture. Fence poultry in with a gate. Assign in Animals > Herd.",
                Some("Growing") => "Paint a field on open soil. Choose the crop in its settings.",
                Some("Stockpile") if t.zone_rect => {
                    "Drag a rectangle across open ground. Right-click to finish."
                }
                Some("Stockpile") => "Paint on open ground. Start inside a stockpile to extend it.",
                _ if t.dock == Dock::Zones => {
                    "Paint a stockpile, field or animal zone, or inspect an existing zone."
                }
                _ => "Choose an order and drag over targets.",
            }),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}
fn overlay(
    t: Res<Town>,
    _edit: Res<Edit>,
    overlays: Res<Overlays>,
    fish: Query<(&crate::town_fish::Catch,&GlobalTransform,&InheritedVisibility)>,
    mut lines: Gizmos<crate::editor::SelectionLines>,
    root: Single<&Visibility, With<Root>>,
) {
    if **root != Visibility::Visible {
        return;
    }
    let chosen = if overlays.rooms {t.room_hover.or_else(||selected_room(&t))}else{selected_room(&t)};
    let chosen_index=chosen.and_then(|(p,l)|crate::town_rooms::inspect(&t.map,p,l)).map(|r|r.index);
    if overlays.rooms || chosen_index.is_some() {
        let level=chosen.map(|a|a.1).unwrap_or(if t.cut==99{0}else{t.cut});
        for (i, o) in t.map.objects.iter().enumerate() {
            if !crate::town::home(o) || o.level!=level || o.level>t.cut || o.mine_floor!=t.map.view_floor {continue;}
            let selected = chosen_index == Some(i);
            if !overlays.rooms && !selected { continue; }
            let base = t.map.base(o) + 0.18;
            let frame = t.map.frame(o);
            let color = if selected { GOLD } else if crate::town_rooms::complete(&t.map,i) {
                Color::srgb_u8(74, 218, 152)
            } else { Color::srgb_u8(242, 171, 81) };
            for p in o.tiles() {
                let x = p.x as f32;
                let z = p.y as f32;
                let corners = [
                    vec3(x, base, z),
                    vec3(x + 1., base, z),
                    vec3(x + 1., base, z + 1.),
                    vec3(x, base, z + 1.),
                ].map(|p| frame.transform_point(p));
                for (dir, a, b) in [
                    (IVec2::NEG_Y, corners[0], corners[1]),
                    (IVec2::X, corners[1], corners[2]),
                    (IVec2::Y, corners[2], corners[3]),
                    (IVec2::NEG_X, corners[3], corners[0]),
                ] {
                    if !o.contains(p + dir) { lines.line(a, b, color); }
                }
            }
        }
    }
    if let Some(pawn) = t
        .selected
        .and_then(|i| t.map.objects.get(i))
        .and_then(|o| o.person.as_deref())
    {
        let lift = Vec3::Y * 0.14;
        let mut start = pawn.position + lift;
        let mut end = None;
        let route = Color::srgb_u8(255, 239, 155);
        for step in pawn.route_points() {
            let next = step + lift;
            let delta = next - start;
            let length = delta.length();
            let direction = delta.normalize_or_zero();
            let mut offset = 0.;
            while offset < length {
                lines.line(
                    start + direction * offset,
                    start + direction * (offset + 0.28_f32).min(length),
                    route,
                );
                offset += 0.4;
            }
            start = next;
            end = Some(next);
        }
        if let Some(at) = end {
            for sign in [-1., 1.] {
                let v = vec3(0.31, 0., sign * 0.31);
                for width in [-0.035, 0., 0.035] {
                    let mid = at + Vec3::X * width;
                    lines.line(mid - v, mid + v, route);
                }
            }
            lines.circle(
                Isometry3d::new(at, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                0.48,
                GOLD,
            );
        }
    }
    let draw = |[x, z]: [i32; 2],
                color: Color,
                lines: &mut Gizmos<crate::editor::SelectionLines>,
                fill: bool| {
        let a = vec3(
            x as f32,
            t.map.view_floor.unwrap_or(t.map.tile(x,z).height) as f32 * 0.25 + 0.05,
            z as f32,
        );
        let b = a + Vec3::X;
        let c = b + Vec3::Z;
        let d = a + Vec3::Z;
        lines.linestrip([a, b, c, d, a], color);
        if fill {
            for i in 1..9 {
                let k = i as f32 / 9.;
                lines.line(a.lerp(b, k), d.lerp(c, k), color.with_alpha(0.16));
            }
        }
    };
    if t.game_only {
        for (i, o) in t.map.objects.iter().enumerate() {
            let destination=crate::town_colony::relocation_destination(&t.map,i).or_else(|| {
                let target=crate::town_colony::relocation_target(&t.map,i)?;
                let floor=crate::town_colony::relocation_level(&t.map,i)?;
                let mut preview=o.clone();
                preview.x=target.x; preview.z=target.y; preview.level=floor;
                Some(preview)
            });
            let Some(destination)=destination else {continue};
            if destination.level>t.cut || destination.mine_floor!=t.map.view_floor {continue;}
            let point=t.map.frame(&destination).transform_point(destination.center().with_y(t.map.base(&destination)+0.08));
            let end=point;
            let p=end.xz().floor().as_ivec2();
            let gold=Color::srgb_u8(246,203,100);
            draw(p.to_array(),gold,&mut lines,true);
            let from=t.map.frame(o).transform_point(o.center().with_y(t.map.base(o)+0.3));
            lines.line(from,end,gold);
        }
    }
    for z in &t.map.plan.zones {
        if z.hidden && !(t.dock == Dock::Zones && t.tool == "Plan:Select") {
            continue;
        }
        let color = COLORS[z.color as usize % COLORS.len()].1;
        for &[x, y] in &z.cells {
            if t.terrain_peel.is_some_and(|peel| peel.hides_surface(&t.map, ivec2(x, y))) {
                continue;
            }
            let base = vec3(
                x as f32,
                t.map.tile(x, y).height as f32 * 0.25 + 0.06,
                y as f32,
            );
            for (dx, dy, a, b) in [
                (0, -1, Vec3::ZERO, Vec3::X),
                (0, 1, Vec3::Z, Vec3::Z + Vec3::X),
                (-1, 0, Vec3::ZERO, Vec3::Z),
                (1, 0, Vec3::X, Vec3::X + Vec3::Z),
            ] {
                if !z.cells.contains(&[x + dx, y + dy]) {
                    lines.line(base + a, base + b, color);
                    let inset = vec3(dx as f32, 0., dy as f32) * 0.045;
                    lines.line(base + a - inset, base + b - inset, color);
                }
            }
        }
    }
    for o in &t.map.plan.orders {
        if !o.visible(&t.map,t.map.view_floor) {continue;}
        let color = match o.kind {
            Kind::Chop => Color::srgb(1., 0.5, 0.28),
            Kind::Gather | Kind::Collect(_) => GOLD,
            Kind::Harvest => Color::srgb(0.56, 1., 0.54),
            Kind::Haul => Color::srgb(0.45, 0.78, 1.),
            Kind::Stairs(_) | Kind::Shaft(_,_) => GOLD,
            Kind::Slice(_,_) | Kind::Tunnel(_) => Color::srgb_u8(70, 217, 221),
            Kind::Mine | Kind::Cut(_) => Color::srgb_u8(174, 180, 187),
            Kind::Deconstruct | Kind::RemoveBelow(_) | Kind::RemoveAccess { .. } | Kind::Claim => Color::srgb_u8(244, 197, 108),
            Kind::CutPlants => Color::srgb_u8(133, 194, 103),
            Kind::Smooth => Color::srgb_u8(185, 196, 183),
            Kind::PaintBuilding | Kind::PaintFloor | Kind::RemovePaint => {
                Color::srgb_u8(222, 179, 94)
            }
        };
        if matches!(o.kind, Kind::RemoveAccess { .. })
            && let Some(index) = crate::settlement::work::object_target(&t.map, *o)
        {
            let object = &t.map.objects[index];
            let (lo, hi) = crate::editor::bounds(&t.map, object, t.cut);
            let frame = t.map.frame(object);
            lines.cuboid(
                Transform::from_translation(frame.transform_point((lo + hi) * 0.5))
                    .with_rotation(frame.rotation)
                    .with_scale(hi - lo),
                color,
            );
            continue;
        }
        if t.map.view_floor.is_none() && matches!(o.kind, Kind::Slice(_, hi) if hi < t.map.tile(o.at[0],o.at[1]).height) {
            let [x, z] = o.at;
            for (normal, lo, hi) in o.exposed_slice_faces(&t.map) {
                let normal = vec3(normal.x as f32, 0., normal.y as f32);
                let center = vec3(x as f32 + 0.5, (lo + hi) as f32 * 0.125, z as f32 + 0.5) + normal * 0.505;
                let a = Vec3::Y.cross(normal) * 0.46;
                let b = Vec3::Y * ((hi - lo) as f32 * 0.125 - 0.015);
                lines.linestrip([center-a-b, center+a-b, center+a+b, center-a+b, center-a-b], color);
                lines.line(center-a-b, center+a+b, color);
                lines.line(center+a-b, center-a+b, color);
            }
            continue;
        }
        draw(o.at, color, &mut lines, false);
        let [x, z] = o.at;
        let p = vec3(
            x as f32 + 0.5,
            t.map.view_floor.unwrap_or(t.map.tile(x,z).height) as f32 * 0.25 + 0.1,
            z as f32 + 0.5,
        );
        let a = Vec3::X * 0.23;
        let b = Vec3::Z * 0.23;
        lines.line(p - a - b, p + a + b, color);
        lines.line(p + a - b, p - a + b, color);
    }
    if t.tool == "Plan:Mine" && let Some(order) = t.mine_hover {
        use crate::settlement::mining;
        mining::draw_hover(&t.map, order, mining::can_break(&t.map, order), t.terrain_peel, &mut lines);
    }
    // Build orders also reserve a plan cell. Only draw standalone planning marks.
    let sites: std::collections::HashSet<_> = t.map.plan.blueprints.iter()
        .map(|site| site.pos().to_array()).collect();
    for &at in &t.map.plan.plans {
        if sites.contains(&at) { continue; }
        draw(at, Color::srgb_u8(244, 197, 108), &mut lines, false);
        let [x, z] = at;
        let center = vec3(
            x as f32 + 0.5,
            t.map.tile(x, z).height as f32 * 0.25 + 0.12,
            z as f32 + 0.5,
        );
        lines.line(center - Vec3::X * 0.25, center + Vec3::X * 0.25, GOLD);
        lines.line(center - Vec3::Z * 0.25, center + Vec3::Z * 0.25, GOLD);
    }
    for &at in &t.map.plan.forbidden {
        draw(at, Color::srgb_u8(230, 93, 77), &mut lines, false);
        let [x, z] = at;
        let center = vec3(
            x as f32 + 0.5,
            t.map.tile(x, z).height as f32 * 0.25 + 0.13,
            z as f32 + 0.5,
        );
        let a = Vec3::X * 0.28;
        let b = Vec3::Z * 0.28;
        lines.line(center - a - b, center + a + b, Color::srgb_u8(230, 93, 77));
        lines.line(center + a - b, center - a + b, Color::srgb_u8(230, 93, 77));
    }
    if t.dock != Dock::Build {
        if t.map.view_floor.is_none() && (!t.map.plan.fishing.is_empty() || t.tool=="Plan:Fish") {
            for (catch,tr,visible) in &fish {
                if !visible.get() || !catch.rod_target() || t.map.caught.contains(&catch.key) {continue;}
                let marked=t.map.plan.fishing.contains(&catch.key);
                if !marked && t.tool!="Plan:Fish" {continue;}
                let center=tr.translation()+Vec3::Y*0.34;
                let color=if marked {Color::srgb_u8(87,240,219)}else{Color::srgba(0.9,0.98,1.,0.6)};
                lines.circle(Isometry3d::new(center,Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),if marked {0.34}else{0.24},color);
                if marked {
                    let top=center+Vec3::Y*0.53;
                    lines.line(top,center+Vec3::Y*0.23,color);
                    lines.line(top,top+Vec3::X*0.22-Vec3::Y*0.08,color);
                    lines.line(top+Vec3::X*0.22-Vec3::Y*0.08,top-Vec3::Y*0.16,color);
                }
            }
        }
        for (at, tool) in crate::settlement::animals::marks(&t.map) {
            let color = match tool {
                crate::settlement::Tool::Hunt => Color::srgb_u8(255, 181, 91),
                crate::settlement::Tool::Tame => Color::srgb_u8(98, 207, 179),
                crate::settlement::Tool::Slaughter => Color::srgb_u8(232, 103, 86),
                _ => continue,
            };
            if t.map.inside(IVec2::from_array(at)) {
                draw(at, color, &mut lines, false);
            }
        }
    }
    if let Some(stroke) = &t.zone_brush {
        let tint = if t.tool == "Plan:Shrink" {
            COLORS[5].1
        } else {
            GOLD
        };
        for &at in &stroke.cells {
            draw(at, tint, &mut lines, true);
        }
    } else if let Some(p) = t.zone_hover
        && t.tool != "Plan:Select"
    {
        if t.tool == "Plan:Mine" {
            return;
        }
        let a = t.zone_drag.unwrap_or(p);
        let h = t.map.size / 2;
        for x in a[0].min(p[0]).max(t.map.world_center.x-h)..=a[0].max(p[0]).min(t.map.world_center.x+h - 1) {
            for z in a[1].min(p[1]).max(t.map.world_center.y-h)..=a[1].max(p[1]).min(t.map.world_center.y+h - 1) {
                draw([x, z], GOLD, &mut lines, false);
            }
        }
    }
}
