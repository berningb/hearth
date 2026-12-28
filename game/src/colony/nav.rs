//! Town navigation on floor-local tiles. Edges between rooms come only
//! from the wall renderer's openings. A stair or ladder joins two floors.
use super::*;
use crate::town::{fixture, home};
use crate::town_buildings::DoorStep;
use crate::town_light::Key;

const DIR: [IVec2; 4] = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X];

// Two-tile buckets around potentially occupied ground. Wrapping can add
// candidates but never removes a body at a map or bucket boundary.
struct YardMask([u128; 128]);

impl YardMask {
    fn bucket(v: f32) -> usize {
        (v * 0.5).floor() as i32 as usize & 127
    }

    fn include(&mut self, at: Vec3, wide: bool) {
        let x = Self::bucket(at.x);
        let z = Self::bucket(at.z);
        let mask = 1u128 << x;
        let mut span = mask | mask.rotate_left(1) | mask.rotate_right(1);
        if wide {
            span |= mask.rotate_left(2) | mask.rotate_right(2);
            self.0[z.wrapping_sub(2) & 127] |= span;
            self.0[(z + 2) & 127] |= span;
        }
        for row in [z.wrapping_sub(1) & 127, z, (z + 1) & 127] {
            self.0[row] |= span;
        }
    }

    fn near(&self, at: Vec3) -> bool {
        self.0[Self::bucket(at.z)] & (1u128 << Self::bucket(at.x)) != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Cell {
    room: Option<usize>,
    at: IVec2,
    waypoint: Option<usize>,
}
impl Cell {
    fn yard(at: IVec2) -> Self {
        Self { room: None, at, waypoint: None }
    }
    fn room(room: usize, at: IVec2) -> Self {
        Self { room: Some(room), at, waypoint: None }
    }
    fn shift(self, d: IVec2) -> Self {
        Self {
            at: self.at + d,
            ..self
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Step {
    pub dest: Vec3,
    pub door: Option<Key>,
}
// Only used while considering furniture moves on one immutable planning pass.
// A failed exhaustive search proves every visited cell cannot reach this goal.
#[derive(Default)]
pub(super) struct RelocationChecks {
    pub(super) routes: std::cell::OnceCell<Routes>,
    goal: Option<(u64, i32, IVec2, IVec2)>,
    dead_ends: HashSet<Cell>,
    // When a room has no exit, only starts inside this pocket can reach it.
    pocket: Option<HashSet<Cell>>,
}

#[derive(Default)]
pub(crate) struct Routes {
    // Rebuild invalidates shore coverage and floor transforms together with paths.
    pub(super) water_sources: std::sync::OnceLock<Vec<IVec2>>,
    // Ordinary ground cells have no navigation overlays. Rebuilt together
    // with the graph, never with moving animals or per-search reservations.
    plain_ground: Vec<bool>,
    ground_center: IVec2,
    floor_frames: Vec<(usize, Transform)>,
    pub(super) footing_index: Option<std::sync::Arc<crate::town_fauna::FootingIndex>>,
    pub(super) lights: Vec<(Vec2,f32)>,
    pub(super) revision: Option<u64>,
    floors: HashMap<Cell, Vec3>,
    rooms: HashMap<(u64, i32, IVec2), Cell>,
    blocked: HashSet<Cell>,
    gates: HashMap<Cell, Key>,
    bridges: HashSet<IVec2>,
    waypoints: Vec<Vec3>,
    mine: HashMap<(IVec2,i32),Cell>,
    mine_steps: HashMap<IVec2,Vec<Cell>>,
    treads: Vec<(Cell, DoorStep)>,
    links: HashMap<Cell, Vec<(Cell, Option<Key>)>>,
    access_edges: HashSet<(Cell, Cell)>,
    beds: HashMap<Cell, Vec<usize>>,
    walls: HashSet<(Cell, Cell)>,
}
fn point(at: IVec2, y: f32) -> Vec3 {
    let v = center(at);
    vec3(v.x, y, v.y)
}
impl RelocationChecks {
    pub(super) fn can_move(&mut self, m: &Map, source: &Object, target: &Object) -> bool {
        let routes = self.routes.get_or_init(|| {
            let mut routes = Routes::default();
            routes.rebuild(m, 0);
            routes
        });
        let Some(room) = routes.relocation_room(source) else { return false };
        let Some(dest) = routes.relocation_room(target) else { return false };
        let key = (target.group, target.level, target.pos(), target.last_cell());
        if self.goal != Some(key) {
            self.goal = Some(key);
            self.dead_ends.clear();
            self.pocket = routes.relocation_pocket(m, target, dest);
        }
        for side in routes.relocation_sides(m, source, room) {
            let Some(pos) = routes.pos(m, side) else { continue };
            let start = routes.locate(m, pos);
            if self.dead_ends.contains(&start)
                || self.pocket.as_ref().is_some_and(|cells| !cells.contains(&start))
            {
                continue;
            }
            let mut failed = HashSet::new();
            if routes.search_recording_failure(m, start,
                |c| routes.beside_relocation(m, c, target, dest),
                DIR, &self.dead_ends, usize::MAX, false, Some(&mut failed)).is_some()
            {
                return true;
            }
            self.dead_ends.extend(failed);
        }
        false
    }
}

impl Routes {
    fn link(&mut self, a: Cell, b: Cell, door: Option<Key>) {
        self.links.entry(a).or_default().push((b, door));
        self.links.entry(b).or_default().push((a, door));
    }
    fn link_access(&mut self, a: Cell, b: Cell) {
        self.link(a, b, None);
        self.access_edges.extend([(a, b), (b, a)]);
    }

    fn locate(&self, m: &Map, pos: Vec3) -> Cell {
        let mut result = Cell::yard(tile(pos));
        let at = result.at;
        if let Some(steps) = self.mine_steps.get(&at) {
            let mut distance = (m.tile(at.x,at.y).height as f32*0.25-pos.y).abs();
            for &step in steps {
                let d = (self.pos(m,step).unwrap().y-pos.y).abs();
                if d < distance {
                    result = step;
                    distance = d;
                }
            }
            if result.waypoint.is_some() { return result; }
        }
        // A deck overhead must not make a pawn on open ground start on the deck.
        let mut closest = if self.blocked.contains(&result) {
            f32::INFINITY
        } else {
            self.pos(m, result).map_or(f32::INFINITY, |v| (pos.y - v.y).abs())
        };
        for &(i, frame) in &self.floor_frames {
            let at = tile(frame.rotation.inverse() * (pos - frame.translation));
            let cell = Cell::room(i, at);
            if let Some(v) = self.floors.get(&cell)
                && (pos.y - v.y).abs() < closest
            {
                closest = (pos.y - v.y).abs();
                result = cell;
            }
        }
        for &(cell, tread) in &self.treads {
            let distance = (tread.center.y - pos.y).abs();
            if distance < closest && distance <= 0.371 && tread.contains(pos) {
                result = cell;
                closest = distance;
            }
        }
        result
    }
    fn pos(&self, m: &Map, c: Cell) -> Option<Vec3> {
        if let Some(index) = c.waypoint {
            return self.waypoints.get(index).copied();
        }
        if c.room.is_some() {
            return self.floors.get(&c).copied();
        }
        if !m.inside(c.at) {
            return None;
        }
        let t = m.tile(c.at.x, c.at.y);
        let bridge = self.bridges.contains(&c.at);
        (bridge || t.kind != "Water").then(|| {
            point(
                c.at,
                t.height as f32 * 0.25 + if bridge { 0.12 } else { 0. },
            )
        })
    }
    pub(super) fn rebuild(&mut self, m: &Map, revision: u64) {
        let _timing = crate::frame_stats::measure(crate::frame_stats::Work::Routes);
        *self = Self {
            revision: Some(revision),
            lights: std::mem::take(&mut self.lights),
            ..default()
        };
        let mut aligned = HashMap::new();
        let mut flights = Vec::new();
        let access: Vec<_> = m.objects.iter().filter(|o| o.access_top.is_some()).collect();
        for (i, o) in m
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.mine_floor.is_none() && o.build_step.is_none() && (home(o) || o.kind == "Floor"))
        {
            let frame = m.frame(o);
            self.floor_frames.push((i, frame));
            let floor = m.base(o) + 0.12;
            for x in o.x..o.x + o.w {
                for z in o.z..o.z + o.d {
                    let at = ivec2(x, z);
                    if !o.contains(at) || crate::construction::opening_in(m, o, at, o.level, access.iter().copied()) {
                        continue;
                    }
                    let cell = Cell::room(i, at);
                    let world = frame.transform_point(point(at, floor));
                    self.floors.insert(cell, world);
                    self.rooms.insert((o.group, o.level, at), cell);
                    if frame.rotation == Quat::IDENTITY {
                        aligned.insert((o.level, at), cell);
                    }
                    if o.level == 0 {
                        self.blocked.insert(Cell::yard(tile(world)));
                    }
                }
            }
            if o.level == 0 && frame.rotation != Quat::IDENTITY {
                for x in o.x - o.d..o.x + o.w + o.d {
                    for z in o.z - o.w..o.z + o.d + o.w {
                        let p = ivec2(x, z);
                        if o.contains(tile(
                            frame.rotation.inverse() * (point(p, 0.) - frame.translation),
                        )) {
                            self.blocked.insert(Cell::yard(p));
                        }
                    }
                }
            }
        }
        for (i, o) in m.objects.iter().enumerate() {
            if o.mine_floor.is_some() || o.build_step.is_some() {continue;}
            let frame = m.frame(o);
            if o.kind == "Floor" {
                let src = Cell::room(i, o.pos());
                for (k, d) in DIR.iter().enumerate() {
                    if crate::construction::rail(m, o, k) {
                        continue;
                    }
                    let q = o.pos() + *d;
                    if let Some(&dest) = aligned.get(&(o.level, q)) {
                        if dest
                            .room
                            .is_some_and(|id| id < i && m.objects[id].kind == "Floor")
                        {
                            self.link(src, dest, None);
                        }
                    } else if o.level == 0 {
                        self.link(src, Cell::yard(q), None)
                    }
                }
                continue;
            }
            if home(o) {
                crate::town_buildings::barriers(m, o, |at, side, fixture, feature| {
                    if !matches!(feature, "Door" | "Opening" | "Gap") {
                        return;
                    }
                    let source = Cell::room(i, at);
                    let next = at + DIR[side];
                    let dest = self
                        .rooms
                        .get(&(o.group, o.level, next))
                        .copied()
                        .or_else(|| {
                            if frame.rotation == Quat::IDENTITY {
                                aligned.get(&(o.level, next)).copied()
                            } else {
                                None
                            }
                        })
                        .or_else(|| {
                            (o.level == 0)
                                .then(|| Cell::yard(tile(frame.transform_point(point(next, 0.)))))
                        });
                    if let Some(dest) = dest {
                        if feature == "Door" && dest.room.is_none() {
                            let treads = crate::town_buildings::door_steps(m, o, at, side, fixture);
                            if !treads.is_empty() {
                                flights.push((source, (o.group, o.level, at, side), treads));
                                return;
                            }
                        }
                        self.link(
                            source,
                            dest,
                            (feature == "Door").then_some((o.group, o.level, at, side)),
                        );
                    }
                });
                continue;
            }
            let cell = |at| {
                self.rooms
                    .get(&(o.group, o.level, at))
                    .copied()
                    .unwrap_or_else(|| Cell::yard(tile(frame.transform_point(point(at, 0.)))))
            };
            if crate::construction::access_piece(o) {
                if let Some(link) = crate::construction::access(m, o) {
                    let floor_at = |level, at| {
                        self.rooms.get(&(o.group, level, at)).copied().or_else(|| {
                            if frame == Transform::IDENTITY { aligned.get(&(level, at)).copied() }
                            else { None }
                        })
                    };
                    let at = tile(link.foot);
                    let bottom = floor_at(link.lower, at)
                        .or_else(|| (link.lower == 0).then(|| cell(at)));
                    let upper = floor_at(link.upper, tile(link.head));
                    if let (Some(bottom), Some(upper)) = (bottom, upper) {
                        if o.access_top.is_some() {
                            let blocked: Vec<_> = link.treads().filter_map(|tread| {
                                floor_at(link.lower, tile(tread)).or_else(|| (link.lower == 0)
                                    .then(|| Cell::yard(tile(frame.transform_point(tread)))))
                            }).collect();
                            self.blocked.extend(blocked);
                            if let Some(corner) = link.corner() {
                                let corner = self.waypoint(frame.transform_point(corner));
                                self.link_access(bottom, corner);
                                self.link_access(corner, upper);
                            } else {
                                self.link_access(bottom, upper);
                            }
                        } else {
                            self.link_access(bottom, upper);
                        }
                    }
                }
                continue;
            }
            if o.kind == "Wall" && o.group == 0 {
                let a = cell(o.pos());
                let b = a.shift(DIR[o.yaw.rem_euclid(4) as usize]);
                self.walls.extend([(a, b), (b, a)]);
                continue;
            }
            if crate::town_fauna::resident(&o.kind) || o.kind==crate::town_fauna::EEL || fixture(&o.kind)
                || matches!(
                    o.kind.as_str(),
                    "Villager"
                        | "Flowers"
                        | "Sedge"
                        | "Rug"
                        | "Hare" | "Bird" | crate::town_fauna::CAT
                        | "Grain" | "Cotton" | "Healwort"
                        | "Lily"
                )
            {
                continue;
            }
            if o.kind == "Fence Gate" {
                self.gates.insert(cell(o.pos()), crate::town_light::gate_key(o));
                continue;
            }
            if o.kind == "Gate" {
                let axis = if o.w >= o.d { IVec2::X } else { IVec2::Y };
                let middle = o.pos() + axis;
                self.blocked.extend([cell(middle - axis), cell(middle + axis)]);
                self.gates.insert(cell(middle), crate::town_light::gate_key(o));
                continue;
            }
            for x in o.x..o.x + o.w {
                for z in o.z..o.z + o.d {
                    let at = ivec2(x, z);
                    let c = cell(at);
                    if o.kind == "Bridge" {
                        self.bridges.insert(c.at);
                        continue;
                    }
                    if c.room.is_none() && o.level != 0 {
                        continue;
                    }
                    self.blocked.insert(c);
                    if crate::capabilities::has(&o.kind, "sleep") {
                        for d in DIR {
                            self.beds.entry(c.shift(d)).or_default().push(i);
                        }
                    }
                }
            }
        }
        for (room, door, treads) in flights {
            self.connect_treads(m, room, door, &treads);
        }
        // Mine floors are distinct nodes even when they share a surface square.
        for (i,t) in m.tiles.iter().enumerate().filter(|(_,t)| !t.underground.is_empty()) {
            let at = m.world_center + ivec2(i as i32 % m.size,i as i32 / m.size)-IVec2::splat(m.size/2);
            for h in t.floors() {
                let cell = self.waypoint(point(at,h as f32*0.25));
                self.mine.insert((at,h),cell);
                self.mine_steps.entry(at).or_default().push(cell);
            }
        }
        for ((at,h),cell) in self.mine.clone() {
            for d in DIR {
                let q=at+d;
                if !m.inside(q) {continue;}
                let adj=m.tile(q.x,q.y);
                if adj.height.abs_diff(h)<=1 {
                    self.link(cell,Cell::yard(q),None);
                }
                for other in adj.floors().filter(|v| v.abs_diff(h)<=1 && at.x+at.y<q.x+q.y) {
                    self.link(cell,self.mine[&(q,other)],None);
                }
            }
            if m.tile(at.x,at.y).stairs_from(h+12) {
                let mut prev=cell;
                for i in 1..12 {
                    let p=point(at,(h+i) as f32*0.25)
                        +vec3(if i<=6 {-0.21} else {0.21},0.,(6-(6-i).abs()) as f32*0.12-0.36);
                    let step=self.waypoint(p);
                    self.mine_steps.entry(at).or_default().push(step);
                    self.link(prev,step,None);
                    prev=step;
                }
                self.link(prev,self.mine.get(&(at,h+12)).copied().unwrap_or(Cell::yard(at)),None);
            }
        }
        for (i,o) in m.objects.iter().enumerate() {
            let Some(h)=o.mine_floor else {continue;};
            if crate::construction::terrain_access_piece(o) {
                if let Some(link) = crate::construction::access(m, o) {
                    let endpoint = |at: Vec3| {
                        let p = tile(at);
                        let h = (at.y * 4.).round() as i32;
                        self.mine.get(&(p, h)).copied().unwrap_or(Cell::yard(p))
                    };
                    let (bottom, top) = (endpoint(link.foot), endpoint(link.head));
                    if let Some(corner) = link.corner() {
                        let corner = self.waypoint(corner);
                        self.link_access(bottom, corner);
                        self.link_access(corner, top);
                    }
                    for tread in link.treads() {
                        let ground = Cell::yard(tile(tread));
                        if self.pos(m, ground).is_some_and(|p| p.y + 0.371 < tread.y) {
                            self.blocked.insert(ground);
                        }
                    }
                }
                continue;
            }
            if matches!(o.kind.as_str(),"Door"|"Floor"|"Rug") {continue;}
            if o.kind=="Wall" {
                let other=o.pos()+DIR[o.yaw.rem_euclid(4) as usize];
                if let Some(&a)=self.mine.get(&(o.pos(),h)) {
                    let b=self.mine.get(&(other,h)).copied().unwrap_or(Cell::yard(other));
                    self.walls.extend([(a,b),(b,a)]);
                }
                continue;
            }
            for x in o.x..o.x+o.w {
                for z in o.z..o.z+o.d {
                    let at=ivec2(x,z);
                    if let Some(&cell)=self.mine.get(&(at,h)) {
                        self.blocked.insert(cell);
                    }
                    if crate::capabilities::has(&o.kind,"sleep") {
                        for d in DIR {
                            if let Some(&cell)=self.mine.get(&(at+d,h)) {
                                self.beds.entry(cell).or_default().push(i);
                            }
                        }
                    }
                }
            }
        }
        // Yard routes at terrain height cannot pass through tall stair bases.
        for &(_, tread) in &self.treads {
            let at = tile(tread.center);
            for z in -1..=1 {
                for x in -1..=1 {
                    let yard = Cell::yard(at + ivec2(x, z));
                    if self.pos(m, yard).is_some_and(|ground| {
                        tread.contains(ground) && tread.center.y - ground.y > 0.371
                    }) {
                        self.blocked.insert(yard);
                    }
                }
            }
        }
        self.ground_center = m.world_center;
        self.plain_ground = vec![true; m.tiles.len()];
        for at in self.blocked.iter().chain(self.gates.keys()).chain(self.links.keys())
            .chain(self.walls.iter().map(|(a, _)| a))
            .chain(self.access_edges.iter().map(|(a, _)| a))
            .map(|c| c.at).chain(self.bridges.iter().copied())
        {
            if let Some(i) = Self::ground_index(m, Cell::yard(at)) {
                self.plain_ground[i] = false;
            }
        }
    }

    fn ground_index(m: &Map, c: Cell) -> Option<usize> {
        if c.room.is_some() || c.waypoint.is_some() || !m.inside(c.at) { return None; }
        let p = c.at - m.world_center + IVec2::splat(m.size / 2);
        Some((p.y * m.size + p.x) as usize)
    }

    fn waypoint(&mut self, center: Vec3) -> Cell {
        let index = self.waypoints.len();
        self.waypoints.push(center);
        Cell { waypoint: Some(index), ..Cell::yard(tile(center)) }
    }

    fn connect_treads(&mut self, m: &Map, room: Cell, door: Key, treads: &[DoorStep]) {
        // The edge waypoint keeps a border-centered entrance aligned with its opening.
        let top = treads[0];
        let threshold = self.waypoint(top.center - top.normal * 0.45);
        self.link(room, threshold, None);
        let mut previous = threshold;
        for &tread in treads {
            let current = self.waypoint(tread.center);
            self.treads.push((current, tread));
            self.link(previous, current, (previous == threshold).then_some(door));
            previous = current;
        }

        let foot = treads[treads.len() - 1];
        let ideal = foot.center + foot.normal * 0.6;
        let at = tile(ideal);
        let mut landings = Vec::new();
        for z in -1..=1 {
            for x in -1..=1 {
                let candidate = Cell::yard(at + ivec2(x, z));
                if self.blocked.contains(&candidate) {
                    continue;
                }
                let Some(ground) = self.pos(m, candidate) else { continue };
                let offset = ground - foot.center;
                if !(0.24..=1.2).contains(&offset.dot(foot.normal))
                    || (offset.x * foot.normal.z - offset.z * foot.normal.x).abs() > 0.65
                    || offset.y.abs() > 0.371
                    || treads.iter().any(|tread| tread.contains(ground))
                {
                    continue;
                }
                // Follow the bottom tread out onto dry terrain at its foot.
                let blocked = (1..=4).any(|n| {
                    let sample = foot.center.lerp(ground, n as f32 / 4.);
                    let at = tile(sample);
                    !m.inside(at)
                        || self.blocked.contains(&Cell::yard(at))
                        || self.pos(m, Cell::yard(at)).is_none_or(|y| {
                            y.y > sample.y + 0.371
                                || (!foot.contains(sample) && y.y < sample.y - 0.371)
                        })
                });
                if !blocked {
                    landings.push((candidate, ground.xz().distance_squared(ideal.xz())));
                }
            }
        }
        if let Some((landing, _)) = landings.into_iter().min_by(|a, b| a.1.total_cmp(&b.1)) {
            self.link(previous, landing, None);
        }
    }
    pub(super) fn chase(&self,m:&Map,from:Vec3,to:Vec3)->Option<VecDeque<Step>> {
        let goal=self.locate(m,to);
        self.route(m,self.locate(m,from),|c|c==goal)
    }
    pub(super) fn pursuit(&self, m: &Map, p: &Person, to: Vec3, style: usize) -> Option<VecDeque<Step>> {
        let start = self.locate(m, p.position);
        let goal = self.locate(m, to);
        let mut dirs = DIR;
        dirs.rotate_left(style % 4);
        if style & 4 != 0 {
            dirs.swap(1, 3);
        }
        // Reserve nearby bodies and the next stride of moving allies. Never seal
        // the target cell, or permanently cut a queue off at a single doorway.
        let mut busy = HashSet::new();
        for other in m.objects.iter().filter(|o| !o.dead()).filter_map(|o| o.person.as_ref()) {
            if other.position.distance_squared(p.position) > 16. {
                continue;
            }
            busy.insert(self.locate(m, other.position));
            if other.is_undead() && other.pace > 0.
                && let Some(step) = other.path.front()
            {
                busy.insert(self.locate(m, step.dest));
            }
        }
        busy.remove(&goal);
        busy.remove(&start);
        if !busy.is_empty() {
            // Bound the extra search when all attack positions are occupied.
            if let Some(path) = self.search(m, start, |c| c == goal, dirs, &busy, 192) {
                return Some(path);
            }
        }
        self.search(m, start, |c| c == goal, dirs, &HashSet::new(), usize::MAX)
    }
    // Reject a shot across a wall or room boundary before spending ammunition.
    // The projectile sweep handles individual mesh impacts after release.
    pub(super) fn firing_lane(&self, m:&Map, start:Vec3, end:Vec3) -> bool {
        let a = self.locate(m,start);
        if a.room != self.locate(m,end).room {
            let n=(start.distance(end)*5.).ceil().max(1.) as usize;
            return (1..n).all(|k|!self.blocked.contains(&self.locate(m,start.lerp(end,k as f32/n as f32))));
        }
        let steps = (start.distance(end)*5.).ceil().max(1.) as usize;
        let mut last = a;
        let frame = a.room.map(|i|m.frame(&m.objects[i]));
        for k in 1..=steps {
            let pos = start.lerp(end,k as f32/steps as f32);
            let at = tile(frame.map_or(pos, |f| f.rotation.inverse()*(pos-f.translation)));
            let cell = Cell {at, ..a};
            if self.blocked.contains(&cell) || self.walls.contains(&(last,cell)) { return false; }
            last = cell;
        }
        true
    }
    // The animal path may cross water or jump up banks which a walking handler cannot.
    pub(super) fn escort_clear(&self,m:&Map,path:&VecDeque<Vec3>,at:IVec2)->bool {
        let Some(start) = path.iter().position(|&v| tile(v)==at) else { return false };
        let mut last = Cell::yard(at);
        let mut prev = path[start];
        for &point in path.iter().skip(start+1) {
            let next = Cell::yard(tile(point));
            if self.blocked.contains(&next) || self.walls.contains(&(last,next))
                || self.pos(m,next).is_none_or(|floor| (floor.y-point.y).abs()>0.26)
                || (point.y-prev.y).abs()>0.371
                || crate::editor::yard_blocks(&m.colony.fauna,prev,point)
                || crate::editor::yard_blocks(&m.colony.fauna,prev,prev.lerp(point,0.5)) {
                return false;
            }
            last=next;
            prev=point;
        }
        true
    }
    pub(super) fn clear_spawn(&self,at:IVec2)->bool {
        !self.blocked.contains(&Cell::yard(at))
    }
    pub(super) fn watch_water(&self,m:&Map,start:Vec3)->Option<(IVec2,VecDeque<Step>)>{
        if self.water_sources.get_or_init(|| needs::water_sources(m)).is_empty() { return None; }
        let refills: Vec<_> = m.objects.iter().filter(|o| o.level == 0
            && crate::capabilities::has(&o.kind, "refill")).collect();
        let mut found=None;
        let path=self.route(m,self.locate(m,start),|c|{
            if c.room.is_some()||c.waypoint.is_some(){return false;}
            found=DIR.into_iter().map(|d|c.at+d).find(|&at|m.inside(at)
                && (m.tile(at.x, at.y).kind == "Water" && needs::source(m,at)
                    || refills.iter().any(|o| o.contains(at))));
            found.is_some()
        })?;
        Some((found?,path))
    }
    // One search reaches the closest usable work spot even across a river bend.
    pub(super) fn nearest_work(&self,m:&Map,start:Vec3,spots:&HashSet<IVec2>)->Option<(IVec2,VecDeque<Step>)>{
        if spots.is_empty(){return None;}
        let mut found=None;
        let path=self.route(m,self.locate(m,start),|cell|{
            if cell.room.is_some() || cell.waypoint.is_some(){return false;}
            found=std::iter::once(cell.at).chain(DIR.into_iter().map(|d|cell.at+d)).find(|at|spots.contains(at));
            found.is_some()
        })?;
        Some((found?,path))
    }
    // Use normal collision, terrain and furniture checks, with a closed
    // boundary. Disallow door links (including internal doors), stair shortcuts
    // and gates during the search, rather than rejecting a finished path.
    pub(super) fn prison_path(
        &self, m: &Map, start: Vec3, tiles: &HashSet<IVec2>, at: IVec2,
    ) -> Option<VecDeque<Step>> {
        let origin = self.locate(m, start);
        if !tiles.contains(&origin.at) || !tiles.contains(&at) || origin.waypoint.is_some() {
            return None;
        }
        let mut excluded = HashSet::new();
        let mut floors = HashSet::from([origin.room]);
        // Open passages may join several floor objects on the same level.
        let mut pending = vec![origin.room];
        while let Some(room) = pending.pop() {
            for &pos in tiles {
                let cell = Cell { room, at: pos, waypoint: None };
                for dir in DIR {
                    if !tiles.contains(&(pos + dir)) {
                        excluded.insert(cell.shift(dir));
                    }
                }
                for &(other, door) in self.links.get(&cell).into_iter().flatten() {
                    if door.is_some() || other.waypoint.is_some() || !tiles.contains(&other.at)
                        || self.access_edges.contains(&(cell, other))
                        || room.is_some() != other.room.is_some()
                    {
                        excluded.insert(other);
                    } else if floors.insert(other.room) {
                        pending.push(other.room);
                    }
                }
                if self.gates.contains_key(&cell) {
                    excluded.insert(cell);
                }
            }
        }
        self.search(m, origin, |c| {
            (c.at - at).length_squared() <= 1 && !self.walls.contains(&(c, Cell { at, ..c }))
        }, DIR, &excluded, usize::MAX)
    }

    fn route(
        &self,
        m: &Map,
        start: Cell,
        goal: impl FnMut(Cell) -> bool,
    ) -> Option<VecDeque<Step>> {
        self.search(m, start, goal, DIR, &HashSet::new(), usize::MAX)
    }
    fn search(
        &self, m: &Map, start: Cell, goal: impl FnMut(Cell) -> bool,
        dirs: [IVec2; 4], busy: &HashSet<Cell>, budget: usize,
    ) -> Option<VecDeque<Step>> {
        self.search_with_water(m, start, goal, dirs, busy, budget, false)
    }

    fn open_water(&self, m: &Map, c: Cell) -> bool {
        c == Cell::yard(c.at) && m.inside(c.at) && !self.bridges.contains(&c.at)
            && m.tile(c.at.x, c.at.y).kind == "Water"
    }

    fn swim_point(&self, m: &Map, c: Cell) -> Vec3 {
        let surface = m.tile(c.at.x, c.at.y).height as f32 * 0.25;
        point(c.at, surface - (m.water_depth(c.at) as f32 * 0.25).min(1.02))
    }

    pub(super) fn return_to_bank(&self, m: &Map, p: &mut Person) -> bool {
        let start = self.locate(m, p.position);
        if !self.open_water(m, start) { return false; }
        let Some(path) = self.route(m, start, |c| c == Cell::yard(c.at)) else { return false };
        let Some(end) = path.back() else { return false };
        p.assign(Job { action: Walk, at: tile(end.dest) });
        p.path = path;
        true
    }

    fn search_with_water(
        &self,
        m: &Map,
        start: Cell,
        goal: impl FnMut(Cell) -> bool,
        dirs: [IVec2; 4],
        busy: &HashSet<Cell>,
        budget: usize,
        water_goal: bool,
    ) -> Option<VecDeque<Step>> {
        self.search_recording_failure(m, start, goal, dirs, busy, budget, water_goal, None)
    }

    fn search_recording_failure(
        &self,
        m: &Map,
        start: Cell,
        mut goal: impl FnMut(Cell) -> bool,
        dirs: [IVec2; 4],
        busy: &HashSet<Cell>,
        budget: usize,
        water_goal: bool,
        failed: Option<&mut HashSet<Cell>>,
    ) -> Option<VecDeque<Step>> {
        let _phase = crate::frame_stats::phase(3);
        let _timing = crate::frame_stats::measure(crate::frame_stats::Work::Paths);
        // Residents can swim across open water on any route, including ordinary
        // work, storage and interrupted trips. Goal checks still require dry land
        // unless the destination explicitly permits a water endpoint.
        let indexed = self.ground_center == m.world_center && self.plain_ground.len() == m.tiles.len();
        let plain = |index: Option<usize>| indexed && index.is_some_and(|i| self.plain_ground[i]);
        // Plain cells exclude bridges. Reuse their tile index for
        // water and surface height instead of hashing each edge endpoint.
        let water = |c, index: Option<usize>| {
            if plain(index) { m.tiles[index.unwrap()].kind == "Water" }
            else { self.open_water(m, c) }
        };
        let height = |c: Cell, index: Option<usize>, pos: Vec3| {
            if plain(index) { m.tiles[index.unwrap()].height as f32 * 0.25 }
            else if self.open_water(m, c) { m.tile(c.at.x, c.at.y).height as f32 * 0.25 }
            else { pos.y }
        };
        let position = |c: Cell, index: Option<usize>| {
            if plain(index) {
                let t = &m.tiles[index.unwrap()];
                if t.kind == "Water" { Some(self.swim_point(m, c)) }
                else { Some(point(c.at, t.height as f32 * 0.25)) }
            } else if self.open_water(m, c) { Some(self.swim_point(m, c)) } else { self.pos(m, c) }
        };
        // Build once per long search. Wildlife moves between searches even
        // when the terrain revision stays unchanged. Keep exact checks near
        // bodies and for any oversized resident outside the mask's reach.
        let herd = &m.colony.fauna;
        let mut yard = YardMask([0; 128]);
        let mut check_all = !herd.animals.is_empty() || !herd.carts.is_empty()
            || !herd.troughs.is_empty() || !herd.residents.is_empty();
        let mut build_mask = check_all;
        // Keep parents in BFS order, with one visited bit per yard tile.
        // Only stacked floors and waypoints need distinct hashed cell keys.
        let mut seen = vec![0u64; m.tiles.len().div_ceil(64)];
        let mut special = HashSet::new();
        let mut queue = vec![(start, 0usize, None)];
        if let Some(i) = Self::ground_index(m, start) {
            seen[i / 64] |= 1 << (i % 64);
        } else {
            special.insert(start);
        }
        let mut next = 0;
        while next < queue.len() {
            let current = next;
            next += 1;
            let a = queue[current].0;
            let origin_index = Self::ground_index(m, a);
            let ordinary = plain(origin_index);
            if (water_goal || !water(a, origin_index)) && goal(a) {
                let mut path = VecDeque::new();
                let mut cursor = current;
                while cursor != 0 {
                    let (cell, parent, door) = queue[cursor];
                    path.push_front(Step { dest: position(cell, Self::ground_index(m, cell))?, door });
                    cursor = parent;
                }
                return Some(path);
            }
            let Some(here) = position(a, origin_index) else { continue };
            let here_height = height(a, origin_index, here);
            if queue.len() >= budget {
                return None;
            }
            if build_mask && queue.len() >= 32 {
                build_mask = false;
                // yard_blocks rejects animals beyond 2 and carts beyond sqrt(12).
                // Troughs fit in one tile plus body clearance. Keep at least
                // half a tile for the villager radius and rounding on rotated boxes.
                if herd.residents.iter().all(|(_, _, half, _)| half.length_squared() <= 3.5 * 3.5) {
                    for animal in &herd.animals { yard.include(animal.position, false); }
                    for cart in &herd.carts { yard.include(cart.position, true); }
                    for &at in &herd.troughs { yard.include(at, false); }
                    for &(at, _, half, _) in &herd.residents {
                        yard.include(at, half.length_squared() > 1.5 * 1.5);
                    }
                    check_all = false;
                }
            }
            for (b, door) in dirs
                .into_iter()
                .filter(|_| a.waypoint.is_none())
                .map(|d| (a.shift(d), None))
                .chain((!ordinary).then(|| self.links.get(&a)).flatten().into_iter().flatten().copied())
            {
                let index = Self::ground_index(m, b);
                let visited = match index {
                    Some(i) => seen[i / 64] & (1 << (i % 64)) != 0,
                    None => special.contains(&b),
                };
                if visited || busy.contains(&b)
                    || !plain(index) && self.blocked.contains(&b)
                    || !ordinary && self.walls.contains(&(a, b))
                {
                    continue;
                }
                let Some(there) = position(b, index) else {
                    continue;
                };
                let mid = here.lerp(there, 0.5);
                if (check_all || yard.near(there)) && crate::editor::yard_blocks(herd, here, there)
                    || (check_all || yard.near(mid)) && crate::editor::yard_blocks(herd, here, mid)
                {
                    continue;
                }
                if ordinary || !self.access_edges.contains(&(a, b)) {
                    let rise = (here_height - height(b, index, there)).abs();
                    if a.room == b.room && rise > 0.371
                        || a.room != b.room && (a.room.is_none() || b.room.is_none()) && rise > 0.62
                    {
                        continue;
                    }
                }
                let door = if ordinary && plain(index) { None } else {
                    door.or_else(|| self.gates.get(&a).or_else(|| self.gates.get(&b)).copied())
                };
                if let Some(i) = index {
                    seen[i / 64] |= 1 << (i % 64);
                } else {
                    special.insert(b);
                }
                queue.push((b, current, door));
            }
        }
        if let Some(failed) = failed {
            failed.extend(queue.into_iter().map(|(cell, _, _)| cell));
        }
        None
    }
    pub(crate) fn approach(m: &Map, start: Vec3, avoid: &[Vec3], can_place: impl Fn(Vec3) -> bool)
        -> Option<VecDeque<(Vec3, Option<Key>)>>
    {
        let mut routes = Self::default();
        routes.rebuild(m, 0);
        let origin = routes.locate(m, start);
        for &at in avoid {
            let cell = routes.locate(m, at);
            routes.blocked.insert(cell);
            if let Some(i) = Self::ground_index(m, cell) {
                routes.plain_ground[i] = false;
            }
        }
        let mut path = routes.route(m, origin, |c| !routes.blocked.contains(&c)
            && routes.pos(m,c).is_some_and(&can_place))?;
        if path.is_empty() {
            path.push_back(Step { dest: routes.pos(m,origin)?, door: None });
        }
        Some(path.into_iter().map(|s| (s.dest,s.door)).collect())
    }

    pub(super) fn river_path(&self, m: &Map, start: Vec3, find: crate::town_fish::river::Find, allow_swim: bool)
        -> Option<VecDeque<Step>>
    {
        let origin = self.locate(m, start);
        let target = find.at.xz().floor().as_ivec2();
        let can_reach = |cell: Cell| {
            if cell != Cell::yard(cell.at) || self.blocked.contains(&cell)
                || (cell.at - target).length_squared() > 8
            {
                return false;
            }
            let Some(stand) = self.pos(m, cell) else { return false };
            let from = if cell == origin { start } else { stand };
            if !find.in_reach(from) { return false; }
            // Reach across open water only, never over a second strip of land.
            let mid = tile(from.lerp(find.aim(), 0.5));
            (mid == cell.at || m.tile(mid.x, mid.y).kind == "Water")
                && !self.walls.contains(&(cell, Cell::yard(mid)))
        };
        if (-2..=2).any(|x| (-2..=2).any(|z| can_reach(Cell::yard(target + ivec2(x, z)))))
            && let Some(path) = self.route(m, origin, can_reach)
        {
            return Some(path);
        }
        if !allow_swim { return None; }
        self.search_with_water(m, origin, |cell| {
            if !self.open_water(m, cell) || (cell.at - target).length_squared() > 1 {
                return false;
            }
            let from = if cell == origin { start } else { self.swim_point(m, cell) };
            find.in_reach(from) && !self.walls.contains(&(cell, Cell::yard(target)))
        }, DIR, &HashSet::new(), usize::MAX, true)
    }

    // On a failed delivery, remember every ground approach reached by the
    // search. The next ranked storage cell need not repeat a full map flood.
    pub(super) fn adjacent_person(&self, m: &Map, from: Vec3, destination: Vec3) -> Option<VecDeque<Step>> {
        let target = self.locate(m, destination);
        self.route(m, self.locate(m, from), |c| {
            c.room == target.room && c.waypoint.is_none()
                && (c.at - target.at).length_squared() <= 1 && !self.walls.contains(&(c, target))
        })
    }
    pub(super) fn storage_route(&self, m: &Map, start: Vec3, target: IVec2, reached: &mut HashSet<IVec2>)
        -> Option<VecDeque<Step>>
    {
        self.route(m, self.locate(m, start), |c| {
            if c != Cell::yard(c.at) { return false; }
            reached.insert(c.at);
            (c.at - target).length_squared() <= 1
        })
    }

    pub(super) fn pickup_path(&self,m:&Map,start:Vec3,job:Job,position:Vec3)->Option<VecDeque<Step>> {
        let at=job.at;
        let tile=m.tile(at.x,at.y);
        if let Some(h)=tile.floors().find(|&h|(h as f32*0.25-position.y).abs()<0.6) {
            let target=*self.mine.get(&(at,h))?;
            return self.route(m,self.locate(m,start),|a|a==target);
        }
        if self.open_water(m,Cell::yard(at)) {
            return self.search_with_water(m,self.locate(m,start),|c| {
                c == Cell::yard(c.at) && (c.at-at).length_squared() <= 1
            }, DIR, &HashSet::new(), usize::MAX, true);
        }
        self.find(m,start,job)
    }

    pub(super) fn floor_path(&self, m: &Map, start: Vec3, index: usize) -> Option<VecDeque<Step>> {
        let target = Cell::room(index, m.objects.get(index)?.pos());
        if !self.floors.contains_key(&target) || self.blocked.contains(&target) {
            return None;
        }
        self.route(m, self.locate(m, start), |cell| cell == target)
    }

    pub(super) fn find(&self, m: &Map, start: Vec3, j: Job) -> Option<VecDeque<Step>> {
        let start = self.locate(m, start);
        let dest = Cell::yard(j.at);
        let on_floor = |a:Cell,h:i32| self.mine.get(&(a.at,h)).copied()==Some(a)
            || (a==Cell::yard(a.at) && m.tile(a.at.x,a.at.y).height==h);
        if let SiteWork(crate::settlement::Kind::Slice(lo,hi))=j.action {
            let surface = m.tile(j.at.x,j.at.y).height;
            return self.route(m,start,|a| {
                if (a.at-j.at).length_squared()!=1 {return false;}
                let h=(self.pos(m,a).unwrap().y*4.).round() as i32;
                let from_surface = a == Cell::yard(a.at)
                    && (hi == surface && h >= surface - 1 && h <= surface + 8
                        || h < hi && lo <= h + 11);
                from_surface || (on_floor(a,h) && h<=lo+1 && hi>=h && lo<=h+11)
            });
        }
        if let SiteWork(crate::settlement::Kind::Tunnel(h)) = j.action {
            return self.route(m,start,|a| (a.at-j.at).length_squared()==1 && on_floor(a,h));
        }
        if let SiteWork(kind @ crate::settlement::Kind::RemoveAccess { upper, .. }) = j.action {
            let index = crate::settlement::work::object_target(m, crate::settlement::Order {
                kind,
                at: j.at.to_array(),
            })?;
            let (_, landing) = crate::construction::access_cells(&m.objects[index]);
            return self.route(m, start, |a| (a.at - landing).length_squared() <= 1 && on_floor(a, upper));
        }
        if let SiteWork(crate::settlement::Kind::Stairs(h)|crate::settlement::Kind::Shaft(h,_)|crate::settlement::Kind::RemoveBelow(h)) = j.action {
            return self.route(m,start,|a| (a.at-j.at).length_squared()<=1 && on_floor(a,h));
        }
        if let SiteWork(crate::settlement::Kind::Cut(_))=j.action {
            let level=m.tile(j.at.x,j.at.y).height;
            return self.route(m,start,|a| a==Cell::yard(a.at) && (a.at-j.at).length_squared()==1
                && m.tile(a.at.x,a.at.y).height.abs_diff(level)<=1);
        }
        if j.action==Walk && let Some(h)=m.view_floor {
            return self.route(m,start,|a| a.at==j.at && on_floor(a,h));
        }
        if j.action == Privy {
            let front = Cell::yard(privy::entrance(m, j.at)?);
            if self.blocked.contains(&front) || self.walls.contains(&(front, dest))
                || !privy::in_front(m, self.pos(m, front)?, j.at) { return None; }
            return self.route(m, start, |a| a == front);
        }
        if matches!(j.action,Sit|Eat|Haul) {
            let below=m.objects.iter().find(|o|o.mine_floor.is_some() && match j.action {
                Sit=>needs::seat_tile(m,o)==Some(j.at),
                _=>crate::town_storage::capacity(o)>0 && o.contains(j.at),
            });
            if let Some(h)=below.and_then(|o|o.mine_floor) {
                return self.route(m,start,|a| (a.at-j.at).length_squared()<=1 && on_floor(a,h));
            }
        }
        // Jobs address a ground-floor object by world tile. The final step
        // belongs to its own room, even when the building is diagonal.
        if matches!(j.action, Haul | Eat | Sit)
            && let Some(o) = m.objects.iter().find(|o| {
                o.level == 0 && o.group != 0
                    && (if j.action == Sit {
                        crate::capabilities::has(&o.kind, "sit")
                    } else {
                        crate::town_storage::capacity(o) > 0
                    })
                    && tile(m.frame(o).transform_point(o.center())) == j.at
            })
            && let Some(target) = self.rooms.get(&(o.group, 0, o.pos()))
        {
            let beside = |a: Cell| a.room == target.room && (a.at - target.at).length_squared() <= 1;
            if target.room.is_some() && !beside(start) {
                let goals = std::iter::once(*target).chain(DIR.map(|d| target.shift(d)))
                    .filter(|c| !self.blocked.contains(c) && self.pos(m, *c).is_some()).collect();
                if self.closed_area(m, goals).is_some_and(|area| !area.contains(&start)) {
                    return None;
                }
            }
            return self.route(m, start, beside);
        }
        if j.action == Walk && self.open_water(m, dest) && !self.blocked.contains(&dest) {
            return self.search_with_water(m,start,|c| c == dest,DIR,&HashSet::new(),usize::MAX,true);
        }
        if j.action == Walk && (self.blocked.contains(&dest) || self.pos(m, dest).is_none()) {
            return None;
        }
        // A sealed work site cannot succeed. Avoid flooding the entire yard
        // for each candidate. The starting cell can itself be blocked.
        if j.action != Walk && !std::iter::once(dest).chain(DIR.map(|d| dest.shift(d)))
            .any(|c| c == start || (!self.blocked.contains(&c) && self.pos(m, c).is_some()))
        {
            return None;
        }
        self.route(m, start, |a| {
            a.room.is_none() && a.waypoint.is_none()
                && (a.at - j.at).length_squared() <= if j.action == Walk { 0 } else { 1 }
        })
    }
    pub(super) fn cooking_path(&self, m: &Map, start: Vec3, station: &Object) -> Option<VecDeque<Step>> {
        let at = super::cooking::position(m, station);
        self.fixture_path(m, start, station, |worker| super::cooking::within_reach(at, worker))
    }

    pub(super) fn fixture_path(&self, m: &Map, start: Vec3, station: &Object, reached: impl Fn(Vec3) -> bool) -> Option<VecDeque<Step>> {
        let at = super::cooking::position(m, station);
        let target = if station.mine_floor.is_none() && station.level > 0 {
            // An upstairs fixture on a removed landing has no work position.
            *self.rooms.get(&(station.group, station.level, station.pos()))?
        } else {
            self.rooms.get(&(station.group, station.level, station.pos()))
                .copied()
                .unwrap_or_else(|| self.locate(m, at))
        };
        let origin = self.locate(m, start);
        let can_access = |cell: Cell| {
            let delta = cell.at - target.at;
            if cell.room != target.room
                || cell.waypoint.is_some() && !station.mine_floor.is_some_and(|h| self.mine.get(&(cell.at, h)) == Some(&cell))
                || delta.x.abs() + delta.y.abs() > 1
                || self.blocked.contains(&cell) || self.walls.contains(&(cell, target))
            {
                return false;
            }
            let worker = if cell == origin { Some(start) } else { self.pos(m, cell) };
            worker.is_some_and(&reached)
        };
        if station.mine_floor.is_none() {
            let center = Cell { waypoint: None, ..target };
            let goals = std::iter::once(center).chain(DIR.map(|d| center.shift(d)))
                .filter(|&cell| can_access(cell)).collect();
            if self.closed_area(m, goals).is_some_and(|area| !area.contains(&origin)) {
                return None;
            }
        }
        self.route(m, origin, can_access)
    }

    pub(super) fn build_path(&self, m: &Map, start: Vec3, site: &Object) -> Option<VecDeque<Step>> {
        let origin = self.locate(m, start);
        let reach = super::build_now::reach(m, site);
        let target = self.rooms.get(&(site.group, site.level, site.pos())).copied()
            .unwrap_or_else(|| Cell::yard(site.pos()));
        let edge = crate::town::fixture(&site.kind) || site.kind == "Railing";
        self.route(m, origin, |cell| {
            if !edge && (self.walls.contains(&(cell, target))
                || target.room.is_some_and(|i| home(&m.objects[i])) && cell.room != target.room) {
                return false;
            }
            let pos = if cell == origin { Some(start) } else { self.pos(m, cell) };
            pos.is_some_and(&reach)
        })
    }

    fn relocation_room(&self, target: &Object) -> Option<Option<usize>> {
        if target.group != 0 {
            return Some(self.rooms.get(&(target.group, target.level, target.pos()))?.room);
        }
        (target.level == 0).then_some(None)
    }

    fn beside_relocation(
        &self, m: &Map, cell: Cell, target: &Object, room: Option<usize>,
    ) -> bool {
        let delta = (target.pos() - cell.at)
            .max(cell.at - target.last_cell())
            .max(IVec2::ZERO);
        let nearest = cell.at.clamp(target.pos(), target.last_cell());
        cell.room == room && cell.waypoint.is_none() && delta.element_sum() == 1
            && !self.walls.contains(&(cell, cell.shift(nearest - cell.at)))
            && !self.blocked.contains(&cell) && self.pos(m, cell).is_some()
    }

    fn relocation_sides<'a>(&'a self, m: &'a Map, object: &'a Object, room: Option<usize>)
        -> impl Iterator<Item = Cell> + 'a
    {
        let lo = object.pos() - IVec2::ONE;
        let hi = object.last_cell() + IVec2::ONE;
        (lo.x..=hi.x).flat_map(move |x| (lo.y..=hi.y).map(move |z| {
            Cell { room, at: ivec2(x, z), waypoint: None }
        })).filter(move |&cell| self.beside_relocation(m, cell, object, room))
    }

    // Trace possible incoming edges back to the yard. Links are paired by
    // link(). Ignore slopes and animals here so this can only reject impossible
    // starts. The normal forward search still validates every accepted move.
    fn relocation_pocket(&self, m: &Map, target: &Object, room: Option<usize>) -> Option<HashSet<Cell>> {
        self.closed_area(m, self.relocation_sides(m, target, room)
            .filter(|&cell| !self.open_water(m, cell)).collect())
    }

    fn closed_area(&self, m: &Map, mut todo: Vec<Cell>) -> Option<HashSet<Cell>> {
        let mut seen = HashSet::new();
        while let Some(cell) = todo.pop() {
            if cell.room.is_none() && cell.waypoint.is_none() { return None; }
            if !seen.insert(cell) || self.blocked.contains(&cell) { continue; }
            for prev in DIR.into_iter()
                .filter(|_| cell.waypoint.is_none())
                .map(|d| cell.shift(d))
                .chain(self.links.get(&cell).into_iter().flatten().map(|&(c, _)| c))
            {
                if !seen.contains(&prev) && !self.walls.contains(&(prev, cell))
                    && (self.pos(m, prev).is_some() || self.open_water(m, prev))
                {
                    todo.push(prev);
                }
            }
        }
        Some(seen)
    }

    // Furniture orders stay queued while animals move. A blocked approach in a
    // tiny room can otherwise make every available worker flood the whole map.
    // Follow incoming edges, including stairs, and stop at the first sign of
    // a large open area. Every successful route still uses the normal forward
    // tie-breaking order. Never keep a herd-dependent decision across ticks.
    fn can_approach_relocation(&self, m: &Map, origin: Cell, target: &Object, room: Option<usize>) -> bool {
        const LIMIT: usize = 64;
        let mut todo: Vec<_> = self.relocation_sides(m, target, room)
            .filter(|&c| !self.open_water(m, c)).collect();
        let mut seen = HashSet::new();
        while let Some(cell) = todo.pop() {
            if cell == origin || seen.len() >= LIMIT { return true; }
            if !seen.insert(cell) { continue; }
            let Some(there) = self.pos(m, cell).or_else(|| self.open_water(m, cell).then(|| self.swim_point(m, cell))) else {
                continue;
            };
            for prev in DIR.into_iter()
                .filter(|_| cell.waypoint.is_none())
                .map(|d| cell.shift(d))
                .chain(self.links.get(&cell).into_iter().flatten().map(|&(c, _)| c))
            {
                // A resident can leave a cell that became blocked underfoot.
                if seen.contains(&prev) || (prev != origin && self.blocked.contains(&prev))
                    || self.walls.contains(&(prev, cell))
                { continue; }
                let Some(here) = self.pos(m, prev).or_else(|| self.open_water(m, prev).then(|| self.swim_point(m, prev))) else {
                    continue;
                };
                if !self.access_edges.contains(&(prev, cell)) {
                    let rise = (self.surface_height(m, prev, here) - self.surface_height(m, cell, there)).abs();
                    if prev.room == cell.room && rise > 0.371
                        || prev.room != cell.room && (prev.room.is_none() || cell.room.is_none()) && rise > 0.62
                    { continue; }
                }
                let herd = &m.colony.fauna;
                if !crate::editor::yard_blocks(herd, here, there)
                    && !crate::editor::yard_blocks(herd, here, here.lerp(there, 0.5))
                {
                    todo.push(prev);
                }
            }
        }
        false
    }

    fn surface_height(&self, m: &Map, cell: Cell, position: Vec3) -> f32 {
        if self.open_water(m, cell) { m.tile(cell.at.x, cell.at.y).height as f32 * 0.25 }
        else { position.y }
    }

    pub(super) fn relocation_path(&self, m: &Map, start: Vec3, target: &Object) -> Option<VecDeque<Step>> {
        let room = self.relocation_room(target)?;
        let origin = self.locate(m, start);
        if room.is_some() && !self.can_approach_relocation(m, origin, target, room) {
            return None;
        }
        self.route(m, origin, |cell| self.beside_relocation(m, cell, target, room))
    }
    pub(super) fn fishing_bank(
        &self,
        m: &Map,
        start: Vec3,
        destinations: &HashMap<IVec2, super::fishing::Target>,
    ) -> Option<VecDeque<Step>> {
        let start_cell = self.locate(m, start);
        self.search(
            m,
            start_cell,
            |cell| {
                if cell.room.is_some() || cell.waypoint.is_some() || self.blocked.contains(&cell) {
                    return false;
                }
                let Some(target) = destinations.get(&cell.at) else { return false };
                let bank = if cell == start_cell { Some(start) } else { self.pos(m, cell) };
                bank.is_some_and(|bank| super::fishing::clear_cast(m, self, bank, *target, 6.))
            },
            DIR,
            &HashSet::new(),
            2048,
        )
    }

    pub(super) fn bed(&self, m: &Map, start: Vec3, resident: Option<u64>) -> Option<(usize, VecDeque<Step>)> {
        self.bed_route(m,start,resident,false)
    }
    pub(super) fn bed_route(&self,m:&Map,start:Vec3,resident:Option<u64>,medical:bool)->Option<(usize,VecDeque<Step>)>{
        let occupied: HashSet<_> = m
            .objects
            .iter()
            .filter_map(|o| o.person.as_ref()?.bed)
            .collect();
        let assigned = super::beds::assigned_bed(m, resident);
        let available = |i: &usize| {
            !occupied.contains(i) && if medical {m.objects.get(*i).is_some_and(|o|o.medical&&super::beds::is_bed(o))} else {super::beds::permits(m,*i,assigned)}
        };
        if !self.beds.values().flatten().any(available) {
            return None;
        }
        let mut bed = None;
        let path = self.route(m, self.locate(m, start), |a| {
            bed = self
                .beds
                .get(&a)
                .and_then(|v| v.iter().copied().find(available));
            bed.is_some()
        })?;
        Some((bed?, path))
    }
}

pub(super) fn advance(p: &mut Person, dt: f32, rate: f32) {
    let Some(step) = p.path.front().copied() else {
        return;
    };
    p.door = step.door;
    let delta = step.dest - p.position;
    let len = delta.length();
    let speed = super::WALK_SPEED * rate;
    let amount = (speed * dt).min(len);
    if delta.xz().length_squared() > 0.0001 {
        p.heading = delta.x.atan2(delta.z);
    }
    p.position += delta.normalize_or_zero() * amount;
    p.distance += crate::pose::gait::cycles(amount, speed);
    p.pace = rate;
    if amount >= len {
        p.position = step.dest;
        p.path.pop_front();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moving_obstacle_at_the_only_delivery_face_releases_without_rebuilding() {
        let mut m = Map::blank(24);
        let mut routes = Routes::default();
        routes.rebuild(&m, 1);
        let mut prop = Object::at("Chair", 0, 0, 0);
        prop.group = 1;
        let goal = Cell::room(0, IVec2::ZERO);
        let side = goal.shift(IVec2::X);
        let doorway = Cell::yard(ivec2(2, 0));
        let origin = Cell::yard(ivec2(4, 0));
        routes.rooms.insert((1, 0, prop.pos()), goal);
        routes.floors.insert(goal, point(goal.at, 0.12));
        routes.floors.insert(side, point(side.at, 0.12));
        routes.floor_frames.push((0, Transform::IDENTITY));
        routes.blocked.insert(goal);
        routes.blocked.insert(Cell::yard(side.at));
        routes.link(side, doorway, None);
        // This synthetic link was added after rebuild classified ordinary yard cells.
        routes.plain_ground[Routes::ground_index(&m, doorway).unwrap()] = false;
        let from = point(origin.at, 0.);
        let inside = point(side.at, 0.12);
        let animal = crate::town_fauna::new_animal(crate::town_fauna::Kind::Deer, 0, inside, 0., 1.);
        m.colony.fauna.animals.push(animal);
        assert!(!routes.can_approach_relocation(&m, origin, &prop, Some(0)));
        assert!(routes.relocation_path(&m, from, &prop).is_none());
        // A worker already beside the target does not cross a new edge.
        assert!(routes.relocation_path(&m, inside, &prop).unwrap().is_empty());
        m.colony.fauna.animals.clear();
        let path = routes.relocation_path(&m, from, &prop).unwrap();
        assert_eq!(path.back().unwrap().dest, inside);
        routes.walls.insert((doorway, side));
        assert!(routes.relocation_path(&m, from, &prop).is_none());
        routes.walls.clear();
        routes.blocked.insert(doorway);
        assert!(routes.relocation_path(&m, from, &prop).is_none());
        assert!(routes.relocation_path(&m, point(doorway.at, 0.), &prop).is_some());
    }

    #[test]
    fn yard_mask_keeps_cart_edges_across_wrapped_buckets() {
        for coord in [-256.01, -0.01, 0.01, 255.99, 256.01] {
            let center = vec3(coord, 0., coord);
            let mut mask = YardMask([0; 128]);
            mask.include(center, false);
            for offset in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z] {
                assert!(mask.near(center + offset * 2.));
                assert!(mask.near(center + offset * 1.5));
            }
            mask.include(center, true);
            for dx in [-3.5, 0., 3.5] {
                for dz in [-3.5, 0., 3.5] {
                    assert!(mask.near(center + vec3(dx, 0., dz)));
                }
            }
            assert!(!mask.near(center + Vec3::X * 12.));
        }
    }

    fn inn(link: &str) -> Map {
        let mut m = Map::blank(24);
        m.place(Object::at("Inn", -3, -5, 0)).unwrap();
        m.objects.retain(|o| o.kind != "Bed" || o.level == 1);
        if link == "Ladder" {
            let stairs = m.objects.iter_mut().find(|o| o.kind == "Stairs").unwrap();
            stairs.kind = link.into();
            stairs.d = 1;
        }
        m
    }
    #[test]
    fn mining_walk_speed_respects_mobility() {
        let m = Map::blank(16);
        for rate in [0.5,1.] {
            let mut p = Person::new(&m,&Object::at("Villager",0,0,0),0);
            let start = p.position;
            p.path.push_back(Step {dest:start+Vec3::X,door:None});
            advance(&mut p,0.4,rate);
            assert!((p.position.distance(start)-0.8*rate).abs()<0.001);
        }
    }

    #[test]
    fn build_stairs_connect_an_excavated_floor_to_the_surface() {
        let mut m = Map::blank(24);
        m.cell(ivec2(0, 1)).height = -6;
        m.cell(ivec2(0, 2)).add_floor(-12);
        let mut o = Object::at("Stairs", 0, 2, 0);
        assert!(crate::construction::fit_terrain_access(&m, &mut o, ivec2(0, 2), -12));
        assert_eq!(o.d, 3);
        assert!(m.place(o).is_some());
        let m: Map = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        let link = crate::construction::access(&m, &m.objects[0]).unwrap();
        let mut routes = Routes::default();
        routes.rebuild(&m, 1);
        for (from, to) in [(link.foot, link.head), (link.head, link.foot)] {
            let path = routes.chase(&m, from, to).unwrap();
            assert_eq!(path.back().unwrap().dest, to);
        }
    }

    #[test]
    fn fitted_access_routes_to_a_high_deck_and_back() {
        for kind in ["Stairs", "Ladder"] {
            let mut m = Map::blank(24);
            let mut deck = Object::at("Floor", 0, 0, 0);
            deck.level = 2;
            deck.rails = 15;
            m.objects.push(deck);
            let mut o = Object::at(kind, 0, 0, 0);
            assert!(crate::construction::fit_access(&m, &mut o, IVec2::ZERO, 2));
            m.objects.push(o);
            let link = crate::construction::access(&m, &m.objects[1]).unwrap();
            let mut routes = Routes::default();
            routes.rebuild(&m, 1);
            for (from, to) in [(link.foot, link.head), (link.head, link.foot)] {
                let path = routes.chase(&m, from, to).expect(kind);
                assert_eq!(path.back().unwrap().dest, to);
            }
        }
    }

    #[test]
    fn an_upper_deck_requires_a_ladder_to_reach_the_ground_below_it() {
        let mut map = Map::blank(16);
        let mut deck = Object::at("Floor", 0, 0, 0);
        deck.level = 1;
        map.objects.push(deck);
        let ground = point(IVec2::ZERO, 0.);
        let upper = point(IVec2::ZERO, crate::town::LEVEL + 0.12);
        let mut routes = Routes::default();
        routes.rebuild(&map, 1);
        assert_eq!(routes.locate(&map, ground), Cell::yard(IVec2::ZERO));
        assert_eq!(routes.locate(&map, upper), Cell::room(0, IVec2::ZERO));
        assert!(routes.chase(&map, ground, upper).is_none());

        // The generated ladder shares the same horizontal cell on both floors.
        map.objects.push(Object::at("Ladder", 0, 0, 0));
        routes.rebuild(&map, 2);
        for (from, to) in [(ground, upper), (upper, ground)] {
            let path = routes.chase(&map, from, to).expect("ladder connects distinct floors");
            assert_eq!(path.back().unwrap().dest, to);
        }
    }

    #[test]
    fn tired_worker_opens_door_reaches_bed_and_returns() {
        for link in ["Stairs", "Ladder"] {
            let m = inn(link);
            let mut r = Routes::default();
            r.rebuild(&m, 42);
            let mut p = Person::new(&m, &Object::at("Villager", 0, 2, 0), 0);
            p.energy = 3.;
            plan(&m, &mut p, &r, &default(), 0, &[]);
            let bed = p.bed.expect("upstairs bed");
            assert_eq!(m.objects[bed].level, 1);
            assert_eq!(p.sleeping_bed(), None);
            let mut opened = false;
            let mut ascended = false;
            for _ in 0..500 {
                if p.path.is_empty() {
                    break;
                }
                let prev = p.position;
                advance(&mut p, 0.05, 1.);
                opened |= p.door.is_some();
                ascended |= p.position.y > 0.5 && p.position.y < 2.;
                assert!(p.position.distance(prev) <= super::WALK_SPEED * 0.05 + 0.00001);
            }
            assert!(opened && ascended);
            assert_eq!(p.sleeping_bed(), Some(bed));
            assert!((p.position.y - crate::town::LEVEL - 0.12).abs() < 0.001);
            let back = r
                .find(
                    &m,
                    p.position,
                    Job {
                        action: Walk,
                        at: ivec2(0, 2),
                    },
                )
                .unwrap();
            assert!(back.iter().any(|s| s.door.is_some()));
            assert_eq!(back.back().unwrap().dest, vec3(0.5, 0., 2.5));
        }
    }
    #[test]
    fn gate_routes_hold_both_steps_and_avoid_posts() {
        let mut m = Map::blank(24);
        let gate = Object::at("Gate",-1,0,0);
        let key = crate::town_light::gate_key(&gate);
        m.objects.push(gate);
        let mut routes = Routes::default();
        routes.rebuild(&m,1);
        for side in [-1,1] {
            assert!(routes.blocked.contains(&Cell::yard(ivec2(side,0))));
            let route = routes.route(&m,Cell::yard(ivec2(0,side)),|c| c == Cell::yard(ivec2(0,-side))).unwrap();
            assert_eq!(route.len(),2);
            assert!(route.iter().all(|step| step.door == Some(key)));
        }
    }

    #[test]
    fn villagers_leave_and_return_through_each_gate_of_a_closed_palisade() {
        let mut m = Map::blank(32);
        let mut entrances = Vec::new();
        for (yaw, outward) in DIR.into_iter().enumerate() {
            let middle = outward * 5;
            let axis = ivec2(outward.y.abs(), outward.x.abs());
            let anchor = middle - axis;
            let gate = Object::at("Gate", anchor.x, anchor.y, yaw as i32);
            entrances.push((outward, crate::town_light::gate_key(&gate)));
            m.objects.push(gate);
            // Include only the positive end corner; the adjacent wall owns the other.
            for offset in [-4, -3, -2, 2, 3, 4, 5] {
                let at = middle + axis * offset;
                m.objects.push(Object::at("Palisade", at.x, at.y, 0));
            }
        }
        let mut routes = Routes::default();
        routes.rebuild(&m, 1);
        let mut worker = Person::new(&m, &Object::at("Villager", 0, 0, 0), 0);
        for (outward, key) in entrances {
            for target in [outward * 7, IVec2::ZERO] {
                worker.path = routes.find(&m, worker.position, Job { action: Walk, at: target })
                    .expect("villager must reach the other side");
                assert_eq!(worker.path.len(), 7);
                let mut opened = 0;
                for _ in 0..200 {
                    let remaining = worker.path.len();
                    let Some(step) = worker.path.front() else { break };
                    let at = tile(step.dest);
                    assert!(!routes.blocked.contains(&Cell::yard(at)));
                    let door = step.door;
                    advance(&mut worker, 0.05, 1.);
                    assert_eq!(worker.door, door);
                    if worker.path.len() < remaining && door == Some(key) {
                        opened += 1;
                    }
                }
                assert_eq!(opened, 2);
                assert_eq!(worker.position, point(target, 0.));
            }
        }
        // Remove all four openings. No route may slip through a post or corner.
        m.objects.retain(|o| o.kind != "Gate");
        for outward in DIR {
            let axis = ivec2(outward.y.abs(), outward.x.abs());
            for offset in -1..=1 {
                let at = outward * 5 + axis * offset;
                m.objects.push(Object::at("Palisade", at.x, at.y, 0));
            }
        }
        routes.rebuild(&m, 2);
        assert!(routes.find(&m, worker.position, Job { action: Walk, at: ivec2(0, 7) }).is_none());
    }

    #[test]
    fn settlers_use_door_steps_after_terrain_edit() {
        let mut m = Map::blank(24);
        let id = m.place(Object::at("Cottage", -2, -4, 0)).unwrap();
        let building = &m.objects[id];
        let mut door = None;
        crate::town_buildings::barriers(&m, building, |at, side, _, kind| {
            if kind == "Door" {
                door = Some((at, side));
            }
        });
        let (at, side) = door.unwrap();
        let dir = DIR[side];
        let inside = point(at, 0.12);
        let mut routes = Routes::default();
        routes.rebuild(&m, 1);
        assert!(routes.treads.is_empty());

        for n in 1..=5 {
            for offset in -1..=1 {
                let p = at + dir * n + ivec2(dir.y, dir.x) * offset;
                m.cell(p).height = -5;
            }
        }
        let outside = point(at + dir * 4, -1.25);
        let door_key = (m.objects[id].group, 0, at, side);
        routes.rebuild(&m, 2);
        assert!(routes.treads.len() >= 4);
        for (from, to) in [(outside, inside), (inside, outside)] {
            let route = routes.chase(&m, from, to).expect("stairs connect door to yard");
            assert!(route.iter().any(|step| step.door == Some(door_key)));
            let mut last = from;
            for step in route {
                assert!((step.dest.y - last.y).abs() <= 0.37 + 0.001, "{last:?} -> {step:?}");
                last = step.dest;
            }
            assert_eq!(last, to);
        }

        // Refresh with a solid obstacle crossing the flight, leaving the
        // destination accessible from the rest of the yard.
        for offset in -1..=1 {
            let p = at + dir + ivec2(dir.y, dir.x) * offset;
            m.objects.push(Object::at("Crate", p.x, p.y, 0));
        }
        routes.rebuild(&m, 3);
        assert!(routes.clear_spawn(tile(outside)));
        assert!(routes.chase(&m, inside, outside).is_none());
    }

    #[test]
    fn no_bed_through_walls_or_missing_stairs() {
        for obstacle in ["Stairs", "Door"] {
            let mut m = inn("Stairs");
            if obstacle == "Stairs" {
                m.objects.retain(|o| o.kind != "Stairs");
            } else {
                let mut door = crate::town_buildings::automatic(&m)
                    .into_iter()
                    .find(|o| o.kind == "Door")
                    .unwrap();
                door.kind = "Wall".into();
                m.objects.push(door);
            }
            let mut r = Routes::default();
            r.rebuild(&m, 1);
            assert!(r.bed(&m, vec3(0.5, 0., 2.5), None).is_none(), "{obstacle}");
        }
    }
    #[test]
    fn one_sleeper_per_bed() {
        let mut m = inn("Stairs");
        m.colony.minutes = 1321.;
        let mut r = Routes::default();
        r.rebuild(&m, 1);
        let mut v = Object::at("Villager", 0, 2, 0);
        let mut p = Person::new(&m, &v, 0);
        plan(&m, &mut p, &r, &default(), 0, &[]);
        assert!(p.bed.is_some());
        v.person = Some(Box::new(p));
        m.objects.push(v);
        let mut other = Person::new(&m, &Object::at("Villager", 1, 2, 0), 1);
        plan(&m, &mut other, &r, &default(), 1, &[]);
        assert!(other.bed.is_none());
        assert_eq!(other.job().unwrap().action, Rest);
    }

    #[test]
    fn bed_assignment_routes_owner_exclusively_even_when_unreachable() {
        let mut m = inn("Stairs");
        m.colony.minutes = 1321.;
        let upstairs = m.objects.iter().position(|o| o.kind == "Bed").unwrap();
        let public = m.objects.len();
        m.objects.push(Object::at("Bed", 2, 2, 0));
        let owner = m.objects.len();
        let mut o = Object::at("Villager", 0, 2, 0);
        o.person = Some(Box::new(Person::new(&m, &o, 0)));
        m.objects.push(o);
        assert!(crate::town_colony::beds::assign(&mut m, upstairs, Some(owner)));

        let mut routes = Routes::default();
        routes.rebuild(&m, 1);
        let mut resident = (**m.objects[owner].person.as_ref().unwrap()).clone();
        plan(&m, &mut resident, &routes, &default(), 0, &[]);
        assert_eq!(resident.bed, Some(upstairs));
        let mut guest = Person::new(&m, &Object::at("Villager", 1, 2, 0), 1);
        plan(&m, &mut guest, &routes, &default(), 1, &[]);
        assert_eq!(guest.bed, Some(public));

        m.objects.retain(|o| o.kind != "Stairs");
        routes.rebuild(&m, 2);
        resident.cancel();
        plan(&m, &mut resident, &routes, &default(), 0, &[]);
        assert_eq!(resident.bed, None);
        assert_eq!(resident.job().unwrap().action, Rest);
    }
}

#[test]
fn crafting_fixtures_block_cells_and_leave_an_adjacent_work_position() {
    for kind in ["Crafting Bench", "Spinner", "Tanning Rack", "Sawbench"] {
        let mut map = Map::blank(24);
        map.objects.push(crate::town::Object::at(kind, 0, 0, 1));
        let mut routes = Routes::default();
        routes.rebuild(&map, 0);
        assert!(!routes.clear_spawn(IVec2::ZERO), "{kind}");
        let start = vec3(-2.5, 0., 0.5);
        let path = routes.cooking_path(&map, start, &map.objects[0]).unwrap();
        let end = path.back().unwrap().dest;
        assert_ne!(tile(end), IVec2::ZERO);
        assert!(super::cooking::within_reach(vec3(0.5, 0., 0.5), end));
    }
}
