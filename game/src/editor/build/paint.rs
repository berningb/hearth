use super::*;

#[derive(Debug, PartialEq, Clone)]
pub(super) enum Target {
    Wall(usize, usize, Vec<IVec2>),
    Roof(usize, Vec<IVec2>),
    Prop(usize),
    Bucket(Vec<usize>),
    Ground(Vec<IVec2>),
}

pub(super) fn command(t: &mut Town, cmd: &str) -> bool {
    let Some((key, value)) = cmd.split_once(' ') else {
        return false;
    };
    let Ok(n) = value.parse::<usize>() else {
        return false;
    };
    match key {
        "PaintTarget" if n <= 5 => t.paint_target = n,
        "PaintColor" if n < COLORS.len() => t.palette = n,
        "PaintFinish" => t.paint_finish = (n < 12).then_some(n),
        _ => return false,
    }
    true
}

fn roof_cells(m: &Map, o: &Object, p: IVec2, width: i32, whole: bool) -> Vec<IVec2> {
    let Some((a, size, _)) = town_buildings::roof_regions(m, o)
        .into_iter()
        .find(|(a, s, _)| p.cmpge(*a).all() && p.cmplt(*a + *s).all())
    else {
        return vec![];
    };
    let (lo, span) = if whole {
        (a, size)
    } else {
        let span = size.min(IVec2::splat(width));
        ((p - span / 2).clamp(a, a + size - span), span)
    };
    (0..span.y)
        .flat_map(|z| (0..span.x).map(move |x| lo + ivec2(x, z)))
        .collect()
}

pub(super) fn target(
    t: &Town,
    p: IVec2,
    hit: Option<(usize, Vec3)>,
    shift: bool,
    sample: bool,
) -> Option<Target> {
    let mode = if sample { 0 } else { t.paint_target };
    let width = if sample { 1 } else { t.brush };
    let m = &t.map;
    if mode == 5 || (mode == 0 && hit.is_none()) {
        return m
            .inside(p)
            .then(|| Target::Ground(brush_cells(m, p, width)));
    }
    let (index, at) = hit?;
    let src = &m.objects[index];
    let parent = || {
        m.objects.iter().position(|a| {
            home(a) && a.group == src.group && a.level == src.level && a.contains(src.pos())
        })
    };
    if mode == 4 && !shift {
        let id = if home(src) { index } else { parent()? };
        let b = &m.objects[id];
        return Some(Target::Bucket(
            m.objects
                .iter()
                .enumerate()
                .filter_map(|(i, a)| {
                    (i == id || (home(a) && b.group != 0 && a.group == b.group)).then_some(i)
                })
                .collect(),
        ));
    }
    let attached = fixture(&src.kind) && src.group != 0;
    if !home(src) && !attached {
        return matches!(mode, 0 | 3).then_some(Target::Prop(index));
    }
    let i = if attached { parent()? } else { index };
    let o = &m.objects[i];
    let q = if attached { src.pos() } else { tile_at(o, at) };
    if !attached && horizontal_hit(m, o, t.cut, at.y) && o.level < t.cut {
        if !matches!(mode, 0 | 2) {
            return None;
        }
        let cells = roof_cells(m, o, q, width, shift && !sample);
        return (!cells.is_empty()).then_some(Target::Roof(i, cells));
    }
    if !matches!(mode, 0 | 1 | 4) {
        return None;
    }
    let side = if attached {
        src.yaw.rem_euclid(4) as usize
    } else {
        wall_side(o, q, at)
    };
    if o.contains(q + DIRS[side]) {
        return None;
    }
    let cells = run(o, q, side, if shift && !sample { i32::MAX } else { width });
    Some(Target::Wall(i, side, cells))
}

impl Target {
    pub(super) fn sample(&self, t: &mut Town) {
        let objects = &t.map.objects;
        let (mode, color, finish) = match self {
            Self::Wall(i, k, qs) => (
                1,
                objects[*i].wall_at(qs[0], *k),
                Some(objects[*i].wall_finish(qs[0], *k)),
            ),
            Self::Roof(i, qs) => (2, objects[*i].roof_color(qs[0]), None),
            Self::Prop(i) => (3, objects[*i].color, None),
            Self::Ground(qs) => (5, t.map.tile(qs[0].x, qs[0].y).tint, None),
            Self::Bucket(_) => return,
        };
        t.paint_target = mode;
        t.palette = color % COLORS.len();
        t.paint_finish = finish;
        t.notice = if t.palette == 0 {
            "Sampled default finish".into()
        } else {
            format!("Sampled #{:06X}", COLORS[t.palette])
        };
    }

    pub(super) fn apply(&self, t: &mut Town) {
        let color = t.palette;
        match self {
            Self::Wall(i, k, qs) => {
                let o = &mut t.map.objects[*i];
                for &p in qs {
                    let q = (p - o.pos()).to_array();
                    o.walls.retain(|v| v.0 != q || v.1 != *k);
                    if color != o.color {
                        o.walls.push((q, *k, color));
                    }
                    if let Some(f) = t.paint_finish {
                        o.wall_finishes.retain(|v| v.0 != q || v.1 != *k);
                        if f != o.finish {
                            o.wall_finishes.push((q, *k, f));
                        }
                    }
                }
            }
            Self::Roof(i, qs) => {
                let o = &mut t.map.objects[*i];
                for &p in qs {
                    let q = (p - o.pos()).to_array();
                    o.roof_colors.retain(|v| v.0 != q);
                    if color != o.color {
                        o.roof_colors.push((q, color));
                    }
                }
            }
            Self::Bucket(ids) => {
                for &i in ids {
                    let o = &mut t.map.objects[i];
                    o.color = color;
                    o.walls.clear();
                    o.roof_colors.clear();
                    if let Some(f) = t.paint_finish {
                        o.finish = f;
                        o.wall_finishes.clear();
                    }
                }
            }
            Self::Prop(i) => t.map.objects[*i].color = color,
            Self::Ground(qs) => {
                for &q in qs {
                    t.map.cell(q).tint = color;
                }
            }
        }
    }

    pub(super) fn preview(&self, t: &Town, lines: &mut Gizmos<SelectionLines>, color: Color) {
        let m = &t.map;
        let mut highlight = |i: usize| {
            let o = &m.objects[i];
            let (lo, hi) = bounds(m, o, t.cut);
            framed(lines, m.frame(o), lo, hi, color);
        };
        match self {
            Self::Bucket(ids) => {
                for &i in ids {
                    highlight(i);
                }
            }
            Self::Prop(i) => highlight(*i),
            Self::Wall(i, k, qs) => {
                let o = &m.objects[*i];
                let d = DIRS[*k].as_vec2();
                let half = Vec2::splat(0.5) - d.abs() * 0.45;
                for q in qs {
                    let v = q.as_vec2() + Vec2::splat(0.5) + d * 0.5;
                    let y = m.base(o);
                    framed(
                        lines,
                        m.frame(o),
                        vec3(v.x - half.x, y, v.y - half.y),
                        vec3(v.x + half.x, y + LEVEL, v.y + half.y),
                        color,
                    );
                }
            }
            Self::Ground(qs) | Self::Roof(_, qs) => {
                for q in qs {
                    let (frame, y) = if let Self::Roof(i, _) = self {
                        let o = &m.objects[*i];
                        (m.frame(o), m.base(o) + LEVEL + 0.13)
                    } else {
                        (
                            Transform::IDENTITY,
                            m.tile(q.x, q.y).height as f32 * 0.25 + 0.04,
                        )
                    };
                    let lo = vec3(q.x as f32, y, q.y as f32);
                    framed(lines, frame, lo, lo + vec3(1., 0.025, 1.), color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_bucket_stops_at_one_wall_and_sampling_restores_its_finish() {
        let mut t = Town {
            map: Map::blank(16),
            paint_target: 4,
            paint_finish: Some(6),
            palette: 2,
            cut: 99,
            brush: 1,
            ..default()
        };
        let mut house = Object::at("Cottage", 0, 0, 0);
        house.group = 7;
        t.map.objects.push(house.clone());
        house.level = 1;
        t.map.objects.push(house);
        let hit = Some((0, vec3(2.5, 1., 4.)));
        target(&t, IVec2::ZERO, hit, true, false)
            .unwrap()
            .apply(&mut t);
        assert_eq!(t.map.objects[0].walls.len(), 5);
        assert!(t.map.objects[1].walls.is_empty());
        t.paint_finish = None;
        t.palette = 0;
        target(&t, IVec2::ZERO, hit, false, true)
            .unwrap()
            .sample(&mut t);
        assert_eq!((t.paint_target, t.palette, t.paint_finish), (1, 2, Some(6)));
        t.paint_target = 4;
        target(&t, IVec2::ZERO, hit, false, false)
            .unwrap()
            .apply(&mut t);
        assert!(t.map.objects.iter().all(|o| o.walls.is_empty()
            && o.wall_finishes.is_empty()
            && o.color == 2
            && o.finish == 6));
    }

    #[test]
    fn roof_brush_keeps_width_at_edges_and_ignores_old_paint() {
        let map = Map::blank(16);
        let mut house = Object::at("Cottage", 0, 0, 0);
        house.roof = 1;
        house.roof_colors.push(([1, 1], 3));
        assert_eq!(roof_cells(&map, &house, IVec2::ZERO, 3, false).len(), 9);
        assert_eq!(roof_cells(&map, &house, IVec2::ONE, 1, true).len(), 20);
    }
}
