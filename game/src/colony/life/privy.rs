use super::*;
use crate::pose::ramp;
use std::f32::consts::{FRAC_PI_2, PI};

pub(super) const DURATION: f32 = 5.6;

/// The nearest finished privy determines the smell. Distance includes storey height.
pub(crate) fn privy_odor(m: &Map, position: Vec3) -> f32 {
    m.objects
        .iter()
        .filter(|o| o.kind == "Outhouse" && o.build_step.is_none() && o.work_order.is_none())
        .map(|o| {
            let center = o.center().with_y(m.base(o));
            (1. - center.distance(position) / 4.).max(0.)
        })
        .fold(0., f32::max)
}

#[test]
fn privy_smell_fades_without_stacking_and_follows_relocation() {
    let mut m = Map::blank(32);
    let o = Object::at("Outhouse", 0, 0, 0);
    let at = o.center().with_y(m.base(&o));
    m.objects.push(o);
    assert_eq!(privy_odor(&m, at + Vec3::X * 2.), 0.5);
    assert_eq!(privy_odor(&m, at + Vec3::X * 4.), 0.);
    m.objects.push(Object::at("Outhouse", 4, 0, 0));
    assert_eq!(privy_odor(&m, at + Vec3::X * 2.), 0.5);
    m.objects[0].x = -6;
    assert_eq!(privy_odor(&m, at), 0.);
}

fn fixture(m: &Map, at: IVec2) -> Option<&Object> {
    m.objects
        .iter()
        .find(|o| o.pos() == at && o.kind == "Outhouse")
}

pub(super) fn entrance(m: &Map, at: IVec2) -> Option<IVec2> {
    let o = fixture(m, at)?;
    let dir = [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X][o.yaw.rem_euclid(4) as usize];
    let front = tile(o.center()) + dir;
    m.inside(front).then_some(front)
}

pub(super) fn in_front(m: &Map, pos: Vec3, at: IVec2) -> bool {
    entrance(m, at) == Some(tile(pos)) && within_reach(m, pos, at) && needs::toilet_at(m, at)
}

pub(super) fn occupied(m: &Map, at: IVec2, except: Option<usize>) -> bool {
    m.objects.iter().enumerate().any(|(i, o)| {
        Some(i) != except
            && o.person.as_ref().and_then(|p| p.job()) == Some(Job { action: Privy, at })
    })
}

pub(super) fn ready(m: &Map, index: usize, pos: Vec3, at: IVec2) -> bool {
    in_front(m, pos, at)
        && !occupied(m, at, Some(index))
        && !fauna::mounted(m, index)
        && !fauna::cart_seated(m, index)
}

// Mirror the threshold crossing on departure. The exterior navigation anchor
// stays walkable on cancellation and when transient jobs are cleared on load.
fn door(t: f32) -> f32 {
    let u = t.min(DURATION - t);
    ramp(0.24, 0.68, u) * (1. - ramp(1.43, 1.84, u))
}

pub(crate) fn privy_door(m: &Map, at: IVec2) -> f32 {
    m.objects
        .iter()
        .filter_map(|o| o.person.as_deref())
        .find(|p| p.privy_at() == Some(at))
        .map_or(0., |p| door(p.visit_time()))
}

pub(crate) struct Visit {
    pub root: Transform,
    pub sit: f32,
    pub pace: f32,
    pub stride: f32,
    pub reach: f32,
    pub swivel: f32,
}

impl Person {
    pub(super) fn privy_at(&self) -> Option<IVec2> {
        self.job()
            .filter(|j| j.action == Privy && self.path.is_empty())
            .map(|j| j.at)
    }

    fn visit_time(&self) -> f32 {
        self.actions.front().unwrap().fraction() * DURATION
    }

    pub(crate) fn visit(&self, m: &Map) -> Option<Visit> {
        let o = fixture(m, self.privy_at()?)?;
        let t = self.visit_time();
        let u = t.min(DURATION - t);
        let yaw = o.yaw as f32 * FRAC_PI_2;
        let rot = Quat::from_rotation_y(yaw);
        let base = o.center() + Vec3::Y * m.base(o);
        let aside = self
            .position
            .lerp(base + rot * vec3(0.32, 0., 1.16), ramp(0., 0.38, u));
        let step = ramp(0.61, 1.44, u);
        let sit = ramp(1.83, 2.18, u);
        let threshold = base + Vec3::Y * 0.123;
        let mut pos = aside.lerp(threshold, step);
        // Clear the swinging panel, then square up before crossing the jamb.
        let lateral = (aside - base).dot(rot * Vec3::X);
        pos -= rot * Vec3::X * lateral * (1. - step) * ramp(0.64, 0.98, u);
        pos += rot * vec3(0., 0., -0.206) * sit;
        pos.y += (0.487 - 0.123 - 0.62) * sit;
        let turn = if t < DURATION * 0.5 {
            PI * (1. - ramp(1.31, 1.76, t))
        } else {
            -PI * (1. - ramp(0.48, 0.83, u)) * ramp(0., 0.24, u)
        };
        let pace = ramp(0.54, 0.83, u) * (1. - ramp(1.28, 1.56, u));
        Some(Visit {
            root: Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw + turn)),
            sit,
            swivel: turn.sin(),
            pace,
            stride: if t < DURATION * 0.5 { step } else { 2. - step },
            reach: ramp(0.06, 0.26, u) * (1. - ramp(0.48, 0.76, u))
                + ramp(1.66, 1.78, u) * (1. - ramp(1.79, 1.95, u)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privy_visit_excludes_other_workers_and_finishes_outside() {
        let mut t = Town {
            map: Map::blank(24),
            ..default()
        };
        t.map.colony.minutes = 720.;
        t.map.objects.push(Object::at("Outhouse", 0, 0, 0));
        for x in [0, 2] {
            let mut o = Object::at("Villager", x, 1, 0);
            let mut p = Person::new(&t.map, &o, 0);
            p.needs.bladder = 1.;
            o.person = Some(Box::new(p));
            t.map.objects.push(o);
        }
        let mut routes = Routes::default();
        let mut edit = Edit::default();
        simulate(&mut t, &mut edit, &mut routes, 0.1);
        let at = IVec2::ZERO;
        assert_eq!(
            t.map.objects[1].person.as_ref().unwrap().privy_at(),
            Some(at)
        );
        assert_ne!(request(&mut t.map, 2, Privy), Privy.label());
        for _ in 0..26 {
            simulate(&mut t, &mut edit, &mut routes, 0.1);
        }
        let p = t.map.objects[1].person.as_ref().unwrap();
        assert_eq!(p.visit(&t.map).unwrap().sit, 1.);
        assert!(p.needs.bladder < 2.);
        for _ in 0..30 {
            simulate(&mut t, &mut edit, &mut routes, 0.1);
        }
        let p = t.map.objects[1].person.as_ref().unwrap();
        assert!(p.visit(&t.map).is_none() && p.needs.bladder > 99.);
        assert!(in_front(&t.map, p.position, at));
    }

    #[test]
    fn privy_route_door_seat_and_exit_follow_all_four_facings() {
        for yaw in 0..4 {
            let mut m = Map::blank(20);
            let at = IVec2::ZERO;
            m.objects.push(Object::at("Outhouse", 0, 0, yaw));
            let mut person = Object::at("Villager", -3, 0, 0);
            let mut p = Person::new(&m, &person, 0);
            let mut routes = Routes::default();
            routes.rebuild(&m, 1);
            let job = Job { action: Privy, at };
            let path = routes.find(&m, p.position, job).unwrap();
            p.position = path.back().unwrap().dest;
            let front = p.position;
            assert!(in_front(&m, front, at));
            p.assign(job);
            person.person = Some(Box::new(p));
            m.objects.push(person);
            assert!(occupied(&m, at, None));
            let mut last = 0.;
            for (time, open) in [(0., 0.), (0.9, 1.), (2.5, 0.), (4.7, 1.), (5.59, 0.)] {
                m.objects[1]
                    .person
                    .as_mut()
                    .unwrap()
                    .actions
                    .advance(time - last);
                last = time;
                let v = m.objects[1].person.as_ref().unwrap().visit(&m).unwrap();
                assert_eq!(privy_door(&m, at), open);
                if time == 2.5 {
                    assert_eq!(v.sit, 1.);
                    let hip = v.root.transform_point(Vec3::Y * 0.62);
                    let expected = m.objects[0].center()
                        + Vec3::Y * (m.base(&m.objects[0]) + 0.487)
                        - Quat::from_rotation_y(yaw as f32 * FRAC_PI_2) * Vec3::Z * 0.206;
                    assert!(hip.distance(expected) < 0.001);
                } else if open == 0. {
                    assert!(v.root.translation.distance(front) < 0.01);
                }
            }
            m.objects[1].person.as_mut().unwrap().cancel();
            assert!(!occupied(&m, at, None));
            let entry = tile(front);
            m.objects.push(Object::at("Cabinet", entry.x, entry.y, 0));
            routes.rebuild(&m, 2);
            assert!(routes.find(&m, front, job).is_none());
        }
    }
}
