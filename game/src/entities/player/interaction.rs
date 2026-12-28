use super::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Target {
    Resource(crate::town_harvest::ResourceTarget),
    Bush(usize),
    Soil(IVec2),
    Bed(usize),
    Storage(usize),
    Production(usize),
    Pane(usize),
    Door(super::Door),
    Link(usize),
    Animal(usize),
    Cart(usize),
    Trough(usize),
    River(IVec2),
    Nest(crate::town_land::birds::nesting::Harvest),
    Catch(crate::town_fish::Catch),
    Cast(Vec3),
    Drop(usize),
    Job(IVec2),
}
use Target::*;
#[derive(Default)]
pub(super) struct Menu {
    target: Option<Target>,
    labels: Vec<&'static str>,
    choice: usize,
    wheel: f32,
    held: bool,
    line: Option<Angling>,
    search: Option<BushSearch>,
    buttons: RodButtons,
    toss: Option<(Vec3,f32)>,
    landing: Option<(Swimmer, Vec3, crate::town_fish::FishStats, f32)>,
}
include!("../../colony/jobs/angling.rs");
const SEARCH_SECONDS: f32 = 2.5;
struct BushSearch {
    task: BushTask,
    at: Vec3,
    timer: crate::timed_action::Timed<()>,
}

enum BushTask {
    Apples(usize),
    Search { index: usize, berries: bool },
    Plant { cell: IVec2, variety: usize },
}

impl Menu {
    fn select(&mut self, target: Target, labels: Vec<&'static str>, wheel: f32) {
        if self.target != Some(target) || self.labels != labels {
            *self = Self {
                target: Some(target),
                labels,
                ..default()
            };
        }
        if self.labels.len() > 1 {
            self.wheel -= wheel;
            if self.wheel.abs() >= 0.5 {
                self.choice = (self.choice as i32 + self.wheel.signum() as i32)
                    .rem_euclid(self.labels.len() as i32) as usize;
                self.wheel = 0.;
            }
        }
    }
}
fn distance(ray: Ray3d, point: Vec3, r: f32) -> Option<f32> {
    let d = (point - ray.origin).dot(*ray.direction);
    (d > 0. && ray.get_point(d).distance_squared(point) < r * r).then_some(d)
}
fn aperture(edge: &windows::Edge, ray: Ray3d) -> Option<f32> {
    let denom = ray.direction.dot(edge.normal);
    if denom.abs() < 0.0001 {
        return None;
    }
    let d = (edge.center - ray.origin).dot(edge.normal) / denom;
    let local = ray.get_point(d) - edge.center;
    let (w, lo, hi) = match edge.kind {
        windows::Kind::Pane => (0.47, 0.84, 2.21),
        windows::Kind::Entry if edge.key.3 == crate::town_light::FENCE_GATE => (0.5, 0., 1.05),
        windows::Kind::Entry if edge.key.3 == usize::MAX => (1., 0., 2.9),
        windows::Kind::Entry => (0.49, 0., 2.31),
        _ => return None,
    };
    (d > 0. && (lo..=hi).contains(&local.y) && local.dot(edge.normal.cross(Vec3::Y)).abs() <= w)
        .then_some(d)
}
impl Player {
    pub(crate) fn search_progress(&self) -> Option<f32> {
        Some(self.cursor.search.as_ref()?.timer.fraction())
    }
    pub(crate) fn picking_apples(&self) -> bool {
        self.cursor.search.as_ref().is_some_and(|s| matches!(s.task, BushTask::Apples(_)))
    }
    pub(crate) fn rustling(&self) -> Option<(Vec3, f32)> {
        let search = self.cursor.search.as_ref()?;
        matches!(search.task, BushTask::Search { .. }).then_some((search.at, search.timer.fraction()))
    }
    fn bush_at(&self, m: &Map, i: usize) -> Option<Vec3> {
        let o = m.objects.get(i)?;
        if !crate::town_harvest::bush(&o.kind) || o.level != self.level || o.decor || o.harvest.as_ref().is_some_and(|s| s.fall > 0.) {
            return None;
        }
        let at = m.frame(o).transform_point(o.center().with_y(town_land::placement_y(m, o)));
        (at.distance(self.position) <= 1.35 && self.clear_path(m, at + Vec3::Y * 0.38)).then_some(at)
    }
    pub(crate) fn use_label(&self, offset: i32) -> String {
        let m = &self.cursor;
        if let Some(progress) = self.search_progress() {
            let action = match m.search.as_ref().unwrap().task {
                BushTask::Plant { .. } => "Planting",
                BushTask::Apples(_) => "Picking apples",
                BushTask::Search { berries: true, .. } => "Picking berries",
                _ => "Searching bush",
            };
            return if offset == 0 { format!("{action}    {:.0}%", (progress * 100.).floor()) } else { String::new() };
        }
        if let Some((fish, _, stats, age)) = m.landing {
            let (name, cm) = fish.measure(fish.scale_for(stats));
            return match offset {
                0 if age >= 0.57 => format!("{name}    {cm} cm"),
                1 if age >= 0.57 => stats.details(),
                _ => String::new(),
            };
        }
        if let Some(line) = &m.line { return line.label(offset).into(); }
        let i = m.choice as i32 + offset;
        if offset == 0 && !m.labels.is_empty() {
            if m.labels[m.choice].starts_with("Growing") || m.labels[m.choice].starts_with("Need ") { return m.labels[m.choice].into(); }
            if matches!(m.target, Some(Cast(_))) { return format!("LMB   {}", m.labels[m.choice]); }
            return format!("E    {}", m.labels[m.choice]);
        }
        if i < 0 || i >= m.labels.len() as i32 {
            return String::new();
        }
        format!(
            "{}   {}",
            if offset < 0 { "^" } else { "v" },
            m.labels[i as usize]
        )
    }
    // These interactions can belong to a room edge or a tile without a prop.
    pub(crate) fn hover_interaction<'a>(&'a self, m: &'a Map) -> Option<&'a str> {
        use crate::town_harvest::ResourceTarget;
        match self.cursor.target? {
            Bush(i) => Some(&m.objects.get(i)?.kind),
            Soil(_) => Some("Plant fruit"),
            Pane(_) => Some("Window"),
            Door(key) if key.3 == crate::town_light::FENCE_GATE => Some("Fence Gate"),
            Door(key) if key.3 == usize::MAX => Some("Gate"),
            Door(_) => Some("Door"),
            Link(i) => {
                let link = self.scene.links.get(i)?;
                Some(if link.ladder { "Ladder" } else { "Stairs" })
            }
            Bed(_) => Some("Bed"),
            Storage(i) | Production(i) => Some(&m.objects.get(i)?.kind),
            Job(at) => m.objects.iter().find(|o| o.pos() == at && !home(o) && o.person.is_none())
                .map(|o| o.kind.as_str()).or_else(|| self.cursor.labels.first().copied()),
            Resource(ResourceTarget::Corpse(_)) => None,
            Resource(ResourceTarget::Orchard(i)) => {
                let o = m.objects.get(i)?;
                Some(o.person.as_ref().map_or(o.kind.as_str(), |p| p.name.as_str()))
            }
            // Loose items already have labels. Fauna use the live mesh hit.
            Resource(ResourceTarget::Loose(_)) | Animal(_) | Cart(_) | Trough(_) | River(_) | Nest(_) | Catch(_) | Cast(_) | Drop(_) => None,
        }
    }
    pub(crate) fn has_target(&self) -> bool {
        self.cursor.landing.is_some_and(|(_,_,_,age)| age >= 0.57) || !self.cursor.labels.is_empty()
    }
    fn clear_path(&self, m: &Map, pos: Vec3) -> bool {
        let start = self.position + Vec3::Y * 1.2;
        let Ok((dir, d)) = Dir3::new_and_length(pos - start) else {
            return true;
        };
        windows::blocker(
            &self.scene.edges,
            m,
            &self.doors,
            Ray3d::new(start, dir),
            d - 0.08,
        )
        .is_none()
    }
    fn seed_choices(&self, m: &Map) -> Vec<&'static str> {
        let Some(p) = m.objects.get(self.index).and_then(|o| o.person.as_ref()) else { return vec![] };
        crate::town_harvest::PLANT_LABELS.into_iter().enumerate()
            .filter_map(|(i, label)| p.equipment.has_food(crate::town_harvest::SEED_FOOD[i]).then_some(label)).collect()
    }

    fn plant_site(&self, m: &Map, cell: IVec2) -> Option<Vec3> {
        if self.level != 0 || !m.inside(cell) { return None; }
        let tile = m.tile(cell.x, cell.y);
        if !matches!(tile.kind.as_str(), "" | "Grass") { return None; }
        let at = vec3(cell.x as f32 + 0.5, tile.height as f32 * 0.25, cell.y as f32 + 0.5);
        if !(0.78..=1.65).contains(&at.xz().distance(self.position.xz()))
            || (at.y - self.position.y).abs() > 0.5
            || !self.clear_path(m, at + Vec3::Y * 0.15) { return None; }
        let plot = Object::at("Bush", cell.x, cell.y, 0);
        if m.objects.iter().any(|o| o.level == 0 && (if let Some(p) = &o.person {
            p.position.xz().distance(at.xz()) < 0.75
        } else {
            m.intersects(o, &plot) || (o.center().xz() - at.xz()).abs().max_element() < 0.98
        })) || yard_blocks(&m.colony.fauna, at, at) || m.drops.iter().any(|d| Vec3::from_array(d.at).distance(at) < 0.5) {
            return None;
        }
        Some(at)
    }

    pub(super) fn planting_marker(&self, m: &Map) -> Option<Vec3> {
        let Soil(cell) = self.cursor.target? else { return None };
        self.plant_site(m, cell)
    }

    fn nearby_loot(&self, m: &Map) -> Option<Target> {
        if fauna::ridden(m).is_some() {
            return None;
        }
        m.objects.iter().enumerate()
            .filter_map(|(i, o)| {
                if i == self.index { return None; }
                let (target, at) = if let Some(person) = &o.person {
                    let corpse = crate::town_harvest::ResourceTarget::Corpse(i);
                    if !crate::town_harvest::available_body(o)
                        || person.position.distance_squared(self.position) > 2.25 * 2.25
                        || !crate::town_harvest::actions(m, corpse, self.index).contains(&"Loot body")
                    {
                        return None;
                    }
                    (Resource(corpse), person.position)
                } else {
                    (Storage(i), crate::town_storage::access(m, i, self.position)?)
                };
                self.scene.loot_path(m, self.position, at, Some(self))
                    .then_some((target, self.position.distance_squared(at)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(target, _)| target)
    }

    fn pick_use(&self, t: &Town, ray: Ray3d, picker: &hit::HitTest) -> Option<Target> {
        let m = &t.map;
        let f = &m.colony.fauna;
        let mounted = fauna::ridden(m);
        let mut result = None;
        let mut best = 4096.;
        if let Some((i, d)) = picker.fauna_hit(ray) {
            let chosen = if let Some(a) = f.animals.get(i) {
                let ok = mounted.map_or_else(
                    || {
                        self.level == 0
                            && a.position.distance(self.position) < 2.8
                            && self.clear_path(m, a.position + Vec3::Y)
                    },
                    |h| h == i,
                );
                ok.then_some(Animal(i))
            } else if let Some(c) = f.carts.get(i - f.animals.len()) {
                let ok = mounted.map_or_else(
                    || {
                        self.level == 0
                            && c.position.distance(self.position) < 2.6
                            && self.clear_path(m, c.position + Vec3::Y)
                    },
                    |h| fauna::cart_horse(c) == Some(h),
                );
                ok.then_some(Cart(i - f.animals.len()))
            } else {
                let n = i - f.animals.len() - f.carts.len();
                f.troughs
                    .get(n)
                    .filter(|p| {
                        mounted.is_none()
                            && p.distance(self.position) < 2.2
                            && self.clear_path(m, **p + Vec3::Y * 0.5)
                    })
                    .map(|_| Trough(n))
            };
            result = chosen;
            best = d;
        }
        if mounted.is_some() {
            return result;
        }
        let mut cast = None;
        if self.swim < 0.1 && self.level == 0 && ray.direction.y < -0.001
            && m.objects[self.index].person.as_ref().is_some_and(|p| p.equipment.holds_rod())
        {
            let cell = ground(m, ray);
            if m.inside(cell) && m.tile(cell.x,cell.y).kind == "Water" {
                let y = m.tile(cell.x,cell.y).height as f32 * 0.25;
                let at = plane(ray, y - 0.1).with_y(y);
                if at.xz().floor().as_ivec2() == cell && self.scene.loot_path(m,self.position,at,Some(self)) {
                    cast = Some(Cast(at));
                }
            }
        }
        for r in crate::town_fish::river::nearby(m,self.position){
            if !self.scene.loot_path(m,self.position,r.closest(self.position),Some(self)){continue}
            let half=match r.item {inventory::LOG=>0.63, inventory::STICK=>0.36,_=>0.};
            let axis=vec3(r.yaw.sin(),0.,r.yaw.cos())*r.size*half;
            for step in -3..=3 {
                if let Some(d)=distance(ray,r.aim()+axis*(step as f32/3.),0.23) && d<best {
                    result=Some(River(r.cell));
                    best=d;
                }
            }
        }
        if cast.is_some() && !matches!(result, Some(River(cell))
            if crate::town_fish::river::find(m, cell).is_some_and(|r| r.item == inventory::LOG)) {
            return cast;
        }
        for (&catch, world, visible) in &picker.catches {
            if !visible.get() || m.caught.contains(&catch.key) { continue; }
            let at = world.translation();
            let range = at.distance_squared(self.position);
            if range <= 2.25 * 2.25 && let Some(d) = distance(ray, at, 0.22)
                && d < best
                && !(catch.item == inventory::FROG && matches!(result, Some(River(cell))
                    if crate::town_fish::river::find(m, cell).is_some_and(|r| r.item == inventory::LOG
                        && r.closest(at).xz().distance_squared(at.xz()) < 0.18 * 0.18)))
                && self.scene.loot_path(m, self.position, at, Some(self))
            {
                result = Some(Catch(catch));
                best = d;
            }
        }
        if self.swim >= 0.1 { return result.filter(|t| matches!(t, River(_) | Catch(_))) }
        for (i, bed) in m.objects.iter().enumerate() {
            if crate::town_harvest::bush(&bed.kind) {
                if let Some(at) = self.bush_at(m, i) {
                    let scale = town_land::natural_scale(bed);
                    let rotation = m.frame(bed).rotation * Quat::from_rotation_y(bed.yaw as f32 * std::f32::consts::FRAC_PI_2);
                    // Include the crown and both outer clusters in the interaction.
                    for offset in [vec3(0.,0.4,0.), vec3(0.,0.78,0.), vec3(-0.48,0.53,0.), vec3(0.48,0.53,0.)] {
                        if let Some(d) = distance(ray, at + rotation * offset * scale, 0.44 * scale)
                            && d < best
                        {
                            best = d;
                            result = Some(Bush(i));
                        }
                    }
                }
                continue;
            }
            if !crate::capabilities::has(&bed.kind, "sleep") || bed.level != self.level {
                continue;
            }
            let frame = m.frame(bed);
            let center = frame
                .transform_point(bed.center())
                .with_y(m.base(bed) + 0.78);
            let inverse = frame.rotation.inverse();
            let half = vec2(bed.w as f32, bed.d as f32) * 0.5;
            let gap = ((inverse * (self.position - center)).xz().abs() - half).max(Vec2::ZERO);
            if gap.length() > 1.25 || !self.clear_path(m, center) {
                continue;
            }
            for height in [0., -0.28, -0.55] {
                if let Some(d) =
                    ray.intersect_plane(center + Vec3::Y * height, InfinitePlane3d::new(Vec3::Y))
                    && d < best
                    && (inverse * (ray.get_point(d) - center))
                        .xz()
                        .abs()
                        .cmple(half)
                        .all()
                {
                    result = Some(Bed(i));
                    best = d;
                }
            }
        }
        for (i, e) in self.scene.edges.iter().enumerate() {
            if e.key.1 != self.level
                || e.center.xz().distance(self.position.xz()) > 1.6
                || (e.center.y - self.position.y).abs() > 1.25
            {
                continue;
            }
            if let Some(d) = aperture(e, ray)
                && d < best
                && self.clear_path(m, e.center + Vec3::Y * 1.4)
            {
                best = d;
                result = Some(if e.kind == windows::Kind::Pane {
                    Pane(i)
                } else {
                    Door(e.key)
                });
            }
        }
        if let Some((target, d, p)) = crate::town_harvest::aimed(m, ray, self.position)
            && d < best
            && self.clear_path(m, p + Vec3::Y * 0.22)
        {
            best = d;
            result = Some(Resource(target));
        }
        if self.level==0 {
            for tree in &m.objects {
                if !crate::town_harvest::tree(tree) || tree.center().xz().distance_squared(self.position.xz())>5.1 {continue;}
                if let Some(n)=crate::town_land::birds::nesting::harvest_at(m,tree.pos().to_array()) {
                    let base=n.base(m);
                    if base.distance_squared(self.position)>2.25*2.25 || !self.clear_path(m,base+Vec3::Y) {continue;}
                    for at in [n.crown,base+Vec3::Y,base+Vec3::Y*0.45] {
                        if let Some(d)=distance(ray,at,0.44) && d < best+0.15 {
                            result=Some(Nest(n));
                            best=d;
                        }
                    }
                }
            }
        }
        for (i, drop) in m.drops.iter().enumerate() {
            let at = Vec3::from_array(drop.at);
            if at.distance(self.position) > 2.25 || !self.scene.loot_path(m,self.position,at,Some(self)) {
                continue;
            }
            if drop.loot.item == inventory::STICK {
                let axis = Quat::from_rotation_y(crate::art::stick_yaw(at)) * Vec3::Z;
                for offset in [-0.25, 0., 0.25] {
                    if let Some(d) = distance(ray, at + axis * offset, 0.205) && d < best {
                        best = d;
                        result = Some(Drop(i));
                    }
                }
                continue;
            }
            let shaft = drop
                .embedded
                .map(|[x, y, z, _]| -vec3(x, y, z).normalize_or_zero() * 0.72)
                .unwrap_or(Vec3::Z * 0.83);
            let single = drop.loot.item == inventory::ARROWS && drop.loot.qty == 1;
            for step in 0..=if single { 8 } else { 0 } {
                if let Some(d) = distance(
                    ray,
                    at + shaft * (step as f32 / 8.),
                    if single { 0.105 } else { 0.27 },
                ) && d < best + 0.02
                {
                    best = d;
                    result = Some(Drop(i));
                }
            }
        }
        for (i, link) in self.scene.links.iter().enumerate() {
            let Some(up) = link.going_up(self.position, self.level) else { continue; };
            let from = if up { link.foot } else { link.head };
            if from.xz().distance(self.position.xz()) > 1.6 {
                continue;
            }
            let samples = (link.foot.distance(link.head) * 3.).ceil().max(8.) as i32;
            for step in 0..=samples {
                let sample = step as f32 / samples as f32;
                let pos = if let Some(corner) = link.corner() {
                    if step == samples { link.head } else { link.foot.lerp(corner, sample) }
                } else {
                    link.foot.lerp(link.head, sample)
                };
                if let Some(d) = distance(ray, pos, 0.49)
                    && d < best
                {
                    result = Some(Link(i));
                    best = d;
                }
            }
        }
        if result.is_some() {
            return result;
        }
        if let Some((i, _)) = pick(t, ray, false)
            && i != self.index
            && !home(&m.objects[i])
        {
            let o = &m.objects[i];
            if crate::town_pack::book::production_in_reach(m, o, self.position,
                |m, at| self.scene.loot_path(m, self.position, at, Some(self))) {
                return Some(Production(i));
            }
            if crate::town_storage::access(m, i, self.position)
                    .is_some_and(|at| self.scene.loot_path(m, self.position, at, Some(self)))
            {
                return Some(Storage(i));
            }
            return Some(Job(crate::town_colony::seat_tile(m, o).unwrap_or_else(|| o.pos())));
        }
        let at = ground(m, ray);
        if ray.direction.y < 0. && !self.seed_choices(m).is_empty() && self.plant_site(m, at).is_some() {
            return Some(Soil(at));
        }
        m.inside(at).then_some(Job(at))
    }
    pub(in crate::editor) fn use_cursor(
        &mut self,
        t: &mut Town,
        keys: &ButtonInput<KeyCode>,
        scroll: f32,
        aim: Option<Ray3d>,
        picker: &hit::HitTest,
        dirty: &mut bool,
        dt: f32,
    ) -> bool {
        self.prompt.clear();
        let buttons = std::mem::take(&mut self.cursor.buttons);
        if let Some((fish, at, stats, age)) = self.cursor.landing {
            if let Some((_, elapsed)) = &mut self.cursor.toss {
                let before = *elapsed;
                *elapsed += dt;
                if before < 0.85 && *elapsed >= 0.85 {
                    t.map.held_fish = None;
                    fishing_sound(include_bytes!("../../../assets/audio/fishing/fish_plunge.wav"));
                }
                if *elapsed >= 1.35 {
                    self.cursor = default();
                    self.feedback = Some(("Released".into(), 1.2));
                }
            } else if age >= 0.62 && buttons.cancel {
                self.cursor.toss = Some((fish.return_point(&t.map, self.position, at), 0.));
                self.feedback = None;
            } else if age >= 0.62 && buttons.tap {
                let result = fish.keep(&mut t.map, self.index, Some(stats));
                if result.starts_with("Caught") {
                    *dirty = true;
                    t.map.held_fish = None;
                    self.cursor = default();
                    self.feedback = Some(("Kept fish".into(), 1.2));
                } else {
                    self.feedback = Some((format!("{result}    RMB release"), 1.5));
                }
            } else {
                self.cursor.landing = Some((fish, at, stats, (age + dt).min(1.5)));
            }
            return true;
        }
        if let Some(mut search) = self.cursor.search.take() {
            use KeyCode::*;
            let cancel = keys.just_pressed(KeyE) || keys.any_pressed([KeyW, KeyA, KeyS, KeyD, Space])
                || self.swim >= 0.1 || self.air > 0. || self.climb.is_some()
                || fauna::mounted(&t.map, self.index)
                || match search.task {
                    BushTask::Apples(i) => !t.map.objects.get(i).is_some_and(|o| {
                        crate::town_harvest::ripe_apples(o) && o.level == self.level
                            && t.map.frame(o).transform_point(o.center().with_y(t.map.base(o))) == search.at
                            && self.position.distance(search.at) <= 2.1 && self.clear_path(&t.map, search.at + Vec3::Y * 0.22)
                    }),
                    BushTask::Plant { cell, .. } => self.plant_site(&t.map, cell) != Some(search.at),
                    BushTask::Search { index, berries } => self.bush_at(&t.map, index) != Some(search.at)
                        || !crate::town_harvest::bush_ready(&t.map.objects[index])
                        || berries != (crate::town_harvest::fruit(&t.map.objects[index]) == crate::town_harvest::Fruit::Ripe),
                };
            let result = if cancel {
                if matches!(search.task, BushTask::Plant { .. }) { "Planting cancelled" } else { "Search cancelled" }
            } else if search.timer.tick(dt) {
                match search.task {
                    BushTask::Apples(i) => {
                        *dirty = true;
                        crate::town_harvest::pick_apples(&mut t.map, i, self.index, self.position)
                    }
                    BushTask::Plant { cell, variety } => {
                        let p = t.map.objects[self.index].person.as_mut().unwrap();
                        if p.equipment.spend_food(crate::town_harvest::SEED_FOOD[variety]) {
                            t.map.objects.push(crate::town_harvest::seedling(cell, variety));
                            t.revision += 1;
                            *dirty = true;
                            ["Red berry planted", "Blueberry planted", "Blackberry planted", "Apple planted"][variety]
                        } else { "Fruit no longer available" }
                    }
                    BushTask::Search { index, berries } => {
                        if !berries {
                            let o = &t.map.objects[index];
                            let rotation = t.map.frame(o).rotation * Quat::from_rotation_y(o.yaw as f32 * std::f32::consts::FRAC_PI_2);
                            t.brush_fall = Some(Transform::from_translation(search.at).with_rotation(rotation)
                                .with_scale(Vec3::splat(town_land::natural_scale(o))));
                        }
                        use std::hash::{BuildHasher, RandomState};
                        let roll = RandomState::new().hash_one(index) as usize;
                        *dirty = true;
                        crate::town_harvest::search_bush(&mut t.map, index, self.index, self.position, roll)
                    }
                }
            } else {
                self.cursor.search = Some(search);
                return true;
            };
            self.cursor = default();
            self.feedback = Some((result.into(), 1.8));
            return true;
        }
        if let Some(mut line) = self.cursor.line.take() {
            let end = self.update_line(&mut line, t, buttons, picker, dt);
            if let Some(reason) = end {
                let msg = if reason == "Landed" {
                    let fish = line.fish.unwrap();
                    if !t.map.caught.contains(&fish.key) {
                        t.map.held_fish = Some(fish.key);
                        line.sound(false);
                        fishing_sound(include_bytes!("../../../assets/audio/fishing/fish_plunge.wav"));
                        self.feedback = None;
                        self.cursor = default();
                        self.cursor.landing = Some((fish, line.live, fish.stats_at(&t.map), 0.));
                        return true;
                    }
                    "Fish escaped"
                } else { reason };
                self.cursor = default();
                self.feedback = Some((msg.into(), 1.8));
            } else {
                self.cursor.line = Some(line);
            }
            return true;
        }
        if self.climb.is_some() || self.air != 0. {
            self.cursor = default();
            return false;
        }
        let Some(mut target) = aim
            .and_then(|ray| self.pick_use(t, ray, picker))
            .or_else(|| self.nearby_loot(&t.map))
        else {
            self.cursor = default();
            return false;
        };
        let riding = fauna::mounted(&t.map, self.index);
        // Keep aimed actions first, but use nearby loot when pointing at idle ground.
        let job = if let Job(at) = target {
            let action = crate::town_colony::manual(t, self.index, self.position, at, false);
            if action.is_none() && let Some(loot) = self.nearby_loot(&t.map) {
                target = loot;
            }
            action
        } else {
            None
        };
        let f = &t.map.colony.fauna;
        let labels = match target {
            Soil(_) => {
                let choices = self.seed_choices(&t.map);
                self.prompt = if choices.len() > 1 { "Scroll to choose    Uses 1 fruit" }
                    else if choices.first() == Some(&"Plant apple") { "Uses 1 apple" } else { "Uses 1 berry" }.into();
                choices
            }
            Bush(i) if !crate::town_harvest::bush_ready(&t.map.objects[i]) => {
                vec![if crate::town_harvest::bush_size(&t.map.objects[i]) < 0.5 {
                    "Growing    Seedling"
                } else { "Growing    Young bush" }]
            }
            Bush(i) => {
                use crate::town_harvest::{fruit, Fruit};
                match fruit(&t.map.objects[i]) {
                    Fruit::Ripe => vec![match crate::town_harvest::berry_item(&t.map.objects[i]) {
                        inventory::BLUEBERRIES => "Pick blueberries",
                        inventory::BLACKBERRIES => "Pick blackberries",
                        _ => "Pick red berries",
                    }],
                    Fruit::Bare => vec!["Search bush"],
                    Fruit::Small | Fruit::Growing => {
                        self.prompt = "Unripe berries    Searching removes bush".into();
                        vec!["Search bush"]
                    }
                }
            }
            Production(i) => {
                let mut actions = vec!["Open production"];
                actions.extend(crate::town_colony::manual(t, self.index, self.position, t.map.objects[i].pos(), false));
                actions
            }
            Storage(i) if t.map.objects[i].kind == "Chest" => vec!["Loot chest"],
            Storage(_) => vec!["Open storage"],
            Bed(i) => {
                if let Some(reason) = crate::town_colony::beds::sleep_denial(&t.map, self.index, i) {
                    self.prompt = reason.into();
                    vec![]
                } else {
                    vec!["Sleep"]
                }
            }
            Resource(r) => {
                if let crate::town_harvest::ResourceTarget::Loose(i) = r
                    && let Some(hint) = t.map.debris[i].butcher_hint()
                {
                    self.prompt = hint.into();
                }
                crate::town_harvest::actions(&t.map, r, self.index)
            }
            Animal(i) => {
                let a = &f.animals[i];
                self.prompt = fauna::status(a);
                let mut v = if riding {
                    vec!["Dismount", "Feed horse"]
                } else if a.kind == fauna::Kind::Horse {
                    fauna::wagon::horse_actions(&t.map, i)
                } else {
                    vec!["Feed animal"]
                };
                if !fauna::can_feed(&t.map, i, self.index) {
                    v.retain(|a| !a.starts_with("Feed"));
                }
                v
            }
            Cart(i) => {
                let c = &f.carts[i];
                self.prompt = format!(
                    "{}    {}",
                    if c.covered {
                        "Covered wagon · Two horses"
                    } else {
                        "Dray"
                    },
                    if c.iron { "Iron wheels" } else { "Wood wheels" }
                );
                fauna::wagon::cart_actions(&t.map, i, riding)
            }
            Trough(_) => {
                self.prompt = format!("Grain {}/8    Water {}/8", f.grain, f.water);
                if f.water < 8 || (f.grain < 8 && crate::town_storage::totals(&t.map)[1] > 0) {
                    vec!["Fill trough"]
                } else {
                    vec![]
                }
            }
            Catch(catch) => vec![catch.label()],
            Cast(at) if at.distance(self.position) > CAST_REACH => vec!["Need closer water"],
            Cast(_) => {
                let f = crate::town_health::fighter(&t.map.objects[self.index]);
                if !crate::inventory::has_rod(&f) { vec!["Need fishing rod"] }
                else if !crate::inventory::has_bait(&f) { vec!["Need bait"] }
                else { vec!["Cast (1 bait)"] }
            },
            Nest(n) => vec![if n.item==inventory::EGG {"Collect egg"}else{"Take empty nest"}],
            River(cell) => {
                match crate::town_fish::river::find(&t.map,cell).map(|r|r.item){
                    Some(inventory::LOG)=>vec!["Take log"],
                    Some(inventory::STICK)=>vec!["Take stick"],
                    Some(inventory::LEAF)=>vec!["Take leaf"],
                    Some(inventory::ROCK)=>vec!["Take rock"],
                    _=>vec![],
                }
            }
            Drop(i) => {
                let loot = t.map.drops[i].loot.clone();
                if town_pack::receive_ground(
                    &mut crate::town_health::fighter(&t.map.objects[self.index]), loot, None,
                ).is_some()
                {
                    vec!["Pick up"]
                } else {
                    vec![]
                }
            }
            Pane(i) => {
                let state = self.scene.edges[i].state(&t.map);
                let mut v = match state {
                    0 => vec!["Open window"],
                    1 => vec!["Close window", "Vault through"],
                    _ => vec!["Vault through"],
                };
                if state < 2
                    && t.map.objects[self.index]
                        .person
                        .as_ref()
                        .is_some_and(|p| crate::capabilities::item_has(p.equipment.weapon, "break_window"))
                {
                    v.push("Break window");
                }
                v
            }
            Door(key) if key.3 >= crate::town_light::FENCE_GATE => vec![if self.doors.contains(&key) { "Close gate" } else { "Open gate" }],
            Door(key) => vec![if self.doors.contains(&key) {
                "Close door"
            } else {
                "Open door"
            }],
            Link(i) => vec![if self.scene.links[i].going_up(self.position, self.level) == Some(true) {
                "Climb up"
            } else {
                "Climb down"
            }],
            Job(_) => job.into_iter().collect(),
        };
        if labels.is_empty() {
            self.cursor = default();
            return false;
        }
        let scrolling = labels.len() > 1;
        self.cursor.select(target, labels, scroll);
        // Tap E for a direct action. Windows also support holding E while choosing a vault or strike.
        if matches!(target, Cast(_)) {
            if !buttons.tap { return scrolling; }
        } else if matches!(target, Pane(_)) {
            if keys.just_pressed(KeyCode::KeyE) {
                self.cursor.held = true;
            }
            if !self.cursor.held || !keys.just_released(KeyCode::KeyE) {
                return scrolling;
            }
        } else if !keys.just_pressed(KeyCode::KeyE) {
            return scrolling;
        }
        if let Resource(crate::town_harvest::ResourceTarget::Orchard(i)) = target
            && t.map.objects[i].kind == crate::town_harvest::APPLE_TREE
        {
            let o = &t.map.objects[i];
            if self.swing > 0. || self.draw.is_some() || !crate::town_harvest::ripe_apples(o) { return false; }
            let at = t.map.frame(o).transform_point(o.center().with_y(t.map.base(o)));
            let delta = at - self.position;
            self.heading = delta.x.atan2(delta.z);
            self.guard = 0.;
            self.feedback = None;
            self.cursor.search = Some(BushSearch {
                task: BushTask::Apples(i), at, timer: crate::timed_action::Timed::new((), SEARCH_SECONDS),
            });
            return true;
        }
        if let Soil(cell) = target {
            if self.swing > 0. || self.draw.is_some() { return false; }
            if let Some(at) = self.plant_site(&t.map, cell)
                && let Some(variety) = crate::town_harvest::PLANT_LABELS.iter()
                    .position(|label| *label == self.cursor.labels[self.cursor.choice])
            {
                let delta = at - self.position;
                self.heading = delta.x.atan2(delta.z);
                self.guard = 0.;
                self.feedback = None;
                self.cursor.search = Some(BushSearch {
                    task: BushTask::Plant { cell, variety }, at,
                    timer: crate::timed_action::Timed::new((), 2.),
                });
            }
            return true;
        }
        if let Bush(index) = target {
            if self.swing > 0. || self.draw.is_some() || !crate::town_harvest::bush_ready(&t.map.objects[index]) {
                return false;
            }
            if let Some(at) = self.bush_at(&t.map, index) {
                let delta = at - self.position;
                self.heading = delta.x.atan2(delta.z);
                self.guard = 0.;
                self.feedback = None;
                let berries = crate::town_harvest::fruit(&t.map.objects[index]) == crate::town_harvest::Fruit::Ripe;
                self.cursor.search = Some(BushSearch { task: BushTask::Search { index, berries }, at, timer: crate::timed_action::Timed::new((), SEARCH_SECONDS) });
            }
            return true;
        }
        if let Cast(at) = target {
            if at.distance(self.position) > CAST_REACH { return false; }
            let mut f = crate::town_health::fighter(&t.map.objects[self.index]);
            if f.bag[inventory::HAND] != Some(inventory::ROD) || !inventory::use_bait(&mut f) { return false; }
            let mut space = f.clone();
            let loot = inventory::Loot { fish: None, item: inventory::FISH, qty: 1, wear: 0, origin: 0, pack: None };
            if crate::town_pack::receive_ground(&mut space, loot, None).is_none() {
                self.feedback = Some(("Make room for fish".into(),1.5));
                return false;
            }
            t.map.objects[self.index].person.as_mut().unwrap().equipment.sync(&f);
            *dirty = true;
            self.heading = (at.x-self.position.x).atan2(at.z-self.position.z);
            self.cursor.line = Some(Angling::new(self.position, at));
            return true;
        }
        let action = self.cursor.labels[self.cursor.choice];
        let choice = self.cursor.choice;
        self.cursor = default();
        *dirty = true;
        if let Resource(r) = target {
            if let crate::town_harvest::ResourceTarget::Corpse(id)=r && action=="Loot body" {
                t.loot_focus=Some(id);
                t.command = Some("Items".into());
                return scrolling;
            }
            let before = t.map.objects[self.index].person.as_ref().unwrap().equipment.clone();
            let msg = crate::town_harvest::take(&mut t.map, r, self.index, action);
            if !matches!(r, crate::town_harvest::ResourceTarget::Orchard(_))
                && t.map.objects[self.index].person.as_ref().unwrap().equipment != before
            {
                self.start_pickup();
            }
            self.feedback = Some((msg, 1.35));
            return scrolling;
        }
        if let Animal(i) | Cart(i) = target
            && let Some(msg) =
                fauna::wagon::trigger(&mut t.map, i, matches!(target, Cart(_)), action)
        {
            self.feedback = Some((msg.into(), 1.4));
            return scrolling;
        }
        let msg = match target {
            Resource(_) | Cast(_) | Bush(_) | Soil(_) => unreachable!(),
            Production(i) => {
                if action == "Open production" {
                    t.production_focus = Some(i);
                    t.command = Some("Items".into());
                } else {
                    crate::town_colony::manual(t, self.index, self.position, t.map.objects[i].pos(), true);
                }
                return scrolling;
            }
            Storage(i) => {
                crate::town_storage::open_crate(t, i);
                return scrolling;
            }
            Catch(catch) => {
                let count = t.map.caught.len();
                let result = catch.collect(&mut t.map, self.index);
                if t.map.caught.len() > count { self.start_pickup(); }
                result
            }
            Bed(i) => {
                if !crate::town_colony::sleep(&mut t.map, self.index, i, self.position)
                    && let Some(reason) = crate::town_colony::beds::sleep_denial(&t.map, self.index, i)
                {
                    self.feedback = Some((reason.into(), 1.4));
                }
                return scrolling;
            }
            Door(_) | Link(_) => {
                self.interact(t, true, target);
                return scrolling;
            }
            Pane(i) => {
                self.use_window(t, self.scene.edges[i], choice, dirty);
                return scrolling;
            }
            Nest(n) => {
                let mut f=crate::town_health::fighter(&t.map.objects[self.index]);
                if !n.current(&t.map) || n.base(&t.map).distance_squared(self.position)>2.25*2.25 {
                    "No longer available"
                } else if f.store(n.item,1,None,0).is_none() {
                    "Pack full"
                } else if n.take(&mut t.map).is_some() {
                    t.map.objects[self.index].person.as_mut().unwrap().equipment.sync(&f);
                    *dirty=true;
                    self.start_pickup();
                    if n.item==inventory::EGG {"Collected egg"}else{"Took bird nest"}
                } else {"No longer available"}
            }
            River(cell) => {
                let mut fighter=crate::town_health::fighter(&t.map.objects[self.index]);
                if crate::town_fish::river::find(&t.map,cell).and_then(|r|r.store(&mut t.map,&mut fighter,None)).is_some(){
                    t.map.objects[self.index].person.as_mut().unwrap().equipment.sync(&fighter);
                    self.start_pickup();
                    "Picked up"
                }else{"Pack full"}
            }
            Drop(id) => {
                if town_pack::take_drop(&mut t.map, self.index, id) {
                    self.start_pickup();
                    "Picked up"
                } else {
                    "Pack full"
                }
            }
            Animal(_) | Cart(_) if action == "Dismount" => {
                fauna::dismount(&mut t.map, &mut self.position);
                "Dismounted"
            }
            Animal(i) => match action {
                "Equip saddle" | "Remove saddle" => {
                    fauna::change_saddle(&mut t.map, self.index, i, action == "Equip saddle")
                }
                "Mount horse" | "Ride cart" => {
                    fauna::mount(&mut t.map, self.index, i, action == "Ride cart")
                }
                "Hitch cart" | "Release rear cart" => {
                    fauna::hitch(&mut t.map, i, action == "Release rear cart")
                }
                _ => fauna::give_food(&mut t.map, Some(i), self.index),
            },
            Cart(i) => {
                if action == "Open cargo" {
                    crate::town_storage::open_cart(t, self.index, i);
                    return scrolling;
                } else {
                    let h = fauna::cart_horse(&t.map.colony.fauna.carts[i]).unwrap();
                    fauna::mount(&mut t.map, self.index, h, true)
                }
            }
            Trough(i) => {
                let pos = t.map.colony.fauna.troughs[i];
                let grain =
                    t.map.colony.fauna.grain < 8 && crate::town_storage::take_grain(&mut t.map);
                fauna::tend(&mut t.map, cell(pos), grain);
                "Trough filled"
            }
            Job(at) => {
                crate::town_colony::manual(t, self.index, self.position, at, true);
                return scrolling;
            }
        };
        self.velocity = Vec3::ZERO;
        self.feedback = Some((msg.into(), 1.2));
        scrolling
    }
}

