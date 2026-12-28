//! Sample live poses without touching the player's world.
use super::*;
use crate::town_fauna as fauna;
use serde_json::{Value, json};

pub(crate) fn clips() -> Value {
    let mut out = json!({});
    for (name, kind) in [
        ("courser", Kind::Horse),
        ("stag", Kind::Deer),
        ("hen", Kind::Chicken),
        ("gobbler", Kind::Turkey),
    ] {
        let bird = matches!(kind, Kind::Chicken | Kind::Turkey);
        for action in [
            "Standing", "Walk", "Run", "Graze", "Rest", "Swim", "Collapse", "Jump", "Trot",
        ] {
            if matches!(action, "Jump" | "Trot") && kind != Kind::Horse {
                continue;
            }
            let mut m = crate::town::Map::blank(48);
            m.objects.push(crate::town::Object::at("Villager", 0, 0, 0));
            fauna::tick(&mut m, 0.1);
            if action == "Jump" {
                m.colony.fauna.animals[0].saddle_wear = Some(0);
                fauna::mount(&mut m, 0, 0, false);
                fauna::mounted_jump(&mut m);
            }
            let mut a = m.colony.fauna.animals[0].clone();
            a.kind = kind;
            a.grazing = false;
            a.resting = false;
            a.swimming = action == "Swim";
            a.pace = match action {
                "Walk" => 1.3,
                "Trot" => 3.,
                "Run" => {
                    if kind == Kind::Horse {
                        7.
                    } else {
                        3.
                    }
                }
                "Swim" => 1.,
                _ => 0.,
            };
            let blend = Blend {
                grazing: (action == "Graze") as u8 as f32,
                resting: (action == "Rest") as u8 as f32,
            };
            let mut fall = Fall::new(&a);
            let period = match action {
                "Jump" => 1.1,
                "Collapse" => duration(kind),
                "Swim" => 2. / 1.55,
                _ if a.pace > 0. => {
                    size(kind)
                        * if bird {
                            0.40
                        } else if kind == Kind::Horse {
                            horse_stride(a.pace)
                        } else {
                            STRIDE
                        }
                        / a.pace
                }
                _ => 3.,
            };
            let mut frames = vec![];
            for i in 0..=66 {
                let u = i as f32 / 66.;
                let t = u * period;
                a.distance = u * size(kind) * if bird { 0.4 } else { STRIDE };
                if a.pace == 0. {
                    a.distance = 0.;
                }
                let mut root = Transform::IDENTITY;
                if action == "Jump" {
                    a = m.colony.fauna.animals[0].clone();
                    root.translation.y = a.clearance;
                    fauna::ride(&mut m, Vec3::ZERO, false, 1. / 60.);
                }
                let joints = if action == "Collapse" {
                    fall.elapsed = t;
                    let (r, j) = collapse(kind, 0, Some(&fall));
                    root = r;
                    j
                } else {
                    pose(&a, t, &blend)
                };
                frames.push(json!({"j":joints.map(|p|root.mul_transform(p).compute_matrix().to_cols_array()),
                    "seat":(saddle(&a)+root.translation).to_array(),"lean":flight(&a)}));
            }
            let label = if action == "Run" && kind == Kind::Horse {
                "Gallop"
            } else if action == "Graze" && bird {
                "Peck"
            } else {
                action
            };
            out[name][label] = json!({"period":period,"frames":frames});
        }
    }
    out["eel_swim"] = serde_json::from_str(include_str!("../../../assets/models/fishing/catches/eel/animation/eel-swim.json")).unwrap();
    out
}
