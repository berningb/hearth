#[cfg(test)]
use crate::town::LEVEL;
use crate::{
    town::{Map, Object, Town, TownRoot, home},
    town_buildings::{HouseKit, roof_sections},
};
use bevy::{pbr::NotShadowCaster, prelude::*};
use std::f32::consts::FRAC_PI_2;

pub fn install(app: &mut App) {
    app.add_systems(
        Update,
        (rebuild.after(crate::town_buildings::render), animate).chain(),
    );
}
pub fn stove_for(map: &Map, o: &Object) -> Option<usize> {
    map.objects.iter().position(|s| {
        s.kind == "Stove"
            && o.contains(s.pos())
            && (s.level == o.level || o.group != 0 && s.group == o.group)
    })
}
#[derive(Component)]
struct Fires;
#[derive(Component)]
struct Puff {
    origin: Vec3,
    phase: f32,
    rate: f32,
    size: f32,
}
#[derive(Component)]
struct Flame(f32, f32);

pub(crate) fn outlet(map: &Map, s: &Object, cut: i32) -> (Vec3, Option<f32>) {
    let mut base = map.base(s) + s.elevation;
    let mut roof = None;
    for level in s.level..=cut {
        let Some(b) = map
            .objects
            .iter()
            .find(|b| home(b) && b.contains(s.pos()) && b.level == level)
        else {
            break;
        };
        if level == s.level {
            base = map.base(b) + 0.12 + s.elevation;
        }
        let top = map.base(b) + b.ceiling_height();
        if level == cut {
            roof = Some(top);
            break;
        }
        roof = None;
        for (p, size, (style, _)) in roof_sections(map, b) {
            let q = s.pos() - p;
            if q.min_element() < 0 || q.x >= size.x || q.y >= size.y {
                continue;
            }
            let mut height = top + 0.12;
            if matches!(style, 0 | 4 | 5) {
                let whole = size == ivec2(b.w, b.d);
                let depth = size.min_element() as f32 + if whole { 0.52 } else { 0. };
                let tower = b.hip(p);
                let rise =
                    (depth * if tower { 0.62 } else { 0.4 }).min(if whole { 4.6 } else { 1.5 });
                let offset = if size.y > size.x {
                    q.x as f32 + 0.5 - size.x as f32 * 0.5
                } else {
                    q.y as f32 + 0.5 - size.y as f32 * 0.5
                };
                height += rise * (1. - 2. * offset.abs() / depth);
            }
            roof = Some(height);
            break;
        }
        if roof.is_some() {
            break;
        }
    }
    (s.center() + Vec3::Y * base, roof)
}

fn rebuild(
    mut c: Commands,
    t: Res<Town>,
    kit: Res<HouseKit>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    old: Query<Entity, With<Fires>>,
    mut local: Local<Option<(i32, Vec<usize>)>>,
    mut last: Local<Option<(u64, i32)>>,
) {
    if !t.active || *local == t.peel && *last == Some((t.revision, t.cut)) && !old.is_empty() {
        return;
    }
    local.clone_from(&t.peel);
    *last = Some((t.revision, t.cut));
    for e in &old {
        c.entity(e).despawn();
    }
    let root = c
        .spawn((TownRoot, Fires, Transform::IDENTITY, Visibility::Inherited))
        .id();
    let brick = &kit.parts["brick"][0];
    let iron = mats.add(Color::srgb_u8(54, 51, 59));
    let smoke = [0.32, 0.55].map(|a| {
        mats.add(StandardMaterial {
            base_color: Color::srgba(0.86, 0.84, 0.8, a),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        })
    });
    let map = &t.map;
    for (i, s) in map
        .objects
        .iter()
        .enumerate()
        .filter(|(i, s)| s.kind == "Stove" && s.level <= t.cut_at(*i))
    {
        let (local, roof) = outlet(map, s, t.cut_at(i));
        let frame = map.frame(s);
        let base = frame.transform_point(local);
        let rot = frame.rotation * Quat::from_rotation_y(s.yaw as f32 * FRAC_PI_2);
        // Stove collar ends at 1.16, 0.20 behind the tile center. The kit cap ends at 1.885.
        let pipe = base + rot * vec3(0., 1.14, -0.2);
        let cut = map
            .objects
            .iter()
            .any(|b| home(b) && b.level == t.cut_at(i) && b.contains(s.pos()));
        let start = roof.map_or(pipe.y + 0.42, |y| {
            (y - if cut { 0.02 } else { 0.49 }).max(pipe.y)
        });
        let length = start - pipe.y + 0.02;
        let shaft = c
            .spawn((
                ChildOf(root),
                Transform::from_translation(pipe + Vec3::Y * length * 0.5)
                    .with_rotation(rot)
                    .with_scale(vec3(0.19, length, 0.19)),
                Visibility::Inherited,
            ))
            .id();
        let id = brick.place(&mut c, shaft, Vec3::ZERO);
        c.entity(id).insert(MeshMaterial3d(iron.clone()));
        let phase = (s.x as f32 * 3.11 + s.z as f32 * 8.79 + s.group as f32 * 0.39)
            .sin()
            .abs();
        if s.smoke != 3 && (cut || roof.is_none()) {
            c.spawn((
                ChildOf(root),
                Flame(
                    phase * 19.,
                    match s.smoke {
                        1 => 0.56,
                        2 => 1.9,
                        _ => 1.,
                    },
                ),
                PointLight {
                    color: Color::srgb(1., 0.51, 0.16),
                    range: 3.4,
                    radius: 0.09,
                    shadows_enabled: true,
                    shadow_depth_bias: 0.012,
                    intensity: 95.,
                    ..default()
                },
                Transform::from_translation(base + rot * vec3(0., 0.64, 0.53)),
            ));
        }
        if cut {
            continue;
        }
        let scale = if roof.is_some() { 0.81 } else { 0.42 };
        let pos = pipe.with_y(start);
        let cap = c
            .spawn((
                ChildOf(root),
                Transform::from_translation(pos)
                    .with_scale(Vec3::splat(scale))
                    .with_rotation(rot),
                Visibility::Inherited,
            ))
            .id();
        for part in &kit.parts["chimney"] {
            part.place(&mut c, cap, Vec3::ZERO);
        }
        if s.smoke == 3 {
            continue;
        }
        let heavy = match s.smoke {
            1 => false,
            2 => true,
            _ => phase > 0.68,
        };
        let count = if heavy { 11 } else { 6 };
        for i in 0..count {
            let e = c
                .spawn((
                    ChildOf(root),
                    Visibility::Inherited,
                    Transform::IDENTITY,
                    Puff {
                        origin: pos + Vec3::Y * 1.885 * scale,
                        phase: phase + i as f32 / count as f32,
                        rate: 0.21 + phase * 0.1,
                        size: if heavy { 0.54 } else { 0.32 },
                    },
                ))
                .id();
            let id = brick.place(&mut c, e, Vec3::ZERO);
            c.entity(id).insert((
                MeshMaterial3d(smoke[heavy as usize].clone()),
                NotShadowCaster,
            ));
        }
    }
}
fn animate(
    t: Res<Town>,
    menu: Res<crate::menu::Menu>,
    time: Res<Time>,
    mut clock: Local<f32>,
    mut puffs: Query<(&Puff, &mut Transform)>,
    mut flames: Query<(&Flame, &mut PointLight)>,
) {
    if !t.active || menu.open {
        return;
    }
    *clock += time.delta_secs();
    let wind = crate::breeze::velocity(t.weather_time) * (t.weather[0] as f32 * 0.04);
    for (p, mut tr) in &mut puffs {
        let u = (*clock * p.rate + p.phase).fract();
        let angle = u * 7. + p.phase * 13.;
        tr.translation = p.origin
            + vec3(
                wind.x * u * u + angle.cos() * 0.12 * u,
                u * (2.3 + p.size),
                wind.y * u * u + angle.sin() * 0.2 * u,
            );
        tr.rotation = Quat::from_euler(EulerRot::XYZ, angle, angle * 0.8, u * 3.);
        tr.scale = Vec3::splat((p.size * (1. - u.powi(3)) * (0.37 + u * 1.7)).max(0.001));
    }
    for (p, mut l) in &mut flames {
        l.intensity = ((1. + 13. * t.night_factor()) * p.1)
            * (110. + (*clock * 9. + p.0).sin() * 18. + (*clock * 17.).sin() * 9.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stoves_route_to_top_and_migrate_once() {
        let mut m = Map::blank(32);
        for name in ["Inn", "Bakery", "Market", "Workshop", "Cottage"] {
            m.objects.clear();
            let b = m.place(Object::at(name, -4, -4, 0)).unwrap();
            let i = stove_for(&m, &m.objects[b]).unwrap();
            let stove = &m.objects[i];
            let (floor, top) = outlet(&m, stove, 99);
            let levels = if matches!(name, "Inn" | "Market") {
                2.
            } else {
                1.
            };
            assert!(top.unwrap() > floor.y + levels * LEVEL);
            assert_eq!(outlet(&m, stove, 0).1, Some(LEVEL));
            m.objects.remove(i);
            assert!(stove_for(&m, &m.objects[b]).is_none());
            m.migrate_stoves();
            m.migrate_stoves();
            assert_eq!(m.objects.iter().filter(|s| s.kind == "Stove").count(), 1);
        }
    }
}
