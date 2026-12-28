use crate::town::*;
use bevy::prelude::*;
use std::collections::{HashSet, VecDeque};
const D: [IVec2; 4] = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X];
#[derive(Clone, Copy)]
pub(crate) struct Access {
    pub lower: i32,
    pub upper: i32,
    pub foot: Vec3,
    pub head: Vec3,
    pub ladder: bool,
}

impl Access {
    // Solid stair cells beyond the foot, with tops on the pitch line.
    pub(crate) fn treads(self) -> impl Iterator<Item = Vec3> {
        let crest = self.corner().unwrap_or(self.head);
        let run = (crest - self.foot).xz().length();
        (1..=if self.ladder { 0 } else { run.floor() as i32 })
            .map(move |step| self.foot.lerp(crest, step as f32 / run))
    }

    pub(crate) fn going_up(self, position: Vec3, level: i32) -> Option<bool> {
        if self.lower == self.upper {
            if level != self.lower { return None; }
            let at_foot = (position.y - self.foot.y).abs();
            let at_head = (position.y - self.head.y).abs();
            return (at_foot.min(at_head) < 0.32).then_some(at_foot <= at_head);
        }
        if level == self.lower { Some(true) }
        else if level == self.upper { Some(false) }
        else { None }
    }

    pub(crate) fn corner(self) -> Option<Vec3> {
        if self.ladder {
            Some(self.foot.with_y(self.head.y))
        } else if self.lower == self.upper {
            // Reach landing height at the lip, then continue onto the dry block.
            let toward_head = (self.head - self.foot).with_y(0.).normalize_or_zero();
            Some(self.head - toward_head * 0.5)
        } else {
            None
        }
    }
}

pub(crate) fn access_piece(o: &Object) -> bool {
    matches!(o.kind.as_str(), "Stairs" | "Ladder")
}

pub(crate) fn access_cells(o: &Object) -> (IVec2, IVec2) {
    let axis = D[o.yaw.rem_euclid(4) as usize];
    if o.kind == "Ladder" {
        return (o.pos(), o.pos() - axis);
    }
    let low = o.pos();
    let high = low + ivec2(o.w - 1, o.d - 1);
    if axis.element_sum() > 0 { (high, low) } else { (low, high) }
}

fn center(p: IVec2, y: f32) -> Vec3 {
    vec3(p.x as f32 + 0.5, y, p.y as f32 + 0.5)
}

fn surface(o: &Object) -> bool {
    o.mine_floor.is_none() && (home(o) || o.kind == "Floor")
}

fn supports(m: &Map, frame: Transform, at: IVec2) -> impl Iterator<Item = &Object> {
    m.objects.iter().filter(move |o| surface(o) && o.contains(at) && m.frame(o) == frame)
}

fn terrain(m: &Map, frame: Transform, at: IVec2) -> Option<f32> {
    let at = frame.transform_point(center(at, 0.)).xz().floor().as_ivec2();
    let tile = m.tile(at.x, at.y);
    (m.inside(at) && tile.kind != "Water").then_some(tile.height as f32 * 0.25)
}

pub(crate) fn access(m: &Map, o: &Object) -> Option<Access> {
    if !access_piece(o) { return None; }
    let ladder = o.kind == "Ladder";
    if let Some(upper) = o.access_top {
        if let Some(lower) = o.mine_floor {
            return terrain_access(m, o, lower, upper);
        }
        let frame = m.frame(o);
        let (foot, head) = access_cells(o);
        let top = supports(m, frame, head).find(|b| b.level == upper)?;
        let bottom = supports(m, frame, foot).find(|b| b.level == o.level);
        let low = if let Some(b) = bottom {
            m.base(b) + 0.12
        } else if o.level == 0 {
            terrain(m, frame, foot)?
        } else {
            return None;
        };
        let high = m.base(top) + 0.12;
        return (upper > o.level && high > low + 0.15).then_some(Access {
            lower: o.level, upper, foot: center(foot, low), head: center(head, high), ladder,
        });
    }
    let axis = D[o.yaw.rem_euclid(4) as usize];
    let axis = vec3(axis.x as f32, 0., axis.y as f32) * if ladder { 0. } else { 1. };
    let foot = o.center().with_y(crate::town_land::placement_y(m, o)) + axis;
    Some(Access {
        lower: o.level, upper: o.level + 1, foot,
        head: foot - 2. * axis + Vec3::Y * LEVEL, ladder,
    })
}

pub(crate) fn terrain_access_piece(o: &Object) -> bool {
    access_piece(o) && o.mine_floor.is_some() && o.access_top.is_some()
}

// The upper cell is a walking destination. The wood occupies the cut beside it.
pub(crate) fn terrain_stair_footprint(o: &Object) -> Option<(IVec2, IVec2)> {
    if !terrain_access_piece(o) || o.kind != "Stairs" { return None; }
    let axis = D[o.yaw.rem_euclid(4) as usize];
    let size = ivec2(o.w, o.d) - axis.abs();
    (size.min_element() > 0).then_some((o.pos() + axis.max(IVec2::ZERO), size))
}

pub(crate) fn terrain_access_visible(m: &Map, o: &Object) -> bool {
    if !terrain_access_piece(o) { return false; }
    let (lower, upper) = (o.mine_floor.unwrap(), o.access_top.unwrap());
    if let Some(view) = m.view_floor {
        (lower..=upper).contains(&view)
    } else {
        let (_, head) = access_cells(o);
        m.tile(head.x, head.y).height == upper
    }
}

fn clearance(tile: &Tile, bottom: i32, top: i32) -> bool {
    (bottom..top.min(tile.height)).all(|h| tile.cavity(h).is_some())
}

fn terrain_access(m: &Map, o: &Object, lower: i32, upper: i32) -> Option<Access> {
    let (foot, head) = access_cells(o);
    let foot_tile = m.tile(foot.x, foot.y);
    let head_tile = m.tile(head.x, head.y);
    if !m.inside(foot) || !m.inside(head) || upper - lower < 2
        || foot_tile.kind == "Water" || head_tile.kind == "Water"
        || !foot_tile.has_floor(lower) || !head_tile.has_floor(upper)
        || !clearance(foot_tile, lower, lower + 7) || !clearance(head_tile, upper, upper + 7)
    {
        return None;
    }
    let ladder = o.kind == "Ladder";
    if ladder {
        if !clearance(foot_tile, lower, upper + 7) { return None; }
    } else {
        let run = (head - foot).abs().element_sum();
        if run == 0 || (upper - lower) as f32 * 0.25 > run as f32 * 1.65 { return None; }
        let dir = (head - foot).signum();
        for step in 1..run {
            let at = foot + dir * step;
            let tread = lower + ((upper - lower) as f32 * step as f32 / (run as f32 - 0.5)).round() as i32;
            if !clearance(m.tile(at.x, at.y), tread, tread + 7) { return None; }
        }
    }
    Some(Access {
        lower: 0, upper: 0, foot: center(foot, lower as f32 * 0.25),
        head: center(head, upper as f32 * 0.25), ladder,
    })
}

fn access_shape(o: &mut Object, foot: IVec2, head: IVec2) {
    let (start, size) = if o.kind == "Stairs" {
        (foot.min(head), (head - foot).abs() + IVec2::ONE)
    } else {
        (foot, IVec2::ONE)
    };
    o.x = start.x;
    o.z = start.y;
    o.w = size.x;
    o.d = size.y;
}

pub(crate) fn fit_terrain_access(m: &Map, o: &mut Object, at: IVec2, height: i32) -> bool {
    let axis = D[o.yaw.rem_euclid(4) as usize];
    let stair = o.kind == "Stairs";
    let mut best = None;
    for run in 1..=if stair { m.size.min(32) } else { 1 } {
        for descend in [true, false] {
            let other = at + axis * if descend { run } else { -run };
            if !m.inside(other) { continue; }
            let tile = m.tile(other.x, other.y);
            for h in std::iter::once(tile.height).chain(tile.floors()) {
                let (foot, head, lower, upper) = if descend {
                    (other, at, h, height)
                } else {
                    (at, other, height, h)
                };
                let rise = upper - lower;
                if rise < 2 { continue; }
                let pitch = ((rise as f32 * 0.25 / 1.3).round() as i32).max(1);
                let difference = (pitch - run).abs();
                if stair && difference > 1 { continue; }
                let score = (!descend, difference, std::cmp::Reverse(rise), run);
                if best.as_ref().is_some_and(|(key, _)| *key <= score) { continue; }
                let mut candidate = o.clone();
                access_shape(&mut candidate, foot, head);
                candidate.mine_floor = Some(lower);
                candidate.access_top = Some(upper);
                if access(m, &candidate).is_some() {
                    best = Some((score, candidate));
                }
            }
        }
    }
    if let Some((_, fitted)) = best {
        *o = fitted;
        true
    } else {
        false
    }
}

// The hovered tile can be either end. Keep the closest storey and a stair
// pitch close to the existing 2 m run for a 2.6 m storey.
pub(crate) fn fit_access(m: &Map, o: &mut Object, at: IVec2, level: i32) -> bool {
    let frame = m.frame(o);
    let axis = D[o.yaw.rem_euclid(4) as usize];
    let stair = o.kind == "Stairs";
    let has_upper = level > 0 && supports(m, frame, at).any(|b| b.level == level);
    let mut best = None;
    for run in 1..=if stair { m.size.min(64) } else { 1 } {
        for descend in [true, false] {
            if descend && !has_upper { continue; }
            let (foot, head) = if descend { (at + axis * run, at) } else { (at, at - axis * run) };
            if !m.inside(foot) || !m.inside(head) { continue; }
            let levels = if descend {
                let lower = supports(m, frame, foot).filter(|b| b.level < level)
                    .map(|b| b.level).max().unwrap_or(0);
                Some((lower, level))
            } else {
                supports(m, frame, head).filter(|b| b.level > level)
                    .map(|b| (level, b.level)).min()
            };
            let Some((lower, upper)) = levels else { continue; };
            let mut candidate = o.clone();
            access_shape(&mut candidate, foot, head);
            candidate.level = lower;
            candidate.access_top = Some(upper);
            let Some(link) = access(m, &candidate) else { continue; };
            let rise = link.head.y - link.foot.y;
            let preferred = (rise / 1.3).round().max(1.);
            let difference = (run as f32 - preferred).abs() as i32;
            if stair && difference > 1 { continue; }
            if stair && (1..run).any(|step| {
                let at = foot - axis * step;
                let y = link.foot.y + rise * step as f32 / run as f32;
                terrain(m, frame, at).is_some_and(|ground| ground > y + 0.15)
            }) { continue; }
            let score = (!descend, upper - lower, difference, run);
            if best.as_ref().is_none_or(|(key, _)| score < *key) {
                best = Some((score, candidate));
            }
        }
    }
    if let Some((_, fitted)) = best {
        *o = fitted;
        true
    } else {
        false
    }
}

pub(crate) fn access_opening(m: &Map, floor: &Object, at: IVec2, level: i32) -> bool {
    opening_in(m, floor, at, level, m.objects.iter())
}

// Callers walking every tile of a floor can reuse one candidate list.
pub(crate) fn opening_in<'a>(
    m: &Map, floor: &Object, at: IVec2, level: i32, mut candidates: impl Iterator<Item = &'a Object>,
) -> bool {
    candidates.any(|o| {
        o.access_top.is_some_and(|upper| {
            o.mine_floor.is_none() && o.level < level && level <= upper
                && o.contains(at) && m.frame(o) == m.frame(floor)
                && (level != upper || at != access_cells(o).1)
                && access(m, o).is_some()
        })
    })
}

pub fn tool(s: &str) -> bool {
    matches!(s, "Floor" | "Balcony" | "Wall" | "Open wall" | "Railing")
}
fn faces(p: IVec2, k: usize) -> [(IVec2, usize); 2] {
    [(p, k), (p + D[k], (k + 2) % 4)]
}
fn edge(o: &Object, p: IVec2, k: usize) -> bool {
    !o.diagonal && fixture(&o.kind) && faces(p, k).contains(&(o.pos(), o.yaw as usize))
}
pub fn rail(m: &Map, o: &Object, k: usize) -> bool {
    o.rails & (1 << k) != 0
        && !m.objects.iter().any(|b| {
            if b.mine_floor.is_none() && b.access_top == Some(o.level) && m.frame(b) == m.frame(o)
                && access_cells(b).1 == o.pos() && b.yaw as usize == k
                && access(m, b).is_some()
            {
                return true;
            }
            b.level == o.level
                && (((home(b) || b.kind == "Floor") && b.contains(o.pos() + D[k]))
                    || b.kind == "Wall" && edge(b, o.pos(), k))
        })
}
pub fn post(m: &Map, o: &Object) -> bool {
    if o.level == 0 {
        return false;
    }
    let p = o.pos();
    let mut sides = [true; 4];
    for b in &m.objects {
        if home(b) && (b.level == o.level || b.level + 1 == o.level) {
            let nearest = p.clamp(b.pos(), b.pos() + ivec2(b.w - 1, b.d - 1));
            if (p - nearest).abs().element_sum() <= 2
                && b.tiles().any(|q| (p - q).abs().element_sum() <= 2)
            {
                return false;
            }
        }
        if b.level == o.level && b.kind == "Floor" {
            for k in 0..4 {
                if p + D[k] == b.pos() {
                    sides[k] = false
                }
            }
        }
    }
    let x = sides[1] || sides[3];
    let z = sides[0] || sides[2];
    (x || p.x % 3 == 0) && (z || p.y % 3 == 0)
}
pub(crate) fn needed(m: &Map, site: &Object) -> bool {
    let p = site.pos();
    let k = site.yaw.rem_euclid(4) as usize;
    if m.reserved_air(site) { return false; }
    let mut here = m.objects.iter().filter(|o| o.level == site.level);
    match site.kind.as_str() {
        "Floor" | "Balcony" => !here.any(|o| !o.diagonal && (home(o) && o.contains(p)
            || o.kind == "Floor" && o.pos() == p && (site.kind == "Floor" || o.rails == 15))),
        "Railing" => faces(p,k).into_iter().any(|(q,j)| here.clone().any(|o|
            o.kind == "Floor" && o.pos() == q && o.rails & (1<<j) == 0)),
        "Wall" => !here.any(|o| o.kind == "Wall" && edge(o,p,k)),
        _ => false,
    }
}

pub fn apply(m: &mut Map, name: &str, level: i32, row: &[Object], erase: bool) -> usize {
    if row.is_empty() || row.iter().any(|a| !m.inside(a.pos())) {
        return 0;
    }
    if !erase && level>0 && row.iter().any(|a|m.objects.iter().any(|b|
        b.double_height && b.level+1==level && b.contains(a.pos()))) {return 0;}
    let mut built = 0;
    if matches!(name, "Floor" | "Balcony") {
        let cells: HashSet<_> = row.iter().map(Object::pos).collect();
        let mut occupied = HashSet::new();
        let mut group = 0;
        for b in &m.objects {
            if b.diagonal || !(home(b) || b.kind == "Floor") {
                continue;
            }
            if b.level == level {
                for p in b.tiles() {
                    occupied.insert(p);
                    if b.group != 0 && D.iter().any(|d| cells.contains(&(p + *d))) {
                        group = b.group
                    }
                }
            } else if group == 0 && b.level + 1 == level && b.tiles().any(|p| cells.contains(&p)) {
                group = b.group
            }
        }
        let rails = if name == "Balcony" { 15 } else { 0 };
        m.objects.retain_mut(|o| {
            if o.kind == "Floor" && o.level == level && cells.contains(&o.pos()) {
                if !erase && rails != 0 && o.rails != rails { built += 1; }
                o.rails = rails;
                !erase
            } else {
                true
            }
        });
        if !erase {
            for a in row {
                if occupied.contains(&a.pos()) {
                    continue;
                }
                let mut o = Object::at("Floor", a.x, a.z, 0);
                o.rails = rails;
                o.floor_finish = a.floor_finish;
                o.level = level;
                o.group = group;
                m.objects.push(o);
                built += 1;
            }
        }
        return built;
    }
    for a in row {
        let p = a.pos();
        let k = a.yaw as usize;
        if name == "Railing" {
            let mut added = false;
            for (q, j) in faces(p, k) {
                if let Some(b) = m
                    .objects
                    .iter_mut()
                    .find(|b| b.level == level && b.kind == "Floor" && b.pos() == q)
                {
                    if erase {
                        b.rails &= !(1 << j)
                    } else {
                        added |= b.rails & (1 << j) == 0;
                        b.rails |= 1 << j
                    }
                }
            }
            built += usize::from(added);
            continue;
        }
        let owner = faces(p, k).into_iter().find_map(|(q, j)| {
            m.objects
                .iter()
                .find(|b| {
                    home(b)
                        && !b.diagonal
                        && b.level == level
                        && b.contains(q)
                        && !b.contains(q + D[j])
                })
                .map(|b| (b.group, q, j))
        });
        if name == "Wall" && !erase {
            if m.objects.iter().any(|b| b.level == level && b.kind == "Wall" && edge(b, p, k)) {
                continue;
            }
            built += 1;
        }
        m.objects.retain(|b| b.level != level || !edge(b, p, k));
        let open = name == "Open wall" || erase;
        if let Some((group, q, j)) = owner {
            let mut o = Object::at(if open { "Gap" } else { "Wall" }, q.x, q.y, j as i32);
            o.group = group;
            o.level = level;
            m.objects.push(o);
        } else if !open {
            let mut o = a.clone();
            o.level = level;
            m.objects.push(o);
        }
    }
    if name == "Wall" && !erase {
        close_rooms(m, level, row)
    }
    built
}
// Flood only regions touched by the stroke. An exterior region escapes the wall bounds.
fn close_rooms(m: &mut Map, level: i32, row: &[Object]) {
    let mut edges = HashSet::new();
    let mut lo = m.world_center + IVec2::splat(m.size);
    let mut hi = m.world_center - IVec2::splat(m.size);
    for b in m.objects.iter().filter(|b| b.level == level && !b.diagonal) {
        let mut add = |p, k| {
            edges.extend(faces(p, k));
            lo = lo.min(p);
            hi = hi.max(p);
        };
        if b.kind == "Wall" && b.group == 0 {
            add(b.pos(), b.yaw as usize)
        }
        if home(b) {
            for p in b.tiles() {
                for k in 0..4 {
                    if !b.contains(p + D[k]) {
                        add(p, k)
                    }
                }
            }
        }
    }
    let mut seen = HashSet::new();
    for (start, _) in row.iter().flat_map(|a| faces(a.pos(), a.yaw as usize)) {
        if !seen.insert(start) {
            continue;
        }
        let mut queue = VecDeque::from([start]);
        let mut cells = HashSet::new();
        let mut min = start;
        let mut max = start;
        let mut outside = false;
        while let Some(p) = queue.pop_front() {
            if p.cmplt(lo).any() || p.cmpgt(hi).any() || !m.inside(p) {
                outside = true;
                continue;
            }
            min = min.min(p);
            max = max.max(p);
            cells.insert(p);
            for k in 0..4 {
                let q = p + D[k];
                if !edges.contains(&(p, k)) && seen.insert(q) {
                    queue.push_back(q)
                }
            }
        }
        if outside
            || (max - min).max_element() >= 128
            || m.objects
                .iter()
                .any(|b| home(b) && (b.level == level || (b.double_height && b.level+1==level)) && b.tiles().any(|p| cells.contains(&p)))
        {
            continue;
        }
        let mut room = Object::at("Room", min.x, min.y, 0);
        room.w = max.x - min.x + 1;
        room.d = max.y - min.y + 1;
        room.level = level;
        room.roof = 1;
        room.custom_room = true;
        if level == 0 && m.colony.watch_lot == Some([room.x, room.z, room.w, room.d]) {
            // Preserve the paid Watch materials before merging individual pieces.
            if let Some(wall) = row.iter().find(|a| a.kind == "Wall" && cells.contains(&a.pos())) {
                room.finish = wall.finish;
            }
            room.floor_finish = m.objects.iter()
                .find(|a| a.kind == "Floor" && a.level == level && cells.contains(&a.pos()))
                .and_then(|a| a.floor_finish);
        }
        room.group = m
            .objects
            .iter()
            .find(|b| {
                home(b)
                    && !b.diagonal
                    && b.level + 1 == level
                    && b.tiles().any(|p| cells.contains(&p))
            })
            .map_or_else(|| m.next_id(), |b| b.group);
        room.missing = room
            .tiles()
            .filter(|p| !cells.contains(p))
            .map(|p| (p - min).to_array())
            .collect();
        m.objects.retain(|b| {
            b.level != level
                || !(b.kind == "Floor" && cells.contains(&b.pos())
                    || b.kind == "Wall"
                        && b.group == 0
                        && !b.diagonal
                        && faces(b.pos(), b.yaw as usize)
                            .iter()
                            .any(|(p, _)| cells.contains(p)))
        });
        m.objects.push(room);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enclosing_a_room_and_opening_a_wall() {
        let mut m = Map::blank(24);
        for (k, x, z) in [(0, 0, 1), (1, 1, 0), (2, 0, 0), (3, 0, 0)] {
            let row = [
                Object::at("Wall", x, z, k),
                Object::at("Wall", x + 1 - k % 2, z + k % 2, k),
            ];
            assert!(!m.objects.iter().any(home));
            apply(&mut m, "Wall", 0, &row, false);
        }
        assert_eq!(m.objects.len(), 1);
        assert_eq!(m.objects[0].roof, 1);
        assert_eq!(m.objects[0].tiles().count(), 4);
        let row = [Object::at("Wall", 0, 2, 2)];
        apply(&mut m, "Open wall", 0, &row, false);
        assert_eq!(m.objects[1].kind, "Gap");
        apply(&mut m, "Wall", 0, &row, false);
        assert_eq!(m.objects[1].kind, "Wall");
    }
    #[test]
    fn deck_edges_and_supports() {
        let mut m = Map::blank(24);
        m.place(Object::at("Tower", -1, -3, 0)).unwrap();
        let row: Vec<_> = (0..3).map(|z| Object::at("Floor", 0, z, 0)).collect();
        let i = m.objects.len();
        apply(&mut m, "Balcony", 1, &row, false);
        assert!(!post(&m, &m.objects[i + 1]));
        assert!(post(&m, &m.objects[i + 2]));
        assert!(!rail(&m, &m.objects[i], 2));
        assert!(!rail(&m, &m.objects[i], 0));
        assert!(rail(&m, &m.objects[i + 2], 0));
        apply(&mut m, "Railing", 1, &[Object::at("Wall", 0, 3, 2)], true);
        assert!(!rail(&m, &m.objects[i + 2], 0));
        assert!(m == serde_json::from_str::<Map>(&serde_json::to_string(&m).unwrap()).unwrap());
    }
}
