use super::*;

pub(crate) fn is_bed(o: &Object) -> bool {
    crate::capabilities::has(&o.kind, "sleep")
}

pub(crate) fn eligible(o: &Object) -> Option<&Person> {
    (o.resident() && !o.dead())
        .then_some(o.person.as_deref())
        .flatten()
}

pub(crate) fn owner<'a>(m: &'a Map, bed: &Object) -> Option<&'a Person> {
    let id = bed.bed_owner?;
    m.objects.iter().filter_map(eligible).find(|p| p.bed_resident == Some(id))
}

pub(super) fn assigned_bed(m: &Map, resident: Option<u64>) -> Option<usize> {
    let id = resident?;
    m.objects.iter().position(|o| !o.prison_bed && !o.medical && o.bed_owner == Some(id) && is_bed(o))
}

pub(super) fn permits(m: &Map, bed: usize, assigned: Option<usize>) -> bool {
    m.objects.get(bed).is_some_and(|o| {
        !o.prison_bed && !o.medical && is_bed(o) && assigned.map_or_else(|| owner(m, o).is_none(), |i| i == bed)
    })
}

pub(crate) fn sleep_denial(m: &Map, index: usize, bed: usize) -> Option<&'static str> {
    let Some(person) = m.objects.get(index).and_then(eligible) else {
        return Some("Villager unavailable");
    };
    let Some(object) = m.objects.get(bed).filter(|o| is_bed(o)) else {
        return Some("Bed unavailable");
    };
    let assigned = assigned_bed(m, person.bed_resident);
    if assigned != Some(bed) && owner(m, object).is_some() {
        return Some("Bed assigned to another villager");
    }
    if !permits(m, bed, assigned) {
        return Some("Use your assigned bed");
    }
    if m.objects.iter().enumerate().any(|(i, o)| {
        i != index && eligible(o).is_some_and(|p| p.bed == Some(bed))
    }) {
        return Some("Bed occupied");
    }
    None
}

pub(crate) fn assign(m: &mut Map, bed: usize, villager: Option<usize>) -> bool {
    let Some(object) = m.objects.get(bed).filter(|o| is_bed(o)) else {
        return false;
    };
    let previous = object.bed_owner;
    if (object.prison_bed || object.medical) && villager.is_some() { return false; }
    let resident = if let Some(index) = villager {
        let Some(person) = m.objects.get(index).and_then(eligible) else {
            return false;
        };
        let id = match person.bed_resident {
            Some(id) => id,
            None => {
                let max_id = m.objects.iter().flat_map(|o| {
                    [o.bed_owner, o.person.as_ref().and_then(|p| p.bed_resident)]
                }).flatten().max().unwrap_or(0);
                let Some(id) = max_id.checked_add(1) else {
                    return false;
                };
                id
            }
        };
        m.objects[index].person.as_mut().unwrap().bed_resident = Some(id);
        for (i, o) in m.objects.iter_mut().enumerate() {
            if i != bed && o.bed_owner == Some(id) {
                o.bed_owner = None;
            }
        }
        Some(id)
    } else {
        None
    };
    if resident == previous {
        return false;
    }
    m.objects[bed].bed_owner = resident;
    for i in 0..m.objects.len() {
        let Some(p) = eligible(&m.objects[i]) else {
            continue;
        };
        let replan = match p.bed {
            Some(target) => !permits(m, target, assigned_bed(m, p.bed_resident)),
            None => Some(i) == villager && p.job().is_some_and(|j| j.action == Rest),
        };
        if replan {
            m.objects[i].person.as_mut().unwrap().cancel();
        }
    }
    true
}

pub(crate) fn clear_copy(o: &mut Object) {
    o.bed_owner = None;
    o.prison_bed = false;
    if let Some(p) = o.person.as_mut() {
        p.bed_resident = None;
        if p.bed.is_some() {
            p.cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bed_assignment_survives_save_and_reindex_and_enforces_direct_sleep() {
        let mut m = Map::blank(16);
        m.objects.push(Object::at("Chair", -3, 0, 0));
        m.objects.push(Object::at("Bed", 1, 0, 0));
        m.objects.push(Object::at("Bed", 4, 0, 0));
        for x in [0, 3] {
            let mut o = Object::at("Villager", x, 0, 0);
            // Two villagers may share the same display name.
            o.person = Some(Box::new(Person::new(&m, &o, 0)));
            m.objects.push(o);
        }
        let mut m: Map = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(sleep_denial(&m, 3, 1), None);
        assert!(sleep(&mut m, 4, 1, Vec3::ZERO));
        assert_eq!(sleep_denial(&m, 3, 1), Some("Bed occupied"));
        assert!(assign(&mut m, 1, Some(3)));
        assert!(m.objects[4].person.as_ref().unwrap().bed.is_none());
        assert_eq!(sleep_denial(&m, 4, 1), Some("Bed assigned to another villager"));
        assert_eq!(sleep_denial(&m, 3, 2), Some("Use your assigned bed"));
        assert!(!sleep(&mut m, 3, 2, Vec3::ZERO));

        let mut restored: Map = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        restored.objects.remove(0);
        assert!(sleep(&mut restored, 2, 0, Vec3::ZERO));
        assert!(assign(&mut restored, 1, Some(2)));
        assert!(restored.objects[2].person.as_ref().unwrap().bed.is_none());
        assert_eq!(sleep_denial(&restored, 3, 0), None);
        assert!(assign(&mut restored, 1, None));
        assert_eq!(sleep_denial(&restored, 2, 0), None);
        assert!(assign(&mut restored, 1, Some(2)));
        restored.objects.remove(2);
        assert_eq!(sleep_denial(&restored, 2, 1), None);
    }
}
