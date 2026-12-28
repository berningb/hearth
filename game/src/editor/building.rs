use super::*;

pub(super) struct Build {
    kind: String,
    row: Vec<Object>,
    level: Option<i32>,
}

impl Build {
    // Stage both changes together against current stock. Never restore an old map
    // after a timer, since workers can move supplies or occupy the site.
    #[cfg(test)]
    fn stage(&self, map: &Map) -> Result<Map, String> {
        self.stage_paid(map, &[])
    }

    fn stage_paid(&self, map: &Map, paid: &[(usize, u16)]) -> Result<Map, String> {
        let mut next = map.clone();
        let units = if let Some(level) = self.level {
            crate::construction::apply(&mut next, &self.kind, level, &self.row, false)
        } else {
            let o = &self.row[0];
            if o.group != 0 && !next.objects.iter().any(|b| b.group == o.group && home(b)) {
                return Err("Building no longer available".into());
            }
            if !next.allowed(o) || crate::items::pickup(&o.kind).is_some() {
                return Err("Site unavailable".into());
            }
            if fixture(&o.kind) {
                let same = |a: &Object| {
                    fixture(&a.kind)
                        && a.mine_floor == o.mine_floor
                        && a.level == o.level
                        && a.group == o.group
                        && a.pos() == o.pos()
                        && a.yaw == o.yaw
                };
                if next.objects.iter().any(|a| same(a) && a.kind == o.kind) {
                    return Err("Already built".into());
                }
                next.objects.retain(|a| !same(a));
            }
            next.place_constructed(o.clone()).ok_or("Site unavailable")?;
            1
        };
        if units == 0 {
            return Err("No new pieces to build".into());
        }
        crate::town_colony::pay_build(
            &mut next,
            &self.kind,
            u16::try_from(units).map_err(|_| "Too many pieces")?,
            paid,
        )?;
        Ok(next)
    }
}

pub(crate) fn assemble(map: &Map, site: &Object) -> Result<Map, String> {
    let mut o = site.clone();
    let level = o.build_brush.then_some(o.level);
    o.build_step = None;
    o.build_paid.clear();
    o.build_brush = false;
    Build {
        kind: o.kind.clone(),
        row: vec![o],
        level,
    }
    .stage_paid(map, &site.build_paid)
}

pub(super) fn start(
    t: &mut Town,
    e: &mut Edit,
    kind: String,
    row: Vec<Object>,
    level: Option<i32>,
) {
    let mut count = 0;
    let mut why = "No new pieces to build";
    for mut site in row {
        if let Some(level) = level {
            site.kind = kind.clone();
            site.level = level;
            site.build_brush = true;
            if !crate::construction::needed(&t.map, &site) {
                continue;
            }
        }
        match crate::town_colony::queue_blueprint(&mut t.map, site) {
            Ok(()) => count += 1,
            Err(reason) => why = reason,
        }
    }
    if count == 0 {
        t.notice = why.into();
        return;
    }
    e.ghost = None;
    e.dirty = true;
    let first = t.map.plan.blueprints.len() - count;
    t.map.colony.requests.push(crate::town_colony::Request::Build(
        t.map.plan.blueprints[first..].iter().map(|o| o.pos()).collect(),
    ));
    let status = crate::town_colony::build_blocker(&t.map, first)
        .unwrap_or_else(|| "Waiting for builder".into());
    t.notice = format!("{} ×{count} · {status}", town_ui::card_name(&kind));

}

pub(super) fn update(
    t: &Town,
    e: &Edit,
    camera: Quat,
    height: f32,
    lines: &mut Gizmos<SelectionLines>,
) {
    let pixel = e.zoom / height.max(1.);
    let right = camera * Vec3::X * pixel;
    let up = camera * Vec3::Y * pixel;
    for rack in t.map.objects.iter().filter(|o| {
        o.tan_remaining > 0. && o.kind == "Tanning Rack" && o.mine_floor == t.map.view_floor
    }) {
        let at = rack.center().with_y(crate::town_land::placement_y(&t.map, rack) + 1.52);
        let mid = t.map.frame(rack).transform_point(at) + up * 14.;
        let fraction = (1. - rack.tan_remaining / crate::town_pack::book::kitchen::TAN_SECONDS).clamp(0., 1.);
        // Keep the frame, track and fill disjoint so equal-depth lines cannot hide progress.
        let dark = Color::srgb_u8(23, 29, 27);
        let fill = (60. * fraction).max(1.);
        for y in -4..=4 {
            let p = mid + up * y as f32;
            if !(-2..=2).contains(&y) {
                lines.line(p - right * 32., p + right * 32., dark);
                continue;
            }
            let left = p - right * 30.;
            let end = left + right * fill;
            lines.line(p - right * 32., left, dark);
            lines.line(left, end, Color::srgb_u8(248, 197, 105));
            if fill < 60. {
                lines.line(end, p + right * 30., Color::srgb_u8(92, 72, 52));
            }
            lines.line(p + right * 30., p + right * 32., dark);
        }
    }
    if t.map.plan.blueprints.is_empty() { return; }
    for (at, progress) in t
        .map
        .objects
        .iter()
        .filter_map(|o| o.person.as_ref()?.build_progress())
    {
        let Some(site) = t.map.plan.blueprints.iter().find(|o| o.pos() == at) else {
            continue;
        };
        let (lo, hi) = bounds(&t.map, site, 99);
        let mid = t
            .map
            .frame(site)
            .transform_point(((lo + hi) * 0.5).with_y(hi.y))
            + up * 15.;
        let gold = Color::srgb_u8(248, 197, 105);
        let dark = Color::srgb_u8(23, 29, 27);
        for y in -4..=4 {
            let p = mid + up * y as f32;
            lines.line(p - right * 36., p + right * 36., dark);
        }
        for y in -2..=2 {
            let p = mid + up * y as f32 - right * 34.;
            lines.line(p, p + right * (68. * progress), gold);
        }
        for hit in crate::town_colony::BUILD_HITS {
            let age = (progress - hit) * 10.;
            if !(0.0..1.0).contains(&age) {
                continue;
            }
            let contact = mid - up * 15. - Vec3::Y * (hi.y - lo.y) * (1. - hit);
            for i in 0..6 {
                let angle = i as f32 * 2.4;
                let v = vec3(angle.cos(), 1.1 + angle.sin() * 0.42, angle.sin()) * 0.35;
                let p = contact + age * v - Vec3::Y * (age * age * 0.48);
                lines.line(p, p + v * 0.14, gold.with_alpha(1. - age));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_storage_allows_the_whole_floor_stroke() {
        let mut town = Town { map: Map::blank(20), ..default() };
        let row = (0..3).map(|x| Object::at("Floor", x, 0, 0)).collect();
        start(&mut town, &mut Edit::default(), "Floor".into(), row, Some(0));
        assert_eq!(town.map.plan.blueprints.len(), 3);
        assert!(crate::town_colony::build_blocker(&town.map, 0).is_some());
        town.map.colony.stock[0] = 2;
        assert!(crate::town_colony::build_blocker(&town.map, 0).is_none());
    }

    #[test]
    fn floor_stroke_rechecks_stock_and_only_bills_new_tiles() {
        let mut map = Map::blank(20);
        map.colony.stock[0] = 5;
        map.objects.push(Object::at("Floor", 0, 0, 0));
        let job = Build {
            kind: "Floor".into(),
            row: (0..3).map(|x| Object::at("Floor", x, 0, 0)).collect(),
            level: Some(0),
        };
        let built = job.stage(&map).unwrap();
        assert_eq!(built.colony.stock[0], 1);
        assert_eq!(built.objects.len(), 3);
        assert!(job.stage(&built).is_err());
        assert_eq!(map.colony.stock[0], 5);
        map.colony.stock[0] = 3;
        assert!(job.stage(&map).is_err());
        assert_eq!((map.colony.stock[0], map.objects.len()), (3, 1));
    }

    #[test]
    fn furniture_requires_every_input_in_storage() {
        let mut map = Map::blank(20);
        map.colony.stock[0] = 4;
        let job = Build {
            kind: "Bench".into(),
            row: vec![Object::at("Bench", 2, 2, 0)],
            level: None,
        };
        assert!(job.stage(&map).is_err());
        assert_eq!(map.colony.stock[0], 4);
        crate::town_harvest::product(&mut map, Vec3::ZERO, crate::inventory::STICK, 3, 0);
        crate::town_harvest::product(&mut map, Vec3::ZERO, crate::inventory::PLANK, 3, 0);
        assert!(job.stage(&map).is_err());
        crate::town_storage::store_sticks(&mut map, 2);
        let built = job.stage(&map).unwrap();
        assert_eq!(built.colony.stock[0], 1);
        assert_eq!(built.drops[0].loot.qty, 3);
        assert_eq!(built.drops[1].loot.qty, 3);
    }
}
