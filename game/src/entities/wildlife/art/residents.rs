use super::*;
use crate::vault::Live;

#[derive(serde::Deserialize)]
struct Clip {
    period: f32,
    frames: HashMap<String, Vec<[f32; 10]>>,
}
#[derive(serde::Deserialize)]
pub(super) struct Pair {
    idle: Clip,
    travel: Clip,
    sleep: Option<Clip>,
    swim: Option<Clip>,
    jump: Option<Clip>,
    #[serde(default)]
    strike: Option<Clip>,
    #[serde(default)]
    hit: Option<Clip>,
    #[serde(default)]
    collapse: Option<Clip>,
    family: String,
}

pub(super) static TRACKS: Live<HashMap<String, Pair>> = Live::new(|| {
    let mut result = HashMap::new();
    if let Some(root) = crate::workshop::library_root() {
        for kind in crate::town_fauna::wildlife::BODIES.snapshot().keys() {
            let stem = kind.rsplit('/').next().unwrap();
            let Some(data) = crate::workshop::read_local(
                &root.join("Game/motion").join(format!("{stem}.json")),
                16 * 1024 * 1024,
            ) else {
                continue;
            };
            if let Ok(pair) = serde_json::from_slice::<Pair>(&data)
                && [
                    Some(&pair.idle),
                    Some(&pair.travel),
                    pair.sleep.as_ref(),
                    pair.swim.as_ref(),
                    pair.jump.as_ref(),
                    pair.strike.as_ref(),
                    pair.hit.as_ref(),
                    pair.collapse.as_ref(),
                ]
                .into_iter()
                .flatten()
                .all(Clip::valid)
            {
                result.insert(kind.to_owned(), pair);
            }
        }
    }
    result
});
fn frame(a: &[f32; 10]) -> Transform {
    Transform {
        translation: vec3(a[0], a[1], a[2]),
        rotation: Quat::from_xyzw(a[3], a[4], a[5], a[6]).normalize(),
        scale: vec3(a[7], a[8], a[9]),
    }
}
impl Clip {
    fn valid(&self) -> bool {
        self.period.is_finite()
            && self.period > 0.
            && self.frames.values().flatten().all(|row| {
                row.iter().all(|x| x.is_finite() && x.abs() < 1000.)
                    && row[3..7].iter().map(|x| x * x).sum::<f32>() > f32::EPSILON
            })
    }

    fn sample(&self, k: &str, phase: f32) -> Option<Transform> {
        let v = self.frames.get(k)?;
        if v.len() < 2 || !phase.is_finite() {
            return None;
        }
        let at = phase.rem_euclid(1.) * (v.len() - 1) as f32;
        let i = (at as usize).min(v.len() - 2);
        let (a, b, t) = (frame(&v[i]), frame(&v[i + 1]), at - i as f32);
        Some(Transform {
            translation: a.translation.lerp(b.translation, t),
            rotation: a.rotation.slerp(b.rotation, t),
            scale: a.scale.lerp(b.scale, t),
        })
    }
}
#[derive(Component)]
pub(super) struct Resident {
    pub kind: String,
    pub key: town_health::Key,
    pub pieces: Vec<(Entity, String, Transform)>,
}
pub(super) fn animate(
    town: &Town,
    t: f32,
    actors: &Query<(Entity, &Resident)>,
    transforms: &mut Query<&mut Transform>,
) {
    for (root, a) in actors {
        let Some(o) = town
            .map
            .objects
            .iter()
            .find(|o| o.kind == a.kind && town_health::key(o) == a.key)
        else {
            continue;
        };
        let Some(h) = &o.hop else { continue };
        let asleep = crate::town_fauna::sleeping(o);
        if let Ok(mut x) = transforms.get_mut(root) {
            x.translation = h.position;
            x.rotation = Quat::from_rotation_y(h.heading);
            let authored = TRACKS
                .snapshot()
                .get(&o.kind)
                .is_some_and(|p| p.sleep.is_some());
            let height = if asleep && !authored {
                0.72 + 0.015 * (t * 3.).sin()
            } else {
                1.
            };
            let size = crate::town_fauna::creatures::scale(o);
            let posture = x.scale.y / x.scale.x.max(0.001);
            x.scale = Vec3::splat(size);
            x.scale.y *= posture + (height - posture) * 0.16;
        }
        let tracks = TRACKS.snapshot();
        let Some(pair) = tracks.get(&o.kind) else {
            continue;
        };
        let (clip, phase) = if o.dead()
            && let Some(c) = &pair.collapse
        {
            (c, 0.999)
        } else if h.hit > 0.
            && let Some(c) = &pair.hit
        {
            (c, (1. - h.hit / c.period).clamp(0., 0.999))
        } else if h.strike > 0.
            && let Some(c) = &pair.strike
        {
            (c, (1. - h.strike / c.period).clamp(0., 0.999))
        } else if asleep {
            let rest = pair.sleep.as_ref().unwrap_or(&pair.idle);
            (
                rest,
                t / rest.period * if pair.sleep.is_some() { 1. } else { 0.16 },
            )
        } else if h.swimming
            && let Some(c) = &pair.swim
        {
            (c, t / c.period)
        } else if h.air
            && let Some(c) = &pair.jump
        {
            (c, h.phase)
        } else if h.phase > 0. {
            (&pair.travel, h.phase)
        } else {
            (&pair.idle, t / pair.idle.period)
        };
        let mut pose: HashMap<_, _> = clip
            .frames
            .keys()
            .filter_map(|k| clip.sample(k, phase).map(|tr| (k, tr)))
            .collect();
        // Scene owns gravity. Remove preview-only vertical lift before composing world motion.
        if h.phase > 0. && pair.family == "slime" {
            if let Some(x) = pose.values_mut().next() {
                x.translation.y = 0.;
            }
        } else if h.air && pair.jump.is_some() {
            let u = ((h.phase - 0.2) / 0.58).clamp(0., 1.);
            let rise = crate::town_fauna::wildlife::BODIES.snapshot()[&o.kind].height
                * 0.34
                * 4.
                * u
                * (1. - u);
            for x in pose.values_mut() {
                x.translation.y -= rise;
            }
        }
        for (e, k, rest) in &a.pieces {
            if let Some(x) = pose.get(k)
                && let Ok(mut tr) = transforms.get_mut(*e)
            {
                *tr = x.mul_transform(*rest);
            }
        }
    }
}
#[cfg(test)]
#[test]
fn installed_residents_have_finite_moving_rigs() {
    for (kind, body) in crate::town_fauna::wildlife::BODIES.snapshot().iter() {
        if body.family == "generic" {
            assert!(
                body.height.is_finite() && body.height > 0. && body.half.iter().all(|v| *v > 0.)
            );
            continue;
        }
        let pair = &TRACKS.snapshot()[kind];
        let stem = kind.rsplit('/').next().unwrap();
        let data = crate::workshop::vault_model(&format!("{stem}.glb")).unwrap();
        let doc = gltf::Gltf::from_slice(&data).unwrap();
        for c in [&pair.idle, &pair.travel] {
            let mut moved = false;
            for n in doc.nodes() {
                let k = n.name().unwrap().split('_').nth(1).unwrap();
                let start = c.sample(k, 0.).unwrap();
                for i in 1..=32 {
                    let tr = c.sample(k, i as f32 / 32.).unwrap();
                    assert!(
                        tr.translation.is_finite()
                            && tr.rotation.is_finite()
                            && tr.scale.is_finite()
                    );
                    moved |= tr != start;
                }
            }
            assert!(moved, "{kind}");
        }
    }
}
