//! Tree litter becomes a saved pickup on contact with terrain.
use super::{Town, TownRoot};
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct Litter {
    twig: bool,
    phase: f32,
    age: f32,
}

pub(super) fn release(
    c: &mut Commands,
    kit: &crate::town_fish::Kit,
    crown: Vec3,
    seed: u32,
    twig: bool,
) {
    let phase = (seed % 628) as f32 * 0.01;
    let origin = crown + vec3(phase.sin(), -0.22, phase.cos()) * if twig { 1.15 } else { 0.8 };
    let root = c
        .spawn((
            TownRoot,
            Litter {
                twig,
                phase,
                age: 0.,
            },
            Transform::from_translation(origin).with_scale(Vec3::splat(if twig {
                1.12
            } else {
                1.
            })),
            Visibility::Inherited,
        ))
        .id();
    if twig {
        for piece in &kit.river[2] {
            piece.place(c, root, Vec3::ZERO);
        }
    } else {
        let leaves = &kit.surface[1];
        leaves[seed as usize % leaves.len()].place(c, root, Vec3::ZERO);
    }
}

pub(super) fn update(
    mut town: ResMut<Town>,
    mut edit: ResMut<crate::editor::Edit>,
    menu: Res<crate::menu::Menu>,
    time: Res<Time>,
    mut c: Commands,
    mut litter: Query<(Entity, &mut Litter, &mut Transform)>,
) {
    if !town.active
        || town.editor_only
        || menu.open
        || town.weather_paused
        || town.map.colony.speed == 0
    {
        return;
    }
    let dt = time.delta_secs().min(0.08);
    let wind = crate::breeze::velocity(town.weather_time)
        * (town.weather[0].clamp(0, 100) as f32 * 0.01).sqrt();
    for (e, mut leaf, mut tr) in &mut litter {
        leaf.age += dt;
        let t = leaf.age;
        let phase = leaf.phase + t * 3.6;
        let mut pos = tr.translation;
        {
            let drift = if leaf.twig {
                wind * 0.8
            } else {
                wind * 1.45 + vec2(phase.sin(), (phase * 0.7).cos()) * 0.45
            };
            pos += vec3(
                drift.x,
                -if leaf.twig {
                    (t * 4.).min(3.2)
                } else {
                    0.88 + 0.24 * phase.cos()
                },
                drift.y,
            ) * dt;
            tr.rotation =
                Quat::from_rotation_y(phase * 0.57) * Quat::from_rotation_x(phase.sin() * 0.85);
        }
        let cell = pos.xz().floor().as_ivec2();
        if !town.map.inside(cell) || t > 24. {
            c.entity(e).try_despawn();
            continue;
        }
        let tile = town.map.tile(cell.x, cell.y);
        let wet = tile.kind == "Water";
        let floor = tile.height as f32 * 0.25
            + if wet {
                -0.095
            } else if leaf.twig {
                0.035
            } else {
                0.008
            };
        if pos.y <= floor {
            pos.y = floor;
            if leaf.twig {
                crate::town_fish::river::land_branch(&mut town.map, pos);
                if wet {
                    town.revision += 1;
                }
            } else {
                crate::town_harvest::product(&mut town.map, pos, crate::inventory::LEAF, 1, 0);
            }
            edit.dirty = true;
            c.entity(e).try_despawn();
        } else {
            tr.translation = pos;
        }
    }
    if wind.length_squared() < 0.015 || town.items_open {
        return;
    }
    let town_time = town.weather_time;
    let map = &mut town.map;
    for i in 0..map.drops.len() {
        let d = &map.drops[i];
        if !crate::ecology::windborne(d.loot.item) || d.loot.qty != 1 {
            continue;
        }
        let at = Vec3::from_array(d.at);
        let p = at.xz().floor().as_ivec2();
        if !map.inside(p)
            || map.plan.zone_at(p.to_array()).is_some()
            || map.plan.orders.iter().any(|o| o.at == p.to_array())
            || crate::settlement::forbidden(map, p.to_array())
            || crate::town_colony::claimed_drop(map, d)
        {
            continue;
        }
        let tile = map.tile(p.x, p.y);
        if (tile.height as f32 * 0.25 - at.y).abs() > 0.15 {
            continue;
        }
        let seed = d.loot.item != crate::inventory::LEAF;
        // Dry seeds turn in place. Only water carries them to a bank.
        let speed = if tile.kind == "Water" {
            if seed { 0.29 } else { 0.34 }
        } else if seed {
            continue;
        } else {
            0.25 + 0.24 * (town_time * 3. + i as f32).sin()
        };
        let mut next = at + vec3(wind.x, 0., wind.y) * dt * speed;
        let q = next.xz().floor().as_ivec2();
        if !map.inside(q) {
            continue;
        }
        let other = map.tile(q.x, q.y);
        if (tile.height - other.height).abs() > 1
            || q != p
                && (map.plan.zone_at(q.to_array()).is_some()
                    || map
                        .objects
                        .iter()
                        .any(|o| o.level == 0 && !o.decor && o.contains(q)))
        {
            continue;
        }
        next.y = other.height as f32 * 0.25 + if other.kind == "Water" { -0.095 } else { 0.008 };
        map.drops[i].at = next.to_array();
    }
}
