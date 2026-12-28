use super::*;
use serde::{Deserialize, Serialize};
pub const COLORS: [u32; 9] = [
    0xffffff, 0xb24c36, 0x467975, 0xca883d, 0x465677, 0x728349, 0x965675, 0x643f2c, 0xf5dcaa,
];
pub const LEVEL: f32 = 2.6;
pub(crate) const BUCKET_CAPACITY: u8 = 8;
fn bucket_empty(amount: &u8) -> bool { *amount == 0 }
pub use hearth_simulation::terrain::Tile;
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Object {
    // Blueprint-only fields. Cleared when the finished object enters the world.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) build_step: Option<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) build_paid: Vec<(usize, u16)>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) build_brush: bool,
    #[serde(default, skip_serializing_if = "kitchen_empty")]
    pub(crate) batches: u16,
    #[serde(default, skip_serializing_if = "rack_idle")]
    pub(crate) tan_remaining: f32,
    #[serde(default)]
    pub(crate) cook_meat: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) craft_rod: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) spin_cloth: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) cut_sticks: bool,
    #[serde(default, skip_serializing_if = "kitchen_empty")]
    pub(crate) alternate_batches: u16,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) station_reversed: bool,
    #[serde(default, skip_serializing_if = "kitchen_modes_empty")]
    pub(crate) keep_stock: [bool; 2],
    // Additional bench orders are keyed by a stable recipe row ID.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub(crate) bench_orders: std::collections::BTreeMap<usize, (u16, bool)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) bench_priority: Vec<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) access_top: Option<i32>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub mine_floor: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub injuries: Option<Box<crate::town_health::Vitals>>,
    #[serde(default)]
    pub(crate) breach_hits: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) squirrel_seed: Option<(usize,u8)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(alias="hare_life")]
    pub(crate) animal_life: Option<Box<crate::town_fauna::creatures::Life>>,
    #[serde(skip)]
    pub(crate) hop: Option<Box<crate::town_fauna::Hop>>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub(crate) flight: Option<Box<crate::town_land::birds::Flight>>,
    // None resumes roaming. A destination also serves as a hold order on arrival.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) dog_order: Option<[i32; 2]>,
    // Integer tile anchor plus a half-cell on either horizontal axis.
    #[serde(default)]
    pub half: [bool; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<Box<crate::town_colony::Person>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) bed_owner: Option<u64>,
    #[serde(default,skip_serializing_if="std::ops::Not::not")]
    pub(crate) prison_bed: bool,
    #[serde(default, skip_serializing_if = "bucket_empty")]
    pub(crate) bucket_water: u8,
    #[serde(default)]
    pub(crate) medical: bool,
    #[serde(default)]
    pub(crate) fire_order: u8,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub(crate) fire: Option<crate::town_fire::State>,
    #[serde(default,skip_serializing_if="std::ops::Not::not")]
    pub goblin: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) species: Option<crate::town_species::Species>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) resident_card: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work_order: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) relocate_to: Option<[i32; 2]>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) zone_crop: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) wild_crop: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) animal_order: Option<crate::settlement::animals::Mark>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub harvest: Option<Box<crate::town_harvest::State>>,
    #[serde(default)]
    pub tended: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bin: Option<Box<crate::town_storage::Bin>>,
    #[serde(default)]
    pub decor: bool,
    #[serde(default)]
    pub diagonal: bool,
    #[serde(default)]
    pub smoke: usize,
    #[serde(default)]
    pub hide_posts: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed_posts: Vec<[i32; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roof_colors: Vec<([i32; 2], usize)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roofs: Vec<([i32; 2], usize)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub walls: Vec<([i32; 2], usize, usize)>,
    // Room-relative wall address. Absent = closed, 1 = open, 2 = broken.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub windows: Vec<([i32; 2], usize, usize)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wall_finishes: Vec<([i32; 2], usize, usize)>,
    // Local tile, corner between side k and k+1, style (1 rounded, 2 diagonal).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub corners: Vec<([i32; 2], usize, usize)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<[i32; 2]>,
    #[serde(default)]
    pub rails: u8,
    #[serde(default)]
    pub custom_room: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) room_goal: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) double_height: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) relocate_level: Option<i32>,
    pub elevation: f32,
    pub group: u64,
    pub kind: String,
    pub x: i32,
    pub z: i32,
    pub w: i32,
    pub d: i32,     // min corner integer, extent x..x+w
    pub level: i32, // 0-based. buildings are one object per storey
    pub yaw: i32,   // clockwise quarter turns, 0 front +Z, 1 +X
    pub finish: usize,
    pub roof_finish: Option<usize>,
    pub floor_finish: Option<usize>,
    pub roof: usize,  // roof 0 pitched 1 flat 2 terrace 3 none
    pub color: usize, // 0 default
}
#[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
pub struct Map {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) exploration: Vec<u32>,
    #[serde(skip)]
    pub(crate) fog: crate::town_fog::Fog,
    #[serde(skip)]
    pub(crate) rain_cover: Option<crate::town_colony::RainCover>,
    #[serde(skip)]
    pub(crate) room_index: Option<std::sync::Arc<crate::town_rooms::Index>>,
    #[serde(skip)]
    pub(crate) footing_index: Option<std::sync::Arc<crate::town_fauna::FootingIndex>>,
    // Arena tiles form a moving window. All entity coordinates stay in world space.
    #[serde(skip)]
    pub(crate) world_center: IVec2,
    #[serde(skip)]
    pub(crate) group_floor: u64,
    #[serde(default)]
    pub(crate) ecology: crate::ecology::Forest,
    #[serde(skip)]
    pub(crate) drift: crate::breeze::Drift,
    #[serde(skip)]
    pub view_floor: Option<i32>,
    #[serde(skip)]
    pub cut_steps: u8,
    #[serde(skip)]
    pub(crate) mining_steps: u8,
    #[serde(skip)]
    pub mine_top: Option<i32>,
    #[serde(skip)]
    pub stair_flights: u8,
    #[serde(default,skip_serializing_if="crate::settlement::Plan::empty")]
    pub(crate) plan: crate::settlement::Plan,
    #[serde(default)]
    #[serde(skip_serializing_if="std::collections::BTreeSet::is_empty")]
    pub caught: std::collections::BTreeSet<[i32; 3]>,
    #[serde(skip)]
    pub(crate) held_fish: Option<[i32;3]>,
    #[serde(default, skip_serializing_if="Vec::is_empty")]
    pub(crate) pond_fish: Vec<crate::town_fish::Resident>,
    #[serde(default, skip_serializing_if="std::collections::BTreeSet::is_empty")]
    pub gathered:std::collections::BTreeSet<[i32;2]>,
    #[serde(default, skip_serializing_if="std::collections::BTreeMap::is_empty")]
    pub(crate) driftwood: std::collections::BTreeMap<i64, crate::town_fish::river::Wood>,
    #[serde(default)]
    pub drops: Vec<crate::town_pack::Drop>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub debris: Vec<crate::town_harvest::Debris>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub slot: u8,
    #[serde(default)]
    pub seed: Option<u32>,
    #[serde(default)]
    pub(crate) settlement_terrain: usize,
    #[serde(default)]
    pub colony: crate::town_colony::Colony,
    #[serde(default)]
    pub hearth_version: u8,
    pub size: i32,        // x,z in -size/2 .. size/2
    pub tiles: Vec<Tile>, // row major
    pub objects: Vec<Object>,
}
impl Map {
    pub fn mine_band(&self)->Option<(i32,i32)> {
        let top=self.mine_top?;
        Some(((top-i32::from(self.cut_steps.max(1))).max(-120),top))
    }
    pub fn window_open(&self, o: &Object, p: IVec2, side: usize) -> bool {
        o.window_state(p, side) != 0
    }
    pub fn water_depth(&self, p: IVec2) -> i32 {
        let tile = self.tile(p.x, p.y);
        if tile.kind != "Water" {
            return 0;
        }
        if tile.depth > 0 {
            return tile.depth;
        }
        // Legacy rivers and water brushed on flat terrain have no stored bed.
        for r in 1..=3 {
            for d in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
                let q = p + d * r;
                if self.tile(q.x, q.y).kind != "Water" {
                    return 2 + (r - 1) * 3;
                }
            }
        }
        8
    }
    pub fn flood_old_cuts(&mut self) {
        // Settlement mining left exposed cuts as Path, even below a lake.
        let mut cuts = Vec::new();
        for (i, tile) in self.tiles.iter().enumerate() {
            if tile.kind != "Path" { continue; }
            let i = i as i32;
            let p = self.world_center + ivec2(i % self.size, i / self.size) - IVec2::splat(self.size / 2);
            if [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y].into_iter().any(|d| {
                let q = p + d;
                let neighbor = self.tile(q.x, q.y);
                neighbor.kind == "Water" && neighbor.height > tile.height
            }) {
                cuts.push(p);
            }
        }
        self.flood(&cuts);
    }
    pub fn flood(&mut self, changes: &[IVec2]) {
        let mut q = std::collections::VecDeque::new();
        for &p in changes {
            for d in [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
                let v = p + d;
                if self.inside(v) && self.tile(v.x, v.y).kind == "Water" {
                    q.push_back(v);
                }
            }
        }
        while let Some(p) = q.pop_front() {
            let h = self.tile(p.x, p.y).height;
            for d in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
                let v = p + d;
                if !self.inside(v) {
                    continue;
                }
                let t = self.cell(v);
                if t.height >= h {
                    continue;
                }
                t.depth = h - t.bed();
                t.height = h;
                t.kind = "Water".into();
                q.push_back(v);
            }
        }
    }

    pub fn tile(&self, x: i32, z: i32) -> &Tile {
        &self.tiles[((z - self.world_center.y + self.size / 2).clamp(0, self.size - 1) * self.size
            + (x - self.world_center.x + self.size / 2).clamp(0, self.size - 1)) as usize]
    }
    pub(crate) fn live_level(&self, o: &Object) -> i32 {
        let Some(person) = &o.person else { return o.level };
        if let Some(bed) = person.sleeping_bed().and_then(|i| self.objects.get(i))
            && crate::capabilities::has(&bed.kind, "sleep")
        {
            return bed.level;
        }
        // A hillside is still ground level, regardless of the spawn tile height.
        let pos = person.position;
        self.objects.iter().filter(|floor| {
            if floor.level <= 0 || !(home(floor) || floor.kind == "Floor") {
                return false;
            }
            let frame = self.frame(floor);
            let local = frame.rotation.inverse() * (pos - frame.translation);
            floor.contains(local.xz().floor().as_ivec2())
                && (pos.y - self.base(floor) - 0.12).abs() <= LEVEL * 0.5
        }).map(|floor| floor.level).max().unwrap_or(0)
    }
    pub fn base(&self, o: &Object) -> f32 {
        if let Some(h)=o.mine_floor {return h as f32*0.25;}
        let floor = if o.group > 0 {
            self.objects
                .iter()
                .find(|b| b.group == o.group && b.level == 0 && home(b))
        } else {
            None
        };
        let h = if let Some(b) = floor {
            (b.x..b.x + b.w)
                .flat_map(|x| (b.z..b.z + b.d).map(move |z| self.tile(x, z).height))
                .max()
                .unwrap_or(0)
        } else {
            self.tile(o.x, o.z).height
        };
        h as f32 * 0.25 + o.level as f32 * LEVEL
    }
}
pub const ROOMS: &[&str] = &["Bedroom", "Kitchen", "Lounge", "Library"];
pub const HOMES: &[&str] = &[
    "Cottage", "Bakery", "Inn", "Market", "Workshop", "Tower", "Keep", "Room", "Bedroom",
    "Kitchen", "Lounge", "Library",
];
pub fn home(o: &Object) -> bool {
    HOMES.contains(&o.kind.as_str())
}
#[derive(Resource, Default)]
pub struct Town {
    pub(crate) editor_only: bool,
    pub(crate) game_only: bool,
    pub(crate) build_admin: bool,
    pub(crate) zone: Option<u32>,
    pub(crate) dock: crate::settlement_ui::Dock,
    pub(crate) zone_rect: bool,
    pub(crate) zone_brush: Option<crate::settlement::Stroke>,
    pub(crate) zone_drag: Option<[i32;2]>,
    pub(crate) zone_hover: Option<[i32;2]>,
    pub(crate) track_rooms: bool,
    pub(crate) room_hover: Option<(IVec2, i32)>,
    pub(crate) cursor_cell: Option<IVec2>,
    pub(crate) mine_hover: Option<crate::settlement::Order>,
    pub(crate) mine_view_origin: Option<i32>,
    pub(crate) zone_ui: bool,
    pub(crate) filters_open: bool,
    pub(crate) work_menu: Option<crate::settlement_ui::WorkMenu>,
    pub(crate) order_press: Option<Vec2>,
    pub(crate) brush_fall: Option<Transform>,
    pub items_open: bool,
    pub(crate) crafting_actor: Option<usize>,
    pub(crate) health_walk:bool,
    pub(crate) loot_focus: Option<usize>,
    pub(crate) cart_focus: Option<usize>,
    pub(crate) production_focus: Option<usize>,
    pub(crate) crate_focus: Option<usize>,
    pub stroll: std::collections::HashMap<(i32, i32, i32), Vec3>,
    pub size: i32,
    pub seed: u32,
    pub biome: usize,
    pub density: [i32; 5],
    pub slot: u8,
    pub yaw: f32,
    pub active: bool,
    pub(crate) choosing_map: bool,
    pub(crate) no_autosave: bool,
    pub map: Map,
    pub selected: Option<usize>,
    pub tool: String,
    pub rotation: i32,
    pub diagonal: bool,
    pub grid: bool,
    pub exterior: Vec<usize>,
    pub peel: Option<(i32, Vec<usize>)>,
    pub(crate) terrain_peel: Option<town_land::TerrainPeel>,
    pub cut: i32, // highest visible level, 99 auto/exterior. hide roof on cut level
    pub revision: u64,
    pub brush: i32,
    pub step: i32,
    pub palette: usize,
    pub paint_target: usize,
    pub paint_finish: Option<usize>,
    pub notice: String,
    pub weather: [i32; 3],
    pub weather_paused: bool,
    pub weather_time: f32,
    pub command: Option<String>,
    pub over_ui: bool,
}
impl Town {
    pub(crate) fn inspect_zone(&mut self, id: Option<u32>) {
        self.zone = id;
        self.dock = crate::settlement_ui::Dock::Zones;
        self.tool = "Plan:Select".into();
        self.filters_open = self.map.plan.zones.iter().any(|z| Some(z.id)==id && z.stockpile());
        self.zone_brush = None;
        self.zone_drag = None;
        self.selected = None;
        self.notice.clear();
    }

    pub fn cut_at(&self, i: usize) -> i32 {
        match &self.peel {
            None => self.cut,
            Some((level, ids)) if ids.binary_search(&i).is_ok() => *level,
            _ => 99,
        }
    }
}
#[derive(Component)]
pub struct TownRoot; // on all 3D root entities, parent or standalone. render only while active
#[derive(Component)]
pub struct TownUi; // on all editor UI roots

fn turn(p: Vec3) -> Transform {
    let rotation = Quat::from_rotation_y(std::f32::consts::FRAC_PI_4);
    Transform::from_translation(p - rotation * p).with_rotation(rotation)
}
fn kitchen_modes_empty(modes: &[bool; 2]) -> bool { !modes.contains(&true) }
fn rack_idle(seconds: &f32) -> bool { *seconds == 0. }
fn kitchen_empty(n: &u16) -> bool { *n == 0 }
impl Object {
    pub fn set_window_state(&mut self, p: IVec2, side: usize, state: usize) {
        let offset = (p - self.pos()).to_array();
        self.windows.retain(|w| w.0 != offset || w.1 != side);
        if state != 0 {
            self.windows.push((offset, side, state));
        }
    }
    pub fn window_state(&self, p: IVec2, side: usize) -> usize {
        let offset = (p - self.pos()).to_array();
        self.windows
            .iter()
            .find(|w| w.0 == offset && w.1 == side)
            .map_or(0, |w| w.2)
    }
    pub fn dead(&self) -> bool {
        self.injuries.as_ref().is_some_and(|v| v.hp <= 0)
    }
    pub(crate) fn max_hp(&self) -> i32 {
        match self.kind.as_str() { "Hare" => 45, "Squirrel" => 28, "Bird" => 20, _ => 100 }
    }
    pub fn hp(&self) -> i32 {
        self.injuries
            .as_ref()
            .map_or(self.max_hp(), |v| v.hp)
    }
    pub fn offset(&self) -> Vec3 {
        vec3(self.half[0] as u8 as f32, 0., self.half[1] as u8 as f32) * 0.5
    }
    pub fn last_cell(&self) -> IVec2 {
        self.pos()
            + ivec2(
                self.w - 1 + self.half[0] as i32,
                self.d - 1 + self.half[1] as i32,
            )
    }
    pub fn center(&self) -> Vec3 {
        vec3(
            self.x as f32 + self.w as f32 * 0.5,
            0.,
            self.z as f32 + self.d as f32 * 0.5,
        ) + self.offset()
    }
    pub(crate) fn tiles(&self) -> impl Iterator<Item = IVec2> + '_ {
        (self.x..self.x + self.w)
            .flat_map(move |x| (self.z..self.z + self.d).map(move |z| ivec2(x, z)))
            .filter(|&p| self.contains(p))
    }

    pub(crate) fn ceiling_height(&self)->f32 {
        if self.double_height {LEVEL*2.} else {LEVEL}
    }
    pub fn roof_color(&self, p: IVec2) -> usize {
        self.roof_colors
            .iter()
            .find(|v| v.0 == (p - self.pos()).to_array())
            .map_or(self.color, |v| v.1 % COLORS.len())
    }
    pub fn hip(&self, p: IVec2) -> bool {
        match self.roof_at(p) {
            4 => true,
            5 => false,
            _ => matches!(self.kind.as_str(), "Tower" | "Keep"),
        }
    }
    pub fn roof_at(&self, p: IVec2) -> usize {
        self.roofs
            .iter()
            .find(|v| v.0 == (p - self.pos()).to_array())
            .map_or(self.roof, |v| v.1 % 6)
    }
    pub fn wall_finish(&self, p: IVec2, side: usize) -> usize {
        self.wall_finishes
            .iter()
            .find(|v| v.0 == (p - self.pos()).to_array() && v.1 == side)
            .map_or(self.finish, |v| v.2)
            % 12
    }
    pub fn wall_at(&self, p: IVec2, side: usize) -> usize {
        self.walls
            .iter()
            .find(|v| v.0 == (p - self.pos()).to_array() && v.1 == side)
            .map_or(self.color, |v| v.2 % COLORS.len())
    }
    pub fn exposed_corner(&self, p: IVec2, k: usize) -> bool {
        let dirs = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X];
        k < 4
            && self.contains(p)
            && !self.contains(p + dirs[k])
            && !self.contains(p + dirs[(k + 1) % 4])
    }
    pub fn corner_at(&self, p: IVec2, k: usize) -> usize {
        self.corners
            .iter()
            .find(|v| v.0 == (p - self.pos()).to_array() && v.1 == k)
            .filter(|_| self.exposed_corner(p, k))
            .map_or(0, |v| v.2)
    }
    pub fn contains(&self, p: IVec2) -> bool {
        p.x >= self.x
            && p.x < self.x + self.w
            && p.y >= self.z
            && p.y < self.z + self.d
            && !self.missing.contains(&(p - self.pos()).to_array())
    }
    pub fn pos(&self) -> IVec2 {
        ivec2(self.x, self.z)
    }
    pub fn overlaps(&self, b: &Self) -> bool {
        if self.kind == "Bird" || b.kind == "Bird" || self.mine_floor!=b.mine_floor {return false;}
        self.x < b.x + b.w
            && b.x < self.x + self.w
            && self.z < b.z + b.d
            && b.z < self.z + self.d
            && (self.missing.is_empty() && b.missing.is_empty()
                || (self.x.max(b.x)..(self.x + self.w).min(b.x + b.w)).any(|x| {
                    (self.z.max(b.z)..(self.z + self.d).min(b.z + b.d))
                        .any(|z| self.contains(ivec2(x, z)) && b.contains(ivec2(x, z)))
                }))
    }
    pub fn at(name: &str, x: i32, z: i32, yaw: i32) -> Self {
        let (mut w, mut d) = match name {
            "Cottage" | "Bakery" | "Room" => (5, 4),
            "Bedroom" | "Kitchen" => (6, 5),
            "Library" => (6, 6),
            "Inn" | "Market" | "Keep" | "Lounge" => (7, 6),
            "Workshop" => (6, 4),
            "Tower" => (3, 3),
            "Well" | "Forge" => (2, 2),
            "Gate" | "Bar counter" => (3, 1),
            "Large table" => (3, 2),
            "Bed" | "Hospital bed" | "Crib" => (1, 2),
            "Animal bed" | "Bathtub" | "Feeding trough" | "Water trough" | "Herbalist table" | "Stonecutting bench" | "Fine workbench" | "Altar" => (2, 1),
            "Weapon rack" => (2, 1),
            "Stairs" => (1, 3),
            "Closet" | "Sofa" | "Bench" | "Desk" => (2, 1),
            _ => (1, 1),
        };
        if yaw % 2 == 1 {
            std::mem::swap(&mut w, &mut d);
        }
        Self {
            build_step: None,
            build_paid: Vec::new(),
            build_brush: false,
            access_top: None,
            mine_floor: None,
            kind: name.into(),
            injuries: None,
            breach_hits: 0,
            hop: None,
            dog_order: None,
            animal_life: None,
            squirrel_seed: None,
            flight: None,
            goblin:false,
            species: None, resident_card: None,
            person: None,
            bed_owner: None,
            prison_bed: false,
            bucket_water: 0,
            medical: name=="Hospital bed",
            fire_order: 0,
            fire: None,
            batches: 0,
            tan_remaining: 0.,
            cook_meat: false,
            craft_rod: false,
            spin_cloth: false,
            cut_sticks: false,
            alternate_batches: 0,
            station_reversed: false,
            keep_stock: [false; 2],
            bench_orders: Default::default(),
            bench_priority: Vec::new(),
            work_order: None,
            relocate_to: None,
            zone_crop: false,
            wild_crop: false,
            animal_order: None,
            harvest: None,
            tended: 0,
            bin: None,
            half: [false; 2],
            decor: false,
            diagonal: false,
            smoke: 0,
            hide_posts: false,
            removed_posts: vec![],
            x,
            z,
            w,
            d,
            level: 0,
            yaw,
            group: 0,
            roof_finish: None,
            floor_finish: None,
            finish: match name {
                "Keep" | "Tower" => 2,
                "Workshop" => 1,
                _ => 0,
            },
            roof: if name == "Room" || ROOMS.contains(&name) {
                3
            } else if name == "Keep" {
                2
            } else {
                0
            },
            color: 0,
            missing: vec![],
            rails: 0,
            custom_room: false,
            room_goal: None,
            double_height: false,
            relocate_level: None,
            roof_colors: vec![],
            roofs: vec![],
            walls: vec![],
            windows: vec![],
            wall_finishes: vec![],
            corners: vec![],
            elevation: 0.,
        }
    }
}
pub fn fixture(k: &str) -> bool {
    matches!(
        k,
        "Door" | "Window" | "Casement" | "Curtains" | "Opening" | "Wall" | "Gap"
    )
}
impl Map {
    pub fn inside(&self, p: IVec2) -> bool {
        let p = p - self.world_center;
        let h = self.size / 2;
        (-h..h).contains(&p.x) && (-h..h).contains(&p.y)
    }
    pub fn cell(&mut self, p: IVec2) -> &mut Tile {
        let p = p - self.world_center;
        &mut self.tiles[((p.y + self.size / 2) * self.size + p.x + self.size / 2) as usize]
    }
    pub fn next_id(&self) -> u64 {
        self.objects.iter().map(|o| o.group).max().unwrap_or(0).max(self.group_floor) + 1
    }
    pub fn frame(&self, o: &Object) -> Transform {
        let mut frame = Transform::IDENTITY;
        if o.diagonal && !fixture(&o.kind) || o.diagonal && o.group == 0 {
            frame = turn(o.center());
        }
        if o.group != 0
            && let Some(b) = self
                .objects
                .iter()
                .find(|b| b.group == o.group && b.level == 0 && home(b))
            && b.diagonal
        {
            frame = if home(o) {
                turn(b.center())
            } else {
                turn(b.center()).mul_transform(frame)
            };
        }
        frame
    }
    pub fn intersects(&self, a: &Object, b: &Object) -> bool {
        // Joined fences and palisades use their tile edges even when the saved model is rotated.
        if (!a.diagonal && !b.diagonal)
            || (crate::town_land::palisade::unit(a) && crate::town_land::palisade::unit(b))
        {
            return a.overlaps(b);
        }
        let f = self.frame(a);
        let g = self.frame(b);
        let test = |p: Vec3, half: Vec2, q: Vec3, other: Vec2| {
            let delta = f.transform_point(p) - g.transform_point(q);
            let u = f.rotation * Vec3::X;
            let v = f.rotation * Vec3::Z;
            let x = g.rotation * Vec3::X;
            let z = g.rotation * Vec3::Z;
            [u, v, x, z].into_iter().all(|d| {
                delta.dot(d).abs() + 0.001
                    < half.x * d.dot(u).abs()
                        + half.y * d.dot(v).abs()
                        + other.x * d.dot(x).abs()
                        + other.y * d.dot(z).abs()
            })
        };
        if !test(
            a.center(),
            vec2(a.w as f32, a.d as f32) * 0.5,
            b.center(),
            vec2(b.w as f32, b.d as f32) * 0.5,
        ) {
            return false;
        }
        if a.missing.is_empty() && b.missing.is_empty() {
            return true;
        }
        for p in a.tiles() {
            let mid = vec3(p.x as f32 + 0.5, 0., p.y as f32 + 0.5);
            let near = (g.rotation.inverse() * (f.transform_point(mid) - g.translation))
                .xz()
                .floor()
                .as_ivec2();
            for i in -1..=1 {
                for j in -1..=1 {
                    let q = near + ivec2(i, j);
                    if b.contains(q)
                        && test(
                            mid,
                            Vec2::splat(0.5),
                            vec3(q.x as f32 + 0.5, 0., q.y as f32 + 0.5),
                            Vec2::splat(0.5),
                        )
                    {
                        return true;
                    }
                }
            }
        }
        false
    }
    pub fn mine_piece(kind:&str)->bool {
        matches!(kind,"Wall"|"Door"|"Floor"|"Table"|"Bench"|"Bed"|"Hospital bed"|"Chest"|"Crate"|"Cabinet"|
            "Chair"|"Closet"|"Counter"|"Desk"|"Shelf"|"Sofa"|"Stove"|"Lamp"|"Lantern"|
            "Rug"|"Plant"|"Vase"|"Bowl"|"Mug"|"Outhouse"|"Stairs"|"Ladder"|
            "Stool"|"Crib"|"Bathtub"|"Feeding trough"|"Water trough"|"Weapon rack"|"Armor stand"|
            "Forge"|"Anvil"|"Fermentation barrel"|"Medicine cabinet"|"Herbalist table"|"Training dummy"|
            "Altar"|"Instrument"|"Throne"|"Banner"|"Artwork"|"Games table"|"Bar counter"|
            "Stonecutting bench"|"Fine workbench"|"Water barrel"|"Water Bucket"|"Large table"|"Locked chest"|
            "Animal bed"|"Nesting box"|"Door bar")
    }
    fn mine_allowed(&self,o:&Object,h:i32)->bool {
        if !Self::mine_piece(&o.kind) || o.group!=0 || o.level!=0 || o.diagonal {return false;}
        for x in o.x..o.x+o.w {
            for z in o.z..o.z+o.d {
                let t=self.tile(x,z);
                if !self.inside(ivec2(x,z)) || !t.underground.contains(&h)
                    || t.stairs_from(h) || t.stairs_from(h+12) {return false;}
            }
        }
        !self.objects.iter().any(|b|{
            if b.mine_floor!=Some(h) {return false;}
            if fixture(&o.kind) || fixture(&b.kind) {
                if !fixture(&o.kind) || !fixture(&b.kind) {return false;}
                let dir=[IVec2::Y,IVec2::X,IVec2::NEG_Y,IVec2::NEG_X];
                return o.pos()*2+dir[o.yaw.rem_euclid(4) as usize]==b.pos()*2+dir[b.yaw.rem_euclid(4) as usize];
            }
            (o.kind=="Floor")== (b.kind=="Floor") && o.overlaps(b)
        })
    }
    pub(crate) fn reserved_air(&self, o:&Object) -> bool {
        o.level>0 && o.mine_floor.is_none() && self.objects.iter().any(|b|
            b.double_height && b.level+1==o.level && self.intersects(o,b))
    }
    pub fn allowed(&self, o: &Object) -> bool {
        if self.reserved_air(o) {return false;}
        if crate::construction::access_piece(o) {
            if crate::construction::access(self, o).is_none() { return false; }
            if self.objects.iter().any(|b| {
                crate::construction::access_piece(b) && o.overlaps(b)
                    && match (o.mine_floor, b.mine_floor) {
                        (Some(a), Some(c)) => a <= b.access_top.unwrap_or(c)
                            && c <= o.access_top.unwrap_or(a),
                        (None, None) => o.level == b.level,
                        _ => false,
                    }
            }) { return false; }
            if o.mine_floor.is_some() { return true; }
        }
        if let Some(h)=o.mine_floor {return self.mine_allowed(o,h);}
        if crate::town_species::for_placement(&o.kind).is_some()
            && self.objects.iter().any(|other| {
                crate::town_species::for_placement(&other.kind).is_some()
                    && other.level == o.level && other.pos() == o.pos()
            })
        {
            return false;
        }
        if matches!(o.kind.as_str(), "Bird feeder" | "Scarecrow")
            && (o.group != 0 || o.level != 0 || o.elevation != 0. || self.tile(o.x, o.z).kind == "Water")
        {
            return false;
        }
        if o.kind == "Outhouse" && (o.group != 0 || o.level != 0 || o.elevation != 0.) {
            return false;
        }
        if !self.inside(o.pos()) || !self.inside(o.last_cell()) {
            return false;
        }
        if home(o) {
            return !self
                .objects
                .iter()
                .any(|b| home(b) && b.level == o.level && self.intersects(o, b));
        }
        !self.objects.iter().any(|b| {
            if b.mine_floor!=o.mine_floor {return false;}
            if matches!(o.kind.as_str(), "Fence" | "Fence Gate")
                && matches!(b.kind.as_str(), "Fence" | "Fence Gate")
                && o.level == b.level && o.group == b.group && o.elevation == b.elevation
                && o.pos() == b.pos() { return true; }
            if o.kind == "Wall"
                && b.kind == "Wall"
                && o.group == 0
                && b.group == 0
                && !o.diagonal
                && !b.diagonal
                && o.level == b.level
                && (o.yaw + 2) % 4 == b.yaw
            {
                let dir = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X][o.yaw as usize];
                return b.pos() == o.pos() + dir;
            }
            b.level == o.level
                && b.pos() == o.pos()
                && (b.kind == o.kind || (crate::town_harvest::bush(&b.kind) && crate::town_harvest::bush(&o.kind)))
                && (!fixture(&o.kind) || o.yaw == b.yaw)
        })
    }
    fn furnish(&mut self, o: &Object) {
        let items = match o.kind.as_str() {
            "Tower" | "Keep" => vec![("Chest", 0, 0), ("Crate", o.w - 1, 0)],
            "Workshop" | "Bakery" => vec![("Counter", o.w - 1, 0), ("Table", o.w / 2, 1)],
            "Market" => vec![("Counter", 1, 1), ("Crate", 0, 0), ("Shelf", o.w - 1, 0)],
            "Bedroom" => vec![
                ("Bed", 0, 0),
                ("Chest", 1, 0),
                ("Desk", o.w - 2, 0),
                ("Chair", o.w - 2, 1),
                ("Rug", 1, 2),
            ],
            "Kitchen" => vec![
                ("Counter", 0, 0),
                ("Counter", 1, 0),
                ("Shelf", o.w - 1, 0),
                ("Table", 2, 2),
                ("Chair", 1, 2),
                ("Chair", 3, 2),
            ],
            "Lounge" => vec![
                ("Sofa", 1, 0),
                ("Table", 2, 2),
                ("Chair", 3, 2),
                ("Shelf", o.w - 1, 0),
                ("Rug", 2, 1),
                ("Lamp", 0, 0),
            ],
            "Library" => vec![
                ("Shelf", 0, 0),
                ("Shelf", 1, 0),
                ("Shelf", 2, 0),
                ("Desk", 1, 2),
                ("Chair", 1, 3),
                ("Shelf", o.w - 1, 0),
                ("Lamp", 3, 2),
            ],
            "Room" => vec![],
            _ => vec![
                ("Bed", 0, 0),
                ("Shelf", o.w - 1, 0),
                ("Table", o.w - 2, 1),
                ("Chair", o.w - 2, 2),
            ],
        };
        for (kind, x, z) in items {
            let mut f = Object::at(kind, o.x + x, o.z + z, 0);
            f.group = o.group;
            f.level = o.level;
            if o.contains(f.pos())
                && o.contains(f.pos() + ivec2(f.w - 1, f.d - 1))
                && !self
                    .objects
                    .iter()
                    .any(|v| !home(v) && v.overlaps(&f) && (v.level == f.level
                        || (crate::construction::access_piece(v)
                            && v.access_top.unwrap_or(v.level + 1) == f.level)))
            {
                crate::town_storage::seed_room(&o.kind,&mut f);
                self.objects.push(f);
            }
        }
        self.add_stove(o);
        self.refresh_decor(o);
    }
    // Supplemental furniture is regenerated separately. Manually placed and
    // hand-moved pieces are fixed obstacles, as are stairwells and entries.
    pub fn refresh_decor(&mut self, o: &Object) {
        self.objects
            .retain(|v| !(v.decor && v.group == o.group && v.level == o.level));
        let area = o.w * o.d - o.missing.len() as i32;
        if o.kind == "Room" || area < 30 {
            return;
        }
        let accents = match o.kind.as_str() {
            "Library" => ["Plant", "Shelf", "Bench", "Shelf", "Desk"],
            "Kitchen" | "Bakery" | "Market" | "Workshop" => {
                ["Crate", "Chest", "Counter", "Shelf", "Crate"]
            }
            "Keep" | "Tower" => ["Crate", "Bench", "Chest", "Shelf", "Crate"],
            _ => ["Plant", "Bench", "Shelf", "Desk", "Plant"],
        };
        let count = (2 + (area - 30) / 16).min(5) as usize;
        for (j, name) in accents.into_iter().take(count).enumerate() {
            let mut v = Object::at(name, 0, 0, if j < 2 { 2 } else { 0 });
            v.group = o.group;
            v.level = o.level;
            v.decor = true;
            let z = if j < 2 { o.z + o.d - 1 } else { o.z };
            for index in 0..o.w {
                let x = if j % 2 == 0 {
                    o.x + index
                } else {
                    o.x + o.w - index - v.w
                };
                v.x = x;
                v.z = z;
                if (0..v.w).any(|dx| {
                    let p = ivec2(x + dx, z);
                    !o.contains(p)
                        || (p.x == o.x + o.w / 2 && j < 2)
                        || o.corners.iter().any(|c| c.0 == (p - o.pos()).to_array())
                }) {
                    continue;
                }
                if self.objects.iter().any(|other| {
                    !home(other)
                        && other.overlaps(&v)
                        && (other.level == v.level
                            || (other.level + 1 == v.level
                                && matches!(other.kind.as_str(), "Stairs" | "Ladder")))
                }) {
                    continue;
                }
                self.objects.push(v);
                break;
            }
        }
    }
    pub fn migrate_stoves(&mut self) {
        for i in 0..self.objects.len() {
            if home(&self.objects[i]) && self.objects[i].level == 0 {
                self.add_stove(&self.objects[i].clone());
            }
        }
    }
    fn add_stove(&mut self, o: &Object) {
        if o.level != 0
            || !matches!(
                o.kind.as_str(),
                "Workshop" | "Bakery" | "Cottage" | "Inn" | "Market" | "Kitchen"
            )
            || crate::town_smoke::stove_for(self, o).is_some()
        {
            return;
        }
        // Prefer the back wall. Keep the pipe clear of stairs and upstairs furniture.
        for z in 0..o.d {
            for x in 0..o.w {
                let mut f = Object::at("Stove", o.x + x, o.z + z, if z == o.d - 1 { 2 } else { 0 });
                f.group = o.group;
                if o.contains(f.pos())
                    && !self.objects.iter().any(|v| !home(v) && v.contains(f.pos()))
                {
                    self.objects.push(f);
                    return;
                }
            }
        }
    }
    pub fn place(&mut self, o: Object) -> Option<usize> {
        self.place_with_furnishings(o, true)
    }

    pub(crate) fn place_constructed(&mut self, o: Object) -> Option<usize> {
        self.place_with_furnishings(o, false)
    }

    fn place_with_furnishings(&mut self, mut o: Object, furnish: bool) -> Option<usize> {
        if !self.allowed(&o) {
            return None;
        }
        if let Some(item) = crate::items::pickup(&o.kind) {
            use crate::{inventory,carry,town_land,town_pack};
            let at = self.frame(&o).transform_point(o.center().with_y(town_land::placement_y(self,&o)));
            let pack = matches!(carry::bag_slot(item),inventory::WAIST|inventory::BACKPACK)
                .then(||carry::Pack::new(item));
            self.drops.push(town_pack::Drop {
                loot:inventory::Loot{fish:None,item,qty:if item==inventory::ARROWS {3}else{1},
                    wear:if crate::items::armor_slot(item).is_some(){3}else{0},origin:0,pack},
                at:at.to_array(),embedded:None
            });
            return None;
        }
        if home(&o) {
            self.objects.retain(|b| {
                !(b.group == 0
                    && o.overlaps(b)
                    && (crate::town_harvest::fruit_plant(&b.kind) || matches!(
                        b.kind.as_str(),
                        "Fir" | "Maple" | "Tree" | "Pine" | "Flowers" | "Rock"
                    )))
            });
        }
        let i = self.objects.len();
        if home(&o) {
            if o.group == 0 {
                o.group = self.next_id();
            }
            let levels = match o.kind.as_str() {
                "Tower" => 3,
                "Inn" | "Market" | "Keep" => 2,
                _ => 1,
            };
            for level in 0..levels {
                o.level = level;
                if level > 0 { o.room_goal = None; }
                self.objects.push(o.clone());
                if level + 1 < levels {
                    self.connector(&o);
                }
                if furnish {
                    self.furnish(&o);
                }
            }
        } else {
            self.objects.push(o);
        }
        Some(i)
    }
    pub(crate) fn free_connector(&self, o: &Object) -> Option<Object> {
        for kind in ["Stairs", "Ladder"] {
            if kind == "Stairs" && (o.w < 5 || o.d < 4) { continue; }
            for p in std::iter::once(o.pos() + IVec2::X).chain(o.tiles()) {
                let mut item = Object::at(kind, p.x, p.y, 0);
                item.group = o.group;
                item.level = o.level;
                if item.tiles().all(|q| o.contains(q))
                    && !self.objects.iter().any(|v| !home(v) && v.person.is_none()
                        && (v.level == o.level || v.level == o.level + 1)
                        && v.overlaps(&item)) {
                    return Some(item);
                }
            }
        }
        None
    }
    pub fn connector(&mut self, o: &Object) {
        if let Some(item) = self.free_connector(o) {
            self.objects.push(item);
        }
    }
    pub fn blank(size: i32) -> Self {
        Self {
            size,
            hearth_version: 2,
            tiles: vec![Tile::default(); (size * size) as usize],
            objects: Vec::new(),
            ..default()
        }
    }
    pub fn generate(size: i32, seed: u32, biome: usize, density: [i32; 5]) -> Self {
        Self::land(size, seed, biome, density, false)
    }
    pub(crate) fn settlement_land(seed: u32, terrain: usize) -> Self {
        let water = if terrain == crate::town_maps::DRY_PLAINS { 0 } else { 100 };
        let mut m = Self::land(200, seed, terrain, [120, 90, 85, water, 0], terrain != 0);
        m.settlement_terrain = terrain;
        m
    }
    fn land(size: i32, seed: u32, biome: usize, density: [i32; 5], settlement_variant: bool) -> Self {
        let mut map = Self::blank(size);
        map.seed = Some(seed);
        let phase = (seed.wrapping_mul(2654435761) >> 16) as f32 * std::f32::consts::TAU / 65536.;
        let mut state = seed.wrapping_add(17);
        let mut rand = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 8) as f32 / 16777216.
        };
        let half = size / 2;
        for z in -half..half {
            for x in -half..half {
                let u = x as f32;
                let v = z as f32;
                let wave = (v * 0.17 + seed as f32).sin() * 3.;
                let water = density[3] as f32 * 0.01;
                // Keep the founder meadow dry and put a walkable shore nearby.
                let river = if settlement_variant && water > 0. {
                    match biome {
                        1 => v + 15. + 8. * ((u * 0.057 + phase).sin() - phase.sin()).abs()
                            + 2.5 * (u * 0.15 - phase).sin(),
                        2 => {
                            let bend = 5. * (v * 0.085 + phase).sin();
                            let radius = 31. + 4. * phase.cos();
                            let inlet = 3. * (v * 0.16 - phase).sin() + 2. * (u * 0.19 + phase).cos();
                            (u - radius - 16. - bend).hypot(v * 0.76) - radius + inlet
                        }
                        // A mountain tarn at the foot of the eastern ridge.
                        _ => (u - 24.).hypot(v * 0.65) - 10. + 1.8 * (v * 0.28 + phase).sin(),
                    }.max(11. - u.abs().max(v.abs()))
                } else if water == 0. {
                    100.
                } else {
                    match biome {
                        0 => (u - wave - 12.).abs() - 2. * water,
                        1 => v + wave + 12. - (water - 1.) * 8.,
                        2 => (u * u + v * v).sqrt() - 6. * water,
                        3 => (u - wave + 8.).abs() - 1.5 * water,
                        _ => 100.,
                    }
                };
                let tile = map.cell(ivec2(x, z));
                let dist = u.abs().max(v.abs());
                if river <= 0. {
                    tile.kind = "Water".into();
                    if settlement_variant {
                        tile.depth = (2. - river * 0.72).min(8.) as i32;
                    }
                } else if river < 1.3 {
                    tile.kind = "Sand".into();
                } else {
                    let hills = ((u * 0.16).cos() + (v * 0.24 + seed as f32).sin() + 0.2).max(0.);
                    tile.height = (density[2] as f32
                        * 0.01
                        * hills
                        * (dist - 10.).clamp(0., 10.)
                        * if biome == 3 { 0.85 } else { 0.23 })
                        as i32;
                    if settlement_variant {
                        let foothills = (dist - 13.).min(river - 2.).clamp(0., 16.) / 16.;
                        let folds = (u * 0.081 + phase + (v * 0.065).sin()).cos()
                            + (v * 0.11 - phase + (u * 0.04).sin()).sin();
                        let relief = if biome == 3 {
                            // Broken ridgelines on either side of an open pass.
                            let axis = u + 12. * (v * 0.048 + phase).sin();
                            let ridge = (1. - ((axis.abs() - 51.).abs() / 34.)).max(0.);
                            3. + folds * 3. + ridge * (20. + 7. * (v * 0.12 + phase).cos())
                        } else {
                            1. + 2. * folds
                        };
                        tile.height = (foothills * relief.max(0.)) as i32;
                    }
                    tile.height = tile.height.min(32);
                    if dist > 9. && rand() < 0.136 {
                        let kind = [
                            "Fir", "Maple", "Rock", "Tree", "Bush", "Hare", "Pine", "Flowers",
                        ][((rand() * 8.) as usize).min(7)];
                        let pct = match kind {
                            "Hare" => density[4],
                            "Rock" => density[1],
                            _ => density[0],
                        };
                        if rand() * 200. < pct as f32 {
                            map.objects.push(Object::at(kind, x, z, 0));
                        }
                    }
                }
            }
        }
        if density[0]>0 {
            for (x,z) in [(-11,-2),(-11,5),(4,11),(-4,-12),(7,-11),(-13,-8)] {
                if map.inside(ivec2(x,z)) && map.water_depth(ivec2(x,z))==0 {
                    let mut herb=Object::at("Healwort",x,z,0);
                    herb.wild_crop=true;
                    if map.allowed(&herb){map.objects.push(herb);}
                }
            }
        }
        map
    }
    pub fn village() -> Self {
        let mut m = Self::generate(64, 0, 0, [100; 5]);
        for i in -20..20 {
            for j in 0..2 {
                let p = ivec2(i, j);
                if m.tile(i, j).kind == "Water" {
                    m.objects.push(Object::at("Bridge", i, j, 1));
                } else {
                    m.cell(p).kind = "Path".into();
                }
                m.cell(ivec2(-1 + j, i)).kind = "Path".into();
            }
        }
        for (name, x, z) in [
            ("Inn", -8, -7),
            ("Cottage", 1, -5),
            ("Bakery", -7, 3),
            ("Tower", 5, 4),
            ("Well", 1, 3),
            ("Maple", -10, -3),
            ("Fir", 7, -3),
            ("Tree", 4, 7),
            ("Lamp", 1, -1),
            ("Lamp", -2, 2),
            ("Flowers", -7, -1),
            ("Bush", 4, -1),
            ("Bench", 2, 6),
            ("Fence", -5, 2),
            ("Crate", -9, 3),
            ("Villager", -3, 0),
            ("Villager", 2, 1),
        ] {
            m.place(Object::at(name, x, z, 0));
        }
        if crate::town_fauna::has_cat() {
            for x in [2, 3, -2, 4, -4] {
                if m.tile(x, 0).kind != "Water" && m.place(Object::at(crate::town_fauna::CAT, x, 0, 0)).is_some() {
                    break;
                }
            }
        }
        m
    }
}

#[test]
fn furnished_rooms_resize_without_removing_user_props() {
    for name in ROOMS {
        let mut m = Map::blank(48);
        let i = m.place(Object::at(name, 0, 0, 0)).unwrap();
        assert!(m.objects.iter().any(|v| v.decor));
        let mut b = m.objects[i].clone();
        let before = m.objects.iter().filter(|v| !v.decor).count();
        b.w = 12;
        m.refresh_decor(&b);
        assert!(m.objects.iter().filter(|v| v.decor).count() >= 3);
        b.w = 4;
        m.refresh_decor(&b);
        assert_eq!(m.objects.len(), before);
    }
}

#[test]
fn support_visibility_round_trips_and_defaults_to_visible() {
    let mut floor = Object::at("Inn", 0, 0, 0);
    floor.level = 1;
    floor.hide_posts = true;
    let mut saved = serde_json::to_value(&floor).unwrap();
    assert_eq!(
        serde_json::from_value::<Object>(saved.clone()).unwrap(),
        floor
    );
    saved.as_object_mut().unwrap().remove("hide_posts");
    assert!(!serde_json::from_value::<Object>(saved).unwrap().hide_posts);
}
