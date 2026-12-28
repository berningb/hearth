use super::{Map, Object, Piece};
use bevy::prelude::*;

pub(super) const STEPS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

pub(crate) fn unit(o: &Object) -> bool {
    matches!(o.kind.as_str(), "Palisade" | "Fence") && o.w == 1 && o.d == 1 && o.group == 0
}

// Recompute from occupancy so demolition, undo and old saves get identical joins.
pub(crate) fn links(map: &Map, o: &Object) -> u8 {
    links_in(o, &map.objects)
}

pub(crate) fn preview_links(map: &Map, o: &Object) -> u8 {
    links_in(o, map.objects.iter().chain(&map.plan.blueprints))
}

fn links_in<'a>(o: &Object, neighbors: impl IntoIterator<Item = &'a Object>) -> u8 {
    if !unit(o) {
        return 0;
    }
    let mut mask = 0u8;
    for b in neighbors {
        if b.group != 0
            || b.level != o.level
            || b.mine_floor != o.mine_floor
            || b.half != o.half
            || b.elevation != o.elevation
        {
            continue;
        }
        if o.kind == "Fence" {
            // Old saves retain two-cell runs. A gate joins only at its two jambs.
            let gate = matches!(b.kind.as_str(), "Gate" | "Fence Gate");
            if b.kind == "Fence" || gate {
                for (i, &(dx, dz)) in STEPS.iter().enumerate() {
                    if gate {
                        let axis = (2 * b.yaw + i32::from(b.diagonal)).rem_euclid(4);
                        if (i as i32 + axis) % 4 != 0 {
                            continue;
                        }
                    }
                    if b.contains(ivec2(o.x + dx, o.z + dz)) {
                        mask |= 1 << i;
                    }
                }
            }
            continue;
        }
        if !unit(b) || b.kind != o.kind {
            continue;
        }
        let delta = (b.x - o.x, b.z - o.z);
        if let Some(i) = STEPS.iter().position(|&d| d == delta) {
            mask |= 1 << i;
        }
    }
    // A diagonal across an occupied elbow would add a shortcut through the bend.
    for i in [1, 3, 5, 7] {
        if mask & ((1 << (i - 1)) | (1 << ((i + 1) % 8))) != 0 {
            mask &= !(1 << i);
        }
    }
    mask
}

// Coordinates relative to the tile center, before applying the object's saved rotation.
pub(crate) fn spans(mask: u8, facing: Quat) -> Vec<Transform> {
    let mut ends = STEPS
        .iter()
        .enumerate()
        .filter(|(i, _)| mask & (1 << i) != 0)
        .map(|(_, &(x, z))| vec3(x as f32, 0., z as f32) * 0.5)
        .collect::<Vec<_>>();
    let span = |a: Vec3, b: Vec3, lap: f32| {
        let mut d = b - a;
        if d.dot(facing * Vec3::X) < -0.001 {
            d = -d;
        }
        Transform::from_translation((a + b) * 0.5)
            .with_rotation(Quat::from_rotation_y((-d.z).atan2(d.x)))
            .with_scale(vec3(d.length() + lap, 1., 1.))
    };
    match ends.len() {
        0 => vec![],
        1 => vec![span(-ends[0].normalize() * 0.5, ends[0], 0.)],
        2 if ends[0] == -ends[1] => vec![span(ends[0], ends[1], 0.)],
        2 => {
            if (ends[1] - ends[0]).dot(facing * Vec3::X) < 0. {
                ends.reverse();
            }
            let [a, b] = [ends[0], ends[1]];
            // Quadratic through the two shared edges, tangent to each incoming run.
            let point = |t: f32| a * (1. - t).powi(2) + b * t * t;
            (0..4)
                .map(|i| {
                    let p = point(i as f32 / 4.);
                    let q = point((i + 1) as f32 / 4.);
                    Transform::from_translation((p + q) * 0.5)
                        .with_rotation(Quat::from_rotation_y((p.z - q.z).atan2(q.x - p.x)))
                        .with_scale(vec3(p.distance(q) + 0.04, 1., 1.))
                })
                .collect()
        }
        _ => ends
            .into_iter()
            .map(|p| span(Vec3::ZERO, p, 0.025))
            .collect(),
    }
}

pub(super) fn spawn(
    c: &mut Commands,
    parent: Entity,
    parts: &[Piece],
    mask: u8,
    facing: Quat,
    preview: bool,
) {
    let curved = mask.count_ones() == 2 && mask.rotate_left(4) != mask;
    for (i, tr) in spans(mask, facing).into_iter().enumerate() {
        let section = c.spawn((tr, Visibility::Inherited, ChildOf(parent))).id();
        for part in parts {
            let mut piece = part.clone();
            if curved {
                // braced in palisade.glb has four post/tip sets (15..26), two rails
                // with end bolts, an upright brace and a cap. Keep one post per chord.
                let id = part
                    .name
                    .rsplit('_')
                    .next()
                    .and_then(|s| s.parse::<usize>().ok());
                match id {
                    Some(n @ 15..=26) => {
                        if (n - 15) / 3 != i {
                            continue;
                        }
                        piece.t.translation.x =
                            (piece.t.translation.x + 0.375 - 0.25 * i as f32) * 4.;
                        piece.t.scale.x *= 4.;
                    }
                    Some(29 | 33 | 35) if i != 0 => continue,
                    Some(30 | 34) if i != 3 => continue,
                    Some(29 | 30 | 33 | 34 | 35) => {
                        piece.t.translation.x =
                            (piece.t.translation.x + 0.375 - 0.25 * i as f32) * 4.;
                        piece.t.scale.x *= 4.;
                    }
                    _ => {}
                }
            }
            let e = piece.place(c, section, Vec3::ZERO);
            if !preview {
                c.entity(e).insert(crate::hit::TownSurface::Scenery);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palisade_rounds_elbows_and_rejoins_after_removal() {
        let mut m = Map::blank(16);
        let mut a = Object::at("Palisade", 0, 0, 0);
        a.diagonal = true;
        m.objects.extend([
            a.clone(),
            Object::at("Palisade", 1, 0, 0),
            Object::at("Palisade", 1, 1, 1),
        ]);
        assert_eq!(links(&m, &a), 1);
        let bend = spans(links(&m, &m.objects[1]), Quat::IDENTITY);
        assert_eq!(bend.len(), 4);
        assert!(
            bend.iter()
                .all(|t| t.translation.x < 0. && t.translation.z > 0.)
        );
        for pair in bend.windows(2) {
            assert!(
                pair[0].translation.distance(pair[1].translation)
                    < (pair[0].scale.x + pair[1].scale.x) * 0.5
            );
        }
        // Survival placement must allow the touching rotated footprints.
        assert!(!m.intersects(&a, &m.objects[1]));
        assert!(m.intersects(&a, &a));
        m.objects.remove(1);
        assert_eq!(links(&m, &a), 2);
        let left = spans(2, Quat::IDENTITY)[0];
        let right = spans(32, Quat::IDENTITY)[0];
        let tip = Vec3::X * 0.5;
        assert!(
            (a.center() + left.transform_point(tip))
                .distance(m.objects[1].center() + right.transform_point(-tip))
                < 0.0001
        );
        m.objects[1].level = 1;
        assert_eq!(links(&m, &a), 0);
    }
}
