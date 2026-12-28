//! A pasture is a destination and a boundary for free livestock. Poultry require a physical pen.
use super::*;
use crate::settlement::Zone;
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum State {
    #[default]
    Unknown,
    Inside,
    Returning,
    Blocked,
    Breach,
}

impl Animal {
    pub(crate) fn escort_route(&self, m: &Map) -> Option<VecDeque<Vec3>> {
        let zone = self.assigned(m)?;
        if self.zone_state == State::Breach || self.trauma.needs_rest() {
            return None;
        }
        let mut walker = self.clone();
        walker.zone_state = State::Returning;
        let path = trail_to(m, &walker, |at| zone.cells.contains(&at.to_array()));
        (!path.is_empty()).then_some(path)
    }
    pub(crate) fn needs_pen(&self) -> bool {
        matches!(self.kind, Chicken | Turkey)
    }
    pub(crate) fn assign_zone(&mut self, id: Option<u32>) {
        self.zone = id;
        self.escort_wait = 0.;
        self.zone_state = State::Unknown;
        self.retry = 0.;
        self.returning = false;
        self.trail.clear();
        self.home = self.position;
    }
    pub(crate) fn zone_label(&self) -> String {
        match self.zone {
            Some(id) => format!("Pasture {id}"),
            None if self.needs_pen() => "Needs pen".into(),
            None => "Unrestricted".into(),
        }
    }
    pub(crate) fn zone_activity(&self) -> Option<&'static str> {
        match self.zone_state {
            State::Breach => Some("Pen open"),
            State::Blocked => Some("No path"),
            State::Returning => Some("Returning"),
            _ => None,
        }
    }
    pub(super) fn assigned<'a>(&self, m: &'a Map) -> Option<&'a Zone> {
        let id = self.zone?;
        m.plan.zones.iter().find(|z| z.pasture && z.id == id)
    }
    pub(super) fn footing_at(&self, m: &Map, p: Vec3) -> Option<(Vec3, bool)> {
        footing_on(
            m,
            p,
            Some(self.draft()),
            true,
            self.zone_state == State::Returning,
        )
    }
}

pub(crate) fn cycle_zone(m: &mut Map, i: usize) -> bool {
    let Some(a) = m.colony.fauna.animals.get(i) else {
        return false;
    };
    if !a.kind.domestic() && !a.tamed {
        return false;
    }
    let mut zones = m
        .plan
        .zones
        .iter()
        .filter(|z| z.pasture && (!a.needs_pen() || pens::enclosed(m, z)));
    let next = zones
        .find(|z| a.zone.is_none_or(|id| z.id > id))
        .map(|z| z.id);
    if next.is_none() && a.zone.is_none() {
        return false;
    }
    m.colony.fauna.animals[i].assign_zone(next);
    true
}

pub(super) fn update(
    m: &Map,
    index: usize,
    a: &mut Animal,
    dt: f32,
    check: bool,
    valid: &mut HashMap<u32, bool>,
) -> bool {
    if a.zone.is_none() {
        return false;
    }
    let Some(z) = a.assigned(m) else {
        a.assign_zone(None);
        return false;
    };
    if a.hitched || a.tether.is_some() {
        return false;
    }
    if a.needs_pen() && (check || a.zone_state == State::Unknown) {
        if !*valid.entry(z.id).or_insert_with(|| pens::enclosed(m, z)) {
            a.zone_state = State::Breach;
            a.trail.clear();
        } else if a.zone_state == State::Breach {
            a.zone_state = State::Unknown;
        }
    }
    if a.zone_state == State::Breach {
        return false;
    }
    let inside = |p: IVec2| z.cells.contains(&p.to_array());
    if inside(cell(a.position)) {
        if a.zone_state != State::Inside {
            a.home = a.position;
            a.trail.clear();
            a.zone_state = State::Inside;
            a.escort_wait = 0.;
            a.returning = false;
        }
        return false;
    }
    if a.retry > 0. {
        if !dry_rest(m, cell(a.position)) { return false; }
        a.retry -= dt;
        return true;
    }
    a.zone_state = State::Returning;
    if a.trail.back().is_none_or(|v| !inside(cell(*v))) {
        a.trail = trail_to(m, a, inside);
    }
    if let Some(dest) = a.trail.back().copied() {
        // Do not wait in water for a handler who cannot follow the crossing.
        if !dry_rest(m, cell(a.position)) {
            seek(m, a, dest, dt);
            return true;
        }
        // In empty maps and when no handler is available, keep autonomous return.
        if let Some(p) = crate::town_colony::escort::claim(m, index, z.id) {
            if !p.leading()
                || p.position.xz().distance(a.position.xz()) < 1.18 && !inside(cell(p.position))
            {
                return true;
            }
        } else if a.escort_wait < 20. && crate::town_colony::escort::available(m) {
            a.escort_wait += dt;
            return true;
        }
        seek(m, a, dest, dt);
    } else {
        a.zone_state = State::Blocked;
        a.retry = 3.;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::{Tool, paint};
    fn meadow() -> Map {
        let mut m = Map::blank(24);
        m.colony.fauna.seeded = true;
        m.colony.minutes = 720.;
        m.colony
            .fauna
            .animals
            .push(new_animal(Horse, 0, vec3(-2.5, 0., 0.5), 0., 0.));
        m.colony
            .fauna
            .animals
            .push(new_animal(Chicken, 0, vec3(-1.5, 0., 0.5), 0., 0.));
        m
    }
    #[test]
    fn brush_extends_pasture_and_cycle_skips_stockpiles() {
        use crate::settlement::{Stroke, apply_stroke};
        let mut m = meadow();
        let mut brush = Stroke::default();
        brush.push([0, 0]);
        brush.push([1, 0]);
        let (first, _) = apply_stroke(&mut m, Tool::Pasture, None, [0, 0], brush);
        let mut extra = Stroke::default();
        extra.push([1, 0]);
        extra.push([1, 1]);
        assert_eq!(
            apply_stroke(&mut m, Tool::Pasture, None, [1, 0], extra).0,
            first
        );
        assert_eq!(m.plan.zones[0].cells.len(), 3);
        paint(&mut m, Tool::Stockpile, None, [3, 1], [3, 1]);
        let (second, _) = paint(&mut m, Tool::Pasture, None, [4, 1], [5, 2]);
        for expected in [first, second, None] {
            assert!(cycle_zone(&mut m, 0));
            assert_eq!(m.colony.fauna.animals[0].zone, expected);
        }
        let mut legacy = serde_json::to_value(&m.plan.zones[1]).unwrap();
        legacy.as_object_mut().unwrap().remove("pasture");
        assert!(serde_json::from_value::<Zone>(legacy).unwrap().stockpile());
    }
    #[test]
    fn pasture_walk_save_resize_and_delete() {
        let mut m = meadow();
        let (id, _) = paint(&mut m, Tool::Pasture, None, [0, 0], [2, 2]);
        assert!(id.is_some() && m.plan.zone_at([1, 1]).is_none());
        assert!(!m.plan.zones[0].accepts(crate::inventory::MEAT));
        assert!(!cycle_zone(&mut m, 1));
        assert!(cycle_zone(&mut m, 0));
        tick(&mut m, 0.1);
        assert!(m.colony.fauna.animals[0].position.x < 0.);
        m = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(m.colony.fauna.animals[0].zone, id);
        tick(&mut m, 12.);
        assert!(
            m.plan.zones[0]
                .cells
                .contains(&cell(m.colony.fauna.animals[0].position).to_array())
        );
        paint(&mut m, Tool::Shrink, id, [0, 0], [1, 2]);
        tick(&mut m, 8.);
        assert_eq!(cell(m.colony.fauna.animals[0].position).x, 2);
        paint(&mut m, Tool::Delete, id, [2, 0], [2, 0]);
        assert_eq!(m.colony.fauna.animals[0].zone, None);
    }
}
