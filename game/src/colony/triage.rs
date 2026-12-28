use super::{Object, Person};
use crate::town_health;

pub(super) fn eligible(o: &Object, person: &Person) -> bool {
    !person.controlled && town_health::urgency(o)
}

pub(super) fn treat(o: &mut Object, dt: f32) -> bool {
    if !town_health::auto_care(o, dt) {
        return false;
    }
    let person = o.person.as_mut().unwrap();
    person.cancel();
    person.treating = true;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        editor::Edit,
        town::{Map, Town},
    };
    use town_health::{Bone, Injury};

    fn patient(kind: Injury, damage: f32) -> Town {
        let mut town = Town {
            map: Map::blank(48),
            ..Default::default()
        };
        let mut o = Object::at("Villager", 0, 0, 0);
        let mut person = Person::new(&town.map, &o, 0);
        person.stay = true;
        person.assign(super::super::Job {
            action: super::super::Action::Chop,
            at: bevy::math::IVec2::ZERO,
        });
        o.person = Some(Box::new(person));
        let bone = Bone {
            key: town_health::key(&o),
            part: 0,
        };
        assert!(town_health::hit(
            &mut o,
            bone,
            bevy::math::Vec3::ZERO,
            damage,
            kind
        ));
        town.map.objects.push(o);
        town
    }

    #[test]
    fn urgent_care_waits_until_sleep_finishes() {
        let mut town = patient(Injury::Deep, 31.);
        let p = town.map.objects[0].person.as_mut().unwrap();
        p.assign(super::super::Job {
            action: super::super::Action::Rest,
            at: bevy::math::IVec2::ZERO,
        });
        let mut edit = Edit::default();
        // The fixture has no roof. Its nine-second sleep takes ten seconds outdoors.
        assert_eq!(super::super::roof::rest_rate(&town.map, &town.map.objects[0].person.as_ref().unwrap(), town.weather), 0.9);
        super::super::test_advance(&mut town, &mut edit, 99);
        let p = town.map.objects[0].person.as_ref().unwrap();
        assert!(p.resting() && !p.treating);
        super::super::test_advance(&mut town, &mut edit, 4);
        assert!(town.map.objects[0].person.as_ref().unwrap().treating);
    }

    #[test]
    fn urgent_villager_stops_work_and_uses_one_bandage() {
        let mut town = patient(Injury::Deep, 31.);
        let n = town_health::fighter(&town.map.objects[0]).bandages;
        assert!(n > 0);
        let mut edit = Edit::default();
        super::super::test_advance(&mut town, &mut edit, 1);
        let person = town.map.objects[0].person.as_ref().unwrap();
        assert!(person.treating);
        assert!(person.job().is_none());
        assert_eq!(town_health::fighter(&town.map.objects[0]).bandages, n);
        super::super::test_advance(&mut town, &mut edit, 100);
        let o = &town.map.objects[0];
        assert_eq!(town_health::fighter(o).bandages, n - 1);
        assert_eq!(town_health::fighter(o).loss, 0.);
        assert!(!o.person.as_ref().unwrap().treating);
    }

    #[test]
    fn severe_wound_without_supplies_does_not_stall_villager() {
        let mut town = patient(Injury::Laceration, 31.);
        let o = &mut town.map.objects[0];
        let mut fighter = town_health::fighter(o);
        while fighter.carried(&[crate::care::BANDAGE]).is_some() {}
        o.person.as_mut().unwrap().equipment.sync(&fighter);
        assert!(town_health::urgency(o));
        let mut routes = super::super::Routes::default();
        routes.rebuild(&town.map, town.revision);
        super::super::simulate(&mut town, &mut Edit::default(), &mut routes, 0.1);
        let person = town.map.objects[0].person.as_ref().unwrap();
        assert!(!person.treating && person.actions.front().unwrap().fraction() > 0.);
    }

    #[test]
    fn minor_cut_does_not_interrupt_work() {
        let mut town = patient(Injury::Cut, 5.);
        let mut routes = super::super::Routes::default();
        routes.rebuild(&town.map, town.revision);
        super::super::simulate(&mut town, &mut Edit::default(), &mut routes, 0.1);
        let person = town.map.objects[0].person.as_ref().unwrap();
        assert!(!person.treating);
        assert!(person.job().is_some() && person.actions.front().unwrap().fraction() > 0.);
    }
}
