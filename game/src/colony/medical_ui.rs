//! Care, meal and fire orders for the currently selected settlement object.
use super::*;
use crate::settlement_ui::{GOLD, INK, PAPER, RULE, TILE, PawnInspector};
use crate::{
    inventory::{KNIFE, MEDICINE, MEDKIT, PROSTHETIC},
    town_health::clinical,
};

#[derive(Component)]
struct CareToggle;
#[derive(Component)]
struct CarePanel;
#[derive(Component)]
struct CareReadout;
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
enum CareButton {
    Doctor,
    Rest,
    Patient,
    Rescue,
    Medicine,
    Meals,
    Emergency,
    PartBack,
    PartNext,
    Amputate,
    Replace,
    Prosthetic,
    Confirm,
    Cancel,
    UnassignBed,
    Fire(u8),
}
#[derive(Default)]
struct UiState {
    open: bool,
    part: usize,
    staged: Option<(usize, usize)>,
    staged_for: Option<[i32; 4]>,
    notice: String,
    pressed: HashSet<CareButton>,
    toggle_pressed: bool,
    selected_key: Option<[i32; 4]>,
}

fn setup(mut commands: Commands) {
    let panel_color = PAPER;
    let ink = INK;
    let button_color = TILE;
    commands.spawn((
        CareToggle,
        crate::settlement_ui::Panel,
        Button,
        Interaction::None,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(494.),
            bottom: Val::Px(64.),
            border: UiRect::all(Val::Px(1.)),
            width: Val::Px(114.),
            height: Val::Px(34.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(button_color),
        BorderRadius::all(Val::Px(5.)),
        BorderColor(RULE),
        Text::new(""),
        TextFont {
            font_size: 13.,
            ..default()
        },
        TextColor(INK),
        GlobalZIndex(112),
        Visibility::Hidden,
    ));
    commands
        .spawn((
            CarePanel,
            crate::settlement_ui::Panel,
            Interaction::None,
            Visibility::Hidden,
            GlobalZIndex(111),
            bevy::ui::FocusPolicy::Block,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(494.),
                bottom: Val::Px(98.),
                border: UiRect::all(Val::Px(1.)),
                width: Val::Px(402.),
                height: Val::Auto,
                padding: UiRect::all(Val::Px(12.)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(panel_color),
            BorderRadius::all(Val::Px(4.)),
            BorderColor(RULE),
            BoxShadow::new(
                Color::srgba(0.04, 0.12, 0.08, 0.22),
                Val::Px(0.),
                Val::Px(3.),
                Val::Px(0.),
                Val::Px(9.),
            ),
        ))
        .with_children(|root| {
            root.spawn((Text::new("Care orders"), TextColor(GOLD), TextFont { font_size: 16., ..default() }));
            root.spawn((
                CareReadout,
                Text::new("Select a villager to view health and care."),
                TextFont {
                    font_size: 12.,
                    ..default()
                },
                TextColor(ink),
                Node {
                    min_height: Val::Px(86.),
                    ..default()
                },
            ));
            row(
                root,
                &[
                    (CareButton::Doctor, "Doctor"),
                    (CareButton::Rest, "Bed rest"),
                ],
                button_color,
            );
            row(
                root,
                &[
                    (CareButton::Patient, "Patient"),
                    (CareButton::Rescue, "Rescue"),
                ],
                button_color,
            );
            row(
                root,
                &[
                    (CareButton::Medicine, "Medicine"),
                    (CareButton::Meals, "Meals"),
                    (CareButton::Emergency, "Emergency raw"),
                ],
                button_color,
            );
            row(
                root,
                &[
                    (CareButton::PartBack, "â—€ Part"),
                    (CareButton::PartNext, "Part â–¶"),
                ],
                button_color,
            );
            row(
                root,
                &[
                    (CareButton::Amputate, "Amputate"),
                    (CareButton::Replace, "Replace"),
                ],
                button_color,
            );
            row(
                root,
                &[
                    (CareButton::Prosthetic, "Prosthetic"),
                    (CareButton::Confirm, "Confirm"),
                ],
                button_color,
            );
            row(
                root,
                &[
                    (CareButton::Cancel, "Cancel operation"),
                    (CareButton::UnassignBed, "Unassign bed"),
                ],
                button_color,
            );
            // Fire controls appear for selected hearths only.
            // root.spawn((Text::new("Fire controls"), TextFont { font_size: 13., ..default() }, TextColor(ink), Node { margin: UiRect::top(Val::Px(6.)), ..default() }));
            row(
                root,
                &[
                    (CareButton::Fire(1), "Douse"),
                    (CareButton::Fire(2), "Refuel"),
                    (CareButton::Fire(3), "Relight"),
                ],
                button_color,
            );
        });
}

fn row(parent: &mut ChildSpawnerCommands, buttons: &[(CareButton, &str)], color: Color) {
    parent
        .spawn(Node {
            width: Val::Percent(100.),
            column_gap: Val::Px(5.),
            ..default()
        })
        .with_children(|line| {
            for &(action, label) in buttons {
                line.spawn((
                    CareButton::clone(&action),
                    crate::settlement_ui::Panel,
                    Button,
                    Interaction::None,
                    Node {
                        width: Val::Percent(100.),
                        height: Val::Px(30.),
                        border: UiRect::all(Val::Px(1.)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        padding: UiRect::horizontal(Val::Px(5.)),
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderColor(RULE),
                    BorderRadius::all(Val::Px(5.)),
                    Text::new(label),
                    TextFont {
                        font_size: 11.,
                        ..default()
                    },
                    TextColor(INK),
                ));
            }
        });
}

fn cycle(v: &mut u8) {
    *v = if *v >= 3 { 0 } else { *v + 1 };
}
fn priority_label(value: u8) -> &'static str {
    match value {
        0 => "Off",
        1 => "1 Â· High",
        2 => "2 Â· Normal",
        _ => "3 Â· Low",
    }
}
fn item_count(m: &Map, id: usize) -> u32 {
    m.drops
        .iter()
        .filter(|d| d.loot.item == id && d.embedded.is_none())
        .map(|d| u32::from(d.loot.qty))
        .sum::<u32>()
        + m.objects
            .iter()
            .filter_map(|o| o.person.as_ref())
            .map(|p| {
                let mut fighter = crate::Fighter::new(0.);
                p.equipment.apply(&mut fighter);
                u32::from(fighter.packed_count(id))
            })
            .sum::<u32>()
}
fn readout(m: &Map, i: usize, staged: Option<(usize, usize)>) -> String {
    let Some(o) = m.objects.get(i) else {
        return "Selection changed.".into();
    };
    if matches!(o.kind.as_str(), "Firepit" | "Fireplace") {
        let fire = o.fire.unwrap_or_default();
        return format!(
            "{}\nFire: {}  Â·  Fuel {:.0}s  Â·  Wet {:.0}%\nOrder: {}\n\nDouse needs carried water. Refuel uses a stick. Relight needs no item.",
            o.kind,
            if crate::town_fire::lit(o) {
                "lit"
            } else {
                "out"
            },
            fire.fuel,
            fire.wet * 100.,
            match o.fire_order {
                1 => "Douse",
                2 => "Refuel",
                3 => "Relight",
                _ => "None",
            }
        );
    }
    if beds::is_bed(o) {
        let owner = beds::owner(m, o).map_or("Unassigned", |p| p.name.as_str());
        return format!(
            "{}\n{}\nOwner: {}\n\nSelect a villager to set care priorities. Reserving a personal bed for patients clears its owner.",
            o.kind,
            if o.medical {
                "Hospital bed"
            } else {
                "Personal bed"
            },
            owner
        );
    }
    let Some(p) = o.person.as_ref() else {
        return "Select a villager, bed or fire to manage care.".into();
    };
    let mut work = p.work_efficiency();
    let mut condition = String::from("No recorded wounds");
    let mut projection = String::new();
    let pos = staged.or(p.care.order);
    if let Some(v) = o.injuries.as_deref() {
        let s = clinical::status(v);
        let b = clinical::body_function(v);
        work *= b.work * b.manipulation.max(0.15);
        condition = format!(
            "HP {}    Blood {:.0}%    Fever {:.0}%\nWound infection {:.0}%    Systemic {:.0}%\nImmunity {:.0}%    Cold illness {:.0}%\nWalking {:.0}%    Handling {:.0}%    Next dose {:.0}s",
            v.hp,
            v.blood,
            s.fever,
            s.local_infection,
            s.infection,
            s.immunity,
            v.clinical.wet_illness,
            b.walk * 100.,
            b.manipulation * 100.,
            p.care.next
        );
        if let Some((j, id)) = pos {
            let mut next = v.clone();
            if clinical::operate(&mut next, medicine::operation(j, id)).is_ok() {
                let after = clinical::body_function(&next);
                projection = format!(
                    "\nAfter surgery    Walk {:.0}%    Handling {:.0}%",
                    after.walk * 100.,
                    after.manipulation * 100.
                );
            }
        }
    }
    let mut text = format!(
        "{}    Medical skill {}\n{}\nComfort {:.0}%    Work {:.0}%\nWetness    Body {:.0}%    Clothes {}%",
        p.name,
        p.care.skill,
        condition,
        p.needs.comfort,
        work * 100.,
        p.care.wet,
        p.equipment.clothing_wetness()
    );
    if p.reserve_factor() < 1. {
        text += &format!("\nExhaustion from hunger and thirst    −{:.0}% work", (1. - p.reserve_factor()) * 100.);
    }
    if p.care.resting {
        text.push_str(if p.bed.is_some() {
            "\nResting in bed"
        } else {
            "\nWaiting for a bed or rescue"
        });
    }
    if let Some(step) = o.injuries.as_deref().and_then(clinical::procedure) {
        text.push_str(match step {
            clinical::Procedure::Bandage => "\nNeeds 1 bandage",
            clinical::Procedure::Splint => "\nSplint needs 1 bandage and 1 stick",
            clinical::Procedure::Stitch => "\nNeeds stitches, then 1 bandage",
            clinical::Procedure::RemoveArrow => "\nRemove arrow before dressing",
        });
    }
    if p.meals == diet::MealPolicy::CookedOnly
        && p.hunger < 25.
        && needs::choices(m, p, Eat).is_empty()
    {
        text.push_str("\nNo cooked food available");
    }
    if let Some((j, id)) = pos
        && j < 14
        && id < crate::items::NAMES.len()
    {
        text += &format!(
            "\n{}    {}    {}{}\nPermanent change. Needs a bed, skill 8+, knife and medical supplies.\nOn hand    Medicine {}    Kits {}    Knives {}",
            if staged.is_some() { "Review" } else { "Queued" },
            crate::health::LABEL[j],
            if id == 0 {
                "Amputation"
            } else {
                crate::items::NAMES[id]
            },
            projection,
            item_count(m, MEDICINE),
            item_count(m, MEDKIT),
            item_count(m, KNIFE)
        );
    }
    text
}

#[allow(clippy::type_complexity)]
fn update(
    mut town: ResMut<Town>,
    mut edit: ResMut<Edit>,
    menu: Res<Menu>,
    inspector: Res<PawnInspector>,
    mut state: Local<UiState>,
    mut toggle: Query<(&mut Visibility, &mut Text, &Interaction), With<CareToggle>>,
    mut panel: Query<&mut Visibility, (With<CarePanel>, Without<CareToggle>)>,
    mut readouts: Query<&mut Text, (With<CareReadout>, Without<CareToggle>, Without<CareButton>)>,
    mut buttons: Query<
        (
            &CareButton,
            &Interaction,
            &mut Text,
            &mut BackgroundColor,
            &mut Node,
        ),
        Without<CareToggle>,
    >,
) {
    let inspecting = town.active && !menu.open && !town.choosing_map && !town.items_open
        && !town.editor_only && edit.player.is_none() && town.dock == crate::settlement_ui::Dock::Closed;
    let selected = town.selected.filter(|_| inspecting);
    let valid = town.active
        && !menu.open
        && selected
            .and_then(|i| town.map.objects.get(i))
            .is_some_and(|o| o.kind == "Villager" && o.person.is_some() && !o.undead());
    let bed_selected = town.active
        && !menu.open
        && selected
            .and_then(|i| town.map.objects.get(i))
            .is_some_and(beds::is_bed);
    let fire_selected = town.active
        && !menu.open
        && selected
            .and_then(|i| town.map.objects.get(i))
            .is_some_and(|o| matches!(o.kind.as_str(), "Firepit" | "Fireplace"));
    if let Ok((mut visibility, mut text, press)) = toggle.single_mut() {
        *visibility = if fire_selected || bed_selected {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        text.0 = if fire_selected {
            "Fire care".into()
        } else {
            "Bed care".into()
        };
        let pressed = *press == Interaction::Pressed;
        if pressed && !state.toggle_pressed {
            state.open = !state.open;
        }
        state.toggle_pressed = pressed;
    }
    let selected_key = selected
        .and_then(|i| town.map.objects.get(i))
        .and_then(|o| o.person.as_ref())
        .map(|p| p.origin);
    if selected_key != state.selected_key {
        state.staged = None;
        state.staged_for = None;
        state.selected_key = selected_key;
    }
    if !fire_selected && !bed_selected {
        state.open = false;
    }
    let open_panel = valid && inspector.health_for(selected)
        || state.open && (fire_selected || bed_selected);
    if !open_panel {
        state.open = false;
        state.staged = None;
        state.staged_for = None;
    }

    if let Ok(mut visibility) = panel.single_mut() {
        *visibility = if open_panel {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    let mut clicked = Vec::new();
    if !open_panel {
        return;
    }
    state.part = state.part.clamp(2, 13);
    for (action, interaction, _, _, _) in &buttons {
        if *interaction == Interaction::Pressed {
            if state.pressed.insert(*action) {
                clicked.push(*action);
            }
        } else {
            state.pressed.remove(action);
        }
    }
    if edit.watch {
        for action in &clicked {
            match action {
                CareButton::PartBack => state.part = if state.part <= 2 { 13 } else { state.part - 1 },
                CareButton::PartNext => state.part = if state.part >= 13 { 2 } else { state.part + 1 },
                _ => {}
            }
        }
    } else if !clicked.is_empty() {
        edit.dirty = true;
        if let Some(i) = selected {
            let m = &mut town.map;
            if bed_selected
                && clicked.contains(&CareButton::UnassignBed)
                && m.objects[i].kind == "Bed"
            {
                beds::assign(m, i, None);
                m.objects[i].medical = !m.objects[i].medical;
            } else if fire_selected && let Some(o) = m.objects.get_mut(i) {
                for action in clicked {
                    if let CareButton::Fire(order) = action {
                        o.fire_order = order;
                    }
                }
            } else if valid {
                let mut clear_bed = false;
                let bed_idx = m
                    .objects
                    .get(i)
                    .and_then(|o| o.person.as_ref())
                    .and_then(|p| beds::assigned_bed(m, p.bed_resident));
                if let Some(mut p) = m.objects[i].person.take() {
                    let part = state.part;
                    for action in clicked {
                        match action {
                            CareButton::Doctor => cycle(&mut p.care.doctor),
                            CareButton::Rest => {
                                cycle(&mut p.care.rest);
                                if p.care.rest == 0 {
                                    clear_bed = true;
                                }
                            }
                            CareButton::Patient => cycle(&mut p.care.patient),
                            CareButton::Rescue => cycle(&mut p.care.rescue),
                            CareButton::Medicine => p.care.medicine = !p.care.medicine,
                            CareButton::Emergency => p.care.emergency_raw = !p.care.emergency_raw,
                            CareButton::Meals => p.meals = p.meals.next(),
                            CareButton::PartBack => {
                                state.part = if state.part <= 2 { 13 } else { state.part - 1 }
                            }
                            CareButton::PartNext => {
                                state.part = if state.part >= 13 { 2 } else { state.part + 1 }
                            }
                            CareButton::Amputate => stage(m, &mut state, i, part, 0),
                            CareButton::Replace => {
                                stage(m, &mut state, i, part, super::medicine::replacement(part))
                            }
                            CareButton::Prosthetic => stage(m, &mut state, i, part, PROSTHETIC),
                            CareButton::Confirm => {
                                if state.staged_for == Some(p.origin)
                                    && let Some((part, implant)) = state.staged
                                    && valid_operation(m, i, part, implant)
                                {
                                    p.care.order = Some((part, implant));
                                    p.replan_if_awake();
                                    state.notice.clear();
                                } else {
                                    state.notice =
                                        "Operation invalid for this body part or patient.".into();
                                }
                                state.staged = None;
                                state.staged_for = None;
                            }
                            CareButton::Cancel => {
                                state.staged = None;
                                state.staged_for = None;
                                p.care.order = None;
                                p.replan_if_awake();
                            }
                            CareButton::UnassignBed => clear_bed = true,
                            CareButton::Fire(_) => {}
                        }
                    }
                    m.objects[i].person = Some(p);
                }
                if clear_bed {
                    if let Some(b) = bed_idx {
                        beds::assign(m, b, None);
                    }
                    if let Some(p) = m.objects[i].person.as_mut() {
                        p.bed = None;
                        p.care.resting = false;
                        p.cancel();
                    }
                }
            }
        }
    }
    if let Ok(mut text) = readouts.single_mut() {
        text.0 = selected.map_or_else(
            || "Select a villager to view health and care.".into(),
            |i| {
                if edit.watch {
                    format!("WATCH Â· READ ONLY\n{}", readout(&town.map, i, state.staged))
                } else if !state.notice.is_empty() {
                    format!(
                        "{}\n\n{}",
                        readout(&town.map, i, state.staged),
                        state.notice
                    )
                } else {
                    readout(&town.map, i, state.staged)
                }
            },
        );
    }
    for (action, interaction, mut text, mut color, mut node) in &mut buttons {
        node.display = if match action {
            CareButton::Fire(_) => fire_selected,
            CareButton::UnassignBed => {
                valid || bed_selected && selected.is_some_and(|i| town.map.objects[i].kind == "Bed")
            }
            _ => valid,
        } {
            Display::Flex
        } else {
            Display::None
        };
        let active = *interaction == Interaction::Hovered || *interaction == Interaction::Pressed;
        color.0 = if edit.watch && !matches!(action, CareButton::PartBack | CareButton::PartNext) {
            PAPER
        } else if active {
            Color::srgb_u8(64, 72, 55)
        } else {
            TILE
        };
        text.0 = match action {
            CareButton::Doctor => selected
                .and_then(|i| town.map.objects.get(i)?.person.as_ref())
                .map_or("Doctor".into(), |p| {
                    format!("Doctor: {}", priority_label(p.care.doctor))
                }),
            CareButton::Rest => selected
                .and_then(|i| town.map.objects.get(i)?.person.as_ref())
                .map_or("Bed rest".into(), |p| {
                    format!("Bed rest: {}", priority_label(p.care.rest))
                }),
            CareButton::Patient => selected
                .and_then(|i| town.map.objects.get(i)?.person.as_ref())
                .map_or("Patient".into(), |p| {
                    format!("Patient: {}", priority_label(p.care.patient))
                }),
            CareButton::Rescue => selected
                .and_then(|i| town.map.objects.get(i)?.person.as_ref())
                .map_or("Rescue".into(), |p| {
                    format!("Rescue: {}", priority_label(p.care.rescue))
                }),
            CareButton::Medicine => selected
                .and_then(|i| town.map.objects.get(i)?.person.as_ref())
                .map_or("Medicine".into(), |p| {
                    if p.care.medicine {
                        "Medicine: On".into()
                    } else {
                        "Medicine: Off".into()
                    }
                }),
            CareButton::Emergency => {
                if selected
                    .and_then(|i| town.map.objects.get(i)?.person.as_ref())
                    .is_some_and(|p| p.care.emergency_raw)
                {
                    "Raw below 10%".into()
                } else {
                    "No override".into()
                }
            }
            CareButton::Meals => selected
                .and_then(|i| town.map.objects.get(i)?.person.as_ref())
                .map_or("Meals".into(), |p| format!("Meals: {}", p.meals.label())),
            CareButton::PartBack => format!("â—€ {}", crate::health::LABEL[state.part.clamp(2, 13)]),
            CareButton::PartNext => format!("{} â–¶", crate::health::LABEL[state.part.clamp(2, 13)]),
            CareButton::Amputate => "Stage amputation".into(),
            CareButton::Replace => "Stage limb".into(),
            CareButton::Prosthetic => "Stage prosthetic".into(),
            CareButton::Confirm => {
                if state.staged.is_some() {
                    "Confirm operation".into()
                } else {
                    "No operation staged".into()
                }
            }
            CareButton::Cancel => "Cancel operation".into(),
            CareButton::UnassignBed if bed_selected => {
                if town.map.objects[selected.unwrap()].medical {
                    "Use as personal bed".into()
                } else {
                    "Reserve for patients".into()
                }
            }
            CareButton::UnassignBed => "Unassign bed".into(),
            CareButton::Fire(1) => "Douse fire".into(),
            CareButton::Fire(2) => "Refuel fire".into(),
            CareButton::Fire(_) => "Relight fire".into(),
        };
    }
}

fn valid_operation(m: &Map, i: usize, part: usize, implant: usize) -> bool {
    if !(2..=13).contains(&part) {
        return false;
    }
    let Some(mut v) = m
        .objects
        .get(i)
        .and_then(|o| o.injuries.as_ref())
        .map(|v| (**v).clone())
    else {
        return false;
    };
    clinical::operate(&mut v, super::medicine::operation(part, implant)).is_ok()
}

fn stage(m: &Map, state: &mut UiState, i: usize, part: usize, implant: usize) {
    if valid_operation(m, i, part, implant) {
        state.staged = Some((part, implant));
        state.staged_for = state.selected_key;
        state.notice.clear();
    } else {
        state.staged = None;
        state.staged_for = None;
        state.notice =
            "Cannot stage: part is healthy, already missing, or implant does not fit.".into();
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(Update, update);
}
