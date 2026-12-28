//! Local-space motion for the two wood fires. All bands of a flame share a pivot.
use crate::{
    art::Piece,
    town::{Map, Object, Town},
};
use bevy::{pbr::NotShadowCaster, prelude::*, render::view::RenderLayers};

/// Saved gameplay state. `None` on legacy hearths means a fresh, lit fire.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct State {
    pub lit: bool,
    pub fuel: f32,
    pub wet: f32,
}
impl Default for State {
    fn default() -> Self {
        Self {
            lit: true,
            fuel: 1800.,
            wet: 0.,
        }
    }
}

fn hearth(o: &Object) -> bool {
    matches!(o.kind.as_str(), "Firepit" | "Fireplace")
}
pub(crate) fn lit(o: &Object) -> bool {
    hearth(o)
        && o.fire
            .as_ref()
            .is_none_or(|s| s.lit && s.fuel > 0. && s.wet < 1.)
}
pub(crate) fn douse(o: &mut Object, water: f32) -> bool {
    if !hearth(o) || water <= 0. {
        return false;
    }
    let s = o.fire.get_or_insert_with(State::default);
    s.wet = (s.wet + water).clamp(0., 1.);
    if s.wet >= 0.15 {
        s.lit = false;
    }
    true
}
pub(crate) fn refuel(o: &mut Object, seconds: f32) -> bool {
    if !hearth(o) || seconds <= 0. {
        return false;
    }
    let s = o.fire.get_or_insert_with(State::default);
    s.fuel = (s.fuel + seconds).min(7200.);
    true
}
pub(crate) fn relight(o: &mut Object) -> bool {
    if !hearth(o) {
        return false;
    }
    let s = o.fire.get_or_insert_with(State::default);
    if s.fuel <= 0. || s.wet >= 0.15 {
        return false;
    }
    s.lit = true;
    true
}

/// Share active fires and reachable vertical openings between exposure and the heat map.
pub(crate) struct Thermal<'a> {
    fires: Vec<(Vec3, i32, f32)>,
    walls: Vec<(&'a Object, bevy::math::Affine3A)>,
    tall_rooms: Vec<(&'a Object, bevy::math::Affine3A)>,
    terrain: &'a Map,
}
impl<'a> Thermal<'a> {
    pub(crate) fn new(m: &'a Map) -> Self {
        let fires: Vec<_> = m
            .objects
            .iter()
            .filter(|o| lit(o) && o.build_step.is_none())
            .map(|o| {
                (
                    m.frame(o).transform_point(o.center().with_y(m.base(o))),
                    o.level,
                    1.,
                )
            })
            .collect();
        // Without heat sources there is no route through stairs or rooms to trace.
        if fires.is_empty() {
            return Self { fires, walls: Vec::new(), tall_rooms: Vec::new(), terrain: m };
        }
        let walls: Vec<_> = m.objects
                .iter()
                .filter(|o| barrier(o) && o.build_step.is_none())
                .map(|o| (o, m.frame(o).compute_affine().inverse()))
                .collect();
        let shafts: Vec<_> = m
            .objects
            .iter()
            .filter(|o| {
                crate::construction::access_piece(o)
                    && o.mine_floor.is_none()
                    && o.build_step.is_none()
            })
            .filter_map(|o| {
                let access = crate::construction::access(m, o)?;
                let frame = m.frame(o);
                let foot = frame.transform_point(access.foot);
                let head = frame.transform_point(access.head);
                if !supports_thermal_floor(m, foot, access.lower)
                    || !supports_thermal_floor(m, head, access.upper)
                {
                    return None;
                }
                Some((access.lower, access.upper, foot, head))
            })
            .collect();
        let mut fires = fires;
        // Precompute the vertical heat routes once. The map and fire states are unchanged
        // while this snapshot serves a simulation tick or map-overlay frame.
        for _ in 0..6 {
            let mut added = Vec::new();
            for &(source, source_level, power) in &fires {
                for &(lower, upper, foot, head) in &shafts {
                    let pair = if source_level == lower {
                        Some((foot, upper, head))
                    } else if source_level == upper {
                        Some((head, lower, foot))
                    } else {
                        None
                    };
                    let Some((entry, dest_level, dest)) = pair else {
                        continue;
                    };
                    let amount = power * (1. - source.distance(entry) / 4.);
                    if amount > 0. && thermal_unblocked(&walls, source, entry, source_level) {
                        added.push((dest, dest_level, amount * 0.62));
                    }
                }
            }
            if added.is_empty() {
                break;
            }
            for source in added {
                if !fires.iter().any(|&(at, l, power)| {
                    l == source.1 && at.distance_squared(source.0) < 0.01 && power >= source.2
                }) {
                    fires.push(source);
                }
            }
        }
        let tall_rooms = m
            .objects
            .iter()
            .filter(|o| crate::town::home(o) && o.double_height && o.build_step.is_none())
            .map(|o| (o, m.frame(o).compute_affine().inverse()))
            .collect();
        Self {
            fires,
            walls,
            tall_rooms,
            terrain: m,
        }
    }
    pub(crate) fn warmth(&self, pos: Vec3) -> f32 {
        if self.fires.is_empty() { return 0.; }
        let level = self.floor_at(pos);
        self.fires
            .iter()
            .map(|&(at, source_level, power)| {
                if level != Some(source_level) {
                    return 0.;
                }
                let value = power * (1. - at.distance(pos) / 4.);
                if value <= 0. {
                    return 0.;
                }
                if !thermal_unblocked(&self.walls, at, pos, source_level) {
                    return 0.;
                }
                value
            })
            .fold(0., f32::max)
            .clamp(0., 1.)
    }
    fn floor_at(&self, pos: Vec3) -> Option<i32> {
        self.tall_rooms
            .iter()
            .find_map(|(o, inv)| {
                let local = inv.transform_point3(pos);
                (o.contains(local.xz().floor().as_ivec2())
                    && local.y >= self.terrain.base(o) - 0.1
                    && local.y <= self.terrain.base(o) + crate::town::LEVEL * 2.)
                    .then_some(o.level)
            })
            .or_else(|| {
                self.walls.iter().find_map(|(o, inv)| {
                    if !crate::town::home(o) {
                        return None;
                    }
                    let local = inv.transform_point3(pos);
                    (o.contains(local.xz().floor().as_ivec2())
                        && (local.y - self.terrain.base(o) - 0.2).abs() < crate::town::LEVEL * 0.5)
                        .then_some(o.level)
                })
            })
            .or_else(|| {
                let at = pos.xz().floor().as_ivec2();
                if self.terrain.inside(at)
                    && (pos.y - self.terrain.tile(at.x, at.y).height as f32 * 0.25).abs()
                        < crate::town::LEVEL * 0.5
                {
                    Some(0)
                } else {
                    let height = (pos.y / crate::town::LEVEL).round() as i32;
                    (height >= 0).then_some(height)
                }
            })
    }
    pub(crate) fn room_temperature(&self, m: &Map, o: &Object, ambient: i32) -> f32 {
        let frame = m.frame(o);
        let points = [
            vec3(0.5, 0., 0.5),
            vec3(o.w as f32 - 0.5, 0., 0.5),
            vec3(0.5, 0., o.d as f32 - 0.5),
            vec3(o.w as f32 - 0.5, 0., o.d as f32 - 0.5),
            vec3(o.w as f32 * 0.5, 0., o.d as f32 * 0.5),
        ];
        let heights = if o.double_height {
            vec![0.3, crate::town::LEVEL + 0.3]
        } else {
            vec![0.3]
        };
        let (sum, n) = points
            .into_iter()
            .flat_map(|p| {
                heights
                    .iter()
                    .map(move |h| frame.transform_point(p.with_y(m.base(o) + *h)))
            })
            .fold((0., 0usize), |(sum, n), p| (sum + self.warmth(p), n + 1));
        let warmth = sum / n.max(1) as f32;
        let ambient = ambient as f32;
        ambient + warmth * if ambient < 12. { 12. - ambient } else { 8. }
    }
}
pub(crate) fn warmth_at(m: &Map, pos: Vec3) -> f32 {
    Thermal::new(m).warmth(pos)
}
fn barrier(o: &Object) -> bool {
    o.kind == "Wall" || crate::town::home(o)
}

fn supports_thermal_floor(m: &Map, p: Vec3, level: i32) -> bool {
    m.objects.iter().any(|o| {
        if o.level != level
            || o.mine_floor.is_some()
            || !(crate::town::home(o) || o.kind == "Floor")
        {
            return false;
        }
        let local = m.frame(o).compute_affine().inverse().transform_point3(p);
        o.contains(local.xz().floor().as_ivec2())
    }) || (level == 0 && {
        let cell = p.xz().floor().as_ivec2();
        m.inside(cell) && m.tile(cell.x, cell.y).kind != "Water"
    })
}

// Use the same solid walls and room boundaries for nearby work lights as for heat.
pub(crate) fn light_reaches(m:&Map, from:Vec3, to:Vec3)->bool {
    if from.xz().distance_squared(to.xz()) < 0.001 { return true; }
    m.objects.iter().filter(|o| barrier(o) && o.build_step.is_none()).all(|o| {
        let frame=m.frame(o);
        let base=frame.transform_point(o.center().with_y(m.base(o))).y;
        from.y < base-0.3 || from.y >= base+crate::town::LEVEL
            || thermal_unblocked(&[(o,frame.compute_affine().inverse())],from,to,o.level)
    })
}

fn thermal_unblocked(
    walls: &[(&Object, bevy::math::Affine3A)],
    from: Vec3,
    to: Vec3,
    level: i32,
) -> bool {
    for (wall, inverse) in walls {
        if wall.level != level {
            continue;
        }
        let a = inverse.transform_point3(from).xz();
        let b = inverse.transform_point3(to).xz();
        if wall.kind == "Wall" {
            let direction =
                [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X][wall.yaw.rem_euclid(4) as usize];
            let rel = wall.pos().as_vec2() + Vec2::splat(0.5) + direction * 0.5;
            let delta = b - a;
            let fraction = (rel - a).dot(direction) / delta.dot(direction);
            if (0. ..=1.).contains(&fraction)
                && (a + delta * fraction).distance_squared(rel) <= 0.251
            {
                return false;
            }
        } else if wall.contains(a.floor().as_ivec2()) != wall.contains(b.floor().as_ivec2()) {
            return false;
        }
    }
    true
}

/// Sample the visible storey, including raised foundations and rotated rooms.
/// Mine heights use quarter metres, unlike the building storey selector.
pub(crate) struct HeatMap<'a> {
    town: &'a Town,
    thermal: Thermal<'a>,
    floors: Vec<(&'a Object, bevy::math::Affine3A, f32)>,
}
impl<'a> HeatMap<'a> {
    pub(crate) fn new(town: &'a Town) -> Self {
        let m = &town.map;
        let level = town
            .room_hover
            .map(|h| h.1)
            .unwrap_or_else(|| if town.cut == 99 { 0 } else { town.cut });
        let floors = m
            .objects
            .iter()
            .filter(|o| {
                crate::town::home(o)
                    && o.level == level
                    && o.mine_floor == m.view_floor
                    && o.build_step.is_none()
            })
            .map(|o| (o, m.frame(o).compute_affine().inverse(), m.base(o) + 0.12))
            .collect();
        Self {
            town,
            thermal: Thermal::new(m),
            floors,
        }
    }
    pub(crate) fn sample(&self, cell: IVec2) -> (f32, f32) {
        let m = &self.town.map;
        let p = vec3(cell.x as f32 + 0.5, 0., cell.y as f32 + 0.5);
        let y = self
            .floors
            .iter()
            .find_map(|(o, inv, base)| {
                o.contains(inv.transform_point3(p).xz().floor().as_ivec2())
                    .then_some(*base)
            })
            .unwrap_or_else(|| {
                m.view_floor
                    .unwrap_or_else(|| m.tile(cell.x, cell.y).height) as f32
                    * 0.25
            });
        let warmth = self.thermal.warmth(p.with_y(y + 0.2)).clamp(0., 1.);
        let ambient = self.town.weather[2] as f32;
        // Below 12 C this uses the same comfort threshold as cold exposure.
        let apparent = ambient + warmth * if ambient < 12. { 12. - ambient } else { 8. };
        (y, apparent)
    }
}

/// Advance hearth fuel, rain exposure and garment moisture using simulated seconds.
pub(crate) fn advance(t: &mut Town, dt: f32) {
    if dt <= 0. {
        return;
    }
    let rain = crate::town_weather::precipitation(t.weather).0;
    let temp = t.weather[2] as f32;
    let m = &mut t.map;
    let mut covered = std::collections::HashSet::new();

    for o in m.objects.iter().filter(|o| barrier(o)) {
        if o.kind == "Wall" || o.roof == 3 {
            continue;
        }
        for x in o.x..o.x + o.w {
            for z in o.z..o.z + o.d {
                covered.insert((x, z));
            }
        }
    }
    for i in 0..m.objects.len() {
        if !hearth(&m.objects[i]) {
            continue;
        }
        let at = m.objects[i].pos();
        let flooded = m.inside(at) && m.water_depth(at) > 0 && m.objects[i].level == 0;
        let o = &mut m.objects[i];
        if flooded {
            douse(o, 1.);
            continue;
        }
        let s = o.fire.get_or_insert_with(State::default);
        let sheltered = covered.contains(&(o.x, o.z));
        if rain > 0.02 && !sheltered {
            s.wet = (s.wet + rain * dt / 90.).clamp(0., 1.);
            if s.wet >= 0.15 {
                s.lit = false;
            }
        } else {
            s.wet = (s.wet - dt / if sheltered { 45. } else { 180. }).max(0.);
        }
        if s.lit {
            s.fuel = (s.fuel - dt).max(0.);
            if s.fuel == 0. {
                s.lit = false;
            }
        }
    }
    let thermal = Thermal::new(m);
    let actors: Vec<_> = m
        .objects
        .iter()
        .enumerate()
        .filter_map(|(i, o)| {
            let pos = o.person.as_ref()?.position;
            Some((i, pos, thermal.warmth(pos)))
        })
        .collect();
    for (i, pos, warmth) in actors {
        let tile = IVec2::new(pos.x.floor() as i32, pos.z.floor() as i32);
        let water = if m.inside(tile) {
            m.water_depth(tile) as f32
        } else {
            0.
        };
        let sheltered = covered.contains(&(tile.x, tile.y));

        let exposure = {
            let Some(pawn) = m.objects[i].person.as_mut() else {
                continue;
            };
            let inside_warmth = (pawn.warming() || pawn.seated_at().is_some()) && warmth > 0.;
            let wet_rate = if water > 0. {
                rain * 1.5 + 2. + water * 0.5
            } else if !sheltered {
                rain * 1.5
            } else {
                0.
            };
            if wet_rate > 0. {
                pawn.care.wet = (pawn.care.wet + dt * wet_rate).clamp(0., 100.);
                pawn.care.moisture_change += dt * wet_rate;
            } else {
                let dry_rate = if inside_warmth {
                    5.
                } else if sheltered {
                    0.4
                } else {
                    0.18
                };
                pawn.care.wet = (pawn.care.wet - dt * dry_rate).max(0.);
                pawn.care.moisture_change -= dt * dry_rate;
            }
            let garments = pawn.care.moisture_change.trunc() as i32;
            pawn.care.moisture_change -= garments as f32;
            if garments > 0 {
                pawn.equipment.wet_clothing(garments.min(100) as u8);
            } else if garments < 0 {
                pawn.equipment.dry_clothing((-garments).min(100) as u8);
            }
            let cold = ((12. - temp) / 12.).clamp(0., 1.) * (1. - warmth);
            if pawn.care.wet > 10. {
                dt * (pawn.care.wet / 100.) * cold
            } else {
                0.
            }
        };
        if exposure > 0. {
            crate::town_health::expose(&mut m.objects[i], exposure);
        }
    }
}

#[derive(Component)]
struct Fire {
    torch: bool,
    phase: f32,
    enclosed: bool,
    preview: bool,
    at: Option<[i32; 3]>,
}

#[derive(Component)]
enum Part {
    Wick,
    Tongue(u8),
    Spark(u8),
    Light,
    Steam(u8),
}

pub(crate) fn install(app: &mut App) {
    app.add_systems(Startup, setup)
        .add_systems(Update, (attach_embers, animate));
}

#[derive(Resource)]
struct Ember(
    Handle<Mesh>,
    Handle<StandardMaterial>,
    Handle<Mesh>,
    Handle<StandardMaterial>,
);

fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    c.insert_resource(Ember(
        meshes.add(Cuboid::new(0.028, 0.046, 0.025)),
        mats.add(StandardMaterial {
            base_color: Color::srgb(1., 0.55, 0.08),
            emissive: LinearRgba::rgb(3.2, 0.76, 0.065),
            unlit: true,
            ..default()
        }),
        meshes.add(Sphere::new(0.045).mesh().uv(6, 4)),
        mats.add(StandardMaterial {
            base_color: Color::srgba(0.82, 0.86, 0.9, 0.42),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
    ));
}

fn attach_embers(mut c: Commands, ember: Res<Ember>, new: Query<(Entity, &Part), Added<Part>>) {
    for (id, part) in &new {
        if matches!(part, Part::Spark(_)) {
            c.entity(id)
                .insert((Mesh3d(ember.0.clone()), MeshMaterial3d(ember.1.clone())));
        } else if matches!(part, Part::Steam(_)) {
            c.entity(id)
                .insert((Mesh3d(ember.2.clone()), MeshMaterial3d(ember.3.clone())));
        }
    }
}

pub(crate) fn prepare(piece: &Piece, mats: &mut Assets<StandardMaterial>) {
    if torch_flame(piece) || piece.name.contains("_flame") || piece.name.contains("_bright_core") {
        let mat = mats.get_mut(&piece.mat).unwrap();
        let color = mat.base_color.to_linear();
        mat.emissive = LinearRgba::rgb(color.red * 2.6, color.green * 1.45, color.blue * 0.55);
    }
}

fn torch_flame(piece: &Piece) -> bool {
    piece.name.starts_with("torch_")
        && ["_fire", "_tip", "_core"]
            .iter()
            .any(|s| piece.name.ends_with(s))
}

pub(crate) const TORCH_WICK: f32 = 0.525;

pub(crate) fn torch(c: &mut Commands, root: Entity, pieces: &[Piece]) {
    // The three colored bands meet at the wrapping, 0.525 m above the butt.
    let pivot = Vec3::Y * TORCH_WICK;
    let fire = c
        .spawn((
            ChildOf(root),
            Transform::from_translation(pivot),
            Visibility::Inherited,
            Fire {
                torch: true,
                enclosed: false,
                preview: false,
                at: None,
                phase: root.index() as f32 * 0.137 % 19.,
            },
        ))
        .id();
    let wick = c
        .spawn((
            ChildOf(fire),
            Part::Wick,
            Transform::IDENTITY,
            Visibility::Inherited,
        ))
        .id();
    for piece in pieces {
        if torch_flame(piece) {
            let id = piece.place(c, wick, pivot);
            c.entity(id).insert(NotShadowCaster);
        } else {
            piece.place(c, root, Vec3::ZERO);
        }
    }
    for i in 0..7 {
        c.spawn((
            ChildOf(fire),
            Part::Spark(i),
            NotShadowCaster,
            Visibility::Inherited,
            Transform::IDENTITY,
        ));
    }
    c.spawn((
        ChildOf(fire),
        Part::Light,
        Transform::from_xyz(0., 0.155, 0.),
        torch_light(0.),
    ));
}

pub(crate) fn moving(name: &str) -> bool {
    name.contains("_flame") || name.contains("_bright_core") || name.contains("_ember_spark")
}

pub(crate) fn spawn(
    c: &mut Commands,
    root: Entity,
    pieces: &[Piece],
    enclosed: bool,
    phase: f32,
    preview: bool,
) {
    spawn_at(c, root, pieces, enclosed, phase, preview, None);
}

pub(crate) fn spawn_at(
    c: &mut Commands,
    root: Entity,
    pieces: &[Piece],
    enclosed: bool,
    phase: f32,
    preview: bool,
    at: Option<[i32; 3]>,
) {
    let layer = if preview {
        RenderLayers::layer(24)
    } else {
        RenderLayers::default()
    };
    let fire = c
        .spawn((
            ChildOf(root),
            Transform::IDENTITY,
            Visibility::Inherited,
            Fire {
                torch: false,
                phase,
                enclosed,
                preview,
                at,
            },
        ))
        .id();
    let tongues: [Entity; 4] = std::array::from_fn(|i| {
        c.spawn((
            ChildOf(fire),
            Part::Tongue(i as u8),
            Transform::IDENTITY,
            Visibility::Inherited,
        ))
        .id()
    });
    for p in pieces {
        let lane = if p.name.contains("_bright_core") {
            3
        } else if p.name.contains("_flame") {
            if p.name.ends_with(".001") {
                1
            } else if p.name.ends_with(".002") {
                2
            } else {
                0
            }
        } else {
            continue;
        };
        let id = p.place(c, tongues[lane], Vec3::ZERO);
        c.entity(id).insert((NotShadowCaster, layer.clone()));
    }
    for i in 0..6 {
        c.spawn((
            ChildOf(fire),
            Part::Spark(i),
            layer.clone(),
            NotShadowCaster,
            Visibility::Inherited,
            Transform::IDENTITY,
        ));
    }
    for i in 0..3 {
        c.spawn((
            ChildOf(fire),
            Part::Steam(i),
            layer.clone(),
            Visibility::Inherited,
            Transform::from_scale(Vec3::ZERO),
        ));
    }
    let position = if enclosed {
        vec3(0., 0.37, 0.265)
    } else {
        vec3(0., 0.27, 0.)
    };
    c.spawn((
        ChildOf(fire),
        Part::Light,
        Transform::from_translation(position),
        layer,
        PointLight {
            color: Color::srgb(1., 0.53, 0.17),
            intensity: 0.,
            radius: 0.105,
            range: if preview { 18. } else { 2.65 },
            ..default()
        },
    ));
}

fn torch_light(intensity: f32) -> PointLight {
    PointLight {
        color: Color::srgb(1., 0.65, 0.30),
        intensity,
        range: 18.,
        radius: 0.16,
        ..default()
    }
}

fn torch_power(night: f32) -> f32 {
    2100. + 72900. * night
}

fn pulse(t: f32) -> f32 {
    1. + 0.125 * (8.7 * t + 0.6 * (3.1 * t).sin()).sin()
        + 0.067 * (15.41 * t).sin()
        + 0.029 * (25.9 * t).cos()
}

fn tongue(t: f32, energy: f32, lane: u8, enclosed: bool) -> Transform {
    let i = lane as usize;
    let base = if enclosed { 0.21 } else { 0.086 };
    let pivot = vec3(
        [-0.074, 0.01, 0.085, -0.012][i],
        base,
        if enclosed { 0.079 } else { 0. },
    );
    let local = t * (10.7 + i as f32) + i as f32 * 2.07;
    let height = energy + 0.105 * local.sin();
    let width = 1. - 0.32 * (height - 1.);
    let rotation = Quat::from_rotation_z(0.105 * (5.4 * t).sin() + 0.095 * local.cos())
        * Quat::from_rotation_x(0.082 * (local * 0.72).sin());
    let scale = vec3(width, height, width);
    Transform {
        translation: pivot - rotation * (scale * pivot),
        rotation,
        scale,
    }
}

fn spark(t: f32, slot: u8, enclosed: bool) -> Transform {
    let i = slot as f32;
    let cycle = t * (0.53 + i * 0.041) + i * 0.621;
    let u = cycle.rem_euclid(1.);
    let seed = i * 11.3 + cycle.floor() * 4.37;
    let drift = (seed + 6. * u).sin();
    let (base, rise, z) = if enclosed {
        (0.32, 0.33, 0.125)
    } else {
        (0.19, 0.59, 0.)
    };
    let size = (u * std::f32::consts::PI).sin().max(0.001)
        * (0.43 + 0.13 * seed.cos())
        * if enclosed { 1.35 } else { 1. };
    Transform::from_xyz(
        0.06 * seed.cos() + (0.035 + 0.056 * u) * drift,
        base + rise * u * (0.91 + 0.09 * seed.sin()),
        z + 0.035 * (seed + u * 4.).cos(),
    )
    .with_rotation(Quat::from_rotation_z(seed + u * 4.))
    .with_scale(Vec3::splat(size))
}

// Band-limited steam with an initial burst and sparse crackling droplets.
fn hiss(quiet: bool) -> &'static [u8] {
    static WAV: [std::sync::OnceLock<Vec<u8>>; 2] = [const { std::sync::OnceLock::new() }; 2];
    WAV[quiet as usize].get_or_init(|| {
        let rate = 22050u32;
        let n = 18000u32;
        let mut data = Vec::with_capacity((44 + n * 2) as usize);
        data.extend(b"RIFF");
        data.extend((36 + n * 2).to_le_bytes());
        data.extend(b"WAVEfmt ");
        data.extend(16u32.to_le_bytes());
        data.extend([1, 0, 1, 0]);
        data.extend(rate.to_le_bytes());
        data.extend((2 * rate).to_le_bytes());
        data.extend([2, 0, 16, 0]);
        data.extend(b"data");
        data.extend((n * 2).to_le_bytes());
        let (mut seed, mut low, mut crack) = (14537u32, 0f32, 0f32);
        for i in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = seed as f32 / 2147483648. - 1.;
            let t = i as f32 / rate as f32;
            low += 0.32 * (noise - low);
            crack = if noise > 0.998 { 0.8 } else { crack * 0.988 };
            let gain = (t * 90.).min(1.) * (-5. * t).exp() * (1. - i as f32 / n as f32);
            let sample = ((noise - low) * (0.55 + crack) + low * 0.4)
                * gain
                * if quiet { 4100. } else { 12500. };
            data.extend((sample as i16).to_le_bytes());
        }
        data
    })
}
fn animate(
    mut history: Local<std::collections::HashMap<Entity, (bool, f32)>>,
    mut last: Local<Option<f32>>,
    edit: Res<crate::editor::Edit>,
    time: Res<Time>,
    town: Res<Town>,
    menu: Res<crate::menu::Menu>,
    fires: Query<(Entity, &Fire, &Children, &GlobalTransform)>,
    mut parts: Query<(&Part, &mut Transform, Option<&mut PointLight>)>,
) {
    history.retain(|id, _| fires.contains(*id));
    for (id, fire, children, world) in &fires {
        if !fire.preview && (!town.active || menu.open) {
            continue;
        }
        let t = time.elapsed_secs() + fire.phase;
        let energy = pulse(t);
        let state = fire
            .at
            .and_then(|at| {
                town.map
                    .objects
                    .iter()
                    .find(|o| hearth(o) && o.x == at[0] && o.z == at[1] && o.level == at[2])
                    .map(|o| o.fire.unwrap_or_default())
            })
            .unwrap_or_default();
        let burning = if fire.torch {
            // Use the handle position so a tilted wall torch stays on its own face.
            town.map.torch_lit(world.transform_point(-Vec3::Y * TORCH_WICK))
        } else {
            fire.preview || fire.at.is_none() || (state.lit && state.fuel > 0. && state.wet < 1.)
        };
        let now = time.elapsed_secs();
        let prev = history.entry(id).or_insert((burning, -100.));
        if prev.0 && !burning && state.wet >= 0.15 {
            prev.1 = now;
            let distance = world.translation().distance(edit.focus);
            if distance < 36. && last.is_none_or(|t| now - t > 0.3) {
                crate::editor::play_cue(Some(hiss(distance > 13.)), false);
                *last = Some(now);
            }
        }
        prev.0 = burning;
        for id in children {
            let Ok((part, mut tr, light)) = parts.get_mut(*id) else {
                continue;
            };
            match part {
                Part::Wick | Part::Spark(_) if fire.torch && !burning => {
                    tr.scale = Vec3::ZERO;
                }
                Part::Wick => {
                    tr.scale = vec3(1. + (1. - energy) * 0.4, energy, 1.);
                    tr.rotation = Quat::from_rotation_z(0.14 * (9.1 * t).sin());
                }
                Part::Spark(i) if fire.torch => {
                    *tr = spark(t * 1.55, *i, false);
                    tr.translation.y -= 0.085;
                    tr.scale *= 1.45;
                }
                Part::Tongue(i) => {
                    *tr = if burning {
                        tongue(t, energy, *i, fire.enclosed)
                    } else {
                        Transform::from_scale(Vec3::ZERO)
                    }
                }
                Part::Spark(i) => {
                    *tr = if burning {
                        spark(t, *i, fire.enclosed)
                    } else {
                        Transform::from_scale(Vec3::ZERO)
                    }
                }
                Part::Steam(i) => {
                    if burning || now - prev.1 > 1.35 {
                        *tr = Transform::from_scale(Vec3::ZERO);
                    } else {
                        let age = (t * 0.75 + *i as f32 * 0.37).rem_euclid(1.);
                        let size = 0.04 + 0.08 * (std::f32::consts::PI * age).sin().max(0.);
                        *tr = Transform::from_xyz(
                            (*i as f32 - 1.) * 0.055,
                            0.22 + age * 0.43,
                            0.025 * (*i as f32).sin(),
                        )
                        .with_scale(Vec3::splat(size * state.wet));
                    }
                }
                Part::Light => {
                    if let Some(mut light) = light {
                        let power = if fire.torch {
                            // Work gestures temporarily shrink the hand prop. Lights ignore scale.
                            if world.affine().matrix3.y_axis.length_squared() < 0.01 {
                                0.
                            } else {
                                torch_power(town.night_factor())
                            }
                        } else if fire.preview {
                            4800.
                        } else {
                            220. + 3730. * town.night_factor()
                        };
                        light.intensity = if burning { power * energy } else { 0. };
                    }
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flame_tracks_light_and_sparks_rise_inside_each_hearth() {
        for enclosed in [true, false] {
            let mut low = 2.0_f32;
            let mut high = 0.0_f32;
            for frame in 0..240 {
                let t = frame as f32 / 60.;
                let energy = pulse(t);
                low = low.min(energy);
                high = high.max(energy);
                for lane in 0..4 {
                    let height = tongue(t, energy, lane, enclosed).scale.y;
                    assert!((height - energy).abs() < 0.106 && height > 0.6);
                }
                for slot in 0..6 {
                    let p = spark(t, slot, enclosed);
                    assert!(p.translation.y < if enclosed { 0.66 } else { 0.79 });
                    let next = spark(t + 1. / 60., slot, enclosed);
                    if next.translation.y <= p.translation.y {
                        assert!(p.scale.x < 0.04 && next.scale.x < 0.04);
                    }
                }
            }
            assert!(low < 0.9 && high > 1.1);
        }
    }

    #[test]
    fn medical_emergency_wall_blocks_warmth() {
        let mut m = Map::blank(12);
        m.objects.push(Object::at("Firepit", 0, 0, 0));
        let p = vec3(0.5, 0., 2.5);
        assert!(warmth_at(&m, p) > 0.);
        m.objects.push(Object::at("Wall", 0, 1, 0));
        assert_eq!(warmth_at(&m, p), 0.);
    }
    #[test]
    fn medical_emergency_water_douses_hearth_and_it_requires_dryness_to_relight() {
        assert_eq!(hiss(false).len(), 36044);
        let mut pit = Object::at("Firepit", 0, 0, 0);
        assert!(lit(&pit));
        assert!(douse(&mut pit, 0.2));
        assert!(!lit(&pit));
        assert!(!relight(&mut pit));
        pit.fire.as_mut().unwrap().wet = 0.;
        assert!(relight(&mut pit));
        assert!(refuel(&mut pit, 120.));
    }

    #[test]
    fn medical_emergency_exposed_fire_and_worn_clothing_accumulate_rain() {
        let mut t = Town::default();
        t.map = Map::blank(8);
        t.map.objects.push(Object::at("Firepit", 0, 0, 0));
        t.weather = [0, 100, 1];
        advance(&mut t, 20.);
        assert!(!lit(&t.map.objects[0]));
        assert!(t.map.objects[0].fire.unwrap().wet >= 0.15);

        let mut clothing = crate::town_pack::Equipment::default();
        clothing.gear = 1;
        clothing.wet_clothing(35);
        assert_eq!(clothing.clothing_wetness(), 35);
        clothing.dry_clothing(20);
        assert_eq!(clothing.clothing_wetness(), 15);
    }

    #[test]
    fn medical_emergency_rain_and_shallow_flood_wet_pawns_and_reach_health_exposure() {
        let mut t = Town::default();
        t.map = Map::blank(8);
        let mut actor = Object::at("Villager", 0, 0, 0);
        let mut pawn = crate::town_colony::Person::new(&t.map, &actor, 0);
        pawn.equipment.gear = 1;
        actor.person = Some(Box::new(pawn));
        t.map.objects.push(actor);
        t.weather = [0, 100, 5];
        advance(&mut t, 10.);
        let pawn = t.map.objects[0].person.as_ref().unwrap();
        assert!(pawn.care.wet >= 14.9);
        assert_eq!(pawn.equipment.clothing_wetness(), 15);
        assert!(
            t.map.objects[0]
                .injuries
                .as_ref()
                .unwrap()
                .clinical
                .wet_exposure
                > 0.
        );

        let at = 4 * t.map.size as usize + 4;
        t.map.tiles[at].kind = "Water".into();
        t.map.tiles[at].depth = 2;
        t.weather = [0, 0, 5];
        let before = t.map.objects[0].person.as_ref().unwrap().care.wet;
        advance(&mut t, 2.);
        assert!(t.map.objects[0].person.as_ref().unwrap().care.wet > before);
    }
}

#[cfg(test)]
mod vertical_heat_regressions {
    use super::*;

    fn two_floors(with_stairs: bool) -> Map {
        let mut m = Map::blank(20);
        let mut lower = Object::at("Cottage", 0, 0, 0);
        lower.group = 1;
        let mut upper = lower.clone();
        upper.level = 1;
        m.objects.extend([lower, upper]);
        let mut fire = Object::at("Fireplace", 1, 1, 0);
        fire.group = 1;
        m.objects.push(fire);
        if with_stairs {
            let mut stair = Object::at("Stairs", 1, 0, 0);
            stair.group = 1;
            stair.level = 0;
            m.objects.push(stair);
        }
        m
    }
    #[test]
    fn double_height_room_carries_heat_into_upper_air() {
        let mut m = Map::blank(20);
        let mut room = Object::at("Room", 0, 0, 0);
        room.double_height = true;
        room.group = 1;
        m.objects.push(room);
        let mut fire = Object::at("Fireplace", 1, 1, 0);
        fire.group = 1;
        m.objects.push(fire);
        let upper = vec3(2.5, crate::town::LEVEL + 0.3, 2.5);
        assert!(warmth_at(&m, upper) > 0.);
    }
    #[test]
    fn upstairs_heat_requires_a_real_stair_connection() {
        let open = two_floors(true);
        let upper = vec3(2.5, crate::town::LEVEL + 0.3, 2.5);
        assert!(warmth_at(&open, upper) > 0.);
        let sealed = two_floors(false);
        assert_eq!(warmth_at(&sealed, upper), 0.);
    }
}
