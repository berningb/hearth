//! An offer belongs to a specific walking person. Accepting changes allegiance in place.
use super::*;

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Events {
    state: u64,
    next: f64,
    until: f64,
    departing: bool,
    pub(super) offers: u32,
    // A skilled refugee needs immediate care. A traveler with supplies can
    // support the camp sooner, but starts with less training.
    background: u8,
    pub(super) camp_day: f64,
    pub(super) joined: u32,
    #[serde(skip)]
    pub(super) autopilot: bool,
}

impl Events {
    fn draw(&mut self) -> u32 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.state >> 32) as u32
    }
}

fn guest(m: &Map) -> Option<usize> {
    m.objects.iter().position(|o| o.person.as_ref().is_some_and(|p| p.traveler))
}

pub(crate) fn offer(m: &Map) -> Option<String> {
    let events = &m.colony.events;
    if events.departing || events.until <= m.colony.fish_growth_days { return None; }
    let p = m.objects[guest(m)?].person.as_ref()?;
    let origin = match events.background {
        1 => "Wounded specialist",
        2 => "Provisioner with bread",
        _ => "Wanderer",
    };
    Some(format!("{origin} - {}\nWoodcutting {} · Farming {}\nHunting {} · Building {}\nDecide within {} hours", p.name,
        p.skills[0], p.skills[1], p.skills[2], p.skills[3],
        ((events.until - m.colony.fish_growth_days) * 24.).ceil() as u32))
}

pub(crate) fn decide(t: &mut Town, accept: bool) {
    if offer(&t.map).is_some() {
        t.notice = resolve(&mut t.map, accept);
        t.revision += 1;
    }
}

fn resolve(m: &mut Map, accept: bool) -> String {
    let Some(i) = guest(m) else { return String::new(); };
    let p = m.objects[i].person.as_mut().unwrap();
    let name = p.name.clone();
    m.colony.events.until = 0.;
    if accept {
        p.traveler = false;
        p.cancel();
        m.colony.events.joined += 1;
        m.colony.watch_arrivals += 1;
        let pop = m.objects.iter().filter_map(beds::eligible).count();
        if let Ok(bed) = watch::admission(m, pop.saturating_sub(1)) {
            beds::assign(m, bed, Some(i));
        }
        if m.colony.events.background == 2 {
            watch::provisions(m);
            format!("{name} joined and shared four loaves.")
        } else {
            format!("{name} joined your settlement.")
        }
    } else {
        m.colony.events.departing = true;
        p.path.clear();
        format!("{name} is leaving.")
    }
}

pub(super) fn tick(m: &mut Map, routes: &Routes, dt: f32, removed: &mut Vec<usize>) -> bool {
    let day = m.colony.fish_growth_days;
    let events = &mut m.colony.events;
    if events.state == 0 {
        let seed = if events.autopilot {
            u64::from(m.seed.unwrap_or_default()) + 1
        } else {
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default().as_nanos() as u64
        };
        events.state = seed.max(1);
        events.camp_day = 0.5 + f64::from(events.draw() % 110) / 100.;
        events.next = day + 0.65 + f64::from(events.draw() % 140) / 100.;
    }
    if events.until == 0. && !events.departing {
        if day < events.next { return false; }
        let side = if events.draw() % 2 == 0 { -1 } else { 1 };
        let offset = (events.draw() % 19) as i32 - 9;
        events.next = day + 1.4 + f64::from(events.draw() % 270) / 100.;
        let store = IVec2::from_array(m.colony.store);
        let Some((at,path)) = (5..m.size / 2).rev().find_map(|n| {
            let at = ivec2(n * side, offset);
            if !m.inside(at) || m.water_depth(at) != 0 || !routes.clear_spawn(at)
                || m.objects.iter().any(|o| o.contains(at)) { return None; }
            let pos = center(at);
            let path = routes.storage_route(m, vec3(pos.x, 0., pos.y), store, &mut HashSet::new())?;
            Some((at,path))
        }) else { return false; };
        let mut o = Object::at("Villager", at.x, at.y, 0);
        let mut p = Person::new(m, &o, m.colony.watch_arrivals + m.colony.events.offers as usize);
        let e = &mut m.colony.events;
        p.traveler = true;
        p.name = format!("{} {}", NAMES[e.draw() as usize % NAMES.len()],
            ["Reed","Hill","Flint","Alder","Brook","Vale"][e.draw() as usize % 6]);
        for skill in &mut p.skills { *skill = (3 + e.draw() % 10) as u8; }
        p.skills[e.draw() as usize % 4] = (14 + e.draw() % 6) as u8;
        e.background = (e.draw() % 3) as u8;
        if e.background == 1 {
            let best = p.skills.iter_mut().max().unwrap();
            *best = 20;
        } else if e.background == 2 {
            for skill in &mut p.skills { *skill = (*skill).min(12); }
        }
        let mut kit = crate::Fighter::new(-1.);
        kit.bag.fill(None);
        kit.gear = 0;
        kit.weapon = 3;
        kit.pack = None;
        kit.waist = None;
        kit.bag[0] = Some(crate::inventory::CANTEEN);
        kit.pack_wear[0] = 2;
        p.equipment = crate::town_pack::Equipment::capture(&kit, 0);
        p.path = path;
        e.offers += 1;
        e.until = day + 0.7;
        o.person = Some(Box::new(p));
        if e.background == 1 { crate::town_health::hurt(&mut o, 19.); }
        m.objects.push(o);
        return true;
    }
    let Some(i) = guest(m) else {
        m.colony.events.until = 0.;
        m.colony.events.departing = false;
        return false;
    };
    if m.objects[i].dead() {
        m.objects[i].person.as_mut().unwrap().traveler = false;
        m.colony.events.until = 0.;
        m.colony.events.departing = false;
        return true;
    }
    if !m.colony.events.departing && day >= m.colony.events.until {
        resolve(m, false);
    }
    let p = m.objects[i].person.as_mut().unwrap();
    if m.colony.events.departing && p.path.is_empty() {
        let start = p.position;
        let exit = ivec2(p.origin[0], p.origin[1]);
        if (tile(start) - exit).length_squared() <= 1 {
            removed.push(i);
            m.colony.events.departing = false;
            return true;
        }
        if let Some(path) = routes.storage_route(m, start, exit, &mut HashSet::new()) {
            m.objects[i].person.as_mut().unwrap().path = path;
        } else {
            removed.push(i);
            m.colony.events.departing = false;
            return true;
        }
    }
    let p = m.objects[i].person.as_mut().unwrap();
    nav::advance(p, dt, 1.);
    if m.colony.events.autopilot && !m.colony.events.departing && p.path.is_empty() {
        let pop = m.objects.iter().filter_map(beds::eligible).count();
        // The simulated leader takes a chance on one extra worker while
        // building the first house. Live play always waits for a decision.
        let accept = watch::admission(m, pop).is_ok()
            || (pop < 4 && watch::prepared(m) >= pop as u32 + 1);
        resolve(m, accept);
        return true;
    }
    false
}
