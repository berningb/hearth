use super::*;
use crate::settlement::{animals, discoveries};
const GREEN: Color = Color::srgb_u8(147, 198, 120);
const ROW: Color = Color::srgb_u8(38, 49, 42);
const BRASS: Color = Color::srgb_u8(101, 77, 41);
const LIMIT: usize = 6;
const WORK_COLUMNS: [&str; 11] = [
    "Logging",
    "Farming",
    "Hunting",
    "Hauling",
    "Cooking",
    "Crafting",
    "Fishing",
    "Mining",
    "Building",
    "Doctor",
    "Warden",
];
const WORK_LEFT: f32 = 321.;
const WORK_STEP: f32 = 53.;
const WORK_WIDTH: f32 = 51.;

#[derive(Component)]
struct Sheet(Handle<Image>);
#[derive(Component, Clone, Copy, PartialEq)]
enum Act {
    Close,
    Page(isize),
    Pawn(usize),
    Rank(usize, usize),
    Hour(usize, usize),
    Animal(usize, Option<animals::Order>),
    Creature(usize, bool),
    Locate(AnimalRow),
    Assign(usize),
    NewPasture,
    Zone(u32),
    Wild(bool),
    NewStorage,
}
#[derive(Resource, Default)]
struct Page {
    dock: Dock,
    offset: usize,
    wild: bool,
    zone_hint: Option<&'static str>,
}
#[derive(PartialEq)]
enum Piece {
    Locate(f32, AnimalRow),
    Text(f32, f32, f32, String, Color, f32),
    Block(f32, f32, f32, f32, Color),
    Key(f32, f32, f32, String, Act, Color),
    Portrait(f32, f32, usize),
}
#[derive(Default, PartialEq)]
struct View {
    height: f32,
    parts: Vec<Piece>,
}
impl View {
    fn text(&mut self, x: f32, y: f32, w: f32, s: impl Into<String>, color: Color) {
        self.parts.push(Piece::Text(x, y, w, s.into(), color, 14.));
    }
    fn key(&mut self, x: f32, y: f32, w: f32, s: impl Into<String>, a: Act, c: Color) {
        self.parts.push(Piece::Key(x, y, w, s.into(), a, c));
    }
    fn block(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        self.parts.push(Piece::Block(x, y, w, h, c));
    }
    fn row(&mut self, i: usize) -> f32 {
        let y = 102. + i as f32 * 48.;
        self.block(18., y, 882., 45., if i % 2 == 0 { ROW } else { TILE });
        y + 8.
    }
    fn headers(&mut self, columns: &[(f32, &str)]) {
        for &(x, s) in columns {
            self.text(x, 74., 195., s, GOLD);
        }
    }
    fn title(&mut self, s: &str, sub: &str) {
        self.parts
            .push(Piece::Text(24., 16., 275., s.into(), INK, 23.));
        self.text(270., 23., 540., sub, MUTED);
        self.key(837., 16., 62., "Close", Act::Close, TILE);
        self.block(18., 57., 882., 1., RULE);
    }
    fn footer(&mut self, count: usize, page: &Page, note: &str) {
        let y = self.height - 45.;
        self.text(23., y + 6., 660., note, MUTED);
        if count > LIMIT {
            if page.offset > 0 {
                self.key(666., y, 78., "Previous", Act::Page(-1), ROW);
            }
            self.text(
                755.,
                y + 6.,
                65.,
                format!("{} / {}", page.offset / LIMIT + 1, count.div_ceil(LIMIT)),
                GOLD,
            );
            if page.offset + LIMIT < count {
                self.key(826., y, 73., "Next", Act::Page(1), ROW);
            }
        }
    }
}
pub(super) fn active(d: Dock) -> bool {
    matches!(d, Dock::Work | Dock::People | Dock::Storage | Dock::Animals)
}
pub(super) fn setup(root: &mut ChildSpawnerCommands, atlas: Handle<Image>) {
    root.spawn((
        Sheet(atlas),
        panel(Node {
            display: Display::None,
            left: Val::Percent(50.),
            top: Val::Percent(50.),
            margin: UiRect::left(Val::Px(-460.)),
            ..rect(0., 0., 920., 410.)
        }),
    ));
}
pub(super) fn install(app: &mut App) {
    app.init_resource::<Page>().add_systems(
        Update,
        (input, render)
            .chain()
            .after(super::click)
            .before(crate::town_pack::prepare),
    );
}
#[derive(Clone, Copy, PartialEq)]
enum AnimalRow {
    Herd(usize),
    Creature(usize),
}
impl AnimalRow {
    fn position(self, t: &Town) -> Option<Vec3> {
        let m = &t.map;
        match self {
            Self::Herd(i) => {
                let a = m.colony.fauna.animals.get(i)?;
                let height = match a.kind {
                    crate::town_fauna::Kind::Horse => 1.05,
                    crate::town_fauna::Kind::Deer => 0.8,
                    _ => 0.3,
                };
                Some(a.position + Vec3::Y * height * crate::town_fauna::life::scale(a))
            }
            Self::Creature(i) => {
                let o = m
                    .objects
                    .get(i)
                    .filter(|o| crate::town_fauna::creature(o))?;
                let feet = o
                    .hop
                    .as_ref()
                    .map_or_else(|| o.center().with_y(m.base(o)), |h| h.position);
                Some(feet + Vec3::Y * 0.2)
            }
        }
    }
}

fn input(
    mut t: ResMut<Town>,
    mut edit: ResMut<Edit>,
    mut page: ResMut<Page>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut buttons: Query<(&Act, &Interaction, &mut BorderColor)>,
) {
    if !t.active {
        return;
    }
    if !t.map.plan.research.is_empty() {
        edit.dirty |= discoveries::advance(&mut t.map);
    }
    if !active(t.dock) {
        page.dock = t.dock;
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        t.dock = Dock::Closed;
        return;
    }
    if page.dock != t.dock {
        page.dock = t.dock;
        page.offset = 0;
        page.wild = true;
        page.zone_hint = None;
        return;
    }
    for (&a, interaction, mut border) in &mut buttons {
        border.0 = if matches!(a, Act::Locate(_)) && *interaction == Interaction::None {
            Color::NONE
        } else if *interaction == Interaction::None {
            RULE
        } else {
            GOLD
        };
        if *interaction != Interaction::Pressed || !mouse.just_pressed(MouseButton::Left) {
            continue;
        }
        if edit.watch
            && !matches!(
                a,
                Act::Close | Act::Page(_) | Act::Pawn(_) | Act::Locate(_) | Act::Wild(_)
            )
        {
            continue;
        }
        match a {
            Act::Close => t.dock = Dock::Closed,
            Act::Locate(row) => {
                if t.dock == Dock::Animals
                    && let Some(pos) = row.position(&t)
                {
                    use crate::editor::targets::Target;
                    edit.center_surface(&mut t, pos);
                    edit.inspect_target(
                        &mut t,
                        match row {
                            AnimalRow::Herd(i) => Target::Animal(i),
                            AnimalRow::Creature(i) => Target::Object(i),
                        },
                    );
                }
            }
            Act::Page(d) => page.offset = page.offset.saturating_add_signed(d * LIMIT as isize),
            Act::Pawn(i) => edit.inspect_target(&mut t, crate::editor::targets::Target::Object(i)),
            Act::Hour(i, h) | Act::Rank(i, h) => {
                if let Some(p) = t.map.objects.get_mut(i).and_then(|o| o.person.as_mut()) {
                    if matches!(a, Act::Rank(..)) {
                        match h {
                            4 => p.cook_priority = (p.cook_priority.min(3) + 1) % 4,
                            5 => p.craft_priority = (p.craft_priority.min(3) + 1) % 4,
                            6 => p.fish_priority = (p.fish_priority.min(3) + 1) % 4,
                            7 => p.mine_priority = (p.mine_priority.min(3) + 1) % 4,
                            8 => p.build_priority = (p.build_priority.min(3) + 1) % 4,
                            9 => p.care.doctor = (p.care.doctor.min(3) + 1) % 4,
                            10 => p.set_warden_priority((p.warden_priority() + 1) % 4),
                            _ => p.cycle_priority(h),
                        }
                    } else {
                        p.cycle_hour(h)
                    }
                    edit.dirty = true;
                }
            }
            Act::Assign(i) => {
                page.zone_hint = if crate::town_fauna::pasture::cycle_zone(&mut t.map, i) {
                    edit.dirty = true;
                    None
                } else if t.map.plan.zones.iter().any(|z| z.pasture) {
                    Some("Poultry need an enclosed pasture. Add fences and a gate.")
                } else {
                    Some("Create a pasture first. Click New pasture and paint on dry ground.")
                };
            }
            Act::NewPasture => {
                t.inspect_zone(None);
                t.tool = "Plan:Pasture".into();
            }
            Act::Wild(w) => {
                page.zone_hint = None;
                page.wild = w;
                page.offset = 0;
            }
            Act::NewStorage => {
                t.dock = Dock::Zones;
                t.tool = "Plan:Stockpile".into();
            }
            Act::Zone(id) => t.inspect_zone(Some(id)),
            Act::Creature(i, hunt) => {
                let m = &mut t.map;
                if let Some(o) = m
                    .objects
                    .get_mut(i)
                    .filter(|o| crate::town_fauna::creature(o))
                {
                    o.animal_order = hunt.then(|| {
                        m.colony.fauna.next_order += 1;
                        animals::Mark {
                            id: m.colony.fauna.next_order,
                            order: animals::Order::Hunt,
                        }
                    });
                    edit.dirty = true;
                }
            }
            Act::Animal(i, order) => {
                let fauna = &mut t.map.colony.fauna;
                if let Some(animal) = fauna.animals.get_mut(i) {
                    if order.is_some() && (animal.hitched || animal.tether.is_some()) {
                        return;
                    }
                    animal.order = order.map(|order| {
                        fauna.next_order += 1;
                        animals::Mark {
                            id: fauna.next_order,
                            order,
                        }
                    });
                    edit.dirty = true;
                }
            }
        }
        break;
    }
}
fn view(t: &Town, page: &mut Page) -> View {
    let m = &t.map;
    let people: Vec<_> = m
        .objects
        .iter()
        .enumerate()
        .filter_map(|(i, o)| {
            if o.dead() || !o.resident() {
                return None;
            }
            Some((i, o, o.person.as_deref()?))
        })
        .collect();
    let animals: Vec<_> = m
        .colony
        .fauna
        .animals
        .iter()
        .enumerate()
        .filter(|(_, a)| page.wild != (a.kind.domestic() || a.tamed))
        .collect();
    let creatures: Vec<_> = m
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| page.wild && t.dock == Dock::Animals && crate::town_fauna::creature(o))
        .collect();
    let stores: Vec<_> = m.plan.zones.iter().filter(|z| z.stockpile()).collect();
    let count = match t.dock {
        Dock::Work | Dock::People => people.len(),
        Dock::Animals => animals.len() + creatures.len(),
        Dock::Storage => stores.len(),
        _ => 5,
    };
    if page.offset >= count {
        page.offset = count.saturating_sub(1) / LIMIT * LIMIT;
    }
    let mut v = View {
        height: 162. + 48. * count.clamp(1, LIMIT) as f32,
        ..default()
    };
    match t.dock {
        Dock::Work | Dock::People => {
            let work = t.dock == Dock::Work;
            if work {
                v.title(
                    "Work priorities",
                    "Click to cycle priority.   1 highest     2 normal     3 low     Off",
                );
                v.headers(&[(74., "Villager"), (182., "Current activity")]);
                for (column, name) in WORK_COLUMNS.into_iter().enumerate() {
                    v.text(
                        WORK_LEFT + column as f32 * WORK_STEP,
                        74.,
                        WORK_STEP,
                        name,
                        GOLD,
                    );
                }
            } else {
                v.title(
                    "People",
                    "Select a name to inspect. Click an hour to change the routine.",
                );
                v.headers(&[(74., "Villager"), (212., "Health")]);
                for h in (0..24).step_by(2) {
                    v.text(297. + h as f32 * 24.8, 74., 48., format!("{h:02}"), GOLD);
                }
            }
            for (j, &(i, o, p)) in people.iter().skip(page.offset).take(LIMIT).enumerate() {
                let y = v.row(j);
                v.parts.push(Piece::Portrait(25., y - 5., j + page.offset));
                v.key(71., y, if work { 102. } else { 128. }, &p.name, Act::Pawn(i), TILE);
                if work {
                    v.text(182., y + 6., 135., p.activity(), INK);
                    let levels =
                        p.skills
                            .into_iter()
                            .chain([p.cooking, p.crafting, p.fishing_skill, p.skills[3], p.skills[3], p.care.skill])
                            .map(Some).chain([None]);
                    for (c, (n, level)) in p
                        .priorities()
                        .into_iter()
                        .chain([p.cook_priority, p.craft_priority, p.fish_priority, p.mine_priority, p.build_priority, p.care.doctor, p.warden_priority()])
                        .zip(levels)
                        .enumerate()
                    {
                        let n = n.min(3) as usize;
                        let priority = ["Off", "1", "2", "3"][n];
                        let label = match level {
                            Some(level) => format!("{priority} Lv {level}"),
                            None => priority.to_owned(),
                        };
                        v.key(
                            WORK_LEFT + c as f32 * WORK_STEP,
                            y,
                            WORK_WIDTH,
                            label,
                            Act::Rank(i, c),
                            [
                                PAPER,
                                BRASS,
                                Color::srgb_u8(65, 98, 56),
                                Color::srgb_u8(60, 78, 89),
                            ][n],
                        );
                    }
                } else {
                    v.text(212., y + 6., 81., format!("{} HP", o.hp()), GREEN);
                    for h in 0..24 {
                        let n = p.routine(h) as usize;
                        v.key(
                            296. + h as f32 * 24.8,
                            y,
                            24.,
                            ["-", "W", "R"][n],
                            Act::Hour(i, h),
                            [
                                TILE,
                                Color::srgb_u8(66, 99, 56),
                                Color::srgb_u8(56, 79, 109),
                            ][n],
                        );
                    }
                }
            }
            if count == 0 {
                v.text(28., 118., 600., "No living villagers.", MUTED);
            }
            v.footer(count,page,if work{"Warden handles prisoner needs and capture. Set schedules in People."}else{"-  Free choice           W  Work           R  Rest          /          Hours use settlement time."});
        }
        Dock::Animals => {
            v.title(
                "Animals",
                "Click an animal to focus and inspect it. Use the buttons to give orders.",
            );
            v.height += 43.;
            v.headers(&[
                (34., "Species and age"),
                (212., "Health and needs"),
                (478., "Activity / order"),
                (635., if page.wild { "Actions" } else { "Action" }),
                (763., if page.wild { "" } else { "Zone (click)" }),
            ]);
            for (j, &(i, a)) in animals.iter().skip(page.offset).take(LIMIT).enumerate() {
                let y = v.row(j);
                let busy = a.hitched || a.tether.is_some();
                v.text(34., y - 4., 173., format!("{:?}   #{}", a.kind, i + 1), INK);
                v.text(34., y + 15., 173., crate::town_fauna::life::label(a), MUTED);
                v.text(
                    212.,
                    y - 4.,
                    258.,
                    a.stats(),
                    if a.wounds > 0. { GOLD } else { INK },
                );
                v.text(212., y + 15., 258., a.needs(), MUTED);
                v.text(478., y - 4., 150., a.activity(), INK);
                v.text(
                    478.,
                    y + 15.,
                    150.,
                    a.order
                        .map_or("No order".into(), |mark| format!("{:?}", mark.order)),
                    if a.order.is_some() { GOLD } else { MUTED },
                );
                v.parts.push(Piece::Locate(y, AnimalRow::Herd(i)));
                if !page.wild {
                    v.key(
                        763.,
                        y,
                        115.,
                        &a.zone_label(),
                        Act::Assign(i),
                        if a.zone.is_some() { BRASS } else { TILE },
                    );
                }
                if a.order.is_some() {
                    v.key(636., y, 115., "Cancel", Act::Animal(i, None), TILE);
                } else if !busy {
                    use animals::Order::*;
                    if page.wild {
                        v.key(636., y, 115., "Hunt", Act::Animal(i, Some(Hunt)), BRASS);
                        v.key(763., y, 115., "Tame", Act::Animal(i, Some(Tame)), TILE);
                    } else {
                        v.key(
                            636.,
                            y,
                            115.,
                            "Slaughter",
                            Act::Animal(i, Some(Slaughter)),
                            TILE,
                        );
                    }
                }
            }
            for (n, &(i, o)) in creatures.iter().enumerate() {
                let Some(j) = (animals.len() + n).checked_sub(page.offset) else {
                    continue;
                };
                if j >= LIMIT {
                    break;
                }
                let y = v.row(j);
                let (age, needs, activity) = crate::town_fauna::creatures::status(o);
                let marked = o.animal_order.is_some();
                v.text(
                    34.,
                    y - 4.,
                    173.,
                    format!(
                        "{}   #{}",
                        crate::town_ui::card_name(&o.kind),
                        i + 1
                    ),
                    INK,
                );
                v.text(34., y + 15., 173., age, MUTED);
                v.text(
                    212.,
                    y - 4.,
                    258.,
                    format!("{}/{} HP", o.hp(), o.max_hp()),
                    INK,
                );
                v.text(212., y + 15., 258., needs, MUTED);
                v.text(478., y - 4., 150., activity, INK);
                v.text(
                    478.,
                    y + 15.,
                    150.,
                    if marked { "Hunt" } else { "No order" },
                    MUTED,
                );
                v.parts.push(Piece::Locate(y, AnimalRow::Creature(i)));
                v.key(
                    636.,
                    y,
                    115.,
                    if marked { "Cancel" } else { "Hunt" },
                    Act::Creature(i, !marked),
                    if marked { TILE } else { BRASS },
                );
            }
            if count == 0 {
                v.text(
                    34.,
                    118.,
                    620.,
                    if page.wild {
                        "No wild animals nearby."
                    } else {
                        "No livestock yet. Mark a wild deer or turkey for taming."
                    },
                    MUTED,
                );
            }
            for (i, name) in ["Wildlife", "Herd"].into_iter().enumerate() {
                v.key(
                    23. + i as f32 * 126.,
                    v.height - 90.,
                    116.,
                    name,
                    Act::Wild(i == 0),
                    if page.wild == (i == 0) { BRASS } else { TILE },
                );
            }
            v.key(
                276.,
                v.height - 90.,
                140.,
                "New pasture",
                Act::NewPasture,
                TILE,
            );
            v.footer(
                count,
                page,
                if page.wild {
                    "Tame deer or turkeys, then choose their pasture under Herd."
                } else {
                    page.zone_hint
                        .unwrap_or("Click Zone to cycle pastures. Poultry need pens to breed.")
                },
            );
        }
        Dock::Storage => {
            v.title(
                "Storage",
                "Manage stockpile filters, priorities and accepted goods.",
            );
            v.headers(&[
                (50., "Stockpile"),
                (288., "Size"),
                (425., "Stored"),
                (578., "Priority"),
            ]);
            for (j, z) in stores.iter().skip(page.offset).take(LIMIT).enumerate() {
                let y = v.row(j);
                let qty: u32 = m
                    .drops
                    .iter()
                    .filter(|d| {
                        d.embedded.is_none()
                            && z.cells.contains(
                                &Vec3::from_array(d.at).xz().floor().as_ivec2().to_array(),
                            )
                    })
                    .map(|d| u32::from(d.loot.qty))
                    .sum();
                v.block(28., y, 6., 28., COLORS[z.color as usize % 6].1);
                v.text(50., y + 6., 224., &z.name, INK);
                v.text(
                    288.,
                    y + 6.,
                    130.,
                    format!("{} tiles", z.cells.len()),
                    MUTED,
                );
                v.text(425., y + 6., 142., format!("{qty} items"), INK);
                v.text(
                    578.,
                    y + 6.,
                    125.,
                    ["Low", "Normal", "Preferred", "Important", "Critical"]
                        [z.priority.min(4) as usize],
                    GOLD,
                );
                v.key(747., y, 138., "Storage rules", Act::Zone(z.id), BRASS);
            }
            if count == 0 {
                v.text(
                    36.,
                    118.,
                    700.,
                    "No stockpiles yet. Paint a zone on dry ground to start hauling.",
                    MUTED,
                );
            }
            v.footer(count, page, "");
            v.key(
                22.,
                v.height - 45.,
                150.,
                "New stockpile",
                Act::NewStorage,
                BRASS,
            );
        }
        _ => {}
    }
    v
}
fn render(
    mut commands: Commands,
    t: Res<Town>,
    mut page: ResMut<Page>,
    mut sheet: Single<(Entity, &Sheet, &mut Node)>,
    mut previous: Local<Option<View>>,
) {
    let (entity, atlas, node) = &mut *sheet;
    if !active(t.dock) {
        node.display = Display::None;
        return;
    }
    node.display = Display::Flex;
    let v = view(&t, &mut page);
    if previous.as_ref() == Some(&v) {
        return;
    }
    node.height = Val::Px(v.height);
    node.margin.top = Val::Px(-v.height / 2.);
    commands
        .entity(*entity)
        .despawn_related::<Children>()
        .with_children(|p| {
            for el in &v.parts {
                match el {
                    Piece::Text(x, y, w, s, c, size) => label(p, *x, *y, *w, s, *size, *c),
                    Piece::Block(x, y, w, h, c) => {
                        p.spawn((rect(*x, *y, *w, *h), BackgroundColor(*c), FocusPolicy::Pass));
                    }
                    Piece::Locate(y, row) => {
                        // Overlay only the information columns. Order buttons retain their own hit areas.
                        let mut n = rect(18., *y - 8., 605., 45.);
                        n.border = UiRect::all(Val::Px(1.));
                        p.spawn((
                            Act::Locate(*row),
                            Panel,
                            Interaction::None,
                            n,
                            BorderColor(Color::NONE),
                            FocusPolicy::Block,
                        ));
                    }
                    Piece::Key(x, y, w, s, a, c) => {
                        let mut n = rect(*x, *y, *w, 29.);
                        n.border = UiRect::all(Val::Px(1.));
                        n.align_items = AlignItems::Center;
                        n.justify_content = JustifyContent::Center;
                        p.spawn((
                            *a,
                            Panel,
                            Interaction::None,
                            n,
                            BackgroundColor(*c),
                            BorderColor(RULE),
                            BorderRadius::all(Val::Px(4.)),
                            FocusPolicy::Block,
                        ))
                        .with_child(words(s, if matches!(a, Act::Rank(..)) { 11. } else { 13. }, INK));
                    }
                    Piece::Portrait(x, y, i) if *i < 12 => {
                        let u = *i as f32 * 192.;
                        p.spawn((
                            rect(*x, *y, 36., 40.),
                            ImageNode {
                                image: atlas.0.clone(),
                                rect: Some(Rect::new(u + 24., 0., u + 168., 160.)),
                                ..default()
                            },
                            FocusPolicy::Pass,
                        ));
                    }
                    _ => {}
                }
            }
        });
    *previous = Some(v);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{town::Object, town_colony::Person};

    #[test]
    fn wildlife_shows_stats_and_hare_order() {
        let mut t = Town {
            map: crate::town::Map::blank(24),
            dock: Dock::Animals,
            ..default()
        };
        t.map.objects.push(Object::at("Hare", 1, 0, 0));
        t.map
            .colony
            .fauna
            .animals
            .push(crate::town_fauna::new_animal(
                crate::town_fauna::Kind::Deer,
                0,
                Vec3::ZERO,
                0.,
                0.,
            ));
        let v = view(
            &t,
            &mut Page {
                wild: true,
                ..default()
            },
        );
        for stats in [t.map.colony.fauna.animals[0].stats(), format!("{}/{} HP", t.map.objects[0].hp(), t.map.objects[0].max_hp())] {
            assert!(
                v.parts
                    .iter()
                    .any(|p| matches!(p,Piece::Text(_,_,_,s,_,_) if s == &stats))
            );
        }
        assert!(
            v.parts
                .iter()
                .any(|p| matches!(p, Piece::Key(_, _, _, _, Act::Creature(0, true), _)))
        );
    }

    #[test]
    fn animal_rows_use_current_positions_and_ignore_missing_targets() {
        let mut t = Town {
            map: crate::town::Map::blank(24),
            dock: Dock::Animals,
            ..default()
        };
        t.map.objects.push(Object::at("Hare", 1, 0, 0));
        t.map
            .colony
            .fauna
            .animals
            .push(crate::town_fauna::new_animal(
                crate::town_fauna::Kind::Chicken,
                0,
                Vec3::ZERO,
                0.,
                0.,
            ));
        let herd = view(&t, &mut Page::default());
        let wild = view(
            &t,
            &mut Page {
                wild: true,
                ..default()
            },
        );
        assert!(
            herd.parts
                .iter()
                .any(|p| matches!(p, Piece::Locate(_, AnimalRow::Herd(0))))
        );
        assert!(
            wild.parts
                .iter()
                .any(|p| matches!(p, Piece::Locate(_, AnimalRow::Creature(0))))
        );
        t.map.colony.fauna.animals[0].position = vec3(6., 1., 3.);
        assert_eq!(AnimalRow::Herd(0).position(&t), Some(vec3(6., 1. + 0.3 * crate::town_fauna::life::scale(&t.map.colony.fauna.animals[0]), 3.)));
        assert_eq!(
            AnimalRow::Creature(0).position(&t).unwrap().xz(),
            vec2(1.5, 0.5)
        );
        t.map.objects.clear();
        t.map.colony.fauna.animals.clear();
        assert!(AnimalRow::Herd(0).position(&t).is_none());
        assert!(AnimalRow::Creature(0).position(&t).is_none());
    }

    #[test]
    fn work_shows_crafting_fishing_and_mining_as_separate_priorities() {
        let mut town = Town {
            map: crate::town::Map::blank(12),
            dock: Dock::Work,
            ..default()
        };
        let mut villager = Object::at("Villager", 0, 0, 0);
        let mut person = Person::new(&town.map, &villager, 0);
        person.skills = [4, 7, 11, 16];
        person.cooking = 9;
        person.cook_priority = 1;
        person.craft_priority = 0;
        person.crafting = 20;
        person.fish_priority = 3;
        person.fishing_skill = 2;
        person.mine_priority = 2;
        villager.person = Some(Box::new(person));
        town.map.objects.push(villager);

        let work = view(&town, &mut Page::default());
        let ranks: Vec<_> = work
            .parts
            .iter()
            .filter_map(|part| match part {
                Piece::Key(x, _, width, label, Act::Rank(0, priority), _) => {
                    Some((*priority, *x, *width, label.as_str()))
                }
                _ => None,
            })
            .collect();
        assert_eq!(ranks.len(), WORK_COLUMNS.len());
        for (column, level) in [4, 7, 11, 16].into_iter().enumerate() {
            assert_eq!(ranks[column].0, column);
            assert!(ranks[column].3.ends_with(&format!(" Lv {level}")));
        }
        assert_eq!(ranks[4].3, "1 Lv 9");
        assert_eq!(ranks[5].0, 5);
        assert_eq!(ranks[5].3, "Off Lv 20");
        assert_eq!(ranks[6].0, 6);
        assert_eq!(ranks[6].3, "3 Lv 2");
        assert_eq!(ranks[7].0, 7);
        assert_eq!(ranks[7].3, "2 Lv 16");
        for columns in ranks.windows(2) {
            assert!(columns[0].1 + columns[0].2 <= columns[1].1);
        }
        assert_eq!(ranks[8].3, "2 Lv 16");
        assert_eq!(ranks[9].3, "2 Lv 10");
        assert!(ranks[9].1 + ranks[9].2 <= 904.);
    }
}
