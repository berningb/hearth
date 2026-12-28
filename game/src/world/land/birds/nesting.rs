//! A breeding bird owns its nest. Persist progress, rebuild only the visual layers.
use super::*;
use crate::town_fauna::creatures::Life;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Nest {
    pub(super) crown: [f32; 3],
    layers: u8,
    hatch: Option<f64>,
    empty: bool,
    #[serde(default)]
    stick: Option<[f32; 3]>,
    #[serde(default)]
    carrying: bool,
    #[serde(default)]
    material: Option<usize>,
    #[serde(default)]
    lining: Option<usize>,
    #[serde(default)]
    tree: Option<[i32; 2]>,
    #[serde(default)]
    abandoned: Option<f64>,
}

impl Flight {
    pub(crate) fn nest_target(&self, m: &Map) -> Option<(usize, Vec3)> {
        let n = self.nest.as_ref()?;
        if n.layers == 0 {
            return None;
        }
        let crown = Vec3::from_array(n.crown);
        let at = n.tree.or_else(|| tree_at(m, crown))?;
        let i = m.objects.iter().position(|o| {
            o.pos().to_array() == at
                && o.level == 0
                && o.group == 0
                && TREES.contains(&o.kind.as_str())
        })?;
        Some((i, crown))
    }

    pub(super) fn carried_material(&self) -> Option<usize> {
        let n = self.nest.as_ref()?;
        n.carrying
            .then_some(n.material.unwrap_or(crate::inventory::STICK))
    }

    pub(super) fn lose_material(&mut self) -> Option<usize> {
        let material = self.carried_material()?;
        let n = self.nest.as_mut().unwrap();
        n.carrying = false;
        n.material = None;
        Some(material)
    }

    pub(super) fn build_trip(&mut self, m: &Map) -> Option<(Vec3, bool)> {
        let pos = self.position();
        let preferred = match self.species() {
            "Thrush" => crate::inventory::LEAF,
            "Sparrow" => crate::inventory::FEATHERS,
            _ => crate::inventory::STICK,
        };
        let n = self.nest.as_mut()?;
        if n.layers >= 3 {
            return None;
        }
        if n.carrying {
            return Some((Vec3::from_array(n.crown), false));
        }
        let (stick, at, material) = m
            .drops
            .iter()
            .filter(|d| {
                (d.loot.item == crate::inventory::STICK
                    || n.layers == 2 && d.loot.item == preferred)
                    && available(m, d)
            })
            .filter_map(|d| {
                let p = Vec3::from_array(d.at);
                if p.distance_squared(Vec3::from_array(n.crown)) > 30. * 30. {
                    return None;
                }
                Some((d.at, ground_roost(m, p)?, d.loot.item))
            })
            .min_by(|a, b| {
                let score = |(_, landing, item): &([f32; 3], Vec3, usize)| {
                    landing.distance_squared(pos) + if *item == preferred { 0. } else { 12. }
                };
                score(a).total_cmp(&score(b))
            })?;
        n.stick = Some(stick);
        n.material = Some(material);
        Some((at, true))
    }

    pub(super) fn perch_offset(&self) -> Vec3 {
        // Leave space for the chick when the adult lands on the rim.
        if self
            .nest
            .as_ref()
            .is_some_and(|n| n.empty && n.crown == self.to.to_array())
        {
            let u = ((self.elapsed - self.duration + 0.5) * 2.).clamp(0., 1.);
            vec3(-0.21, 0.04, 0.) * u
        } else {
            Vec3::ZERO
        }
    }

    pub(crate) fn activity(&self) -> &'static str {
        if self.fledge.is_some() {
            return "Nestling";
        }
        match &self.nest {
            Some(n) if n.empty && n.hatch.is_none() => "Perched",
            Some(n) if n.empty => "Tending chick",
            Some(n) if n.hatch.is_some() => "Incubating",
            Some(_) => "Building nest",
            None if self.cargo.is_some() => "Carrying food",
            None if self.foraging.is_some() => "Foraging",
            None => match self.species() {
                "Thrush" => "Thrush perched",
                "Sparrow" => "Sparrow perched",
                _ => "Jay perched",
            },
        }
    }
}

fn available(m: &Map, d: &crate::town_pack::Drop) -> bool {
    if d.embedded.is_some() || !d.valid() {
        return false;
    }
    let p = Vec3::from_array(d.at);
    let at = p.xz().floor().as_ivec2();
    m.inside(at)
        && m.tile(at.x, at.y).kind != "Water"
        && (p.y - m.tile(at.x, at.y).height as f32 * 0.25).abs() < 0.2
        && m.plan.zone_at(at.to_array()).is_none()
        && !crate::settlement::forbidden(m, at.to_array())
        && !m.plan.orders.iter().any(|o| o.at == at.to_array())
        && !crate::town_colony::claimed_drop(m, d)
}

fn tree_at(m: &Map, crown: Vec3) -> Option<[i32; 2]> {
    m.objects
        .iter()
        .filter(|o| {
            TREES.contains(&o.kind.as_str())
                && o.level == 0
                && o.group == 0
                && !o.decor
                && !o.dead()
        })
        .filter(|o| o.center().xz().distance_squared(crown.xz()) < 4.)
        .min_by(|a, b| {
            a.center()
                .xz()
                .distance_squared(crown.xz())
                .total_cmp(&b.center().xz().distance_squared(crown.xz()))
        })
        .map(|o| o.pos().to_array())
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Harvest {
    pub owner: u32,
    pub at: [i32; 2],
    pub item: usize,
    pub crown: Vec3,
}
impl Harvest {
    pub fn base(self, m: &Map) -> Vec3 {
        let [x, z] = self.at;
        vec3(
            x as f32 + 0.5,
            m.tile(x, z).height as f32 * 0.25,
            z as f32 + 0.5,
        )
    }
    pub fn current(self, m: &Map) -> bool {
        harvest_at(m, self.at) == Some(self)
    }
    pub fn take(self, m: &mut Map) -> Option<()> {
        if !self.current(m) {
            return None;
        }
        let b = m
            .objects
            .iter_mut()
            .filter_map(|o| o.flight.as_mut())
            .find(|b| b.id == self.owner)?;
        if self.item == crate::inventory::EGG {
            let n = b.nest.as_mut()?;
            n.empty = true;
            n.hatch = None;
        } else {
            b.nest = None;
        }
        Some(())
    }
}

pub(crate) fn inspection(m: &Map, at: [i32; 2]) -> Option<(Vec3, usize, String)> {
    m.objects.iter().find_map(|o| {
        let n = o.flight.as_ref()?.nest.as_ref()?;
        let crown = Vec3::from_array(n.crown);
        if n.tree.or_else(|| tree_at(m, crown)) != Some(at) {
            return None;
        }
        let (item, status) = if n.layers < 3 {
            (
                crate::inventory::BIRD_NEST,
                format!("Under construction  ·  {} of 3 deliveries", n.layers),
            )
        } else if !n.empty {
            (crate::inventory::EGG, "One egg  ·  Incubating".into())
        } else if n.hatch.is_some() {
            (
                crate::inventory::BIRD_NEST,
                "Occupied  ·  Chick growing".into(),
            )
        } else {
            (
                crate::inventory::BIRD_NEST,
                "Empty  ·  Ready to collect".into(),
            )
        };
        Some((crown, item, status))
    })
}

pub(crate) fn harvest_at(m: &Map, at: [i32; 2]) -> Option<Harvest> {
    if !m.objects.iter().any(|o| {
        o.pos().to_array() == at
            && TREES.contains(&o.kind.as_str())
            && o.level == 0
            && !o.dead()
            && o.harvest.as_ref().is_none_or(|h| h.fall == 0.)
    }) {
        return None;
    }
    m.objects.iter().find_map(|o| {
        let b = o.flight.as_ref()?;
        let n = b.nest.as_ref()?;
        if n.layers != 3 || (n.empty && n.hatch.is_some()) || (o.dead() && n.abandoned.is_none()) {
            return None;
        }
        let crown = Vec3::from_array(n.crown);
        if n.tree.or_else(|| tree_at(m, crown)) != Some(at) {
            return None;
        }
        Some(Harvest {
            owner: b.id,
            at,
            crown,
            item: if n.empty {
                crate::inventory::BIRD_NEST
            } else {
                crate::inventory::EGG
            },
        })
    })
}

// A corpse can be converted to loot before another flight update.
pub(crate) fn on_removal(map: &mut Map, i: usize) {
    let Some(f) = map.objects[i].flight.as_mut() else {
        return;
    };
    let pos = f.position();
    let cargo = f.cargo.take();
    let nest = f.nest.take();
    if let Some(c) = cargo {
        crate::ecology::spill(map, pos, c.seed);
    }
    if let Some(n) = nest {
        use crate::inventory::{EGG, STICK};
        let top = Vec3::from_array(n.crown);
        if n.carrying {
            crate::ecology::spill(map, pos, n.material.unwrap_or(STICK));
        }
        if !n.empty && n.layers == 3 {
            crate::ecology::spill(map, top, EGG);
        }
        for k in 0..n.layers {
            let item = if k == 2 {
                n.lining.unwrap_or(STICK)
            } else {
                STICK
            };
            crate::ecology::spill(map, top + Vec3::X * (0.2 * k as f32), item);
        }
    }
}

pub(super) fn decay_abandoned(map: &mut Map, dt: f32) -> bool {
    if dt <= 0. {
        return false;
    }
    let day = map.colony.fish_growth_days;
    let mut spills = Vec::new();
    let mut changed = false;
    for object in &mut map.objects {
        let dead = object.dead();
        let Some(flight) = object.flight.as_mut() else {
            continue;
        };
        if dead && let Some(cargo) = flight.cargo.take() {
            spills.push((flight.position(), cargo.seed));
        }
        let body_pos = flight.position();
        let Some(nest) = flight.nest.as_mut() else {
            continue;
        };
        if !(dead || nest.empty && nest.hatch.is_none()) {
            continue;
        }
        let crown = Vec3::from_array(nest.crown);
        if nest.abandoned.is_none() {
            if dead && nest.layers == 3 && !nest.empty {
                spills.push((crown, crate::inventory::EGG));
            }
            if nest.carrying {
                spills.push((body_pos, nest.material.unwrap_or(crate::inventory::STICK)));
                nest.carrying = false;
            }
            nest.empty = true;
            nest.hatch = None;
            nest.abandoned = Some(day + if dead { 0.60 } else { 1.2 });
            changed = true;
        }
        if nest.abandoned.is_some_and(|when| day >= when) {
            for i in 0..nest.layers {
                let item = if i == 2 {
                    nest.lining.unwrap_or(crate::inventory::STICK)
                } else {
                    crate::inventory::STICK
                };
                spills.push((crown + Vec3::X * (0.21 * f32::from(i)), item));
            }
            flight.nest = None;
            changed = true;
        }
    }
    for (pos, item) in spills {
        crate::ecology::spill(map, pos, item);
        changed = true;
    }
    changed
}

pub(super) fn advance(map: &mut Map, ids: &[usize], trees: &[Vec3], next_id: &mut u32, dt: f32) {
    let day = map.colony.fish_growth_days;
    let mut population = ids.len();
    let mut sites: Vec<_> = map
        .objects
        .iter()
        .filter_map(|o| Some(o.flight.as_ref()?.nest.as_ref()?.crown))
        .collect();
    for &i in ids {
        let o = &map.objects[i];
        let Some(b) = o.flight.as_ref() else { continue };
        if b.nest
            .as_ref()
            .is_some_and(|n| !trees.contains(&Vec3::from_array(n.crown)))
        {
            let n = map.objects[i].flight.as_mut().unwrap().nest.take().unwrap();
            let tile = n
                .tree
                .unwrap_or_else(|| Vec3::from_array(n.crown).xz().floor().as_ivec2().to_array());
            if map.inside(IVec2::from_array(tile)) {
                let [x, z] = tile;
                let pos = vec3(
                    x as f32 + 0.5,
                    map.tile(x, z).height as f32 * 0.25,
                    z as f32 + 0.5,
                );
                use crate::inventory::{BIRD_NEST, EGG, STICK};
                use crate::town_harvest::product;
                if n.layers == 3 {
                    product(map, pos, BIRD_NEST, 1, 0);
                    if !n.empty {
                        product(map, pos + Vec3::X * 0.3, EGG, 1, 0);
                    }
                } else {
                    let count = u16::from(n.layers);
                    if n.carrying {
                        product(map, pos + Vec3::X * 0.3, n.material.unwrap_or(STICK), 1, 0);
                    }
                    if count > 0 {
                        product(map, pos, STICK, count, 0);
                    }
                }
            }
            continue;
        }
        if dt <= 0. {
            continue;
        }
        let perched = b.perch && !b.ground && b.elapsed >= b.duration && trees.contains(&b.to);
        if b.nest.is_none() {
            if !perched
                || population + sites.len() >= 14
                || sites.len() >= 4
                || sites.contains(&b.to.to_array())
                || o.animal_order.is_some()
                || !o.animal_life.as_ref().is_some_and(|l| l.nesting(true))
            {
                continue;
            }
            let crown = b.to.to_array();
            if !ids.iter().any(|&j| {
                let male = &map.objects[j];
                male.animal_order.is_none()
                    && male.animal_life.as_ref().is_some_and(|l| l.nesting(false))
                    && male
                        .flight
                        .as_ref()
                        .is_some_and(|f| f.position().distance_squared(b.to) < 24. * 24.)
            }) {
                continue;
            }
            sites.push(crown);
            let tree = tree_at(map, b.to);
            let o = &mut map.objects[i];
            o.animal_life.as_mut().unwrap().brood();
            o.flight.as_mut().unwrap().nest = Some(Nest {
                crown,
                layers: 0,
                tree,
                stick: None,
                carrying: false,
                material: None,
                lining: None,
                hatch: None,
                empty: false,
                abandoned: None,
            });
            continue;
        }
        if b.ground
            && b.perch
            && b.elapsed >= b.duration + 0.5
            && let Some(stick) = b.nest.as_ref().and_then(|n| n.stick)
        {
            let found = map.drops.iter().position(|d| {
                let material = b
                    .nest
                    .as_ref()
                    .and_then(|n| n.material)
                    .unwrap_or(crate::inventory::STICK);
                let same = d.at == stick
                    || material == crate::inventory::LEAF
                        && Vec3::from_array(d.at).distance_squared(Vec3::from_array(stick)) < 0.12;
                same && d.loot.item == material
                    && available(map, d)
                    && Vec3::from_array(stick).distance_squared(b.to) < 0.25
            });
            if let Some(k) = found {
                map.drops[k].loot.qty -= 1;
                if map.drops[k].loot.qty == 0 {
                    map.drops.remove(k);
                }
            }
            let n = map.objects[i]
                .flight
                .as_mut()
                .unwrap()
                .nest
                .as_mut()
                .unwrap();
            n.stick = None;
            n.carrying = found.is_some();
        }
        let b = map.objects[i].flight.as_mut().unwrap();
        let n = b.nest.as_mut().unwrap();
        let home = perched && b.to.to_array() == n.crown;
        if home && n.carrying && n.layers < 3 {
            n.carrying = false;
            n.layers += 1;
            if n.layers == 3 {
                n.lining = n.material.filter(|&i| i != crate::inventory::STICK);
            }
            n.material = None;
            if n.layers == 3 {
                n.hatch = Some(day + 0.45);
            }
        }
        let Some(due) = n.hatch else {
            continue;
        };
        if day < due {
            continue;
        }
        if n.empty {
            n.hatch = None;
            continue;
        }
        if !home || population >= 14 {
            continue;
        }
        let at = Vec3::from_array(n.crown);
        let tile = at.xz().floor().as_ivec2();
        let wait = day + 0.28;
        n.empty = true;
        n.hatch = Some(wait);
        *next_id += 1;
        let seed = scatter(*next_id as i32, b.seed as i32);
        let mut chick = crate::town::Object::at("Bird", tile.x, tile.y, 0);
        let mut flight = Flight::settled(*next_id, at, seed, 0.);
        flight.ground = false;
        flight.fledge = Some(wait);
        chick.flight = Some(Box::new(flight));
        chick.animal_life = Some(Box::new(Life::bird(tile, 0., seed % 2 == 0)));
        map.objects.push(chick);
        map.colony.fauna.creature_revision += 1;
        population += 1;
    }
}

pub(crate) fn twig_pose(row: u8, j: usize) -> Transform {
    let angle = TAU * j as f32 / 7. + row as f32 * 0.43;
    let r = 0.128 + row as f32 * 0.035;

    Transform::from_xyz(r * angle.cos(), row as f32 * 0.032, -r * angle.sin())
        .with_rotation(
            Quat::from_rotation_y(angle) * Quat::from_rotation_x(0.13 * (angle * 3.).sin()),
        )
        .with_scale(vec3(0.45, 0.61, 0.32))
}
#[derive(Default)]
pub(super) struct Display(std::collections::HashMap<u32, (Entity, [f32; 3], u8)>);
impl Display {
    pub(super) fn clear(&mut self, c: &mut Commands) {
        for (_, (e, _, _)) in self.0.drain() {
            c.entity(e).try_despawn();
        }
    }
    pub(super) fn sync(
        &mut self,
        c: &mut Commands,
        map: &Map,
        ids: &[usize],
        kit: &crate::town_fish::Kit,
        visibility: &mut Query<&mut Visibility>,
        edit: &crate::editor::Edit,
    ) {
        self.0.retain(|id, (e, crown, stage)| {
            let keep = visibility.contains(*e)
                && ids.iter().any(|&i| {
                    map.objects[i].flight.as_ref().is_some_and(|b| {
                        b.id == *id
                            && b.nest
                                .as_ref()
                                .is_some_and(|n| n.crown == *crown && n.stage() == *stage)
                    })
                });
            if !keep {
                c.entity(*e).try_despawn();
            }
            keep
        });
        for &i in ids {
            let Some(b) = map.objects[i].flight.as_ref() else {
                continue;
            };
            let Some(n) = &b.nest else {
                continue;
            };
            if n.layers == 0 {
                continue;
            }
            let pos = Vec3::from_array(n.crown);
            let show = if map.view_floor.is_none()
                && map.fog.live(pos) && edit.player.as_ref().is_none_or(|p| p.sees(pos, 0))
            {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if let Some((root, _, _)) = self.0.get(&b.id) {
                if let Ok(mut v) = visibility.get_mut(*root) {
                    *v = show;
                }
                continue;
            }
            let root = c
                .spawn((
                    TownRoot,
                    Transform::from_translation(pos - Vec3::Y * 0.115),
                    show,
                ))
                .id();
            for row in 0..n.layers {
                for j in 0..7 {
                    let pose = twig_pose(row, j);
                    let twig = c.spawn((ChildOf(root), pose, Visibility::Inherited)).id();
                    if row == 2 && n.lining.is_some() {
                        if n.lining == Some(crate::inventory::LEAF) {
                            if let Some(leaf) = kit.surface[1].first() {
                                leaf.place(c, twig, Vec3::ZERO);
                            }
                        } else {
                            c.spawn((
                                ChildOf(twig),
                                Mesh3d(kit.egg.0.clone()),
                                MeshMaterial3d(kit.egg.1.clone()),
                                Transform::from_scale(vec3(0.22, 0.012, 0.056)),
                            ));
                        }
                    } else {
                        for part in &kit.river[2] {
                            part.place(c, twig, Vec3::ZERO);
                        }
                    }
                }
            }
            if n.layers == 3 && !n.empty {
                c.spawn((
                    ChildOf(root),
                    Mesh3d(kit.egg.0.clone()),
                    MeshMaterial3d(kit.egg.1.clone()),
                    Transform::from_xyz(0.069, 0.071, 0.)
                        .with_scale(vec3(0.052, 0.071, 0.052))
                        .with_rotation(Quat::from_rotation_z(-0.4)),
                ));
            }
            self.0.insert(b.id, (root, n.crown, n.stage()));
        }
    }
}
impl Nest {
    fn stage(&self) -> u8 {
        self.layers + self.empty as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nest_requires_returns_survives_reload_and_hatches_once() {
        let mut m = Map::blank(32);
        let crown = vec3(0.5, 3., 0.5);
        let mut next = 2;
        for id in 1..=2 {
            let mut o = crate::town::Object::at("Bird", 0, 0, 0);
            let mut b = Flight::settled(id, crown, id, 5.);
            b.ground = false;
            o.flight = Some(Box::new(b));
            o.animal_life = Some(Box::new(Life::bird(IVec2::ZERO, 2., id == 1)));
            m.objects.push(o);
        }
        advance(&mut m, &[0, 1], &[crown], &mut next, 0.1);
        assert_eq!(
            m.objects[0].flight.as_ref().unwrap().activity(),
            "Building nest"
        );
        assert_eq!(
            m.objects[0]
                .flight
                .as_ref()
                .unwrap()
                .nest
                .as_ref()
                .unwrap()
                .layers,
            0
        );
        crate::town_harvest::product(&mut m, vec3(3.5, 0., 0.5), crate::inventory::STICK, 3, 0);
        for _ in 0..3 {
            let mut b = m.objects[0].flight.take().unwrap();
            let (spot, ground) = b.build_trip(&m).unwrap();
            assert!(ground);
            b.ground = true;
            b.to = spot;
            b.elapsed = 1.;
            b.duration = 0.;
            m.objects[0].flight = Some(b);
            advance(&mut m, &[0, 1], &[crown], &mut next, 0.1);
            let b = m.objects[0].flight.as_mut().unwrap();
            assert_eq!(b.carried_material(), Some(crate::inventory::STICK));
            b.ground = false;
            b.to = crown;
            advance(&mut m, &[0, 1], &[crown], &mut next, 0.1);
        }
        assert!(m.drops.is_empty());
        let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(
            m.objects[0].flight.as_ref().unwrap().activity(),
            "Incubating"
        );
        use crate::town::Object;
        use crate::town_colony::{
            Person,
            context::{Command, Target, issue, options},
        };
        let mut collected = m.clone();
        collected.objects.push(Object::at("Tree", 0, 0, 0));
        let mut v = Object::at("Villager", -2, 0, 0);
        v.person = Some(Box::new(Person::new(&collected, &v, 3)));
        collected.objects.push(v);
        let egg = harvest_at(&collected, [0, 0]).unwrap();
        assert_eq!(egg.item, crate::inventory::EGG);
        let target = Target::Object(2);
        let cmd = Command::CollectNest(egg);
        assert!(
            options(&collected, 3, target)
                .unwrap()
                .1
                .iter()
                .any(|e| e.command == cmd)
        );
        issue(&mut collected, 3, target, cmd).unwrap();
        egg.take(&mut collected).unwrap();
        assert!(egg.take(&mut collected).is_none());
        let nest = harvest_at(&collected, [0, 0]).unwrap();
        assert_eq!(nest.item, crate::inventory::BIRD_NEST);
        nest.take(&mut collected).unwrap();
        assert!(harvest_at(&collected, [0, 0]).is_none());
        m.colony.fish_growth_days = 0.5;
        advance(&mut m, &[0, 1], &[crown], &mut next, 0.);
        assert_eq!(m.objects.len(), 2);
        advance(&mut m, &[0, 1], &[crown], &mut next, 0.1);
        advance(&mut m, &[0, 1, 2], &[crown], &mut next, 0.1);
        assert_eq!(m.objects.len(), 3);
        assert_eq!(m.objects[2].flight.as_ref().unwrap().activity(), "Nestling");
        advance(&mut m, &[0, 1, 2], &[], &mut next, 0.1);
        assert!(m.objects[0].flight.as_ref().unwrap().nest.is_none());
    }
}
