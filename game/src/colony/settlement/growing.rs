use super::Cell;
use crate::{
    town::{Map, Object},
    town_harvest,
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Growing {
    #[serde(default)]
    pub crop: Crop,
    pub sow: bool,
    pub harvest: bool,
}
impl Default for Growing {
    fn default() -> Self {
        Self {
            crop: Crop::Grain,
            sow: true,
            harvest: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Crop {
    #[default]
    Grain,
    Cotton,
    RedBerry,
    Blueberry,
    Blackberry,
    Apple,
    Oak,
    Pine,
    Healwort,
}
impl Crop {
    pub(crate) const ALL: [Self; 9] = [
        Self::Grain,
        Self::Cotton,
        Self::RedBerry,
        Self::Blueberry,
        Self::Blackberry,
        Self::Apple,
        Self::Oak,
        Self::Pine,
        Self::Healwort,
    ];

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Grain => "Grain",
            Self::Cotton => "Cotton",
            Self::RedBerry => "Red berries",
            Self::Blueberry => "Blueberries",
            Self::Blackberry => "Blackberries",
            Self::Apple => "Apple tree",
            Self::Oak => "Oak",
            Self::Pine => "Pine",
            Self::Healwort => "Healwort",
        }
    }

    pub(crate) const fn seed(self) -> usize {
        use crate::inventory::*;
        match self {
            Self::Grain => WHEAT_SEED,
            Self::Cotton => COTTON_SEED,
            Self::RedBerry => BERRY_SEED,
            Self::Blueberry => BLUEBERRY_SEED,
            Self::Blackberry => BLACKBERRY_SEED,
            Self::Apple => APPLE_SEED,
            Self::Oak => ACORN,
            Self::Pine => PINECONE,
            Self::Healwort => HERB_SEED,
        }
    }

    pub(crate) fn next(self) -> Self {
        Self::ALL[(Self::ALL.iter().position(|&c| c == self).unwrap() + 1) % Self::ALL.len()]
    }
}

pub(crate) fn seed_stock(m: &Map, crop: Crop) -> u32 {
    let seed = crop.seed();
    use crate::town_storage::{self as storage, Place};
    let stored = storage::stores(m)
        .filter(|&p| {
            p != Place::Base
                && !matches!(p, Place::Furn(i) if m.objects[i].kind == "Bird feeder")
                && !super::forbidden(m, storage::anchor(m, p).to_array())
        })
        .map(|p| storage::ingredient_count(m, p, seed))
        .sum::<u32>();
    let scattered = m
        .drops
        .iter()
        .filter_map(|d| {
            let at = Vec3::from_array(d.at).xz().floor().as_ivec2().to_array();
            (d.loot.item == seed
                && d.embedded.is_none()
                && d.valid()
                && !super::forbidden(m, at)
                && m.plan.zone_at(at).is_some_and(|z| z.accepts(seed)))
            .then_some(u32::from(d.loot.qty))
        })
        .sum::<u32>();
    let carried = m
        .objects
        .iter()
        .filter(|o| !o.dead())
        .filter_map(|o| o.person.as_ref())
        .map(|p| p.equipment.seed_count(seed))
        .sum::<u32>();
    stored + scattered + carried
}

pub(crate) fn sow_seed(m: &Map, at: Cell) -> Option<usize> {
    Some(m.plan.area_at(at)?.growing.as_ref()?.crop.seed())
}

pub(crate) fn fresh_seed(m: &Map, at: Cell) -> Option<usize> {
    m.plan.area_at(at)?.growing.as_ref()?;
    let plot = m.objects.iter().find(|o| {
        ground_crop(o, at)
            && o.zone_crop
            && o.work_order
                .is_some_and(|stage| stage > 0. && stage <= 0.18)
    })?;
    Some(annual_crop(plot).seed())
}

pub(crate) fn steal_seed(m: &mut Map, at: Cell) -> Option<usize> {
    let seed = fresh_seed(m, at)?;
    let plot = m.objects.iter_mut().find(|o| ground_crop(o, at))?;
    plot.work_order = Some(0.);
    plot.tended = 0;
    Some(seed)
}

pub(crate) fn harvested_field(m: &Map, at: Cell) -> bool {
    m.plan.area_at(at).is_some_and(|z| z.growing.is_some())
        && m.objects
            .iter()
            .any(|o| ground_crop(o, at) && o.zone_crop && o.work_order == Some(0.))
}

fn annual_crop(plot: &Object) -> Crop {
    if plot.kind=="Healwort" { Crop::Healwort } else if plot.kind == "Cotton" {
        Crop::Cotton
    } else {
        Crop::Grain
    }
}

pub(crate) fn is_crop(kind: &str) -> bool {
    matches!(kind, "Grain" | "Cotton" | "Healwort")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CropWork {
    Sow,
    Tend,
    Harvest,
}

pub(crate) struct CropJob {
    pub at: Cell,
    pub action: CropWork,
    pub new_ground: bool,
}

fn ground_crop(o: &Object, at: Cell) -> bool {
    is_crop(&o.kind)
        && o.mine_floor.is_none()
        && o.group == 0
        && o.level == 0
        && o.elevation == 0.
        && !o.decor
        && !o.dead()
        && [o.x, o.z] == at
}

pub(super) fn soil(m: &Map, at: Cell) -> bool {
    let [x, z] = at;
    if !m.inside(ivec2(x, z)) || !matches!(m.tile(x, z).kind.as_str(), "" | "Grass") {
        return false;
    }
    let crop = Object::at("Grain", x, z, 0);
    m.objects.iter().all(|o| {
        o.level != 0
            || o.elevation != 0.
            || o.person.is_some()
            || o.decor
            || ground_crop(o, at)
            || !m.intersects(o, &crop)
    })
}

pub(crate) fn crop_work(m: &Map, at: Cell) -> Option<CropWork> {
    let growing = m.plan.area_at(at)?.growing.as_ref()?;
    work(m, at, growing).map(|job| job.action)
}

pub(crate) fn crop_jobs(m: &Map) -> impl Iterator<Item = CropJob> + '_ {
    // Scan the settlement once per query. The one-tile crop shape needs only
    // footprint membership on straight ground. Rotated props use the full test.
    // Keep direct commands and arrival checks live in work() below.
    let mut plots = std::collections::HashMap::new();
    let mut blocked = std::collections::HashSet::new();
    let mut angled = Vec::new();
    if m.plan.zones.iter().any(|z| z.growing.is_some()) {
        for o in &m.objects {
            if o.level != 0 || o.elevation != 0. || o.person.is_some() || o.decor {
                continue;
            }
            if ground_crop(o, [o.x, o.z]) {
                plots.entry([o.x, o.z]).or_insert(o);
            } else if o.diagonal {
                angled.push(o);
            } else if o.mine_floor.is_none() && o.kind != "Bird" {
                blocked.extend(o.tiles().map(|a| a.to_array()));
            }
        }
    }
    m.plan.zones.iter().filter_map(|z| Some((&z.cells, z.growing.as_ref()?)))
        .flat_map(move |(cells, growing)| cells.iter().map(move |&at| (at, growing)))
        .filter_map(move |(at, growing)| {
            let [x, z] = at;
            if !m.inside(ivec2(x, z)) || !matches!(m.tile(x, z).kind.as_str(), "" | "Grass")
                || blocked.contains(&at) { return None; }
            if !angled.is_empty() {
                let plot = Object::at("Grain", x, z, 0);
                if angled.iter().any(|o| m.intersects(o, &plot)) { return None; }
            }
            stage_job(at, growing, plots.get(&at).copied())
        })
}

fn work(m: &Map, at: Cell, growing: &Growing) -> Option<CropJob> {
    if !growing.sow && !growing.harvest || !soil(m, at) {
        return None;
    }
    stage_job(at, growing, m.objects.iter().find(|o| ground_crop(o, at)))
}

fn stage_job(at: Cell, growing: &Growing, plot: Option<&Object>) -> Option<CropJob> {
    if !growing.sow && !growing.harvest { return None; }
    let action = match plot {
        Some(plot) => {
            let stage = plot.work_order.unwrap_or(1.);
            if stage >= 1. {
                growing.harvest.then_some(CropWork::Harvest)
            } else if stage == 0. {
                growing.sow.then_some(CropWork::Sow)
            } else {
                (stage >= 0.33 && plot.tended == 0 || stage >= 0.67 && plot.tended == 1)
                    .then_some(CropWork::Tend)
            }
        }
        None => growing.sow.then_some(CropWork::Sow),
    }?;
    Some(CropJob {
        at,
        action,
        new_ground: plot.is_none(),
    })
}

pub(crate) fn finish_crop(m: &mut Map, at: Cell, action: CropWork) -> bool {
    if crop_work(m, at) != Some(action) {
        return false;
    }
    let [x, z] = at;
    let Some(crop) = m
        .plan
        .area_at(at)
        .and_then(|z| z.growing.as_ref())
        .map(|g| g.crop)
    else {
        return false;
    };
    let research = &m.plan.research;
    let sowing_progress = research.sowing_progress();
    let plot = m.objects.iter().position(|o| ground_crop(o, at));
    match action {
        CropWork::Sow => {
            if matches!(crop, Crop::Grain | Crop::Cotton | Crop::Healwort) {
                let mut plant = Object::at(crop.name(), x, z, 0);
                plant.zone_crop = true;
                plant.work_order = Some(sowing_progress);
                if let Some(i) = plot {
                    m.objects[i] = plant;
                } else {
                    m.objects.push(plant);
                }
            } else {
                let Some(plant) = crate::ecology::sapling(crop.seed(), ivec2(x, z)) else {
                    return false;
                };
                if !m.objects.iter().enumerate().all(|(i, o)| {
                    Some(i) == plot
                        || o.level != 0
                        || o.elevation != 0.
                        || o.person.is_some()
                        || o.decor
                        || !m.intersects(o, &plant)
                }) {
                    return false;
                }
                if let Some(i) = plot {
                    m.objects[i] = plant;
                } else {
                    m.objects.push(plant);
                }
            }
        }
        CropWork::Tend => {
            let Some(i) = plot else { return false };
            let plot = &mut m.objects[i];
            plot.zone_crop = true;
            plot.tended += 1;
            if let Some(stage) = &mut plot.work_order {
                *stage = (*stage + research.tending_progress()).min(1.);
            }
        }
        CropWork::Harvest => {
            let Some(i) = plot else { return false };
            let plot = &mut m.objects[i];
            plot.zone_crop = true;
            plot.work_order = Some(0.);
            plot.tended = 0;
            let crop = annual_crop(plot);
            let (item, count) = match crop {
                Crop::Cotton => (crate::inventory::COTTON, 3),
                Crop::Healwort => (crate::inventory::HERB,2),
                _ => (crate::inventory::GRAIN, research.grain_yield()),
            };
            let pos = vec3(
                x as f32 + 0.5,
                m.tile(x, z).height as f32 * 0.25 + 0.04,
                z as f32 + 0.5,
            );
            town_harvest::product(m, pos, item, count, 0);
            town_harvest::product(m, pos + Vec3::X * 0.25, crop.seed(), 2, 0);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        editor::Edit,
        settlement::{Tool, paint},
        town::Town,
    };

    fn farmer(map: &mut Map, qty: u16) {
        // Exclude foraging wildlife while checking exact yield on the soil.
        map.colony.fauna = crate::town_fauna::wilderness();
        let mut villager = Object::at("Villager", 0, 0, 0);
        let mut p = crate::town_colony::Person::new(map, &villager, map.objects.len());
        let mut f = crate::Fighter::new(0.);
        p.equipment.apply(&mut f);
        for slot in 0..20 { f.take_slot(slot); }
        if qty > 0 {
            f.store(Crop::Grain.seed(), qty, None, 0).unwrap();
            f.store(crate::inventory::HOE, 1, None, 0).unwrap();
        }
        p.equipment.sync(&f);
        villager.person = Some(Box::new(p));
        map.objects.push(villager);
    }

    #[test]
    fn batched_field_scan_matches_each_direct_order_after_edits() {
        let mut m = Map::blank(24);
        paint(&mut m, Tool::Growing, None, [-5,-4], [5,4]);
        let mut grain = Object::at("Grain", -4, 2, 0);
        grain.work_order = Some(1.);
        m.objects.push(grain);
        let mut row = Object::at("Bench", 0, 0, 0);
        row.w = 3;
        row.missing.push([1,0]);
        m.objects.push(row);
        let mut rotated = Object::at("Table", -1, -2, 0);
        rotated.diagonal = true;
        m.objects.push(rotated);
        m.objects.push(Object::at("Villager", 3, 1, 0));
        m.cell(ivec2(3,-3)).kind = "Water".into();
        for stage in [1., 0.5, 0.] {
            m.objects[0].work_order = Some(stage);
            let scanned: Vec<_> = crop_jobs(&m).map(|j| (j.at, j.action)).collect();
            let separate: Vec<_> = m.plan.zones[0].cells.iter()
                .filter_map(|&at| crop_work(&m, at).map(|work| (at, work))).collect();
            assert_eq!(scanned, separate);
            assert!(!scanned.is_empty());
        }
    }

    #[test]
    fn crop_order_requires_seed_consumes_it_and_theft_clears_the_sowing() {
        use crate::town_colony::context::{self, Command, Target};
        let mut town = Town {
            map: Map::blank(20),
            ..default()
        };
        let at = [1, 0];
        paint(&mut town.map, Tool::Growing, None, at, at);
        farmer(&mut town.map, 0);
        let target = Target::Ground(at);
        let cmd = Command::Crop(CropWork::Sow);
        let (_, entries) = context::options(&town.map, 0, target).unwrap();
        assert!(entries.iter().any(|e| e.command == cmd));
        assert!(context::issue(&mut town.map, 0, target, cmd).is_err());
        town.map.objects.clear();
        farmer(&mut town.map, 1);
        context::issue(&mut town.map, 0, target, cmd).unwrap();
        crate::town_colony::test_advance(&mut town, &mut Edit::default(), 75);
        assert_eq!(seed_stock(&town.map, Crop::Grain), 0);
        assert!(
            town.map
                .objects
                .iter()
                .any(|o| o.pos().to_array() == at && o.zone_crop)
        );
        let plot = town.map.objects.iter_mut().find(|o| o.zone_crop).unwrap();
        plot.work_order = Some(0.1);
        assert_eq!(steal_seed(&mut town.map, at), Some(Crop::Grain.seed()));
        assert_eq!(steal_seed(&mut town.map, at), None);
    }

    #[test]
    fn growing_zone_sows_extension_before_replanting_old_ground() {
        let mut town = Town {
            map: Map::blank(20),
            ..default()
        };
        let mut edit = Edit::default();
        farmer(&mut town.map, 2);
        let original = [1, 0];
        let extension = [2, 0];
        let (zone, _) = paint(&mut town.map, Tool::Growing, None, original, original);
        assert!(finish_crop(&mut town.map, original, CropWork::Sow));
        town.map.objects[1].work_order = Some(0.);
        assert_eq!(
            paint(&mut town.map, Tool::Expand, zone, extension, extension).0,
            zone
        );
        assert_eq!(crop_work(&town.map, extension), Some(CropWork::Sow));

        crate::town_colony::test_advance(&mut town, &mut edit, 35);
        assert!(
            town.map
                .objects
                .iter()
                .any(|o| ground_crop(o, extension) && o.zone_crop)
        );
        assert_eq!(town.map.objects[1].work_order, Some(0.));

        crate::town_colony::test_advance(&mut town, &mut edit, 60);
        assert!(town.map.objects[1].work_order.unwrap() > 0.);
    }

    #[test]
    fn previous_crop_matures_before_the_new_selection_and_seed_choice_survives_reload() {
        let mut map = Map::blank(20);
        let at = [1, 0];
        paint(&mut map, Tool::Growing, None, at, at);
        assert!(finish_crop(&mut map, at, CropWork::Sow));
        assert_eq!(map.objects[0].kind, "Grain");

        map.plan.zones[0].growing.as_mut().unwrap().crop = Crop::Cotton;
        map.objects[0].work_order = Some(1.);
        assert!(finish_crop(&mut map, at, CropWork::Harvest));
        assert_eq!(map.drops[0].loot.item, crate::inventory::GRAIN);
        assert!(finish_crop(&mut map, at, CropWork::Sow));
        assert_eq!(map.objects[0].kind, "Cotton");

        let mut map: Map = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
        assert_eq!(
            map.plan.zones[0].growing.as_ref().unwrap().crop,
            Crop::Cotton
        );
        map.objects[0].work_order = Some(0.33);
        assert!(finish_crop(&mut map, at, CropWork::Tend));
        map.objects[0].work_order = Some(0.67);
        assert!(finish_crop(&mut map, at, CropWork::Tend));
        map.objects[0].work_order = Some(1.);
        assert!(finish_crop(&mut map, at, CropWork::Harvest));
        assert_eq!(map.drops[2].loot.item, crate::inventory::COTTON);
        assert_eq!(map.drops[2].loot.qty, 3);
        assert!(map.drops[2].valid());
        assert_eq!(map.drops[3].loot.item, Crop::Cotton.seed());
        assert_eq!(crop_work(&map, at), Some(CropWork::Sow));
        assert!(!finish_crop(&mut map, at, CropWork::Harvest));

        let old: Growing = serde_json::from_str(r#"{"sow":true,"harvest":true}"#).unwrap();
        assert_eq!(old.crop, Crop::Grain);
    }

    #[test]
    fn perennial_seed_choices_create_their_matching_plant() {
        for (crop, kind) in [
            (Crop::RedBerry, "Red berry bush"),
            (Crop::Blueberry, "Blueberry bush"),
            (Crop::Blackberry, "Blackberry bush"),
            (Crop::Apple, "Apple tree"),
            (Crop::Oak, "Tree"),
            (Crop::Pine, "Pine"),
        ] {
            let mut map = Map::blank(20);
            let at = [1, 0];
            paint(&mut map, Tool::Growing, None, at, at);
            map.plan.zones[0].growing.as_mut().unwrap().crop = crop;
            assert_eq!(sow_seed(&map, at), Some(crop.seed()));
            assert!(finish_crop(&mut map, at, CropWork::Sow));
            assert_eq!(&map.objects[0].kind, kind);
            assert_eq!(crop_work(&map, at), None);
        }
    }

    #[test]
    fn growing_zone_bounds_edits_and_policy_round_trip() {
        let mut m = Map::blank(20);
        m.cell(ivec2(1, 1)).kind = "Water".into();
        m.objects.push(Object::at("Rock", 1, 0, 0));
        let (stock, _) = paint(&mut m, Tool::Stockpile, None, [0, 1], [0, 1]);
        let (farm, _) = paint(&mut m, Tool::Growing, None, [0, 0], [1, 1]);
        assert_ne!(stock, farm);
        assert_eq!(m.plan.zone_at([0, 0]), None);
        let field = m.plan.area_at([0, 0]).unwrap();
        assert_eq!(field.cells.len(), 1);
        assert!(!field.accepts(crate::inventory::GRAIN));
        let (_, _) = paint(&mut m, Tool::Expand, farm, [-1, 0], [0, 0]);
        let (_, _) = paint(&mut m, Tool::Shrink, farm, [0, 0], [0, 0]);
        let zone = m
            .plan
            .zones
            .iter_mut()
            .find(|z| Some(z.id) == farm)
            .unwrap();
        assert_eq!(zone.cells, [[-1, 0]].into_iter().collect());
        zone.growing.as_mut().unwrap().sow = false;
        zone.color = 4;
        zone.hidden = true;
        let loaded: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(m.plan, loaded.plan);
        assert_eq!(crop_work(&loaded, [-1, 0]), None);
    }

    #[test]
    fn completed_discoveries_change_the_actual_crop_cycle() {
        let mut m = Map::blank(20);
        m.objects.push(Object::at("Villager", 0, 0, 0));
        for project in 0..super::super::discoveries::PROJECTS.len() {
            m.plan.research.select(project);
            super::super::discoveries::advance(&mut m);
            m.colony.fish_growth_days += 0.125;
            super::super::discoveries::advance(&mut m);
        }
        let farm = [1, 0];
        paint(&mut m, Tool::Growing, None, farm, farm);
        assert!(finish_crop(&mut m, farm, CropWork::Sow));
        assert_eq!(m.objects[1].work_order, Some(0.1));
        m.objects[1].work_order = Some(0.5);
        assert!(finish_crop(&mut m, farm, CropWork::Tend));
        assert_eq!(m.objects[1].work_order, Some(0.62));
        m.objects[1].work_order = Some(1.);
        assert!(finish_crop(&mut m, farm, CropWork::Harvest));
        assert_eq!(m.drops[0].loot.qty, 4);
    }

    #[test]
    fn growing_zone_sows_and_delivers_harvest_only_when_allowed() {
        let mut town = Town {
            map: Map::blank(20),
            ..default()
        };
        let mut edit = Edit::default();
        town.map.colony.minutes = 720.;
        farmer(&mut town.map, 1);
        let farm = [1, 0];
        paint(&mut town.map, Tool::Growing, None, farm, farm);
        crate::town_colony::test_advance(&mut town, &mut edit, 50);
        assert_eq!(town.map.objects.len(), 2);
        assert!(town.map.objects[1].zone_crop);
        assert!(town.map.objects[1].work_order.unwrap() > 0.);
        town.map.objects[1].work_order = Some(1.);
        town.map.plan.zones[0].growing.as_mut().unwrap().harvest = false;
        crate::town_colony::test_advance(&mut town, &mut edit, 85);
        assert!(town.map.drops.is_empty());
        let growing = town.map.plan.zones[0].growing.as_mut().unwrap();
        growing.harvest = true;
        growing.sow = false;
        crate::town_colony::test_advance(&mut town, &mut edit, 150);
        // Without an accepting pile the farmer keeps the grain. Seeds stay on the soil.
        assert_eq!(town.map.drops.len(), 1, "crop {:?}, progress {:?}, task {}",
            crop_work(&town.map, farm), town.map.objects[1].work_order,
            town.map.objects[0].person.as_ref().unwrap().activity());
        assert_eq!(town.map.drops[0].loot.item, crate::inventory::WHEAT_SEED);
        assert_eq!(town.map.drops[0].loot.qty, 2);
        let mut f = crate::town_health::fighter(&town.map.objects[0]);
        assert_eq!(std::iter::from_fn(|| f.carried(&[crate::inventory::GRAIN])).count(), 3);
        assert_eq!(town.map.objects[1].work_order, Some(0.));
        paint(&mut town.map, Tool::Delete, None, farm, farm);
        crate::town_colony::test_advance(&mut town, &mut edit, 50);
        assert_eq!(town.map.objects[1].work_order, Some(0.));
    }
}
