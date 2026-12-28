use super::*;
use health::Bleed;
#[derive(Clone, Copy)]
pub struct Action {
    pub joint: usize,
    pub normal: Vec3,
    pub at: Vec3,
    pub pull: bool,
    pub stitch: bool,
    kind: town_health::Injury,
    pub progress: f32,
    wound: Entity,
    hp: i32,
    quick: bool,
    collector: usize,
    offset: f32,
    start: Vec3,
}
impl Action {
    pub fn allows_walking(self) -> bool {
        !self.pull && !self.stitch && self.kind != town_health::Injury::Fracture
    }

    fn duration(self) -> f32 {
        if self.pull {
            0.65
        } else if self.stitch {
            3.
        } else if self.kind == town_health::Injury::Fracture {
            2.
        } else {
            1.2
        }
    }

    fn verb(self) -> &'static str {
        if self.pull {
            "Pulling arrow"
        } else if self.stitch {
            "Stitching"
        } else if self.kind == town_health::Injury::Fracture {
            "Splinting"
        } else {
            "Bandaging"
        }
    }
    pub fn status(self) -> String {
        let count = (self.progress * 14.) as usize;
        format!(
            "{}  {}   {}  [{}{}]  {:.1}s",
            self.verb(),
            self.kind.name(),
            health::LABEL[self.joint],
            "=".repeat(count),
            " ".repeat(14 - count),
            self.duration() * (1. - self.progress)
        )
    }
}
#[derive(Default)]
pub struct Care {
    pub capture: bool,

    scroll: f32,
    pub actions: [Option<Action>; 2],
    pub retreat: f32,
    cooldown: f32,

    pub interrupted: [f32; 2],

    pub mending: [f32; 2],
}
impl Yard {
    pub fn note(&mut self, s: &'static str) {
        self.care_note = s;
        self.note_time = 1.65;
    }
}
fn begin(y: &mut Yard, id: Entity, w: &Bleed) {
    let owner = w.owner;
    if owner >= y.care.actions.len() || !y.f[owner].active {
        return;
    }
    let pull = w.arrow.is_some();
    let stitch = !pull && w.needs_stitch();
    let f = &mut y.f[owner];
    if f.hp <= 0
        || f.step > 0.5
        || w.treated
        || w.kind==town_health::Injury::Bruise
        || !eligible(w, f)
        || y.care.actions[owner].is_some()
    {
        return;
    }
    if owner == 0 {
        y.aiming = false;
        y.target = None;
    }
    f.swing = 0.;
    f.charge = 0.;
    f.guard = 0.;
    let action = Action {
        joint: w.joint,
        normal: w.normal,
        at: w.at,
        pull,
        stitch,
        kind: w.kind,
        progress: 0.,
        wound: id,
        hp: f.hp,
        quick: owner == 0 && !y.inventory,
        collector: if y.inventory && !y.live { 0 } else { owner },
        offset: 0.,
        start: f.p,
    };
    if !action.allows_walking() {
        f.v = Vec3::ZERO;
    }
    y.care.actions[owner] = Some(action);
    y.care.interrupted[owner] = 0.;
}

pub const BANDAGE: usize = 4;

pub fn controls(
    motion: Res<bevy::input::mouse::AccumulatedMouseMotion>,
    time: Res<Time>,
    mut yard: ResMut<Yard>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    wheel: Res<AccumulatedMouseScroll>,

    wounds: Query<(Entity, &Bleed)>,
) {
    let y = &mut *yard;
    if mouse.pressed(MouseButton::Middle) {
        y.orbit -= motion.delta.x * 0.008;
    }
    let clicked = mouse.just_pressed(MouseButton::Left);
    let number = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
    ]
    .iter()
    .position(|key| keys.just_pressed(*key));
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    let step = if alt {
        let unit = match wheel.unit {
            bevy::input::mouse::MouseScrollUnit::Line => 1.,
            bevy::input::mouse::MouseScrollUnit::Pixel => 42.,
        };
        y.care.scroll += wheel.delta.y / unit;
        let steps = y.care.scroll.trunc();
        y.care.scroll -= steps;
        steps as i32
    } else {
        y.care.scroll = 0.;
        0
    };
    let scrolled = (step != 0).then(|| (y.selected as i32 - step).rem_euclid(5) as usize);
    if let Some(slot) = number.or(scrolled) {
        y.select(slot);
    }
    if clicked
        && !y.care.capture
        && y.f[0].weapon == BANDAGE
        && !keys.just_pressed(KeyCode::KeyH)
        && let Some((id, w)) = wounds
            .iter()
            .filter(|(_, w)| w.owner == 0 && eligible(w, &y.f[0]))
            .max_by(|(_, a), (_, b)| a.rate().total_cmp(&b.rate()))
    {
        begin(y, id, &w);
    }
    let dt = time.delta_secs();
    y.note_time -= dt;
    if y.note_time <= 0. {
        y.care_note = "";
    }
    if !y.inventory {
        y.zoom_health = 0.;
    } else {
        let goal = if y.health_tab { 1. } else { 0. };
        y.zoom_health += (goal - y.zoom_health) * (1. - (-16. * dt).exp());
        if (y.zoom_health - goal).abs() < 0.002 {
            y.zoom_health = goal;
        }
    }
    if y.inventory && y.health_tab && keys.just_pressed(KeyCode::Enter) {
        if let Some((id, w)) = wounds
            .iter()
            .filter(|(_, w)| {
                (w.owner == 0 || (w.owner == 1 && !y.live)) && eligible(w, &y.f[w.owner])
            })
            .min_by_key(|(_, w)| (w.owner, w.kind==town_health::Injury::Fracture))
        {
            begin(y, id, w);
            y.inventory = false;
        }
    }
}

fn eligible(w: &Bleed, f: &Fighter) -> bool {
    if w.treated || w.kind==town_health::Injury::Bruise {
        return false;
    }
    let bandage = f.bandages > 0 || f.packed_count(BANDAGE) > 0;
    if w.kind == town_health::Injury::Fracture {
        bandage
            && (f.wood[inventory::STICK - inventory::LOG] > 0
                || f.packed_count(inventory::STICK) > 0)
    } else {
        w.arrow.is_some() || w.needs_stitch() || bandage
    }
}

pub fn targeted(mut yard: ResMut<Yard>, wounds: Query<(Entity, &Bleed)>) {
    let y = &mut *yard;
    let arrow = y.pull_request.take();
    let joint = y.dress_request.take();
    if !y.inventory || !y.health_tab {
        return;
    }
    if let Some(a) = y.care.actions[0] {
        y.note(a.verb());
        return;
    }
    if let Some(id) = arrow {
        if let Some((e, w)) = wounds
            .iter()
            .find(|(_, w)| w.owner == 0 && !w.treated && w.arrow == Some(id))
        {
            begin(y, e, w);
        }
    } else if let Some(j) = joint {
        let mut open = wounds
            .iter()
            .filter(|(_, w)| w.owner == 0 && !w.treated && w.joint == j);
        if let Some((e, w)) = open
            .clone()
            .filter(|(_, w)| w.arrow.is_none())
            .max_by(|(_, a), (_, b)| a.rate().total_cmp(&b.rate()))
        {
            if w.kind==town_health::Injury::Bruise {
                y.note("Minor injury will heal on its own");
            } else if eligible(w, &y.f[0]) {
                begin(y, e, w);
            } else if w.kind == town_health::Injury::Fracture {
                y.note("Splint needs a stick and a bandage");
            } else {
                y.note("No bandages left");
            }
        } else if open.next().is_some() {
            y.note("Pull the arrow first");
        } else {
            y.note("No open wound here");
        }
    } else if y.pending_dress {
        y.note("Drop onto an injured limb");
    } else if y.note_time <= 0.
        && let Some(joint) = y.hover_part
        && let Some((_, w)) = wounds
            .iter()
            .filter(|(_, w)| w.owner == 0 && w.joint == joint && !w.treated)
            .max_by(|(_, a), (_, b)| a.rate().total_cmp(&b.rate()))
    {
        y.care_note = if w.needs_stitch() && w.arrow.is_none() {
            "Deep wound - stitch before bandaging"
        } else {
            w.kind.name()
        };
    }
}
pub fn tick(
    mut c: Commands,
    mut yard: ResMut<Yard>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wounds: Query<(Entity, &mut Bleed)>,
    mut arrows: Query<&mut Transform, With<archery::Embedded>>,
) {
    use KeyCode::*;
    let y = &mut *yard;
    let dt = time.delta_secs().min(0.05);
    let over = y.over();
    y.care.cooldown = (y.care.cooldown - dt).max(0.);
    for i in 0..2 {
        y.care.interrupted[i] = (y.care.interrupted[i] - dt).max(0.);
        if y.care.mending[i] > 0. && y.f[i].loss == 0. && !over {
            let prev = y.care.mending[i].ceil() as i32;
            y.care.mending[i] = (y.care.mending[i] - dt).max(0.);
            if (y.care.mending[i].ceil() as i32) < prev {
                y.f[i].hp = (y.f[i].hp + 1).min(100);
            }
        }
        let Some(mut a) = y.care.actions[i] else {
            continue;
        };
        let Ok((_, mut w)) = wounds.get_mut(a.wound) else {
            y.care.actions[i] = None;
            continue;
        };
        let cancel = over
            || (a.quick && y.f[0].weapon != BANDAGE)
            || y.f[i].hp < a.hp
            || (i == 0
                && (keys.any_pressed([Space, KeyK])
                    || (!a.allows_walking()
                        && (keys.any_pressed([
                            KeyW, KeyA, KeyS, KeyD, ArrowLeft, ArrowRight, ArrowUp, ArrowDown,
                        ]) || y.f[i].p.distance_squared(a.start) > 0.01))
                    || (keys.just_pressed(KeyH) && !y.inventory)
                    || mouse.just_pressed(MouseButton::Right)));
        a.progress = (a.progress + dt / a.duration()).min(1.);
        if let Some(e) = w.arrow
            && let Ok(mut tr) = arrows.get_mut(e)
        {
            let t = ((a.progress - 0.45) / 0.41).clamp(0., 1.);
            let next = if cancel {
                0.
            } else {
                0.26 * t * t * (3. - 2. * t)
            };
            tr.translation += a.normal * (next - a.offset);
            a.offset = next;
        }
        if cancel {
            y.care.interrupted[i] = 1.1;
            if i == 0 {
                y.note("Interrupted");
            }
            if i == 1 {
                y.care.cooldown = 2.;
            }
            y.care.actions[i] = None;
        } else if a.progress >= 1. {
            if let Some(e) = w.arrow.take() {
                if y.f[a.collector].receive(inventory::ARROWS, 1, None) {
                    c.entity(e).try_despawn();
                    if i == 0 {
                        y.note("Arrow recovered");
                    }
                } else {
                    c.entity(e)
                        .remove::<ChildOf>()
                        .insert(Transform::from_translation(
                            y.f[i].p + vec3(0.25, 0.04, 0.42),
                        ));
                    if i == 0 {
                        y.note("Backpack full - arrow dropped");
                    }
                }
                if a.quick && eligible(&w, &y.f[i]) {
                    y.care.actions[i] = Some(Action {
                        pull: false,
                        stitch: w.needs_stitch(),
                        progress: 0.,
                        offset: 0.,
                        start: y.f[i].p,
                        ..a
                    });
                    continue;
                }
            } else if a.stitch && w.needs_stitch() {
                w.stitched = true;
                if i == 0 {
                    y.note("Stitched - bandage the wound");
                }
                if a.quick && y.f[i].bandages > 0 {
                    y.care.actions[i] = Some(Action {
                        stitch: false,
                        progress: 0.,
                        ..a
                    });
                    continue;
                }
            } else if w.kind == town_health::Injury::Fracture {
                if town_health::splint(&mut y.f[i]) {
                    w.treated = true;
                    if i == 0 {
                        y.sync_hand();
                        y.note("Splint fitted");
                    }
                } else if i == 0 {
                    y.note("Splint needs a stick and a bandage");
                }
            } else if !w.needs_stitch() && y.f[i].carried(&[BANDAGE]).is_some() {
                w.treated = true;
                if i == 0 {
                    y.sync_hand();
                }
                y.f[i].parts[w.joint] = (y.f[i].parts[w.joint] + 8).min(health::MAX[w.joint]);
                if i == 0 {
                    y.note("Wound dressed");
                }
                y.f[i].hp = (y.f[i].hp + 8).min(100);
                y.care.mending[i] = 6.;
                if i == 1 {
                    y.care.cooldown = 3.;
                }
            }
            y.care.actions[i] = None;
        } else {
            y.care.actions[i] = Some(a);
        }
    }
    let bot = y.f[1].clone();
    if !y.live
        || !bot.active
        || over
        || y.care.actions[1].is_some()
        || y.care.cooldown > 0.
        || bot.swing > 0.
        || bot.hurt > 0.
        || bot.attacks == 0 && y.clock < 2.
    {
        y.care.retreat = 0.;
        return;
    }
    // Finish an exposed wound before starting another extraction.
    let choice = wounds
        .iter()
        .filter(|(_, w)| w.owner == 1 && eligible(w, &bot)
            && (w.kind!=town_health::Injury::Cut || w.recovery>=10. || bot.blood<65. || bot.loss>=0.5))
        .max_by(|(_, a), (_, b)| {
            (a.rate() > 0.)
                .cmp(&(b.rate() > 0.))
                .then(a.arrow.is_none().cmp(&b.arrow.is_none()))
                .then(a.rate().total_cmp(&b.rate()))
        });
    if let Some((id, w)) = choice {
        if bot.p.distance(y.f[0].p) < 3.2 && y.care.retreat < 1.65 {
            y.care.retreat += dt;
        } else {
            y.care.retreat = 0.;
            begin(y, id, &w);
        }
    } else {
        y.care.retreat = 0.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn fracture_uses_one_stick_and_bandage_after_stationary_application() {
        let mut app = App::new();
        let mut y = Yard::default();
        y.inventory = true;
        y.health_tab = true;
        assert!(y.f[0].receive(inventory::STICK,2,Some(19)));
        let bandages = y.f[0].bandages;
        let sticks = y.f[0].wood[inventory::STICK - inventory::LOG];
        assert_eq!(sticks, 2);
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(50));
        app.insert_resource(y)
            .insert_resource(time)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, (targeted, tick).chain());
        let id = app
            .world_mut()
            .spawn(Bleed {
                bone: Entity::PLACEHOLDER,
                at: Vec3::ZERO,
                owner: 0,
                joint: 9,
                arrow: None,
                treated: false,
                normal: Vec3::Z,
                timer: 0.,
                intensity: 0.,
                kind: town_health::Injury::Fracture,
                stitched: false,
                recovery: 0.,
            })
            .id();
        app.world_mut().resource_mut::<Yard>().dress_request = Some(9);
        app.update();
        let action = app.world().resource::<Yard>().care.actions[0].unwrap();
        assert!(!action.allows_walking());
        let start = app.world().resource::<Yard>().f[0].p;
        app.world_mut().resource_mut::<Yard>().f[0].p += Vec3::X;
        app.update();
        assert!(app.world().resource::<Yard>().care.actions[0].is_none());
        {
            let mut y = app.world_mut().resource_mut::<Yard>();
            assert_eq!(y.f[0].bandages, bandages);
            assert_eq!(y.f[0].wood[inventory::STICK - inventory::LOG], sticks);
            y.f[0].p = start;
            y.dress_request = Some(9);
        }
        for _ in 0..42 {
            app.update();
        }
        let y = app.world().resource::<Yard>();
        assert_eq!(y.f[0].bandages, bandages - 1);
        assert_eq!(y.f[0].wood[inventory::STICK - inventory::LOG], sticks - 1);
        let w = app.world().get::<Bleed>(id).unwrap();
        assert!(w.treated);
        assert_eq!(w.rate(), 0.);
    }

    #[test]
    fn deep_yard_wound_requires_stitch_then_dressing() {
        let mut app = App::new();
        let mut y = Yard::default();
        y.inventory = true;
        y.health_tab = true;
        y.f[0].wound(3, 24.);
        let reserve = y.f[0].bandages;
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(50));
        app.insert_resource(y)
            .insert_resource(time)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, (targeted, tick).chain());
        let id = app
            .world_mut()
            .spawn(Bleed {
                bone: Entity::PLACEHOLDER,
                at: Vec3::ZERO,
                owner: 0,
                joint: 3,
                arrow: None,
                treated: false,
                normal: Vec3::Z,
                timer: 0.,
                intensity: 0.75,
                kind: town_health::Injury::Deep,
                stitched: false,
                recovery: 0.,
            })
            .id();
        let initial_loss = app.world().get::<Bleed>(id).unwrap().rate();
        app.world_mut().resource_mut::<Yard>().dress_request = Some(3);
        app.update();
        assert!(
            app.world().resource::<Yard>().care.actions[0]
                .unwrap()
                .stitch
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        app.update();
        assert!(app.world().resource::<Yard>().care.actions[0].is_none());
        assert!(!app.world().get::<Bleed>(id).unwrap().stitched);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyW);
        app.world_mut().resource_mut::<Yard>().dress_request = Some(3);
        for _ in 0..62 {
            app.update();
        }
        let wound = app.world().get::<Bleed>(id).unwrap();
        assert!(wound.stitched && !wound.treated);
        assert!(wound.rate() > 0. && wound.rate() < initial_loss);
        assert_eq!(app.world().resource::<Yard>().f[0].bandages, reserve);
        app.world_mut().resource_mut::<Yard>().dress_request = Some(3);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        for _ in 0..25 {
            app.update();
        }
        let wound = app.world().get::<Bleed>(id).unwrap();
        assert!(wound.treated);
        assert_eq!(wound.rate(), 0.);
        assert_eq!(app.world().resource::<Yard>().f[0].bandages, reserve - 1);
    }
}
