//! A single persistent outpost. Only living builders advance construction.
//! Buildings are ordinary map objects and remain as spoils after victory.
use super::*;

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Camp {
    #[serde(skip)]
    pub disabled: bool,
    pub anchor: Option<IVec2>,
    pub built: u32,
    pub arrivals: u32,
    pub alive: u32,
    pub stolen: u32,
    // Successful theft pays for a limited second wind. A defended
    // stockpile cuts this off, and a defeated camp stays defeated.
    funded_recruits: u32,
    pub raids: u32,
    next_build: f64,
    next_raid: f64,
    raiders: Vec<u32>,
    fugitive: Option<u32>,
    deadline: f64,
    check: f32,
}

const PARTS: &[(&str, i32, i32)] = &[
    ("Campfire", 0, 0), ("Crate", -2, -1), ("Barrel", 2, -1),
    ("Palisade", -2, -3), ("Palisade", -1, -3), ("Palisade", 0, -3),
    ("Palisade", 1, -3), ("Palisade", 2, -3),
];

pub(crate) fn activity(m: &Map, o: &Object, p: &Person) -> &'static str {
    let Some(id) = p.bandit else { return "Idle" };
    let camp = &m.colony.bandits;
    let raider = camp.raiders.contains(&id);
    if p.custody.detained() { return p.activity(); }
    if p.defending { return "Fighting"; }
    if o.hp() <= 35 {
        return if p.path.is_empty() { "Recovering at camp" } else { "Withdrawing" };
    }
    if raider && m.colony.fish_growth_days < camp.deadline {
        return if camp.fugitive == Some(id) {
            "Escaping with supplies"
        } else {
            "Raiding stockpile"
        };
    }

    if camp.anchor.is_some_and(|home| (tile(p.position) - home).length_squared() > 25) {
        "Returning to camp"
    } else {
        if p.path.is_empty() { "Guarding camp" } else { "Patrolling camp" }
    }
}

pub(super) fn escape(colony: &mut Colony, id: u32) {
    let c = &mut colony.bandits;
    c.check = 0.;
    c.deadline = colony.fish_growth_days + 0.1;
    c.raiders.clear();
    c.raiders.push(id);
    c.fugitive = Some(id);
}

fn vacant(m: &Map, r: &Routes, at: IVec2) -> bool {
    m.inside(at) && m.water_depth(at) == 0 && r.clear_spawn(at)
        && m.plan.area_at(at.to_array()).is_none()
        && !m.plan.blueprints.iter().any(|b| b.contains(at))
        && !m.objects.iter().any(|o| o.contains(at)
            || o.person.as_ref().is_some_and(|p| tile(p.position) == at))
}

fn site(m: &Map, r: &Routes, store: IVec2) -> Option<IVec2> {
    let mut choices = Vec::new();
    for z in -24..=24 {
        for x in -24..=24 {
            let d = x*x + z*z;
            if !(19*19..=24*24).contains(&d) { continue; }
            let at = store + ivec2(x, z);
            if !m.inside(at) { continue; }
            let score = crate::town_land::scatter(at.x, at.y);
            choices.push((score, at));
        }
    }
    choices.sort_by_key(|&(score, _)| score);
    for (_, at) in choices {
        if !vacant(m, r, at) || !vacant(m, r, at + IVec2::Y) { continue; }
        if PARTS.iter().filter(|&&(_, x, z)| vacant(m, r, at + ivec2(x,z))).count() < 5 { continue; }
        let p = center(at + IVec2::Y);
        if r.storage_route(m, vec3(p.x, 0., p.y), store, &mut HashSet::new()).is_some() {
            return Some(at);
        }
    }
    None
}

fn recruit(m: &mut Map, r: &Routes, home: IVec2) -> bool {
    let number = m.colony.bandits.arrivals + 1;
    for offset in [ivec2(0, 1), ivec2(-1, 1), ivec2(1, 1), ivec2(-2, 1), ivec2(2, 1)] {
        let at = home + offset;
        if !vacant(m, r, at) { continue; }
        let mut o = Object::at("Villager", at.x, at.y, 0);
        o.color = 1;
        let mut p = Person::new(m, &o, number as usize);
        p.bandit = Some(number);
        let specialty = crate::town_land::scatter(at.x, at.y) as usize % p.skills.len();
        p.skills[specialty] = 7 + (number % 4) as u8;
        p.name = format!("Bandit {number}");
        p.equipment.ready_staff();
        o.person = Some(Box::new(p));
        m.objects.push(o);
        m.colony.bandits.arrivals = number;
        m.colony.bandits.alive += 1;
        return true;
    }
    false
}

fn build(m: &mut Map, r: &Routes, home: IVec2) -> Option<String> {
    let stage = m.colony.bandits.built as usize;
    let &(kind, x, z) = PARTS.get(stage)?;
    let target = home + ivec2(x, z);
    let at = [IVec2::ZERO, IVec2::X, -IVec2::X, -IVec2::Y, IVec2::Y].into_iter()
        .chain((-4..=4).flat_map(|x| (-4..=0).map(move |z| ivec2(x,z))))
        .map(|d| target + d)
        .find(|&at| vacant(m, r, at) && m.allowed(&Object::at(kind, at.x, at.y, 0)))?;
    if stage == 0 && !recruit(m, r, home) {
        m.colony.bandits.anchor = None;
        return None;
    }
    m.objects.push(Object::at(kind, at.x, at.y, 0));
    m.colony.bandits.built += 1;
    if stage == 0 {
        // Keep a pair on sentry duty while the founder builds.
        recruit(m, r, home);
        recruit(m, r, home);
    } else if matches!(stage, 2 | 4 | 7) {
        recruit(m, r, home);
    }
    Some(format!("Bandit camp ({}, {})   ·   {kind}   ·   {} bandits", home.x, home.y, m.colony.bandits.alive))
}

pub(super) fn tick(m: &mut Map, r: &Routes, e: &Edit, dt: f32, changed: bool) -> Option<String> {
    let day = m.colony.fish_growth_days;
    if m.colony.bandits.disabled || day < m.colony.events.camp_day.max(0.5) { return None; }
    let store = IVec2::from_array(m.colony.store);
    let mut message = None;
    m.colony.bandits.check -= dt;
    if m.colony.bandits.check <= 0. {
        m.colony.bandits.check = 2.;
        if m.colony.bandits.anchor.is_none() {
            let at = site(m, r, store)?;
            m.colony.bandits.anchor = Some(at);
            m.colony.bandits.next_raid = day + 2.4;
            message = Some(format!("Bandits spotted at ({}, {}). Scouts expect a raid in two days.", at.x, at.y));
        }
        let home = m.colony.bandits.anchor?;
        let c = &mut m.colony.bandits;
        let before = c.alive;
        c.alive = m.objects.iter().filter(|o| !o.dead() && o.person.as_ref().is_some_and(|p| p.bandit.is_some() && !p.custody.detained())).count() as u32;
        if c.arrivals > 0 && c.alive == 0 {
            return (before > 0).then(|| "Bandit camp defeated. The settlement is safe from raids.".into());
        }
        if c.built == PARTS.len() as u32 && c.alive == 1 && day >= c.next_raid
            && c.funded_recruits < 2 && c.stolen >= 3 * (c.funded_recruits + 1)
        {
            c.next_raid = day + 0.8;
            if recruit(m, r, home) {
                m.colony.bandits.funded_recruits += 1;
                message = Some("Stolen supplies paid for another bandit. Expect a raid tomorrow.".into());
            }
        } else if day >= c.next_build && c.built < PARTS.len() as u32 {
            c.next_build = day + 0.35;
            message = build(m, r, home).or(message);
        }
        let c = &mut m.colony.bandits;
        if day >= c.next_raid && c.alive >= 2 {
            c.fugitive = None;
            c.raids += 1;
            c.next_raid = day + 0.8;
            c.deadline = day + 0.14;
            // Keep a fixed roster. A fallen thief cannot dispatch another guard
            // or empty the camp before the player has time to counterattack.
            let count = if c.alive >= 5 && c.raids > 1 { 2 } else { 1 };
            c.raiders = m.objects.iter().filter(|o| !o.dead())
                .filter_map(|o| o.person.as_ref().filter(|p| !p.custody.detained())?.bandit).take(count).collect();
            message = Some(format!("{} bandits approaching the stockpile", c.raiders.len()));
        }
    }
    let home = m.colony.bandits.anchor?;
    if m.colony.bandits.alive == 0 { return message; }
    let camp = center(home);
    for i in 0..m.objects.len() {
        let Some(id) = m.objects[i].person.as_ref().and_then(|p| p.bandit) else { continue };
        if m.objects[i].dead() || m.objects[i].person.as_ref().is_some_and(|p| p.custody.detained()) { continue; }
        let wounded = m.objects[i].hp() <= 35;
        let mut p = m.objects[i].person.take().unwrap();
        let c = &m.colony.bandits;
        let raiding = !wounded && day < c.deadline && c.raiders.contains(&id);
        // Stagger guard shifts so each pawn walks a different circuit.
        let posts = [ivec2(-3, 1), ivec2(0, 3), ivec2(3, 1), ivec2(3, -2), ivec2(-3, -2)];
        let shift = (m.colony.minutes / 30.) as usize + id as usize;
        let goal = if raiding {
            store
        } else if wounded {
            home + ivec2(id as i32 % 5 - 2, 1)
        } else {
            home + posts[shift % posts.len()]
        };
        p.pace = 0.;
        p.delay -= dt;
        if changed || p.delay <= 0. {
            p.delay = 1.;
            // Guards respond together inside the camp. A retreating thief
            // prioritizes getting home rather than fighting every passerby.
            let enemy = m.objects.iter().enumerate()
                .filter(|(_, o)| !o.dead() && !o.undead())
                .filter_map(|(j, o)| {
                    let other = o.person.as_ref()?;
                    // Hold fire on passersby. An armed expedition can provoke the
                    // whole guard, while thieves only fight on the way to the store.
                    if !raiding && !other.drafted && !other.defending && !other.controlled {
                        return None;
                    }
                    Some((j, other.position))
                })
                .filter(|(_, pos)| {
                    if raiding {
                        pos.distance_squared(p.position) <= 1.6 * 1.6 && (tile(p.position) - store).length_squared() > 1
                    } else {
                        pos.xz().distance_squared(camp) <= 2.25 * 2.25
                    }
                })
                .min_by(|a, b| a.1.distance_squared(p.position).total_cmp(&b.1.distance_squared(p.position)));
            if !wounded && let Some(target) = enemy {
                raids::hunt(m, &mut p, r, &[target], e, dt, changed);
                p.delay = 0.;
                m.objects[i].person = Some(p);
                continue;
            }
            // A fugitive can lash out at livestock in reach once on the way out.
            // A guard takes precedence and walls block the blow.
            if raiding && c.fugitive == Some(id) && let Some(j) = m.colony.fauna.animals.iter()
                .position(|a| a.tamed && a.position.distance_squared(p.position) < 1.5 * 1.5
                    && r.firing_lane(m, p.position, a.position))
            {
                let a = &mut m.colony.fauna.animals[j];
                let damage = crate::editor::melee_damage(p.equipment.weapon);
                let wound = crate::town_health::Injury::weapon(p.equipment.weapon, damage);
                a.trauma.hit(wound, damage);
                a.wounds += damage;
                a.flash = 0.19;
                let species = a.kind;
                let fatal = a.wounds >= crate::town_fauna::life::hp(a);
                if fatal {
                    crate::town_harvest::fallen_from(m, j, crate::town_fauna::death::Cause::Injury(wound));
                }
                m.colony.bandits.fugitive = None;
                message = Some(format!("An escaped bandit {} a tame {species:?}.",
                    if fatal { "killed" } else { "injured" }));
            }
            p.progress = 0.;
            if (tile(p.position) - goal).length_squared() <= 1 {
                p.path.clear();
                if raiding {
                    let mut loot = 0;
                    let quota = m.colony.bandits.alive.min(3);
                    for _ in 0..quota {
                        if crate::town_storage::eat(m, store).is_some() {
                            loot += 1;
                        } else if crate::town_storage::take_grain(m) {
                            loot += 1;
                        } else if m.colony.stock[0] > 0 {
                            m.colony.stock[0] -= 1;
                            loot += 1;
                        } else { break; }
                    }
                    m.colony.bandits.stolen += loot;
                    m.colony.bandits.deadline = day;
                    message = Some(format!("Bandits retreating   ·   {loot} supplies stolen"));
                }
            } else if p.path.is_empty() || changed || p.path.back().is_some_and(|s| (tile(s.dest) - goal).length_squared() > 1) {
                p.path = r.storage_route(m, p.position, goal, &mut HashSet::new()).unwrap_or_default();
                if p.path.is_empty() { p.delay = 6.; }
            }
        }
        nav::advance(&mut p, dt, 0.8);
        m.objects[i].person = Some(p);
    }
    message
}
