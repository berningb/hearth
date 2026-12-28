use super::*;
use bevy::{
    input::mouse::AccumulatedMouseMotion,
    math::bounding::{Aabb3d, RayCast3d},
};
use std::collections::HashMap;
use town::*;
#[path = "build/paint.rs"]
mod paint;
mod controls;
pub(crate) mod building;
mod minimap;
pub(crate) mod targets;
use controls::controls;
#[path = "../entities/player/mod.rs"]
mod town_player;
pub(crate) use town_player::{fishing_audio,play_cue};
pub(crate) use town_player::{guarded_power,melee_damage,melee_reach,yard_blocks,Player,Scene as LootScene};
pub(crate) use town_player::SightCamera;

#[derive(Resource, Default)]
pub(crate) struct Edit {
    pub(crate) watch: bool,
    pub(crate) autopilot: bool,
    resume_control: bool,
    pub(crate) watch_log_open: bool,
    pub(crate) watch_run: Option<crate::town_colony::watch::Recorder>,
    pub(crate) practice_start: Option<u64>,
    pub(crate) player: Option<Player>,
    pub(crate) delivery: Option<town_pack::delivery::Order>,
    pub(crate) bindings: menu::Bindings,
    pub(crate) plan: bool,
    target_zoom: f32,
    anchor: Vec2,
    fixtures: Vec<Object>,
    fixture_rev: u64,
    supports: Vec<(usize, Vec3, Vec3)>,
    support: Option<(usize, Vec3, Vec3)>,

    pub(crate) library_drag: bool,
    building_placement: Option<String>,
    ghost: Option<(Object, bool)>,
    pub(crate) section: Option<(usize, IVec2, IVec2)>,
    pub(crate) corner: Option<(usize, IVec2, usize)>,
    pub(crate) wall: Option<(usize, IVec2, usize, i32)>,
    span: i32,
    pub(crate) focus: Vec3,
    pub(crate) zoom: f32,
    pub(crate) pitch: f32,
    pub(crate) auto: bool,
    history: Vec<Map>,
    redo: Vec<Map>,
    clipboard: Vec<Object>,
    drag: Option<Drag>,
    selection_origin: Option<Vec2>,
    stroke: Option<IVec2>,
    sculpted: Cells,
    sculpt_ray: Option<Ray3d>,
    wall_start: Option<Vec2>,
    last_paint: Option<paint::Target>,
    building_click: Option<BuildingClick>,
    pub(crate) multi: Vec<usize>,
    world_selection: Vec<targets::Target>,
    inspected_drop: Option<(usize,Vec3)>,
    pub(crate) item_labels: Vec<(Rect,targets::Target)>,
    blueprint: Option<BlueprintKey>,
    herd_revision: u64,
    pub(crate) death: Option<crate::town_fauna::death::Death>,
    pub(crate) dirty: bool,
    saved_timer: f32,
    pub(crate) testing: bool,
}
impl Edit {
    pub(crate) fn discovered(&self, _at: IVec2) -> bool {
        true
    }

    pub(crate) fn cancel_selected_blueprint(&mut self, t: &mut Town) -> bool {
        let Some(key) = self.blueprint.take() else { return false };
        if let Some(index) = key.index(t)
            && let Some(notice) = crate::town_colony::cancel_blueprint(&mut t.map, index)
        {
            t.notice = notice;
            t.revision += 1;
            self.dirty = true;
        }
        true
    }

    pub(crate) fn selected_blueprint<'a>(&self, t: &'a Town) -> Option<&'a crate::town::Object> {
        t.map.plan.blueprints.get(self.blueprint.as_ref()?.index(t)?)
    }

    pub(crate) fn inspect_target(&mut self, t: &mut Town, target: targets::Target) {
        t.tool = "Select".into();
        controls::game_selection_press(t, self, Some(target), Vec2::ZERO);
    }

    pub(crate) fn center_surface(&mut self, t: &mut Town, position: Vec3) {
        self.focus = position;
        self.target_zoom = self.zoom;
        if t.map.view_floor.take().is_some() || t.terrain_peel.is_some() {
            t.map.mine_top = None;
            t.mine_view_origin = None;
            t.terrain_peel = None;
            t.zone_hover = None;
            t.revision += 1;
        }
    }

    pub(crate) fn can_autopilot(&self, t: &Town) -> bool {
        t.active && t.game_only && !t.choosing_map && !t.items_open && !t.map.colony.storage.open
            && (!self.watch || self.autopilot)
    }

    pub(crate) fn control_resident(&mut self, t: &mut Town) {
        if self.player.is_some() || !t.game_only || self.testing
            || self.watch { return; }
        if t.map.colony.speed > 5 { t.map.colony.speed = 1; }
        let target = t.map.objects.iter().enumerate().filter_map(|(i, o)| {
            let p = crate::town_colony::beds::eligible(o)?;
            Some((!p.return_control, i, p.position))
        }).min_by_key(|&(other, i, _)| (other, i));
        if let Some((_, i, position)) = target {
            t.selected = Some(i);
            self.center_surface(t, position);
            town_player::enter(t, self);
        }
    }

    pub(crate) fn stop_autopilot(&mut self, t: &mut Town) {
        if !self.autopilot { return; }
        self.watch_run = None;
        self.watch_log_open = false;
        self.watch = false;
        self.autopilot = false;
        if !t.map.colony.founder_settlement() {
            crate::town_colony::watch::release(&mut t.map);
        } else if t.map.colony.speed > 5 {
            t.map.colony.speed = 1;
        }
        self.dirty = true;
    }

    pub(crate) fn toggle_autopilot(&mut self, t: &mut Town) {
        let returning = self.autopilot;
        if returning {
            self.stop_autopilot(t);
        } else {
            let target = self.player.as_ref().map(|p| p.index);
            self.resume_control = target.is_some();
            town_player::leave(t, self);
            for (i, o) in t.map.objects.iter_mut().enumerate() {
                if let Some(p) = o.person.as_mut() {
                    p.return_control = Some(i) == target;
                    if p.return_control {
                        p.stay = false;
                        p.drafted = false;
                    }
                }
            }
            crate::town_colony::watch::take_over(t);
            self.autopilot = true;
            self.watch = true;
            self.watch_run = Some(crate::town_colony::watch::Recorder::start(t));
            self.dirty = true;
        }
        t.command = None;
        t.selected = None;
        t.dock = crate::settlement_ui::Dock::Closed;
        t.tool = "Select".into();
        t.work_menu = None;
        t.order_press = None;
        t.zone = None;
        t.zone_drag = None;
        t.zone_brush = None;
        t.map.colony.open = false;
        self.multi.clear();
        self.world_selection.clear();
        self.selection_origin = None;
        self.blueprint = None;
        self.building_placement = None;
        self.stroke = None;
        self.drag = None;
        t.revision += 1;
        if returning && self.resume_control { self.control_resident(t); }
    }

    pub(crate) fn set_workspace(&mut self, t: &mut Town, editor: bool) {
        if editor { self.stop_autopilot(t); }
        if editor && self.player.is_some() { town_player::leave(t, self); }
        if t.editor_only == editor && t.game_only == !editor { return; }
        t.editor_only = editor;
        t.game_only = !editor;
        t.dock = if editor { crate::settlement_ui::Dock::Build } else { crate::settlement_ui::Dock::Closed };
        t.grid = editor;
        t.map.view_floor = None;
        t.terrain_peel = None;
        t.mine_view_origin = None;
        t.map.colony.open = false;
        t.items_open = false;
        t.zone = None;
        t.zone_ui = false;
        t.zone_drag = None;
        t.zone_brush = None;
        t.selected = None;
        t.command = None;
        t.tool = "Select".into();
        t.notice.clear();
        self.history.clear();
        self.redo.clear();
        self.multi.clear();
        self.world_selection.clear();
        self.blueprint = None;
        self.drag = None;
        self.selection_origin = None;
        self.stroke = None;
        self.wall = None;
        self.corner = None;
        self.section = None;
        self.support = None;
        self.building_click = None;
        self.building_placement = None;
        self.library_drag = false;
    }

    pub(crate) fn inspect_death(&mut self, death: crate::town_fauna::death::Death) {
        self.death = Some(death);
        self.world_selection.clear();
        self.world_selection.push(targets::Target::Fallen);
    }

    // Replay removals in order so two deaths on one tick cannot swap identities.
    pub(crate) fn sync_herd(&mut self, fauna: &mut crate::town_fauna::Fauna) {
        use targets::Target;
        let count = fauna.removal_revision.wrapping_sub(self.herd_revision) as usize;
        if count > fauna.removals.len() {
            self.world_selection.retain(|id| !matches!(id, Target::Animal(_)));
        } else {
            for (index, record) in fauna.removals.drain(fauna.removals.len() - count..) {
                if self.single_world() == Some(Target::Animal(index))
                    && let Some(death) = record
                {
                    self.inspect_death(death);
                    break;
                }
                self.world_selection.retain_mut(|id| {
                    if let Target::Animal(i) = id {
                        if *i == index { return false; }
                        *i -= usize::from(*i > index);
                    }
                    true
                });
            }
        }
        fauna.removals.clear();
        self.herd_revision = fauna.removal_revision;
    }

    pub(crate) fn single_world(&self) -> Option<targets::Target> {
        match self.world_selection.as_slice() {
            [id] if self.multi.is_empty() => Some(*id),
            _ => None,
        }
    }

    pub(crate) fn world_selection_info(&self, t: &Town) -> Option<String> {
        if let Some(key) = &self.blueprint {
            return Some(format!("{} blueprint / X to cancel", crate::town_ui::card_name(&key.kind)));
        }
        if self.support.is_some() {
            return Some("Support column".into());
        }
        let first = self.world_selection.first()?;
        let count = self.world_selection.len() + self.multi.len();
        Some(if count == 1 { first.label(t) } else { format!("{count} selected") })
    }

    pub(crate) fn dragging(&self) -> bool {
        self.moving_objects() || self.selection_origin.is_some()
    }

    pub(crate) fn moving_objects(&self) -> bool {
        self.drag.is_some()
    }
}
#[derive(Clone)]
struct Drag {
    cursor_y: f32,
    initial_cut: i32,
    steps: i32,
    anchor: IVec2,
    span: i32,
    grab: Vec2,
    start: IVec2,
    before: Map,
    indices: Vec<usize>,
    edge: Option<usize>,
    height: f32,
    copy: bool,
}
#[test]
fn switching_workspaces_preserves_map_and_blocks_editor_shortcuts() {
    let mut t = Town { map: Map::blank(20), ..default() };
    t.map.objects.push(Object::at("Chair", 0, 0, 0));
    let mut e = Edit::default();
    e.set_workspace(&mut t, true);
    let before = t.map.clone();
    e.history.push(Map::blank(20));
    e.set_workspace(&mut t, false);
    assert!(e.history.is_empty() && t.game_only && !t.editor_only);
    t.selected = Some(0);
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::Delete);
    controls::editor_command(&mut t, &mut e, &keys, &default(), false, false, None);
    assert!(t.map == before);
    t.map.objects[0].relocate_to = Some([4, 2]);
    crate::settlement::paint(&mut t.map, crate::settlement::Tool::Cancel, None, [4,2], [4,2]);
    assert_eq!(t.map.objects[0].relocate_to, None);
    e.set_workspace(&mut t, true);
    assert!(t.editor_only && !t.game_only && t.grid);
    assert_eq!(t.dock, crate::settlement_ui::Dock::Build);
}

#[test]
fn designer_releases_and_rejects_pawn_control() {
    let mut t = Town { map: Map::blank(20), ..default() };
    t.map.objects.push(Object::at("Villager", 0, 0, 0));
    let mut e = Edit::default();
    e.set_workspace(&mut t, false);
    t.selected = Some(0);
    town_player::enter(&mut t, &mut e);
    assert!(e.player.is_some());
    e.set_workspace(&mut t, true);
    assert!(e.player.is_none());
    t.selected = Some(0);
    town_player::enter(&mut t, &mut e);
    assert!(e.player.is_none());
}

fn file(slot: u8) -> std::path::PathBuf {
    static DIRECTORY: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    DIRECTORY
        .get_or_init(|| {
            if std::env::args().any(|a| a == "--test-town") {
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos();
                std::env::temp_dir().join(format!("hearth-test-{}-{stamp}", std::process::id()))
            } else {
                stash::folder()
            }
        })
        .join(format!("town-{slot}.json"))
}
pub(crate) fn read(slot: u8) -> Option<Map> {
    read_map(&file(slot))
}
const MAP_BYTE_LIMIT: u64 = 32 * 1024 * 1024;
fn read_map(path: &std::path::Path) -> Option<Map> {
    if std::fs::metadata(path).ok()?.len() > MAP_BYTE_LIMIT {
        return None;
    }
    let mut m: Map = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    if !m.tiles.iter_mut().all(Tile::migrate_mine) { return None; }
    ((16..=200).contains(&m.size)
        && m.size % 2 == 0
        && m.tiles.len() == (m.size * m.size) as usize
        && m.objects.iter().all(|o| {
            o.w > 0
                && o.d > 0
                && o.w <= 128
                && o.d <= 128
                && o.color < COLORS.len()
                && o.roof < 6
                && o.smoke < 4
                && o.removed_posts.iter().all(|&[x, z]| (0..o.w).contains(&x) && (0..o.d).contains(&z))
                && o.corners.iter().all(|&([x, z], k, s)| {
                    (0..o.w).contains(&x) && (0..o.d).contains(&z) && k < 4 && (1..=2).contains(&s)
                })
                && o.group < u64::MAX / 2
                && o.finish < 12
                && o.roof_finish.is_none_or(|v| v < 9)
                && o.floor_finish.is_none_or(|v| v < 9)
                && (0..4).contains(&o.yaw)
                && (0..16).contains(&o.level)
                && m.inside(o.pos())
                && m.inside(o.last_cell())
        }))
    .then(|| {
        // Old Build cards placed the unrigged model instead of the working fixture.
        for o in &mut m.objects {
            if o.kind == "Workshop/Game/assets/outhouse" && !o.decor
                && o.group == 0 && o.level == 0 && o.elevation == 0. && o.mine_floor.is_none()
            {
                o.kind = "Outhouse".into();
            }
        }
        crate::town_storage::migrate_tables(&mut m);
        town_land::fence::migrate(&mut m);
        for o in &mut m.objects{
            if !o.dead()&&let Some(p)=o.person.as_mut(){p.equipment.organize_legacy();}
        }
        if m.hearth_version == 0 {
            m.migrate_stoves();
        }
        if m.hearth_version < 2 {
            m.flood_old_cuts();
            m.hearth_version = 2;
        }
        m
    })
}
fn write(map: &Map, slot: u8) -> std::io::Result<()> {
    let p = file(slot);
    // Manual saves and map switches must publish after the last queued snapshot.
    if slot == 0 {
        // A failed older write can be superseded by this newer full snapshot.
        if let Err(error) = finish_save(true) {
            eprintln!("Previous autosave failed: {error}");
        }
    }
    write_snapshot(map.clone(), p)
}

fn write_snapshot(mut map: Map, p: std::path::PathBuf) -> std::io::Result<()> {
    use std::io::Write;
    crate::town_colony::snapshot_orders(&mut map);
    let data = serde_json::to_vec(&map)?;
    // Keep the previous readable town if this snapshot exceeds the loader limit.
    if data.len() as u64 > MAP_BYTE_LIMIT {
        return Err(std::io::Error::other("Town exceeds the 32 MiB save limit"));
    }
    std::fs::create_dir_all(p.parent().unwrap())?;
    let next = p.with_extension("tmp");
    let mut file = std::fs::File::create(&next)?;
    file.write_all(&data)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(next, p)
}
pub(crate) fn save_named(t: &mut Town, e: &Edit, title: String) -> Result<String, String> {
    if e.watch { return Err("Practice sessions cannot be saved".into()); }
    if e.testing && !std::env::args().any(|a| a == "--test-town") {
        return Err("Saving disabled during tests".into());
    }
    let mut map = t.map.clone();
    if map.slot == 0 {
        map.slot = (1..=255)
            .find(|&i| !file(i).exists())
            .ok_or("No free slots. Export a copy.")?;
    }
    map.name = if title.trim().is_empty() {
        "Untitled".into()
    } else {
        title.trim().chars().take(28).collect()
    };
    write(&map, map.slot).map_err(|_| "Could not save map. Export a copy.")?;
    t.slot = map.slot;
    t.map = map;
    write(&t.map, 0).map_err(|_| "Saved map but could not update autosave.")?;
    Ok(format!("Saved {}", t.map.name))
}
pub(crate) fn play_map(
    t: &mut Town,
    e: &mut Edit,
    atlas: &crate::town_maps::Atlas,
) -> Result<(), String> {
    if t.game_only && atlas.selected.is_none() && !atlas.situation {
        return Err("Choose a starting situation.".into());
    }
    if atlas.current_selected() {
        if t.game_only && t.choosing_map { town_player::leave(t, e); }
        return Ok(());
    }
    if !atlas.empty_start {
        save_named(t, e, atlas.names[0].clone())?;
    }
    let mut next = if let Some(map) = &atlas.saved {
        map.clone()
    } else {
        let mut map = atlas.generate(t);
        map.name = atlas.names[1].trim().to_string();
        map.slot = (1..=255)
            .find(|&i| !file(i).exists())
            .ok_or("No free slots. Export a copy.")?;
        write(&map, map.slot).map_err(|_| "Could not save new map.")?;
        map
    };
    next.colony.open = false;
    write(&next, 0).map_err(|_| "Map switch cancelled. Could not update autosave.")?;
    activate_map(t, e, next);
    Ok(())
}

pub(crate) fn reset_map(t: &mut Town, e: &mut Edit, atlas: &mut crate::town_maps::Atlas) -> Result<(), String> {
    if e.watch || (e.testing && !std::env::args().any(|a| a == "--test-town")) {
        return Err("Reset unavailable in practice mode.".into());
    }
    commit_reset(t, e, atlas, write)
}

fn commit_reset(t: &mut Town, e: &mut Edit, atlas: &mut crate::town_maps::Atlas,
    save: impl Fn(&Map, u8) -> std::io::Result<()>) -> Result<(), String> {
    let fresh = atlas.pending_reset.as_deref().ok_or("Select a map first.")?;
    let row = atlas.selected.ok_or("Select a map first.")?;
    if atlas.slots.get(row).map(|s| s.0) != Some(fresh.slot) || (row == 0) != (fresh.slot == t.map.slot) {
        return Err("Map selection changed. Select it again.".into());
    }
    if fresh.slot != 0 {
        save(fresh, fresh.slot).map_err(|_| "Could not reset saved map.")?;
    }
    if row == 0 {
        if fresh.slot == 0 {
            save(fresh, 0).map_err(|_| "Could not reset autosave.")?;
        }
        activate_map(t, e, *atlas.pending_reset.take().unwrap());
        atlas.names[0] = crate::town_maps::name(&t.map).into();
        if t.map.slot != 0 && save(&t.map, 0).is_err() {
            return Err("Map reset. Autosave failed and will retry.".into());
        }
    } else {
        atlas.saved = atlas.pending_reset.take().map(|m| *m);
    }
    Ok(())
}

#[test]
fn interrupted_snapshot_and_failed_publish_keep_the_existing_town() {
    // Keep actual player slots and the process-wide autosave worker out of this check.
    let dir = std::env::temp_dir().join(format!("hearth-snapshot-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&dir).unwrap();
    let slot = dir.join("town-1.json");
    let next = slot.with_extension("tmp");
    let mut m = Map::blank(20);
    m.name = "First".into();
    let mut actor = Object::at("Villager", 0, 0, 0);
    actor.person = Some(Box::new(crate::town_colony::Person::new(&m, &actor, 0)));
    m.objects.push(actor);
    // No saved_work or saved_order exists in the legacy snapshot.
    std::fs::write(&slot, serde_json::to_vec(&m).unwrap()).unwrap();
    std::fs::write(&next, b"{").unwrap();
    assert_eq!(read_map(&slot).unwrap().name, "First");
    assert!(read_map(&next).is_none());
    std::fs::remove_file(&next).unwrap();
    std::fs::create_dir(&next).unwrap();
    m.name = "Second".into();
    assert!(write_snapshot(m.clone(), slot.clone()).is_err());
    assert_eq!(read_map(&slot).unwrap().name, "First");
    std::fs::remove_dir(&next).unwrap();
    crate::town_colony::direct(&mut m, 0, [3, 0], None);
    write_snapshot(m, slot.clone()).unwrap();
    let mut t = Town::default();
    let mut e = Edit::default();
    activate_map(&mut t, &mut e, Map::blank(36));
    assert_eq!(t.map.size, 36);
    let auto = dir.join("town-0.json");
    write_snapshot(read_map(&slot).unwrap(), auto.clone()).unwrap();
    let saved = read_map(&auto).unwrap();
    assert!(saved == read_map(&slot).unwrap());
    activate_map(&mut t, &mut e, read_map(&slot).unwrap());
    assert_eq!(t.map.name, "Second");
    std::fs::remove_file(auto).unwrap();
    assert!(t.map.objects[0].person.is_some());
    std::fs::remove_file(slot).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn reset_preview_cancel_and_commit_isolate_slots() {
    use crate::town_maps::{Atlas, clearing};
    let mut t = Town { map: clearing(), ..default() };
    t.map.slot = 5;
    t.map.name = "My camp".into();
    t.map.objects.clear();
    t.map.drops.clear();
    let mut e = Edit::default();
    e.history.push(t.map.clone());
    let mut a = Atlas::default();
    a.slots = vec![(5, t.map.name.clone()), (2, "Beach".into())];
    a.select(0);
    a.preview_reset(&t);
    assert_eq!(a.pending_reset.as_ref().unwrap().drops.len(), 9);
    a.cancel_reset();
    assert!(t.map.objects.is_empty() && a.pending_reset.is_none());
    a.preview_reset(&t);
    assert!(commit_reset(&mut t, &mut e, &mut a, |_, _| Err(std::io::ErrorKind::PermissionDenied.into())).is_err());
    assert!(t.map.objects.is_empty());
    let saves = std::cell::RefCell::new(std::collections::HashMap::new());
    let save = |m: &Map, slot| {
        saves.borrow_mut().insert(slot, serde_json::to_vec(m).unwrap());
        Ok(())
    };
    commit_reset(&mut t, &mut e, &mut a, save).unwrap();
    assert!(e.history.is_empty());
    assert_eq!(t.map.name, "My camp");
    assert_eq!(t.map.slot, 5);
    assert_eq!(t.map.objects.iter().filter(|o| o.person.is_some()).count(), 3);
    assert_eq!(saves.borrow()[&0], saves.borrow()[&5]);
    let active = t.map.clone();
    a.selected = Some(1);
    let mut other = Map::blank(44);
    other.slot = 2;
    other.name = "Beach".into();
    other.objects.push(Object::at("Chair", 0, 0, 0));
    a.saved = Some(other);
    a.preview_reset(&t);
    commit_reset(&mut t, &mut e, &mut a, save).unwrap();
    let restored: Map = serde_json::from_slice(&saves.borrow()[&2]).unwrap();
    assert!(restored.objects.is_empty() && restored.size == 44 && restored.slot == 2);
    assert!(t.map == active);
    assert_eq!(saves.borrow()[&0], serde_json::to_vec(&active).unwrap());
}

fn activate_map(t: &mut Town, e: &mut Edit, mut next: Map) {
    // Browsing the map list must never run pathfinding for every slot.
    crate::town_colony::restore_orders(&mut next);
    e.player = None;
    t.seed = next.seed.unwrap_or(t.seed);
    t.map = next;
    t.stroll.clear();
    t.exterior.clear();
    t.peel = None;
    t.terrain_peel = None;
    t.mine_view_origin = None;
    t.mine_hover = None;
    t.work_menu = None;
    t.order_press = None;
    t.zone_ui = false;
    t.loot_focus = None;
    t.cart_focus = None;
    t.crate_focus = None;
    e.delivery = None;
    e.support = None;
    e.building_click = None;
    e.building_placement = None;
    t.zone=None; t.zone_drag=None; t.zone_hover=None; t.dock=crate::settlement_ui::Dock::Build; t.zone_brush=None;
    if t.game_only || (!t.editor_only && t.map.plan.enabled) {t.dock=crate::settlement_ui::Dock::Closed;t.grid=false; e.zoom=23.;}
    t.slot = t.map.slot;
    t.size = t.map.size;
    t.selected = None;
    t.tool = "Select".into();
    t.cut = 99;
    t.notice = format!("Opened {}", crate::town_maps::name(&t.map));
    e.focus = Vec3::ZERO;
    e.multi.clear();
    e.world_selection.clear();
    e.blueprint = None;
    e.history.clear();
    e.redo.clear();
    e.drag = None;
    e.selection_origin = None;
    e.stroke = None;
    e.section = None;
    e.wall = None;
    e.corner = None;
    changed(t, e);
}
fn active(t: Res<Town>, m: Res<menu::Menu>) -> bool {
    t.active && !m.open
}
#[derive(Default, Reflect, GizmoConfigGroup)]
pub(crate) struct SelectionLines;
#[derive(Component)]
pub(crate) struct SkyLight;
pub(crate) fn starts_in_game() -> bool {
    std::env::args().any(|a| a == "--build")
}

pub fn install(app: &mut App) {
    minimap::install(app);
    town_player::install_vision(app);
    app.add_systems(
        Update,
        town_player::vision
            .after(controls)
            .before(town_land::render),
    );
    let mut config = GizmoConfig::default();
    config.line.width = 1.85;
    config.depth_bias = -1.;
    app.insert_gizmo_config(SelectionLines, config);
    let testing = std::env::args().any(|a| a.starts_with("--test-"));
    let launch = !testing && starts_in_game();
    let mut saved_map = (!testing).then(|| read(0)).flatten();
    if let Some(map) = &mut saved_map { crate::town_colony::restore_orders(map); }
    let no_autosave = saved_map.is_none();
    let map = if testing { Map::village() } else { saved_map.unwrap_or_else(|| {
        let mut map = crate::town_colony::watch::settlement(settlement_seed(), false);
        map.name = "River Valley".into();
        map
    }) };
    app.insert_resource(Town {
        game_only: launch,
        active: launch || std::env::args().any(|a| a == "--build"),
        choosing_map: launch,
        no_autosave,
        weather: [15, 0, 20],
        size: map.size,
        dock: if testing {default()} else {crate::settlement_ui::Dock::Closed},
        seed: map.seed.unwrap_or(1),
        biome: 0,
        slot: map.slot.max(1),
        density: [100; 5],
        map,
        tool: "Select".into(),
        yaw: 0.56,
        grid: testing,
        brush: 1,
        step: 1,
        palette: 1,
        paint_target: 0,
        paint_finish: None,
        cut: 99,
        revision: 1,
        ..default()
    })
    .insert_resource(Edit {
        watch: false,
        autopilot: false,
        resume_control: false,
        watch_log_open: false,
        watch_run: None,
        practice_start: None,
        player: None,
        delivery: None,
        bindings: menu::Bindings::load(),
        library_drag: false,
        building_placement: None,
        ghost: None,
        section: None,
        corner: None,
        wall: None,
        span: 1,
        focus: vec3(-2., 0.6, 2.),
        zoom: 21.,
        target_zoom: 21.,
        plan: false,
        anchor: Vec2::ZERO,
        fixtures: vec![],
        fixture_rev: 0,
        supports: vec![],
        support: None,
        pitch: 0.77,
        auto: true,
        history: vec![],
        redo: vec![],
        clipboard: vec![],
        drag: None,
        selection_origin: None,
        stroke: None,
        sculpted: Cells::new(),
        sculpt_ray: None,
        wall_start: None,
        last_paint: None,
        building_click: None,
        multi: vec![],
        world_selection: vec![],
        inspected_drop: None,
        item_labels: vec![],
        blueprint: None,
        herd_revision: 0,
        death: None,
        dirty: false,
        saved_timer: 0.,
        testing,
    });
    if std::env::args().any(|a| a == "--test-town") {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ));
        if std::env::args().any(|arg|arg=="--fish-orders-review") {
            app.add_systems(PreUpdate, fish_orders_review.after(bevy::input::InputSystem).before(bevy::ui::UiSystem::Focus).run_if(crate::replay_playback::scripted));
        } else if std::env::args().any(|arg|arg=="--fishing-review") {
            app.add_systems(PreUpdate, fishing_review.after(bevy::input::InputSystem).run_if(crate::replay_playback::scripted));
        } else if std::env::args().any(|arg|arg=="--eel-review"){
            app.add_systems(PreUpdate, eel_review.run_if(crate::replay_playback::scripted));
        } else {
        app.add_systems(
            PreUpdate,
            review
                .after(bevy::input::InputSystem)
                .before(bevy::ui::UiSystem::Focus)
                .run_if(crate::replay_playback::scripted),
        );
        }
    }
    town_land::install(app);
    town_buildings::install(app);
    app.add_systems(Startup, town_ui::setup)
        .add_systems(Update, (town_ui::labels::update, town_ui::snooze::update).after(town_ui::update))
        .add_systems(
            Update,
            scene
                .before(inventory::input::<false>)
                .before(town_ui::input),
        )
        .add_systems(
            Update,
            (
                import_map,
                town_ui::workspace::pointer,
                town_ui::input,
                town_pack::prepare,
                town_pack::book::ui::input.run_if(town_pack::playing),
                inventory::input::<true>.run_if(town_pack::playing),
                town_pack::commit.run_if(town_pack::playing),
                town_ui::map_preview,
                controls,
                town_player::arrows,
                show_ghost,
                town_land::render,
                town_health::shafts,
                (crate::health::particles,crate::health::corpse_pools).chain(),
                town_buildings::render,
                town_ui::update,
                town_ui::workspace::layout,
                town_ui::use_lines,
                town_ui::sky_clock,
            )
                .chain()
                .run_if(active),
        )
        .add_systems(Last, (autosave, town_ui::workspace::persist));
}
// One in-flight snapshot, no backlog. The worker never touches game state.
type SaveJob = std::thread::JoinHandle<std::io::Result<()>>;
static SAVING: std::sync::Mutex<Option<SaveJob>> = std::sync::Mutex::new(None);

pub(crate) fn finish_save(wait: bool) -> std::io::Result<bool> {
    let mut slot = SAVING.lock().unwrap();
    if !wait && slot.as_ref().is_some_and(|job| !job.is_finished()) {
        return Ok(false);
    }
    if let Some(job) = slot.take() {
        job.join().map_err(|_| std::io::Error::other("Autosave worker stopped"))??;
    }
    Ok(true)
}

fn autosave(
    mut e: ResMut<Edit>,
    mut t: ResMut<Town>,
    m: Res<menu::Menu>,
    time: Res<Time>,
    mut exit: EventReader<AppExit>,
) {
    if t.choosing_map || e.testing || (e.watch && !e.autopilot) { return; }
    let flush = m.open || !t.active || exit.read().next().is_some();
    if e.dirty { e.saved_timer -= time.delta_secs(); }
    let _timing = crate::frame_stats::measure(crate::frame_stats::Work::Autosave);
    let _phase = crate::frame_stats::phase(5);
    match finish_save(flush) {
        Ok(false) => return,
        Err(_) => {
            e.dirty = true;
            t.notice = "Autosave failed".into();
        }
        Ok(true) => {}
    }
    if !e.dirty || (!flush && e.saved_timer > 0.) { return; }
    e.saved_timer = 1.;
    let result = if flush {
        write(&t.map, 0)
    } else {
        let path = file(0);
        let snapshot = t.map.clone();
        std::thread::Builder::new().name("hearth-save".into())
            .spawn(move || write_snapshot(snapshot, path))
            .map(|job| *SAVING.lock().unwrap() = Some(job))
    };
    // Changes made while this snapshot is being written set dirty again.
    e.dirty = result.is_err();
    if e.dirty { t.notice = "Autosave failed".into(); }
}
fn scene(
    t: Res<Town>,
    mut state: Local<(bool, Vec<(Entity, Visibility)>)>,
    mut roots: Query<
        (Entity, &mut Visibility, Has<TownRoot>, Has<TownUi>),
        (
            Without<ChildOf>,
            Without<Camera>,
            Without<menu::Screen>,
            Without<crate::town_icons::Studio>,
            Without<DirectionalLight>,
        ),
    >,
    mut lights: Query<
        (
            &mut DirectionalLight,
            &mut Transform,
            &mut bevy::pbr::CascadeShadowConfig,
        ),
        With<SkyLight>,
    >,
    mut ambient: ResMut<AmbientLight>,
) {
    let sky = if t.active {
        crate::town_light::sky(t.map.colony.minutes)
    } else {
        crate::town_light::sky(720.)
    };
    for (mut light, mut pose, mut cascade) in &mut lights {
        // The town camera sits 180 metres from its orthographic focus.
        let (near, far) = if t.active { (144., 216.) } else { (0.1, 35.) };
        if cascade.minimum_distance != near {
            cascade.minimum_distance = near;
            cascade.bounds = vec![far];
        }
        let sky_pos = if t.active {
            sky.direction
        } else {
            vec3(-4., 8., 4.)
        };
        if pose.translation != sky_pos {
            *pose = Transform::from_translation(sky_pos).looking_at(Vec3::ZERO, Vec3::Y);
        }
        if light.color != sky.color {
            light.color = sky.color;
        }
        if light.illuminance != sky.lux {
            light.illuminance = sky.lux;
        }
    }
    if ambient.color != sky.fill {
        ambient.color = sky.fill;
    }
    if ambient.brightness != sky.brightness {
        ambient.brightness = sky.brightness;
    }
    if state.0 == t.active {
        return;
    }
    state.0 = t.active;
    if t.active {
        state.1.clear();
        for (id, mut vis, world, ui) in &mut roots {
            if world || ui {
                *vis = Visibility::Inherited;
            } else {
                state.1.push((id, *vis));
                *vis = Visibility::Hidden;
            }
        }
    } else {
        for (_, mut vis, world, ui) in &mut roots {
            if world || ui {
                *vis = Visibility::Hidden;
            }
        }
        for (id, v) in state.1.drain(..) {
            if let Ok((_, mut vis, _, _)) = roots.get_mut(id) {
                *vis = v;
            }
        }
    }
}
fn changed(t: &mut Town, e: &mut Edit) {
    t.revision += 1;
    e.dirty = true;
}
fn checkpoint(e: &mut Edit, old: Map) {
    if e.history.len() >= 48 {
        e.history.remove(0);
    }
    e.history.push(old);
    e.redo.clear();
}
struct BuildingClick {
    cursor: Vec2,
    group: u64,
    at: f32,
    whole: bool,
}

// A fixture, furnishing, corner or floor can all be the same building hit.
// Resolve before the corner and roof handlers claim the press.
fn building_press(
    t: &Town,
    e: &mut Edit,
    hit: Option<usize>,
    at: f32,
    plain: bool,
    cursor: Vec2,
) -> Option<usize> {
    let previous = e.building_click.take();
    let support = e.support.take();
    let group = t.map.objects[hit?].group;
    if !plain || group == 0 {
        return None;
    }
    let whole = previous.is_some_and(|last| {
        last.group == group
            && (last.whole || (at - last.at < 0.34 && last.cursor.distance_squared(cursor) <= 49.))
            && t.selected.or_else(|| support.map(|s| s.0))
                .and_then(|i| t.map.objects.get(i))
                .is_some_and(|o| o.group == group)
    });
    e.building_click = Some(BuildingClick {
        group,
        at,
        whole,
        cursor,
    });
    if !whole {
        return None;
    }
    let base = t
        .map
        .objects
        .iter()
        .position(|o| home(o) && o.group == group && o.level == 0)?;
    e.multi.clear();
    Some(base)
}

fn objs(t: &Town, e: &Edit) -> Vec<usize> {
    let Some(i) = t.selected else {
        return vec![];
    };
    let mut ids = if e.multi.contains(&i) {
        e.multi.clone()
    } else {
        vec![i]
    };
    ids.retain(|&i| i < t.map.objects.len());
    for j in ids.clone() {
        let b = &t.map.objects[j];
        if home(b) {
            for (k, v) in t.map.objects.iter().enumerate() {
                if b.group != 0 && v.group == b.group && !ids.contains(&k) {
                    ids.push(k);
                }
            }
        }
    }
    ids
}
fn highest(t: &Town) -> i32 {
    t.map.objects.iter().map(|o| o.level).max().unwrap_or(0)
}
// Orthographic viewport height in tiles. Give every upper storey a zoom band.
fn cut_for_zoom(zoom: f32, top: i32) -> i32 {
    if zoom > 19. {
        return 99;
    }
    if zoom < 13.5 || top == 0 {
        return 0;
    }
    let band = (5.5 / top as f32).min(2.75);
    (1 + ((zoom - 13.5) / band).floor() as i32).min(top)
}
fn auto_cut(t: &mut Town, e: &Edit) {
    t.cut = cut_for_zoom(e.zoom, highest(t));
}
#[test]
fn roof_opens_before_closeup() {
    assert_eq!(
        [21., 18., 15., 13.].map(|z| cut_for_zoom(z, 2)),
        [99, 2, 1, 0]
    );
    for top in 0..=10 {
        assert_eq!(cut_for_zoom(18.99, top), top);
        assert_eq!(cut_for_zoom(13., top), 0);
    }
}
fn valid(m: &Map, ids: &[usize]) -> bool {
    ids.iter().all(|&i| {
        let o = &m.objects[i];
        m.inside(o.pos())
            && m.inside(o.last_cell())
            && (o.kind != "Outhouse" || o.group == 0 && o.level == 0 && o.elevation == 0.)
            && (!home(o)
                || !m
                    .objects
                    .iter()
                    .enumerate()
                    .any(|(j, b)| j != i && home(b) && o.level == b.level && m.intersects(o, b)))
    })
}
fn paste(m: &mut Map, items: &[Object], offset: IVec2) -> Vec<usize> {
    let mut groups = HashMap::new();
    let mut next = m.next_id();
    let start = m.objects.len();
    for mut o in items.iter().cloned() {
        // Copies retain the acceptance policy, never the contents.
        if let Some(bin) = &mut o.bin {
            bin.empty();
        }
        crate::town_colony::beds::clear_copy(&mut o);
        if crate::town_fauna::creature_kind(&o.kind) {
            o.flight = None;
            o.hop = None;
            o.animal_order = None;
        }
        o.x += offset.x;
        o.z += offset.y;
        if o.group > 0 && items.iter().any(|v| home(v) && v.group == o.group) {
            o.group = *groups.entry(o.group).or_insert_with(|| {
                let id = next;
                next += 1;
                id
            });
        }
        m.objects.push(o);
    }
    (start..m.objects.len()).collect()
}
fn texture(o: &mut Object, cmd: &str) {
    let mut parts = cmd.split_ascii_whitespace().skip(1);
    if let (Some(layer), Some(Ok(k))) = (parts.next(), parts.next().map(str::parse::<usize>)) {
        match layer {
            "wall" if k < 12 => o.finish = k,
            "roof" if k < 9 => o.roof_finish = Some(k),
            "floor" if k < 9 => o.floor_finish = Some(k),
            _ => (),
        }
    }
}
fn import_map(
    mut events: EventReader<bevy::window::FileDragAndDrop>,
    mut t: ResMut<Town>,
    mut e: ResMut<Edit>,
) {
    for event in events.read() {
        if t.choosing_map || e.watch || e.player.is_some() || t.items_open {
            continue;
        }
        if let bevy::window::FileDragAndDrop::DroppedFile { path_buf, .. } = event
            && path_buf
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        {
            if let Some(mut m) = read_map(path_buf) {
                crate::town_colony::restore_orders(&mut m);
                m.slot = 0;
                checkpoint(&mut e, t.map.clone());
                t.size = m.size;
                t.map = m;
                t.selected = None;
                e.section = None;
                e.corner = None;
                e.wall = None;
                e.multi.clear();
                e.drag = None;
                e.selection_origin = None;
                t.tool = "Select".into();
                t.notice = "Imported town  /  Ctrl+Z to restore".into();
                changed(&mut t, &mut e);
            } else {
                t.notice = "Choose a native Hearth map (.json)".into();
            }
        }
    }
}
fn export_map(map: &Map, slot: u8) -> std::io::Result<String> {
    use std::io::Write;
    let folder = std::env::var_os("USERPROFILE")
        .map(std::path::PathBuf::from)
        .map(|v| v.join("Downloads"))
        .filter(|p| p.is_dir())
        .unwrap_or_else(stash::folder);
    std::fs::create_dir_all(&folder)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let path = folder.join(format!("Hearth-{slot}-{stamp}.json"));
    let mut f = std::fs::File::create_new(&path)?;
    let mut snapshot = map.clone();
    crate::town_colony::snapshot_orders(&mut snapshot);
    f.write_all(&serde_json::to_vec(&snapshot)?)?;
    Ok(path.display().to_string())
}
fn cover_style(cmd: &str) -> Option<usize> {
    match cmd {
        "Hip" => Some(4),
        "Gable" => Some(5),
        "Flat" => Some(1),
        "Terrace" => Some(2),
        _ => None,
    }
}
pub(crate) fn command(t: &mut Town, e: &mut Edit, cmd: &str) {
    if !crate::templates::flag(cmd, "build_enabled", true) {
        t.notice = format!("{} disabled in Workshop", cmd);
        return;
    }
    if paint::command(t, cmd) {
        return;
    }
    if matches!(cmd, "RemoveFence" | "DeconstructSelected") {
        let Some(i) = t.selected else { return };
        if e.multi.len() > 1 || !e.world_selection.is_empty() || !t.map.objects.get(i)
            .is_some_and(|o| if cmd == "RemoveFence" {
                matches!(o.kind.as_str(), "Fence" | "Fence Gate")
            } else {
                crate::settlement::work::removable_prop(o)
            }) { return; }
        t.notice = match crate::settlement::work::mark_deconstruction(&mut t.map, i) {
            Ok(_) => {
                e.dirty = true;
                e.multi.clear();
                t.selected = None;
                "Marked for deconstruction".into()
            }
            Err(reason) => reason.into(),
        };
        return;
    }
    if cmd == "UpgradeFence" {
        let Some(i) = t.selected else { return };
        let Some(src) = t.map.objects.get(i).filter(|o| o.kind == "Fence") else { return };
        if e.multi.len() > 1 || e.player.is_some() || !crate::vault::visible("Fence Gate")
            || !crate::templates::flag("Fence Gate", "build_enabled", true) { return; }
        let mut gate = src.clone();
        let mask = town_land::palisade::links(&t.map, src);
        // Rails auto-align even if the original stroke was painted with another yaw.
        let axis = [0u8, 2, 1, 3].into_iter()
            .max_by_key(|&i| (mask & (0x11u8 << i)).count_ones());
        if let Some(dir) = axis.filter(|_| mask != 0) {
            gate.diagonal = dir % 2 == 1;
            gate.yaw = match dir { 0 | 3 => 0, _ => 1 };
        }
        let old = t.map.clone();
        gate.w = 1;
        gate.d = 1;
        gate.kind = "Fence Gate".into();
        t.map.objects[i] = gate;
        checkpoint(e, old);
        changed(t, e);
        t.notice = "Upgraded to Fence Gate".into();
        return;
    }
    if cmd == "Delete" {
        e.drag = None;
        e.selection_origin = None;
        e.building_click = None;
    }
    if cmd == "Delete" && let Some((i, lo, hi)) = e.support.take() {
        if let Some(o) = t.map.objects.get(i) {
            let local = (((lo + hi) * 0.5).xz().floor().as_ivec2() - o.pos()).to_array();
            checkpoint(e, t.map.clone());
            t.map.objects[i].removed_posts.push(local);
            t.notice.clear();
            changed(t, e);
        }
        return;
    }
    if cmd == "Posts" {
        if let Some(id) = t.selected
            && let Some(o) = t.map.objects.get(id)
            && home(o)
            && o.level > 0
        {
            let hide = !o.hide_posts;
            checkpoint(e, t.map.clone());
            t.map.objects[id].hide_posts = hide;
            if !hide {
                t.map.objects[id].removed_posts.clear();
            }
            changed(t, e);
        }
        return;
    }
    if matches!(cmd, "Corner" | "Square") {
        if let Some((i, p, k)) = e.corner
            && t.selected == Some(i)
        {
            let old = t.map.clone();
            let style = cycle_corner(&mut t.map.objects[i], p, k, cmd == "Square");
            t.notice = format!(
                "{} corner  /  Y to cycle, X to reset",
                ["Square", "Rounded", "Diagonal"][style]
            );
            if old != t.map {
                checkpoint(e, old);
                changed(t, e);
            }
        }
        return;
    }
    if !matches!(
        cmd,
        "Grid" | "Save" | "Waves" | "Dusk" | "Color" | "Finish" | "Export" | "Zoom+" | "Zoom-"
    ) {
        e.corner = None;
        e.wall = None;
    }
    if matches!(cmd, "Deselect" | "Undo" | "Redo" | "Paste" | "Contents" | "AllWalls" | "Whole" | "Inside")
        || cmd.starts_with("EditFloor ") {
        e.world_selection.clear();
        e.blueprint = None;
    }
    if cmd == "Deselect" {
        e.blueprint = None;
        e.support = None;
        e.multi.clear();
        t.selected = None;
        e.section = None;
        t.tool = "Select".into();
        t.notice.clear();
        return;
    }
    if matches!(
        cmd,
        "Inside" | "Whole" | "AllWalls" | "Contents" | "WindowClosed" | "WindowOpen" | "Curtains"
    ) || cmd.starts_with("EditFloor ")
    {
        let Some(i) = t.selected else { return };
        let src = &t.map.objects[i];
        e.section = None;
        e.multi.clear();
        match cmd {
            "AllWalls" | "Contents" => {
                e.multi = t
                    .map
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(_, o)| {
                        o.level == src.level
                            && o.group == src.group
                            && if cmd == "Contents" {
                                !home(o) && !fixture(&o.kind)
                            } else {
                                o.kind == src.kind
                            }
                    })
                    .map(|(j, _)| j)
                    .collect();
                t.selected = e.multi.first().copied();
            }
            "WindowClosed" | "WindowOpen" | "Curtains" => {
                if matches!(src.kind.as_str(), "Window" | "Casement" | "Curtains") {
                    let kind = match cmd {
                        "WindowClosed" => "Window",
                        "WindowOpen" => "Casement",
                        _ => "Curtains",
                    };
                    let owner = town_buildings::pane_owner(&t.map, src);
                    let state = usize::from(cmd == "WindowOpen");
                    if src.kind != kind
                        || owner
                            .is_some_and(|(id, p, s)| t.map.objects[id].window_state(p, s) != state)
                    {
                        checkpoint(e, t.map.clone());
                        if let Some((id, p, s)) = owner {
                            t.map.objects[id].set_window_state(p, s, state);
                        }
                        t.map.objects[i].kind = kind.into();
                        changed(t, e);
                    }
                }
            }
            _ => {
                let level = match cmd {
                    "Whole" => 0,
                    "Inside" => src.level,
                    _ => cmd[10..].parse().unwrap_or(src.level),
                };
                if let Some(j) = t
                    .map
                    .objects
                    .iter()
                    .position(|o| home(o) && o.group == src.group && o.level == level)
                {
                    t.selected = Some(j);
                    e.auto = false;
                    t.cut = if cmd == "Whole" { 99 } else { level };
                    t.revision += 1;
                }
            }
        }
        return;
    }
    if cmd == "Export" {
        if !e.testing {
            t.notice = match export_map(&t.map, t.slot) {
                Ok(path) => format!("Saved {path}"),
                Err(_) => "Could not export town".into(),
            };
        }
        return;
    }
    if let Some(level) = cmd
        .strip_prefix("Layer ")
        .and_then(|v| v.parse::<i32>().ok())
    {
        e.auto = false;
        t.cut = level;
        t.revision += 1;
        return;
    }
    match cmd {
        "Zoom+" | "Zoom-" | "Zoom100" | "Overview" | "ResetView" => {
            e.anchor = Vec2::ZERO;
            e.target_zoom = match cmd {
                "Zoom+" => e.target_zoom / 1.2,
                "Zoom-" => e.target_zoom * 1.2,
                "Overview" => {
                    e.focus = Vec3::ZERO;
                    t.map.size as f32 * 1.26
                }
                "ResetView" => {
                    e.focus = vec3(-2., 0.6, 2.);
                    t.yaw = 0.56;
                    e.plan = false;
                    e.pitch = 0.77;
                    e.auto = true;
                    21.
                }
                _ => 21.,
            }
            .clamp(2.5, 360.);
            return;
        }
        "Plan" => {
            e.plan = !e.plan;
            e.pitch = if e.plan { FRAC_PI_2 - 0.001 } else { 0.77 };
            return;
        }
        "Smoke" => {
            if let Some(id) = t.selected {
                let original = t.map.clone();
                let o = &t.map.objects[id];
                let stove = if home(o) {
                    town_smoke::stove_for(&t.map, o).unwrap_or(id)
                } else {
                    id
                };
                let mode = (t.map.objects[stove].smoke + 1) % 4;
                t.map.objects[stove].smoke = mode;
                t.map.objects[id].smoke = mode;
                t.notice = format!("Smoke  /  {}", ["Auto", "Light", "Heavy", "Off"][mode]);
                checkpoint(e, original);
                changed(t, e);
            }
            return;
        }
        "Rotate45" if t.tool != "Select" || t.selected.is_none() => {
            if t.diagonal {
                t.rotation = (t.rotation + 1) % 4
            }
            t.diagonal = !t.diagonal;
            return;
        }
        _ => (),
    }
    if cmd.starts_with("Surface ") {
        if let Some(i) = t.selected
            && home(&t.map.objects[i])
        {
            let old = t.map.clone();
            texture(&mut t.map.objects[i], cmd);
            if t.map != old {
                checkpoint(e, old);
                changed(t, e);
            }
        } else {
            e.wall_start = None;
            t.tool = cmd.into();
            t.selected = None;
            e.multi.clear();
        }
        return;
    }
    let selection = t.selected;
    let ids = objs(t, e);
    let mut old = t.map.clone();
    if cmd == "Delete" {
        targets::delete(&mut t.map, &mut e.world_selection);
        if selection.is_none() {
            if t.map != old {
                checkpoint(e, old);
                changed(t, e);
            }
            return;
        }
    }
    let n = selection.unwrap_or(0);
    if let Some((i, a, b)) = e.section
        && selection == Some(i)
        && (matches!(cmd, "Roof" | "Up" | "Down") || cover_style(cmd).is_some())
    {
        // Use the drag path so lowering the entire top section removes the storey.
        let edited = if cmd == "Down" {
            let next = resize_levels(&mut t.map, i, -1, Some((a, b)));
            if t.map != old {
                t.selected = Some(next);
                e.multi.clear();
                if t.cut != 99 {
                    t.cut = t.map.objects[next].level;
                }
                true
            } else {
                false
            }
        } else {
            edit_section(&mut t.map, i, a, b, cmd)
        };
        if edited {
            checkpoint(e, old);
            changed(t, e);
            if matches!(cmd, "Up" | "Down") {
                e.section = None;
            }
        } else {
            t.notice = "No editable tiles in this section".into()
        }
        return;
    }
    if let Some(k) = cover_style(cmd) {
        if selection.is_some() && home(&t.map.objects[n]) {
            t.map.objects[n].roofs.clear();
            t.map.objects[n].roof = k;
            checkpoint(e, old);
            changed(t, e)
        }
        return;
    }
    if !matches!(cmd, "Grid" | "Save" | "Waves" | "Dusk" | "Color" | "Finish") {
        e.section = None;
    }
    match cmd {
        "Undo" | "Redo" => {
            let restore = if cmd == "Undo" {
                e.history.pop()
            } else {
                e.redo.pop()
            };
            if let Some(prev) = restore {
                if cmd == "Undo" {
                    e.redo.push(old);
                } else {
                    e.history.push(old);
                }
                t.size = prev.size;
                t.map = prev;
                t.selected = None;
                e.multi.clear();
                changed(t, e);
            }
            return;
        }
        "Save" => {
            t.notice = save_named(t, e, t.map.name.clone()).unwrap_or_else(|msg| msg);
            return;
        }
        "Grid" => {
            t.grid = !t.grid;
            return;
        }
        "Waves" => {
            let waves = &mut t.map.colony.waves;
            waves.enabled = !waves.enabled;
            t.notice = if waves.enabled { "Zombie waves on  -  22:00 to 06:00" } else { "Zombie waves off" }.into();
            e.dirty = true;
            return;
        }
        "Dusk" => {
            let time = &mut t.map.colony.minutes;
            *time = if (360.0..1320.0).contains(time) {
                1320.
            } else {
                540.
            };
            e.dirty = true;
            return;
        }
        "Floor-" | "Floor+" | "Auto" => {
            e.auto = cmd == "Auto";
            if e.auto {
                auto_cut(t, e);
            } else if cmd == "Floor-" {
                t.cut = if t.cut == 99 {
                    highest(t)
                } else {
                    (t.cut - 1).max(0)
                };
            } else {
                t.cut = if t.cut >= highest(t) { 99 } else { t.cut + 1 };
            }
            t.revision += 1;
            return;
        }
        "Brush+" | "Brush-" => {
            t.brush = (t.brush + if cmd == "Brush+" { 1 } else { -1 }).clamp(1, 12);
            return;
        }
        "Copy" => {
            if !ids.is_empty() {
                e.clipboard = ids.iter().map(|&i| t.map.objects[i].clone()).collect();
                t.notice = "Copied selection".into();
            }
            return;
        }
        "Paste" => {
            for r in 1..=20 {
                for offset in [ivec2(r, 0), ivec2(0, r), ivec2(-r, 0), ivec2(0, -r)] {
                    let tmp = paste(&mut t.map, &e.clipboard, offset);
                    if !tmp.is_empty() && valid(&t.map, &tmp) {
                        t.selected = Some(tmp[0]);
                        e.multi = tmp;
                        checkpoint(e, old);
                        changed(t, e);
                        return;
                    }
                    t.map.objects.truncate(old.objects.len());
                }
            }
            return;
        }
        "Rotate" if t.tool != "Select" || selection.is_none() => {
            t.rotation = (t.rotation + 1) % 4;
            return;
        }
        "Color" if t.tool == "Paint" || selection.is_none() => {
            t.palette = (t.palette + 1) % COLORS.len();
            t.notice = format!("Paint  #{:06X}", COLORS[t.palette]);
            return;
        }
        "Delete" | "Up" | "Down" | "Width+" | "Width-" | "Depth+" | "Depth-" | "Roof"
        | "Finish" | "Color" | "Rotate" | "Rotate45"
            if selection.is_some() =>
        {
            let src = old.objects[n].clone();
            match cmd {
                "Delete" if ids.len() == 1 && fixture(&src.kind) && src.group != 0 => {
                    t.map.objects[n].kind = "Wall".into();
                    t.selected = None;
                    e.multi.clear();
                }
                "Delete" => {
                    let mut ids = ids;
                    ids.sort_unstable();
                    for i in ids.into_iter().rev() {
                        t.map.objects.remove(i);
                    }
                    t.selected = None;
                    e.multi.clear();
                }
                "Up" | "Down" if home(&src) => {
                    let Some(j) = change_floor(&mut t.map, n, cmd) else {
                        t.notice = if cmd == "Up" {
                            "Maximum of 16 floors"
                        } else {
                            "Already at ground level"
                        }
                        .into();
                        return;
                    };
                    t.selected = Some(j);
                    if t.cut != 99 {
                        t.cut = t.map.objects[j].level;
                    }
                    e.multi.clear();
                }
                "Rotate" | "Rotate45" if fixture(&src.kind) && src.group != 0 => {
                    if let Some((id, p, s)) = town_buildings::pane_owner(&t.map, &t.map.objects[n])
                    {
                        let open =
                            t.map.objects[id].window_state(p, s) == 0 && src.kind != "Curtains";
                        t.map.objects[id].set_window_state(p, s, usize::from(open));
                        t.map.objects[n].kind = if open { "Casement" } else { "Window" }.into();
                    } else {
                        t.map.objects[n].kind = match src.kind.as_str() {
                            "Window" => "Casement",
                            "Casement" => "Window",
                            "Opening" => "Door",
                            "Door" => "Opening",
                            _ => "Window",
                        }
                        .into();
                    }
                }
                "Rotate" | "Rotate45" => {
                    let half = cmd == "Rotate45";
                    let turn_full = !half || src.diagonal;
                    for &i in &ids {
                        if half
                            && (home(&t.map.objects[i])
                                || t.map.objects[i].group == 0
                                || !home(&src) && ids.len() == 1)
                        {
                            t.map.objects[i].diagonal = !t.map.objects[i].diagonal;
                        }
                        if !turn_full {
                            continue;
                        }
                        let o = &mut t.map.objects[i];
                        let (x, z) = (o.x - src.x, o.z - src.z);
                        o.x = src.x + z;
                        o.z = src.z + src.w - x - o.w;
                        let turn = |v: [i32; 2]| [v[1], o.w - 1 - v[0]];
                        for v in o.missing.iter_mut().chain(&mut o.removed_posts) {
                            *v = turn(*v);
                        }
                        for v in &mut o.roofs {
                            v.0 = turn(v.0);
                        }
                        for v in &mut o.roof_colors {
                            v.0 = turn(v.0);
                        }
                        for v in o
                            .walls
                            .iter_mut()
                            .chain(&mut o.corners)
                            .chain(&mut o.windows)
                            .chain(&mut o.wall_finishes)
                        {
                            v.0 = turn(v.0);
                            v.1 = (v.1 + 1) % 4;
                        }
                        std::mem::swap(&mut o.w, &mut o.d);
                        o.yaw = (o.yaw + 1) % 4;
                    }
                }
                _ => {
                    let o = &mut t.map.objects[n];
                    let min = if home(o) { 2 } else { 1 };
                    match cmd {
                        "Width+" => o.w += 1,
                        "Width-" => o.w = (o.w - 1).max(min),
                        "Depth+" => o.d += 1,
                        "Depth-" => o.d = (o.d - 1).max(min),
                        "Roof" => {
                            o.roofs.clear();
                            o.roof = (o.roof + 1) % 4
                        }
                        "Finish" => o.finish = (o.finish + 1) % 12,
                        "Color" => o.color = (o.color + 1) % COLORS.len(),
                        _ => (),
                    }
                    let (w, d) = (o.w, o.d);
                    o.corners.retain(|&([x, z], _, _)| x < w && z < d);
                    o.removed_posts.retain(|&[x, z]| x < w && z < d);
                    o.windows.retain(|&([x, z], _, _)| x < w && z < d);
                    fit(&mut t.map, n);
                }
            }
            if !valid(&t.map, &(0..t.map.objects.len()).collect::<Vec<_>>()) {
                t.map = old;
                t.selected = selection;
                t.notice = "Blocked by another building or map edge".into();
                return;
            }
        }
        "Delete" | "Finish" | "Roof" | "Up" | "Down" => return,
        _ => {
            e.wall_start = None;
            if crate::construction::tool(cmd) {
                e.auto = false;
                if t.cut == 99 {
                    t.cut = t.selected.map_or(0, |i| t.map.objects[i].level);
                    t.revision += 1;
                }
            }
            t.tool = cmd.into();
            t.selected = None;
            e.multi.clear();
            t.notice.clear();
            return;
        }
    }
    if t.map != old {
        checkpoint(e, std::mem::take(&mut old));
        changed(t, e);
    }
}
fn fit(m: &mut Map, i: usize) {
    let b = m.objects[i].clone();
    if !home(&b) {
        return;
    }
    for o in &mut m.objects {
        if o.group != b.group || home(o) || o.kind == "Floor" || o.level != b.level {
            continue;
        }
        // Fitted connectors may extend outside the room to reach the yard.
        if o.access_top.is_some() { continue; }
        if o.kind == "Stairs" && (o.w > b.w || o.d > b.d) {
            o.kind = "Ladder".into();
            o.w = 1;
            o.d = 1;
        }
        o.x = o.x.clamp(b.x, (b.x + b.w - o.w).max(b.x));
        o.z = o.z.clamp(b.z, (b.z + b.d - o.d).max(b.z));
        if !b.missing.is_empty() {
            let best = cells(&b)
                .into_iter()
                .filter(|p| {
                    if fixture(&o.kind) && b.contains(*p + DIRS[o.yaw as usize]) {
                        return false;
                    }
                    (0..o.w).all(|x| (0..o.d).all(|z| b.contains(*p + ivec2(x, z))))
                })
                .min_by_key(|p| ((*p - o.pos()).length_squared(), p.y, p.x));
            if let Some(p) = best {
                o.x = p.x;
                o.z = p.y;
                continue;
            }
        }
        if fixture(&o.kind) {
            match o.yaw {
                0 => o.z = b.z + b.d - 1,
                1 => o.x = b.x + b.w - 1,
                2 => o.z = b.z,
                _ => o.x = b.x,
            }
        }
    }
    m.refresh_decor(&b);
}

fn plane(r: Ray3d, y: f32) -> Vec3 {
    r.get_point(((y - r.origin.y) / r.direction.y).max(0.))
}
#[test]
fn mining_scroll_extends_the_picked_face_without_shifting_it() {
    let mut t=Town {map:Map::blank(16),..default()};
    let at=ivec2(2,1);
    t.map.cell(at).height=8;
    let face=Ray3d::new(vec3(2.5,1.3,3.5),Dir3::new(vec3(0.,-0.25,-1.)).unwrap());
    assert_eq!(aim_mine(&mut t,face),Some(at));
    assert_eq!(t.map.mine_band(),Some((3,4)));
    t.zone_drag=Some(at.to_array());
    resize_mine(&mut t.map,2);
    let lower=Ray3d::new(vec3(2.5,1.05,3.5),face.direction);
    assert_eq!(aim_mine(&mut t,lower),Some(at));
    assert_eq!(t.map.mine_band(),Some((1,4)));
    assert_eq!(t.zone_drag,Some(at.to_array()));
    assert_eq!(t.map.view_floor,None);
    assert_eq!(crate::settlement::paint(&mut t.map,crate::settlement::Tool::Mine,None,at.to_array(),at.to_array()).1,"Mine  ·  1 marked");
    assert_eq!(t.map.plan.orders[0].kind,crate::settlement::Kind::Slice(1,4));
    assert!(t.map.plan.orders[0].visible(&t.map,None));
    resize_mine(&mut t.map,-12);
    assert_eq!(t.map.mine_band(),Some((3,4)));
    t.zone_drag=None;
    aim_mine(&mut t,lower);
    assert_eq!(t.map.mine_band(),Some((2,3)));
    let cap=Ray3d::new(vec3(2.5,20.,1.5),Dir3::NEG_Y);
    assert_eq!(aim_mine(&mut t,cap),Some(at));
    assert_eq!(t.map.mine_band(),None);
    resize_mine(&mut t.map,1);
    assert_eq!(t.map.cut_steps,2);
}

fn resize_mine(map: &mut Map, ticks: i32) {
    map.cut_steps = (i32::from(map.cut_steps.max(1)) + ticks).clamp(1, 12) as u8;
}

fn aim_mine(t: &mut Town, ray: Ray3d) -> Option<IVec2> {
    let (cell, hit) = ground_hit(&t.map, ray);
    if !t.map.inside(cell) {
        return None;
    }
    if t.map.view_floor.is_none() && t.zone_drag.is_none() {
        let surface = t.map.tile(cell.x, cell.y).height;
        let top = (hit.y * 4.).ceil() as i32;
        t.map.mine_top = (top < surface).then_some(top.max(-119));
    }
    Some(cell)
}

pub(crate) fn ground(m: &Map, r: Ray3d) -> IVec2 {
    ground_hit(m, r).0
}

fn ground_hit(m: &Map, r: Ray3d) -> (IVec2, Vec3) {
    if let Some(h) = m.view_floor {
        let hit = plane(r, h as f32 * 0.25);
        return (hit.xz().floor().as_ivec2(), hit);
    }
    // Walk columns front to back. Projecting onto sea level first skips
    // raised tops and can alternate between a cliff and the tile behind it.
    let origin = r.origin.xz();
    let dir = r.direction.xz();
    let half = (m.size / 2) as f32;
    let miss = || {
        let hit = plane(r, 0.);
        (hit.xz().floor().as_ivec2(), hit)
    };
    if r.direction.y >= 0. {
        return (origin.floor().as_ivec2(), r.origin);
    }
    let mut enter = 0_f32;
    let mut exit = f32::INFINITY;
    let relative = origin - m.world_center.as_vec2();
    for (o, d) in [(relative.x, dir.x), (relative.y, dir.y)] {
        if d == 0. {
            if !(-half..half).contains(&o) {
                return miss();
            }
            continue;
        }
        let a = (-half - o) / d;
        let b = (half - o) / d;
        enter = enter.max(a.min(b));
        exit = exit.min(a.max(b));
    }
    if enter >= exit {
        return miss();
    }
    let limit = IVec2::splat(m.size / 2);
    let mut cell = (origin + dir * enter).floor().as_ivec2().clamp(m.world_center-limit, m.world_center+limit - IVec2::ONE);
    let boundary = |i: i32, o: f32, d: f32| {
        if d == 0. {
            f32::INFINITY
        } else {
            ((i + i32::from(d > 0.)) as f32 - o) / d
        }
    };
    while m.inside(cell) {
        let tx = boundary(cell.x, origin.x, dir.x);
        let tz = boundary(cell.y, origin.y, dir.y);
        let next = tx.min(tz);
        let tile = m.tile(cell.x, cell.y);
        let top = tile.height as f32 * 0.25 - if tile.kind == "Water" { 0.1 } else { 0. };
        // A top hit before the exit or a side hit on entry belongs to this column.
        let crossing = (top - r.origin.y) / r.direction.y;
        if next > enter && crossing < next {
            let mut hit = r.get_point(enter.max(crossing));
            hit.y = hit.y.min(top);
            if let Some([floor, _]) = tile.cavity((hit.y * 4. - 0.0001).floor() as i32) {
                let floor = floor as f32 * 0.25;
                let floor_crossing = (floor - r.origin.y) / r.direction.y;
                if floor_crossing < next {
                    hit = r.get_point(floor_crossing).with_y(floor);
                    return (cell, hit);
                }
            } else {
                return (cell, hit);
            }
        }
        if next >= exit {
            break;
        }
        // Cross both axes at a corner, skipping zero-width neighbours.
        if tx <= tz {
            cell.x += dir.x.signum() as i32;
        }
        if tz <= tx {
            cell.y += dir.y.signum() as i32;
        }
        enter = next;
    }
    miss()
}

fn held_sculpt_cell(last: Option<Ray3d>, stroke: Option<IVec2>, ray: Ray3d, hit: IVec2) -> IVec2 {
    if last.is_some_and(|r| r.origin == ray.origin && r.direction == ray.direction) {
        stroke.unwrap_or(hit)
    } else {
        hit
    }
}

#[test]
fn held_dig_does_not_chase_exposed_tiles() {
    let mut map = Map::blank(16);
    let ray = Ray3d::new(vec3(0.5, 6., 4.5), Dir3::new(vec3(0., -1., -1.)).unwrap());
    map.cell(IVec2::ZERO).height = 8;
    let first = ground(&map, ray);
    assert_eq!(first, IVec2::ZERO);
    map.cell(first).height -= 4;
    let exposed = ground(&map, ray);
    assert_ne!(first, exposed);
    let held = |r| held_sculpt_cell(Some(ray), Some(first), r, ground(&map, r));
    assert_eq!(held(ray), first);
    let moved = Ray3d::new(ray.origin + Vec3::X, ray.direction);
    assert_eq!(held(moved), ground(&map, moved));
}

#[test]
fn ground_picks_visible_tops_cliffs_and_pits() {
    let mut map = Map::blank(16);
    let ray = |eye, target| Ray3d::new(eye, Dir3::new(target - eye).unwrap());
    let top = vec3(0.5, 2., 0.5);
    map.cell(IVec2::ZERO).height = 8;
    for offset in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z, Vec3::ONE, Vec3::ZERO] {
        assert_eq!(ground(&map, ray(top + (offset + Vec3::Y) * 100., top)), IVec2::ZERO);
    }
    // The visible side belongs to the high cell, not the low one behind it.
    assert_eq!(ground(&map, ray(vec3(0.5, 5., 5.), vec3(0.5, 1., 1.))), IVec2::ZERO);
    map.cell(IVec2::ZERO).height = -8;
    assert_eq!(ground(&map, ray(vec3(0.5, 8., 0.5), Vec3::new(0.5, -2., 0.5))), IVec2::ZERO);
    assert_eq!(ground(&map, ray(vec3(0.5, 5., 5.5), vec3(0.5, 0., 0.5))), ivec2(0, -1));
    assert_eq!(ground(&map, Ray3d::new(vec3(-1., 5., -1.), Dir3::NEG_Y)), ivec2(-1, -1));
    assert!(!map.inside(ground(&map, Ray3d::new(vec3(8., 5., 0.), Dir3::NEG_Y))));
}

pub(crate) fn bounds(m: &Map, o: &Object, cut: i32) -> (Vec3, Vec3) {
    let mut min = vec3(o.x as f32, m.base(o) + o.elevation, o.z as f32) + o.offset();
    let h =
        match o.kind.as_str() {
            "Table"=>0.80,
            "Floor" => 0.12,
            "Fir" | "Pine" | "Maple" | "Tree" => 3.,
            "Ladder" | "Stairs" => {
                min.y = town_land::placement_y(m, o);
                crate::construction::access(m, o).map_or(LEVEL, |a| a.head.y - a.foot.y)
            }
            "Door" | "Window" | "Casement" | "Curtains" | "Opening"
            | "Wall" => 2.35,
            "Villager" => 1.79,
            "Outhouse" | "Cabinet" | "Closet" | "Lamp" | "Shelf" | "Stakes" | "Palisade"
            | "Gate" => 1.9,
            "Rug" | "Lily" | "Bridge" | "Flowers" => 0.2,
            "Mug" | "Bowl" | "Grain" => 0.42,
            _ if home(o) => {
                if o.level == cut || (o.double_height && cut==o.level+1) {
                    0.15
                } else {
                    o.ceiling_height()
                }
            }
            _ => 1.,
        };
    let mut max = min + vec3(o.w as f32, h, o.d as f32);
    if let Some((tile, size)) = crate::construction::terrain_stair_footprint(o) {
        let end = tile + size;
        min.x = tile.x as f32;
        min.z = tile.y as f32;
        max.x = end.x as f32;
        max.z = end.y as f32;
    }
    if matches!(o.kind.as_str(), "Window" | "Casement" | "Curtains") {
        min.y += 0.78;
        max.y -= 0.08;
    }

    if fixture(&o.kind) {
        if o.group == 0 && o.kind != "Wall" {
            if o.yaw % 2 == 0 {
                min.z += 0.36;
                max.z -= 0.36;
            } else {
                min.x += 0.36;
                max.x -= 0.36;
            }
        } else {
            match o.yaw {
                0 => min.z += 0.8,
                1 => min.x += 0.8,
                2 => max.z -= 0.8,
                _ => max.x -= 0.8,
            }
        }
    }
    (min, max)
}
fn visual_frame(t: &Town, o: &Object) -> Transform {
    let mut frame = t.map.frame(o);
    if let Some(h) = &o.hop {
        frame.translation += h.position - o.center().with_y(t.map.base(o));
    }
    if o.kind == "Villager" {
        frame.translation += t
            .stroll
            .get(&(o.x, o.z, o.level))
            .copied()
            .unwrap_or_default();
    }
    frame
}
fn local_ray(r: Ray3d, f: Transform) -> Ray3d {
    let q = f.rotation.inverse();
    Ray3d::new(q * (r.origin - f.translation), q * r.direction)
}
fn visit_objects(t: &Town, homes_only: bool, mut emit: impl FnMut(usize, Transform, Vec3, Vec3)) {
    for (i, o) in t.map.objects.iter().enumerate() {
        if o.kind == crate::town_fauna::BIRD { continue; }
        if o.person.is_none() && !crate::construction::terrain_access_visible(&t.map, o) {
            if let Some(peel) = t.terrain_peel {
                if !peel.shows_object(&t.map, o) { continue; }
            } else if o.mine_floor != t.map.view_floor {
                continue;
            }
        }
        if t.map.view_floor.is_some_and(|h| o.person.as_ref().is_some_and(|p|(p.position.y-h as f32*0.25).abs()>1.5)) {continue;}
        if homes_only && !home(o)
            || t.map.live_level(o) > t.cut
            || matches!(o.kind.as_str(), "Wall" | "Gap") && o.group != 0
        {
            continue;
        }
        let frame = visual_frame(t, o);
        let eye = frame.rotation.inverse() * vec3(t.yaw.sin(), 0., t.yaw.cos());
        if fixture(&o.kind)
            && o.group != 0
            && o.level == t.cut
            && DIRS[o.yaw as usize].as_vec2().dot(eye.xz()) > 0.
        {
            continue;
        }
        if o.dead() && let Some(person) = &o.person {
            // Fallen villagers extend along the ground away from the feet.
            let body = Transform::from_translation(person.position)
                .with_rotation(Quat::from_rotation_y(person.heading));
            let lo = vec3(-0.45, -0.05, -1.85);
            let hi = vec3(0.45, 0.6, 0.18);
            let inverse = frame.rotation.inverse();
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = Vec3::splat(f32::NEG_INFINITY);
            for x in [lo.x, hi.x] {
                for z in [lo.z, hi.z] {
                    let v = inverse * (body.transform_point(vec3(x, 0., z)) - frame.translation);
                    min = min.min(v + Vec3::Y * lo.y);
                    max = max.max(v + Vec3::Y * hi.y);
                }
            }
            emit(i, frame, min, max);
            continue;
        }
        let (min, max) = bounds(&t.map, o, t.cut);
        if o.animal_life.is_some() {
            let size = crate::town_fauna::creatures::scale(o);
            let pivot = o.center().with_y(t.map.base(o));
            emit(i, frame, pivot + (min-pivot)*size, pivot + (max-pivot)*size);
            continue;
        }
        let mut boxes = vec![(min, max)];
        if home(o) && !o.missing.is_empty() {
            boxes.clear();
            for p in cells(o) {
                let low = vec3(p.x as f32, min.y, p.y as f32);
                let high = low + vec3(1., max.y - min.y, 1.);
                boxes.push((low, high));
                if o.level == t.cut {
                    for (k, dir) in DIRS.iter().enumerate() {
                        if o.contains(p + *dir) {
                            continue;
                        }
                        let mut l = low;
                        let mut h = high;
                        let axis = if k % 2 == 0 { 2 } else { 0 };
                        if k < 2 {
                            l[axis] = h[axis] - 0.12
                        } else {
                            h[axis] = l[axis] + 0.12
                        }
                        let facing = eye.xz().dot(dir.as_vec2());
                        h.y = min.y + if facing > 0. { 0.48 } else { LEVEL };
                        boxes.push((l, h));
                    }
                }
            }
        } else if home(o) && o.level == t.cut {
            for axis in [0, 2] {
                for end in [true, false] {
                    let mut a = min;
                    let mut b = max;
                    b.y = min.y + LEVEL;
                    let side = if end { 1. } else { -1. };
                    let facing = if axis == 0 { eye.x } else { eye.z };
                    if side * facing > 0. {
                        b.y = min.y + 0.48;
                    }
                    if end {
                        a[axis] = b[axis] - 0.1;
                    } else {
                        b[axis] = a[axis] + 0.1;
                    }
                    boxes.push((a, b));
                }
            }
        }
        if home(o) && o.level < t.cut {
            for (origin, size, (style, _)) in town_buildings::roof_sections(&t.map, o) {
                let lo = vec3(origin.x as f32, max.y, origin.y as f32);
                let hi = lo + vec3(size.x as f32, 0.12, size.y as f32);
                boxes.push((lo, hi));
                if !matches!(style, 0 | 4 | 5) {
                    continue;
                }
                let whole = size == ivec2(o.w, o.d);
                let tower = o.hip(origin);
                let depth = size.min_element() as f32 + if whole { 0.52 } else { 0. };
                let rise =
                    (depth * if tower { 0.62 } else { 0.4 }).min(if whole { 4.6 } else { 1.5 });
                for step in 0..12 {
                    let f = step as f32 / 12.;
                    let inset = size.min_element() as f32 * f * 0.5;
                    let end = if tower {
                        inset.min(size.max_element() as f32 * 0.24)
                    } else {
                        0.
                    };
                    let shrink = if size.x >= size.y {
                        vec3(end, 0., inset)
                    } else {
                        vec3(inset, 0., end)
                    };
                    boxes.push((lo + shrink, hi - shrink + Vec3::Y * rise * (f + 1. / 12.)));
                }
            }
        }
        for (a, b) in boxes {
            emit(i, frame, a, b);
        }
    }
}

pub(crate) fn pick(t: &Town, r: Ray3d, homes_only: bool) -> Option<(usize, Vec3)> {
    let mut best = f32::MAX;
    let mut hit = None;
    visit_objects(t, homes_only, |i, frame, a, b| {
        let o = &t.map.objects[i];
        let r = local_ray(r, frame);
        let ray = RayCast3d::new(r.origin, r.direction, 4096.);
        if let Some(d) = ray.aabb_intersection_at(&Aabb3d {
            min: a.into(),
            max: b.into(),
        }) {
            if home(o)
                && !o.missing.is_empty()
                && !o.contains((r.get_point(d + 0.001)).xz().floor().as_ivec2())
            {
                return;
            }
            let score = d - if fixture(&o.kind) { 0.21 } else { 0. };
            if score < best {
                best = score;
                hit = Some((i, r.get_point(d)));
            }
        }
    });
    hit
}
fn side(o: &Object, at: Vec3) -> usize {
    let d = [
        (o.z as f32 + o.d as f32 - at.z).abs(),
        (o.x as f32 + o.w as f32 - at.x).abs(),
        (at.z - o.z as f32).abs(),
        (at.x - o.x as f32).abs(),
    ];
    (0..4).min_by(|&a, &b| d[a].total_cmp(&d[b])).unwrap()
}
fn set_half_position(o: &mut Object, units: IVec2) {
    o.x = units.x.div_euclid(2);
    o.z = units.y.div_euclid(2);
    o.half = [units.x % 2 != 0, units.y % 2 != 0];
}

fn snap(o: &mut Object, b: &Object, point: Vec3, fine: bool) {
    o.half = [false; 2];
    snap_cell(o, b, point);
    if !fine || o.kind == "Wall" {
        return;
    }
    let along = if o.yaw % 2 == 0 { IVec2::X } else { IVec2::Y };
    let distance = (point.xz() - o.center().xz()).dot(along.as_vec2());
    if distance.abs() < 0.25 {
        return;
    }
    let next = o.pos() + along * distance.signum() as i32;
    if b.contains(next) && !b.contains(next + DIRS[o.yaw as usize]) {
        set_half_position(o, o.pos() + next);
    }
}

fn snap_cell(o: &mut Object, b: &Object, point: Vec3) {
    o.group = b.group;
    o.level = b.level;
    o.x = (point.x.floor() as i32).clamp(b.x, b.x + b.w - 1);
    o.z = (point.z.floor() as i32).clamp(b.z, b.z + b.d - 1);
    let p = tile_at(b, point);
    o.yaw = wall_side(b, p, point) as i32;
    if !b.missing.is_empty() && b.contains(p) && !b.contains(p + DIRS[o.yaw as usize]) {
        o.x = p.x;
        o.z = p.y;
        return;
    }
    match o.yaw {
        0 => o.z = b.z + b.d - 1,
        1 => o.x = b.x + b.w - 1,
        2 => o.z = b.z,
        _ => o.x = b.x,
    }
}
fn wall_row(start: Vec2, end: Vec2, rotation: i32) -> Vec<Object> {
    let delta = (end - start).abs();
    let click = delta.max_element() < 0.08;
    let vertical = if click || delta.x == delta.y {
        rotation % 2 == 1
    } else {
        delta.y > delta.x
    };
    let (a, b, fixed) = if vertical {
        (start.y, end.y, start.x)
    } else {
        (start.x, end.x, start.y)
    };
    let b = if click { a } else { b };
    let line = fixed.floor() as i32;
    let side = i32::from(vertical) + if fixed - fixed.floor() < 0.5 { 2 } else { 0 };
    let low = a.min(b).floor() as i32;
    let high = (a.max(b).ceil() as i32).max(low + 1);
    (low..high)
        .take(256)
        .map(|n| {
            let (x, z) = if vertical { (line, n) } else { (n, line) };
            Object::at("Wall", x, z, side)
        })
        .collect()
}
fn proposal(
    fine: bool,
    t: &Town,
    r: Ray3d,
    p: IVec2,
    hit: Option<(usize, Vec3)>,
) -> Option<Object> {
    let mut o = Object::at(&t.tool, p.x, p.y, t.rotation);
    if crate::construction::access_piece(&o) {
        if let Some(h) = t.map.view_floor {
            return crate::construction::fit_terrain_access(&t.map, &mut o, p, h).then_some(o);
        }
        let floor = hit.filter(|(i, _)| {
            let b = &t.map.objects[*i];
            home(b) || b.kind == "Floor"
        });
        let (at, level) = floor.map_or((p, 0), |(i, point)| {
            let b = &t.map.objects[i];
            o.group = b.group;
            (tile_at(b, point), b.level)
        });
        if crate::construction::fit_access(&t.map, &mut o, at, level) {
            return Some(o);
        }
        o.group = 0;
        let height = t.map.tile(p.x, p.y).height;
        return crate::construction::fit_terrain_access(&t.map, &mut o, p, height).then_some(o);
    }
    if let Some(h) = t.map.view_floor {
        o.mine_floor = Some(h);
        return Some(o);
    }
    o.diagonal = t.diagonal;
    if home(&o) {
        let here = plane(r, t.map.tile(p.x, p.y).height as f32 * 0.25);
        o.x = (here.x - o.w as f32 * 0.5).round() as i32;
        o.z = (here.z - o.d as f32 * 0.5).round() as i32;
        return Some(o);
    }
    if fixture(&o.kind) {
        if let Some((i, at)) = pick(t, r, true) {
            snap(&mut o, &t.map.objects[i], at, fine);
        } else if o.kind == "Wall" && !o.diagonal {
            let point = plane(r, t.map.tile(p.x, p.y).height as f32 * 0.25).xz();
            return wall_row(point, point, t.rotation).pop();
        } else if o.kind != "Wall" {
            return None;
        }
    } else if let Some((i, at)) = hit {
        let b = &t.map.objects[i];
        if b.kind == "Floor" {
            o.group = b.group;
            o.level = b.level;
            o.x = b.x;
            o.z = b.z;
        } else if home(b) {
            o.group = b.group;
            o.level = b.level;
            let cover = b.roof_at(tile_at(b, at));
            if b.level < t.cut && (cover == 2 || cover == 1) {
                o.level += 1;
            } else if b.level != t.cut && cover != 3 {
                return None;
            }
            let point = plane(
                local_ray(r, t.map.frame(b)),
                t.map.base(b) + 0.12 + LEVEL * (o.level - b.level) as f32,
            );
            o.x = (point.x.floor() as i32).clamp(b.x, b.x + (b.w - o.w).max(0));
            o.z = (point.z.floor() as i32).clamp(b.z, b.z + (b.d - o.d).max(0));
        } else if crate::items::pickup(&o.kind).is_some() || o.kind.starts_with("Workshop/") || matches!(
            o.kind.as_str(),
            "Mug" | "Bowl" | "Vase" | "Lantern" | "Plant" | "Grain"
        ) {
            let height = match b.kind.as_str() {
                "Table" | "Desk" | "Crate" => 0.8,
                "Counter" => 0.97,
                "Shelf" => 1.86,
                "Stove" => 1.08,
                _ => 0.,
            };
            if height > 0. {
                o.x = (at.x.floor() as i32).clamp(b.x, b.x + b.w - 1);
                o.z = (at.z.floor() as i32).clamp(b.z, b.z + b.d - 1);
                o.group = b.group;
                o.level = b.level;
                o.elevation = height;
            }
        } else if b.group > 0 {
            let point = plane(local_ray(r, t.map.frame(b)), t.map.base(b) + 0.12);
            o.x = point.x.floor() as i32;
            o.z = point.z.floor() as i32;
            o.group = b.group;
            o.level = b.level;
        }
    }
    if fine && !fixture(&o.kind) {
        let point = plane(
            local_ray(r, t.map.frame(&o)),
            town_land::placement_y(&t.map, &o),
        );
        let mut units = ((point.xz() - Vec2::splat(0.5)) * 2.).round().as_ivec2();
        if let Some((i, _)) = hit
            && home(&t.map.objects[i])
        {
            let b = &t.map.objects[i];
            units = units.clamp(
                b.pos() * 2,
                (b.pos() + ivec2((b.w - o.w).max(0), (b.d - o.d).max(0))) * 2,
            );
        }
        set_half_position(&mut o, units);
    }
    Some(o)
}
#[test]
fn cut_stairs_end_at_the_lip_in_every_rotation() {
    for (yaw, axis) in DIRS.into_iter().enumerate() {
        let mut map = Map::blank(24);
        map.cell(axis).height = -7;
        map.cell(axis * 2).height = -12;
        let mut o = Object::at("Stairs", 0, 0, yaw as i32);
        assert!(crate::construction::fit_terrain_access(&map, &mut o, IVec2::ZERO, 0));
        let link = crate::construction::access(&map, &o).unwrap();
        let crest = link.corner().unwrap();
        assert_eq!(crest.y, link.head.y);
        assert!((crest.xz().distance(link.head.xz()) - 0.5).abs() < 0.001);
        let (lo, hi) = bounds(&map, &o, 99);
        assert!(crest.xz().cmpge(lo.xz()).all() && crest.xz().cmple(hi.xz()).all());
        assert!(!link.head.xz().cmpge(lo.xz()).all() || !link.head.xz().cmple(hi.xz()).all());
        assert!(link.treads().all(|at| at.y < link.head.y));
    }
}

#[test]
fn mining_grid_uses_the_cut_floor_and_rock_cap() {
    let mut map = Map::blank(24);
    let floor = map.cell(IVec2::ZERO);
    floor.add_floor(-12);
    assert_eq!(town_land::grid_surface(floor, None, false), 0);
    assert_eq!(town_land::grid_surface(floor, Some(-12), false), -3000);
    assert_eq!(town_land::grid_surface(map.tile(1, 0), Some(-12), false), -2185);
}

#[test]
fn fitted_access_preview_uses_height_and_rotation_after_reload() {
    let mut t = Town { map: Map::blank(24), tool: "Stairs".into(), cut: 2, ..default() };
    let mut deck = Object::at("Floor", 0, 0, 0);
    deck.level = 2;
    t.map.objects.push(deck);
    let ray = Ray3d::new(vec3(0.5, 9., 0.5), Dir3::NEG_Y);
    let hit = pick(&t, ray, false);
    let long = proposal(false, &t, ray, IVec2::ZERO, hit).unwrap();
    assert_eq!((long.w, long.d, long.access_top), (1, 5, Some(2)));

    t.rotation = 1;
    for x in 1..=5 { t.map.cell(ivec2(x, 0)).height = 10; }
    let short = proposal(false, &t, ray, IVec2::ZERO, hit).unwrap();
    assert_eq!((short.w, short.d, short.access_top), (3, 1, Some(2)));
    assert_eq!(bounds(&t.map, &short, 99).0.y, 2.5);
    t.map.objects.push(short);
    let saved: Map = serde_json::from_str(&serde_json::to_string(&t.map).unwrap()).unwrap();
    let link = crate::construction::access(&saved, &saved.objects[1]).unwrap();
    assert_eq!(link.foot, vec3(2.5, 2.5, 0.5));
    assert_eq!(link.head, vec3(0.5, 2. * LEVEL + 0.12, 0.5));
}

fn brush_cells(map: &Map, p: IVec2, size: i32) -> Vec<IVec2> {
    let mut cells = Vec::new();
    for z in 0..size {
        for x in 0..size {
            let q = p + ivec2(x, z) - IVec2::splat(size / 2);
            if map.inside(q) {
                cells.push(q);
            }
        }
    }
    cells
}

// Preview and commit use the same pre-stroke heights. Dig shaves the
// highest layer first without deepening low spots in a mixed brush.
fn terrain_targets(map: &Map, cells: &[IVec2], step: i32) -> Vec<Option<i32>> {
    let levels: Vec<_> = cells
        .iter()
        .map(|&q| {
            let blocked = map.objects.iter().any(|o| {
                o.group == 0
                    && !home(o)
                    && !matches!(o.kind.as_str(), "Bridge" | "Lily")
                    && o.contains(q)
            });
            (!blocked && map.tile(q.x,q.y).underground.is_empty() && map.tile(q.x,q.y).hollows.is_empty()).then(|| map.tile(q.x, q.y).bed())
        })
        .collect();
    let low = levels.iter().flatten().copied().min().unwrap_or(0);
    let high = levels.iter().flatten().copied().max().unwrap_or(0);
    levels
        .into_iter()
        .map(|level| {
            level.map(|n| match step {
                0 => 0,
                d if d < 0 && high > low => n.min((high + d).max(low)),
                d if d > 0 => (n + d).min(12).max(n),
                d => (n + d).max(-12),
            })
        })
        .collect()
}

#[test]
fn sculpt_targets_respect_cut_plane_steps_and_occupied_tiles() {
    let mut map = Map::blank(16);
    let cells = [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::ONE];
    for (&p, h) in cells.iter().zip([-2, 1, 3, 12]) {
        map.cell(p).height = h;
    }
    map.objects.push(Object::at("Chair", 1, 1, 0));
    assert_eq!(
        terrain_targets(&map, &cells, -4),
        [Some(-2), Some(-1), Some(-1), None]
    );
    assert_eq!(
        terrain_targets(&map, &cells, 4),
        [Some(2), Some(5), Some(7), None]
    );
    assert_eq!(
        terrain_targets(&map, &cells, 0),
        [Some(0), Some(0), Some(0), None]
    );
    assert_eq!(terrain_targets(&map, &cells[..1], -4), [Some(-6)]);
}

fn sculpt_step(t: &Town, shift: bool) -> Option<i32> {
    let amount = t.step.clamp(1, 4) * if shift { -1 } else { 1 };
    match t.tool.as_str() {
        "Raise" => Some(amount),
        "Dig" => Some(-amount),
        "Flatten" => Some(0),
        _ => None,
    }
}

fn stroke(t: &mut Town, e: &mut Edit, p: IVec2, hit: Option<(usize, Vec3)>, shift: bool) {
    if !t.map.inside(p) {
        return;
    }
    if t.tool == "Erase"
        && let Some((i, _)) = hit
    {
        t.selected = Some(i);
        e.multi.clear();
        command(t, e, "Delete");
        return;
    }
    let cells = brush_cells(&t.map, p, t.brush);
    if t.tool == "Grow" {
        let count = crate::town_colony::sow_zone(&mut t.map, &cells);
        if count > 0 {
            changed(t, e);
        }
        t.notice =
            format!("{count} grain plots added. Drag over open soil. Alt + wheel sizes the brush.");
        return;
    }
    if let Some(step) = sculpt_step(t, shift) {
        let targets = terrain_targets(&t.map, &cells, step);
        let mut modified = Vec::new();
        for (&q, target) in cells.iter().zip(targets) {
            let Some(next) = target else { continue };
            if !e.sculpted.insert(q) {
                continue;
            }
            let tile = t.map.cell(q);
            if tile.bed() == next {
                continue;
            }
            if tile.kind == "Water" && next <= tile.height {
                tile.depth = tile.height - next;
            } else {
                if tile.kind == "Water" {
                    tile.dry();
                }
                tile.roof_top = None;
                tile.height = next;
            }
            modified.push(q);
        }
        if !modified.is_empty() {
            t.map.flood(&modified);
            changed(t, e);
        }
        return;
    }
    for &q in &cells {
        let tile = t.map.cell(q);
        match t.tool.as_str() {
            "Grass" | "Erase" => tile.dry(),
            "Water" => tile.kind = "Water".into(),
            _ => {
                tile.dry();
                tile.kind = t.tool.clone();
            }
        }
    }
    if t.tool == "Water" {
        t.map.flood(&cells);
    }
    changed(t, e);
}
const DIRS: [IVec2; 4] = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X];
type Cells = std::collections::HashSet<IVec2>;
fn cells(o: &Object) -> Cells {
    (o.x..o.x + o.w)
        .flat_map(|x| (o.z..o.z + o.d).map(move |z| ivec2(x, z)))
        .filter(|&p| o.contains(p))
        .collect()
}
fn connected_core(pts: &Cells) -> bool {
    let Some(&start) = pts.iter().find(|&&p| {
        [IVec2::X, IVec2::Y, IVec2::ONE]
            .iter()
            .all(|&d| pts.contains(&(p + d)))
    }) else {
        return false;
    };
    let mut todo = vec![start];
    let mut seen = Cells::from([start]);
    while let Some(p) = todo.pop() {
        for d in DIRS {
            let q = p + d;
            if pts.contains(&q) && seen.insert(q) {
                todo.push(q);
            }
        }
    }
    seen.len() == pts.len()
}
fn shape(o: &mut Object, pts: &Cells) -> bool {
    if pts.is_empty() {
        return false;
    }
    let low = pts.iter().copied().reduce(IVec2::min).unwrap();
    let high = pts.iter().copied().reduce(IVec2::max).unwrap();
    if (high - low).max_element() >= 128 {
        return false;
    }
    let origin = o.pos();
    let offset = origin - low;
    o.removed_posts.retain_mut(|v| {
        let p = origin + IVec2::from_array(*v);
        *v = (p - low).to_array();
        pts.contains(&p)
    });
    for v in &mut o.roofs {
        v.0 = (IVec2::from_array(v.0) + offset).to_array();
    }
    for v in &mut o.roof_colors {
        v.0 = (IVec2::from_array(v.0) + offset).to_array();
    }
    for v in o
        .walls
        .iter_mut()
        .chain(&mut o.corners)
        .chain(&mut o.windows)
        .chain(&mut o.wall_finishes)
    {
        v.0 = (IVec2::from_array(v.0) + offset).to_array();
    }
    o.x = low.x;
    o.z = low.y;
    o.w = high.x - low.x + 1;
    o.d = high.y - low.y + 1;
    o.missing.clear();
    o.corners.retain(|&(q, k, _)| {
        let p = low + IVec2::from_array(q);
        pts.contains(&p) && !pts.contains(&(p + DIRS[k])) && !pts.contains(&(p + DIRS[(k + 1) % 4]))
    });
    for z in low.y..=high.y {
        for x in low.x..=high.x {
            let p = ivec2(x, z);
            if !pts.contains(&p) {
                o.missing.push((p - low).to_array());
            }
        }
    }
    true
}
fn tile_at(o: &Object, point: Vec3) -> IVec2 {
    let p = point
        .xz()
        .floor()
        .as_ivec2()
        .clamp(o.pos(), o.pos() + ivec2(o.w - 1, o.d - 1));
    if o.contains(p) {
        return p;
    }
    DIRS.iter()
        .map(|d| p + *d)
        .find(|q| o.contains(*q))
        .unwrap_or(p)
}
fn corner_vertex(p: IVec2, k: usize) -> Vec2 {
    p.as_vec2() + (IVec2::ONE + DIRS[k] + DIRS[(k + 1) % 4]).as_vec2() * 0.5
}
fn corner_hit(o: &Object, at: Vec3) -> Option<(IVec2, usize)> {
    if !home(o) {
        return None;
    }
    let p = tile_at(o, at);
    (0..4)
        .filter(|&k| o.exposed_corner(p, k))
        .filter(|&k| {
            corner_vertex(p, k).distance(at.xz()) < if o.corner_at(p, k) > 0 { 0.85 } else { 0.42 }
        })
        .min_by(|&a, &b| {
            corner_vertex(p, a)
                .distance_squared(at.xz())
                .total_cmp(&corner_vertex(p, b).distance_squared(at.xz()))
        })
        .map(|k| (p, k))
}
fn pick_corner(m: &Map, i: usize, at: Vec3) -> Option<(usize, IVec2, usize)> {
    let o = &m.objects[i];
    if o.kind == "Wall" && o.group == 0 && !o.diagonal {
        let p = tile_at(o, at);
        let k = town_buildings::junction(m, o, p)?;
        let owner = m.objects.iter().position(|v| {
            v.group == 0
                && v.kind == "Wall"
                && !v.diagonal
                && v.level == o.level
                && v.yaw == k as i32
                && v.contains(p)
        })?;
        if at.xz().distance(corner_vertex(p, k))
            >= if m.objects[owner].corner_at(p, k) > 0 {
                0.85
            } else {
                0.42
            }
        {
            return None;
        }
        return Some((owner, p, k));
    }
    corner_hit(o, at).map(|(p, k)| (i, p, k))
}
fn highlight_corner(
    lines: &mut Gizmos<SelectionLines>,
    t: &Town,
    (i, p, k): (usize, IVec2, usize),
    color: Color,
) {
    let o = &t.map.objects[i];
    let frame = visual_frame(t, o);
    let eye = (frame.rotation.inverse() * vec3(t.yaw.sin(), 0., t.yaw.cos())).xz();
    let a = DIRS[k].as_vec2();
    let b = DIRS[(k + 1) % 4].as_vec2();
    let pivot = corner_vertex(p, k) - a - b;
    let height = if home(o) && t.cut == o.level && (eye.dot(a) > 0. || eye.dot(b) > 0.) {
        0.43
    } else {
        LEVEL
    };
    let style = o.corner_at(p, k);
    let segments = match style {
        1 => 12,
        2 => 1,
        _ => 2,
    };
    let point = |i: usize, y: f32| {
        let frac = i as f32 / segments as f32;
        let angle = frac * std::f32::consts::FRAC_PI_2;
        let offset = match style {
            1 => a * angle.cos() + b * angle.sin(),
            2 => a.lerp(b, frac),
            _ if i == 1 => a + b,
            _ => a.lerp(b, frac),
        };
        let q = pivot + offset;
        frame.transform_point(vec3(q.x, t.map.base(o) + y, q.y))
    };
    for y in [0.04, height] {
        lines.linestrip((0..=segments).map(|i| point(i, y)), color);
    }
    for i in [0, segments] {
        lines.line(point(i, 0.04), point(i, height), color);
    }
}
fn cycle_corner(o: &mut Object, p: IVec2, k: usize, reset: bool) -> usize {
    let q = (p - o.pos()).to_array();
    let next = if reset {
        0
    } else {
        (o.corner_at(p, k) + 1) % 3
    };
    o.corners.retain(|v| v.0 != q || v.1 != k);
    if next != 0 {
        o.corners.push((q, k, next));
    }
    next
}
fn wall_side(o: &Object, p: IVec2, at: Vec3) -> usize {
    let d = at.xz() - p.as_vec2() - Vec2::splat(0.5);
    (0..4)
        .filter(|&k| !o.contains(p + DIRS[k]))
        .max_by(|&a, &b| {
            d.dot(DIRS[a].as_vec2())
                .total_cmp(&d.dot(DIRS[b].as_vec2()))
        })
        .unwrap_or_else(|| side(o, at))
}
fn run(o: &Object, p: IVec2, k: usize, span: i32) -> Vec<IVec2> {
    let along = DIRS[(k + 1) % 4];
    let open = |v| o.contains(v) && !o.contains(v + DIRS[k]);
    let mut a = 0;
    let mut b = 0;
    while open(p + along * (a - 1)) {
        a -= 1
    }
    while open(p + along * (b + 1)) {
        b += 1
    }
    let count = span.min(b - a + 1);
    let start = (-(count - 1) / 2).clamp(a, b - count + 1);
    (start..start + count).map(|j| p + along * j).collect()
}
fn wall_bounds(m: &Map, o: &Object, tile: IVec2, k: usize, span: i32) -> (Vec3, Vec3) {
    let tiles = run(o, tile, k, span);
    let a = tiles[0].min(*tiles.last().unwrap());
    let b = tiles[0].max(*tiles.last().unwrap());
    let y = m.base(o) + o.elevation;
    let mut lo = vec3(a.x as f32, y, a.y as f32);
    let mut hi = vec3(b.x as f32 + 1., y + LEVEL, b.y as f32 + 1.);
    match k {
        0 => lo.z = hi.z - 0.05,
        1 => lo.x = hi.x - 0.05,
        2 => hi.z = lo.z + 0.05,
        _ => hi.x = lo.x + 0.05,
    }
    (lo, hi)
}
fn change_floor(map: &mut Map, i: usize, cmd: &str) -> Option<usize> {
    let src = map.objects[i].clone();
    let selected;
    match cmd {
        "Up" if home(&src) && src.level < 15 && !src.double_height => {
            if map.objects.iter().any(|o|home(o) && o.group!=src.group && o.level==src.level+1 && map.intersects(&src,o)){return None;}
            let top = map
                .objects
                .iter()
                .filter(|o| o.group == src.group)
                .map(|o| o.level)
                .max()
                .unwrap_or(0);
            if top >= 15 {
                return None;
            }
            let new_access = if map.objects.iter().any(|o| o.group == src.group
                && o.level == src.level && crate::construction::access_piece(o)) {
                None
            } else {
                Some(map.free_connector(&src)?)
            };
            for o in &mut map.objects {
                if o.group != src.group { continue; }
                if o.level > src.level { o.level += 1; }
                if let Some(upper) = &mut o.access_top && *upper > src.level {
                    *upper += 1;
                }
            }
            if let Some(item) = new_access { map.objects.push(item); }
            let mut upper = src;
            upper.room_goal = None;
            upper.level += 1;
            selected = Some(map.objects.len());
            map.objects.push(upper.clone());
            if upper.level <= top {
                map.connector(&upper);
            }
        }
        "Down" if home(&src) => {
            let top = map
                .objects
                .iter()
                .filter(|v| v.group == src.group && home(v))
                .map(|v| v.level)
                .max()
                .unwrap_or(0);
            if top == 0 {
                return None;
            }
            let floor = src.level.max(1);
            map.objects.retain(|o| {
                o.group != src.group
                    || o.level != floor && o.access_top != Some(floor)
                        && !(floor == top
                            && o.level == floor - 1
                            && matches!(o.kind.as_str(), "Ladder" | "Stairs"))
            });
            for o in &mut map.objects {
                if o.group != src.group { continue; }
                if o.level > floor { o.level -= 1; }
                if let Some(upper) = &mut o.access_top && *upper > floor {
                    *upper -= 1;
                }
            }
            selected = map
                .objects
                .iter()
                .position(|o| home(o) && o.group == src.group && o.level == floor - 1);
        }

        _ => return None,
    }
    selected
}
fn edit_section(map: &mut Map, i: usize, a: IVec2, b: IVec2, cmd: &str) -> bool {
    let src = map.objects[i].clone();
    let mut selection = cells(&src);
    selection.retain(|p| p.cmpge(a.min(b)).all() && p.cmple(a.max(b)).all());
    if selection.is_empty() {
        return false;
    }
    match cmd {
        "Roof" | "Hip" | "Gable" | "Flat" | "Terrace" => {
            let next = (src.roof_at(*selection.iter().min_by_key(|p| (p.y, p.x)).unwrap()) + 1) % 4;
            let style = cover_style(cmd).unwrap_or(next);
            let o = &mut map.objects[i];
            o.roofs
                .retain(|v| !selection.contains(&(src.pos() + IVec2::from_array(v.0))));
            for p in selection {
                o.roofs.push(((p - src.pos()).to_array(), style));
            }
        }
        "Up" if src.level < 15 && !src.double_height => {
            if map.objects.iter().any(|o| {
                home(o)
                    && o.group != src.group
                    && o.level == src.level + 1
                    && selection.iter().any(|&p| o.contains(p))
            }) {
                return false;
            }
            let ladder_cell = if map.objects.iter().any(|o| o.group == src.group
                && o.level == src.level && crate::construction::access_piece(o)) {
                None
            } else {
                let Some(&cell) = selection.iter().filter(|&&p| src.contains(p)
                    && !map.objects.iter().any(|o| !home(o) && o.person.is_none()
                        && (o.level == src.level || o.level == src.level + 1) && o.contains(p)))
                    .min_by_key(|p| (p.y, p.x)) else { return false; };
                Some(cell)
            };
            if let Some(v) = map
                .objects
                .iter_mut()
                .find(|o| home(o) && o.group == src.group && o.level == src.level + 1)
            {
                selection.extend(cells(v));
                if !shape(v, &selection) {
                    return false;
                }
            } else {
                let mut v = src.clone();
                v.level += 1;
                v.room_goal = None;
                v.roofs.clear();
                v.walls.clear();
                v.windows.clear();
                v.wall_finishes.clear();
                v.roof_colors.clear();
                if !shape(&mut v, &selection) {
                    return false;
                }
                map.objects.push(v);
            }
            if let Some(p) = ladder_cell {
                let mut ladder = Object::at("Ladder", p.x, p.y, 0);
                ladder.group = src.group;
                ladder.level = src.level;
                map.objects.push(ladder);
            }
        }
        "Down" => {
            // Over a gap, extend the storey below without punching through the deck.
            if src.level > 0 {
                let Some(j) = map.objects.iter().position(|o| {
                    home(o) && o.group == src.group && o.level == src.level - 1
                }) else {
                    return false;
                };
                if selection.iter().any(|&p| !map.objects[j].contains(p)) {
                    let mut lower = map.objects[j].clone();
                    selection.extend(cells(&lower));
                    if !shape(&mut lower, &selection) {
                        return false;
                    }
                    let old = std::mem::replace(&mut map.objects[j], lower);
                    if !valid(map, &[j]) {
                        map.objects[j] = old;
                        return false;
                    }
                    return true;
                }
            }
            let mut pts = cells(&src);
            pts.retain(|p| !selection.contains(p));
            if src.level == 0 && !connected_core(&pts) {
                return false;
            }
            if !shape(&mut map.objects[i], &pts) {
                return false;
            }
            fit(map, i);
        }
        _ => return false,
    }
    true
}
fn reshape(o: &mut Object, p: IVec2, k: usize, span: i32, n: i32) -> bool {
    if n.abs() > 128 {
        return false;
    }
    let mut pts = cells(o);
    for v in run(o, p, k, span) {
        if n > 0 {
            for j in 1..=n {
                pts.insert(v + DIRS[k] * j);
            }
        } else {
            for j in 0..-n {
                if !pts.remove(&(v - DIRS[k] * j)) {
                    break;
                }
            }
        }
    }
    (n >= 0 || o.level > 0 || connected_core(&pts)) && shape(o, &pts)
}
fn horizontal_hit(m: &Map, o: &Object, cut: i32, y: f32) -> bool {
    let top = bounds(m, o, cut).1.y;
    home(o) && y >= top - 0.005 && (cut != o.level || y <= top + 0.005)
}
fn side_anchor(o: &Object, k: usize) -> IVec2 {
    let dir = DIRS[k];
    let mid = o.pos() + ivec2((o.w - 1) / 2, (o.d - 1) / 2);
    cells(o)
        .into_iter()
        .max_by_key(|p| (p.dot(dir), -(*p - mid).length_squared(), p.y, p.x))
        .unwrap_or(mid)
}
pub(crate) fn side_handle(m: &Map, o: &Object, k: usize) -> Vec3 {
    let v = side_anchor(o, k).as_vec2() + Vec2::splat(0.5) + DIRS[k].as_vec2() * 0.5;
    m.frame(o).transform_point(vec3(
        v.x,
        m.base(o) + o.elevation + if home(o) { 1.3 } else { 0.4 },
        v.y,
    ))
}
fn exposed_strip(map: &Map, o: &Object, p: IVec2) -> Option<(IVec2, IVec2)> {
    town_buildings::roof_sections(map, o)
        .into_iter()
        .find_map(|(a, size, _)| {
            let b = a + size - IVec2::ONE;
            (p.cmpge(a).all() && p.cmple(b).all()).then_some((a, b))
        })
}
fn top_floor(map: &Map, o: &Object) -> bool {
    !map.objects
        .iter()
        .any(|b| home(b) && b.group == o.group && b.level > o.level)
}
fn resize_levels(map: &mut Map, mut i: usize, steps: i32, area: Option<(IVec2, IVec2)>) -> usize {
    let cmd = if steps > 0 { "Up" } else { "Down" };
    let start = i;
    for _ in 0..steps.abs().min(15) {
        let src = &map.objects[i];
        let group = src.group;
        let level = src.level;
        if let Some((a, b)) = area {
            if steps < 0 && level == 0 && i != start {
                break;
            }
            let full = steps < 0
                && level > 0
                && top_floor(map, src)
                && map.objects.iter().any(|o| {
                    home(o) && o.group == group && o.level == level - 1
                        && cells(src).iter().all(|&p| o.contains(p))
                })
                && cells(src)
                    .iter()
                    .all(|p| p.cmpge(a.min(b)).all() && p.cmple(a.max(b)).all());
            if !full {
                if !edit_section(map, i, a, b, cmd) {
                    break;
                }
                let Some(next) = map
                    .objects
                    .iter()
                    .position(|o| home(o) && o.group == group && o.level == level + steps.signum())
                else {
                    break;
                };
                if steps < 0
                    && !cells(&map.objects[next])
                        .iter()
                        .any(|p| p.cmpge(a.min(b)).all() && p.cmple(a.max(b)).all())
                {
                    break;
                }
                i = next;
                continue;
            }
        }
        let Some(next) = change_floor(map, i, cmd) else {
            break;
        };
        i = next;
    }
    i
}
fn roof_area(e: &Edit, i: usize, p: IVec2, map: &Map, whole: bool) -> (usize, IVec2, IVec2) {
    let o = &map.objects[i];
    if whole && top_floor(map, o) {
        return (i, o.pos(), o.pos() + ivec2(o.w - 1, o.d - 1));
    }
    let strip = exposed_strip(map, o, p);
    if whole {
        let (a, b) = strip.unwrap_or((p, p));
        return (i, a, b);
    }
    if let Some((j, a, b)) = e.section
        && j == i
        && p.cmpge(a.min(b)).all()
        && p.cmple(a.max(b)).all()
    {
        return (i, a, b);
    }
    let (lo, hi) = strip.unwrap_or((p, p));
    let axis = if hi.x - lo.x >= hi.y - lo.y {
        IVec2::X
    } else {
        IVec2::Y
    };
    let len = (e.span - 1).min((hi - lo).dot(axis));
    let a = (p - axis * (len / 2)).clamp(lo, hi - axis * len);
    (i, a, a + axis * len)
}
impl Drag {
    fn moving_buildings(&self) -> bool {
        self.edge.is_none() && self.indices.iter().any(|&i| home(&self.before.objects[i]))
    }

    fn local_ray(&self, ray: Ray3d) -> Ray3d {
        if let Some(&i) = self.indices.first()
            && (self.edge.is_some() || !home(&self.before.objects[i]))
        {
            local_ray(ray, self.before.frame(&self.before.objects[i]))
        } else {
            ray
        }
    }

    fn building_destination(&self, ray: Ray3d) -> Option<(Map, Vec<usize>, bool)> {
        let destination = plane(self.local_ray(ray), self.height).xz().floor().as_ivec2();
        let movement = destination - self.start;
        if movement == IVec2::ZERO {
            return None;
        }
        let mut map = self.before.clone();
        let ids = if self.copy {
            let originals: Vec<_> = self.indices.iter().map(|&i| map.objects[i].clone()).collect();
            paste(&mut map, &originals, IVec2::ZERO)
        } else {
            self.indices.clone()
        };
        for &i in &ids {
            map.objects[i].x += movement.x;
            map.objects[i].z += movement.y;
        }
        let allowed = valid(&map, &ids);
        Some((map, ids, allowed))
    }
}

fn drag(t: &mut Town, e: &mut Edit, d: &Drag, r: Ray3d, alt: bool) {
    if d.moving_buildings() {
        if let Some((map, ids, allowed)) = d.building_destination(r) {
            if allowed {
                t.size = map.size;
                t.map = map;
                t.selected = ids.first().copied();
                e.multi = ids;
                changed(t, e);
            } else {
                t.notice = "That space is occupied or outside the map".into();
            }
        }
        return;
    }
    let space = d.local_ray(r);
    let p = plane(space, d.height).xz().floor().as_ivec2();
    let delta = p - d.start;
    let mut m = d.before.clone();
    let mut ids = d.indices.clone();
    let fine = alt
        && ids.iter().all(|&i| {
            let o = &m.objects[i];
            !home(o) && o.kind != "Wall"
        });
    let villager = ids.len() == 1 && m.objects[ids[0]].kind == "Villager";
    let movement = if fine {
        ((plane(space, d.height).xz() - d.grab) * 2.)
            .round()
            .as_ivec2()
    } else if villager {
        // A click can straddle a grid line. Require real travel before relocating a walker.
        (plane(space, d.height).xz() - d.grab).round().as_ivec2() * 2
    } else {
        delta * 2
    };
    if villager && movement == IVec2::ZERO && d.edge.is_none()
        && t.map.objects.get(ids[0]).is_some_and(|o| {
            let before = &d.before.objects[ids[0]];
            o.pos() == before.pos() && o.half == before.half && o.level == before.level
        })
    {
        return;
    }
    if let Some(edge) = d.edge {
        let i = ids[0];
        let o = &mut m.objects[i];
        if edge == 4 {
            e.section = Some((i, d.anchor, d.anchor + delta));
            return;
        }
        if home(o) {
            if !reshape(o, d.anchor, edge, d.span, delta.dot(DIRS[edge])) {
                return;
            }
        } else {
            let min = 1;
            match edge {
                0 => o.d = (o.d + delta.y).max(min),
                1 => o.w = (o.w + delta.x).max(min),
                2 => {
                    let dy = delta.y.min(o.d - min);
                    o.z += dy;
                    o.d -= dy;
                }
                _ => {
                    let dx = delta.x.min(o.w - min);
                    o.x += dx;
                    o.w -= dx;
                }
            }
        }
        fit(&mut m, i);
    } else if d.copy && movement != IVec2::ZERO {
        let items: Vec<_> = ids.iter().map(|&i| m.objects[i].clone()).collect();
        ids = paste(&mut m, &items, IVec2::ZERO);
        for &i in &ids {
            let o = &mut m.objects[i];
            let units = o.pos() * 2 + (o.offset().xz() * 2.).as_ivec2() + movement;
            set_half_position(o, units);
        }
    } else if ids.len() == 1 && fixture(&m.objects[ids[0]].kind) && m.objects[ids[0]].group != 0 {
        if let Some((i, at)) = pick(t, r, true) {
            let old = m.objects[ids[0]].clone();
            if old.group != t.map.objects[i].group {
                return;
            }
            let mut moved = old.clone();
            // Selecting an offset fixture should never recenter it on mouse-up.
            if plane(space, d.height).xz().distance_squared(d.grab) > 0.0001 {
                snap(&mut moved, &t.map.objects[i], at, fine);
            }
            if old.pos() == moved.pos() && old.yaw == moved.yaw && old.level == moved.level {
                m.objects[ids[0]] = moved;
            } else {
                let mut wall = old;
                wall.half = [false; 2];
                wall.kind = "Wall".into();
                let other = m.objects.iter().position(|v| {
                    fixture(&v.kind)
                        && v.level == moved.level
                        && v.group == moved.group
                        && v.pos() == moved.pos()
                        && v.yaw == moved.yaw
                });
                m.objects[ids[0]] = moved;
                if let Some(j) = other {
                    m.objects[j] = wall
                } else {
                    m.objects.push(wall)
                }
            }
        }
    } else {
        for &i in &ids {
            let o = &mut m.objects[i];
            let units = o.pos() * 2 + (o.offset().xz() * 2.).as_ivec2() + movement;
            set_half_position(o, units);
        }
        if ids.len() == 1 && !home(&m.objects[ids[0]]) {
            let i = ids[0];
            if movement != IVec2::ZERO {
                m.objects[i].decor = false;
            }
            let pos = m.objects[i].pos();
            let level = m.objects[i].level;
            let b = m
                .objects
                .iter()
                .find(|b| home(b) && b.level == level && b.contains(pos))
                .map(|o| o.group);
            m.objects[i].group = b.unwrap_or(0);
            if b.is_none() {
                m.objects[i].level = 0;
            }
        }
    }
    if m != t.map && valid(&m, &ids) {
        if let Some(k @ 0..=3) = d.edge
            && home(&m.objects[ids[0]])
        {
            let normal = DIRS[k];
            let anchor = d.anchor + normal * delta.dot(normal);
            e.wall = Some((ids[0], anchor, k, d.span));
        }
        t.size = m.size;
        t.map = m;
        t.selected = Some(ids[0]);
        e.multi = ids;
        changed(t, e);
    }
}

fn villager_marker(t: &Town, o: &Object) -> Option<Vec3> {
    let person = o.person.as_ref()?;
    if o.dead() || t.map.live_level(o) > t.cut {
        return None;
    }
    if let Some(bed) = person.sleeping_bed().and_then(|i| t.map.objects.get(i))
        && bed.kind == "Bed"
    {
        return Some(t.map.frame(bed).transform_point(
            bed.center() + Vec3::Y * (town_land::placement_y(&t.map, bed) + 1.15),
        ));
    }
    Some(person.position + Vec3::Y * 1.84)
}

fn selection_ring(o: &Object, lo: Vec3, hi: Vec3) -> Option<(Vec3, f32)> {
    if home(o) || fixture(&o.kind) || matches!(o.kind.as_str(), "Floor" | "Railing" | "HalfWall") {
        return None;
    }
    let center = (lo + hi) * 0.5;
    let radius = (hi - lo).xz().max_element() * 0.5;
    Some((vec3(center.x, lo.y + 0.025, center.z), radius))
}

fn building_base(map: &Map, index: usize) -> usize {
    let object = &map.objects[index];
    if object.group == 0 || object.level == 0 || !home(object) {
        return index;
    }
    map.objects.iter().position(|o| home(o) && o.group == object.group && o.level == 0)
        .unwrap_or(index)
}

fn selection_outlines(map: &Map, indices: Vec<usize>) -> Vec<usize> {
    let buildings: std::collections::HashSet<_> = indices.iter()
        .map(|&i| &map.objects[i])
        .filter(|o| home(o) && o.group != 0)
        .map(|o| o.group)
        .collect();
    let mut outlines = Vec::new();
    for i in indices {
        let o = &map.objects[i];
        let index = if home(o) {
            building_base(map, i)
        } else if buildings.contains(&o.group) {
            continue;
        } else {
            i
        };
        if !outlines.contains(&index) {
            outlines.push(index);
        }
    }
    outlines
}

fn footprint_edges(o: &Object) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
    let sides = [
        (IVec2::Y, Vec2::Y, Vec2::ONE),
        (IVec2::X, Vec2::X, Vec2::ONE),
        (IVec2::NEG_Y, Vec2::ZERO, Vec2::X),
        (IVec2::NEG_X, Vec2::ZERO, Vec2::Y),
    ];
    cells(o).into_iter().flat_map(move |p| {
        sides.into_iter().filter_map(move |(neighbor, from, to)| {
            (!o.contains(p + neighbor)).then_some((p.as_vec2() + from, p.as_vec2() + to))
        })
    })
}

fn highlight_footprint(lines: &mut Gizmos<SelectionLines>, map: &Map, o: &Object, color: Color) {
    let frame = map.frame(o);
    let y = map.base(o) + o.elevation + 0.035;
    let offset = o.offset();
    for (from, to) in footprint_edges(o) {
        let point = |p: Vec2| frame.transform_point(vec3(p.x, y, p.y) + offset);
        lines.line(point(from), point(to), color);
    }
}

fn highlight_object(
    lines: &mut Gizmos<SelectionLines>,
    t: &Town,
    o: &Object,
    lo: Vec3,
    hi: Vec3,
    color: Color,
) {
    let frame = visual_frame(t, o);
    if let Some((center, radius)) = selection_ring(o, lo, hi) {
        let horizontal = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        lines.circle(
            Isometry3d::new(frame.transform_point(center), horizontal),
            radius,
            color,
        );
    } else {
        framed(lines, frame, lo, hi, color);
    }
}

fn framed(
    lines: &mut Gizmos<SelectionLines>,
    frame: Transform,
    min: Vec3,
    max: Vec3,
    color: Color,
) {
    lines.cuboid(
        frame.mul_transform(Transform::from_translation((min + max) * 0.5).with_scale(max - min)),
        color,
    );
}
fn support_hit(t: &Town, e: &Edit, ray: Ray3d, mut limit: f32) -> Option<(usize, Vec3, Vec3)> {
    let mut nearest = None;
    for &(i, lo, hi) in &e.supports {
        let o = &t.map.objects[i];
        if o.level > t.cut_at(i) {
            continue;
        }
        let r = local_ray(ray, t.map.frame(o));
        if let Some(d) = RayCast3d::new(r.origin, r.direction, 4096.)
            .aabb_intersection_at(&Aabb3d { min: lo.into(), max: hi.into() })
            && d < limit
        {
            limit = d;
            nearest = Some((i, lo, hi));
        }
    }
    nearest
}

fn select_support(t: &mut Town, e: &mut Edit, support: (usize, Vec3, Vec3)) {
    // Generated supports have no independent map object. Never target their owner for edits.
    t.selected = None;
    e.multi.clear();
    e.corner = None;
    e.wall = None;
    e.section = None;
    e.world_selection.clear();
    e.blueprint = None;
    e.support = Some(support);
    t.notice = "Automatic support column".into();
}

fn auto_hit(t: &Town, e: &Edit, ray: Ray3d, hit: Option<(usize, Vec3)>) -> Option<(Object, Vec3)> {
    let limit = hit.map_or(f32::MAX, |(i, v)| {
        ray.origin
            .distance(t.map.frame(&t.map.objects[i]).transform_point(v))
            + 0.22
    });
    let mut best = limit;
    let mut found = None;
    for f in &e.fixtures {
        if f.level > t.cut {
            continue;
        }
        let frame = t.map.frame(f);
        let r = local_ray(ray, frame);
        if f.level == t.cut && DIRS[f.yaw as usize].as_vec2().dot(r.direction.xz()) < 0. {
            continue;
        }
        let (mut a, mut b) = bounds(&t.map, f, t.cut);
        let ax = if f.yaw % 2 == 0 { 2 } else { 0 };
        a[ax] -= 0.12;
        b[ax] += 0.12;
        if let Some(d) =
            RayCast3d::new(r.origin, r.direction, 4096.).aabb_intersection_at(&Aabb3d {
                min: a.into(),
                max: b.into(),
            })
            && d < best
        {
            best = d;
            found = Some((f.clone(), r.get_point(d)));
        }
    }
    found
}
fn outline(lines: &mut Gizmos<SelectionLines>, min: Vec3, max: Vec3, color: Color) {
    lines.cuboid(
        Transform::from_translation((min + max) * 0.5).with_scale(max - min),
        color,
    );
}

#[derive(Component)]
struct Ghost;
fn show_ghost(
    mut c: Commands,
    t: Res<Town>,
    e: Res<Edit>,
    wood: Res<crate::town_harvest::Models>,
    loot: Res<crate::art::LootKit>,
    mut prev: Local<Option<(String, i32, bool, i32, i32, u32, bool, bool, u8, bool)>>,
    mut plans: Local<BlueprintGhosts>,
    mut roots: Query<(Entity, &mut Transform), With<Ghost>>,
    mut kit: ResMut<town_buildings::HouseKit>,
    mut land: ResMut<town_land::Landscape>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut finishes: ResMut<Assets<town_buildings::Finish>>,
) {
    let sites = &t.map.plan.blueprints;
    let view = (t.revision, t.cut, t.map.view_floor);
    if plans.view != Some(view) || plans.sites != *sites {
        plans.view = Some(view);
        plans.sites.clone_from(sites);
        let mut old = std::mem::take(&mut plans.roots);
        for o in sites {
            if o.level > t.cut || o.mine_floor != t.map.view_floor { continue; }
            let links = town_land::palisade::preview_links(&t.map, o);
            let rise = crate::construction::access(&t.map, o)
                .map_or(LEVEL, |a| a.head.y - a.foot.y);
            let transform = ghost_transform(&t, o);
            let key = BlueprintKey::from(o);
            let stage = o.build_step.unwrap_or(0).min(3) as usize;
            if let Some((previous, mask, height, id)) = old.remove(&key) {
                if previous == *o && mask == links && height == rise && c.get_entity(id).is_ok() {
                    c.entity(id).insert(transform);
                    plans.roots.insert(key, (previous, mask, height, id));
                    continue;
                }
                c.entity(id).try_despawn();
            }
            if let Some(root) = ghost_model(&mut c, &wood, &loot, &mut kit, &mut land,
                &mut mats, &mut finishes, o, rise, links, transform) {
                let tint = plans.tints[stage].get_or_insert_with(|| mats.add(StandardMaterial {
                    base_color: Color::srgba(0.34, 0.86, 0.96, 0.42 + stage as f32 * 0.1),
                    emissive: LinearRgba::rgb(0.08, 0.32, 0.39),
                    alpha_mode: AlphaMode::Blend,
                    perceptual_roughness: 1.,
                    ..default()
                })).clone();
                tint_ghost(&mut c, root, tint, Some(key.clone()));
                plans.roots.insert(key, (o.clone(), links, rise, root));
            }
        }
        for (_, _, _, id) in old.into_values() {
            c.entity(id).try_despawn();
        }
    }
    let Some((o, ok)) = &e.ghost else {
        if prev.take().is_some() {
            for (id, _) in &roots {
                c.entity(id).despawn();
            }
        }
        return;
    };
    let rise = crate::construction::access(&t.map, o)
        .map_or(LEVEL, |a| a.head.y - a.foot.y);
    let links = town_land::palisade::links(&t.map, o);
    let key = (o.kind.clone(), o.yaw, *ok, o.w, o.d, rise.to_bits(), o.access_top.is_some(), o.mine_floor.is_some(), links, o.diagonal);
    let transform = ghost_transform(&t, o);
    if prev.as_ref() == Some(&key)
        && let Ok((_, mut tr)) = roots.single_mut()
    {
        *tr = transform;
        return;
    }
    for (id, _) in &roots {
        c.entity(id).despawn();
    }
    *prev = Some(key);
    let Some(root) = ghost_model(&mut c, &wood, &loot, &mut kit, &mut land,
        &mut mats, &mut finishes, o, rise, links, transform) else { return; };
    c.entity(root).insert(Ghost);
    let tint = mats.add(StandardMaterial {
        base_color: if *ok {
            Color::srgba(0.32, 1., 0.75, 0.41)
        } else {
            Color::srgba(1., 0.2, 0.12, 0.37)
        },
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 1.,
        ..default()
    });
    tint_ghost(&mut c, root, tint, None);
}

// A worker can finish another site and shift vector indices between click and X.
#[derive(Component, Clone, PartialEq, Eq, Hash)]
pub(crate) struct BlueprintKey {
    pos: IVec2,
    level: i32,
    mine_floor: Option<i32>,
    yaw: i32,
    half: [bool; 2],
    diagonal: bool,
    kind: String,
}

impl From<&Object> for BlueprintKey {
    fn from(o: &Object) -> Self {
        Self { pos: o.pos(), level: o.level, mine_floor: o.mine_floor, yaw: o.yaw,
            half: o.half, diagonal: o.diagonal, kind: o.kind.clone() }
    }
}

impl BlueprintKey {
    fn index(&self, t: &Town) -> Option<usize> {
        if self.level > t.cut || self.mine_floor != t.map.view_floor { return None; }
        t.map.plan.blueprints.iter().position(|o| self.pos == o.pos() && *self == Self::from(o))
    }
}

#[derive(Default)]
struct BlueprintGhosts {
    view: Option<(u64, i32, Option<i32>)>,
    sites: Vec<Object>,
    roots: HashMap<BlueprintKey, (Object, u8, f32, Entity)>,
    tints: [Option<Handle<StandardMaterial>>; 4],
}

fn ghost_transform(t: &Town, o: &Object) -> Transform {
    let mut pos = vec3(o.x as f32, t.map.base(o) + o.elevation + 0.02, o.z as f32) + o.offset();
    if fixture(&o.kind) && o.group > 0 {
        let dir = DIRS[o.yaw as usize].as_vec2();
        pos += vec3(dir.x, 0., dir.y) * 0.69;
    }
    if !home(o) && !fixture(&o.kind) && !o.build_brush {
        pos += vec3(o.w as f32 * 0.5, 0., o.d as f32 * 0.5);
        pos.y = town_land::placement_y(&t.map, o) + 0.015;
    } else if home(o) {
        pos.y = cells(o)
            .into_iter()
            .map(|p| t.map.tile(p.x, p.y).height)
            .max()
            .unwrap_or(0) as f32
            * 0.25
            + o.level as f32 * LEVEL + 0.015;
    }
    t
        .map
        .frame(o)
        .mul_transform(Transform::from_translation(pos))
}

fn ghost_model(
    c: &mut Commands,
    wood: &crate::town_harvest::Models,
    loot: &crate::art::LootKit,
    kit: &mut town_buildings::HouseKit,
    land: &mut town_land::Landscape,
    mats: &mut Assets<StandardMaterial>,
    finishes: &mut Assets<town_buildings::Finish>,
    o: &Object, rise: f32, links: u8, transform: Transform,
) -> Option<Entity> {
    let root = if home(o) || fixture(&o.kind) || o.build_brush {
        let mut m = Map::blank(24);
        let kind = match o.kind.as_str() {
            "Balcony" => "Floor",
            "Open wall" => "Opening",
            other => other,
        };
        let mut sample = Object::at(kind, 0, 0, o.yaw);
        if o.kind == "Balcony" { sample.rails = 15; }
        if home(o) {
            m.place(sample);
        } else {
            m.objects.push(sample);
        }
        town_icons::house_preview(c, kit, finishes, land, mats, &m)
    } else if let Some(item)=crate::items::pickup(&o.kind) {
        let id = c.spawn((Transform::default(),Visibility::Inherited)).id();
        if let Some(parts)=wood.preview(crate::items::NAMES[item]) {
            for part in parts {part.place(c,id,Vec3::ZERO);}
        } else {
            loot.spawn_loot(c,id,item);
        }
        id
    } else if links != 0 {
        town_land::palisade_preview(c, land, o, links, transform.rotation)
    } else if town_land::PROPS.snapshot().contains(&o.kind.as_str()) {
        town_land::placement_preview(c, land, mats, o, rise)
    } else {
        return None;
    };
    c.entity(root).insert((TownRoot, transform));
    Some(root)
}

fn tint_ghost(c: &mut Commands, root: Entity, tint: Handle<StandardMaterial>, site: Option<BlueprintKey>) {
    c.queue(move |world: &mut World| {
        let mut ids = vec![root];
        let mut n = 0;
        while n < ids.len() {
            if let Some(children) = world.get::<Children>(ids[n]) {
                ids.extend(children.iter());
            }
            n += 1;
        }
        for id in ids {
            if world.get::<Mesh3d>(id).is_some() {
                if let Some(key) = &site { world.entity_mut(id).insert(key.clone()); }
                world
                    .entity_mut(id)
                    .remove::<MeshMaterial3d<town_buildings::Finish>>()
                    .insert((MeshMaterial3d(tint.clone()), bevy::pbr::NotShadowCaster));
            }
        }
    });
}
fn review(
    slots:Query<(&hud::Slot,&GlobalTransform),Without<hud::Quick>>,
    portrait: Res<viewer::Portrait>,
    session: Res<town_pack::Session>,
    care_ui: Query<(&GlobalTransform, Option<&hud::Limb>, Has<hud::Dressing>)>,
    (mut arrow_cursor,mut typing): (Local<Vec2>,EventWriter<bevy::input::keyboard::KeyboardInput>),
    mut wheel: ResMut<AccumulatedMouseScroll>,
    mut edit: ResMut<Edit>,
    mut n: Local<u32>,
    (mut pack_position, mut before_carcass): (Local<Vec3>, Local<Option<Map>>),
    view: Single<
        (&Camera, &GlobalTransform),
        (
            With<Camera3d>,
            Without<viewer::PortraitCamera>,
            Without<crate::town_icons::Studio>,
        ),
    >,
    mut c: Commands,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut win: Single<&mut Window>,
    mut t: ResMut<Town>,
    mut exit: crate::replay_playback::Finish,
) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    // Guard and tool inputs intentionally wait until the takeover camera settles.
    if matches!(*n,2396|2499|2888) && edit.player.as_ref().is_some_and(|p|p.entering()){
        win.bypass_change_detection().focused=true;
        return;
    }
    *n += 1;
    if std::env::args().any(|arg| arg == "--privy-review") {
        win.bypass_change_detection().set_cursor_position(None);
        if *n == 1 {
            t.active = true;
            t.map = Map::blank(32);
            t.map.colony.speed = 0;
            t.map.colony.minutes = 720.;
            t.map.place(Object::at("Villager", 0, 1, 0));
            t.map.place(Object::at("Outhouse", 0, 0, 0));
            let mut yard = crate::town_fauna::populate(&t.map);
            yard.animals.clear();
            yard.carts.clear();
            t.map.colony.fauna = yard;
            t.dock = crate::settlement_ui::Dock::Closed;
            t.revision += 1;
            t.yaw = 0.42;
            edit.pitch = 0.31;
            edit.zoom = 3.4;
            edit.target_zoom = 3.4;
            edit.focus = vec3(0.5, 0.91, 0.9);
        }
        if *n == 45 {
            assert!(crate::town_colony::manual(&mut t, 0, vec3(0.5,0.,1.5), IVec2::ZERO, true).is_some());
            t.map.colony.speed = 1;
        }
        if matches!(*n, 42|62|80|98|112|123|140|156|190|226|268|285|305|318|332|356|390) {
            c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("privy-{}.png", *n)));
        }
        if *n == 405 { exit.complete(); }
        return;
    }
    if std::env::args().any(|arg| arg == "--fire-review") {
        win.bypass_change_detection().set_cursor_position(None);
        if *n == 1 {
            t.active = true;
            t.map = Map::blank(32);
            t.map.colony.speed = 0;
            t.map.colony.minutes = 1310.;
            t.map.objects.push(Object::at("Firepit", -1, 0, 0));
            t.map.objects.push(Object::at("Fireplace", 0, 0, 0));
            t.revision += 1;
            t.yaw = 0.22;
            edit.pitch = 0.42;
            edit.zoom = 3.2;
            edit.target_zoom = 3.2;
            edit.focus = vec3(0., 0.89, 0.5);
        }
        if matches!(*n, 65 | 74 | 87 | 97 | 114 | 129) {
            c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("fires-{}.png", *n)));
        }
        if *n == 140 { exit.complete(); }
        return;
    }
    if std::env::args().any(|arg|arg=="--settlement-review") {
        use crate::settlement::{paint,Tool};
        if std::env::args().any(|arg| arg == "--lead-review") {
            use crate::{town_fauna as fauna, town_colony::escort};
            win.bypass_change_detection().set_cursor_position(None);
            if *n == 1 {
                t.active=true;
                t.map=Map::blank(32);
                edit.set_workspace(&mut t,false);
                t.map.plan.enabled=true;
                t.map.colony.minutes=720.;
                t.map.colony.speed=3;
                let mut o=Object::at("Villager",0,-4,0);
                o.person=Some(Box::new(crate::town_colony::Person::new(&t.map,&o,0)));
                t.map.objects.push(o);
                let mut f=fauna::populate(&t.map);
                f.animals.clear();
                f.carts.clear();
                f.troughs.clear();
                let kind=if std::env::args().any(|a|a=="--lead-bird"){fauna::Kind::Chicken}else{fauna::Kind::Horse};
                f.animals.push(fauna::new_animal(kind,0,vec3(1.5,0.,-6.5),0.,0.));
                t.map.colony.fauna=f;
                for x in [-1,3]{t.map.objects.extend((0..2).map(|z| Object::at("Fence",x,z,1)));}
                for x in 0..3{t.map.objects.push(Object::at("Palisade",x,2,0));}
                t.map.objects.push(Object::at("Gate",0,-1,0));
                paint(&mut t.map,Tool::Pasture,None,[0,0],[2,1]);
                assert!(fauna::pasture::cycle_zone(&mut t.map,0));
                t.revision+=1;
                t.yaw=1.32;
                edit.pitch=0.34;
                edit.zoom=4.2;
                edit.target_zoom=4.2;
                arrow_cursor.x=0.;
            }
            let a=&t.map.colony.fauna.animals[0];
            let linked=escort::handler(&t.map,0).is_some();
            edit.focus=a.position+vec3(0.,0.82,0.88);
            let stage=arrow_cursor.x as usize;
            let name=if a.kind==fauna::Kind::Chicken {"bird"}else{"horse"};
            if stage<2 && linked && a.position.z>[-5.6,-3.7][stage]
                || stage==2 && !linked && a.position.z>=0. {
                c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/lead-{name}-{stage}.png")));
                arrow_cursor.x+=1.;
            } else if stage>=3 {
                arrow_cursor.x+=1.;
                if stage>=10 {exit.complete();}
            }
            assert!(*n<2400,"escort stalled at stage {stage}, z {}",a.position.z);
            return;
        }
        if std::env::args().any(|arg| arg == "--pasture-review") {
            use crate::{town_fauna as fauna, settlement_ui::Dock};
            win.bypass_change_detection().focused = true;
            match *n {
                1 => {
                    t.active = true;
                    t.map = crate::town::Map::blank(32);
                    edit.set_workspace(&mut t,false);
                    t.map.plan.enabled = true;
                    t.map.colony.speed = 0;
                    t.map.colony.fauna = fauna::populate(&t.map);
                    let f = &mut t.map.colony.fauna;
                    f.animals.clear();
                    f.carts.clear();
                    f.troughs.clear();
                    f.animals.push(fauna::new_animal(fauna::Kind::Chicken,0,vec3(1.5,0.,-3.5),0.,0.));
                    f.animals.push(fauna::new_animal(fauna::Kind::Horse,0,vec3(-4.5,0.,0.5),0.,0.));
                    for x in [-1,3] {
                        t.map.objects.extend((0..2).map(|z| crate::town::Object::at("Fence",x,z,1)));
                    }
                    for x in 0..3 {
                        t.map.objects.push(crate::town::Object::at("Palisade",x,2,0));
                    }
                    t.map.objects.push(crate::town::Object::at("Gate",0,-1,0));
                    t.revision += 1;
                    t.dock = Dock::Zones;
                    edit.focus = vec3(1.5,0.,0.);
                    edit.zoom = 12.;
                    edit.target_zoom = edit.zoom;
                }
                12 | 40 | 50 => {
                    let at = match *n {12=>vec2(197.,690.),40=>vec2(387.,441.),_=>vec2(994.,363.)};
                    win.bypass_change_detection().set_cursor_position(Some(at));
                    mouse.press(MouseButton::Left);
                }
                13 | 41 | 51 => mouse.release(MouseButton::Left),
                18 | 28 | 57 | 70 => {
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/pasture-{}.png",*n)));
                }
                21 => {
                    assert_eq!(t.tool,"Plan:Pasture");
                    let (id,_) = paint(&mut t.map,Tool::Pasture,None,[0,0],[2,1]);
                    t.inspect_zone(id);
                }
                32 => {
                    t.zone = None;
                    t.tool = "Select".into();
                    t.dock = Dock::Animals;
                }
                62 => {
                    assert_eq!(t.map.colony.fauna.animals[0].zone,Some(t.map.plan.zones[0].id));
                    t.dock = Dock::Closed;
                    fauna::tick(&mut t.map,10.);
                    let p = t.map.colony.fauna.animals[0].position.xz().floor().as_ivec2();
                    assert!(t.map.plan.zones[0].cells.contains(&p.to_array()));
                }
                78 => { exit.complete(); }
                _ => {}
            }
            return;
        }
        if std::env::args().any(|arg| arg == "--animals-review") {
            win.bypass_change_detection().focused = true;
            match *n {
                1 => {
                    t.active = true;
                    t.map = crate::town_maps::clearing();
                    edit.set_workspace(&mut t, false);
                    t.revision += 1;
                    edit.focus = Vec3::ZERO;
                    edit.zoom = 23.;
                }
                10 => {
                    t.map.colony.speed = 0;
                    t.dock = crate::settlement_ui::Dock::Animals;
                }
                18 | 30 => {
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/animals-{}.png",*n)));
                }
                23 => {
                    let rows = t.map.colony.fauna.animals.len().min(6) as f32;
                    win.bypass_change_detection().set_cursor_position(Some(vec2(873.,390.-(205.+48.*rows)/2.+124.)));
                    mouse.press(MouseButton::Left);
                }
                24 => mouse.release(MouseButton::Left),
                36 => {
                    assert!(!crate::settlement::animals::marks(&t.map).is_empty());
                    let rows = t.map.colony.fauna.animals.len().min(6) as f32;
                    win.bypass_change_detection().set_cursor_position(Some(vec2(255.,390.-(205.+48.*rows)/2.+124.)));
                    mouse.press(MouseButton::Left);
                }
                37 => mouse.release(MouseButton::Left),
                44 => {
                    assert_eq!(t.dock, crate::settlement_ui::Dock::Closed);
                    let a = &t.map.colony.fauna.animals[0];
                    assert!(a.order.is_some());
                    assert!(edit.focus.xz().distance(a.position.xz()) < 0.01);
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/animal-focus.png"));
                }
                51 => { exit.complete(); }
                _ => {}
            }
            return;
        }
        if std::env::args().any(|arg| arg == "--labels-review") {
            win.bypass_change_detection().focused = true;
            match *n {
                1 => {
                    t.active = true;
                    t.map = crate::town_maps::clearing();
                    edit.set_workspace(&mut t, false);
                    t.revision += 1;
                    edit.focus = Vec3::ZERO;
                    edit.zoom = 23.;
                }
                12 => {
                    let person = t.map.objects.iter().find_map(|o| o.person.as_ref()).unwrap();
                    let at = view.0.world_to_viewport(view.1, person.position + Vec3::Y * 0.85).unwrap();
                    win.bypass_change_detection().set_cursor_position(Some(at));
                    keys.press(KeyCode::AltLeft);
                    mouse.press(MouseButton::Left);
                }
                13 => mouse.release(MouseButton::Left),
                19 | 27 | 35 => {
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/labels-{}.png", *n)));
                }
                21 => keys.release(KeyCode::AltLeft),
                29 => {
                    let well = t.map.objects.iter().find(|o| o.kind == "Well").unwrap();
                    let at = view.0.world_to_viewport(view.1, well.center() + Vec3::Y * 0.6).unwrap();
                    win.bypass_change_detection().set_cursor_position(Some(at));
                    keys.press(KeyCode::AltRight);
                    mouse.press(MouseButton::Left);
                }
                30 => mouse.release(MouseButton::Left),
                42 => { exit.complete(); }
                _ => {}
            }
            return;
        }
        if std::env::args().any(|arg| arg == "--zone-resize-review") {
            match *n {
                1 => {
                    t.active = true;
                    t.map = Map::blank(30);
                    edit.set_workspace(&mut t, false);
                    t.map.colony.speed = 0;
                    let (id, _) = paint(&mut t.map, Tool::Stockpile, None, [0,0], [4,4]);
                    t.inspect_zone(id);
                }
                12 => { c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/zone-resize.png")); }
                18 | 26 | 34 | 50 => {
                    let offset = match *n {
                        18 => vec2(161., 141.),
                        26 => vec2(84., 141.),
                        34 => vec2(28., 141.),
                        _ => vec2(46., 440.),
                    };
                    let pos = vec2(win.width(), win.height()) - offset;
                    win.bypass_change_detection().focused = true;
                    win.bypass_change_detection().set_cursor_position(Some(pos));
                    mouse.press(MouseButton::Left);
                }
                19 | 27 | 35 | 51 => mouse.release(MouseButton::Left),
                22 | 30 => {
                    assert_eq!(t.tool, if *n == 22 { "Plan:Expand" } else { "Plan:Shrink" });
                    assert_eq!(t.zone, Some(t.map.plan.zones[0].id));
                    assert!(!t.filters_open);
                }
                40 | 56 => {
                    assert!(t.zone.is_none() && !t.filters_open && t.tool == "Select");
                    assert!(t.dock == crate::settlement_ui::Dock::Closed);
                    if *n == 40 {
                        let id = t.map.plan.zones[0].id;
                        t.inspect_zone(Some(id));
                    } else {
                        eprintln!("ZONE RESIZE REPLAY PASSED");
                        exit.complete();
                    }
                }
                _ => {}
            }
            return;
        }
        if std::env::args().any(|arg| arg == "--admin-review") {
            win.bypass_change_detection().focused=true;
            match *n {
                1=>{
                    t.active=true;
                    t.map=Map::blank(30);
                    t.map.colony.speed=0;
                    edit.set_workspace(&mut t,false);
                    t.dock=crate::settlement_ui::Dock::Closed;
                    t.tool="Select".into();
                    t.grid=false;
                    t.revision+=1;
                    edit.focus=Vec3::ZERO;
                    edit.zoom=8.;
                    edit.target_zoom=8.;
                }
                12 | 22 | 34 | 44 | 56=>{
                    let pos=match *n {
                        12=>vec2(56.,win.height()-22.),
                        22|56=>vec2(60.,win.height()-66.),
                        34=>vec2(382.,win.height()-120.),
                        _=>win.size()*0.5,
                    };
                    win.bypass_change_detection().set_cursor_position(Some(pos));
                    mouse.press(MouseButton::Left);
                }
                13|23|35|45|57=>mouse.release(MouseButton::Left),
                30=>{
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/admin-items.png"));
                    assert!(t.build_admin);
                }
                41=>assert_eq!(t.tool,"Pickup Fishing rod"),
                52=>assert!(t.map.drops.iter().any(|d|d.loot.item==crate::inventory::ROD)),
                64=>{
                    assert!(!t.build_admin);
                    eprintln!("ADMIN REPLAY PASSED");
                    exit.complete();
                }
                _=>{}
            }
            return;
        }
        if std::env::args().any(|arg| arg == "--manage-gear-review") {
            win.bypass_change_detection().focused=true;
            let pos=match *n {
                1 => {
                    t.active=true;
                    t.map=crate::town_maps::clearing();
                    t.map.colony.speed=0;
                    t.selected=t.map.objects.iter().position(|o|o.person.is_some());
                    t.dock=crate::settlement_ui::Dock::Closed;
                    t.grid=false;
                    t.revision+=1;
                    edit.focus=Vec3::ZERO;
                    edit.zoom=23.;
                    *before_carcass=Some(t.map.clone());
                    None
                }
                15=>Some(vec2(199.,709.)),
                21=>Some(vec2(605.,420.)),
                23..=28=>Some(vec2(310.,608.)),
                32=>Some(vec2(310.,608.)),
                38=>Some(vec2(370.,617.)),
                44=>Some(vec2(893.,420.)),
                50=>Some(vec2(930.,468.)),
                61=>Some(vec2(509.,420.)),
                63..=65=>Some(vec2(989.,586.)),
                72=>Some(vec2(989.,586.)),
                74..=76=>Some(vec2(95.,627.)),
                _=>None,
            };
            if let Some(p)=pos {win.bypass_change_detection().set_cursor_position(Some(p));}
            match *n {
                15|21|38|50|61|72=>mouse.press(MouseButton::Left),
                16|28|39|51|65|76=>mouse.release(MouseButton::Left),
                32|44=>mouse.press(MouseButton::Right),
                33|45=>mouse.release(MouseButton::Right),
                25|35|47|54|69=>{
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/manage-gear-{}.png",*n)));
                }
                31|42|59=>{
                    let f=crate::town_health::fighter(&t.map.objects[t.selected.unwrap()]);
                    assert_eq!(f.bag[crate::inventory::HAND],if *n==31 {Some(1)}else{None},"frame {} {}",*n,t.notice);
                    if *n==42 {assert_eq!(t.map.drops.len(),before_carcass.as_ref().unwrap().drops.len());assert_eq!(f.bag[1],Some(1));}
                    if *n==59 {
                        assert_eq!(t.map.drops.len(),before_carcass.as_ref().unwrap().drops.len()+1);
                        let loot=&t.map.drops.last().unwrap().loot;
                        assert_eq!((loot.item,loot.qty),(crate::inventory::ARROWS,1));
                    }
                }
                68=>{
                    let grid=&t.map.objects[t.selected.unwrap()].person.as_ref().unwrap().gear_grid;
                    assert_eq!(grid.get(17).copied().flatten().map(|k|k.0),Some(0));
                }
                81=>{
                    assert_eq!(t.map.drops.len(),before_carcass.as_ref().unwrap().drops.len()+2);
                    assert_eq!(t.map.drops.last().unwrap().loot.item,0);
                    eprintln!("PASSED pawn drag equip, menu unequip, drop one, grid reorder, drag drop");
                    exit.complete();
                }
                _=>{}
            }
            return;
        }
        if std::env::args().any(|arg| arg == "--pawn-panel-review") {
            match *n {
                1 => {
                    t.active=true;
                    t.map=crate::town_maps::clearing();
                    t.map.colony.speed=0;
                    t.selected=t.map.objects.iter().position(|o| o.person.is_some());
                    t.dock=crate::settlement_ui::Dock::Closed;
                    t.grid=false;
                    t.revision+=1;
                    edit.focus=Vec3::ZERO;
                    edit.zoom=23.;
                }
                34 if win.height()<650.=>exit.complete(),
                15|25|35|45|55|65 => {
                    let scale=crate::town_ui::scale(&win);
                    let pos=match *n {
                        15=>vec2(199.*scale,win.height()-71.*scale),
                        25 if win.height()<650.=>vec2((win.width()-55.)*scale,win.height()-126.*scale),
                        25=>vec2(440.,367.),
                        35=>vec2(448.,win.height()-71.),
                        45=>vec2(71.,550.),
                        55=>vec2(238.,609.),
                        _=>vec2(410.,295.),
                    };
                    win.bypass_change_detection().focused=true;
                    win.bypass_change_detection().set_cursor_position(Some(pos));
                    mouse.press(MouseButton::Left);
                }
                16|26|36|46|56|66=>mouse.release(MouseButton::Left),
                21|31|41|51|61|71=>{
                    assert!(t.selected.is_some() && !t.items_open && !session.active);
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/pawn-panel-{}.png",*n)));
                }
                79=>exit.complete(),
                _=>{}
            }
            return;
        }
        if std::env::args().any(|arg| arg == "--draft-review") {
            match *n {
                1 => {
                    t.active = true;
                    t.map = Map::blank(30);
                    t.map.colony.speed = 0;
                    t.map.colony.minutes = 720.;
                    t.selected = t.map.place(Object::at("Villager", 0, 0, 0));
                    let index = t.selected.unwrap();
                    let mut pawn = crate::town_colony::Person::new(&t.map, &t.map.objects[index], 0);
                    pawn.equipment.outfit(0);
                    t.map.objects[index].person = Some(Box::new(pawn));
                    assert_eq!(crate::town_colony::toggle_draft(&mut t.map, index), Some(true));
                    let mut legacy = serde_json::to_value(&t.map.objects[index].person).unwrap();
                    let fields = legacy.as_object_mut().unwrap();
                    fields.remove("drafted");
                    fields.remove("draft_gear");
                    t.map.objects[index].person = serde_json::from_value(legacy).unwrap();
                    t.dock = crate::settlement_ui::Dock::Closed;
                    t.grid = false;
                    t.revision += 1;
                    edit.focus = vec3(0.5, 0.6, 0.5);
                    edit.zoom = 4.;
                    edit.target_zoom = 4.;
                }
                16 | 35 | 55 | 74 => {
                    win.bypass_change_detection().focused = true;
                    win.bypass_change_detection().set_cursor_position(Some(vec2(540., 710.)));
                    mouse.press(MouseButton::Left);
                }
                17 | 36 | 56 | 75 => mouse.release(MouseButton::Left),
                26 | 45 | 65 | 84 => {
                    let pawn = t.map.objects[t.selected.unwrap()].person.as_ref().unwrap();
                    let drafted = matches!(*n, 26 | 65);
                    assert_eq!(pawn.drafted, drafted);
                    assert_eq!(pawn.equipment.gear, if drafted { 31 } else { 0 });
                    assert_eq!(pawn.equipment.weapon, if drafted { crate::inventory::SWORD } else { 3 });
                    if *n <= 45 {
                        let path = if drafted { "drafted.png" } else { "undrafted.png" };
                        c.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
                    }
                }
                94 => {
                    eprintln!("DRAFT GEAR REPLAY PASSED");
                    exit.complete();
                }
                _ => {}
            }
            return;
        }
        if std::env::args().any(|arg| arg == "--floor-review") {
            match *n {
                1 => {
                    t.active = true;
                    t.map = Map::blank(30);
                    t.map.colony.speed = 0;
                    t.map.colony.minutes = 720.;
                    let mut ground = Object::at("Bakery", -3, -4, 0);
                    ground.group = 1;
                    let mut upper = ground.clone();
                    upper.level = 1;
                    t.map.objects = vec![ground, upper];
                    t.dock = crate::settlement_ui::Dock::Closed;
                    t.grid = false;
                    t.cut = 0;
                    t.revision += 1;
                    edit.auto = true;
                    edit.focus = Vec3::ZERO;
                    edit.zoom = 12.;
                    edit.target_zoom = 12.;
                }
                15 | 25 | 40 | 48 | 60 | 68 => {
                    let x = match *n {
                        15 | 25 => 1046.,
                        40 => 944.,
                        48 => 1086.,
                        60 => 1232.,
                        _ => 1189.,
                    };
                    win.bypass_change_detection().focused = true;
                    win.bypass_change_detection().set_cursor_position(Some(vec2(x, 757.)));
                    mouse.press(MouseButton::Left);
                }
                16 | 26 | 41 | 49 | 61 | 69 => mouse.release(MouseButton::Left),
                20 => assert!(!edit.auto && t.cut == 1),
                34 => {
                    assert!(!edit.auto && t.cut == 99);
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk("floor-roofs.png"));
                }
                44 => assert!(!edit.auto && t.cut == 1),
                55 => {
                    assert!(edit.auto && t.cut == 0);
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk("floor-auto.png"));
                }
                64 => assert_eq!(t.map.colony.speed, 1),
                72 => assert_eq!(t.map.colony.speed, 0),
                80 => {
                    eprintln!("Floor HUD REPLAY PASSED");
                    exit.complete();
                }
                _ => {}
            }
            return;
        }
        if std::env::args().any(|arg| arg == "--jobs-review") {
            let phase = (*n - 1) / 48;
            let frame = (*n - 1) % 48;
            win.bypass_change_detection().focused = true;
            match frame {
                0 => {
                    t.active = true;
                    t.map = Map::blank(30);
                    t.map.colony.speed = 0;
                    edit.set_workspace(&mut t, false);
                    t.map.objects.push(Object::at("Villager",3,0,0));
                    t.map.objects[0].person = Some(Box::new(crate::town_colony::Person::new(&t.map,&t.map.objects[0],0)));
                    match phase {
                        0 => t.map.objects.push(Object::at("Red berry bush",0,0,0)),
                        1 => crate::town_harvest::product(&mut t.map,vec3(0.5,0.,0.5),crate::inventory::STICK,2,0),
                        _ => {
                            crate::town_colony::queue_blueprint(&mut t.map,Object::at("Fence",0,0,0)).unwrap();
                            crate::town_harvest::product(&mut t.map,vec3(-1.5,0.,-1.5),crate::inventory::STICK,4,0);
                        }
                    }
                    t.selected=None;
                    t.notice.clear();
                    t.dock=crate::settlement_ui::Dock::Closed;
                    t.tool="Select".into();
                    t.grid=false;
                    t.revision+=1;
                    edit.focus=vec3(0.5,0.12,0.5);
                    edit.zoom=5.;
                    edit.target_zoom=5.;
                }
                14|20|34=>{
                    let center=win.size()*0.5;
                    let pos=match frame {14=>vec2(center.x,44.),20=>center,_=>center+vec2(66.,61.)};
                    win.bypass_change_detection().set_cursor_position(Some(pos));
                    mouse.press(if frame==20 {MouseButton::Right}else{MouseButton::Left});
                }
                15|35=>mouse.release(MouseButton::Left),
                21=>mouse.release(MouseButton::Right),
                29=>{
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/jobs-{phase}.png")));
                }
                42=>{
                    eprintln!("context {phase}: {}",t.notice);
                    assert_eq!(t.selected,Some(0));
                    assert!(t.work_menu.is_none());
                    assert!(t.notice.contains(["Harvesting","Picking up","Building"][phase as usize]));
                    if phase==2 {eprintln!("JOBS REPLAY PASSED");exit.complete();}
                }
                _=>{}
            }
            return;
        }
        if std::env::args().any(|arg| arg == "--kitchen-review") {
            let meat = std::env::args().any(|arg| arg == "--meat-review");
            let woodcraft = std::env::args().any(|arg|arg=="--woodcraft-review");
            match *n {
                1 => {
                    t.active = true;
                    t.map = Map::blank(30);
                    t.map.colony.speed = 0;
                    edit.set_workspace(&mut t, false);
                    t.map.objects.push(Object::at(if woodcraft {"Crafting Bench"} else {"Firepit"},0,0,0));
                    let villager = Object::at("Villager",3,0,0);
                    t.map.objects.push(villager);
                    t.map.objects[1].person = Some(Box::new(crate::town_colony::Person::new(&t.map,&t.map.objects[1],0)));
                    if woodcraft {
                        t.map.objects.push(Object::at("Spinner",-2,0,0));
                        crate::town_harvest::product(&mut t.map,vec3(2.,0.,2.),crate::inventory::STRING,1,0);
                    }
                    if meat {
                        crate::town_harvest::product(&mut t.map, vec3(2.,0.,2.),crate::inventory::MEAT,2,0);
                    }
                    for item in [crate::inventory::FLOUR,crate::inventory::STICK] {
                        crate::town_harvest::product(&mut t.map, vec3(2.,0.,2.),item,2,0);
                    }
                    t.dock = crate::settlement_ui::Dock::Closed;
                    t.tool = "Select".into();
                    t.grid = false;
                    t.revision += 1;
                    edit.focus = vec3(0.5,0.3,0.5);
                    edit.zoom = 5.;
                    edit.target_zoom = 5.;
                }
                36 if meat || woodcraft => {
                    let xy = vec2(125., win.height()-162.);
                    win.bypass_change_detection().set_cursor_position(Some(xy));
                    mouse.press(MouseButton::Left);
                }
                38 if meat || woodcraft => {
                    let xy=vec2(125.,win.height()-226.);
                    win.bypass_change_detection().set_cursor_position(Some(xy));
                }
                40 if meat || woodcraft => mouse.release(MouseButton::Left),
                22 | 42 | 52 | 70 => {
                    let xy = match *n {
                        22 => vec2(win.width()/2.,win.height()/2.),
                        70 => vec2(296.,win.height()-226.),
                        _ => vec2(397.,win.height()-226.),
                    };
                    win.bypass_change_detection().focused = true;
                    win.bypass_change_detection().set_cursor_position(Some(xy));
                    mouse.press(MouseButton::Left);
                }
                23 | 43 | 53 | 71 => mouse.release(MouseButton::Left),
                34 | 63 => {
                    eprintln!("Kitchen selection {:?}, batches {}, tool {}, UI {}", t.selected, t.map.objects[0].batches, t.tool, t.zone_ui);
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/kitchen-{n}.png", n=*n)));
                }
                78 => {
                    assert_eq!(t.selected, Some(0));
                    assert_eq!(t.map.objects[0].batches,1);
                    assert_eq!(t.map.objects[0].station_reversed, meat || woodcraft);
                    assert_eq!(t.map.objects[0].cook_meat, meat);
                    assert_eq!(t.map.objects[0].craft_rod, woodcraft);
                    t.dock = crate::settlement_ui::Dock::Work;
                }
                90 => { c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/kitchen-work.png")); }
                94 => {
                    t.dock = crate::settlement_ui::Dock::Closed;
                    t.selected = None;
                }
                99 | 106 | 120 => {
                    let center = win.size() * 0.5;
                    let xy = match *n {
                        99 => vec2(center.x, 42.),
                        106 => {
                            assert_eq!(t.selected, Some(1));
                            center
                        }
                        _ => center + vec2(60., 60.),
                    };
                    win.bypass_change_detection().focused = true;
                    win.bypass_change_detection().set_cursor_position(Some(xy));
                    mouse.press(if *n == 106 { MouseButton::Right } else { MouseButton::Left });
                }
                100 | 121 => mouse.release(MouseButton::Left),
                107 => mouse.release(MouseButton::Right),
                115 => {
                    assert!(t.work_menu.is_some());
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/kitchen-context.png"));
                }
                130 => {
                    assert!(t.work_menu.is_none());
                    assert_eq!(t.selected, Some(1));
                    assert_eq!(t.map.objects[1].person.as_ref().unwrap().cooking_at(), Some(0));
                    if woodcraft {t.map.colony.speed=1;} else {
                        eprintln!("KITCHEN REPLAY PASSED");
                        exit.complete();
                    }
                }
                n if woodcraft && n>130 => {
                    if t.map.objects[0].batches==0 {
                        assert!(t.map.drops.iter().any(|d|d.loot.item==crate::inventory::ROD));
                        eprintln!("WOODCRAFT REPLAY PASSED");
                        exit.complete();
                    }
                    assert!(n<800,"Woodcraft did not complete");
                }
                _ => {}
            }
            return;
        }
        if std::env::args().any(|arg| arg == "--farm-review") {
            match *n {
                1 => {
                    t.active = true;
                    t.map = Map::blank(30);
                    t.map.colony.speed = 0;
                    paint(&mut t.map, Tool::Growing, None, [-2, -2], [1, 2]);
                    let cotton = std::env::args().any(|arg|arg=="--cotton-review");
                    if cotton {
                        let field=t.map.plan.zones[0].growing.as_mut().unwrap();
                        field.crop=field.crop.next();
                    }
                    for z in -2..=2 {
                        for (x, growth) in [(-2, None), (-1, Some(0.89)), (0, Some(0.5)), (1, Some(0.18))] {
                            let mut crop = Object::at(if cotton {"Cotton"} else {"Grain"}, x, z, 0);
                            crop.work_order = growth;
                            crop.zone_crop = true;
                            t.map.objects.push(crop);
                        }
                    }
                    // Model an older harvest waiting for collection after resowing.
                    for at in [vec3(-0.5, 0.04, -0.5), vec3(2.45, 0.04, 0.5)] {
                        crate::town_harvest::product(&mut t.map, at, crate::inventory::GRAIN, 5, 0);
                    }
                    t.dock = crate::settlement_ui::Dock::Closed;
                    t.size = 30;
                    t.grid = false;
                    t.revision += 1;
                    edit.focus = vec3(0., 0., 0.5);
                    edit.zoom = 4.8;
                    edit.target_zoom = edit.zoom;
                    edit.pitch = 0.91;
                    t.yaw = 0.18;
                }
                45 => {
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/farm-growing.png"));
                }
                55 => {
                    for crop in t.map.objects.iter_mut().filter(|crop| crop.x == 1) {
                        crop.work_order = Some(1.);
                    }
                    for z in -2..=2 {
                        assert!(crate::settlement::finish_crop(&mut t.map, [1, z], crate::settlement::CropWork::Harvest));
                    }
                    assert_eq!(t.map.drops.len(), 7);
                    if std::env::args().any(|arg|arg=="--cotton-review") {
                        assert_eq!(t.map.drops.iter().filter(|d| d.loot.item==crate::inventory::COTTON).count(),5);
                    }
                }
                70 => {
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/farm-harvested.png"));
                }
                95 => { exit.complete(); }
                _ => {}
            }
            return;
        }
        if std::env::args().any(|arg|arg=="--mining-review") {
            match *n {
                1 => {
                    t.active=true;
                    t.map=Map::blank(50);
                    t.map.plan.enabled=true;
                    t.map.objects.push(Object::at("Villager",-2,0,0));
                    for x in -3..=3 {
                        for z in -1..=1 {
                            let tile=t.map.cell(ivec2(x,z));
                            tile.add_floor(-12);
                            tile.add_floor(-24);
                        }
                    }
                    t.map.cell(ivec2(-2,0)).stairs.push(0);
                    t.map.cell(ivec2(2,0)).stairs.push(-12);
                    t.map.view_floor=Some(-12);
                    for (kind,x,z,yaw) in [("Floor",0,-1,0),("Wall",0,-1,2),("Bed",-3,-1,0),
                        ("Chest",3,-1,0),("Table",1,-1,0),("Chair",1,0,0),("Lamp",-1,-1,0)] {
                        let mut o=Object::at(kind,x,z,yaw);
                        o.mine_floor=Some(-12);
                        assert!(t.map.place(o).is_some(),"{kind}");
                    }
                    t.map.objects[0].x=0;
                    let mut worker=crate::town_colony::Person::new(&t.map,&t.map.objects[0],0);
                    worker.position=vec3(0.5,-3.,0.5);
                    t.map.objects[0].person=Some(Box::new(worker));
                    t.map.colony.speed=0;
                    t.dock=crate::settlement_ui::Dock::Orders;
                    t.tool="Plan:Mine".into();
                    t.size=50;
                    t.grid=false;
                    t.revision+=1;
                    edit.focus=Vec3::ZERO;
                    edit.focus.y=-3.;
                    edit.zoom=13.;
                }
                20=>{
                    t.map.mine_top=Some(-1);
                    t.map.cut_steps=12;
                    t.map.view_floor=Some(-13);
                    t.map.cell(ivec2(4,0)).carve(-13,-1);
                    t.revision+=1;
                }
                36=>{c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/mining-review.png"));}
                38=>{t.map.mine_top=None;t.map.view_floor=Some(-12);t.revision+=1;}
                42=>{t.dock=crate::settlement_ui::Dock::Catalog;t.tool="Bed".into();}
                55=>{c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/mining-build.png"));}
                72=>{
                    t.map=Map::blank(50);
                    for x in -3..=3 {
                        t.map.cell(ivec2(x,0)).height=12;
                    }
                    t.tool="Plan:Mine".into();
                    t.dock=crate::settlement_ui::Dock::Orders;
                    t.notice.clear();
                    t.yaw=0.25;
                    edit.focus=Vec3::ZERO;
                    edit.pitch=0.66;
                    edit.zoom=8.;
                    edit.target_zoom=8.;
                    t.revision+=1;
                }
                85..=100=>{
                    let end = if *n < 89 { -1.5 } else { 1.5 };
                    let screen = view.0.world_to_viewport(view.1,vec3(end,1.1,1.0)).unwrap();
                    win.bypass_change_detection().focused=true;
                    win.bypass_change_detection().set_cursor_position(Some(screen));
                    match *n {
                        87 => {
                            assert_eq!(t.mine_hover, Some(crate::settlement::Order {
                                at: [-2,0], kind: crate::settlement::Kind::Slice(4,8),
                            }));
                            mouse.press(MouseButton::Left);
                        }
                        88 => mouse.release(MouseButton::Left),
                        94 => {
                            assert_eq!(t.mine_hover, Some(crate::settlement::Order {
                                at: [1,0], kind: crate::settlement::Kind::Slice(4,8),
                            }));
                            assert_eq!(t.map.view_floor,None);
                            c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/mining-cursor-selection.png"));
                            mouse.press(MouseButton::Left);
                        }
                        99 => mouse.release(MouseButton::Left),
                        100 => {
                            assert_eq!(t.map.plan.orders.len(),2);
                            assert!(t.map.plan.orders.iter().all(|order|order.kind==crate::settlement::Kind::Slice(4,8)));
                        }
                        _ => {}
                    }
                }
                102=>{
                    win.bypass_change_detection().set_cursor_position(None);
                    t.zone_hover=None;
                    for order in std::mem::take(&mut t.map.plan.orders) {
                        assert!(crate::settlement::work::finish(&mut t.map, order, 0.).0);
                    }
                    assert_eq!(t.map.tile(1,0).cavity(5),Some([4,8]));
                    assert_eq!(t.map.tile(1,0).height,12);
                    edit.pitch=0.35;
                    edit.focus.y=0.65;
                    t.revision+=1;
                }
                114=>{c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/mining-open-face.png"));}
                130=>{
                    edit.set_workspace(&mut t, false);
                    t.dock = crate::settlement_ui::Dock::Closed;
                    t.tool = "Select".into();
                    t.map = Map::blank(40);
                    t.map.colony.speed = 0;
                    t.terrain_peel = None;
                    for x in 0..=3 {
                        for z in 2..=4 {
                            t.map.cell(ivec2(x, z)).hollows.push([-12, -2]);
                        }
                    }
                    t.map.cell(ivec2(0, 1)).height = -7;
                    t.map.cell(ivec2(0, 2)).height = -12;
                    let mut stair = Object::at("Stairs", 0, 0, 0);
                    assert!(crate::construction::fit_terrain_access(&t.map, &mut stair, IVec2::ZERO, 0));
                    t.map.objects.push(stair);
                    t.yaw = 0.42;
                    edit.focus = vec3(1.5, -0.7, 2.0);
                    edit.pitch = 0.9;
                    edit.zoom = 9.;
                    edit.target_zoom = 9.;
                    edit.auto = true;
                    t.revision += 1;
                }
                144=>{
                    assert!(t.terrain_peel.is_some());
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/cave-auto.png"));
                }
                149=>{
                    let screen = view.0.world_to_viewport(view.1, vec3(0.5, -1.1, 1.35)).unwrap();
                    win.bypass_change_detection().focused = true;
                    win.bypass_change_detection().set_cursor_position(Some(screen));
                    keys.press(KeyCode::KeyX);
                }
                150=>{
                    keys.release(KeyCode::KeyX);
                    assert!(matches!(t.map.plan.orders.as_slice(), [crate::settlement::Order {
                        kind: crate::settlement::Kind::RemoveAccess { .. }, ..
                    }]), "stair hover: {}", t.notice);
                }
                154=>{
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/cave-stair-mark.png"));
                }
                155=>{
                    keys.press(KeyCode::PageDown);
                }
                156=>{
                    keys.release(KeyCode::PageDown);
                    assert_eq!(t.map.view_floor, Some(-12));
                    edit.zoom = 16.;
                    edit.target_zoom = 16.;
                }
                162=>{
                    assert!(t.terrain_peel.is_some());
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/cave-floor-lock.png"));
                }
                165=>{
                    edit.zoom = 9.;
                    edit.target_zoom = 9.;
                }
                168=>{
                    keys.press(KeyCode::PageUp);
                }
                169=>{ keys.release(KeyCode::PageUp); }
                173=>{
                    assert!(t.map.view_floor.is_none());
                    assert!(t.terrain_peel.is_none());
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/cave-surface.png"));
                }
                181=>{
                    t.map.colony.minutes = 21. * 60.;
                    command(&mut t, &mut edit, "Auto");
                }
                194=>{
                    assert!(t.terrain_peel.is_some());
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/cave-night.png"));
                }
                202=>{
                    exit.complete();
                }
                _=>{}
            }
            return;
        }
        win.bypass_change_detection().focused=true;
        match *n {
            1=>{
                t.active=true;
                t.map=crate::town_maps::clearing();
                t.dock=crate::settlement_ui::Dock::Closed;
                t.size=50;
                t.grid=false;
                t.revision+=1;
                edit.focus=Vec3::ZERO;
                edit.zoom=23.;
            }
            9=>keys.press(KeyCode::Tab),
            10=>{keys.release(KeyCode::Tab);assert_eq!(t.dock,crate::settlement_ui::Dock::Closed);assert!(!t.items_open);}
            15=>{
                let person=t.map.objects.iter().find_map(|o|o.person.as_ref()).unwrap();
                let screen=view.0.world_to_viewport(view.1,person.position+Vec3::Y*0.85).unwrap();
                win.bypass_change_detection().set_cursor_position(Some(screen));
                mouse.press(MouseButton::Left);
            }
            16=>mouse.release(MouseButton::Left),
            19=>{
                let screen=view.0.world_to_viewport(view.1,vec3(3.5,0.,1.5)).unwrap();
                win.bypass_change_detection().set_cursor_position(Some(screen));
                mouse.press(MouseButton::Right);
            }
            20=>mouse.release(MouseButton::Right),
            24=>{assert!(t.map.objects[t.selected.unwrap()].person.as_ref().unwrap().route_points().next().is_some());assert!(t.selected.is_some() && t.notice.contains("Walking")); println!("Settlement selection {:?} right click {}",t.selected,t.notice);}
            25=>keys.press(KeyCode::KeyK),
            26=>{keys.release(KeyCode::KeyK);assert!(edit.player.is_none());}
            27=>keys.press(KeyCode::Tab),
            28=>{keys.release(KeyCode::Tab);assert!(t.selected.is_some() && !t.items_open && edit.player.is_none());}
            // At the default 1280 x 780 replay size, use the actual UI and world pointer.
            32=>{t.map.plan.enabled=false;}
            33=>{
                win.bypass_change_detection().set_cursor_position(Some(vec2(284.,758.)));
                mouse.press(MouseButton::Left);
            }
            37=>{assert_eq!(t.tool,"Select");assert_eq!(t.dock,crate::settlement_ui::Dock::Zones);}
            39|68|74=>{
                let at=match *n {39=>vec2(53.,693.),68=>vec2(171.,758.),_=>vec2(192.,693.)};
                win.bypass_change_detection().set_cursor_position(Some(at));
                mouse.press(MouseButton::Left);
            }
            34|40|69|75=>mouse.release(MouseButton::Left),
            45|46|48|79|82=>{
                let point=match *n {
                    45=>vec3(-3.5,0.,3.5),46=>vec3(-3.5,0.,5.5),48=>vec3(-0.5,0.,5.5),
                    79=>vec3(-10.5,0.,0.5),_=>vec3(-7.5,0.,8.5)
                };
                let screen=view.0.world_to_viewport(view.1,point).unwrap();
                win.bypass_change_detection().set_cursor_position(Some(screen));
                println!("Pointer {} at {:?}, previous {:?}",*n,screen,t.zone_drag);
                if matches!(*n,45|79){mouse.press(MouseButton::Left);}else if *n!=46{mouse.release(MouseButton::Left);}
            }
            52=>{
                assert_eq!(t.map.plan.zones[0].cells.len(),6);
                println!("Zone drag {} {:?} {}",t.tool,t.zone,t.notice);
                win.bypass_change_detection().set_cursor_position(None);
                paint(&mut t.map,Tool::Harvest,None,[2,3],[6,9]);
            }
            55=>{
                win.bypass_change_detection().set_cursor_position(Some(vec2(883.,671.)));
                mouse.press(MouseButton::Left);
            }
            56=>mouse.release(MouseButton::Left),
            58|61|64=>{
                let at=match *n {58=>vec2(841.,713.),61=>vec2(945.,490.),_=>vec2(1081.,457.)};
                win.bypass_change_detection().set_cursor_position(Some(at));
                mouse.press(MouseButton::Left);
            }
            59|62|65=>mouse.release(MouseButton::Left),
            87=>{
                win.bypass_change_detection().set_cursor_position(None);
                println!("Order drag {} {:?}, filters {:?}",t.tool,t.map.plan.orders,t.map.plan.zones.first().map(|z|z.allow));
                assert_eq!(t.map.plan.zones[0].color,1);
                assert_eq!(t.map.plan.zones[0].allow,[true,false,true,true,true]);
                assert!(!t.map.plan.zones[0].accepts(crate::inventory::LOG));
                assert!(t.map.plan.zones[0].accepts(crate::inventory::STICK));
                assert_eq!(t.map.plan.orders.iter().filter(|o|o.kind==crate::settlement::Kind::Chop).count(),3);
            }
            95=>{win.bypass_change_detection().set_cursor_position(Some(vec2(171.,758.)));mouse.press(MouseButton::Left);}
            96=>mouse.release(MouseButton::Left),
            99=>{assert_eq!(t.dock,crate::settlement_ui::Dock::Closed); assert_eq!(t.tool,"Select");}
            103|107|111|117|123|130=>{
                let at=match *n {103|130=>vec2(56.,758.),107=>vec2(48.,581.),111=>vec2(287.,690.),117=>vec2(50.,549.),_=>vec2(290.,690.)};
                win.bypass_change_detection().set_cursor_position(Some(at));
                mouse.press(MouseButton::Left);
            }
            104|108|112|118|124|131=>mouse.release(MouseButton::Left),
            115=>assert_eq!(t.tool,"Bench"),
            127=>assert_eq!(t.tool,"Wall"),
            134|139|146|153|160|167|174=>{
                let pos=if *n==134{vec2(640.,37.)}else{vec2(138.+62.*((*n-139)/7) as f32,709.)};
                win.bypass_change_detection().set_cursor_position(Some(pos));mouse.press(MouseButton::Left);
            }
            135|140|147|154|161|168|175=>mouse.release(MouseButton::Left),
            138=>assert_eq!(t.selected,t.map.objects.iter().enumerate().filter(|(_,o)|o.person.is_some()).nth(1).map(|(i,_)|i)),
            30|38|57|60|67|81|92|100|114|126|137|143|150|157|164|171|178|187|210|217=>{c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/settlement-{}.png",*n)));}
            182|189|194|198|202|213|220|224=>{
                let at=match *n{
                    182|189=>vec2(540.,710.),
                    194=>vec2(280.,758.),
                    198=>vec2(119.,693.),
                    202=>vec2(590.,693.),
                    213|220=>vec2(872.,709.),
                    _=>vec2(640.,37.),
                };
                win.bypass_change_detection().set_cursor_position(Some(at));
                mouse.press(MouseButton::Left);
            }
            183|190|195|199|203|214|221|225=>mouse.release(MouseButton::Left),
            186|193=>{
                let p=t.map.objects[t.selected.unwrap()].person.as_ref().unwrap();
                println!("Drafted {} weapon {}",p.drafted,p.equipment.weapon);
                assert_eq!(p.drafted,*n==186);
            }
            205|207=>{
                let point=if *n==205{vec3(-7.5,0.,-1.5)}else{vec3(-4.5,0.,1.5)};
                let at=view.0.world_to_viewport(view.1,point).unwrap();
                win.bypass_change_detection().set_cursor_position(Some(at));
                if *n==205{mouse.press(MouseButton::Left)}else{mouse.release(MouseButton::Left)}
            }
            218|223=>{
                let plot=t.map.plan.zones.iter().find_map(|z|z.growing.as_ref()).unwrap();
                assert_eq!(plot.sow,*n==223);assert!(plot.harvest);
            }
            229=>{
                let actor=t.selected.unwrap();
                t.map.plan.enabled=true;
                t.map.plan.orders.clear();
                t.map.colony.speed=3;
                win.bypass_change_detection().set_cursor_position(None);
                let msg=crate::town_colony::direct(&mut t.map,actor,[-3,10],Some(crate::settlement::Kind::Chop));
                println!("Chop review {msg}");
                edit.focus=vec3(-2.,0.,9.);edit.zoom=8.;
                arrow_cursor.x=0.;
            }
            230..=610=>{
                let p=t.map.objects[t.selected.unwrap()].person.as_ref().unwrap();
                if let Some(crate::town_colony::WorkPose::Chop(swing))=p.work_pose(&t.map){
                    t.map.colony.speed=1;
                    if (arrow_cursor.x==0. && swing>0.7) || (arrow_cursor.x==1. && swing<0.42) {
                        arrow_cursor.x+=1.;
                        println!("Chop phase {swing}");
                        c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/chop-{}.png",arrow_cursor.x)));
                    }
                }
                if arrow_cursor.x>=2. && *n>230 {*n=611;}
            }
            621=>{assert_eq!(arrow_cursor.x,2.);edit.zoom=23.;edit.focus=Vec3::ZERO;t.map.colony.speed=0;}
            624|632|640|648|656|664|672|696|704=>{
                let pos=match *n{
                    624=>vec2(155.,758.),632=>vec2(500.,690.),640=>vec2(370.,758.),
                    648=>vec2(453.,758.),656=>vec2(550.,758.),664=>vec2(655.,758.),
                    672=>vec2(650.,758.),
                    696=>vec2(552.,758.),_=>vec2(873., 390.-(205.+48.*(t.map.colony.fauna.animals.len().min(6) as f32))/2.+124.)
                };
                win.bypass_change_detection().set_cursor_position(Some(pos));mouse.press(MouseButton::Left);
            }
            637=>{
                let pos=t.map.colony.fauna.animals.iter().find(|a|a.kind==crate::town_fauna::Kind::Deer && a.position.x>0. && a.position.length()<8.).unwrap_or(&t.map.colony.fauna.animals[1]).position;
                let at=view.0.world_to_viewport(view.1,pos+Vec3::Y*0.5).unwrap();
                win.bypass_change_detection().set_cursor_position(Some(at));mouse.press(MouseButton::Left);
            }
            678=>{
                let at=view.0.world_to_viewport(view.1,vec3(-3.5,0.,4.5)).unwrap();
                win.bypass_change_detection().set_cursor_position(Some(at));mouse.press(MouseButton::Left);
            }
            679=>mouse.release(MouseButton::Left),
            639=>{assert!(!crate::settlement::animals::marks(&t.map).is_empty());}
            625|633|638|641|649|657|665|673|697|705=>mouse.release(MouseButton::Left),
            628|636|644|652|660|668|676|684|708=>{
                println!("Review {} {:?} {}",*n,t.dock,t.tool);
                if *n==636{assert_eq!(t.tool,"Plan:Hunt");}
                if *n==684{assert!(t.filters_open && t.zone.is_some() && t.tool=="Plan:Select");}
                if *n==708{assert!(t.map.colony.fauna.animals[0].order.is_some());}
                c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/settlement-{}.png",*n)));
            }
            712|716|724|732=>{
 let pos=match *n{712=>vec2(552.,758.),716=>vec2(87.,29.),724=>vec2(48.,92.),_=>vec2(73.,60.)};
 if *n==716{crate::town_harvest::product(&mut t.map,vec3(-1.5,0.,5.5),crate::inventory::APPLE,4,0);}
 win.bypass_change_detection().set_cursor_position(Some(pos));if *n!=724{mouse.press(MouseButton::Left);}
 }
 713|717|733=>mouse.release(MouseButton::Left),
 721|729|736=>{println!("Review {} storage",*n);c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/settlement-{}.png",*n)));}
 744=>{exit.complete();}
            _=>{}
        }
        return;
    }
    if std::env::args().any(|arg| arg == "--stride-review") {
        if *n == 1 { *n = 101; }
        win.bypass_change_detection().focused = true;
        win.bypass_change_detection().set_cursor_position(None);

        edit.pitch = 0.36;
        match *n {
            101 => {
                keys.release_all();
                mouse.release_all();
                t.active = true;
                t.map = Map::blank(48);
                t.map.colony.speed = 1;
                t.map.colony.minutes = 740.;
                t.selected = t.map.place(Object::at("Villager", -9, -8, 0));
                // The seeded yard puts a turkey six tiles east of its first villager.
                // Keep this isolated test lane clear without changing collision rules.
                let mut yard = crate::town_fauna::populate(&t.map);
                yard.animals.clear();
                yard.carts.clear();
                t.map.colony.fauna = yard;
                t.revision += 1;
                t.yaw = 0.;
                edit.zoom = 4.;
                edit.target_zoom = 4.;
                edit.focus = vec3(-8.5, 0.9, -7.5);
            }
            106 => {
                t.map.colony.speed = 0;
                town_player::enter(&mut t, &mut edit);
            }
            122..=169 => keys.press(KeyCode::KeyD),
            170..=223 => { keys.press(KeyCode::KeyD); keys.press(KeyCode::ShiftLeft); }
            224 => {
                eprintln!("STRIDE REPLAY PASSED");
                exit.complete();
            }
            _ => {}
        }
        if (132..=162).contains(&*n) || (188..=214).contains(&*n) {
            let player = edit.player.as_ref().unwrap();
            let minimum = if *n < 170 { 2. } else { 4. };
            assert!(player.speed > minimum, "frame {} speed {} at {:?}", *n, player.speed, player.position);
            if *n % 3 == 0 && let Some(dir) = std::env::var_os("HEARTH_CAPTURE") {
                c.spawn(Screenshot::primary_window()).observe(save_to_disk(
                    std::path::PathBuf::from(dir).join(format!("frame{}.png", *n))));
            }
        }
        return;
    }
    if *n >= 85 && std::env::args().any(|arg| arg == "--horse-review") {
        use crate::town_fauna as fauna;
        win.bypass_change_detection().focused = true;
        let step = (*n - 85) % 155;
        let stallion = *n >= 240;
        let name = if stallion { "ashfall" } else { "courser" };
        if step == 0 {
            keys.release_all();
            t.map = Map::blank(48);
            t.map.colony.speed = 1;
            t.map.colony.minutes = 740.;
            t.selected = t.map.place(Object::at("Villager", 0, 0, 0));
            t.map.place(Object::at(&format!("Workshop/Game/assets/{name}"), 1, 0, 0)).unwrap();
            t.revision += 1;
            t.yaw = 0.;
            edit.zoom = 6.;
            edit.target_zoom = 6.;
            edit.pitch = 0.65;
        }
        if step == 5 {
            t.map.colony.speed = 0;
            t.map.colony.fauna.animals.last_mut().unwrap().saddle_wear = Some(0);
            town_player::enter(&mut t, &mut edit);
        }
        if (65..=80).contains(&step) {
            let a = t.map.colony.fauna.animals.last().unwrap();
            assert_eq!(a.kind, fauna::Kind::Horse);
            assert_eq!(a.variant == fauna::ASHFALL, stallion);
            let pos = view.0.world_to_viewport(view.1, a.position + Vec3::Y * 1.08).unwrap();
            win.bypass_change_detection().set_cursor_position(Some(pos));
        }
        match step {
            75 => {
                let label = edit.player.as_ref().unwrap().use_label(0);
                assert!(label.contains("Mount horse"), "{name} prompt {label}");
                *pack_position = t.map.colony.fauna.animals.last().unwrap().position;
                keys.press(KeyCode::KeyE);
            }
            77 => {
                assert_eq!(fauna::ridden(&t.map), Some(t.map.colony.fauna.animals.len()-1));
                keys.release_all();
                keys.press(KeyCode::KeyS);
            }
            111 => {
                keys.release_all();
                let a = t.map.colony.fauna.animals.last().unwrap();
                assert!(a.position.distance(*pack_position) > 1.);
                c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{name}-ride.png")));
            }
            121 => keys.press(KeyCode::BracketRight),
            124 => {
                assert!(!fauna::mounted(&t.map, 0));
                keys.release_all();
                town_player::leave(&mut t, &mut edit);
            }
            148 if stallion => {
                eprintln!("HORSE REPLAY PASSED");
                exit.complete();
            }
            _ => {}
        }
        return;
    }
    if *n >= 85 && std::env::args().any(|arg| arg == "--entrance-review") {
        win.bypass_change_detection().focused = true;
        match *n {
            85 => {
                t.map = Map::blank(48);
                t.map.colony.speed = 0;
                t.map.colony.minutes = 545.;
                let mut house = Object::at("Bakery", -3, -4, 0);
                house.z = -house.d;
                house.group = 1;
                let mut upper = house.clone();
                upper.level = 1;
                t.map.objects = vec![house, upper];
                t.grid = false;
                t.selected = None;
                t.yaw = 0.28;
                edit.auto = false;
                edit.focus = vec3(0., 1.3, 0.);
                edit.pitch = 0.58;
                edit.zoom = 12.;
                edit.target_zoom = 12.;
                t.cut = 99;
                t.revision += 1;
            }
            103 => {
                let at = t.map.objects[0].pos();
                t.map.cell(at).height = 5;
                t.revision += 1;
            }
            124 => {
                // Same camera, sun and footprint as the previous frame.
                t.cut = 0;
            }
            144 => {
                t.peel = None;
                t.cut = 99;
                let at = t.map.objects[0].pos();
                t.map.cell(at).height = 0;
                t.revision += 1;
            }
            171 => {
                eprintln!("ENTRANCE REPLAY PASSED");
                exit.complete();
            }
            _ => {}
        }
        if matches!(*n, 99 | 120 | 140 | 163) {
            c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("entrance{}.png", *n)));
        }
        return;
    }
    if *n >= 85 && let Some(dir) = std::env::var_os("HEARTH_SIGHT_TEST") {
        win.bypass_change_detection().focused = true;
        match *n {
            85 => {
                t.map = Map::blank(32);
                t.map.colony.speed = 0;
                t.map.colony.minutes = 740.;
                let mut house = Object::at("Cottage", -2, -4, 0);
                house.group = 1;
                t.map.objects.push(house);
                let mut actor = Object::at("Villager", 1, 4, 0);
                actor.species = Some(crate::town_species::Species::Goblin);
                let mut person = crate::town_colony::Person::new(&t.map, &actor, 0);
                person.heading = std::f32::consts::PI;
                actor.person = Some(Box::new(person));
                t.map.objects.push(actor);
                t.selected = Some(0);
                t.grid = false;
                t.yaw = 0.;
                t.revision += 1;
                edit.focus = Vec3::ZERO;
                edit.zoom = 13.;
                edit.target_zoom = 13.;
                edit.pitch = 0.85;
            }
            110 => {
                t.selected = Some(1);
                town_player::enter(&mut t, &mut edit);
                edit.target_zoom = 15.;
            }
            165 => {
                assert_eq!(t.cut_at(0), 99);
                edit.player.as_mut().unwrap().position.z = 0.85;
            }
            175..=192 => {
                let (cam,tr) = *view;
                if let Ok(pos) = cam.world_to_viewport(tr, vec3(1.5, 1.5, 0.)) {
                    win.set_cursor_position(Some(pos));
                }
            }
            197 => {
                assert_eq!(t.cut_at(0), 0);
                keys.press(KeyCode::Tab);
            }
            224 => {
                assert!(t.items_open);
                keys.release(KeyCode::Tab);
            }
            237 => {
                eprintln!("SIGHT REPLAY PASSED");
                exit.complete();
            }
            _ => {}
        }
        if matches!(*n, 106 | 160 | 193 | 229) {
            c.spawn(Screenshot::primary_window()).observe(save_to_disk(
                std::path::PathBuf::from(dir).join(format!("sight{}.png", *n))));
        }
        return;
    }
    if *n >= 85 && let Some(dir) = std::env::var_os("HEARTH_UNDEAD_TEST") {
        match *n {
            85 => {
                t.map = Map::blank(32);
                t.map.colony.speed = 0;
                t.map.colony.minutes = 1370.;
                t.map.colony.waves.enabled = true;
                for (x, night) in [(-2, 1), (0, 1), (2, 4)] {
                    let mut o = Object::at("Villager", x, 0, 0);
                    let mut p = crate::town_colony::Person::new(&t.map, &o, 0);
                    p.replay_undead(night);
                    p.heading = t.yaw;
                    o.person = Some(Box::new(p));
                    if x == 0 {
                        let bone = town_health::Bone {key: town_health::key(&o), part: 0};
                        town_health::melee_hit(&mut o, bone, Vec3::ZERO, 110.);
                        o.harvest = None;
                    }
                    t.map.objects.push(o);
                }
                t.revision += 1;
                t.selected = None;
                edit.focus = vec3(0.5, 0.7, 0.);
                edit.zoom = 6.;
                edit.target_zoom = 6.;
            }
            130..=144 => {
                let (cam,tr) = *view;
                if let Ok(pos) = cam.world_to_viewport(tr, vec3(-1.5, 1., 0.5)) {
                    win.set_cursor_position(Some(pos));
                }
            }
            213..=222 | 231..=234 | 244..=249 => {
                let (cam,tr) = *view;
                let x = if *n < 225 { -0.5 } else { 1.5 };
                let z = if *n < 225 { 0.5 } else { 2.5 };
                if let Ok(pos) = cam.world_to_viewport(tr, vec3(x, 1., z)) {
                    win.set_cursor_position(Some(pos));
                }
            }
            115 | 145 | 210 | 223 | 235 | 250 => {
                c.spawn(Screenshot::primary_window()).observe(save_to_disk(
                    std::path::PathBuf::from(dir).join(format!("undead{}.png", *n))));
            }
            120 => t.map.colony.minutes = 750.,
            155 => {
                win.set_cursor_position(Some(vec2(70., 70.)));
                t.map.objects.remove(1);
                for (o,(x,z)) in t.map.objects.iter_mut().zip([(-1,0),(1,2)]) {
                    o.x=x; o.z=z;
                    o.person.as_mut().unwrap().position=vec3(x as f32+0.5,0.,z as f32+0.5);
                }
                let mut player=Object::at("Villager",0,-1,0);
                let mut person=crate::town_colony::Person::new(&t.map,&player,0);
                let mut fighter=crate::Fighter::new(-1.);
                fighter.bag[25]=Some(inventory::SWORD);
                fighter.weapon=inventory::SWORD;
                person.equipment.sync(&fighter);
                player.person=Some(Box::new(person));
                t.map.objects.push(player);
                t.selected=Some(2);
                t.revision+=1;
                edit.zoom=10.;
                edit.target_zoom=10.;
            }
            160 => town_player::enter(&mut t, &mut edit),
            240 => t.map.objects[2].person.as_mut().unwrap().equipment.sync(&crate::Fighter::new(-1.)),
            265 => { exit.complete(); }

            _ => {}
        }
        return;
    }
    if *n>=85 && let Some(dir)=std::env::var_os("HEARTH_LOOT_TEST"){
        inventory_replay(*n,&session,&slots,&mut t,&mut edit,&mut mouse,&mut keys,&mut win,&mut c,&mut exit,std::path::Path::new(&dir));
        return;
    }
    if ((1670..=1806).contains(&*n) && *n % 2 == 0
        || (1828..=1975).contains(&*n) && *n % 3 == 0
        || (1990..=2050).contains(&*n) && *n % 2 == 0)
        && let Some(dir) = std::env::var_os("HEARTH_CAPTURE")
    {
        c.spawn(Screenshot::primary_window()).observe(save_to_disk(
            std::path::PathBuf::from(dir).join(format!("frame{}.png", *n)),
        ));
    }
    let project = |point: Vec3| view.0.world_to_viewport(view.1, point).unwrap();
    let pos = match *n {
        // Melee tracks the cursor until contact. Keep both swings on the live target.
        1670..=1752 => project(t.map.objects[1].person.as_ref().unwrap().position + Vec3::Y * 0.98),
        316..=323 | 2175..=2181 => project(vec3(0.5, 1.4, 0.)),
        799..=801 if !t.map.drops.is_empty() => project(Vec3::from_array(t.map.drops[0].at)),
        2082..=2130 | 2209..=2215 | 2268..=2275 => project(vec3(1.5, 1.78, 0.)),
        2502..=2572 => project(vec3(1.65, 0.83, 0.5)),
        2635..=2778 => project(vec3(1.5, 0.9, 0.5)),
        2805..=2813=>project(t.map.debris.iter().find(|d|d.wood()==Some("Plank")).expect("Axe splits log into individual planks").position()+Vec3::Y*0.055),
        2779..=2819 => project(vec3(1.98, 0.18, 0.5)),
        2573..=2634 => project(vec3(1.65, 0.19, 0.5)),
        2889..=2968 => vec2(965., 360.),
        2399..=2404 => project(t.map.colony.fauna.animals[0].position + Vec3::Y * 1.08),
        2415..=2434 => vec2(1238., 106.),
        2489..=2495 => vec2(1238., 250.),
        1359..=1363 => *arrow_cursor,
        1410..=1413 => {
            care_ui
                .iter()
                .find(|(_, _, d)| *d)
                .unwrap()
                .0
                .translation()
                .truncate()
                / win.scale_factor()
        }
        1414..=1418 => {
            let j = session.yard.f[0]
                .parts
                .iter()
                .zip(health::MAX)
                .position(|(a, b)| *a < b)
                .unwrap();
            care_ui
                .iter()
                .find(|(_, l, _)| l.is_some_and(|limb| limb.0 == j))
                .unwrap()
                .0
                .translation()
                .truncate()
                / win.scale_factor()
        }
        1509..=1519 => {
            let (cam, tr) = *view;
            let point = if *n <= 1512 {
                vec3(-0.5, LEVEL + 0.12, 1.5)
            } else if *n <= 1515 {
                vec3(1.5, LEVEL + 0.12, 3.5)
            } else {
                vec3(0.5, LEVEL + 0.15, 1.)
            };
            cam.world_to_viewport(tr, point).unwrap()
        }
        940..=1065 => {
            let (cam, tr) = *view;
            let point = if *n < 1004 {
                vec3(1.5, 0.96, 0.5)
            } else {
                vec3(-3.5, 0.24, 0.5)
            };
            cam.world_to_viewport(tr, point).unwrap()
        }
        810..=930 => {
            let (cam, tr) = *view;
            cam.world_to_viewport(tr, vec3(-0.5, 1.42, -0.91)).unwrap()
        }
        145..=149 => vec2(995., 547.),
        150..=156 => vec2(100., 115.),
        157..=161 => vec2(956., 347.),
        162..=166 => vec2(584., 253.),
        167..=172 => vec2(619., 278.),
        173..=200 => vec2(858., 248.),
        204..=214 => {
            let (cam, tr) = *view;
            let mut v = cam
                .world_to_viewport(tr, vec3(0.5, LEVEL + 0.33, 3.))
                .unwrap();
            if *n >= 211 {
                v.y -= 90.;
            }
            v
        }
        216..=219 => vec2(150., 226.),
        220..=224 => vec2(100., 345.),
        225..=227 => vec2(760., 400.),
        232..=240 => {
            let (cam, tr) = *view;
            let o = &t.map.objects[0];
            let pt = cam
                .world_to_viewport(tr, side_handle(&t.map, o, 0))
                .unwrap();
            vec2(
                pt.x,
                (pt.y - 36.).clamp(100., 570.) - if *n > 236 { 46. } else { 0. },
            )
        }
        243..=246 => vec2(859., 47.),
        247..=250 => vec2(801., 179.),
        251..=254 => vec2(720., 296.),
        255..=260 => vec2(584., 353.),
        261..=296 => vec2(330., 525.),
        136..=138 => vec2(842., 253.),
        139..=143 => vec2(907., 288.),
        56..=64 => vec2(460., 117.),
        30..=34 => vec2(1169., 47.),
        36..=40 => vec2(1111., 226.),
        42..=46 => vec2(1169., 47.),
        20..=24 => vec2(1050., 308.),
        65..=69 => vec2(47., 47.),
        85..=90 => vec2(273., 202.),
        91..=94 => vec2(455., 425.),
        95..=99 => vec2(890., 480.),
        _ => vec2(760., 390.),
    };
    win.bypass_change_detection().focused = true;
    win.bypass_change_detection().set_cursor_position(Some(pos));
    match *n {
        60 => {
            use bevy::input::keyboard::{Key,KeyboardInput};
            for ch in "cottage".chars(){
                typing.write(KeyboardInput{key_code:KeyCode::KeyC,logical_key:Key::Character(ch.to_string().into()),
                    text:Some(ch.to_string().into()),state:bevy::input::ButtonState::Pressed,
                    repeat:false,window:Entity::PLACEHOLDER});
            }
        }
        21 | 57 | 62 | 31 | 37 | 43 | 66 | 87 => mouse.press(MouseButton::Left),
        23 | 59 | 64 | 33 | 39 | 45 | 68 | 98 => mouse.release_all(),
        85 => {
            t.map = Map::blank(64);
            t.revision += 1;
        }
        94 => {
            assert!(t.map.objects.is_empty());
            assert!(
                edit.ghost
                    .as_ref()
                    .is_some_and(|(o, ok)| o.kind == "Cottage" && *ok)
            );
            assert!(edit.library_drag);
        }
        97 => {
            assert!(t.map.objects.is_empty());
            assert!(edit.ghost.is_some());
        }

        49 => {
            t.weather = [15, 0, 20];
        }
        41 | 55 | 61 | 78 | 96 | 125 | 145 | 154 | 158 | 161 | 165 | 170 | 198 | 208 | 215
        | 226 | 230 | 234 | 258 | 290 | 317 | 330 | 369 | 389 | 395 | 725 => {
            eprintln!(
                "town frame {} active {} tool {} cut {} objects {}",
                *n,
                t.active,
                t.tool,
                t.cut,
                t.map.objects.len()
            );
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("town{}.png", *n)));
        }
        81 => keys.press(KeyCode::Escape),
        84 => keys.release_all(),
        100 => {
            assert!(t.active);
            assert_eq!(t.tool, "Select");
            assert_eq!(t.map.objects.iter().filter(|o| home(o)).count(), 1);
            if std::env::args().any(|arg| arg == "--placement-review") {
                eprintln!("PLACEMENT REPLAY PASSED");
                exit.complete();
                return;
            }
            t.map = Map::village();
            t.selected = None;
            t.revision += 1;
            t.command = Some("Select".into());
        }
        103 => t.command = Some("Floor-".into()),
        110 => t.command = Some("Floor-".into()),
        117 => t.command = Some("Floor-".into()),
        130 => {
            t.command = Some("Auto".into());
        }
        131 => {
            t.selected = t.map.objects.iter().position(|o| o.kind == "Cottage");
            t.command = Some("Up".into());
        }
        133 => {
            assert_eq!(t.map.objects[t.selected.unwrap()].level, 1);
            t.command = Some("Width-".into());
        }
        135 => keys.release_all(),
        137 => mouse.press(MouseButton::Left),
        141 => mouse.release_all(),
        142 => {
            keys.release_all();
            t.command = Some("Roof".into());
        }
        143 => t.command = Some("Roof".into()),
        144 => {
            assert!(t.map.objects.iter().any(|o| !o.roofs.is_empty()));
        }

        146 => {
            t.map = Map::blank(64);
            t.revision += 1;
            t.selected = None;
            edit.section = None;
            edit.multi.clear();
        }
        147 => t.command = Some("Cottage".into()),
        148 => mouse.press(MouseButton::Left),
        149 => mouse.release_all(),
        150 => {
            assert!(t.map.objects.iter().any(|o| o.kind == "Cottage"));
            keys.press(KeyCode::AltLeft);
            keys.press(KeyCode::KeyR);
        }
        151 => keys.release_all(),
        152 => assert!(t.map.objects.iter().any(|o| home(o) && o.diagonal)),
        155 => {
            t.map = Map::blank(64);
            let i = t.map.place(Object::at("Cottage", 0, 0, 0)).unwrap();
            t.revision += 1;
            t.selected = Some(i);
            t.cut = 0;
            edit.corner = Some((i, ivec2(4, 3), 0));
            keys.press(KeyCode::KeyY);
        }
        156 | 160 => keys.release_all(),
        157 => assert_eq!(
            t.map.objects[t.selected.unwrap()].corner_at(ivec2(4, 3), 0),
            1
        ),
        159 => keys.press(KeyCode::KeyY),
        162 => {
            assert_eq!(
                t.map.objects[t.selected.unwrap()].corner_at(ivec2(4, 3), 0),
                2
            );
            edit.corner = None;
            t.cut = 99;
            t.map = Map::village();
            t.revision += 1;
            t.selected = None;
        }
        163 => mouse.press(MouseButton::Left),
        164 => mouse.release_all(),
        166 => assert_eq!(
            t.selected.map(|i| t.map.objects[i].kind.as_str()),
            Some("Casement")
        ),
        168 => mouse.press(MouseButton::Left),
        169 => mouse.release_all(),
        171 => assert_eq!(
            t.selected.map(|i| t.map.objects[i].kind.as_str()),
            Some("Door")
        ),
        173 => {
            t.selected = None;
            wheel.delta.y = 12.;
        }
        199 => {
            eprintln!("zoom {}, focus {}, floor {}", edit.zoom, edit.focus, t.cut);
            assert!(edit.zoom < 13.);
        }
        201 => {
            t.map = Map::blank(64);
            t.map.place(Object::at("Inn", -3, -3, 0)).unwrap();
            t.revision += 1;
            t.cut = 99;
            t.selected = None;
            edit.auto = false;
            edit.zoom = 14.;
            edit.target_zoom = 14.;
            edit.focus = vec3(0., 2.8, 0.);
            edit.anchor = Vec2::ZERO;
        }
        206 | 217 | 222 => mouse.press(MouseButton::Left),
        214 | 219 | 227 => mouse.release_all(),
        209 => {
            assert!(
                edit.wall
                    .is_some_and(|(i, _, side, _)| Some(i) == t.selected && side == 0)
            );
            let o = &t.map.objects[t.selected.unwrap()];
            assert!(
                home(o) && o.level == 1,
                "wall selected {:?} {}",
                o.kind,
                o.level
            );
        }
        216 => {
            assert_eq!(highest(&t) + 1, 4);
            t.map = Map::blank(64);
            t.revision += 1;
            t.selected = None;
            edit.wall = None;
            edit.multi.clear();
            edit.focus = Vec3::ZERO;
        }
        229 => {
            assert_eq!(t.tool, "Select");
            assert!(t.map.objects.iter().any(|o| o.kind == "Bedroom"));
            assert!(t.map.objects.iter().any(|o| o.kind == "Bed"));
        }
        231 => {
            t.selected = Some(0);
            let o = &t.map.objects[0];
            edit.wall = Some((0, side_anchor(o, 0), 0, 128));
        }
        235 | 244 | 248 | 252 | 256 => mouse.press(MouseButton::Left),
        239 | 246 | 250 | 254 | 259 => mouse.release_all(),
        241 => assert_eq!(highest(&t), 1, "side height handle must add one level"),
        260 => {
            assert_eq!(t.tool, "Paint");
            assert_eq!(t.paint_target, 4);
            assert!(t.palette > 0);
        }
        262 | 2977 => keys.press(KeyCode::Escape),
        265 => {
            t.map = Map::village();
            t.revision += 1;
            t.selected = None;
            t.cut = 99;
            edit.focus = vec3(0., 0.6, 0.);
            edit.zoom = 21.;
            edit.target_zoom = 21.;
            edit.auto = true;
            t.map.colony.minutes = 1320.;
        }
        300 => {
            t.map = Map::blank(32);
            t.map.colony.minutes = 1320.;
            t.map.place(Object::at("Cottage", -2, -4, 0)).unwrap();
            t.map.place(Object::at("Lamp", -2, 1, 0)).unwrap();
            t.selected = t.map.place(Object::at("Villager", 0, 0, 0));
            t.yaw = 0.;
            t.revision += 1;
            edit.focus = vec3(0., 1., 0.);
            edit.zoom = 11.;
            edit.target_zoom = 11.;
        }
        305 | 380 => keys.press(KeyCode::KeyK),
        307 | 321 | 365 | 382 => keys.release_all(),
        319 => {
            assert!(edit.player.is_some());
            keys.press(KeyCode::KeyE);
        }
        324 => {
            assert!(!edit.player.as_ref().unwrap().doors.is_empty());
            keys.press(KeyCode::KeyW);
        }
        372 => {
            let p = edit.player.as_ref().unwrap();
            assert!(
                p.position.z < -0.2,
                "Did not cross the threshold {:?}",
                p.position
            );
        }
        385 => {
            assert!(edit.player.is_none());
            assert!(
                t.map
                    .objects
                    .iter()
                    .any(|o| o.person.as_ref().is_some_and(|p| p.position.z < -0.2))
            );
        }
        391 => keys.press(KeyCode::KeyK),
        392 => {
            keys.release_all();
            *pack_position = edit.player.as_ref().unwrap().position;
            keys.press(KeyCode::Tab);
            keys.press(KeyCode::Digit1);
            keys.press(KeyCode::KeyS);
        }
        394 => t.map.colony.minutes = 540.,
        397 => {
            assert!(t.items_open);
            let i = edit.player.as_ref().unwrap().index;
            assert_eq!(
                t.map.objects[i].person.as_ref().unwrap().equipment.weapon,
                0
            );
            assert_eq!(edit.player.as_ref().unwrap().position, *pack_position);
            keys.release_all();
            keys.press(KeyCode::Escape);
        }
        399 => {
            assert!(edit.player.is_some() && !t.items_open);
            keys.release_all();
        }
        400 => keys.press(KeyCode::KeyK),
        402 => {
            assert!(edit.player.is_none() && !t.map.colony.open);
            keys.release_all();
        }
        264 => keys.release_all(),
        404 => {
            assert!(file(0).starts_with(std::env::temp_dir()));
            let mut atlas = crate::town_maps::Atlas::default();
            atlas.open(&mut t);
            atlas.names = ["Ferry".into(), "Hills".into()];
            play_map(&mut t, &mut edit, &atlas).unwrap();
            assert_eq!(t.map.name, "Hills");
            let saved = read(1).unwrap();
            assert_eq!(saved.name, "Ferry");
            assert!(
                saved
                    .objects
                    .iter()
                    .any(|v| v.person.as_ref().is_some_and(|p| p.position.z < 0.))
            );
            atlas.names[0] = "Hills".into();
            atlas.saved = Some(saved);
            play_map(&mut t, &mut edit, &atlas).unwrap();
            assert_eq!(t.map.name, "Ferry");
            assert_eq!(read(0).unwrap().slot, 1);
            assert_eq!(read(2).unwrap().name, "Hills");
            for slot in 0..=2 {
                std::fs::remove_file(file(slot)).unwrap();
            }
            std::fs::remove_dir(file(0).parent().unwrap()).unwrap();
        }
        408 => {
            t.map = Map::blank(32);
            t.map.place(Object::at("Inn", -3, -5, 0)).unwrap();
            t.map.objects.retain(|o| o.kind != "Bed" || o.level == 1);
            t.map.place(Object::at("Villager", 0, 2, 0)).unwrap();
            t.map.colony.minutes = 1321.;
            t.map.colony.speed = 3;
            t.revision += 1;
            t.cut = 1;
            edit.focus = vec3(0., 3., -2.);
            edit.auto = false;
            edit.zoom = 10.;
            edit.target_zoom = 10.;
        }
        410 => {
            t.selected = t.map.objects.iter().position(|o| o.person.is_some());
            keys.press(KeyCode::Tab);
        }
        412 => {
            assert!(t.items_open && !t.map.colony.open);
            keys.release_all();
            keys.press(KeyCode::Escape);
        }
        414 => {
            keys.release_all();
            assert!(!t.items_open);
        }
        724 => {
            let p = t
                .map
                .objects
                .iter()
                .find_map(|o| o.person.as_ref())
                .unwrap();
            let bed = p.sleeping_bed().expect("NPC should be asleep upstairs");
            assert_eq!(t.map.objects[bed].level, 1);
        }
        730 => {
            t.map = Map::blank(32);
            t.map.place(Object::at("Villager", -11, 1, 0)).unwrap();
            let mut lamp = Object::at("Lamp", -2, -1, 0);
            lamp.half = [true, true];
            t.map.place(lamp).unwrap();
            t.selected = Some(0);
            t.revision += 1;
            t.map.colony.minutes = 540.;
            t.yaw = 0.;
        }
        733 => {
            t.map.objects[0].person.as_mut().unwrap().position = vec3(-1.2482708, 0., 0.5);
            keys.press(KeyCode::KeyK);
        }
        735 => {
            keys.release_all();
            keys.press(KeyCode::Digit2);
            edit.zoom = 4.;
            edit.target_zoom = 4.;
        }
        737 => {
            keys.release_all();
            keys.press(KeyCode::KeyS);
        }
        742 => {
            keys.release_all();
            assert!(edit.player.as_ref().unwrap().position.z > 0.51);
        }
        743 | 755 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("town{}.png", *n)));
        }
        745 => {
            let gear = &t.map.objects[0].person.as_ref().unwrap().equipment;
            assert_eq!(gear.weapon, 1);
            pack_position.x = gear.ammo() as f32;
            mouse.press(MouseButton::Left);
        }
        760 => {
            assert!(edit.player.as_ref().unwrap().draw.is_some());
            mouse.release_all();
        }
        800 => {
            let gear = &t.map.objects[0].person.as_ref().unwrap().equipment;
            assert_eq!(gear.ammo() + 1, pack_position.x as u16);
            assert_eq!(t.map.drops.len(), 1);
            assert!(t.map.drops[0].embedded.is_some());
            keys.press(KeyCode::KeyE);
        }
        802 => {
            assert!(t.map.drops.is_empty());
            let gear = &t.map.objects[0].person.as_ref().unwrap().equipment;
            assert_eq!(gear.ammo(), pack_position.x as u16);
            keys.release_all();
            t.map.place(Object::at("Cottage", -3, -5, 0)).unwrap();
            // Aim at a visible closed door outside the two-tile cutaway.
            pack_position.z = edit.player.as_ref().unwrap().position.z;
            edit.player.as_mut().unwrap().position.z = 1.5;
            t.revision += 1;
            edit.zoom = 7.;
            edit.target_zoom = 7.;
        }
        812 => mouse.press(MouseButton::Left),
        890 => {
            assert_eq!(edit.player.as_ref().unwrap().draw, Some(1.));
            mouse.release_all();
        }
        925 => {
            let impact = &t.map.drops[0];
            eprintln!("Wall impact {:?} {:?}", impact.at, impact.embedded);
            assert!(impact.at[1] > 1.1 && impact.at[1] < 1.8);
            assert!((impact.at[2] + 1.).abs() < 0.3);
            let pose = impact.embedded.unwrap();
            assert!(pose[2] < -0.65 && (pose[3] - 0.03).abs() < 0.001);
            let saved = serde_json::to_vec(&t.map).unwrap();
            assert_eq!(
                serde_json::from_slice::<Map>(&saved).unwrap().drops,
                t.map.drops
            );
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("town925.png"));
        }
        932 => {
            edit.player.as_mut().unwrap().position.z = pack_position.z;
            t.map.objects.truncate(1);
            t.map.drops.clear();
            t.map.colony.speed = 0;
            t.map.place(Object::at("Villager", 1, 0, 0)).unwrap();
            t.map.place(Object::at("Hare", -4, 0, 0)).unwrap();
            t.revision += 1;
        }
        944 | 1006 => mouse.press(MouseButton::Left),
        984 | 1046 => mouse.release_all(),
        1003 => {
            assert!(t.map.objects[1].hp() < 100, "villager shot missed");
            assert!(t.map.objects[1].injuries.as_ref().unwrap().blood < 100.);
        }
        1069 => {
            assert!(t.map.objects[2].hp() < 45, "hare shot missed");
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("town1069.png"));
        }
        1072 => {
            t.weather = [12, 100, -5];
            t.revision += 1;
            keys.press(KeyCode::KeyW);
        }
        1134 => {
            keys.release_all();
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("town1134.png"));
        }
        1136 => {
            t.weather = [25, 100, 12];
            for x in 1..=7 {
                for z in -14..=14 {
                    t.map.cell(ivec2(x, z)).kind = "Water".into();
                }
            }
            t.revision += 1;
            keys.press(KeyCode::KeyD);
        }
        1255 => {
            assert!(edit.player.as_ref().unwrap().swim > 0.5);
            keys.release_all();
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("town1255.png"));
        }
        1280 => {
            edit.zoom = 15.;
            edit.target_zoom = 15.;
        }
        1325 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("town1325.png"));
        }
        1342 => keys.press(KeyCode::KeyK),
        1345 => {
            keys.release_all();
            t.selected = Some(1);
            keys.press(KeyCode::Tab);
        }
        1347 => {
            keys.release_all();
            keys.press(KeyCode::KeyH);
        }
        1349 => keys.release_all(),
        1358 => {
            assert!(session.yard.inventory && session.yard.health_tab);
            *arrow_cursor = portrait
                .sample_arrow
                .expect("arrow visible on health portrait")
                .1;
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("town1358.png"));
        }
        1360 | 1411 => mouse.press(MouseButton::Left),
        1362 | 1416 => mouse.release_all(),
        1409 => {
            assert_eq!(session.yard.f[0].arrows, 13);
            assert!(session.yard.f[0].loss > 0.);
        }
        1498 => {
            assert_eq!(session.yard.f[0].bandages, 7);
            assert_eq!(session.yard.f[0].loss, 0.);
            assert!(session.yard.f[0].hp >= 75);
            keys.press(KeyCode::Escape);
        }
        1501 => keys.release_all(),
        1507 => {
            keys.release_all();
            t.selected = None;
            edit.multi.clear();
            edit.wall = None;
            edit.section = None;
            t.map = Map::blank(48);
            t.map.place(Object::at("Tower", -1, -2, 0)).unwrap();
            t.command = Some("Balcony".into());
            t.cut = 1;
            edit.auto = false;
            edit.zoom = 13.;
            edit.target_zoom = 13.;
            edit.focus = vec3(0., 4., 0.);
            t.yaw = 0.62;
            t.weather = [0, 0, 20];
            t.revision += 1;
        }
        1511 | 1517 => mouse.press(MouseButton::Left),
        1514 | 1518 => mouse.release_all(),
        1515 => {
            assert_eq!(
                t.map
                    .objects
                    .iter()
                    .filter(|b| b.kind == "Floor" && b.level == 1)
                    .count(),
                9
            );
            t.command = Some("Open wall".into());
        }
        1519 => {
            assert!(
                t.map
                    .objects
                    .iter()
                    .any(|b| b.kind == "Gap" && b.level == 1 && b.pos() == ivec2(0, 0))
            );
            t.tool = "Select".into();
            t.cut = 99;
            t.revision += 1;
        }
        1522 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("town1522.png"));
        }
        1525 => {
            t.map.colony.speed = 0;
            t.map.colony.minutes = 450.;
        }
        1550 => t.map.colony.minutes = 720.,
        1575 => t.map.colony.minutes = 1005.,
        1600 => t.map.colony.minutes = 1390.,
        1545 | 1570 | 1595 | 1635 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("cycle{}.png", *n)));
        }
        2978 => {
            keys.release_all();
            keys.press(KeyCode::KeyT);
        }
        2981 => keys.release_all(),
        1640 => {
            keys.release_all();
            t.map = Map::blank(32);
            t.map.colony.speed = 0;
            t.grid = false;
            t.map.colony.minutes = 740.;
            t.weather = [0, 0, 18];
            for (kind, x, z) in [
                ("Villager", 0, 0),
                ("Villager", 0, 1),
                ("Pine", -6, -3),
                ("Maple", 3, 1),
                ("Rock", 2, 1),
                ("Bush", -4, -2),
                ("Maple", -3, 0),
                ("Rock", -2, 0),
                ("Flowers", 1, 1),
                ("Fir", 4, -1),
                ("Fir", 5, 1),
            ] {
                t.map.place(Object::at(kind, x, z, 0)).unwrap();
            }
            for x in -10..11 {
                let bank = if x < -3 || x > 4 {
                    3
                } else if x == -2 || x == -1 {
                    1
                } else {
                    2
                };
                for z in bank..10 {
                    t.map.cell(ivec2(x, z)).kind = "Water".into();
                }
            }
            t.selected = None;
            t.revision += 1;
            t.tool = "Select".into();
            t.yaw = 0.;
            edit.focus = vec3(0., 0.22, 2.7);
            edit.pitch = 0.65;
            edit.target_zoom = 8.;
            edit.zoom = 8.;
        }
        1657 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("lake.png"));
        }
        1659 => {
            // Keep the lake shot framed by trees, then clear the foreground
            // for the side view of the glove and weapon.
            t.map.objects.retain(|o| o.x >= 0);
            t.revision += 1;
        }
        1660 => {
            t.selected = Some(0);
            keys.press(KeyCode::KeyK);
        }
        1662 => {
            keys.release_all();
            edit.player.as_mut().unwrap().heading = 0.;
            t.yaw = -1.39;
            t.map.objects[1].person.as_mut().unwrap().position.z = 1.91;
            let mut f = town_health::fighter(&t.map.objects[0]);
            f.wear(31);
            t.map.objects[0].person.as_mut().unwrap().equipment.sync(&f);
            edit.pitch = 0.36;
            edit.target_zoom = 4.;
            edit.zoom = 4.;
            keys.press(KeyCode::Digit1);
        }
        1675 | 1720 => {
            keys.release_all();
            keys.press(KeyCode::KeyJ);
        }
        1677 | 1722 | 1710 | 1765 => keys.release_all(),
        1671 | 1684 | 1691 | 1695 | 1716 | 1727 | 1733 | 1736 | 1769 | 1785 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("motion{}.png", *n)));
        }
        1708 => {
            assert_eq!(session.yard.f[0].weapon, 0);
            assert_eq!(t.map.objects[1].hp(), 74, "one axe strike");
            pack_position.x = t.map.objects[1].hp() as f32;
            keys.press(KeyCode::Digit3);
        }
        1752 => {
            assert_eq!(session.yard.f[0].weapon, inventory::SWORD);
            assert!(
                (t.map.objects[1].hp() as f32) == pack_position.x - 22.,
                "sword missed"
            );
        }
        1763 => keys.press(KeyCode::Space),
        1808 => keys.press(KeyCode::KeyK),
        1811 => {
            edit.focus = vec3(0., 0., 4.6);
            edit.zoom = 5.5;
            edit.target_zoom = 5.5;
            edit.pitch = 1.08;
            t.yaw = 0.;
            t.selected = None;
        }
        1814 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("lakebed.png"));
        }
        1810 => keys.release_all(),
        1818 => {
            t.map = Map::blank(32);
            t.map.colony.speed = 0;
            t.map.colony.minutes = 670.;
            t.selected = t.map.place(Object::at("Villager", 0, 0, 0));
            for x in -9..10 {
                for z in 1..12 {
                    t.map.cell(ivec2(x, z)).kind = "Water".into();
                }
            }
            t.yaw = 0.;
            t.revision += 1;
        }
        1821 | 1986 | 2066 => keys.press(KeyCode::KeyK),
        1824 => {
            keys.release_all();
            t.yaw = std::f32::consts::PI;
            edit.pitch = 1.12;
            edit.zoom = 6.;
            edit.target_zoom = 6.;
        }
        1850 => {
            keys.press(KeyCode::KeyW);
            keys.press(KeyCode::Space);
        }
        1892 => keys.release_all(),
        1900 => assert!(edit.player.as_ref().unwrap().swim > 0.3),
        1976 | 2056 | 2341 => keys.press(KeyCode::KeyK),
        1978 | 2058 | 2343 => keys.release_all(),
        1980 => {
            t.yaw = 0.;
            t.map = Map::blank(32);
            t.map.colony.speed = 0;
            t.map.colony.minutes = 660.;
            t.selected = t.map.place(Object::at("Villager", 0, 0, 0));
            t.map.place(Object::at("Crate", 1, 0, 0)).unwrap();
            t.revision += 1;
        }
        1988 => {
            keys.release_all();
            edit.zoom = 4.;
            edit.target_zoom = 4.;
            edit.pitch = 0.42;
        }
        1992 => {
            keys.press(KeyCode::KeyD);
            keys.press(KeyCode::Space);
        }
        2021 => keys.release_all(),
        2048 => assert!(edit.player.as_ref().unwrap().position.y > 0.7),
        2060 => {
            t.map = Map::blank(32);
            t.map.colony.speed = 0;
            t.map.colony.minutes = 690.;
            t.map.place(Object::at("Cottage", -2, -4, 0)).unwrap();
            // A closed casement must look closed and block the first shot.
            let mut casement = Object::at("Casement", 1, -1, 0);
            casement.group = t.map.objects[0].group;
            t.map.objects.push(casement);
            t.selected = t.map.place(Object::at("Villager", 1, 0, 0));
            t.revision += 1;
        }
        2069 => {
            keys.release_all();
            keys.press(KeyCode::Digit1);
            edit.player.as_mut().unwrap().heading = std::f32::consts::PI;
            edit.zoom = 5.;
            edit.target_zoom = 5.;
            edit.pitch = 0.5;
        }
        2072 | 2096 | 2159 | 2190 => {
            let a = edit.player.as_mut().unwrap();
            let x = a.position.x;
            if *n == 2096 {
                assert!(
                    t.map.drops.last().unwrap().embedded.is_none(),
                    "arrow left floating in open pane at {:?}",
                    t.map.drops.last().unwrap().at
                );
                assert_eq!(t.map.objects[0].windows.first().map(|v| v.2), Some(1));
            }
            a.replay_arrow(&t.map, vec3(x, 1.23, -2.6));
        }
        2076 => keys.press(KeyCode::KeyE),
        2077 => keys.release_all(),
        2080 => assert!(
            t.map.objects[0].windows.is_empty(),
            "E away from the window opened it"
        ),
        2086 => {
            assert!(
                t.map.drops.last().unwrap().at[2] > -0.3,
                "closed pane passed arrow"
            );
            assert!(edit.player.as_ref().unwrap().has_target());
            keys.press(KeyCode::KeyE);
        }
        2088 | 2113 | 2126 | 2179 => keys.release_all(),
        2109 => {
            assert!(
                t.map.drops.last().unwrap().at[2] < -1.,
                "open pane blocked arrow"
            );
            keys.press(KeyCode::KeyE);
        }
        2119 => keys.press(KeyCode::KeyE),
        2121 => wheel.delta.y = -64.,
        2084 | 2094 | 2124 | 2156 | 2204 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("aperture{}.png", *n)));
        }
        2157 => assert!(
            t.map.objects[0].windows.iter().any(|w| w.2 == 2),
            "break failed"
        ),
        2173 => {
            assert!(
                t.map.drops.last().unwrap().at[2] < -1.,
                "broken pane blocked arrow"
            );
            edit.player.as_mut().unwrap().position.x = 0.5;
        }
        2177 => keys.press(KeyCode::KeyE),
        2206 => assert!(
            t.map.drops.last().unwrap().at[2] < -1.,
            "open door blocked arrow"
        ),
        2208 => {
            let a = edit.player.as_mut().unwrap();
            a.position.x = 1.5;
            edit.pitch = 0.42;
            t.yaw = 0.42;
            edit.zoom = 4.;
            edit.target_zoom = 4.;
        }
        2212 | 2271 => keys.press(KeyCode::KeyE),
        2214 | 2273 => keys.release_all(),
        2269 => assert!(edit.player.as_ref().unwrap().position.z < -0.5, "vault in"),
        2330 => assert!(edit.player.as_ref().unwrap().position.z > 0.5, "vault out"),
        2215..=2268 | 2274..=2328 if *n % 3 == 0 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("vault{}.png", *n)));
        }
        2331 => {
            t.selected = t.map.objects.iter().position(|o| o.kind == "Casement");
            command(&mut t, &mut edit, "WindowClosed");
            assert!(t.map.objects[0].windows.is_empty());
            let a = edit.player.as_mut().unwrap();
            a.position = vec3(1.5, 0.12, -0.72);
            a.heading = 0.;
            t.yaw = std::f32::consts::PI;
            edit.focus = a.position + Vec3::Y * 0.85;
        }
        2339 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("pane-interior.png"));
        }
        2346 => {
            t.map = Map::blank(32);
            for (kind, x, z) in [
                ("Villager", 0, 0),
                ("Villager", -4, 0),
                ("Bench", -4, 2),
                ("Well", 7, 0),
                ("Bush", -2, -1),
                ("Cottage", -6, -6),
                ("Tree", 5, -4),
                ("Crate", 5, 0),
                ("Cabinet", -2, -2),
                ("Closet", -4, -2),
            ] {
                t.map.place(Object::at(kind, x, z, 0));
            }
            crate::town_colony::sow_zone(&mut t.map, &[ivec2(-5, 1), ivec2(-6, 1), ivec2(-7, 1)]);
            t.map.colony.open = true;
            t.map.colony.minutes = 610.;
            t.selected = Some(0);
            t.yaw = 0.38;
            edit.focus = vec3(0., 0.7, 1.6);
            edit.zoom = 8.5;
            edit.target_zoom = 8.5;
            edit.pitch = 0.46;
            t.grid = false;
            t.revision += 1;
        }
        2364 | 2378 | 2392 => {
            assert!(!t.map.colony.fauna.animals.is_empty());
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("settlement{}.png", *n)));
        }
        2366 => t.map.colony.duties = true,
        2380 => {
            t.selected = t.map.objects.iter().position(|o| o.kind == "Crate");
            crate::town_storage::toggle(&mut t);
        }
        2394 => {
            // Storage now opens Items. Clear the actual modal before takeover.
            if t.items_open { t.command = Some("Items".into()); }
            t.map.colony.storage.open = false;
            t.map.colony.open = false;
        }
        2396 => {
            assert!(!t.items_open, "Items blocked horse interaction");
            t.selected = Some(0);
            t.map.objects[0].person.as_mut().unwrap().replay_thirst();
            t.map.colony.stock[0] = 8;
            for _ in 0..2 {
                crate::town_storage::boxes(&mut t.map, 0, true);
            }
            crate::town_storage::boxes(&mut t.map, 1, true);
            t.map.colony.fauna.animals[0].saddle_wear = Some(0);
            town_player::enter(&mut t, &mut edit);
            let pos = t.map.colony.fauna.animals[0].position;
            edit.player.as_mut().unwrap().position = pos + Vec3::X;
            edit.zoom = 7.5;
            edit.target_zoom = 7.5;
            edit.pitch = 0.42;
            t.yaw = 1.44;
        }
        2398 | 2400 => keys.press(KeyCode::Backslash),
        2401 => {
            keys.release_all();
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("mount-menu.png"));
        }
        2399 | 2403 | 2435 | 2440 | 2444 | 2485 => keys.release_all(),
        2402 => {
            let a = edit.player.as_ref().unwrap();
            assert!(
                a.use_label(0).contains("Mount horse"),
                "Horse target unavailable: {}",
                a.use_label(0)
            );
            keys.press(KeyCode::KeyE)
        }
        2439 => keys.press(KeyCode::BracketRight),
        2405 => {
            assert!(crate::town_fauna::mounted(&t.map, 0));
            assert!(!t.items_open);
            assert!(t.map.colony.fauna.animals[0].hitched);
            assert_eq!(
                t.map
                    .colony
                    .fauna
                    .carts
                    .iter()
                    .filter(|c| crate::town_fauna::riding_cart(&t.map, 0, c))
                    .count(),
                2
            );
            keys.press(KeyCode::KeyD);
        }
        2418 => keys.press(KeyCode::ShiftLeft),
        2429 | 2474 => {
            assert!(crate::town_fauna::mounted(&t.map, 0));
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("team{}.png", *n)));
        }
        2443 => {
            assert!(!crate::town_fauna::mounted(&t.map, 0));
            keys.press(KeyCode::ShiftLeft);
            keys.press(KeyCode::BracketRight);
        }
        2446 => {
            assert!(crate::town_fauna::cart_seated(&t.map, 0));
            assert_eq!(
                t.map
                    .colony
                    .fauna
                    .carts
                    .iter()
                    .filter(|c| crate::town_fauna::riding_cart(&t.map, 0, c))
                    .count(),
                2
            );
            keys.press(KeyCode::KeyD);
        }
        2487 => town_player::leave(&mut t, &mut edit),
        2489 => {
            t.selected = Some(0);
            t.map.objects[0].person.as_mut().unwrap().replay_thirst();
        }
        2491 => mouse.press(MouseButton::Left),
        2492 => {
            mouse.release_all();
            assert_eq!(
                t.notice, "Resting",
                "Click on the fourth moodle should request sleep"
            );
        }
        2497 => {
            t.map = Map::blank(48);
            t.map.colony.speed = 0;
            t.map.colony.minutes = 720.;
            t.selected = t.map.place(Object::at("Villager", 0, 0, 0));
            t.map.place(Object::at("Outhouse", -2, -2, 0));
            t.map.place(Object::at("Maple", 4, -3, 0));
            crate::town_fauna::tick(&mut t.map, 0.01);
            let f = &mut t.map.colony.fauna;
            f.animals
                .retain(|a| a.kind == crate::town_fauna::Kind::Deer);
            f.animals.truncate(1);
            f.animals[0].position = vec3(1.65, 0., 0.5);
            f.animals[0].heading = 0.;
            f.carts.clear();
            f.troughs.clear();
            t.revision += 1;
            t.yaw = 0.;
            edit.pitch = 0.48;
            edit.zoom = 6.5;
            edit.target_zoom = 6.5;
        }
        2499 => town_player::enter(&mut t, &mut edit),
        2503 => keys.press(KeyCode::Digit1),
        2504 => {
            keys.release_all();
            mouse.press(MouseButton::Right);
        }
        2513 => {
            let p = edit.player.as_ref().unwrap();
            assert!(p.guard > 0.7 && !p.has_target(), "Guard or deer prompt");
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("guard.png"));
        }
        2514 => mouse.release_all(),
        2516 => mouse.press(MouseButton::Left),
        2537 => {
            assert!(
                t.map.colony.fauna.animals[0].wounds > 0.,
                "Expected an axe wound"
            );
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("animal-hit.png"));
        }
        2568 => {
            mouse.release_all();
            assert!(t.map.colony.fauna.animals.is_empty());
        }
        2583 => {
            assert!(
                edit.player
                    .as_ref()
                    .unwrap()
                    .use_label(0)
                    .contains("Pick up deer")
            );
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("carcass.png"));
        }
        2584 => {
            // Whole deer weigh 13 kg. Test pickup with empty pockets, then
            // replay the same encounter without pickup for the decay branch.
            *before_carcass = Some(t.map.clone());
            let mut f = town_health::fighter(&t.map.objects[0]);
            f.wear(31);
            for i in 0..20 { let _ = f.take_slot(i); }
            t.map.objects[0].person.as_mut().unwrap().equipment.sync(&f);
            keys.press(KeyCode::KeyE);
        }
        2585 => keys.release_all(),
        2592 => {
            assert!(t.map.debris.is_empty());
            assert!(town_health::fighter(&t.map.objects[0]).bag.contains(&Some(inventory::DEER)));
            t.map = before_carcass.take().unwrap();
            t.revision += 1;
            assert_eq!(t.map.debris.len(), 1);
            crate::town_harvest::advance(&mut t.map, 2. * crate::town_colony::DAY_SECONDS + 1.);
        }
        2597 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("skeleton.png"));
        }
        2600 => mouse.press(MouseButton::Left),
        2622 => mouse.release_all(),
        2624 => {
            assert!(
                edit.player
                    .as_ref()
                    .unwrap()
                    .use_label(0)
                    .contains("bone pieces")
            );
            keys.press(KeyCode::KeyE);
        }
        2625 => keys.release_all(),
        2633 => {
            assert_eq!(t.map.objects[0].person.as_ref().unwrap().equipment.bones, 3);
            assert!(t.map.debris.is_empty());
            t.map.objects.push(Object::at("Tree", 1, 0, 0));
            t.revision += 1;
            t.map.colony.speed = 1;
        }
        2638 => mouse.press(MouseButton::Left),
        2723 => mouse.release_all(),
        2754 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("timber.png"));
        }
        2782 => {
            assert_eq!(t.map.debris.len(), 2, "Felling should yield logs");
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("logs.png"));
            mouse.press(MouseButton::Left);
        }
        2804 => mouse.release_all(),
        2808 => {
            assert!(
                edit.player
                    .as_ref()
                    .unwrap()
                    .use_label(0)
                    .contains("plank")
            );
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("boards.png"));
        }
        2809 => keys.press(KeyCode::KeyE),
        2810 => keys.release_all(),
        2813 => {
            assert_eq!(t.map.objects[0].person.as_ref().unwrap().equipment.wood[1],1);
            assert_eq!(t.map.debris.iter().filter(|d|d.wood()==Some("Stick")).count(),2);
        }
        2820 => town_player::leave(&mut t, &mut edit),
        2824 => {
            t.map = Map::blank(48);
            t.map.colony.minutes = 720.;
            t.map.colony.speed = 0;
            t.selected = t.map.place(Object::at("Villager", 0, 0, 0));
            crate::town_fauna::tick(&mut t.map, 0.01);
            use crate::town_fauna::wagon::trigger;
            trigger(&mut t.map, 0, true, "Build covered wagon");
            trigger(&mut t.map, 0, true, "Fit iron wheels");
            assert_eq!(
                trigger(&mut t.map, 0, true, "Hitch two horses"),
                Some("Two horses hitched")
            );
            edit.focus = t.map.colony.fauna.carts[0].position + vec3(0., 0.8, 1.);
            edit.zoom = 10.;
            edit.target_zoom = 10.;
            edit.pitch = 0.51;
            t.yaw = 1.04;
            t.revision += 1;
            t.selected = None;
        }
        2882 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("covered-wagon.png"));
        }
        2885 => {
            t.map = Map::blank(48);
            t.map.colony.speed = 0;
            t.map.colony.minutes = 720.;
            t.selected = t.map.place(Object::at("Villager", 0, 0, 0));
            t.map.place(Object::at("Tree", -4, -3, 0));
            t.map.place(Object::at("Fence", 2, -3, 0));
            t.revision += 1;
            t.yaw = 0.;
            edit.pitch = 0.52;
            edit.zoom = 6.5;
            edit.target_zoom = 6.5;
        }
        2888 => town_player::enter(&mut t, &mut edit),
        2895 => {
            keys.press(KeyCode::KeyA);
            keys.press(KeyCode::ShiftLeft);
        }
        2916 => {
            let p = edit.player.as_ref().unwrap();
            assert!(
                p.speed > 2. && p.heading.sin() < -0.95,
                "Sprinting left must override pointer on right"
            );
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("facing-run.png"));
            mouse.press(MouseButton::Right);
        }
        2923 => {
            let p = edit.player.as_ref().unwrap();
            assert!(
                p.guard > 0. && p.heading.sin() > 0.95,
                "Blocking must interrupt sprint and face the cursor on the right"
            );
            mouse.release_all();
            keys.release_all();
        }
        2956 => {
            let p = edit.player.as_ref().unwrap();
            assert!(
                p.speed < 0.06 && p.heading.sin() > 0.95,
                "Idle must resume cursor facing"
            );
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk("facing-idle.png"));
        }
        2959 => keys.press(KeyCode::KeyZ),
        2960 => keys.release_all(),
        2962 => {
            assert!(t.map.colony.open);
            keys.press(KeyCode::KeyZ);
        }
        2963 => keys.release_all(),
        2966 => {
            assert!(!t.map.colony.open);
            town_player::leave(&mut t, &mut edit);
        }
        3002 => {
            assert!(!t.active);
            exit.complete();
        }
        _ => (),
    }
}

#[cfg(test)]
mod editor_checks {
    use super::*;
    #[test]
    fn villagers_use_the_current_floor_and_ignore_click_jitter() {
        let mut t = Town { map: Map::blank(32), cut: 0, ..default() };
        let mut o = Object::at("Villager", -6, 0, 0);
        let mut person = crate::town_colony::Person::new(&t.map, &o, 0);
        person.position = vec3(0.5, 2., 0.5);
        o.person = Some(Box::new(person));
        assert_eq!(t.map.live_level(&o), 0);
        let mut floor = Object::at("Floor", 0, 0, 0);
        floor.level = 1;
        t.map.objects.push(floor);
        o.person.as_mut().unwrap().position.y = LEVEL + 0.12;
        assert_eq!(t.map.live_level(&o), 1);
        assert_eq!(villager_marker(&t, &o), None);
        t.cut = 1;
        assert_eq!(villager_marker(&t, &o).unwrap().xz(), vec2(0.5, 0.5));
        t.map.objects.clear();
        t.map.objects.push(o);
        let d = Drag {
            initial_cut: 0, steps: 0, cursor_y: 0., anchor: IVec2::ZERO, span: 1,
            before: t.map.clone(), grab: vec2(0.999, 0.5), start: IVec2::ZERO,
            indices: vec![0], edge: None, height: 0., copy: false,
        };
        let mut e = Edit::default();
        drag(&mut t, &mut e, &d, Ray3d::new(vec3(1.001, 10., 0.5), Dir3::NEG_Y), false);
        assert_eq!(t.map.objects[0].x, -6);
    }

    #[test]
    fn alt_drag_moves_props_in_half_steps_and_saves_negative_coordinates() {
        let mut t = Town {
            map: Map::blank(48),
            ..default()
        };
        t.map.objects.push(Object::at("Crate", 0, 0, 0));
        let mut e = Edit::default();
        let d = Drag {
            initial_cut: t.cut,
            steps: 0,
            cursor_y: 0.,
            anchor: IVec2::ZERO,
            span: 1,
            before: t.map.clone(),
            grab: Vec2::splat(0.5),
            start: IVec2::ZERO,
            indices: vec![0],
            edge: None,
            height: 0.,
            copy: false,
        };
        let ray = Ray3d::new(vec3(0., 10., 1.), Dir3::NEG_Y);
        drag(&mut t, &mut e, &d, ray, true);
        let saved: Object =
            serde_json::from_str(&serde_json::to_string(&t.map.objects[0]).unwrap()).unwrap();
        assert_eq!(saved.center().xz(), vec2(0., 1.));
        assert_eq!(bounds(&t.map, &saved, 99).0.xz(), vec2(-0.5, 0.5));
        drag(&mut t, &mut e, &d, ray, false);
        assert_eq!(t.map.objects[0].center().xz(), vec2(0.5, 1.5));
    }

    #[test]
    fn border_door_has_one_opening_and_no_automatic_window_in_its_span() {
        let mut m = Map::blank(32);
        let mut b = Object::at("Cottage", 0, 0, 0);
        b.group = 1;
        let mut door = Object::at("Door", 0, 0, 0);
        snap(&mut door, &b, vec3(3., 1., 4.), true);
        m.objects.push(b.clone());
        m.objects.push(door);
        let mut openings = Vec::new();
        town_buildings::barriers(&m, &b, |p, side, _, kind| {
            if side == 0 && (2..=3).contains(&p.x) {
                openings.push((p.x, kind.to_string()));
            }
        });
        openings.sort();
        assert_eq!(
            openings,
            [(2, "Door".to_string()), (3, "HalfWall".to_string())]
        );
        assert!(
            !town_buildings::automatic(&m)
                .iter()
                .any(|o| o.kind == "HalfWall" || o.yaw == 0 && (2..=3).contains(&o.x))
        );
    }

    #[test]
    fn selection_rings_follow_the_footprint_at_floor_height() {
        let lo = vec3(1.5, 2., -3.);
        for (kind, height) in [("Rock", 1.), ("Villager", 1.79)] {
            let o = Object::at(kind, 1, -3, 0);
            assert_eq!(
                selection_ring(&o, lo, lo + vec3(1., height, 1.)),
                Some((vec3(2., 2.025, -2.5), 0.5))
            );
        }
        for kind in ["Room", "Wall", "Floor", "Door"] {
            assert!(selection_ring(&Object::at(kind, 0, 0, 0), lo, lo + Vec3::ONE).is_none());
        }
    }

    #[test]
    fn building_selection_outlines_ground_footprint_once() {
        let mut map = Map::blank(32);
        let base = map.place(Object::at("Cottage", 0, 0, 0)).unwrap();
        let upper = change_floor(&mut map, base, "Up").unwrap();
        let attachment = map.objects.iter().position(|o| !home(o) && o.group == map.objects[base].group).unwrap();
        assert_eq!(selection_outlines(&map, vec![upper, attachment, base]), vec![base]);
        assert_eq!(footprint_edges(&map.objects[base]).count(), 18);

        let mut notched = map.objects[base].clone();
        assert!(shape(&mut notched, &Cells::from([IVec2::ZERO, IVec2::X, IVec2::Y])));
        let edges: Vec<_> = footprint_edges(&notched).collect();
        assert_eq!(edges.len(), 8);
        assert!(edges.contains(&(Vec2::ONE, vec2(2., 1.))));
    }

    #[test]
    fn building_drag_preview_matches_release_and_rejects_overlap() {
        let mut map = Map::blank(48);
        let base = map.place(Object::at("Tower", 0, 0, 0)).unwrap();
        let blocker = map.place(Object::at("Room", 11, 0, 0)).unwrap();
        let mut town = Town { map, selected: Some(base), ..default() };
        let mut edit = Edit::default();
        let d = Drag {
            before: town.map.clone(),
            indices: objs(&town, &edit),
            edge: None,
            grab: Vec2::splat(0.5),
            start: IVec2::ZERO,
            anchor: IVec2::ZERO,
            height: 0.,
            cursor_y: 0.,
            initial_cut: 99,
            steps: 0,
            span: 1,
            copy: false,
        };
        let ray = |x| Ray3d::new(vec3(x, 10., 0.5), Dir3::NEG_Y);
        assert!(d.moving_buildings());
        assert!(d.building_destination(ray(0.5)).is_none());
        let (_, _, allowed) = d.building_destination(ray(11.5)).unwrap();
        assert!(!allowed);
        drag(&mut town, &mut edit, &d, ray(11.5), false);
        assert!(town.map == d.before);

        let (preview, ids, allowed) = d.building_destination(ray(5.5)).unwrap();
        assert!(allowed);
        assert!(town.map == d.before);
        assert_eq!(selection_outlines(&preview, ids), vec![base]);
        drag(&mut town, &mut edit, &d, ray(5.5), false);
        assert!(town.map == preview);
        assert_eq!(town.map.objects[base].x, 5);
        assert_eq!(town.map.objects[blocker].x, 11);
    }

    #[test]
    fn fixture_half_steps_stay_along_wall_and_stop_at_corners() {
        let mut b = Object::at("Room", 0, 0, 0);
        b.w = 5;
        b.d = 5;
        for kind in ["Door", "Window", "Casement", "Opening", "Curtains"] {
            let mut o = Object::at(kind, 0, 0, 0);
            for point in [
                vec3(2., 1., 0.),
                vec3(5., 1., 2.),
                vec3(2., 1., 5.),
                vec3(0., 1., 2.),
            ] {
                snap(&mut o, &b, point, true);
                assert_eq!(
                    (o.center().xz() + DIRS[o.yaw as usize].as_vec2() * 0.5),
                    point.xz()
                );
                snap(&mut o, &b, point, false);
                assert_eq!(o.half, [false; 2]);
            }
            snap(&mut o, &b, vec3(0.05, 1., 0.), true);
            assert_eq!(o.half, [false; 2]);
        }
    }

    #[test]
    fn wall_highlight_spans_only_clicked_storey_and_side() {
        let mut map = Map::blank(16);
        let ground = map.place(Object::at("Cottage", 0, 0, 0)).unwrap();
        let upper = change_floor(&mut map, ground, "Up").unwrap();
        let (lo, hi) = wall_bounds(&map, &map.objects[upper], ivec2(1, 3), 0, 128);
        assert_eq!(lo.y, LEVEL);
        assert_eq!(hi.y, LEVEL * 2.);
        assert_eq!(hi.x - lo.x, 5.);
        assert!(hi.z - lo.z < 0.1);
        assert_eq!(hi.z, 4.);
    }
    #[test]
    fn balcony_column_is_pickable_only_when_visible() {
        let mut t = Town { map: Map::blank(24), cut: 99, ..default() };
        t.map.place(Object::at("Tower", -1, -3, 0)).unwrap();
        let row: Vec<_> = (0..3).map(|z| Object::at("Floor", 0, z, 0)).collect();
        crate::construction::apply(&mut t.map, "Balcony", 1, &row, false);
        let mut e = Edit::default();
        e.supports = town_buildings::support_bounds(&t.map);
        let ray = Ray3d::new(vec3(0.5, 1., 8.), Dir3::NEG_Z);
        let (owner, _, _) = support_hit(&t, &e, ray, 8.).unwrap();
        assert_eq!(t.map.objects[owner].kind, "Floor");
        assert_eq!(t.map.objects[owner].pos(), ivec2(0, 2));
        t.cut = 0;
        assert!(support_hit(&t, &e, ray, 8.).is_none());
    }
    #[test]
    fn column_click_stops_at_support_and_double_click_selects_house() {
        let mut t = Town { map: Map::blank(32), cut: 99, ..default() };
        let base = t.map.place(Object::at("Cottage", 0, 0, 0)).unwrap();
        let upper = change_floor(&mut t.map, base, "Up").unwrap();
        t.map.objects[upper].z += 1;
        let mut e = Edit::default();
        e.supports = town_buildings::support_bounds(&t.map);
        let ray = Ray3d::new(vec3(0.5, 1., 8.), Dir3::NEG_Z);
        let (behind, point) = pick(&t, ray, false).unwrap();
        assert_eq!(behind, base);
        let column = support_hit(&t, &e, ray, ray.origin.distance(point)).unwrap();
        assert_eq!(column.0, upper);
        assert!(support_hit(&t, &e, ray, 2.).is_none());
        assert_eq!(building_press(&t, &mut e, Some(upper), 1., true, Vec2::ZERO), None);
        select_support(&mut t, &mut e, column);
        assert!(objs(&t, &e).is_empty());
        assert_eq!(e.support, Some(column));
        assert_eq!(building_press(&t, &mut e, Some(upper), 1.2, true, Vec2::ZERO), Some(base));
        assert!(e.support.is_none());
        select_support(&mut t, &mut e, column);
        let count = e.supports.len();
        controls::editor_command(&mut t, &mut e, &default(), &default(), false, false, Some("Delete".into()));
        assert!(e.support.is_none());
        let saved: Map = serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
        let remaining = town_buildings::support_bounds(&saved);
        assert_eq!(remaining.len(), count - 1);
        assert!(!remaining.contains(&column));
        command(&mut t, &mut e, "Undo");
        assert_eq!(town_buildings::support_bounds(&t.map).len(), count);
        t.map.objects[upper].hide_posts = true;
        assert!(town_buildings::support_bounds(&t.map).is_empty());
    }
    #[test]
    fn alt_wall_drag_keeps_only_the_moved_span_highlighted() {
        let mut t = Town { map: Map::blank(32), ..default() };
        let i = t.map.place(Object::at("Cottage", 0, 0, 0)).unwrap();
        t.selected = Some(i);
        let mut e = Edit::default();
        let d = Drag {
            before: t.map.clone(),
            indices: vec![i],
            edge: Some(0),
            anchor: ivec2(2, 3),
            span: 1,
            start: ivec2(2, 3),
            grab: vec2(2.5, 3.5),
            height: 0.,
            cursor_y: 0.,
            initial_cut: 99,
            steps: 0,
            copy: false,
        };
        for z in [4, 3] {
            drag(&mut t, &mut e, &d, Ray3d::new(vec3(3.5, 10., z as f32 + 0.5), Dir3::NEG_Y), true);
            assert_eq!(e.wall, Some((i, ivec2(2, z), 0, 1)));
            let (_, p, k, span) = e.wall.unwrap();
            let (lo, hi) = wall_bounds(&t.map, &t.map.objects[i], p, k, span);
            assert_eq!(hi.x - lo.x, 1.);
            assert_eq!(hi.z, (z + 1) as f32);
        }
    }
    #[test]
    fn down_arrow_removes_entire_raised_patch_and_undo_restores_it() {
        let mut t = Town { map: Map::blank(32), cut: 99, ..default() };
        let mut e = Edit::default();
        let i = t.map.place(Object::at("Cottage", 0, 0, 0)).unwrap();
        let a = ivec2(1, 1);
        let b = ivec2(2, 2);
        let original = t.map.clone();
        t.selected = Some(i);
        e.section = Some((i, a, b));
        command(&mut t, &mut e, "Up");
        let raised = t.map.clone();
        let j = t.map.objects.iter().position(|o| home(o) && o.level == 1).unwrap();
        t.selected = Some(j);
        e.section = Some((j, b, a));
        command(&mut t, &mut e, "Down");
        assert!(t.map == original);
        assert_eq!(t.selected, Some(i));
        assert_eq!(t.cut, 99);
        assert!(e.section.is_none());
        command(&mut t, &mut e, "Undo");
        assert!(t.map == raised);
    }
    #[test]
    fn lower_overhang_fills_only_selected_tiles_and_stops_at_ground() {
        let mut map = Map::blank(32);
        let i = map.place(Object::at("Cottage", 0, 0, 0)).unwrap();
        let mut deck = map.objects[i].clone();
        deck.level = 1;
        deck.z -= 3;
        let j = map.objects.len();
        map.objects.push(deck.clone());
        let a = ivec2(1, -3);
        let b = ivec2(2, -2);
        let mut blocked = map.clone();
        let mut other = Object::at("Room", 1, -6, 0);
        other.group = 99;
        blocked.objects.push(other);
        let before = blocked.clone();
        assert!(!edit_section(&mut blocked, j, a, b, "Down"));
        assert!(blocked == before);
        assert_eq!(resize_levels(&mut map, j, -3, Some((b, a))), i);
        assert!(map.objects[j] == deck);
        assert_eq!(cells(&map.objects[i]).len(), 24);
        assert!(map.objects[i].contains(a) && map.objects[i].contains(b));
        assert!(!map.objects[i].contains(ivec2(0, -3)));
    }
    #[test]
    fn lower_roof_drag_targets_only_exposed_strip() {
        let mut m = Map::blank(32);
        let i = m.place(Object::at("Cottage", 0, 0, 0)).unwrap();
        assert!(edit_section(&mut m, i, ivec2(0, 0), ivec2(2, 3), "Up"));
        let (a, b) = exposed_strip(&m, &m.objects[i], ivec2(4, 2)).unwrap();
        assert_eq!((a, b), (ivec2(3, 0), ivec2(4, 3)));
        assert!(exposed_strip(&m, &m.objects[i], ivec2(1, 2)).is_none());
        let j = resize_levels(&mut m, i, 3, Some((a, b)));
        assert_eq!(m.objects[j].level, 3);
        assert!(!m.objects[j].contains(ivec2(2, 3)));
        assert_eq!(cells(&m.objects[j]).len(), 8);
    }
    #[test]
    fn height_handle_inserts_and_removes_multiple_floors() {
        let mut m = Map::blank(32);
        let i = m.place(Object::at("Cottage", 0, 0, 0)).unwrap();
        let j = resize_levels(&mut m, i, 4, None);
        assert_eq!(m.objects[j].level, 4);
        let k = resize_levels(&mut m, j, -3, None);
        assert_eq!(m.objects[k].level, 1);
        assert_eq!(m.objects.iter().filter(|v| home(v)).count(), 2);
        assert_eq!(side_anchor(&m.objects[k], 1), ivec2(4, 1));
    }
    #[test]
    fn wall_rows_snap_to_the_first_grid_line_without_overshooting() {
        let row = wall_row(vec2(-1., 1.94), vec2(2., 2.2), 1);
        assert_eq!(row.len(), 3);
        assert_eq!(row[0].pos(), ivec2(-1, 1));
        assert_eq!(row[2].pos(), ivec2(1, 1));
        assert_eq!(row[2].yaw, 0);
        let mut m = Map::blank(16);
        m.place(row[0].clone()).unwrap();
        assert!(m.place(Object::at("Wall", -1, 2, 2)).is_none());
    }
    #[test]
    fn cutaway_walls_are_not_roof_sections() {
        let m = Map::blank(16);
        let o = Object::at("Cottage", 0, 0, 0);
        assert!(!horizontal_hit(&m, &o, 0, 1.4));
        assert!(horizontal_hit(&m, &o, 0, 0.15));
        assert!(horizontal_hit(&m, &o, 99, 3.2));
    }
    #[test]
    fn junction_can_be_selected_from_either_wall() {
        let mut m = Map::blank(16);
        let a = m.place(Object::at("Wall", 0, 0, 0)).unwrap();
        let b = m.place(Object::at("Wall", 0, 0, 1)).unwrap();
        for i in [a, b] {
            assert_eq!(
                pick_corner(&m, i, vec3(0.98, 1., 0.97)),
                Some((a, IVec2::ZERO, 0))
            );
        }
    }
    #[test]
    fn prevent_trimming_ground_to_disconnected_or_narrow_strips() {
        let mut m = Map::blank(16);
        let i = m.place(Object::at("Room", 0, 0, 0)).unwrap();
        assert!(!edit_section(&mut m, i, ivec2(2, 0), ivec2(2, 3), "Down"));
        assert!(!edit_section(&mut m, i, ivec2(1, 0), ivec2(4, 3), "Down"));
        assert!(edit_section(&mut m, i, ivec2(0, 0), ivec2(2, 3), "Down"));
    }
    #[test]
    fn local_corner_survives_save_and_origin_change() {
        let mut o = Object::at("Cottage", 2, 1, 0);
        let p = ivec2(6, 4);
        assert_eq!(corner_hit(&o, vec3(6.98, 1., 4.95)), Some((p, 0)));
        assert_eq!(corner_hit(&o, vec3(6.5, 1., 4.5)), None);
        assert_eq!(cycle_corner(&mut o, p, 0, false), 1);
        assert_eq!(o.corner_at(ivec2(2, 1), 2), 0);
        let mut o: Object = serde_json::from_slice(&serde_json::to_vec(&o).unwrap()).unwrap();
        assert!(reshape(&mut o, ivec2(2, 1), 2, 128, 2));
        assert_eq!(cycle_corner(&mut o, p, 0, false), 2);
        assert_eq!(cycle_corner(&mut o, p, 0, false), 0);
        assert!(o.corners.is_empty());
        cycle_corner(&mut o, p, 0, false);
        assert_eq!(cycle_corner(&mut o, p, 0, true), 0);
    }
    #[test]
    fn connected_water_fills_depressions_only() {
        let mut m = Map::blank(16);
        m.cell(IVec2::ZERO).kind = "Water".into();
        for x in [1, 2, 4] {
            m.cell(ivec2(x, 0)).height = -x;
        }
        m.flood(&[IVec2::ZERO]);
        assert_eq!(m.tile(2, 0).depth, 2);
        assert_eq!(m.tile(2, 0).height, 0);
        assert_ne!(m.tile(4, 0).kind, "Water");
        m.cell(ivec2(2, 0)).dry();
        assert_eq!(m.tile(2, 0).height, -2);
    }
    #[test]
    fn partial_edges_and_sections() {
        let mut map = Map::blank(32);
        let i = map.place(Object::at("Cottage", 0, 0, 0)).unwrap();
        let o = &mut map.objects[i];
        assert!(reshape(o, ivec2(0, 0), 2, 2, 3));
        assert!(o.contains(ivec2(1, -3)));
        assert!(!o.contains(ivec2(2, -3)));
        assert_eq!(cells(o).len(), 26);
        assert!(edit_section(
            &mut map,
            i,
            ivec2(0, -3),
            ivec2(1, -1),
            "Roof"
        ));
        assert_eq!(map.objects[i].roof_at(ivec2(1, -2)), 1);
        assert_eq!(map.objects[i].roof_at(ivec2(1, 0)), 0);
        assert!(edit_section(&mut map, i, ivec2(0, -3), ivec2(1, -1), "Up"));
        assert!(
            map.objects
                .iter()
                .any(|o| home(o) && o.level == 1 && cells(o).len() == 6)
        );
        assert!(map.objects.iter().any(|o| o.kind == "Ladder"));
    }
    #[test]
    fn double_click_keeps_the_whole_building_draggable_from_its_contents() {
        let mut t = Town {
            map: Map::blank(48),
            ..default()
        };
        let base = t.map.place(Object::at("Tower", 0, 0, 0)).unwrap();
        let ladder = t
            .map
            .objects
            .iter()
            .position(|o| o.kind == "Ladder")
            .unwrap();
        let other = t.map.place(Object::at("Room", -10, -10, 0)).unwrap();
        let mut e = Edit::default();
        assert_eq!(
            building_press(&t, &mut e, Some(ladder), 1., true, Vec2::ZERO),
            None
        );
        t.selected = Some(ladder);
        assert_eq!(
            building_press(&t, &mut e, Some(base), 1.2, true, Vec2::ZERO),
            Some(base)
        );
        t.selected = Some(base);
        assert_eq!(
            building_press(&t, &mut e, Some(ladder), 4., true, Vec2::ZERO),
            Some(base)
        );
        let d = Drag {
            before: t.map.clone(),
            indices: objs(&t, &e),
            edge: None,
            grab: Vec2::splat(0.5),
            start: IVec2::ZERO,
            anchor: IVec2::ZERO,
            height: 0.,
            cursor_y: 0.,
            initial_cut: 99,
            steps: 0,
            span: 1,
            copy: false,
        };
        drag(
            &mut t,
            &mut e,
            &d,
            Ray3d::new(vec3(4.5, 10., 2.5), Dir3::NEG_Y),
            false,
        );
        for (old, moved) in d.before.objects.iter().zip(&t.map.objects) {
            let offset = if old.group == d.before.objects[base].group {
                ivec2(4, 2)
            } else {
                IVec2::ZERO
            };
            assert_eq!(moved.pos(), old.pos() + offset);
        }
        assert_eq!(
            building_press(&t, &mut e, Some(other), 4.1, true, Vec2::ZERO),
            None
        );
        assert_eq!(
            building_press(&t, &mut e, None, 4.2, true, Vec2::ZERO),
            None
        );
        assert_eq!(
            building_press(&t, &mut e, Some(ladder), 4.3, false, Vec2::ZERO),
            None
        );
    }
    #[test]
    fn stacked_town_roundtrip_and_copy() {
        let mut map = Map::blank(32);
        map.place(Object::at("Fir", 0, 0, 0));
        let i = map.place(Object::at("Tower", 0, 0, 0)).unwrap();
        assert_eq!(i, 0);
        assert!(map.place(Object::at("Room", 2, 2, 0)).is_none());
        assert!(map.place(Object::at("Room", 15, 15, 0)).is_none());
        assert_eq!(map.objects.iter().filter(|o| o.kind == "Ladder").count(), 2);
        let original = map.objects.clone();
        let ids = paste(&mut map, &original, ivec2(5, 0));
        assert!(valid(&map, &ids));
        assert_ne!(map.objects[i].group, map.objects[ids[0]].group);
        assert!(
            ids.iter()
                .all(|&j| map.objects[j].group == map.objects[ids[0]].group)
        );
        let saved = serde_json::to_vec(&map).unwrap();
        assert!(map == serde_json::from_slice::<Map>(&saved).unwrap());
    }
    #[test]
    fn repeatable_map_seeds() {
        for biome in 0..5 {
            let make = || Map::generate(32, 91, biome, [100; 5]);
            let map = make();
            assert!(map == make());
            assert!(valid(&map, &(0..map.objects.len()).collect::<Vec<_>>()));
        }
    }
}

// Optional short, isolated extension to --test-town. No user save is loaded.
fn inventory_replay(n:u32,s:&town_pack::Session,slots:&Query<(&hud::Slot,&GlobalTransform),Without<hud::Quick>>,t:&mut Town,e:&mut Edit,
    mouse:&mut ButtonInput<MouseButton>,keys:&mut ButtonInput<KeyCode>,win:&mut Window,c:&mut Commands,exit:&mut crate::replay_playback::Finish,dir:&std::path::Path){
    use bevy::render::view::screenshot::{Screenshot,save_to_disk};
    use crate::inventory::{APPLE,GRAIN,MEAT,BONE,STICK};
    use crate::town_pack::TownLoot;
    let y=&s.yard;
    let f=&y.f[0];
    let pack=|id|f.bag.iter().position(|v|*v==Some(id)).unwrap_or_else(||{eprintln!("Missing pack item {id} at {n}");0});
    let row=|id|crate::inventory::LOOT_START+y.nearby.iter().position(|v|v.item==id&&v.count>0).unwrap_or_else(||{eprintln!("Missing loot {id} at {n}");0});
    let slot=|i|slots.iter().find(|(a,_)|a.0==i).unwrap().1.translation().truncate()/win.scale_factor();
    let header=||slot(crate::inventory::LOOT_START+y.nearby.iter().position(|v|matches!(v.town_source(),Some(TownLoot::Furniture(_,None)))).unwrap());
    let pos=match n{
        102..=103=>slot(row(APPLE)),
        109..=110=>slot(pack(APPLE)),
        112..=114|151..=153=>s.menu.map_or(Vec2::ZERO,|m|(m.pos+vec2(70.,72.))*s.scale),
        122..=123=>slot(pack(GRAIN)),
        124..=126=>header(),
        131..=132=>slot(row(GRAIN)),
        138..=139=>slot(pack(BONE)),
        140..=141=>slot(pack(STICK)),
        148..=149=>slot(pack(MEAT)),
        _=>vec2(60.,45.),
    };
    win.focused=true;win.set_cursor_position(Some(pos));
    if matches!(n,101|111|121|129|146|158){
        c.spawn(Screenshot::primary_window()).observe(save_to_disk(dir.join(format!("loot{n}.png"))));
    }
    if n>=100 && n%4==0 {eprintln!("inventory frame {n} active={} open={} rows={} food={:?} arrows={} menu={} note={}",t.active,y.inventory,y.nearby.len(),f.food,f.arrows,s.menu.is_some(),y.care_note);}
    match n{
        85=>{
            t.map=Map::blank(32);t.revision+=1;
            for (i,x) in [0,1].into_iter().enumerate(){
                let mut o=Object::at("Villager",x,0,0);
                let mut p=crate::town_colony::Person::new(&t.map,&o,i);
                p.replay_thirst();
                if i==1{
                    let mut bare=crate::Fighter::new(0.);
                    for j in 0..26{bare.take_slot(j);}
                    bare.store(BONE,2,None,0).unwrap();
                    bare.store(APPLE,3,None,0).unwrap();
                    bare.store(6,1,None,2).unwrap();
                    p.equipment.sync(&bare);
                }
                o.person=Some(Box::new(p));
                if i==1 {
                    let bone=town_health::Bone{key:town_health::key(&o),part:0};
                    town_health::melee_hit(&mut o,bone,Vec3::ZERO,10.);
                    o.injuries.as_mut().unwrap().hp=0;
                }
                t.map.objects.push(o);
            }
            t.map.objects.push(Object::at("Chest",-1,0,0));
            let mut source=crate::Fighter::new(0.);
            for id in [GRAIN,MEAT]{
                let j=source.store(id,4,None,0).unwrap();
                crate::town_storage::stow(&mut t.map,2,&mut source,j,false).unwrap();
            }
            t.map.drops.push(town_pack::Drop{loot:inventory::Loot{ fish: None,pack:None,item:STICK,qty:2,wear:0,origin:7},at:[0.5,0.,1.4],embedded:None});
            t.selected=Some(0);e.focus=vec3(0.,1.,0.);e.zoom=8.;e.target_zoom=8.;
        }
        88=>town_player::enter(t,e),
        92=>keys.press(KeyCode::Tab),
        132=>{keys.press(KeyCode::ShiftLeft);mouse.press(MouseButton::Left);}
        110|149=>mouse.press(MouseButton::Right),
        103|113|123|139|152=>mouse.press(MouseButton::Left),
        105=>assert_eq!(f.food,[0,0,1]),
        115=>assert_eq!(f.food,[0,0,0]),
        117=>keys.press(KeyCode::KeyT),
        120=>assert_eq!(f.food,[4,4,2]),
        129=>assert_eq!(f.food,[0,4,2]),
        135=>assert_eq!(f.food,[4,4,2]),
        93|104|111|114|118|126|133|136|141|150|153=>{mouse.release_all();keys.release_all();}
        161=>{
            assert!(t.map.objects[1].dead() && t.map.objects[1].person.is_some());
            assert_eq!(f.food,[4,3,2]);
            assert_eq!((f.bones,f.wood[2],f.arrows),(1,1,15));
            assert!(f.bag.contains(&Some(inventory::RATION)));
            assert!(!town_harvest::available_body(&t.map.objects[1]));
            let restored:Map=serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
            assert_eq!(town_health::fighter(&restored.objects[0]).food,f.food);
        }
        164=>keys.press(KeyCode::BracketRight),
        165|169|175|179|187|191=>keys.release_all(),
        167=>assert!(matches!(s.filter,town_pack::Filter::Furniture(2))),
        168=>keys.press(KeyCode::BracketLeft),
        173=>{
            assert!(matches!(s.filter,town_pack::Filter::All));
            keys.press(KeyCode::KeyB);
        }
        177=>{
            assert_eq!(f.arrows,18);
            for item in [BONE,STICK]{
                t.map.drops.push(town_pack::Drop{loot:inventory::Loot{ fish: None,pack:None,item,qty:1,wear:0,origin:7},at:[0.3,0.,1.4],embedded:None});
            }
        }
        182=>{keys.press(KeyCode::ShiftLeft);keys.press(KeyCode::KeyB);}
        184=>keys.release_all(),
        186=>{assert_eq!(f.arrows,21);assert!(t.map.drops.is_empty());keys.press(KeyCode::Tab);}
        190=>keys.press(KeyCode::Tab),
        198=>{
            assert_eq!(f.food,[4,3,2]);assert_eq!(f.arrows,21);
            assert!(t.items_open);
            eprintln!("HEARTH INVENTORY REPLAY PASSED");exit.complete();
        }
        _=>{}
    }
}

// Isolated rendered regression. Uses the real shoal system, never a user map.
fn eel_review(
    mut frame: Local<u32>,
    mut t: ResMut<Town>,
    mut edit: ResMut<Edit>,
    menu: Res<menu::Menu>,
    mut win: Single<&mut Window>,
    mut c: Commands,
    mut exit: crate::replay_playback::Finish,
    swimmers: Query<(&crate::town_fish::WaterCreature, &Transform, &Mesh3d, &InheritedVisibility)>,
    meshes: Res<Assets<Mesh>>,
    mut first: Local<Option<(Vec3, Vec<[f32;3]>)>>,
) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    *frame += 1;
    win.bypass_change_detection().focused=true;
    if std::env::args().any(|a|a=="--residents-review"){
        if *frame==6 {
            assert!(t.active && !menu.open);
            t.map=Map::blank(32);
            for x in -5..=5{for z in 2..=9{let tile=t.map.cell(ivec2(x,z));tile.kind="Water".into();tile.depth=6;}}
            for (k,x,z) in [("goblin",0,0),("dunecoil",-3,0),("ashfall",3,-3),("truffle",2,0),("morel",-2,-3),("piplet",0,-3)]{
                t.map.place(Object::at(&format!("Workshop/Game/assets/{k}"),x,z,0)).unwrap();
            }
            let site=(-3..=3).find(|&x|crate::town_fish::placed_eel(&t.map,&Object::at(crate::town_fauna::EEL,x,4,0))).unwrap();
            t.map.place(Object::at(crate::town_fauna::EEL,site,4,0)).unwrap();
            t.map.colony.speed=1;t.map.colony.minutes=740.;t.size=32;t.revision+=1;
            t.grid=false;t.selected=Some(0);t.yaw=0.;edit.zoom=12.;edit.target_zoom=12.;edit.pitch=0.8;
        }
        if *frame>=20 {
            if *frame==65 || *frame==124 {
                let (_,pose,mesh,visible)=swimmers.iter().find(|(tag,_,_,_)|tag.0=="Eel").unwrap();
                assert!(visible.get());let verts=meshes.get(mesh).unwrap().attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
                if let Some((pos,old))=first.as_ref(){
                   assert!(pos.distance(pose.translation)>0.03);
                   assert!(old.iter().zip(verts).any(|(a,b)| (a[0]-b[0]).abs()>0.005));
                }else{*first=Some((pose.translation,verts.to_vec()));}
                assert!(crate::town_species::of(&t.map.objects[0]).species == crate::town_species::Species::Goblin && t.map.objects[0].person.is_some());
                assert_eq!(t.map.colony.fauna.residents.len(),4);
                assert!(t.map.colony.fauna.animals.iter().any(|a| a.kind == crate::town_fauna::Kind::Horse && a.variant == crate::town_fauna::ASHFALL));
                c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("residents-{}.png",*frame)));
            }
            if *frame==135{
                let snake=&t.map.objects[1];
                assert!(snake.hop.as_ref().unwrap().position.xz().distance(vec2(-2.5,0.5))>0.15);
                t.selected=Some(0);town_player::enter(&mut t,&mut edit);
                assert_eq!(edit.player.as_ref().unwrap().index,0);
            }
            if *frame==152{town_player::leave(&mut t,&mut edit);assert!(edit.player.is_none());}
            if *frame==170 {eprintln!("RESIDENTS REPLAY PASSED");exit.complete();}
        }
        return;
    }
    if *frame == 6 {
        assert!(t.active && !menu.open);
        t.map=Map::blank(32);
        for x in -4..=4 {
            for z in -4..=4 {t.map.cell(ivec2(x,z)).kind="Water".into();}
        }
        t.map.colony.speed=0;
        t.map.colony.minutes=740.;
        t.size=32;
        t.revision+=1;
        t.grid=false;
        t.selected=None;
        t.yaw=0.;
        edit.zoom=5.;
        edit.target_zoom=5.;
        edit.pitch=1.14;
    }
    if *frame>=18 {
        let (_,pose,mesh,visible)=swimmers.iter().find(|(tag,_,_,_)|tag.0=="Eel").expect("eel spawned in pond");
        assert!(visible.get());
        edit.focus=pose.translation;
        let pos=pose.translation.xz().floor().as_ivec2();
        assert_eq!(t.map.tile(pos.x,pos.y).kind,"Water");
        if matches!(*frame,30|96|290) {
            let mesh=meshes.get(mesh).unwrap();
            let verts=mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
            if let Some((start,previous))=first.as_ref(){
                assert!(start.distance(pose.translation)>0.03);
                assert!(previous.iter().zip(verts).any(|(a,b)| (a[0]-b[0]).abs()>0.01));
            } else { *first=Some((pose.translation,verts.to_vec())); }
            eprintln!("Eel frame {} visible at {:?}",*frame,pose.translation);
            c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("eel-{}.png",*frame)));
        }
        if *frame==310 {eprintln!("EEL WATER REPLAY PASSED");exit.complete();}
    }
}



pub(crate) fn settlement_seed() -> u32 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default().subsec_nanos() % 65536
}
pub(crate) fn open_watch(t: &mut Town, e: &mut Edit) {
    open_watch_seed(t,e,settlement_seed());
    e.watch_run = Some(crate::town_colony::watch::Recorder::start(t));
}
pub(crate) fn open_watch_seed(t:&mut Town,e:&mut Edit,seed:u32){
    let map = crate::town_colony::watch::world(seed);
    *t = Town { size: map.size, map, seed, active: true, game_only: true, cut: 99,
        dock: crate::settlement_ui::Dock::Closed, tool: "Select".into(),
        revision: t.revision + 1, yaw: 0.38, weather: [15, 0, 20], ..default() };
    *e = Edit { watch: true, watch_run: None, bindings: e.bindings, testing: e.testing, pitch: 0.83,
        zoom: 22., target_zoom: 22., focus: Vec3::ZERO, auto: true, ..default() };
}

fn fishing_pond(t: &mut Town, e: &mut Edit) {
    let mut map = Map::blank(32);
    map.name = "Fishing Pond".into();
    map.colony.minutes = 740.;
    map.colony.speed = 0;
    for x in -8i32..=8 { for z in 1i32..=11 {
        if x*x*4 + (z-6)*(z-6)*9 > 255 { continue; }
        let tile = map.cell(ivec2(x,z));
        tile.kind = "Water".into();
        tile.depth = 6;
    }}
    let back = std::env::args().any(|arg| arg == "--bank-review");
    let mut angler = Object::at("Villager", 0, if back { -1 } else { 0 }, 0);
    let mut person = crate::town_colony::Person::new(&map, &angler, 1);
    person.equipment.outfit(1);
    let equipped = person.equipment.equip_fishing_rod();
    debug_assert!(equipped);
    let mut f = Fighter::new(0.);
    person.equipment.apply(&mut f);
    f.bait = 24;
    person.equipment.sync(&f);
    angler.person = Some(Box::new(person));
    map.objects.push(angler);
    for (kind,x,z) in [("Fir",-6,-2),("Maple",5,-1),("Bush",4,0),("Flowers",-2,0),
        ("Rock",-4,0),("Pine",7,2),("Maple",-8,3),("Fir",0,13),("Pine",-3,12),
        ("Bush",-6,1),("Flowers",3,-1),("Rock",6,1),("Fir",-8,7),("Tree",8,8)] {
        map.place(Object::at(kind,x,z,0));
    }
    *t = Town { map, grid:false, size:32, active:true, tool:"Select".into(), cut:99,
        selected:Some(0), revision:t.revision+1, yaw:2.83, weather:[15,0,20], ..default() };
    *e = Edit { bindings:e.bindings, testing:true, practice_start:Some(t.revision),
        focus:vec3(0.5,0.8,1.5), pitch:0.72, zoom:11., target_zoom:11., auto:true, ..default() };
    town_player::enter(t,e);
}

// Opt-in deterministic shore replay. Aim at water with the game camera and drive normal keyboard inputs.
fn fish_orders_review(
    swimmers: Query<(&crate::town_fish::Catch,&GlobalTransform,&InheritedVisibility)>,
    view:Single<(&Camera,&GlobalTransform),(With<Camera3d>,Without<viewer::PortraitCamera>,Without<crate::town_icons::Studio>)>,
    mut t:ResMut<Town>,mut edit:ResMut<Edit>,mut win:Single<&mut Window>,
    mut mouse:ResMut<ButtonInput<MouseButton>>,mut n:Local<u32>,mut captured:Local<[bool;3]>,
    mut c:Commands,mut exit:crate::replay_playback::Finish,
) {
    use bevy::render::view::screenshot::{Screenshot,save_to_disk};
    *n+=1;
    win.bypass_change_detection().focused=true;
    let size=win.size();
    match *n {
        1=>{
            t.active=true;
            t.map=Map::blank(24);
            t.map.colony.speed=0;
            t.map.colony.minutes=720.;
            t.map.colony.fauna=crate::town_fauna::populate_at(&t.map,ivec2(-8,-8));
            for x in 0..6 {for z in -3..4 {
                let tile=t.map.cell(ivec2(x,z));
                tile.kind="Water".into();
                tile.depth=6;
            }}
            let mut o=Object::at("Villager",-1,0,0);
            let mut p=crate::town_colony::Person::new(&t.map,&o,0);
            let fetch=std::env::args().any(|arg|arg=="--fetch-review");
            if !fetch {p.equipment.outfit(1);}
            o.person=Some(Box::new(p));
            t.map.objects.push(o);
            edit.set_workspace(&mut t,false);
            t.dock=crate::settlement_ui::Dock::Closed;
            if fetch {
                t.map.objects.push(Object::at("Desk",-4,0,0));
                for item in [crate::inventory::ROD,crate::inventory::BAIT] {
                    crate::town_storage::stow_loot(&mut t.map,crate::town_storage::Place::Furn(1),
                        crate::inventory::Loot{item,qty:1,origin:0,wear:0,fish:None,pack:None}).unwrap();
                }
                t.dock=crate::settlement_ui::Dock::Work;
            }
            t.tool="Select".into();
            t.grid=false;
            t.revision+=1;
            t.yaw=0.24;
            edit.focus=vec3(1.2,0.6,0.5);
            edit.pitch=0.58;
            edit.zoom=6.;
            edit.target_zoom=6.;
        }
        5 if t.dock==crate::settlement_ui::Dock::Work=>{
            win.bypass_change_detection().set_cursor_position(Some(size*0.5+vec2(334.,19.5)));
            mouse.press(MouseButton::Left);
        }
        6=>mouse.release(MouseButton::Left),
        8 if t.dock==crate::settlement_ui::Dock::Work=>{
            assert_eq!(t.map.objects[0].person.as_ref().unwrap().fish_priority,3);
            c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/fish-work.png"));
        }
        11=>t.dock=crate::settlement_ui::Dock::Closed,
        52 if std::env::args().any(|arg|arg=="--fetch-review")=>t.selected=Some(0),
        58 if t.selected==Some(0)=>{
            win.bypass_change_detection().set_cursor_position(Some(vec2(323.,size.y-72.)));
            mouse.press(MouseButton::Left);
        }
        59=>mouse.release(MouseButton::Left),
        64 if t.selected==Some(0)=>{
            c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/fish-bio.png"));
        }
        68=>t.selected=None,
        15|22|33=>{
            let xy=match *n {
                15=>vec2(161.,size.y-22.),
                22=>vec2(1030.,size.y-76.),
                _=>{
                    assert_eq!(t.tool,"Plan:Fish");
                    let (_,tr,_)=swimmers.iter().filter(|(f,_,v)|f.rod_target() && v.get())
                        .min_by_key(|(_,tr,_)| (tr.translation().distance_squared(vec3(2.8,0.,0.5))*1000.) as i32)
                        .expect("visible school");
                    view.0.world_to_viewport(view.1,tr.translation()).unwrap()
                }
            };
            win.bypass_change_detection().set_cursor_position(Some(xy));
            mouse.press(MouseButton::Left);
        }
        16|23|34=>mouse.release(MouseButton::Left),
        40=>{
            eprintln!("Fish marks: {:?}, {}",t.map.plan.fishing,t.notice);
            assert_eq!(t.map.plan.fishing.len(),1);
            c.spawn(Screenshot::primary_window()).observe(save_to_disk("target/fish-orders.png"));
        }
        45=>{
            t.tool="Select".into();
            t.dock=crate::settlement_ui::Dock::Closed;
            t.notice.clear();
            t.map.colony.speed=1;
        }
        _=>{}
    }
    if *n>=40 && *n%2==0 && std::env::args().any(|arg|arg=="--capture-fishing") {
        c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/fish-motion/{:04}.png",(*n-40)/2)));
    }
    if *n>45 {
        let p=t.map.objects[0].person.as_ref().unwrap();
        if let Some((_,elapsed,_))=p.fishing_pose() {
            for (i,(when,name)) in [(0.21,"wind"),(0.61,"cast"),(2.96,"reel")].into_iter().enumerate() {
                if elapsed>=when && !captured[i] {
                    captured[i]=true;
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("target/fish-{name}.png")));
                }
            }
        }
        if t.map.plan.fishing.is_empty() && !t.map.caught.is_empty() {
            assert_eq!(*captured,[true;3]);
            assert_eq!(p.fishing_skill,2);
            if std::env::args().any(|arg|arg=="--fetch-review") {
                assert_eq!(crate::town_storage::occupancy(&t.map,1),0);
            }
            eprintln!("FISH ORDERS REPLAY PASSED");
            exit.complete();
        }
        assert!(*n<1100,"No catch after fishing order: {}",t.notice);
    }
}

fn fishing_review(
    swimmers: Query<(&crate::town_fish::Catch,&Transform)>,
    session: Res<town_pack::Session>,
    slots: Query<(&hud::Slot,&GlobalTransform),Without<hud::Quick>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut strain_seen: Local<bool>, mut caught_at: Local<Option<u32>>, mut frame: Local<u32>, mut t: ResMut<Town>, mut edit: ResMut<Edit>,
    mut keys: ResMut<ButtonInput<KeyCode>>, mut win: Single<&mut Window>,
    mut c: Commands, mut exit: crate::replay_playback::Finish,
    view: Single<(&Camera,&GlobalTransform), (With<Camera3d>,Without<viewer::PortraitCamera>,Without<crate::town_icons::Studio>)>,
) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    *frame += 1;
    win.bypass_change_detection().focused = true;
    let n = *frame;
    let back = std::env::args().any(|arg| arg == "--bank-review");
    if n == 6 { fishing_pond(&mut t,&mut edit); }
    if (50..=90).contains(&n) {
        let at = view.0.world_to_viewport(view.1,vec3(0.5,-0.1,3.5)).unwrap();
        win.bypass_change_detection().set_cursor_position(Some(at));
    }
    if n == 78 {
        c.spawn(Screenshot::primary_window()).observe(save_to_disk("fishing-ready.png"));
    }
    if n == 90 {
        let a = edit.player.as_ref().unwrap();
        assert!(a.cast_marker().is_some_and(|(_,valid)| valid), "missing cast prompt {}", a.use_label(0));
        mouse.press(MouseButton::Left);
    }
    if n == 91 {
        assert!(edit.player.as_ref().unwrap().fishing_pose().is_some(), "cast failed");
        win.bypass_change_detection().set_cursor_position(None);
    }
    if n > 90 {
        let a = edit.player.as_ref().unwrap();
        let label = a.use_label(0);
        if let Some((fish,at,scale,age)) = a.landing() {
            if caught_at.is_none() {
                *caught_at = Some(n);
                let gap = at.xz().distance(a.position.xz());
                // This pond starts at z=1. The trophy reserves 0.7424 tiles
                // for its body, plus the final movement step at the bank.
                assert!((1.0..=1.84).contains(&at.z), "missed near bank {at:?}");
                if back { assert!(gap > 1.38, "setback replay did not exercise shore contact"); }
                eprintln!("Landed {:?} {:?} at {n}, gap {gap:.3} tiles at {at:?}", fish, fish.stats_at(&t.map));
                assert_eq!(fish.measure(scale).1, fish.stats_at(&t.map).length_cm as u32);
            }
            if age > 0.62 { assert!(a.use_label(1).contains("g ")); }
            if age >= 0.62 { assert!(label.contains("cm") && a.fishing_pose().is_none(), "catch display {label}"); }
            for (time, name) in [(0.31,"leap"),(1.15,"hands")] {
                if age >= time && age < time + 1./60. {
                    c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("fishing-{name}.png")));
                }
            }
        }
        keys.release_all();
        let stress = !*strain_seen && a.fishing_meter().is_some();
        if stress && a.fishing_line_load()==2 {
            *strain_seen = true;
            c.spawn(Screenshot::primary_window()).observe(save_to_disk("fishing-strain.png"));
        }
        if stress || label.contains("Bite!") || label.contains("Hold LMB") { mouse.press(MouseButton::Left); } else { mouse.release(MouseButton::Left); }
        if a.fishing_pose().is_some() {
            let x = if stress { 0.5 } else if label.contains("mouse left") { 0.24 } else if label.contains("mouse right") { 0.76 } else { 0.5 };
            let point = vec2(win.width()*x, win.height()*0.5);
            win.bypass_change_detection().set_cursor_position(Some(point));
            keys.press(if x < 0.5 { KeyCode::KeyD } else { KeyCode::KeyA });
            assert!(a.position.xz().distance(vec2(0.5, if back { -0.5 } else { 0.5 })) < 0.01,"angler moved {:?}",a.position);
        }
        if matches!(n,104|124|186|290|360|440|535|640|755) {
            eprintln!("Fishing {n} {label} {:?} {:?}", a.lure_motion(), a.feedback);
            c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("fishing-{n}.png")));
        }
        let Some(start) = *caught_at else {
            assert!(n < 2700, "no catch {:?}",a.feedback);
            return;
        };
        let n = n - start + 610;
        if n == 710 {
            assert!(t.map.held_fish.is_some() && t.map.caught.is_empty());
            assert!(session.yard.f[0].fish_slots.is_empty());
            mouse.press(if back {MouseButton::Right} else {MouseButton::Left});
        }
        if n == 711 { mouse.release_all(); }
        if back {
            if let (Some((fish,_,_,_)),Some((target,age))) = (a.landing(),a.release_toss()) {
                for (time,name) in [(0.2,"windup"),(0.47,"toss"),(0.91,"impact"),(1.26,"escape")] {
                    if age >= time && age < time + 1./60. {
                        c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("fishing-{name}.png")));
                        if time > 1.2 {
                            let tr = swimmers.iter().find(|(c,_)| **c==fish).unwrap().1;
                            let travelled = tr.translation.xz().distance(target.xz());
                            eprintln!("Released swimmer moved {travelled:.2} tiles");
                            assert!(travelled > 0.35 && travelled < 1.6);
                        }
                    }
                }
            }
            if n == 803 {
                assert!(a.landing().is_none() && t.map.held_fish.is_none());
                assert!(t.map.caught.is_empty() && session.yard.f[0].fish_slots.is_empty());
                assert!(t.map.objects[a.index].person.as_ref().unwrap().equipment.holds_rod());
                eprintln!("FISHING RELEASE PASSED");
                exit.complete();
            }
            return;
        }
        if (800..=805).contains(&n) {
            let at = view.0.world_to_viewport(view.1,vec3(0.5,-0.1,3.5)).unwrap();
            win.bypass_change_detection().set_cursor_position(Some(at));
        }
        if (805..810).contains(&n) { mouse.press(MouseButton::Left); }
        if n == 810 {
            assert!(a.fishing_pose().is_some());
            mouse.press(MouseButton::Right);
        }
        if n == 818 {
            assert!(a.fishing_pose().is_none() && a.guard == 0.);
            mouse.release(MouseButton::Right);
        }
        if n == 825 { mouse.press(MouseButton::Right); }
        if (829..=850).contains(&n) {
            let side = if n < 840 { -1. } else { 1. };
            let at = view.0.world_to_viewport(view.1,a.position + vec3(side * 2.,0.85,0.)).unwrap();
            win.bypass_change_detection().set_cursor_position(Some(at));
        }
        if n == 837 || n == 850 {
            let side = if n == 837 { -1. } else { 1. };
            assert!(a.guard > 0.9 && a.heading.sin() * side > 0.9, "rod guard heading {}",a.heading);
        }
        if n == 850 {
            eprintln!("Fishing {n} {label} {:?} {:?}", a.lure_motion(), a.feedback);
            c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("fishing-{n}.png")));
        }
        if n == 857 {
            mouse.release_all();
            keys.press(KeyCode::Tab);
        }
        if (865..=883).contains(&n) {
            let f = &session.yard.f[0];
            let (&slot, stats) = f.fish_slots.iter().next().expect("catch missing from inventory");
            let at = slots.iter().find(|(a,_)|a.0 == slot).unwrap().1.translation().truncate()/win.scale_factor();
            win.bypass_change_detection().set_cursor_position(Some(at));
            if n == 878 {
                eprintln!("Inventory fish {:?}, yield {}",stats,stats.meat());
                c.spawn(Screenshot::primary_window()).observe(save_to_disk("fishing-inventory.png"));
            }
        }
        if n == 883 { mouse.press(MouseButton::Right); }
        if n == 884 { mouse.release(MouseButton::Right); }
        if (885..=889).contains(&n) {
            let menu=session.menu.expect("missing catch menu");
            assert_eq!(menu.rows()[0],"Release into water");
            win.bypass_change_detection().set_cursor_position(Some((menu.pos+vec2(92.,74.))*session.scale));
            if n==889 { mouse.press(MouseButton::Left); }
        }
        if n == 899 {
            assert!(session.yard.f[0].fish_slots.is_empty(),"release failed {:?}",session.yard.care_note);
            assert_eq!(t.map.pond_fish.len(),1);
            assert_eq!(t.map.caught.len(), 1, "shore replay failed {:?}", a.feedback);
            eprintln!("FISHING REPLAY PASSED");
            exit.complete();
        }
    }
}

#[test]
fn existing_local_slots_load_without_writing() {
    if std::env::var_os("HEARTH_CHECK_LOCAL_SAVES").is_none() {
        return;
    }
    for i in 0..5 {
        let path = crate::stash::folder().join(format!("town-{i}.json"));
        if !path.exists() {
            continue;
        }
        let before = std::fs::read(&path).unwrap();
        let map = crate::editor::read(i).unwrap_or_else(|| panic!("slot {i} failed game loader"));
        let restored: Map = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
        assert_eq!(restored.objects.len(), map.objects.len());
        assert_eq!(crate::town_storage::totals(&restored), crate::town_storage::totals(&map));
        assert_eq!(std::fs::read(path).unwrap(), before);
    }
}
