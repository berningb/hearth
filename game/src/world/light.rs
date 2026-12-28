use super::*;
use crate::town_glow::Halo;
use std::collections::HashMap;
use town::Town;

pub type Key = (u64, i32, IVec2, usize);
#[derive(Component)]
struct Leaf(Key, f32);

pub(crate) const FENCE_GATE: usize = usize::MAX - 1;

pub(crate) fn gate_key(o: &town::Object) -> Key {
    (o.group, o.level, o.pos(), if o.kind == "Fence Gate" { FENCE_GATE } else { usize::MAX })
}

pub(crate) fn gate_leaf(c: &mut Commands, parent: Entity, o: &town::Object, side: f32) -> Entity {
    c.spawn((ChildOf(parent), Leaf(gate_key(o), side), Transform::IDENTITY, Visibility::Inherited)).id()
}

fn gate_pose(angle: f32, side: f32, radius: f32) -> Transform {
    let hinge = Vec3::X * side * radius;
    let rotation = Quat::from_rotation_y(-side * angle);
    Transform::from_translation(hinge - rotation * hinge).with_rotation(rotation)
}

#[test]
fn both_gate_leaves_clear_the_opening() {
    for side in [-1., 1.] {
        let pose = gate_pose(-1.52, side, 1.);
        assert!(pose.transform_point(Vec3::X * side).distance(Vec3::X * side) < 0.0001);
        assert!(pose.transform_point(Vec3::ZERO).x * side > 0.94);
        assert_eq!(gate_pose(0., side, 1.), Transform::IDENTITY);
    }
}
pub fn leaf(c: &mut Commands, parent: Entity, key: Key) -> Entity {
    c.spawn((
        ChildOf(parent),
        Leaf(key, 0.),
        Transform::IDENTITY,
        Visibility::Inherited,
    ))
    .id()
}
pub(crate) fn open_doors(
    town: &Town,
    player: Option<&editor::Player>,
) -> std::collections::HashSet<Key> {
    let mut used: std::collections::HashSet<_> = town
        .map
        .objects
        .iter()
        .filter_map(|o| o.person.as_ref()?.door)
        .collect();
    if let Some(player) = player {
        used.extend(player.doors.iter().copied());
    }
    // Assigned livestock already use the middle lane when returning to a pen.
    for animal in &town.map.colony.fauna.animals {
        if animal.zone_activity() != Some("Returning") { continue; }
        for gate in town.map.objects.iter().filter(|o| matches!(o.kind.as_str(), "Gate" | "Fence Gate") && o.level == 0) {
            if gate.center().xz().distance_squared(animal.position.xz()) < 1.44 {
                used.insert(gate_key(gate));
            }
        }
    }
    used
}

fn hinge_pose(angle: f32) -> Transform {
    let hinge = vec3(-0.655, 0., 0.);
    let rotation = Quat::from_rotation_y(angle);
    Transform::from_translation(hinge - rotation * hinge).with_rotation(rotation)
}

fn doors(
    town: Res<Town>,
    edit: Res<editor::Edit>,
    time: Res<Time>,
    mut hinges: Query<(&Leaf, &mut Transform)>,
    mut angles: Local<HashMap<Key, f32>>,
) {
    // Floor peeling and camera turns can rebuild the mesh during a swing.
    // Animate once per logical door, even when its leaf is cut away.
    let used = open_doors(&town, edit.player.as_ref());
    advance_hinges(&mut angles, &used, time.delta_secs());
    for (key, mut t) in &mut hinges {
        let angle = angles.get(&key.0).copied().unwrap_or_default();
        t.set_if_neq(if key.1 == 0. { hinge_pose(angle) } else { gate_pose(angle, key.1, if key.0.3 == FENCE_GATE { 0.395 } else { 1. }) });
    }
}

fn advance_hinges(angles: &mut HashMap<Key, f32>, used: &std::collections::HashSet<Key>, dt: f32) {
    for &key in used {
        angles.entry(key).or_default();
    }
    let blend = 1. - (-20. * dt).exp();
    angles.retain(|key, angle| {
        let target = if used.contains(key) { -1.52 } else { 0. };
        *angle += (target - *angle) * blend;
        if (target - *angle).abs() < 0.002 {
            *angle = target;
        }
        *angle != 0. || used.contains(key)
    });
}

#[test]
fn door_progress_survives_rebuilt_leaf_and_releases_after_crossing() {
    let key = (1, 0, IVec2::ZERO, 0);
    let mut angles = HashMap::new();
    let mut used = std::collections::HashSet::from([key]);
    let mut prev = 0.;
    for _ in 0..60 {
        advance_hinges(&mut angles, &used, 1. / 60.);
        assert!(angles[&key] <= prev);
        prev = angles[&key];
    }
    assert_eq!(angles[&key], -1.52);
    used.clear();
    for _ in 0..60 {
        advance_hinges(&mut angles, &used, 1. / 60.);
    }
    assert!(angles.is_empty());
}

#[test]
fn open_door_clears_center_and_keeps_its_hinge_fixed() {
    let open = hinge_pose(-1.52);
    let hinge = vec3(-0.655, 0., 0.);
    assert!(open.transform_point(hinge).distance(hinge) < 0.0001);
    // Both sides of the full-width dark backing clear the center line.
    for x in [-0.655, 0.655] {
        for z in [-0.085, 0.085] {
            assert!(open.transform_point(vec3(x, 1., z)).x < -0.47);
        }
    }
}
#[derive(Component)]
struct Glow(u8);
#[derive(Component)]
struct Original(Handle<StandardMaterial>);
pub fn bulb(c: &mut Commands, id: Entity, name: &str) {
    if name.starts_with("stove_ff7321_") {
        c.entity(id).insert(Glow(0));
    } else if name.starts_with("stove_ffd261_") {
        c.entity(id).insert(Glow(1));
    } else if name.starts_with("pixlantern_core") || name.starts_with("lamp_ffda82_") {
        c.entity(id).insert(Glow(2));
    }
}
#[derive(Component)]
pub(crate) struct Source(f32, pub(crate) f32);
pub(crate) fn source(c: &mut Commands, parent: Entity, p: Vec3, power: f32, range: f32) {
    c.spawn((
        ChildOf(parent),
        Transform::from_translation(p),
        Visibility::Inherited,
        Source(power, range),
    ));
}
pub fn window(
    c: &mut Commands,
    parent: Entity,
    map: &town::Map,
    room: &town::Object,
    pos: Vec3,
    normal: Vec3,
) {
    // Approximate transmitted light at the aperture, attenuated by source distance.
    let mut flux = 0.;
    for o in &map.objects {
        let power = match o.kind.as_str() {
            "Stove" if o.smoke != 3 => {
                if o.smoke == 2 {
                    470.
                } else {
                    210.
                }
            }
            "Lantern" => 950. * light_multiplier(&o.kind),
            "Lamp" => 3100. * light_multiplier(&o.kind),
            _ => continue,
        };
        if o.level != room.level || !room.contains(o.pos()) {
            continue;
        }
        let d2 = (o.center() - pos).xz().length_squared();
        flux += power / (1. + d2);
    }
    if flux > 12. {
        source(c, parent, pos + normal * 0.22, flux.min(850.), 2.8);
    }
}
fn light_multiplier(kind: &str) -> f32 {
    crate::templates::number(kind, "light_multiplier", 1.)
}

pub fn lamp(c: &mut Commands, parent: Entity, kind: &str) {
    let (height, power, range) = match kind {
        "Lamp" => (2.05, 12500., 5.8),
        "Lantern" => (0.55, 3500., 3.6),
        _ => return,
    };
    let power = power * light_multiplier(kind);
    if power > 0. {
        source(c, parent, Vec3::Y * height, power, range);
    }
}
// Cache by original asset so an edit or a floor cut does not duplicate a material per window.
fn dusk(
    mut c: Commands,
    t: Res<Town>,
    mut mats: ResMut<Assets<town_buildings::Finish>>,
    kit: Res<town_buildings::HouseKit>,
    mut cache: Local<HashMap<u8, Handle<town_buildings::Finish>>>,
    surfaces: Query<(
        Entity,
        &Glow,
        Option<&MeshMaterial3d<StandardMaterial>>,
        Option<&Original>,
    )>,
    edit: Res<editor::Edit>,
    mut sources: Query<(Entity, &Source, &GlobalTransform, Option<&mut PointLight>)>,
    cameras: Query<
        (Entity, Has<Halo>),
        (
            With<Camera3d>,
            Without<viewer::PortraitCamera>,
            Without<town_icons::Studio>,
        ),
    >,
) {
    let amount = if t.active { t.night_factor() } else { 0. };
    let night = amount > 0.001;
    for (id, on) in &cameras {
        if night != on {
            if night {
                c.entity(id).insert(Halo);
            } else {
                c.entity(id).remove::<Halo>();
            }
        }
    }
    for (id, glow, mat, orig) in &surfaces {
        if night && let Some(mat) = mat {
            let h = cache.entry(glow.0).or_insert_with(|| {
                mats.add(town_buildings::luminous(kit.textures[0].clone(), glow.0))
            });
            c.entity(id)
                .remove::<MeshMaterial3d<StandardMaterial>>()
                .insert((Original(mat.0.clone()), MeshMaterial3d(h.clone())));
        } else if !night && let Some(orig) = orig {
            c.entity(id)
                .remove::<(Original, MeshMaterial3d<town_buildings::Finish>)>()
                .insert(MeshMaterial3d(orig.0.clone()));
        }
    }
    let focus = edit.focus;
    for (id, source, tr, current) in &mut sources {
        let shadows = source.0 > 1000. && focus.distance_squared(tr.translation()) < 144.;
        let power = amount * source.0;
        if let Some(mut light) = current {
            if !night {
                c.entity(id).remove::<PointLight>();
            } else {
                if light.intensity != power {
                    light.intensity = power;
                }
                if light.shadows_enabled != shadows {
                    light.shadows_enabled = shadows;
                }
            }
            continue;
        }
        if night {
            c.entity(id).insert(PointLight {
                intensity: power,
                range: source.1,
                color: Color::srgb(1., 0.62, 0.24),
                radius: 0.12,
                shadows_enabled: shadows,
                ..default()
            });
        }
    }
}
pub fn install(app: &mut App) {
    app.add_plugins(crate::town_glow::GlowPlugin);
    app.add_systems(
        Update,
        (dusk, doors)
            .after(town_buildings::render)
            .after(crate::town_colony::tick),
    );
}

// World time is shared with farming, rest and the colony speed control.
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn solar_angle(minutes: f32) -> f32 {
    (minutes - 360.) * std::f32::consts::PI / 720.
}
impl Town {
    pub(crate) fn night_factor(&self) -> f32 {
        1. - smooth((solar_angle(self.map.colony.minutes).sin() + 0.12) / 0.24)
    }
}
pub(crate) struct Sky {
    pub direction: Vec3,
    pub color: Color,
    pub lux: f32,
    pub fill: Color,
    pub brightness: f32,
}
pub(crate) fn sky(minutes: f32) -> Sky {
    // Opposite half-orbits. Fade direct light to zero at the horizon
    // before handing the shadow map to the other body.
    let (height, east) = solar_angle(minutes).sin_cos();
    let day = height >= 0.;
    let h = height.abs();
    let tilt = if day { 0.44 } else { -0.62 };
    let direction = vec3(
        if day { east } else { -east },
        (0.9 * h).max(0.055),
        tilt * h,
    )
    .normalize();
    let daylight = smooth((height + 0.2) / 0.50);
    let warm = 1. - smooth(h / 0.48);
    let cold = Color::srgb(0.51, 0.588, 0.937);
    let clear = Color::srgb(0.91, 0.94, 1.);
    let fill = cold
        .mix(&clear, daylight)
        .mix(&Color::srgb(1., 0.56, 0.4), 0.43 * warm);
    let color = if day {
        Color::srgb(1., 0.91, 0.78).mix(&Color::srgb(1., 0.37, 0.105), warm)
    } else {
        Color::srgb(0.714, 0.733, 1.)
    };
    let lux = if day {
        12500. * h.powf(0.72)
    } else {
        115. * h.sqrt()
    };
    Sky {
        direction,
        color,
        lux: lux * smooth(h / 0.095),
        fill,
        brightness: 22. + 438. * daylight,
    }
}

#[cfg(test)]
mod sky_tests {
    use super::*;
    #[test]
    fn both_orbits_cast_longer_opposing_shadows_near_the_horizon() {
        for start in [360., 1080.] {
            let a = sky(start + 100.);
            let b = sky(start + 360.);
            let c = sky(start + 620.);
            assert!(a.direction.x > 0. && c.direction.x < 0.);
            assert!(a.direction.y < b.direction.y && c.direction.y < b.direction.y);
            assert!(a.lux < b.lux && c.lux < b.lux);
            assert!(sky(start).lux < 0.01);
        }
        assert!(sky(0.).lux > 0. && sky(0.).lux < sky(720.).lux / 10.);
        assert!(sky(1440.).direction.distance(sky(0.).direction) < 0.00001);
        for minute in 0..1440 {
            let s = sky(minute as f32);
            assert!(s.direction.is_normalized() && s.direction.y > 0.);
            assert!((s.lux - sky(minute as f32 + 1.).lux).abs() < 230.);
        }
    }
}
