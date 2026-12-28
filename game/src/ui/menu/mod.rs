use super::*;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
pub(crate) use hearth_ui::settings::{Action, MenuLabel};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bindings {
    pub jump: KeyCode,
    pub crouch: KeyCode,
    camera: [u8; 3],
    options: [bool; 3],
}
impl Default for Bindings {
    fn default() -> Self {
        Self {
            jump: KeyCode::Space,
            crouch: KeyCode::KeyC,
            camera: [1; 3],
            options: [true, true, false],
        }
    }
}
pub(crate) fn key_name(k: KeyCode) -> String {
    format!("{k:?}").trim_start_matches("Key").to_owned()
}
fn allowed() -> [KeyCode; 17] {
    use KeyCode::*;
    [
        Space, KeyC, KeyV, KeyF, KeyG, KeyB, KeyN, KeyM, KeyQ, KeyR, KeyT, KeyY, KeyU, KeyI, KeyO,
        KeyP, KeyX,
    ]
}
impl Bindings {
    pub fn load() -> Self {
        if std::env::args().any(|a| a.starts_with("--test-")) {
            return Self::default();
        }
        let Ok(s) = std::fs::read_to_string(stash::folder().join("town-keys.txt")) else {
            return Self::default();
        };
        Self::parse(&s)
    }
    fn parse(s: &str) -> Self {
        let mut fields = s.split_whitespace();
        let (Some(a), Some(b)) = (fields.next(), fields.next()) else {
            return Self::default();
        };
        let camera = std::array::from_fn(|_| {
            fields
                .next()
                .and_then(|x| x.parse::<u8>().ok())
                .filter(|&v| v < 3)
                .unwrap_or(1)
        });
        let mut options = Self::default().options;
        for (option, field) in options.iter_mut().zip(fields) {
            if let Ok(v) = field.parse::<bool>() {
                *option = v;
            }
        }
        let find = |name: &str| allowed().into_iter().find(|k| key_name(*k) == name);
        match (find(a), find(b)) {
            (Some(jump), Some(crouch)) if jump != crouch => Self {
                jump,
                crouch,
                camera,
                options,
            },
            _ => Self::default(),
        }
    }
    pub(crate) fn names(self) -> bool {
        self.options[2]
    }
    pub(crate) fn pan(self) -> f32 {
        self.factor(0)
    }
    pub(crate) fn zoom(self) -> f32 {
        self.factor(1)
    }
    pub(crate) fn orbit(self) -> f32 {
        self.factor(2)
    }
    fn factor(self, index: usize) -> f32 {
        [0.6, 1., 1.55][self.camera[index] as usize]
    }
    fn encoded(self) -> String {
        let [pan, zoom, orbit] = self.camera;
        let [vsync, audio, names] = self.options;
        format!(
            "{} {} {pan} {zoom} {orbit} {vsync} {audio} {names}",
            key_name(self.jump),
            key_name(self.crouch)
        )
    }
    fn change(&mut self, index: usize, key: KeyCode) -> Result<(), &'static str> {
        if !allowed().contains(&key) {
            return Err("Reserved key. Try a free letter or Space.");
        }
        let mut next = *self;
        if index == 0 {
            next.jump = key;
        } else {
            next.crouch = key;
        }
        if next.jump == next.crouch {
            return Err("Already assigned. Pick another key.");
        }
        *self = next;
        Ok(())
    }
    fn save(self) -> &'static str {
        if std::env::args().any(|a| a.starts_with("--test-")) {
            return "Test binding";
        }
        let dir = stash::folder();
        let s = self.encoded();
        if std::fs::create_dir_all(&dir)
            .and_then(|_| std::fs::write(dir.join("town-keys.txt"), s))
            .is_ok()
        {
            "Settings saved"
        } else {
            "In use this session only"
        }
    }
}
#[cfg(test)]
#[test]
fn town_bindings_reject_conflicts() {
    let mut b = Bindings::default();
    assert!(b.change(0, KeyCode::KeyC).is_err());
    assert!(b.change(1, KeyCode::KeyW).is_err());
    assert_eq!(b, Bindings::default());
    assert!(b.change(1, KeyCode::KeyV).is_ok());
    assert_eq!(b.crouch, KeyCode::KeyV);
}

#[test]
fn camera_settings_preserve_old_key_files_and_validate_speed() {
    let b = Bindings::parse("Space V");
    assert_eq!((b.crouch, b.camera), (KeyCode::KeyV, [1; 3]));
    let changed = Bindings::parse("Space V 0 2 9 false false true");
    assert_eq!(changed.options, [false, false, true]);
    assert!(changed.pan() < 1. && changed.zoom() > 1. && changed.orbit() == 1.);
    assert_eq!(Bindings::parse(&changed.encoded()), changed);
}

mod replays;
mod settings;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Home,
    Bindings,
    Tests,
}
#[derive(Resource)]
pub struct Menu {
    pub open: bool,
    pub library: bool,
    started: bool,
    modal: bool,
    section: u8,
    page: Page,
    capture: Option<usize>,
    message: String,
    runner: replays::Runner,
    test_status: String,
}
impl Menu {
    pub fn new(open: bool) -> Self {
        Self {
            open,
            started: !open,
            modal: false,
            section: 1,
            library: false,
            page: Page::Home,
            capture: None,
            message: String::new(),
            runner: replays::Runner::default(),
            test_status: String::new(),
        }
    }
}
pub fn playing(menu: Res<Menu>, town: Res<town::Town>) -> bool {
    !menu.open && !town.active
}
#[derive(Component)]
pub struct Screen;
#[derive(Component)]
pub struct Landscape;

fn label(s: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(s),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(color),
    )
}

fn compact_button(
    p: &mut ChildSpawnerCommands,
    action: Action,
    title: &str,
    width: Val,
    color: Color,
) {
    p.spawn((
        action,
        Interaction::None,
        bevy::ui::FocusPolicy::Block,
        Node {
            width,
            height: Val::Px(34.),
            flex_shrink: 0.,
            align_items: AlignItems::Center,
            padding: UiRect::horizontal(Val::Px(11.)),
            border: UiRect::all(Val::Px(1.)),
            ..default()
        },
        BackgroundColor(Color::srgb_u8(32, 40, 37)),
        BorderColor(Color::srgb_u8(54, 62, 56)),
        BorderRadius::all(Val::Px(5.)),
    ))
    .with_child((label(title, 16., color), bevy::ui::FocusPolicy::Pass));
}
// Coordinates in the 924 x 550 preview. Children inherit the landscape crop.
#[derive(Component)]
pub struct MenuLight {
    origin: Vec2,
    phase: f32,
    kind: LightKind,
}

#[derive(Clone, Copy)]
enum LightKind {
    Lamp,
    Firefly,
    Halo,
    Ripple,
}

fn soft_light() -> Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let pixels = (0..64 * 64)
        .flat_map(|i| {
            let p = (vec2((i % 64) as f32, (i / 64) as f32) - Vec2::splat(31.5)) / 32.;
            let a = (1. - p.length_squared()).max(0.).powi(3);
            [255, 255, 255, (255. * a) as u8]
        })
        .collect();
    Image::new(
        Extent3d {
            width: 64,
            height: 64,
            ..default()
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    )
}

pub fn animate_landscape(
    time: Res<Time<Real>>,
    menu: Res<Menu>,
    mut lights: Query<(&MenuLight, &mut Node, &mut ImageNode)>,
) {
    if !menu.open || menu.library {
        return;
    }
    let t = time.elapsed_secs();
    for (light, mut node, mut image) in &mut lights {
        let p = light.phase;
        let mut pos = light.origin;
        let alpha = match light.kind {
            LightKind::Lamp => {
                0.20 + 0.065 * (2.3 * t + p).sin()
                    + 0.035 * (5.7 * t + p).sin()
                    + 0.018 * (10.1 * t + p).sin()
            }
            LightKind::Firefly | LightKind::Halo => {
                pos.x += 15. * (0.46 * t + p).sin() + 5. * (1.1 * t + p).cos();
                pos.y += 9. * (0.68 * t + p).cos() + 3. * (1.4 * t + p).sin();
                let pulse = (0.5 + 0.5 * (t * (1.4 + 0.3 * p.sin()) + p).sin()).powi(2);
                pulse
                    * if matches!(light.kind, LightKind::Halo) {
                        0.38
                    } else {
                        1.
                    }
            }
            LightKind::Ripple => {
                let cycle = (t * 0.32 + p).fract();
                pos += vec2(-22., 19.) * (cycle - 0.5);
                0.68 * (cycle * std::f32::consts::PI).sin().powi(2)
            }
        };
        image.color.set_alpha(alpha);
        node.left = Val::Percent(100. * pos.x / 924.);
        node.top = Val::Percent(100. * pos.y / 550.);
    }
}

pub fn setup(mut c: Commands, mut images: ResMut<Assets<Image>>, menu: Res<Menu>) {
    if !menu.open
        && std::env::args().any(|a| a.starts_with("--record-") || a == "--test-yard")
        && !std::env::args().any(|a| a == "--watch-replay")
    {
        return;
    }
    let background = images.add(
        Image::from_buffer(
            hearth_embedded::MENU,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::linear(),
            default(),
        )
        .unwrap(),
    );
    let icons = images.add(
        Image::from_buffer(
            hearth_embedded::NAVIGATION,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::linear(),
            default(),
        )
        .unwrap(),
    );
    let gold = Color::srgb_u8(212, 174, 104);
    let cream = Color::srgb_u8(240, 232, 215);
    let muted = Color::srgb_u8(157, 168, 162);
    c.spawn((
        Screen,
        GlobalZIndex(1000),
        Node {
            display: if menu.open {
                Display::Flex
            } else {
                Display::None
            },
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            justify_content: JustifyContent::End,
            align_items: AlignItems::Center,
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(Color::BLACK),
    ))
    .with_children(|root| {
        root.spawn((
            Landscape,
            ImageNode::new(background),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.),
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
        )).with_children(|scene| {
            let texture = images.add(soft_light());
            let mut add = |kind, x, y, w: f32, h: f32, phase, color: Color| {
                scene.spawn((
                    MenuLight { origin: vec2(x - w*0.5, y - h*0.5), phase, kind },
                    ImageNode { color: color.with_alpha(0.), ..ImageNode::new(texture.clone()) },
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100. * w / 924.),
                        height: Val::Percent(100. * h / 550.),
                        ..default()
                    },
                ));
            };
            let amber = Color::srgb_u8(255, 178, 60);
            for (i, (x,y)) in [(295.,202.),(360.,225.),(428.,258.),(380.,136.),
                (515.,244.),(572.,195.),(781.,397.),(632.,336.)].into_iter().enumerate() {
                let tint = if i == 7 { Color::srgb_u8(85,255,249) } else { amber };
                add(LightKind::Lamp, x,y,134.,136.,i as f32 * 0.84,tint);
            }
            for (i, (x,y)) in [(95.,326.),(157.,277.),(193.,353.),(241.,316.),
                (337.,447.),(395.,386.),(452.,342.),(480.,415.),(550.,367.),
                (587.,303.),(512.,475.),(690.,253.),(174.,169.),(353.,489.)].into_iter().enumerate() {
                let phase = i as f32 * 2.4;
                add(LightKind::Halo,x,y,26.,26.,phase,Color::srgb_u8(255,209,47));
                add(LightKind::Firefly,x,y,6.,6.,phase,Color::srgb_u8(255,255,158));
            }
            for (i, (x,y)) in [(635.,518.),(671.,505.),(712.,424.),(745.,404.),
                (749.,368.),(790.,350.),(843.,323.),(878.,265.)].into_iter().enumerate() {
                add(LightKind::Ripple,x,y,22.,2.8,i as f32 * 0.61,Color::srgb_u8(166,246,255));
            }
        });
        let review_tests = std::env::args().any(|arg| arg == "--tests-menu-review");
        for page in [Page::Home, Page::Bindings, Page::Tests] {
        if page == Page::Tests && !review_tests {
            continue;
        }
        let settings = page == Page::Bindings;
        root.spawn((
            page,
            Node {
                display: if page == Page::Home { Display::Flex } else { Display::None },
                width: Val::Px(if settings { 970. } else { 398. }),
                height: if settings { Val::Px(716.) } else { Val::Percent(100.) },
                padding: if settings {UiRect::ZERO} else {UiRect::axes(Val::Px(22.), Val::Px(14.))},
                row_gap: Val::Px(if settings {0.} else {7.}),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                border: if settings { UiRect::all(Val::Px(1.)) } else { UiRect::left(Val::Px(1.)) },
                ..default()
            },
            BorderRadius::all(Val::Px(if settings {12.} else {0.})),
            BackgroundColor(Color::srgba_u8(23,29,27,247)),
            BorderColor(Color::srgb_u8(212,174,104)),
        ))
        .with_children(|panel| {
            if settings { settings::setup(panel); return; }
            let title = match page {
                Page::Home => "H E A R T H",
                Page::Bindings => "Settings",
                Page::Tests => "Tests",
            };
            panel.spawn(label(title, 46., cream));
            panel.spawn((
                Node {
                    height: Val::Px(2.),
                    width: Val::Px(66.),
                    margin: UiRect::bottom(Val::Px(20.)),
                    ..default()
                },
                BackgroundColor(gold),
            ));
            if page == Page::Tests {
                panel.spawn(label("Watch a replay, then explore the scene.", 15., muted));
                panel.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: Val::Px(5.),
                    margin: UiRect::vertical(Val::Px(7.)),
                    ..default()
                })
                .with_children(|grid| {
                    for (i, replay) in replays::REPLAYS.iter().enumerate() {
                        compact_button(grid, Action::Replay(i), replay.name, Val::Percent(49.), cream);
                    }
                });
                panel.spawn((MenuLabel::TestStatus, label("", 14., gold)));
                compact_button(panel, Action::Back, "Back", Val::Percent(100.), cream);
                return;
            }
            let main = [
                (
                    Action::Build,
                    "Colony Manager",
                    "Manage villagers and give orders",
                ),
                (
                    Action::Watch,
                    "Watch",
                    "Three settlers build a colony on their own",
                ),
                (
                    Action::Editor,
                    "Map Designer",
                    "Design towns, terrain and interiors",
                ),
                (Action::Keys, "Settings", ""),
            ];
            for (act,title,tip) in main {
                panel
                    .spawn((
                        act,
                        Interaction::None,
                        bevy::ui::FocusPolicy::Block,
                        Node {
                            padding: UiRect{left:Val::Px(58.),right:Val::Px(8.),top:Val::Px(7.),bottom:Val::Px(7.)},
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.),
                            border: UiRect::all(Val::Px(1.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb_u8(32,40,37)),
                        BorderColor(Color::srgb_u8(54,62,56)),
                        BorderRadius::all(Val::Px(5.)),
                    ))
                    .with_children(|button| {
                        {
                            let index = match act {
                                Action::Editor => 0,
                                Action::Build | Action::Watch => 3,
                                Action::Keys => 4,
                                _ => unreachable!("unexpected main menu option"),
                            };
                            let x = index as f32 * 96.;
                            button.spawn((
                                ImageNode {
                                    image: icons.clone(),
                                    rect: Some(Rect::new(x, 0., x + 96., 96.)),
                                    ..default()
                                },
                                Node {
                                    position_type: PositionType::Absolute, left: Val::Px(8.),
                                    top: Val::Percent(50.), margin: UiRect::top(Val::Px(-16.)),
                                    width: Val::Px(32.), height: Val::Px(32.), ..default()
                                },
                                bevy::ui::FocusPolicy::Pass,
                            ));
                            button.spawn((Node{position_type:PositionType::Absolute,left:Val::Px(45.),
                                top:Val::Percent(20.),height:Val::Percent(60.),width:Val::Px(1.),..default()},
                                BackgroundColor(Color::srgb_u8(70,74,62)),bevy::ui::FocusPolicy::Pass));
                        }
                        button.spawn(label(title, if tip.is_empty() { 17. } else { 20. }, cream));
                        if !tip.is_empty() {
                            button.spawn(label(tip, 13., muted));
                        }
                    });
            }
            if review_tests {
                panel.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() })
                    .with_children(|footer| {
                        compact_button(footer, Action::Tests, "Tests", Val::Percent(49.), cream);
                        compact_button(footer, Action::Quit, "Quit", Val::Percent(49.), cream);
                    });
            } else {
                compact_button(panel, Action::Quit, "Quit", Val::Percent(100.), cream);
            }
            panel.spawn((
                label("G  Colony Manager    E  Map Designer", 14., gold),
                Node {
                    margin: UiRect::top(Val::Px(14.)),
                    ..default()
                },
            ));
        });
        }
    });
}
pub fn show_bindings(
    town: Res<town::Town>,
    menu: Res<Menu>,
    edit: Res<crate::editor::Edit>,
    mut pages: Query<(&Page, &mut Node), (Without<Action>, Without<Screen>, Without<Landscape>)>,
    mut root: Single<
        (&mut Node, &mut BackgroundColor),
        (With<Screen>, Without<Landscape>, Without<Action>),
    >,
    mut landscape: Single<&mut Node, (With<Landscape>, Without<Action>)>,
    mut actions: Query<(&Action, &mut Node)>,
    mut sections: Query<
        (&settings::Section, &mut Node),
        (
            Without<Page>,
            Without<Screen>,
            Without<Landscape>,
            Without<Action>,
        ),
    >,
    mut labels: Query<(&MenuLabel, &mut Text)>,
) {
    if !menu.open {
        return;
    }
    root.0.justify_content = if menu.modal || menu.page == Page::Bindings {
        JustifyContent::Center
    } else {
        JustifyContent::End
    };
    root.1.0 = if menu.modal {
        Color::srgba(0.02, 0.03, 0.02, 0.55)
    } else {
        Color::BLACK
    };
    landscape.display = if menu.modal {
        Display::None
    } else {
        Display::Flex
    };
    for (action, mut node) in &mut actions {
        if let Action::Autopilot(enable) = action {
            node.display = if menu.modal && edit.can_autopilot(&town) && *enable != edit.autopilot {
                Display::Flex
            } else {
                Display::None
            };
        }
        if matches!(action, Action::MainMenu) {
            node.display = if menu.modal {
                Display::Flex
            } else {
                Display::None
            };
        }
    }
    for (section, mut node) in &mut sections {
        node.display = if section.0 == menu.section {
            Display::Flex
        } else {
            Display::None
        };
    }
    for (page, mut node) in &mut pages {
        node.display = if !menu.library && *page == menu.page {
            Display::Flex
        } else {
            Display::None
        };
    }
    for (label, mut text) in &mut labels {
        let i = match label {
            MenuLabel::Heading => {
                text.0 = "Settings".into();
                continue;
            }
            MenuLabel::Return => {
                text.0 = if menu.modal { "Resume" } else { "Back" }.into();
                continue;
            }
            MenuLabel::TestStatus if menu.page == Page::Tests => {
                if text.0 != menu.test_status {
                    text.0.clone_from(&menu.test_status);
                }
                continue;
            }
            MenuLabel::Binding(i) if menu.page == Page::Bindings => *i,
            _ => continue,
        };
        let b = edit.bindings;
        text.0 = if i == 2 {
            menu.message.clone()
        } else if menu.capture == Some(i) {
            "...".into()
        } else {
            key_name(if i == 0 { b.jump } else { b.crouch })
        };
    }
}
pub fn input(
    mut prior: Local<Option<Box<(town::Town, crate::editor::Edit)>>>,
    mut session: ResMut<town_pack::Session>,
    mut menu: ResMut<Menu>,
    yard: Res<Yard>,
    mut town: ResMut<town::Town>,
    (library, mut stock): (
        Res<town_ui::Library>,
        ResMut<crate::settlement_ui::StockList>,
    ),
    mut edit: ResMut<crate::editor::Edit>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut window: Single<&mut Window>,
    mut scale: ResMut<UiScale>,
    mut screens: Query<&mut Node, (With<Screen>, Without<Landscape>)>,
    mut picture: Query<&mut Node, With<Landscape>>,
    mut buttons: Query<(
        &Action,
        &Interaction,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut exit: EventWriter<AppExit>,
) {
    let present = if edit.bindings.options[0] {
        bevy::window::PresentMode::AutoVsync
    } else {
        bevy::window::PresentMode::AutoNoVsync
    };
    if window.present_mode != present {
        window.present_mode = present;
    }
    crate::editor::fishing_audio(edit.bindings.options[1]);
    let Ok(mut screen) = screens.single_mut() else {
        return;
    };
    if let Some(result) = menu.runner.poll() {
        menu.test_status = result;
    }
    let esc = keys.just_pressed(KeyCode::Escape);
    if esc && !menu.open && town.work_menu.take().is_some() {
        keys.clear_just_pressed(KeyCode::Escape);
        return;
    }
    if menu.open {
        screen.display = Display::Flex;
    } else if screen.display != Display::None {
        screen.display = Display::None;
    }
    if !menu.open
        && town.active
        && (library.typing
            || library.maps_open
            || library.weather_open
            || library.help_open
            || library.layers_open
            || library.panels_open)
    {
        return;
    }
    if !menu.open
        && !town.active
        && keys.just_pressed(KeyCode::KeyZ)
        && !yard.inventory
        && !yard.fort.active
    {
        menu.open = true;
    }
    if !menu.open {
        if town.active && town.items_open {
            return;
        }
        if town.active && esc && edit.dragging() {
            return;
        }
        'panels: {
            if !esc || !town.active {
                break 'panels;
            }
            use crate::settlement_ui::Dock;
            if town.map.colony.storage.open {
                town.map.colony.storage.open = false;
            } else if town.map.colony.open {
                town.map.colony.open = false;
            } else if stock.0 {
                stock.0 = false;
            } else if town.dock == Dock::Zones {
                crate::settlement_ui::close_zone(&mut town);
            } else if !matches!(town.dock, Dock::Closed | Dock::Build)
                || (edit.player.is_none()
                    && (town.selected.is_some()
                        || !edit.multi.is_empty()
                        || edit.world_selection_info(&town).is_some()))
            {
                if town.dock != Dock::Build {
                    town.dock = Dock::Closed;
                }
                crate::editor::command(&mut town, &mut edit, "Deselect");
                town.zone_drag = None;
                town.zone_brush = None;
                town.zone_hover = None;
                town.map.mine_top = None;
            } else {
                // No panel consumed Escape. Cancel a tool or open settings below.
                if edit.player.is_none() && town.tool != "Select" {
                    town.tool = "Select".into();
                    town.notice.clear();
                    return;
                }
                break 'panels;
            }
            keys.clear_just_pressed(KeyCode::Escape);
            return;
        }
        if !esc || (!town.active && (yard.inventory || yard.fort.active)) {
            return;
        }
        menu.open = true;
        menu.modal = true;
        menu.page = Page::Bindings;
        menu.section = 1;
        menu.message = "Select Jump or Crouch to change its key.".into();
        keys.clear_just_pressed(KeyCode::Escape);
        screen.display = Display::Flex;
        return;
    }
    if menu.library {
        scale.0 = (window.height() / 640.)
            .min(window.width() / 970.)
            .min((window.height() / 900.).max(1.))
            .clamp(0.1, 1.6);
        return;
    }
    let factor = if menu.page == Page::Bindings {
        (window.height() / 756.).min(window.width() / 1010.)
    } else {
        (window.height() / 780.).min(window.width() / 460.)
    }
    .clamp(0.1, 1.0);
    if scale.0 != factor {
        scale.0 = factor;
    }
    if let Ok(mut n) = picture.single_mut() {
        let w = window.width() / factor;
        let h = window.height() / factor;
        let width = w.max(h * 1320. / 786.);
        n.width = Val::Px(width);
        n.height = Val::Px(width * 786. / 1320.);
        n.left = Val::Px(-((width - w) * 0.54 + 95.).min((width - w).max(0.)));
    }
    if let Some(index) = menu.capture {
        if esc {
            menu.capture = None;
            menu.message = "Cancelled".into();
        } else if let Some(k) = keys.get_just_pressed().next().copied() {
            match edit.bindings.change(index, k) {
                Ok(()) => {
                    menu.capture = None;
                    menu.message = edit.bindings.save().into();
                }
                Err(msg) => menu.message = msg.into(),
            }
        }
        return;
    }
    let mut selected = if menu.modal && keys.just_pressed(KeyCode::KeyM) {
        Some(Action::MainMenu)
    } else if menu.page != Page::Home {
        esc.then_some(Action::Back)
    } else if keys.just_pressed(KeyCode::KeyE) {
        Some(Action::Editor)
    } else if keys.just_pressed(KeyCode::KeyG) || keys.just_pressed(KeyCode::KeyB) {
        Some(Action::Build)
    } else if menu.started && esc {
        Some(if edit.watch && !edit.autopilot {
            Action::Watch
        } else if town.editor_only {
            Action::Editor
        } else {
            Action::Build
        })
    } else {
        None
    };
    for (act, state, mut bg, mut border) in &mut buttons {
        if matches!(act, Action::Replay(_)) && menu.runner.running() {
            bg.0 = Color::srgb_u8(27, 32, 30);
            border.0 = Color::srgb_u8(54, 62, 56);
            continue;
        }
        let hover = *state != Interaction::None;
        let choice = match *act {
            Action::Autopilot(_) => Some(edit.autopilot),
            Action::Speed(index, value) => Some(edit.bindings.camera[index] == value),
            Action::Section(i) => {
                Some(i == menu.section || i == 6 && matches!(menu.section, 1 | 5))
            }
            Action::Setting(i, value) => Some(edit.bindings.options[i] == value),
            _ => None,
        };
        if let Some(active) = choice {
            bg.0 = if active {
                Color::srgb_u8(119, 90, 39)
            } else if hover {
                Color::srgb_u8(64, 58, 42)
            } else {
                Color::srgb_u8(33, 42, 39)
            };
            border.0 = if active || hover {
                Color::srgb_u8(222, 184, 113)
            } else {
                Color::srgb_u8(63, 74, 67)
            };
            if !active && !hover && matches!(act, Action::Section(0 | 2 | 3 | 4 | 6)) {
                bg.0 = Color::NONE;
                border.0 = Color::NONE;
            }
            if *state == Interaction::Hovered && mouse.just_released(MouseButton::Left) {
                selected = Some(*act);
            }
            continue;
        }
        let primary = matches!(act, Action::Back) && menu.page == Page::Bindings;
        bg.0 = if primary {
            if hover {
                Color::srgb_u8(250, 215, 154)
            } else {
                Color::srgb_u8(226, 184, 111)
            }
        } else if hover {
            Color::srgb_u8(62, 55, 40)
        } else {
            Color::srgb_u8(32, 40, 37)
        };
        border.0 = if hover
            || primary
            || menu.page == Page::Bindings
                && matches!(act, Action::Bind(_) | Action::Reset | Action::MainMenu)
        {
            Color::srgb_u8(212, 174, 104)
        } else {
            Color::srgb_u8(54, 62, 56)
        };
        if matches!(act, Action::Close) && !hover {
            bg.0 = Color::NONE;
            border.0 = Color::NONE;
        }
        if *state == Interaction::Hovered && mouse.just_released(MouseButton::Left) {
            selected = Some(*act);
        }
    }
    if matches!(
        selected,
        Some(
            Action::Editor
                | Action::Build
                | Action::Watch
                | Action::Quit
        )
    ) && let Some(saved) = prior.take()
    {
        let revision = town.revision + 1;
        let bindings = edit.bindings;
        *session = default();
        (*town, *edit) = *saved;
        edit.bindings = bindings;
        town.revision = revision;
    }
    match selected {
        Some(Action::Watch) => {
            let bindings = edit.bindings;
            let revision = town.revision;
            let testing = edit.testing;
            *prior = Some(Box::new((
                std::mem::take(&mut *town),
                std::mem::take(&mut *edit),
            )));
            *session = default();
            edit.bindings = bindings;
            edit.testing = testing;
            town.revision = revision;
            crate::editor::open_watch(&mut town, &mut edit);
            menu.open = false;
            menu.started = true;
            screen.display = Display::None;
            keys.clear_just_pressed(KeyCode::Escape);
        }
        Some(Action::Keys) => {
            menu.page = Page::Bindings;
            menu.section = 1;
            menu.message = "Select Jump or Crouch to change its key.".into();
        }
        Some(Action::Tests) => menu.page = Page::Tests,
        Some(Action::Replay(i)) => {
            let verify_handoff =
                edit.testing && std::env::args().any(|arg| arg == "--tests-menu-review");
            menu.test_status = match menu.runner.start(i, verify_handoff) {
                Ok(()) => format!("Running {}…", replays::REPLAYS[i].name),
                Err(err) => format!("Could not start replay. {err}"),
            };
        }
        Some(Action::Bind(i)) => {
            menu.capture = Some(i);
            menu.message = "Press a free letter or Space. Esc cancels.".into();
        }
        Some(Action::Autopilot(enable)) => {
            if menu.modal && edit.can_autopilot(&town) && edit.autopilot != enable {
                edit.toggle_autopilot(&mut town);
                menu.modal = false;
                menu.open = false;
                menu.page = Page::Home;
                screen.display = Display::None;
            }
        }
        Some(Action::Section(section)) => {
            menu.section = if section == 6 { 1 } else { section };
            menu.message = "Select Jump or Crouch to change its key.".into();
        }
        Some(Action::Setting(index, value)) => {
            edit.bindings.options[index] = value;
            menu.message = edit.bindings.save().into();
        }
        Some(Action::Speed(index, value)) => {
            edit.bindings.camera[index] = value;
            menu.message = edit.bindings.save().into();
        }
        Some(Action::Reset) => {
            edit.bindings = Bindings::default();
            menu.message = edit.bindings.save().into();
        }
        Some(Action::Close | Action::Back) if menu.modal => {
            menu.modal = false;
            menu.open = false;
            menu.page = Page::Home;
            screen.display = Display::None;
            keys.clear_just_pressed(KeyCode::Escape);
            if !town.active {
                scale.0 = 1.;
            }
        }
        Some(Action::Close | Action::Back | Action::MainMenu) => {
            edit.stop_autopilot(&mut town);
            if edit.watch {
                edit.watch_run.take();
            }
            menu.modal = false;
            menu.page = Page::Home;
            menu.capture = None;
        }
        Some(Action::Quit) => {
            exit.write(AppExit::Success);
        }
        Some(Action::Build | Action::Editor) => {
            if !edit.testing || !keys.just_pressed(KeyCode::KeyB) {
                edit.set_workspace(&mut town, matches!(selected, Some(Action::Editor)));
            }
            keys.clear_just_pressed(KeyCode::KeyG);
            keys.clear_just_pressed(KeyCode::KeyE);
            if !edit.testing {
                town.choosing_map = matches!(selected, Some(Action::Build))
                    && (!town.active || town.choosing_map || !esc);
                if town.editor_only {
                    town.no_autosave = false;
                }
            }
            town.active = true;
            town.revision += 1;
            menu.open = false;
            menu.started = true;
            screen.display = Display::None;
            keys.clear_just_pressed(KeyCode::KeyB);
            keys.clear_just_pressed(KeyCode::Escape);
        }
        None => {}
    }
}
pub fn check(
    mut town: ResMut<town::Town>,
    cameras: Query<
        (&Camera, &GlobalTransform),
        (
            With<Camera3d>,
            Without<viewer::PortraitCamera>,
            Without<crate::town_icons::Studio>,
        ),
    >,
    mut original: Local<Option<town::Map>>,
    mut motion: ResMut<bevy::input::mouse::AccumulatedMouseMotion>,
    scale: Res<UiScale>,
    mut c: Commands,
    mut n: Local<u32>,
    mut hold_clock: Local<f64>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut menu: ResMut<Menu>,
    edit: Res<crate::editor::Edit>,
    mut y: ResMut<Yard>,
    navigation: Query<(&Action, &GlobalTransform)>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut win: Single<&mut Window>,
    mut exit: crate::replay_playback::Finish,
) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    *n += 1;
    if std::env::args().any(|arg| arg == "--escape-review") {
        use crate::settlement_ui::Dock;
        win.bypass_change_detection().focused = true;
        keys.release_all();
        match *n {
            10 => keys.press(KeyCode::KeyG),
            24 => {
                assert!(town.active && !menu.open);
                town.map = town::Map::blank(30);
                let (id, _) = crate::settlement::paint(
                    &mut town.map,
                    crate::settlement::Tool::Stockpile,
                    None,
                    [0, 0],
                    [4, 4],
                );
                town.inspect_zone(id);
                assert!(town.filters_open);
            }
            30 | 40 | 50 | 72 | 80 => keys.press(KeyCode::Escape),
            34 => {
                assert!(
                    !menu.open
                        && town.zone.is_none()
                        && !town.filters_open
                        && town.dock == Dock::Closed
                );
                town.dock = Dock::People;
            }
            44 => assert!(town.dock == Dock::Closed && !menu.open),
            54 | 56 | 60 | 62 | 66 | 68 => {
                let (_, tr) = navigation
                    .iter()
                    .find(|(a, _)| {
                        matches!(
                            (*n, *a),
                            (54 | 56, Action::Section(0))
                                | (60 | 62, Action::Speed(1, 2))
                                | (66 | 68, Action::Reset)
                        )
                    })
                    .unwrap();
                let pos = tr.translation().truncate() / win.scale_factor();
                win.bypass_change_detection().set_cursor_position(Some(pos));
                if matches!(*n, 54 | 60 | 66) {
                    mouse.press(MouseButton::Left);
                } else {
                    mouse.release(MouseButton::Left);
                }
            }
            70 => assert_eq!(edit.bindings, Bindings::default()),
            64 => {
                assert!(edit.bindings.zoom() > 1.);
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk("target/escape-gameplay.png"));
            }
            53 => {
                assert!(menu.open && menu.modal && menu.page == Page::Bindings);
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk("target/escape-settings.png"));
            }
            76 => assert!(!menu.open && town.active && town.map.plan.zones.len() == 1),
            85 => keys.press(KeyCode::KeyM),
            89 => {
                assert!(menu.open && !menu.modal && menu.page == Page::Home);
                eprintln!("ESCAPE REVIEW PASSED");
                exit.complete();
            }
            _ => {}
        }
        return;
    }
    if std::env::args().any(|arg| arg == "--tests-menu-review") {
        win.bypass_change_detection().focused = true;
        let floor = replays::REPLAYS
            .iter()
            .position(|replay| replay.name == "Floor controls")
            .unwrap();
        let target = navigation.iter().find(|(action, _)| match (*n, *action) {
            (25 | 27, Action::Tests) => true,
            (44 | 46, Action::Replay(i)) => *i == floor,
            _ => false,
        });
        if let Some((_, transform)) = target {
            let position = transform.translation().truncate() / win.scale_factor();
            win.bypass_change_detection()
                .set_cursor_position(Some(position));
        }
        match *n {
            25 | 44 => mouse.press(MouseButton::Left),
            27 | 46 => mouse.release(MouseButton::Left),
            33 => win.bypass_change_detection().set_cursor_position(None),
            36 => {
                assert!(menu.page == Page::Tests);
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk("tests-menu.png"));
            }
            54 => assert!(
                menu.runner.running() || menu.test_status.starts_with("Passed"),
                "{}",
                menu.test_status
            ),
            52..=1200 if menu.test_status.starts_with("Passed") => {
                *n = 1201;
            }
            1200 => panic!("Floor controls replay did not pass: {}", menu.test_status),
            1205 => {
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk("tests-result.png"));
            }
            1220 => keys.press(KeyCode::Escape),
            1222 => {
                keys.release(KeyCode::Escape);
                assert!(menu.page == Page::Home);
            }
            1225 => {
                eprintln!("TESTS MENU REPLAY PASSED");
                exit.complete();
            }
            _ => {}
        }
        return;
    }
    if std::env::args().any(|a| a == "--workspace-review") {
        win.bypass_change_detection().focused = true;
        keys.release_all();
        let h = win.height() / scale.0;
        match *n {
            30 | 65 | 110 | 145 => {
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk(format!(
                        "target/hearth-checks/workspace-{}.png",
                        *n
                    )));
            }
            35 => keys.press(KeyCode::KeyE),
            69 => {
                assert!(town.editor_only && !menu.open);
                keys.press(KeyCode::Escape);
            }
            72 => keys.press(KeyCode::KeyM),
            75 => {
                assert!(menu.open);
                keys.press(KeyCode::KeyG);
            }
            90 => {
                assert!(town.game_only && !menu.open);
            }
            91..=97 => {
                let cursor = vec2(50., h - 22.) * scale.0;
                win.bypass_change_detection()
                    .set_cursor_position(Some(cursor));
                if *n == 94 {
                    mouse.press(MouseButton::Left);
                }
                if *n == 96 {
                    mouse.release_all();
                }
            }
            115..=122 => {
                let cursor = vec2(295., h - 205.) * scale.0;
                win.bypass_change_detection()
                    .set_cursor_position(Some(cursor));
                if *n == 118 {
                    mouse.press(MouseButton::Left);
                }
                if *n == 120 {
                    mouse.release_all();
                }
            }
            152 => {
                assert_eq!(town.tool, "Plan:Relocate");
                town.map = town::Map::blank(32);
                town.size = 32;
                town.map.objects.push(town::Object::at("Chair", -4, 0, 1));
                town.map
                    .objects
                    .push(town::Object::at("Villager", -7, 0, 0));
                town.map.colony.speed = 0;
                town.revision += 1;
            }
            161..=168 | 176..=183 => {
                let (camera, frame) = cameras.single().unwrap();
                let aim = if *n < 170 {
                    vec3(-3.5, 0.4, 0.5)
                } else {
                    vec3(4.5, 0., 0.5)
                };
                let point = camera.world_to_viewport(frame, aim).unwrap();
                win.bypass_change_detection()
                    .set_cursor_position(Some(point));
                if matches!(*n, 164 | 179) {
                    mouse.press(MouseButton::Left);
                }
                if matches!(*n, 166 | 181) {
                    mouse.release_all();
                }
            }
            171 => assert_eq!(town.selected, Some(0)),
            185 => {
                assert_eq!(
                    town.map.objects[0].relocate_to,
                    Some([4, 0]),
                    "{}",
                    town.notice
                );
                town.map.colony.speed = 3;
            }
            190 | 245 | 285 | 380 => {
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk(format!(
                        "target/hearth-checks/workspace-{}.png",
                        *n
                    )));
            }
            400 => assert_eq!(town.map.objects[0].pos(), ivec2(4, 0)),
            405..=411 => {
                win.bypass_change_detection()
                    .set_cursor_position(Some(vec2(280., h - 88.) * scale.0));
                if *n == 407 {
                    mouse.press(MouseButton::Left);
                }
                if *n == 409 {
                    mouse.release_all();
                }
            }
            414 => assert_eq!(town.tool, "Wall"),
            417..=424 => {
                let (camera, frame) = cameras.single().unwrap();
                let point = camera
                    .world_to_viewport(frame, vec3(1.5, 0., -2.5))
                    .unwrap();
                win.bypass_change_detection()
                    .set_cursor_position(Some(point));
                if *n == 419 {
                    mouse.press(MouseButton::Left);
                }
                if *n == 422 {
                    mouse.release_all();
                }
            }
            430 => {
                assert!(
                    town.map.objects.iter().any(|o| o.kind == "Wall"),
                    "{}",
                    town.notice
                );
            }
            432..=438 => {
                win.bypass_change_detection()
                    .set_cursor_position(Some(vec2(166., h - 260.) * scale.0));
                if *n == 434 {
                    mouse.press(MouseButton::Left);
                }
                if *n == 436 {
                    mouse.release_all();
                }
            }
            442..=455 => {
                assert_eq!(town.tool, "Select");
                let (camera, frame) = cameras.single().unwrap();
                let point = camera.world_to_viewport(frame, vec3(4.5, 0., 0.5)).unwrap();
                let offset = if *n < 448 {
                    vec2(-70., -55.)
                } else {
                    vec2(70., 55.)
                };
                win.bypass_change_detection()
                    .set_cursor_position(Some(point + offset));
                if *n == 444 {
                    mouse.press(MouseButton::Left);
                }
                if *n == 445 {
                    *hold_clock = town.map.colony.fish_growth_days;
                }
                if *n == 447 {
                    assert!(edit.dragging());
                    assert!(
                        town.map.colony.fish_growth_days > *hold_clock,
                        "ground hold paused the settlement"
                    );
                }
                if *n == 450 {
                    c.spawn(Screenshot::primary_window())
                        .observe(save_to_disk("target/hearth-checks/workspace-450.png"));
                }
                if *n == 453 {
                    mouse.release_all();
                }
            }
            462 => {
                assert!(edit.multi.contains(&0));
                assert_eq!(town.map.objects[0].pos(), ivec2(4, 0));
                assert!(!edit.dragging());
                let (camera, frame) = cameras.single().unwrap();
                let point = camera.world_to_viewport(frame, vec3(4.5, 0., 0.5)).unwrap();
                win.bypass_change_detection()
                    .set_cursor_position(Some(point - vec2(70., 55.)));
                mouse.press(MouseButton::Left);
            }
            467 => {
                assert!(edit.dragging());
                *hold_clock = town.map.colony.fish_growth_days;
                keys.press(KeyCode::Escape);
            }
            469 => {
                assert!(!edit.dragging() && !menu.open);
                assert!(
                    town.map.colony.fish_growth_days > *hold_clock,
                    "cancelling selection reset the clock"
                );
                mouse.release_all();
                exit.complete();
            }
            _ => (),
        }
        return;
    }
    if std::env::args().any(|a| a == "--home-only") {
        match *n {
            35 => keys.press(KeyCode::KeyS),
            37 => keys.release_all(),
            39 => keys.press(KeyCode::KeyL),
            41 => keys.release_all(),
            45 => {
                assert!(menu.open && !menu.library && menu.page == Page::Home && !town.active);
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk("home.png"));
            }
            55 => {
                exit.complete();
            }
            _ => (),
        }
        return;
    }
    if std::env::args().any(|a| a == "--test-sheet") {
        win.bypass_change_detection().focused = true;
        let w = win.width() / scale.0;
        let y = (win.height() / scale.0 * 0.58).clamp(370., 720.) - 32.;
        let point = match *n {
            35..=41 => vec2(w - 26. - (w * 0.5 - 76.) / 8., y),
            49..=54 => vec2(w - 36., 26.),
            _ => Vec2::ZERO,
        };
        win.bypass_change_detection()
            .set_cursor_position(Some(point * scale.0));
        match *n {
            38 | 51 => mouse.press(MouseButton::Left),
            40 | 53 => mouse.release_all(),
            46 | 58 | 69 | 80 => {
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk(format!("sheet-{}.png", *n)));
            }
            61 => keys.press(KeyCode::ArrowRight),
            63 => keys.release_all(),
            72 => keys.press(KeyCode::Escape),
            74 => keys.release_all(),
            88 => {
                assert!(menu.library);
                exit.complete();
            }
            _ => (),
        }
        return;
    }
    if std::env::args().any(|a| a == "--test-json") {
        win.bypass_change_detection().focused = true;
        let small = win.width() < 1000.;
        let point = match *n {
            35..=40 => {
                if small {
                    vec2(639., 288.)
                } else {
                    vec2(1034., 408.)
                }
            }
            46..=50 => {
                if small {
                    vec2(700., 83.)
                } else {
                    vec2(1160., 100.)
                }
            }
            54..=59 => {
                if small {
                    vec2(145., 515.)
                } else {
                    vec2(171., 752.)
                }
            }
            _ => Vec2::ZERO,
        };
        win.bypass_change_detection()
            .set_cursor_position(Some(point));
        match *n {
            37 | 48 | 56 | 59 => mouse.press(MouseButton::Left),
            39 | 50 | 57 | 60 => mouse.release_all(),
            44 | 53 | 58 | 72 => {
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk(format!(
                        "json-{}-{}.png",
                        if small { "small" } else { "large" },
                        *n
                    )));
            }
            65 => keys.press(KeyCode::End),
            67 => keys.release_all(),
            83 => {
                exit.complete();
            }
            _ => (),
        }
        return;
    }
    if std::env::args().any(|a| a == "--test-state") {
        // Stay on the requested animation for the entire capture cycle.
        let hold = std::env::args().any(|a| a == "--hold-state");
        win.bypass_change_detection().focused = true;
        let point = if win.width() < 1000. {
            vec2(490., 350.)
        } else {
            vec2(720., 478.)
        };
        win.bypass_change_detection()
            .set_cursor_position(Some(point));
        match *n {
            43 | 59 | 74 => {
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk(format!("state-{}.png", *n)));
            }
            48 if !hold => mouse.press(MouseButton::Left),
            50 if !hold => mouse.release_all(),
            90 if !hold => {
                exit.complete();
            }
            90 | 110 | 130 if hold => {
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk(format!("state-{}.png", *n)));
            }
            145 if hold => {
                exit.complete();
            }
            _ => (),
        }
        return;
    }
    if std::env::args().any(|a| a == "--library") {
        win.bypass_change_detection().focused = true;
        let small = win.width() < 1000.;
        let point = match *n {
            46..=54 => {
                if small {
                    vec2(639., 288.)
                } else {
                    vec2(1034., 408.)
                }
            }
            55..=60 => {
                if small {
                    vec2(770., 83.)
                } else {
                    vec2(1240., 98.)
                }
            }
            61..=65 => {
                if small {
                    vec2(626., 28.)
                } else {
                    vec2(1060., 35.)
                }
            }
            66..=68 => {
                if small {
                    vec2(464., 146.)
                } else {
                    vec2(872., 180.)
                }
            }
            76..=81 => vec2(244., 134.),
            _ => vec2(0., 0.),
        };
        win.bypass_change_detection()
            .set_cursor_position(Some(point));
        match *n {
            45 => {
                assert!(menu.library);
                c.spawn(Screenshot::primary_window()).observe(save_to_disk(
                    if win.width() < 1000. {
                        "library-small.png"
                    } else {
                        "library.png"
                    },
                ));
            }
            47 => mouse.press(MouseButton::Left),
            49 => mouse.release_all(),
            53 => {
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk(if small {
                        "fields-small.png"
                    } else {
                        "fields.png"
                    }));
            }
            56 | 63 | 66 | 78 => mouse.press(MouseButton::Left),
            58 | 65 | 80 => mouse.release_all(),
            60 => {
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk(if small {
                        "grid-small.png"
                    } else {
                        "grid.png"
                    }));
            }
            67 => {
                mouse.release_all();
                c.spawn(Screenshot::primary_window())
                    .observe(save_to_disk(if small {
                        "filters-small.png"
                    } else {
                        "filters.png"
                    }));
            }
            68 => keys.press(KeyCode::Escape),
            69 => keys.release_all(),
            70 => keys.press(KeyCode::Escape),
            71 => keys.release_all(),
            72 => {
                assert!(menu.open && !menu.library);
                c.spawn(Screenshot::primary_window()).observe(save_to_disk(
                    if win.width() < 1000. {
                        "menu-small.png"
                    } else {
                        "menu-full.png"
                    },
                ));
            }
            73 => {
                keys.press(KeyCode::KeyL);
                keys.press(KeyCode::KeyS);
            }
            75 => keys.release_all(),
            82 => {
                assert!(menu.open && !menu.library);
                exit.complete();
            }
            _ => (),
        }
        return;
    }
    win.bypass_change_detection().focused = true;
    let mut point = match *n {
        50..=56 => Vec2::new(1035., 395.),
        113..=119 => vec2(1035., 530.),
        123..=129 => vec2(1035., 425.),
        62..=65 => Vec2::new(286., 445.),
        66..=67 => Vec2::new(440., 445.),
        68..=75 => Vec2::new(1030., 440.),
        87..=90 => Vec2::new(484., 195.),
        91..=92 => Vec2::new(365., 325.),
        93..=96 => Vec2::new(305., 480.),
        97..=100 => Vec2::new(310., 190.),
        101..=104 => Vec2::new(693., 196.),
        _ => Vec2::new(520., 340.),
    };
    let compact = win.width() < 1000.;
    if compact {
        if *n < 60 {
            point = vec2(600., 282.);
        } else if (113..=119).contains(&*n) {
            point = vec2(600., 377.);
        } else if *n >= 123 {
            point = vec2(600., 270. + (point.y - 390.) * 540. / 680.);
        } else if *n >= 87 {
            // The inventory centers horizontally and clamps its top edge on short windows.
            let top = ((win.height() - 680. * scale.0) * 0.5).max(0.);
            point = vec2(win.width() / 2., top) + (point - vec2(640., 50.)) * scale.0;
        } else {
            point *= vec2(800. / 1280., 540. / 780.);
        }
    }
    if let Some((_, transform)) = navigation.iter().find(|(action, _)| {
        matches!(
            (*n, *action),
            (113..=119, Action::Keys) | (123..=129, Action::Bind(1))
        )
    }) {
        point = transform.translation().truncate() / win.scale_factor();
    }
    win.bypass_change_detection()
        .set_cursor_position(Some(point));
    match *n {
        38 => {
            assert!(menu.open);
            assert!(
                navigation
                    .iter()
                    .any(|(action, _)| matches!(action, Action::Quit))
            );
            assert!(
                !navigation
                    .iter()
                    .any(|(action, _)| matches!(action, Action::Tests | Action::Replay(_)))
            );
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk(if compact {
                    "main-menu-small.png"
                } else {
                    "main-menu.png"
                }));
        }
        // The legacy yard fixture no longer has a player-facing menu entry.
        55 => {
            menu.open = false;
            town.active = false;
            if y.waves.number > 0 {
                y.change_mode(false);
            }
        }
        64 | 89 | 98 | 102 => mouse.press(MouseButton::Left),
        94 | 99 | 103 => mouse.release_all(),
        97 => keys.press(KeyCode::ShiftLeft),
        60 => {
            assert!(!menu.open && y.waves.number == 0);
            keys.release_all();
            keys.press(KeyCode::KeyF);
        }
        68 => mouse.release_all(),
        73 => {
            assert!(y.fort.active);
            keys.release_all();
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk(if compact {
                    "build-yard-small.png"
                } else {
                    "build-yard.png"
                }));
        }
        75 => keys.press(KeyCode::KeyF),
        80 => {
            keys.release_all();
            y.f[0].p = vec3(-5., 0., -5.5); // Within reach of the crate at z = -6.7.
            keys.press(KeyCode::Tab);
        }
        86 => {
            keys.release_all();
            assert_eq!(y.crates.selected, Some(0));
        }
        92 => {
            assert_eq!(y.drag, Some(0));
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk(if compact {
                    "crate-drag-small.png"
                } else {
                    "crate-drag.png"
                }));
        }
        96 => {
            assert_eq!(y.crates.bins[0].len(), 2);
            assert_eq!(y.f[0].bag[0], None);
        }
        100 => {
            assert_eq!(y.crates.bins[0].len(), 1);
            assert!(y.f[0].bag.contains(&Some(0)));
        }
        105 => {
            assert_eq!(y.crates.bins[0].len(), 2);
            assert_eq!(y.f[0].bandages, 0);
            keys.release_all();
            keys.press(KeyCode::Tab);
        }
        110 => {
            keys.release_all();
            keys.press(KeyCode::Escape);
        }
        111 => keys.press(KeyCode::KeyM),
        115 => {
            assert!(menu.open);
            keys.release_all();
            mouse.press(MouseButton::Left);
        }
        117 | 127 => mouse.release_all(),
        121 => {
            assert!(menu.page == Page::Bindings);
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("keybinds.png"));
        }
        125 => mouse.press(MouseButton::Left),
        130 => {
            assert_eq!(menu.capture, Some(1));
            keys.press(KeyCode::Space);
        }
        132 => {
            assert_eq!(menu.capture, Some(1));
            keys.release_all();
            keys.press(KeyCode::KeyV);
        }
        134 => {
            assert_eq!(edit.bindings.crouch, KeyCode::KeyV);
            keys.release_all();
            keys.press(KeyCode::Escape);
        }
        137 => {
            assert!(menu.open && menu.page == Page::Home);
            keys.release_all();
            keys.press(KeyCode::KeyZ);
        }
        145 => {
            assert!(!menu.open && town.active && edit.player.is_some());
            assert_eq!(y.crates.bins[0].len(), 2);
            exit.complete();
        }
        _ => (),
    }
}
