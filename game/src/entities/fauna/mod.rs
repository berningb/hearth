//! Grazing, draft teams and yard stock. Unhitch keeps cart indexes stable. Build deletion also shifts cargo.
#[path = "arrivals.rs"]
pub(crate) mod arrivals;
#[path = "creatures.rs"]
pub(crate) mod creatures;
#[path = "death.rs"]
pub(crate) mod death;
#[path = "life.rs"]
pub(crate) mod life;
#[path = "pasture.rs"]
pub(crate) mod pasture;
#[path = "pens.rs"]
pub(crate) mod pens;
#[path = "traits.rs"]
pub(crate) mod traits;
#[path = "wagon.rs"]
pub(crate) mod wagon;
pub(crate) use creatures::sleeping;
pub(crate) const BIRD: &str = "Bird";
pub(crate) const SQUIRREL: &str = "Squirrel";

/// All mobile animal profiles enter the same gameplay path, independent of their rig.
pub(crate) fn creature_kind(kind: &str) -> bool {
    matches!(
        kind,
        "Hare" | CAT | BIRD | SQUIRREL | "Workshop/Game/assets/dog"
    ) || resident(kind)
}

pub(crate) fn creature(o: &crate::town::Object) -> bool {
    o.level == 0
        && o.group == 0
        && o.mine_floor.is_none()
        && !o.decor
        && !o.dead()
        && creature_kind(&o.kind)
}
#[path = "alarm.rs"]
pub(crate) mod alarm;
#[path = "predators.rs"]
mod predators;
#[cfg(test)]
pub(crate) use crate::town_species::GOBLIN;
pub(crate) use alarm::threats as people;
pub(crate) const EEL: &str = "Workshop/Game/assets/eel";
#[path = "../wildlife/mod.rs"]
pub(crate) mod wildlife;
pub(crate) fn resident(kind: &str) -> bool {
    kind.starts_with("Workshop/") && wildlife::BODIES.snapshot().contains_key(kind)
}
pub(crate) fn awaken(m: &mut Map) -> bool {
    let mut changed = false;
    for i in 0..m.objects.len() {
        let o = &m.objects[i];
        if !o.decor
            && o.level == 0
            && o.group == 0
            && matches!(
                o.kind.as_str(),
                "Workshop/Parts/bird/bird" | "Workshop/Game/assets/bird"
            )
        {
            m.objects[i].kind = BIRD.into();
            changed = true;
            continue;
        }

        if o.decor || o.kind == "Villager" {
            continue;
        }
        let Some(profile) = crate::town_species::for_placement(&o.kind) else {
            continue;
        };
        if m.objects
                .iter()
                .any(|b| b.kind == "Villager" && b.pos() == o.pos() && b.level == o.level)
        {
            continue;
        }
        let o = &mut m.objects[i];
        if profile.species == crate::town_species::Species::Human {
            o.resident_card = Some(o.kind.clone());
        }
        o.kind = "Villager".into();
        o.species = Some(profile.species);
        changed = true;
    }
    changed
}
pub(crate) const CAT: &str = "Workshop/Game/assets/cat";
pub(crate) fn has_cat() -> bool {
    crate::workshop::LIBRARY
        .snapshot()
        .iter()
        .any(|(key, _)| key == CAT)
}
use crate::{town::Map, town_storage};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Horse,
    Deer,
    Chicken,
    Turkey,
    Wolf,
    Bear,
}
use Kind::*;
impl Kind {
    pub(crate) fn predator(self) -> bool { matches!(self, Wolf | Bear) }
    fn yield_for(self, allowed: [bool; 3]) -> u32 {
        match self {
            Deer if allowed[0] => 7,
            Chicken if allowed[1] => 2,
            Turkey if allowed[2] => 4,
            _ => 0,
        }
    }
    pub(crate) fn domestic(self) -> bool {
        matches!(self, Horse | Chicken)
    }
}
pub(crate) mod vector {
    use super::*;
    pub fn serialize<S: serde::Serializer>(p: &Vec3, s: S) -> Result<S::Ok, S::Error> {
        p.to_array().serialize(s)
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec3, D::Error> {
        Ok(Vec3::from_array(Deserialize::deserialize(d)?))
    }
}
mod points {
    use super::*;
    pub fn serialize<S: serde::Serializer>(p: &[Vec3], s: S) -> Result<S::Ok, S::Error> {
        p.iter()
            .map(Vec3::to_array)
            .collect::<Vec<_>>()
            .serialize(s)
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Vec3>, D::Error> {
        Ok(Vec::<[f32; 3]>::deserialize(d)?
            .into_iter()
            .map(Vec3::from_array)
            .collect())
    }
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Animal {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) personality: Option<traits::Personality>,
    pub kind: Kind,
    #[serde(default)]
    pub(crate) life: life::Life,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) zone: Option<u32>,
    #[serde(skip)]
    zone_state: pasture::State,
    #[serde(skip)]
    escort_wait: f32,
    #[serde(default)]
    alarm: f32,
    #[serde(default)]
    pub(crate) counter: f32,
    #[serde(skip)]
    arena_pack: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) order: Option<crate::settlement::animals::Mark>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) tamed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) saddle_wear: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) saddle_pack: Option<crate::carry::Pack>,
    #[serde(default)]
    pub wounds: f32,
    #[serde(default)]
    pub(crate) trauma: crate::town_health::Trauma,
    #[serde(skip)]
    pub flash: f32,
    pub variant: usize,
    #[serde(with = "vector")]
    pub position: Vec3,
    #[serde(with = "vector")]
    home: Vec3,
    pub heading: f32,
    pub distance: f32,
    #[serde(skip)]
    pub pace: f32,
    #[serde(default)]
    pub rise: f32,
    #[serde(skip)]
    pub clearance: f32,
    #[serde(skip)]
    pub recovery: f32,
    #[serde(skip)]
    pub swimming: bool,
    pub grazing: bool,
    pub resting: bool,
    pub hitched: bool,
    #[serde(default)]
    pub(crate) tether: Option<[f32; 3]>,
    food: f32,
    water: f32,
    energy: f32,
    #[serde(skip)]
    reserved: bool,
    wait: f32,
    #[serde(skip)]
    trail: VecDeque<Vec3>,
    #[serde(skip)]
    retry: f32,
    #[serde(skip)]
    returning: bool,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Cart {
    #[serde(with = "vector")]
    pub position: Vec3,
    pub heading: f32,
    pub distance: f32,
    pub boxes: usize,
    #[serde(skip)]
    heave: f32,
    #[serde(default)]
    pub(crate) covered: bool,
    #[serde(default)]
    pub(crate) iron: bool,
    #[serde(default)]
    pub(crate) mate: Option<usize>,
    #[serde(default)]
    flipped: bool,
    horse: Option<usize>,
    pub(crate) order: usize,
}
#[derive(Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Fauna {
    seeded: bool,
    #[serde(default)]
    pub(crate) wilderness: bool,
    #[serde(default)]
    pub(crate) birds_seeded: bool,
    #[serde(default)]
    pub(crate) bird_return_day: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) aquatic: Vec<([i32; 3], creatures::Life)>,
    #[serde(skip)]
    pub(crate) creature_revision: u64,
    #[serde(skip)]
    pub(crate) residents: Vec<(Vec3, f32, Vec2, f32)>,
    pub animals: Vec<Animal>,
    #[serde(skip)]
    pub(crate) removal_revision: u64,
    #[serde(skip)]
    pub(crate) removals: Vec<(usize, Option<death::Death>)>,
    #[serde(default, skip_serializing_if = "crate::settlement::animals::unstarted")]
    pub(crate) next_order: u64,
    pub carts: Vec<Cart>,
    #[serde(with = "points")]
    pub troughs: Vec<Vec3>,
    pub(crate) grain: u8,
    pub(crate) water: u8,
    #[serde(skip)]
    rider: Option<Ride>,
    elapsed: f32,
}
#[derive(Clone, Copy, PartialEq)]
struct Ride {
    person: usize,
    horse: usize,
    bench: bool,
}
fn cell(p: Vec3) -> IVec2 {
    p.xz().floor().as_ivec2()
}
fn forward(h: f32) -> Vec3 {
    vec3(h.sin(), 0., h.cos())
}
fn dry_rest(m: &Map, at: IVec2) -> bool {
    m.tile(at.x, at.y).kind != "Water"
        || m.objects.iter().any(|o| o.level == 0 && !o.decor && o.kind == "Bridge" && o.contains(at))
}
fn ground(m: &Map, p: Vec3) -> Option<Vec3> {
    footing(m, p, None).map(|f| f.0)
}

// Watch navigation rebuilds invalidate these static candidates. Mobile animals
// never block footing. Their actual positions are checked by wildlife::advance.
#[derive(PartialEq)]
pub(crate) struct FootingIndex {
    pub(crate) len:usize,
    bins:std::collections::HashMap<IVec2,Vec<usize>>,
}
impl FootingIndex {
    pub(crate) fn new(m:&Map)->Self{
        let mut index=Self{len:m.objects.len(),bins:default()};
        for (i,o) in m.objects.iter().enumerate(){
            if o.level!=0 || o.decor || matches!(o.kind.as_str(),"Villager"|"Hare"|CAT|BIRD|SQUIRREL|EEL) || resident(&o.kind){continue;}
            if crate::town_harvest::tree(o){
                let center=cell(o.center());
                let radius=(0.14*crate::town_land::natural_scale(o)+0.24).ceil() as i32;
                for x in -radius..=radius{for z in -radius..=radius{
                    index.bins.entry(center+ivec2(x,z)).or_default().push(i);
                }}
            }else{
                for at in o.tiles(){index.bins.entry(at).or_default().push(i);}
            }
        }
        index
    }
}
#[test]
fn indexed_watch_footing_matches_full_probes(){
    let mut map=Map::blank(24);
    for (name,x,z) in [("Pine",-1,0),("Bed",2,2),("Outhouse",4,1),("Villager",0,1),("Bridge",1,-3)] {
        map.objects.push(crate::town::Object::at(name,x,z,0));
    }
    let mut indexed=map.clone();
    indexed.footing_index=Some(std::sync::Arc::new(FootingIndex::new(&map)));
    for x in -6..12 {for z in -8..10 {
        let p=vec3(x as f32*0.5,0.,z as f32*0.5);
        for props in [true,false]{
            assert_eq!(footing_on(&map,p,Some(0.2),props,false),footing_on(&indexed,p,Some(0.2),props,false));
        }
    }}
}
pub(crate) fn footing(m: &Map, p: Vec3, draft: Option<f32>) -> Option<(Vec3, bool)> {
    footing_on(m, p, draft, true, false)
}
fn footing_on(
    m: &Map,
    mut p: Vec3,
    draft: Option<f32>,
    props: bool,
    gate: bool,
) -> Option<(Vec3, bool)> {
    let c = cell(p);
    if !m.inside(c) {
        return None;
    }
    let mut bridge = false;
    let nearby=m.footing_index.as_ref().filter(|index|index.len==m.objects.len())
        .map(|index|index.bins.get(&c).map_or(&[][..],Vec::as_slice));
    for i in 0..nearby.map_or(m.objects.len(),|v|v.len()){
        let o=&m.objects[nearby.map_or(i,|v|v[i])];
        if o.level != 0 || o.decor {
            continue;
        }
        // Avoid querying the capability catalog for distant arena woodland.
        if matches!(o.kind.as_str(), "Fir" | "Pine" | "Maple" | "Tree")
            && (o.pos() - c).abs().max_element() > 2 { continue; }
        if crate::town_harvest::tree(o) {
            let radius = 0.14 * crate::town_land::natural_scale(o) + 0.24;
            if p.xz().distance_squared(o.center().xz()) < radius * radius {
                return None;
            }
        } else if props && o.contains(c) {
            match o.kind.as_str() {
                k if crate::town_harvest::bush(k) => (),
                "Villager" | "Hare" | CAT | BIRD | SQUIRREL | "Flowers" | "Grain" | "Cotton"
                | "Rug" | "Lily" | "Sedge" => (),
                k if resident(k) || k == EEL => (),
                "Gate" | "Fence Gate" if gate && c == cell(o.center()) => (),
                "Bridge" => bridge = true,
                _ => return None,
            }
        }
    }
    let tile = m.tile(c.x, c.y);
    p.y = tile.height as f32 * 0.25;
    if bridge {
        p.y += 0.12;
    } else if tile.kind == "Water" {
        let draft = draft?;
        let depth = m.water_depth(c) as f32 * 0.25;
        p.y -= depth.min(draft);
        return Some((p, depth >= draft));
    }
    Some((p, false))
}

fn horse_template_key(variant: usize) -> &'static str {
    if variant == ASHFALL {
        "Workshop/Game/assets/ashfall"
    } else {
        "Workshop/Game/assets/courser"
    }
}

impl Animal {
    pub(crate) fn need_levels(&self) -> [f32; 3] {
        [self.food, self.water, self.energy]
    }

    fn horse_action(&self, field: &str) -> bool {
        self.kind == Horse
            && (!matches!(field, "carry_rider" | "pull_cart") || life::grown(self))
            && crate::capabilities::has(horse_template_key(self.variant), field)
    }
    fn draft(&self) -> f32 {
        match self.kind {
            Horse => crate::templates::number(horse_template_key(self.variant), "draft", 0.91),
            Wolf => 0.46,
            Bear => 0.76,
            Deer => 0.69,
            Chicken => 0.16,
            Turkey => 0.22,
        }
    }
    fn jump_height(&self) -> f32 {
        match self.kind {
            Deer => 1.35,
            Horse => {
                crate::templates::number(horse_template_key(self.variant), "jump_height", 1.15)
            }
            _ => 0.83,
        }
    }
    fn settle(&mut self, m: &Map, dt: f32) {
        self.recovery = (self.recovery - dt).max(0.);
        let at = cell(self.position);
        let tile = m.tile(at.x, at.y);
        if self.rise == 0. && tile.kind != "Water" && self.position.y == tile.height as f32 * 0.25 {
            self.swimming = false;
            return;
        }
        let Some((floor, wet)) = self.footing_at(m, self.position) else {
            return;
        };
        self.position.y += self.rise * dt - 9. * dt * dt;
        self.rise -= 18. * dt;
        if self.position.y <= floor.y {
            self.position.y = floor.y;
            self.rise = 0.;
        }
        if self.kind == Horse {
            if self.rise == 0. && self.clearance > 0. && !wet {
                self.recovery = 0.21;
            }
            self.clearance = self.position.y - floor.y;
        }
        self.swimming = wet && self.rise == 0.;
        if self.swimming || self.rise != 0. {
            self.grazing = false;
            self.resting = false;
        }
    }
    fn advance(&mut self, m: &Map, stride: f32) -> Option<f32> {
        let step = stride * self.trauma.mobility() * if self.swimming { 0.56 } else { 1. };
        let next = self.position + forward(self.heading) * step;
        if self.zone_state == pasture::State::Inside
            && !self.hitched
            && self.assigned(m).is_some_and(|z| {
                z.cells.contains(&cell(self.position).to_array())
                    && !z.cells.contains(&cell(next).to_array())
            })
        {
            return None;
        }
        let (floor, _) = self.footing_at(m, next)?;
        let bodies = wildlife::BODIES.snapshot();
        if m.objects.iter().any(|o| {
            o.kind.starts_with("Workshop/") && bodies.get(&o.kind).is_some_and(|b| {
                let p = o.hop.as_ref().map_or(o.center(), |h| h.position);
                let yaw = o
                    .hop
                    .as_ref()
                    .map_or(o.yaw as f32 * std::f32::consts::FRAC_PI_2, |h| h.heading);
                let gap = |q: Vec3| {
                    ((Quat::from_rotation_y(-yaw) * (q - p)).xz().abs()
                        - Vec2::from_array(b.half) * creatures::scale(o))
                    .max_element()
                };
                gap(next) < 0.4 && gap(next) < gap(self.position)
            })
        }) {
            return None;
        }
        let lift = floor.y - self.position.y;
        if lift > 0.26 || (self.swimming && lift > 0.1) {
            if self.rise == 0. {
                // Draft adds travel to the launch, not height to the bank.
                if floor.y - bank_level(m, self.position) > self.jump_height() {
                    return None;
                }
                self.rise = (36. * (lift + 0.11)).sqrt();
                self.swimming = false;
            }
            // Stay on the approach side until the feet clear the lip.
            return Some(0.);
        }
        self.position = next.with_y(next.y.max(floor.y));
        Some(step)
    }
}

#[derive(Clone, Default, Debug, PartialEq)]
pub(crate) struct Hop {
    pub position: Vec3,
    pub heading: f32,
    pub swimming: bool,
    pub phase: f32,
    wait: f32,
    dest: IVec2,
    duration: f32,
    turn: usize,
    rise: f32,
    pub air: bool,
    pub strike: f32,
    pub hit: f32,
    pub cool: f32,
    pub bit: bool,
}

pub(crate) fn advance_creatures(m: &mut Map, taken: &HashSet<IVec2>, dt: f32) {
    if dt <= 0. {
        return;
    }
    let pawns = people(m);
    let day = m.colony.minutes / 1440.;
    for i in 0..m.objects.len() {
        let o = &m.objects[i];
        if !creature(o) && !(o.dead() && matches!(o.kind.as_str(), "Hare" | CAT | SQUIRREL)) {
            continue;
        }
        if o.dead() {
            if let Some(h) = &o.hop
                && let Some((floor, _)) = footing(m, h.position, Some(0.16))
            {
                let h = m.objects[i].hop.as_mut().unwrap();
                h.position.y = (h.position.y - 4. * dt).max(floor.y);
            }
            continue;
        }
        let cat = o.kind == CAT;
        let hare = o.kind == "Hare";
        let squirrel = o.kind == SQUIRREL;
        let start = o.center().with_y(m.base(o));
        let at = o.pos();
        let personality = traits::of(o);
        let reserved = taken.contains(&at)
            && (o.animal_order.is_none()
                || pawns.iter().any(|p| p.distance_squared(start) <= 2.4 * 2.4));
        let radius = if personality.shy() {
            5.5
        } else if hare && !personality.curious() {
            4.5
        } else {
            0.
        };
        let threat = (!reserved && radius > 0. && o.dog_order.is_none())
            .then(|| personality.nearest(start, &pawns))
            .flatten()
            .filter(|p| p.distance_squared(start) < radius * radius);
        let pause = creatures::update(m, i, threat.is_some(), dt);
        if (!cat && !hare && !squirrel) || m.objects[i].dead() {
            continue;
        }
        let seed = (at.x * 17 + at.y * 31).rem_euclid(37);
        let mut h = m.objects[i].hop.take().unwrap_or_else(|| {
            Box::new(Hop {
                position: start,
                heading: m.objects[i].yaw as f32 * std::f32::consts::FRAC_PI_2,
                swimming: false,
                phase: 0.,
                wait: 0.7 + seed as f32 * 0.09,
                dest: at,
                duration: 0.,
                turn: seed as usize,
                rise: 0.,
                air: false,
                strike: 0.,
                hit: 0.,
                cool: 0.,
                bit: false,
            })
        });
        if h.duration == 0. && threat.is_some() && h.wait > 0.6 {
            h.wait = 0.16;
        }
        if h.duration == 0. && !h.swimming && crate::town_health::urgency(&m.objects[i]) {
            h.wait = h.wait.max(0.25);
        }
        if h.duration == 0.
            && h.wait > dt
            && m.tile(at.x, at.y).kind != "Water"
            && h.position == start.with_y(m.tile(at.x, at.y).height as f32 * 0.25)
        {
            h.wait -= dt;
            m.objects[i].hop = Some(h);
            continue;
        }
        let Some((from, wet)) = footing(m, start, Some(0.16)) else {
            continue;
        };
        if h.duration == 0. {
            h.position = from;
            h.swimming = wet;
            h.wait -= dt;
            if h.wait <= 0. && !reserved && (!pause || wet) && m.objects[i].work_order.is_none() {
                let mut dirs = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X];
                let first = if let Some(pawn) = threat {
                    let away = (start - pawn).xz();
                    dirs.sort_by(|a, b| b.as_vec2().dot(away).total_cmp(&a.as_vec2().dot(away)));
                    0
                } else if wet {
                    m.objects[i].yaw as usize
                } else if let Some(toward) = (squirrel && m.objects[i].squirrel_seed.is_none())
                    .then(||crate::ecology::near_seed(m,start,7.)).flatten()
                    .map(|k|(Vec3::from_array(m.drops[k].at)-start).xz())
                    .or_else(||personality.steer(m, &m.objects[i].kind, start, &pawns))
                {
                    dirs.sort_by(|a, b| {
                        b.as_vec2().dot(toward).total_cmp(&a.as_vec2().dot(toward))
                    });
                    0
                } else {
                    h.turn ^ (h.turn >> 16)
                };
                h.turn = h.turn.wrapping_mul(1664525).wrapping_add(1013904223);
                h.wait = 0.5;
                for k in 0..4 {
                    let dir = dirs[first.wrapping_add(k) % 4];
                    let dest = at + dir;
                    let delta = vec3(dir.x as f32, 0., dir.y as f32);
                    if threat.is_some_and(|pawn| {
                        (start + delta).xz().distance_squared(pawn.xz())
                            <= start.xz().distance_squared(pawn.xz())
                    }) || ((!cat || personality.curious())
                        && pawns
                            .iter()
                            .any(|p| p.distance_squared(start + delta) < 0.64))
                    {
                        continue;
                    }
                    let Some((to, water)) = footing(m, start + delta, Some(0.16)) else {
                        continue;
                    };
                    if ((cat || squirrel) && (water || taken.contains(&dest) || (to.y - from.y).abs() > 0.25))
                        || to.y - bank_level(m, from) > 0.76
                        || m.objects.iter().any(|b| {
                            (matches!(b.kind.as_str(), "Hare" | CAT | SQUIRREL) || resident(&b.kind))
                                && (b.pos() == dest
                                    || b.hop.as_ref().is_some_and(|v| v.dest == dest))
                        })
                    {
                        continue;
                    }
                    h.dest = dest;
                    h.heading = delta.x.atan2(delta.z);
                    h.swimming = wet && water;
                    // Ballistic time to the landing surface under the same gravity as stock.
                    let peak = 0.25 + (to.y - from.y).max(0.);
                    h.duration = if cat {
                        0.85
                    } else if squirrel {
                        0.58
                    } else if h.swimming {
                        1.15
                    } else {
                        (peak.sqrt() + (peak + from.y - to.y).sqrt()) / 3.
                    };
                    break;
                }
            }
        }
        if h.duration > 0. {
            let dir = h.dest - at;
            let target = start + vec3(dir.x as f32, 0., dir.y as f32);
            let Some((to, water)) = footing(m, target, Some(0.16)) else {
                continue;
            };
            if (cat || squirrel)
                && (water || taken.contains(&h.dest) || (to.y - from.y).abs() > 0.25)
            {
                h.duration = 0.;
                h.position = from;
                h.phase = 0.;
                m.objects[i].hop = Some(h);
                continue;
            }
            h.phase = (h.phase + dt * crate::town_health::animal_speed(&m.objects[i]) / h.duration)
                .min(1.);
            h.position = from.lerp(to, h.phase);
            if !cat && !h.swimming {
                h.position.y += 9. * h.duration.powi(2) * h.phase * (1. - h.phase);
            }
            if h.phase >= 1. {
                let o = &mut m.objects[i];
                o.x = h.dest.x;
                o.z = h.dest.y;
                o.yaw = ((h.heading / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4);
                // The saved interaction counter caps scavenging at one feather per cat.
                if cat && o.tended < 5 {
                    o.tended += 1;
                    if o.tended == 5 {
                        crate::town_harvest::found_feather(m, to);
                    }
                }
                if squirrel {
                    forage_seed(m,i,to);
                }
                m.colony.fauna.creature_revision += 1;
                h.duration = 0.;
                h.phase = 0.;
                h.swimming = water;
                h.wait = if water {
                    0.
                } else if threat.is_some() {
                    0.55
                } else {
                    1.8 + seed as f32 * 0.11
                };
            }
        }
        m.objects[i].hop = Some(h);
    }
    wildlife::advance(m, taken, dt, &pawns);
    creatures::breed(m, day, day + dt / crate::town_colony::DAY_SECONDS);
}

fn forage_seed(m: &mut Map, animal: usize, at: Vec3) {
    if let Some((seed,hops)) = m.objects[animal].squirrel_seed {
        if hops>0 {
            m.objects[animal].squirrel_seed=Some((seed,hops-1));
        } else if crate::ecology::bury(m,at,seed) {
            m.objects[animal].squirrel_seed=None;
        }
        return;
    }
    let Some(k)=crate::ecology::near_seed(m,at,1.2) else {return};
    let seed=m.drops[k].loot.item;
    m.drops[k].loot.qty-=1;
    if m.drops[k].loot.qty==0 {m.drops.remove(k);}
    m.objects[animal].squirrel_seed=Some((seed,3+(animal%4) as u8));
}

pub(crate) fn spawn(m: &Map, f: &Fauna, at: IVec2) -> Option<Vec3> {
    spawn_in(m, f, at, None)
}
fn spawn_in(m: &Map, f: &Fauna, at: IVec2, zone: Option<&crate::settlement::Zone>) -> Option<Vec3> {
    (0i32..=8)
        .flat_map(|r| {
            (-r..=r).flat_map(move |x| {
                (-r..=r)
                    .filter(move |z| x.abs().max(z.abs()) == r)
                    .map(move |z| at + ivec2(x, z))
            })
        })
        .find_map(|c| {
            if zone.is_some_and(|z| !z.cells.contains(&c.to_array())) {
                return None;
            }
            let p = ground(m, vec3(c.x as f32 + 0.5, 0., c.y as f32 + 0.5))?;
            if m.objects.iter().any(|o| {
                wildlife::BODIES.snapshot().get(&o.kind).is_some_and(|b| {
                    let point = o.hop.as_ref().map_or(o.center(), |h| h.position);
                    point.xz().distance(p.xz())
                        < b.half[0].max(b.half[1]) * creatures::scale(o) + 1.25
                })
            }) {
                return None;
            }
            let clear = f
                .animals
                .iter()
                .map(|a| a.position)
                .chain(f.carts.iter().map(|a| a.position))
                .chain(f.troughs.iter().copied())
                .all(|v| v.xz().distance(p.xz()) > 1.55);
            clear.then_some(p)
        })
}
// Leave room for the horse, two carts in tandem and the road out.
fn team_yard(m: &Map, at: IVec2) -> Option<Vec3> {
    let mut candidates: Vec<_> = (-5..=5)
        .flat_map(|x| (-5..=5).map(move |z| ivec2(x, z)))
        .collect();
    candidates.sort_by_key(|offset| offset.length_squared());
    candidates.into_iter().find_map(|offset| {
        let c = at + offset;
        let p = ground(m, vec3(c.x as f32 + 0.5, 0., c.y as f32 + 0.5))?;
        (-2..=5)
            .all(|z| {
                (-1..=1).all(|x| {
                    ground(m, p + vec3(x as f32, 0., z as f32))
                        .is_some_and(|v| (p.y - v.y).abs() <= 0.25)
                })
            })
            .then_some(p)
    })
}
pub(crate) fn new_animal(kind: Kind, variant: usize, p: Vec3, heading: f32, wait: f32) -> Animal {
    Animal {
        personality: None,
        wounds: 0.,
        trauma: default(),
        life: default(),
        zone: None,
        zone_state: default(),
        escort_wait: 0.,
        alarm: 0.,
        counter: 0.,
        arena_pack: None,
        flash: 0.,
        kind,
        variant,
        order: None,
        tamed: false,
        saddle_wear: None,
        saddle_pack: None,
        position: p,
        home: p,
        heading,
        distance: 0.,
        pace: 0.,
        grazing: false,
        resting: false,
        hitched: false,
        tether: None,
        food: 75.,
        water: 70.,
        energy: 100.,
        reserved: false,
        wait,
        trail: default(),
        rise: 0.,
        clearance: 0.,
        recovery: 0.,
        swimming: false,
        retry: 0.,
        returning: false,
    }
}

pub(crate) const ASHFALL: usize = 3;

// Transfer placed mounts into the saved herd once. The colony removes the
// old object through its normal selection, rider and bed reindexing path.
pub(crate) fn adopt_horses(m: &mut Map, removed: &mut Vec<usize>) {
    for (i, o) in m.objects.iter().enumerate() {
        let variant = match o.kind.as_str() {
            "Workshop/Game/assets/courser" | "Workshop/Imports/courser-f0c8215/courser" => 0,
            "Workshop/Game/assets/ashfall" => ASHFALL,
            _ => continue,
        };
        if o.decor
            || o.level != 0
            || o.group != 0
            || o.elevation != 0.
            || o.dead()
            || removed.contains(&i)
        {
            continue;
        }
        let (mut p, heading) = o.hop.as_ref().map_or(
            (o.center(), o.yaw as f32 * std::f32::consts::FRAC_PI_2),
            |h| (h.position, h.heading),
        );
        let draft = crate::templates::number(horse_template_key(variant), "draft", 0.91);
        if let Some((floor, _)) = footing_on(m, p, Some(draft), false, false) {
            if !m.colony.fauna.seeded {
                if !m.objects.iter().any(|o| o.kind == "Villager") {
                    return;
                }
                m.colony.fauna = initialize_herd(m);
            }
            p.y = floor.y;
            let mut animal = new_animal(Horse, variant, p, heading, 1.);
            if let Some(previous) = o.animal_life.as_deref() {
                animal.personality = previous.personality;
                life::adopt(&mut animal, previous);
            }
            m.colony.fauna.animals.push(animal);
            removed.push(i);
        }
    }
}

pub(crate) fn wilderness() -> Fauna {
    // Skip the automatic farmyard, its feed, water and wagons.
    Fauna { seeded: true, wilderness: true, ..default() }
}

fn initialize_herd(m: &Map) -> Fauna {
    let mut herd = populate(m);
    herd.birds_seeded = m.colony.fauna.birds_seeded;
    herd.bird_return_day = m.colony.fauna.bird_return_day;
    herd.next_order = m.colony.fauna.next_order;
    herd.aquatic.clone_from(&m.colony.fauna.aquatic);
    herd
}

pub(crate) fn populate(m: &Map) -> Fauna {
    let yard = m
        .objects
        .iter()
        .find(|o| o.kind == "Villager")
        .map_or(IVec2::ZERO, |o| o.pos());
    populate_at(m, yard)
}

pub(crate) fn populate_at(m: &Map, yard: IVec2) -> Fauna {
    let mut f = Fauna {
        seeded: true,
        grain: 4,
        water: 6,
        ..default()
    };
    let radius = (m.size / 3).max(4);
    for (i, (kind, x, z)) in [
        (Horse, 0, 2),
        (Horse, -3, 0),
        (Chicken, 3, 3),
        (Chicken, -3, 3),
        (Turkey, 6, 0),
        (Deer, 9, 4),
        (Deer, -8, -5),
        (Turkey, -9, 4),
        (Deer, radius, -radius),
        (Turkey, -radius, radius),
        (Chicken, 1, -6),
        (Deer, 0, radius),
    ]
    .into_iter()
    .enumerate()
    {
        let c =
            (yard + ivec2(x, z)).clamp(IVec2::splat(-m.size / 2 + 1), IVec2::splat(m.size / 2 - 2));
        let lane = if i == 0 { team_yard(m, c) } else { None };
        let Some(p) = lane.or_else(|| spawn(m, &f, c)) else {
            continue;
        };
        let cohort = f.animals.iter().filter(|a| a.kind == kind).count();
        let mut animal = new_animal(kind, cohort % 3, p, std::f32::consts::PI, 7. + i as f32);
        life::founder(&mut animal, &f.animals);
        f.animals.push(animal);
        if i == 0 {
            for offset in [ivec2(0, 2), ivec2(2, 4)] {
                if let Some(position) = spawn(m, &f, cell(p) + offset) {
                    f.carts.push(Cart {
                        position,
                        heading: std::f32::consts::PI,
                        distance: 0.,
                        boxes: 0,
                        heave: 0.,
                        horse: None,
                        covered: false,
                        iron: false,
                        mate: None,
                        flipped: false,
                        order: 0,
                    });
                }
            }
            if let Some(pos) = spawn(m, &f, cell(p) + ivec2(2, 0)) {
                f.troughs.push(pos)
            }
        }
    }
    predators::seed(m, &mut f);
    f
}
pub fn carts(m: &Map) -> Vec<(usize, Vec3)> {
    m.colony
        .fauna
        .carts
        .iter()
        .enumerate()
        .map(|(i, c)| (i, c.position))
        .collect()
}
pub fn targets(m: &Map, allowed: [bool; 3]) -> Vec<IVec2> {
    m.colony
        .fauna
        .animals
        .iter()
        .filter(|a| !a.tamed && a.order.is_none() && a.kind.yield_for(allowed) > 0)
        .map(|a| cell(a.position))
        .collect()
}
pub fn reserve_all(m: &mut Map, taken: &HashSet<IVec2>) {
    for a in &mut m.colony.fauna.animals {
        a.reserved = a.kind != Horse && taken.contains(&cell(a.position))
    }
}
pub fn hunt(m: &mut Map, at: IVec2, allowed: [bool; 3]) -> u32 {
    let f = &mut m.colony.fauna;
    let Some(i) = f.animals.iter().position(|a| {
        !a.tamed && a.order.is_none() && cell(a.position) == at && a.kind.yield_for(allowed) > 0
    }) else {
        return 0;
    };
    let animal = death::remove(m, i, death::Cause::Hunted);
    crate::town_harvest::hunting_extras(m, animal.position, Some(animal.kind));
    life::meat(&animal)
}
pub(crate) fn remove_cart(m: &mut Map, i: usize) {
    let f = &mut m.colony.fauna;
    let cart = f.carts.remove(i);
    if let Some(h) = cart.horse {
        for other in &mut f.carts {
            if other.horse == Some(h) && other.order > cart.order {
                other.order -= 1;
            }
        }
        if cart.order == 0 && f.rider.is_some_and(|r| r.bench && r.horse == h) {
            f.rider = None;
        }
    }
    for j in [cart.horse, cart.mate].into_iter().flatten() {
        if first_cart(f, j).is_none()
            && let Some(a) = f.animals.get_mut(j)
        {
            a.hitched = false;
            a.pace = 0.;
            a.home = a.position;
        }
    }
    town_storage::remove_cart_storage(m, i);
}

pub(crate) fn remove_animal(m: &mut Map, i: usize) -> Animal {
    remove_with_record(m, i, None)
}

pub(crate) fn remove_with_record(m: &mut Map, i: usize, record: Option<death::Death>) -> Animal {
    crate::town_colony::escort::removed(m, i);
    let f = &mut m.colony.fauna;
    let leader = wagon::leader(f, i);
    if f.rider.is_some_and(|r| r.horse == leader) {
        f.rider = None
    }
    for c in &mut f.carts {
        if c.horse == Some(leader) {
            for j in [c.horse.take(), c.mate.take()].into_iter().flatten() {
                if let Some(a) = f.animals.get_mut(j) {
                    a.hitched = false;
                    a.pace = 0.;
                    a.home = a.position;
                }
            }
            c.order = 0;
        }
        for h in [&mut c.horse, &mut c.mate].into_iter().flatten() {
            if *h > i {
                *h -= 1
            }
        }
    }
    if let Some(r) = &mut f.rider
        && r.horse > i
    {
        r.horse -= 1
    }
    f.removal_revision = f.removal_revision.wrapping_add(1);
    f.removals.push((i, record));
    let mut animal = f.animals.remove(i);
    if let Some(pack) = animal.saddle_pack.take() {
        m.drops.push(crate::town_pack::Drop {
            at: animal.position.to_array(),
            embedded: None,
            loot: crate::inventory::Loot {
                item: pack.kind(), qty: 1, wear: 0, origin: 0, pack: Some(pack), fish: None,
            },
        });
    }
    if let Some(wear) = animal.saddle_wear.take() {
        crate::town_harvest::product(m, animal.position, crate::inventory::SADDLE, 1, wear);
    }
    animal
}
pub fn keeper(m: &Map) -> Option<IVec2> {
    let f = &m.colony.fauna;
    f.troughs
        .first()
        .filter(|_| (f.grain < 3 && town_storage::totals(m)[1] > 0) || f.water < 3)
        .copied()
        .map(cell)
}
pub fn tend(m: &mut Map, at: IVec2, grain: bool) -> bool {
    let f = &mut m.colony.fauna;
    if !f.troughs.iter().any(|p| cell(*p) == at) {
        return false;
    }
    f.water = 8;
    if grain && f.grain < 8 {
        f.grain = (f.grain + 3).min(8);
        true
    } else {
        false
    }
}
// Match bank clearance in advance. Cache the short walk between
// feedings so a fenced-off trough does not trigger a search every frame.
fn trail(m: &Map, a: &Animal, to: Vec3) -> VecDeque<Vec3> {
    trail_to(m, a, |at| at == cell(to))
}
fn trail_to(m: &Map, a: &Animal, reached: impl Fn(IVec2) -> bool) -> VecDeque<Vec3> {
    let from = a.position;
    let start = cell(from);
    let mut q = VecDeque::from([(start, bank_level(m, from))]);
    let mut back = HashMap::from([(start, start)]);
    while let Some((at, y)) = q.pop_front() {
        if reached(at) {
            let mut c = at;
            let mut path = VecDeque::new();
            while c != start {
                path.push_front(vec3(
                    c.x as f32 + 0.5,
                    m.tile(c.x, c.y).height as f32 * 0.25,
                    c.y as f32 + 0.5,
                ));
                c = back[&c];
            }
            return path;
        }
        if back.len() > 650 && a.zone_state != pasture::State::Returning {
            break;
        }
        for d in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            let next = at + d;
            if back.contains_key(&next)
                || a.zone_state == pasture::State::Inside
                    && a.assigned(m)
                        .is_some_and(|z| !z.cells.contains(&next.to_array()))
            {
                continue;
            }
            if let Some((v, _)) =
                a.footing_at(m, vec3(next.x as f32 + 0.5, 0., next.y as f32 + 0.5))
                && v.y - y <= a.jump_height()
            {
                q.push_back((next, bank_level(m, v)));
                back.insert(next, at);
            }
        }
    }
    default()
}
fn seek(m: &Map, a: &mut Animal, to: Vec3, dt: f32) {
    if a.retry > 0. {
        a.retry -= dt;
        return;
    }
    if a.trail.back().is_none_or(|v| cell(*v) != cell(to)) {
        a.trail = trail(m, a, to);
    }
    let Some(&waypoint) = a.trail.front() else {
        a.retry = 4.;
        return;
    };
    let delta = waypoint - a.position;
    let stride = (dt * if a.kind == Chicken { 0.58 } else { 0.88 }).min(delta.xz().length());
    a.heading = delta.x.atan2(delta.z);
    if let Some(stride) = a.advance(m, stride) {
        a.pace = stride / dt;
        a.distance += stride;
        if a.position.xz().distance(waypoint.xz()) < 0.02 {
            a.trail.pop_front();
        }
    } else {
        a.trail.clear();
        a.retry = 1.;
    }
}
pub fn tick(m: &mut Map, dt: f32) {
    let steps = (dt * 30.).ceil().max(1.) as usize;
    for _ in 0..steps {
        simulate(m, dt / steps as f32);
    }
}
fn simulate(m: &mut Map, dt: f32) {
    if dt <= 0. || m.size < 6 {
        return;
    }
    if !m.colony.fauna.seeded {
        if !m.objects.iter().any(|o| o.kind == "Villager") {
            return;
        }
        m.colony.fauna = initialize_herd(m);
    }
    life::tick(m, dt);
    let pawns = people(m);
    let contestants: Vec<(usize, Vec3)> = Vec::new();
    // Cargo limits depend on the wagon model, so read them before taking Fauna.
    for i in 0..m.colony.fauna.carts.len() {
        m.colony.fauna.carts[i].boxes = town_storage::cargo(m, i).0 as usize;
    }
    let mut f = std::mem::take(&mut m.colony.fauna);
    f.elapsed += dt;

    // A released cart or a dismounted team still has to finish its fall.
    for (i, c) in f.carts.iter_mut().enumerate() {
        if c.horse.is_none() || c.horse != f.rider.map(|r| r.horse) {
            settle_cart(m, i, c, dt);
        }
    }
    // A building can be placed over a saved horse. Normal movement rejects
    // every step inside its footprint, so recover only stranded free mounts.
    for i in 0..f.animals.len() {
        let a = &f.animals[i];
        if a.kind != Horse
            || a.hitched
            || a.tether.is_some()
            || f.rider.is_some_and(|r| r.horse == i)
            || a.footing_at(m, a.position).is_some()
        {
            continue;
        }
        if let Some(p) = spawn(m, &f, cell(a.position)) {
            let a = &mut f.animals[i];
            a.position = p;
            a.home = p;
            a.rise = 0.;
            a.clearance = 0.;
            a.trail.clear();
            a.returning = false;
            a.wait = 1.;
        }
    }
    let mut pens = HashMap::new();
    let check_pens = (f.elapsed - dt).floor() != f.elapsed.floor();
    let driven = f.rider.and_then(|r| first_cart(&f, r.horse)?.mate);
    for (i, a) in f.animals.iter_mut().enumerate() {
        if let Some(pin) = a.tether
            && !wagon::anchor(m, Vec3::from_array(pin))
                .is_some_and(|q| q.distance(Vec3::from_array(pin)) < 0.05)
        {
            a.tether = None
        }
        creatures::metabolism(&mut a.food, &mut a.water, dt, false);
        let dry = dry_rest(m, cell(a.position));
        a.resting &= dry;
        if driven == Some(i) || f.rider.is_some_and(|r| r.horse == i) {
            continue;
        }
        a.pace = 0.;
        a.settle(m, dt);
        // Curious or domesticated deer can linger in a doorway indefinitely.
        // Yield to nearby workers via normal footing checks, even before grazing.
        if f.wilderness && a.kind==Deer && !a.reserved && !a.hitched && !a.resting
            && a.tether.is_none() && !a.swimming && !a.trauma.needs_rest() && a.order.is_none()
            && let Some(near)=pawns.iter().filter(|v|v.distance_squared(a.position)<2.25)
                .min_by(|x,y|x.distance_squared(a.position).total_cmp(&y.distance_squared(a.position))){
            let away=a.position-*near;
            let heading=away.x.atan2(away.z);
            let mut moved=false;
            for turn in [0.,0.85,-0.85,1.55,-1.55] {
                a.heading=heading+turn;
                if let Some(stride)=a.advance(m,dt*1.1){
                    a.distance+=stride;a.pace=stride/dt;a.grazing=false;
                    moved=true;
                    break;
                }
            }
            if moved{continue;}
        }
        let browsing = a.grazing;
        a.grazing = false;
        a.counter = (a.counter - dt).max(0.);
        if a.kind.predator() {
            if predators::hunt(m, a, &pawns, &contestants, dt) { continue; }
        } else if alarm::flee(m, a, &pawns, dt) || (a.reserved && !a.swimming && a.rise == 0.) {
            continue;
        }
        if !a.trauma.needs_rest() && pasture::update(m, i, a, dt, check_pens, &mut pens) {
            a.resting = false;
            continue;
        }
        if (!dry || a.rise != 0.) && !a.hitched && a.tether.is_none() {
            if let Some(dest) = a.trail.back().copied() {
                seek(m, a, dest, dt);
                continue;
            }
            a.retry = (a.retry - dt).max(0.);
            // Keep paddling through a crossing, even when the idle timer expires.
            if let Some(d) = a.advance(m, dt * 0.96) {
                a.distance += d;
                a.pace = d / dt;
                continue;
            }
            // A blocked crossing may have a lower exit around the corner.
            if !dry && a.rise == 0. && a.retry <= 0. {
                a.trail = trail_to(m, a, |at| dry_rest(m, at));
                if !a.trail.is_empty() {
                    continue;
                }
                a.retry = 1.;
            }
            a.heading += 1.55;
            continue;
        }
        a.resting = dry && !a.swimming
            && a.rise == 0.
            && creatures::should_sleep(
                a.energy,
                a.resting,
                a.personality.unwrap_or_default().clock(m.colony.minutes),
                a.trauma.needs_rest(),
            );
        let rest_rate = if a.resting {
            crate::town_rooms::at_position(m, a.position, "animal rest")
        } else { 1. };
        creatures::energy(&mut a.energy, a.resting, a.kind == Horse, dt * rest_rate);
        if a.resting {
            continue;
        }
        if a.tether.is_some() {
            continue;
        }
        let hungry = a.food < 50.;
        let thirsty = a.water < 50.;
        if (a.kind.domestic() || a.tamed)
            && (hungry || thirsty)
            && let Some(&t) = f.troughs.first()
            && a.assigned(m)
                .is_none_or(|z| z.cells.contains(&cell(t).to_array()))
            && ((hungry && f.grain > 0) || (thirsty && f.water > 0))
            && ground(m, t).is_some()
        {
            let delta = t - a.position;
            if delta.length() <= 1.55 {
                a.grazing = true;
                if hungry && f.grain > 0 {
                    a.food += 45.;
                    f.grain -= 1
                }
                if thirsty && f.water > 0 {
                    a.water += 45.;
                    f.water -= 1
                }
                a.wait = 3.;
                a.trail.clear();
                a.returning = a.kind == Horse && !a.hitched;
                continue;
            }
            if !a.hitched {
                seek(m, a, t, dt);
                continue;
            }
        }
        if a.returning && !a.hitched {
            if a.wait > 0. && !a.swimming {
                a.wait -= dt;
                a.grazing = true;
                continue;
            }
            if cell(a.position) != cell(a.home) {
                seek(m, a, a.home, dt);
                continue;
            }
            a.returning = false;
            a.trail.clear();
        }
        // Free stock must still be able to forage on maps without troughs.
        let forage = !a.kind.domestic() && !a.tamed
            || (f.troughs.is_empty() || a.zone.is_some()) && !a.hitched;
        if forage && (hungry || thirsty || (browsing && a.food.min(a.water) < 85.)) {
            a.grazing = true;
            a.food = (a.food + dt * 5.).min(100.);
            a.water = (a.water + dt * 5.).min(100.);
            continue;
        }
        if a.hitched {
            continue;
        }
        if let Some(pos) = life::companion(a)
            && !a.reserved
            && a.position.distance(pos) > 2.5
        {
            seek(m, a, pos, dt);
            continue;
        }
        a.wait -= dt;
        if a.wait > 0. {
            a.grazing = a.wait < 3.;
            continue;
        }
        if a.kind == Horse && a.wait <= -2. {
            // Graze near home between short walks. Never wander off with a cart.
            let offset = a.home - a.position;
            a.heading = if offset.xz().length() > 1.5 {
                offset.x.atan2(offset.z)
            } else {
                (i as f32 * 21.71 + f.elapsed * 0.47).sin() * std::f32::consts::PI
            };
            a.wait = 3. + (i % 3) as f32;
            continue;
        }
        if a.wait < -3. {
            let phase = (i as f32 * 21.71 + f.elapsed * 0.47).sin();
            let offset = a.home - a.position;
            a.heading = if offset.length() > 4. {
                offset.x.atan2(offset.z)
            } else {
                phase * std::f32::consts::PI
            };
            a.wait = 4. + phase * 2.;
            continue;
        }
        let temperament = a.personality.unwrap_or_default();
        if temperament.curious()
            && !a.reserved
            && a.position.distance_squared(a.home) < 64.
            && let Some(person) = temperament.nearest(a.position, &pawns)
        {
            let toward = person - a.position;
            a.heading = toward.x.atan2(toward.z);
            if toward.xz().length_squared() < 3.24 {
                a.wait = 1.;
                continue;
            }
        }
        let stride = dt * if a.kind == Chicken { 0.43 } else { 0.78 };
        if let Some(stride) = a.advance(m, stride) {
            a.distance += stride;
            a.pace = stride / dt;
        } else {
            a.wait = -4.;
            a.heading += 1.55
        }
    }
    m.colony.fauna = f;
}

pub fn reindex(m: &mut Map, index: usize) {
    if let Some(r) = &mut m.colony.fauna.rider {
        r.person = index
    }
}
pub fn mounted(m: &Map, index: usize) -> bool {
    m.colony.fauna.rider.is_some_and(|r| r.person == index)
}
pub fn riding_cart(m: &Map, index: usize, cart: &Cart) -> bool {
    m.colony
        .fauna
        .rider
        .is_some_and(|r| r.person == index && cart.horse == Some(r.horse))
}
pub fn cart_seated(m: &Map, index: usize) -> bool {
    m.colony
        .fauna
        .rider
        .is_some_and(|r| r.person == index && r.bench)
}
fn first_cart(f: &Fauna, h: usize) -> Option<&Cart> {
    f.carts.iter().find(|c| c.horse == Some(h) && c.order == 0)
}
pub fn seat(m: &Map, index: usize) -> Option<(Vec3, f32)> {
    let f = &m.colony.fauna;
    let r = f.rider.filter(|r| r.person == index)?;
    if r.bench {
        let c = first_cart(f, r.horse)?;
        Some((
            c.position
                + c.rotation(f)
                    * if c.covered {
                        vec3(0., 1.16, 0.86)
                    } else {
                        vec3(0., 1.05, 0.54)
                    },
            c.heading,
        ))
    } else {
        let a = f.animals.get(r.horse)?;
        Some((
            a.position
                + Quat::from_rotation_y(a.heading)
                    * crate::town_fauna_art::saddle(a)
                    * life::scale(a),
            a.heading,
        ))
    }
}
pub fn halt(m: &mut Map) {
    let f = &mut m.colony.fauna;
    if let Some(r) = f.rider {
        f.animals[r.horse].pace = 0.;
        if let Some(j) = first_cart(f, r.horse).and_then(|c| c.mate) {
            f.animals[j].pace = 0.
        }
    }
}
pub fn dismount(m: &mut Map, pos: &mut Vec3) {
    if let Some(r) = m.colony.fauna.rider.take() {
        let a = &mut m.colony.fauna.animals[r.horse];
        a.pace = 0.;
        a.home = a.position;
        a.trail.clear();
        a.returning = false;
        for side in [-1., 1.] {
            if let Some(p) = ground(m, *pos + Vec3::X * side).filter(|p| (p.y - pos.y).abs() <= 0.5)
            {
                *pos = p;
                break;
            }
        }
    }
}
fn nearest(f: &Fauna, p: Vec3, horse_only: bool) -> Option<usize> {
    f.animals
        .iter()
        .enumerate()
        .filter(|(_, a)| (!horse_only || a.kind == Horse) && a.position.distance(p) < 2.6)
        .min_by(|(_, a), (_, b)| {
            a.position
                .distance_squared(p)
                .total_cmp(&b.position.distance_squared(p))
        })
        .map(|(i, _)| i)
}
pub(crate) fn hitch(m: &mut Map, h: usize, detach: bool) -> &'static str {
    let f = &m.colony.fauna;
    let h = wagon::leader(f, h);
    if !detach && f.animals.get(h).is_some_and(|a| !life::grown(a)) {
        return "A full-grown horse is needed";
    }
    if f.animals
        .get(h)
        .is_none_or(|a| a.kind != Horse || a.tether.is_some())
    {
        return "Untie a horse before hitching";
    }
    let last = f
        .carts
        .iter()
        .enumerate()
        .filter(|(_, c)| c.horse == Some(h))
        .max_by_key(|(_, c)| c.order);
    if detach {
        let Some((i, c)) = last else {
            return "No cart attached";
        };
        if c.order == 0 && f.rider.is_some_and(|r| r.bench) {
            return "Leave the bench first";
        }
        let f = &mut m.colony.fauna;
        f.carts[i].horse = None;
        if let Some(j) = f.carts[i].mate.take() {
            let a = &mut f.animals[j];
            a.hitched = false;
            a.pace = 0.;
            a.home = a.position;
        }
        f.animals[h].hitched = first_cart(f, h).is_some();
        return "Rear cart released";
    }
    let (lead, order) = last.map_or((f.animals[h].position, 0), |(_, c)| {
        (c.position, c.order + 1)
    });
    let Some((i, c)) = wagon::candidate(f, h) else {
        return "Move the team closer to a free cart";
    };
    if c.covered {
        return wagon::attach(m, h, i);
    }
    link_dray(m, h, i, lead, order)
}
fn link_dray(m: &mut Map, h: usize, i: usize, lead: Vec3, order: usize) -> &'static str {
    if !m.colony.fauna.animals[h].horse_action("pull_cart") {
        return "Cart pulling disabled in Workshop";
    }
    let c = &m.colony.fauna.carts[i];
    let axis = lead - c.position;
    let heading = axis.x.atan2(axis.z);
    let Some(position) =
        ground(m, lead - forward(heading) * 2.25).filter(|p| (p.y - lead.y).abs() <= 0.55)
    else {
        return "Hitch on clear level ground";
    };
    let f = &mut m.colony.fauna;
    let c = &mut f.carts[i];
    c.horse = Some(h);
    c.order = order;
    c.heading = heading;
    c.position = position;
    if order == 0 {
        f.animals[h].heading = heading;
    }
    f.animals[h].hitched = true;
    "Cart hitched"
}
fn feed(m: &mut Map, pos: Vec3, index: usize) -> &'static str {
    let f = &m.colony.fauna;
    let trough = f.troughs.first().copied().filter(|p| p.distance(pos) < 2.);
    let a = nearest(f, pos, false);
    if let Some(t) =
        trough.filter(|t| a.is_none_or(|i| f.animals[i].position.distance(pos) >= t.distance(pos)))
    {
        let grain = f.grain < 8 && town_storage::take_grain(m);
        return if tend(m, cell(t), grain) {
            "Trough filled"
        } else {
            "Water topped up"
        };
    }
    give_food(m, a, index)
}
pub(crate) fn can_feed(m: &Map, i: usize, index: usize) -> bool {
    m.colony.fauna.animals.get(i).is_some_and(|a| {
        a.food < 95.
            && match a.kind {
                Horse => {
                    a.horse_action("accept_feed")
                        && m.objects
                            .get(index)
                            .and_then(|o| o.person.as_ref())
                            .is_some_and(|p| p.supplies.apples > 0 || p.equipment.has_food(2))
                }
                Chicken => town_storage::totals(m)[1] > 0,
                _ => false,
            }
    })
}
pub(crate) fn give_food(m: &mut Map, a: Option<usize>, index: usize) -> &'static str {
    let Some(i) = a.filter(|&i| can_feed(m, i, index)) else {
        return "No hungry animal with matching food";
    };
    let horse = m.colony.fauna.animals[i].kind == Horse;
    if horse {
        let p = m.objects[index].person.as_mut().unwrap();
        if !p.equipment.spend_food(2) {
            p.supplies.apples -= 1;
        }
    } else if !town_storage::take_grain(m) {
        return "No grain";
    }
    let a = &mut m.colony.fauna.animals[i];
    a.food = (a.food + 45.).min(100.);
    if horse { "Fed one apple" } else { "Fed grain" }
}
fn load(m: &Map, horse: usize) -> f32 {
    m.colony
        .fauna
        .carts
        .iter()
        .enumerate()
        .filter(|(_, c)| c.horse == Some(horse))
        .map(|(i, c)| (if c.covered { 205. } else { 85. }) + town_storage::cargo(m, i).1)
        .sum()
}
fn draft_speed(a: &Animal, kg: f32, run: bool) -> f32 {
    let condition = a.food.min(a.water).min(a.energy);
    let base_speed = if run { 11. } else { 4.1 };
    let speed = base_speed
        * crate::templates::number(
            horse_template_key(a.variant),
            "mounted_speed_multiplier",
            1.,
        );
    speed * a.trauma.mobility() * (0.65 + 0.35 * (condition / 30.).clamp(0., 1.)) / (1. + kg / 360.)
}
// Check steps and drawbars at the bank or waterline. Draft is independent
// of terrain height, so one axle can still be ashore while the team swims.
fn waterline(m: &Map, p: Vec3) -> Option<(Vec3, f32)> {
    let (surface, wet) = footing(m, p, Some(0.))?;
    let depth = if wet {
        m.water_depth(cell(p)) as f32 * 0.25
    } else {
        0.
    };
    Some((surface, depth))
}

fn bank_level(m: &Map, p: Vec3) -> f32 {
    p.y + immersion(m, p)
}

pub(crate) fn immersion(m: &Map, p: Vec3) -> f32 {
    let c = cell(p);
    let tile = m.tile(c.x, c.y);
    if tile.kind == "Water" {
        (tile.height as f32 * 0.25 - p.y).max(0.)
    } else {
        0.
    }
}

impl Cart {
    pub(crate) fn rotation(&self, f: &Fauna) -> Quat {
        let yaw = Quat::from_rotation_y(self.heading);
        let Some(h) = self.horse else { return yaw };
        // The single axle pitches toward the hitch. A two-axle wagon stays level.
        if self.covered {
            return yaw;
        }
        let lead = if self.order == 0 {
            f.animals.get(h).map(|a| a.position)
        } else {
            f.carts
                .iter()
                .find(|c| c.horse == Some(h) && c.order + 1 == self.order)
                .map(|c| c.position)
        };
        let drop = self.position.y - lead.unwrap_or(self.position).y;
        yaw * Quat::from_rotation_x(drop.atan2(2.25).clamp(-0.65, 0.65))
    }
}

fn settle_cart(m: &Map, i: usize, c: &mut Cart, dt: f32) {
    if let Some((surface, depth)) = waterline(m, c.position) {
        let cargo = if depth > 0. {
            town_storage::cargo(m, i).1
        } else {
            0.
        };
        (c.position, c.heave) = float_cart(c, surface, depth, cargo, dt);
    }
}

fn float_cart(c: &Cart, surface: Vec3, depth: f32, cargo: f32, dt: f32) -> (Vec3, f32) {
    // Same gravity as the horses. Only apply buoyancy after water contact.
    if c.position.y > surface.y {
        let y = c.position.y + c.heave * dt - 9. * dt * dt;
        if y > surface.y {
            return (surface.with_y(y), c.heave - 18. * dt);
        }
        return (surface, 0.);
    }
    if depth == 0. {
        return (surface, 0.);
    }
    // Buoyant restoring force with damping. Keep the bench above water
    // and stop downward motion when the wheels contact the riverbed.
    let draft = (if c.covered { 0.70 } else { 0.61 } + cargo * 0.0015).min(0.83);
    let target = surface.y - depth.min(draft);
    let y = c.position.y.min(surface.y);
    let velocity = c.heave + ((target - y) * 80. - c.heave * 12.) * dt;
    let next = y + velocity * dt;
    let bottom = surface.y - depth.min(0.86);
    (
        surface.with_y(next.max(bottom)),
        if next <= bottom { 0. } else { velocity },
    )
}

fn drive(m: &mut Map, r: Ride, dir: Vec3, run: bool, dt: f32, kg: f32) {
    let f = &m.colony.fauna;
    let a = &f.animals[r.horse];
    let team =
        first_cart(f, r.horse).and_then(|c| c.mate.map(|j| (j, if c.flipped { -1. } else { 1. })));
    let savings: f32 = f
        .carts
        .iter()
        .enumerate()
        .filter(|(_, c)| c.horse == Some(r.horse) && c.iron)
        .map(|(i, c)| 0.23 * ((if c.covered { 205. } else { 85. }) + town_storage::cargo(m, i).1))
        .sum();
    let kg = (kg - savings).max(0.) / if team.is_some() { 2. } else { 1. };
    let mut speed = draft_speed(a, kg, run);
    if let Some((j, _)) = team {
        speed = speed.min(draft_speed(&f.animals[j], kg, run))
    }
    let mut drag = 0.;
    if a.hitched || first_cart(f, r.horse).is_some() {
        let horse_depth = team.map_or(immersion(m, a.position), |(j, _)| {
            (immersion(m, a.position) + immersion(m, f.animals[j].position)) * 0.5
        });
        drag = 0.8 * (horse_depth / a.draft()).min(1.).powi(2);
        for c in f.carts.iter().filter(|c| c.horse == Some(r.horse)) {
            let submerged = (immersion(m, c.position) / 0.8).min(1.);
            drag += submerged.powi(2) * if c.covered { 1.15 } else { 0.85 }
                / if team.is_some() { 2. } else { 1. };
        }
        speed /= 1. + drag * if run { 1.25 } else { 1. };
    }
    let turn = dir.x.atan2(dir.z) - a.heading;
    let angle = turn.sin().atan2(turn.cos());
    let front = first_cart(f, r.horse);
    // Steer more slowly as the shafts fold. At full lock a fast pivot
    // would sweep the axle sideways by the entire drawbar radius.
    let yaw_rate = front.map_or(5., |cart| {
        let bend = a.heading - cart.heading;
        let closing = bend.sin().atan2(bend.cos()) * angle.signum();
        1.55 - 0.9 * (closing / std::f32::consts::FRAC_PI_3).clamp(0., 1.)
    });
    let heading = if dir == Vec3::ZERO {
        a.heading
    } else {
        a.heading + angle.clamp(-dt * yaw_rate, dt * yaw_rate)
    };
    // Keep pulling through a hairpin so the wheels roll into the turn.
    let demand = if front.is_some() {
        speed * dir.length() * (1. - 0.35 * (angle.abs() / 1.2).min(1.))
    } else if angle.abs() > 1.2 {
        0.
    } else {
        speed * dir.length()
    };
    let pace = a.pace + (demand - a.pace) * (1. - (-dt * 9.).exp());
    let stride = pace * dt;
    if !a.hitched && first_cart(f, r.horse).is_none() {
        let mut animal = a.clone();
        animal.heading = heading;
        animal.resting = false;
        animal.grazing = false;
        animal.settle(m, dt);
        let travel = animal.advance(m, stride).unwrap_or(0.);
        animal.pace = travel / dt.max(0.00001);
        animal.distance += crate::town_fauna_art::horse_cycle_distance(travel, animal.pace);
        animal.energy = (animal.energy
            + if animal.pace < 0.15 {
                dt * 1.3
            } else {
                -travel * (1. + kg / 180.) * if run { 0.416 } else { 0.26 }
            })
        .clamp(0., 100.);
        m.colony.fauna.animals[r.horse] = animal;
        return;
    }
    let next = a.position + forward(heading) * stride;
    let mut train = Vec::new();
    let mut mate = None;
    let step = |old: Vec3, next: Vec3| {
        let before = old.y + immersion(m, old);
        // Check the uphill lip at each contact independently. Gravity
        // handles descents, even when the horse is already below the axle.
        waterline(m, next)
            .map(|(surface, _)| surface)
            .filter(|surface| surface.y <= before + 0.5)
    };
    let mut propose = |next| {
        train.clear();
        let p = step(a.position, next)?;
        let mut lead = p;
        if let Some((j, side)) = team {
            let b = &f.animals[j];
            let q = step(b.position, p + wagon::across(heading) * side)?;
            mate = Some((j, q.with_y(b.position.y)));
            lead = (p + q) * 0.5;
        }
        let mut bearing = heading;
        for order in 0..f.carts.len() {
            let Some((i, c)) = f
                .carts
                .iter()
                .enumerate()
                .find(|(_, c)| c.horse == Some(r.horse) && c.order == order)
            else {
                break;
            };
            let delta = lead - c.position;
            // Limit each drawbar to a 60 degree bend during tight turns.
            let bend = delta.x.atan2(delta.z) - bearing;
            let limit = std::f32::consts::FRAC_PI_3;
            let angle = bearing + bend.sin().atan2(bend.cos()).clamp(-limit, limit);
            let q = step(
                c.position,
                lead - forward(angle) * if c.covered { 2.8 } else { 2.25 },
            )?;
            if c.covered && !wagon::clearance(m, q, angle, false) {
                return None;
            }
            bearing = angle;
            if q.xz().distance(p.xz()) < 1.5 {
                return None;
            }
            train.push((i, q.with_y(c.position.y), angle));
            lead = q;
        }
        Some(p.with_y(a.position.y))
    };
    // If forward travel is blocked, try steering in place. Never commit
    // a horse turn without its axles, or the next free step snaps them back.
    let mut destination = propose(next);
    let (stride, pace) = if destination.is_none() && heading != a.heading {
        destination = propose(a.position);
        (0., 0.)
    } else {
        (stride, pace)
    };
    let f = &mut m.colony.fauna;
    let a = &mut f.animals[r.horse];
    if destination.is_some() {
        a.heading = heading;
    }
    a.pace = 0.;
    a.resting = false;
    a.grazing = false;
    let Some(p) = destination else {
        if let Some((j, _)) = team {
            f.animals[j].pace = 0.
        }
        return;
    };
    a.position = p;
    a.distance += crate::town_fauna_art::horse_cycle_distance(stride, pace);
    a.pace = pace;
    let effort = stride * (1. + drag * 0.5) * (1. + kg / 180.) * if run { 1.6 } else { 1. };
    a.energy = (a.energy
        + if pace < 0.15 {
            dt * 1.3
        } else {
            -effort * 0.26
        })
    .clamp(0., 100.);
    a.water = (a.water - effort * 0.056).max(0.);
    a.food = (a.food - effort * 0.032).max(0.);
    if let Some((j, q)) = mate {
        let b = &mut f.animals[j];
        let d = b.position.xz().distance(q.xz());
        b.position = q;
        b.heading = heading;
        b.pace = d / dt.max(0.00001);
        b.distance += crate::town_fauna_art::horse_cycle_distance(d, b.pace);
        b.grazing = false;
        b.resting = false;
        b.energy = (b.energy
            + if pace < 0.15 {
                dt * 1.3
            } else {
                -effort * 0.26
            })
        .clamp(0., 100.);
        b.water = (b.water - effort * 0.056).max(0.);
        b.food = (b.food - effort * 0.032).max(0.);
    }
    for (i, q, angle) in train {
        let c = &mut f.carts[i];
        c.distance += c.position.xz().distance(q.xz());
        c.heading = angle;
        c.position = q;
    }
}
pub fn controls(
    m: &mut Map,
    index: usize,
    pos: &mut Vec3,
    keys: &ButtonInput<KeyCode>,
    shift: bool,
) -> Option<&'static str> {
    use KeyCode::*;
    reindex(m, index);
    if keys.just_pressed(BracketRight) && mounted(m, index) {
        dismount(m, pos);
        return Some("Dismounted");
    }
    if keys.just_pressed(BracketLeft) {
        return Some(feed(m, *pos, index));
    }
    let f = &m.colony.fauna;
    let h = f
        .rider
        .map(|r| r.horse)
        .or_else(|| nearest(f, *pos, true))
        .or_else(|| {
            f.carts
                .iter()
                .find(|c| c.order == 0 && c.position.distance(*pos) < 2.25 && c.horse.is_some())
                .and_then(|c| c.horse)
        })?;
    if keys.just_pressed(Backslash) {
        return Some(hitch(m, h, shift));
    }
    if keys.just_pressed(BracketRight) {
        return Some(mount(m, index, h, shift));
    }
    None
}
pub fn galloping(keys: &ButtonInput<KeyCode>) -> bool {
    keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
}
pub(crate) fn mounted_jump(m: &mut Map) {
    let f = &m.colony.fauna;
    let Some(r) = f.rider else { return };
    if r.bench || first_cart(f, r.horse).is_some() {
        return;
    }
    let depth = immersion(m, f.animals[r.horse].position);
    let a = &mut m.colony.fauna.animals[r.horse];
    if a.horse_action("jump") && !a.hitched && a.rise == 0. {
        a.rise = (36. * (a.jump_height() + depth)).sqrt();
        a.swimming = false;
    }
}

pub fn ride(m: &mut Map, dir: Vec3, run: bool, dt: f32) -> Option<(Vec3, f32, f32, String)> {
    let r = m.colony.fauna.rider?;
    let kg = load(m, r.horse);
    let count = (dt * 30.).ceil().max(1.) as usize;
    for _ in 0..count {
        let step = dt / count as f32;
        drive(m, r, dir, run, step, kg);
        // Vertical motion continues even if the horizontal proposal failed.
        if first_cart(&m.colony.fauna, r.horse).is_some() {
            let mut f = std::mem::take(&mut m.colony.fauna);
            f.animals[r.horse].settle(m, step);
            for (i, c) in f.carts.iter_mut().enumerate() {
                if c.horse == Some(r.horse) {
                    if let Some(j) = c.mate {
                        f.animals[j].settle(m, step);
                    }
                    settle_cart(m, i, c, step);
                }
            }
            m.colony.fauna = f;
        }
    }
    let a = &m.colony.fauna.animals[r.horse];
    let (position, heading) = if r.bench {
        let c = first_cart(&m.colony.fauna, r.horse)?;
        (c.position, c.heading)
    } else {
        (a.position, a.heading)
    };
    Some((
        position,
        heading,
        a.pace,
        format!(
            "Shift Gallop  ] Leave  \\ Hitch  Shift+\\ Release  {kg:.0} kg  Food {:.0}  Water {:.0}  Rest {:.0}",
            a.food, a.water, a.energy
        ),
    ))
}
pub(crate) fn change_saddle(m: &mut Map, index: usize, h: usize, equip: bool) -> &'static str {
    use crate::inventory::{Loot, SADDLE};
    let Some(a) = m.colony.fauna.animals.get(h).filter(|a| a.kind == Horse) else {
        return "Horse unavailable";
    };
    if ridden(m) == Some(h) {
        return "Dismount first";
    }
    if !equip && a.saddle_pack.is_some() {
        return "Remove the saddle pack first";
    }
    if equip == a.saddle_wear.is_some() {
        return "Saddle already changed";
    }
    if equip && !a.horse_action("carry_rider") {
        return "A grown riding horse is needed";
    }
    let Some(o) = m.objects.get(index).filter(|o| o.person.is_some() && !o.dead()) else {
        return "Rider unavailable";
    };
    let mut f = crate::town_health::fighter(o);
    let next = if let Some(wear) = a.saddle_wear {
        let loot = Loot { item: SADDLE, qty: 1, wear, origin: 0, pack: None, fish: None };
        if f.receive_loot(loot.clone(), None).is_none()
            && !(0..2).any(|b| f.wearing_bag(crate::carry::icon(b)) && f.put_in(b, loot.clone()).is_some())
        {
            return "Make room for the saddle first";
        }
        None
    } else {
        let loot = if let Some(slot) = f.bag.iter().position(|v| *v == Some(SADDLE)) {
            f.take_drop(slot, true)
        } else {
            crate::inventory::packed_supply(&f, SADDLE).and_then(|(bag, slot)| f.pull(bag, slot, true))
        };
        let Some(loot) = loot else {
            return "Craft a horse saddle from leather first";
        };
        Some(loot.wear)
    };
    m.objects[index].person.as_mut().unwrap().equipment.sync(&f);
    m.colony.fauna.animals[h].saddle_wear = next;
    if equip { "Saddle equipped" } else { "Saddle removed" }
}

pub(crate) fn mount(m: &mut Map, index: usize, h: usize, bench: bool) -> &'static str {
    if m.objects.get(index).is_none_or(|object| {
        object.kind != "Villager" || object.dead() || !crate::town_species::of(object).can_ride()
    }) {
        return "This character cannot ride";
    }
    let h = wagon::leader(&m.colony.fauna, h);
    if m.colony
        .fauna
        .animals
        .get(h)
        .is_none_or(|a| a.kind != Horse || a.tether.is_some())
    {
        return "Untie the horse first";
    }
    if !life::grown(&m.colony.fauna.animals[h]) {
        return "A full-grown horse is needed";
    }
    if !bench && !m.colony.fauna.animals[h].horse_action("carry_rider") {
        return "Riding disabled in Workshop";
    }
    if !bench && m.colony.fauna.animals[h].saddle_wear.is_none() {
        return "Equip a saddle before riding";
    }
    if bench && first_cart(&m.colony.fauna, h).is_none() {
        return "Hitch a cart first";
    }
    let a = &mut m.colony.fauna.animals[h];
    a.resting = false;
    a.grazing = false;
    a.trail.clear();
    m.colony.fauna.animals[h].zone_state = pasture::State::Unknown;
    m.colony.fauna.rider = Some(Ride {
        person: index,
        horse: h,
        bench,
    });
    if bench {
        "Driving the team"
    } else {
        "In the saddle"
    }
}
pub(crate) fn cart_horse(c: &Cart) -> Option<usize> {
    c.horse
}
pub(crate) fn ridden(m: &Map) -> Option<usize> {
    m.colony.fauna.rider.map(|r| r.horse)
}
pub(crate) fn status(a: &Animal) -> String {
    format!(
        "{:?}  {}  {}\n{}  |  {}",
        a.kind,
        life::label(a),
        a.activity(),
        a.stats(),
        a.needs()
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::town::Object;
    fn yard() -> Map {
        let mut m = Map::blank(48);
        m.objects.push(Object::at("Villager", 0, 0, 0));
        tick(&mut m, 0.1);
        m.colony.fauna.animals[0].saddle_wear = Some(0);
        m
    }
    #[test]
    fn placed_horses_roam_mount_ride_and_reload() {
        let mut t = crate::town::Town::default();
        t.map = Map::blank(48);
        t.map.colony.speed = 1;
        t.map.colony.minutes = 720.;
        for (name, x) in [("courser", -12), ("ashfall", 12)] {
            t.map
                .objects
                .push(Object::at(&format!("Workshop/Game/assets/{name}"), x, 0, 0));
        }
        t.map.objects.push(Object::at("Villager", 0, 0, 0));
        t.selected = Some(2);
        let mut edit = crate::editor::Edit::default();
        crate::town_colony::test_advance(&mut t, &mut edit, 1);
        assert_eq!(t.selected, Some(0));
        let start = t
            .map
            .colony
            .fauna
            .animals
            .iter()
            .enumerate()
            .filter(|(_, a)| a.kind == Horse)
            .map(|(i, a)| (i, a.position))
            .collect::<Vec<_>>();
        assert_eq!(start.len(), 4);
        assert_eq!(t.map.colony.fauna.animals[start[3].0].variant, ASHFALL);
        // A grazer can already be back home by the last frame.
        let mut moved = [false; 4];
        for _ in 0..95 {
            crate::town_colony::test_advance(&mut t, &mut edit, 1);
            for (slot, &(i, p)) in start.iter().enumerate() {
                moved[slot] |= t.map.colony.fauna.animals[i].position.distance(p) > 0.25;
            }
        }
        assert!(moved.iter().all(|&x| x), "{moved:?}");
        t.map = serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
        crate::town_colony::test_advance(&mut t, &mut edit, 2);
        let m = &mut t.map;
        assert_eq!(
            m.colony
                .fauna
                .animals
                .iter()
                .filter(|a| a.kind == Horse)
                .count(),
            4
        );
        for (i, _) in start {
            let horse = &mut m.colony.fauna.animals[i];
            if !life::grown(horse) {
                assert!(!wagon::horse_actions(m, i).contains(&"Equip saddle"));
                // Include the foal in the riding assertions after it reaches maturity.
                life::founder(&mut m.colony.fauna.animals[i], &[]);
            }
            assert!(m.colony.fauna.animals[i].saddle_wear.is_none());
            assert_eq!(wagon::horse_actions(m, i)[0], "Equip saddle");
            m.colony.fauna.animals[i].saddle_wear = Some(0);
            let a = &m.colony.fauna.animals[i];
            let mut pos = a.position;
            let dir = forward(a.heading);
            assert_eq!(wagon::horse_actions(m, i)[0], "Mount horse");
            let mut keys = ButtonInput::default();
            keys.press(KeyCode::BracketRight);
            assert_eq!(
                controls(m, 0, &mut pos, &keys, false),
                Some("In the saddle")
            );
            assert_eq!(ridden(m), Some(i));
            let (end, _, _, _) = ride(m, dir, false, 0.65).unwrap();
            assert!(end.distance(pos) > 1.);
            dismount(m, &mut pos);
            assert!(!mounted(m, 0));
        }
    }
    #[test]
    fn free_horse_trapped_by_market_recovers_and_ignores_blocked_trough() {
        let mut m = yard();
        m.colony.minutes = 720.;
        let mut market = Object::at("Market", -10, -7, 0);
        market.w = 20;
        market.d = 14;
        m.objects.push(market);
        let a = &mut m.colony.fauna.animals[0];
        a.position = vec3(-3.89, 0., 2.02);
        a.home = a.position;
        a.food = 0.;
        a.water = 0.;
        m.colony.fauna.troughs[0] = vec3(-3.5, 0., -0.5);
        tick(&mut m, 0.1);
        let a = &m.colony.fauna.animals[0];
        let p = a.position;
        assert!(ground(&m, p).is_some());
        assert_eq!(a.home, p);
        tick(&mut m, 2.);
        assert!(m.colony.fauna.animals[0].position.distance(p) > 0.2);
        assert_eq!(mount(&mut m, 0, 0, false), "In the saddle");
        assert!(ride(&mut m, Vec3::Z, false, 1.).unwrap().0.distance(p) > 1.);
    }
    #[test]
    fn ride_saved_herd_when_fixture_supplied() {
        let Some(path) = std::env::var_os("HEARTH_HORSE_FIXTURE") else {
            return;
        };
        let mut t = crate::town::Town::default();
        t.map = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        crate::town_colony::test_advance(&mut t, &mut crate::editor::Edit::default(), 3);
        let m = &mut t.map;
        let rider = m
            .objects
            .iter()
            .position(|o| o.kind == "Villager" && !o.dead() && !o.undead())
            .unwrap();
        let mut tested = [false; 2];
        for i in 0..m.colony.fauna.animals.len() {
            let a = &m.colony.fauna.animals[i];
            if a.kind != Horse || a.tether.is_some() || a.hitched {
                continue;
            }
            let pos = a.position;
            let mut at = pos;
            tested[usize::from(a.variant == ASHFALL)] = true;
            m.colony.fauna.animals[i].saddle_wear = Some(0);
            assert_eq!(mount(m, rider, i, false), "In the saddle");
            for dir in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z] {
                at = ride(m, dir, false, 1.).unwrap().0;
                if at.distance(pos) > 1. {
                    break;
                }
            }
            assert!(at.distance(pos) > 1., "horse {i} blocked at {pos:?}");
            dismount(m, &mut at);
        }
        assert_eq!(tested, [true, true]);
    }
    #[test]
    fn reserve_hunt_and_roundtrip() {
        let mut m = yard();
        let deer = [true, false, false];
        let at = targets(&m, deer)[0];
        reserve_all(&mut m, &HashSet::from([at]));
        for _ in 0..200 {
            tick(&mut m, 0.1)
        }
        assert!(targets(&m, deer).contains(&at));
        assert_eq!(hunt(&mut m, at, [false; 3]), 0);
        assert_eq!(hunt(&mut m, at, deer), 7);
        assert_eq!(hunt(&mut m, at, deer), 0);
        let left = m.colony.fauna.animals.len();
        let saved = serde_json::to_string(&m.colony.fauna).unwrap();
        m.colony.fauna = serde_json::from_str(&saved).unwrap();
        tick(&mut m, 0.1);
        assert_eq!(m.colony.fauna.animals.len(), left);
    }
    #[test]
    fn herd_rests_for_serious_injuries_but_keeps_going_with_a_cut() {
        use crate::town_health::Injury;
        let mut m = yard();
        m.colony.minutes = 720.;
        let a = &mut m.colony.fauna.animals[0];
        a.energy = 100.;
        a.trauma.hit(Injury::Cut, 5.);
        tick(&mut m, 0.1);
        assert!(!m.colony.fauna.animals[0].resting);
        m.colony.fauna.animals[0]
            .trauma
            .hit(Injury::Laceration, 16.);
        tick(&mut m, 0.1);
        let a = &m.colony.fauna.animals[0];
        assert!(a.resting && a.pace == 0.);
    }
    #[test]
    fn tamed_game_can_survive_the_meadow_without_troughs() {
        let mut m = crate::town_maps::clearing();
        m.colony.minutes = 720.;
        m.colony.fauna.troughs.clear();
        assert!(m.colony.fauna.troughs.is_empty());
        let a = &mut m.colony.fauna.animals[0];
        a.tamed = true;
        a.food = 8.;
        a.water = 6.;
        tick(&mut m, 1.);
        let a = &m.colony.fauna.animals[0];
        assert!(a.grazing && a.food > 8. && a.water > 6.);
    }
    #[test]
    fn trough_portions_and_night_rest() {
        let mut m = yard();
        let f = &mut m.colony.fauna;
        let t = f.troughs[0];
        f.animals[0].position = t + Vec3::X;
        f.animals[0].food = 20.;
        f.animals[0].water = 20.;
        f.animals[0].energy = 60.;
        f.water = 1;
        f.grain = 1;
        tick(&mut m, 0.1);
        let f = &m.colony.fauna;
        assert!(f.animals[0].food > 60. && f.animals[0].water > 60.);
        assert_eq!((f.water, f.grain), (0, 0));
        assert_eq!(keeper(&m), Some(cell(t)));
        assert!(tend(&mut m, cell(t), true));
        assert_eq!(keeper(&m), None);
        m.colony.minutes = 1360.;
        tick(&mut m, 1.);
        assert!(m.colony.fauna.animals[0].resting && m.colony.fauna.animals[0].energy > 61.);
    }
    #[test]
    fn goblin_inherits_horse_riding_after_placement_and_reload() {
        let mut m = yard();
        m.objects[0] = Object::at(GOBLIN, 0, 0, 0);
        assert!(awaken(&mut m));
        let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(mount(&mut m, 0, 0, false), "In the saddle");
        assert!(mounted(&m, 0));
        assert_eq!(
            mount(&mut m, usize::MAX, 0, false),
            "This character cannot ride"
        );
        assert!(mounted(&m, 0));
    }

    #[test]
    fn shift_gallop_respects_condition() {
        let mut m = yard();
        let a = &mut m.colony.fauna.animals[0];
        assert_eq!(draft_speed(a, 0., true), 11.);
        assert_eq!(draft_speed(a, 0., false), 4.1);
        a.food = 0.;
        a.water = 0.;
        a.energy = 100.;
        a.heading = 0.;
        let origin = a.position;
        mount(&mut m, 0, 0, false);
        let mut keys = ButtonInput::default();
        for key in [KeyCode::ShiftLeft, KeyCode::ShiftRight] {
            let mut trial = m.clone();
            let mut advance = |keys: &ButtonInput<KeyCode>| {
                let run = galloping(keys);
                for _ in 0..29 {
                    ride(&mut trial, Vec3::Z, run, 1. / 60.).unwrap();
                }
                ride(&mut trial, Vec3::Z, run, 1. / 60.).unwrap().0
            };
            let walk = advance(&keys);
            keys.press(key);
            let fast = advance(&keys);
            keys.release(key);
            let slow = advance(&keys);
            assert!(fast.distance(walk) > 2. * walk.distance(origin));
            assert!(fast.distance(walk) > 1.5 * slow.distance(fast));
        }
        let a = &mut m.colony.fauna.animals[0];
        a.energy = 0.;
        assert!(draft_speed(a, 0., true) > draft_speed(a, 0., false));
    }
    #[test]
    fn carts_follow_down_steps_and_fall_after_the_horse() {
        for (count, cliff) in [(1, false), (1, true), (2, true), (0, true)] {
            let mut m = yard();
            if count == 0 {
                wagon::trigger(&mut m, 0, true, "Build covered wagon");
                assert_eq!(
                    wagon::trigger(&mut m, 0, true, "Hitch two horses"),
                    Some("Two horses hitched")
                );
            } else {
                for _ in 0..count {
                    assert_eq!(hitch(&mut m, 0, false), "Cart hitched");
                }
            }
            mount(&mut m, 0, 0, false);
            let start = cell(m.colony.fauna.animals[0].position);
            for z in 3..=20 {
                for x in -5..=5 {
                    m.cell(start + ivec2(x, -z)).height =
                        if cliff { -6 } else { -2 * (z - 2).min(3) };
                }
            }
            let mut split = false;
            let mut falling = false;
            for _ in 0..240 {
                ride(&mut m, -Vec3::Z, false, 1. / 60.).unwrap();
                let f = &m.colony.fauna;
                let a = &f.animals[0];
                let c = first_cart(f, 0).unwrap();
                if a.position.y <= -0.8 && c.position.y == 0. {
                    split = true;
                    if count > 0 {
                        assert!((c.rotation(f) * Vec3::Z).y < -0.2);
                    }
                }
                if c.heave < 0. && !falling {
                    falling = true;
                    assert!(c.position.y < 0. && c.position.y > -0.1);
                    if count == 1 && cliff {
                        let mut stopped = m.clone();
                        let mut pos = a.position;
                        dismount(&mut stopped, &mut pos);
                        tick(&mut stopped, 0.7);
                        assert_eq!(stopped.colony.fauna.carts[0].position.y, -1.5);
                    }
                }
            }
            let f = &m.colony.fauna;
            assert!(split && falling, "count {count} cliff {cliff}");
            assert!(cell(f.animals[0].position).y <= start.y - 9);
            for c in f.carts.iter().filter(|c| c.horse == Some(0)) {
                assert_eq!((c.position.y, c.heave), (-1.5, 0.));
            }
        }
    }
    #[test]
    fn cart_team_cannot_climb_a_sheer_wall() {
        let mut m = yard();
        assert_eq!(hitch(&mut m, 0, false), "Cart hitched");
        mount(&mut m, 0, 0, false);
        let start = cell(m.colony.fauna.animals[0].position);
        m.cell(start - IVec2::Y * 2).height = 6;
        for _ in 0..90 {
            ride(&mut m, -Vec3::Z, false, 1. / 30.);
        }
        assert_eq!(cell(m.colony.fauna.animals[0].position), start - IVec2::Y);
    }
    #[test]
    fn walking_cart_rounds_corners_without_swinging_across_the_road() {
        for hz in [30, 120] {
            let mut m = yard();
            assert_eq!(hitch(&mut m, 0, false), "Cart hitched");
            mount(&mut m, 0, 0, false);
            let dt = 1. / hz as f32;
            for (dir, seconds) in [(-Vec3::Z, 1), (Vec3::X, 3), (-Vec3::X, 5)] {
                for _ in 0..seconds * hz {
                    let old = m.colony.fauna.carts[0].position;
                    ride(&mut m, dir, false, dt).unwrap();
                    let f = &m.colony.fauna;
                    let c = &f.carts[0];
                    let axle = c.position.xz();
                    let link = f.animals[0].position.xz() - axle;
                    assert!((link.length() - 2.25).abs() < 0.001);
                    let sideways = (axle - old.xz()).perp_dot(link.normalize()).abs();
                    assert!(sideways < 1.6 * dt, "sideways speed {}", sideways / dt);
                }
                let cart = &m.colony.fauna.carts[0];
                assert!(
                    forward(cart.heading).dot(dir) > 0.9,
                    "{hz} {dir:?} {} {:?}",
                    cart.heading,
                    cart.position
                );
            }
        }
    }
    #[test]
    fn build_delete_cart_keeps_remaining_team_and_cargo_together() {
        let mut m = yard();
        assert_eq!(hitch(&mut m, 0, false), "Cart hitched");
        assert_eq!(hitch(&mut m, 0, false), "Cart hitched");
        let front = m
            .colony
            .fauna
            .carts
            .iter()
            .position(|c| c.order == 0)
            .unwrap();
        m.colony.stock = [4, 0, 0];
        town_storage::boxes(&mut m, 1 - front, true);
        remove_cart(&mut m, front);
        assert_eq!(town_storage::cargo(&m, 0).0, 1);
        assert!(first_cart(&m.colony.fauna, 0).is_some());
        remove_cart(&mut m, 0);
        assert_eq!(town_storage::cargo(&m, 0).0, 0);
        assert!(!m.colony.fauna.animals[0].hitched);
    }

    #[test]
    fn bench_train_weight_and_unhitch() {
        let mut m = yard();
        m.colony.fauna.animals[0].saddle_wear = None;
        let mut p = m.colony.fauna.animals[0].position;
        let bare = draft_speed(&m.colony.fauna.animals[0], 0., true);
        assert_eq!(hitch(&mut m, 0, false), "Cart hitched");
        let single = load(&m, 0);
        assert_eq!(hitch(&mut m, 0, false), "Cart hitched");
        let double = load(&m, 0);
        assert!(double > single && single > 0.);
        let speed = |mass| draft_speed(&m.colony.fauna.animals[0], mass, true);
        assert!(
            bare > speed(single)
                && speed(single) > speed(double)
                && speed(double) > speed(double + 50.)
        );
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::BracketRight);
        controls(&mut m, 0, &mut p, &keys, true);
        assert!(cart_seated(&m, 0));
        let seat0 = seat(&m, 0).unwrap().0;
        for _ in 0..30 {
            p = ride(&mut m, -Vec3::Z, true, 0.04).unwrap().0
        }
        assert!(seat(&m, 0).unwrap().0.z < seat0.z - 1.);
        assert!(m.colony.fauna.animals[0].energy < 99.);
        assert!(m.colony.fauna.carts.iter().all(|c| c.distance > 1.));
        assert_eq!(hitch(&mut m, 0, true), "Rear cart released");
        assert_eq!(hitch(&mut m, 0, true), "Leave the bench first");
        dismount(&mut m, &mut p);
        assert!(!mounted(&m, 0));
        assert_eq!(hitch(&mut m, 0, true), "Rear cart released");
        assert_eq!(load(&m, 0), 0.);
    }
    #[test]
    fn livestock_route_around_fence() {
        let mut m = yard();
        let a = &mut m.colony.fauna.animals[0];
        a.position = vec3(0.5, 0., 0.5);
        a.home = a.position;
        a.water = 10.;
        m.colony.fauna.troughs[0] = vec3(4.5, 0., 0.5);
        m.objects.push(Object::at("Fence", 1, 0, 0));
        for _ in 0..120 {
            tick(&mut m, 0.1);
            assert!(
                !m.objects
                    .last()
                    .unwrap()
                    .contains(cell(m.colony.fauna.animals[0].position))
            );
        }
        assert!(m.colony.fauna.animals[0].water > 45.);
    }
    #[test]
    fn wagon_pair_drives_from_both_horses_and_releases_on_loss() {
        let mut m = yard();
        wagon::trigger(&mut m, 0, true, "Build covered wagon");
        assert_eq!(wagon::capacity(&m, 0), 12);
        let partner = m.colony.fauna.animals[1].clone();
        m.colony.fauna.animals[1].position = Vec3::splat(14.);
        assert!(!wagon::cart_actions(&m, 0, false).contains(&"Hitch two horses"));
        assert_eq!(
            hitch(&mut m, 0, false),
            "Bring a second free horse within 6 m"
        );
        m.colony.fauna.animals[1] = partner;
        let mut blocked = m.clone();
        let p = cell(blocked.colony.fauna.animals[0].position);
        for x in [-1, 1] {
            blocked.cell(p + IVec2::X * x).kind = "Water".into();
        }
        assert!(!wagon::horse_actions(&blocked, 0).contains(&"Hitch two horses"));
        assert!(!wagon::cart_actions(&blocked, 0, false).contains(&"Hitch two horses"));
        assert_eq!(
            wagon::trigger(&mut m, 0, true, "Hitch two horses"),
            Some("Two horses hitched")
        );
        assert!(m.colony.fauna.animals[1].hitched);
        assert_eq!(mount(&mut m, 0, 1, true), "Driving the team");
        let initial = m.colony.fauna.animals[1].position;
        ride(&mut m, -Vec3::Z, false, 0.4);
        let f = &m.colony.fauna;
        assert!(initial.distance(f.animals[1].position) > 0.12);
        assert!((f.animals[0].position.distance(f.animals[1].position) - 1.15).abs() < 0.01);
        assert!(f.animals[0].energy < 100. && f.animals[1].energy < 100.);
        remove_animal(&mut m, 1);
        assert!(ridden(&m).is_none() && !m.colony.fauna.animals[0].hitched);
        assert!(m.colony.fauna.carts[0].horse.is_none() && m.colony.fauna.carts[0].mate.is_none());
    }
    #[test]
    fn covered_storage_persists_and_full_wagon_cannot_shrink() {
        let mut m = yard();
        m.colony.stock[0] = 28;
        wagon::trigger(&mut m, 0, true, "Build covered wagon");
        wagon::trigger(&mut m, 0, true, "Fit iron wheels");
        for _ in 0..13 {
            town_storage::boxes(&mut m, 0, true);
        }
        tick(&mut m, 0.1);
        assert_eq!(m.colony.fauna.carts[0].boxes, 12);
        assert_eq!(m.colony.stock[0], 4);
        assert!(!wagon::cart_actions(&m, 0, false).contains(&"Convert to dray"));
        let f: Fauna =
            serde_json::from_str(&serde_json::to_string(&m.colony.fauna).unwrap()).unwrap();
        assert!(f.carts[0].iron && f.carts[0].covered);
    }
    #[test]
    fn direct_dray_target_and_wheel_resistance() {
        let mut m = yard();
        m.colony.fauna.carts[1].position = m.colony.fauna.animals[0].position + Vec3::Z * 3.;
        assert_eq!(
            wagon::trigger(&mut m, 1, true, "Hitch cart"),
            Some("Cart hitched")
        );
        assert!(m.colony.fauna.carts[0].horse.is_none());
        assert_eq!(m.colony.fauna.carts[1].horse, Some(0));
        assert_eq!(
            wagon::trigger(&mut m, 1, true, "Unhitch cart"),
            Some("Rear cart released")
        );
        let mut upgraded = m.clone();
        wagon::trigger(&mut upgraded, 1, true, "Fit iron wheels");
        for map in [&mut m, &mut upgraded] {
            wagon::trigger(map, 1, true, "Hitch cart");
            mount(map, 0, 0, true);
            ride(map, -Vec3::Z, false, 0.3);
        }
        assert!(upgraded.colony.fauna.animals[0].pace > m.colony.fauna.animals[0].pace);
    }
    #[test]
    fn tether_persists_and_releases_when_post_removed() {
        let mut m = yard();
        let p = m.colony.fauna.animals[0].position;
        let tile = cell(p);
        for kind in ["Lamp", "Fence", "Floor"] {
            let mut o = Object::at(kind, tile.x + 1, tile.y, 0);
            if kind == "Floor" {
                o.rails = 8;
            }
            m.objects.push(o);
            assert_eq!(
                wagon::trigger(&mut m, 0, false, "Tie horse"),
                Some("Horse tied")
            );
            assert_eq!(mount(&mut m, 0, 0, false), "Untie the horse first");
            m.colony.fauna.animals[0].food = 2.;
            tick(&mut m, 0.2);
            assert_eq!(m.colony.fauna.animals[0].position, p);
            assert!(m.colony.fauna.animals[0].tether.is_some());
            m.objects.pop();
            m.colony.fauna.animals[0].food = 75.;
            tick(&mut m, 0.01);
            assert!(m.colony.fauna.animals[0].tether.is_none());
        }
    }
    #[test]
    fn cat_stays_dry_walks_and_finds_one_feather_across_reload() {
        let mut m = Map::blank(24);
        m.objects.push(crate::town::Object::at(CAT, 0, 0, 0));
        m.cell(IVec2::Y).kind = "Water".into();
        let taken = HashSet::from([IVec2::X]);
        advance_creatures(&mut m, &taken, 0.71);
        let h = m.objects[0].hop.as_ref().unwrap();
        assert_eq!(h.dest, IVec2::NEG_Y);
        assert_eq!(h.position.y, 0.);
        assert!(!h.swimming);
        for _ in 0..600 {
            advance_creatures(&mut m, &taken, 0.1);
            assert_ne!(m.objects[0].pos(), IVec2::Y);
        }
        assert_eq!(m.drops.len(), 1);
        assert_eq!(m.drops[0].loot.item, crate::inventory::FEATHERS);
        assert_eq!(m.drops[0].loot.qty, 1);
        let saved = serde_json::to_string(&m.objects[0]).unwrap();
        m.objects[0] = serde_json::from_str(&saved).unwrap();
        for _ in 0..600 {
            advance_creatures(&mut m, &taken, 0.1);
        }
        assert_eq!(m.drops.len(), 1);
        assert_eq!(m.objects[0].tended, 5);
        if has_cat() {
            assert!(Map::village().objects.iter().any(|o| o.kind == CAT));
        }
    }
    #[test]
    fn hare_hops_swims_and_returns_to_dry_ground() {
        let mut m = Map::blank(24);
        m.objects.push(crate::town::Object::at("Hare", 0, 0, 0));
        for z in [1, 2] {
            let t = m.cell(ivec2(0, z));
            t.kind = "Water".into();
            t.depth = 6;
        }
        let (mut jumped, mut swam) = (false, false);
        for _ in 0..160 {
            advance_creatures(&mut m, &HashSet::new(), 0.02);
            let h = m.objects[0].hop.as_ref().unwrap();
            jumped |= h.position.y > 0.1;
            swam |= h.swimming && h.position.y < 0.;
        }
        assert!(jumped && swam);
        assert_eq!(m.objects[0].pos(), ivec2(0, 3));
        let saved = serde_json::to_string(&m.objects[0]).unwrap();
        let loaded: crate::town::Object = serde_json::from_str(&saved).unwrap();
        assert_eq!(loaded.pos(), ivec2(0, 3));
    }
    #[test]
    fn animals_swim_jump_land_and_respect_cliffs() {
        let mut m = yard();
        m.cell(ivec2(1, 0)).kind = "Water".into();
        m.cell(ivec2(1, 0)).depth = 8;
        m.cell(ivec2(3, 0)).height = 9;
        for kind in [Horse, Deer, Chicken, Turkey] {
            let mut a = m.colony.fauna.animals[0].clone();
            a.kind = kind;
            a.heading = std::f32::consts::FRAC_PI_2;
            a.position = vec3(0.5, 0., 0.5);
            let (mut wet, mut jumped) = (false, false);
            for _ in 0..300 {
                a.settle(&m, 0.02);
                a.advance(&m, 0.02);
                wet |= a.swimming;
                jumped |= a.rise > 0.;
            }
            assert!(wet && jumped);
            assert_eq!(cell(a.position), ivec2(2, 0));
            assert_eq!(a.position.y, 0.);
            assert!(!a.swimming);
        }
    }
    #[test]
    fn raised_bank_uses_waterline_for_route_and_takeoff() {
        let mut m = yard();
        let water = m.cell(IVec2::ZERO);
        water.kind = "Water".into();
        water.depth = 8;
        for d in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            m.cell(d).height = 8;
        }
        for kind in [Horse, Deer, Chicken, Turkey] {
            let mut a = m.colony.fauna.animals[0].clone();
            a.kind = kind;
            a.position = vec3(0.5, -a.draft(), 0.5);
            a.heading = 0.;
            let bank = vec3(0.5, 0.75, 1.5);
            m.cell(IVec2::Y).height = 8;
            assert!(trail(&m, &a, bank).is_empty());
            m.cell(IVec2::Y).height = 3;
            a.trail = trail(&m, &a, bank);
            assert_eq!(a.trail.len(), 1);
            let mut jumped = false;
            for _ in 0..200 {
                a.settle(&m, 0.03);
                if !a.trail.is_empty() { seek(&m, &mut a, bank, 0.03); }
                jumped |= a.rise > 0.;
            }
            assert!(jumped && !a.swimming && a.trail.is_empty());
            assert_eq!(a.position.y, bank.y);
        }
    }

    #[test]
    fn swimmer_finishes_bank_jump_before_resting() {
        let mut m = yard();
        m.cell(IVec2::ZERO).kind = "Water".into();
        m.cell(IVec2::ZERO).depth = 8;
        m.colony.minutes = 1380.;
        let a = &mut m.colony.fauna.animals[0];
        a.position = vec3(0.5, -0.91, 0.5);
        a.heading = 0.;
        for _ in 0..60 {
            tick(&mut m, 0.03);
        }
        let a = &m.colony.fauna.animals[0];
        assert!(a.position.z > 1. && a.resting && !a.swimming);
        assert_eq!(a.position.y, 0.);
    }
    #[test]
    fn saddle_jump_lands_and_cannot_double_jump() {
        let mut m = yard();
        mount(&mut m, 0, 0, false);
        let start = m.colony.fauna.animals[0].position;
        mounted_jump(&mut m);
        ride(&mut m, Vec3::ZERO, false, 0.3);
        let a = &m.colony.fauna.animals[0];
        assert!(a.position.y > start.y + 0.9);
        let speed = a.rise;
        mounted_jump(&mut m);
        assert_eq!(m.colony.fauna.animals[0].rise, speed);
        ride(&mut m, Vec3::ZERO, false, 0.6);
        assert_eq!(m.colony.fauna.animals[0].position, start);
    }
    #[test]
    fn trains_ford_and_recover_on_the_far_bank() {
        for count in [1, 2, 0] {
            let mut m = yard();
            if count == 0 {
                wagon::trigger(&mut m, 0, true, "Build covered wagon");
                assert_eq!(
                    wagon::trigger(&mut m, 0, true, "Hitch two horses"),
                    Some("Two horses hitched")
                );
            } else {
                for _ in 0..count {
                    assert_eq!(hitch(&mut m, 0, false), "Cart hitched");
                }
            }
            mount(&mut m, 0, 0, true);
            let start = cell(m.colony.fauna.animals[0].position);
            for z in 4..=13 {
                for x in -3..=3 {
                    let tile = m.cell(start + ivec2(x, -z));
                    tile.kind = "Water".into();
                    tile.depth = if z == 4 { 1 } else { 8 };
                }
            }
            let mut dry = 0.0_f32;
            let mut crossed = false;
            for _ in 0..600 {
                ride(&mut m, -Vec3::Z, false, 0.03).unwrap();
                let f = &m.colony.fauna;
                let a = &f.animals[0];
                let z = start.y - cell(a.position).y;
                if z < 4 {
                    dry = dry.max(a.pace);
                }
                if z == 12 {
                    assert!(a.swimming && a.pace > 0. && a.pace < dry * 0.6);
                    assert!(
                        f.carts
                            .iter()
                            .filter(|c| c.horse == Some(0))
                            .all(|c| c.position.y < -0.5 && c.position.y > -0.9)
                    );
                    if count == 0 {
                        assert!(f.animals[1].swimming);
                    }
                    crossed = true;
                }
                if z >= 21 {
                    break;
                }
            }
            let f = &m.colony.fauna;
            assert!(crossed && !f.animals[0].swimming, "train {count}");
            assert!(f.animals[0].pace > dry * 0.9);
            assert!(
                f.carts
                    .iter()
                    .filter(|c| c.horse == Some(0))
                    .all(|c| c.position.y == 0. && cell(c.position).y < start.y - 13)
            );
        }
    }

    #[test]
    fn riding_crosses_water_without_a_cart() {
        let mut m = yard();
        let mut p = m.colony.fauna.animals[0].position;
        m.cell(cell(p) - IVec2::Y).kind = "Water".into();
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::BracketRight);
        controls(&mut m, 0, &mut p, &keys, false);
        assert!(mounted(&m, 0) && !cart_seated(&m, 0));
        for _ in 0..50 {
            ride(&mut m, -Vec3::Z, true, 0.04);
        }
        assert!(cell(m.colony.fauna.animals[0].position).y < cell(p).y);
    }
}

#[cfg(test)]
#[test]
fn residents_walk_avoid_water_save_and_block() {
    for name in wildlife::BODIES.snapshot().keys() {
        let mut m = Map::blank(24);
        m.objects.push(crate::town::Object::at(name, 0, 0, 0));
        m.objects.push(crate::town::Object::at("Rock", 0, 2, 0));
        let mut moved = false;
        for _ in 0..120 {
            advance_creatures(&mut m, &HashSet::new(), 0.1);
            let o = &m.objects[0];
            assert_ne!(o.pos(), ivec2(0, 2));
            let h = o.hop.as_ref().unwrap();
            moved |= h.phase > 0. && o.pos() != IVec2::ZERO;
            assert!(crate::editor::yard_blocks(
                &m.colony.fauna,
                h.position + Vec3::X * 3.,
                h.position
            ));
        }
        assert!(moved && m.drops.is_empty());
        let saved: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(saved.objects[0].pos(), m.objects[0].pos());
    }
}

#[cfg(test)]
#[test]
fn starter_stock_cannot_spawn_on_a_placed_snake() {
    let mut m = Map::blank(32);
    m.objects.push(crate::town::Object::at("Villager", 0, 0, 0));
    m.objects.push(crate::town::Object::at(
        "Workshop/Game/assets/dunecoil",
        -3,
        0,
        0,
    ));
    let p = m.objects[1].center();
    m.colony.fauna = populate(&m);
    assert!(
        m.colony
            .fauna
            .animals
            .iter()
            .all(|a| a.position.distance(p) > 1.5)
    );
    for _ in 0..120 {
        tick(&mut m, 1. / 60.);
        advance_creatures(&mut m, &HashSet::new(), 1. / 60.);
    }
    assert!(m.objects[1].hop.as_ref().unwrap().position.distance(p) > 0.15);
}
