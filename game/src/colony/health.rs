use super::*;
use serde::{Deserialize, Serialize};
use town::{Object, Town};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vitals {
    pub hp: i32,
    pub blood: f32,
    pub parts: [i32; 14],
    #[serde(default)]
    mending: f32,
    wounds: Vec<Wound>,
    #[serde(default)]
    pub(crate) clinical: clinical::Clinical,
}
#[path = "health/clinical.rs"]
pub(crate) mod clinical;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Injury {
    Bruise,
    Fracture,
    Cut,
    Laceration,
    Bite,
    #[default]
    Puncture,
    Deep,
}
// One roll per cut, never a per-frame probability. The saved outcome survives reloads.
pub(crate) fn cut_clots() -> bool {
    use std::hash::BuildHasher;
    std::collections::hash_map::RandomState::new().hash_one(0u8) % 100 < 70
}
impl Injury {
    pub fn fractures(joint: usize, damage: f32) -> bool {
        (2..14).contains(&joint) && damage >= 19.
    }
    pub fn blade(damage: f32) -> Self {
        if damage >= 22. {
            Self::Deep
        } else if damage >= 13. {
            Self::Laceration
        } else {
            Self::Cut
        }
    }
    pub fn weapon(id: usize, damage: f32) -> Self {
        match id {
            0 | inventory::SWORD | inventory::KNIFE => Self::blade(damage),
            1 | inventory::SPEAR => Self::Puncture,
            _ => Self::Bruise,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Bruise => "Bruise",
            Self::Fracture => "Fracture",
            Self::Cut => "Cut",
            Self::Laceration => "Laceration",
            Self::Bite => "Bite",
            Self::Puncture => "Puncture",
            Self::Deep => "Deep wound",
        }
    }
    pub fn natural(self) -> bool {
        matches!(self, Self::Bruise | Self::Cut)
    }
    pub fn needs_stitch(self) -> bool {
        self == Self::Deep
    }
    pub fn rate(self, power: f32) -> f32 {
        health::bleed_rate(power.clamp(0., 1.))
            * match self {
                Self::Bruise | Self::Fracture => 0.,
                Self::Cut => 0.25,
                Self::Bite => 0.8,
                Self::Laceration => 0.9,
                _ => 1.,
            }
    }
}
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Trauma {
    wounds: Vec<Wound>,
    lost: f32,
}
pub fn splint(f: &mut Fighter) -> bool {
    let mut next = f.clone();
    if next.carried(&[inventory::STICK]).is_none()
        || next.carried(&[crate::care::BANDAGE]).is_none()
    {
        return false;
    }
    *f = next;
    true
}
fn mobility(list: &[Wound]) -> f32 {
    list.iter()
        .filter(|w| w.kind == Injury::Fracture)
        .map(|w| if w.treated { 0.75 } else { 0.38 })
        .fold(1., f32::min)
}
pub fn animal_speed(o: &Object) -> f32 {
    o.injuries.as_ref().map_or(1., |v| mobility(&v.wounds))
}
impl Trauma {
    pub fn needs_rest(&self) -> bool {
        serious(&self.wounds, 100. - self.lost)
    }
    pub fn mobility(&self) -> f32 {
        mobility(&self.wounds)
    }
    pub fn break_leg(&mut self) {
        if self.mobility() == 1. {
            self.wounds.push(Wound::new(Injury::Fracture, 0.));
        }
    }
    pub fn hit(&mut self, kind: Injury, damage: f32) {
        self.wounds.push(Wound::new(kind, damage));
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Wound {
    #[serde(default)]
    kind: Injury,
    #[serde(default)]
    stitched: bool,
    #[serde(default)]
    elapsed: f32,
    #[serde(default)]
    damage: f32,
    #[serde(default)]
    persistent_cut: bool,
    #[serde(default)]
    tending: f32,
    #[serde(default)]
    resting: f32,
    #[serde(default = "infection_delay")]
    infection_check: f32,
    #[serde(default)]
    infection_checked: bool,
    #[serde(default)]
    local_infection: f32,
    bone: usize,
    joint: usize,
    at: [f32; 3],
    dir: [f32; 3],
    depth: f32,
    power: f32,
    arrow: bool,
    treated: bool,
}

impl Wound {
    fn new(kind: Injury, damage: f32) -> Self {
        Self {
            kind,
            stitched: false,
            elapsed: 0.,
            damage,
            persistent_cut: kind == Injury::Cut && !cut_clots(),
            tending: 0.,
            resting: 0.,
            infection_check: infection_delay() + (damage * 0.07).min(8.),
            infection_checked: false,
            local_infection: 0.,
            bone: 0,
            joint: 0,
            at: [0.; 3],
            dir: [0.; 3],
            depth: 0.,
            power: (damage / 32.).clamp(0., 1.),
            arrow: false,
            treated: false,
        }
    }
    fn rate(&self) -> f32 {
        if self.treated {
            0.
        } else if self.stitched {
            0.3 * self.kind.rate(self.power)
        } else {
            self.kind.rate(self.power) * if self.resting >= 3. { 0.55 } else { 1. }
        }
    }
    fn duration(&self) -> f32 {
        if self.arrow {
            0.65
        } else if self.kind == Injury::Fracture {
            2.
        } else if self.kind.needs_stitch() && !self.stitched {
            3.
        } else {
            1.2
        }
    }
    fn needs_care(&self) -> bool {
        !self.treated && self.kind != Injury::Bruise
    }
    fn step(&self) -> &'static str {
        if self.kind == Injury::Fracture {
            if self.treated { "Splinted" } else { "Splint" }
        } else if self.treated || self.kind == Injury::Bruise {
            "Healing"
        } else if self.arrow {
            "Pull arrow"
        } else if self.kind.needs_stitch() && !self.stitched {
            "Stitch"
        } else if self.kind == Injury::Cut && self.elapsed < 10. {
            "May clot"
        } else {
            "Bandage"
        }
    }
    fn heal(&mut self, dt: f32) -> bool {
        if !self.treated && !self.kind.natural() {
            return false;
        }
        if !self.treated && self.kind == Injury::Cut && self.persistent_cut {
            self.elapsed = (self.elapsed + dt).min(10.);
            return false;
        }
        self.elapsed += dt;
        self.elapsed
            >= if self.kind == Injury::Fracture {
                30.
            } else if self.treated {
                14.
            } else if self.kind == Injury::Cut {
                10.
            } else {
                20.
            }
    }
}
fn infection_delay() -> f32 { 36. }
fn urgent(list: &[Wound], joint: Option<usize>) -> Option<usize> {
    list.iter()
        .enumerate()
        .filter(|(_, w)| joint.is_none_or(|j| w.joint == j))
        .max_by(|(_, a), (_, b)| {
            a.needs_care()
                .cmp(&b.needs_care())
                .then(a.rate().total_cmp(&b.rate()))
        })
        .map(|(i, _)| i)
}
#[derive(Clone, Copy, Default)]
pub(crate) struct LimbState {
    pub bleeding: bool,
    pub hurt: bool,
    pub dressed: bool,
    pub splinted: bool,
}

pub(crate) fn limb_states(
    town: Option<&Town>,
    session: &town_pack::Session,
    wounds: &Query<&health::Bleed>,
) -> [LimbState; 14] {
    let mut states = [LimbState::default(); 14];
    let mut record = |joint: usize, treated: bool, kind: Injury, rate: f32| {
        let state = &mut states[joint];
        state.bleeding |= rate > 0.;
        state.hurt |= !treated && rate == 0.;
        state.dressed |= treated;
        state.splinted |= treated && kind == Injury::Fracture;
    };
    if session.active {
        if let Some(v) = session.owner.and_then(|i| town?.map.objects.get(i)?.injuries.as_ref()) {
            for w in &v.wounds {
                record(w.joint, w.treated, w.kind, w.rate());
            }
        }
    } else {
        for w in wounds.iter().filter(|w| w.owner == 0) {
            record(w.joint, w.treated, w.kind, w.rate());
        }
    }
    states
}

pub fn inspect(o: &Object, joint: Option<usize>) -> Option<String> {
    let list = &o.injuries.as_ref()?.wounds;
    let w = &list[urgent(list, joint)?];
    Some(format!(
        "{}  {}  /  {}",
        health::LABEL[w.joint],
        w.kind.name(),
        w.step()
    ))
}
pub type Key = (i32, i32, i32, bool);
pub fn key(o: &Object) -> Key {
    if let Some(flight) = &o.flight {
        return (flight.id as i32, 0, i32::MIN, true);
    }
    (o.x, o.z, o.level, o.kind == "Hare")
}
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Bone {
    pub key: Key,
    pub part: usize,
}
#[derive(Component)]
pub struct Lodged {
    pub bone: Bone,
    pub index: usize,
    pub joint: usize,
}

pub fn load(o: &Object, f: &mut Fighter) {
    f.hp = o.hp();
    f.parts = health::MAX;
    f.fractures = [0.; 14];
    f.blood = 100.;
    f.loss = 0.;
    if let Some(v) = &o.injuries {
        f.parts = v.parts;
        for j in 2..14 {
            if v.clinical.missing[j] { f.parts[j] = 0; }
            else if v.clinical.implants[j] > 0 {
                let capacity=clinical::implant_capacity(v.clinical.implants[j]);
                f.parts[j]=(health::MAX[j] as f32*capacity).round() as i32;
            } else if v.clinical.scars[j] > 0. {
                f.parts[j]=(f.parts[j] as f32*(1.-v.clinical.scars[j].clamp(0.,0.8))).round() as i32;
            }
        }
        for w in &v.wounds {
            if w.kind == Injury::Fracture {
                f.fractures[w.joint] = if w.treated { 0.15 } else { 0.55 };
            }
        }
        f.blood = v.blood;
        f.loss = v
            .wounds
            .iter()
            .filter(|w| !w.treated)
            .map(Wound::rate)
            .sum();
    }
}
pub fn fighter(o: &Object) -> Fighter {
    let mut f = Fighter::new(0.);
    f.wear(0);
    if let Some(p) = &o.person {
        p.equipment.apply(&mut f);
    }
    load(o, &mut f);
    if let Some(v)=o.injuries.as_ref() {
        if !clinical::can_grip(v,true) || matches!(f.weapon,1|4) && !clinical::can_grip(v,false) {
            f.weapon=0;
        }
    }
    f
}
// Reserve a separate range from wildlife piece indices and legacy six-pivot saves.
// Hinges retain the original limb coordinate frame for inventory previews.
pub(crate) const HINGE: usize = 1 << 16;
pub fn base_joint(part: usize) -> usize {
    if (HINGE..HINGE + 6).contains(&part) {
        return [2, 5, 8, 11, 8, 11][part - HINGE];
    }
    [0, 1, 2, 5, 8, 11].get(part).copied().unwrap_or(1)
}
pub fn joint(b: Bone, local: Vec3) -> usize {
    if b.key.3 {
        return if (1..=4).contains(&b.part) { 1 } else { 0 };
    }
    if (HINGE..HINGE + 6).contains(&b.part) {
        let i = b.part - HINGE;
        return [
            3 + usize::from(local.y < -0.39),
            6 + usize::from(local.y < -0.39),
            9,
            12,
            10,
            13,
        ][i];
    }
    if b.part >= 6 {
        return 1;
    }
    let j = base_joint(b.part);
    if j < 2 {
        return j;
    }
    let y = art::BONES[j].2[1] + local.y;
    j + usize::from(y < art::BONES[j + 1].2[1]) + usize::from(y < art::BONES[j + 2].2[1])
}

impl Vitals {
    pub(crate) fn animal_death(&self) -> crate::town_fauna::death::Cause {
        use crate::town_fauna::death::Cause;
        if self.blood <= 0. {
            Cause::BloodLoss
        } else {
            self.wounds.last().map_or(Cause::Unknown, |w| Cause::Injury(w.kind))
        }
    }
}

pub fn hurt(o: &mut Object, damage: f32) -> bool {
    hit(
        o,
        Bone {
            key: key(o),
            part: 1,
        },
        Vec3::ZERO,
        damage,
        Injury::Bite,
    )
}
pub(crate) fn expose(o: &mut Object, amount: f32) {
    if amount <= 0. { return; }
    let hp=o.hp();
    let v=o.injuries.get_or_insert_with(||Box::new(Vitals {
        hp, blood:100., parts:health::MAX, mending:0., wounds:Vec::new(), clinical:Default::default(),
    }));
    clinical::expose(v,amount);
}
pub fn melee_hit(o: &mut Object, b: Bone, at: Vec3, damage: f32) -> bool {
    hit(o, b, at, damage, Injury::Bruise)
}
fn record(v: &mut Vitals, mut w: Wound, animal_limb: bool) {
    for old in &mut v.wounds {
        old.tending = 0.;
    }
    // One impact deals damage once. Reserve half of a compound injury for bone healing.
    if (Injury::fractures(w.joint, w.damage) || animal_limb && w.damage >= 19.)
        && !v
            .wounds
            .iter()
            .any(|other| other.joint == w.joint && other.kind == Injury::Fracture)
    {
        let bone_damage = if w.kind == Injury::Bruise {
            w.damage
        } else {
            (w.damage * 0.5).floor()
        };
        v.wounds.push(Wound {
            bone: w.bone,
            joint: w.joint,
            at: w.at,
            dir: w.dir,
            ..Wound::new(Injury::Fracture, bone_damage)
        });
        if w.kind == Injury::Bruise {
            return;
        }
        w.damage -= bone_damage;
    }
    v.wounds.push(w);
}
fn armor_stops(o: &mut Object, b: Bone, at: Vec3, joint: usize, f: &mut Fighter) -> bool {
    // A Knight's elbow and knee seams are open even with intact plate.
    // Only the temporary damage calculation bypasses armor. Equipped gear is intact.
    if o.person.as_ref().is_some_and(|p| p.exposed_joint(b.part, at)) {
        f.gear = 0;
        return false;
    }
    if b.key.3 || !f.absorb_arrow(joint) { return false; }
    if let Some(p) = &mut o.person { p.equipment.sync(f); }
    true
}

pub fn hit(o: &mut Object, b: Bone, at: Vec3, damage: f32, kind: Injury) -> bool {
    let j = joint(b, at);
    if o.injuries.as_ref().is_some_and(|v| v.clinical.missing[j]) { return false; }
    let mut f = fighter(o);
    if f.hp == 0 {
        return false;
    }
    if !b.key.3 {
        o.harvest.get_or_insert_with(Default::default).actor_hit();
    }
    if armor_stops(o, b, at, j, &mut f) { return false; }
    if let Some(p) = o.person.as_mut() { p.restart_chase(); }
    let condition = f.durability;
    let dealt = f.wound(j, damage);
    if condition != f.durability && let Some(p) = &mut o.person { p.equipment.sync(&f); }
    if b.key.3 {
        o.harvest.get_or_insert_with(Default::default).flash = 0.18;
    }
    let animal_limb = (b.key.3 && j == 0) || (o.hop.is_some() && b.part >= 2 && at.y <= 0.);
    let v = o.injuries.get_or_insert_with(|| {
        Box::new(Vitals {
            hp: f.hp,
            blood: f.blood,
            parts: f.parts,
            mending: 0.,
            wounds: vec![],
            clinical: Default::default(),
        })
    });
    v.hp = f.hp;
    v.parts = f.parts;
    record(
        v,
        Wound {
            bone: b.part,
            joint: j,
            at: at.to_array(),
            ..Wound::new(kind, dealt as f32)
        },
        animal_limb,
    );
    incapacitate(o);
    true
}

pub(crate) fn release_hunting_arrow(o:&mut Object,part:usize,at:Vec3)->bool {
    let Some(w)=o.injuries.as_mut().and_then(|v|v.wounds.iter_mut().rev().find(|w|w.arrow&&w.bone==part&&w.at==at.to_array())) else{return false};
    w.arrow=false;
    true
}
pub fn strike(o: &mut Object, b: Bone, at: Vec3, dir: Vec3, power: f32, thickness: f32) -> bool {
    let j = joint(b, at);
    if o.injuries.as_ref().is_some_and(|v| v.clinical.missing[j]) { return false; }
    let mut f = fighter(o);
    if f.hp == 0 {
        return false;
    }
    if !b.key.3 {
        o.harvest.get_or_insert_with(Default::default).actor_hit();
    }
    if armor_stops(o, b, at, j, &mut f) { return false; }
    if let Some(p) = o.person.as_mut() { p.restart_chase(); }
    // Only a penetrating shot can drop a zombie. Boots and leg armor absorb first.
    if (8..=13).contains(&j) && let Some(p) = o.person.as_mut() {
        p.cripple_leg();
    }
    let headshot = j == 1 && o.person.as_ref().is_some_and(|p| p.vulnerable_head());
    let condition = f.durability;
    let damage = f.wound(j, if headshot { 100. } else { 7. + 26. * power });
    if condition != f.durability && let Some(p) = &mut o.person { p.equipment.sync(&f); }
    if b.key.3 {
        o.harvest.get_or_insert_with(Default::default).flash = 0.18;
    }
    let animal_limb = (b.key.3 && j == 0) || (o.hop.is_some() && b.part >= 2 && at.y <= 0.);
    let v = o.injuries.get_or_insert_with(|| {
        Box::new(Vitals {
            hp: f.hp,
            blood: f.blood,
            parts: f.parts,
            mending: 0.,
            wounds: vec![],
            clinical: Default::default(),
        })
    });
    v.hp = f.hp;
    v.parts = f.parts;
    record(
        v,
        Wound {
            bone: b.part,
            joint: j,
            at: at.to_array(),
            dir: dir.to_array(),
            depth: archery::lodged_depth(power, false, thickness),
            power,
            arrow: true,
            treated: false,
            kind: if power >= 0.75 {
                Injury::Deep
            } else {
                Injury::Puncture
            },
            damage: damage as f32,
            persistent_cut: false,
            tending: 0.,
            resting: 0.,
            infection_check: infection_delay(),
            infection_checked: false,
            local_infection: 0.,
            stitched: false,
            elapsed: 0.,
        },
        animal_limb,
    );
    incapacitate(o);
    true
}

// Resolve the actual impact before taking a wounded human out of combat.
// A fatal strike or continued bleeding can still kill the casualty.
fn incapacitate(o: &mut Object) {
    if (1..=25).contains(&o.hp()) && let Some(p) = o.person.as_mut()
        && p.bandit.is_some() && !p.custody.detained()
    {
        p.cancel();
        p.pace = 0.;
        p.custody.knock_out();
    }
}

fn serious(list: &[Wound], blood: f32) -> bool {
    let mut loss = 0.;
    for w in list.iter().filter(|w| w.needs_care()) {
        if w.kind != Injury::Cut || w.elapsed >= 10. {
            return true;
        }
        loss += w.rate();
    }
    loss > 0. && (blood < 65. || loss >= 0.5)
}
pub fn urgency(o: &Object) -> bool {
    o.injuries
        .as_ref()
        .is_some_and(|v| v.hp > 0 && serious(&v.wounds, v.blood))
}
pub fn reset_auto_care(o: &mut Object) {
    if let Some(v) = &mut o.injuries {
        for w in &mut v.wounds {
            w.tending = 0.;
        }
    }
}
pub fn auto_care(o: &mut Object, dt: f32) -> bool {
    if !urgency(o) || o.undead() {
        return false;
    }
    let Some(p) = o.person.as_mut() else {
        return false;
    };
    let v = o.injuries.as_mut().unwrap();
    let mut f = Fighter::new(0.);
    p.equipment.apply(&mut f);
    let can_dress = f.bandages > 0 || f.packed_count(crate::care::BANDAGE) > 0;
    let can_splint = can_dress && (f.wood[2] > 0 || f.packed_count(inventory::STICK) > 0);
    let choice = v
        .wounds
        .iter()
        .enumerate()
        .filter(|(_, w)| {
            w.needs_care()
                && if w.kind == Injury::Fracture {
                    can_splint
                } else if w.arrow {
                    let mut check = f.clone();
                    check.receive(inventory::ARROWS, 1, None)
                } else {
                    can_dress || w.kind.needs_stitch() && !w.stitched
                }
        })
        .max_by(|(_, a), (_, b)| a.rate().total_cmp(&b.rate()))
        .map(|(i, _)| i);
    for (i, w) in v.wounds.iter_mut().enumerate() {
        if Some(i) != choice {
            w.tending = 0.;
        }
    }
    let Some(i) = choice else { return false };
    let w = &mut v.wounds[i];
    w.tending += dt;
    if w.tending >= w.duration() {
        w.tending = 0.;
        if apply_step(w, &mut f).is_err() {
            return false;
        }
        p.equipment.sync(&f);
    }
    true
}
fn rest_wounds(list: &mut [Wound], resting: bool, dt: f32) {
    for w in list {
        w.resting = if resting && w.needs_care() {
            (w.resting + dt).min(3.)
        } else {
            0.
        };
    }
}

pub fn advance(m:&mut town::Map,dt:f32) {
    if dt<=0.{return;}
    for i in 0..m.objects.len() {
        if m.objects[i].injuries.is_none() { continue; }
        let healing_dt = m.objects[i].person.as_ref().map_or(dt, |p|
            dt * crate::town_rooms::at_position(m, p.position, "healing"));
        let o = &mut m.objects[i];
        let resting = o.person.as_ref().is_some_and(|p|p.sleeping_bed().is_some() || p.custody.detained()) || o.person.is_none()
            && o.hop
                .as_ref()
                .is_some_and(|h| !h.swimming && !h.air && h.phase == 0.)
            && urgency(o);
        let max_hp = o.max_hp();
        let Some(v) = o.injuries.as_mut() else {
            continue;
        };
        if v.hp == 0 {
            continue;
        }
        if o.person.is_some() {
            clinical::advance(v, dt, resting);
            // A wound finishing on the same tick cannot revive a fatal infection.
            if v.hp == 0 { continue; }
        }
        rest_wounds(&mut v.wounds, resting, healing_dt);
        let loss: f32 = v
            .wounds
            .iter()
            .filter(|w| !w.treated)
            .map(Wound::rate)
            .sum();
        let mut scars = Vec::new();
        v.wounds.retain_mut(|w| {
            if !w.treated && !w.kind.natural() {
                return true;
            }
            if !w.heal(healing_dt) {
                return true;
            }
            v.hp = (v.hp + w.damage.round() as i32).min(max_hp);
            v.parts[w.joint] =
                (v.parts[w.joint] + w.damage.round() as i32).min(health::MAX[w.joint]);
            if !w.kind.natural() {
                scars.push((w.joint, w.damage));
            }
            false
        });
        for (joint, damage) in scars {
            let amount = (damage / health::MAX[joint] as f32 * 0.06).clamp(0.005, 0.12);
            v.clinical.scars[joint] = v.clinical.scars[joint].max(amount);
        }
        if loss == 0. && v.blood < 100. {
            v.blood = (v.blood + healing_dt * 0.5).min(100.);
        }
        if loss == 0. && v.mending > 0. {
            let before = v.mending.ceil();
            v.mending = (v.mending - healing_dt).max(0.);
            if before > v.mending.ceil() {
                v.hp = (v.hp + 1).min(max_hp);
            }
        }
        if loss > 0. {
            v.blood = (v.blood - loss * dt).max(0.);
            if v.blood == 0. {
                v.hp = 0;
            }
        }
    }
    for i in (0..m.colony.fauna.animals.len()).rev() {
        let a = &mut m.colony.fauna.animals[i];
        let tr = &mut a.trauma;
        if tr.wounds.is_empty() && tr.lost == 0. {
            continue;
        }
        let resting = a.resting && a.pace<0.01 && !a.swimming && tr.needs_rest();
        rest_wounds(&mut tr.wounds, resting, dt);
        let loss: f32 = tr.wounds.iter().map(Wound::rate).sum();
        tr.lost = (tr.lost + dt * if loss > 0. { loss } else { -0.5 }).max(0.);
        tr.wounds.retain_mut(|w| {
            if !w.heal(dt) {
                return true;
            }
            a.wounds = (a.wounds - w.damage).max(0.);
            false
        });
        if tr.lost >= 100. {
            town_harvest::fallen_from(m, i, crate::town_fauna::death::Cause::BloodLoss);
        }
    }
}

#[derive(Component)]
pub struct Wrap(Entity, usize, Injury, [f32; 3]);

fn due(w: &Wound, index: usize, time: &Time) -> bool {
    let loss = w.rate();
    if loss <= 0. {
        return false;
    }
    let interval = health::interval(loss, w.power);
    let phase = (time.elapsed_secs() / interval + index as f32 * 0.31).fract();
    phase * interval < time.delta_secs()
}
pub fn shafts(
    wraps: Query<(Entity, &Wrap)>,
    patch: Res<art::BandageKit>,
    time: Res<Time>,
    globals: Query<&GlobalTransform>,
    blood: Res<art::BloodKit>,
    mut c: Commands,
    t: Res<Town>,
    bones: Query<(Entity, &Bone)>,
    old: Query<(Entity, &Lodged, &ChildOf)>,
    kit: Res<art::ArrowKit>,
) {
    let mut keep = std::collections::HashSet::new();
    for o in &t.map.objects {
        let Some(v) = &o.injuries else { continue };
        for (index, w) in v.wounds.iter().enumerate() {
            let bone = Bone {
                key: key(o),
                part: w.bone,
            };
            let Some((parent, _)) = bones.iter().find(|(_, b)| **b == bone) else {
                continue;
            };
            if w.treated {
                if let Some((id, _)) = wraps
                    .iter()
                    .find(|(_, a)| a.0 == parent && a.1 == index && a.2 == w.kind && a.3 == w.at)
                {
                    keep.insert(id);
                    continue;
                }
                let id = c.spawn(Wrap(parent, index, w.kind, w.at)).id();
                patch.place(
                    &mut c,
                    id,
                    &health::Bleed {
                        bone: parent,
                        at: w.at.into(),
                        normal: -Vec3::from_array(w.dir).normalize_or(Vec3::Z),
                        owner: 0,
                        joint: w.joint,
                        treated: true,
                        kind: w.kind,
                        stitched: w.stitched,
                        recovery: 0.,
                        timer: 0.,
                        intensity: w.power,
                        arrow: None,
                    },
                );
                continue;
            }
            if v.hp > 0
                && due(w, index, &time)
                && let Ok(tr) = globals.get(parent)
            {
                let floor = o
                    .person
                    .as_ref()
                    .map(|p| p.position.y)
                    .or_else(|| o.hop.as_ref().map(|h| h.position.y))
                    .unwrap_or_else(|| t.map.base(o));
                health::drip(
                    &mut c,
                    &blood,
                    tr.transform_point(w.at.into()),
                    Some(floor),
                    w.power,
                );
            }
            if !w.arrow {
                continue;
            }
            let tr = archery::embedded_pose(
                Vec3::from_array(w.at),
                Vec3::from_array(w.dir).normalize_or(Vec3::NEG_Z),
                w.depth,
            );
            if let Some((id, _, _)) = old
                .iter()
                .find(|(_, a, p)| p.parent() == parent && a.index == index)
            {
                keep.insert(id);
                continue;
            }
            let id = c
                .spawn((
                    ChildOf(parent),
                    Lodged {
                        bone,
                        index,
                        joint: w.joint,
                    },
                    tr,
                    Visibility::Inherited,
                ))
                .id();
            kit.place(&mut c, id);
        }
    }
    for a in &t.map.colony.fauna.animals {
        for (index, w) in a.trauma.wounds.iter().enumerate() {
            if due(w, index, &time) {
                let height = match a.kind {
                    town_fauna::Kind::Horse => 1.2,
                    town_fauna::Kind::Deer => 0.85,
                    _ => 0.32,
                };
                health::drip(
                    &mut c,
                    &blood,
                    a.position + Vec3::Y * height,
                    Some(a.position.y),
                    w.power,
                );
            }
        }
    }
    for (id, _) in &wraps {
        if !keep.contains(&id) {
            c.entity(id).try_despawn();
        }
    }
    for (id, _, _) in &old {
        if !keep.contains(&id) {
            c.entity(id).try_despawn();
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Patient {
    Actor(usize, Key),
    Herd(usize, town_fauna::Kind, usize),
}
pub struct Treatment {
    patient: Patient,
    owner: usize,
    index: usize,
    step: &'static str,
    hp: i32,
    elapsed: f32,
    held: bool,
    auto: bool,
    origin: Vec3,
}
impl Treatment {
    pub(crate) fn dressing_pose(&self, map: &town::Map) -> Option<(usize, f32)> {
        let actor = map.objects.get(self.owner)?;
        if self.patient != Patient::Actor(self.owner, key(actor))
            || !matches!(self.step, "Bandage" | "May clot")
        {
            return None;
        }
        let wound = actor.injuries.as_ref()?.wounds.get(self.index)?;
        Some((wound.joint, self.elapsed / wound.duration()))
    }
}
fn dressing_target(list: &[Wound]) -> Option<usize> {
    list.iter().enumerate().filter(|(_, w)| w.rate() > 0.)
        .max_by(|(_, a), (_, b)| a.rate().total_cmp(&b.rate())).map(|(i, _)| i)
}
fn target(list: &[Wound]) -> Option<usize> {
    list.iter()
        .enumerate()
        .filter(|(_, w)| w.needs_care())
        .max_by(|(_, a), (_, b)| {
            a.needs_care()
                .cmp(&b.needs_care())
                .then(a.rate().total_cmp(&b.rate()))
        })
        .map(|(i, _)| i)
}
fn nearby(m: &town::Map, owner: usize, pos: Vec3, clear: impl Fn(Vec3) -> bool) -> Option<Patient> {
    let actors = m.objects.iter().enumerate().filter_map(|(i, o)| {
        if i == owner || o.dead() || o.undead() {
            return None;
        }
        target(&o.injuries.as_ref()?.wounds)?;
        let at = o
            .hop
            .as_ref()
            .map(|h| h.position)
            .or_else(|| o.person.as_ref().map(|p| p.position))?;
        Some((Patient::Actor(i, key(o)), at))
    });
    let animals = m
        .colony
        .fauna
        .animals
        .iter()
        .enumerate()
        .filter_map(|(i, a)| {
            target(&a.trauma.wounds)?;
            Some((Patient::Herd(i, a.kind, a.variant), a.position))
        });
    actors
        .chain(animals)
        .filter(|(_, p)| pos.distance_squared(*p) <= 4. && clear(*p))
        .min_by(|a, b| {
            a.1.distance_squared(pos)
                .total_cmp(&b.1.distance_squared(pos))
        })
        .map(|v| v.0)
}
fn apply_step(w: &mut Wound, f: &mut Fighter) -> Result<&'static str, &'static str> {
    if !w.needs_care() {
        return Err("Already healing");
    }
    w.tending = 0.;
    if w.arrow {
        if !f.receive(inventory::ARROWS, 1, None) {
            return Err("Backpack full");
        }
        w.arrow = false;
        return Ok("Arrow recovered");
    }
    if w.kind.needs_stitch() && !w.stitched {
        w.stitched = true;
        return Ok("Stitched. Bandage next");
    }
    let msg = if w.kind == Injury::Fracture {
        if !splint(f) {
            return Err("Splint needs 1 stick + 1 bandage");
        }
        "Splint fitted"
    } else {
        f.carried(&[crate::care::BANDAGE])
            .ok_or("No bandages left")?;
        "Wound dressed"
    };
    w.treated = true;
    w.elapsed = 0.;
    Ok(msg)
}
fn finish(w: &mut Wound, y: &mut Yard) -> bool {
    match apply_step(w, &mut y.f[0]) {
        Ok(msg) => {
            y.sync_hand();
            y.note(msg);
            true
        }
        Err(msg) => {
            y.note(msg);
            false
        }
    }
}
pub fn care(
    m: &mut town::Map,
    owner: usize,
    y: &mut Yard,
    arrows: &Query<&Lodged>,
    pending: &mut Option<Treatment>,
    dt: f32,
    cancel: bool,
    keys: &ButtonInput<KeyCode>,
    hint: &mut String,
    clear: impl Fn(&town::Map, Vec3) -> bool,
) -> bool {
    let medic=false;
    let auto = std::mem::take(&mut y.auto_dress);
    let pull = y.pull_request.take();
    let limb = y
        .dress_request
        .take()
        .or(if y.pending_dress { y.hover_part } else { None });
    hint.clear();
    let panel = y.inventory && y.health_tab && !y.needs_tab;
    if (!panel && !y.quick_dress) || cancel || y.f[0].hp <= 0 {
        if pending.take().is_some() {
            y.note("Interrupted")
        }
        return false;
    }
    let other = if y.quick_dress { None } else { nearby(m, owner, y.f[0].p, |p| clear(m, p)) };
    if let Some(patient) = other {
        let (name, list, blood) = match patient {
            Patient::Actor(i, _) => {
                let o = &m.objects[i];
                let v = o.injuries.as_ref().unwrap();
                (
                    o.person.as_ref().map_or_else(
                        || o.kind.rsplit('/').next().unwrap().to_string(),
                        |p| p.name.clone(),
                    ),
                    &v.wounds,
                    v.blood,
                )
            }
            Patient::Herd(i, k, _) => {
                let tr = &m.colony.fauna.animals[i].trauma;
                (format!("{k:?}"), &tr.wounds, 100. - tr.lost)
            }
        };
        let w = &list[target(list).unwrap()];
        *hint = format!(
            "V  {}  {:.0}% blood  {}  {}",
            name.chars().take(10).collect::<String>(),
            blood,
            w.kind.name(),
            w.step()
        );
    }
    let self_id = Patient::Actor(owner, key(&m.objects[owner]));
    let assist = !y.quick_dress && keys.pressed(KeyCode::KeyV);
    let held = assist || (!y.quick_dress && keys.pressed(KeyCode::KeyF));
    let patient = if assist {
        let Some(id) = other else {
            *pending = None;
            y.note("No patient in reach");
            return false;
        };
        id
    } else {
        self_id
    };
    let (list, hp) = match patient {
        Patient::Actor(i, _) => {
            let Some(v) = m.objects[i].injuries.as_mut() else {
                if auto { y.note("No bleeding wound"); }
                *pending = None;
                return false;
            };
            (&mut v.wounds, v.hp)
        }
        Patient::Herd(i, _, _) => {
            let a = &mut m.colony.fauna.animals[i];
            (&mut a.trauma.wounds, -(a.wounds.ceil() as i32))
        }
    };
    if pending.is_none() {
        let index = if auto {
            let Some(i) = dressing_target(list) else {
                y.note("No bleeding wound");
                return false;
            };
            Some(i)
        } else if held {
            target(list)
        } else if let Some(id) = pull {
            arrows
                .get(id)
                .ok()
                .filter(|a| Patient::Actor(owner, a.bone.key) == patient)
                .map(|a| a.index)
                .filter(|&i| list.get(i).is_some_and(|w| w.arrow))
        } else if let Some(j) = limb {
            let id = urgent(list, Some(j));
            if id.is_some_and(|i| list[i].arrow) {
                y.note("Pull the arrow first");
                return false;
            }
            id
        } else {
            return false;
        };
        let Some(index) = index else {
            y.note(if list.iter().any(|w| w.rate() > 0. && w.kind.natural()) {
                "Cut may clot on its own"
            } else {
                "No open wound"
            });
            return false;
        };
        let w = &list[index];
        if !w.needs_care() {
            y.note("Already healing");
            return false;
        }
        *pending = Some(Treatment {
            patient,
            owner,
            index,
            step: w.step(),
            hp,
            elapsed: 0.,
            held,
            auto,
            origin: y.f[0].p,
        });
    }
    let mut a = pending.take().unwrap();
    if a.patient != patient || owner != a.owner || hp < a.hp || (a.held && !held) {
        y.note("Interrupted");
        return false;
    }
    let Some(w) = list.get_mut(a.index) else {
        return false;
    };
    if (w.step() != a.step && !(a.step == "May clot" && w.step() == "Bandage")) || !w.needs_care() {
        return false;
    }
    let walking = keys.any_pressed([KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD])
        || a.origin.distance_squared(y.f[0].p) > 0.0001;
    if walking && (w.arrow || w.kind == Injury::Fracture || w.kind.needs_stitch() && !w.stitched) {
        y.note(if w.arrow {
            "Stand still to pull arrow"
        } else if w.kind == Injury::Fracture {
            "Stand still to fit splint"
        } else {
            "Stand still to stitch"
        });
        return false;
    }
    let msg = if w.kind == Injury::Fracture {
        let f = &y.f[0];
        if (f.wood[2] == 0 && f.packed_count(inventory::STICK) == 0)
            || (f.bandages == 0 && f.packed_count(crate::care::BANDAGE) == 0)
        {
            y.note("Splint needs 1 stick + 1 bandage");
            return false;
        }
        "Fitting splint..."
    } else if w.arrow {
        "Pulling arrow..."
    } else if w.kind.needs_stitch() && !w.stitched {
        "Stitching..."
    } else {
        if y.f[0].bandages == 0 && y.f[0].packed_count(crate::care::BANDAGE) == 0 {
            y.note("No bandages left");
            return false;
        }
        "Bandaging..."
    };
    a.elapsed += dt.min(0.05)*if medic{1.55}else{1.};
    if a.elapsed < w.duration() {
        y.note(msg);
        *pending = Some(a);
        return false;
    }
    let changed = finish(w, y);
    if medic && changed && w.treated {w.elapsed+=12.;}
    // Finish extraction or stitching before spending the dressing.
    y.auto_dress = changed && a.auto && w.needs_care();
    changed
}

#[cfg(test)]
fn tick(mut t: ResMut<Town>, time: Res<Time>) {
    advance(&mut t.map, time.delta_secs());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cuts_roll_once_and_escalate_after_ten_seconds() {
        let mut w = Wound::new(Injury::Cut, 7.);
        w.persistent_cut = false;
        assert!(!serious(std::slice::from_ref(&w), 100.));
        assert!(serious(std::slice::from_ref(&w), 50.));
        assert!(w.heal(10.));
        w.elapsed = 0.;
        w.persistent_cut = true;
        assert!(!w.heal(10.));
        let mut saved: Wound = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        assert!(!saved.heal(100.) && saved.rate() > 0.);
        assert!(serious(std::slice::from_ref(&saved), 100.));
        let loss = saved.rate();
        rest_wounds(std::slice::from_mut(&mut saved), true, 3.);
        assert!(saved.rate() < loss && saved.rate() > 0.);
        assert!(finish(&mut saved, &mut Yard::default()));
        assert_eq!(saved.rate(), 0.);
    }
    #[test]
    fn dressing_keeps_remaining_bandages_in_the_selected_hotbar_slot() {
        let mut y = Yard::default();
        y.f[0].bandages = 2;
        y.select(3);
        let before = y.f[0].bag.clone();
        assert_eq!(y.f[0].weapon, crate::care::BANDAGE);
        assert!(finish(&mut Wound::new(Injury::Cut, 5.), &mut y));
        assert_eq!(y.f[0].bag, before);
        assert_eq!(y.f[0].bandages, 1);
        assert_eq!(y.selected, 3);
        assert_eq!(y.f[0].weapon, crate::care::BANDAGE);
        assert!(finish(&mut Wound::new(Injury::Cut, 5.), &mut y));
        assert_eq!(y.f[0].bandages, 0);
        assert_eq!(y.f[0].bag[inventory::HAND], None);
    }
    #[test]
    fn treat_item_stitches_and_dresses_one_bleed_without_holding_a_key() {
        let mut m = town::Map::blank(16);
        let mut o = Object::at("Villager", 0, 0, 0);
        let b = Bone { key: key(&o), part: 1 };
        assert!(hit(&mut o, b, Vec3::ZERO, 24., Injury::Deep));
        m.objects.push(o);
        let mut y = Yard { inventory: true, health_tab: true, auto_dress: true, ..default() };
        let before = y.f[0].bandages;
        let mut pending = None;
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&Lodged>>::new(&mut world);
        let arrows = state.get(&world);
        for _ in 0..100 {
            care(&mut m, 0, &mut y, &arrows, &mut pending, 0.05, false,
                &ButtonInput::default(), &mut String::new(), |_, _| true);
        }
        let w = &m.objects[0].injuries.as_ref().unwrap().wounds[0];
        assert!(w.stitched && w.treated && w.rate() == 0.);
        assert_eq!(y.f[0].bandages, before - 1);
    }

    #[test]
    fn walking_dresses_but_interrupts_stitches_and_splints() {
        let mut t = Town {
            map: town::Map::blank(48),
            ..default()
        };
        let mut o = Object::at("Villager", 0, 0, 0);
        let b = Bone {
            key: key(&o),
            part: HINGE + 2,
        };
        assert!(hit(&mut o, b, Vec3::ZERO, 24., Injury::Deep));
        let impaired = fighter(&o).walk_factor();
        assert!(impaired < 0.6);
        assert_eq!(o.hp(), 76);
        t.map.objects.push(o);
        let mut y = Yard::default();
        y.inventory = true;
        y.health_tab = true;
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyF);
        let mut pending = None;
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&Lodged>>::new(&mut world);
        let arrows = state.get(&world);
        let mut frames = |t: &mut Town, y: &mut Yard, moving: bool, frames: usize| {
            if moving {
                keys.press(KeyCode::KeyW)
            } else {
                keys.release(KeyCode::KeyW)
            }
            for _ in 0..frames {
                if moving {
                    y.f[0].p.z -= 0.08;
                }
                care(
                    &mut t.map,
                    0,
                    y,
                    &arrows,
                    &mut pending,
                    0.05,
                    false,
                    &keys,
                    &mut String::new(),
                    |_, _| true,
                );
            }
        };
        let n = y.f[0].bandages;
        frames(&mut t, &mut y, false, 45);
        frames(&mut t, &mut y, true, 30);
        frames(&mut t, &mut y, false, 32);
        assert!(!t.map.objects[0].injuries.as_ref().unwrap().wounds[1].stitched);
        frames(&mut t, &mut y, false, 30);
        frames(&mut t, &mut y, true, 60);
        assert_eq!(y.f[0].bandages, n - 1);
        assert_eq!(fighter(&t.map.objects[0]).loss, 0.);
        assert!(
            inspect(&t.map.objects[0], None)
                .unwrap()
                .contains("Fracture")
        );
        assert!(y.f[0].receive(inventory::STICK, 1, None));
        let sticks = y.f[0].wood[2];
        frames(&mut t, &mut y, true, 50);
        assert_eq!(y.f[0].wood[2], sticks);
        frames(&mut t, &mut y, false, 42);
        assert_eq!(y.f[0].wood[2], sticks - 1);
        assert_eq!(y.f[0].bandages, n - 2);
        assert!(fighter(&t.map.objects[0]).walk_factor() > impaired);
        let o: Object =
            serde_json::from_slice(&serde_json::to_vec(&t.map.objects[0]).unwrap()).unwrap();
        let mut fracture = o.injuries.unwrap().wounds[0].clone();
        assert_eq!(fracture.step(), "Splinted");
        assert!(!fracture.heal(29.));
        assert!(fracture.heal(1.));
    }
    #[test]
    fn splint_no_partial_spend_and_animal_recovery() {
        let mut f = Fighter::new(0.);
        assert!(f.receive(inventory::STICK, 1, None));
        while f.carried(&[crate::care::BANDAGE]).is_some() {}
        let sticks = f.wood[2];
        assert!(!splint(&mut f));
        assert_eq!(f.wood[2], sticks);
        let mut tr = Trauma::default();
        tr.break_leg();
        tr.break_leg();
        assert_eq!(tr.wounds.len(), 1);
        assert_eq!(tr.mobility(), 0.38);
        assert!(!tr.wounds[0].heal(90.));
        let mut y = Yard::default();
        assert!(y.f[0].receive(inventory::STICK, 1, None));
        assert!(finish(&mut tr.wounds[0], &mut y));
        assert_eq!(tr.mobility(), 0.75);
        tr.wounds.retain_mut(|w| !w.heal(30.));
        assert_eq!(tr.mobility(), 1.);
    }
    #[test]
    fn nearby_care_checks_distance_interruption_and_supplies() {
        let mut t = Town {
            map: town::Map::blank(48),
            ..default()
        };
        t.map.objects.push(Object::at("Villager", 0, 0, 0));
        town_fauna::tick(&mut t.map, 0.01);
        let a = &mut t.map.colony.fauna.animals[0];
        a.position = Vec3::X;
        a.trauma.hit(Injury::Deep, 24.);
        assert!(nearby(&t.map, 0, Vec3::ZERO, |_| false).is_none());
        assert!(nearby(&t.map, 0, Vec3::X * 4., |_| true).is_none());
        let mut y = Yard::default();
        y.inventory = true;
        y.health_tab = true;
        y.f[0].p = Vec3::ZERO;
        let n = y.f[0].bandages;
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyV);
        let mut app = App::new();
        app.insert_resource(t)
            .insert_resource(y)
            .insert_resource(keys)
            .add_systems(
                Update,
                |mut t: ResMut<Town>,
                 mut y: ResMut<Yard>,
                 arrows: Query<&Lodged>,
                 keys: Res<ButtonInput<KeyCode>>,
                 mut pending: Local<Option<Treatment>>| {
                    care(
                        &mut t.map,
                        0,
                        &mut y,
                        &arrows,
                        &mut pending,
                        0.05,
                        false,
                        &keys,
                        &mut String::new(),
                        |_, _| true,
                    );
                },
            );
        for _ in 0..45 {
            app.update();
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyV);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyV);
        for _ in 0..25 {
            app.update();
        }
        assert!(
            !app.world().resource::<Town>().map.colony.fauna.animals[0]
                .trauma
                .wounds[0]
                .stitched
        );
        for _ in 0..38 {
            app.update();
        }
        assert!(
            app.world().resource::<Town>().map.colony.fauna.animals[0]
                .trauma
                .wounds[0]
                .stitched
        );
        assert_eq!(app.world().resource::<Yard>().f[0].bandages, n);
        for _ in 0..26 {
            app.update();
        }
        assert_eq!(app.world().resource::<Yard>().f[0].bandages, n - 1);
        assert_eq!(
            app.world().resource::<Town>().map.colony.fauna.animals[0]
                .trauma
                .wounds[0]
                .rate(),
            0.
        );
    }
    #[test]
    fn bleeding_and_care_follow_the_same_rules_for_every_species() {
        let mut town = Town {
            map: town::Map::blank(48),
            ..default()
        };
        let o = Object::at("Villager", 0, 0, 0);
        town.map.objects.push(o);
        town_fauna::tick(&mut town.map, 0.01);
        assert!(!town.map.colony.fauna.animals.is_empty());
        for a in &mut town.map.colony.fauna.animals {
            a.wounds = 12.5;
            a.trauma.hit(Injury::Deep, 12.5);
        }
        let mut hare = Object::at("Hare", 1, 1, 0);
        let b = Bone {
            key: key(&hare),
            part: 0,
        };
        hit(&mut hare, b, Vec3::ZERO, 12., Injury::Deep);
        hit(&mut hare, b, Vec3::ZERO, 3., Injury::Cut);
        hare.injuries.as_mut().unwrap().wounds[1].persistent_cut = false;
        assert!(fighter(&hare).loss > Injury::Deep.rate(12. / 32.));
        town.map.objects.push(hare);
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(50));
        app.insert_resource(town)
            .insert_resource(time)
            .init_resource::<editor::Edit>()
            .add_systems(Update, tick);
        for _ in 0..210 {
            app.update();
        }
        {
            let mut t = app.world_mut().resource_mut::<Town>();
            let mut y = Yard::default();
            let v = t.map.objects[1].injuries.as_mut().unwrap();
            assert_eq!(v.hp, 33);
            assert_eq!(v.wounds.len(), 1);
            assert!(v.blood < 90.);
            let w = &mut v.wounds[0];
            let loss = w.rate();
            let n = y.f[0].bandages;
            assert!(finish(w, &mut y));
            assert_eq!(w.rate(), loss * 0.3);
            assert_eq!(y.f[0].bandages, n);
            assert!(finish(w, &mut y));
            assert_eq!(y.f[0].bandages, n - 1);
            assert_eq!(w.rate(), 0.);
            assert!(!finish(w, &mut y));
            for a in &mut t.map.colony.fauna.animals {
                assert!(a.trauma.lost > 10.);
                let mut y = Yard::default();
                let w = &mut a.trauma.wounds[0];
                assert!(finish(w, &mut y));
                assert!(finish(w, &mut y));
            }
            t.map = serde_json::from_slice(&serde_json::to_vec(&t.map).unwrap()).unwrap();
        }
        for _ in 0..290 {
            app.update();
        }
        let mut t = app.world_mut().resource_mut::<Town>();
        assert_eq!(t.map.objects[1].hp(), 45);
        assert!(t.map.colony.fauna.animals.iter().all(|a| a.wounds == 0.));
        let count = t.map.colony.fauna.animals.len();
        let a = &mut t.map.colony.fauna.animals[0];
        a.trauma.hit(Injury::Bite, 11.);
        a.trauma.lost = 99.99;
        drop(t);
        app.update();
        let t = app.world().resource::<Town>();
        assert_eq!(t.map.colony.fauna.animals.len(), count - 1);
        assert_eq!(t.map.debris.len(), 1);
    }
    #[test]
    fn arrow_then_stitches_then_dressing_and_old_saves() {
        let mut w = Wound {
            arrow: true,
            ..Wound::new(Injury::Deep, 25.)
        };
        let mut y = Yard::default();
        let mut old = serde_json::to_value(&w).unwrap();
        for k in ["kind", "elapsed", "stitched", "damage"] {
            old.as_object_mut().unwrap().remove(k);
        }
        let legacy: Wound = serde_json::from_value(old).unwrap();
        assert_eq!(legacy.kind, Injury::Puncture);
        assert!(finish(&mut w, &mut y));
        assert!(!w.arrow && !w.stitched);
        assert!(finish(&mut w, &mut y));
        assert!(w.stitched && !w.treated);
        assert!(finish(&mut w, &mut y));
        assert!(w.treated && w.rate() == 0.);
        assert_eq!(Injury::Bruise.rate(1.), 0.);
        assert!(Injury::Cut.rate(1.) < Injury::Laceration.rate(1.));
    }
    #[test]
    fn three_armored_hits_then_lodged_arrow_and_bleeding() {
        let mut o = Object::at("Villager", 0, 0, 0);
        let mut p = town_colony::Person::new(&town::Map::blank(32), &o, 0);
        let mut armored = Fighter::new(-1.);
        armored.wear(31);
        p.equipment.sync(&armored);
        o.person = Some(Box::new(p));
        let b = Bone {
            key: key(&o),
            part: 1,
        };
        for remaining in (0..3).rev() {
            assert!(!strike(&mut o, b, Vec3::ZERO, Vec3::Z, 1., 0.3));
            assert_eq!(fighter(&o).durability[0], remaining);
            assert_eq!(o.hp(), 100);
        }
        assert!(strike(&mut o, b, Vec3::ZERO, Vec3::Z, 1., 0.3));
        let f = fighter(&o);
        assert_eq!(f.hp, 67);
        assert_eq!(f.parts[1], 27);
        assert_eq!(f.loss, 1.9);
        assert!(o.injuries.unwrap().wounds[0].arrow);
    }

    #[test]
    fn hare_wounds_persist_and_kill() {
        let mut o = Object::at("Hare", 0, 0, 0);
        let b = Bone {
            key: key(&o),
            part: 0,
        };
        assert!(strike(&mut o, b, Vec3::ZERO, Vec3::Z, 1., 0.3));
        assert_eq!(o.hp(), 12);
        let mut saved: Object = serde_json::from_slice(&serde_json::to_vec(&o).unwrap()).unwrap();
        assert!(strike(&mut saved, b, Vec3::ZERO, Vec3::Z, 1., 0.3));
        assert!(saved.dead());
    }
}
