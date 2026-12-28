use super::*;
use crate::{inventory::{SWORD, STAFF}, town_health};

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Waves {
    pub enabled: bool,
    pub night: u32,
    active: bool,
    spawned: u32,
    pub(crate) timer: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Walker, Runner, Crawler, Axeman, Knight, Shieldbearer, Archer,
}
use Role::*;

impl Role {
    fn pick(wave: u32, slot: u32) -> Self {
        // Introduce threats in small groups. Later waves rotate the front line.
        let mix: &[Role] = match wave {
            0 | 1 => &[Walker, Walker, Runner, Crawler],
            2 => &[Runner, Walker, Axeman, Crawler, Walker],
            3 => &[Shieldbearer, Archer, Walker, Runner, Crawler, Axeman],
            _ => &[Knight, Runner, Walker, Shieldbearer, Archer, Crawler, Axeman],
        };
        let offset = wave.saturating_sub(4) as usize * 3;
        mix[(slot as usize + offset) % mix.len()]
    }

    fn kit(self) -> (&'static str, u8, Option<usize>) {
        match self {
            Walker => ("Walker", 0, None),
            Runner => ("Runner", 0, None),
            Crawler => ("Crawler", 0, None),
            Axeman => ("Axeman", 0b00010, Some(0)),
            Knight => ("Knight", 0b11111, Some(SWORD)),
            Shieldbearer => ("Shieldbearer", 0b00001, None),
            Archer => ("Archer", 0, Some(1)),
        }
    }
}

impl Object {
    pub(crate) fn wave_attacker(&self) -> bool {
        self.person.as_ref().is_some_and(|p| p.undead > 0 && p.arena_pack.is_none())
    }
    pub(crate) fn undead(&self) -> bool {
        self.person.as_ref().is_some_and(|p| p.undead > 0 || p.bandit.is_some())
    }
}
impl Person {
    pub(crate) fn replay_undead(&mut self, night: u32) {
        loadout(self, night);
    }
    pub(crate) fn is_undead(&self) -> bool {
        self.undead > 0
    }
    pub(crate) fn armor_capacity(&self) -> u8 {
        if !self.is_undead() { return 0; }
        let mask = self.arena_role.map_or_else(|| zombie_armor(self.undead), |role| role.kit().1);
        mask.count_ones() as u8 * 3
    }
    pub(crate) fn shield_raised(&self) -> bool {
        self.arena_role == Some(Shieldbearer) && self.crawl == 0.
    }
    pub(crate) fn archer_draw(&self) -> f32 {
        if self.contestant.is_some() && self.equipment.weapon==1 && self.progress>0.45 {return (1.-self.progress)/0.55;}
        if !self.drawing_bow || self.crawl > 0. { return 0.; }
        ((1. - self.progress) / 0.55).clamp(0., 1.)
    }
    pub(crate) fn restart_chase(&mut self) {
        if self.arena_pack.is_some() { self.alert = 12.; }
        if self.arena_role == Some(Runner) && self.crawl == 0. {
            self.burst_clock = 0.65;
            self.delay = 0.;
        }
    }
    pub(crate) fn sprinting(&self) -> bool {
        self.arena_role == Some(Runner) && self.crawl == 0. && self.pace > 1.8
    }
    pub(crate) fn arena_archer(&self) -> bool {
        self.arena_role == Some(Archer)
    }
    pub(crate) fn exposed_joint(&self, bone: usize, local: Vec3) -> bool {
        if self.arena_role != Some(Knight) { return false; }
        // Narrow bands at the elbow and knee seams on both sides of each hinge.
        let joint_y = match bone {
            2 | 3 => -0.20,
            4 | 5 => -0.31,
            b if (town_health::HINGE..town_health::HINGE+2).contains(&b) => -0.20,
            b if (town_health::HINGE+2..town_health::HINGE+4).contains(&b) => -0.31,
            _ => return false,
        };
        (local.y - joint_y).abs() <= 0.075
    }
    pub(crate) fn vulnerable_head(&self) -> bool {
        matches!(self.arena_role, Some(Walker | Crawler))
    }
    pub(crate) fn arena_name(&self) -> Option<&'static str> {
        if self.bandit.is_some() { return Some("Bandit"); }
        self.arena_role.map(|role| role.kit().0)
    }
    pub(crate) fn crawl_blend(&self) -> f32 {
        crate::pose::ramp(0., 0.78, self.crawl)
    }
    pub(crate) fn cripple_leg(&mut self) {
        if self.is_undead() && self.crawl == 0. {
            self.crawl = 0.001;
            self.drawing_bow = false;
            self.defense_arrow = None;
            self.progress = 0.;
            self.pace = 0.;
            self.delay = 0.;
            self.path.clear();
        }
    }
    pub(crate) fn combat_swing(&self) -> f32 {
        if self.undead > 0 || self.defending || self.contestant.is_some() {
            self.progress
        } else {
            0.
        }
    }
}

fn zombie_armor(n: u32) -> u8 {
    match n {
        1 | 2 => 0,
        3 => 2,
        4 => 3,
        5 => 7,
        6 => 15,
        _ => 31,
    }
}

fn loadout(p: &mut Person, n: u32) {
    equip(p, n, None);
}

fn equip(p: &mut Person, n: u32, role: Option<Role>) {
    p.undead = n;
    p.arena_role = role;
    p.crawl = if role == Some(Crawler) { 0.78 } else { 0. };
    p.burst_clock = 0.;
    p.drawing_bow = false;
    let mut f = crate::Fighter::new(-1.);
    f.bag.fill(None);
    f.arrows = 0;
    f.bandages = 0;
    f.gear = role.map_or_else(|| zombie_armor(n), |v| v.kit().1);
    if role == Some(Archer) {
        f.arrows = 8;
        f.bag[4] = Some(crate::inventory::ARROWS);
    }
    for k in 0..5 {
        let worn = f.gear & (1 << k) != 0;
        f.durability[k] = if worn { 3 } else { 0 };
        f.bag[20 + k] = worn.then_some(6 + k);
    }
    f.bag[25] = match n {
        1 => None,
        2 | 3 => Some(0),
        _ => Some(SWORD),
    };
    if let Some(v) = role { f.bag[25] = v.kit().2; }
    f.weapon = f.bag[25].unwrap_or(3);
    p.equipment = crate::town_pack::Equipment::capture(&f, 0);
    if let Some(v) = role { p.name = v.kit().0.into(); return; }
    p.name = match n {
        1 => "Zombie",
        2 => "Zombie runner",
        3 => "Zombie axeman",
        4 | 5 => "Zombie knight",
        _ => "Zombie elite",
    }
    .into();
}

fn spawn(m: &mut Map, r: &Routes, targets: &[(usize, Vec3)], arena: bool) -> bool {
    let w = &m.colony.waves;
    let anchor = targets
        .get(w.spawned as usize % targets.len().max(1))
        .map_or(Vec3::ZERO, |t| t.1);
    let radius = (m.size as f32 * 0.38).clamp(5., 15.);
    for k in 0..96 {
        let angle = (w.spawned as f32 + w.night as f32 * 0.73 + k as f32) * 2.399963;
        let at = (anchor.xz() + Vec2::from_angle(angle) * (radius + (k % 6) as f32 - 2.))
            .floor()
            .as_ivec2();
        let pos = center(at);
        if !m.inside(at)
            || !r.clear_spawn(at)
            || m.tile(at.x, at.y).kind == "Water"
            || r.lights
                .iter()
                .any(|(l, range)| pos.distance(*l) <= range + 0.5)
            || targets
                .iter()
                .any(|(_, v)| pos.distance(v.xz()) < radius * 0.68)
            || m.objects.iter().any(|o| {
                o.person
                    .as_ref()
                    .is_some_and(|p| pos.distance(p.position.xz()) < 1.)
                    || (crate::town::home(o) && o.tiles().any(|v| v == at))
            })
        {
            continue;
        }
        let mut o = Object::at("Villager", at.x, at.y, 0);
        if !m.allowed(&o)
            || m.objects
                .iter()
                .any(|other| other.kind == "Villager" && other.pos() == at)
        {
            continue;
        }
        let mut p = Person::new(m, &o, 0);
        if crate::editor::yard_blocks(&m.colony.fauna, p.position, p.position) {
            continue;
        }
        equip(&mut p, w.night, arena.then(|| Role::pick(w.night, w.spawned)));
        o.person = Some(Box::new(p));
        m.objects.push(o);
        return true;
    }
    false
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct DraftGear {
    #[serde(default)]
    tracked: bool,
    armor: u8,
    weapon: Option<usize>,
}

impl DraftGear {
    pub(super) fn tracked() -> Self {
        Self { tracked: true, ..default() }
    }

    fn legacy(fighter: &crate::Fighter) -> Self {
        Self {
            armor: fighter.gear,
            weapon: fighter.bag[crate::inventory::HAND]
                .filter(|&id| id == 1 || crate::inventory::melee(id)),
            ..Self::tracked()
        }
    }
}

impl Person {
    pub(crate) fn keep_manual_gear(&mut self, slot: usize, fighter: &crate::Fighter) {
        if !self.drafted { return; }
        if self.draft_gear.as_ref().is_none_or(|g| !g.tracked) {
            self.draft_gear = Some(DraftGear::legacy(fighter));
        }
        if let Some(gear) = &mut self.draft_gear {
            match slot {
                20..=24 => gear.armor &= !(1 << (slot - 20)),
                crate::inventory::HAND => gear.weapon = None,
                _ => {}
            }
        }
    }
}

// Use the same pocket, pack and condition data as manual equipment changes.
pub(super) fn arm(p: &mut Person) {
    use crate::inventory::{HAND, is_pocket};
    let mut f = crate::Fighter::new(-1.);
    p.equipment.apply(&mut f);
    if p.drafted && p.draft_gear.as_ref().is_none_or(|gear| !gear.tracked) {
        // Old saves can already have a draft loadout equipped before redrafting.
        p.draft_gear = Some(DraftGear::legacy(&f));
    }
    let original_armor = f.gear;
    let original_weapon = f.bag[HAND];
    for k in 0..5 {
        if f.bag[20 + k].is_none()
            && let Some(piece) = f.carried(&[6 + k])
        {
            f.bag[20 + k] = Some(piece.item);
            f.set_wear(20 + k, piece.wear);
        }
    }
    let arrows = p.equipment.ammo() > 0;
    if !crate::inventory::melee(f.weapon) && !(f.weapon == 1 && arrows) {
        for id in [STAFF, SWORD, 0, 1] {
            if id == 1 && !arrows {
                continue;
            }
            if let Some(slot) = f.bag.iter().enumerate()
                .position(|(slot, item)| is_pocket(slot) && *item == Some(id))
            {
                f.swap_slots(HAND, slot);
                f.weapon = id;
                if slot < 5 {
                    f.hand_home = slot;
                }
                break;
            }
            let packed = (0..2).find_map(|bag| {
                f.contents(bag).into_iter().find(|(_, loot)| loot.item == id)
                    .map(|(slot, _)| (bag, slot))
            });
            if let Some((bag, slot)) = packed {
                let mut staged = f.clone();
                let Some(weapon) = staged.pull(bag, slot, true) else { continue };
                if let Some(previous) = staged.take_slot(HAND) {
                    let stowed = staged.receive_loot(previous.clone(), None).is_some()
                        || staged.put_in(bag, previous.clone()).is_some()
                        || staged.put_in(1 - bag, previous).is_some();
                    if !stowed {
                        continue;
                    }
                }
                staged.bag[HAND] = Some(id);
                staged.set_wear(HAND, weapon.wear);
                staged.weapon = id;
                f = staged;
                break;
            }
        }
    }
    if p.drafted && let Some(gear) = &mut p.draft_gear {
        gear.armor |= f.gear & !original_armor;
        if f.bag[HAND] != original_weapon {
            gear.weapon = f.bag[HAND];
        }
    }
    p.equipment.sync_readied_gear(&f);
}

pub(super) fn stow_draft_gear(p: &mut Person) {
    use crate::inventory::HAND;
    let mut fighter = crate::Fighter::new(-1.);
    p.equipment.apply(&mut fighter);
    let gear = p.draft_gear.take().filter(|gear| gear.tracked)
        .unwrap_or_else(|| DraftGear::legacy(&fighter));
    let mut remaining = DraftGear::tracked();
    let stow_hand = gear.weapon.is_some() && fighter.bag[HAND] == gear.weapon;
    let slots = stow_hand.then_some(HAND).into_iter()
        .chain((20..25).filter(|slot| gear.armor & (1 << (slot - 20)) != 0));
    for slot in slots {
        let Some(loot) = fighter.take_slot(slot) else { continue };
        let stowed = if slot == HAND {
            fighter.receive_loot(loot.clone(), Some(fighter.hand_home)).is_some()
                || fighter.put_in(0, loot.clone()).is_some()
                || fighter.put_in(1, loot.clone()).is_some()
        } else {
            fighter.put_in(0, loot.clone()).is_some()
                || fighter.put_in(1, loot.clone()).is_some()
                || fighter.receive_loot(loot.clone(), None).is_some()
        };
        if !stowed {
            fighter.bag[slot] = Some(loot.item);
            fighter.set_wear(slot, loot.wear);
            if slot == HAND {
                remaining.weapon = Some(loot.item);
            } else {
                remaining.armor |= 1 << (slot - 20);
            }
        }
    }
    fighter.weapon = fighter.bag[HAND].unwrap_or(3);
    p.equipment.sync_readied_gear(&fighter);
    p.draft_gear = Some(remaining);
}

pub(super) fn defend(m: &mut Map, p: &mut Person, r: &Routes, e: &Edit, dt: f32) -> bool {
    let target = if p.drafted || m.colony.bandits.alive > 0
        || m.colony.waves.enabled && !(360.0..1320.0).contains(&m.colony.minutes)
    {
        m.objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.undead() && !o.dead() && !o.person.as_ref().is_some_and(|q| q.custody.detained()))
            .map(|(i, o)| (i, o.person.as_ref().unwrap().position))
            .filter(|(i, pos)| {
                let radius = if !p.drafted && m.objects[*i].person.as_ref().is_some_and(|b| b.bandit.is_some()) {
                    // Only an explicit expedition should initiate combat at the camp.
                    if m.colony.bandits.anchor.is_some_and(|home| pos.xz().distance_squared(center(home)) <= 36.) {
                        return false;
                    }
                    3.
                } else { 12. };
                pos.distance_squared(p.position) < radius * radius
            })
            .min_by(|a, b| {
                a.1.distance_squared(p.position)
                    .total_cmp(&b.1.distance_squared(p.position))
            })
    } else {
        None
    };
    let Some(target) = target else {
        if p.defending {
            p.cancel();
        }
        return false;
    };
    if !p.defending {
        p.cancel();
        p.defending = true;
        arm(p);
    } else if p.equipment.weapon == 1 && p.equipment.ammo() == 0 {
        arm(p);
    }
    hunt(m, p, r, &[target], e, dt, false);
    true
}

pub(super) fn hunt(
    m: &mut Map,
    p: &mut Person,
    r: &Routes,
    targets: &[(usize, Vec3)],
    edit: &Edit,
    dt: f32,
    changed: bool,
) {
    p.pace = 0.;
    p.door = None;
    let crawling = p.is_undead() && p.crawl > 0.;
    if crawling {
        p.crawl = (p.crawl + dt).min(0.78);
        if p.crawl < 0.78 { return; }
    }
    let Some(&(i, to)) = targets.iter().min_by(|a, b| {
        a.1.distance_squared(p.position)
            .total_cmp(&b.1.distance_squared(p.position))
    }) else {
        return;
    };
    let delta = to - p.position;
    let tier = p.undead.saturating_sub(1).min(14) as f32;
    let runner = p.arena_role == Some(Runner) && !crawling;
    let archer = p.arena_archer() && !crawling;
    let bow = (p.defending || archer && delta.length() >= 2.4)
        && p.equipment.weapon == 1 && p.equipment.ammo() > 0;
    if archer && p.drawing_bow && !bow {
        // Closing the gap interrupts the draw. The archer must wind up a new attack.
        p.progress = 0.;
        p.drawing_bow = false;
    }
    // Spawn coordinates keep route preference and stride stable across reloads.
    let style = (p.origin[0].wrapping_mul(31) ^ p.origin[1].wrapping_mul(17)) as usize;
    let stride = [0.94, 1.0, 1.06][style % 3];
    // Living raiders use the same weapon reach, contact timing and damage as defenders.
    // Do not set defending: it also enables bow fire and drafted hold orders.
    let human_melee = p.defending || p.bandit.is_some();
    let reach = if human_melee { crate::editor::melee_reach(p.equipment.weapon) } else if crawling { 1.1 } else {
        match p.equipment.weapon {
            STAFF => 1.78,
            SWORD => 1.55,
            0 => 1.4,
            _ => 1.1,
        }
    };
    let close = delta.length() <= reach;
    // A runner can pursue during recovery. A missed wind-up cannot hit remotely
    // or turn into free damage if the player comes back into range.
    if runner && !close && p.progress > 0. {
        p.progress = p.progress.min(crate::pose::MELEE_CONTACT);
    }
    let speed = if crawling { 0.35 / WALK_SPEED }
        else if p.defending { 1.55 }
        else if let Some(role) = p.arena_role {
            // World units per second. Keep each silhouette's pace distinct on late waves.
            let pace = match role {
                Walker => 0.96,
                Runner => {
                    if (0.65..1.95).contains(&p.burst_clock) { 4.35 } else { 1.32 }
                }
                Crawler => 0.35,
                Axeman => 1.28,
                Knight => 1.14,
                Shieldbearer => 1.06,
                Archer => 1.42,
            };
            pace * stride / WALK_SPEED
        } else { (0.9 + tier * 0.16) * stride };
    p.delay -= dt;
    let ranged = bow
        && delta.length() <= 10.
        && r.firing_lane(m, p.position, to)
        && !m
            .objects
            .iter()
            .filter(|o| !o.dead())
            .filter_map(|o| o.person.as_ref())
            .any(|other| {
                let offset = other.position - p.position;
                let t = offset.dot(delta) / delta.length_squared().max(0.001);
                other.is_undead() == p.is_undead()
                    && t > 0. && t < 1.
                    && (offset - delta * t).length() < 0.55
            });
    let barrier = if !crawling && p.arena_role == Some(Axeman) && !close {
        breach::obstruction(m, p.position, to)
    } else { None };
    if let Some((index, at)) = barrier
        && p.position.xz().distance(at.xz()) <= 1.36
        && (p.position.y - at.y).abs() <= 0.8
        && r.firing_lane(m, p.position, at.lerp(p.position, 0.56))
    {
        breach::chop(m, p, index, at, dt);
        return;
    }
    if archer && ranged {
        p.path.clear();
        p.delay = 0.;
    } else if changed
        || p.delay <= 0.
        || (runner && p.path.back().is_some_and(|step| tile(step.dest) != tile(to)))
        || (close && (p.progress <= 0. || (0.45..=0.6).contains(&p.progress)))
    {
        p.path = if p.is_undead() {
            barrier.and_then(|(index, _)| r.relocation_path(m, p.position, &m.objects[index]))
                .or_else(|| r.pursuit(m, p, to, style))
        } else {
            r.chase(m, p.position, to)
        }.unwrap_or_default();
        p.delay = if runner { 0.22 } else { 0.65 };
    }
    // A gate step normally tells navigation to open both leaves. Raiders must
    // strike the entrance from outside instead. Keep the route during the
    // swing so a closed gate does not force a fresh search every frame.
    if p.is_undead() && !ranged
        && let Some(step) = p.path.front()
        && let Some(key) = step.door
        && matches!(key.3, usize::MAX | crate::town_light::FENCE_GATE)
        && let Some(index) = m.objects.iter().position(|o| {
            matches!(o.kind.as_str(), "Gate" | "Fence Gate")
                && o.build_step.is_none() && !o.decor && o.mine_floor.is_none()
                && crate::town_light::gate_key(o) == key
                && tile(o.center()) == tile(step.dest)
        })
    {
        if m.objects[index].breach_hits < 3 {
            let at = step.dest;
            let approach = std::mem::take(&mut p.path);
            breach::chop(m, p, index, at, dt);
            if m.objects[index].breach_hits == 3 {
                // An unfinished swing must not become the next melee attack.
                p.progress = 0.;
                p.delay = 0.;
            } else {
                p.path = approach;
                p.delay = p.progress * 2.25;
            }
        }
        return;
    }
    // A moving player can stand far from the center of the goal tile. Finish
    // the approach to their actual position without stepping across a door.
    if p.arena_role.is_some() && !close && tile(to) == tile(p.position)
        && (to.y - p.position.y).abs() < 0.55 && r.firing_lane(m, p.position, to)
    {
        p.path.clear();
        p.path.push_back(nav::Step { dest: to, door: None });
    }
    let hit = ranged
        || (!bow
            && close
            && (tile(to) == tile(p.position) && (to.y - p.position.y).abs() < 0.55
                || p.path.len() == 1 && p.path[0].door.is_none()));
    if archer && p.drawing_bow && !ranged {
        p.drawing_bow = false;
        p.progress = 0.;
    }
    if hit {
        p.heading = delta.x.atan2(delta.z);
        if p.progress <= 0. {
            p.restart_chase();
            p.progress = 1.;
            p.drawing_bow = archer && ranged;
        }
    } else if (runner || p.progress <= 0.) && !(p.defending && (p.stay || p.drafted)) {
        let before = p.position;
        let mut travel_dt = dt;
        // Check before consuming a waypoint or advancing the walk cycle.
        if let Some(step) = p.path.front() {
            // A full sprint step can cross the body clearance from outside
            // attack range. Shorten the step instead of rejecting it forever.
            if runner && !close && (to.y - before.y).abs() < 1.6 {
                let gap = before.xz().distance(to.xz()) - 0.74;
                if gap > 0. { travel_dt = travel_dt.min(gap / (WALK_SPEED * speed)); }
            }
            let next = before.move_towards(step.dest, (if crawling || p.arena_role.is_some() { WALK_SPEED } else { 1.15 }) * travel_dt * speed);
            if crate::editor::yard_blocks(&m.colony.fauna, before, next)
                || m.objects.iter().filter(|o| !o.dead()).filter_map(|o| o.person.as_ref())
                    .any(|other| {
                        let at = other.position;
                        (at.y - next.y).abs() < 1.6
                            && at.xz().distance(next.xz()) < 0.73
                            && at.xz().distance_squared(next.xz()) < at.xz().distance_squared(before.xz())
                    })
            {
                p.delay = p.delay.min(0.2);
                return;
            }
        }
        nav::advance(p, travel_dt, speed);
        if runner && p.position != before {
            p.burst_clock = (p.burst_clock + travel_dt) % 3.8;
        }
    }
    let prev = p.progress;
    let period = if crawling && p.arena_role.is_some() {
        1.55
    } else if archer {
        2.15
    } else if p.arena_role == Some(Axeman) {
        2.25
    } else if p.arena_role.is_some() {
        1.35
    } else if bow {
        1.5
    } else if human_melee {
        crate::pose::melee_period(p.equipment.weapon)
    } else {
        1.45 - tier * 0.05
    };
    p.progress = (prev - dt / period).max(0.);
    if hit && prev > 0.45 && p.progress <= 0.45 && !m.objects[i].dead() {
        if ranged && (!archer || p.drawing_bow) {
            p.drawing_bow = false;
            if p.defense_arrow.is_none() && p.equipment.shoot() {
                let low = m.objects[i].person.as_deref().map_or(0., Person::crawl_blend);
                p.defense_arrow = Some(to + Vec3::Y * (1.02 - 0.68 * low));
            }
            return;
        }
        if ranged { return; }
        let mut damage = if crawling && p.arena_role.is_some() {
            8.
        } else if let Some(role) = p.arena_role {
            match role {
                Walker => 10., Runner => 8., Crawler => 8., Axeman => 26.,
                Knight => 20., Shieldbearer => 10., Archer => 4.,
            }
        } else if p.equipment.weapon == crate::inventory::STICK {
            crate::inventory::STICK_DAMAGE
        } else if human_melee {
            crate::editor::melee_damage(p.equipment.weapon)
        } else {
            8. + tier * 1.5
                + match p.equipment.weapon {
                    STAFF => 5.,
                    SWORD => 6.,
                    0 => 4.,
                    _ => 0.,
                }
        };
        if let Some(a) = edit.player.as_ref().filter(|a| a.index == i) {
            damage = crate::editor::guarded_power(
                damage,
                a.guard,
                -delta
                    .xz()
                    .normalize_or_zero()
                    .dot(vec2(a.heading.sin(), a.heading.cos())),
            );
        }
        let bone = town_health::Bone {
            key: town_health::key(&m.objects[i]),
            part: if crawling {
                let yaw = m.objects[i].person.as_ref().map_or(0., |target| target.heading);
                let left = Quat::from_rotation_y(yaw) * Vec3::X;
                let pair = if p.arena_role.is_some() { 4 } else { 2 };
                town_health::HINGE + pair + usize::from((-delta).dot(left) < 0.)
            } else { 0 },
        };
        let kind = if p.is_undead() && (crawling || !matches!(p.arena_role, Some(Axeman | Knight))) {
            town_health::Injury::Bite
        } else {
            town_health::Injury::weapon(p.equipment.weapon,damage)
        };
        town_health::hit(&mut m.objects[i], bone, Vec3::ZERO, damage,kind);
    }
}

pub(crate) fn populate_regions(m: &mut Map, towns: &[IVec2], trails: &[IVec2], seed: u32) {
    let mut routes = Routes::default();
    routes.rebuild(m, 1);
    for (id, &anchor) in towns.iter().chain(trails).enumerate() {
        let mut state = seed ^ crate::town_land::scatter(anchor.x,anchor.y);
        let mut roll = |n: u32| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 8) % n
        };
        let origin = anchor + ivec2(roll(5) as i32-2, roll(5) as i32-2);
        let count = if id < towns.len() { 4 + roll(2) } else { 3 };
        let mut made = 0;
        for _ in 0..96 {
            let at = origin + ivec2(roll(7) as i32-3, roll(7) as i32-3);
            if !m.inside(at) || !routes.clear_spawn(at) || m.tile(at.x,at.y).kind == "Water"
                || m.objects.iter().any(|o| o.contains(at)) { continue; }
            let mut o = Object::at("Villager", at.x, at.y, 0);
            let mut p = Person::new(m, &o, 0);
            if crate::editor::yard_blocks(&m.colony.fauna, p.position, p.position) { continue; }
            let role = if made == 0 { Walker } else if id >= towns.len() {
                Role::pick(1, roll(4))
            } else { Role::pick(4, roll(7)) };
            equip(&mut p, 1, Some(role));
            p.arena_pack = Some(anchor);
            o.person = Some(Box::new(p));
            m.objects.push(o);
            made += 1;
            if made == count { break; }
        }
    }
}

fn tick_packs(m: &mut Map, r: &Routes, e: &Edit, targets: &[(usize, Vec3)], dt: f32, changed: bool) {
    // Share sightings within each group. Distant groups do no pathfinding.
    let mut alert = std::collections::HashMap::new();
    for o in &m.objects {
        let Some(p) = o.person.as_ref() else { continue };
        let Some(id) = p.arena_pack else { continue };
        if o.dead() { continue; }
        let timer = alert.entry(id).or_insert(0.0f32);
        if *timer >= 12. { continue; }
        *timer = timer.max(p.alert - dt);
        if targets.iter().any(|&(_, to)| {
            let d = to.distance_squared(p.position);
            d < 4. || d < 81. && r.firing_lane(m, p.position, to)
        }) { *timer = 12.; }
    }
    for i in 0..m.objects.len() {
        let Some(id) = m.objects[i].person.as_ref().and_then(|p| p.arena_pack) else { continue };
        if m.objects[i].dead() { continue; }
        let p = m.objects[i].person.as_mut().unwrap();
        if alert[&id] <= 0. {
            if p.alert > 0. {
                p.alert = 0.;
                p.path.clear();
                p.pace = 0.;
                p.progress = 0.;
                p.drawing_bow = false;
                p.defense_arrow = None;
            }
            continue;
        }
        p.alert = alert[&id];
        let mut p = m.objects[i].person.take().unwrap();
        hunt(m, &mut p, r, targets, e, dt, changed);
        m.objects[i].person = Some(p);
    }
}

pub(super) fn tick(
    m: &mut Map,
    e: &Edit,
    r: &Routes,
    dt: f32,
    changed: bool,
    removed: &mut Vec<usize>,
) -> bool {
    let night = !(360.0..1320.0).contains(&m.colony.minutes);
    let targets: Vec<_> = if night && m.colony.waves.enabled { m
        .objects
        .iter()
        .enumerate()
        .filter_map(|(i, o)| {
            let p = o.person.as_ref()?;
            (!o.undead() && !o.dead()).then_some((i, p.position))
        })
        .collect() } else { Vec::new() };
    let w = &mut m.colony.waves;
    if !night || !w.enabled {
        if !night {
            w.active = false;
        }
        if w.spawned > 0 {
            removed.extend(
                m.objects
                    .iter()
                    .enumerate()
                    .filter_map(|(i, o)| o.wave_attacker().then_some(i)),
            );
            w.spawned = 0;
            w.timer = 0.;
        }
        return false;
    }
    if dt <= 0. {
        return false;
    }
    if !w.active {
        w.active = true;
        w.night = w.night.saturating_add(1);
    }
    w.timer -= dt;
    let cap = 3 + w.night.min(17);
    let due = w.timer <= 0. && w.spawned < cap;
    let spawned = due && spawn(m, r, &targets, false);
    if due {
        let w = &mut m.colony.waves;
        w.timer = if spawned {
            (7. - w.night as f32 * 0.4).max(2.)
        } else {
            1.
        };
        w.spawned += u32::from(spawned);
    }
    for i in 0..m.objects.len() {
        if !m.objects[i].wave_attacker() || m.objects[i].dead() {
            continue;
        }
        let mut p = m.objects[i].person.take().unwrap();
        hunt(m, &mut p, r, &targets, e, dt, changed);
        m.objects[i].person = Some(p);
    }
    spawned
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arena_rounds_restart_in_daylight_after_intermission() {
        let mut t = Town { map: Map::blank(32), ..default() };
        let mut e = Edit::default();
        t.map.colony.minutes = 1320.;
        let mut r = Routes::default();
        t.map.colony.minutes = 720.;
        t.map.colony.waves.enabled = true;
        simulate(&mut t, &mut e, &mut r, 0.1);
        assert_eq!(t.map.colony.waves.night, 1);
        assert!(t.map.objects[0].undead());
        let zombie = &mut t.map.objects[0];
        let fallen_at = Vec3::new(1.25, 0., -0.75);
        zombie.person.as_mut().unwrap().position = fallen_at;
        assert!(town_health::hurt(zombie, 200.));
        assert!(zombie.dead());
        t.map.colony.waves.spawned = 4;
        simulate(&mut t, &mut e, &mut r, 0.1);
        for _ in 0..45 { simulate(&mut t, &mut e, &mut r, 0.1); }
        assert_eq!(t.map.objects.len(), 1);
        assert!(t.map.objects[0].dead());
        for _ in 0..7 { simulate(&mut t, &mut e, &mut r, 0.1); }
        assert_eq!(t.map.colony.waves.night, 2);
        assert!(t.map.objects[1].wave_attacker() && !t.map.objects[1].dead());
        assert_eq!(t.map.objects[0].person.as_ref().unwrap().position, fallen_at);
        t.map.colony.waves.enabled = false;
        simulate(&mut t, &mut e, &mut r, 0.1);
        assert_eq!(t.map.objects.len(), 1);
        assert!(t.map.objects[0].dead());
        assert_eq!(t.map.objects[0].person.as_ref().unwrap().position, fallen_at);
        assert_eq!(t.map.colony.arena_kills, 1);
    }
    #[test]
    fn night_cycle_light_and_equipment() {
        let mut t = Town {
            map: Map::blank(32),
            ..default()
        };
        let mut e = Edit::default();
        let mut r = Routes::default();
        t.map.colony.waves.enabled = true;
        simulate(&mut t, &mut e, &mut r, 0.1);
        assert!(t.map.objects.is_empty());
        t.map.colony.minutes = 1320.;
        r.lights.push((Vec2::ZERO, 50.));
        simulate(&mut t, &mut e, &mut r, 0.1);
        assert!(t.map.objects.is_empty());
        r.lights.clear();
        for _ in 0..12 {
            simulate(&mut t, &mut e, &mut r, 0.1);
        }
        assert!(t.map.objects[0].undead());
        t.map.colony.minutes = 1439.9;
        simulate(&mut t, &mut e, &mut r, 0.1);
        assert_eq!(t.map.colony.waves.night, 1);
        for n in 2..=7 {
            t.map.colony.minutes = 360.;
            simulate(&mut t, &mut e, &mut r, 0.1);
            assert!(t.map.objects.is_empty());
            t.map.colony.minutes = 1320.;
            simulate(&mut t, &mut e, &mut r, 0.1);
            assert_eq!(t.map.colony.waves.night, n);
            let f = town_health::fighter(&t.map.objects[0]);
            assert_eq!(f.weapon, if n < 4 { 0 } else { SWORD });
            assert_eq!(f.gear != 0, n >= 3);
        }
        t.map.colony.waves.enabled = false;
        simulate(&mut t, &mut e, &mut r, 0.1);
        assert!(t.map.objects.is_empty());
    }
    #[test]
    fn armor_survives_reload_and_breaks_on_contact() {
        let mut m = Map::blank(32);
        m.colony.waves.night = 5;
        m.colony.waves.enabled = true;
        assert!(spawn(&mut m, &Routes::default(), &[], false));
        let mut saved: Map = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert!(saved.colony.waves.enabled);
        let o = &mut saved.objects[0];
        assert!(o.undead());
        let b = town_health::Bone {
            key: town_health::key(o),
            part: 1,
        };
        for _ in 0..3 {
            assert!(!town_health::melee_hit(o, b, Vec3::ZERO, 10.));
        }
        assert!(town_health::melee_hit(o, b, Vec3::ZERO, 10.));
        assert_eq!(o.hp(), 90);
    }
    #[test]
    fn wall_stops_contact() {
        let mut m = Map::blank(32);
        m.objects.push(Object::at("Wall", 0, 0, 0));
        let mut o = Object::at("Villager", 0, 1, 0);
        let victim = Person::new(&m, &o, 0);
        let to = victim.position;
        o.person = Some(Box::new(victim));
        m.objects.push(o);
        let mut z = Person::new(&m, &Object::at("Villager", 0, 0, 0), 1);
        loadout(&mut z, 4);
        let mut r = Routes::default();
        r.rebuild(&m, 1);
        assert!(!r.firing_lane(&m, z.position, to));
        z.progress = 0.46;
        hunt(&mut m, &mut z, &r, &[(1, to)], &Edit::default(), 0.1, true);
        assert_eq!(m.objects[1].hp(), 100);
    }
    #[test]
    fn bow_spends_ammo_then_switches_to_owned_weapon() {
        let mut m = Map::blank(32);
        m.colony.minutes = 1320.;
        m.colony.waves.enabled = true;
        let mut o = Object::at("Villager", 0, 6, 0);
        let mut z = Person::new(&m, &o, 0);
        loadout(&mut z, 1);
        let target = z.position;
        o.person = Some(Box::new(z));
        m.objects.push(o);
        let mut r = Routes::default();
        r.rebuild(&m, 1);
        let mut p = Person::new(&m, &Object::at("Villager", 0, 0, 0), 0);
        let mut f = crate::Fighter::new(-1.);
        f.arrows = 1;
        p.equipment = crate::town_pack::Equipment::capture(&f, 1);
        let e = Edit::default();
        for _ in 0..10 {
            assert!(defend(&mut m, &mut p, &r, &e, 0.1));
        }
        assert_eq!(p.equipment.ammo(), 0);
        assert_eq!(p.defense_arrow, Some(target + Vec3::Y * 1.02));
        assert_eq!(p.equipment.weapon, 0);
        m.colony.minutes = 360.;
        assert!(!defend(&mut m, &mut p, &r, &e, 0.1));
        assert!(!p.defending && p.path.is_empty() && p.combat_swing() == 0.);
    }
    #[test]
    fn packed_armor_preserves_wear_and_breaks_under_attack() {
        let m = Map::blank(32);
        let mut o = Object::at("Villager", 0, 0, 0);
        let mut p = Person::new(&m, &o, 0);
        p.equipment.outfit(0);
        arm(&mut p);
        assert_eq!(p.equipment.weapon, SWORD);
        assert_eq!(p.equipment.gear, 31);
        o.person = Some(Box::new(p));
        let b = town_health::Bone {
            key: town_health::key(&o),
            part: 0,
        };
        for left in (0..3).rev() {
            assert!(!town_health::melee_hit(&mut o, b, Vec3::ZERO, 8.));
            assert!(o.harvest.as_ref().unwrap().flash > 0.);
            arm(o.person.as_mut().unwrap());
            assert_eq!(town_health::fighter(&o).durability[1], left);
        }
        assert!(town_health::melee_hit(&mut o, b, Vec3::ZERO, 8.));
        assert_eq!(o.hp(), 92);
    }
    fn raid_line(zs: &[i32]) -> (Map, Routes) {
        let mut m = Map::blank(32);
        for z in std::iter::once(0).chain(zs.iter().copied()) {
            let mut o = Object::at("Villager", 0, z, 0);
            let mut p = Person::new(&m, &o, 0);
            if z != 0 {
                loadout(&mut p, 1);
            }
            o.person = Some(Box::new(p));
            m.objects.push(o);
        }
        let mut r = Routes::default();
        r.rebuild(&m, 1);
        (m, r)
    }

    #[test]
    fn arena_roster_gear_and_counters() {
        let roles = [Walker, Runner, Crawler, Axeman, Knight, Shieldbearer, Archer];
        for role in roles {
            assert!((0..7).any(|i| Role::pick(4, i) == role));
            let (mut m, _) = raid_line(&[4]);
            let o = &mut m.objects[1];
            let p = o.person.as_mut().unwrap();
            equip(p, 4, Some(role));
            assert_eq!(p.armor_capacity(), p.equipment.armor_points());
            assert_eq!(p.crawl > 0., role == Crawler);
            assert_eq!(p.shield_raised(), role == Shieldbearer);
            let key = town_health::key(o);
            let arrow = |o: &mut Object, part, y| town_health::strike(o,
                town_health::Bone { key, part }, Vec3::Y * y, Vec3::Z, 0.6, 0.1);
            match role {
                Walker | Crawler => {
                    assert!(arrow(o, 1, 0.));
                    assert!(o.dead());
                }
                Runner | Shieldbearer => {
                    assert!(arrow(o, town_health::HINGE + 4, -0.55));
                    let p = o.person.as_ref().unwrap();
                    assert!(p.crawl > 0. && !p.shield_raised());
                }
                Knight => {
                    assert!(!arrow(o, 0, 0.));
                    assert!(arrow(o, town_health::HINGE + 2, -0.31));
                    assert_eq!(o.person.as_ref().unwrap().equipment.armor_points(), 14);
                }
                Axeman => assert_eq!(o.person.as_ref().unwrap().equipment.weapon, 0),
                Archer => assert_eq!(o.person.as_ref().unwrap().equipment.ammo(), 8),
            }
        }
    }

    #[test]
    fn runner_chases_after_windup_contact_or_non_leg_hit() {
        for attack_frames in [1, 9] {
            let (mut map, routes) = raid_line(&[1]);
            let victim = map.objects[0].person.as_ref().unwrap().position;
            let mut z = map.objects[1].person.take().unwrap();
            equip(&mut z, 1, Some(Runner));
            for frame in 0..attack_frames {
                hunt(&mut map, &mut z, &routes, &[(0, victim)], &Edit::default(), 0.1, frame == 0);
            }
            assert_eq!(map.objects[0].hp() < 100, attack_frames == 9);
            let hp = map.objects[0].hp();
            let before = z.position;
            let away = victim - Vec3::Z * 5.;
            map.objects[0].person.as_mut().unwrap().position = away;
            hunt(&mut map, &mut z, &routes, &[(0, away)], &Edit::default(), 0.1, false);
            assert!(z.sprinting() && z.position.distance(away) < before.distance(away));
            assert_eq!(map.objects[0].hp(), hp);
            z.burst_clock = 3.;
            map.objects[1].person = Some(z);
            let o = &mut map.objects[1];
            let chest = town_health::Bone { key: town_health::key(o), part: 0 };
            assert!(town_health::strike(o, chest, Vec3::ZERO, Vec3::Z, 0.5, 0.1));
            let mut z = o.person.take().unwrap();
            hunt(&mut map, &mut z, &routes, &[(0, away)], &Edit::default(), 0.1, false);
            assert!(z.sprinting() && z.crawl == 0.);
        }
    }

    #[test]
    fn archer_uses_ammo_at_range_and_stops_drawing_up_close() {
        let (mut m, r) = raid_line(&[6]);
        let mut p = m.objects[1].person.take().unwrap();
        equip(&mut p, 3, Some(Archer));
        let target = m.objects[0].person.as_ref().unwrap().position;
        let edit = Edit::default();
        for i in 0..13 { hunt(&mut m, &mut p, &r, &[(0, target)], &edit, 0.1, i == 0); }
        assert_eq!(p.equipment.ammo(), 7);
        assert!(p.defense_arrow.take().is_some());
        p.position = target + Vec3::Z;
        for i in 0..30 { hunt(&mut m, &mut p, &r, &[(0, target)], &edit, 0.1, i == 0); }
        assert_eq!(p.equipment.ammo(), 7);
        assert!(p.defense_arrow.is_none() && m.objects[0].hp() < 100);
    }

    #[test]
    fn night_wave_batters_the_gate_without_opening_it_and_walks_through_after_removal() {
        for (kind, x) in [("Gate", -1), ("Fence Gate", 0)] {
            let (mut m, mut r) = raid_line(&[2]);
            m.objects.push(Object::at(kind, x, 1, 0));
            r.rebuild(&m, 2);
            let mut attacker = m.objects[1].person.take().unwrap();
            let start = attacker.position;
            let target = m.objects[0].person.as_ref().unwrap().position;
            let edit = Edit::default();
            for frame in 0..62 {
                hunt(&mut m, &mut attacker, &r, &[(0, target)], &edit, 0.1, frame == 0);
                assert_eq!(attacker.position, start);
                assert!(attacker.door.is_none());
                if frame == 0 { assert_eq!(m.objects[2].breach_hits, 0); }
                if frame == 25 {
                    let saved = serde_json::to_vec(&m).unwrap();
                    m = serde_json::from_slice(&saved).unwrap();
                    assert_eq!(m.objects[2].breach_hits, 1);
                }
            }
            assert_eq!(m.objects[2].breach_hits, 3);
            assert_eq!(m.objects[0].hp(), 100);
            m.objects[1].person = Some(attacker);
            m.objects[0].person.as_mut().unwrap().stay = true;
            m.colony.minutes = 1320.;
            m.colony.waves.enabled = true;
            m.colony.waves.timer = 90.;
            m.objects.push(Object::at("Palisade", 6, 1, 0));
            let mut town = Town { map: m, selected: Some(3), ..default() };
            let mut edit = edit;
            test_advance(&mut town, &mut edit, 1);
            assert_eq!(town.selected, Some(2));
            assert_eq!(town.map.objects[2].kind, "Palisade");
            // Hold the victim stationary so fleeing cannot mask passage.
            let mut m = town.map;
            r.rebuild(&m, 3);
            let mut attacker = m.objects[1].person.take().unwrap();
            let target = m.objects[0].person.as_ref().unwrap().position;
            for frame in 0..60 {
                hunt(&mut m, &mut attacker, &r, &[(0, target)], &edit, 0.1, frame == 0);
                if m.objects[0].hp() < 100 { break; }
            }
            assert!(attacker.position.z < 2.);
            assert!(m.objects[0].hp() < 100);
        }
    }

    #[test]
    fn axeman_breaks_adjacent_palisade_in_three_swings() {
        let (mut m, mut r) = raid_line(&[3]);
        m.objects.push(Object::at("Palisade", 0, 2, 0));
        r.rebuild(&m, 2);
        let mut p = m.objects[1].person.take().unwrap();
        equip(&mut p, 2, Some(Axeman));
        let target = m.objects[0].person.as_ref().unwrap().position;
        for i in 0..62 {
            hunt(&mut m, &mut p, &r, &[(0, target)], &Edit::default(), 0.1, i == 0);
            if i == 25 { assert_eq!(m.objects[2].breach_hits, 1); }
        }
        assert_eq!(m.objects[2].breach_hits, 3);
        assert_eq!(m.objects[0].hp(), 100);
    }

    #[test]
    fn exposed_foot_interrupts_zombie_and_crawl_survives_reload() {
        for ankle in [4, 5] {
            let (mut m, routes) = raid_line(&[3]);
            let o = &mut m.objects[1];
            loadout(o.person.as_mut().unwrap(), 6);
            let bone = town_health::Bone { key: town_health::key(o), part: town_health::HINGE + ankle };
            let shoot = |o: &mut Object| town_health::strike(o, bone, Vec3::ZERO, Vec3::Z, 0.5, 0.1);
            for remaining in [11, 10, 9] {
                assert!(!shoot(o));
                let p = o.person.as_ref().unwrap();
                assert_eq!(p.armor_capacity(), 12);
                assert_eq!(p.equipment.armor_points(), remaining);
                assert_eq!(p.crawl, 0.);
            }
            o.person.as_mut().unwrap().progress = 0.6;
            assert!(shoot(o));
            let mut saved: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
            let to = saved.objects[0].person.as_ref().unwrap().position;
            let mut p = saved.objects[1].person.take().unwrap();
            assert!(p.crawl > 0. && p.progress == 0.);
            let start = p.position;
            hunt(&mut saved, &mut p, &routes, &[(0, to)], &Edit::default(), 0.2, true);
            assert_eq!(p.position, start);
            for _ in 0..10 {
                hunt(&mut saved, &mut p, &routes, &[(0, to)], &Edit::default(), 0.1, false);
            }
            assert_eq!(p.crawl_blend(), 1.);
            assert!((0.01..0.19).contains(&p.position.distance(start)));
        }
    }

    #[test]
    fn draft_holds_station_and_only_damages_after_contact() {
        let (mut map, routes) = raid_line(&[3]);
        assert_eq!(toggle_draft(&mut map, 0), Some(true));
        let mut pawn = map.objects[0].person.take().unwrap();
        let origin = pawn.position;
        let edit = Edit::default();
        for _ in 0..20 {
            assert!(defend(&mut map, &mut pawn, &routes, &edit, 0.1));
        }
        assert_eq!(pawn.position, origin);
        assert_eq!(pawn.combat_swing(), 0.);
        assert_eq!(map.objects[1].hp(), 100);
        map.objects[1].person.as_mut().unwrap().position = origin + Vec3::Z;
        // Sample the current weapon period just before and after contact.
        let dt = crate::pose::melee_period(pawn.equipment.weapon) / 10.;
        for _ in 0..4 {
            assert!(defend(&mut map, &mut pawn, &routes, &edit, dt));
        }
        assert_eq!(map.objects[1].hp(), 100);
        assert!(pawn.combat_swing() > 0.45);
        for _ in 0..2 {
            defend(&mut map, &mut pawn, &routes, &edit, dt);
        }
        assert!(map.objects[1].hp() < 100);
        let hp = map.objects[1].hp();
        defend(&mut map, &mut pawn, &routes, &edit, 0.1);
        assert_eq!(map.objects[1].hp(), hp);
        assert_eq!(pawn.position, origin);
    }

    #[test]
    fn draft_preserves_owned_gear_pauses_work_and_allows_movement() {
        let mut town = Town { map: Map::blank(32), ..default() };
        let mut object = Object::at("Villager", 0, 0, 0);
        let mut pawn = Person::new(&town.map, &object, 0);
        let mut fighter = town_health::fighter(&object);
        pawn.equipment.apply(&mut fighter);
        let count_gear = |f: &crate::Fighter, item| {
            f.bag.iter().filter(|slot| **slot == Some(item)).count() + f.packed_count(item) as usize
        };
        let before: Vec<_> = (0..=SWORD).map(|item| count_gear(&fighter, item)).collect();
        let mut fighter = fighter;
        fighter.bag[2] = Some(SWORD);
        fighter.set_wear(2, 2);
        // Keep one piece worn before drafting and let drafting equip the rest.
        fighter.wear(1);
        let original_armor = fighter.gear;
        assert_eq!(original_armor, 1);
        pawn.equipment.sync_readied_gear(&fighter);
        object.person = Some(Box::new(pawn));
        town.map.objects.push(object);
        town.map.objects.push(Object::at("Tree", 4, 0, 0));
        assert!(direct(&mut town.map, 0, [4, 0], Some(crate::settlement::Kind::Chop)).contains("Chopping"));
        assert_eq!(toggle_draft(&mut town.map, 0), Some(true));
        assert!(town.map.objects[0].person.as_ref().unwrap().job().is_none());
        let after = town_health::fighter(&town.map.objects[0]);
        assert_eq!(after.weapon, SWORD);
        assert_eq!(after.wear_at(crate::inventory::HAND), 2);
        assert_ne!(after.gear, original_armor);
        assert_eq!((0..=SWORD).map(|item| count_gear(&after, item)).collect::<Vec<_>>(), before);

        let packed = serde_json::to_string(&town.map).unwrap();
        let mut loaded: Map = serde_json::from_str(&packed).unwrap();
        assert!(loaded.objects[0].person.as_ref().unwrap().drafted);
        assert_eq!(toggle_draft(&mut loaded, 0), Some(false));
        let stowed = town_health::fighter(&loaded.objects[0]);
        assert_eq!(stowed.bag[crate::inventory::HAND], None);
        assert_eq!(stowed.weapon, 3);
        assert_eq!(stowed.bag[2], Some(SWORD));
        assert_eq!(stowed.wear_at(2), 2);
        assert_eq!(stowed.gear, original_armor);
        assert_eq!((0..=SWORD).map(|item| count_gear(&stowed, item)).collect::<Vec<_>>(), before);
        assert_eq!(toggle_draft(&mut loaded, 0), Some(true));
        let redrafted = town_health::fighter(&loaded.objects[0]);
        assert_eq!(redrafted.gear, after.gear);
        assert_eq!(redrafted.weapon, SWORD);

        let mut legacy = serde_json::to_value(town.map.objects[0].person.as_ref().unwrap()).unwrap();
        legacy.as_object_mut().unwrap().remove("draft_gear");
        loaded.objects[0].person = Some(serde_json::from_value(legacy.clone()).unwrap());
        assert_eq!(toggle_draft(&mut loaded, 0), Some(false));
        let stowed = town_health::fighter(&loaded.objects[0]);
        assert_eq!(stowed.gear, 0);
        assert_eq!(stowed.weapon, 3);
        assert_eq!((0..=SWORD).map(|item| count_gear(&stowed, item)).collect::<Vec<_>>(), before);
        legacy.as_object_mut().unwrap().remove("drafted");
        assert!(!serde_json::from_value::<Person>(legacy).unwrap().drafted);

        let mut edit = Edit::default();
        test_advance(&mut town, &mut edit, 10);
        assert!(town.map.objects[0].person.as_ref().unwrap().job().is_none());
        let response = direct(&mut town.map, 0, [3, 0], None);
        assert!(response.contains("Walking"), "{response}");
        test_advance(&mut town, &mut edit, 100);
        let pawn = town.map.objects[0].person.as_ref().unwrap();
        assert_eq!(tile(pawn.position), ivec2(3, 0));
        assert!(pawn.job().is_none());
        assert_eq!(toggle_draft(&mut town.map, 0), Some(false));
        assert!(direct(&mut town.map, 0, [4, 0], Some(crate::settlement::Kind::Chop)).contains("Chopping"));
    }

    #[test]
    fn undraft_stows_gear_left_equipped_by_an_older_build() {
        let (mut map, _) = raid_line(&[]);
        assert_eq!(toggle_draft(&mut map, 0), Some(true));
        let armed = town_health::fighter(&map.objects[0]);
        assert_eq!(armed.gear, 31);
        assert_eq!(armed.weapon, SWORD);
        let equipped = serde_json::to_value(&map).unwrap();

        for drafted in [false, true] {
            let mut save = equipped.clone();
            let pawn = save["objects"][0]["person"].as_object_mut().unwrap();
            if drafted {
                // Redrafting with everything already equipped recorded no changes.
                pawn.insert("draft_gear".into(), serde_json::json!({"armor": 0, "weapon": null}));
            } else {
                pawn.remove("drafted");
                pawn.remove("draft_gear");
            }
            let mut loaded: Map = serde_json::from_value(save).unwrap();
            if !drafted {
                assert_eq!(toggle_draft(&mut loaded, 0), Some(true));
            }
            assert_eq!(toggle_draft(&mut loaded, 0), Some(false));
            let civilian = town_health::fighter(&loaded.objects[0]);
            assert_eq!(civilian.gear, 0);
            assert_eq!(civilian.weapon, 3);
            assert_eq!(toggle_draft(&mut loaded, 0), Some(true));
            let redrafted = town_health::fighter(&loaded.objects[0]);
            assert_eq!(redrafted.gear, armed.gear);
            assert_eq!(redrafted.weapon, armed.weapon);
            assert_eq!(toggle_draft(&mut loaded, 0), Some(false));
            assert_eq!(town_health::fighter(&loaded.objects[0]).gear, 0);
        }
    }

    #[test]
    fn draft_draws_a_packed_weapon_without_losing_the_held_tool() {
        let (mut map, _) = raid_line(&[]);
        let pawn = map.objects[0].person.as_mut().unwrap();
        let mut fighter = crate::Fighter::new(-1.);
        pawn.equipment.apply(&mut fighter);
        fighter.set_wear(2, 2);
        assert!(fighter.stow_slot(0, 2, false).is_some());
        fighter.bag[crate::inventory::HAND] = Some(crate::inventory::ROD);
        fighter.set_wear(crate::inventory::HAND, 1);
        fighter.weapon = crate::inventory::ROD;
        pawn.equipment.sync_readied_gear(&fighter);
        assert_eq!(toggle_draft(&mut map, 0), Some(true));
        let armed = town_health::fighter(&map.objects[0]);
        assert_eq!(armed.weapon, SWORD);
        assert_eq!(armed.wear_at(crate::inventory::HAND), 2);
        assert_eq!(armed.packed_count(SWORD), 0);
        let tool_slot = armed.bag.iter().position(|slot| *slot == Some(crate::inventory::ROD)).unwrap();
        assert_eq!(armed.wear_at(tool_slot), 1);
        assert_eq!(toggle_draft(&mut map, 0), Some(false));
        let stowed = town_health::fighter(&map.objects[0]);
        assert_eq!(stowed.bag[crate::inventory::HAND], None);
        let tool_slot = stowed.bag.iter().position(|slot| *slot == Some(crate::inventory::ROD)).unwrap();
        assert_eq!(stowed.wear_at(tool_slot), 1);
    }

    #[test]
    fn raid_crosses_dead_body_and_flanks_live_blocker() {
        for dead in [true, false] {
            let (mut m, r) = raid_line(&[2, 4]);
            if dead {
                town_health::hurt(&mut m.objects[1], 1000.);
                assert!(m.objects[1].dead());
            }
            let to = m.objects[0].person.as_ref().unwrap().position;
            let body = m.objects[1].person.as_ref().unwrap().position;
            let mut z = m.objects[2].person.take().unwrap();
            let mut closest = f32::MAX;
            for _ in 0..160 {
                hunt(&mut m, &mut z, &r, &[(0, to)], &Edit::default(), 0.05, false);
                closest = closest.min(z.position.distance(body));
            }
            assert!(m.objects[0].hp() < 100, "dead={dead}, {:?}", z.position);
            if dead {
                assert!(closest < 0.1);
            } else {
                assert!(closest >= 0.73);
            }
        }
    }

    #[test]
    fn raid_column_spreads_to_separate_attack_positions() {
        let (mut m, r) = raid_line(&[2, 3, 4, 5]);
        let to = m.objects[0].person.as_ref().unwrap().position;
        let mut attackers = [false; 4];
        for _ in 0..180 {
            for i in 1..=4 {
                let mut z = m.objects[i].person.take().unwrap();
                hunt(&mut m, &mut z, &r, &[(0, to)], &Edit::default(), 0.05, false);
                attackers[i - 1] |= z.progress > 0.;
                for other in m.objects.iter().filter_map(|o| o.person.as_ref()) {
                    assert!(other.position.distance(z.position) >= 0.73);
                }
                m.objects[i].person = Some(z);
            }
            if m.objects[0].dead() {
                break;
            }
        }
        assert!(attackers.iter().filter(|&&v| v).count() >= 3, "{attackers:?}");
    }

    #[test]
    fn zombies_chase_and_hit() {
        let mut t = Town {
            map: Map::blank(32),
            ..default()
        };
        // Only the wave should damage this lone defender.
        t.map.colony.fauna = crate::town_fauna::wilderness();
        let mut e = Edit::default();
        t.map.place(Object::at("Villager", 0, 0, 0)).unwrap();
        test_advance(&mut t, &mut e, 1);
        t.map.objects[0].person.as_mut().unwrap().stay = true;
        t.map.colony.minutes = 1320.;
        t.map.colony.waves.enabled = true;
        test_advance(&mut t, &mut e, 220);
        assert!(t.map.objects[0].person.as_ref().unwrap().equipment.gear != 0);
        assert!(t.map.objects.iter().any(|o| o.undead() && o.dead()));
        assert!(t.map.objects[0].hp() > 0);
    }
}
