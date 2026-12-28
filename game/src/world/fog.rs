//! Settlement exploration belongs to the save. Current sight belongs to one
//! active map and updates when villagers move or lit torches change.
use crate::town::Map;
use bevy::prelude::*;
use std::sync::atomic::{AtomicU64, Ordering};

const RADIUS: i32 = 18;
const TORCH_RADIUS: i32 = RADIUS / 2;
const PATCH: i32 = crate::town_land::SIDE;
static NEXT: AtomicU64 = AtomicU64::new(1);
fn revision() -> u64 {
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Default, PartialEq)]
pub(crate) struct Fog {
    origin: IVec2,
    size: i32,
    observers: Vec<(IVec2, i32)>,
    pub(crate) pixels: Vec<u8>,
    patches: Vec<bool>,
    pub(crate) layout: u64,
    pub(crate) discovered: u64,
    pub(crate) sight: u64,
}

impl Fog {
    fn cell(&self, at: IVec2) -> Option<usize> {
        let p = at - self.origin;
        (p.min_element() >= 0 && p.max_element() < self.size)
            .then(|| (p.y * self.size + p.x) as usize)
    }

    pub(crate) fn visible(&self, at: IVec2) -> bool {
        self.size == 0 || self.cell(at).is_some_and(|i| self.pixels[i] == 255)
    }

    pub(crate) fn live(&self, point: Vec3) -> bool {
        self.visible(point.xz().floor().as_ivec2())
    }

    pub(crate) fn known(&self, at: IVec2) -> bool {
        self.size == 0 || self.cell(at).is_some_and(|i| self.pixels[i] != 0)
    }

    fn patch(&self, at: IVec2) -> usize {
        let p = (at - self.origin) / PATCH;
        (p.y * ((self.size + PATCH - 1) / PATCH) + p.x) as usize
    }

    pub(crate) fn drawn(&self, at: IVec2) -> bool {
        self.size == 0 || self.cell(at).is_some() && self.patches[self.patch(at)]
    }
}

impl Map {
    pub(crate) fn update_fog(&mut self, enabled: bool) {
        if !enabled || self.size <= 0 {
            if self.fog.size != 0 {
                self.fog = Fog::default();
            }
            return;
        }
        let origin = self.world_center - IVec2::splat(self.size / 2);
        let observers: Vec<_> = self
            .objects
            .iter()
            .filter_map(|o| {
                if o.kind != "Villager" || o.dead() || o.undead() {
                    return None;
                }
                Some((
                    o.person
                        .as_ref()
                        .map_or(o.pos(), |p| p.position.xz().floor().as_ivec2()),
                    RADIUS,
                ))
            })
            // Carried torches are already inside their villager's larger circle.
            // Only planted and wall-mounted torches can reveal additional land.
            .chain(self.drops.iter().filter_map(|drop| {
                if drop.loot.item != crate::inventory::TORCH
                    || drop.embedded.is_none()
                    || !drop.valid()
                {
                    return None;
                }
                let base = Vec3::from_array(drop.at);
                self.torch_lit(base)
                    .then_some((base.xz().floor().as_ivec2(), TORCH_RADIUS))
            }))
            .collect();
        let fog = &mut self.fog;
        let fresh = fog.size != self.size || fog.origin != origin;
        if !fresh && fog.observers == observers {
            return;
        }
        if fresh {
            let area = (self.size as usize).pow(2);
            let words = area.div_ceil(32);
            if self.exploration.len() != words {
                self.exploration = vec![0; words];
            }
            *fog = Fog {
                size: self.size,
                origin,
                pixels: vec![0; area],
                patches: vec![false; (self.size as usize).div_ceil(PATCH as usize).pow(2)],
                layout: revision(),
                ..default()
            };
            for i in 0..area {
                if self.exploration[i / 32] & (1 << (i % 32)) != 0 {
                    fog.pixels[i] = 96;
                    let at = origin + ivec2(i as i32 % self.size, i as i32 / self.size);
                    let patch = fog.patch(at);
                    fog.patches[patch] = true;
                }
            }
        } else {
            for pixel in &mut fog.pixels {
                *pixel = (*pixel).min(96);
            }
        }
        let mut expanded = false;
        let mut discovered = false;
        for &(center, radius) in &observers {
            for z in -radius..=radius {
                let reach = ((radius * radius - z * z) as f32).sqrt() as i32;
                for x in -reach..=reach {
                    let at = center + ivec2(x, z);
                    let Some(i) = fog.cell(at) else { continue };
                    if fog.pixels[i] == 0 {
                        discovered = true;
                        self.exploration[i / 32] |= 1 << (i % 32);
                        let patch = fog.patch(at);
                        expanded |= !fog.patches[patch];
                        fog.patches[patch] = true;
                    }
                    fog.pixels[i] = 255;
                }
            }
        }
        if discovered {
            fog.discovered = revision();
        }
        if expanded {
            fog.layout = revision();
        }
        fog.observers = observers;
        fog.sight = revision();
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::town::{Object, Town};
    use crate::town_pack::Drop;
    use crate::inventory::{Loot, TORCH};

    #[test]
    fn settlement_shared_sight_tracks_movement_and_remembers_only_explored_tiles() {
        let mut map = Map::blank(80);
        map.objects.push(Object::at("Villager", -10, 0, 0));
        map.objects.push(Object::at("Villager", 10, 0, 0));
        map.update_fog(true);
        let outside = ivec2(-29, 0);
        let edge = ivec2(-28, 0);
        assert!(map.fog.visible(edge));
        assert!(!map.fog.known(outside));
        assert!(!map.fog.visible(ivec2(-28, 1)));
        assert!(map.fog.visible(ivec2(28, 0)));
        assert!(map.fog.visible(IVec2::ZERO));
        let sight = map.fog.sight;
        map.update_fog(true);
        assert_eq!(map.fog.sight, sight);
        map.objects.remove(0);
        map.update_fog(true);
        assert!(map.fog.visible(IVec2::ZERO));
        assert!(map.fog.known(edge) && !map.fog.visible(edge));
        assert_eq!(map.fog.pixels[map.fog.cell(edge).unwrap()], 96);
        let mut restored: Map = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
        restored.update_fog(true);
        assert!(restored.fog.drawn(edge) && !restored.fog.live(vec3(-27.9, 0., 0.2)));
        assert!(!restored.fog.known(outside));
        assert!(restored.fog.live(vec3(28.1, 0., 0.2)));
        restored.update_fog(false);
        assert!(restored.fog.visible(outside));
        restored.update_fog(true);
        assert!(!restored.fog.known(outside));
        let mut fresh = Map::blank(80);
        fresh.update_fog(true);
        assert!(!fresh.fog.known(edge) && !fresh.fog.drawn(edge));
    }

    #[test]
    fn torch_sight_tracks_rain_shelter_reload_and_pickup() {
        let mut t = Town { map: Map::blank(40), ..default() };
        let base = vec3(0.5, 0., 0.5);
        t.map.drops.push(Drop {
            loot: Loot { item: TORCH, qty: 1, wear: 0, origin: 0, pack: None, fish: None },
            at: base.to_array(),
            embedded: None,
        });
        let edge = ivec2(9, 0);
        t.map.update_fog(true);
        assert!(!t.map.fog.known(edge));
        t.map.drops[0].embedded = Some([0.; 4]);
        t.map.update_fog(true);
        assert!(t.map.fog.visible(edge));
        assert!(!t.map.fog.known(ivec2(10, 0)));
        t.weather = [0, 100, 10];
        t.refresh_rain_cover();
        t.map.update_fog(true);
        assert!(!t.map.fog.visible(edge) && t.map.fog.known(edge));
        let mut roof = Object::at("Room", 0, 0, 0);
        roof.roof = 0;
        t.map.objects.push(roof);
        t.revision += 1;
        t.refresh_rain_cover();
        t.map.update_fog(true);
        assert!(t.map.fog.visible(edge));
        t.map.objects[0].roofs.push(([0, 0], 3));
        t.revision += 1;
        t.refresh_rain_cover();
        t.map.update_fog(true);
        assert!(!t.map.fog.visible(edge));
        t.map = serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
        t.refresh_rain_cover();
        t.map.update_fog(true);
        assert!(!t.map.fog.visible(edge) && t.map.fog.known(edge));
        t.weather = [0, 100, -5];
        t.refresh_rain_cover();
        t.map.update_fog(true);
        assert!(t.map.fog.visible(edge));
        t.map.drops.clear();
        t.map.update_fog(true);
        assert!(!t.map.fog.visible(edge) && t.map.fog.known(edge));
    }
}
