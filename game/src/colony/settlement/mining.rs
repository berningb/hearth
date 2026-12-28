use super::{Kind, Order, work};
use crate::{town::Map, town_land::TerrainPeel};
use bevy::prelude::*;

pub(crate) struct BlockHit {
    pub order: Order,
    pub point: Vec3,
}

pub(crate) fn size_steps(map: &Map) -> i32 {
    match map.mining_steps {
        1..=3 => i32::from(map.mining_steps),
        _ => 4,
    }
}

pub(crate) fn resize(map: &mut Map, scroll: f32) {
    let ticks = scroll.abs().round().clamp(1., 4.) as i32 * scroll.signum() as i32;
    map.mining_steps = (size_steps(map) + ticks).clamp(1, 4) as u8;
}

// Columns retain quarter-metre terrain heights. Walk those small cells for
// exact surface hits, then group the hit into the selected vertical interval.
#[cfg(test)]
fn pick(map: &Map, ray: Ray3d) -> Option<BlockHit> {
    pick_view(map, ray, None)
}

pub(crate) fn pick_view(map: &Map, ray: Ray3d, peel: Option<TerrainPeel>) -> Option<BlockHit> {
    let clip = map.view_floor.filter(|_| !peel.is_some_and(TerrainPeel::floor_locked))
        .map(|floor| floor + 1);
    pick_at_cut(map, ray, clip, peel)
}

pub(crate) fn pick_physical(map: &Map, ray: Ray3d) -> Option<BlockHit> {
    pick_at_cut(map, ray, None, None)
}

fn pick_at_cut(map: &Map, ray: Ray3d, clip: Option<i32>, peel: Option<TerrainPeel>) -> Option<BlockHit> {
    let steps = size_steps(map);
    let units = vec3(1., 4., 1.);
    let origin = ray.origin * units;
    let dir = *ray.direction * units;
    let half = (map.size / 2) as f32;
    let center = map.world_center.as_vec2().extend(0.).xzy();
    let min = center + vec3(-half, -120., -half);
    let max = center + vec3(half, clip.unwrap_or(32) as f32, half);
    let mut entry = 0.0_f32;
    let mut exit = f32::INFINITY;
    for axis in 0..3 {
        if dir[axis] == 0. {
            if origin[axis] < min[axis] || origin[axis] >= max[axis] {
                return None;
            }
            continue;
        }
        let a = (min[axis] - origin[axis]) / dir[axis];
        let b = (max[axis] - origin[axis]) / dir[axis];
        entry = entry.max(a.min(b));
        exit = exit.min(a.max(b));
    }
    if entry >= exit {
        return None;
    }
    let mut cell = (origin + dir * (entry + 0.0001)).floor().as_ivec3();
    while entry < exit {
        let at = ivec2(cell.x, cell.z);
        if !map.inside(at) || cell.y < -120 {
            return None;
        }
        let tile = map.tile(at.x, at.y);
        let surface = peel.and_then(|p| p.mining_surface(map, at)).unwrap_or(tile.height);
        if cell.y < surface && tile.cavity(cell.y).is_none() {
            if tile.kind == "Water" {
                return None;
            }
            let (full_lo, full_hi) = full_block(cell.y, surface);
            let size = steps.min(full_hi - full_lo);
            let bottom = (cell.y.div_euclid(steps) * steps).clamp(full_lo, full_hi - size);
            let top = bottom + size;
            return Some(BlockHit {
                order: Order { at: at.to_array(), kind: Kind::Slice(bottom, top) },
                point: ray.get_point(entry),
            });
        }
        let mut next = Vec3::splat(f32::INFINITY);
        for axis in 0..3 {
            if dir[axis] != 0. {
                let boundary = cell[axis] + i32::from(dir[axis] > 0.);
                next[axis] = (boundary as f32 - origin[axis]) / dir[axis];
            }
        }
        entry = next.min_element();
        for axis in 0..3 {
            if next[axis] <= entry + 0.00001 {
                cell[axis] += if dir[axis] > 0. { 1 } else { -1 };
            }
        }
    }
    None
}

fn full_block(layer: i32, surface: i32) -> (i32, i32) {
    let bottom = layer.div_euclid(4) * 4;
    (bottom, (bottom + 4).min(surface))
}

pub(crate) fn draw_hover(
    map: &Map,
    order: Order,
    allowed: bool,
    peel: Option<TerrainPeel>,
    lines: &mut Gizmos<crate::editor::SelectionLines>,
) {
    let Kind::Slice(lo, hi) = order.kind else { return; };
    let [x, z] = order.at;
    let surface = peel.and_then(|p| p.mining_surface(map, ivec2(x, z))).unwrap_or(map.tile(x, z).height);
    let (bottom, top) = full_block(lo, surface);
    let shape = |lo: i32, hi: i32, width: f32, padding: f32| {
        let center = vec3(x as f32 + 0.5, (lo + hi) as f32 * 0.125, z as f32 + 0.5);
        Transform::from_translation(center)
            .with_scale(vec3(width, (hi - lo) as f32 * 0.25 + padding, width))
    };
    lines.cuboid(shape(bottom, top, 1.012, 0.012), Color::srgb_u8(255, 220, 86));
    if (lo, hi) != (bottom, top) || !allowed {
        let color = if allowed { Color::srgb_u8(78, 171, 255) }
            else { Color::srgb_u8(230, 93, 77) };
        lines.cuboid(shape(lo, hi, 0.98, -0.008), color);
    }
}

pub(crate) fn can_break(map: &Map, order: Order) -> bool {
    matches!(order.kind, Kind::Slice(_, _) | Kind::Mine) && work::markable(map, order)
}

pub(crate) fn mark(map: &mut Map, order: Order) -> bool {
    if !can_break(map, order) || map.plan.orders.contains(&order) {
        return false;
    }
    map.plan.orders.push(order);
    true
}

pub(crate) fn break_block(map: &mut Map, order: Order) -> bool {
    matches!(order.kind, Kind::Slice(_, _)) && work::finish(map, order, 0.).0
}

pub(super) fn clear_empty_orders(map: &mut Map, at: [i32; 2]) {
    let mut orders = std::mem::take(&mut map.plan.orders);
    let tile = map.tile(at[0], at[1]);
    orders.retain_mut(|order| {
        if order.at != at {
            return true;
        }
        let Kind::Slice(lo, hi) = order.kind else {
            return true;
        };
        let hi = hi.min(tile.height);
        if !(lo..hi).any(|layer| tile.cavity(layer).is_none()) {
            return false;
        }
        order.kind = Kind::Slice(lo, hi);
        true
    });
    map.plan.orders = orders;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mining_scroll_changes_only_the_size_of_new_targets() {
        let mut map = Map::blank(16);
        let at = ivec2(0, 0);
        map.cell(at).height = 8;
        let ray = Ray3d::new(vec3(0.5, 0.6, -2.), Dir3::Z);
        let block = pick(&map, ray).unwrap().order;
        assert_eq!(block.kind, Kind::Slice(0, 4));
        assert!(mark(&mut map, block));

        resize(&mut map, -1.);
        assert_eq!(pick(&map, ray).unwrap().order.kind, Kind::Slice(0, 3));
        resize(&mut map, -1.);
        assert_eq!(pick(&map, ray).unwrap().order.kind, Kind::Slice(2, 4));
        resize(&mut map, -8.);
        let layer = pick(&map, ray).unwrap().order;
        assert_eq!(layer.kind, Kind::Slice(2, 3));
        assert_eq!(pick_physical(&map, ray).unwrap().order, layer);
        assert_eq!(map.plan.orders, [block]);

        assert!(break_block(&mut map, layer));
        assert_eq!(map.tile(0, 0).cavity(2), Some([2, 3]));
        assert_eq!(map.tile(0, 0).cavity(1), None);
        assert_eq!(map.tile(0, 0).cavity(3), None);
        resize(&mut map, 8.);
        assert_eq!(size_steps(&map), 4);
    }

    #[test]
    fn cave_cutaway_aims_at_the_visible_floor() {
        let mut map = Map::blank(16);
        map.cell(IVec2::ZERO).height = 3;
        map.cell(IVec2::ZERO).add_floor(-9);
        let peel = TerrainPeel::for_camera(&map, IVec2::ZERO, 10., None);
        let ray = Ray3d::new(vec3(0.5, 2., 0.5), Dir3::NEG_Y);
        assert_eq!(pick_physical(&map, ray).unwrap().order.kind, Kind::Slice(0, 3));
        assert_eq!(pick_view(&map, ray, peel).unwrap().order.kind, Kind::Slice(-12, -9));
    }

    #[test]
    fn partial_mining_stays_inside_the_hovered_full_block() {
        let mut map = Map::blank(16);
        map.cell(IVec2::ZERO).height = 6;
        for z in -2..0 { map.cell(ivec2(0, z)).height = -8; }
        map.mining_steps = 3;
        for (y, slice, full) in [
            (0.85, (1, 4), (0, 4)),
            (1.4, (4, 6), (4, 6)),
            (-1.1, (-7, -4), (-8, -4)),
        ] {
            let ray = Ray3d::new(vec3(0.5, y, -2.), Dir3::Z);
            let hit = pick(&map, ray).unwrap().order;
            assert_eq!(hit.kind, Kind::Slice(slice.0, slice.1));
            assert_eq!(full_block(slice.0, map.tile(hit.at[0], hit.at[1]).height), full);
        }
    }

    #[test]
    fn mining_hits_one_block_and_reveals_the_block_behind_it() {
        let mut map = Map::blank(16);
        for z in 0..=1 {
            map.cell(ivec2(0, z)).height = 8;
        }
        let ray = Ray3d::new(vec3(0.5, 0.5, -2.), Dir3::Z);
        let front = pick(&map, ray).unwrap().order;
        assert_eq!(front, Order { at: [0, 0], kind: Kind::Slice(0, 4) });
        assert!(mark(&mut map, front));
        assert!(break_block(&mut map, front));
        assert!(!break_block(&mut map, front));
        assert!(map.plan.orders.is_empty());
        assert_eq!(map.tile(0, 0).height, 8);
        assert_eq!(map.tile(0, 0).cavity(0), Some([0, 4]));
        assert_eq!(map.tile(0, 0).cavity(4), None);
        assert_eq!(pick(&map, ray).unwrap().order.at, [0, 1]);
        assert_eq!(map.drops.iter().map(|drop| drop.loot.qty).sum::<u16>(), 4);
    }

    #[test]
    fn mining_down_passes_the_old_surface_limit_and_reloads() {
        let mut map = Map::blank(16);
        let ray = Ray3d::new(vec3(0.5, 2., 0.5), Dir3::NEG_Y);
        for bottom in [-4, -8, -12, -16] {
            let order = pick(&map, ray).unwrap().order;
            assert_eq!(order.kind, Kind::Slice(bottom, bottom + 4));
            assert!(break_block(&mut map, order));
        }
        let mut restored: Map = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
        assert!(restored.tiles.iter_mut().all(crate::town::Tile::migrate_mine));
        assert_eq!(restored.tile(0, 0).height, -16);
    }
}
