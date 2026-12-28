use super::{Command, Entry, Map, Object, lighting, tile};
use crate::inventory::TORCH;
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Target {
    pub base: Vec3,
    pub normal: Vec3,
    pub approach: IVec2,
}

fn faces(m: &Map, o: &Object) -> Option<[Target; 2]> {
    if o.kind != "Wall" || o.build_step.is_some() || !m.inside(o.pos()) {
        return None;
    }
    let frame = m.frame(o);
    let axis = [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X][o.yaw.rem_euclid(4) as usize];
    let dir = frame.rotation * vec3(axis.x, 0., axis.y);
    let center = frame.transform_point(o.center().with_y(m.base(o) + 0.85)) + dir * 0.5;
    Some([dir, -dir].map(|normal| Target {
        base: center + normal * 0.12,
        normal,
        approach: tile(center + normal * 0.5),
    }))
}

fn ground(m: &Map, at: IVec2) -> Option<Target> {
    if !m.inside(at) || m.water_depth(at) > 0 {
        return None;
    }
    let base = vec3(
        at.x as f32 + 0.5,
        m.tile(at.x, at.y).height as f32 * 0.25,
        at.y as f32 + 0.5,
    );
    Some(Target {
        base,
        normal: Vec3::ZERO,
        approach: at,
    })
}

pub(crate) fn supported(m: &Map, base: Vec3, normal: Vec3) -> bool {
    if normal == Vec3::ZERO {
        return ground(m, tile(base)).is_some();
    }
    m.objects
        .iter()
        .filter_map(|o| faces(m, o))
        .flatten()
        .any(|face| face.normal.dot(normal) > 0.99 && face.base.distance_squared(base) < 0.001)
}

fn vacant(m: &Map, t: Target) -> bool {
    m.inside(t.approach)
        && !crate::settlement::forbidden(m, t.approach.to_array())
        && !m.drops.iter().any(|d| {
            d.loot.item == TORCH
                && d.embedded.is_some()
                && Vec3::from_array(d.at).distance_squared(t.base) < 0.04
        })
}

fn entry(t: Target) -> Entry {
    let label = if t.normal == Vec3::ZERO {
        "Place torch on ground"
    } else if t.normal.x > 0.5 {
        "Mount torch on east face"
    } else if t.normal.x < -0.5 {
        "Mount torch on west face"
    } else if t.normal.z > 0. {
        "Mount torch on south face"
    } else {
        "Mount torch on north face"
    };
    Entry::new(Command::PlaceTorch(t), label)
}

pub(super) fn options(m: &Map, actor: usize, wall: Option<&Object>, cell: [i32; 2]) -> Vec<Entry> {
    let Some(p) = m.objects.get(actor).and_then(|o| o.person.as_deref()) else {
        return vec![];
    };
    if p.drafted || p.controlled || !lighting::carried(p) {
        return vec![];
    }
    if let Some(o) = wall {
        let Some(mut pair) = faces(m, o) else {
            return vec![];
        };
        pair.sort_by(|a, b| {
            p.position
                .distance_squared(a.base)
                .total_cmp(&p.position.distance_squared(b.base))
        });
        return pair
            .into_iter()
            .filter(|&t| vacant(m, t))
            .map(entry)
            .collect();
    }
    let at = IVec2::from_array(cell);
    let mut rows: Vec<_> = ground(m, at)
        .into_iter()
        .chain(
            m.objects
                .iter()
                .filter_map(|o| faces(m, o))
                .flatten()
                .filter(|t| t.approach == at),
        )
        .filter(|&t| vacant(m, t))
        .map(entry)
        .collect();
    if !rows.is_empty() {
        rows.insert(0, Entry::new(Command::WalkHere, "Walk here"));
    }
    rows
}

pub(crate) fn finish(m: &mut Map, p: &mut crate::town_colony::Person) {
    let Some(t) = p.torch_target.take() else {
        return;
    };
    if tile(p.position) != t.approach
        || p.position.distance(t.base) > 1.55
        || !vacant(m, t)
        || !supported(m, t.base, t.normal)
        || t.normal == Vec3::ZERO && ground(m, t.approach) != Some(t)
    {
        return;
    }
    let Some(loot) = lighting::take(p) else {
        return;
    };
    m.drops.push(crate::town_pack::Drop {
        loot,
        at: t.base.to_array(),
        embedded: Some([t.normal.x, 0., t.normal.z, 0.]),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Fighter,
        town_colony::{
            Person,
            context::{self, Target as Click},
        },
    };

    #[test]
    fn torch_command_rechecks_wall_and_consumes_only_on_arrival() {
        let mut m = Map::blank(24);
        let mut worker = Object::at("Villager", -2, 0, 0);
        let mut p = Person::new(&m, &worker, 0);
        // Use the same hand slot as automatic night work. Placement does
        // not require the villager to have a free pocket.
        let mut f = Fighter::new(0.);
        p.equipment.apply(&mut f);
        f.bag[crate::inventory::HAND] = Some(TORCH);
        f.set_wear(crate::inventory::HAND, 0);
        p.equipment.sync(&f);
        assert!(lighting::carried(&p));
        worker.person = Some(Box::new(p));
        m.objects.push(worker);
        m.objects.push(Object::at("Wall", 0, 0, 0));
        let click = Click::Object(1);
        let cmd = context::options(&m, 0, click)
            .unwrap()
            .1
            .into_iter()
            .find(|e| matches!(e.command, Command::PlaceTorch(_)))
            .unwrap()
            .command;
        context::issue(&mut m, 0, click, cmd).unwrap();
        let mut actor = m.objects[0].person.take().unwrap();
        let target = actor.torch_target.unwrap();
        actor.position = target.approach.as_vec2().extend(0.).xzy() + vec3(0.5, 0., 0.5);
        let wall = m.objects.pop().unwrap();
        finish(&mut m, &mut actor);
        assert!(lighting::carried(&actor) && m.drops.is_empty());
        actor.cancel();
        m.objects[0].person = Some(actor);
        assert!(context::issue(&mut m, 0, click, cmd).is_err());
        m.objects.push(wall);
        context::issue(&mut m, 0, click, cmd).unwrap();
        let mut actor = m.objects[0].person.take().unwrap();
        finish(&mut m, &mut actor);
        assert!(!lighting::carried(&actor));
        assert_eq!(m.drops.len(), 1);
        lighting::check_support(&mut m);
        assert!(m.drops[0].embedded.is_some());
        m.objects.pop();
        lighting::check_support(&mut m);
        assert!(m.drops[0].embedded.is_none());
    }
}
