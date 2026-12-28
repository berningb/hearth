use super::*;
use crate::{
    editor::targets::Target,
    town_fauna::{self as fauna, life, wildlife},
};

pub(super) struct View {
    pub id: Target,
    horse: bool,
    pub name: String,
    pub died_at: Option<u32>,
    pub activity: &'static str,
    pub draft: Option<bool>,
    pub needs: Option<[f32; 3]>,
    pub bio: Vec<Line>,
    pub health: Vec<Line>,
    pub diagnosis: String,
}

fn title(s: &str) -> String {
    let mut letters = s.chars();
    letters.next().map_or_else(String::new, |first| {
        format!("{}{}", first.to_uppercase(), letters.as_str())
    })
}

fn hp(current: f32, max: f32) -> Line {
    Line::new("Health", format!("{current:.0}/{max:.0}")).bar(
        100. * current / max,
        if current < max { CORAL } else { MOSS },
    )
}

impl View {
    pub fn selected(t: &Town, edit: &Edit) -> Option<Self> {
        let id = t
            .selected
            .map(Target::Object)
            .or_else(|| edit.single_world())?;
        if id == Target::Fallen {
            return Some(Self::dead(id, edit.death.as_ref()?));
        }
        Self::for_target(&t.map, id)
    }

    fn dead(id: Target, d: &fauna::death::Death) -> Self {
        let name = title(&d.name);
        let mut bio = vec![];
        if d.herd.is_none() {
            bio.push(Line::new("Type", &name));
        }
        bio.push(Line::new("Life stage", &d.stage));
        bio.push(Line::new("Size", life::size_label(d.size)));
        if let Some((tamed, domestic, attack)) = d.herd {
            bio.push(Line::new(
                "Status",
                if tamed {
                    "Tamed"
                } else if domestic {
                    "Domestic"
                } else {
                    "Wild"
                },
            ));
            bio.push(Line::new("Attack", format!("{attack:.0}")));
        }
        if let Some(traits) = d.personality {
            let [people, temperament, rhythm] = traits.labels();
            bio.push(Line::new("People", people));
            bio.push(Line::new("Temperament", temperament));
            bio.push(Line::new("Routine", rhythm));
        }
        Self {
            id,
            horse: false,
            name,
            activity: d.cause.log(),
            died_at: Some(d.minute),
            draft: None,
            needs: Some(d.needs),
            bio,
            health: vec![hp(0., d.max_hp), Line::new("Status", "Dead")],
            diagnosis: d.cause.log().into(),
        }
    }

    fn for_target(m: &crate::town::Map, id: Target) -> Option<Self> {
        let mut v = Self {
            id,
            horse: false,
            name: String::new(),
            died_at: None,
            activity: "Idle",
            draft: None,
            needs: None,
            bio: vec![],
            health: vec![],
            diagnosis: String::new(),
        };
        match id {
            Target::Debris(i) => {
                let body = m.debris.get(i)?;
                if let Some(death) = body.death.as_deref() {
                    return Some(Self::dead(id, death));
                }
                v.name = title(body.carcass_name()?);
                v.activity = fauna::death::Cause::Unknown.log();
                v.bio.push(Line::new("Type", &v.name));
                v.health.push(Line::new("Status", "Dead"));
            }
            Target::Animal(i) => {
                let a = m.colony.fauna.animals.get(i)?;
                let max = life::hp(a);
                if a.wounds >= max {
                    return None;
                }
                v.horse = a.kind == fauna::Kind::Horse;
                v.name = format!("{:?}", a.kind);
                v.activity = a.activity();
                v.needs = Some(a.need_levels());
                v.bio.push(Line::new("Life stage", life::label(a)));
                v.bio
                    .push(Line::new("Size", life::size_label(life::scale(a))));
                v.bio.push(Line::new(
                    "Status",
                    if a.tamed {
                        "Tamed"
                    } else if a.kind.domestic() {
                        "Domestic"
                    } else {
                        "Wild"
                    },
                ));
                v.bio
                    .push(Line::new("Attack", format!("{:.0}", life::attack(a))));
                v.health.push(hp((max - a.wounds).ceil(), max));
                v.health.push(Line::new(
                    "Recovery",
                    if a.trauma.needs_rest() {
                        "Needs rest"
                    } else {
                        "Stable"
                    },
                ));
            }
            Target::Object(i) => {
                let o = m.objects.get(i)?;
                if o.dead() && !o.decor && o.person.is_none() && fauna::creature_kind(&o.kind) {
                    return Some(Self::dead(id, &fauna::death::Death::object(m, o)));
                }
                if o.dead() || o.decor || o.person.is_some() {
                    return None;
                }
                if o.kind == "Visitor" {
                    v.name = "Visitor".into();
                    return Some(v);
                }
                if !fauna::creature(o) {
                    return None;
                }
                let kind = o.kind.as_str();
                v.name = title(crate::town_ui::card_name(kind));
                v.bio.push(Line::new("Type", &v.name));
                if let Some(flight) = &o.flight {
                    v.bio.push(Line::new("Species", flight.species()));
                }
                let (stage, _, activity) = fauna::creatures::status(o);
                v.bio.push(Line::new("Life stage", stage));
                v.bio.push(Line::new(
                    "Size",
                    life::size_label(fauna::creatures::scale(o)),
                ));
                v.needs = Some(
                    o.animal_life
                        .as_ref()
                        .map_or([100.; 3], |l| l.need_levels()),
                );
                v.activity = activity;
                v.draft = wildlife::dog(o).then_some(o.dog_order.is_some());
                v.health.push(hp(o.hp() as f32, o.max_hp() as f32));
                v.health.push(Line::new(
                    "Mobility",
                    format!("{:.0}%", 100. * crate::town_health::animal_speed(o)),
                ));
                v.diagnosis = crate::town_health::inspect(o, None).unwrap_or_default();
            }
            Target::Catch(key, item) if !m.caught.contains(&key) => {
                let catch = crate::town_fish::Catch { key, item };
                v.name = title(catch.label().trim_start_matches("Catch "));
                v.activity = if fauna::creatures::aquatic_sleep(m, key) {
                    "Sleeping"
                } else {
                    "Swimming"
                };
                v.needs =
                    Some(fauna::creatures::aquatic(m, key).map_or([100.; 3], |l| l.need_levels()));
                v.bio.push(Line::new("Type", &v.name));
                if catch.rod_target() {
                    let s = catch.stats_at(m);
                    let stage = s.stage();
                    v.bio.push(Line::new(
                        "Life stage",
                        format!("{stage}  {} months", s.age_months),
                    ));
                    v.bio
                        .push(Line::new("Length", format!("{} cm", s.length_cm)));
                    v.bio.push(Line::new("Weight", format!("{} g", s.weight_g)));
                } else if let Some(l) = fauna::creatures::aquatic(m, key) {
                    v.bio.push(Line::new("Life stage", l.label()));
                    v.bio.push(Line::new("Size", life::size_label(l.scale())));
                }
            }
            _ => return None,
        }
        let personality = match id {
            Target::Animal(i) => m.colony.fauna.animals[i].personality,
            Target::Object(i) => m.objects[i]
                .animal_life
                .as_ref()
                .and_then(|life| life.personality),
            Target::Catch(key, _) => {
                fauna::creatures::aquatic(m, key).and_then(|life| life.personality)
            }
            _ => None,
        };
        if let Some(traits) = personality {
            let [people, temperament, rhythm] = traits.labels();
            v.bio.push(Line::new("People", people));
            v.bio.push(Line::new("Temperament", temperament));
            v.bio.push(Line::new("Routine", rhythm));
        }
        Some(v)
    }

    pub fn tab(&self, n: usize) -> bool {
        match n {
            0 | 3 => true,
            1 => self.horse,
            4 => self.needs.is_some(),
            5 => !self.health.is_empty(),
            _ => false,
        }
    }
}

#[test]
fn selected_death_survives_herd_compaction_and_carcass_reload() {
    use fauna::death::Cause;
    let mut t = Town {
        game_only: true,
        map: crate::town::Map::blank(24),
        ..default()
    };
    let mut edit = Edit::default();
    t.map.colony.minutes = 532.;
    for kind in [fauna::Kind::Horse, fauna::Kind::Deer, fauna::Kind::Chicken] {
        t.map
            .colony
            .fauna
            .animals
            .push(fauna::new_animal(kind, 0, Vec3::ZERO, 0., 0.));
    }
    edit.inspect_target(&mut t, Target::Animal(1));
    crate::town_harvest::fallen_from(&mut t.map, 0, Cause::Age);
    crate::town_harvest::fallen_from(&mut t.map, 0, Cause::BloodLoss);
    edit.sync_herd(&mut t.map.colony.fauna);
    let dead = View::selected(&t, &edit).unwrap();
    assert_eq!(dead.name, "Deer");
    assert_eq!(dead.activity, "Bled to death");
    assert_eq!(dead.died_at, Some(532));
    assert!(dead.tab(3) && dead.tab(4) && dead.tab(5));
    assert!(super::animal_action(&t.map, Some(dead.id), false).is_none());
    t.map.debris = serde_json::from_str(&serde_json::to_string(&t.map.debris).unwrap()).unwrap();
    edit.inspect_target(&mut t, Target::Debris(1));
    assert_eq!(View::selected(&t, &edit).unwrap().activity, dead.activity);
    edit.inspect_target(&mut t, Target::Animal(0));
    fauna::death::remove(&mut t.map, 0, Cause::Slaughter);
    edit.sync_herd(&mut t.map.colony.fauna);
    assert_eq!(View::selected(&t, &edit).unwrap().activity, "Slaughtered");
}

#[test]
fn living_selection_shows_only_supported_tabs_and_dog_orders() {
    use crate::town::{Map, Object};
    let mut t = Town {
        game_only: true,
        map: Map::blank(24),
        ..default()
    };
    let mut edit = Edit::default();
    for kind in [
        fauna::Kind::Horse,
        fauna::Kind::Chicken,
        fauna::Kind::Deer,
        fauna::Kind::Turkey,
    ] {
        let mut a = fauna::new_animal(kind, 0, Vec3::ZERO, 0., 0.);
        a.grazing = true;
        t.map.colony.fauna.animals = vec![a];
        t.dock = Dock::Animals;
        edit.inspect_target(&mut t, Target::Animal(0));
        assert!(t.dock == Dock::Closed);
        let v = View::selected(&t, &edit).unwrap();
        assert_eq!(v.activity, "Grazing");
        assert_eq!(v.needs, Some([75., 70., 100.]));
        assert!(v.tab(0) && v.tab(3) && v.tab(4) && v.tab(5));
        assert_eq!(v.tab(1), kind == fauna::Kind::Horse);
        assert!(!v.tab(2) && v.draft.is_none());
    }
    t.map.colony.fauna.animals.clear();
    assert!(View::selected(&t, &edit).is_none());
    let key = [2, 1, 0];
    edit.inspect_target(&mut t, Target::Catch(key, crate::inventory::PERCH));
    let fish = View::selected(&t, &edit).unwrap();
    assert_eq!(fish.name, "Perch");
    assert!(fish.tab(4) && !fish.tab(5) && fish.draft.is_none());
    t.map.caught.insert(key);
    assert!(View::selected(&t, &edit).is_none());
    for kind in [
        "Visitor",
        fauna::CAT,
        "Hare",
        fauna::SQUIRREL,
        "Workshop/Game/assets/dog",
    ] {
        t.map.objects = vec![Object::at(kind, 1, 1, 0)];
        edit.inspect_target(&mut t, Target::Object(0));
        let v = View::selected(&t, &edit).unwrap();
        let dog = kind.ends_with("/dog");
        assert_eq!(v.draft, dog.then_some(false));
        assert_eq!(wildlife::toggle_dog(&mut t.map.objects[0]), dog);
        if dog {
            assert_eq!(View::selected(&t, &edit).unwrap().draft, Some(true));
            let mut saved: Object =
                serde_json::from_str(&serde_json::to_string(&t.map.objects[0]).unwrap()).unwrap();
            assert_eq!(saved.dog_order, Some([1, 1]));
            assert!(wildlife::toggle_dog(&mut saved) && saved.dog_order.is_none());
        }
        t.map.objects[0].decor = true;
        assert!(View::selected(&t, &edit).is_none());
    }
    t.map.objects[0] = Object::at("Table", 1, 1, 0);
    assert!(View::selected(&t, &edit).is_none());
}
