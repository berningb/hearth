use super::*;
use crate::{settlement::animals::Order, town_health};

pub(crate) fn threats(m: &Map) -> Vec<Vec3> {
    m.objects
        .iter()
        .filter(|o| o.kind == "Villager" && !o.dead() && !o.decor)
        .map(|o| o.person.as_ref().map_or_else(|| o.center(), |p| p.position))
        .collect()
}

// Positive time is a sprint. Negative time is recovery so pursuit can succeed.
pub(super) fn flee(m: &Map, a: &mut Animal, pawns: &[Vec3], dt: f32) -> bool {
    let personality = a.personality.unwrap_or_default();
    if a.hitched
        || a.tether.is_some()
        || a.tamed
        || (a.zone.is_some() && a.kind.domestic())
        || (a.kind.domestic() && !personality.shy())
        || (personality.curious() && a.order.is_none() && a.wounds == 0.)
    {
        a.alarm = 0.;
        return false;
    }
    if a.alarm < 0. {
        a.alarm = (a.alarm + dt).min(0.);
        return false;
    }
    // Legacy jobs reserve a fixed tile. Designated hunters track the animal's mark.
    if a.reserved && a.order.is_none() || a.trauma.needs_rest() || a.energy < 12. {
        a.alarm = 0.;
        return false;
    }
    let radius = if a.alarm > 0. {
        7.
    } else if personality.shy() {
        6.
    } else if personality.aggressive() {
        2.
    } else if a.kind == Deer {
        4.5
    } else {
        3.5
    };
    let Some((_, away)) = pawns
        .iter()
        // Reject distant people before looking up Naturalist traits in a large arena.
        .filter(|p| a.position.xz().distance_squared(p.xz()) < radius * radius)
        .map(|p| {
            a.position-*p
        })
        .filter(|v| v.y.abs() < 1.5 && v.xz().length_squared() < radius * radius)
        .map(|v| (v.length_squared(), v))
        .min_by(|a, b| a.0.total_cmp(&b.0))
    else {
        if a.alarm > 0. {
            a.alarm = -8.;
        }
        return false;
    };
    if a.alarm == 0. {
        a.alarm = 1.15;
        a.trail.clear();
        a.returning = false;
    }
    a.alarm -= dt;
    if a.alarm <= 0. {
        a.alarm = -9.;
        a.wait = 2.;
    }
    a.resting = false;
    a.energy = (a.energy - 5. * dt).max(0.);
    let heading = away.x.atan2(away.z);
    let speed = if a.kind == Deer { 3.5 } else { 2.65 };
    for turn in [0., 0.65, -0.65, 1.35, -1.35] {
        a.heading = heading + turn;
        if let Some(d) = a.advance(m, speed * dt) {
            a.distance += d;
            a.pace = d / dt;
            break;
        }
    }
    true
}

impl Animal {
    pub(crate) fn sleeping(&self) -> bool {
        self.resting
            && self.pace == 0.
            && !self.swimming
            && self.rise == 0.
            && self.counter <= 0.
            && self.alarm <= 0.
    }

    pub(crate) fn activity(&self) -> &'static str {
        if let Some(state) = self.zone_activity() {
            return state;
        }
        if self.counter > 0. {
            if self.kind.predator() { "Attacking" } else { "Fighting back" }
        } else if self.alarm > 0. {
            if self.kind.predator() { "Pursuing" } else { "Fleeing" }
        } else if self.sleeping() {
            "Sleeping"
        } else if self.resting {
            "Resting"
        } else if self.grazing {
            "Grazing"
        } else if self.hitched {
            "Hitched"
        } else if self.tether.is_some() {
            "Tethered"
        } else if self.water < 35. {
            "Thirsty"
        } else if self.food < 35. {
            "Hungry"
        } else if life::companion(self).is_some() {
            "Seeking herd"
        } else if self.pace > 0. {
            "Roaming"
        } else {
            "Idle"
        }
    }
    pub(crate) fn needs(&self) -> String {
        format!(
            "Food {:.0}   Water {:.0}   Rest {:.0}",
            self.food, self.water, self.energy
        )
    }
    pub(crate) fn stats(&self) -> String {
        let max = life::hp(self);
        format!(
            "{:.0}/{max:.0} HP   Atk {:.0}   Meat {}",
            (max - self.wounds).max(0.).ceil(),
            life::attack(self),
            life::meat(self)
        )
    }
    pub(crate) fn counterattack(&mut self, hunter: &mut crate::town::Object) -> bool {
        if self.tamed
            || self.kind.domestic()
            || !life::grown(self)
            || self.counter > 0.
            || hunter.dead()
            || self.personality.is_some_and(|p| p.friendly())
            || (self.kind == Turkey
                && self.variant % 2 == 0
                && !self.personality.is_some_and(|p| p.aggressive()))
        {
            return false;
        }
        let Some(p) = hunter.person.as_ref() else {
            return false;
        };
        let delta = p.position - self.position;
        if delta.length() > 2.05 || delta.y.abs() > 1. {
            return false;
        }
        self.heading = delta.x.atan2(delta.z);
        self.counter = if self.kind == Bear { 2.4 } else { 1.6 };
        self.alarm = if self.kind.predator() { 4. } else { -7. };
        let bone = town_health::Bone {
            key: town_health::key(hunter),
            part: 1,
        };
        town_health::melee_hit(hunter, bone, Vec3::ZERO, life::attack(self))
    }
}

// Only the actual hunter can provoke a counter. No loot until the lethal blow.
pub(crate) fn exchange(
    m: &mut Map,
    hunter: usize,
    id: Option<u64>,
    at: IVec2,
    allowed: [bool; 3],
    skill: u8,
) -> Option<(Kind, bool, bool)> {
    let a = m.colony.fauna.animals.iter_mut().find(|a| {
        cell(a.position) == at
            && !a.tamed
            && match id {
                Some(id) => a
                    .order
                    .is_some_and(|mark| mark.id == id && mark.order == Order::Hunt),
                None => a.order.is_none() && a.kind.yield_for(allowed) > 0,
            }
    })?;
    let actor = &mut m.objects[hunter];
    let damage = 41. + f32::from(skill);
    let hit = if a.wounds + damage < life::hp(a)
        || a.kind == Turkey
        || a.personality.is_some_and(|p| p.aggressive())
    {
        a.counterattack(actor)
    } else {
        false
    };
    if !actor.dead() {
        a.wounds += damage;
        a.flash = 0.19;
        if a.wounds < life::hp(a) {
            a.trauma.hit(town_health::Injury::Bruise, damage);
        }
    }
    Some((a.kind, hit, a.wounds < life::hp(a)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::town::Object;
    #[test]
    fn wounded_game_keeps_mark_and_yields_once_after_reload() {
        use crate::settlement::{Tool, animals};
        let mut m = Map::blank(24);
        let mut o = Object::at("Villager", 0, 0, 0);
        o.person = Some(Box::new(crate::town_colony::Person::new(&m, &o, 0)));
        m.objects.push(o);
        m.colony
            .fauna
            .animals
            .push(new_animal(Deer, 0, vec3(1.5, 0., 0.5), 0., 0.));
        assert_eq!(animals::paint(&mut m, Tool::Hunt, [1, 0], [1, 0]), 1);
        let (mark, at) = animals::jobs(&m).next().unwrap();
        assert_eq!(
            exchange(&mut m, 0, Some(mark.id + 1), at, [true; 3], 1),
            None
        );
        assert_eq!(
            exchange(&mut m, 0, Some(mark.id), at, [true; 3], 1),
            Some((Deer, true, true))
        );
        assert!(m.drops.is_empty());
        m = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(m.colony.fauna.animals[0].wounds, 42.);
        assert_eq!(
            exchange(&mut m, 0, Some(mark.id), at, [true; 3], 1),
            Some((Deer, false, false))
        );
        assert!(animals::finish(&mut m, mark.id).0);
        assert!(!animals::finish(&mut m, mark.id).0);
        assert_eq!(
            m.drops
                .iter()
                .filter(|d| d.loot.item == crate::inventory::MEAT)
                .map(|d| d.loot.qty)
                .sum::<u16>(),
            7
        );
    }
    #[test]
    fn sprint_spares_tame_stock_and_counter_is_local() {
        let mut m = Map::blank(32);
        let mut o = Object::at("Villager", 0, 0, 0);
        o.person = Some(Box::new(crate::town_colony::Person::new(&m, &o, 0)));
        m.objects.push(o);
        let mut a = new_animal(Deer, 0, vec3(1.5, 0., 0.5), 0., 0.);
        let pawns = threats(&m);
        a.tamed = true;
        assert!(!flee(&m, &mut a, &pawns, 0.1));
        a.tamed = false;
        assert!(flee(&m, &mut a, &pawns, 0.1));
        assert!(a.position.x > 1.5);
        m.objects[0].person.as_mut().unwrap().position = Vec3::X * 9.;
        assert!(!a.counterattack(&mut m.objects[0]));
        m.objects[0].person.as_mut().unwrap().position = vec3(0.5, 0., 0.5);
        assert!(a.counterattack(&mut m.objects[0]));
        assert!(m.objects[0].hp() < 100);
        assert!(!a.counterattack(&mut m.objects[0]));
    }
}
