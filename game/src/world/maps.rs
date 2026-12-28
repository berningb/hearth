use crate::{
    editor,
    town::{self, Map, Town},
};
use bevy::prelude::*;

pub const CLEARING: usize = 6;
const CLEARING_SIZE: i32 = 50;
pub const KINDS: [&str; 7] = [
    "River", "Beach", "Lake", "Highlands", "Plains", "Blank", "Clearing",
];
// Keep the original preset indices stable across resets and existing saves.
pub const DRY_PLAINS: usize = 4;
pub const LANDSCAPES: [&str; 5] = ["River", "Coast", "Lake", "Mountains", "Dry Plains"];

pub(crate) fn default_landscape(seed: u32) -> usize {
    if seed % 4 == 3 { DRY_PLAINS } else { 0 }
}
pub const ROWS: usize = 6;
pub fn name(m: &Map) -> &str {
    if m.name.trim().is_empty() {
        "Untitled"
    } else {
        m.name.trim()
    }
}
pub fn short(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n - 1).collect::<String>())
    } else {
        s.into()
    }
}
pub fn water(k: usize) -> i32 {
    if k < 3 { 100 } else { 0 }
}
#[derive(Default)]
pub struct Atlas {
    pub situation: bool,
    pub alone: bool,
    pub empty_start: bool,
    pub names: [String; 2],
    pub focus: Option<usize>,
    pub replace: bool,
    custom_name: bool,
    pub page: usize,
    pub slots: Vec<(u8, String)>,
    pub thumbnails: Vec<Image>,
    pub subtitles: Vec<String>,
    pub selected: Option<usize>,
    pub saved: Option<Map>,
    pub pending_reset: Option<Box<Map>>,
    pub status: String,
}
impl Atlas {
    pub fn refresh(&mut self, t: &Town) {
        self.slots = if self.empty_start { vec![] } else { vec![(t.map.slot, name(&t.map).into())] };
        self.thumbnails.clear();
        self.subtitles.clear();
        if !self.empty_start {
            self.thumbnails.push(terrain_thumbnail(&t.map));
            self.subtitles.push(map_subtitle(&t.map));
        }
        for slot in 1..=255 {
            if (self.empty_start || slot != t.map.slot)
                && let Some(map) = editor::read(slot)
            {
                self.thumbnails.push(terrain_thumbnail(&map));
                self.subtitles.push(map_subtitle(&map));
                self.slots.push((
                    slot,
                    if map.name.is_empty() {
                        format!("Town {slot}")
                    } else {
                        name(&map).into()
                    },
                ));
            }
        }
    }
    pub fn open(&mut self, t: &mut Town) {
        *self = Self::default();
        self.empty_start = t.choosing_map && t.no_autosave;
        self.names[0] = name(&t.map).into();
        self.refresh(t);
        self.new_map(t);
    }
    pub fn current_selected(&self) -> bool {
        !self.empty_start && self.selected == Some(0)
    }
    pub fn new_map(&mut self, t: &mut Town) {
        self.situation = false;
        self.alone = true;
        self.selected = None;
        self.saved = None;
        self.names[1].clear();
        self.custom_name = false;
        t.biome = if t.game_only { 0 } else { CLEARING };
        self.reset(t);
        if t.game_only {
            t.size = 200;
            t.seed = editor::settlement_seed();
            t.biome = default_landscape(t.seed);
            self.seed_label(t);
        } else {
            self.roll(t);
        }
        self.status = if t.game_only {
            "Choose terrain and a seed, then choose a situation."
        } else {
            "Play saves your current map before opening the preview."
        }.into();
    }
    pub fn reset(&self, t: &mut Town) {
        t.size = if t.biome == CLEARING { CLEARING_SIZE } else { 140 };
        t.density = [100, 100, 100, water(t.biome), 12];
    }
    pub fn roll(&mut self, t: &mut Town) {
        t.seed = t.seed.wrapping_mul(1664525).wrapping_add(1013904223) % 1_000_000;
        self.seed_label(t);
    }
    pub fn seed_label(&mut self, t: &Town) {
        if self.custom_name && !self.names[1].is_empty() {
            return;
        }
        self.names[1] = match t.biome {
            kind if t.game_only => format!("{} {}", LANDSCAPES[kind], t.seed),
            CLEARING => "Alder Clearing".into(),
            5 => "Untitled".into(),
            kind => format!("{} {}", KINDS[kind], t.seed),
        };
    }
    pub fn select(&mut self, row: usize) {
        let i = row + self.page * ROWS;
        let Some(&(slot, _)) = self.slots.get(i) else {
            return;
        };
        self.situation = false;
        self.saved = if i == 0 && !self.empty_start {
            None
        } else {
            let Some(mut map) = editor::read(slot) else {
                self.status = "Could not open saved map.".into();
                return;
            };
            map.slot = slot;
            map.name = self.slots[i].1.clone();
            Some(map)
        };
        self.selected = Some(i);
        self.status = "Choose Play settlement to continue.".into();
    }
    pub fn preview_reset(&mut self, t: &Town) {
        let Some(row) = self.selected else { return };
        let old = self.saved.as_ref().unwrap_or(&t.map);
        if self.slots.get(row).map(|s| s.0) != Some(old.slot) { return; }
        // Legacy clearings have no seed. The preset size and plan survive renames.
        let (mut fresh, target) = if old.size == CLEARING_SIZE && old.seed.is_none()
            && (old.plan.enabled || name(old) == "Alder Clearing") {
            (clearing(), "the original Alder Clearing camp")
        } else if old.colony.fauna.wilderness && old.size == 200 && let Some(seed) = old.seed {
            let alone = old.colony.started_alone();
            (crate::town_colony::watch::settlement_on(seed, alone, old.settlement_terrain),
                if alone { "one bare settler" } else { "three bare settlers" })
        } else if old.size == 64 && old.seed == Some(0) {
            (Map::village(), "the original village")
        } else {
            (Map::blank(old.size), "a blank map of the same size")
        };
        fresh.name = old.name.clone();
        fresh.slot = old.slot;
        self.pending_reset = Some(Box::new(fresh));
        self.status = format!("Replace all progress with {target}? This cannot be undone.");
    }
    pub fn cancel_reset(&mut self) {
        if self.pending_reset.take().is_some() {
            self.status = "Reset cancelled.".into();
        }
    }
    pub fn label(&self, i: usize) -> String {
        let s = &self.names[i];
        if self.focus == Some(i) {
            format!(
                "{}|",
                s.chars()
                    .skip(s.chars().count().saturating_sub(17))
                    .collect::<String>()
            )
        } else {
            short(s, 19)
        }
    }
    pub fn type_key(&mut self, event: &bevy::input::keyboard::KeyboardInput) {
        let Some(i) = self.focus else { return };
        if !event.state.is_pressed() {
            return;
        }
        let s = &mut self.names[i];
        match event.key_code {
            KeyCode::Enter | KeyCode::NumpadEnter => self.focus = None,
            KeyCode::Backspace => {
                if i == 1 {
                    self.custom_name = true;
                }
                s.pop();
                self.replace = false;
            }
            _ => {
                if let Some(text) = &event.text {
                    for c in text.chars().filter(|c| !c.is_control()) {
                        if i == 1 {
                            self.custom_name = true;
                        }
                        if self.replace {
                            s.clear();
                            self.replace = false;
                        }
                        if s.chars().count() < 28 {
                            s.push(c)
                        }
                    }
                }
            }
        }
    }
    pub fn generate(&self, t: &Town) -> Map {
        if t.game_only {
            return crate::town_colony::watch::settlement_on(t.seed, self.alone, t.biome);
        }
        if t.biome == CLEARING {
            return clearing();
        }
        if t.biome == 5 {
            return Map::blank(t.size);
        }
        let mut density = t.density;
        density[4] = 0;
        // Flood a shallow basin when the player adds water to Plains.
        let terrain = if t.biome == 4 && density[3] > 0 {
            2
        } else {
            t.biome
        };
        let mut map = Map::generate(t.size, t.seed, terrain, density);
        seed_small_animals(&mut map, t.seed, t.density[4]);
        map
    }
}

pub(crate) fn seed_small_animals(map: &mut Map, seed: u32, count: i32) {
    let mut state = seed;
    let mut occupied: std::collections::HashSet<_> =
        map.objects.iter().flat_map(|o| o.tiles()).collect();
    let mut remaining = count;
    for _ in 0..map.tiles.len() {
        if remaining <= 0 {
            break;
        }
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let i = (state % map.tiles.len() as u32) as i32;
        let p = ivec2(i % map.size, i / map.size) - IVec2::splat(map.size / 2);
        if map.tiles[i as usize].kind != "Water" && occupied.insert(p) {
            let kind = if remaining == count && crate::town_fauna::has_cat() {
                crate::town_fauna::CAT
            } else { "Hare" };
            map.objects.push(town::Object::at(kind, p.x, p.y, 0));
            remaining -= 1;
        }
    }
}
pub(crate) fn clearing() -> Map {
    use crate::{town::Object, town_harvest::BUSH_KINDS};

    let mut map = Map::blank(CLEARING_SIZE);
    map.name = "Alder Clearing".into();
    map.plan.enabled=true;


    // The pond and treeline frame a level meadow around the starting camp.
    let half = CLEARING_SIZE / 2;
    for z in -half..half {
        for x in -half..half {
            let p = ivec2(x, z);
            let shore_x = x as f32 - 13.0 + (z as f32 * 0.31).sin() * 1.8;
            let shore_z = z as f32 - 7.0;
            let basin = (shore_x / 6.0).powi(2) + (shore_z / 9.0).powi(2);
            let tile = map.cell(p);
            if basin < 1.0 {
                tile.kind = "Water".into();
                tile.depth = if basin < 0.52 { 4 } else { 2 };
            } else if basin < 1.52 {
                tile.kind = "Sand".into();
            } else if x < 1 && (z + 6 + (x + 6).div_euclid(5)).abs() <= 1 {
                tile.kind = "Path".into();
            } else if p.abs().max_element() >= 19 {
                tile.height = (p.abs().max_element() - 18) / 2;
            }
        }
    }

    let mut state = 625_739u32;
    for z in -23i32..=22 {
        for x in -23i32..=22 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let ground = map.tile(x, z);
            if !ground.kind.is_empty() || x.abs().max(z.abs()) < 12 {
                continue;
            }
            let forest = z < -12 || x < -13 || x > 19;
            let draw = state >> 24;
            let kind = match draw {
                0..=28 if forest => ["Pine", "Fir", "Tree", "Maple"][(state >> 18 & 3) as usize],
                29..=33 => "Flowers",
                34..=36 => "Rock",
                37..=42 => BUSH_KINDS[(state >> 16) as usize % BUSH_KINDS.len()],
                _ => continue,
            };
            let mut prop = Object::at(kind, x, z, 0);
            prop.yaw = (state >> 20 & 3) as i32;
            map.place(prop);
        }
    }

    // Ready-to-mark trees and berry bushes are visible from the camp.
    for (kind, x, z) in [
        ("Pine", -10, 2), ("Tree", -11, 5), ("Fir", -9, 7),
        ("Maple", -10, 10), ("Pine", -7, 11), ("Tree", -3, 10),
        ("Red berry bush", 5, -7), ("Blackberry bush", 7, -4),
        ("Blueberry bush", 5, 5), ("Red berry bush", 3, 7),
        ("Flowers", 2, 5), ("Flowers", -7, 5), ("Rock", 6, 9),
        ("Cottage", -8, -9), ("Well", 3, -4),
    ] {
        map.place(Object::at(kind, x, z, 0));
    }
    for (n, (x, z)) in [(-2, -1), (0, 0), (-1, 2)].into_iter().enumerate() {
        let mut villager = Object::at("Villager", x, z, 0);
        let mut person = crate::town_colony::Person::new(&map, &villager, n);
        person.equipment.outfit(n);
        for hour in 0..24 {
            match hour {
                0..=5 | 22..=23 => {person.cycle_hour(hour);person.cycle_hour(hour);}
                7..=11 | 13..=17 => person.cycle_hour(hour),
                _ => {}
            }
        }
        villager.person = Some(Box::new(person));
        map.place(villager);
    }
    seed_small_animals(&mut map, state, 6);
    map.colony.fauna = crate::town_fauna::populate_at(&map, ivec2(-5, -4));
    starter_drops(&mut map);
    map
}

pub(crate) fn starter_drops(map: &mut Map) {
    use crate::{inventory::*, town_pack::Drop};
    for (item, qty, x, z) in [
        (STICK, 4, -5, 2), (STICK, 2, 4, 3), (STICK, 3, -2, 6),
        (ROCK, 3, 5, -1), (ROCK, 2, 3, 6),
        (PLANK, 4, -6, -2), (CLOTH, 1, -2, -3),
        (APPLE, 4, 1, -3), (RATION, 1, 1, 3),
    ] {
        let y = map.tile(x, z).height as f32 * 0.25;
        map.drops.push(Drop {
            loot: Loot { item, qty, wear: 0, origin: 0, pack: None, fish: None },
            at: [x as f32 + 0.5, y, z as f32 + 0.5],
            embedded: None,
        });
    }
}

#[test]
fn clearing_starts_with_three_villagers_and_work_targets() {
    let mut town = Town::default();
    let mut atlas = Atlas::default();
    atlas.new_map(&mut town);
    assert_eq!(town.biome, CLEARING);
    assert_eq!(atlas.names[1], "Alder Clearing");
    let m = atlas.generate(&town);
    assert_eq!(m.size, 50);
    assert_eq!(m.objects.iter().filter(|o| o.person.is_some()).count(), 3);
    assert!(m.tiles.iter().any(|t| t.kind == "Water"));
    assert!(m.objects.iter().filter(|o| crate::town_harvest::tree(o)).count() >= 15);
    assert!(m.objects.iter().filter(|o| crate::town_harvest::bush_ready(o)).count() >= 4);
    assert!(m.drops.iter().all(|d| d.valid() && m.tile(d.at[0].floor() as i32, d.at[2].floor() as i32).kind != "Water"));
    assert!(m.drops.iter().any(|d| d.loot.item == crate::inventory::STICK));
    let saved: Map = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
    assert_eq!(m.objects, saved.objects);
    assert_eq!(m.drops, saved.drops);
    assert!(preview(&m).1.contains("3 villagers"));
}

#[cfg(test)]
fn preview(m: &Map) -> (Image, String) {
    let (image, summary, _) = preview_layout(m);
    (image, summary)
}

pub fn preview_layout(m: &Map) -> (Image, String, [String; 8]) {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let step = (800 / m.size).clamp(4, 14);
    let side = step * m.size;
    let mut data = vec![255; (side * side * 4) as usize];
    let mut paint = |x: i32, y: i32, w: i32, h: i32, color: u32| {
        let [_, r, g, b] = color.to_be_bytes();
        for j in y.max(0)..(y + h).min(side) {
            for i in x.max(0)..(x + w).min(side) {
                let a = ((j * side + i) * 4) as usize;
                data[a..a + 3].copy_from_slice(&[r, g, b]);
            }
        }
    };
    let mut water = 0;
    for (idx, tile) in m.tiles.iter().enumerate() {
        let i = idx as i32 % m.size;
        let j = idx as i32 / m.size;
        let (x, y) = (i * step, j * step);
        let tone = (i as f32 * 0.42 + (j as f32 * 0.46).sin()).sin()
            + (j as f32 * 0.51 - i as f32 * 0.18).cos();
        let c = match tile.kind.as_str() {
            "Water" => {
                water += 1;
                match tile.depth {
                    8.. => 0x2c7791,
                    5.. => 0x3395a6,
                    3.. => 0x4bb1b6,
                    _ => 0x68c3cb,
                }
            }
            "Sand" => 0xedd08a,
            "Path" => 0xdcb477,
            _ if tile.height > 8 => 0xd1cb78,
            _ if tile.height > 4 => 0xc1ca6a,
            _ if tile.height > 0 => 0xadbf5b,
            _ if tone > 1. => 0x98b955,
            _ if tone < -0.8 => 0x89ae50,
            _ => 0x90b351,
        };
        paint(x, y, step, step, c);
        let mut edge = |n: usize, x, y, w, h, light| {
            let neighbor = &m.tiles[n];
            if tile.kind == "Water" && neighbor.kind != "Water" {
                paint(x, y, w, h, 0xd9f6d8)
            } else if tile.height > neighbor.height && tile.kind != "Water" {
                paint(x, y, w, h, if light { 0xede697 } else { 0x826238 })
            }
        };
        if j > 0 {
            edge(idx - m.size as usize, x, y, step, 1, true);
        }
        if j + 1 < m.size {
            edge(idx + m.size as usize, x, y + step - 1, step, 1, false);
        }
        if i > 0 {
            edge(idx - 1, x, y, 1, step, true);
        }
        if i + 1 < m.size {
            edge(idx + 1, x + step - 1, y, 1, step, false);
        }
    }
    let (mut trees, mut rocks, mut animals, mut villagers, mut buildings) = (0, 0, 0, 0, 0);
    for o in &m.objects {
        let x = (o.x + m.size / 2) * step;
        let y = (o.z + m.size / 2) * step;
        let w = o.w * step;
        let h = o.d * step;
        if town::home(o) {
            if o.level == 0 {
                buildings += 1;
            }
            for dz in 0..o.d {
                for dx in 0..o.w {
                    if !o.contains(o.pos() + ivec2(dx, dz)) {
                        continue;
                    }
                    let u = x + dx * step;
                    let v = y + dz * step;
                    paint(
                        u,
                        v,
                        step,
                        step,
                        if dz * 2 < o.d { 0xd97443 } else { 0x974631 },
                    );
                    if dz == 0 {
                        paint(u, v, step, 1, 0x563d32)
                    }
                    if dx == 0 {
                        paint(u, v, 1, step, 0x563d32)
                    }
                    if dx == o.w - 1 {
                        paint(u + step - 1, v, 1, step, 0x563d32)
                    }
                    if dz == o.d - 1 {
                        paint(u, v + step - 1, step, 1, 0x563d32)
                    }
                    if dz == o.d / 2 {
                        paint(u, y + h / 2, step, 2, 0xffbf6a)
                    }
                }
            }
            continue;
        }
        let (sprite, palette): (&[&str], [u32; 4]) = match o.kind.as_str() {
            "Path" | "Bridge" => {
                paint(
                    x,
                    y,
                    w,
                    h,
                    if o.kind == "Path" { 0xdcb477 } else { 0x996538 },
                );
                continue;
            }
            "Fir" | "Pine" => {
                trees += 1;
                (
                    &[
                        "   1   ", "  141  ", " 14331 ", "1433221", " 13321 ", "1433221",
                        "1322221", " 11111 ", "   1   ",
                    ],
                    [0x203f39, 0x255e46, 0x368258, 0x78b956],
                )
            }
            "Maple" | "Tree" | "Apple tree" => {
                trees += 1;
                (
                    &[" 1111 ", "144331", "143321", "133221", " 1221 ", "  11  "],
                    [0x294d36, 0x366836, 0x669630, 0xaed33e],
                )
            }
            "Rock" => {
                rocks += 1;
                (
                    &["  111 ", " 14431", "143321", "132221", " 1111 "],
                    [0x57564a, 0x737570, 0xada999, 0xeadcc0],
                )
            }
            k if crate::town_harvest::bush(k) => (
                &[" 1111 ", "144321", "133221", " 1111 "],
                [0x426028, 0x639027, 0x9bbb32, 0xd3dd57],
            ),
            crate::town_fauna::CAT | "Hare" | "Hawk" | "Bird" => {
                animals += 1;
                (
                    &[
                        " 1 1   ", "14141  ", " 14411 ", "1414431", "1444334", " 13131 ",
                    ],
                    [0x593e31, 0x985431, 0xcea275, 0xfff2cf],
                )
            }
            "Villager" => {
                villagers += 1;
                (
                    &[" 111 ", "14441", " 444 ", "13331", " 333 ", " 1 1 "],
                    [0x633c26, 0x924611, 0x16897a, 0xffbe80],
                )
            }
            _ => continue,
        };
        let scale = if crate::town_harvest::bush(&o.kind) || o.kind == "Rock" {
            1
        } else {
            2
        };
        for (j, row) in sprite.iter().enumerate() {
            for (i, c) in row.bytes().enumerate() {
                if c != b' ' {
                    paint(
                        x + w / 2 + (i as i32 - row.len() as i32 / 2) * scale,
                        y + h + (j as i32 - sprite.len() as i32) * scale,
                        scale,
                        scale,
                        palette[(c - b'1') as usize],
                    );
                }
            }
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: side as u32,
            height: side as u32,
            ..default()
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    );
    image.sampler = bevy::image::ImageSampler::nearest();
    let population = if villagers == 1 { "1 villager".to_owned() } else { format!("{villagers} villagers") };
    let values = [
        format!("{0} × {0}", m.size),
        m.seed.map_or_else(|| "—".to_owned(), |s| s.to_string()),
        villagers.to_string(),
        buildings.to_string(),
        trees.to_string(),
        rocks.to_string(),
        water.to_string(),
        animals.to_string(),
    ];
    let seed = m.seed.map_or(String::new(), |s| format!("   ·   Seed {s}"));
    (
        image,
        format!(
            "{0} × {0}{seed}   ·   {buildings} buildings   ·   {population}\n{trees} trees   ·   {rocks} rocks   ·   {water} water tiles   ·   {animals} animals",
            m.size
        ),
        values,
    )
}

fn map_subtitle(m: &Map) -> String {
    let seed = m.seed.map_or_else(|| "No seed".to_owned(), |s| format!("Seed {s}"));
    format!("{seed}  ·  {} × {}", m.size, m.size)
}

fn terrain_thumbnail(m: &Map) -> Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    const SIDE: usize = 80;
    let mut data = vec![0; SIDE * SIDE * 4];
    for y in 0..SIDE {
        for x in 0..SIDE {
            let tx = (x * m.size as usize / SIDE).min(m.size.saturating_sub(1) as usize);
            let ty = (y * m.size as usize / SIDE).min(m.size.saturating_sub(1) as usize);
            let Some(tile) = m.tiles.get(ty * m.size as usize + tx) else { continue };
            let tone = (tx as f32 * 0.42 + (ty as f32 * 0.46).sin()).sin()
                + (ty as f32 * 0.51 - tx as f32 * 0.18).cos();
            let color: u32 = match tile.kind.as_str() {
                "Water" => match tile.depth { 8.. => 0x2c7791, 5.. => 0x3395a6, 3.. => 0x4bb1b6, _ => 0x68c3cb },
                "Sand" => 0xedd08a,
                "Path" => 0xdcb477,
                _ if tile.height > 8 => 0xd1cb78,
                _ if tile.height > 4 => 0xc1ca6a,
                _ if tile.height > 0 => 0xadbf5b,
                _ if tone > 1. => 0x98b955,
                _ if tone < -0.8 => 0x89ae50,
                _ => 0x90b351,
            };
            let [_, r, g, b] = color.to_be_bytes();
            let i = (y * SIDE + x) * 4;
            data[i..i + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
    for o in &m.objects {
        let rgb = match o.kind.as_str() {
            "Pine" | "Fir" | "Maple" | "Tree" | "Apple tree" => [47,103,50],
            "Rock" => [126,119,91],
            _ if town::home(o) => [155,73,39],
            _ => continue,
        };
        let x=(o.x+m.size/2)*SIDE as i32/m.size.max(1);
        let y=(o.z+m.size/2)*SIDE as i32/m.size.max(1);
        if (0..SIDE as i32).contains(&x) && (0..SIDE as i32).contains(&y) {
            let i=(y as usize*SIDE+x as usize)*4;
            data[i..i+3].copy_from_slice(&rgb);
        }
    }
    let mut image = Image::new(
        Extent3d { width: SIDE as u32, height: SIDE as u32, ..default() },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    );
    image.sampler = bevy::image::ImageSampler::nearest();
    image
}

#[test]
fn draft_matches_preview() {
    let mut town = Town::default();
    let mut atlas = Atlas::default();
    atlas.new_map(&mut town);
    for biome in 0..6 {
        town.biome = biome;
        town.size = 44;
        town.density[3] = water(biome);
        let m = atlas.generate(&town);
        assert!(m == atlas.generate(&town));
        let (_, caption) = preview(&m);
        assert!(caption.contains(if biome == 5 {
            "0 animals"
        } else {
            "12 animals"
        }));
    }
}

#[test]
fn settlement_terrain_survives_reset_with_dry_founders() {
    let mut t = Town::default();
    t.game_only = true;
    let mut atlas = Atlas::default();
    atlas.new_map(&mut t);
    atlas.alone = false;
    for terrain in 0..LANDSCAPES.len() {
        t.biome = terrain;
        t.seed = 48496;
        t.map = atlas.generate(&t);
        assert_eq!(t.map.tiles.iter().any(|tile| tile.kind == "Water"), terrain != DRY_PLAINS);
        for x in -1..=1 {
            assert_eq!(t.map.water_depth(ivec2(x, 0)), 0);
        }
        assert_eq!(t.map.objects.iter().filter(|o| o.kind == "Villager").count(), 3);
        atlas.slots = vec![(t.map.slot, t.map.name.clone())];
        atlas.selected = Some(0);
        atlas.preview_reset(&t);
        let reset = atlas.pending_reset.take().unwrap();
        assert_eq!(reset.settlement_terrain, terrain);
        assert!(reset.tiles == t.map.tiles);
    }
}
