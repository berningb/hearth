use super::*;
use crate::pose::{MELEE_CONTACT, melee_period};
use crate::town_fauna as fauna;
use std::collections::HashSet;

#[path = "interaction.rs"]
mod interaction;
pub(crate) use interaction::{fishing_audio,play_cue};
#[path = "../../world/windows.rs"]
mod windows;
type Door = (u64, i32, IVec2, usize);

const MOVING_SPEED: f32 = 0.06;
use hearth_materials::BASE_SIGHT;
fn sight_distance(o: &Object, spell_bonus: f32) -> f32 {
    let mut range = BASE_SIGHT * crate::town_species::of(o).sight_multiplier();
    if let Some(person) = &o.person {
        range += 0.5 * person.hunting_rank().saturating_sub(1) as f32;
        let gear = &person.equipment;
        if gear.worn_bags().0 && let Some(pack) = &gear.pack {
            range += match pack.kind() {
                inventory::SCOUT => 6.,
                inventory::RANGER => 8.,
                _ => 0.,
            };
        }
    }
    (range + spell_bonus).clamp(1.2, 96.)
}
const BOW_REACH: f32 = 26.;
const FISTS: usize = 3;

fn player_melee(weapon: usize) -> bool {
    weapon == FISTS || inventory::melee(weapon)
}

pub(crate) fn melee_reach(weapon: usize) -> f32 {
    match weapon {
        FISTS => 1.04,
        inventory::STICK => 1.48,
        inventory::STAFF => 1.95,
        inventory::SWORD => 1.72,
        inventory::KNIFE => 1.24,
        inventory::SPEAR => 2.42,
        _ => 1.62,
    }
}
pub(crate) fn melee_damage(weapon: usize) -> f32 {
    match weapon {
        FISTS => 9.,
        inventory::STICK => inventory::STICK_DAMAGE,
        inventory::STAFF => 21.,
        inventory::SWORD => 22.,
        inventory::KNIFE => 13.,
        inventory::SPEAR => 20.,
        _ => 26.,
    }
}

fn swing_angles(weapon: usize) -> &'static [f32] {
    if weapon == FISTS {
        &[0., -0.13, 0.13]
    } else {
        &[0., -0.13, 0.13, -0.26, 0.26, -0.40, 0.40]
    }
}
fn swing_slopes(aim: f32) -> [f32; 9] {
    [aim, 0., -0.25, 0.22, -0.52, -0.67, -0.94, -1.48, -2.65]
}

impl Player {
    pub(crate) fn start_pickup(&mut self) {
        self.pickup_left = 0.56;
    }

    pub(crate) fn pickup_reach(&self) -> Option<f32> {
        let left = self.pickup_left;
        if left <= 0. || self.air > 0. || self.swing > 0. || self.guard > 0.1
            || self.draw.is_some() || self.vault_phase().is_some() || self.search_progress().is_some()
        {
            return None;
        }
        Some(crate::pose::ramp(0.56, 0.32, left) * crate::pose::ramp(0., 0.26, left))
    }

    pub(crate) fn can_reach_zombie(
        &self, t: &Town, target: &Object, aim: Option<Vec3>, picker: &hit::HitTest
    ) -> bool {
        let Some(actor) = t.map.objects.get(self.index) else { return false };
        let Some(person) = actor.person.as_ref() else { return false };
        let Some(enemy) = target.person.as_ref() else { return false };
        if actor.dead() || self.sleeping(&t.map) || self.climb.is_some() || fauna::mounted(&t.map,self.index) {
            return false;
        }
        let gear = &person.equipment;
        let travel = self.attack_uses_travel_direction(self.can_face(t));
        let (height,reach) = match gear.weapon {
            1 if gear.ammo() > 0 => (1.07, if travel { BOW_REACH } else { f32::INFINITY }),
            weapon if player_melee(weapon) && self.swim <= 0.4 =>
                (0.98 - 0.19 * self.crouch, melee_reach(weapon)),
            _ => return false,
        };
        let origin = self.position + Vec3::Y * height;
        let doors = crate::town_light::open_doors(t,Some(self));
        let reaches = |delta: Vec3| {
            let Ok(dir) = Dir3::new(delta) else { return false };
            let ray = Ray3d::new(origin,dir);
            let Some((at, hit::TownSurface::Actor(b,_), _)) =
                picker.town_surface(ray,reach,town_health::key(actor)) else { return false };
            let limit = origin.distance(at);
            b.key == town_health::key(target)
                && windows::blocker(&self.scene.edges, &t.map, &doors, ray, limit).is_none()
                && !picker.fauna_hit(ray).is_some_and(|(_,d)| d < limit)
        };
        // Hovering an exposed limb can give a clear hit even when the chest is behind cover.
        if aim.is_some_and(|point| reaches(point-origin)) || reaches(enemy.position + Vec3::Y * (0.97 - 0.63 * enemy.crawl_blend()) - origin) {
            return true;
        }
        let Some(point) = aim else { return false };
        if gear.weapon == 1 || enemy.position.xz().distance(origin.xz()) > reach + 1.2 {
            return false;
        }
        // Only the hovered target needs the additional edge-of-swing samples.
        let delta = point - origin;
        let bearing = if travel { self.heading } else { delta.x.atan2(delta.z) };
        let slope = if travel { 0. } else { (delta.y / delta.xz().length().max(0.08)).clamp(-5.,1.25) };
        swing_angles(gear.weapon).iter().any(|&angle| {
            let yaw = bearing + angle;
            swing_slopes(slope).into_iter().any(|s| reaches(vec3(yaw.sin(), s, yaw.cos())))
        })
    }
}

#[derive(Default)]
struct MeleeChain {
    active: bool,
    step: usize,
    queued: bool,
    // Retain the exit pose briefly so a late tap can pick up mid-recovery.
    carry: f32,
    start: f32,
}

pub(crate) struct Player {
    pub(crate) index: usize,
    pub(crate) position: Vec3,
    pub(crate) heading: f32,
    pub(crate) swim: f32,
    stamina: f32,
    pub(crate) speed: f32,
    pub(crate) brush: f32,
    movement_held: bool,
    pub(super) rod_cancelled: bool,
    pub(crate) distance: f32,
    pub(crate) run: f32,
    pub(crate) crouch: f32,
    pub(crate) spring: f32,
    pub(crate) box_jump: bool,
    pub(crate) swing: f32,
    pub(crate) guard: f32,
    swing_weapon: usize,
    chain: MeleeChain,
    bearing: f32,
    swing_slope: f32,
    pub(crate) air: f32,
    pub(crate) landing: f32,
    pub(crate) lead: f32,
    pub(crate) rise: f32,
    pub(crate) prompt: String,
    pub(crate) draw: Option<f32>,
    pickup_left: f32,
    pub(crate) dressing: Option<(usize, f32)>,
    pub(crate) feedback: Option<(String, f32)>,
    pane: windows::Menu,
    cursor: interaction::Menu,
    shot: Option<Shot>,
    pub(crate) doors: HashSet<Door>,
    level: i32,
    pub(crate) velocity: Vec3,
    climb: Option<Climb>,
    sight: Sight,
    scene: Scene,
    previous: (f32, f32, i32, bool),
    entry: Option<EntryCamera>,
    mining_target: Option<crate::settlement::Order>,
    mining_progress: f32,
}

const ENTRY_SECONDS: f32 = 0.48;

struct EntryCamera {
    focus: Vec3,
    zoom: f32,
    pitch: f32,
    elapsed: f32,
}

impl EntryCamera {
    fn advance(&mut self, dt: f32, target: Vec3, zoom: f32) -> (Vec3, f32, f32) {
        self.elapsed += dt;
        let u = (self.elapsed / ENTRY_SECONDS).min(1.);
        let blend = u * u * (3. - 2. * u);
        let height = self.zoom.lerp(zoom, blend);
        // Ease the screen offset as the orthographic viewport shrinks.
        let offset = (1. - blend) * height / self.zoom.max(0.01);
        (target + (self.focus - target) * offset, height, self.pitch.lerp(0.79, blend))
    }
}

struct Climb {
    from: Vec3,
    to: Vec3,
    level: i32,
    progress: f32,
    vault: Option<(Vec3, Vec3)>,
    corner: Option<Vec3>,
    terrain: bool,
}

const BODY_RADIUS: f32 = 0.24;

struct Block {
    center: Vec3,
    inverse: Quat,
    half: Vec2,
    level: i32,
    opaque: bool,
    door: Option<Door>,
}

impl Block {
    fn contains(&self, pos: Vec3) -> bool {
        self.intersects(pos, BODY_RADIUS)
    }
    // Signed distance from the footprint, including corners and points inside.
    fn clearance(&self, pos: Vec3) -> f32 {
        let d = (self.inverse * (pos - self.center)).xz().abs() - self.half;
        d.max(Vec2::ZERO).length() + d.max_element().min(0.)
    }
    fn intersects(&self, pos: Vec3, radius: f32) -> bool {
        let delta = (self.inverse * (pos - self.center)).xz().abs();
        (delta - self.half).max(Vec2::ZERO).length_squared() < radius * radius
    }
}

// Live bodies move without changing the static scene revision. Sample them
// during walking and route planning, including the narrow parts of the hitch.
pub(crate) fn yard_blocks(f: &fauna::Fauna, from: Vec3, to: Vec3) -> bool {
    let hits = |center: Vec3, yaw: f32, half: Vec2, height: f32| {
        if to.y >= center.y + height || to.y + 1.6 <= center.y {
            return false;
        }
        let body = Block {
            center, inverse: Quat::from_rotation_y(-yaw), half,
            level: 0, opaque: false, door: None,
        };
        if !body.contains(to) { return false; }
        let change = body.clearance(to) - body.clearance(from);
        // Inside a long box, travel along its centerline can have equal clearance.
        change < 0. || (change == 0. && to.xz().distance_squared(center.xz())
            <= from.xz().distance_squared(center.xz()))
    };
    if f.residents.iter().any(|&(pos,yaw,half,height)|hits(pos,yaw,half,height)){return true;}
    for c in &f.carts {
        if to.xz().distance_squared(c.position.xz()) > 12. { continue; }
        let part = |x, z, w, d, h| {
            let center = c.position + c.rotation(f) * vec3(x, 0., z);
            hits(center, c.heading, vec2(w, d), h)
        };
        let blocked = if c.covered {
            part(0., 0., 1.12, 1.22, 2.5)
                || part(0., 2., 0.06, 0.82, 0.93)
                || part(0., 2.75, 0.7, 0.06, 0.92)
        } else {
            part(0., -0.04, 0.62, 0.77, if c.boxes > 0 { 1.5 } else { 1.05 })
                || part(0., 0., 0.82, 0.48, 0.96)
                || [-0.425, 0.425].into_iter().any(|x| part(x, 1.59, 0.05, 0.86, 0.97))
        };
        if blocked { return true; }
    }
    f.troughs.iter().any(|&p| hits(p, 0., vec2(0.73, 0.38), 0.54))
        || f.animals.iter().any(|a| {
            if to.xz().distance_squared(a.position.xz()) > 4. { return false; }
            let (w, d, h) = match a.kind {
                fauna::Kind::Horse => (0.36, 0.98, 1.65),
                fauna::Kind::Wolf => (0.27, 0.95, 0.98),
                fauna::Kind::Bear => (0.50, 1.13, 1.36),
                fauna::Kind::Deer => (0.27, 0.68, 1.25),
                fauna::Kind::Turkey => (0.2, 0.31, 0.62),
                fauna::Kind::Chicken => (0.14, 0.21, 0.39),
            };
            let scale = fauna::life::scale(a);
            hits(a.position, a.heading, vec2(w, d) * scale, h * scale)
        })
}

#[derive(Default)]
pub(crate) struct Scene {
    revision: u64,
    edges: Vec<windows::Edge>,
    hares: Vec<Vec3>,
    trunks: Vec<(Vec3, i32, f32)>,
    woodland: std::collections::HashMap<IVec2, (Vec2, f32)>,
    foliage: std::collections::HashMap<IVec2, Vec<(Vec3, i32, f32)>>,
    blocks: Vec<Block>,
    // Unlike walls, a box has a finite collision height stored in center.y.
    boxes: Vec<Block>,
    rocks: std::collections::HashMap<IVec2, Vec<Block>>,
    door_steps: Vec<town_buildings::DoorStep>,
    floors: Vec<(usize, Transform, f32)>,
    links: Vec<crate::construction::Access>,
    bridges: HashSet<IVec2>,
}

fn cell(p: Vec3) -> IVec2 {
    p.xz().floor().as_ivec2()
}

// Each meadow rock is a cluster of small meshes. Cache their individual
// bounds once, then use the same variant, scale and rotation as the renderer.
fn rock_bounds(variant: usize) -> &'static [(Vec3, Vec3)] {
    type Bounds = Vec<(Vec3, Vec3)>;
    static ROCKS: std::sync::OnceLock<[Bounds; 10]> = std::sync::OnceLock::new();
    &ROCKS.get_or_init(|| {
        macro_rules! rocks {
            ($($i:literal),*) => {
                [$(include_bytes!(concat!("../../../assets/models/meadow/rock", $i, "/rock", $i, ".glb")).as_slice()),*]
            };
        }
        rocks!(0,1,2,3,4,5,6,7,8,9).map(|data| {
            let glb = gltf::Gltf::from_slice(data).unwrap();
            glb.nodes().map(|node| {
                let transform = Mat4::from_cols_array_2d(&node.transform().matrix());
                let primitive = node.mesh().unwrap().primitives().next().unwrap();
                let reader = primitive.reader(|_| glb.blob.as_deref());
                let mut lo = Vec3::splat(f32::INFINITY);
                let mut hi = -lo;
                for v in reader.read_positions().unwrap() {
                    let point = transform.transform_point3(Vec3::from_array(v));
                    lo = lo.min(point);
                    hi = hi.max(point);
                }
                (((lo + hi) * 0.5).with_y(hi.y), (hi - lo) * 0.5)
            }).collect()
        })
    })[variant]
}

impl Scene {
    fn trunk_blocks(&self, from: Vec3, to: Vec3) -> bool {
        self.woodland.get(&cell(to)).is_some_and(|&(center, radius)| {
            let d = center.distance_squared(to.xz());
            d < radius * radius && d <= center.distance_squared(from.xz())
        })
    }

    fn add_foliage(&mut self, top: Vec3, level: i32, radius: f32) {
        let lo = (top.xz() - Vec2::splat(radius)).floor().as_ivec2();
        let hi = (top.xz() + Vec2::splat(radius)).floor().as_ivec2();
        for z in lo.y..=hi.y {
            for x in lo.x..=hi.x {
                self.foliage.entry(ivec2(x, z)).or_default().push((top, level, radius));
            }
        }
    }

    fn touches_foliage(&self, at: Vec3, level: i32) -> bool {
        self.foliage.get(&cell(at)).into_iter().flatten().any(|&(top, floor, radius)| {
            floor == level && at.y < top.y && at.xz().distance_squared(top.xz()) < radius * radius
        })
    }

    pub(crate) fn loot_path(&self,m:&Map,from:Vec3,to:Vec3,player:Option<&Player>)->bool {
        if (from.y-to.y).abs()>1.8 { return false; }
        let start=from+Vec3::Y*1.1;
        let Ok((dir,len))=Dir3::new_and_length(to+Vec3::Y*0.3-start) else { return true };
        let closed=HashSet::new();
        windows::blocker(&self.edges,m,player.map_or(&closed,|p|&p.doors),Ray3d::new(start,dir),len-0.03).is_none()
    }

    pub(crate) fn build(t: &Town) -> Self {
        let mut scene = Self {
            revision: t.revision,
            ..default()
        };
        let map = &t.map;
        for (i, o) in map.objects.iter().enumerate() {
            if !crate::construction::terrain_access_piece(o)
                && (o.mine_floor != map.view_floor || (o.mine_floor.is_some() && o.kind == "Floor"))
            { continue; }
            let frame = map.frame(o);
            let center = frame.transform_point(o.center());
            let inverse = frame.rotation.inverse();
            let level = o.level;
            if o.kind == "Floor" {
                scene.floors.push((i, frame, map.base(o) + 0.12));
                for (side, n) in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X]
                    .into_iter()
                    .enumerate()
                {
                    if crate::construction::rail(map, o, side) {
                        scene.blocks.push(Block {
                            center: frame.transform_point(o.center() + n * 0.46),
                            inverse,
                            level,
                            half: if side % 2 == 0 {
                                vec2(0.5, 0.05)
                            } else {
                                vec2(0.05, 0.5)
                            },
                            opaque: false,
                            door: None,
                        });
                    }
                }
                continue;
            }
            if home(o) {
                scene.floors.push((i, frame, map.base(o) + 0.12));
                town_buildings::barriers(map, o, |p, side, fixture, feature| {
                    if feature == "Door" && level == 0 {
                        scene.door_steps.extend(town_buildings::door_steps(map, o, p, side, fixture));
                    }
                    let normal = [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X][side];
                    let tangent = vec3(normal.z.abs(), 0., normal.x.abs());
                    let origin = vec3(p.x as f32 + 0.5, 0., p.y as f32 + 0.5) + normal * 0.5;
                    let mut segment = |offset: f32, width: f32, door| {
                        scene.blocks.push(Block {
                            center: frame.transform_point(origin + tangent * offset),
                            inverse,
                            level,
                            half: if side % 2 == 0 {
                                vec2(width * 0.5, 0.09)
                            } else {
                                vec2(0.09, width * 0.5)
                            },
                            opaque: width < 1.
                                || !(matches!(feature, "Window" | "Casement")
                                    || (feature == "Curtains" && map.window_open(o, p, side))),
                            door,
                        })
                    };
                    if feature == "HalfWall" {
                        segment(0.25, 0.5, None);
                        return;
                    }
                    let shifted = fixture.is_some_and(|f| f.half != [false; 2]);
                    if !matches!(feature, "Gap" | "HalfWall") {
                        let local = origin + tangent * if shifted { 0.5 } else { 0. };
                        scene.edges.push(windows::Edge {
                            room: i,
                            key: (o.group, level, p, side),
                            center: frame.transform_point(local.with_y(map.base(o))),
                            normal: frame.rotation * normal,
                            kind: match feature {
                                "Window" | "Casement" | "Curtains" => windows::Kind::Pane,
                                "Door" => windows::Kind::Entry,
                                "Opening" => windows::Kind::Passage,
                                _ => windows::Kind::Solid,
                            },
                        });
                    }
                    if shifted {
                        segment(-0.25, 0.5, None);
                    }
                    if !matches!(feature, "Opening" | "Gap") {
                        segment(
                            if shifted { 0.5 } else { 0. },
                            1.,
                            (feature == "Door").then_some((o.group, level, p, side)),
                        );
                    }
                });
                // The renderer replaces two straight edges with one curved panel.
                for &(offset, side, shape) in &o.corners {
                    let p = o.pos() + IVec2::from_array(offset);
                    if shape == 0 || !o.exposed_corner(p, side) {
                        continue;
                    }
                    let turn = Quat::from_rotation_y(side as f32 * std::f32::consts::FRAC_PI_2);
                    scene.blocks.push(Block {
                        center: frame.transform_point(
                            vec3(p.x as f32 + 0.5, 0., p.y as f32 + 0.5)
                                + turn * vec3(0.25, 0., 0.25),
                        ),
                        inverse: Quat::from_rotation_y(-std::f32::consts::FRAC_PI_4)
                            * turn.inverse()
                            * inverse,
                        level,
                        half: vec2(0.71, 0.09),
                        opaque: true,
                        door: None,
                    });
                }
                continue;
            }
            match o.kind.as_str() {
                "Stairs" | "Ladder" => {
                    if let Some(mut link) = crate::construction::access(map, o) {
                        if o.access_top.is_some() && (o.mine_floor.is_none()
                            || crate::construction::terrain_access_visible(map, o))
                        {
                            for tread in link.treads() {
                                scene.boxes.push(Block {
                                    center: frame.transform_point(tread),
                                    inverse,
                                    half: Vec2::splat(0.46),
                                    level,
                                    opaque: false,
                                    door: None,
                                });
                            }
                        }
                        link.foot = frame.transform_point(link.foot);
                        link.head = frame.transform_point(link.head);
                        scene.links.push(link);
                    }
                }
                "Rock" => {
                    let variant = (town_land::scatter(o.x, o.z) % 10) as usize;
                    let scale = town_land::natural_scale(o);
                    let rot = frame.rotation * Quat::from_rotation_y(
                        o.yaw as f32 * std::f32::consts::FRAC_PI_2);
                    let base = center.with_y(town_land::placement_y(map, o));
                    let parts = scene.rocks.entry(cell(center)).or_default();
                    for &(top, half) in rock_bounds(variant) {
                        parts.push(Block {
                            center: base + rot * (top * scale),
                            inverse: rot.inverse(),
                            half: half.xz() * scale,
                            level,
                            opaque: false,
                            door: None,
                        });
                    }
                }
                k if crate::town_harvest::bush(k) || matches!(k, "Crate" | "Chest" | "Table" | "Mug" | "Bowl") => {
                    // Bounds from forestkit.glb and pixchest.glb, including the chest's X scale.
                    let (height, half) = if crate::town_harvest::bush(&o.kind) {
                        let size = town_land::natural_scale(o);
                        scene.add_foliage(center.with_y(town_land::placement_y(map, o) + 0.65 * size),
                            level, BODY_RADIUS + 0.32 * size);
                        continue;
                    } else if matches!(o.kind.as_str(), "Mug" | "Bowl") {
                        (0.16, Vec2::splat(if o.kind == "Mug" { 0.08 } else { 0.15 }))
                    } else if o.kind == "Table" {
                        // Keep the walking footprint and use the tabletop height for landing.
                        let half = vec2(o.w as f32, o.d as f32) * 0.4;
                        (0.8, if o.yaw % 2 == 0 { half } else { half.yx() })
                    } else if o.kind == "Crate" {
                        (0.8, Vec2::splat(0.425))
                    } else {
                        (0.90304, vec2(0.483, 0.436))
                    };
                    scene.boxes.push(Block {
                        center: center.with_y(town_land::placement_y(map, o) + height),
                        inverse: Quat::from_rotation_y(-o.yaw as f32 * std::f32::consts::FRAC_PI_2)
                            * inverse,
                        level,
                        half,
                        opaque: false,
                        door: None,
                    });
                }
                k if town_land::craft_fixture_collider(k).is_some() => {
                    let (height, half) = town_land::craft_fixture_collider(&o.kind).unwrap();
                    scene.boxes.push(Block {
                        center: center.with_y(town_land::placement_y(map, o) + height),
                        inverse: Quat::from_rotation_y(-o.yaw as f32 * std::f32::consts::FRAC_PI_2)
                            * inverse,
                        half,
                        level,
                        opaque: false,
                        door: None,
                    });
                }
                "Grain Grinder" | "Fireplace" | "Firepit" => {
                    let (height, half) = match o.kind.as_str() {
                        "Grain Grinder" => (0.99, vec2(0.375, 0.34)),
                        "Fireplace" => (1.145, vec2(0.49, 0.43)),
                        _ => (0.245, vec2(0.351, 0.259)),
                    };
                    scene.boxes.push(Block {
                        center: center.with_y(town_land::placement_y(map, o) + height),
                        inverse: Quat::from_rotation_y(-o.yaw as f32 * std::f32::consts::FRAC_PI_2)
                            * inverse,
                        half,
                        level,
                        opaque: false,
                        door: None,
                    });
                }
                "Bridge" => {
                    for x in o.x..o.x + o.w {
                        for z in o.z..o.z + o.d {
                            scene.bridges.insert(ivec2(x, z));
                        }
                    }
                }
                "Prison Bars" => scene.blocks.push(Block {
                    center,
                    inverse,
                    level,
                    half: if o.yaw % 2 == 0 { vec2(0.5, 0.11) } else { vec2(0.11, 0.5) },
                    opaque: false,
                    door: None,
                }),
                "Wall" if o.group == 0 => {
                    let normal =
                        Quat::from_rotation_y(o.yaw as f32 * std::f32::consts::FRAC_PI_2) * Vec3::Z;
                    scene.blocks.push(Block {
                        center: center + frame.rotation * normal * 0.5,
                        inverse,
                        level,
                        half: if o.yaw % 2 == 0 {
                            vec2(o.w as f32 * 0.5, 0.09)
                        } else {
                            vec2(0.09, o.d as f32 * 0.5)
                        },
                        opaque: true,
                        door: None,
                    });
                }
                k if fauna::resident(k) || k==fauna::EEL => {},
                "Lily" | "Sedge" | "Flowers" | "Rug" | "Villager" | "Bird" | "Hare" | crate::town_fauna::CAT
                => {}
                "Fence" => {
                    let mut spans = town_land::fence::arms(town_land::palisade::links(map, o));
                    if spans.is_empty() {
                        spans.push(Transform::from_rotation(frame.rotation * Quat::from_rotation_y(
                            o.yaw as f32 * std::f32::consts::FRAC_PI_2)).with_scale(vec3(o.w.max(o.d) as f32,1.,1.)));
                    }
                    for span in spans {
                        scene.blocks.push(Block {
                            center: center + span.translation, inverse: span.rotation.inverse(),
                            level, half: vec2(span.scale.x * 0.5, 0.08), opaque: false, door: None,
                        });
                    }
                }
                "Palisade" if o.w == 1 && o.d == 1 => {
                    let facing = frame.rotation * Quat::from_rotation_y(o.yaw as f32 * std::f32::consts::FRAC_PI_2);
                    let mut spans = town_land::palisade::spans(town_land::palisade::links(map, o), facing);
                    if spans.is_empty() {
                        spans.push(Transform::from_rotation(facing));
                    }
                    for span in spans {
                        scene.blocks.push(Block {
                            center: center + span.translation,
                            inverse: span.rotation.inverse(),
                            level,
                            half: vec2(span.scale.x * 0.5, 0.18),
                            opaque: false,
                            door: None,
                        });
                    }
                }
                "Gate" | "Fence Gate" => {
                    let small = o.kind == "Fence Gate";
                    let rotation = frame.rotation * Quat::from_rotation_y(o.yaw as f32 * std::f32::consts::FRAC_PI_2);
                    let key = crate::town_light::gate_key(o);
                    scene.edges.push(windows::Edge {
                        room: i, key, center: center.with_y(town_land::placement_y(map, o)),
                        normal: rotation * Vec3::Z, kind: windows::Kind::Entry,
                    });
                    for side in [-1., 1.] {
                        scene.blocks.push(Block {
                            center: center + rotation * Vec3::X * (side * if small { 0.45 } else { 1.25 }),
                            inverse: rotation.inverse(), level, half: if small { vec2(0.05,0.07) } else { vec2(0.25, 0.48) },
                            opaque: true, door: None,
                        });
                    }
                    scene.blocks.push(Block {
                        center, inverse: rotation.inverse(), level, half: if small { vec2(0.4,0.06) } else { vec2(1., 0.09) },
                        opaque: true, door: Some(key),
                    });
                }
                name if fixture(name) => {}
                _ if crate::town_harvest::tree(o) => {
                    let size = town_land::natural_scale(o);
                    scene.add_foliage(center.with_y(town_land::placement_y(map, o) + 2.5 * size),
                        level, BODY_RADIUS + 0.8 * size);
                    // The fixed forest uses a tile index for its thousands of trunks.
                    scene.trunks.push((center, level, 0.14 * size));
                }
                _ => scene.blocks.push(Block {
                    center,
                    inverse,
                    level,
                    half: if o.kind == "Lamp" {
                        Vec2::splat(0.12)
                    } else {
                        vec2(o.w as f32, o.d as f32) * 0.4
                    },
                    opaque: false,
                    door: None,
                }),
            }
        }
        scene
    }

    fn level_at(&self, map: &Map, position: Vec3) -> i32 {
        self.floors.iter().filter_map(|&(i, _, _)| {
            let level = map.objects.get(i)?.level;
            let (y, _) = self.surface(map, position, level)?;
            ((y - position.y).abs() < 0.8).then_some(level)
        }).max().unwrap_or(0)
    }

    fn surface(&self, map: &Map, pos: Vec3, level: i32) -> Option<(f32, bool)> {
        let (base, water) = self.floor_surface(map, pos, level)?;
        if base < map.tile(cell(pos).x,cell(pos).y).height as f32*0.25-1.1 && !water {
            return Some((base,false));
        }
        // A boot can rest a little past the lip, but the body radius must
        // not leave the player suspended in midair when walking off.
        let mut top = base;
        if let Some(parts) = self.rocks.get(&cell(pos)) {
            for rock in parts {
                if rock.level == level && rock.intersects(pos, 0.08) {
                    top = top.max(rock.center.y);
                }
            }
        }
        for b in &self.boxes {
            if b.level == level && pos.y + 0.001 >= b.center.y && b.intersects(pos, 0.065) {
                top = top.max(b.center.y);
            }
        }
        Some((top, water && top == base))
    }

    // The top tread supports the automatic climb endpoint. The remaining
    // two cells of the 1x3 cutout are open to the floor below.
    fn stair_gap(&self, pos: Vec3, level: i32) -> bool {
        self.links.iter().any(|link| {
            if level <= link.lower || level > link.upper {
                return false;
            }
            let run = (link.foot - link.head).xz();
            let axis = run.normalize_or_zero();
            let offset = (pos - link.head).xz();
            let start = if level == link.upper { 0.5 } else { -0.5 };
            (start..run.length() + 0.5).contains(&offset.dot(axis))
                && offset.perp_dot(axis).abs() < 0.5
                && axis != Vec2::ZERO
        })
    }

    fn floor_surface(&self, map: &Map, pos: Vec3, level: i32) -> Option<(f32, bool)> {
        let p = cell(pos);
        if !map.inside(p) {
            return None;
        }
        if level==0 {
            let t=map.tile(p.x,p.y);
            if let Some(h)=t.floors().find(|&h| (pos.y-h as f32*0.25).abs()<1.1) {
                return Some((h as f32*0.25,false));
            }
        }
        for &(i, frame, base) in &self.floors {
            let o = &map.objects[i];
            if o.level == level
                && o.contains(cell(frame.rotation.inverse() * (pos - frame.translation)))
            {
                return Some((base, false));
            }
        }
        if level != 0 {
            return None;
        }
        let tile = map.tile(p.x, p.y);
        let y = tile.height as f32 * 0.25;
        if let Some(top) = self.door_steps.iter().filter(|step| step.contains(pos))
            .map(|step| step.center.y).reduce(f32::max)
            && top > y {
            return Some((top, false));
        }
        if self.bridges.contains(&p) {
            return Some((y + 0.12, false));
        }
        Some((
            (y - map.water_depth(p) as f32 * 0.25).max(y - 1.02),
            tile.kind == "Water",
        ))
    }
}

pub(super) fn enter(t: &mut Town, e: &mut Edit) {
    if e.watch || t.editor_only { return; }
    if fauna::awaken(&mut t.map){t.revision+=1;}
    let Some(index) = t
        .selected
        .filter(|&i| t.map.objects.get(i).is_some_and(|o| o.kind == "Villager" && o.resident() && !o.dead()))
    else {
        t.notice = "Select a villager to take control".into();
        return;
    };
    let o = &t.map.objects[index];
    if o.dead() {
        t.notice = "This villager has died".into();
        return;
    }
    let scene = Scene::build(t);
    let mut position = visual_frame(t, o).transform_point(o.center() + Vec3::Y * t.map.base(o));
    let mut heading = o.yaw as f32 * std::f32::consts::FRAC_PI_2;
    if let Some(person) = &o.person {
        position = person.position;
        heading = person.heading;
    }
    let level = scene.level_at(&t.map, position);
    // Keep the live transform. Normal movement handles gravity and existing overlaps.
    if scene.surface(&t.map, position, level).is_none() {
        return;
    }
    // Hand authority over immediately, including when the simulation is paused.
    if let Some(person) = t.map.objects[index].person.as_mut() {
        person.cancel();
        person.controlled = true;
        person.care.resting = false;
        person.care.carried = false;
    }
    e.player = Some(Player {
        index,
        position,
        heading,
        level,
        scene,
        previous: (e.target_zoom, e.pitch, t.cut, e.plan),
        entry: Some(EntryCamera {
            focus: e.focus,
            zoom: e.zoom,
            pitch: e.pitch,
            elapsed: 0.,
        }),
        velocity: Vec3::ZERO,
        swim: 0.,
        stamina: 1.,
        speed: 0.,
        brush: 0., movement_held: false, rod_cancelled: false,
        distance: 0.,
        run: 0.,
        crouch: 0.,
        spring: 0.,
        box_jump: false,
        swing: 0.,
        guard: 0.,
        swing_weapon: 3,
        chain: default(),
        bearing: 0.,
        swing_slope: 0.,
        air: 0.,
        landing: 0.,
        lead: 1.,
        rise: 0.,
        prompt: String::new(),
        draw: None,
        pickup_left: 0.,
        dressing: None,
        feedback: None,
        pane: default(),
        cursor: default(),
        shot: None,
        doors: default(),
        sight: default(),
        climb: None,
        mining_target: None,
        mining_progress: 0.,
    });
    e.target_zoom = (e.zoom * 0.8).clamp(4., 9.);
    e.plan = false;
    e.anchor = Vec2::ZERO;
    e.multi.clear();
    e.library_drag = false;
    e.stroke = None;
    t.tool = "Select".into();
    t.map.colony.open = false;
    t.notice.clear();
}

pub(super) fn leave(t: &mut Town, e: &mut Edit) {
    e.delivery = None;
    let Some(mut p) = e.player.take() else {
        return;
    };
    fauna::dismount(&mut t.map, &mut p.position);
    t.exterior.clear();
    t.peel = None;
    // The simulation resumes walking immediately. Never return a villager
    // suspended over a floor or partway between storeys.
    if p.scene.revision != t.revision {
        p.scene = Scene::build(t);
    }
    let mut landing = p.position;
    if let Some(link) = &p.climb {
        landing = link.to;
    } else if let Some((y, _)) = p.scene.surface(&t.map, landing, p.level) {
        landing.y = y;
    }
    if let Some(person) = t
        .map
        .objects
        .get_mut(p.index)
        .and_then(|o| o.person.as_mut())
    {
        person.cancel();
        person.controlled = false;
        person.position = landing;
        person.heading = p.heading;
    }
    (e.target_zoom, e.pitch, t.cut, e.plan) = p.previous;
    t.items_open = false;
    t.map.colony.open = false;
    e.dirty = true;
    t.revision += 1;
}

impl Player {
    pub(super) fn entering(&self)->bool { self.entry.is_some() }

    // Use the traced sight cone, excluding the short awareness radius behind
    // the player. A ray must reach the interior, not just touch the facade.
    fn sees_interior(&self, o: &Object, local: Vec2, inv: Quat) -> bool {
        let inset = Vec2::splat(0.2);
        let size = vec2(o.w as f32, o.d as f32);
        let nearest = local.distance(local.clamp(inset, size - inset));
        let forward = vec2(self.heading.sin(), self.heading.cos());
        for i in 0..512 {
            let end = self.sight.rays[i / 4][i % 4];
            if end < nearest {
                continue;
            }
            let angle = i as f32 * std::f32::consts::TAU / 512.;
            let dir = vec3(angle.sin(), 0., angle.cos());
            if dir.xz().dot(forward) <= 0.42 {
                continue;
            }
            let mut v = (inv * dir).xz();
            for j in 0..2 {
                if v[j].abs() < 0.000001 {
                    v[j] = 0.000001;
                }
            }
            let a = (inset - local) / v;
            let b = (size - inset - local) / v;
            let mut d = a.min(b).max_element().max(0.);
            let stop = a.max(b).min_element().min(end);
            while d <= stop {
                let p = local + v * d;
                if o.contains(o.pos() + p.floor().as_ivec2()) {
                    return true;
                }
                d += 0.2;
            }
        }
        false
    }

    pub(crate) fn follow_crafter(&mut self, map: &Map, p: &crate::town_colony::Person) {
        self.position = p.position;
        self.heading = p.heading;
        self.distance = p.distance;
        self.level = self.scene.level_at(map, p.position);
    }

    fn cuts(&self, t: &Town, pitch: f32) -> (i32, Vec<usize>, Vec<usize>) {
        let level = self
            .climb
            .as_ref()
            .map_or(self.level, |c| self.level.max(c.level));
        let mut ids = Vec::new();
        let mut exterior = Vec::new();
        let eye = Quat::from_rotation_y(t.yaw) * Vec3::Z;
        for &(i, frame, floor) in &self.scene.floors {
            let o = &t.map.objects[i];
            if !home(o) || o.level < level {
                continue;
            }
            let inv = frame.rotation.inverse();
            let origin = inv * (self.position - frame.translation);
            let local = origin.xz() - o.pos().as_vec2();
            let size = vec2(o.w as f32, o.d as f32);
            // Only peel a nearby facade. Distant windows still pass sight rays.
            if local.distance(local.clamp(Vec2::ZERO, size)) > 2. {
                continue;
            }
            // A bounding rectangle can include a courtyard or a missing wing.
            let here = local.floor().as_ivec2();
            if !(-3..=2).any(|z| (-3..=2).any(|x| {
                let at = here + ivec2(x, z);
                let lo = at.as_vec2();
                o.contains(o.pos() + at) && local.distance_squared(local.clamp(lo, lo + Vec2::ONE)) <= 4.
            })) {
                continue;
            }
            // Keep the sill visible through the tuck. Switch the cutaway when
            // the boots reach the inside, rather than halfway through the pose.
            if let Some(link) = &self.climb
                && let Some((center, _)) = link.vault
                && o.level == self.level
                && (center.y - floor).abs() < 0.4
            {
                let contains = |p: Vec3| o.contains(cell(inv * (p - frame.translation)));
                let entering = contains(link.to);
                if entering != contains(link.from) {
                    ids.push(i);
                    if (entering && link.progress < 0.76) || (!entering && link.progress > 0.11) {
                        exterior.push(i);
                    }
                    continue;
                }
            }
            let inside = o.contains(cell(origin));
            let head = self.position.y + 1.45;
            let slope = pitch.tan();
            let delta = inv * eye;
            let depth = o.w.min(o.d) as f32 + 0.52;
            let top = floor + o.ceiling_height();
            let rise = (depth * 0.62).min(4.6);
            let mut d = ((floor - head) / slope).max(0.);
            let mut blocked = false;
            while !inside && head + d * slope <= top + rise {
                let at = cell(origin + delta * d);
                if o.contains(at) {
                    let h = if matches!(o.roof_at(at), 0 | 4 | 5) {
                        if o.hip(at) {
                            rise
                        } else {
                            (depth * 0.4).min(4.6)
                        }
                    } else {
                        0.
                    };
                    if head + d * slope <= top + h {
                        blocked = true;
                        break;
                    }
                }
                d += 0.25;
            }
            if inside || blocked || (o.level == self.level && self.sees_interior(o, local, inv)) {
                ids.push(i);
            }
        }
        // Propagate through the vertical footprint, never through the whole map.
        let bases = ids.clone();
        for (i, o) in t.map.objects.iter().enumerate() {
            if o.level <= level && o.kind != "Stove" {
                continue;
            }
            if bases.iter().any(|&j| {
                let base = &t.map.objects[j];
                (o.group != 0 && o.group == base.group) || t.map.intersects(base, o)
            }) {
                ids.push(i);
            }
        }
        ids.sort_unstable();
        ids.dedup();
        (level, ids, exterior)
    }

    // Footing uses the center. Keep the body clear of vertical banks even
    // when falling beside a lip or taking control already against a wall.
    fn clear_banks(&mut self, map: &Map, reach: f32) {
        if self.level != 0 {
            return;
        }
        let here = cell(self.position);
        // Resolve faces before corners so seams in a straight wall cannot
        // deflect the player along the wall.
        for (x, z) in [
            (-1, 0), (1, 0), (0, -1), (0, 1),
            (-1, -1), (1, -1), (-1, 1), (1, 1),
        ] {
            let tile = here + ivec2(x, z);
            let min = tile.as_vec2();
            let center = self.position.xz();
            let nearest = center.clamp(min, min + Vec2::ONE);
            let delta = center - nearest;
            if delta.length_squared() >= BODY_RADIUS * BODY_RADIUS {
                continue;
            }
            // Probe the near edge of a tread. The tile center may be two
            // risers above the actual point of contact.
            let edge = nearest - delta.normalize_or_zero() * 0.002;
            let touch = vec3(edge.x, self.position.y, edge.y);
            let sample = if self.scene.door_steps.iter().any(|s| s.contains(touch)) {
                edge
            } else { min + 0.5 };
            let probe = vec3(sample.x, self.position.y, sample.y);
            if self.scene.floor_surface(map, probe, 0).is_some_and(|(y, _)| y <= reach) {
                continue;
            }
            let normal = delta.try_normalize().unwrap_or_else(|| -vec2(x as f32, z as f32).normalize());
            let corrected = nearest + normal * BODY_RADIUS;
            let pos = vec3(corrected.x, self.position.y, corrected.y);
            if !self.blocked(pos, 0) {
                self.position = pos;
            }
        }
    }

    pub(crate) fn in_brush(&self, at: Vec3) -> bool {
        self.scene.touches_foliage(at, 0)
    }

    pub(crate) fn contestant_line(&self,from:Vec3,to:Vec3)->bool {
        let steps=(from.distance(to)*3.).ceil() as usize;
        (1..steps).all(|i|self.contestant_clear(from,from.lerp(to,i as f32/steps as f32)))
    }
    pub(crate) fn contestant_clear(&self, from:Vec3, to:Vec3)->bool {
        !self.scene.trunk_blocks(from, to) && !self.scene.blocks.iter().chain(self.scene.boxes.iter()).any(|b| b.level==0 && b.contains(to) && b.clearance(to)<=b.clearance(from))
    }
    fn blocked(&self, pos: Vec3, level: i32) -> bool {
        // Tile routes can leave a villager inside a manual collider. Only allow
        // steps that reduce that overlap, checking each obstacle independently.
        if level == 0 && self.scene.trunk_blocks(self.position, pos) {return true;}
        if self.scene.trunks.iter().any(|&(center, floor, radius)| {
            let d = pos.xz().distance_squared(center.xz());
            floor == level && d < (BODY_RADIUS + radius).powi(2)
                && (level != self.level || d <= self.position.xz().distance_squared(center.xz()))
        }) {
            return true;
        }
        let blocks = |b: &Block| {
            b.level == level
                && b.contains(pos)
                && (level != self.level || b.clearance(pos) <= b.clearance(self.position))
        };
        self.scene
            .boxes
            .iter()
            .any(|b| pos.y + 0.001 < b.center.y && blocks(b))
            || self
                .scene
                .blocks
                .iter()
                .any(|b| {
                    let Some(key) = b.door.filter(|key| self.doors.contains(key)) else {
                        return blocks(b);
                    };
                    if key.3 == crate::town_light::FENCE_GATE {
                        return blocks(&Block {
                            center: b.center + b.inverse.inverse() * vec3(-0.375,0.,0.395),
                            half: vec2(0.07,0.395), ..*b
                        });
                    }
                    // Open gate leaves rest along the two jambs on the local +Z side.
                    key.3 == usize::MAX && [-1., 1.].into_iter().any(|side| {
                        blocks(&Block {
                            center: b.center + b.inverse.inverse() * vec3(side * 0.975, 0., 0.5),
                            half: vec2(0.09, 0.5),
                            ..*b
                        })
                    })
                })
    }

    fn interact(&mut self, t: &mut Town, use_key: bool, focus: interaction::Target) {
        self.prompt.clear();
        let door = self
            .scene
            .blocks
            .iter()
            .filter(|b| {
                b.level == self.level
                    && b.door
                        .is_some_and(|d| focus == interaction::Target::Door(d))
                    && b.center.xz().distance(self.position.xz()) < 1.6
            })
            .min_by_key(|b| (b.center.xz().distance(self.position.xz()) * 100.) as i32);
        let mut best = door.map_or(1.6, |b| b.center.xz().distance(self.position.xz()));
        let mut target = None;
        for (i, &link) in self.scene.links.iter().enumerate() {
            if focus != interaction::Target::Link(i) {
                continue;
            }
            let Some(up) = link.going_up(self.position, self.level) else { continue; };
            let (from, mut to, next) = if up {
                (link.foot, link.head, link.upper)
            } else {
                (link.head, link.foot, link.lower)
            };
            let dist = from.xz().distance(self.position.xz());
            if dist > best {
                continue;
            }
            if (1..=8).any(|k| self.blocked(self.position.lerp(from, k as f32 / 8.), self.level)) {
                continue;
            }
            let Some((height, _)) = self.scene.surface(&t.map, to, next) else {
                continue;
            };
            if self.blocked(to, next) {
                continue;
            }
            to.y = height;
            target = Some((to, next, link.corner(), link.lower == link.upper));
            best = dist;
        }
        if let Some((to, level, corner, terrain)) = target {
            self.prompt = if to.y > self.position.y {
                "E  Climb up"
            } else {
                "E  Climb down"
            }
            .into();
            if use_key {
                self.climb = Some(Climb {
                    from: self.position,
                    to,
                    level,
                    progress: 0.,
                    vault: None,
                    corner,
                    terrain,
                });
                self.velocity = Vec3::ZERO;
            }
        } else if let Some(b) = door {
            let d = b.door.unwrap();
            let open = self.doors.contains(&d);
            self.prompt = if d.3 >= crate::town_light::FENCE_GATE {
                if open { "E  Close gate" } else { "E  Open gate" }
            } else if open {
                "E  Close door"
            } else {
                "E  Open door"
            }
            .into();
            if use_key && !(open && b.contains(self.position)) {
                if open {
                    self.doors.remove(&d);
                } else {
                    let delta = b.center - self.position;
                    self.heading = delta.x.atan2(delta.z);
                    self.doors.insert(d);
                }
                t.revision += 1;
                self.scene.revision = t.revision;
            }
        }
    }

    pub(crate) fn drop_tile(&self, m: &Map, ray: Ray3d) -> Option<Vec3> {
        if ray.direction.y >= -0.0001 { return None; }
        let mut cell = ground(m, ray);
        if self.level > 0 {
            cell = plane(ray, self.position.y).xz().floor().as_ivec2();
        }
        if !m.inside(cell) { return None; }
        let p = vec3(cell.x as f32 + 0.5, self.position.y, cell.y as f32 + 0.5);
        let (y, water) = self.scene.floor_surface(m, p, self.level)
            .or_else(|| self.scene.floor_surface(m, p, 0))?;
        (!water).then_some(p.with_y(y + 0.015))
    }

    pub(crate) fn can_place_from(&self, m: &Map, from: Vec3, target: Vec3) -> bool {
        from.xz().distance_squared(target.xz()) <= 9.
            && self.scene.loot_path(m, from, target, Some(self))
    }

    pub(crate) fn sleeping(&self, map: &Map) -> bool {
        map.objects
            .get(self.index)
            .and_then(|o| o.person.as_ref())
            .is_some_and(|p| p.player_sleeping())
    }

    fn walk_onto_stairs(&mut self, t: &Town, dir: Vec3) {
        if self.climb.is_some() || self.velocity.y.abs() > 0.01 || dir == Vec3::ZERO {
            return;
        }
        for link in &self.scene.links {
            if link.ladder { continue; }
            let Some(up) = link.going_up(self.position, self.level) else { continue; };
            let (from, mut to, level) = if up {
                (link.foot, link.head, link.upper)
            } else {
                (link.head, link.foot, link.lower)
            };
            let axis = (to - from).with_y(0.).normalize_or_zero();
            let offset = (self.position - from).with_y(0.);
            if dir.dot(axis) < 0.6
                || offset.dot(axis).abs() > 0.55
                || offset.cross(axis).length() > 0.48
            {
                continue;
            }
            let Some((height, _)) = self.scene.surface(&t.map, to, level) else {
                continue;
            };
            if self.blocked(to, level)
                || (1..=8)
                    .any(|i| self.blocked(self.position.lerp(from, i as f32 / 8.), self.level))
            {
                continue;
            }
            to.y = height;
            self.climb = Some(Climb {
                from: self.position,
                to,
                level,
                progress: 0.,
                vault: None,
                corner: link.corner(),
                terrain: link.lower == link.upper,
            });
            self.velocity = Vec3::ZERO;
            break;
        }
    }

    fn step(&mut self, t: &Town, dir: Vec3, run: bool, jump: bool, dt: f32, others: &[Vec3]) {
        self.movement_held = dir != Vec3::ZERO;
        self.landing = (self.landing - dt).max(0.);
        if !jump
            && self.spring == 0.
            && self.air == 0.
            && !self.scene.stair_gap(self.position, self.level)
        {
            self.walk_onto_stairs(t, dir);
        }
        if let Some(link) = &mut self.climb {
            let rise = (link.to.y - link.from.y).abs();
            let duration = if link.vault.is_some() { 1. } else { (rise / LEVEL).max(1.) };
            link.progress = (link.progress + dt * 1.2 / duration).min(1.);
            self.position = if let Some((sill, forward)) = link.vault {
                let u = link.progress;
                let ease = |x: f32| {
                    let x = x.clamp(0., 1.);
                    x * x * (3. - 2. * x)
                };
                let takeoff = sill - forward * 0.49;
                let exit = sill + forward * 0.51;
                let mut pos = if u < 0.20 {
                    link.from.lerp(takeoff.with_y(link.from.y), ease(u / 0.20))
                } else if u < 0.80 {
                    takeoff.lerp(exit, (u - 0.20) / 0.60)
                } else {
                    exit.lerp(link.to, ease((u - 0.80) / 0.20))
                };
                let lift = ease((u - 0.19) / 0.23) * (1. - ease((u - 0.68) / 0.22));
                pos.y = link
                    .from
                    .y
                    .lerp(link.to.y, ease(u))
                    .lerp(sill.y + 0.70, lift);
                pos
            } else if let Some(corner) = link.corner {
                let first = link.from.distance(corner);
                let second = corner.distance(link.to);
                let distance = link.progress * (first + second);
                if distance < first {
                    link.from.lerp(corner, distance / first)
                } else {
                    corner.lerp(link.to, (distance - first) / second.max(0.001))
                }
            } else {
                link.from.lerp(link.to, link.progress)
            };
            if link.progress == 1. {
                self.level = link.level;
                self.climb = None;
            }
            return;
        }
        let Some((base, water)) = self.scene.surface(&t.map, self.position, self.level) else {
            return;
        };
        let p = cell(self.position);
        let surface = t.map.tile(p.x, p.y).height as f32 * 0.25;
        let wet = water && self.position.y <= surface;
        let deep = wet && surface - base >= 1.;
        self.swim += (deep as u8 as f32 - self.swim) * (1. - (-10. * dt).exp());
        let previous = self.position;
        let grounded = self.position.y <= base + 0.001 && self.velocity.y <= 0.;
        // A jump pressed on solid ground stays committed if the wind-up
        // carries us over the rim. New jumps still require ground contact.
        if wet || self.climb.is_some() {
            self.spring = 0.;
        }
        if jump && grounded && !wet && self.spring == 0. {
            self.spring = 0.12;
        }
        let launch = self.spring > 0. && self.spring <= dt + 0.00001;
        self.spring = if launch {
            0.
        } else {
            (self.spring - dt).max(0.)
        };
        if launch {
            self.box_jump = false;
            self.velocity.y = 5.15;
            let forward = dir.normalize_or_zero();
            if forward != Vec3::ZERO {
                // Use the same clearance as a box jump for the first dry bank ahead.
                if self.level == 0 {
                    for i in 1..=5 {
                        let ahead = self.position + forward * (i as f32 * 0.2);
                        let Some((y, false)) = self.scene.surface(&t.map, ahead, 0) else {
                            break;
                        };
                        let lift = y - self.position.y;
                        // Give a walking jump enough airtime for a diagonal tile gap.
                        if lift < -0.26 {
                            self.velocity.y = 6.6;
                            break;
                        }
                        if lift > 0.61 {
                            if lift <= 1. {
                                self.velocity.y = (2. * 19. * (lift + 0.16)).sqrt();
                            }
                            break;
                        }
                    }
                }
                for b in &self.scene.boxes {
                    let lift = b.center.y - self.position.y;
                    if b.level == self.level
                        && (0.61..=1.03).contains(&lift)
                        && (1..=5)
                            .any(|i| b.intersects(self.position + forward * (i as f32 * 0.2), 0.06))
                    {
                        self.box_jump = true;
                        self.velocity.y = (2. * 19. * (lift + 0.16)).sqrt();
                        break;
                    }
                }
            }
            self.landing = 0.;
            self.lead = if self.distance.fract() < 0.5 { 1. } else { -1. };
        }
        let speed = if wet {
            if deep {
                1. + 0.85 * (self.stamina * 4.).min(1.)
            } else {
                2.1
            }
        } else if self.crouch > 0.05 {
            2.85 - 1.54 * self.crouch
        } else if run && self.draw.is_none() {
            5.1
        } else {
            2.85
        };
        // Match the pace of a raised guard from the start of the draw.
        let speed = if self.draw.is_some() && !deep { speed * 0.58 } else { speed };
        // Overlapping bushes and canopies impose a single movement penalty.
        let in_foliage = self.scene.touches_foliage(self.position, self.level);
        let speed = if in_foliage { speed * 0.5 } else { speed };
        let accel = 1. - (-dt * if grounded { 22. } else { 10. }).exp();
        let reach = (if wet { surface } else { self.position.y })
            + if wet { 0.26 } else if grounded { 0.51 } else { 0.04 };
        for axis in [0, 2] {
            let current = self.velocity[axis];
            self.velocity[axis] = current + (dir[axis] * speed - current) * accel;
            if self.velocity[axis].abs() < 0.001 {
                continue;
            }
            let mut next = self.position;
            next[axis] += self.velocity[axis] * dt;
            if self
                .scene
                .surface(&t.map, next, self.level)
                .is_some_and(|(y, _)| y <= reach)
                && {
                    let cell = t.map.tile(next.x.floor() as i32,next.z.floor() as i32);
                    !cell.floors().any(|h| (next.y-h as f32*0.25).abs()<1.1 && next.y>h as f32*0.25+0.45)
                }
                && !self.blocked(next, self.level)
                && !yard_blocks(&t.map.colony.fauna, self.position, next)
                && !self.scene.hares.iter().any(|h| {
                    next.y < h.y + 0.38 && next.y + 1.6 > h.y
                        && next.xz().distance(h.xz()) < BODY_RADIUS + 0.17
                        && next.xz().distance(h.xz()) < self.position.xz().distance(h.xz())
                })
                && !others.iter().any(|other| {
                    (other.y - next.y).abs() < 1.6
                        && other.xz().distance(next.xz()) < 0.73
                        && other.xz().distance(next.xz()) < other.xz().distance(self.position.xz())
                })
            {
                self.position = next;
            } else {
                self.velocity[axis] = 0.;
            }
        }
        self.clear_banks(&t.map, reach);
        let moving = self.position.xz().distance(previous.xz()) > 0.08 * dt;
        self.stamina = (self.stamina
            + dt * if self.guard>0.1{
                -0.115
            } else if deep {
                if moving { -0.1 } else { 0.09 }
            } else {
                0.2
            })
        .clamp(0., 1.);
        let (mut ground, _) = self
            .scene
            .surface(&t.map, self.position, self.level)
            .unwrap();
        self.velocity.y -= dt * 19.;
        self.position.y += self.velocity.y * dt;
        let cell = t.map.tile(self.position.x.floor() as i32,self.position.z.floor() as i32);
        if ground < cell.height as f32*0.25-1. && !cell.underground.is_empty() && self.position.y > ground + 0.45 {
            self.position.y = ground + 0.45;
            self.velocity.y = self.velocity.y.min(0.);
        }
        // A jump can clear the gap. Switch floors only when feet pass the lip.
        if self.position.y <= ground
            && self.scene.stair_gap(self.position, self.level)
            && let Some((level, below)) = (0..self.level).rev()
                .filter(|&level| !self.scene.stair_gap(self.position, level))
                .find_map(|level| self.scene.surface(&t.map, self.position, level)
                    .map(|(y, _)| (level, y)))
        {
            self.level = level;
            ground = below;
        }
        if wet
            || self.position.y <= ground
            || (grounded && self.velocity.y <= 0. && self.position.y - ground <= 0.27)
        {
            self.velocity.y = 0.;
            self.position.y = ground;
            if self.air > 0.10 && !wet {
                self.landing = 0.24;
            }
            self.air = 0.;
            self.box_jump = false;
        } else {
            self.air += dt;
        }
        if !wet && self.velocity.y <= 0. {
            self.clear_banks(&t.map, self.position.y + 0.51);
        }
        self.rise = self.velocity.y;
    }
}

pub(super) fn walk(
    t: &mut Town,
    e: &mut Edit,
    key: &ButtonInput<KeyCode>,
    dt: f32,
    guard_requested: bool,
    orbit: Vec2,
    scroll: f32,
    aim: Option<Ray3d>,
    picker: &hit::HitTest,
) -> Vec2 {
    use KeyCode::*;
    let dt = dt.min(0.1);
    if e.player
        .as_ref()
        .is_some_and(|p| t.map.objects[p.index].dead())
    {
        leave(t, e);
        t.notice = "This villager has died".into();
        return Vec2::ZERO;
    }
    let p = e.player.as_mut().unwrap();
    // Ease out even when a menu, mount or interaction interrupts a stride.
    let brush_blend = 1. - (-dt * 15.).exp();
    p.brush *= 1. - brush_blend;
    p.pickup_left = (p.pickup_left - dt).max(0.);
    if p.scene.revision != t.revision {
        p.scene = Scene::build(t);
    }
    if p.sleeping(&t.map) {
        if key.just_pressed(KeyE) {
            t.map.objects[p.index].person.as_mut().unwrap().wake();
            p.prompt.clear();
            e.dirty = true;
        }
        return Vec2::ZERO;
    }
    let tending=t.items_open && t.health_walk;
    if t.map.colony.open || (t.items_open && !tending) || t.map.colony.storage.open {
        fauna::halt(&mut t.map);
        if p.landing().is_none() { p.cursor = default(); }
        p.pane = default();
        p.speed = 0.;
        p.velocity.x = 0.;
        p.velocity.z = 0.;
        return Vec2::ZERO;
    }
    if tending && p.search_progress().is_some() { p.cursor = default(); }
    if p.level==0 && !tending && !t.items_open && p.climb.is_none() && p.air==0.
        && (key.just_pressed(KeyCode::PageDown) || key.just_pressed(KeyCode::PageUp)) {
        let at=cell(p.position);
        let tile=t.map.tile(at.x,at.y);
        let h=(p.position.y*4.).round() as i32;
        let down=key.just_pressed(KeyCode::PageDown);
        let next=if down { h-12 } else { h+12 };
        if tile.stairs_from(h.max(next)) && tile.has_floor(next) {
            t.map.view_floor=(next!=tile.height).then_some(next);
            p.position=vec3(at.x as f32+0.5,next as f32*0.25,at.y as f32+0.5);
            p.velocity=Vec3::ZERO;
            t.revision+=1;
            e.dirty=true;
        }
    }
    let was_fishing = p.fishing_pose().is_some();
    let orbit=if tending {Vec2::ZERO}else{orbit};
    let scroll = if tending || p.use_cursor(t, key, scroll, aim, picker, &mut e.dirty, dt) {
        0.
    } else {
        scroll
    };
    if p.sleeping(&t.map) {
        p.velocity = Vec3::ZERO;
        p.speed = 0.;
        p.spring = 0.;
        p.draw = None;
        p.swing = 0.;
        p.chain = default();
        p.feedback = None;
        p.cursor = default();
        p.pane = default();
        e.dirty = true;
        return Vec2::ZERO;
    }
    if orbit != Vec2::ZERO || scroll != 0. {
        p.entry = None;
    }
    t.yaw -= orbit.x * 0.008 * e.bindings.orbit();
    if !was_fishing && p.landing().is_none() && p.search_progress().is_none() && t.map.objects[p.index].person.as_ref().is_some_and(|v| v.equipment.holds_rod()) {
        p.heading -= orbit.x * 0.008 * e.bindings.orbit();
    }
    e.pitch = (e.pitch + orbit.y * 0.006 * e.bindings.orbit()).clamp(0.36, 1.45);
    e.target_zoom = (e.target_zoom * (-scroll * 0.105 * e.bindings.zoom()).exp()).clamp(4., 88.);
    // Keep both ends of the line in view without overwriting the player's zoom.
    let zoom = p.fishing_pose().map_or(e.target_zoom, |(at, _, _)| {
        e.target_zoom.max(4.4 + at.distance(p.position) * 0.91)
    });
    // Pull back with the throw so the splash and first escape burst stay in frame.
    let throw = p.release_toss().map(|(at,age)| {
        let u = ((age - 0.10) / 0.54).clamp(0.,1.);
        (at, age, u*u*(3.-2.*u))
    });
    let zoom = if let Some((at,_,pan)) = throw {
        4. + (1.5 + at.distance(p.position)*0.72)*pan
    } else if p.landing().is_some() { 4. } else { zoom };
    e.zoom += (zoom - e.zoom) * (1. - (-dt * 10.).exp());
    let axis = |a, b| key.pressed(a) as i32 as f32 - key.pressed(b) as i32 as f32;
    let stationary = p.landing().is_some() || was_fishing || p.fishing_pose().is_some() || p.search_progress().is_some();
    if stationary {
        p.velocity = Vec3::ZERO;
        p.movement_held = false;
    }
    let dir = if stationary { Vec3::ZERO } else {
        Quat::from_rotation_y(t.yaw) * vec3(axis(KeyD, KeyA), 0., axis(KeyS, KeyW)).normalize_or_zero()
    };
    let shift = !tending && fauna::galloping(key);
    let others: Vec<_> = t
        .map
        .objects
        .iter()
        .enumerate()
        .filter(|(i, o)| *i != p.index && o.kind == "Villager" && !o.dead())
        .map(|(_, o)| {
            o.person
                .as_ref()
                .map_or_else(|| o.center() + Vec3::Y * t.map.base(o), |a| a.position)
        })
        .collect();
    let load=town_health::fighter(&t.map.objects[p.index]);
    p.scene.hares.clear();
    p.scene.hares.extend(t.map.objects.iter().filter(|o| o.kind == "Hare" && !o.dead())
        .map(|o| o.hop.as_ref().map_or_else(
            || t.map.frame(o).transform_point(o.center()).with_y(town_land::placement_y(&t.map, o)),
            |h| h.position)));
    let dir = e.delivery.as_ref().map_or(dir, |order| order.direction) * load.walk_factor()
        * t.map.objects[p.index].person.as_ref().map_or(1., |person| person.efficiency());
    if let Some((_, age)) = &mut p.feedback {
        *age -= dt;
        if *age <= 0. {
            p.feedback = None;
        }
    }
    if !stationary && !tending && p.climb.is_none()
        && p.air == 0.
        && p.level == 0
        && p.swim < 0.1
        && let Some(message) = fauna::controls(&mut t.map, p.index, &mut p.position, key, shift)
    {
        e.dirty = true;
        p.feedback = Some((message.into(), 1.5));
        p.velocity = Vec3::ZERO;
    }
    if !tending && key.just_pressed(e.bindings.jump) {
        fauna::mounted_jump(&mut t.map);
    }
    if let Some((pos, yaw, speed, prompt)) = fauna::ride(&mut t.map, dir, shift, dt) {
        p.position = pos;
        p.heading = yaw;
        p.speed = speed;
        p.prompt = prompt;
        p.spring = 0.;
        p.crouch = 0.;
        p.draw = None;
        p.swing = 0.;
        p.chain = default();
        p.pane = default();
        p.velocity = Vec3::ZERO;
        p.run = 0.;
        e.focus = e.focus.lerp(pos + Vec3::Y * 1.48, 1. - (-dt * 14.).exp());
        e.dirty = true;
        return Vec2::ZERO;
    }
    let start = p.position;
    let low = !tending && key.pressed(e.bindings.crouch) && p.air == 0. && p.climb.is_none() && p.swim < 0.1;
    p.crouch += (low as u8 as f32 - p.crouch) * (1. - (-dt * 16.).exp());
    let shift = p.sprint_input(shift, guard_requested && p.can_face(t));
    let dir = dir * (1. - 0.42 * p.guard)*load.carry_speed();
    let count = if stationary { 0 } else { (dt * 100.).ceil().max(1.) as usize };
    let mut hard_landing=false;
    for i in 0..count {
        let falling=p.velocity.y < -9. && p.air>0.35;
        let terrain_climb = p.climb.as_ref().is_some_and(|link| link.terrain);
        p.step(
            t,
            dir,
            shift,
            !tending && i == 0 && key.just_pressed(e.bindings.jump),
            dt / count as f32,
            &others,
        );
        if terrain_climb && p.climb.is_none() {
            let at = cell(p.position);
            let floor = t.map.tile(at.x, at.y);
            let height = (p.position.y * 4.).round() as i32;
            let view = floor.underground.contains(&height).then_some(height);
            if view != t.map.view_floor {
                t.map.view_floor = view;
                t.revision += 1;
                p.scene = Scene::build(t);
            }
            e.dirty = true;
        }
        hard_landing |= falling && p.air==0. && p.landing>0. && p.swim==0.;
    }
    if hard_landing {
        let o=&mut t.map.objects[p.index];
        let bone=town_health::Bone{key:town_health::key(o),part:town_health::HINGE+if p.lead<0.{2}else{3}};
        if town_health::melee_hit(o,bone,Vec3::ZERO,20.){
            p.feedback=Some(("Broken shin   H for splint".into(),2.));
        }
        e.dirty=true;
    }
    let delta = (p.position - start).xz();
    p.speed = delta.length() / dt.max(0.001);
    // Reach just ahead of the body so hands meet the foliage on entry.
    if p.speed > MOVING_SPEED && p.air == 0. && p.climb.is_none() && p.swim < 0.1
        && !p.scene.foliage.is_empty()
    {
        let reach = p.position + vec3(delta.x, 0., delta.y).normalize_or_zero() * 0.24;
        if p.scene.touches_foliage(reach, p.level) {
            p.brush += brush_blend;
        }
    }
    // Return travel in gait cycles. Aim resolves the final facing after movement.
    let target = ((p.speed - 2.85) / 2.25).clamp(0., 1.) * (1. - p.swim);
    p.run += (target - p.run) * (1. - (-dt * 15.).exp());
    let stride = delta * crate::pose::gait::cycles(1., p.speed).lerp(1., p.swim);
    // Use actual travel, including sliding along obstacles and coasting to a stop.
    if p.speed > MOVING_SPEED && p.vault_phase().is_none() {
        p.heading = delta.x.atan2(delta.y);
    }
    if start != p.position {
        e.dirty = true;
    }
    if p.swim > 0.5 {
        p.prompt = format!("Swimming   {:.0}% stamina", p.stamina * 100.);
    }
    // Height snaps hard on banks and water beds. Ease the look-at so the
    // camera pans instead of jumping with the feet.
    let mut want = p.position + Vec3::Y * (0.85 + p.swim * 0.52);
    if let Some((at, elapsed, _)) = p.fishing_pose() {
        let pan = ((elapsed - 0.16) / 0.68).clamp(0., 1.);
        want += (at - p.position).with_y(0.) * (0.51 * pan * pan * (3. - 2. * pan));
    }
    if let Some((at,age,pan)) = throw {
        let settle = ((age - 1.08) / 0.27).clamp(0.,1.);
        want += (at - p.position).with_y(0.) * (0.53 * pan * (1.-settle*settle));
    }
    if let Some(link) = &p.climb
        && link.vault.is_some()
    {
        want.y = link.from.y.lerp(link.to.y, link.progress) + 0.85;
    }
    if let Some(entry) = &mut p.entry {
        (e.focus, e.zoom, e.pitch) = entry.advance(dt, want, e.target_zoom);
        if entry.elapsed >= ENTRY_SECONDS {
            p.entry = None;
        }
        return stride;
    }
    let follow = |rate: f32| 1. - (-dt * rate).exp();
    e.focus.x += (want.x - e.focus.x) * follow(18.);
    e.focus.z += (want.z - e.focus.z) * follow(18.);
    e.focus.y += (want.y - e.focus.y) * follow(7.);
    stride
}

#[derive(Component)]
pub(super) struct Shot(archery::Flight, town_health::Key);

impl Player {
    // Used by the isolated town replay to exercise the normal projectile sweep.
    pub(super) fn replay_arrow(&mut self, map: &Map, target: Vec3) {
        self.shot = Some(Shot::aimed(self, map, target, 1.));
    }
}
impl Shot {
    fn aimed(p: &Player, map: &Map, target: Vec3, power: f32) -> Self {
        let start = p.position + Vec3::Y * 1.07;
        let mut f = archery::Flight::new(
            start,
            archery::Target {
                point: target,
                attachment: None,
            },
            power,
        );
        // The arena has a flat zero-height floor. Towns can have multiple floors.
        if power < 1. {
            f.target.point.y = p
                .scene
                .surface(map, f.target.point, p.level)
                .or_else(|| p.scene.surface(map, f.target.point, 0))
                .map_or(p.position.y, |(y, _)| y);
        }
        Self(
            f,
            map.objects
                .get(p.index)
                .map(town_health::key)
                .unwrap_or_default(),
        )
    }
}

#[cfg(test)]
mod guard_tests {
    use super::*;
    #[test]
    fn guard_covers_the_front_and_preserves_rear_damage() {
        assert_eq!(guarded_power(1., 0., 1.), 1.);
        assert_eq!(guarded_power(1., 1., -1.), 1.);
        assert_eq!(guarded_power(1., 1., 0.), 1.);
        assert!((guarded_power(1., 1., 1.) - 0.2).abs() < 0.001);
        assert!(guarded_power(0.5, 0.5, 0.8) < 0.5);
    }
}
pub(crate) fn guarded_power(power: f32, guard: f32, facing: f32) -> f32 {
    if facing >= 0.5 {
        power * (1. - 0.8 * guard.clamp(0., 1.))
    } else {
        power
    }
}

// Project onto a consistent torso-height plane. Buildings passing under
// the pointer should not yank the player's orientation around.
fn facing_cursor(ray: Ray3d, pos: Vec3) -> Option<f32> {
    let d = (pos.y + 0.85 - ray.origin.y) / ray.direction.y;
    if !d.is_finite() || d <= 0. {
        return None;
    }
    let v = ray.get_point(d) - pos;
    (v.xz().length_squared() > 0.01).then(|| v.x.atan2(v.z))
}

impl Player {
    fn can_face(&self, t: &Town) -> bool {
        self.entry.is_none()
            && !t.over_ui
            && !t.items_open
            && !t.map.colony.open
            && !t.map.colony.storage.open
            && self.climb.is_none()
            && self.swim <= 0.4
    }

    pub(super) fn toggle_mining(&mut self, t: &mut Town) {
        if !self.can_face(t) || self.fishing_pose().is_some() || self.landing().is_some() {
            return;
        }
        let active = t.tool != "Plan:Mine";
        t.tool = if active { "Plan:Mine" } else { "Select" }.into();
        let hint = if active { "Hold left-click to mine a block" } else { "Mining stowed" };
        self.feedback = Some((hint.into(), 2.5));
    }

    fn sprint_input(&mut self, shift: bool, guard_requested: bool) -> bool {
        if guard_requested && self.air == 0. {
            return false;
        }
        if shift {
            self.guard = 0.;
        }
        shift
    }

    // Blocking against a wall stops travel, but does not mean the player is idle.
    fn movement_facing(&self) -> bool {
        self.movement_held || self.speed > MOVING_SPEED || self.spring > 0. || self.air > 0.
    }

    pub(super) fn advance_stride(&mut self, stride: Vec2) {
        let length = stride.length();
        let forward = vec2(self.heading.sin(), self.heading.cos());
        // Keep the same foot in contact through reversals. A small dead zone
        // keeps nearly sideways travel from flipping direction each frame.
        let backward = stride.dot(forward) < -0.15 * length && self.swim < 0.4;
        self.distance += if backward { -length } else { length };
        if self.distance < 0. {
            self.distance = self.distance.rem_euclid(1.);
        }
    }

    pub(crate) fn chain_pose(&self) -> Option<(usize, f32, f32)> {
        if !self.chain.active || (self.swing <= 0. && self.chain.carry <= 0.) {
            return None;
        }
        let weight = if self.swing > 0. { 1. } else { crate::pose::ramp(0., 1., self.chain.carry) };
        Some((self.chain.step, self.chain.start, weight))
    }

    fn face_swing(&mut self, target_delta: Option<Vec3>, travel_aim: bool) {
        if travel_aim {
            self.bearing = self.heading;
            self.swing_slope = 0.;
            return;
        }
        if self.swing > 0.45 && self.pane.pending.is_none()
            && let Some(delta) = target_delta
            && delta.is_finite() && delta.xz().length() > 0.08
        {
            self.bearing = delta.x.atan2(delta.z);
            self.swing_slope = (delta.y / delta.xz().length()).clamp(-5., 1.25);
        }
        self.heading = self.bearing;
    }

    fn attack_uses_travel_direction(&self, can_face: bool) -> bool {
        self.movement_facing() && (!can_face || self.spring > 0. || self.air > 0.)
    }

    fn bow_sight(&mut self, ray: Option<Ray3d>, travel_aim: bool) -> Option<Ray3d> {
        if travel_aim {
            return Some(Ray3d::new(
                self.position + Vec3::Y * 1.07,
                Dir3::new(vec3(self.heading.sin(), -0.04, self.heading.cos())).unwrap(),
            ));
        }
        let sight = ray?;
        // Keep facing the pointer even when the picker misses the terrain.
        if let Some(angle) = facing_cursor(sight, self.position) {
            self.heading = angle;
        }
        Some(sight)
    }

    fn update_guard(
        &mut self,
        can_face: bool,
        right: bool,
        attacking: bool,
        ray: Option<Ray3d>,
        dt: f32,
        sprinting: bool,
    ) -> bool {
        let blocking = can_face && right && self.air == 0.;
        if can_face && self.spring == 0. && self.air == 0. && (!sprinting || right)
            && let Some(angle) = ray.and_then(|r| facing_cursor(r, self.position))
        {
            self.heading = angle;
        }
        if blocking {
            self.guard = (self.guard + dt * 10.).clamp(0.25, 1.);
            self.draw = None;
            self.swing = 0.;
            self.chain = default();
            self.pane.pending = None;
        } else if can_face && !attacking {
            self.guard = (self.guard - dt * 12.).max(0.);
        } else {
            self.guard = 0.;
        }
        blocking
    }
}

pub(super) fn aim(
    t: &mut Town,
    e: &mut Edit,
    mouse: &ButtonInput<MouseButton>,
    keys: &ButtonInput<KeyCode>,
    ray: Option<Ray3d>,
    picker: &hit::HitTest,
    globals: &Query<&GlobalTransform>,
    focused: bool,
    dt: f32,
    lines: &mut Gizmos<SelectionLines>,
) {
    let Some(p) = e.player.as_mut() else { return };
    if t.map.objects[p.index].dead(){return;}
    if p.sleeping(&t.map) || fauna::mounted(&t.map, p.index) {
        p.guard = 0.;
        p.mining_target = None;
        p.mining_progress = 0.;
        return;
    }
    if t.tool == "Plan:Mine" {
        use crate::settlement::mining;

        p.guard = 0.;
        p.swing = 0.;
        p.chain = default();
        p.draw = None;
        let hit = ray.filter(|_| focused && p.can_face(t))
            .and_then(|ray| mining::pick_view(&t.map, ray, t.terrain_peel));
        let Some(hit) = hit else {
            p.mining_target = None;
            p.mining_progress = 0.;
            return;
        };
        let order = hit.order;
        let crate::settlement::Kind::Slice(lo, hi) = order.kind else { return; };
        let eye = p.position + Vec3::Y * 1.4;
        let delta = hit.point - eye;
        let distance = delta.length();
        let reachable = distance <= 4.5 && Dir3::new(delta).is_ok_and(|direction| {
            let aim = Ray3d::new(eye, direction);
            let doors = crate::town_light::open_doors(t, Some(p));
            windows::blocker(&p.scene.edges, &t.map, &doors, aim, distance).is_none()
                && picker.town_surface(aim, distance - 0.02, town_health::key(&t.map.objects[p.index]))
                    .is_none_or(|(_, surface, _)| matches!(surface, hit::TownSurface::Ground))
                && mining::pick_physical(&t.map, aim)
                    .is_some_and(|first| first.order.at == order.at
                        && (lo as f32 - 0.01..=hi as f32 + 0.01).contains(&(first.point.y * 4.))
                        && eye.distance(first.point) <= distance + 0.02)
        });
        let allowed = reachable && mining::can_break(&t.map, order);
        let working = allowed && mouse.pressed(MouseButton::Left) && !mouse.pressed(MouseButton::Right);
        if working {
            if p.mining_target != Some(order) {
                p.mining_target = Some(order);
                p.mining_progress = 0.;
            }
            p.mining_progress += dt;
            p.heading = delta.x.atan2(delta.z);
        } else {
            p.mining_target = None;
            p.mining_progress = 0.;
        }
        mining::draw_hover(&t.map, order, allowed, t.terrain_peel, lines);
        if p.mining_progress >= 0.6 && mining::break_block(&mut t.map, order) {
            t.revision += 1;
            e.dirty = true;
            p.mining_progress = 0.;
            p.mining_target = None;
        }
        return;
    }
    p.mining_target = None;
    p.mining_progress = 0.;
    if focused && let Some(at) = p.planting_marker(&t.map) {
        lines.circle(Isometry3d::new(at + Vec3::Y * 0.035, Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
            0.39, Color::srgb_u8(182, 233, 110));
    }
    if p.search_progress().is_some() { p.chain = default(); return; }
    let left = MouseButton::Left;
    let can_face = focused && p.can_face(t);
    if can_face && mouse.just_pressed(left) && !mouse.pressed(MouseButton::Right)
        && let Some(person) = t.map.objects[p.index].person.as_mut()
        && let Some(result) = crate::town_pack::use_supply(person)
    {
        e.dirty |= result.is_ok();
        t.notice = result.unwrap_or_else(String::from);
        return;
    }
    let Some(person) = t.map.objects[p.index].person.as_ref() else {
        return;
    };
    let gear = &person.equipment;
    let held = mouse.pressed(left) || keys.pressed(KeyCode::KeyJ);
    let release = !held && (mouse.just_released(left) || keys.just_released(KeyCode::KeyJ));
    if gear.holds_rod() {
        if focused && let Some((at,valid)) = p.cast_marker() {
            let color = if valid { Color::srgb_u8(255,221,127) } else { Color::srgb_u8(214,106,79) };
            lines.circle(Isometry3d::new(at+Vec3::Y*0.035,Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),0.17,color);
        }
        let idle = p.landing().is_none() && p.fishing_pose().is_none() && !p.rod_cancelled;
        p.update_guard(can_face && idle, mouse.pressed(MouseButton::Right), false, ray, dt,
            p.movement_held && fauna::galloping(keys));
        p.swing = 0.;
        p.chain = default();
        p.draw = None;
        return;
    }
    let weapon = gear.weapon;
    let right = mouse.pressed(MouseButton::Right) && p.stamina>0.08;
    let sprinting = !right
        && fauna::galloping(keys)
        && p.movement_held
        && p.draw.is_none()
        && p.air == 0.;
    if p.update_guard(can_face, right, held, ray, dt, sprinting) {
        return;
    }
    if p.swing_weapon != weapon
        || !focused
        || t.items_open
        || t.map.colony.open
        || t.map.colony.storage.open
        || p.climb.is_some()
        || p.swim > 0.4
    {
        p.swing = 0.;
        p.chain = default();
        p.pane.pending = None;
    }
    if player_melee(weapon)
        && focused
        && !t.items_open
        && !t.map.colony.open
        && !t.map.colony.storage.open
        && p.climb.is_none()
        && p.swim <= 0.4
    {
        p.draw = None;
        let shooter = town_health::key(&t.map.objects[p.index]);
        let origin = p.position + Vec3::Y * (0.98 - 0.19 * p.crouch);
        let combo = matches!(weapon, 0 | inventory::SWORD);
        if !p.chain.active || !can_face {
            p.chain.queued = false;
        } else if p.swing > 0. && p.swing <= MELEE_CONTACT
            && (mouse.just_pressed(left) || keys.just_pressed(KeyCode::KeyJ))
        {
            p.chain.queued = true;
        }
        if (held || p.chain.queued) && !t.over_ui && p.swing <= 0. {
            if combo && p.chain.carry > 0. {
                p.chain.step += 1;
                p.chain.start = crate::pose::ramp(0., 1., p.chain.carry);
                p.chain.carry = 0.;
                p.chain.queued = false;
            } else {
                p.chain = default();
            }
            p.chain.active = combo;
            p.swing = 1.;
            p.swing_weapon = weapon;
            p.bearing = p.heading;
            p.swing_slope = 0.;
        }
        if p.swing <= 0. {
            p.chain.carry = (p.chain.carry - dt / 0.16).max(0.);
        }
        if p.swing > 0. {
            let travel_aim = p.attack_uses_travel_direction(can_face);
            let target = if can_face && !travel_aim && p.swing > 0.45
                && p.pane.pending.is_none() && let Some(r) = ray
            {
                let mut aim = picker
                    .town_surface(r, 250., shooter)
                    .map(|v| v.0)
                    .unwrap_or_else(|| r.get_point((origin.y - r.origin.y) / r.direction.y));
                if let Some((_, d)) = picker.fauna_hit(r)
                    && d < r.origin.distance(aim)
                {
                    aim = r.get_point(d);
                }
                Some(aim - origin)
            } else {
                None
            };
            p.face_swing(target, travel_aim);
            let before = p.swing;
            let force = town_health::fighter(&t.map.objects[p.index]).melee_strength();
            let recovery = 1.;
            p.swing = (before - dt * force * recovery / melee_period(weapon)).max(0.);
            if p.swing <= 0. && p.chain.active && p.chain.step < 2 {
                p.chain.carry = 1.;
            }
            if before > MELEE_CONTACT && p.swing <= MELEE_CONTACT {
                if p.break_at_contact(t, &mut e.dirty) {
                    return;
                }
                // Sample the cutting arc once. Each ray stops at the first solid surface.
                let reach = if weapon==inventory::SPEAR && [-1.,1.].into_iter().any(|side|{
                    let offset=vec3(p.bearing.cos(),0.,-p.bearing.sin())*side*0.65;
                    !p.contestant_clear(p.position,p.position+offset)
                }) {1.34}else{melee_reach(weapon)};
                let mut contact = None;
                let doors = crate::town_light::open_doors(t, Some(p));
                'arc: for &angle in swing_angles(weapon) {
                    for slope in swing_slopes(p.swing_slope) {
                        let yaw = p.bearing + angle;
                        let dir = Dir3::new(vec3(yaw.sin(), slope, yaw.cos())).unwrap();
                        let sweep = Ray3d::new(origin, dir);
                        let hit = picker.town_surface(sweep, reach, shooter);
                        let limit = hit.map_or(reach, |v| origin.distance(v.0));
                        let wall = windows::blocker(&p.scene.edges, &t.map, &doors, sweep, limit);
                        if let Some((_, message)) = crate::town_harvest::impact(
                            t,
                            sweep,
                            wall.unwrap_or(limit),
                            weapon,
                            force,
                        ) {
                            if matches!(weapon,0|inventory::KNIFE|inventory::SPEAR) &&
                                let Some(person)=t.map.objects[p.index].person.as_mut(){
                                person.equipment.work_use(weapon);
                            }
                            p.feedback = Some((message, 1.25));
                            e.dirty = true;
                            return;
                        }
                        if wall.is_some() {
                            continue;
                        }
                        if let Some((_, hit::TownSurface::Container(cell, level, group), _)) = hit
                            && let Some((message, removed)) =
                                crate::town_harvest::hit_container(t, (cell, level, group), weapon)
                        {
                            if let Some(i) = removed {
                                p.index -= usize::from(p.index > i);
                                fauna::reindex(&mut t.map, p.index);
                                e.multi.retain_mut(|j| {
                                    if *j == i { return false; }
                                    *j -= usize::from(*j > i);
                                    true
                                });
                            }
                            p.feedback = Some((message, 1.25));
                            e.dirty = true;
                            return;
                        }
                        if weapon == 0
                            && let Some((_, hit::TownSurface::Vegetation(center, level, group), _)) = hit
                            && let Some(i) = t.map.objects.iter().position(|o| {
                                o.level == level && o.group == group && o.center() == center
                                    && (crate::town_harvest::tree(o) || crate::town_harvest::bush(&o.kind))
                                    && o.harvest.as_ref().is_none_or(|s| s.fall == 0.)
                            })
                        {
                            let message = crate::town_harvest::chop(&mut t.map.objects[i], sweep);
                            if let Some(person)=t.map.objects[p.index].person.as_mut(){
                                person.equipment.work_use(weapon);
                            }
                            p.feedback = Some((message, 1.25));
                            e.dirty = true;
                            return;
                        }
                        if let Some((entry, hit::TownSurface::Actor(bone, id), _)) = hit {
                            contact = Some((entry, bone, id));
                            break 'arc;
                        }
                    }
                }
                if let Some((entry, bone, id)) = contact
                    && let Ok(world) = globals.get(id)
                    && let Some(o) = t.map.objects.iter_mut().find(|o| {
                        (o.kind == "Villager" || crate::town_fauna::creature(o))
                            && town_health::key(o) == bone.key
                            && !o.dead()
                    })
                {
                    let local = world.affine().inverse().transform_point3(entry);
                    let cut = town_health::hit(
                        o,
                        bone,
                        local,
                        force * melee_damage(weapon), town_health::Injury::weapon(weapon,force*melee_damage(weapon)),
                    );
                    if cut && let Some(h) = o.hop.as_mut() {
                        h.hit = 0.84;
                    }
                    let name = o.kind.rsplit('/').next().unwrap_or(&o.kind);
                    p.feedback = Some((
                        if cut {
                            format!("{}   {}   {} HP", if o.undead() {o.person.as_ref().and_then(|p| p.arena_name()).unwrap_or("Zombie")} else {name},town_health::Injury::weapon(weapon,force*melee_damage(weapon)).name(), o.hp())
                        } else {
                            "Armor blocked the strike".into()
                        },
                        0.7,
                    ));
                    e.dirty = true;
                }
            }
        }
        return;
    }
    let travel_aim = p.attack_uses_travel_direction(can_face);
    if !focused
        || t.over_ui
        || t.items_open
        || t.map.colony.open
        || t.map.colony.storage.open
        || p.climb.is_some()
        || gear.weapon != 1
    {
        p.draw = None;
        return;
    }
    let ammo = gear.ammo();
    if ammo == 0 {
        p.draw = None;
        p.prompt.push_str("   Out of arrows");
        return;
    }
    if mouse.just_pressed(left) || keys.just_pressed(KeyCode::KeyJ) {
        p.draw = Some(0.);
    }
    let Some(last) = p.draw else {
        return;
    };
    if !held && !release {
        p.draw = None;
        return;
    }
    let strength = town_health::fighter(&t.map.objects[p.index]).draw_strength();
    let draw_time=0.52;
    let power = (last + if held { dt * strength / draw_time } else { 0. }).min(1.);
    let Some(sight) = p.bow_sight(ray, travel_aim) else {
        p.draw = None;
        return;
    };
    let mut hit = picker.town_surface(
        sight,
        f32::INFINITY,
        town_health::key(&t.map.objects[p.index]),
    );
    if let Some((_, d)) = picker.fauna_hit(sight)
        && hit.is_none_or(|v| d < sight.origin.distance(v.0))
    {
        hit = Some((sight.get_point(d), hit::TownSurface::Scenery, 0.));
    }
    if travel_aim && hit.is_none_or(|v| sight.origin.distance(v.0) > BOW_REACH) {
        hit = Some((sight.get_point(BOW_REACH), hit::TownSurface::Scenery, 0.));
    }
    let Some((target, surface, _)) = hit else {
        if release {
            p.draw = None;
        }
        return;
    };
    let delta = target - p.position;
    if !travel_aim {
        p.heading = delta.x.atan2(delta.z);
    }
    let mut shot = Shot::aimed(p, &t.map, target, power);
    shot.0.power *= strength;
    if power == 1.
        && let hit::TownSurface::Actor(bone, id) = surface
        && let Ok(world) = globals.get(id)
    {
        shot.0.target.attachment = Some((
            id,
            world.affine().inverse().transform_point3(target),
            bone.part,
        ));
    }
    if release {
        p.draw = None;
        if shot.0.target.point != shot.0.start
            && t.map.objects[p.index]
                .person
                .as_mut()
                .unwrap()
                .equipment
                .shoot()
        {
            p.shot = Some(shot);
            e.dirty = true;
        }
    } else {
        p.draw = Some(power);
        p.prompt = format!(
            "Bow   {:.0}%   |   Release to fire   |   {ammo} arrows",
            power * 100.
        );
        let gold = Color::srgb(1., 0.82, 0.36);
        if power >= 1. {
            lines.line(shot.0.start, target, gold);
        } else {
            let length = shot.0.start.distance(shot.0.target.point);
            let mut l = archery::SHAFT;
            while l < length {
                lines.line(
                    shot.0.position(l / length),
                    shot.0.position(((l + 0.09) / length).min(1.)),
                    gold,
                );
                l += 0.22;
            }
        }
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            lines.line(target - axis * 0.045, target + axis * 0.045, gold);
        }
    }
}

pub(super) fn arrows(
    mut c: Commands,
    kit: Res<art::ArrowKit>,
    picker: hit::HitTest,
    mut e: ResMut<Edit>,
    mut t: ResMut<Town>,
    time: Res<Time>,
    globals: Query<&GlobalTransform>,
    mut flying: Query<(Entity, &mut Shot, &mut Transform)>,
) {
    let player_shot = e.player.as_mut().and_then(|p| p.shot.take());
    let defenders = t.map.objects.iter_mut().filter_map(|o| {
        let key = town_health::key(o);
        let p = o.person.as_mut()?;
        let point = p.defense_arrow.take()?;
        let mut flight = archery::Flight::new(p.position + Vec3::Y * 1.07,
            archery::Target { point, attachment: None }, 1.);
        if p.arena_archer() { flight.power = 0.42; }
        Some(Shot(flight, key))
    });
    for shot in player_shot.into_iter().chain(defenders) {
        let root = c
            .spawn((
                TownRoot,
                Transform::from_translation(shot.0.start)
                    .with_rotation(Quat::from_rotation_arc(Vec3::NEG_Z, shot.0.dir)),
                Visibility::Inherited,
                shot,
            ))
            .id();
        kit.place(&mut c, root);
    }
    for (id, mut shot, mut tr) in &mut flying {
        let shooter = shot.1;
        let player_shot = e.player.as_ref().and_then(|p| t.map.objects.get(p.index)).is_some_and(|o| town_health::key(o)==shooter);
        let f = &mut shot.0;
        if let Some((id, at, _)) = f.target.attachment
            && let Ok(world) = globals.get(id)
        {
            f.target.point = world.transform_point(at);
        }
        let (tip, ray, distance) = f.sweep(time.delta_secs());
        let mut contact = picker.town_surface(ray, distance + 0.001, shooter);
        if let Some(player) = e.player.as_ref() {
            let limit = contact.map_or(distance + 0.001, |c| ray.origin.distance(c.0));
            let doors = crate::town_light::open_doors(&t, Some(player));
            if let Some(d) = windows::blocker(&player.scene.edges, &t.map, &doors, ray, limit) {
                contact = Some((ray.get_point(d), hit::TownSurface::Scenery, 0.15));
            }
        }
        let limit = contact.map_or(distance + 0.001, |v| ray.origin.distance(v.0));
        let harvested = crate::town_harvest::impact(&mut t, ray, limit, 1, f.power);
        if let Some((at, message)) = harvested {
            if let Some(p) = e.player.as_mut().filter(|_| player_shot) {
                p.feedback = Some((message, 1.5));
            }
            contact = Some((at, hit::TownSurface::Scenery, 0.));
        }
        f.tip = tip;
        tr.translation = tip - f.dir * archery::SHAFT;
        tr.rotation = Quat::from_rotation_arc(Vec3::NEG_Z, f.dir);
        if contact.is_some() || f.progress >= 1. {
            let (mut entry, surface, thickness) =
                contact.unwrap_or((tip, hit::TownSurface::Ground, 0.));
            let recover=false;
            let mut bounced = matches!(surface, hit::TownSurface::Shield);
            if bounced {
                if player_shot && let Some(p) = e.player.as_mut() {
                    p.feedback = Some(("Shield blocked the arrow".into(), 1.5));
                }
                let cell = entry.xz().floor().as_ivec2();
                if t.map.inside(cell) { entry.y = t.map.tile(cell.x, cell.y).height as f32 * 0.25 + 0.04; }
            }
            if let hit::TownSurface::Actor(bone, parent) = surface
                && let Ok(world) = globals.get(parent)
                && let Some((victim, o)) = t.map.objects.iter_mut().enumerate().find(|(_, o)| {
                    (o.kind == "Villager" || crate::town_fauna::creature(o))
                        && town_health::key(o) == bone.key
                })
            {
                let inv = world.affine().inverse();
                let at = inv.transform_point3(entry);
                let dir = inv.transform_vector3(f.dir).normalize_or(Vec3::NEG_Z);
                let power = e
                    .player
                    .as_ref()
                    .filter(|p| p.index == victim)
                    .map_or(f.power, |p| {
                        let toward = (-f.dir.xz()).normalize_or_zero();
                        let facing = vec2(p.heading.sin(), p.heading.cos()).dot(toward);
                        guarded_power(f.power, p.guard, facing)
                    });
                let stuck = town_health::strike(o, bone, at, dir, power, thickness);
                let released=stuck && recover && o.dead() && town_health::release_hunting_arrow(o,bone.part,at);
                if let Some(p) = e.player.as_mut().filter(|p| player_shot || p.index == victim) {
                    p.feedback = Some((
                        if stuck && power < f.power {
                            format!("Guard softened the hit   {} HP", o.hp())
                        } else if stuck {
                            format!("{}   {}   {} HP", if o.undead() {o.person.as_ref().and_then(|p| p.arena_name()).unwrap_or("Zombie")} else {o.kind.rsplit('/').next().unwrap()}, if power>=0.75 {"Deep wound"} else {"Puncture"}, o.hp())
                        } else {
                            if o.dead() {
                                "No vital signs".into()
                            } else {
                                let fighter = town_health::fighter(o);
                                fighter
                                    .wear_message(1, town_health::joint(bone, at))
                                    .replace(
                                        "Rival",
                                        &o.person.as_ref().map_or("Villager", |v| v.name.as_str()),
                                    )
                            }
                        },
                        1.8,
                    ));
                }
                e.dirty = true;
                if stuck && !released {
                    if let Some(h) = o.hop.as_mut() {
                        h.hit = 0.84;
                    }
                    c.entity(id).despawn();
                    continue;
                }
                bounced = true;
                let floor = o.person.as_ref().map(|p| p.position.y);
                entry.y = floor.unwrap_or_else(|| {
                    t.map
                        .tile(entry.x.floor() as i32, entry.z.floor() as i32)
                        .height as f32
                        * 0.25
                }) + 0.04;
            }
            let depth = archery::surface_depth(f.power, matches!(surface, hit::TownSurface::Scenery | hit::TownSurface::Container(..) | hit::TownSurface::Vegetation(..)));
            t.map.drops.push(town_pack::Drop {
                at: entry.to_array(),
                embedded: (!bounced).then_some(f.dir.extend(depth).to_array()),
                loot: inventory::Loot { fish: None, pack:None,
                    item: inventory::ARROWS,
                    qty: 1,
                    origin: 4,
                    wear: 0,
                },
            });
            e.dirty = true;
            c.entity(id).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(t: &Town, position: Vec3) -> Player {
        Player {
            index: 0,
            position,
            heading: 0.,
            swim: 0.,
            stamina: 1.,
            speed: 0.,
            brush: 0., movement_held: false, rod_cancelled: false,
            distance: 0.,
            run: 0.,
            crouch: 0.,
            spring: 0.,
            box_jump: false,
            swing: 0.,
            guard: 0.,
            swing_weapon: 3,
            chain: default(),
            bearing: 0.,
            swing_slope: 0.,
            air: 0.,
            landing: 0.,
            lead: 1.,
            rise: 0.,
            prompt: String::new(),
            draw: None,
            pickup_left: 0.,
            dressing: None,
            feedback: None,
            pane: default(),
            cursor: default(),
            shot: None,
            doors: default(),
            sight: default(),
            level: 0,
            velocity: Vec3::ZERO,
            climb: None,
            mining_target: None,
            mining_progress: 0.,
            scene: Scene::build(t),
            previous: (9., 0.7, 0, false),
            entry: None,
        }
    }

    #[test]
    fn delivery_walks_to_picked_chest_and_never_drops_rejected_items() {
        use crate::town_pack::delivery::{Order,Source,Destination,advance,target};
        use crate::town_storage::{Place, contents, access};
        let mut t=Town { map:Map::blank(32), cut:99, ..default() };
        let mut o=Object::at("Villager",0,0,0);
        o.person=Some(Box::new(town_colony::Person::new(&t.map,&o,0)));
        t.map.objects.push(o);
        t.map.objects.push(Object::at("Chest",9,0,0));
        let mut world=World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state=bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker=state.get_mut(&mut world);
        let mut e=Edit { player:Some(player(&t,vec3(0.5,0.,0.5))), ..default() };
        let mut y=Yard::default();
        let mut drops=vec![];
        let ray=Ray3d::new(vec3(9.5,8.,0.5),Dir3::NEG_Y);
        let to=target(&t,e.player.as_ref().unwrap(),ray,&picker).unwrap();
        let chest=Place::Furn(1);
        assert_eq!(to,Destination::Store(chest));
        y.f[0].store(inventory::GRAIN,47,Some(9),0).unwrap();
        e.delivery=Order::new(&t,e.player.as_ref().unwrap(),&y.f[0],Source::Slot(9),false,to);
        for _ in 0..600 {
            assert_eq!(y.f[0].food[0],47);
            advance(&mut t,&mut e,&mut y,&mut drops,0.016,false);
            if e.delivery.is_none(){break;}
            walk(&mut t,&mut e,&default(),0.016,false,Vec2::ZERO,0.,None,&picker);
        }
        assert!(access(&t.map,chest,e.player.as_ref().unwrap().position).is_some());
        assert_eq!(contents(&t.map,chest)[0].1.qty,47);
        assert_eq!(y.f[0].bag[9],None);
        y.f[0].pack=carry::starter();
        y.f[0].put_in(0,inventory::Loot{ fish: None,item:inventory::GRAIN,qty:3,origin:0,wear:0,pack:None}).unwrap();
        for _ in 0..2 {
            e.delivery=Order::new(&t,e.player.as_ref().unwrap(),&y.f[0],Source::Bag(0,0),false,to);
            advance(&mut t,&mut e,&mut y,&mut drops,0.016,false);
            assert_eq!(contents(&t.map,chest)[0].1.qty,48);
            assert_eq!(y.f[0].contents(0)[0].1.qty,2);
            assert!(drops.is_empty());
        }
    }

    #[test]
    fn delivery_picks_cart_and_replans_when_it_moves() {
        use crate::town_pack::delivery::{Order,Source,Destination,advance,target};
        use crate::town_storage::{Place, contents};
        use bevy::render::primitives::Aabb;
        let mut t=Town { map:Map::blank(48), cut:99, ..default() };
        let mut o=Object::at("Villager",0,0,0);
        o.person=Some(Box::new(town_colony::Person::new(&t.map,&o,0)));
        t.map.objects.push(o);
        t.map.colony.fauna=crate::town_fauna::populate(&t.map);
        let cart=vec3(6.5,0.,0.5);
        t.map.colony.fauna.carts[0].position=cart;
        t.map.colony.stock=[2,0,0];
        crate::town_storage::boxes(&mut t.map,0,true);
        let mut world=World::new();
        let mut meshes=Assets::<Mesh>::default();
        let cube=meshes.add(Cuboid::default());
        world.insert_resource(meshes);
        let root=world.spawn(crate::town_fauna_art::PickRoot(t.map.colony.fauna.animals.len())).id();
        let joint=world.spawn(ChildOf(root)).id();
        world.spawn((Mesh3d(cube),ChildOf(joint),GlobalTransform::from_translation(cart+Vec3::Y),
            InheritedVisibility::VISIBLE,Aabb::from_min_max(Vec3::splat(-0.5),Vec3::splat(0.5))));
        let mut state=bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker=state.get_mut(&mut world);
        let mut e=Edit { player:Some(player(&t,vec3(0.5,0.,0.5))), ..default() };
        let mut y=Yard::default();
        let mut drops=vec![];
        let ray=Ray3d::new(cart+Vec3::Y*8.,Dir3::NEG_Y);
        let to=target(&t,e.player.as_ref().unwrap(),ray,&picker).unwrap();
        assert_eq!(to,Destination::Store(Place::Cart(0)));
        y.f[0].store(inventory::APPLE,3,Some(9),0).unwrap();
        e.delivery=Order::new(&t,e.player.as_ref().unwrap(),&y.f[0],Source::Slot(9),true,to);
        t.map.colony.fauna.carts[0].position+=Vec3::X*5.;
        for _ in 0..600 {
            advance(&mut t,&mut e,&mut y,&mut drops,0.016,false);
            if e.delivery.is_none(){break;}
            walk(&mut t,&mut e,&default(),0.016,false,Vec2::ZERO,0.,None,&picker);
        }
        assert_eq!(contents(&t.map,Place::Cart(0))[0].1.qty,1);
        assert_eq!(y.f[0].food[2],2);
        assert!(drops.is_empty());
    }

    #[test]
    fn delivery_straight_three_tile_boundary() {
        use crate::town_pack::delivery::{Order,Source,advance};
        let mut t=Town { map:Map::blank(32), ..default() };
        let mut o=Object::at("Villager",0,0,0);
        o.person=Some(Box::new(town_colony::Person::new(&t.map,&o,0)));
        t.map.objects.push(o);
        let mut world=World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state=bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker=state.get_mut(&mut world);
        for (x,dt) in [(4.,0.016),(9.,0.033),(12.,0.1),(3.,0.02)] {
            let mut e=Edit { player:Some(player(&t,vec3(0.5,0.,0.5))), ..default() };
            let mut y=Yard::default();
            let mut drops=vec![];
            y.f[0].store(inventory::APPLE,5,Some(9),0).unwrap();
            let at=vec3(x+0.5,0.015,0.5);
            e.delivery=Order::new(&t,e.player.as_ref().unwrap(),&y.f[0],Source::Slot(9),false,at);
            for _ in 0..600 {
                advance(&mut t,&mut e,&mut y,&mut drops,dt,false);
                if e.delivery.is_none(){break;}
                walk(&mut t,&mut e,&default(),dt,false,Vec2::ZERO,0.,None,&picker);
            }
            let pos=e.player.as_ref().unwrap().position;
            assert_eq!(drops.len(),1,"range {} after walking to {at:?}",pos.xz().distance(at.xz()));
            assert!(pos.xz().distance(at.xz())<=3.);
            assert_eq!(drops[0].at,at.to_array());
        }
    }

    #[test]
    fn world_drop_walks_into_range_before_taking_the_item() {
        use crate::town_pack::delivery::{Order,Source,advance};
        let mut t=Town { map:Map::blank(32), ..default() };
        let mut o=Object::at("Villager",0,0,0);
        o.person=Some(Box::new(town_colony::Person::new(&t.map,&o,0)));
        t.map.objects.push(o);
        t.map.objects.push(Object::at("Crate",3,0,0));
        let mut e=Edit { player:Some(player(&t,vec3(0.5,0.,0.5))), ..default() };
        let mut world=World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state=bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker=state.get_mut(&mut world);
        let mut y=Yard::default();
        let mut drops=vec![];
        y.f[0].bag=vec![None;26];
        y.f[0].store(inventory::APPLE,5,Some(9),0).unwrap();
        let ray=Ray3d::new(vec3(9.1,6.,0.8),Dir3::NEG_Y);
        let at=e.player.as_ref().unwrap().drop_tile(&t.map,ray).unwrap();
        assert_eq!(at.xz(),vec2(9.5,0.5));
        for stop in [true,false] {
            e.delivery=Order::new(&t,e.player.as_ref().unwrap(),&y.f[0],Source::Slot(9),true,at);
            assert!(e.delivery.is_some());
            for _ in 0..480 {
                assert_eq!(y.f[0].food[2],5);
                advance(&mut t,&mut e,&mut y,&mut drops,0.02,stop);
                if e.delivery.is_none(){break;}
                walk(&mut t,&mut e,&default(),0.02,false,Vec2::ZERO,0.,None,&picker);
            }
            if stop { assert!(drops.is_empty()); assert_eq!(y.f[0].food[2],5); }
        }
        let pos=e.player.as_ref().unwrap().position;
        assert_eq!(drops.len(),1,"stopped at {pos:?}");
        assert!(pos.xz().distance(at.xz())<=3.);
        assert_eq!(drops[0].at,at.to_array());
        assert_eq!(drops[0].loot.qty,1);
        assert_eq!(y.f[0].food[2],4);
        e.delivery=Order::new(&t,e.player.as_ref().unwrap(),&y.f[0],Source::Slot(9),false,at);
        advance(&mut t,&mut e,&mut y,&mut drops,0.02,false);
        assert_eq!(drops[1].loot.qty,4);
        y.f[0].pack=carry::starter();
        y.f[0].put_in(0,drops[1].loot.clone()).unwrap();
        e.delivery=Order::new(&t,e.player.as_ref().unwrap(),&y.f[0],Source::Bag(0,0),true,at);
        advance(&mut t,&mut e,&mut y,&mut drops,0.02,false);
        assert_eq!(drops[2].loot.qty,1);
        assert_eq!(y.f[0].contents(0)[0].1.qty,3);
        e.delivery=Order::new(&t,e.player.as_ref().unwrap(),&y.f[0],Source::Bag(0,0),false,at);
        y.f[0].pull(0,0,true).unwrap();
        advance(&mut t,&mut e,&mut y,&mut drops,0.02,false);
        assert_eq!(drops.len(),3);
        assert_eq!(y.f[0].contents(0)[0].1.qty,2);
        assert_eq!(y.f[0].bag[9],None);
    }

    #[test]
    fn blocked_jump_ignores_cursor_while_airborne() {
        let mut t = Town { map: Map::blank(24), ..default() };
        t.map.cell(ivec2(0, 1)).height = 5;
        let mut a = player(&t, vec3(0.5, 0., 0.999));
        a.heading = 0.;
        let behind = Some(Ray3d::new(vec3(0.5, 5., -2.), Dir3::NEG_Y));
        for i in 0..50 {
            let dir = if i < 25 { Vec3::Z } else { Vec3::ZERO };
            a.step(&t, dir, false, i == 5, 0.01, &[]);
            a.update_guard(true, false, false, behind, 0.01, false);
            if i < 5 {
                assert!(a.heading.cos() < -0.99);
                a.heading = 0.;
            } else {
                assert_eq!(a.heading, 0., "turned at step {i}");
            }
        }
        assert!(a.air > 0.);
        for _ in 0..50 {
            a.step(&t, Vec3::ZERO, false, false, 0.01, &[]);
        }
        a.update_guard(true, false, false, behind, 0.01, false);
        assert!(a.heading.cos() < -0.99);
    }

    #[test]
    fn cursor_facing_uses_torso_height_and_ignores_the_dead_zone() {
        let pos = vec3(-1., 0., 2.);
        let ray = |x| Ray3d::new(pos + vec3(x, 6., 0.), Dir3::NEG_Y);
        assert!(facing_cursor(ray(0.), pos).is_none());
        assert!((facing_cursor(ray(3.), pos).unwrap() - std::f32::consts::FRAC_PI_2).abs() < 0.001);
        assert!(facing_cursor(Ray3d::new(pos, Dir3::X), pos).is_none());
    }

    #[test]
    fn takeover_centers_smoothly_from_the_build_camera() {
        let mut t = Town { map: Map::blank(48), selected: Some(0), ..default() };
        t.map.objects.push(Object::at("Villager", 8, 0, 0));
        let mut e = Edit { zoom: 36., pitch: 1.3, focus: Vec3::ZERO, ..default() };
        enter(&mut t, &mut e);
        assert_eq!((e.focus, e.zoom, e.pitch), (Vec3::ZERO, 36., 1.3));
        let p = e.player.as_mut().unwrap();
        let target = p.position + Vec3::Y * 0.85;
        let entry = p.entry.as_mut().unwrap();
        let (mid, zoom, pitch) = entry.advance(0.24, target, e.target_zoom);
        assert!((mid.x - target.x * 0.6875).abs() < 0.001);
        assert_eq!(zoom, 22.5);
        assert!((0.79..1.3).contains(&pitch));
        let end = entry.advance(0.24, target + Vec3::X, e.target_zoom);
        assert_eq!(end.0, target + Vec3::X);
        assert_eq!(end.1, 9.);
    }

    #[test]
    fn health_panel_allows_walking_and_hard_landings_break_shins() {
        let mut world=World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state=bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker=state.get_mut(&mut world);
        let mut t=Town{map:Map::blank(32),items_open:true,..default()};
        let mut o=Object::at("Villager",0,0,0);
        o.person=Some(Box::new(crate::town_colony::Person::new(&t.map,&o,0)));
        t.map.objects.push(o);
        let mut e=Edit{player:Some(player(&t,Vec3::ZERO)),..default()};
        let mut keys=ButtonInput::default();
        keys.press(KeyCode::KeyS);
        keys.press(KeyCode::ShiftLeft);
        for active in [false,true]{
            t.health_walk=active;
            for _ in 0..30{walk(&mut t,&mut e,&keys,0.02,false,Vec2::ZERO,0.,None,&picker);}
            let p=e.player.as_ref().unwrap();
            assert_eq!(p.position.z>0.8,active);
            assert!(p.speed<3.1);
        }
        keys.release_all();
        t.items_open=false;
        let p=e.player.as_mut().unwrap();
        p.position.y=3.;
        p.air=0.1;
        for _ in 0..45{walk(&mut t,&mut e,&keys,0.02,false,Vec2::ZERO,0.,None,&picker);}
        assert_eq!(t.map.objects[0].hp(),80);
        assert!(town_health::inspect(&t.map.objects[0],None).unwrap().contains("Fracture"));
    }
    #[test]
    fn walking_crosses_corpses_but_stops_at_living_actors() {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state = bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker = state.get_mut(&mut world);
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyS);
        for kind in ["Villager", "Hare"] {
            let mut t = Town { map: Map::blank(32), yaw: 0., ..default() };
            let mut actor = Object::at("Villager", 0, 0, 0);
            actor.person = Some(Box::new(crate::town_colony::Person::new(&t.map, &actor, 0)));
            let obstacle = Object::at(kind, 0, 1, 0);
            let center = obstacle.center();
            t.map.objects.extend([actor, obstacle]);
            let mut e = Edit { player: Some(player(&t, center - Vec3::Z)), ..default() };
            for dead in [false, true] {
                if dead {
                    town_health::hurt(&mut t.map.objects[1], 1000.);
                    assert!(t.map.objects[1].dead());
                }
                for _ in 0..50 {
                    walk(&mut t, &mut e, &keys, 0.02, false, Vec2::ZERO, 0., None, &picker);
                }
                let dz = e.player.as_ref().unwrap().position.z - center.z;
                if dead {
                    assert!(dz > 0.75, "{kind} corpse blocked at {dz}");
                } else {
                    assert!((-1.0..-0.3).contains(&dz), "live {kind} at {dz}");
                }
            }
        }
    }

    #[test]
    fn bow_draw_slows_walking_and_suppresses_sprint_until_release() {
        let t = Town { map: Map::blank(32), ..default() };
        let mut p = player(&t, Vec3::ZERO);
        for (draw, sprint, expected) in [
            (None, false, 2.85),
            (Some(0.), false, 2.85 * 0.58),
            (Some(1.), true, 2.85 * 0.58),
            (None, true, 5.1),
        ] {
            p.draw = draw;
            for _ in 0..40 {
                p.step(&t, Vec3::Z, sprint, false, 0.01, &[]);
            }
            assert!((p.velocity.z - expected).abs() < 0.01, "{:?}", p.velocity);
        }
    }

    #[test]
    fn moving_melee_tracks_until_contact_then_keeps_the_strike_direction() {
        let mut p = player(&Town::default(), Vec3::ZERO);
        p.velocity = Vec3::Z * 2.;
        p.speed = 2.;
        for weapon in [0, inventory::SWORD, inventory::STAFF] {
            p.swing_weapon = weapon;
            p.swing = 1.;
            p.heading = 0.;
            p.face_swing(Some(Vec3::X), p.attack_uses_travel_direction(true));
            assert!(p.heading.sin() > 0.99);
            p.swing = 0.5;
            p.heading = 0.;
            p.face_swing(Some(vec3(0., -0.4, -1.)), p.attack_uses_travel_direction(true));
            assert!(p.heading.cos() < -0.99);
            assert_eq!(p.bearing, p.heading);
            assert_eq!(p.swing_slope, -0.4);
            p.swing = 0.3;
            p.heading = 0.;
            p.face_swing(Some(Vec3::X), false);
            assert!(p.heading.cos() < -0.99);
            assert_eq!(p.velocity, Vec3::Z * 2.);
        }
    }

    #[test]
    fn backpedaling_reverses_the_current_stride_without_resetting_it() {
        let mut p = player(&Town::default(), Vec3::ZERO);
        p.heading = 0.;
        p.advance_stride(Vec2::Y * -0.125);
        assert_eq!(p.distance, 0.875);
        p.advance_stride(Vec2::Y * 0.0625);
        assert_eq!(p.distance, 0.9375);
        p.heading = std::f32::consts::FRAC_PI_2;
        p.advance_stride(Vec2::X * -0.125);
        assert_eq!(p.distance, 0.8125);
    }

    #[test]
    fn walking_tracks_cursor_independently_of_travel_without_guard() {
        let t = Town { map: Map::blank(24), ..default() };
        let mut p = player(&t, Vec3::ZERO);
        let cursor = Some(Ray3d::new(vec3(3., 4., 0.), Dir3::NEG_Y));
        p.movement_held = true;
        for travel in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z, Vec3::X + Vec3::Z] {
            p.velocity = travel.normalize() * 2.;
            p.speed = 2.;
            p.heading = travel.x.atan2(travel.z);
            assert!(!p.update_guard(true, false, false, cursor, 0.01, false));
            assert!(p.heading.sin() > 0.99);
            assert_eq!(p.velocity, travel.normalize() * 2.);
            assert_eq!(p.guard, 0.);
        }
        p.heading = 0.;
        p.update_guard(false, false, false, cursor, 0.01, false);
        assert_eq!(p.heading, 0.);
    }

    #[test]
    fn walking_bow_tracks_cursor_without_redirecting_travel() {
        let mut p = player(&Town::default(), Vec3::ZERO);
        p.movement_held = true;
        p.speed = 2.;
        p.velocity = Vec3::Z * 2.;
        for offset in [-Vec3::Z, Vec3::X] {
            let cursor = Ray3d::new(Vec3::Y * 4. + offset, Dir3::NEG_Y);
            let sight = p.bow_sight(Some(cursor), p.attack_uses_travel_direction(true)).unwrap();
            assert_eq!(sight.get_point(4.), offset);
            assert!(vec3(p.heading.sin(), 0., p.heading.cos()).dot(offset) > 0.99);
            assert_eq!(p.velocity, Vec3::Z * 2.);
        }
        p.spring = 0.1;
        assert!(p.attack_uses_travel_direction(true));
        p.spring = 0.;
        p.air = 0.2;
        assert!(p.attack_uses_travel_direction(true));
    }

    #[test]
    fn guard_interrupts_sprint_and_keeps_cursor_facing_after_release() {
        let mut p = player(&Town::default(), Vec3::ZERO);
        p.velocity = Vec3::Z * 5.1;
        p.speed = 5.1;
        let behind = Some(Ray3d::new(Vec3::Y * 4. - Vec3::Z, Dir3::NEG_Y));
        assert!(p.sprint_input(true, false));
        assert!(!p.sprint_input(true, true));
        assert!(p.update_guard(true, true, false, behind, 0.1, false));
        assert!(p.heading.cos() < -0.99);
        assert_eq!(p.velocity, Vec3::Z * 5.1);
        assert_eq!(p.guard, 1.);

        p.speed = 1.;
        let side = Some(Ray3d::new(Vec3::Y * 4. + Vec3::X, Dir3::NEG_Y));
        assert!(!p.sprint_input(true, true));
        assert!(p.update_guard(true, true, false, side, 0.1, false));
        assert!(p.heading.sin() > 0.99);
        assert!(p.sprint_input(true, false));
        assert_eq!(p.guard, 0.);
        p.heading = 0.;
        assert!(!p.update_guard(true, false, false, behind, 0.1, false));
        assert!(p.heading.cos() < -0.99);
    }

    #[test]
    fn sprinting_does_not_face_the_cursor() {
        let mut p = player(&Town::default(), Vec3::ZERO);
        p.movement_held = true;
        p.speed = 5.1;
        p.velocity = -Vec3::X * 5.1;
        p.heading = -std::f32::consts::FRAC_PI_2;
        let cursor = Some(Ray3d::new(vec3(3., 4., 0.), Dir3::NEG_Y));
        assert!(!p.update_guard(true, false, false, cursor, 0.01, true));
        assert!(
            p.heading.sin() < -0.99,
            "sprinting must keep travel facing, heading={}",
            p.heading
        );
        assert_eq!(p.velocity, -Vec3::X * 5.1);
    }

    #[test]
    fn looking_while_running_faces_the_cursor() {
        let mut p = player(&Town::default(), Vec3::ZERO);
        p.movement_held = true;
        p.speed = 5.1;
        p.heading = -std::f32::consts::FRAC_PI_2;
        let cursor = Some(Ray3d::new(vec3(3., 4., 0.), Dir3::NEG_Y));
        assert!(!p.sprint_input(true, true));
        assert!(p.update_guard(true, true, false, cursor, 0.1, false));
        assert!(p.heading.sin() > 0.99);
        assert!(p.sprint_input(true, false));
    }

    #[test]
    fn walking_keeps_the_walk_cycle_until_sprint() {
        let mut t = Town {
            map: Map::blank(24),
            ..default()
        };
        let mut o = Object::at("Villager", 0, 0, 0);
        o.person = Some(Box::new(crate::town_colony::Person::new(&t.map, &o, 0)));
        t.map.objects.push(o);
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state = bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker = state.get_mut(&mut world);
        let mut e = Edit {
            player: Some(player(&t, vec3(0.5, 0., 0.5))),
            ..default()
        };
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyW);
        for _ in 0..50 {
            walk(
                &mut t,
                &mut e,
                &keys,
                0.02,
                false,
                Vec2::ZERO,
                0.,
                None,
                &picker,
            );
        }
        let p = e.player.as_ref().unwrap();
        assert!(p.speed > 2., "walk speed {}", p.speed);
        assert!(p.run < 0.15, "walk cycle should stay a walk, run={}", p.run);
        keys.press(KeyCode::ShiftLeft);
        for _ in 0..50 {
            walk(
                &mut t,
                &mut e,
                &keys,
                0.02,
                false,
                Vec2::ZERO,
                0.,
                None,
                &picker,
            );
        }
        let p = e.player.as_ref().unwrap();
        assert!(p.speed > 4., "sprint speed {}", p.speed);
        assert!(p.run > 0.85, "sprint cycle {}", p.run);
    }

    #[test]
    fn takeover_keeps_live_position_and_allows_walking_out_of_a_prop() {
        use crate::town_colony::Person;
        let mut t = Town {
            map: Map::blank(24),
            selected: Some(1),
            ..default()
        };
        let lamp = Object::at("Lamp", 0, 0, 0);
        let pos = lamp.center() + Vec3::X * 0.1;
        t.map.objects.push(lamp);
        let mut villager = Object::at("Villager", -4, 3, 0);
        let mut person = Person::new(&t.map, &villager, 0);
        person.position = pos;
        person.heading = 1.3;
        villager.person = Some(Box::new(person));
        t.map.objects.push(villager);
        let mut e = Edit::default();
        enter(&mut t, &mut e);
        let p = e.player.as_mut().unwrap();
        assert_eq!(p.position, pos);
        assert_eq!(p.heading, 1.3);
        p.step(&t, Vec3::ZERO, false, false, 0.02, &[]);
        assert_eq!(p.position, pos);
        p.step(&t, Vec3::NEG_X, false, false, 0.02, &[]);
        assert_eq!(p.position, pos);
        for _ in 0..16 {
            p.step(&t, Vec3::X, false, false, 0.02, &[]);
        }
        assert!(p.position.x > pos.x + 0.4);
        for _ in 0..24 {
            p.step(&t, Vec3::NEG_X, false, false, 0.02, &[]);
        }
        assert!(p.position.x > pos.x);
    }

    #[test]
    fn offset_lamp_allows_movement_and_shots_at_saved_position() {
        let mut t = Town {
            map: Map::blank(64),
            ..default()
        };
        let mut lamp = Object::at("Lamp", -2, -1, 0);
        lamp.half = [true, true];
        t.map.objects.push(lamp);
        let pos = vec3(-1.2482708, 0., 0.5);
        let mut p = player(&t, pos);
        assert!(!p.blocked(pos, 0));
        assert!(
            Shot::aimed(&p, &t.map, pos + Vec3::Z * 5., 1.)
                .0
                .target
                .point
                .z
                > 5.
        );
        for dir in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            p.position = pos;
            p.velocity = Vec3::ZERO;
            p.step(&t, dir, false, false, 0.01, &[]);
            assert!((p.position - pos).dot(dir) > 0.);
        }
    }

    #[test]
    fn shots_use_one_arrow_and_preserve_full_draw_height() {
        let mut t = Town {
            map: Map::blank(24),
            ..default()
        };
        t.map.objects.push(Object::at("Wall", 0, 2, 0));
        let p = player(&t, vec3(0.5, 0., 0.5));
        let mark = vec3(0.5, 1.45, 3.);
        let shot = Shot::aimed(&p, &t.map, mark, 1.);
        assert_eq!(shot.0.position(1.), mark);
        let partial = Shot::aimed(&p, &t.map, mark, 0.5);
        assert_eq!(partial.0.position(1.).y, 0.);
        let mut gear = town_pack::Equipment::default();
        assert!(!gear.shoot());
        gear.weapon = 1;
        let count = gear.ammo();
        assert!(count > 0);
        for left in (0..count).rev() {
            assert!(gear.shoot());
            assert_eq!(gear.ammo(), left);
        }
        assert!(!gear.shoot());
    }
    #[test]
    fn roofs_follow_camera_occlusion_and_indoors() {
        let mut t = Town {
            map: Map::blank(24),
            ..default()
        };
        t.map.objects.push(Object::at("Cottage", -2, -4, 0));
        let mut a = player(&t, vec3(0.5, 0., 0.8));
        a.trace();
        assert_eq!(a.cuts(&t, 0.79).1, Vec::<usize>::new());
        t.yaw = std::f32::consts::PI;
        assert_eq!(a.cuts(&t, 0.79).1, vec![0]);
        a.position.z = -2.;
        assert_eq!(a.cuts(&t, 1.45).1, vec![0]);
    }

    #[test]
    fn walk_through_open_wall_and_stop_at_balcony_rail() {
        let mut t = Town {
            map: Map::blank(24),
            ..default()
        };
        let mut room = Object::at("Room", -2, -4, 0);
        room.level = 1;
        room.group = 1;
        t.map.objects.push(room);
        let row: Vec<_> = (0..3).map(|z| Object::at("Floor", 0, z, 0)).collect();
        crate::construction::apply(&mut t.map, "Balcony", 1, &row, false);
        crate::construction::apply(
            &mut t.map,
            "Open wall",
            1,
            &[Object::at("Wall", 0, -1, 0)],
            false,
        );
        let mut a = player(&t, vec3(0.5, LEVEL + 0.12, -0.6));
        a.level = 1;
        for _ in 0..130 {
            a.step(&t, Vec3::Z, true, false, 0.01, &[]);
        }
        assert!(a.position.z > 2.3 && a.position.z < 2.9, "{:?}", a.position);
        assert_eq!(a.position.y, LEVEL + 0.12);
    }
    #[test]
    fn window_controls_and_arrow_barriers_work_on_both_sides() {
        let mut t = Town {
            map: Map::blank(32),
            ..default()
        };
        let mut room = Object::at("Cottage", -2, -4, 0);
        room.group = 1;
        t.map.objects.push(room);
        t.map.place(Object::at("Villager", 1, 0, 0)).unwrap();
        let mut a = player(&t, vec3(1.5, 0., 0.8));
        a.index = 1;
        let pane = a.nearest_pane(&t.map).unwrap();
        let door = a
            .scene
            .edges
            .iter()
            .find(|e| e.kind == windows::Kind::Entry)
            .copied()
            .unwrap();
        let ray =
            |e: windows::Edge, y: f32| Ray3d::new(e.center + Vec3::Y * y + Vec3::Z, Dir3::NEG_Z);
        let blocked = |map: &Map, e: windows::Edge, y: f32, doors: &HashSet<Door>| {
            windows::blocker(&[e], map, doors, ray(e, y), 2.).is_some()
        };
        assert!(blocked(&t.map, door, 1.2, &a.doors));
        assert!(!blocked(&t.map, door, 1.2, &HashSet::from([door.key])));
        assert!(blocked(&t.map, pane, 1.2, &a.doors));
        let mut dirty = false;
        for (z, opened) in [(0.8, true), (-0.8, false)] {
            a.position.z = z;
            a.use_window(&mut t, pane, 0, &mut dirty);
            assert_eq!(!blocked(&t.map, pane, 1.2, &a.doors), opened);
            assert!(blocked(&t.map, pane, 0.6, &a.doors));
        }
        assert!(dirty);
        a.use_window(&mut t, pane, 1, &mut dirty);
        assert_eq!(a.swing, 0.);
        assert!(blocked(&t.map, pane, 1.2, &a.doors));
    }
    #[test]
    fn vault_menu_checks_landing_and_crosses_both_ways() {
        let mut t = Town {
            map: Map::blank(32),
            ..default()
        };
        let mut room = Object::at("Cottage", -2, -4, 0);
        room.group = 1;
        t.map.objects.push(room);
        t.map.place(Object::at("Villager", 1, 0, 0)).unwrap();
        let mut a = player(&t, vec3(1.5, 0., 0.8));
        a.index = 1;
        let use_e = |a: &mut Player, t: &mut Town, wheel: f32| {
            let edge = a.nearest_pane(&t.map).unwrap();
            a.use_window(t, edge, wheel as usize, &mut false);
        };
        use_e(&mut a, &mut t, 0.);
        assert!(a.climb.is_none());
        a.scene.blocks.push(Block {
            center: vec3(1.5, 0., -0.75),
            inverse: Quat::IDENTITY,
            half: Vec2::splat(0.20),
            level: 0,
            opaque: true,
            door: None,
        });
        use_e(&mut a, &mut t, 1.);
        assert!(a.climb.is_none());
        a.scene.blocks.pop();
        for direction in [-1., 1.] {
            use_e(&mut a, &mut t, 1.);
            assert!(a.vault_phase().is_some());
            for i in 0..90 {
                a.step(&t, Vec3::ZERO, false, false, 0.01, &[]);
                if i == 41 {
                    assert!(a.position.z.abs() < 0.1 && a.position.y > 0.6);
                }
            }
            assert!(a.climb.is_none() && a.position.z * direction > 0.6);
            assert!(!a.blocked(a.position, 0));
        }
    }
    #[test]
    fn wildlife_tracks_facing_and_stays_hidden_after_capture() {
        use crate::{town_fish::{Catch, WaterCreature}, town_land::{Hare, wildlife_visibility}};
        let mut town = Town { map: Map::blank(24), ..default() };
        let mut actor = player(&town, Vec3::ZERO);
        actor.trace();
        let caught = Catch { key: [1, 2, 3], item: inventory::FROG };
        town.map.caught.insert(caught.key);
        let mut app = App::new();
        app.insert_resource(town)
            .insert_resource(Edit { player: Some(actor), ..default() })
            .add_systems(Update, wildlife_visibility);
        let behind = Transform::from_xyz(0., 0., -4.);
        let hare = app.world_mut().spawn((Hare::default(), behind, Visibility::Inherited)).id();
        let fish = app.world_mut().spawn((WaterCreature("Fish"), behind, Visibility::Inherited)).id();
        let frog = app.world_mut().spawn((WaterCreature("Frog"), caught, behind, Visibility::Inherited)).id();
        for expected in [Visibility::Hidden, Visibility::Inherited, Visibility::Hidden, Visibility::Inherited] {
            app.update();
            for id in [hare, fish] {
                assert_eq!(*app.world().get::<Visibility>(id).unwrap(), expected);
            }
            assert_eq!(*app.world().get::<Visibility>(frog).unwrap(), Visibility::Hidden);
            let mut edit = app.world_mut().resource_mut::<Edit>();
            let Some(p) = edit.player.as_mut() else { break };
            p.heading += std::f32::consts::PI;
            if p.heading > 6.3 { edit.player = None; }
        }
    }

    #[test]
    fn arena_turns_use_editor_sight_and_occlusion() {
        let t = Town { map: Map::blank(32), ..default() };
        let mut p = player(&t, Vec3::ZERO);
        p.heading = 0.;
        let behind = Vec3::NEG_Z * 3.;
        assert!(!p.sees(behind, 0));
        p.sight.arena = 1;
        assert!(!p.sees(behind, 0));
        assert!(p.sees(Vec3::NEG_Z, 0));
        assert!(p.sees(Vec3::Z * 20., 0));
        p.heading = std::f32::consts::PI;
        assert!(p.sees(behind, 0));
        assert!(!p.sees(behind, 1));
        p.sight.rays.fill(Vec4::splat(2.));
        assert!(!p.sees(behind, 0));
    }

    #[test]
    fn sight_respects_doors_windows_and_facing() {
        let mut t = Town {
            map: Map::blank(32),
            ..default()
        };
        let mut home = Object::at("Cottage", -2, -4, 0);
        home.group = 1;
        t.map.objects.push(home);
        let mut a = player(&t, vec3(0.5, 0., 0.8));
        a.heading = std::f32::consts::PI;
        a.trace();
        let inside = vec3(0.5, 0., -2.);
        assert!(!a.sees(inside, 0));
        // An NPC can hold the same passage open without touching player controls.
        let doorway = a.scene.blocks.iter().find_map(|b| b.door).unwrap();
        a.trace_open(&HashSet::from([doorway]));
        assert!(a.sees(inside, 0));
        assert_eq!(a.cuts(&t, 0.79).1, vec![0]);
        a.trace();
        assert!(!a.sees(inside, 0));
        a.interact(
            &mut t,
            true,
            interaction::Target::Door(a.scene.blocks.iter().find_map(|b| b.door).unwrap()),
        );
        a.trace();
        assert!(a.sees(inside, 0));
        assert!(!a.sees(inside, 1));
        assert_eq!(a.cuts(&t, 0.79).1, vec![0]);
        a.heading = 0.;
        assert!(a.cuts(&t, 0.79).1.is_empty());
        assert!(!a.sees(inside, 0));
        a.heading = std::f32::consts::PI;
        a.position.x = 1.5;
        a.trace();
        assert!(a.sees(inside + Vec3::X, 0));
        a.position.x = 2.5;
        a.trace();
        assert!(!a.sees(inside + 2. * Vec3::X, 0));
    }

    #[test]
    fn tower_windows_show_room_but_hide_ground_beyond() {
        for diagonal in [false, true] {
            let mut t = Town { map: Map::blank(32), ..default() };
            let mut tower = Object::at("Tower", -1, -1, 0);
            tower.group = 1;
            tower.diagonal = diagonal;
            t.map.objects.push(tower);
            let mut a = player(&t, Vec3::ZERO);
            let panes: Vec<_> = a.scene.edges.iter()
                .filter(|e| e.kind == windows::Kind::Pane).copied().collect();
            let front = panes.iter().find(|e| panes.iter().any(|other|
                (other.center - (e.center - e.normal * 3.)).length() < 0.01)).unwrap();
            let dir = -front.normal;
            a.position = front.center - dir * 4.;
            a.heading = dir.x.atan2(dir.z);
            let inside = front.center + dir * 1.5;
            let behind = front.center + dir * 5.;
            a.trace();
            assert!(a.sees(inside, 0));
            assert!(!a.sees(behind, 0));
            a.position = inside;
            a.trace();
            assert!(a.sees(behind, 0));
        }
    }

    #[test]
    fn distant_window_passes_sight_without_peeling_facade() {
        let mut t = Town { map: Map::blank(128), ..default() };
        let mut house = Object::at("Cottage", -2, -4, 0);
        house.group = 1;
        house.diagonal = true;
        t.map.objects.push(house);
        let f = t.map.frame(&t.map.objects[0]);
        let mut a = player(&t, f.transform_point(vec3(1.5, 0., 4.)));
        let look = f.rotation * Vec3::NEG_Z;
        a.heading = look.x.atan2(look.z);
        a.trace();
        assert!(a.sees(f.transform_point(vec3(1.5, 0., -1.5)), 0));
        assert!(a.cuts(&t, 1.45).1.is_empty());
        a.position = f.transform_point(vec3(1.5, 0., 1.9));
        a.trace();
        assert_eq!(a.cuts(&t, 1.45).1, vec![0]);
    }

    #[test]
    fn extended_sight_tracks_species_training_and_effects() {
        let t = Town { map: Map::blank(128), ..default() };
        let mut a = player(&t, Vec3::ZERO);
        let mut o = Object::at("Villager", 0, 0, 0);
        assert_eq!(sight_distance(&o, 0.), 48.);
        a.trace();
        assert!(a.sees(Vec3::Z * 47., 0));
        assert!(!a.sees(Vec3::Z * 49., 0));
        o.species = Some(crate::town_species::Species::Goblin);
        assert!(sight_distance(&o, 0.) > 55.);
        o.person = Some(Box::new(crate::town_colony::Person::new(&t.map, &o, 2)));
        o.person.as_mut().unwrap().equipment.pack = Some(crate::carry::Pack::new(inventory::SCOUT));
        assert!((sight_distance(&o, 0.) - 62.2).abs() < 0.01);
        o.person.as_mut().unwrap().equipment.pack = None;
        let range = sight_distance(&o, 4.);
        assert!((range - 60.2).abs() < 0.01);
        a.trace_distance(&HashSet::new(), range);
        assert!(a.sees(Vec3::Z * 60., 0));
    }

    #[test]
    fn rotated_window_reveals_only_visible_house_and_upper_floor() {
        let mut t = Town {
            map: Map::blank(32),
            ..default()
        };
        let mut house = Object::at("Cottage", -2, -4, 0);
        house.group = 1;
        house.diagonal = true;
        let mut above = house.clone();
        above.level = 1;
        t.map.objects = vec![house, above, Object::at("Cottage", -12, -4, 0)];
        let f = t.map.frame(&t.map.objects[0]);
        let mut a = player(&t, f.transform_point(vec3(1.5, 0., 0.8)));
        let look = f.rotation * Vec3::NEG_Z;
        a.heading = look.x.atan2(look.z);
        a.trace();
        assert!(a.sees(f.transform_point(vec3(1.5, 0., -1.5)), 0));
        assert_eq!(a.cuts(&t, 1.45).1, vec![0, 1]);
        a.heading += std::f32::consts::PI;
        a.trace();
        assert!(a.cuts(&t, 1.45).1.is_empty());
        a.position = f.transform_point(vec3(0.5, 0., -2.));
        a.trace();
        assert_eq!(a.cuts(&t, 1.45).1, vec![0, 1]);
    }

    #[test]
    fn gate_opens_only_the_center_and_closes_from_either_side() {
        for yaw in 0..4 {
            let mut t = Town { map: Map::blank(24), ..default() };
            let gate = Object::at("Gate", 0, 0, yaw);
            let key = crate::town_light::gate_key(&gate);
            let center = gate.center();
            let axis = if yaw % 2 == 0 { Vec3::X } else { Vec3::Z };
            let normal = axis.cross(Vec3::Y);
            t.map.objects.push(gate);
            let mut a = player(&t, center + normal);
            assert!(a.blocked(center,0));
            a.interact(&mut t,true,interaction::Target::Door(key));
            assert!(!a.blocked(center,0));
            assert!(a.blocked(center + axis * 1.25,0));
            let facing = Quat::from_rotation_y(yaw as f32 * std::f32::consts::FRAC_PI_2);
            assert!(a.blocked(center + facing * vec3(0.98,0.,0.82),0));
            a.position = center;
            a.interact(&mut t,true,interaction::Target::Door(key));
            assert!(a.doors.contains(&key));
            a.position = center - normal;
            a.interact(&mut t,true,interaction::Target::Door(key));
            assert!(a.blocked(center,0));
        }
    }

    #[test]
    fn automatic_door_blocks_until_used() {
        let mut t = Town {
            map: Map::blank(24),
            ..default()
        };
        let mut house = Object::at("Cottage", -2, -4, 0);
        house.group = 1;
        t.map.objects.push(house);
        let mut a = player(&t, vec3(0.5, 0., 0.8));
        for _ in 0..50 {
            a.step(&t, Vec3::NEG_Z, true, false, 0.01, &[]);
        }
        assert!(a.position.z > 0.3);
        let inside=vec3(0.5,0.12,-0.5);
        assert!(!a.scene.loot_path(&t.map,a.position,inside,Some(&a)));
        a.interact(
            &mut t,
            true,
            interaction::Target::Door(a.scene.blocks.iter().find_map(|b| b.door).unwrap()),
        );
        assert_eq!(a.doors.len(), 1);
        assert!(a.scene.loot_path(&t.map,a.position,inside,Some(&a)));
        assert!(!a.scene.loot_path(&t.map,a.position,inside+Vec3::Y*3.,Some(&a)));
        for _ in 0..30 {
            a.step(&t, Vec3::NEG_Z, true, false, 0.01, &[]);
        }
        assert!(a.position.z < -0.5);
        assert_eq!(a.position.y, 0.12);
    }

    #[test]
    fn walking_respects_live_cart_wagon_and_trough_bounds() {
        let mut t = Town { map: Map::blank(48), ..default() };
        let mut f = fauna::populate(&t.map);
        f.animals.clear();
        f.troughs.clear();
        f.carts.truncate(1);
        f.carts[0].position = Vec3::ZERO;
        f.carts[0].covered = false;
        f.carts[0].heading = 0.;
        t.map.colony.fauna = f;
        let mut a = player(&t, -Vec3::X * 3.);
        for _ in 0..150 {
            a.step(&t, Vec3::X, true, false, 0.01, &[]);
        }
        assert!((-1.2..=-1.05).contains(&a.position.x));
        let f = &mut t.map.colony.fauna;
        assert!(yard_blocks(f, Vec3::X * 2., vec3(0.42, 0., 2.)));
        assert!(!yard_blocks(f, Vec3::ZERO, Vec3::X * 0.2));
        f.carts[0].covered = true;
        f.carts[0].heading = std::f32::consts::FRAC_PI_2;
        assert!(yard_blocks(f, Vec3::X * 4., Vec3::X * 2.75));
        assert!(!yard_blocks(f, Vec3::Z * 4., Vec3::Z * 2.75));
        assert!(!yard_blocks(f, Vec3::X * 4., Vec3::Y * 3.));
        f.carts[0].position = Vec3::Z * 6.;
        for _ in 0..100 {
            a.step(&t, Vec3::X, false, false, 0.01, &[]);
        }
        assert!(a.position.x > 0.);
        t.map.colony.fauna.troughs.push(Vec3::ZERO);
        assert!(yard_blocks(&t.map.colony.fauna, Vec3::X, Vec3::ZERO));
    }

    #[test]
    fn arena_foliage_slows_without_supporting_or_blocking_feet() {
        for kind in ["Bush", "Blackberry bush", "Fir", "Pine", "Maple", "Tree"] {
            let mut t = Town { map: Map::blank(24), ..default() };
            t.map.objects.push(Object::at(kind, 0, 0, 0));
            let center = t.map.objects[0].center();
            let start = center - Vec3::X * 0.12;
            let mut a = player(&t, start);
            if crate::town_harvest::tree(&t.map.objects[0]) {
                assert!(a.blocked(center, 0));
                assert!(a.in_brush(start));
                continue;
            }
            assert!(!a.blocked(center, 0));
            for _ in 0..20 {
                a.step(&t, Vec3::X, false, false, 0.01, &[]);
            }
            assert!((a.velocity.x - 1.425).abs() < 0.05);
            assert_eq!(a.position.y, start.y);
            for _ in 0..100 {
                a.step(&t, Vec3::X, false, false, 0.01, &[]);
            }
            assert!(a.position.x > center.x + 1.2 && a.velocity.x > 2.8);
        }
    }

    #[test]
    fn canopy_is_passable_but_round_trunk_stops_walkers() {
        let mut t = Town { map: Map::blank(24), ..default() };
        t.map.objects.push(Object::at("Fir", 0, 0, 0));
        let center = t.map.objects[0].center();
        let mut a = player(&t, center - Vec3::X);
        assert!(a.blocked(center, 0));
        assert!(!a.blocked(center + vec3(0.28, 0., 0.28), 0));
        a.position.z -= 0.41;
        for _ in 0..100 {
            a.step(&t, Vec3::X, false, false, 0.01, &[]);
        }
        assert!(a.position.x > center.x + 0.4);
    }

    #[test]
    fn wade_swim_and_climb_onto_bank() {
        let mut t = Town {
            map: Map::blank(24),
            ..default()
        };
        for x in -3..=3 {
            for z in -4..=4 {
                t.map.cell(ivec2(x, z)).kind = "Water".into();
            }
        }
        let mut a = player(&t, vec3(-3.5, 0., 0.5));
        let mut deep = false;
        for _ in 0..480 {
            a.step(&t, Vec3::X, false, false, 0.01, &[]);
            if a.position.x < -2. && a.position.x > -2.4 {
                assert_eq!(a.swim, 0.);
            }
            if a.swim > 0.9 && a.stamina < 0.97 {
                deep = true;
            }
        }
        assert!(deep && a.position.x > 4. && a.position.y == 0. && a.swim < 0.1);
    }

    #[test]
    fn box_jump_lands_holds_and_steps_off() {
        for (kind, top) in [("Crate", 0.8), ("Chest", 0.90304), ("Table", 0.8)] {
            let mut t = Town {
                map: Map::blank(24),
                ..default()
            };
            t.map.place(Object::at(kind, 1, 0, 1)).unwrap();
            let mut a = player(&t, vec3(0.5, 0., 0.5));
            for _ in 0..40 {
                a.step(&t, Vec3::X, false, false, 0.01, &[]);
            }
            assert!(a.position.x < 1. && a.position.y == 0.);
            for frame in 0..125 {
                let dir = if a.position.x < 1.38 {
                    Vec3::X
                } else {
                    Vec3::ZERO
                };
                a.step(&t, dir, false, frame == 0, 0.01, &[]);
            }
            assert!(
                (a.position.y - top).abs() < 0.001,
                "{kind} {:?}",
                a.position
            );
            assert_eq!(a.air, 0.);
            for _ in 0..75 {
                a.step(&t, Vec3::X, false, false, 0.01, &[]);
            }
            assert!(a.position.x > 2.5 && a.position.y == 0.);
        }
    }

    #[test]
    fn jump_has_rise_fall_and_landing() {
        let t = Town {
            map: Map::blank(24),
            ..default()
        };
        let mut a = player(&t, vec3(0.5, 0., 0.5));
        a.step(&t, Vec3::ZERO, false, true, 0.01, &[]);
        assert!(a.spring > 0. && a.air == 0. && a.position.y == 0.);
        for _ in 0..11 {
            a.step(&t, Vec3::ZERO, false, false, 0.01, &[]);
        }
        assert!(a.air > 0. && a.rise > 0.);
        let mut peak = 0.0_f32;
        for _ in 0..42 {
            peak = peak.max(a.position.y);
            a.step(&t, Vec3::ZERO, false, false, 0.01, &[]);
        }
        assert!((0.63..0.72).contains(&peak));
        assert!(a.rise < 0. && a.air > 0.4);
        for _ in 0..25 {
            a.step(&t, Vec3::ZERO, false, false, 0.01, &[]);
        }
        assert!(a.landing > 0. && a.air == 0.);
        for _ in 0..25 {
            a.step(&t, Vec3::ZERO, false, false, 0.01, &[]);
        }
        assert_eq!(a.landing, 0.);
    }
    #[test]
    fn straight_bank_seams_do_not_deflect_or_snag_the_player() {
        let mut t = Town { map: Map::blank(24), ..default() };
        for z in -2..=4 {
            t.map.cell(ivec2(0, z)).height = 6;
        }
        let mut a = player(&t, vec3(-0.5, 0., 0.05));
        for _ in 0..60 {
            a.step(&t, Vec3::X, true, false, 0.01, &[]);
        }
        assert!((a.position.z - 0.05).abs() < 0.001);
        for _ in 0..80 {
            a.step(&t, (Vec3::X + Vec3::Z).normalize(), false, false, 0.01, &[]);
            assert!((a.position.x + BODY_RADIUS).abs() < 0.001);
        }
        assert!(a.position.z > 1.5);
    }

    #[test]
    fn banks_keep_body_clear_in_pits_and_around_corners() {
        let mut t = Town { map: Map::blank(24), ..default() };
        t.map.cell(IVec2::ZERO).height = -6;
        for dir in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z, (Vec3::X + Vec3::Z).normalize()] {
            let mut a = player(&t, vec3(0.5, -1.5, 0.5));
            for _ in 0..60 {
                a.step(&t, dir, true, false, 0.01, &[]);
            }
            let offset = (a.position.xz() - 0.5).abs().max_element();
            assert!((offset - (0.5 - BODY_RADIUS)).abs() < 0.001);
        }
        let mut a = player(&t, vec3(0.99, 0., 0.5));
        for _ in 0..80 {
            a.step(&t, Vec3::ZERO, false, false, 0.01, &[]);
        }
        assert_eq!(a.position.y, -1.5);
        assert!(a.position.x <= 1. - BODY_RADIUS);
        t.map.cell(IVec2::ZERO).height = 6;
        let mut a = player(&t, vec3(-0.5, 0., -0.5));
        for _ in 0..60 {
            a.step(&t, (Vec3::X + Vec3::Z).normalize(), false, false, 0.01, &[]);
        }
        assert!((a.position.xz().length() - BODY_RADIUS).abs() < 0.001);
    }

    #[test]
    fn jump_from_bank_edge_clears_one_unit_but_stops_at_taller_cliffs() {
        for height in [3, 4, 5] {
            let mut t = Town { map: Map::blank(24), ..default() };
            for x in 1..6 {
                t.map.cell(ivec2(x, 0)).height = height;
            }
            let mut a = player(&t, vec3(0.99, 0., 0.5));
            for i in 0..95 {
                a.step(&t, Vec3::X, false, i == 0, 0.01, &[]);
            }
            assert_eq!(a.air, 0.);
            if height <= 4 {
                assert!(a.position.x >= 1., "blocked at height {height}");
                assert_eq!(a.position.y, height as f32 * 0.25);
            } else {
                assert!(a.position.x < 1.);
                assert_eq!(a.position.y, 0.);
            }
        }
    }

    #[test]
    fn plant_apple_grow_pick_and_regrow() {
        let mut t = Town { map: Map::blank(32), ..default() };
        let mut o = Object::at("Villager", 0, 0, 0);
        o.person = Some(Box::new(crate::town_colony::Person::new(&t.map, &o, 0)));
        let mut f = town_health::fighter(&o);
        for i in 0..20 { f.take_slot(i); }
        f.store(inventory::APPLE, 1, None, 0).unwrap();
        o.person.as_mut().unwrap().equipment.sync(&f);
        t.map.objects.push(o);
        let mut a = player(&t, vec3(0.5, 0., 0.5));
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state = bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker = state.get_mut(&mut world);
        let ray = Some(Ray3d::new(vec3(1.5, 4., 0.5), Dir3::NEG_Y));
        let mut press = ButtonInput::default();
        press.press(KeyCode::KeyE);
        let mut dirty = false;
        use crate::town_harvest::{advance_growth, fruit, Fruit, bush_size, SEEDLING_SCALE, YOUNG_SCALE};
        a.use_cursor(&mut t, &default(), 0., ray, &picker, &mut dirty, 0.);
        assert!(a.use_label(0).contains("Plant apple"));
        a.use_cursor(&mut t, &press, 0., ray, &picker, &mut dirty, 0.);
        a.use_cursor(&mut t, &default(), 0., None, &picker, &mut dirty, 2.);
        assert_eq!(t.map.objects[1].kind, "Apple tree");
        assert_eq!(town_health::fighter(&t.map.objects[0]).food[2], 0);
        assert_eq!(bush_size(&t.map.objects[1]), SEEDLING_SCALE);
        for (size,stage) in [(YOUNG_SCALE,Fruit::Bare),(1.,Fruit::Bare),(1.,Fruit::Small),(1.,Fruit::Growing),(1.,Fruit::Ripe)] {
            advance_growth(&mut t.map, 12. * crate::town_colony::DAY_SECONDS / 5.);
            assert_eq!(bush_size(&t.map.objects[1]), size);
            assert_eq!(fruit(&t.map.objects[1]), stage);
            if stage != Fruit::Ripe {
                a.use_cursor(&mut t, &press, 0., ray, &picker, &mut dirty, 0.);
                assert!(a.search_progress().is_none());
            }
        }
        a.use_cursor(&mut t, &press, 0., ray, &picker, &mut dirty, 0.);
        assert!(a.picking_apples());
        a.use_cursor(&mut t, &default(), 0., None, &picker, &mut dirty, 2.5);
        assert_eq!(town_health::fighter(&t.map.objects[0]).food[2], 4);
        assert_eq!(fruit(&t.map.objects[1]), Fruit::Bare);
        advance_growth(&mut t.map, 4. * crate::town_colony::DAY_SECONDS);
        assert_eq!(fruit(&t.map.objects[1]), Fruit::Ripe);
    }

    #[test]
    fn berry_planting_scrolled_choice_cost_cancel_water_and_collision() {
        let mut t = Town { map: Map::blank(32), ..default() };
        let mut o = Object::at("Villager", 0, 0, 0);
        o.person = Some(Box::new(crate::town_colony::Person::new(&t.map, &o, 0)));
        let mut f = town_health::fighter(&o);
        for i in 0..20 { f.take_slot(i); }
        f.store(inventory::BERRIES, 1, None, 0).unwrap();
        f.put_in(0, inventory::Loot { item: inventory::BLACKBERRIES, qty: 2, wear: 0, origin: 0, pack: None, fish: None }).unwrap();
        o.person.as_mut().unwrap().equipment.sync(&f);
        t.map.objects.push(o);
        let mut a = player(&t, vec3(0.5, 0., 0.5));
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state = bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker = state.get_mut(&mut world);
        let ray = Some(Ray3d::new(vec3(1.5, 4., 0.5), Dir3::NEG_Y));
        let mut press = ButtonInput::default();
        press.press(KeyCode::KeyE);
        let mut dirty = false;
        for cancel in [true, false] {
            a.use_cursor(&mut t, &default(), 0., ray, &picker, &mut dirty, 0.);
            assert!(a.use_label(0).contains("Plant red berry"));
            a.use_cursor(&mut t, &press, -1., ray, &picker, &mut dirty, 0.);
            a.use_cursor(&mut t, &default(), 0., None, &picker, &mut dirty, 1.);
            assert!(a.use_label(0).contains("Planting    50%"));
            assert_eq!(t.map.objects.len(), 1);
            if cancel { t.map.cell(IVec2::X).kind = "Water".into(); }
            a.use_cursor(&mut t, &default(), 0., None, &picker, &mut dirty, 1.);
            let f = town_health::fighter(&t.map.objects[0]);
            assert_eq!(f.berries, 1);
            assert_eq!(f.packed_count(inventory::BLACKBERRIES), if cancel { 2 } else { 1 });
            assert_eq!(dirty, !cancel);
            t.map.cell(IVec2::X).kind = "Grass".into();
        }
        assert_eq!(t.map.objects[1].kind, "Blackberry bush");
        // Bushes use soft foliage bounds rather than a solid climbable box.
        let bush_radius = |town: &Town| {
            let scene = Scene::build(town);
            let (top, level, radius) = scene.foliage[&IVec2::X][0];
            assert!(scene.touches_foliage(top.with_y(0.), level));
            radius - BODY_RADIUS
        };
        let small = bush_radius(&t);
        assert!(crate::town_harvest::advance_growth(&mut t.map, 1.2 * crate::town_colony::DAY_SECONDS).1);
        assert!(bush_radius(&t) > small * 3.);
        a.use_cursor(&mut t, &default(), 0., ray, &picker, &mut dirty, 0.);
        assert!(a.planting_marker(&t.map).is_none());
    }

    #[test]
    fn bush_search_tap_progress_cancel_and_finish() {
        let mut t = Town { map: Map::blank(32), ..default() };
        let mut o = Object::at("Villager", 0, 0, 0);
        o.person = Some(Box::new(crate::town_colony::Person::new(&t.map, &o, 0)));
        t.map.objects.push(o);
        t.map.objects.push(Object::at("Bush", 1, 0, 0));
        let mut a = player(&t, vec3(0.5, 0., 0.5));
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state = bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker = state.get_mut(&mut world);
        let ray = Some(Ray3d::new(vec3(1.5, 4., 0.5), Dir3::NEG_Y));
        let mut press = ButtonInput::default();
        press.press(KeyCode::KeyE);
        let mut dirty = false;
        for cancel in [true, false] {
            a.use_cursor(&mut t, &press, 0., ray, &picker, &mut dirty, 0.);
            assert_eq!(a.search_progress(), Some(0.));
            a.use_cursor(&mut t, &default(), 0., None, &picker, &mut dirty, 1.25);
            assert_eq!(a.search_progress(), Some(0.5));
            assert!(!dirty && t.map.objects[1].harvest.is_none());
            let mut keys = ButtonInput::default();
            if cancel { keys.press(KeyCode::KeyW); }
            a.use_cursor(&mut t, &keys, 0., None, &picker, &mut dirty, 1.25);
            assert!(a.search_progress().is_none());
            assert_eq!(dirty, !cancel);
            assert_eq!(crate::town_harvest::bush_ready(&t.map.objects[1]), cancel);
            assert_eq!(t.brush_fall.take().is_some(), !cancel);
        }
        dirty = false;
        a.use_cursor(&mut t, &press, 0., ray, &picker, &mut dirty, 0.);
        assert!(!a.use_label(0).contains("Search bush"));
        assert!(!dirty && a.search_progress().is_none());

        // Replace the cleared bush and grow a fresh one to maturity.
        t.map.objects[1] = Object::at("Bush", 1, 0, 0);
        crate::town_harvest::advance(&mut t.map, 70. * 60.);
        let outer = Some(Ray3d::new(vec3(2.05, 4., 0.5), Dir3::NEG_Y));
        a.use_cursor(&mut t, &default(), 0., outer, &picker, &mut dirty, 0.);
        assert!(a.use_label(0).contains("Pick ") && a.use_label(0).ends_with("berries"));
        a.use_cursor(&mut t, &press, 0., outer, &picker, &mut dirty, 0.);
        a.use_cursor(&mut t, &default(), 0., None, &picker, &mut dirty, 1.25);
        assert!(a.use_label(0).contains("Picking berries    50%"));
        assert!(!dirty);
        a.use_cursor(&mut t, &default(), 0., None, &picker, &mut dirty, 1.25);
        assert!(dirty && a.search_progress().is_none());
        assert!(t.brush_fall.is_none());
        let f = town_health::fighter(&t.map.objects[0]);
        let item = crate::town_harvest::berry_item(&t.map.objects[1]);
        let count = match item {
            inventory::BLUEBERRIES => f.blueberries,
            inventory::BLACKBERRIES => f.blackberries,
            _ => f.berries,
        };
        assert_eq!(count + f.packed_count(item), 2);
        assert!(crate::town_harvest::advance(&mut t.map, 0.01).is_empty());
        a.use_cursor(&mut t, &default(), 0., ray, &picker, &mut dirty, 0.);
        assert!(a.use_label(0).contains("Search bush"));
    }

    #[test]
    fn room_props_block_their_new_position_after_rotation_and_reload() {
        for kind in ["Stool","Crib","Large table","Door bar","Medicine cabinet","Forge","Weapon rack","Artwork"] {
            let mut t = Town { map:Map::blank(32), ..default() };
            t.map.objects.push(Object::at(kind,0,0,1));
            let center=t.map.objects[0].center();
            let mut pawn=player(&t,center-Vec3::X*3.);
            let (height,half)=town_land::craft_fixture_collider(kind).unwrap();
            assert!(pawn.blocked(center,0),"{kind}");
            assert!(!pawn.blocked(center+Vec3::Y*(height+0.3),0),"{kind}");
            assert!(!pawn.blocked(center-Vec3::X*(half.y+0.6),0),"{kind}");
            t.map.objects[0].x=5;
            t.map=serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
            pawn.scene=Scene::build(&t);
            assert!(!pawn.blocked(center,0),"{kind}");
            assert!(pawn.blocked(center+Vec3::X*5.,0),"{kind}");
        }
    }

    #[test]
    fn cooking_fixtures_keep_rotated_collision_after_relocation_and_reload() {
        for kind in ["Grain Grinder", "Fireplace", "Firepit", "Crafting Bench", "Spinner", "Tanning Rack", "Sawbench"] {
            let mut map = Map::blank(32);
            let object = Object::at(kind, 0, 0, 1);
            map.objects.push(object);
            let t = Town { map, ..default() };
            let mut pawn = player(&t, vec3(-0.5, 0., 0.5));
            assert!(pawn.blocked(vec3(0.5, 0., 0.5), 0), "{kind}");
            let above = if kind == "Tanning Rack" { 1.6 } else { 1.3 };
            assert!(!pawn.blocked(vec3(0.5, above, 0.5), 0), "{kind}");
            if town_land::craft_fixture_collider(kind).is_some() {
                // A quarter turn moves the long side from X to Z.
                pawn.position = vec3(0.5, 0., 1.5);
                assert!(pawn.blocked(vec3(0.5, 0., 1.12), 0), "{kind}");
                pawn.position = vec3(1.5, 0., 0.5);
                assert!(!pawn.blocked(vec3(1.12, 0., 0.5), 0), "{kind}");
                pawn.position = vec3(-0.5, 0., 0.5);
            }
            let mut map = t.map.clone();
            map.objects[0].x = 2;
            let map = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
            let t = Town { map, ..default() };
            pawn.scene = Scene::build(&t);
            assert!(!pawn.blocked(vec3(0.5, 0., 0.5), 0), "{kind}");
            assert!(pawn.blocked(vec3(2.5, 0., 0.5), 0), "{kind}");
        }
    }

    #[test]
    fn scenery_in_a_pit_supports_feet_without_blocking_the_air_above() {
        let mut t = Town { map: Map::blank(32), ..default() };
        t.map.cell(IVec2::ZERO).height = -4;
        t.map.objects.push(Object::at("Rock", 0, 0, 0));
        t.map.objects.push(Object::at("Bush", 1, 0, 0));
        t.map.objects.push(Object::at("Flowers", 2, 0, 0));
        let mut a = player(&t, vec3(-0.5, 0., 0.5));
        // Leave enough walking time for the bush's half-speed movement penalty.
        for i in 0..200 {
            a.step(&t, Vec3::X, false, i == 0, 0.01, &[]);
            assert!(a.position.y >= 0., "fell short at {:?}", a.position);
        }
        assert!(a.position.x > 3.);
        let top = a.scene.rocks[&IVec2::ZERO].iter()
            .max_by(|a,b| a.center.y.total_cmp(&b.center.y)).unwrap().center;
        assert!(top.y > -1. && top.y < 0.);
        a.position = top.with_y(0.);
        a.velocity = Vec3::ZERO;
        for _ in 0..60 {
            a.step(&t, Vec3::ZERO, false, false, 0.01, &[]);
        }
        assert!((a.position.y - top.y).abs() < 0.001);
        t.map.objects.remove(0);
        a.scene = Scene::build(&t);
        for _ in 0..60 {
            a.step(&t, Vec3::ZERO, false, false, 0.01, &[]);
        }
        assert_eq!(a.position.y, -1.);
    }

    #[test]
    fn jump_across_or_into_one_tile_hole_and_back_out() {
        let mut t = Town { map: Map::blank(24), ..default() };
        t.map.cell(IVec2::ZERO).height = -4;
        for (start, dir) in [
            (vec3(-0.01, 0., 0.5), Vec3::X),
            (vec3(-0.5, 0., -0.5), (Vec3::X + Vec3::Z).normalize()),
            (vec3(-0.01, 0., -0.01), (Vec3::X + Vec3::Z).normalize()),
        ] {
            let mut a = player(&t, start);
            let mut peak = 0.0_f32;
            for i in 0..90 {
                a.step(&t, dir, false, i == 0, 0.01, &[]);
                peak = peak.max(a.position.y);
            }
            assert!(peak > 0.45 && a.position.x > 1. && a.position.y == 0.);
        }
        for jump in [false, true] {
            let mut a = player(&t, vec3(-0.01, 0., 0.5));
            for i in 0..110 {
                let dir = if i < 12 { Vec3::X } else { Vec3::ZERO };
                a.step(&t, dir, false, jump && i == 0, 0.01, &[]);
            }
            assert_eq!(cell(a.position), IVec2::ZERO);
            assert_eq!(a.position.y, -1.);
            for i in 0..90 {
                a.step(&t, Vec3::X, false, i == 0, 0.01, &[]);
            }
            assert!(a.position.x > 1. && a.position.y == 0.);
        }
    }

    #[test]
    fn exterior_door_steps_follow_edits_and_support_walking() {
        let mut t = Town { map: Map::blank(32), ..default() };
        let mut house = Object::at("Cottage", -2, -4, 0);
        house.group = 1;
        t.map.objects.push(house);
        assert!(Scene::build(&t).door_steps.is_empty());
        t.map.cell(ivec2(-2, -4)).height = 5;
        let mut a = player(&t, vec3(0.5, 0., 3.2));
        assert_eq!(a.scene.door_steps.len(), 5);
        let key = a.scene.blocks.iter().find_map(|b| b.door).unwrap();
        for _ in 0..190 { a.step(&t, Vec3::NEG_Z, false, false, 0.01, &[]); }
        assert!(a.position.z > 0. && a.position.z < 0.6, "{:?}", a.position);
        assert!((a.position.y - 1.37).abs() < 0.01);
        a.doors.insert(key);
        for _ in 0..50 { a.step(&t, Vec3::NEG_Z, false, false, 0.01, &[]); }
        assert!(a.position.z < -0.4 && (a.position.y - 1.37).abs() < 0.01);
        for _ in 0..220 { a.step(&t, Vec3::Z, false, false, 0.01, &[]); }
        assert!(a.position.z > 2.8 && a.position.y.abs() < 0.01, "{:?}", a.position);
        t.map.cell(ivec2(-2, -4)).height = 0;
        assert!(Scene::build(&t).door_steps.is_empty());
    }

    #[test]
    fn mining_stair_keys_change_floor_and_walker_stops_at_rock() {
        let mut world=World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state=bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker=state.get_mut(&mut world);
        let mut t=Town{map:Map::blank(24),..default()};
        for x in 0..=2 {
            let tile=t.map.cell(ivec2(x,0));
            tile.add_floor(-12);
            tile.add_floor(-24);
        }
        t.map.cell(IVec2::ZERO).stairs=vec![0,-12];
        let mut o=Object::at("Villager",0,0,0);
        o.person=Some(Box::new(crate::town_colony::Person::new(&t.map,&o,0)));
        t.map.objects.push(o);
        let mut e=Edit{player:Some(player(&t,vec3(0.5,0.,0.5))),..default()};
        for (key,h) in [(KeyCode::PageDown,-12),(KeyCode::PageDown,-24),
                         (KeyCode::PageUp,-12),(KeyCode::PageUp,0),(KeyCode::PageDown,-12)] {
            let mut keys=ButtonInput::default();
            keys.press(key);
            walk(&mut t,&mut e,&keys,0.02,false,Vec2::ZERO,0.,None,&picker);
            assert_eq!(t.map.view_floor,(h!=0).then_some(h));
            assert_eq!(e.player.as_ref().unwrap().position.y,h as f32*0.25);
        }
        let p=e.player.as_mut().unwrap();
        for _ in 0..160 {p.step(&t,Vec3::X,false,false,0.01,&[]);}
        assert!((2.4..3.).contains(&p.position.x),"{:?}",p.position);
        assert_eq!(p.position.y,-3.);
    }

    #[test]
    fn walk_two_height_steps_and_jump_three() {
        let mut t = Town {
            map: Map::blank(24),
            ..default()
        };
        for x in 1..6 {
            t.map.cell(ivec2(x, 0)).height = if x == 1 { 2 } else { 5 };
        }
        let mut a = player(&t, vec3(0.5, 0., 0.5));
        for _ in 0..40 {
            a.step(&t, Vec3::X, false, false, 0.01, &[]);
        }
        assert_eq!(a.position.y, 0.5);
        assert_eq!(a.air, 0.);
        for _ in 0..40 {
            a.step(&t, Vec3::X, false, false, 0.01, &[]);
        }
        assert!(a.position.x < 2.);
        for i in 0..85 {
            a.step(&t, Vec3::X, false, i == 0, 0.01, &[]);
        }
        assert_eq!(a.position.y, 1.25);
        let tile = t.map.cell(IVec2::ZERO);
        tile.kind = "Water".into();
        tile.depth = 9;
        assert_eq!(a.scene.surface(&t.map, Vec3::ZERO, 0), Some((-1.02, true)));
    }

    #[test]
    fn terrain_stairs_walk_from_surface_to_cut_and_back() {
        let mut t = Town { map: Map::blank(24), ..default() };
        t.map.cell(ivec2(0, 1)).height = -6;
        t.map.cell(ivec2(0, 2)).height = -12;
        let mut stairs = Object::at("Stairs", 0, 0, 0);
        assert!(crate::construction::fit_terrain_access(&t.map, &mut stairs, IVec2::ZERO, 0));
        assert_eq!((stairs.w, stairs.d, stairs.mine_floor, stairs.access_top), (1, 3, Some(-12), Some(0)));
        assert!(t.map.place(stairs).is_some());
        let link = crate::construction::access(&t.map, &t.map.objects[0]).unwrap();
        let mut a = player(&t, link.head);
        for (dir, destination) in [(Vec3::Z, link.foot), (Vec3::NEG_Z, link.head)] {
            a.step(&t, dir, false, false, 0.01, &[]);
            assert!(a.climb.is_some());
            for _ in 0..200 {
                if a.climb.is_none() { break; }
                a.step(&t, Vec3::ZERO, false, false, 0.01, &[]);
            }
            assert!(a.position.distance(destination) < 0.001);
        }
    }

    #[test]
    fn fitted_access_walks_or_climbs_to_the_selected_storey() {
        for kind in ["Stairs", "Ladder"] {
            let mut t = Town { map: Map::blank(24), ..default() };
            let mut deck = Object::at("Floor", 0, 0, 0);
            deck.level = 2;
            deck.rails = 15;
            t.map.objects.push(deck);
            let mut connector = Object::at(kind, 0, 0, 0);
            assert!(crate::construction::fit_access(&t.map, &mut connector, IVec2::ZERO, 2));
            t.map.objects.push(connector);
            let link = crate::construction::access(&t.map, &t.map.objects[1]).unwrap();
            let mut a = player(&t, link.foot);
            for (dir, level, destination) in [(Vec3::NEG_Z, 2, link.head), (Vec3::Z, 0, link.foot)] {
                if kind == "Ladder" {
                    a.step(&t, dir, false, false, 0.01, &[]);
                    assert!(a.climb.is_none());
                    a.interact(&mut t, true, interaction::Target::Link(0));
                } else {
                    a.step(&t, dir, false, false, 0.01, &[]);
                }
                assert!(a.climb.is_some(), "{kind} toward level {level}");
                while a.climb.is_some() {
                    a.step(&t, Vec3::ZERO, false, false, 0.01, &[]);
                }
                assert_eq!(a.level, level);
                assert!(a.position.distance(destination) < 0.001);
            }
        }
    }

    #[test]
    fn walking_into_stairs_climbs_in_both_directions() {
        let mut t = Town {
            map: Map::blank(24),
            ..default()
        };
        let mut room = Object::at("Cottage", -2, -2, 0);
        room.group = 1;
        t.map.connector(&room);
        t.map.objects.push(room.clone());
        room.level = 1;
        t.map.objects.push(room);
        let mut a = player(&t, vec3(-0.5, 0.12, 1.25));
        for (dir, level) in [(Vec3::NEG_Z, 1), (Vec3::Z, 0)] {
            for _ in 0..110 {
                a.step(&t, dir, false, false, 0.01, &[]);
            }
            assert_eq!(a.level, level);
            assert!((a.position.y - (LEVEL * level as f32 + 0.12)).abs() < 0.001);
        }
    }

    #[test]
    fn shore_fishing_requires_a_live_bite_and_keeps_the_selected_fish() {
        let mut t = Town { map: Map::blank(24), ..default() };
        let mut o = Object::at("Villager", 0, 0, 0);
        o.person = Some(Box::new(crate::town_colony::Person::new(&t.map, &o, 0)));
        t.map.objects.push(o);
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        let at = vec3(0.5, -0.22, 0.5);
        let fish = crate::town_fish::Catch { key: [0,0,0], item: inventory::PERCH };
        let id = world.spawn((fish, GlobalTransform::from_translation(at), InheritedVisibility::VISIBLE)).id();
        let mut state = bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker = state.get_mut(&mut world);
        let mut actor = player(&t, at + Vec3::Z * 4.);
        for x in -2..=2 { for z in -2..=3 {
            t.map.cell(ivec2(x,z)).kind = "Water".into();
        }}
        let ray = Some(Ray3d::new(at + Vec3::Y*4. + Vec3::X*0.45,Dir3::NEG_Y));
        let mut press = ButtonInput::default();
        press.press(KeyCode::KeyE);
        let mut dirty = false;
        let gear = &mut t.map.objects[0].person.as_mut().unwrap().equipment;
        gear.outfit(1);
        assert!(gear.equip_fishing_rod());
        let mut mouse = ButtonInput::default();
        mouse.press(MouseButton::Left);
        actor.rod_buttons(&mouse,true);
        actor.use_cursor(&mut t,&press,0.,ray,&picker,&mut dirty,0.);
        assert!(actor.fishing_pose().is_some() && dirty);
        assert!(actor.lure_motion().is_none());
        assert!((actor.fishing_pose().unwrap().0.x-0.95).abs()<0.001);
        let mut nibbled = false;
        let mut pos = at;
        for _ in 0..1100 {
            let mut keys = ButtonInput::default();
            let label = actor.use_label(0);
            if label.starts_with("Nibble") { nibbled = true; }
            mouse.reset_all();
            if label.starts_with("Bite!") { assert!(nibbled); mouse.press(MouseButton::Left); }
            if label.contains("Hold LMB") { mouse.press(MouseButton::Left); }
            actor.rod_buttons(&mouse,true);
            let x = if label.contains("mouse left") { 200. } else if label.contains("mouse right") { 600. } else { 400. };
            actor.steer_rod(Some(vec2(x,300.)),800.);
            // Opposite keyboard input must never override cursor steering.
            keys.press(if x < 400. { KeyCode::KeyD } else { KeyCode::KeyA });
            if let Some((_, target, true)) = actor.lure_motion() {
                let v = crate::town_fish::lure_velocity(pos.xz(),target.xz(),true);
                pos += vec3(v.x,0.,v.y)/60.;
                *world.get_mut::<GlobalTransform>(id).unwrap() = GlobalTransform::from_translation(pos);
            }
            let picker = state.get_mut(&mut world);
            actor.use_cursor(&mut t,&keys,0.,None,&picker,&mut dirty,1./60.);
            if pos.xz().distance(actor.position.xz()) > 1.38 {
                assert!(t.map.caught.is_empty());
            }
            if actor.fishing_pose().is_none() { break; }
        }
        assert_eq!(t.map.held_fish,Some(fish.key));
        let picker = state.get_mut(&mut world);
        actor.use_cursor(&mut t,&default(),0.,None,&picker,&mut dirty,5.);
        assert!(t.map.caught.is_empty() && actor.landing().is_some());
        mouse.reset_all();
        mouse.press(MouseButton::Left);
        actor.rod_buttons(&mouse,true);
        actor.use_cursor(&mut t,&default(),0.,None,&picker,&mut dirty,0.01);
        assert!(actor.landing().is_none() && t.map.held_fish.is_none());
        assert!(t.map.caught.contains(&fish.key));
        assert_eq!(fish.collect(&mut t.map, 0), "Already caught");
    }

    #[test]
    fn catch_each_swimmer_with_e_and_prevent_repeat_catches_after_reload() {
        let mut t=Town{map:Map::blank(24),..default()};
        let mut o=Object::at("Villager",0,0,0);
        o.person=Some(Box::new(crate::town_colony::Person::new(&t.map,&o,0)));
        t.map.objects.push(o);
        for (i,item) in (inventory::FROG..=inventory::TURTLE).enumerate().chain([(7,inventory::FISH)]) {
            let mut world=World::new();
            world.init_resource::<Assets<Mesh>>();
            let at=vec3(0.5,-0.22,0.5);
            let catch=crate::town_fish::Catch {key:[0,0,i as i32],item};
            world.spawn((catch,GlobalTransform::from_translation(at),InheritedVisibility::VISIBLE));
            let mut state=bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
            let picker=state.get_mut(&mut world);
            let mut actor=player(&t,at+Vec3::Z);
            actor.swim=1.;
            let mut e=Edit{player:Some(actor),..default()};
            let ray=Some(Ray3d::new(at+Vec3::Y*4.,Dir3::NEG_Y));
            let mut keys=ButtonInput::default();
            keys.press(KeyCode::KeyE);
            walk(&mut t,&mut e,&keys,0.01,false,Vec2::ZERO,0.,ray,&picker);
            assert!(t.map.caught.contains(&catch.key));
            t.map=serde_json::from_str(&serde_json::to_string(&t.map).unwrap()).unwrap();
            assert_eq!(catch.collect(&mut t.map,0),"Already caught");
            let f=crate::town_health::fighter(&t.map.objects[0]);
            assert_eq!(f.food[1],0);
            assert!(f.bag.contains(&Some(item)) || f.contents(0).iter().any(|(_,v)|v.item==item));
        }
    }

    #[test]
    fn river_cursor_e_collects_while_swimming_and_from_shore() {
        let mut t=Town{map:Map::blank(24),..default()};
        let mut o=Object::at("Villager",0,0,0);
        o.person=Some(Box::new(crate::town_colony::Person::new(&t.map,&o,0)));
        t.map.objects.push(o);
        let mut world=World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state=bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker=state.get_mut(&mut world);
        let mut f=crate::town_health::fighter(&t.map.objects[0]);
        f.wear(31);
        t.map.objects[0].person.as_mut().unwrap().equipment.sync(&f);
        for (i,item) in [inventory::ROCK,inventory::STICK,inventory::LOG].into_iter().enumerate(){
            let cell=ivec2(i as i32,0);
            t.map.cell(cell).kind="Water".into();
            let r=(0..2000).find_map(|seed|{
                t.map.seed=Some(seed);
                crate::town_fish::river::find(&t.map,cell).filter(|r|r.item==item)
            }).unwrap();
            let pos=if i==0{r.at.with_y(-0.8)}else{r.at.with_y(0.)+Vec3::Z};
            let mut actor=player(&t,pos);
            actor.swim=if i==0{1.}else{0.};
            let mut e=Edit{player:Some(actor),..default()};
            let ray=Some(Ray3d::new(r.aim()+Vec3::Y*4.,Dir3::NEG_Y));
            let mut keys=ButtonInput::default();
            keys.press(KeyCode::KeyE);
            walk(&mut t,&mut e,&keys,0.01,false,Vec2::ZERO,0.,ray,&picker);
            assert!(t.map.gathered.contains(&cell.to_array()));
            assert!(e.dirty);
        }
        let f=crate::town_health::fighter(&t.map.objects[0]);
        assert_eq!((f.rocks,f.wood[0],f.wood[2]),(1,1,1));
    }

    #[test]
    fn crate_cursor_requests_storage_for_the_aimed_crate() {
        let mut t = Town { map: Map::blank(24), ..default() };
        let mut o = Object::at("Villager", -1, 0, 0);
        o.person = Some(Box::new(crate::town_colony::Person::new(&t.map, &o, 0)));
        t.map.objects.push(o);
        t.map.objects.push(Object::at("Crate", 0, 0, 0));
        let mut e = Edit { player: Some(player(&t, vec3(-0.5, 0., 0.5))), ..default() };
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state = bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker = state.get_mut(&mut world);
        let ray = Some(Ray3d::new(vec3(0.5, 5., 0.5), Dir3::NEG_Y));
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyE);
        walk(&mut t, &mut e, &keys, 0.01, false, Vec2::ZERO, 0., ray, &picker);
        assert_eq!(t.crate_focus, Some(1));
        assert_eq!(t.command.as_deref(), Some("Items"));
    }

    #[test]
    fn arena_chest_prefers_aim_then_nearest_reachable_storage() {
        let mut t = Town { map: Map::blank(24), ..default() };
        let mut o = Object::at("Villager", -1, 0, 0);
        o.person = Some(Box::new(crate::town_colony::Person::new(&t.map, &o, 0)));
        t.map.objects.push(o);
        t.map.objects.push(Object::at("Chest", 0, 0, 0));
        t.map.objects.push(Object::at("Chest", -3, 0, 0));
        let mut a = player(&t, vec3(-0.5, 0., 0.5));
        a.sight.arena = 1;
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state = bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker = state.get_mut(&mut world);
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyE);
        let mut dirty = false;
        for (x, id) in [(-2.5, 2), (6.5, 1)] {
            let ray = Some(Ray3d::new(vec3(x, 5., 0.5), Dir3::NEG_Y));
            a.use_cursor(&mut t, &keys, 0., ray, &picker, &mut dirty, 0.);
            assert_eq!(t.crate_focus.take(), Some(id));
            assert_eq!(t.command.take().as_deref(), Some("Items"));
        }
        a.position = vec3(7.5, 0., 0.5);
        a.use_cursor(&mut t, &keys, 0., None, &picker, &mut dirty, 0.);
        assert_eq!(t.crate_focus, None);
    }

    #[test]
    fn bed_cursor_fast_forwards_across_midnight_and_e_wakes_without_target() {
        use crate::town_colony::{Person, test_advance};
        let mut t = Town {
            map: Map::blank(24),
            ..default()
        };
        let mut villager = Object::at("Villager", -1, 0, 0);
        villager.person = Some(Box::new(Person::new(&t.map, &villager, 0)));
        t.map.objects.push(villager);
        t.map.objects.push(Object::at("Bed", 0, 0, 0));
        // Isolate the bed clock from a predator alarm in the default starter herd.
        t.map.colony.fauna = crate::town_fauna::wilderness();
        t.map.colony.minutes = 1434.;
        t.map.colony.speed = 2;
        let pos = vec3(-0.5, 0., 0.5);
        let mut e = Edit {
            player: Some(player(&t, pos)),
            ..default()
        };
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut state = bevy::ecs::system::SystemState::<hit::HitTest>::new(&mut world);
        let picker = state.get_mut(&mut world);
        let ray = Some(Ray3d::new(vec3(0.5, 5., 1.), Dir3::NEG_Y));
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyE);
        walk(&mut t, &mut e, &keys, 0.01, false, Vec2::ZERO, 0., ray, &picker);
        keys.clear();
        keys.release(KeyCode::KeyE);
        walk(&mut t, &mut e, &keys, 0.01, false, Vec2::ZERO, 0., ray, &picker);
        assert!(e.player.as_ref().unwrap().sleeping(&t.map));
        test_advance(&mut t, &mut e, 10);
        let awake_at = (1434.0_f32 + 30. * 1440. / crate::town_colony::DAY_SECONDS).rem_euclid(1440.);
        assert!((t.map.colony.minutes - awake_at).abs() < 0.1,
            "minutes={} expected={} days={} sleeping={} position={:?} speed={}",
            t.map.colony.minutes, awake_at, t.map.colony.fish_growth_days,
            e.player.as_ref().unwrap().sleeping(&t.map), e.player.as_ref().unwrap().position,
            t.map.colony.speed);
        keys.clear();
        keys.press(KeyCode::KeyE);
        walk(&mut t, &mut e, &keys, 0.01, false, Vec2::ZERO, 0., None, &picker);
        assert!(!e.player.as_ref().unwrap().sleeping(&t.map));
        assert_eq!(e.player.as_ref().unwrap().position, pos);
        test_advance(&mut t, &mut e, 1);
        let manual_step = 0.1 * 2. * 1440. / crate::town_colony::DAY_SECONDS;
        assert!((t.map.colony.minutes - (awake_at + manual_step)).abs() < 0.1);
    }

    #[test]
    fn side_entry_into_stairwell_falls_to_lower_floor() {
        let mut t = Town {
            map: Map::blank(24),
            ..default()
        };
        let mut room = Object::at("Cottage", -2, -2, 0);
        room.group = 1;
        t.map.connector(&room);
        t.map.objects.push(room.clone());
        room.level = 1;
        t.map.objects.push(room);
        let mut a = player(&t, vec3(0.14, LEVEL + 0.12, -0.5));
        a.level = 1;
        for _ in 0..18 {
            a.step(&t, Vec3::NEG_X, false, false, 0.01, &[]);
        }
        assert!(a.air > 0. && a.position.y < LEVEL + 0.12 && a.position.y > 0.12);
        for _ in 0..90 {
            a.step(&t, Vec3::ZERO, false, false, 0.01, &[]);
        }
        assert_eq!(a.level, 0);
        assert_eq!(a.position.y, 0.12);
        assert!(a.climb.is_none());
    }

    #[test]
    fn stairs_require_clear_upper_landing() {
        let mut t = Town {
            map: Map::blank(24),
            ..default()
        };
        let mut house = Object::at("Cottage", -2, -2, 0);
        house.group = 1;
        t.map.connector(&house);
        t.map.objects.push(house.clone());
        house.level = 1;
        t.map.objects.push(house);
        let mut crate_obj = Object::at("Crate", -1, -2, 0);
        crate_obj.level = 1;
        t.map.objects.push(crate_obj);
        let mut a = player(&t, vec3(-0.5, 0.12, 0.5));
        a.interact(&mut t, true, interaction::Target::Link(0));
        assert!(a.climb.is_none());
        t.map.objects.pop();
        a.scene = Scene::build(&t);
        a.interact(&mut t, true, interaction::Target::Link(0));
        for _ in 0..100 {
            a.step(&t, Vec3::ZERO, false, false, 0.01, &[]);
        }
        assert_eq!(a.level, 1);
        assert_eq!(a.position.y, LEVEL + 0.12);
    }
}

use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use hearth_materials::Sight;
pub(super) use hearth_materials::{Veil, install_vision};
#[derive(Component)]
pub(crate) struct SightCamera;
impl Player {
    pub(super) fn refresh_region(&mut self, town: &Town) {
        self.scene = Scene::build(town);
    }
    pub(crate) fn sees(&self, pos: Vec3, level: i32) -> bool {
        if level != self.level {
            return false;
        }
        self.in_sight((pos - self.position).xz(), 0.)
    }
    fn in_sight(&self, d: Vec2, margin: f32) -> bool {
        let r = d.length();
        let a = d.x.atan2(d.y);
        (r < 1.2 || (a - self.heading).cos() > 0.42) && r <= self.sight.range(a) + margin
    }
    #[cfg(test)]
    fn trace(&mut self) {
        self.trace_open(&self.doors.clone());
    }
    #[cfg(test)]
    fn trace_open(&mut self, open: &HashSet<Door>) {
        self.trace_distance(open, BASE_SIGHT);
    }
    fn trace_distance(&mut self, open: &HashSet<Door>, reach: f32) {
        let mut sight = Sight::default();
        sight.pose = vec4(
            self.position.x,
            self.position.z,
            self.heading,
            self.position.y,
        );
        let walls: Vec<_> = self
            .scene
            .blocks
            .iter()
            .filter(|b| {
                b.opaque
                    && b.level == self.level
                    && !b.door.is_some_and(|d| open.contains(&d))
                    && (b.center - self.position).xz().length() < reach + b.half.length()
            })
            .map(|b| (b, (b.inverse * (self.position - b.center)).xz()))
            .collect();
        // A single window gives a view into or out of a room. Stop at
        // the second pane so aligned windows don't expose the far yard.
        let panes: Vec<_> = self.scene.edges.iter()
            .filter(|e| e.kind == windows::Kind::Pane && e.key.1 == self.level)
            .map(|e| ((e.center - self.position).xz(), e.normal.xz()))
            .filter(|(delta, _)| delta.length_squared() <= (reach + 0.5).powi(2))
            .collect();
        for i in 0..512 {
            let a = i as f32 * std::f32::consts::TAU / 512.;
            let dir = vec3(a.sin(), 0., a.cos());
            let mut end = reach;
            for &(b, origin) in &walls {
                let mut v = (b.inverse * dir).xz();
                for j in 0..2 {
                    if v[j].abs() < 0.000001 {
                        v[j] = 0.000001;
                    }
                }
                let near = (-b.half - origin) / v;
                let far = (b.half - origin) / v;
                let enter = near.min(far).max_element().max(0.);
                if near.max(far).min_element() >= enter {
                    end = end.min(enter);
                }
            }
            let mut first = end;
            for &(delta, normal) in &panes {
                let denom = dir.xz().dot(normal);
                if denom.abs() < 0.00001 {
                    continue;
                }
                let distance = delta.dot(normal) / denom;
                if distance <= 0. || distance >= end {
                    continue;
                }
                let offset = (dir.xz() * distance - delta).perp_dot(normal).abs();
                if offset <= 0.5 {
                    if offset >= 0.39 {
                        end = distance; // solid frame
                    } else {
                        end = first.max(distance).min(end);
                        first = first.min(distance);
                    }
                }
            }
            sight.rays[i / 4][i % 4] = end;
        }
        self.sight = sight;
    }
}
pub(super) fn vision(
    mut commands: Commands,
    mut t: ResMut<Town>,
    mut edit: ResMut<Edit>,
    menu: Res<menu::Menu>,
    camera: Query<Entity, With<SightCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Veil>>,
    old: Query<(Entity, &MeshMaterial3d<Veil>)>,
    mut images: ResMut<Assets<Image>>,
    mut mask: Local<(u64, Option<Handle<Image>>)>,
) {
    let Ok(cam) = camera.single() else { return };
    let pitch = edit.pitch;
    let settlement = t.game_only
        && !t.choosing_map && t.map.size > 0;
    if t.active && !menu.open {
        t.refresh_rain_cover();
        let before = t.map.fog.discovered;
        t.map.update_fog(settlement);
        if settlement && t.map.fog.discovered != before { edit.dirty = true; }
    }
    if !t.active || menu.open || (!settlement && edit.player.is_none()) {
        for (e, _) in &old { commands.entity(e).try_despawn(); }
        if edit.player.is_none() { t.exterior.clear(); t.peel = None; }
        return;
    }
    let mask_changed = settlement && mask.0 != t.map.fog.sight;
    if mask_changed {
        use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
        let side = t.map.size as u32;
        let fog = &t.map.fog;
        if let Some(handle) = &mask.1
            && let Some(image) = images.get_mut(handle)
            && image.width() == side && image.height() == side
        {
            image.data.as_mut().unwrap().clone_from(&fog.pixels);
        } else {
            mask.1 = Some(images.add(Image::new(
                Extent3d { width: side, height: side, ..default() },
                TextureDimension::D2, fog.pixels.clone(), TextureFormat::R8Unorm, default(),
            )));
        }
        mask.0 = fog.sight;
    }
    let edit = &mut *edit;
    let mut sight = if let Some(p) = edit.player.as_mut() {
        let open = crate::town_light::open_doors(&t, Some(p));
        let range = sight_distance(&t.map.objects[p.index], 0.);
        p.trace_distance(&open, range);
        p.sight.arena = 0;
        p.sight.pose.w = 1. - 0.935 * t.night_factor();
        let cuts = p.cuts(&t, pitch);
        t.cut = if cuts.1.is_empty() { 99 } else { cuts.0 };
        t.exterior = cuts.2;
        t.peel = Some((cuts.0, cuts.1));
        p.sight.clone()
    } else {
        t.exterior.clear();
        t.peel = None;
        Sight { arena: 2, ..default() }
    };
    let settlement = if settlement {
        sight.arena = if edit.player.is_some() { 4 } else { 3 };
        sight.start = t.map.world_center - IVec2::splat(t.map.size / 2);
        mask.1.clone()
    } else { None };
    if let Ok((_, mat)) = old.single() {
        if !mask_changed && sight.arena == 3 && materials.get(&mat.0).is_some_and(|m|
            m.sight.arena == 3 && m.sight.start == sight.start && m.settlement == settlement)
        {
            return;
        }
        if let Some(m) = materials.get_mut(&mat.0) {
            m.sight = sight;
            m.settlement = settlement;
        }
    } else {
        commands.spawn((
            Mesh3d(meshes.add(Rectangle::new(640., 384.))),
            MeshMaterial3d(materials.add(Veil {
                sight, settlement,
            })),
            Transform::from_xyz(0., 0., -1.),
            ChildOf(cam),
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

#[cfg(test)]
#[test]
fn goblin_is_a_saved_controllable_settler(){
 let mut t=Town::default();t.map=Map::blank(24);t.active=true;
 t.selected=t.map.place(Object::at(fauna::GOBLIN,0,0,0));
 let mut e=Edit::default();
 assert!(fauna::awaken(&mut t.map));
 crate::town_colony::test_advance(&mut t,&mut e,5);
 assert!(t.map.objects[0].person.is_some());
 t.map=serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
 assert_eq!(crate::town_species::of(&t.map.objects[0]).species, crate::town_species::Species::Goblin);
 assert_eq!(t.map.objects[0].kind, "Villager");
 assert_eq!(t.map.objects[0].person.as_ref().unwrap().equipment.weapon, inventory::STAFF);
 let mut f = crate::Fighter::new(-1.);
 t.map.objects[0].person.as_ref().unwrap().equipment.apply(&mut f);
 f.bag[25] = Some(inventory::SWORD);
 f.weapon = inventory::SWORD;
 t.map.objects[0].person.as_mut().unwrap().equipment.sync(&f);
 crate::town_colony::test_advance(&mut t,&mut e,1);
 assert_eq!(t.map.objects[0].person.as_ref().unwrap().equipment.weapon, inventory::SWORD);
 t.map.objects[0].person.as_ref().unwrap().equipment.apply(&mut f);
 assert!(f.bag.contains(&Some(inventory::STAFF)));
 let staff = f.bag.iter().position(|v| *v == Some(inventory::STAFF)).unwrap();
 if staff == 25 {
     let slot = (0..20).find(|&i| f.bag[i].is_none()).unwrap();
     f.bag.swap(25, slot);
 } 
 f.bag[25] = None;
 f.weapon = 3;
 t.map.objects[0].person.as_mut().unwrap().equipment.sync(&f);
 crate::town_colony::test_advance(&mut t,&mut e,1);
 assert_eq!(t.map.objects[0].person.as_ref().unwrap().equipment.weapon, inventory::STAFF);
 enter(&mut t,&mut e);
 assert_eq!(e.player.unwrap().index,0);
}

#[cfg(test)]
#[test]
fn sticks_are_weak_blunt_melee_weapons() {
    let stick = inventory::STICK;
    assert!(player_melee(stick));
    assert_eq!(melee_damage(stick), 2.);
    assert!(matches!(town_health::Injury::weapon(stick, melee_damage(stick)), town_health::Injury::Bruise));
}

#[cfg(test)]
#[test]
fn arena_punches_are_short_blunt_attacks() {
    assert!(player_melee(FISTS));
    assert!(!player_melee(inventory::TORCH));
    assert!(melee_reach(FISTS) < melee_reach(0));
    assert!(melee_damage(FISTS) < melee_damage(inventory::SWORD));
    assert!(matches!(town_health::Injury::weapon(FISTS, melee_damage(FISTS)), town_health::Injury::Bruise));
}

#[cfg(test)]
#[test]
fn staff_reach_beats_sword_and_favorites_hold_id_48() {
    assert!(melee_reach(inventory::STAFF) > melee_reach(inventory::SWORD));
    assert_eq!(1u64 << inventory::STAFF, 1 << 48);
    assert!(inventory::melee(inventory::STAFF));
    assert!(inventory::hand_item(inventory::STAFF));
}

#[test]
fn people_keep_card_and_control_after_reload() {
    let groups = crate::town_ui::categories::GROUPS.snapshot();
    let keys = &groups.iter().find(|g| g.0 == "People").unwrap().1;
    for &key in keys {
        let mut t = Town::default();
        t.map = Map::blank(24);
        t.active = true;
        t.selected = t.map.place(Object::at(key, 0, 0, 0));
        let mut e = Edit::default();
        fauna::awaken(&mut t.map);
        crate::town_colony::test_advance(&mut t, &mut e, 5);
        t.map = serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
        assert!(t.map.objects[0].person.is_some(), "{key}");
        assert_eq!(crate::town_species::of(&t.map.objects[0]).placement_key, key);
        enter(&mut t, &mut e);
        assert_eq!(e.player.unwrap().index, 0);
    }
}
