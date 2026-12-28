use super::Vitals;
use serde::{Deserialize, Serialize};

pub const PEG_LEG: u8 = 1;
pub const HOOK: u8 = 2;
pub const WOOD_ARM: u8 = 3;
pub const WOOD_LEG: u8 = 4;
pub const PROSTHETIC: u8 = 5;

/// Persistent medical state. Times use colony simulation seconds.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Clinical {
    #[serde(default)]
    pub infection: f32,
    #[serde(default)]
    pub immunity: f32,
    #[serde(default)]
    pub fever: f32,
    #[serde(default)]
    pub sick: f32,
    #[serde(default)]
    pub wet_exposure: f32,
    #[serde(default)]
    pub wet_illness: f32,
    #[serde(default)]
    pub medicine_time: f32,
    #[serde(default)]
    pub damage_clock: f32,
    /// Permanently absent body parts, indexed like `health::LABEL`.
    #[serde(default)]
    pub missing: [bool; 14],
    /// Installed replacement: 0 none, 1 peg leg, 2 hook, 3 wood arm, 4 wood leg, 5 prosthetic.
    #[serde(default)]
    pub implants: [u8; 14],
    #[serde(default)]
    pub scars: [f32; 14],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Status {
    pub infection: f32,
    pub local_infection: f32,
    pub immunity: f32,
    pub fever: f32,
    pub sick: f32,
    pub critical: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Needs {
    pub bed_rest: bool,
    pub treatment: bool,
    pub medicine: bool,
    pub surgery: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Treatment {
    pub infection_reduced: f32,
    pub wounds_tended: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BodyFunction {
    pub walk: f32,
    pub work: f32,
    pub manipulation: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Amputate(usize),
    Install { joint: usize, implant: u8 },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpError {
    InvalidPart,
    NotInjured,
    AlreadyPresent,
    NotAmputated,
    InvalidImplant,
}

pub fn status(v: &Vitals) -> Status {
    let c = &v.clinical;
    let local_infection = v
        .wounds
        .iter()
        .map(|w| w.local_infection)
        .fold(0., f32::max);
    Status {
        infection: c.infection,
        local_infection,
        immunity: c.immunity,
        fever: c.fever,
        sick: c.sick,
        critical: c.infection >= 80. || local_infection >= 80. || v.blood <= 15. || v.hp <= 0,
    }
}
pub fn needs(v: &Vitals) -> Needs {
    let s = status(v);
    Needs {
        bed_rest: s.sick > 10. || s.critical,
        treatment: v.wounds.iter().any(|w| w.needs_care()),
        medicine: s.infection > 25. || s.local_infection > 25.,
        surgery: v.clinical.missing.iter().any(|x| *x),
    }
}
/// Accumulate wet/cold exposure separately from wound infection.
pub fn expose(v: &mut Vitals, exposure: f32) {
    if exposure <= 0. {
        return;
    }
    let c = &mut v.clinical;
    c.wet_exposure = (c.wet_exposure + exposure.max(0.)).min(100.);
    if c.wet_exposure >= 12. {
        c.wet_illness = (c.wet_illness + exposure * 0.3).min(100.);
    }
}
/// Advance disease/immunity. Medicine is consumed by the caller; this reports the effect.
pub fn treat(v: &mut Vitals, medicine: bool, dt: f32) -> Treatment {
    let mut tended = 0;
    for w in &mut v.wounds {
        if w.needs_care() {
            w.treated = true;
            tended += 1;
        }
    }
    medicate(v, medicine, dt, tended)
}

fn medicate(v: &mut Vitals, medicine: bool, dt: f32, tended: usize) -> Treatment {
    if medicine {
        v.clinical.medicine_time = 12.;
    }
    let reduction = if medicine {
        v.clinical.infection.min(10.)
    } else {
        0.
    };
    v.clinical.infection = (v.clinical.infection - reduction).max(0.);
    let local_reduction = if medicine {
        v.wounds
            .iter_mut()
            .map(|w| {
                let reduction = w.local_infection.min(10.);
                w.local_infection = (w.local_infection - reduction).max(0.);
                reduction
            })
            .sum()
    } else {
        0.
    };
    if v.clinical.medicine_time > 0. {
        v.clinical.wet_illness = (v.clinical.wet_illness - dt.max(0.) * 0.5).max(0.);
    }
    Treatment {
        infection_reduced: reduction + local_reduction,
        wounds_tended: tended,
    }
}
/// Use the same ordered wound steps and inventory transactions as hands-on care.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Procedure {
    RemoveArrow,
    Stitch,
    Bandage,
    Splint,
}
impl Procedure {
    pub(crate) fn supplies(self) -> &'static [usize] {
        use crate::{care::BANDAGE, inventory::STICK};
        match self {
            Self::RemoveArrow | Self::Stitch => &[],
            Self::Bandage => &[BANDAGE],
            Self::Splint => &[BANDAGE, STICK],
        }
    }
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::RemoveArrow => "Removing arrow",
            Self::Stitch => "Stitching deep wound",
            Self::Bandage => "Bandaging wound",
            Self::Splint => "Splinting fracture",
        }
    }
}
fn worst(v: &Vitals) -> Option<(usize, Procedure)> {
    let (index, w) = v
        .wounds
        .iter()
        .enumerate()
        .filter(|(_, w)| w.needs_care())
        .max_by(|(_, a), (_, b)| a.rate().total_cmp(&b.rate()))?;
    let step = if w.arrow {
        Procedure::RemoveArrow
    } else if w.kind.needs_stitch() && !w.stitched {
        Procedure::Stitch
    } else if w.kind == super::Injury::Fracture {
        Procedure::Splint
    } else {
        Procedure::Bandage
    };
    Some((index, step))
}
pub(crate) fn procedure(v: &Vitals) -> Option<Procedure> {
    worst(v).map(|(_, step)| step)
}
pub(crate) fn bedside(v: &mut Vitals, f: &mut crate::Fighter, step: Procedure) -> bool {
    let Some((i, current)) = worst(v) else {
        return false;
    };
    step == current && super::apply_step(&mut v.wounds[i], f).is_ok()
}
pub(crate) fn give_dose(v: &mut Vitals, quality: f32) {
    medicate(v, true, quality, 0);
}
pub fn operate(v: &mut Vitals, operation: Operation) -> Result<(), OpError> {
    match operation {
        Operation::Amputate(j) => {
            if !(2..14).contains(&j) {
                return Err(OpError::InvalidPart);
            }
            if v.clinical.missing[j] {
                return Err(OpError::AlreadyPresent);
            }
            if v.parts[j] >= crate::health::MAX[j]
                && !v
                    .wounds
                    .iter()
                    .any(|w| w.joint == j && w.local_infection >= 70.)
            {
                return Err(OpError::NotInjured);
            }
            let group = limb_group(j);
            for &part in &group {
                v.clinical.missing[part] = true;
                v.clinical.implants[part] = 0;
                v.clinical.scars[part] = 0.25;
                v.parts[part] = 0;
            }
            v.wounds.retain(|w| !group.contains(&w.joint));
            Ok(())
        }
        Operation::Install { joint, implant } => {
            if !(2..14).contains(&joint) {
                return Err(OpError::InvalidPart);
            }
            if !v.clinical.missing[joint] {
                return Err(OpError::NotAmputated);
            }
            if !(PEG_LEG..=PROSTHETIC).contains(&implant)
                || matches!(implant, PEG_LEG | WOOD_LEG) && joint < 8
                || matches!(implant, HOOK | WOOD_ARM) && joint >= 8
            {
                return Err(OpError::InvalidImplant);
            }
            let group = limb_group(joint);
            for &part in &group {
                v.clinical.missing[part] = false;
                v.clinical.implants[part] = 0;
                v.clinical.scars[part] = 0.;
                v.parts[part] = crate::health::MAX[part];
            }
            v.clinical.implants[joint] = implant;
            Ok(())
        }
    }
}
pub fn body_function(v: &Vitals) -> BodyFunction {
    let rate = |j: usize| {
        if v.clinical.implants[j] > 0 {
            implant_capacity(v.clinical.implants[j])
        } else if v.clinical.missing[j] {
            0.
        } else {
            (v.parts[j] as f32 / crate::health::MAX[j] as f32)
                * (1. - v.clinical.scars[j].clamp(0., 0.8))
        }
    };
    let walk = (0..2)
        .map(|side| {
            let j = 8 + side * 3;
            rate(j).min(rate(j + 1)).min(rate(j + 2))
        })
        .sum::<f32>()
        * 0.5;
    let manipulation = (0..2)
        .map(|side| {
            let j = 2 + side * 3;
            rate(j).min(rate(j + 1)).min(rate(j + 2))
        })
        .sum::<f32>()
        * 0.5;
    let illness = (1. - v.clinical.sick / 160.).clamp(0.2, 1.);
    BodyFunction {
        walk: walk.sqrt() * illness,
        work: illness,
        manipulation,
    }
}
pub fn implant_capacity(implant: u8) -> f32 {
    match implant {
        PEG_LEG => 0.6,
        HOOK => 0.45,
        WOOD_ARM | WOOD_LEG => 0.45,
        PROSTHETIC => 0.85,
        _ => 0.,
    }
}
pub fn can_grip(v: &Vitals, right: bool) -> bool {
    let first = if right { 5 } else { 2 };
    (first..first + 3).all(|j| {
        !v.clinical.missing[j]
            && (v.parts[j] > 0 || matches!(v.clinical.implants[j], HOOK | WOOD_ARM | PROSTHETIC))
    })
}
fn limb_group(j: usize) -> Vec<usize> {
    let root = if j <= 4 {
        2
    } else if j <= 7 {
        5
    } else if j <= 10 {
        8
    } else {
        11
    };
    (root..root + 3).filter(|part| *part >= j).collect()
}
pub(super) fn advance(v: &mut Vitals, dt: f32, resting: bool) {
    if dt <= 0. {
        return;
    }
    for w in &mut v.wounds {
        if w.kind == super::Injury::Bruise || w.kind == super::Injury::Fracture {
            continue;
        }
        if !w.infection_checked {
            w.infection_check = (w.infection_check - dt).max(0.);
            if w.infection_check == 0. {
                w.infection_checked = true;
                if w.power > 0.18 && !w.treated {
                    w.local_infection = (w.power * 35.).max(8.);
                }
            }
        }
        if w.local_infection > 0. {
            w.local_infection =
                (w.local_infection + dt * if w.treated { -0.4 } else { 0.12 }).clamp(0., 100.);
        }
        if w.local_infection >= 70. {
            v.clinical.infection = (v.clinical.infection + dt * 0.03).min(100.);
        }
    }
    let local_illness = v
        .wounds
        .iter()
        .map(|w| w.local_infection)
        .fold(0., f32::max)
        * 0.6;
    let c = &mut v.clinical;
    let diseased = c.infection > 0. || c.wet_illness > 0.;
    if diseased {
        c.immunity = (c.immunity + dt * (if resting { 0.12 } else { 0.04 })).min(100.);
    }
    if c.medicine_time > 0. {
        c.infection = (c.infection - dt * 0.7).max(0.);
        c.wet_illness = (c.wet_illness - dt * 0.5).max(0.);
        c.medicine_time = (c.medicine_time - dt).max(0.);
    }
    c.infection = (c.infection - dt * c.immunity * 0.00045).max(0.);
    c.wet_illness = (c.wet_illness - dt * if resting { 0.15 } else { 0.04 }).max(0.);
    c.wet_exposure = (c.wet_exposure - dt * if resting { 0.2 } else { 0.03 }).max(0.);
    c.fever = (c.infection - 15.).max(0.) * 0.6;
    c.sick = (c.infection * 0.7)
        .max(c.wet_illness)
        .max(c.fever * 0.5)
        .max(local_illness);
    if c.infection >= 95. {
        c.damage_clock += dt;
        let damage = (c.damage_clock / 20.).floor() as i32;
        c.damage_clock %= 20.;
        v.hp = (v.hp - damage).max(0);
    } else {
        c.damage_clock = 0.;
    }
}

#[cfg(test)]
mod medical_emergency {
    use super::*;
    fn patient() -> Vitals {
        Vitals {
            hp: 70,
            blood: 100.,
            parts: crate::health::MAX,
            mending: 0.,
            wounds: vec![],
            clinical: Clinical::default(),
        }
    }
    #[test]
    fn untreated_wound_becomes_ill_and_medicine_reduces_infection() {
        let mut v = patient();
        v.clinical.infection = 60.;
        advance(&mut v, 80., false);
        assert!(status(&v).sick > 0. && needs(&v).bed_rest);
        let result = treat(&mut v, true, 10.);
        assert!(result.infection_reduced > 0. && v.clinical.infection < 60.);
    }
    #[test]
    fn amputation_and_replacement_change_permanent_body_function() {
        let mut v = patient();
        assert_eq!(body_function(&v).walk, 1.);
        assert_eq!(
            operate(&mut v, Operation::Amputate(1)),
            Err(OpError::InvalidPart)
        );
        assert_eq!(
            operate(&mut v, Operation::Amputate(10)),
            Err(OpError::NotInjured)
        );
        v.parts[10] = 0;
        assert_eq!(operate(&mut v, Operation::Amputate(10)), Ok(()));
        assert!(body_function(&v).walk < 1.);
        assert_eq!(
            operate(
                &mut v,
                Operation::Install {
                    joint: 10,
                    implant: 1
                }
            ),
            Ok(())
        );
        assert!(!v.clinical.missing[10]);
        assert!(body_function(&v).walk > 0.);
    }
    #[test]
    fn losing_a_hand_and_installing_a_hook_preserves_the_other_arm() {
        let mut v = patient();
        v.parts[4] = 0;
        operate(&mut v, Operation::Amputate(4)).unwrap();
        assert!(!can_grip(&v, false));
        assert!(can_grip(&v, true));
        assert_eq!(body_function(&v).manipulation, 0.5);
        let before = v.clone();
        assert_eq!(
            operate(&mut v, Operation::Install { joint: 4, implant: PEG_LEG }),
            Err(OpError::InvalidImplant)
        );
        assert_eq!(v, before);
        operate(&mut v, Operation::Install { joint: 4, implant: HOOK }).unwrap();
        let restored: Vitals = serde_json::from_str(&serde_json::to_string(&v).unwrap()).unwrap();
        assert!(can_grip(&restored, false) && can_grip(&restored, true));
        assert!((body_function(&restored).manipulation - 0.725).abs() < 0.0001);
    }
    #[test]
    fn wound_infection_survives_reload_and_dose_reduces_both_sites() {
        let mut v = patient();
        v.wounds.push(super::super::Wound::new(super::super::Injury::Deep, 28.));
        v.wounds[0].infection_checked = true;
        v.wounds[0].local_infection = 85.;
        v.clinical.infection = 35.;
        let mut restored: Vitals = serde_json::from_str(&serde_json::to_string(&v).unwrap()).unwrap();
        give_dose(&mut restored, 6.);
        assert_eq!(status(&restored).local_infection, 75.);
        assert_eq!(status(&restored).infection, 25.);
        advance(&mut restored, 1., true);
        assert!(restored.clinical.immunity > 0. && restored.clinical.infection < 25.);
    }
    #[test]
    fn active_bleeding_remains_a_medical_emergency() {
        let mut v = patient();
        v.wounds
            .push(super::super::Wound::new(super::super::Injury::Deep, 26.));
        assert!(needs(&v).treatment);
        treat(&mut v, false, 1.);
        assert!(!needs(&v).treatment);
    }
    #[test]
    fn local_infection_is_visible_and_systemic_damage_uses_elapsed_time() {
        let mut v = patient();
        v.wounds
            .push(super::super::Wound::new(super::super::Injury::Deep, 28.));
        v.wounds[0].infection_checked = true;
        v.wounds[0].local_infection = 85.;
        assert_eq!(status(&v).local_infection, 85.);
        v.clinical.infection = 100.;
        advance(&mut v, 1., false);
        assert_eq!(v.hp, 70);
        advance(&mut v, 19., false);
        assert_eq!(v.hp, 69);
    }
}
