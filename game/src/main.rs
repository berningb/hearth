#![windows_subsystem = "windows"]
use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*};
use std::f32::consts::*;
#[path = "combat/archery.rs"]
mod archery;
#[path = "visuals/art/mod.rs"]
mod art;
#[path = "editor/build/care.rs"]
mod care;
#[path = "editor/build/construction.rs"]
mod construction;
mod editor;
#[path = "combat/fortify.rs"]
mod fortify;
#[path = "combat/health.rs"]
mod health;
#[path = "combat/hit.rs"]
mod hit;
#[path = "ui/hud/mod.rs"]
mod hud;
#[path = "items/inventory/mod.rs"]
mod inventory;
#[path = "editor/build/carry.rs"]
mod carry;
#[path = "editor/build/item_actions.rs"]
mod items;
#[path = "combat/melee.rs"]
mod melee;
#[path = "ui/menu/mod.rs"]
mod menu;
#[path = "editor/replay/playback.rs"]
mod replay_playback;
#[path = "content/library/mod.rs"]
mod library;
#[path = "visuals/animation/mod.rs"]
mod pose;
#[path = "combat/stash.rs"]
mod stash;
#[path = "editor/replay/frame_stats.rs"]
mod frame_stats;
#[path = "world/map.rs"]
mod town;
#[path = "world/fog.rs"]
mod town_fog;
#[path = "world/rooms.rs"]
mod town_rooms;
#[path = "world/buildings.rs"]
mod town_buildings;
#[path = "editor/build/timed_action.rs"]
mod timed_action;
#[path = "colony/settlement/mod.rs"]
mod settlement;
#[path = "ui/settlement_ui/mod.rs"]
mod settlement_ui;
#[path = "colony/mod.rs"]
mod town_colony;
#[path = "entities/fauna/mod.rs"]
mod town_fauna;
#[path = "entities/player/species.rs"]
mod town_species;
#[path = "colony/jobs/harvest.rs"]
mod town_harvest;
#[path = "entities/fauna/art/mod.rs"]
mod town_fauna_art;
#[path = "colony/storage.rs"]
mod town_storage;
use hearth_rendering::town_glow;
#[path = "ui/interface/icons.rs"]
mod town_icons;
#[path = "content/workshop/mod.rs"]
mod workshop;
#[path = "content/workshop/vault.rs"]
mod vault;
#[path = "content/workshop/templates.rs"]
mod templates;
#[path = "content/workshop/capabilities.rs"]
mod capabilities;
#[path = "entities/wildlife/breeze.rs"]
mod breeze;
#[path = "entities/wildlife/ecology.rs"]
mod ecology;
#[path = "world/land.rs"]
mod town_land;
#[path = "entities/wildlife/fish/mod.rs"]
mod town_fish;
#[path = "world/light.rs"]
mod town_light;
#[path = "world/maps.rs"]
mod town_maps;
#[path = "colony/pack.rs"]
mod town_pack;
#[path = "colony/health.rs"]
mod town_health;
#[path = "world/smoke.rs"]
mod town_smoke;
#[path = "world/fire.rs"]
mod town_fire;
#[path = "ui/interface/mod.rs"]
mod town_ui;
#[path = "world/weather.rs"]
mod town_weather;
#[path = "editor/replay/viewer.rs"]
mod viewer;
#[path = "combat/waves.rs"]
mod waves;
const COUNT: usize = 10;
#[derive(Clone)]
struct Fighter {
    active: bool,
    fall: f32,
    crawl: f32,
    durability: [u8; 5],
    garment_water: [u8;5],
    fish_slots: std::collections::BTreeMap<usize, town_fish::FishStats>,
    pack_wear: Vec<u8>,
    variant: usize,
    p: Vec3,
    yaw: f32,
    v: Vec3,
    phase: f32,
    hp: i32,
    blood: f32,
    loss: f32,
    bag: Vec<Option<usize>>,
    hand_home: usize,
    town_pockets: bool,
    arrows: u16,
    wood: [u16; 3],
    rocks:u16,
    pack:Option<carry::Pack>,
    waist:Option<carry::Pack>,
    favorites:u64,
    favorites_high: u64,
    food: [u16;3],
    berries: u16,
    blueberries: u16,
    blackberries: u16,
    bone_dust: u16,
    eggs:u16, nests:u16, leaves:u16,
    seeds: [u16; inventory::SEEDS.len()],
    flour: u16,
    bread: u16,
    cooked_meat: u16,
    fibers: [u16; 2],
    bones: u16,
    bandages: u8,
    portable_stacks: std::collections::BTreeMap<usize, u16>,
    bait: u16,
    parts: [i32; 14],
    fractures: [f32; 14],
    last: Option<(usize, i32)>,
    charge: f32,
    attacks: usize,
    gear: u8,
    weapon: usize,
    swing: f32,
    guard: f32,
    hurt: f32,
    wait: f32,
    step: f32,
}
impl Fighter {
    fn new(x: f32) -> Self {
        Self {
            active: true,
            fall: 0.,
            crawl: 0.,
            durability: if x < 0. { [3; 5] } else { [0, 0, 3, 3, 0] },
            garment_water:[0;5],
            fish_slots: default(),
            pack_wear: vec![0; 26],
            variant: 0,
            p: vec3(x, 0., 0.),
            yaw: if x < 0. { 0.48 } else { -1.2 },
            v: Vec3::ZERO,
            phase: 0.,
            hp: 100,
            blood: 100.,
            loss: 0.,
            bag: inventory::starter(),
            hand_home: 1,
            town_pockets: false,
            arrows: 12,
            wood: [0; 3],
            rocks:0,
            pack:None,
            waist:None,
            favorites:0,
            favorites_high: 0,
            food:[0;3],
            berries: 0,
            blueberries: 0,
            blackberries: 0,
            bone_dust: 0,
            eggs:0,nests:0,leaves:0,
            seeds: [0; inventory::SEEDS.len()],
            flour: 0,
            bread: 0,
            cooked_meat: 0,
            fibers: [0; 2],
            bones: 0,
            bandages: 8,
            portable_stacks: default(),
            bait: 0,
            parts: health::MAX,
            fractures: [0.; 14],
            last: None,
            charge: 0.,
            attacks: 0,
            gear: if x < 0. { 31 } else { 12 },
            weapon: if x < 0. { 1 } else { 0 },
            swing: 0.,
            guard: 0.,
            hurt: 0.,
            wait: if x < 0. { 0. } else { 1. },
            step: 0.,
        }
    }
    fn dir(&self) -> Vec3 {
        vec3(self.yaw.sin(), 0., self.yaw.cos())
    }
    fn face(&mut self, d: Vec3, dt: f32) {
        if d.length_squared() < 0.001 {
            return;
        }
        let a = d.x.atan2(d.z) - self.yaw;
        self.yaw += a.sin().atan2(a.cos()) * (1. - (-dt * 23.).exp());
    }
}
#[derive(Resource)]
struct Yard {
    open_bag: Option<usize>,
    parent_focus: usize,
    left_selected: bool,
    bag_focus:usize, pocket_page:usize,
    inspected: usize,
    selected: usize,
    drag: Option<usize>,
    health_tab: bool,
    needs_tab: bool,
    bio_tab: bool,
    zoom_health: f32,
    hover_arrow: Option<Entity>,
    pull_request: Option<Entity>,
    dress_request: Option<usize>,
    pending_dress: bool,
    auto_dress: bool,
    quick_dress: bool,
    care_note: &'static str,
    note_time: f32,
    hover_part: Option<usize>,
    nearby: Vec<inventory::Nearby>,
    claim: Option<inventory::Claim>,
    crates: inventory::Storage,
    fort: fortify::Fort,
    loot_prompt: bool,
    armor_timer: f32,
    armor_notice: String,
    pickup_item: Option<usize>,
    inventory: bool,
    pickup: bool,
    care: care::Care,
    f: [Fighter; COUNT],
    waves: waves::Waves,
    live: bool,
    zoom: f32,
    clock: f32,
    flash: f32,
    from: Vec3,
    to: Vec3,
    reset_in: f32,
    clear_arrows: bool,
    blocked: bool,
    orbit: f32,
    aiming: bool,
    bearing: Vec3,
    shot: Option<archery::Flight>,
    enemy_shot: Option<archery::Flight>,
    target: Option<archery::Target>,
    scripted: Option<Vec3>,
}
impl Default for Yard {
    fn default() -> Self {
        Self {
            inspected: 1,open_bag:None,parent_focus:0,left_selected:false,bag_focus:0,pocket_page:0,
            selected: 1,
            drag: None,
            health_tab: false,
            needs_tab: false,
            bio_tab: false,
            zoom_health: 0.,
            hover_arrow: None,
            pull_request: None,
            dress_request: None,
            pending_dress: false,
            auto_dress: false,
            quick_dress: false,
            care_note: "",
            note_time: 0.,
            hover_part: None,
            nearby: vec![],
            claim: None,
            crates: default(),
            fort: fortify::Fort::arena(),
            loot_prompt: false,
            armor_timer: 0.,
            armor_notice: String::new(),
            pickup_item: None,
            inventory: false,
            pickup: false,
            care: default(),
            f: waves::roster(),
            waves: default(),
            live: false,
            zoom: 5.6,
            clock: 0.,
            flash: 0.,
            from: Vec3::ZERO,
            to: Vec3::ZERO,
            reset_in: 0.,
            clear_arrows: false,
            blocked: false,
            orbit: 0.,
            aiming: false,
            bearing: Vec3::Z,
            shot: None,
            enemy_shot: None,
            target: None,
            scripted: None,
        }
    }
}
impl Yard {
    fn change_mode(&mut self, waves: bool) {
        let old = self.f[0].clone();
        let pos = old.p;
        *self = Yard {
            zoom: self.zoom,
            orbit: self.orbit,
            selected: self.selected,
            crates: std::mem::take(&mut self.crates),
            fort: std::mem::take(&mut self.fort),
            clear_arrows: true,
            ..default()
        };
        stash::restore_inventory(&mut self.f[0], &old);
        self.f[0].p = pos;
        if waves {
            self.start_waves();
        }
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--defense-check") {
        if let Err(reason) = town_colony::watch::check() {
            eprintln!("{reason}");
            std::process::exit(1);
        }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--watch-slot") {
        if let Err(reason) = town_colony::watch::slot_sample() {
            eprintln!("{reason}");
            std::process::exit(1);
        }
        return;
    }
    if std::env::args().nth(1).as_deref()==Some("--watch-days"){
        if let Err(reason)=town_colony::watch::headless(){
            eprintln!("{reason}");
            std::process::exit(1);
        }
        return;
    }
    let mut app = App::new();
    replay_playback::install(&mut app);
    vault::install(&mut app);
    let testing = std::env::args().any(|a| a.starts_with("--test-") || a.starts_with("--record-"));
    let mut yard = Yard::default();
    let saved = stash::Save::load(&mut yard, testing);
    app.insert_resource(saved)
        .insert_resource(yard)
        .insert_resource(menu::Menu::new(
            (!testing && !editor::starts_in_game())
                || std::env::args().any(|a| a == "--test-menu" || (a == "--test-town" && !std::env::args().any(|v| matches!(v.as_str(), "--privy-review" | "--fire-review" | "--settlement-review" | "--eel-review" | "--stride-review" | "--fishing-review")))),
        ));
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Hearth".into(),
            resolution: if testing && std::env::args().any(|a| a == "--small") {
                (800_f32, 540_f32).into()
            } else {
                (1280_f32, 780_f32).into()
            },
            ..default()
        }),
        ..default()
    }))
    .insert_resource(bevy::winit::WinitSettings {
        focused_mode: bevy::winit::UpdateMode::Continuous,
        unfocused_mode: if testing {
            bevy::winit::UpdateMode::Continuous
        } else {
            bevy::winit::UpdateMode::reactive_low_power(std::time::Duration::from_millis(100))
        },
    })
    .add_systems(Startup, menu::setup)
    .add_systems(Update, (menu::animate_landscape, menu::show_bindings))
    .add_systems(PreUpdate, menu::input.after(bevy::ui::UiSystem::Focus))
    .add_systems(Last, stash::autosave)
    .add_systems(Startup, (art::setup, hud::setup))
    .add_systems(
        Update,
        (
            inventory::input::<false>,
            fortify::input,
            care::controls,
            play,
            waves::tick,
            fortify::resolve,
            pose::animate,
            archery::tackle,
            health::bleed,
            (health::particles,health::corpse_pools).chain(),
            archery::advance,
            care::tick,
            inventory::recover,
            archery::projectile,
            art::armor_wear,
            art::cutaway,
            hud::update,
            hud::update_slots,
        )
            .chain()
            .run_if(menu::playing),
    );
    if std::env::args().any(|x| x == "--record-bow") {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ))
        .add_systems(Update, archery::preview.before(inventory::input::<false>));
    } else if std::env::args().any(|x| x == "--record-yard") {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ))
        .add_systems(Update, record.before(inventory::input::<false>));
    } else if std::env::args().any(|x| x == "--test-yard") {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ))
        .add_systems(Update, review.before(inventory::input::<false>).run_if(replay_playback::scripted));
    }
    if std::env::args().any(|a| a == "--arena-review" || a == "--workspace-review") {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ));
    }
    if std::env::args().any(|a| a == "--test-menu") {
        app.add_systems(
            PreUpdate,
            menu::check
                .after(bevy::input::InputSystem)
                .before(bevy::ui::UiSystem::Focus)
                .before(menu::input)
                .run_if(replay_playback::scripted),
        );
    }
    viewer::install(&mut app);
    editor::install(&mut app);
    settlement_ui::install(&mut app);
    town_pack::install(&mut app);
    town_icons::install(&mut app);
    town_weather::install(&mut app);
    town_smoke::install(&mut app);
    town_fire::install(&mut app);
    app.add_systems(PostUpdate, care::targeted);
    app.add_systems(PostStartup, inventory::fonts)
       .add_systems(Update, library::fonts);
    if !testing { app.add_systems(Last, frame_stats::sample); }
    app.run();
    if let Err(err) = editor::finish_save(true) {
        eprintln!("Autosave failed on exit: {err}");
    }
}
fn play(
    mut commands: Commands,
    mut y: ResMut<Yard>,
    time: Res<Time>,
    key: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    wheel: Res<AccumulatedMouseScroll>,
    win: Single<&Window>,
    view: Single<
        (&Camera, &GlobalTransform),
        (
            With<Camera3d>,
            Without<viewer::PortraitCamera>,
            Without<crate::town_icons::Studio>,
        ),
    >,
    picker: hit::HitTest,
    joints: Query<(Entity, &art::Part)>,
    globals: Query<&GlobalTransform>,
    mut cam: Single<
        (&mut Transform, &mut Projection),
        (
            With<Camera3d>,
            Without<viewer::PortraitCamera>,
            Without<crate::town_icons::Studio>,
        ),
    >,
    mut lines: Gizmos,
) {
    use KeyCode::*;
    let dt = time.delta_secs().min(0.05);

    if y.reset_in > 0. {
        y.reset_in -= dt;
        if y.reset_in <= 0. {
            y.shot = None;
            y.enemy_shot = None;
            y.clear_arrows = true;
            y.care = default();
            let old = y.f[0].clone();
            y.f = waves::roster();
            if y.waves.number > 0 {
                y.start_waves();
            }
            stash::restore_inventory(&mut y.f[0], &old);
            y.drag = None;
            y.inspected = y.selected;
            y.live = false;
        }
    }
    if key.just_pressed(KeyR) {
        let old = y.f[0].clone();
        *y = Yard {
            selected: y.selected,
            crates: std::mem::take(&mut y.crates),
            ..default()
        };
        stash::restore_inventory(&mut y.f[0], &old);
    }
    if key.just_pressed(KeyZ) && !y.inventory && !y.fort.active {
        let enable = y.waves.number == 0;
        y.change_mode(enable);
    }
    if y.waves.number == 0 && key.just_pressed(KeyB) {
        let bot = &mut y.f[1];
        bot.weapon = if bot.weapon == 1 { 0 } else { 1 };
        bot.swing = 0.;
        bot.wait = 0.65;
        bot.charge = 0.;
    }
    if y.waves.number == 0 && key.just_pressed(KeyT) {
        y.live = !y.live;
    }
    let menu = y.care.capture || y.fort.active;
    let busy = y.care.actions[0].is_some();
    if (!menu || y.fort.active) && !key.any_pressed([AltLeft, AltRight]) {
        let steps = match wheel.unit {
            bevy::input::mouse::MouseScrollUnit::Line => wheel.delta.y,
            bevy::input::mouse::MouseScrollUnit::Pixel => wheel.delta.y / 48.,
        };
        y.zoom = (y.zoom * (-0.105 * steps).exp()).clamp(1.15, 36.);
    }
    let axis = |a, b| key.pressed(a) as i32 as f32 - key.pressed(b) as i32 as f32;

    let rot = Quat::from_rotation_y(y.orbit);
    let input = rot
        * vec3(
            axis(KeyD, KeyA)
                + if menu {
                    0.
                } else {
                    axis(ArrowRight, ArrowLeft)
                },
            0.,
            axis(KeyS, KeyW) + if menu { 0. } else { axis(ArrowDown, ArrowUp) },
        )
        .normalize_or_zero();
    let sprint = key.pressed(ShiftLeft) || key.pressed(ShiftRight);
    let guard = mouse.pressed(MouseButton::Right) || key.pressed(KeyK);
    let fire = mouse.pressed(MouseButton::Left)
        || mouse.just_pressed(MouseButton::Left)
        || key.pressed(KeyJ)
        || key.just_pressed(KeyJ);
    let live = y.live;
    let y = &mut *y;
    y.clock += dt;
    y.flash = (y.flash - dt).max(0.);
    y.armor_timer = (y.armor_timer - dt).max(0.);
    let melee_target = if !menu && matches!(y.f[0].weapon, 0 | 2 | 3) && (fire || y.f[0].swing > 0.)
    {
        melee::pick(&picker, &y.f, view.0, view.1, &win, y.scripted)
    } else {
        None
    };
    let cursor = || {
        let screen = match y.scripted {
            Some(pos) => view.0.world_to_viewport(view.1, pos).ok()?,
            None => win.cursor_position()?,
        };
        let ray = view.0.viewport_to_world(view.1, screen).ok()?;
        let body = picker.cast(ray);
        let ground = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y));
        let limit = body
            .map(|h| h.point.distance(ray.origin))
            .unwrap_or(f32::INFINITY)
            .min(ground.unwrap_or(f32::INFINITY));
        if let Some(point) = picker.scenery(ray, limit) {
            return Some(archery::Target {
                point,
                attachment: None,
            });
        }
        if let Some(hit) = body {
            let local = globals
                .get(hit.entity)
                .ok()?
                .affine()
                .inverse()
                .transform_point3(hit.point);
            return Some(archery::Target {
                point: hit.point,
                attachment: Some((hit.entity, local, hit.joint)),
            });
        }
        let d = ground?;
        Some(archery::Target {
            point: ray.get_point(d),
            attachment: None,
        })
    };
    let p = &mut y.f[0];
    if key.just_pressed(KeyV) {
        let owned = p.owned_armor();
        p.wear(if p.gear == owned { 0 } else { owned });
    }
    for (i, k) in [Digit6, Digit7, Digit8, Digit9, Digit0]
        .into_iter()
        .enumerate()
    {
        if key.just_pressed(k) && p.bag.iter().flatten().any(|&id| items::armor_slot(id) == Some(i)) {
            p.wear(p.gear ^ (1 << i));
        }
    }
    let done = y.over();
    let held = mouse.pressed(MouseButton::Left) || key.pressed(KeyJ);
    if y.f[0].weapon == 1 {
        let f = &mut y.f[0];
        if f.arrows == 0 || done || guard || menu || busy || (!win.focused && y.scripted.is_none())
        {
            if y.aiming {
                f.swing = 0.;
                y.aiming = false;
            }
        } else {
            if !y.aiming
                && f.swing <= 0.
                && (mouse.just_pressed(MouseButton::Left) || key.just_pressed(KeyJ))
            {
                f.swing = 1.;
                y.aiming = true;
                f.charge = 0.;
                y.bearing = f.dir();
                y.target = None;
            }
            if y.aiming {
                if let Some(mark) = cursor() {
                    y.target = Some(mark);
                    let delta = (mark.point - f.p).with_y(0.);
                    if delta.length_squared() > 0.001 {
                        y.bearing = delta.normalize();
                    }
                }
                if held {
                    f.charge = (f.charge + dt * f.draw_strength() / 0.52).min(1.);
                }
                y.aiming = held;
            }
        }
    }
    for i in 0..2 {
        if i == 1 && live && y.f[i].weapon == 1 && y.f[i].arrows == 0 && y.f[i].swing <= 0. {
            y.f[i].weapon = 0;
        }
        if !y.f[i].active {
            continue;
        }
        let opponent = if i == 0 {
            melee_target.map(|h| h.owner).unwrap_or_else(|| y.nearest())
        } else {
            0
        };
        let other = y.f[opponent].clone();
        let f = &mut y.f[i];
        let diff = other.p - f.p;
        let dist = diff.length();
        let toward = diff.normalize_or_zero();
        let healing = y.care.actions[i].is_some();
        let walking_care = i == 0 && y.care.actions[i].is_some_and(care::Action::allows_walking);
        let retreat = i == 1 && live && y.care.retreat > 0.;
        let wants_guard = !healing && !menu && i == 0 && guard && f.swing <= 0.;
        let speed = if wants_guard {
            1.2
        } else if sprint {
            4.1
        } else {
            1.85
        };
        let blocked_path = i == 1 && live && y.fort.cover(f.p, other.p).is_some();
        let breach = blocked_path && y.fort.obstacle(f.p, other.p).is_some();
        if breach && f.weapon == 1 && f.swing <= 0. {
            f.weapon = 0;
        }
        let mut target = if i == 0 {
            input * speed
        } else if retreat {
            -toward * 3.6
        } else if live && (blocked_path || dist > if f.weapon == 1 { 5. } else { 1.1 }) {
            toward * 1.46
        } else {
            Vec3::ZERO
        };
        if walking_care {
            target = input * 1.25;
        } else if healing || done && (i == 1 || f.hp == 0) {
            target = Vec3::ZERO;
        }
        f.guard += ((wants_guard as u8 as f32) - f.guard) * (1. - (-dt * 21.).exp());
        f.hurt = (f.hurt - dt * 4.5).max(0.);
        f.wait -= dt;
        f.step = (f.step - dt).max(0.);
        if !healing && i == 0 && key.just_pressed(Space) && f.step <= 0. && !done {
            f.step = 0.76;
            f.v = if input == Vec3::ZERO {
                if y.aiming { -y.bearing } else { -toward }
            } else {
                input
            } * (7. * f.walk_factor());
        }
        let attack = if i == 0 {
            !menu && fire && !guard && f.weapon != 1 && f.weapon != care::BANDAGE
        } else {
            live && (if blocked_path { breach } else { dist < if f.weapon == 1 { 10. } else { 1.42 } })
        };
        if attack && !healing && !retreat && !done && f.wait <= 0. && f.hurt <= 0.05 && f.step < 0.5
        {
            f.swing = 1.;
            f.attacks += 1;
            if f.weapon == 1 {
                f.charge = 0.;
            }
            f.wait = (if i == 1 {
                if f.weapon == 1 { 1.42 } else { 1.03 }
            } else {
                [0.44, 0.52, 0.51, 0.3][f.weapon]
            }) / if f.weapon == 1 {
                f.draw_strength()
            } else {
                f.melee_strength()
            };
        }
        let aim = f.swing > 0. || wants_guard || i == 1;
        if (!healing || walking_care) && (!done || f.hp > 0) {
            if i == 0 && f.weapon == 1 && f.swing > 0. {
                f.face(y.bearing, dt);
            } else {
                let direction = if i == 0 && f.swing > 0. {
                    melee_target
                        .map(|h| (h.point - f.p).with_y(0.))
                        .unwrap_or(input)
                } else if aim {
                    toward
                } else {
                    input
                };
                f.face(direction, dt);
            }
        }
        if i == 0 && f.weapon == 1 && f.swing > 0. {
            target = input * if sprint { 2.5 } else { 1.65 };
        } else if f.swing > 0. {
            target *= 0.35;
        }
        target *= f.walk_factor();
        if f.step < 0.63 {
            f.v += (target - f.v) * (1. - (-dt * 16.).exp());
        }
        f.p += f.v * dt;
        if other.active && dist < 0.75 {
            f.p -= toward * (0.75 - dist) * 0.52;
        }
        f.p = f.p.clamp(-fortify::LIMIT, fortify::LIMIT);
        f.phase += pose::gait::cycles(dt * f.v.length(), f.v.length()) * TAU;
        let before = f.swing;
        if f.weapon == 1 {
            if i == 1 && before > 0.6 {
                f.charge = (f.charge + dt * f.draw_strength() / 0.39).min(1.);
            }
            let rate = if i == 1 {
                f.draw_strength() / 0.98
            } else if before > 0.60 && !y.aiming {
                5.4
            } else if before > 0.60 {
                f.draw_strength() / 0.52
            } else {
                1. / 0.52
            };
            f.swing = (before - dt * rate).max(0.);
            if i == 0 && y.aiming {
                f.swing = f.swing.max(0.60);
            }
            let release = 1. - 0.35 / 0.75;
            if before > release && f.swing <= release && !done {
                let dest = if i == 0 {
                    f.yaw = y.bearing.x.atan2(y.bearing.z);
                    y.target.take()
                } else {
                    let joint = [6, 9, 0, 3, 12][(f.attacks - 1) % 5];
                    let (e, _) = joints
                        .iter()
                        .find(|(_, p)| p.0 == 0 && p.1 == joint)
                        .unwrap();
                    let local = if joint == 0 {
                        vec3(0., 0.24, 0.14)
                    } else {
                        vec3(0., -0.09, 0.)
                    };
                    Some(archery::Target {
                        point: globals.get(e).unwrap().transform_point(local),
                        attachment: Some((e, local, joint)),
                    })
                };
                if let Some(target) = dest
                    && f.arrows > 0
                    && (if i == 0 {
                        y.shot.is_none()
                    } else {
                        y.enemy_shot.is_none()
                    })
                {
                    f.arrows -= 1;
                    let start =
                        f.p + Vec3::Y * 1.02 + Quat::from_rotation_y(f.yaw) * vec3(-0.26, 0., 0.09);
                    let shot = Some(archery::Flight::from_fighter(start, target, f));
                    if i == 0 {
                        y.shot = shot;
                    } else {
                        y.enemy_shot = shot;
                    }
                }
            }
            continue;
        }
        if f.weapon == care::BANDAGE {
            continue;
        }
        let duration = if i == 1 {
            0.56
        } else {
            [0.39, 0.5, 0.46, 0.26][f.weapon]
        };
        f.swing = (before - dt * f.melee_strength() / duration).max(0.);
        let impact = 0.45;
        if before > impact && f.swing <= impact && !done && f.hp > 0 {
            let range = [1.62, 18., 1.69, 1.04][f.weapon];
            if i == 0 && !melee_target.is_some_and(|h| melee::in_reach(f, h.point)) {
                continue;
            }
            if let Some(wall) = y.fort.cover(f.p, other.p) {
                if i == 1 && y.fort.obstacle(f.p, other.p) == Some(wall) {
                    y.fort.strike(wall);
                }
                continue;
            }
            if i == 0 || (other.active && dist < range && f.dir().dot(toward) > 0.55) {
                y.from = f.p + Vec3::Y;
                y.to = if i == 0 {
                    melee_target.unwrap().point
                } else {
                    other.p + Vec3::Y
                };

                y.flash = 0.19;
                y.blocked = other.guard > 0.5;
                let blade = f.weapon != 3;
                let dmg = [26., 14., 20., 10.][f.weapon] * f.melee_strength();
                let limb = if i == 0 {
                    melee_target.unwrap().joint
                } else {
                    [6, 9, 0, 3, 12][(f.attacks - 1) % 5]
                };
                let victim = &mut y.f[opponent];
                if !y.blocked && victim.absorb_arrow(limb) {
                    y.blocked = true;
                    y.armor_notice = victim.wear_message(opponent, limb);
                    y.armor_timer = 1.6;
                }
                if !y.blocked {
                    let dealt = if opponent >= 2 && blade {
                        let hp = victim.hp;
                        victim.zombie_hit(limb, (dmg / 26.).min(1.));
                        hp - victim.hp
                    } else {
                        victim.wound(limb, dmg)
                    };
                    if dealt > 0 {
                        if let Some((bone, _)) =
                            joints.iter().find(|(_, p)| p.0 == opponent && p.1 == limb)
                        {
                            let at = if i == 0 {
                                globals
                                    .get(bone)
                                    .unwrap()
                                    .affine()
                                    .inverse()
                                    .transform_point3(y.to)
                            } else if limb == 0 {
                                vec3(0., 0.22, 0.16)
                            } else {
                                vec3(0., -0.08, 0.07)
                            };
                            health::fracture(&mut commands, victim, opponent, limb, bone, at, dealt as f32);
                            commands.spawn(health::Bleed {
                                bone,
                                at,
                                owner: opponent,
                                joint: limb,
                                arrow: None,
                                treated: false,
                                normal: Vec3::Z,
                                timer: 0.,
                                intensity: dealt as f32 / 32.,
                                kind: if blade {
                                    town_health::Injury::blade(dealt as f32)
                                } else {
                                    town_health::Injury::Bruise
                                },
                                stitched: false,
                                recovery: 0.,
                            });
                        }
                    }
                }
                victim.hurt = if y.blocked { 0.27 } else { 1. };
                victim.v += toward * if y.blocked { 0.9 } else { 3.2 };
            }
        }
    }

    if y.over() && y.reset_in <= 0. {
        y.reset_in = 1.25;
    }
    let (camera, projection) = &mut *cam;
    // Keep orbit and scale independent from enemy selection and frame rate.
    let center = y.f[0].p + Vec3::Y * 0.87;
    let offset = rot * vec3(0., 6., 11.);
    let desired = Transform::from_translation(center + offset).looking_to(-offset, Vec3::Y);
    if **camera != desired {
        **camera = desired;
    }
    if let Projection::Orthographic(o) = &**projection
        && !matches!(o.scaling_mode,bevy::render::camera::ScalingMode::FixedVertical{viewport_height} if viewport_height==y.zoom)
        && let Projection::Orthographic(o) = &mut **projection
    {
        o.scaling_mode = bevy::render::camera::ScalingMode::FixedVertical {
            viewport_height: y.zoom,
        };
    }
    for (i, f) in y.f.iter().enumerate() {
        if !f.active || (i >= 2 && f.hp == 0) {
            continue;
        }
        let color = if i == 0 {
            Color::srgb(1., 0.86, 0.36)
        } else {
            Color::srgb(1., 0.3, 0.18)
        };
        lines.circle(
            Isometry3d::new(f.p + Vec3::Y * 0.025, Quat::from_rotation_x(FRAC_PI_2)),
            0.53,
            color,
        );
        if i >= 1 && f.weapon != 1 && f.swing > 0.45 {
            lines.circle(
                Isometry3d::new(f.p + Vec3::Y * 0.035, Quat::from_rotation_x(FRAC_PI_2)),
                1.62,
                color,
            );
        }
    }
    if y.flash > 0. {
        let col = if y.blocked {
            Color::srgb(0.48, 0.93, 1.)
        } else {
            Color::srgb(1., 0.77, 0.24)
        };

        let t = 1. - y.flash / 0.19;
        for k in 0..10 {
            let a = k as f32 * 2.4;
            let d = vec3(a.cos(), a.sin(), (a * 3.).sin()) * 0.69;
            lines.line(y.to + d * t, y.to + d * (t + 0.24 * (1. - t)), col);
        }
    }
}
fn review(
    portrait: Res<viewer::Portrait>,
    injuries: Query<&health::Bleed>,
    mut window: Single<&mut Window>,
    mut ui: Query<(
        &mut Interaction,
        Option<&hud::Slot>,
        Option<&hud::HealthTab>,
        Option<&hud::EquipSlot>,
        Option<&hud::DropOne>,
        Has<hud::Dressing>,
        Has<hud::Viewer>,
    )>,
    drops: Query<&inventory::Loot>,
    loose: Query<&Transform, (With<archery::Embedded>, Without<ChildOf>)>,

    mut wheel: ResMut<AccumulatedMouseScroll>,
    mut previous_zoom: Local<f32>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut motion: ResMut<bevy::input::mouse::AccumulatedMouseMotion>,
    mut c: Commands,
    mut n: Local<u32>,
    mut y: ResMut<Yard>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: crate::replay_playback::Finish,
) {
    use KeyCode::*;
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    *n += 1;
    // Drive the same input systems as normal play without moving the desktop pointer.
    if *n >= 938 {
        window.bypass_change_detection().focused = true;
        let (x, ypos, slot) = match *n {
            2015 | 2022 => (
                285.,
                245.,
                Some(
                    inventory::LOOT_START + y
                        .nearby
                        .iter()
                        .position(|entry| {
                            if *n == 2015 {
                                entry.item == 7
                            } else {
                                entry.label == "Zombie 1" && entry.item == 5
                            }
                        })
                        .unwrap(),
                ),
            ),
            2017 | 2024 => (500., 350., Some(12)),
            941 => (350., 326., y.f[0].bag.iter().position(|v| *v == Some(inventory::ARROWS))),
            943 => (65., 670., Some(0)),
            945 => (350., 326., Some(5)),
            947 => (460., 260., Some(6)),
            949 => (65., 670., Some(0)),
            951 => (1210., 445., None),
            963 | 964 | 1035 | 1036 => (820., 236., None),
            1080..=1082 => {
                let (_, p) = portrait.sample_arrow.expect("Visible lodged arrow");
                (p.x, p.y, None)
            }
            1140 => (400., 520., None),
            1141..=1144 => {
                let joint = injuries
                    .iter()
                    .find(|w| w.owner == 0 && !w.treated)
                    .unwrap()
                    .joint;
                match joint {
                    0 => (780., 238., None),
                    7 => (740., 300., None),
                    j => panic!("Unexpected joint {j}"),
                }
            }
            1004 | 1009 => (565., 380., None),
            1006 | 1008 => (322., 365., Some(12)),
            1011 | 1012 => (360., 195., Some(0)),
            965..=979 => (776., 220., None),
            980..=990 => (846., 235., None),
            _ => (1100., 460., None),
        };
        window
            .bypass_change_detection()
            .set_cursor_position(Some(Vec2::new(x, ypos)));
        for (mut state, s, t, equip, drop, dress, model) in &mut ui {
            if dress && *n == 1140 {
                *state = Interaction::Pressed;
                continue;
            }
            if model && *n == 1144 {
                *state = Interaction::Hovered;
                continue;
            }
            if *n == 1001 && t.is_some_and(|t| t.0==0)
                || equip.is_some_and(|e| e.0 == 6) && matches!(*n, 1004 | 1009)
                || drop.is_some() && *n == 1014
            {
                *state = Interaction::Pressed;
                continue;
            }
            if s.is_some_and(|s| Some(s.0) == slot) {
                *state = if matches!(*n, 941 | 945 | 949 | 963) {
                    Interaction::Pressed
                } else {
                    Interaction::Hovered
                };
            } else {
                *state = Interaction::None;
            }
        }
        if matches!(
            *n,
            941 | 945
                | 949
                | 963
                | 979
                | 1001
                | 1004
                | 1008
                | 1011
                | 1014
                | 1035
                | 1081
                | 1140
                | 2015
                | 2022
        ) {
            mouse.press(MouseButton::Left);
        }
        if matches!(
            *n,
            943 | 947
                | 951
                | 964
                | 989
                | 1002
                | 1006
                | 1009
                | 1012
                | 1015
                | 1036
                | 1082
                | 1144
                | 2017
                | 2024
        ) {
            mouse.release_all();
        }
    }
    match *n {
        25 => {
            keys.press(KeyS);
            y.zoom = 4.2;
        }
        49 => {
            assert!(y.f[0].p.z > 0.4);
            keys.press(ShiftLeft);
            // Fresh Yard starts with bow in hand and hotbar slot 2 empty.
            assert_eq!(y.f[0].bag[25],Some(1));
            keys.press(KeyV);
        }
        73 => {
            assert!(y.f[0].v.length() > 3.8 && y.f[0].weapon == 1 && y.f[0].gear == 0);
            keys.release_all();
            y.scripted = Some(vec3(1.55, 1., 0.));
            keys.press(KeyJ);
        }
        94 => {
            y.f[0].charge = 1.;
            assert!(y.aiming && y.shot.is_none() && y.f[1].hp == 100);
            keys.release_all();
        }
        107 => {
            assert!(y.f[1].hp < 100);
            keys.release_all();
            keys.press(KeyR);
        }
        109 => {
            keys.release_all();
            y.select(0);
            y.f[0].p.x = 0.31;
            y.scripted = Some(y.f[1].p + Vec3::Y);
            y.zoom = 4.;
            keys.press(KeyJ);
        }
        132 => {
            assert_eq!(y.f[1].hp, 74);
            keys.release_all();
            keys.press(KeyK);
            keys.press(KeyT);
            y.f[1].wait = 0.;
        }
        148 => {
            assert!(!y.blocked && y.f[1].swing > 0.45 && y.f[1].last.is_some());
        }
        192 => {
            assert!(y.blocked && y.f[0].hp == 100);
            keys.release_all();
            keys.press(Digit3);
        }
        221 => {
            assert_eq!(y.f[0].weapon, 3);
            keys.press(Digit4);
        }
        224 => {
            assert_eq!(y.f[0].weapon, care::BANDAGE);
            *y = Yard::default();
            y.scripted = Some(Vec3::Z * 5.);
            keys.release_all();
            keys.press(KeyJ);
        }
        244 => {
            keys.press(KeyD);
        }
        264 => {
            let f = y.f[0].clone();
            assert!(f.v.x > 1.5 && f.dir().dot(y.bearing) > 0.98 && y.aiming);
            keys.release(KeyD);
            keys.press(KeyW);
        }
        290 => {
            let f = y.f[0].clone();
            assert!(f.v.dot(f.dir()) < -1.45 && f.dir().dot(y.bearing) > 0.98);
            assert!(y.aiming && y.f[0].swing == 0.60 && y.f[1].hp == 100);
            keys.release_all();
        }
        295 => {
            assert!(!y.aiming && y.shot.is_some());
        }
        345 => {
            assert!(y.shot.is_none() && y.f[1].hp == 100);
            keys.press(KeyR);
        }
        347 => {
            y.f[0].wear(0);
            keys.release_all();
            keys.press(KeyB);
            keys.press(KeyT);
        }
        438 => {
            assert!(y.f[0].arm(false) > 0. && y.f[0].hp < 100 && y.f[0].draw_strength() < 1.);
            keys.release_all();
            keys.press(KeyR);
        }
        441 => {
            assert!(
                y.f.iter()
                    .all(|f| f.parts == health::MAX && f.blood == 100. && f.bandages == 8)
            );
            keys.release_all();
            // A ground target beyond the rival must still collide with the body.
            let tail = y.f[0].p + Vec3::Y * 1.42;
            let point = y.f[1].p + Vec3::X * 5.;
            y.shot = Some(archery::Flight::new(
                tail,
                archery::Target {
                    point,
                    attachment: None,
                },
                1.,
            ));
        }
        470 => {
            assert!(y.shot.is_none() && y.f[1].hp < 100 && y.f[1].blood < 100.);
            eprintln!("Ground shot intercepted");
            // Live treatment must not freeze either fighter or spend supplies on interruption.

            y.live = true;
            y.f[0].wear(0);
            y.clear_arrows = true;
            y.f[1] = Fighter::new(1.55);
            y.f[1].weapon = 1;
            y.f[1].wait = 0.;
        }
        550 => {
            assert!(y.f[0].blood < 100.);
            keys.press(KeyH);
        }
        555 => {
            assert!(y.inventory && y.health_tab);
            keys.release_all();
            keys.press(Enter);
        }
        575 => {
            assert!(y.care.actions[0].is_some());
            keys.release_all();
            keys.press(KeyA);
        }
        580 => {
            assert!(y.care.actions[0].is_none() && y.f[0].bandages == 8);
            keys.release_all();
            keys.press(KeyH);
        }
        585 => {
            keys.release_all();
            keys.press(Enter);
        }
        650 => {
            assert!(
                y.care.actions[0].is_none() && y.f[0].bandages == 8 && y.care.interrupted[0] > 0.
            );
            eprintln!("Movement and enemy attack interrupted first aid");
            y.live = false;
            y.f[1].swing = 0.;
            y.enemy_shot = None;
            keys.release_all();
            keys.press(Digit4);
            mouse.press(MouseButton::Middle);
            motion.delta = Vec2::new(50., 0.);
        }
        652 => {
            assert!((y.orbit + 0.4).abs() < 0.001);
            mouse.release_all();
            keys.release_all();
            assert_eq!(y.f[0].weapon, care::BANDAGE);
            mouse.press(MouseButton::Left);
        }
        655 => {
            mouse.release_all();
            assert!(y.care.actions[0].is_some_and(|a| a.pull));
        }
        707 => {
            assert!(y.care.actions[0].is_some_and(|a| !a.pull));
            assert_eq!(y.f[0].bandages, 8);
        }
        772 => {
            if let Some(action) = y.care.actions[0] {
                assert!(action.stitch);
                assert_eq!(y.f[0].bandages, 8);
            } else {
                assert_eq!(y.f[0].bandages, 7);
            }
            eprintln!("Middle drag and single-click hotbar arrow extraction passed");
            *previous_zoom = y.zoom;
            keys.press(AltLeft);
            wheel.delta.y = -2.;
        }
        773 => {
            assert_eq!(y.f[0].weapon, 0);
            assert_eq!(y.zoom, *previous_zoom);
            keys.release_all();
            keys.press(AltRight);
            wheel.delta.y = 2.;
        }
        774 => {
            assert_eq!(y.f[0].weapon, care::BANDAGE);
            assert_eq!(y.zoom, *previous_zoom);
            keys.release_all();
            wheel.delta.y = 1.;
        }
        775 => {
            assert!(y.zoom < *previous_zoom);
            assert_eq!(y.f[0].weapon, care::BANDAGE);
            eprintln!("Both Alt keys wrap the hotbar without zooming; ordinary wheel zooms");
        }
        809 => {
            assert_eq!(
                y.f[0].arrows, 12,
                "One arrow spent, one extracted since the last loadout"
            );
            keys.press(KeyR);
        }
        810 => {
            assert_eq!(y.f[0].arrows, 12, "Reset preserves inventory");
            *y = Yard::default();
            keys.release_all();
            y.f[0].arrows = 1;
            y.scripted = Some(vec3(-1., 0., -1.45));
            keys.press(KeyJ);
        }
        825 => keys.release_all(),
        851 => {
            assert_eq!(y.f[0].arrows, 0);
            assert!(y.pickup && loose.iter().count() == 1);
            keys.press(KeyJ);
        }
        855 => {
            assert!(!y.aiming && y.shot.is_none());
            keys.release_all();
            keys.press(KeyE);
        }
        857 => {
            assert_eq!(y.f[0].arrows, 1);
            assert!(loose.is_empty());
            keys.release_all();
            y.f[0].p = vec3(-5., 0., -4.5);
            y.scripted = Some(vec3(-5., 0.3, -6.7));
            keys.press(KeyJ);
        }
        887 => {
            y.f[0].charge = 1.;
            keys.release_all()
        }
        915 => {
            assert_eq!(y.f[0].arrows, 0);
            let tr = loose.single().unwrap();
            let hit = tr.translation + tr.rotation * Vec3::NEG_Z * 0.831;
            eprintln!("Scenery impact {:?}", hit);
            assert!(hit.y > 0.12 && (-6.7..-5.5).contains(&hit.z) && y.pickup);
            keys.press(KeyE);
        }
        918 => {
            assert!(loose.is_empty());
            assert_eq!(y.f[0].arrows, 1);
            keys.release_all();
            keys.press(Tab);
        }
        940 => {
            assert!(y.inventory);
            eprintln!("Ammo, extraction, ground recovery, crate recovery and inventory passed.");
            keys.release_all();
            y.f[0].arrows = 9;
        }
        944 => {
            assert_eq!(y.f[0].bag[0], Some(5));
            assert_eq!(y.f[0].bag[5], Some(0));
        }
        948 => {
            assert_eq!(y.f[0].bag[6], Some(0));
        }
        953 => {
            assert_eq!(drops.iter().count(), 1);
            assert_eq!(y.f[0].arrows, 0);
        }
        958 => {
            keys.press(KeyE);
        }
        960 => {
            assert_eq!(y.f[0].arrows, 9);
            assert!(drops.is_empty());
            keys.release_all();
        }
        962 => {
            y.f[0].wound(9, 18.);
        }
        975 => {
            assert!(y.health_tab && y.hover_part.is_some());
        }
        1007 => {
            assert_eq!(y.f[0].bag[12], Some(6));
            assert!(!y.f[0].protected(1));
        }
        1010 => {
            assert!(y.f[0].protected(1));
        }
        1017 => {
            assert_eq!(y.f[0].arrows, 8);
            assert_eq!(drops.iter().count(), 1);
            keys.press(KeyE);
        }
        1019 => {
            assert_eq!(y.f[0].arrows, 9);
            keys.release_all();
        }
        1030 => {
            eprintln!("Inventory swap, drop, recovery and health inspection passed.");
            y.f[0].wear(29);
            y.f[0].yaw = 0.;
            let point = y.f[0].p + Vec3::Y * 0.93;
            y.enemy_shot = Some(archery::Flight::new(
                point + Vec3::Z * 3.,
                archery::Target {
                    point,
                    attachment: None,
                },
                1.,
            ));
        }
        1082 => assert!(y.hover_arrow.is_some()),
        1085 => assert!(y.care.actions[0].is_some_and(|a| a.pull)),
        1138 => {
            assert_eq!(y.f[0].arrows, 10);
            assert!(y.f[0].loss > 0.);
        }
        1143 => assert_eq!(y.drag, Some(3)),
        1148 => {
            eprintln!("Targeted {:?}, {:?}", y.hover_part, y.care_note);
            assert!(y.care.actions[0].is_some_and(|a| a.stitch));
        }
        1230 => {
            assert_eq!(y.f[0].bandages, 8);
            assert!(y.care.actions[0].is_some_and(|a| a.stitch));
            eprintln!("Clicked shaft extracted and deep wound stitching started on portrait");
        }
        1240 => {
            *y = default();
            y.clear_arrows = true;
            y.start_waves();
            y.zoom = 9.;
        }
        1350 => {
            assert_eq!(y.waves.number, 1);
            let start = y.f[0].p + Vec3::Y * 1.02;
            let point = y.f[3].p + Vec3::Y * 0.91;
            y.shot = Some(archery::Flight::new(
                start,
                archery::Target {
                    point,
                    attachment: None,
                },
                1.,
            ));
        }
        1372 => {
            assert_eq!(y.f[3].hp, 26, "First torso shot");
            let start = y.f[0].p + Vec3::Y * 1.02;
            let point = y.f[3].p + Vec3::Y * 0.91;
            y.shot = Some(archery::Flight::new(
                start,
                archery::Target {
                    point,
                    attachment: None,
                },
                1.,
            ));
        }
        1395 => {
            assert_eq!(y.f[3].hp, 0, "Second torso shot");
            y.f[4].zombie_hit(9, 1.);
        }
        1605 => {
            assert!(y.f[4].crawl > 1.);
            assert!(y.f[0].durability.iter().any(|v| *v < 3));
            for f in &mut y.f[2..5] {
                f.hp = 0;
            }
        }
        1915 => {
            assert_eq!(y.waves.number, 2);
            assert_eq!(y.f[2..].iter().filter(|f| f.active).count(), 4);
            eprintln!("Zombie pursuit, arrow strike, death and second wave passed");
            assert_eq!(y.f[2].durability[1], 3);
            y.f[2].p = y.f[0].p + vec3(1.5, 0., -1.);
            y.zoom = 4.;
        }
        1930 | 1945 | 1960 => {
            let start = y.f[0].p + Vec3::Y * 0.92;
            let point = y.f[2].p + Vec3::Y * 0.92;
            y.shot = Some(archery::Flight::new(
                start,
                archery::Target {
                    point,
                    attachment: None,
                },
                1.,
            ));
        }
        1970 => {
            assert_eq!(y.f[2].gear & 2, 0);
            assert_eq!(y.f[2].hp, 52);
            let start = y.f[0].p + Vec3::Y * 1.38;
            let point = y.f[2].p + Vec3::Y * 1.38;
            y.shot = Some(archery::Flight::new(
                start,
                archery::Target {
                    point,
                    attachment: None,
                },
                1.,
            ));
        }
        1985 => {
            assert_eq!(y.f[2].hp, 0);
            eprintln!("Three deflections, armor break and lethal headshot passed");
            y.f[3].gear = 2;
            y.f[3].durability[1] = 2;
            y.f[3].hp = 0;
            y.f[3].p = y.f[0].p + Vec3::X * 1.6;
            keys.release_all();
        }
        1988 => keys.press(KeyE),
        1990 => {
            keys.release_all();
            assert!(y.inventory && y.nearby.iter().any(|v| v.item == 7));
        }
        2019 => {
            let slot=y.inspected;
            assert!(slot<20);
            assert_eq!(y.f[0].bag[slot],Some(7));
            assert_eq!(y.f[0].wear_at(slot),2);
            assert_eq!(y.f[3].gear, 0);
        }
        2027 => {
            assert_eq!(y.f[0].arrows, 13);
            assert!(
                !y.nearby
                    .iter()
                    .any(|v| v.label == "Zombie 1" && v.item == 5)
            );
            eprintln!("Corpse armor and lodged shaft pickup passed");
            *y = default();
            y.clear_arrows = true;
            y.f[0].p.x = 0.31;
            y.f[1].gear = 31;
            y.f[1].durability = [3; 5];
            y.select(0);
            keys.release_all();
        }
        2031 => {
            y.scripted = Some(y.f[1].p + Vec3::Y * 0.94);
            keys.press(KeyJ);
        }
        2053 => {
            assert_eq!(y.f[1].hp, 100);
            assert_eq!(y.f[1].durability.iter().sum::<u8>(), 14);
            assert!(y.armor_notice.contains("2/3"));
            eprintln!("Cursor melee strike reduced armor durability");
            exit.complete();
        }
        _ => (),
    }
    if matches!(
        *n,
        24 | 45
            | 67
            | 98
            | 128
            | 167
            | 202
            | 707
            | 772
            | 795
            | 913
            | 927
            | 955
            | 960
            | 975
            | 995
            | 1076
            | 1081
            | 1143
            | 1221
            | 1348
            | 1381
            | 1510
            | 1927
            | 1940
            | 1956
            | 1968
            | 2010
            | 1637
            | 1695
    ) {
        c.spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("yard{}.png", *n)));
    }
}
fn record(
    mut y: ResMut<Yard>,
    mut c: Commands,
    mut n: Local<u32>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: EventWriter<AppExit>,
) {
    use KeyCode::*;
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    *n += 1;
    match *n {
        48 => keys.press(KeyS),
        100 => {
            keys.release_all();
            keys.press(KeyA);
            keys.press(ShiftLeft);
        }
        138 => {
            keys.release_all();
            keys.press(Digit2);
            keys.press(KeyV);
        }
        150 => {
            y.scripted = Some(vec3(1.55, 1., 0.));
            keys.press(KeyJ);
        }
        175 => keys.release_all(),
        205 => {
            keys.release_all();
            keys.press(KeyW);
            keys.press(KeyD);
            keys.press(ShiftLeft);
            keys.press(Digit1);
            keys.press(KeyV);
        }
        230 => keys.release(KeyW),
        262 => {
            keys.release_all();
            keys.press(KeyT);
            keys.press(KeyJ);
        }
        297 => {
            keys.release_all();
            keys.press(KeyK);
        }
        370 => {
            keys.release_all();
            keys.press(KeyJ);
        }
        478 => {
            exit.write(AppExit::Success);
        }
        _ => (),
    }
    if (24..456).contains(&*n) && *n % 2 == 0 {
        c.spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("frame{:04}.png", (*n - 24) / 2)));
    }
}
