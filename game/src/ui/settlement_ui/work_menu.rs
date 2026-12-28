use super::*;
use crate::town_colony::{
    LooseSnapshot,
    context::{self, Command, Target},
    pickup_snapshot,
};

const WIDTH: f32 = 308.;
const MAX_ROWS: usize = 11;
pub(crate) struct WorkMenu {
    actor: usize,
    name: String,
    target: Target,
    title: String,
    anchor: Option<[i32; 3]>,
    snapshot: Option<LooseSnapshot>,
    commands: Vec<Command>,
    cursor: Vec2,
}
fn anchor(t: &Town, target: Target) -> Option<[i32; 3]> {
    if let Target::Object(i) = target {
        let o = t.map.objects.get(i)?;
        Some([o.x, o.z, o.level])
    } else {
        None
    }
}
impl WorkMenu {
    pub(crate) fn new(t: &Town, actor: usize, target: Target, cursor: Vec2) -> Option<Self> {
        let (title, rows) = context::options(&t.map, actor, target)?;
        let name = t.map.objects.get(actor)?.person.as_ref()?.name.clone();
        let snapshot = if let Target::Loose(key) = target {
            Some(pickup_snapshot(&t.map, key)?)
        } else {
            None
        };
        Some(Self {
            actor,
            name,
            target,
            title,
            anchor: anchor(t, target),
            snapshot,
            commands: rows.iter().map(|row| row.command).collect(),
            cursor,
        })
    }
    fn current(&self, t: &Town) -> bool {
        t.selected == Some(self.actor)
            && t.map.objects.get(self.actor).is_some_and(|o| {
                !o.dead()
                    && o.resident()
                    && o.person
                        .as_ref()
                        .is_some_and(|p| !p.drafted && p.name == self.name)
            })
            && anchor(t, self.target) == self.anchor
            && match self.target {
                Target::Loose(key) => pickup_snapshot(&t.map, key) == self.snapshot,
                _ => true,
            }
    }
}

#[derive(Component)]
pub(super) struct Popup;
#[derive(Component)]
pub(super) struct Heading;
#[derive(Component)]
pub(super) struct Choice(usize);

pub(super) fn setup(root: &mut ChildSpawnerCommands) {
    root.spawn((
        Popup,
        GlobalZIndex(320),
        panel(Node {
            display: Display::None,
            ..rect(0., 0., WIDTH, 1.)
        }),
    ))
    .with_children(|p| {
        p.spawn((
            Heading,
            rect(14., 9., WIDTH - 24., 20.),
            words("", 15., GOLD),
        ));
        p.spawn((
            rect(10., 34., WIDTH - 22., 1.),
            BackgroundColor(RULE),
            FocusPolicy::Pass,
        ));
        for index in 0..MAX_ROWS {
            let choice = Choice(index);
            let y = 40. + 41. * index as f32;
            p.spawn((
                Panel,
                choice,
                Interaction::None,
                Node {
                    align_items: AlignItems::Center,
                    padding: UiRect::left(Val::Px(9.)),
                    ..rect(5., y, WIDTH - 12., 38.)
                },
                BackgroundColor(PAPER),
                BorderRadius::all(Val::Px(4.)),
                FocusPolicy::Block,
            ))
            .with_children(|b| {
                b.spawn(words("", 15., INK));
            });
        }
    });
}

pub(super) fn update(
    mut t: ResMut<Town>,
    mut edit: ResMut<Edit>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Single<&Window>,
    root: Single<&Visibility, With<Root>>,
    mut popup: Single<&mut Node, (With<Popup>, Without<Choice>)>,
    mut heading: Single<&mut Text, With<Heading>>,
    mut rows_ui: Query<(
        &Choice,
        &Interaction,
        &Children,
        &mut BackgroundColor,
        &mut Node,
    )>,
    mut labels: Query<(&mut Text, &mut TextColor), Without<Heading>>,
) {
    popup.display = Display::None;
    let Some(menu) = t.work_menu.take() else {
        return;
    };
    if **root != Visibility::Visible
        || !win.focused
        || edit.watch
        || !t.game_only
        || t.tool != "Select"
        || t.map.colony.open
        || !menu.current(&t)
        || mouse.just_pressed(MouseButton::Right)
    {
        return;
    }
    let Some((title, rows)) = context::options(&t.map, menu.actor, menu.target) else {
        return;
    };
    if title != menu.title
        || !rows
            .iter()
            .map(|r| r.command)
            .eq(menu.commands.iter().copied())
    {
        return;
    }
    let height = 44. + 41. * rows.len().min(MAX_ROWS) as f32;
    let size = vec2(WIDTH, height);
    let pos = (menu.cursor + Vec2::splat(3.))
        .min(win.size() - size - Vec2::splat(6.))
        .max(Vec2::splat(6.));
    popup.left = Val::Px(pos.x);
    popup.top = Val::Px(pos.y);
    popup.height = Val::Px(height);
    heading.0 = format!("{}   ·   {}", menu.name, title);
    let click = mouse.just_pressed(MouseButton::Left);
    for (Choice(i), state, children, mut fill, mut node) in &mut rows_ui {
        let Some(entry) = rows.get(*i) else {
            node.display = Display::None;
            continue;
        };
        node.display = Display::Flex;
        let enabled = entry.blocked.is_none();
        fill.0 = if enabled && *state != Interaction::None {
            Color::srgb_u8(65, 89, 58)
        } else {
            Color::NONE
        };
        if let Ok((mut label, mut color)) = labels.get_mut(children[0]) {
            color.0 = if enabled { INK } else { MUTED };
            label.0 = match &entry.blocked {
                Some(reason) => format!("{}  ·  {reason}", entry.label),
                None => entry.label.clone(),
            };
        }
        if click && *state == Interaction::Pressed {
            t.zone_ui = true;
            if !enabled {
                continue;
            }
            if let (Target::Object(i), Command::Orders) = (menu.target, entry.command) {
                t.selected = Some(i);
                t.dock = Dock::Closed;
                edit.multi.clear();
            } else {
                edit.dirty = true;
                t.notice = context::issue(&mut t.map, menu.actor, menu.target, entry.command)
                    .unwrap_or_else(|reason| reason);
            }
            return;
        }
    }
    if click
        && !win
            .cursor_position()
            .is_some_and(|xy| Rect::from_corners(pos, pos + size).contains(xy))
    {
        return;
    }
    popup.display = Display::Flex;
    t.work_menu = Some(menu);
}
