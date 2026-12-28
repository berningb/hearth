//! Settlement decisions share one card so inspecting a bed never hides a waiting guest.
use super::*;
use crate::town_colony::{captivity, visitors};

#[derive(Component)]
struct Decisions;

#[derive(Component)]
enum Choice {
    Guest(bool, String),
    Order(usize, &'static str, String),
}

#[derive(PartialEq)]
struct View {
    guest: Option<String>,
    order: Option<(usize, &'static str, String)>,
    feedback: String,
}

impl View {
    fn current(t: &Town, edit: &Edit) -> Option<Self> {
        if !t.game_only || t.dock == Dock::Build || management::active(t.dock) {
            return None;
        }
        let guest = visitors::offer(&t.map);
        let order = t
            .selected
            .filter(|_| !edit.watch && t.dock == Dock::Closed && edit.multi.len() <= 1)
            .and_then(|index| {
                let object = t.map.objects.get(index)?;
                if object.resident() { return None; }
                Some((index, captivity::button(object)?, captivity::label(object)?))
            });
        if guest.is_none() && order.is_none() {
            return None;
        }
        Some(Self {
            guest,
            order,
            feedback: t.notice.clone(),
        })
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(
        Update,
        (click, refresh)
            .chain()
            .after(super::click)
            .before(super::sync),
    );
}

pub(super) fn setup(root: &mut ChildSpawnerCommands) {
    root.spawn((
        Decisions,
        ZIndex(8),
        panel(Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            right: Val::Px(12.),
            top: Val::Px(116.),
            width: Val::Px(364.),
            padding: UiRect::all(Val::Px(12.)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8.),
            ..default()
        }),
    ));
}

fn choice(p: &mut ChildSpawnerCommands, title: &str, action: Choice) {
    p.spawn((
        Panel,
        action,
        Interaction::None,
        FocusPolicy::Block,
        Node {
            flex_grow: 1.,
            flex_basis: Val::Px(0.),
            height: Val::Px(32.),
            border: UiRect::all(Val::Px(1.)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(TILE),
        BorderColor(RULE),
        BorderRadius::all(Val::Px(4.)),
    ))
    .with_child(words(title, 14., INK));
}

fn refresh(
    mut commands: Commands,
    t: Res<Town>,
    edit: Res<Edit>,
    mut panel: Single<(Entity, &mut Node), With<Decisions>>,
    mut previous: Local<Option<View>>,
) {
    let view = View::current(&t, &edit);
    if *previous == view {
        return;
    }
    let (id, node) = &mut *panel;
    node.display = if view.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    let mut card = commands.entity(*id);
    card.despawn_related::<Children>();
    if let Some(info) = &view {
        card.with_children(|p| {
            if let Some(offer) = &info.guest {
                p.spawn(words("Passing traveler", 16., GOLD));
                p.spawn(words(offer, 14., INK));
                p.spawn(Node {
                    column_gap: Val::Px(6.),
                    ..default()
                })
                .with_children(|row| {
                    choice(row, "Invite to join", Choice::Guest(true, offer.clone()));
                    choice(row, "Decline", Choice::Guest(false, offer.clone()));
                });
            }
            if let Some((i, caption, status)) = &info.order {
                p.spawn(words(status, 14., INK));
                p.spawn(Node::default()).with_children(|row| {
                    choice(row, caption, Choice::Order(*i, caption, status.clone()));
                });
            }
            if !info.feedback.is_empty() {
                p.spawn(words(&info.feedback, 13., GOLD));
            }
        });
    }
    *previous = view;
}

fn click(
    mut t: ResMut<Town>,
    mut edit: ResMut<Edit>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut controls: Query<(&Choice, &Interaction, &mut BorderColor)>,
) {
    if !t.active || t.editor_only || edit.watch {
        return;
    }
    for (choice, state, mut border) in &mut controls {
        border.0 = if *state == Interaction::None {
            RULE
        } else {
            GOLD
        };
        if *state != Interaction::Pressed || !mouse.just_pressed(MouseButton::Left) {
            continue;
        }
        // An offer can expire or a pawn can change state between rendering and input.
        let Some(view) = View::current(&t, &edit) else {
            return;
        };
        match choice {
            Choice::Guest(accept, offer) if view.guest.as_ref() == Some(offer) => {
                visitors::decide(&mut t, *accept);
            }
            Choice::Order(index, caption, status)
                if view.order.as_ref().is_some_and(|(i, act, line)| {
                    i == index && act == caption && line == status
                }) =>
            {
                let result = captivity::action(&mut t.map, *index);
                t.notice = result;
            }
            _ => return,
        }
        edit.dirty = true;
        t.revision += 1;
        return;
    }
}
