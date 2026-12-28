use super::*;
use hearth_ui::moodle_art as art;
pub(crate) fn symbol(k:usize)->Image {art::symbol(k)}

const COUNT: usize = 11;
const STATES: [[&str; 4]; COUNT] = [
    ["Peckish", "Hungry", "Very hungry", "Famished"],
    ["Thirsty", "Dry mouth", "Parched", "Desperate for water"],
    ["Drowsy", "Sleepy", "Very tired", "Exhausted"],
    [
        "Full bladder",
        "Needs a toilet",
        "Urgent bladder",
        "About to burst",
    ],
    ["Stiff", "Uncomfortable", "Aching", "Miserable"],
    ["Restless", "Bored", "Very bored", "Starved for fun"],
    [
        "Missing company",
        "Lonely",
        "Isolated",
        "Desperate for company",
    ],
    ["Grimy", "Bad smell", "Foul odor", "Overwhelming stench"],
    ["Winded", "Out of breath", "Overexerted", "Spent"],
    ["Bruised", "Wounded", "Badly hurt", "Critically injured"],
    [
        "Bleeding",
        "Losing blood",
        "Heavy blood loss",
        "Critical blood loss",
    ],
];
const HELP: [&str; COUNT] = [
    "In direct control, press Tab then F to pack food. Select it on the hotbar and left-click.",
    "Drink at a well or along the shore.",
    "Find a free bed or sleep in place.",
    "Use the toilet in an outdoor outhouse.",
    "Rest on a chair, bench or sofa.",
    "Exercise for fun, or talk to a neighbor.",
    "Talk to an awake villager. Both gain company.",
    "Wash at a well or along the shore.",
    "Take a short break to catch your breath.",
    "Open Health to check injured limbs.",
    "Open Health, remove lodged arrows and bandage wounds.",
];
#[derive(Clone, Copy, Debug, PartialEq)]
struct State {
    kind: usize,
    stage: usize,
    value: f32,
}
fn active(o: &Object) -> Vec<State> {
    let mut list = Vec::new();
    let Some(p) = &o.person else { return list };
    if o.dead() {
        return list;
    }
    for (kind, value) in values(p).into_iter().enumerate() {
        if value < 50. {
            list.push(State {
                kind,
                stage: if value < 12. {
                    3
                } else if value < 20. {
                    2
                } else if value < 30. {
                    1
                } else {
                    0
                },
                value,
            });
        }
    }
    if o.injuries.is_some() {
        let f = crate::town_health::fighter(o);
        for (kind, value, show) in [(9, f.hp as f32, f.hp < 100), (10, f.blood, f.loss > 0.)] {
            if show {
                list.push(State {
                    kind,
                    stage: if value < 25. {
                        3
                    } else if value < 50. {
                        2
                    } else if value < 75. {
                        1
                    } else {
                        0
                    },
                    value,
                });
            }
        }
    }
    list.sort_by_key(|s| (s.kind != 10, 3 - s.stage, s.kind));
    list
}
#[derive(Resource)]
pub(super) struct Faces(Vec<Handle<Image>>);
#[derive(Component)]
pub(super) struct Row {
    slot: usize,
    previous: Option<(usize, usize)>,
}
#[derive(Component)]
pub(super) struct Hint;
pub(super) fn setup(mut c: Commands, mut assets: ResMut<Assets<Image>>) {
    c.insert_resource(Faces(
        (0..COUNT * 4)
            .map(|i| assets.add(art::icon(i / 4, i % 4)))
            .collect(),
    ));
    for slot in 0..COUNT {
        c.spawn((
            Row {
                slot,
                previous: None,
            },
            Button,
            FloatingPanel,
            ImageNode::default(),
            GlobalZIndex(115),
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(20.),
                top: Val::Px(84. + slot as f32 * 48.),
                width: Val::Px(44.),
                height: Val::Px(44.),
                ..default()
            },
        ));
    }
    c.spawn((
        Hint,
        Visibility::Hidden,
        GlobalZIndex(125),
        bevy::ui::FocusPolicy::Pass,
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(76.),
            width: Val::Px(274.),
            padding: UiRect::axes(Val::Px(14.), Val::Px(11.)),
            row_gap: Val::Px(4.),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        BorderRadius::all(Val::Px(12.)),
        BoxShadow::new(
            Color::srgba(0.12, 0.22, 0.18, 0.24),
            Val::Px(0.),
            Val::Px(3.),
            Val::Px(0.),
            Val::Px(10.),
        ),
        BackgroundColor(Color::srgb_u8(255, 254, 248)),
    ))
    .with_children(|b| {
        for (font_size, color) in [
            (17., Color::srgb_u8(39, 62, 55)),
            (14., Color::srgb_u8(82, 102, 90)),
            (13., Color::srgb_u8(35, 100, 83)),
        ] {
            b.spawn((
                TownLabel,
                Text::default(),
                TextFont {
                    font_size,
                    ..default()
                },
                TextColor(color),
                bevy::ui::FocusPolicy::Pass,
            ));
        }
    });
}
pub(super) fn update(
    mut t: ResMut<Town>,
    time: Res<Time>,
    mut feedback: Local<Option<(usize, usize, String, f32)>>,
    mut edit: ResMut<Edit>,
    menu: Res<Menu>,
    library: Res<crate::town_ui::Library>,
    faces: Res<Faces>,
    mut slots: Query<(&mut Row, &mut ImageNode, &mut Visibility, Ref<Interaction>), Without<Hint>>,
    mut hint: Single<(&mut Node, &mut Visibility, &Children), With<Hint>>,
    mut texts: Query<&mut Text>,
) {
    let c = &t.map.colony;
    let index = if c.open {
        focus(&t, &edit)
    } else {
        edit.player.as_ref().map(|v| v.index).or(t.selected)
    };
    let available = t.active
        && !t.items_open
        && !menu.open
        && !c.storage.open
        && !library.maps_open
        && !library.help_open
        && !library.layers_open
        && !library.weather_open;
    let owner = index
        .filter(|_| available)
        .and_then(|i| t.map.objects.get(i));
    let list = owner.map(active).unwrap_or_default();
    let mut hovered = None;
    for (mut row, mut icon, mut vis, interaction) in &mut slots {
        let Some(&status) = list.get(row.slot) else {
            *vis = Visibility::Hidden;
            row.previous = None;
            continue;
        };
        let id = index.unwrap();
        *vis = Visibility::Visible;
        let identity = Some((id, status.kind));
        if row.previous == identity && *interaction != Interaction::None {
            hovered = Some((
                row.slot,
                status,
                interaction.is_changed() && *interaction == Interaction::Pressed,
            ));
        }
        row.previous = identity;
        let handle = &faces.0[status.kind * 4 + status.stage];
        if icon.image != *handle {
            icon.image = handle.clone();
        }
    }
    let (node, visible, children) = &mut *hint;
    let Some((slot, s, pressed)) = hovered else {
        **visible = Visibility::Hidden;
        return;
    };
    let id = index.unwrap();

    let k = s.kind;
    let health = k >= 9;
    let name = if health {
        if k == 9 { "Health" } else { "Blood" }
    } else {
        LABELS[k]
    };
    let can_open_health = edit.player.as_ref().is_some_and(|player| player.index == id);
    let effect = if health {
        if can_open_health { "Click for inventory, then H for Health" } else { "" }
    } else if k == 4 {
        "Sit down or sleep to recover comfort"
    } else if k == 8 {
        "Pause or sit down to regain stamina"
    } else if s.value < 20. {
        "Slower work and travel  /  Click to act"
    } else {
        "Click to act"
    };
    if pressed {
        if health {
            if can_open_health {
                t.command = Some("Items".into());
                return;
            }
        } else if let Some(action) = ACTIONS[k] {
            let result = request(&mut t.map, id, action);
            t.notice = result.clone();
            *feedback = Some((id, k, result, time.elapsed_secs() + 2.));
            edit.dirty = true;
        }
    }
    let p = t.map.objects[id].person.as_ref().unwrap();
    let effect = feedback
        .as_ref()
        .filter(|(i, kind, _, until)| *i == id && *kind == k && *until > time.elapsed_secs())
        .map_or(effect, |(_, _, msg, _)| msg.as_str());
    let labels = [
        STATES[k][s.stage].to_string(),
        format!("{}   /   {} {:.0}%\n{}", p.name, name, s.value, HELP[k]),
        effect.to_string(),
    ];
    for (child, label) in children.iter().zip(labels) {
        if let Ok(mut text) = texts.get_mut(child)
            && text.0 != label
        {
            text.0 = label;
        }
    }
    **visible = Visibility::Visible;
    node.top = Val::Px((80. + 48. * slot as f32).min(512.));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn active_only_and_severity_order() {
        let m = Map::blank(16);
        let mut o = Object::at("Villager", 0, 0, 0);
        let mut p = Person::new(&m, &o, 0);
        p.hunger = 50.;
        o.person = Some(Box::new(p));
        assert!(active(&o).is_empty());
        o.person.as_mut().unwrap().replay_thirst();
        assert_eq!(
            active(&o)
                .iter()
                .map(|s| (s.kind, s.stage))
                .collect::<Vec<_>>(),
            vec![(1, 3), (0, 1), (3, 1), (2, 0), (6, 0), (7, 0)]
        );
        o.person.as_mut().unwrap().needs.water = 100.;
        assert!(!active(&o).iter().any(|s| s.kind == 1));
    }
    #[test]
    fn icons_fit_and_are_distinct() {
        let mut images = HashSet::new();
        for k in 0..COUNT {
            for stage in 0..4 {
                assert!(images.insert(art::icon(k, stage).data.unwrap()));
            }
        }
    }
}
