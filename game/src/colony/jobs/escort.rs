//! A handler approaches the first safe waypoint ahead of the animal, then
//! walks its gate route. Assignments persist, but a lead only exists on duty.
use super::*;

// Shared glove target for both the arm pose and the lead mesh.
pub(crate) const GRIP: Vec3 = vec3(0.49, 0.72, -0.25);

impl Person {
    pub(crate) fn leading(&self) -> bool {
        matches!(
            self.job().map(|j| j.action),
            Some(Lead { attached: true, .. })
        )
    }
}

pub(crate) fn claim(m: &Map, i: usize, id: u32) -> Option<&Person> {
    m.objects
        .iter()
        .filter_map(|o| {
            let p = o.person.as_deref()?;
            if p.controlled || p.drafted || p.stay || o.dead() || o.undead() {
                return None;
            }
            matches!(p.job()?.action, Lead{animal,zone,..} if animal==i && zone==id).then_some(p)
        })
        .next()
}

pub(crate) fn handler(m: &Map, i: usize) -> Option<&Person> {
    let a = m.colony.fauna.animals.get(i)?;
    if !eligible(m, i, a.zone?) {
        return None;
    }
    let p = claim(m, i, a.zone?)?;
    (p.leading()
        && a.order.is_none()
        && a.tether.is_none()
        && !a.hitched
        && p.position.distance(a.position) < 3.1
        && fauna::ridden(m) != Some(i))
    .then_some(p)
}

pub(crate) fn available(m: &Map) -> bool {
    m.objects.iter().any(|o| {
        o.kind == "Villager"
            && !o.dead()
            && !o.undead()
            && o.person.as_deref().is_some_and(|p| {
                !p.controlled
                    && !p.stay
                    && !p.drafted
                    && p.priorities()[3] != 0
                    && !p.sleep_time(m)
            })
    })
}

pub(crate) fn removed(m: &mut Map, i: usize) {
    // Removing a herd slot shifts the following indices. Replan those trips too.
    for p in m.objects.iter_mut().filter_map(|o| o.person.as_mut()) {
        if matches!(p.job().map(|j|j.action),Some(Lead{animal,..}) if animal>=i) {
            p.cancel();
        }
    }
}

fn eligible(m: &Map, i: usize, id: u32) -> bool {
    let Some(a) = m.colony.fauna.animals.get(i) else {
        return false;
    };
    (a.tamed || a.kind.domestic())
        && !a.hitched
        && a.tether.is_none()
        && a.order.is_none()
        && a.zone == Some(id)
        && fauna::ridden(m) != Some(i)
        && !a.trauma.needs_rest()
        && a.zone_activity() != Some("Pen open")
        && m.plan
            .zones
            .iter()
            .any(|z| z.id == id && z.pasture && !z.cells.contains(&tile(a.position).to_array()))
}

pub(super) fn blocked(m: &Map, i: usize) -> Option<&'static str> {
    let a = m.colony.fauna.animals.get(i)?;
    let id = a.zone?;
    if !eligible(m, i, id) {
        return Some("Check pasture, health and current orders");
    }
    if claim(m, i, id).is_some() {
        return Some("Already assigned a handler");
    }
    let zone = m.plan.zones.iter().find(|z| z.id == id)?;
    if a.needs_pen() && !fauna::pens::enclosed(m, zone) {
        return Some("Repair the pen first");
    }
    None
}

pub(super) fn start(m: &Map, p: &mut Person, r: &Routes, i: usize) -> Option<()> {
    let a = m.colony.fauna.animals.get(i)?;
    let zone = a.zone?;
    if blocked(m, i).is_some() || designated::returning(p) || p.holds_furniture() {
        return None;
    }
    let path = a.escort_route(m)?;
    let (at, approach) = path.iter().take(2).find_map(|&point| {
        if point.distance(a.position) > 2.45 {
            return None;
        }
        let at = tile(point);
        let approach = r.find(m, p.position, Job { action: Walk, at })?;
        let pos = approach.back().map_or(p.position, |s| s.dest);
        if pos.distance(point) > 0.8 || !r.escort_clear(m, &path, at) {
            return None;
        }
        Some((at, approach))
    })?;
    p.assign(Job {
        action: Lead {
            animal: i,
            zone,
            attached: false,
        },
        at,
    });
    p.path = approach;
    Some(())
}

pub(super) fn plan(m: &Map, p: &mut Person, r: &Routes) -> bool {
    let mut nearby: Vec<_> = m
        .colony
        .fauna
        .animals
        .iter()
        .enumerate()
        .filter(|(i, a)| a.zone.is_some_and(|id| eligible(m, *i, id)))
        .map(|(i, a)| (a.position.distance_squared(p.position), i))
        .collect();
    nearby.sort_by(|a, b| a.0.total_cmp(&b.0));
    nearby.into_iter().any(|(_, i)| start(m, p, r, i).is_some())
}

pub(super) fn refresh(m: &Map, p: &mut Person, r: &Routes, changed: bool) {
    let Some(Job {
        action: Lead {
            animal,
            zone,
            attached,
        },
        at,
    }) = p.job()
    else {
        return;
    };
    if !eligible(m, animal, zone)
        || p.drafted
        || p.stay
        || p.controlled
        || p.treating
        || (!p.issued && p.priorities()[3] == 0)
        || (changed && attached)
    {
        p.cancel();
        return;
    }
    let a = &m.colony.fauna.animals[animal];
    if attached {
        if a.position.distance(p.position) > 3.
            || a.zone_activity() == Some("No path")
            || !m
                .plan
                .zones
                .iter()
                .any(|z| z.id == zone && z.cells.contains(&at.to_array()))
        {
            p.cancel()
        }
        return;
    }
    if !p.path.is_empty() {
        return;
    }
    let Some(mut path) = a.escort_route(m) else {
        p.cancel();
        return;
    };
    if a.position.distance(p.position) > 2.6 || !r.escort_clear(m, &path, at) {
        p.cancel();
        return;
    }
    let end = tile(*path.back().unwrap());
    while let Some(point) = path.pop_front() {
        if tile(point) == at {
            break;
        }
    }
    let issued = p.issued;
    p.assign(Job {
        action: Lead {
            animal,
            zone,
            attached: true,
        },
        at: end,
    });
    p.issued = issued;
    p.path = path
        .into_iter()
        .map(|dest| nav::Step { dest, door: None })
        .collect();
    if let Some(first) = p.path.front() {
        let dir = first.dest - p.position;
        p.heading = dir.x.atan2(dir.z);
    }
}

pub(super) fn pace(m: &Map, p: &Person, base: f32) -> f32 {
    let Some(Job {
        action: Lead {
            animal,
            attached: true,
            ..
        },
        ..
    }) = p.job()
    else {
        return base;
    };
    let Some(a) = m.colony.fauna.animals.get(animal) else {
        return 0.;
    };
    let gap = p.position.xz().distance(a.position.xz());
    let speed = if a.kind == fauna::Kind::Chicken {
        0.58
    } else {
        0.88
    };
    base.min((speed + (1.62 - gap) * 2.).max(0.) / WALK_SPEED)
}

#[cfg(test)]
mod tests {
    use super::*;
    use context::{Command, Target};
    fn yard() -> Town {
        let mut t = Town {
            map: Map::blank(32),
            ..default()
        };
        let m = &mut t.map;
        m.plan.enabled = true;
        m.colony.minutes = 720.;
        let mut o = Object::at("Villager", 0, -4, 0);
        o.person = Some(Box::new(Person::new(m, &o, 0)));
        m.objects.push(o);
        m.colony.fauna = fauna::populate(m);
        let f = &mut m.colony.fauna;
        f.animals.clear();
        f.troughs.clear();
        f.carts.clear();
        f.animals.push(fauna::new_animal(
            fauna::Kind::Chicken,
            0,
            vec3(1.5, 0., -6.5),
            0.,
            0.,
        ));
        for x in [-1, 3] {
            m.objects.extend((0..2).map(|z| Object::at("Fence", x, z, 1)));
        }
        for x in 0..3 {
            m.objects.push(Object::at("Palisade", x, 2, 0));
        }
        m.objects.push(Object::at("Gate", 0, -1, 0));
        crate::settlement::paint(m, crate::settlement::Tool::Pasture, None, [0, 0], [2, 1]);
        assert!(fauna::pasture::cycle_zone(m, 0));
        t
    }
    #[test]
    fn automatic_and_direct_escort_attach_only_at_pickup_and_release_inside() {
        for manual in [false, true] {
            let mut t = yard();
            let mut edit = Edit::default();
            let mut r = Routes::default();
            if manual {
                let (_, rows) = context::options(&t.map, 0, Target::Animal(0)).unwrap();
                assert!(
                    rows.iter()
                        .any(|e| e.command == Command::Lead && e.blocked.is_none())
                );
                context::issue(&mut t.map, 0, Target::Animal(0), Command::Lead).unwrap();
                assert!(handler(&t.map, 0).is_none());
            }
            let mut frames = 0;
            for _ in 0..210 {
                super::super::simulate(&mut t, &mut edit, &mut r, 0.1);
                let a = &t.map.colony.fauna.animals[0];
                if let Some(p) = handler(&t.map, 0) {
                    assert!(a.position.distance(p.position) < 2.55);
                    frames += 1;
                }
                if a.position.z >= 0. {
                    break;
                }
            }
            assert!(frames > 40, "manual {manual}, linked frames {frames}");
            assert!(handler(&t.map, 0).is_none());
            assert!(t.map.colony.fauna.animals[0].position.z >= 0.);
            assert!(context::issue(&mut t.map, 0, Target::Animal(0), Command::Lead).is_err());
        }
    }
    #[test]
    fn large_stock_can_be_led_through_a_gate() {
        let mut t = yard();
        let a = &mut t.map.colony.fauna.animals[0];
        a.kind = fauna::Kind::Horse;
        let mut edit = Edit::default();
        let mut routes = Routes::default();
        let mut linked = 0;
        for _ in 0..180 {
            super::super::simulate(&mut t, &mut edit, &mut routes, 0.1);
            if handler(&t.map, 0).is_some() {
                linked += 1;
            }
        }
        assert!(linked > 30, "only {linked} frames");
        assert!(handler(&t.map, 0).is_none());
        assert!(t.map.colony.fauna.animals[0].position.z >= 0.);
    }
    #[test]
    fn escort_cancels_on_reassignment_and_reload_releases_the_line() {
        let mut t = yard();
        let mut edit = Edit::default();
        let mut r = Routes::default();
        context::issue(&mut t.map, 0, Target::Animal(0), Command::Lead).unwrap();
        for _ in 0..42 {
            super::super::simulate(&mut t, &mut edit, &mut r, 0.1);
        }
        assert!(handler(&t.map, 0).is_some());
        let restored: Map = serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
        assert!(handler(&restored, 0).is_none());
        assert!(restored.colony.fauna.animals[0].zone.is_some());
        t.map.colony.fauna.animals[0].assign_zone(None);
        super::super::simulate(&mut t, &mut edit, &mut r, 0.1);
        assert!(handler(&t.map, 0).is_none());
        assert!(!t.map.objects[0].person.as_ref().unwrap().leading());
    }
}
