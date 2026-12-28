use bevy::prelude::*;
use bevy::ui::FocusPolicy::{Block, Pass};

#[derive(Component)]
pub struct Section(pub u8);
#[derive(Component)]
pub enum MenuLabel {
    Binding(usize),
    Heading,
    Return,
    TestStatus,
}
#[derive(Component, Clone, Copy)]
pub enum Action {
    Watch,
    Autopilot(bool),
    Build,
    Editor,
    Quit,
    Keys,
    Bind(usize),
    Speed(usize, u8),
    Section(u8),
    Setting(usize, bool),
    Close,
    Reset,
    Back,
    MainMenu,
    Tests,
    Replay(usize),
}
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

const INK: Color = Color::srgb_u8(246, 232, 203);
const GOLD: Color = Color::srgb_u8(236, 183, 91);
const MUTED: Color = Color::srgb_u8(212, 195, 163);
const RULE: Color = Color::srgb_u8(119, 113, 89);
const DARK: Color = Color::srgb_u8(25, 33, 28);
const ROW: Color = Color::srgb_u8(35, 43, 35);
const SELECTED: Color = Color::srgb_u8(120, 92, 38);
const X: f32 = 263.;
const WIDTH: f32 = 675.;

fn rect(x: f32, y: f32, width: f32, height: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x),
        top: Val::Px(y),
        width: Val::Px(width),
        height: Val::Px(height),
        ..default()
    }
}

fn heading(
    p: &mut ChildSpawnerCommands,
    name: &str,
    x: f32,
    y: f32,
    width: f32,
    size: f32,
    color: Color,
) {
    p.spawn((rect(x, y, width, size + 6.), label(name, size, color), Pass));
}

fn block(p: &mut ChildSpawnerCommands, node: Node, fill: Color, radius: f32) {
    p.spawn((
        node,
        BackgroundColor(fill),
        BorderRadius::all(Val::Px(radius)),
        Pass,
    ));
}

fn button(
    p: &mut ChildSpawnerCommands,
    action: Action,
    node: Node,
    fill: Color,
    edge: Color,
    children: impl FnOnce(&mut ChildSpawnerCommands),
) {
    p.spawn((
        action,
        Interaction::None,
        Block,
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(8.),
            border: UiRect::all(Val::Px(1.3)),
            ..node
        },
        BackgroundColor(fill),
        BorderColor(edge),
        BorderRadius::all(Val::Px(8.)),
    ))
    .with_children(children);
}

fn choice(p: &mut ChildSpawnerCommands, action: Action, node: Node, title: &str, active: bool) {
    button(
        p,
        action,
        node,
        if active { SELECTED } else { DARK },
        if active { GOLD } else { RULE },
        |b| {
            b.spawn((label(title, 20., INK), Pass));
        },
    );
}

// Each scanline describes an original flat silhouette. Merge adjacent filled
// pixels into one UI rect so the mark scales without a font or a texture asset.
fn icon(p: &mut ChildSpawnerCommands, rows: &[&str], at: Vec2, scale: f32) {
    for (y, row) in rows.iter().enumerate() {
        let mut cursor = 0;
        let cells = row.as_bytes();
        while cursor < cells.len() {
            if cells[cursor] != b'#' {
                cursor += 1;
                continue;
            }
            let start = cursor;
            while cursor < cells.len() && cells[cursor] == b'#' {
                cursor += 1;
            }
            block(
                p,
                rect(
                    at.x + start as f32 * scale,
                    at.y + y as f32 * scale,
                    (cursor - start) as f32 * scale,
                    scale,
                ),
                GOLD,
                0.,
            );
        }
    }
}

const GEAR: &[&str] = &[
    "......###......",
    "..##..###..##..",
    "..#######.###..",
    "...#########...",
    "..###########..",
    "..####...####..",
    "#####.....#####",
    "#####.....#####",
    "#####.....#####",
    "..####...####..",
    "..###########..",
    "...#########...",
    "..###.#######..",
    "..##..###..##..",
    "......###......",
];

const CLOSE: &[&str] = &[
    "##.......##",
    "###.....###",
    ".###...###.",
    "..###.###..",
    "...#####...",
    "....###....",
    "...#####...",
    "..###.###..",
    ".###...###.",
    "###.....###",
    "##.......##",
];

const HOME: &[&str] = &[
    ".......#.......",
    "......###......",
    ".....#####.....",
    "....#######....",
    "...#########...",
    "..###########..",
    ".#############.",
    "###############",
    "..###########..",
    "..####...####..",
    "..####...####..",
    "..####...####..",
    "..####...####..",
];
const KEYS: &[&str] = &[
    ".#############.",
    "###############",
    "###############",
    "##.#.#.#.#.#.##",
    "###############",
    "##.#.#.#.#.#.##",
    "###############",
    "####.......####",
    "###############",
    ".#############.",
];
const SCREEN: &[&str] = &[
    ".#############.",
    "###############",
    "##...........##",
    "##...........##",
    "##...........##",
    "##...........##",
    "##...........##",
    "###############",
    "###############",
    "......###......",
    "....#######....",
];
const SPEAKER: &[&str] = &[
    "......#...#....",
    ".....##....#...",
    "....###..#..#..",
    "...####...#..#.",
    "#######.#..#..#",
    "#######..#.#..#",
    "#######..#.#..#",
    "#######.#..#..#",
    "...####...#..#.",
    "....###..#..#..",
    ".....##....#...",
    "......#...#....",
];
const LAYERS: &[&str] = &[
    "......###......",
    "....###.###....",
    "..###.....###..",
    "###.........###",
    "###.........###",
    "..###.....###..",
    "##..###.###..##",
    "###...###...###",
    "..###.....###..",
    "....###.###....",
    "......###......",
];

fn navigation(p: &mut ChildSpawnerCommands) {
    for (index, (title, image, y)) in [
        ("Gameplay", HOME, 108.),
        ("Controls", KEYS, 183.),
        ("Graphics", SCREEN, 253.),
        ("Audio", SPEAKER, 318.),
        ("Interface", LAYERS, 383.),
    ]
    .into_iter()
    .enumerate()
    {
        let selected = index == 1;
        button(
            p,
            Action::Section(if selected { 6 } else { index as u8 }),
            rect(10., y, 202., 56.),
            if selected { SELECTED } else { Color::NONE },
            if selected { GOLD } else { Color::NONE },
            |b| {
                icon(
                    b,
                    image,
                    vec2(17., (54. - image.len() as f32 * 2.) * 0.5),
                    2.,
                );
                heading(b, title, 68., 13., 128., 22., INK);
            },
        );
    }
}

fn section(
    p: &mut ChildSpawnerCommands,
    index: u8,
    title: &str,
    children: impl FnOnce(&mut ChildSpawnerCommands),
) {
    p.spawn((
        Section(index),
        Node {
            display: if index == 1 {
                Display::Flex
            } else {
                Display::None
            },
            ..rect(0., 0., 960., 620.)
        },
        Pass,
    ))
    .with_children(|body| {
        heading(body, title, X - 3., 89., WIDTH, 33., INK);
        block(body, rect(X - 2., 136., 55., 3.), GOLD, 0.);
        children(body);
    });
}

fn subheading(p: &mut ChildSpawnerCommands, y: f32, name: &str, line_offset: f32) {
    heading(p, name, X, y, line_offset, 20., GOLD);
    block(
        p,
        rect(X + line_offset, y + 15., WIDTH - line_offset - 4., 1.3),
        GOLD,
        0.,
    );
}

fn control_row(p: &mut ChildSpawnerCommands, y: f32, title: &str) {
    block(p, rect(X, y, WIDTH, 34.), ROW, 5.);
    heading(p, title, X + 21., y + 4., 310., 18., INK);
}

fn caps(p: &mut ChildSpawnerCommands, y: f32, keys: &[(&str, f32)]) {
    let mut left = 619.;
    for &(name, width) in keys {
        p.spawn((
            Node {
                border: UiRect::all(Val::Px(1.5)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..rect(left, y + 3., width, 28.)
            },
            BorderColor(GOLD),
            BorderRadius::all(Val::Px(6.)),
            BackgroundColor(DARK),
            Pass,
        ))
        .with_child((label(name, 17., INK), Pass));
        left += width + 7.;
    }
}

fn binding(p: &mut ChildSpawnerCommands, y: f32, title: &str, index: usize, key: &str, width: f32) {
    control_row(p, y, title);
    button(
        p,
        Action::Bind(index),
        rect(619., y + 3., width, 28.),
        DARK,
        GOLD,
        |b| {
            b.spawn((MenuLabel::Binding(index), label(key, 17., INK), Pass));
        },
    );
}

fn controls(p: &mut ChildSpawnerCommands, direct: bool) {
    for (enable, title) in [(true, "Start autopilot"), (false, "Stop autopilot")] {
        choice(
            p,
            Action::Autopilot(enable),
            rect(X + 438., 150., 237., 42.),
            title,
            false,
        );
    }
    choice(
        p,
        Action::Section(5),
        rect(X, 150., 200., 42.),
        "Town",
        !direct,
    );
    choice(
        p,
        Action::Section(1),
        rect(X + 205., 150., 228., 42.),
        "Direct control",
        direct,
    );

    if direct {
        subheading(p, 205., "Movement", 132.);
        for (y, title, keys) in [
            (
                239.,
                "Move",
                &[("W", 40.), ("A", 40.), ("S", 40.), ("D", 40.)][..],
            ),
            (277., "Run", &[("Shift", 79.)][..]),
            (315., "Leave control", &[("K", 51.)][..]),
            (392., "Interact", &[("E", 51.)][..]),
            (430., "Inventory", &[("Tab", 73.)][..]),
            (468., "Look", &[("Ctrl", 79.)][..]),
        ] {
            control_row(p, y, title);
            caps(p, y, keys);
        }
        subheading(p, 358., "Interaction", 135.);
        binding(p, 506., "Jump", 0, "Space", 103.);
        binding(p, 544., "Crouch / sneak", 1, "C", 51.);
        p.spawn((
            MenuLabel::Binding(2),
            rect(X, 587., WIDTH, 25.),
            label("Select a key to rebind it.", 17., MUTED),
            Pass,
        ));
    } else {
        subheading(p, 205., "Camera", 100.);
        for (y, title, keys) in [
            (
                239.,
                "Pan map",
                &[("W", 40.), ("A", 40.), ("S", 40.), ("D", 40.)][..],
            ),
            (277., "Pan faster", &[("Shift", 79.)][..]),
            (315., "Zoom", &[("Mouse wheel", 145.)][..]),
            (353., "Orbit", &[("Middle drag", 145.)][..]),
            (391., "Pan map", &[("Right drag", 134.)][..]),
            (469., "Select", &[("Left click", 119.)][..]),
            (507., "Open job actions", &[("Right click", 125.)][..]),
            (545., "Cancel tool", &[("Esc", 57.)][..]),
        ] {
            control_row(p, y, title);
            caps(p, y, keys);
        }
        subheading(p, 433., "Interaction", 135.);
    }
}

fn speed(p: &mut ChildSpawnerCommands) {
    subheading(p, 164., "Camera speed", 163.);
    for (index, title) in ["Map movement", "Wheel zoom", "Orbit"]
        .into_iter()
        .enumerate()
    {
        let y = 206. + index as f32 * 54.;
        block(p, rect(X, y, WIDTH, 46.), ROW, 5.);
        heading(p, title, X + 21., y + 9., 285., 18., INK);
        for (value, name) in ["Slow", "Normal", "Fast"].into_iter().enumerate() {
            choice(
                p,
                Action::Speed(index, value as u8),
                rect(541. + 126. * value as f32, y + 5., 116., 36.),
                name,
                value == 1,
            );
        }
    }
}

fn setting(p: &mut ChildSpawnerCommands, index: usize, group: &str, title: &str) {
    subheading(p, 164., group, 167.);
    block(p, rect(X, 206., WIDTH, 46.), ROW, 5.);
    heading(p, title, X + 21., 215., 290., 18., INK);
    for (i, (value, name)) in [(false, "Off"), (true, "On")].into_iter().enumerate() {
        choice(
            p,
            Action::Setting(index, value),
            rect(619. + 126. * i as f32, 211., 116., 36.),
            name,
            value,
        );
    }
}

pub fn setup(p: &mut ChildSpawnerCommands) {
    icon(p, GEAR, vec2(33., 20.), 2.65);
    p.spawn((
        MenuLabel::Heading,
        rect(100., 8., 330., 55.),
        label("Settings", 42., INK),
        Pass,
    ));
    block(p, rect(101., 66., 55., 3.), GOLD, 0.);
    block(p, rect(0., 81., 970., 1.), RULE, 0.);
    block(p, rect(222., 92., 1., 530.), RULE, 0.);
    block(p, rect(0., 633., 970., 1.), RULE, 0.);

    button(
        p,
        Action::Close,
        rect(904., 15., 44., 46.),
        Color::NONE,
        Color::NONE,
        |b| {
            icon(b, CLOSE, vec2(10., 11.), 2.);
        },
    );
    navigation(p);
    section(p, 0, "Gameplay", |body| speed(body));
    section(p, 1, "Controls", |body| controls(body, true));
    section(p, 5, "Controls", |body| controls(body, false));
    section(p, 2, "Graphics", |body| {
        setting(body, 0, "Display", "Vertical sync")
    });
    section(p, 3, "Audio", |body| {
        setting(body, 1, "Game sounds", "Fishing sounds")
    });
    section(p, 4, "Interface", |body| {
        setting(body, 2, "Settlement", "Always show villager names")
    });

    button(
        p,
        Action::Reset,
        rect(30., 646., 252., 50.),
        DARK,
        GOLD,
        |b| {
            b.spawn((label("Restore defaults", 21., INK), Pass));
        },
    );
    button(
        p,
        Action::MainMenu,
        rect(510., 646., 197., 50.),
        DARK,
        GOLD,
        |b| {
            b.spawn((label("Main menu", 21., INK), Pass));
        },
    );
    button(
        p,
        Action::Back,
        rect(724., 646., 231., 50.),
        GOLD,
        GOLD,
        |b| {
            b.spawn((MenuLabel::Return, label("Resume", 21., DARK), Pass));
            b.spawn((label("[Esc]", 20., DARK), Pass));
        },
    );
}
