//! Rigid Sculta rigs. Metres, +Y up, +Z forward. All root travel comes from the simulation.
use crate::{
    art::{self, Piece},
    editor::Edit,
    town::{Town, TownRoot},
    town_fauna::{Animal, Kind},
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

#[path = "aging.rs"]
mod aging;
#[path = "predators.rs"]
mod predators;

pub fn install(app: &mut App) {
    app.add_systems(Startup, load)
        .add_systems(Update, animate.after(crate::town_colony::tick))
        .add_systems(PostUpdate, aging::coats);
}

#[derive(Resource)]
pub(crate) struct Kit {
    pub(crate) clothes: [Vec<Piece>; 2],
    pub(crate) species: Vec<[Vec<Piece>; 3]>,
    cart: Vec<Piece>,
    wagon: Vec<Piece>,
    iron: Vec<Piece>,
    saddle: Vec<Piece>,
    harness: Vec<Piece>,
    line: Vec<Piece>,
    manger: Vec<Piece>,
}
// Courser's body nodes 21–30 contain the girth, buckles, blanket and seat.
// Nodes 23 and 24 belong to the head (bridle).
pub(crate) fn saddle_piece(p: &Piece) -> bool {
    p.name.starts_with("courser_body_")
        && matches!(p.name.rsplit('_').next(), Some("21" | "22" | "25" | "26" | "27" | "28" | "29" | "30"))
}

pub(crate) fn load(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    macro_rules! read {
        ($s:literal) => {
            art::read(
                &crate::workshop::native(
                    concat!($s, ".glb").rsplit('/').next().unwrap(),
                    include_bytes!(concat!("../../../../assets/", $s, ".glb")),
                ),
                &mut meshes,
                &mut mats,
            )
        };
    }
    let (saddle, horse): (Vec<_>, Vec<_>) = read!("models/creatures/courser/courser").into_iter().partition(saddle_piece);
    let mut species = Vec::new();
    for base in [
        horse,
        read!("models/creatures/stag/stag"),
        read!("models/creatures/hen/hen"),
        read!("models/creatures/gobbler/gobbler"),
    ] {
        species.push(std::array::from_fn(|variant| {
            let mut parts = base.clone();
            if variant == 0 {
                return parts;
            }
            parts.retain(|p| !p.name.contains("_antler_") || variant == 1);
            for p in &mut parts {
                let colors = match p.name.split('_').nth(2).unwrap() {
                    "995336" => ["dfcaa9", "493234"],
                    "6c3925" => ["937760", "251f25"],
                    "b56e3c" => ["875239", "d1935e"],
                    "efe0bf" => ["b04b28", "414047"],
                    "c88149" => ["833e2d", "3a5752"],
                    "493437" => ["262f3e", "a26a4b"],
                    "654137" => ["376267", "863e2b"],
                    _ => continue,
                };
                let mut mat = mats.get(&p.mat).unwrap().clone();
                mat.base_color = Srgba::hex(colors[variant - 1]).unwrap().into();
                p.mat = mats.add(mat);
            }
            parts
        }));
    }
    for kind in [Kind::Wolf, Kind::Bear] {
        species.push(std::array::from_fn(|variant| {
            predators::model(kind, variant, &mut meshes, &mut mats)
        }));
    }
    c.insert_resource(Kit {
        species,
        saddle,
        clothes: [read!("models/buildings/croft/croft"), read!("models/buildings/burgh/burgh")],
        cart: read!("models/transport/dray/dray"),
        wagon: read!("models/transport/coveredwagon/coveredwagon"),
        iron: read!("models/transport/ironwheel/ironwheel"),
        harness: read!("models/transport/yoke/yoke"),
        line: read!("models/fishing/gear/leadline/leadline"),
        manger: read!("models/furnishings/manger/manger"),
    });
}

const STRIDE: f32 = 1.42;
fn horse_stride(pace: f32) -> f32 {
    (pace / (1.5 + 0.07 * pace)).max(STRIDE)
}

// Integrate phase instead of rescaling the whole trip when the gait changes.
pub(crate) fn horse_cycle_distance(travel: f32, pace: f32) -> f32 {
    travel * STRIDE / horse_stride(pace)
}

fn gallop(pace: f32) -> f32 {
    ((pace - 3.) / 3.).clamp(0., 1.)
}

pub(crate) fn bob(distance: f32, pace: f32) -> f32 {
    let angle = TAU * distance / STRIDE;
    let trot = -0.038 * angle.cos().powi(2);
    let bound = -0.032 * (1. + angle.cos());
    (trot + (bound - trot) * gallop(pace)) * pace.clamp(0., 1.)
}
fn pivot(anchor: Vec3, target: Vec3, rotation: Quat) -> Transform {
    Transform::from_translation(target - rotation * anchor).with_rotation(rotation)
}
// Linear support under a stationary hoof and a smooth return through the air.
fn step(phase: f32, length: f32) -> (f32, f32) {
    let t = phase.rem_euclid(1.);
    let reach = (length * 0.5).min(0.86);
    let stance = reach / length;
    if t <= stance {
        return (0.5 * reach - t * length, 0.);
    }
    let s = (t - stance) / (1. - stance);
    let sweep = s - (TAU * s).sin() / TAU;
    ((sweep - 0.5) * reach, (PI * s).sin().powi(2))
}
fn leg(n: usize, z: f32, lift: f32, dy: f32) -> [Transform; 3] {
    let fore = n < 2;
    let hip = vec3(0., 1., if fore { 0.492 } else { -0.492 });
    let ankle = hip - Vec3::Y * 0.90;
    let target = ankle + vec3(0., lift, z);
    let start = hip + Vec3::Y * dy;
    let delta = target - start;
    let bend = (delta.length() / 0.90).clamp(0., 1.).acos() * if fore { 1. } else { -1. };
    let pitch = (-delta.z).atan2(-delta.y);
    let mut upper = pivot(hip, start, Quat::from_rotation_x(pitch - bend));
    let mut lower = pivot(ankle, target, Quat::from_rotation_x(pitch + bend));
    // Allow slight extension on long strides while keeping both pivots attached.
    let stretch = (delta.length() / 0.90).max(1.);
    for (p, q, r) in [(&mut upper, hip, start), (&mut lower, ankle, target)] {
        p.scale.y = stretch;
        p.translation = r - p.rotation * (p.scale * q);
    }
    [upper, lower, Transform::from_translation(target - ankle)]
}
#[derive(Default)]
struct Blend {
    grazing: f32,
    resting: f32,
}
// Blend from the live stride at either end, even on a raised landing.
fn smooth(x: f32) -> f32 {
    let u = x.clamp(0., 1.);
    u * u * (3. - 2. * u)
}
pub(crate) fn flight(a: &Animal) -> f32 {
    if a.kind == Kind::Horse && !a.swimming {
        smooth(a.clearance / 0.58)
    } else {
        0.
    }
}
fn horse_body(a: &Animal) -> Transform {
    let w = flight(a);
    let compression = (PI * a.recovery / 0.21).sin().powi(2);
    let y = (1. - w) * (bob(a.distance, a.pace) - 0.088 * compression);
    let pitch = -0.255 * w * (a.rise / 4.).clamp(-1., 1.);
    let center = Vec3::Y * 1.24;
    pivot(center, center + Vec3::Y * y, Quat::from_rotation_x(pitch))
}
pub(crate) fn saddle(a: &Animal) -> Vec3 {
    horse_body(a).transform_point(Vec3::Y * 1.49)
}
fn pose(a: &Animal, t: f32, blend: &Blend) -> [Transform; 15] {
    if a.kind.predator() {
        return predators::pose(
            a.kind,
            t,
            a.distance,
            a.pace,
            predators::strike_progress(a.kind, a.counter),
        );
    }
    let mut p = [Transform::IDENTITY; 15];
    let bird = matches!(a.kind, Kind::Chicken | Kind::Turkey);
    let moving = (a.pace * 3.).clamp(0., 1.);
    let scale = size(a.kind);
    let distance = a.distance / scale;
    let phase = if a.swimming {
        t * 1.55
    } else {
        distance / if bird { 0.40 } else { STRIDE }
    };
    let horse = a.kind == Kind::Horse;
    let blend_run = if horse { gallop(a.pace) } else { 0. };
    let length = if bird {
        0.40
    } else if horse {
        horse_stride(a.pace)
    } else {
        STRIDE
    };
    let rest = blend.resting;
    let dip =
        blend.grazing * ((if bird { 1.97 } else { 1.68 }) + 0.05 * (t * 6.).sin()) + rest * 0.46;
    let airborne = a.rise != 0.;
    let y = if a.swimming {
        0.022 * (phase * TAU).sin()
    } else if airborne {
        0.
    } else if bird {
        0.022 * (phase * TAU).sin().abs() * moving - 0.094 * rest
    } else {
        bob(distance, if horse { a.pace } else { a.pace.min(3.) }) - 0.43 * rest
    };
    let w = flight(a);
    let body = if horse && !a.swimming && (rest == 0. || airborne) {
        horse_body(a)
    } else {
        Transform::from_translation(Vec3::Y * y)
    };
    let y = body.transform_point(Vec3::Y * 1.24).y - 1.24;
    let dy = Vec3::Y * y;
    p[0] = body;
    let neck = if bird {
        vec3(0., 0.32, 0.09)
    } else {
        vec3(0., 1.16, 0.44)
    };
    let angle = TAU * phase;
    let beat = (1. - blend_run) * (angle * 2.).sin() + blend_run * angle.sin();
    let nod = 0.044 * (t * 1.7).sin() + moving * 0.074 * beat;
    p[1] = pivot(
        neck,
        neck + dy,
        Quat::from_rotation_y(0.09 * (t * 1.3).sin())
            * Quat::from_rotation_x(if a.swimming {
                nod - 0.23
            } else if horse {
                (dip + nod) * (1. - w) + w * (0.26 + 0.025 * a.rise.clamp(-5., 5.))
            } else if airborne {
                -0.12
            } else {
                dip + nod
            }),
    );
    let tail = if bird {
        vec3(0., 0.21, -0.2)
    } else {
        vec3(0., 1.27, -0.78)
    };
    p[2] = pivot(
        tail,
        tail + dy,
        Quat::from_rotation_z(0.18 * (t * 3.4).sin()),
    );
    if horse && w > 0. {
        p[1] = body.mul_transform(pivot(neck, neck, p[1].rotation));
        p[2] = body.mul_transform(pivot(
            tail,
            tail,
            p[2].rotation * Quat::from_rotation_x(0.48 * w),
        ));
    }
    for n in 0..if bird { 2 } else { 4 } {
        let offset = if n % 2 == 0 { 0. } else { 0.5 };
        // Four beats at a walk, diagonal pairs at a trot.
        let lag = if n < 2 {
            0.
        } else {
            0.25 + 0.25 * ((a.pace - 1.4) * 0.8).clamp(0., 1.)
        };
        // Stagger the hind and fore pairs into a four-beat gallop.
        let trot = offset + lag;
        let bound = [0., 0.14, 0.40, 0.54][n];
        let (z, h) = step(phase + trot + blend_run * (bound - trot), length);
        let (swing, lift) = if airborne && !horse {
            (
                if n < 2 { -0.08 } else { 0.08 },
                if bird { 0.09 } else { 0.32 },
            )
        } else if a.swimming {
            let stroke = TAU * (phase + trot);
            (
                stroke.sin() * if bird { 0.09 } else { 0.24 },
                (1.2 + stroke.cos()) * if bird { 0.034 } else { 0.12 },
            )
        } else {
            (
                z * moving,
                h * moving
                    * if bird {
                        0.055
                    } else {
                        0.14 + 0.032 * a.pace.min(4.)
                    },
            )
        };
        if bird {
            let toe = Vec3::Y * 0.02;
            let goal = toe + vec3(0., lift, swing);
            p[3 + n] = pivot(toe, goal, Quat::from_rotation_x(-swing.atan2(0.18)));
        } else if w > 0. {
            // The shoulder leads. Unfold the front pair before the hind feet come through.
            let v = a.rise + if n % 2 == 0 { -0.38 } else { 0.38 };
            let (reach, height, toe) = if n < 2 {
                let open = smooth((0.65 - v) / 4.75);
                (-0.19 + 0.73 * open, 0.54 - 0.33 * open, 0.85 - 1.03 * open)
            } else {
                let gather = smooth((4.8 - v) / 6.);
                (
                    -0.55 + 0.71 * gather,
                    0.23 + 0.21 * gather,
                    0.5 - 0.32 * gather,
                )
            };
            let z = swing + w * (reach - swing);
            let h = lift + w * (height - lift);
            let [upper, lower, _] = leg(n, z, h - y, 0.);
            let ankle = vec3(0., 0.10, if n < 2 { 0.492 } else { -0.492 });
            let foot = pivot(
                ankle,
                ankle + vec3(0., h - y, z),
                Quat::from_rotation_x(toe * w),
            );
            p[3 + n] = body.mul_transform(upper);
            p[7 + n] = body.mul_transform(lower);
            p[11 + n] = body.mul_transform(foot);
        } else {
            let [upper, lower, foot] = leg(n, swing, lift, y);
            p[3 + n] = upper;
            p[7 + n] = lower;
            p[11 + n] = foot;
        }
    }
    p
}
pub(crate) fn size(kind: Kind) -> f32 {
    match kind {
        Kind::Horse => 1.,
        Kind::Deer => 0.77,
        Kind::Chicken => 0.86,
        Kind::Turkey => 1.16,
        Kind::Wolf | Kind::Bear => 1.,
    }
}
// Retain the last stride until the individual joints take over.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fall {
    pub elapsed: f32,
    start: Box<[Transform; 15]>,
}
impl Fall {
    pub fn from_rest() -> Self {
        Self {
            elapsed: 0.,
            start: Box::new([Transform::IDENTITY; 15]),
        }
    }
    pub fn new(a: &Animal) -> Self {
        let blend = Blend {
            grazing: a.grazing as u8 as f32,
            resting: a.resting as u8 as f32,
        };
        Self {
            elapsed: 0.,
            start: Box::new(pose(a, 0., &blend)),
        }
    }
}
pub(crate) fn duration(k: Kind) -> f32 {
    match k {
        Kind::Horse => 1.05,
        Kind::Deer => 0.84,
        Kind::Turkey => 0.58,
        Kind::Chicken => 0.46,
        Kind::Wolf => 0.79,
        Kind::Bear => 1.04,
    }
}
#[path = "../../wildlife/art/animal_fall.rs"]
mod animal_fall;
pub(crate) use animal_fall::{HARE_DURATION, collapse, hare_collapse};

pub(crate) fn joint(p: &Piece) -> usize {
    joint_index(&p.name)
}
fn joint_index(name: &str) -> usize {
    match name.split('_').nth(1).unwrap() {
        "earL" => 3,
        "earR" => 4,
        "foreL" => 5,
        "foreR" => 6,
        "hindL" => 7,
        "hindR" => 8,
        "head" | "antler" => 1,
        "tail" => 2,
        "wheel" | "front" => 1,
        "rear" => 2,
        s if s.starts_with("leg") => 3 + s[3..].parse::<usize>().unwrap(),
        s if s.starts_with("shin") => 7 + s[4..].parse::<usize>().unwrap(),
        s if s.starts_with("foot") => 11 + s[4..].parse::<usize>().unwrap(),
        _ => 0,
    }
}
#[derive(Component)]
pub(crate) struct PickRoot(pub usize);

#[derive(Component)]
pub(crate) struct AnimalHead;
const SADDLED: usize = 16;
// Actor display keys 4..=6 are reserved for the cart, manger and wagon.
const WOLF: usize = 7;
const BEAR: usize = 8;
fn actor_key(kind: Kind) -> usize {
    match kind {
        Kind::Wolf => WOLF,
        Kind::Bear => BEAR,
        _ => kind as usize,
    }
}
struct Actor {
    root: Entity,
    joints: [Option<Entity>; 15],
    key: (usize, usize),
}
impl Actor {
    fn spawn(
        c: &mut Commands,
        kit: &Kit,
        key: (usize, usize),
        crates: &[Piece],
        ashfall: Option<&[Piece]>,
    ) -> Self {
        let root = c
            .spawn((TownRoot, Transform::default(), Visibility::Hidden))
            .id();
        let mut joints = [None; 15];
        let saddled = key.0 == Kind::Horse as usize && key.1 & SADDLED != 0;
        let variant = if saddled { key.1 & !SADDLED } else { key.1 };
        let pieces = match key.0 {
            k if k == Kind::Horse as usize && variant >= 6 => ashfall.unwrap_or(&kit.species[k][0]),
            4 => kit.cart.as_slice(),
            6 => &kit.wagon,
            5 => &kit.manger,
            WOLF => &kit.species[Kind::Wolf as usize][variant % 3],
            BEAR => &kit.species[Kind::Bear as usize][variant % 3],
            _ => &kit.species[key.0][variant % 3],
        };
        let cart = matches!(key.0, 4 | 6);
        let iron = cart && key.1 >= 16;
        let covered = key.0 == 6;
        let straps = key.0 == Kind::Horse as usize && variant % 6 >= 3;
        for p in pieces.iter()
            .chain(kit.saddle.iter().filter(|_| saddled))
            .chain(kit.harness.iter().filter(|_| straps))
        {
            if iron && joint(p) > 0 {
                continue;
            }
            if key.0 == 5
                && ((key.1 & 1 == 0 && p.name.contains("_5095a3_"))
                    || (key.1 & 2 == 0 && p.name.contains("_dfa044_")))
            {
                continue;
            }
            let id = *joints[joint(p)].get_or_insert_with(|| {
                c.spawn((ChildOf(root), Transform::default(), Visibility::Inherited))
                    .id()
            });
            p.place(c, id, Vec3::ZERO);
        }
        if (key.0 < 4 || matches!(key.0, WOLF | BEAR)) && let Some(head) = joints[1] {
            c.entity(head).insert(AnimalHead);
        }
        if iron {
            for (index, z) in if covered {
                vec![(1, 0.74), (2, -0.74)]
            } else {
                vec![(1, 0.)]
            } {
                let axle = c
                    .spawn((ChildOf(root), Transform::IDENTITY, Visibility::Inherited))
                    .id();
                joints[index] = Some(axle);
                for sign in [-1., 1.] {
                    let hub = vec3(sign * if covered { 1.059 } else { 0.728 }, 0.48, z);
                    for part in &kit.iron {
                        part.place(c, axle, -hub);
                    }
                }
            }
        }
        if cart {
            for i in 0..key.1 % 16 {
                let (x, y, z) = if covered {
                    (
                        ((i % 3) as f32 - 1.) * 0.51,
                        0.719 + (i / 6) as f32 * 0.455,
                        -0.674 + ((i / 3) % 2) as f32 * 0.614,
                    )
                } else {
                    (
                        if i % 2 == 0 { -0.25 } else { 0.25 },
                        0.659,
                        if i < 2 { -0.455 } else { 0.065 },
                    )
                };
                let box_root = c
                    .spawn((
                        ChildOf(root),
                        Transform::from_xyz(x, y, z).with_scale(Vec3::splat(0.563)),
                        Visibility::Inherited,
                    ))
                    .id();
                for p in crates {
                    p.place(c, box_root, Vec3::ZERO);
                }
            }
        }
        Self { root, joints, key }
    }
}
fn slack(links: &mut Vec<(Vec3, Vec3)>, start: Vec3, end: Vec3, dip: f32) {
    let mid = (start + end) * 0.5 - Vec3::Y * dip;
    links.extend([(start, mid), (mid, end)]);
}
fn animate(
    mut c: Commands,
    town: Res<Town>,
    edit: Res<Edit>,
    kit: Res<Kit>,
    land: Res<crate::town_land::Landscape>,
    time: Res<Time>,
    mut actors: Local<Vec<Actor>>,
    mut lines: Local<Vec<Entity>>,
    mut blends: Local<Vec<Blend>>,
    mut transforms: Query<&mut Transform>,
    mut visibility: Query<&mut Visibility>,
) {
    if kit.is_changed() {
        for actor in actors.drain(..) {
            c.entity(actor.root).try_despawn();
        }
    }
    let f = &town.map.colony.fauna;
    let mut i = 0;
    let mut links = Vec::new();
    if town.active && town.map.view_floor.is_none() {
        let mut show = |key: (usize, usize),
                        position: Vec3,
                        rotation: Quat,
                        scale: f32,
                        pose: &[Transform],
                        attached: bool| {
            if actors
                .get(i)
                .is_none_or(|a| a.key != key || !transforms.contains(a.root))
            {
                let actor = Actor::spawn(&mut c, &kit, key, land.crates(), land.ashfall());
                if i < actors.len() {
                    let old = std::mem::replace(&mut actors[i], actor);
                    if transforms.contains(old.root) {
                        c.entity(old.root).despawn();
                    }
                } else {
                    actors.push(actor)
                }
            }
            let a = &actors[i];
            c.entity(a.root).insert(PickRoot(i));
            i += 1;
            let root = Transform::from_translation(position)
                .with_rotation(rotation)
                .with_scale(Vec3::splat(scale));
            let visible = if town.map.fog.live(position) && (attached || edit.player.as_ref().is_none_or(|p| p.sees(position, 0))) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if let Ok(mut tr) = transforms.get_mut(a.root) {
                *tr = root;
                if let Ok(mut v) = visibility.get_mut(a.root) {
                    *v = visible
                }
            } else {
                c.entity(a.root).insert((root, visible));
            }
            if visible == Visibility::Hidden { return; }
            for (&id, &tr) in a.joints.iter().zip(pose) {
                if let Some(id) = id {
                    if let Ok(mut current) = transforms.get_mut(id) {
                        *current = tr
                    } else {
                        c.entity(id).insert(tr);
                    }
                }
            }
        };
        blends.resize_with(f.animals.len(), Blend::default);
        for (j, a) in f.animals.iter().enumerate() {
            let blend = &mut blends[j];
            let weight = 1. - (-time.delta_secs() * 7.).exp();
            blend.grazing += ((a.grazing as u8 as f32) - blend.grazing) * weight;
            blend.resting += ((a.resting as u8 as f32) - blend.resting) * weight;
            let pose = pose(a, time.elapsed_secs() + j as f32 * 2.17, blend);
            let cart = f.carts.iter().find(|c| {
                c.mate == Some(j) || (crate::town_fauna::cart_horse(c) == Some(j) && c.order == 0)
            });
            let mounted = edit.player.as_ref().is_some_and(|p| {
                cart.is_some_and(|c| crate::town_fauna::riding_cart(&town.map, p.index, c))
                    || crate::town_fauna::ridden(&town.map) == Some(j)
            });
            // Match the posed glove and the moving head, including juvenile scale.
            if !a.kind.predator()
                && let Some(handler) = crate::town_colony::escort::handler(&town.map, j)
                && town.map.fog.live(a.position) && edit.player.as_ref().is_none_or(|p| p.sees(a.position,0))
            {
                let hand = handler.position + Quat::from_rotation_y(handler.heading)
                    * crate::town_colony::escort::GRIP;
                let animal_rotation = Quat::from_rotation_y(a.heading);
                let local = match a.kind {
                    Kind::Horse | Kind::Deer => pose[1].transform_point(vec3(0.13, 1.756, 0.962)),
                    Kind::Chicken | Kind::Turkey => pose[1].transform_point(vec3(0., 0.39, 0.2)),
                    Kind::Wolf | Kind::Bear => unreachable!("predators cannot be led"),
                } * size(a.kind)
                    * crate::town_fauna::life::scale(a);
                let muzzle = a.position + animal_rotation * local;
                let dip = (0.32 - hand.distance(muzzle)*0.10).clamp(0.045,0.21);
                let mut last=hand;
                for step in 1..=8 {
                    let u=step as f32/8.;
                    let next = hand.lerp(muzzle,u) - Vec3::Y * (4.*dip*u*(1.-u));
                    links.push((last,next));
                    last=next;
                }
            }
            if a.kind == Kind::Horse
                && town.map.fog.live(a.position) && (mounted || edit.player.as_ref().is_none_or(|p| p.sees(a.position, 0)))
            {
                let world = |p: Vec3| a.position + Quat::from_rotation_y(a.heading) * p * crate::town_fauna::life::scale(a);
                let bridle =
                    |side: f32| world(pose[1].transform_point(vec3(side * 0.207, 1.756, 0.962)));
                if let Some(pin) = a.tether {
                    let q = Vec3::from_array(pin);
                    let side = if bridle(1.).distance(q) < bridle(-1.).distance(q) {
                        1.
                    } else {
                        -1.
                    };
                    slack(&mut links, bridle(side), q, 0.16);
                }
                if let Some(c) = cart {
                    let deck = |p: Vec3| c.position + c.rotation(f) * p;
                    let side =
                        if (Quat::from_rotation_y(-c.heading) * (a.position - c.position)).x > 0. {
                            1.
                        } else {
                            -1.
                        };
                    for sign in [-1., 1.] {
                        let pin = if c.covered {
                            vec3(side * 0.575 + sign * 0.21, 0.88, 1.08)
                        } else {
                            vec3(sign * 0.427, 0.86, 2.27)
                        };
                        slack(
                            &mut links,
                            world(pose[0].transform_point(vec3(sign * 0.33, 1.11, 0.61))),
                            deck(pin),
                            0.045,
                        );
                    }
                }
                if mounted
                    && let Some(player) = edit.player.as_ref()
                    && let Some((seat, angle)) = crate::town_fauna::seat(&town.map, player.index)
                {
                    for side in [-1., 1.] {
                        let hand =
                            seat + Quat::from_rotation_y(angle) * vec3(side * 0.196, 0.267, 0.397);
                        slack(&mut links, bridle(side), hand, 0.081);
                    }
                }
            }
            show(
                (
                    actor_key(a.kind),
                    (if a.kind == Kind::Horse && a.variant == crate::town_fauna::ASHFALL {
                        6 + if a.hitched { 3 } else { 0 }
                    } else {
                        a.variant % 3 + if a.hitched { 3 } else { 0 }
                    }) | if a.saddle_wear.is_some() { SADDLED } else { 0 },
                ),
                a.position,
                Quat::from_rotation_y(a.heading),
                size(a.kind) * crate::town_fauna::life::scale(a),
                &pose,
                mounted,
            );
        }
        for cart in &f.carts {
            let hub = Vec3::Y * 0.48 + Vec3::Z * if cart.covered { 0.74 } else { 0. };
            let rear = vec3(0., 0.48, -0.74);
            show(
                (
                    if cart.covered { 6 } else { 4 },
                    cart.boxes.min(if cart.covered { 12 } else { 4 })
                        + if cart.iron { 16 } else { 0 },
                ),
                cart.position,
                cart.rotation(f),
                1.,
                &[
                    Transform::IDENTITY,
                    pivot(hub, hub, Quat::from_rotation_x(cart.distance / 0.48)),
                    pivot(rear, rear, Quat::from_rotation_x(cart.distance / 0.48)),
                ],
                edit.player
                    .as_ref()
                    .is_some_and(|p| crate::town_fauna::riding_cart(&town.map, p.index, cart)),
            );
        }
        for &pos in &f.troughs {
            show(
                (5, (f.water > 0) as usize + 2 * (f.grain > 0) as usize),
                pos,
                Quat::IDENTITY,
                1.,
                &[],
                false,
            )
        }
    }
    for (index, &(start, end)) in links.iter().enumerate() {
        let axis = end - start;
        let tr = Transform::from_translation(start)
            .with_rotation(Quat::from_rotation_arc(Vec3::Z, axis.normalize_or(Vec3::Z)))
            .with_scale(vec3(1., 1., axis.length().max(0.001)));
        if let Some(&id) = lines.get(index)
            && let Ok(mut v) = transforms.get_mut(id)
        {
            *v = tr;
            continue;
        }
        let id = c.spawn((TownRoot, tr, Visibility::Inherited)).id();
        for part in &kit.line {
            part.place(&mut c, id, Vec3::ZERO);
        }
        if index == lines.len() {
            lines.push(id)
        } else {
            lines[index] = id
        }
    }
    for id in lines.drain(links.len()..) {
        if transforms.contains(id) {
            c.entity(id).despawn();
        }
    }
    for a in actors.drain(i..) {
        if transforms.contains(a.root) {
            c.entity(a.root).despawn();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn courser_jump_tracks_saddle_and_reaches_before_landing() {
        use crate::town_fauna as fauna;
        let mut m = crate::town::Map::blank(48);
        m.objects.push(crate::town::Object::at("Villager", 0, 0, 0));
        fauna::tick(&mut m, 0.1);
        m.colony.fauna.animals[0].saddle_wear = Some(0);
        fauna::mount(&mut m, 0, 0, false);
        fauna::mounted_jump(&mut m);
        let mut last = Vec3::ZERO;
        for frame in 0..=60 {
            let a = &m.colony.fauna.animals[0];
            let joints = pose(a, 0., &Blend::default());
            let hoof = joints[11].transform_point(vec3(0., 0.1, 0.492));
            let back = joints[13].transform_point(vec3(0., 0.1, -0.492));
            assert!(saddle(a).distance(joints[0].transform_point(Vec3::Y * 1.49)) < 0.001);
            assert!(frame == 0 || hoof.distance(last) < 0.28);
            last = hoof;
            match frame {
                8 => assert!(hoof.y > back.y && back.z < -0.6),
                21 => assert!(hoof.y > 0.55 && back.y > 0.45),
                34 => assert!(hoof.z > 0.65 && hoof.y < back.y),
                49 => assert!(saddle(a).y < 1.43),
                60 => assert!(hoof.distance(vec3(0., 0.1, 0.492)) < 0.001),
                _ => {}
            }
            if std::env::var_os("HEARTH_JUMP_REVIEW").is_some() {
                println!(
                    "FRAME {} {:?}",
                    a.clearance,
                    joints.map(|j| j.compute_matrix().to_cols_array())
                );
            }
            fauna::ride(&mut m, Vec3::ZERO, false, 1. / 60.);
        }
    }
    #[test]
    fn collapse_ends_in_saved_pose() {
        for k in [Kind::Horse, Kind::Deer, Kind::Chicken, Kind::Turkey] {
            let mut f = Fall {
                elapsed: 0.,
                start: Box::new([Transform::IDENTITY; 15]),
            };
            assert_eq!(collapse(k, 0, Some(&f)).0, Transform::IDENTITY);
            f.elapsed = duration(k) * 0.5;
            let mid = collapse(k, 0, Some(&f));
            assert!(mid.0.rotation.x.abs() > 0.01 && mid.1[3] != mid.1[4]);
            f.elapsed = duration(k);
            let (root, joints) = collapse(k, 0, Some(&f));
            assert_eq!(root, collapse(k, 0, None).0);
            assert_eq!(joints, collapse(k, 0, None).1);
            assert!(joints[1].rotation.x > 0.);
        }
    }
    #[test]
    fn gallop_cadence_and_ground_contact() {
        for speed in [4.1, 7.15, 11.] {
            let cycles = horse_cycle_distance(speed, speed) / STRIDE;
            assert!((1.7..2.3).contains(&cycles));
            let length = horse_stride(speed);
            let start = step(0., length).0;
            for frame in 1..=4 {
                let elapsed = frame as f32 / 60.;
                let (z, lift) = step(cycles * elapsed, length);
                assert_eq!(lift, 0.);
                assert!((speed * elapsed + z - start).abs() < 0.00001);
            }
        }
        assert!(bob(STRIDE * 0.5, 11.).abs() < 0.00001);
    }
    #[test]
    fn hoof_stance_is_planted_and_knee_meets() {
        for n in 0..4 {
            for k in 0..=160 {
                let u = k as f32 / 160.;
                let (z, h) = step(u, STRIDE);
                let [a, b, c] = leg(n, z, h * 0.18, bob(u * STRIDE, 2.));
                let knee = vec3(0., 0.55, if n < 2 { 0.492 } else { -0.492 });
                assert!(a.transform_point(knee).distance(b.transform_point(knee)) < 0.0001);
                if u <= 0.5 {
                    assert!(c.translation.y.abs() < 0.00001);
                    assert!((u * STRIDE + c.translation.z - STRIDE * 0.25).abs() < 0.00001);
                }
            }
        }
        assert_eq!(step(0., STRIDE), step(1., STRIDE));
    }
}
pub(crate) fn outfit(name: &str) -> usize {
    name.as_bytes().first().copied().unwrap_or(0) as usize % 2
}

#[path = "../../../content/workshop/motion.rs"]
pub(crate) mod workshop_motion;

#[path = "../../../content/library/animals.rs"]
pub(crate) mod library_animals;
