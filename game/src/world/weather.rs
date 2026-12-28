use crate::{
    menu::Menu,
    town::{Town, TownRoot},
    town_icons::Studio,
    viewer::PortraitCamera,
};
use bevy::prelude::*;
use std::collections::HashMap;
use std::f32::consts::TAU;

#[derive(Default, Reflect, GizmoConfigGroup)]
struct WeatherLines;

pub fn install(app: &mut App) {
    let mut config = GizmoConfig::default();
    config.line.width = 1.45;
    app.insert_gizmo_config(WeatherLines, config)
        .add_systems(PostUpdate, weather);
}

pub(crate) fn precipitation([_, amount, temp]: [i32; 3]) -> (f32, f32) {
    let amount = amount.clamp(0, 100) as f32 / 100.;
    let snow = amount * ((1. - temp as f32) * 0.5).clamp(0., 1.);
    (amount - snow, snow)
}

#[test]
fn freezing_precipitation_is_mixed() {
    assert_eq!(precipitation([50, 80, 0]), (0.4, 0.4));
    assert_eq!(precipitation([100, 65, -6]), (0., 0.65));
    assert_eq!(precipitation([0, 100, 3]), (1., 0.));
    assert_eq!(precipitation([0, 0, -20]), (0., 0.));
}

#[cfg(test)]
const GUST: Vec3 = Vec3::new(1., 0., 0.25);

// Integrate only this frame in screen coordinates. Reprojecting past travel
// when the camera turns would move every particle by an age-dependent jump.
fn advance_weather(travel: &mut Vec2, kind: usize, rot: Quat, gust: Vec3, dt: f32, span: Vec2) {
    let (fall, push) = match kind {
        0 => (14., 7.),
        1 => (1.9, 4.),
        _ => (0., 6.),
    };
    let velocity = gust * push - Vec3::Y * fall;
    *travel += (rot.inverse() * velocity).truncate() * dt / span;
}

#[test]
fn rotating_weather_only_changes_future_motion() {
    let span = vec2(32., 18.);
    let turned = Quat::from_rotation_y(2.4) * Quat::from_rotation_x(-0.6);
    for kind in 0..3 {
        let mut travel = Vec2::ZERO;
        advance_weather(&mut travel, kind, Quat::IDENTITY, GUST, 300., span);
        let before = travel;
        advance_weather(&mut travel, kind, turned, GUST, 0., span);
        assert_eq!(travel, before);
        advance_weather(&mut travel, kind, turned, GUST, 1. / 60., span);
        let step = ((travel - before) * span).length();
        assert!(step > 0. && step <= 16. / 60.);
    }
}

// Reuse the terrain batches, preserving their dry finish when weather clears.
#[derive(Default)]
struct Climate {
    tracks: Vec<(Vec3, f32, f32)>,
    stride: HashMap<(i32, i32, i32), (Vec3, f32)>,
    time: f32,
    travel: [Vec2; 3],
    settled: f32,
    wet: f32,
    finish: Option<(u64, i32, i32)>,
    dry: HashMap<AssetId<StandardMaterial>, (Color, f32, LinearRgba)>,
}

fn weather(
    t: Res<Town>,
    menu: Res<Menu>,
    time: Res<Time>,
    view: Single<
        (&Transform, &Projection),
        (With<Camera3d>, Without<PortraitCamera>, Without<Studio>),
    >,
    roots: Query<(), With<TownRoot>>,
    surfaces: Query<(&ChildOf, &MeshMaterial3d<StandardMaterial>)>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut state: Local<Climate>,
    mut lines: Gizmos<WeatherLines>,
) {
    if !t.active || menu.open || t.map.size == 0 {
        return;
    }
    let _timing = crate::frame_stats::measure(crate::frame_stats::Work::Weather);
    let (rain, snow) = precipitation(t.weather);
    let wind = t.weather[0].clamp(0, 100) as f32 / 100.;
    let dt = if t.weather_paused {
        0.
    } else {
        time.delta_secs().min(0.1)
    };
    state.time += dt;
    state.settled = if t.weather_paused || snow == 0. {
        snow
    } else {
        state.settled.max(snow / 2.25).lerp(snow, dt * 0.32)
    };
    let target = ((rain - 0.4) / 0.6).clamp(0., 1.);
    state.wet = if t.weather_paused || snow > 0. {
        target
    } else {
        state.wet.max(target * 0.36).lerp(target, dt * 0.6)
    };
    let wet = rain * 0.72 + state.wet * 0.28;
    let cover = (state.settled * 1.4).min(1.);
    let key = (
        t.revision,
        (wet * 40.).round() as i32,
        (cover * 40.).round() as i32,
    );
    let finish = (key.1 + key.2 > 0).then_some(key);
    if state.finish != finish {
        if finish.is_some() && state.finish.map(|v| v.0) != Some(t.revision) {
            for (parent, handle) in &surfaces {
                if !roots.contains(parent.parent()) {
                    continue;
                }
                let Some(mat) = mats.get(&handle.0) else {
                    continue;
                };
                // Only the land renderer places textured standard materials directly
                // under town roots. Water has a lower initial roughness.
                if mat.base_color_texture.is_some() && mat.perceptual_roughness > 0.9 {
                    state.dry.entry(handle.0.id()).or_insert((
                        mat.base_color,
                        mat.perceptual_roughness,
                        mat.emissive,
                    ));
                }
            }
        }
        // Retire obsolete asset IDs and avoid dirtying every material when a
        // map revision only changed actors, crops or unrelated buildings.
        state.dry.retain(|&id, &mut (base, rough, glow)| {
            let Some(current) = mats.get(id) else { return false; };
            let damp = key.1 as f32 / 40.;
            let snow_depth = key.2 as f32 / 40.;
            let color = base.mix(
                &Color::srgb(0.08, 0.13, 0.19),
                0.24 * damp + 0.65 * snow_depth,
            );
            let roughness = rough - 0.55 * damp;
            let emissive = glow.mix(&LinearRgba::rgb(0.67, 0.80, 0.94), snow_depth);
            if (current.base_color != color || current.perceptual_roughness != roughness
                || current.emissive != emissive) && let Some(mat) = mats.get_mut(id) {
                mat.base_color = color;
                mat.perceptual_roughness = roughness;
                mat.emissive = emissive;
            }
            true
        });
        state.finish = finish;
    }

    let (camera, projection) = *view;
    let Projection::Orthographic(p) = projection else {
        return;
    };
    let span = p.area.size();
    if span.min_element() <= 0. {
        return;
    }
    let center = camera.translation + *camera.forward() * 60.;
    // Rain in the camera plane is closer than the world-space contact effects.
    let focus = camera.translation + *camera.forward() * 180.;
    let rot = camera.rotation;
    let flow = crate::breeze::velocity(t.weather_time);
    let gust = vec3(flow.x, 0., flow.y);
    let scale = (span.y / 21.).clamp(0.25, 4.);
    let now = state.time;
    let extent = (span.length() * 0.72).clamp(6., 40.);
    // Collect only ground-floor shelters, once on the first contact this frame.
    // A live borrow keeps relocated rooms and missing tiles correct even during edits.
    let shelters = std::cell::OnceCell::new();
    let outdoors = |at: Vec3| {
        let tile = at.xz().floor().as_ivec2();
        if !t.map.inside(tile) { return false; }
        let homes = shelters.get_or_init(|| {
            t.map.objects.iter()
                .filter(|o| o.level == 0 && crate::town::home(o))
                .map(|o| {
                    let frame = t.map.frame(o);
                    (o, frame.translation, frame.rotation.inverse())
                })
                .collect::<Vec<_>>()
        });
        !homes.iter().any(|&(o, origin, inverse)| {
            o.contains((inverse * (at - origin)).xz().floor().as_ivec2())
        })
    };
    let camera_inverse = rot.inverse();
    let visible = |at: Vec3, margin: f32| {
        let view = (camera_inverse * (at - camera.translation)).truncate();
        let pad = Vec2::splat(margin);
        view.cmpge(p.area.min - pad).all() && view.cmple(p.area.max + pad).all()
    };
    if cover < 0.05 {
        state.stride.clear();
        state.tracks.clear();
    }
    state.tracks.retain(|v| now - v.2 < 14.);
    for o in t
        .map
        .objects
        .iter()
        .filter(|o| o.person.is_some() && !o.dead())
    {
        let p = o.person.as_ref().unwrap();
        let cell = p.position.xz().floor().as_ivec2();
        let tile = t.map.tile(cell.x, cell.y);
        let ground = tile.height as f32 * 0.25;
        let at = p.position.with_y(ground + 0.014);
        if tile.kind == "Water" && p.position.y < ground {
            if !visible(at, 2.) { continue; }
            for i in 0..3 {
                let age = (now * (0.66 + p.pace * 0.6) + i as f32 / 3.).fract();
                let mid = at.with_y(ground - 0.083)
                    - Quat::from_rotation_y(p.heading) * Vec3::Z * age * p.pace * 0.55;
                lines.linestrip(
                    (0..=18).map(|j| {
                        let (s, c) = (j as f32 * TAU / 18.).sin_cos();
                        mid + vec3(c, 0., s) * (0.21 + 0.58 * age)
                    }),
                    Color::srgba(0.71, 0.96, 1., (1. - age) * 0.8),
                );
            }
        } else if cover > 0.05 && (p.position.y - ground).abs() < 0.07 && outdoors(at) {
            let (last, side) = state.stride.entry((o.x, o.z, o.level)).or_insert((at, 1.));
            if !t.weather_paused && at.distance(*last) > 0.40 {
                *last = at;
                *side *= -1.;
                let foot = at + Quat::from_rotation_y(p.heading) * Vec3::X * (*side * 0.12);
                state.tracks.push((foot, p.heading, now));
            }
        }
    }
    for &(at, heading, born) in &state.tracks {
        if !visible(at, 0.25) { continue; }
        let q = Quat::from_rotation_y(heading);
        let alpha = (1. - (now - born) / 14.) * cover;
        for i in -7..=7 {
            let x = i as f32 * 0.009;
            let width = 0.115 - 0.03 * (i as f32 / 7.).powi(4);
            lines.line(
                at + q * vec3(x * 0.86, 0., -width),
                at + q * vec3(x * 0.86, 0., -0.045),
                Color::srgba(0.22, 0.35, 0.48, alpha * 0.65),
            );
            lines.line(
                at + q * vec3(x, 0., -0.025),
                at + q * vec3(x, 0., width),
                Color::srgba(0.22, 0.35, 0.48, alpha * 0.78),
            );
        }
        lines.line(
            at + q * vec3(-0.06, 0., 0.11),
            at + q * vec3(0.06, 0., 0.11),
            Color::srgba(1., 1., 1., alpha),
        );
    }
    // Pixel-stepped basins fill at repeatable locations without changing terrain.
    if state.wet > 0.04 && cover < 0.2 {
        let grid = (focus.xz() / 3.5).floor().as_ivec2();
        let range = (extent / 3.5).ceil() as i32;
        for x in grid.x - range..=grid.x + range {
            for z in grid.y - range..=grid.y + range {
                let seed = (x as u32).wrapping_mul(73856093)
                    ^ (z as u32).wrapping_mul(19349663)
                    ^ 0xabb41379;
                let hash = |k: u32| {
                    let a = (seed ^ k).wrapping_mul(2654435761);
                    ((a ^ (a >> 16)) % 1000) as f32 / 1000.
                };
                if hash(193) > 0.22 {
                    continue;
                }
                let size = state.wet - hash(29) * 0.65;
                if size <= 0. {
                    continue;
                }
                let mut mid = vec3(
                    (x as f32 + 0.5) * 3.5 + hash(6) - 0.5,
                    0.,
                    (z as f32 + 0.5) * 3.5 + hash(20) - 0.5,
                );
                let tile = t.map.tile(mid.x.floor() as i32, mid.z.floor() as i32);
                if tile.kind == "Water" {
                    continue;
                }
                mid.y = tile.height as f32 * 0.25 + 0.017;
                let radius = 0.15 + size * 0.91;
                // Cull before generating dozens of scan lines per puddle.
                if !visible(mid, radius * 1.5) || !outdoors(mid) { continue; }
                let rot = Quat::from_rotation_y(hash(71) * TAU);
                let across = rot * Vec3::X * radius;
                let along = rot * Vec3::Z * (radius * 0.52);
                let count = (radius * 100. / scale.sqrt()).ceil() as i32;
                for i in 0..count {
                    let v = 2. * i as f32 / count as f32 - 1.;
                    let w = (1. - v * v).sqrt()
                        * (0.84 + 0.14 * (v * 8.).sin() + hash(i as u32 / 5) * 0.08);
                    let c = mid + across * (v * v * 0.28) + along * v;
                    let a = c - across * w;
                    let b = c + across * w;
                    if [a, b].iter().any(|p| {
                        let h = t.map.tile(p.x.floor() as i32, p.z.floor() as i32);
                        h.height != tile.height || h.kind == "Water"
                    }) {
                        continue;
                    }
                    let shade = 0.075 * (1. - v.abs()) + 0.04 * (v * 11. + now * 1.6).sin();
                    lines.line(
                        a,
                        b,
                        Color::srgba(
                            0.27 + shade,
                            0.49 + shade,
                            0.59 + shade,
                            (size * 1.55).min(0.56),
                        ),
                    );
                    if i % 3 == 0 {
                        lines.line(a, a.lerp(b, 0.05), Color::srgba(0.8, 0.91, 0.96, 0.45));
                    }
                    if i % 29 < 3 || hash(i as u32 / 3 + 89) > 0.84 {
                        let f = 0.42 + 0.24 * (now * 1.8 + v * 15.).sin();
                        lines.line(
                            a.lerp(b, f),
                            a.lerp(b, f + 0.19),
                            Color::srgba(0.86, 0.96, 1., 0.6),
                        );
                    }
                }
            }
        }
    }
    if t.weather_paused || rain + snow + wind == 0. {
        return;
    }
    let mut seed = 719_u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    // Wrap a deterministic field in the camera plane. Its cost is independent
    // of town size and precipitation stays in front of the distant hills.
    for (kind, intensity, count) in [
        (0, rain, 780),
        (1, snow, 860),
        (2, wind * (1. - rain - snow), 56),
    ] {
        let travel = &mut state.travel[kind];
        advance_weather(travel, kind, rot, gust * wind, dt, span);
        for _ in 0..(intensity * count as f32).ceil() as usize {
            let speed = 0.65 + rand() * 0.65;
            let phase = rand() * TAU;
            let mut uv =
                (vec2(rand(), rand()) + *travel * speed).rem_euclid(Vec2::ONE) - Vec2::splat(0.5);
            if kind != 0 {
                uv.x += 0.008 * (phase + now * 1.7).sin();
            }
            let pos = center + rot * (uv * span).extend((rand() * 0.8 + 0.1) * span.y.min(24.));
            let pulse = (0.5 + 0.5 * (phase + now * 2.1).sin()) * speed;
            match kind {
                0 => {
                    let trail = (Vec3::Y - 0.5 * gust * wind) * 0.34 * speed * scale;
                    lines.line(
                        pos,
                        pos + trail,
                        Color::srgba(0.72, 0.86, 1., 0.26 + 0.26 * pulse),
                    );
                }
                1 => {
                    let len = scale * (0.024 + 0.042 * pulse);
                    lines.line(
                        pos,
                        pos + rot * Vec3::Y * len,
                        Color::srgba(0.97, 0.99, 1., 0.6 + 0.3 * pulse),
                    );
                }
                _ => {
                    lines.line(
                        pos,
                        pos + gust * (0.04 + 0.24 * wind) * scale,
                        Color::srgba(1., 0.96, 0.75, 0.35 * pulse),
                    );
                }
            }
        }
    }
    // Successive drops make short-lived rings on low, wet surfaces.
    // A world-aligned square covers the viewport at any yaw. Keep the
    // expected splash density constant and discard off-screen candidates.
    let ground = vec2(span.x, span.y / camera.forward().y.abs().max(0.25));
    let side = ground.length();
    let samples = (rain * 170. * side * side / (ground.x * ground.y)).min(1500.);
    const RING: [Vec3; 9] = {
        let d = std::f32::consts::FRAC_1_SQRT_2;
        [Vec3::X, Vec3::new(d,0.,d), Vec3::Z, Vec3::new(-d,0.,d),
         Vec3::NEG_X, Vec3::new(-d,0.,-d), Vec3::NEG_Z, Vec3::new(d,0.,-d), Vec3::X]
    };
    for _ in 0..samples as usize {
        let phase = now * 1.7 + rand();
        let age = phase.fract();
        let x = (rand() - 0.5) * side;
        let z = (rand() - 0.5) * side;
        let mut at = focus + vec3(x, 0., z);
        at.x += (phase.floor() * 17.21).sin();
        let local = camera_inverse * (at - focus);
        if local.x.abs() > span.x * 0.5 + 0.3 {
            continue;
        }
        let cell = at.xz().floor().as_ivec2();
        if !t.map.inside(cell) { continue; }
        let tile = t.map.tile(cell.x, cell.y);
        let water = tile.kind == "Water";
        if !water && state.wet < 0.04 && tile.kind != "Path" {
            continue;
        }
        at.y = tile.height as f32 * 0.25 + if water { -0.089 } else { 0.012 };
        if !visible(at, 0.3) || !outdoors(at) { continue; }
        if age < 0.36 {
            let u = age / 0.36;
            for k in 0..3 {
                let (s, c) = (phase.floor() + k as f32 * TAU / 3.).sin_cos();
                let drop = at + vec3(c * u * 0.11, 0.40 * u * (1. - u), s * u * 0.11);
                lines.line(
                    drop,
                    drop + Vec3::Y * 0.036,
                    Color::srgba(0.87, 0.97, 1., 0.83 * (1. - u)),
                );
            }
        }
        let radius = (0.04 + 0.15 * age) * if water { 1. } else { 0.65 };
        let color = Color::srgba(0.82, 0.96, 1., (1. - age) * if water { 0.64 } else { 0.28 });
        lines.linestrip(
            RING.into_iter().map(|unit| at + unit * radius),
            color,
        );
    }
}
