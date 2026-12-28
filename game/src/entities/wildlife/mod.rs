use super::*;
use crate::vault::Live;
#[derive(Deserialize)]
pub(crate) struct Body {
    pub family: String,
    pub half: [f32; 2],
    pub height: f32,
}
pub(crate) static BODIES: Live<HashMap<String, Body>> = Live::new(|| {
    let mut map = HashMap::new();
    let Some(root) = crate::workshop::library_root() else {
        return map;
    };
    for (key, path) in crate::workshop::LIBRARY.snapshot().iter() {
        if let Some(stem) = key.strip_prefix("Workshop/Game/assets/")
            && !stem.contains('/')
            && let Some(bytes) = crate::workshop::read_local(
                &root.join("Game/motion").join(format!("{stem}.json")),
                16 * 1024 * 1024,
            )
            && let Ok(body) = serde_json::from_slice::<Body>(&bytes)
            && body.height > 0.
            && body.height < 10.
            && body.half.iter().all(|&x| x > 0. && x < 10.)
        {
            map.insert(key.clone(), body);
        } else if !matches!(key.as_str(), CAT | EEL | "Workshop/Game/assets/wildlife")
            && crate::workshop::card_metadata(key).map_or_else(
                || crate::town_ui::categories::category(key) == "Animals",
                |card| card[1] == "Animals",
            )
            && let Some(body) = model_body(path)
        {
            map.insert(key.clone(), body);
        }
    }
    map
});
// Animal cards without authored motion still get a body, navigation and basic behavior.
// Match the rendered node transforms. Only paths discovered by the library reach here.
fn model_body(path: &std::path::Path) -> Option<Body> {
    let bytes = crate::workshop::read_local(path, 16 * 1024 * 1024)?;
    let scene = gltf::Gltf::from_slice(&bytes).ok()?;
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for node in scene.nodes() {
        let matrix = Mat4::from_cols_array_2d(&node.transform().matrix());
        let mesh = node.mesh()?;
        let primitive = mesh.primitives().next()?;
        for point in primitive
            .reader(|_| scene.blob.as_deref())
            .read_positions()?
        {
            let v = matrix.transform_point3(Vec3::from_array(point));
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    let size = hi - lo;
    (size.is_finite() && size.min_element() > 0. && size.max_element() < 10.).then(|| Body {
        family: "generic".into(),
        half: (size.xz() * 0.5).to_array(),
        height: size.y,
    })
}

fn draft(body: &Body) -> Option<f32> {
    (body.family == "quadruped").then_some(0.91)
}
// Probe the oriented envelope including intermediate cells under long bodies.
fn support(m: &Map, p: Vec3, yaw: f32, body: &Body, size: f32) -> Option<(Vec3, bool)> {
    let floor = footing(m, p, draft(body))?;
    let q = Quat::from_rotation_y(yaw);
    let [w, d] = body.half.map(|v| v * size);
    let serpent = body.family == "serpent";
    let nx = (w * 3.).ceil() as i32;
    let nz = (d * 3.).ceil() as i32;
    let mut visited = Vec::new();
    for x in -nx..=nx {
        for z in -nz..=nz {
            let probe = p + q * vec3(w * x as f32 / nx as f32, 0., d * z as f32 / nz as f32);
            let at = cell(probe);
            if visited.contains(&at) {
                continue;
            }
            visited.push(at);
            // A coiled snake already overlaps nearby ledges and rocks. Keep the
            // center tile solid, and only reject water or missing ground on the rim.
            let (s, wet) = if serpent {
                footing_on(m, probe, draft(body), false, false)?
            } else {
                footing(m, probe, draft(body))?
            };
            if serpent {
                if wet {
                    return None;
                }
                // Coiled body overlaps neighboring ledges. Height only matters at the center.
                continue;
            }
            let limit = if draft(body).is_some() { 1.15 } else { 0.26 };
            if (bank_level(m, s) - bank_level(m, floor.0)).abs() > limit {
                return None;
            }
        }
    }
    Some(floor)
}
pub(crate) fn valid(m: &Map, o: &crate::town::Object) -> bool {
    let bodies = BODIES.snapshot();
    let Some(body) = bodies.get(&o.kind) else {
        return true;
    };
    o.level == 0
        && o.group == 0
        && o.elevation == 0.
        && support(
            m,
            o.center(),
            o.yaw as f32 * std::f32::consts::FRAC_PI_2,
            body,
            crate::town_fauna::creatures::scale(o),
        )
        .is_some()
}
pub(crate) fn dog(o: &crate::town::Object) -> bool {
    o.kind == "Workshop/Game/assets/dog" && !o.decor && !o.dead() && o.level == 0 && o.group == 0
}

pub(crate) fn toggle_dog(o: &mut crate::town::Object) -> bool {
    if !dog(o) {
        return false;
    }
    o.dog_order = if o.dog_order.is_some() {
        None
    } else {
        Some(
            o.hop
                .as_ref()
                .filter(|h| h.duration > 0.)
                .map_or(o.pos(), |h| h.dest)
                .to_array(),
        )
    };
    true
}

pub(super) fn advance(m: &mut Map, taken: &HashSet<IVec2>, dt: f32, people: &[Vec3]) {
    let mut boxes = Vec::new();
    let bodies = BODIES.snapshot();
    let movers:Vec<_>=m.objects.iter().enumerate().filter_map(|(j,b)|
        (b.person.is_some() || resident(&b.kind) || matches!(b.kind.as_str(),"Hare"|CAT)).then_some(j)).collect();
    for i in 0..m.objects.len() {
        let o = &m.objects[i];
        let Some(body) = bodies.get(&o.kind) else {
            continue;
        };
        if o.decor || o.level != 0 || o.group != 0 || o.dead() {
            continue;
        }
        let order = o.dog_order.filter(|_| dog(o)).map(IVec2::from_array);
        let at = o.pos();
        let start = o.center();
        let seed = (at.x * 17 + at.y * 31).rem_euclid(37) as usize;
        let yaw = o.yaw as f32 * std::f32::consts::FRAC_PI_2;
        let Some((floor, wet)) = footing(m, start, draft(body)) else {
            continue;
        };
        let mut h = m.objects[i].hop.take().unwrap_or_else(|| {
            Box::new(Hop {
                position: floor,
                heading: yaw,
                swimming: wet,
                phase: 0.,
                wait: 0.15 + seed as f32 * 0.014,
                dest: at,
                duration: 0.,
                turn: seed,
                rise: 0.,
                air: false,
                strike: 0.,
                hit: 0.,
                cool: 0.,
                bit: false,
            })
        });
        let roam = (wet || !crate::town_health::urgency(&m.objects[i]))
            && crate::templates::flag(&m.objects[i].kind, "roam", true);
        let size = crate::town_fauna::creatures::scale(&m.objects[i]);
        let half = Vec2::from_array(body.half) * size;
        let clear = |p: Vec3, angle: f32| {
            let inv = Quat::from_rotation_y(-angle);
            let overlaps = |point: Vec3, r: f32| {
                let delta = (inv * (point - p)).xz().abs() - half;
                delta.max_element() < r && (point.y - p.y).abs() < (body.height * size).max(1.)
            };
            !movers.iter().any(|&j| {
                let b=&m.objects[j];
                j != i
                    && (b
                        .person
                        .as_ref()
                        .is_some_and(|p| overlaps(p.position, 0.22))
                        || ((resident(&b.kind) || matches!(b.kind.as_str(), "Hare" | CAT))
                            && (overlaps(
                                b.hop
                                    .as_ref()
                                    .map_or(b.center().with_y(p.y), |h| h.position),
                                BODIES.snapshot().get(&b.kind).map_or(0.2, |v| {
                                    v.half[0] * crate::town_fauna::creatures::scale(b)
                                }),
                            ) || b.hop.as_ref().is_some_and(|v| v.dest == cell(p)))))
            }) && !m
                .colony
                .fauna
                .animals
                .iter()
                .any(|a| overlaps(a.position, 0.38))
                && !m
                    .colony
                    .fauna
                    .carts
                    .iter()
                    .any(|c| overlaps(c.position, 0.85))
        };
        h.wait -= dt;
        if order.is_some_and(|goal| goal != at) {
            h.wait = h.wait.min(0.1);
        }
        if !sleeping(&m.objects[i])
            && order.map_or(roam, |goal| {
                goal != at && !crate::town_health::urgency(&m.objects[i])
            })
            && h.duration == 0.
            && h.wait <= 0.
            && !taken.contains(&at)
            && h.rise == 0.
        {
            let first = h.turn ^ (h.turn >> 16);
            h.turn = h.turn.wrapping_mul(1664525).wrapping_add(1013904223);
            h.wait = 0.45;
            let mut dirs = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X];
            if let Some(goal) = order {
                dirs.sort_by_key(|d| (goal - at - *d).length_squared());
            } else if let Some(delta) =
                traits::of(&m.objects[i]).steer(m, &m.objects[i].kind, floor, people)
            {
                dirs.sort_by(|a, b| b.as_vec2().dot(delta).total_cmp(&a.as_vec2().dot(delta)));
            } else {
                dirs.rotate_left(first % 4);
            }
            if wet && order.is_none() {
                dirs.sort_by_key(|d| !dry_rest(m, at + *d));
            }
            for dir in dirs {
                if order.is_some_and(|goal| {
                    (goal - at - dir).length_squared() >= (goal - at).length_squared()
                }) {
                    continue;
                }
                let dest = at + dir;
                let p = start + vec3(dir.x as f32, 0., dir.y as f32);
                let angle = (dir.x as f32).atan2(dir.y as f32);
                let Some((to, water)) = support(m, p, angle, body, size) else {
                    continue;
                };
                let dy = to.y - floor.y;
                let default_climb = match body.family.as_str() {
                    "quadruped" => 1.15,
                    "serpent" => 1.0,
                    _ => 0.26,
                };
                let climb =
                    crate::templates::number(&m.objects[i].kind, "climb_limit", default_climb);
                if taken.contains(&dest)
                    || !clear(to, angle)
                    || support(m, start, angle, body, size).is_none()
                    || to.y - bank_level(m, floor) > climb
                {
                    continue;
                }
                h.dest = dest;
                h.heading = angle;
                let default_step = match body.family.as_str() {
                    "serpent" => 1.55,
                    "slime" => 0.68,
                    "quadruped" if water => 1.24,
                    _ => 0.88,
                };
                h.duration =
                    crate::templates::number(&m.objects[i].kind, "step_seconds", default_step);
                if (dy > 0.26 && immersion(m, floor) == 0.) || body.family == "slime" {
                    h.rise = (36.
                        * (dy.max(0.) + if body.family == "slime" { 0.34 } else { 0.13 }))
                    .sqrt();
                    h.air = true;
                }
                break;
            }
        }
        let mut land = false;
        if h.duration > 0. {
            let dir = h.dest - at;
            let end = start + vec3(dir.x as f32, 0., dir.y as f32);
            let phase = (h.phase
                + dt * crate::town_health::animal_speed(&m.objects[i]) / h.duration)
                .min(1.);
            let p = start.lerp(end, phase);
            if let Some((to, _)) = support(m, end, h.heading, body, size)
                && support(m, p, h.heading, body, size).is_some()
                && clear(to, h.heading)
                && clear(p.with_y(h.position.y), h.heading)
                && !taken.contains(&h.dest)
            {
                if cell(p) == at
                    || to.y <= h.position.y + if body.family == "serpent" { 1.0 } else { 0.26 }
                {
                    h.phase = phase;
                    h.position = p.with_y(h.position.y);
                    land = phase >= 1.;
                } else if h.rise == 0. && immersion(m, floor) > 0. && !h.air {
                    // Launch at the lip so a slow swimmer cannot land before reaching it.
                    h.rise = (36. * (to.y - h.position.y + 0.13)).sqrt();
                    h.air = true;
                } else if h.rise <= 0. {
                    h.duration = 0.;
                    h.phase = 0.;
                    h.position = start.with_y(h.position.y);
                }
            } else {
                h.duration = 0.;
                h.phase = 0.;
                h.position = start.with_y(h.position.y);
                h.dest = at;
            }
        }
        let (surface, swim) = footing(m, h.position, draft(body)).unwrap_or((floor, wet));
        h.position.y += h.rise * dt - 9. * dt * dt;
        h.rise -= 18. * dt;
        if h.position.y <= surface.y {
            h.position.y = surface.y;
            h.rise = 0.;
            h.air = false
        }
        h.swimming = swim && h.rise == 0.;
        h.cool = (h.cool - dt).max(0.);
        h.hit = (h.hit - dt).max(0.);
        if h.strike > 0. {
            h.strike = (h.strike - dt).max(0.);
        }
        if land {
            let o = &mut m.objects[i];
            o.x = h.dest.x;
            o.z = h.dest.y;
            o.yaw = ((h.heading / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4);
            m.colony.fauna.creature_revision += 1;
            h.phase = 0.;
            h.duration = 0.;
            h.wait = if h.turn % 5 == 0 { 1.4 } else { 0. };
        }
        boxes.push((h.position, h.heading, half, body.height * size));
        m.objects[i].hop = Some(h);
    }
    m.colony.fauna.residents = boxes;
    strike_people(m);
}
fn strike_people(m: &mut Map) {
    let mut bites = Vec::new();
    let bodies = BODIES.snapshot();
    for o in &m.objects {
        let Some(body) = bodies.get(&o.kind) else {
            continue;
        };
        if body.family != "serpent" || sleeping(o) || o.dead() || crate::town_health::urgency(o) {
            continue;
        }
        let Some(h) = o.hop.as_ref() else {
            continue;
        };
        if h.cool > 0.
            || h.strike > 0.
            || h.hit > 0.
            || (traits::of(o).friendly() && o.hp() == o.max_hp())
        {
            continue;
        }
        let prey = m.objects.iter().position(|p| {
            p.kind == "Villager"
                && !p.dead()
                && p.person.as_ref().is_some_and(|v| {
                    v.position.distance(h.position) < 1.45
                        && (v.position.y - h.position.y).abs() < 1.2
                })
        });
        if prey.is_some() {
            bites.push(crate::town_health::key(o));
        }
    }
    for key in bites {
        if let Some(o) = m
            .objects
            .iter_mut()
            .find(|o| crate::town_health::key(o) == key && resident(&o.kind))
        {
            let aggressive = traits::of(o).aggressive();
            let Some(h) = o.hop.as_mut() else { continue };
            h.strike = 1.16;
            h.cool = if aggressive { 1.8 } else { 2.4 };
            h.bit = false;
            h.duration = 0.;
            h.phase = 0.;
        }
    }
    let mut hits = Vec::new();
    for o in &m.objects {
        let Some(h) = o.hop.as_ref() else { continue };
        if BODIES
            .snapshot()
            .get(&o.kind)
            .is_some_and(|b| b.family == "serpent")
            && h.strike > 0.
            && h.strike < 0.62
            && !h.bit
            && !o.dead()
        {
            hits.push((h.position, crate::town_health::key(o)));
        }
    }
    for (at, key) in hits {
        if let Some(o) = m
            .objects
            .iter_mut()
            .find(|o| crate::town_health::key(o) == key && resident(&o.kind))
            && let Some(h) = o.hop.as_mut()
        {
            h.bit = true;
        }
        if let Some(p) = m.objects.iter_mut().find(|p| {
            p.kind == "Villager"
                && !p.dead()
                && p.person
                    .as_ref()
                    .is_some_and(|v| v.position.distance(at) < 1.7)
        }) {
            crate::town_health::hurt(p, 14.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn spawn(stem: &str) -> Map {
        let mut m = Map::blank(24);
        m.objects.push(crate::town::Object::at(
            &format!("Workshop/Game/assets/{stem}"),
            0,
            0,
            0,
        ));
        m
    }
    #[test]
    fn quadruped_leaps_from_deep_water_onto_a_raised_bank() {
        let mut m = spawn("ashfall");
        m.cell(IVec2::ZERO).kind = "Water".into();
        m.cell(IVec2::ZERO).depth = 8;
        for x in -4..=4 {
            for z in -4..=4 {
                if x != 0 || z != 0 { m.cell(ivec2(x, z)).height = 3; }
            }
        }
        let mut jumped = false;
        for _ in 0..240 {
            advance(&mut m, &HashSet::new(), 0.02, &[]);
            let h = m.objects[0].hop.as_ref().unwrap();
            jumped |= h.rise > 0.;
            if m.objects[0].pos() != IVec2::ZERO && !h.air {
                assert!(jumped && !h.swimming);
                assert_eq!(h.position.y, 0.75);
                return;
            }
        }
        panic!("swimmer failed to reach the bank");
    }

    #[test]
    fn water_and_bridge_match_footing() {
        let mut m = spawn("truffle");
        for x in -3..=3 {
            for z in -3..=3 {
                let t = m.cell(ivec2(x, z));
                t.kind = "Water".into();
                t.depth = 5;
            }
        }
        assert!(!valid(&m, &m.objects[0]));
        m.objects[0].kind = "Workshop/Game/assets/ashfall".into();
        assert!(valid(&m, &m.objects[0]));
        advance(&mut m, &HashSet::new(), 0.02, &[]);
        assert!(m.objects[0].hop.as_ref().unwrap().swimming);
        m.objects.push(crate::town::Object::at("Bridge", 0, 0, 0));
        assert_eq!(footing(&m, m.objects[0].center(), None).unwrap().0.y, 0.12);
    }
    #[test]
    fn landing_uses_gravity_and_clears_vertical_speed() {
        let mut m = spawn("dunecoil");
        let reserved = HashSet::from([IVec2::ZERO]);
        m.cell(IVec2::ZERO).height = 4;
        advance(&mut m, &reserved, 0.05, &[]);
        m.cell(IVec2::ZERO).height = 0;
        advance(&mut m, &reserved, 0.1, &[]);
        assert!((m.objects[0].hop.as_ref().unwrap().position.y - 0.91).abs() < 0.001);
        for _ in 0..8 {
            advance(&mut m, &reserved, 0.1, &[])
        }
        let h = m.objects[0].hop.as_ref().unwrap();
        assert_eq!((h.position.y, h.rise), (0., 0.));
    }
}
