use bevy::{
    ecs::system::SystemParam,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
    time::{Real, TimeUpdateStrategy},
    ui::FocusPolicy,
};

pub(crate) const READY_FILE: &str = "replay-ready";

#[derive(Resource, PartialEq, Eq)]
pub(crate) enum State {
    Automated,
    Playing,
    Handoff,
    Exploring,
}

pub(crate) fn install(app: &mut App) {
    let watch = std::env::args().any(|arg| arg == "--watch-replay");
    app.insert_resource(if watch {
        State::Playing
    } else {
        State::Automated
    });
    if watch {
        app.add_systems(Startup, title)
            .add_systems(
                Last,
                handoff.run_if(|state: Res<State>| *state == State::Handoff),
            )
            .add_systems(Update, hide_notice);
        if std::env::args().any(|arg| arg == "--replay-handoff-review") {
            app.add_systems(
                PreUpdate,
                verify_handoff
                    .after(bevy::input::InputSystem)
                    .before(bevy::ui::UiSystem::Focus)
                    .run_if(|state: Res<State>| *state == State::Exploring),
            );
        }
    }
}

pub(crate) fn scripted(state: Res<State>) -> bool {
    matches!(*state, State::Automated | State::Playing)
}

/// Script completion stays separate from quitting or closing a replay window.
#[derive(SystemParam)]
pub(crate) struct Finish<'w> {
    state: ResMut<'w, State>,
    exit: EventWriter<'w, AppExit>,
}

impl Finish<'_> {
    pub(crate) fn complete(&mut self) {
        if *self.state == State::Playing {
            *self.state = State::Handoff;
        } else if *self.state == State::Automated {
            self.exit.write(AppExit::Success);
        }
    }
}

fn title(mut window: Single<&mut Window>) {
    window.title = "Hearth / Replay playing".into();
}

#[derive(Component)]
struct ExploreNotice(Timer);

fn handoff(
    mut commands: Commands,
    mut state: ResMut<State>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    mut motion: ResMut<AccumulatedMouseMotion>,
    mut scroll: ResMut<AccumulatedMouseScroll>,
    mut real: ResMut<Time<Real>>,
    mut timing: ResMut<TimeUpdateStrategy>,
    mut window: Single<&mut Window>,
    mut yard: ResMut<crate::Yard>,
) {
    keys.reset_all();
    buttons.reset_all();
    motion.delta = Vec2::ZERO;
    scroll.delta = Vec2::ZERO;
    yard.scripted = None;
    // Reset the wall clock while keeping the virtual time used by this scene.
    *real = Time::default();
    *timing = TimeUpdateStrategy::Automatic;
    window.title = "Hearth / Replay complete / Explore".into();
    *state = State::Exploring;
    if let Err(err) = std::fs::write(READY_FILE, b"ready\n") {
        warn!("Could not write replay completion status: {err}");
    }

    commands
        .spawn((
            ExploreNotice(Timer::from_seconds(7., TimerMode::Once)),
            GlobalZIndex(1100),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.),
                bottom: Val::Px(120.),
                justify_content: JustifyContent::Center,
                ..default()
            },
            FocusPolicy::Pass,
        ))
        .with_child((
            Node {
                padding: UiRect::axes(Val::Px(14.), Val::Px(8.)),
                ..default()
            },
            BorderRadius::all(Val::Px(5.)),
            BackgroundColor(Color::srgba_u8(23, 29, 27, 245)),
            Text::new("Replay complete. You have control."),
            TextFont::from_font_size(17.),
            TextColor(Color::srgb_u8(240, 232, 215)),
            FocusPolicy::Pass,
        ));
}

fn hide_notice(
    mut commands: Commands,
    time: Res<Time>,
    mut notices: Query<(Entity, &mut ExploreNotice)>,
) {
    for (entity, mut notice) in &mut notices {
        if notice.0.tick(time.delta()).finished() {
            commands.entity(entity).despawn();
        }
    }
}

// Only enabled by the focused Tests menu integration replay.
fn verify_handoff(
    mut frame: Local<u8>,
    mut start: Local<Vec3>,
    edit: Res<crate::editor::Edit>,
    town: Res<crate::town::Town>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    timing: Res<TimeUpdateStrategy>,
    mut window: Single<&mut Window>,
    mut exit: EventWriter<AppExit>,
) {
    *frame += 1;
    match *frame {
        1 => {
            assert!(matches!(*timing, TimeUpdateStrategy::Automatic));
            assert_eq!(keys.get_pressed().count(), 0);
            assert_eq!(mouse.get_pressed().count(), 0);
            *start = edit.focus;
            window.bypass_change_detection().focused = true;
            keys.press(KeyCode::KeyW);
        }
        16 => {
            keys.release(KeyCode::KeyW);
            assert!(
                edit.focus.distance(*start) > 0.05,
                "Replay camera did not move after handoff"
            );
            window
                .bypass_change_detection()
                .set_cursor_position(Some(Vec2::new(1232., 757.)));
            mouse.press(MouseButton::Left);
        }
        17 => mouse.release(MouseButton::Left),
        24 => {
            assert_eq!(
                town.map.colony.speed, 1,
                "Replay speed control did not respond after handoff"
            );
            eprintln!("REPLAY EXPLORATION PASSED");
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
