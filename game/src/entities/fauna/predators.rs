use super::*;

#[cfg(test)]
#[test]
fn predator_contacts_follow_position_orientation_and_height() {
    let mut herd = Fauna::default();
    for kind in [Wolf, Bear] {
        herd.animals.clear();
        herd.animals.push(new_animal(kind, 0, Vec3::ZERO, 0., 0.));
        let blocked = |f: &Fauna, point| crate::editor::yard_blocks(f, Vec3::X * 3., point);
        assert!(blocked(&herd, Vec3::ZERO));
        assert!(!blocked(&herd, Vec3::Y * 3.));
        let a = &mut herd.animals[0];
        a.position = Vec3::Z * 4.;
        a.heading = std::f32::consts::FRAC_PI_2;
        assert!(!blocked(&herd, Vec3::ZERO));
        assert!(blocked(&herd, Vec3::Z * 4.));
        assert!(!blocked(&herd, Vec3::Z * 6.));
    }
}

pub(super) fn seed(m: &Map, herd: &mut Fauna) {
    if m.size < 18 {
        return;
    }
    let r = (m.size * 3 / 8).min(80);
    let center = m.world_center;
    let people = people(m);
    for (i, (kind, offset)) in [
        (Wolf, ivec2(-r, -r / 3)),
        (Bear, ivec2(r, r / 2)),
        (Wolf, ivec2(-r + 3, -r / 3 + 3)),
        (Wolf, ivec2(r / 4, -r)),
        (Bear, ivec2(-r / 2, r)),
        (Wolf, ivec2(r / 4 + 4, -r + 2)),
    ]
    .into_iter()
    .enumerate()
    {
        if i >= 2 && m.size < 64 || i >= 3 && m.size < 140 {
            break;
        }
        let Some(p) = spawn(m, herd, center + offset) else {
            continue;
        };
        if people.iter().any(|q| q.distance_squared(p) < 36.) {
            continue;
        }
        let mut a = new_animal(
            kind,
            i % 3,
            p,
            (-offset.x as f32).atan2(-offset.y as f32),
            5.,
        );
        life::founder(&mut a, &herd.animals);
        herd.animals.push(a);
    }
}

// A wounded animal defends itself. At night wolves hunt further from cover.
// Use the herd's normal footing, trauma, water speed and collision checks.
pub(super) fn hunt(
    m: &mut Map,
    a: &mut Animal,
    pawns: &[Vec3],
    _contestants: &[(usize, Vec3)],
    dt: f32,
) -> bool {
    a.alarm = (a.alarm - dt).max(0.);
    if a.tamed || !life::grown(a) || a.trauma.needs_rest() || a.tether.is_some() || a.energy < 9. {
        return false;
    }
    let night = !(360.0..1200.0).contains(&m.colony.minutes.rem_euclid(1440.));
    let wolf = a.kind == Wolf;
    let range: f32 = if night && wolf && a.alarm > 0. {
        18.
    } else if a.alarm > 0. || a.flash > 0. {
        14.
    } else if night && wolf {
        15.
    } else if wolf {
        6.
    } else {
        4.
    };
    let target = pawns
        .iter()
        .copied()
        .filter(|p| {
            (p.y - a.position.y).abs() < 2. && p.distance_squared(a.position) < range * range
        })
        .min_by(|p, q| {
            p.distance_squared(a.position)
                .total_cmp(&q.distance_squared(a.position))
        });
    let prey = target.and_then(|p| {
        m.objects.iter().position(|o| {
            !o.decor
                && o.kind == "Villager"
                && !o.dead()
                && o.person.as_ref().is_some_and(|person| person.position == p)
        })
    });
    let Some(i) = prey else {
        return false;
    };
    a.alarm = 2.;
    let goal = m.objects[i].person.as_ref().unwrap().position;
    a.resting = false;
    a.trail.clear();
    a.returning = false;
    let delta = goal - a.position;
    let yaw = delta.x.atan2(delta.z);
    a.heading = yaw;
    let reach = if wolf { 1.36 } else { 1.65 };
    if delta.xz().length() <= reach && delta.y.abs() < 1.2 {
        if a.counter <= 0. && a.footing_at(m, a.position + delta * 0.5).is_some() {
            let victim = &mut m.objects[i];
            let bone = crate::town_health::Bone {
                key: crate::town_health::key(victim),
                part: 1,
            };
            crate::town_health::melee_hit(victim, bone, Vec3::ZERO, life::attack(a));
            a.counter = if wolf { 1.6 } else { 2.4 };
            a.energy = (a.energy - 4.).max(0.);
        }
        return true;
    }
    let speed = if wolf { 3.65 } else { 2.85 };
    let offsets: &[f32] = &[0., 0.72, -0.72, 1.37, -1.37];
    for offset in offsets {
        a.heading = yaw + offset;
        if let Some(step) = a.advance(m, speed * dt) {
            a.distance += step;
            a.pace = step / dt;
            a.energy = (a.energy - dt * 2.5).max(0.);
            break;
        }
    }
    true
}

