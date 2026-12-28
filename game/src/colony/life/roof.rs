//! Shelter effects use the physical station or bed tile, even if its approach is outdoors.
use super::*;
use crate::town::LEVEL;

// During rain the fog mask, flames and worker AI all query the same roofs.
// Cache only the structural candidates, never a worker's changing position.
#[derive(Clone, PartialEq)]
pub(crate) struct RainCover {
    revision: u64,
    roofs: Vec<(usize, bevy::math::Affine3A, f32)>,
}

fn shelter(o: &Object) -> bool {
    o.work_order.is_none() && o.build_step.is_none() && (crate::town::home(o) || o.kind == "Floor")
}

impl Town {
    pub(crate) fn refresh_rain_cover(&mut self) {
        if crate::town_weather::precipitation(self.weather).0 <= 0. {
            self.map.rain_cover = None;
            return;
        }
        if self.map.rain_cover.as_ref().is_some_and(|c| c.revision == self.revision) {
            return;
        }
        let m = &self.map;
        let roofs = m.objects.iter().enumerate().filter(|(_, o)| shelter(o))
            .map(|(i, o)| (i, m.frame(o).compute_affine().inverse(), m.base(o))).collect();
        self.map.rain_cover = Some(RainCover { revision: self.revision, roofs });
    }
}

fn under(o: &Object, local: Vec3, floor: f32, height: f32) -> bool {
    if !shelter(o) { return false; }
    let cell = tile(local);
    o.contains(cell) && if o.kind == "Floor" {
        floor > height
    } else {
        o.roof_at(cell) != 3 && floor + LEVEL > height
    }
}

impl Map {
    pub(crate) fn torch_lit(&self, base: Vec3) -> bool {
        self.rain_cover.as_ref().is_none_or(|cover| {
            cover.roofs.iter().any(|&(i, inverse, floor)| {
                self.objects.get(i).is_some_and(|o| {
                    under(o, inverse.transform_point3(base), floor,
                        base.y + crate::town_fire::TORCH_WICK)
                })
            })
        })
    }
}

fn covered(m: &Map, at: Vec3) -> bool {
    if let Some(cover) = &m.rain_cover {
        return cover.roofs.iter().any(|&(i, inverse, floor)| {
            m.objects.get(i).is_some_and(|o| under(o, inverse.transform_point3(at), floor, at.y + 0.75))
        });
    }
    m.objects.iter().filter(|o| shelter(o)).any(|o| {
        under(o, m.frame(o).compute_affine().inverse().transform_point3(at), m.base(o), at.y + 0.75)
    })
}

fn bed_position(m: &Map, p: &Person) -> Vec3 {
    p.bed
        .and_then(|i| m.objects.get(i))
        .filter(|bed| beds::is_bed(bed))
        .map_or(p.position, |bed| cooking::position(m, bed))
}

/// Uncovered beds take 11% longer to rest in when dry and 33% longer in
/// precipitation. Shelter preserves the normal recovery rate.
pub(super) fn rest_rate(m: &Map, p: &Person, weather: [i32; 3]) -> f32 {
    let shelter = if covered(m, bed_position(m, p)) {
        1.
    } else if weather[1] > 0 {
        0.75
    } else {
        0.90
    };
    let room = p.bed.and_then(|i| m.objects.get(i))
        .map_or(1., |bed| crate::town_rooms::factor(m, bed, "rest"));
    shelter * room
}

pub(super) fn bed_comfort(m: &Map, p: &Person) -> f32 {
    let at = bed_position(m, p);
    let comfort = if covered(m, at) {
        watch_bed_privacy(m, p).unwrap_or(95.)
    } else if p.care.wet > 30. || p.equipment.clothing_wetness() > 30 {
        50.
    } else {
        75.
    };
    comfort - 15. * privy::privy_odor(m, at)
}

fn watch_bed_privacy(m: &Map, p: &Person) -> Option<f32> {
    if !m.colony.fauna.wilderness || p.care.resting {
        return None;
    }
    let bed = m.objects.get(p.bed?)?;
    if bed.kind != "Bed" || bed.medical || bed.group == 0 {
        return None;
    }
    let room = m.objects.iter().find(|o| {
        o.kind == "Room"
            && o.group == bed.group
            && o.level == bed.level
            && o.contains(bed.pos())
            && o.roof_at(bed.pos()) != 3
    })?;
    let count = m
        .objects
        .iter()
        .filter(|other| {
            other.kind == "Bed"
                && !other.medical
                && other.group == room.group
                && other.level == room.level
                && room.contains(other.pos())
        })
        .take(3)
        .count();
    Some(match count {
        1 => 100.,
        2 => 90.,
        _ => 80.,
    })
}

/// Covered production runs at the usual rate. Exposed stations and camp
/// crafting run at 95% in dry weather, or 75% during precipitation.
pub(super) fn production_rate(m: &Map, p: &Person, j: Job, weather: [i32; 3]) -> f32 {
    let station_and_activity = match j.action {
        Cook { station } => m
            .objects
            .get(station)
            .map(|o| (o, if o.kind=="Butcher Table" { "butchery" } else { "cooking" })),
        Craft { station } => m.objects.get(station).map(|o| {
            let activity = match o.kind.as_str() {
                "Sawbench" | "Carpentry Bench" => "woodworking",
                "Spinner" | "Tailoring Table" => "tailoring",
                "Tanning Rack" => "tanning",
                "Butcher Table" => "butchery",
                _ => "crafting",
            };
            (o, activity)
        }),
        Camp(watch::Task::Bakery(_)) => m.objects.iter().find(|o| {
            o.pos() == j.at && matches!(o.kind.as_str(), "Grain Grinder" | "Stove" | "Firepit" | "Fireplace")
                && cooking::at_station(m, o, p.position)
        }).map(|o| (o, "baking")),
        Camp(watch::Task::Make(_)) => None,
        _ => return 1.,
    };
    let at = match j.action {
        Cook { station } | Craft { station } => m
            .objects
            .get(station)
            .map_or(p.position, |o| cooking::position(m, o)),
        Camp(watch::Task::Bakery(_)) => m
            .objects
            .iter()
            .find(|o| {
                o.pos() == j.at
                    && matches!(
                        o.kind.as_str(),
                        "Grain Grinder" | "Stove" | "Firepit" | "Fireplace"
                    )
                    && cooking::at_station(m, o, p.position)
            })
            .map_or(p.position, |o| cooking::position(m, o)),
        Camp(watch::Task::Make(_)) => {
            let ground = m.tile(j.at.x, j.at.y).height as f32 * 0.25;
            vec3(j.at.x as f32 + 0.5, ground, j.at.y as f32 + 0.5)
        }
        _ => return 1.,
    };
    let weather_rate = if covered(m, at) {
        1.
    } else if weather[1] > 0 {
        0.75
    } else {
        0.95
    };
    station_and_activity.map_or(weather_rate, |(station, activity)|
        weather_rate * crate::town_rooms::factor(m, station, activity))
}
