//! Protect the common while keeping the main road and cross street open.
use super::*;
use crate::inventory::{LOG, PLANK, STICK};

const STREETS: [i32; 4] = [1, 0, 1, 0];

fn gates([west, north, east, south]: [i32; 4], [w, n, e, s]: [i32; 4]) -> [Object; 4] {
    [
        Object::at("Gate", s - 1, south, 0),
        Object::at("Gate", n - 1, north, 0),
        Object::at("Gate", east, e - 1, 1),
        Object::at("Gate", west, w - 1, 1),
    ]
}

fn walls([west, north, east, south]: [i32; 4], [w, n, e, s]: [i32; 4]) -> impl Iterator<Item = IVec2> {
    (west..=east).flat_map(move |x| [ivec2(x, north), ivec2(x, south)])
        .filter(move |p| (p.x - if p.y == north { n } else { s }).abs() > 1)
        .chain((north + 1..south).flat_map(move |z| [ivec2(west, z), ivec2(east, z)])
            .filter(move |p| (p.y - if p.x == west { w } else { e }).abs() > 1))
}

pub(super) fn lanes(m: &Map) -> impl Iterator<Item = IVec2> {
    let [w, n, e, s] = m.colony.watch_lanes.unwrap_or(STREETS);
    m.colony.watch_perimeter.into_iter().flat_map(move |[west, north, east, south]| {
        (-2..=2).flat_map(move |d| [ivec2(n, north+d), ivec2(s, south+d), ivec2(west+d, w), ivec2(east+d, e)])
    })
}

// At a bend in a river, run the wall along the dry bank. Extend
// the inset one cell at each end so it joins the straight wall edge to edge.
fn bank(m: &Map, x: i32, z: i32) -> Option<IVec2> {
    let at = ivec2(x,z);
    [at, at-IVec2::Y, at+IVec2::Y].into_iter().any(|p| m.inside(p) && m.water_depth(p)>0)
        .then_some(ivec2(x-x.signum(), z))
}

fn circuit(m: &Map, bounds: [i32; 4], centers: [i32; 4]) -> impl Iterator<Item=IVec2> + '_ {
    let [w,n,e,s] = bounds;
    walls(bounds, centers).filter(move |&p| m.water_depth(p) == 0)
        .chain((n..=s).flat_map(move |z| [w,e].into_iter().filter_map(move |x| bank(m,x,z))))
}

pub(super) fn reserved(m: &Map, at: IVec2) -> bool {
    m.colony.watch_perimeter.is_some_and(|[w, n, e, s]| {
        ((w..=e).contains(&at.x) && (at.y == n || at.y == s))
            || ((n..=s).contains(&at.y) && (at.x == w || at.x == e))
            || ((n..=s).contains(&at.y) && (at.x == w+1 || at.x == e-1)
                && bank(m, at.x+at.x.signum(), at.y).is_some())
            || lanes(m).any(|p| p == at)
    })
}

fn clear(m: &Map, at: IVec2) -> bool {
    m.inside(at) && m.water_depth(at) == 0 && !crate::settlement::forbidden(m, at.to_array())
        && m.plan.area_at(at.to_array()).is_none()
        && !m.plan.plans.contains(&at.to_array())
}

fn soft(o: &Object) -> bool {
    o.person.is_some() || o.kind == "Flowers" || crate::town_harvest::bush(&o.kind)
}

fn choose(m: &Map) -> Option<([i32; 4], [i32; 4])> {
    // Check a whole circuit before taking any wood. Try a narrower wall
    // when the river, a field or an existing house cuts across the line.
    let occupied: HashSet<_> = m.objects.iter().filter(|o| !soft(o) && !crate::town_harvest::tree(o)).flat_map(|o| o.tiles()).collect();
    let free = |p: IVec2| !occupied.contains(&p) && !m.colony.watch_lot.is_some_and(|[x,z,w,d]| (x..x+w).contains(&p.x) && (z-1..=z+d).contains(&p.y)) && clear(m, p);
    let shrubs: HashSet<_> = m.objects.iter().filter(|o| crate::town_harvest::bush(&o.kind)).flat_map(|o| o.tiles()).collect();
    // Reject obstructed lanes before trying combinations of side lengths.
    let viable = |axis: IVec2| {
        let along = ivec2(axis.y.abs(), axis.x.abs());
        let middle = if axis.x == 0 { 0 } else { 1 };
        let mut options = Vec::new();
        for r in [8, 9, 10, 7, 6, 5].into_iter().chain(11..=32) {
            let line = axis * r;
            for offset in (0..=20).flat_map(|i| [middle+i, middle-i]).take(41) {
                let at = line + along * offset;
                if [at, at + axis, at - axis, at + along, at - along, at + axis * 2, at - axis * 2]
                    .into_iter().all(|p| free(p) && m.tile(p.x, p.y).height == m.tile(at.x, at.y).height
                        && !shrubs.contains(&p))
                { options.push((r * (axis.x + axis.y), offset)); }
            }
        }
        options
    };
    let [west, north, east, south] = [-IVec2::X, -IVec2::Y, IVec2::X, IVec2::Y].map(viable);
    // Try each pair of sides once. A different gate on the same side can
    // clear a corner which the first viable approach would run into.
    let mut visited = HashSet::new();
    for &(w, _) in &west {
        for &(e, _) in &east {
            if !visited.insert((w,e)) { continue; }
            let sides = |z| [w,e].into_iter().all(|x| {
                let at = ivec2(x,z);
                (free(at) || m.water_depth(at) > 0) && bank(m,x,z).is_none_or(free)
            });
            if !sides(0) { continue; }
            let row = |z: i32| (w..=e).all(|x| free(ivec2(x, z)));
            let fits = |x| (w+2..=e-2).contains(&x);
            let mut tried = HashSet::new();
            for &(n, top) in &north {
                if !fits(top) || !tried.insert(n) || !row(n) || !(n..0).all(sides) { continue; }
                let mut tried_south = HashSet::new();
                for &(s, bottom) in &south {
                    if !fits(bottom) || !tried_south.insert(s) || !row(s) || !(0..=s).all(sides) { continue; }
                    let Some(&(_, left)) = west.iter().find(|&&(x,z)| x == w && (n+2..=s-2).contains(&z)) else { continue };
                    let Some(&(_, right)) = east.iter().find(|&&(x,z)| x == e && (n+2..=s-2).contains(&z)) else { continue };
                    return Some(([w,n,e,s], [left,top,right,bottom]));
                }
            }
        }
    }
    None
}

// Prepay one blueprint per pass and preserve working supplies for housing.
pub(in crate::town_colony) fn plan(m: &mut Map) -> bool {
    if m.plan.blueprints.iter().any(|o| matches!(o.kind.as_str(), "Gate" | "Palisade")) { return false; }
    let bounds = match m.colony.watch_perimeter {
        Some(bounds) => bounds,
        None => {
            let Some((bounds, centers)) = choose(m) else { return false };
            m.colony.watch_lanes = Some(centers);
            bounds
        }
    };
    m.colony.watch_perimeter = Some(bounds);
    let centers = m.colony.watch_lanes.unwrap_or(STREETS);
    let mut marked = false;
    for tree in &m.objects {
        if !crate::town_harvest::tree(tree) || !reserved(m, tree.pos()) { continue; }
        let at = tree.pos().to_array();
        if clear(m, tree.pos()) && !m.plan.orders.iter().any(|order| order.at == at) {
            m.plan.orders.push(crate::settlement::Order { kind: crate::settlement::Kind::Chop, at });
            marked = true;
        }
    }
    if camp::pile(m, LOG) < 3 && camp::pile(m, PLANK) < 6 { return marked; }
    let occupied: HashSet<_> = m.objects.iter().filter(|o| !soft(o)).flat_map(|o| o.tiles()).chain(m.objects.iter().filter_map(|o| o.person.as_ref().map(|p| tile(p.position)))).collect();
    let free = |p: IVec2| !occupied.contains(&p) && !m.colony.watch_lot.is_some_and(|[x,z,w,d]| (x..x+w).contains(&p.x) && (z-1..=z+d).contains(&p.y)) && clear(m, p);
    let gate = gates(bounds, centers).into_iter().find(|gate| {
        let axis = if gate.w == 3 { IVec2::Y } else { IVec2::X };
        let center = gate.pos() + ivec2(gate.w/2, gate.d/2);
        gate.tiles().all(free) && [-2,-1,1,2].into_iter().all(|d| free(center + axis*d))
    });
    let site = if let Some(gate) = gate.filter(|_| camp::pile(m, PLANK) >= 6 && camp::pile(m, STICK) >= 2) {
        gate
    } else {
        if camp::pile(m, LOG) < 3 { return marked; }
        let Some(at) = circuit(m, bounds, centers).find(|&at| free(at)) else { return marked };
        Object::at("Palisade", at.x, at.y, 0)
    };
    let Some(cost) = crate::town_pack::book::construction_cost(&site.kind) else { return false };
    let timber = tools::Source::Stockpile(IVec2::from_array(m.colony.store) - IVec2::X);
    let claims = tools::Claims::read(m);
    if cost.iter().any(|&(id, qty)| {
        let held = if id == PLANK { 0 } else { claims.held(timber, id) };
        camp::pile(m, id).saturating_sub(held) < u32::from(qty)
    }) { return false; }
    if queue_blueprint(m, site).is_err() { return false; }
    for &(id, qty) in cost {
        camp::spend(m, id, qty);
    }
    m.plan.blueprints.last_mut().unwrap().build_paid = cost.to_vec();
    true
}

#[test]
fn gate_first_then_timbers_with_a_clear_street_and_material_costs() {
    let mut m = Map::blank(48);
    m.colony.store = [2, 1];
    m.colony.watch_mode = true;
    m.colony.stock[0] = 30;
    camp::put(&mut m, STICK, 10, 0);
    camp::put(&mut m, LOG, 159, 0);
    for i in 0..56 {
        assert!(plan(&mut m));
        assert!(!plan(&mut m));
        let site = m.plan.blueprints.remove(0);
        assert_eq!(site.kind, if i < 4 { "Gate" } else { "Palisade" });
        m = crate::editor::building::assemble(&m, &site).unwrap();
    }
    assert_eq!(m.colony.watch_perimeter, Some([-8, -8, 8, 8]));
    assert_eq!(camp::pile(&m, PLANK), 6);
    assert_eq!(camp::pile(&m, STICK), 2);
    assert_eq!(camp::pile(&m, LOG), 3);
    assert!(!plan(&mut m));
    let cells: HashSet<_> = m.objects.iter().flat_map(|o| o.tiles()).collect();
    assert_eq!(cells.len(), 64);
    assert!(cells.iter().all(|p| p.abs().max_element() == 8));
}

#[test]
fn no_timber_spent_on_a_blocked_road_or_intersecting_plan() {
    let mut m = Map::blank(48);
    m.colony.stock[0] = 30;
    camp::put(&mut m, STICK, 10, 0);
    m.plan.plans.insert([3, 8]);
    let (rect, centers) = choose(&m).unwrap();
    assert!(!walls(rect, centers).any(|at| at == ivec2(3, 8)));
    for z in 4..=32 {
        for x in -12..=12 {
        m.objects.push(Object::at("Crate", x, z, 0));
        }
    }
    assert!(!plan(&mut m));
    assert!(m.plan.blueprints.is_empty());
    assert_eq!(camp::pile(&m, PLANK), 30);
    assert_eq!(camp::pile(&m, STICK), 10);
}

#[test]
fn timber_only_start_marks_trees_and_keeps_all_entrances_open() {
    let mut m = Map::blank(48);
    m.colony.store = [2, 1];
    m.objects.push(Object::at("Tree", 0, 8, 0));
    m.objects.push(Object::at("Villager", -8, 4, 0));
    camp::put(&mut m, LOG, 3, 0);
    assert!(plan(&mut m));
    assert!(m.plan.orders.iter().any(|o| o.at == [0, 8] && o.kind == crate::settlement::Kind::Chop));
    let wall = &m.plan.blueprints[0];
    assert_eq!(wall.kind, "Palisade");
    assert!(gates(m.colony.watch_perimeter.unwrap(), STREETS).iter().all(|g| !g.contains(wall.pos())));
}

#[test]
fn peaceful_watch_builds_by_a_river_while_housing_is_in_progress() {
    let mut t = Town { map: Map::blank(64), ..default() };
    let m = &mut t.map;
    m.colony.store = [2, 1];
    m.colony.watch_mode = true;
    assert!(!m.colony.waves.enabled);
    m.objects.push(Object::at("Villager", 0, 1, 0));
    m.objects[0].person = Some(Box::new(Person::new(m, &m.objects[0], 0)));
    m.colony.watch_lot = Some([-15,4,3,4]);
    m.plan.blueprints.push(Object::at("Floor", -15, 4, 0));
    // Narrow strip between the riverside house and a bend in the bank.
    for z in 0..=9 { m.tiles[(z+32)*64+40].kind = "Water".into(); }
    let mut home = Object::at("Room", 1, -5, 0);
    home.w = 7;
    home.d = 3;
    m.objects.push(home);
    camp::put(m, LOG, 3, 0);
    m.colony.watch_perimeter = Some([-12,-12,8,17]);
    m.colony.watch_lanes = Some([2,-8,-6,-10]);
    super::plan(&mut t);
    assert!(t.map.plan.blueprints.iter().any(|b| b.kind == "Palisade"));
    assert!(t.map.plan.blueprints.iter().any(|b| b.kind == "Floor"));
    let cells: HashSet<_> = circuit(&t.map, [-12,-12,8,17], [2,-8,-6,-10]).collect();
    assert!((-1..=10).all(|z| cells.contains(&ivec2(7,z))));
    assert!((0..=9).all(|z| !cells.contains(&ivec2(8,z))));
}
