use super::*;
pub(crate) fn capacity(m: &Map, cart: usize) -> u32 {
    let (key, default) = if m.colony.fauna.carts.get(cart).is_some_and(|c| c.covered) {
        ("Workshop/Game/assets/coveredwagon", 12.)
    } else {
        ("Workshop/Game/assets/dray", 4.)
    };
    crate::templates::number(key, "capacity", default).round() as u32
}
pub(crate) fn cart_actions(m: &Map, i: usize, riding: bool) -> Vec<&'static str> {
    let Some(c) = m.colony.fauna.carts.get(i) else {
        return vec![];
    };
    if riding {
        return vec!["Dismount", "Open cargo"];
    }
    let mut v = vec![];
    if c.horse.is_some() {
        v.push("Ride cart")
    }
    v.push("Open cargo");
    if c.horse.is_none() {
        if !c.covered {
            if dray_near(m, i).is_some() {
                v.insert(0, "Hitch cart")
            }
            v.push("Build covered wagon")
        } else if town_storage::cargo(m, i).0 <= 4 {
            v.push("Convert to dray")
        }
        if !c.iron {
            v.push("Fit iron wheels")
        }
        if c.covered && pair_near(m, i).is_some() {
            v.push("Hitch two horses")
        }
    } else if c.covered {
        v.push("Unhitch team")
    } else if !m
        .colony
        .fauna
        .carts
        .iter()
        .any(|other| other.horse == c.horse && other.order > c.order)
    {
        v.push("Unhitch cart")
    }
    v
}
pub(crate) fn horse_actions(m: &Map, i: usize) -> Vec<&'static str> {
    let f = &m.colony.fauna;
    let Some(a) = f.animals.get(i).filter(|a| a.kind == Horse) else {
        return vec![];
    };
    let mut actions = available_actions(m, i, a);
    if a.saddle_wear.is_some() {
        actions.push("Remove saddle");
    } else if a.horse_action("carry_rider") {
        actions.insert(0, "Equip saddle");
    }
    actions.retain(|&label| match label {
        "Tie horse" => a.horse_action("tie"),
        "Feed horse" => a.horse_action("accept_feed"),
        "Mount horse" => a.saddle_wear.is_some() && a.horse_action("carry_rider"),
        _ => true,
    });
    actions
}
fn available_actions(m: &Map, i: usize, a: &Animal) -> Vec<&'static str> {
    let f = &m.colony.fauna;
    if a.tether.is_some() {
        return vec!["Untie horse", "Feed horse"];
    }
    if f.carts.iter().any(|c| c.mate == Some(i)) {
        return vec!["Ride cart", "Feed horse", "Unhitch team"];
    }
    let mut v = vec!["Mount horse", "Feed horse"];
    if a.hitched {
        v.extend(["Ride cart", "Release rear cart"])
    } else if anchor(m, a.position).is_some() {
        v.push("Tie horse")
    }
    if let Some((cart, c)) = candidate(f, i) {
        if !c.covered {
            let lead = f
                .carts
                .iter()
                .filter(|c| c.horse == Some(i))
                .max_by_key(|c| c.order)
                .map_or(a.position, |c| c.position);
            if can_link(m, lead, c.position) {
                v.push("Hitch cart")
            }
        } else if partner(f, i).is_some() && formation(m, i, cart).is_some() {
            v.push("Hitch two horses")
        }
    }
    v
}
pub(crate) fn trigger(m: &mut Map, i: usize, is_cart: bool, action: &str) -> Option<&'static str> {
    let labels = if is_cart {
        cart_actions(m, i, false)
    } else {
        horse_actions(m, i)
    };
    match action {
        "Hitch cart" | "Unhitch cart" if is_cart => {}
        "Tie horse"
        | "Untie horse"
        | "Build covered wagon"
        | "Convert to dray"
        | "Fit iron wheels"
        | "Unhitch team"
        | "Hitch two horses" => {}
        _ => return None,
    }
    if !labels.contains(&action) {
        return Some("Move closer or release the team first");
    }
    Some(match action {
        "Hitch cart" => {
            let (h, lead, order) = dray_near(m, i)?;
            link_dray(m, h, i, lead, order)
        }
        "Tie horse" => {
            let tie = anchor(m, m.colony.fauna.animals[i].position)?;
            let a = &mut m.colony.fauna.animals[i];
            a.tether = Some(tie.to_array());
            a.heading = (tie.x - a.position.x).atan2(tie.z - a.position.z);
            if tie.xz().distance(a.position.xz()) < 1.4 {
                a.heading += std::f32::consts::FRAC_PI_2;
            }
            a.home = a.position;
            a.trail.clear();
            a.returning = false;
            a.pace = 0.;
            "Horse tied"
        }
        "Untie horse" => {
            m.colony.fauna.animals[i].tether = None;
            "Horse untied"
        }
        "Build covered wagon" => {
            m.colony.fauna.carts[i].covered = true;
            "Covered wagon • 12 boxes • two horses"
        }
        "Convert to dray" => {
            m.colony.fauna.carts[i].covered = false;
            "Dray • 4 boxes • one horse"
        }
        "Fit iron wheels" => {
            m.colony.fauna.carts[i].iron = true;
            "Iron wheels fitted • lower rolling resistance"
        }
        "Hitch two horses" if is_cart => {
            let h = pair_near(m, i)?;
            attach(m, h, i)
        }
        "Hitch two horses" => hitch(m, i, false),
        _ => {
            let h = if is_cart {
                m.colony.fauna.carts[i].horse?
            } else {
                leader(&m.colony.fauna, i)
            };
            hitch(m, h, true)
        }
    })
}
pub(super) fn anchor(m: &Map, p: Vec3) -> Option<Vec3> {
    let mut best = None;
    let mut distance = 2.8;
    for o in &m.objects {
        if o.level != 0
            || !matches!(
                o.kind.as_str(),
                "Lamp" | "Fence" | "Floor" | "Pole" | "Post"
            )
        {
            continue;
        }
        let mut consider = |offset: Vec3| {
            let q = m
                .frame(o)
                .transform_point(o.center() + offset + Vec3::Y * m.base(o));
            let d = q.xz().distance(p.xz());
            if d < distance && (q.y - p.y).abs() < 1.65 {
                best = Some(q);
                distance = d
            }
        };
        match o.kind.as_str() {
            "Floor" => {
                for (k, axis) in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X]
                    .into_iter()
                    .enumerate()
                {
                    if o.rails != 0 && crate::construction::rail(m, o, k) {
                        consider(axis * 0.45 + Vec3::Y * 0.86)
                    }
                }
            }
            "Fence" => {
                for sign in [-1., 1.] {
                    let axis = if o.yaw % 2 == 0 {
                        Vec3::X * o.w as f32
                    } else {
                        Vec3::Z * o.d as f32
                    };
                    consider(axis * 0.465 * sign + Vec3::Y * 0.83)
                }
            }
            _ => consider(Vec3::Y * 1.14),
        }
    }
    best
}
pub(super) fn leader(f: &Fauna, h: usize) -> usize {
    f.carts
        .iter()
        .find(|c| c.mate == Some(h))
        .and_then(|c| c.horse)
        .unwrap_or(h)
}
pub(super) fn candidate(f: &Fauna, h: usize) -> Option<(usize, &Cart)> {
    let a = f.animals.get(h)?;
    if !a.horse_action("pull_cart")
        || a.tether.is_some()
        || f.carts.iter().any(|c| c.mate == Some(h))
    {
        return None;
    }
    let last = f
        .carts
        .iter()
        .filter(|c| c.horse == Some(h))
        .max_by_key(|c| c.order);
    if last.is_some_and(|c| c.covered) {
        return None;
    }
    let p = last.map_or(a.position, |c| c.position);
    f.carts
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            c.horse.is_none() && (!c.covered || last.is_none()) && c.position.distance(p) < 3.65
        })
        .min_by(|(_, a), (_, b)| a.position.distance(p).total_cmp(&b.position.distance(p)))
}
fn free(f: &Fauna, i: usize, a: &Animal) -> bool {
    a.horse_action("pull_cart")
        && !a.hitched
        && a.tether.is_none()
        && !f.rider.is_some_and(|r| r.horse == i)
}
fn partner(f: &Fauna, h: usize) -> Option<usize> {
    let p = f.animals[h].position;
    f.animals
        .iter()
        .enumerate()
        .filter(|(j, a)| *j != h && free(f, *j, a) && a.position.distance(p) <= 6.)
        .min_by(|(_, a), (_, b)| a.position.distance(p).total_cmp(&b.position.distance(p)))
        .map(|(j, _)| j)
}
fn pair_near(m: &Map, i: usize) -> Option<usize> {
    let f = &m.colony.fauna;
    f.animals
        .iter()
        .enumerate()
        .find(|(h, a)| {
            free(f, *h, a)
                && a.position.distance(f.carts[i].position) < 3.65
                && partner(f, *h).is_some()
                && formation(m, *h, i).is_some()
        })
        .map(|(j, _)| j)
}
pub(super) fn across(heading: f32) -> Vec3 {
    vec3(heading.cos(), 0., -heading.sin()) * 1.15
}
fn formation(m: &Map, h: usize, i: usize) -> Option<(Vec3, Vec3, f32, f32)> {
    let f = &m.colony.fauna;
    let p = f.animals[h].position;
    let delta = p - f.carts[i].position;
    let angle = delta.x.atan2(delta.z);
    // A second parked dray may be directly behind the original short cart on old maps.
    [0., 0.37, -0.37, 0.42, -0.42].into_iter().find_map(|turn| {
        let angle = angle + turn;
        [1., -1.].into_iter().find_map(|side| {
            let q = ground(m, p + across(angle) * side)?;
            let axle = ground(m, (p + q) * 0.5 - forward(angle) * 2.8)?;
            let clear = f
                .carts
                .iter()
                .enumerate()
                .all(|(j, c)| i == j || c.position.xz().distance(axle.xz()) > 2.15);
            (clear
                && (q.y - p.y).abs() <= 0.5
                && (axle.y - p.y).abs() <= 0.5
                && clearance(m, axle, angle, true))
            .then_some((q, axle, side, angle))
        })
    })
}
pub(super) fn attach(m: &mut Map, h: usize, i: usize) -> &'static str {
    let f = &m.colony.fauna;
    if !f.animals[h].horse_action("pull_cart") {
        return "Cart pulling disabled in Workshop";
    }
    let Some(j) = partner(f, h) else {
        return "Bring a second free horse within 6 m";
    };
    let Some((q, axle, side, angle)) = formation(m, h, i) else {
        return "Hitch on open level ground";
    };
    let f = &mut m.colony.fauna;
    for k in [h, j] {
        let a = &mut f.animals[k];
        a.hitched = true;
        a.heading = angle;
        a.pace = 0.;
        a.trail.clear();
        a.resting = false;
        a.grazing = false;
    }
    f.animals[j].position = q;
    let c = &mut f.carts[i];
    c.position = axle;
    c.heading = angle;
    c.horse = Some(h);
    c.mate = Some(j);
    c.order = 0;
    c.flipped = side < 0.;
    "Two horses hitched"
}
pub(crate) fn clearance(m: &Map, p: Vec3, angle: f32, level: bool) -> bool {
    [-0.86, 0.86].into_iter().all(|x| {
        [-0.8, 0.8].into_iter().all(|z| {
            footing(m, p + across(angle) * x + forward(angle) * z, Some(0.))
                .is_some_and(|(q, _)| !level || (q.y - p.y).abs() <= 0.5)
        })
    })
}

fn can_link(m: &Map, lead: Vec3, p: Vec3) -> bool {
    let axis = lead - p;
    ground(m, lead - forward(axis.x.atan2(axis.z)) * 2.25)
        .is_some_and(|p| (p.y - lead.y).abs() <= 0.55)
}
fn dray_near(m: &Map, i: usize) -> Option<(usize, Vec3, usize)> {
    let f = &m.colony.fauna;
    let p = f.carts[i].position;
    f.animals
        .iter()
        .enumerate()
        .filter_map(|(h, a)| {
            if !a.horse_action("pull_cart") || a.tether.is_some() || leader(f, h) != h {
                return None;
            }
            let last = f
                .carts
                .iter()
                .filter(|c| c.horse == Some(h))
                .max_by_key(|c| c.order);
            if last.is_some_and(|c| c.covered) {
                return None;
            }
            let (lead, order) = last.map_or((a.position, 0), |c| (c.position, c.order + 1));
            (lead.distance(p) < 3.65 && can_link(m, lead, p)).then_some((h, lead, order))
        })
        .min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p)))
}
