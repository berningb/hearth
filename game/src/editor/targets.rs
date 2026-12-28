use super::*;
use crate::town_fauna::Kind;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Target {
    Object(usize),
    Animal(usize),
    Fallen,
    Cart(usize),
    Trough(usize),
    Drop(usize),
    Debris(usize),
    Catch([i32; 3], usize),
    River(IVec2, usize),
}

impl Target {
    // All catalog items share this inspection path, including future pickup types.
    // Animals and carcasses keep their dedicated Bio panel.
    pub(crate) fn pickup(self, m:&Map) -> Option<(usize,u16,Vec3)> {
        let (item,qty,at)=match self {
            Self::Drop(i)=>{
                let d=m.drops.get(i).filter(|d|d.valid())?;
                (d.loot.item,d.loot.qty,Vec3::from_array(d.at))
            }
            Self::Debris(i) if m.debris.get(i)?.carcass_name().is_none()=>{
                let (_,at,l)=crate::town_harvest::haulable_debris(m).find(|(k,_,_)|*k==i)?;
                (l.item,l.qty,at)
            }
            Self::River(cell,id)=>{
                let f=crate::town_fish::river::find(m,cell).filter(|f|f.item==id)?;
                (id,1,f.at)
            }
            Self::Object(i)=>{
                let o=m.objects.get(i)?;
                (crate::items::pickup(&o.kind)?,1,o.center())
            }
            _=>return None,
        };
        Some((item,qty,at))
    }

    pub(super) fn label(self, t: &Town) -> String {
        let map = &t.map;
        let fauna = &map.colony.fauna;
        match self {
            Self::Fallen => "Dead animal".into(),
            Self::Object(i) => map.objects.get(i).map_or_else(String::new,|o|o.kind.clone()),
            Self::Catch(key, item) => crate::town_fish::Catch { key, item }.label()
                .trim_start_matches("Catch ").into(),
            Self::River(_, item) => crate::items::NAMES[item].into(),
            Self::Animal(i) => fauna.animals.get(i).map_or_else(
                || "Animal".into(),
                |animal| format!("{:?}", animal.kind),
            ),
            Self::Cart(i) if fauna.carts.get(i).is_some_and(|cart| cart.covered) => {
                "Covered wagon".into()
            }
            Self::Cart(_) => "Cart".into(),
            Self::Trough(_) => "Trough".into(),
            Self::Drop(i) => map.drops.get(i).map_or_else(|| "Dropped item".into(), |drop| {
                let item=&crate::items::CATALOG[drop.loot.item];
                format!("{} × {}",item.name,drop.loot.qty)
            }),
            Self::Debris(i) => map.debris.get(i)
                .map_or_else(|| "Debris".into(), |debris| debris.selection_label()),
        }
    }
}

// Remove in descending index order within each collection. Several pick
// volumes can represent one cart, so remove each owner only once.
pub(super) fn delete(map: &mut Map, selection: &mut Vec<Target>) {
    use Target::*;
    selection.sort_unstable_by_key(|id| match *id {
        Animal(i) => (0, i),
        Cart(i) => (1, i),
        Trough(i) => (2, i),
        Drop(i) => (3, i),
        Debris(i) => (4, i),
        Fallen | Object(_) | Catch(..) | River(..) => (5, 0),
    });
    selection.dedup();
    for id in selection.drain(..).rev() {
        match id {
            Animal(i) if i < map.colony.fauna.animals.len() => {
                crate::town_fauna::remove_animal(map, i);
            }
            Cart(i) if i < map.colony.fauna.carts.len() => {
                crate::town_fauna::remove_cart(map, i);
            }
            Trough(i) if i < map.colony.fauna.troughs.len() => {
                map.colony.fauna.troughs.remove(i);
            }
            Drop(i) if i < map.drops.len() => { map.drops.remove(i); }
            Debris(i) if i < map.debris.len() => { map.debris.remove(i); }
            Catch(key, _) => { map.caught.insert(key); }
            River(cell, _) => { crate::town_fish::river::remove(map, cell); }
            _ => {} // Placed objects use the editor's building and fixture rules.
        }
    }
}

// One live object list for Build. Each part shares its owner's key. No copied
// simulation state, inventory, or second save record for moving objects.
pub(super) fn visit(t: &Town, picker: Option<&hit::HitTest>, mut emit: impl FnMut(Target, Transform, Vec3, Vec3)) {
    visit_objects(t, false, |i, frame, lo, hi| emit(Target::Object(i), frame, lo, hi));
    visit_simulation(t, picker, emit);
}

pub(super) fn visit_simulation(t: &Town, picker: Option<&hit::HitTest>, mut emit: impl FnMut(Target, Transform, Vec3, Vec3)) {
    visit_map(&t.map, &mut emit);
    // Flying animals have no ground volume. Picking, box selection and highlights
    // use the same moving body even when the bird is above another object.
    if t.map.view_floor.is_none() && !t.editor_only {
        for (i,o) in t.map.objects.iter().enumerate() {
            if let Some((i,pos)) = o.flight.as_ref().and_then(|b| b.nest_target(&t.map)) {
                emit(Target::Object(i),Transform::from_translation(pos),vec3(-0.34,-0.19,-0.34),vec3(0.34,0.08,0.34));
            }
            if o.kind == crate::town_fauna::BIRD && crate::town_fauna::creature(o)
                && let Some(h) = &o.hop {
                let frame = Transform::from_translation(h.position).with_rotation(Quat::from_rotation_y(h.heading));
                let width = if h.air {0.58} else {0.24};
                let size = crate::town_fauna::creatures::scale(o);
                emit(Target::Object(i),frame,vec3(-width,-0.16,-0.42)*size,vec3(width,0.23,0.34)*size);
            }
        }
    }
    let Some(picker) = picker else { return };
    for (&catch, world, visible) in &picker.catches {
        if visible.get() && !t.map.caught.contains(&catch.key) {
            let half = Vec3::splat(0.22 * world.to_scale_rotation_translation().0.abs().max_element().clamp(0.48, 1.5));
            emit(Target::Catch(catch.key, catch.item), Transform::from_translation(world.translation()), -half, half);
        }
    }
    for (&find, visible) in &picker.river_finds {
        if visible.get() && !t.map.gathered.contains(&find.cell.to_array()) {
            let mut pose = Transform::from_translation(find.aim());
            let half = if find.item == crate::inventory::LOG {
                pose.rotation = Quat::from_rotation_y(find.yaw);
                vec3(0.18, 0.18, 0.65) * find.size
            } else { Vec3::splat(0.32 * find.size) };
            emit(Target::River(find.cell, find.item), pose, -half, half);
        }
    }
}

fn visit_map(map: &Map, emit: &mut impl FnMut(Target, Transform, Vec3, Vec3)) {
    let fauna = &map.colony.fauna;
    for (i, cart) in fauna.carts.iter().enumerate() {
        let frame = Transform::from_translation(cart.position).with_rotation(cart.rotation(fauna));
        let mut part = |x: f32, z: f32, w: f32, d: f32, h: f32| {
            emit(Target::Cart(i), frame, vec3(x - w, 0., z - d), vec3(x + w, h, z + d));
        };
        // Match the cart's collider parts, including each exposed shaft.
        if cart.covered {
            part(0., 0., 1.12, 1.22, 2.5);
            part(0., 2., 0.06, 0.82, 0.93);
            part(0., 2.75, 0.7, 0.06, 0.92);
        } else {
            part(0., -0.04, 0.62, 0.77, if cart.boxes > 0 { 1.5 } else { 1.05 });
            part(0., 0., 0.82, 0.48, 0.96);
            for x in [-0.425, 0.425] {
                part(x, 1.59, 0.06, 0.86, 0.97);
            }
        }
    }
    for (i, animal) in fauna.animals.iter().enumerate() {
        let frame = Transform::from_translation(animal.position)
            .with_rotation(Quat::from_rotation_y(animal.heading));
        let (width, back, front, height) = match animal.kind {
            Kind::Horse => (0.37, 0.9, 1.31, 2.1),
            Kind::Wolf => (0.27, 0.95, 0.95, 0.98),
            Kind::Bear => (0.50, 1.13, 1.13, 1.36),
            Kind::Deer => (0.29, 0.72, 1.04, 1.6),
            Kind::Turkey => (0.34, 0.44, 0.48, 0.76),
            Kind::Chicken => (0.25, 0.33, 0.36, 0.56),
        };
        let size = crate::town_fauna::life::scale(animal);
        emit(Target::Animal(i), frame, vec3(-width, 0., -back)*size, vec3(width, height, front)*size);
    }
    for (i, &position) in fauna.troughs.iter().enumerate() {
        emit(Target::Trough(i), Transform::from_translation(position),
             vec3(-0.73, 0., -0.38), vec3(0.73, 0.54, 0.38));
    }
    for (i, drop) in map.drops.iter().enumerate() {
        emit(Target::Drop(i), Transform::from_translation(Vec3::from_array(drop.at)),
             vec3(-0.32, -0.08, -0.32), vec3(0.32, 0.62, 0.32));
    }
    for (i, debris) in map.debris.iter().enumerate() {
        let (frame, lo, hi) = debris.selection_bounds();
        emit(Target::Debris(i), frame, lo, hi);
    }
}

#[test]
fn moved_cart_shaft_and_wagon_can_be_picked_along_with_other_yard_targets() {
    let mut map = Map::blank(48);
    map.colony.fauna = crate::town_fauna::populate(&map);
    let fauna = &mut map.colony.fauna;
    let cart = &mut fauna.carts[0];
    cart.position = vec3(7., 0.5, -4.);
    cart.heading = std::f32::consts::FRAC_PI_2;

    fn hit(map: &Map, target: Target, origin: Vec3) -> bool {
        let ray = Ray3d::new(origin, Dir3::NEG_Y);
        let mut found = false;
        visit_map(map, &mut |id, frame, lo, hi| {
            if target == id {
                let ray = local_ray(ray, frame);
                found |= RayCast3d::new(ray.origin, ray.direction, 20.)
                    .aabb_intersection_at(&Aabb3d::new((lo + hi) * 0.5, (hi - lo) * 0.5))
                    .is_some();
            }
        });
        found
    }

    assert!(hit(&map, Target::Cart(0), vec3(7., 4., -4.)));
    assert!(hit(&map, Target::Cart(0), vec3(8.7, 4., -3.575)));
    assert!(!hit(&map, Target::Cart(0), vec3(8.7, 4., -4.)));
    map.colony.fauna.carts[0].covered = true;
    assert!(hit(&map, Target::Cart(0), vec3(9., 4., -4.)));
    assert!(hit(&map, Target::Animal(0), map.colony.fauna.animals[0].position + Vec3::Y * 4.));
    assert!(hit(&map, Target::Trough(0), map.colony.fauna.troughs[0] + Vec3::Y * 4.));
}

#[test]
fn one_builder_list_includes_placed_and_simulated_objects() {
    let mut t = Town { map: Map::blank(48), cut: 99, ..default() };
    t.map.colony.fauna = crate::town_fauna::populate(&t.map);
    t.map.objects.push(Object::at("Table", 0, 0, 0));
    let mut ids = std::collections::HashSet::new();
    visit(&t, None, |id, _, _, _| { ids.insert(id); });
    for id in [Target::Object(0), Target::Animal(0), Target::Cart(0), Target::Trough(0)] {
        assert!(ids.contains(&id), "missing {id:?}");
    }
    assert_eq!(ids.len(), 1 + t.map.colony.fauna.animals.len()
        + t.map.colony.fauna.carts.len() + t.map.colony.fauna.troughs.len());
}
