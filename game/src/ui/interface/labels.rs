use super::*;
use crate::town_fish::river::Find;

#[derive(Component)]
pub(crate) struct Nameplate;

const ROW: f32 = 21.;

fn caption(name: &str, count: u16) -> String {
    if count > 1 {
        format!("{name} x{count}")
    } else {
        name.to_owned()
    }
}

// Reserve the nearest free line above the item, spilling below near the top edge.
fn reserve(at: Vec2, screen: Vec2, width: f32, used: &mut Vec<Rect>) -> Option<Rect> {
    let left = (at.x - width * 0.5).clamp(0., (screen.x - width).max(0.));
    for row in 0..=(screen.y / ROW) as usize {
        for y in [
            at.y - 7. - ROW * (row + 1) as f32,
            at.y + 7. + ROW * row as f32,
        ] {
            if y < 0. || y + ROW > screen.y {
                continue;
            }
            let r = Rect::new(left, y, left + width, y + ROW);
            if used.iter().all(|b| {
                b.max.x <= left || b.min.x >= r.max.x || b.max.y <= y || b.min.y >= r.max.y
            }) {
                used.push(r);
                return Some(r);
            }
        }
    }
    None
}

fn actor_name(m: &town::Map, key: town_health::Key, player: Option<usize>) -> Option<&str> {
    let (_, o) = m.objects.iter().enumerate().find(|(i, o)| {
        Some(*i) != player && matches!(o.kind.as_str(), "Villager" | "Hare") && town_health::key(o) == key
    })?;
    Some(
        o.person
            .as_ref()
            .map_or(o.kind.as_str(), |p| p.name.as_str()),
    )
}

fn fauna_prop_name(m: &town::Map, i: usize) -> Option<String> {
    let f = &m.colony.fauna;
    let i = i.checked_sub(f.animals.len())?;
    if let Some(cart) = f.carts.get(i) {
        return Some(
            if cart.covered {
                "Covered wagon"
            } else {
                "Dray"
            }
            .into(),
        );
    }
    f.troughs.get(i - f.carts.len()).map(|_| "Trough".into())
}

#[derive(Component)]
pub(crate) struct ActorAnchor(pub town_health::Key);

type Creatures<'w, 's> = Query<
    'w,
    's,
    (
        &'static GlobalTransform,
        &'static InheritedVisibility,
        AnyOf<(
            &'static ActorAnchor,
            &'static town_fauna_art::PickRoot,
            &'static town_fish::WaterCreature,
        )>,
    ),
>;

// One anchor per creature, independent of cursor position and mesh part count.
fn overhead(m: &town::Map, player: Option<usize>, creatures: &Creatures, mut show: impl FnMut(Vec3, &str)) {
    use town_fauna::Kind::*;
    for (pose, visible, (actor, fauna, water)) in creatures {
        if !visible.get() {
            continue;
        }
        let at = pose.translation();
        if let Some(actor) = actor {
            if let Some(name) = actor_name(m, actor.0, player) {
                // Villagers use the animated head joint, hares use their root.
                show(at + Vec3::Y * if actor.0.3 { 0.77 } else { 0.54 }, name);
            }
        } else if let Some(id) = fauna {
            // Carts and troughs also have pick roots, but are hover-only.
            if let Some(animal) = m.colony.fauna.animals.get(id.0) {
                let height = match animal.kind {
                    Horse => 2.05,
                    Wolf => 1.17,
                    Bear => 1.55,
                    Deer => 1.75,
                    Chicken => 0.52,
                    Turkey => 0.82,
                };
                show(at + Vec3::Y * height, &format!("{:?}", animal.kind));
            }
        } else if let Some(water) = water {
            show(at + Vec3::Y * 0.2, water.0);
        }
    }
}

fn hover(t: &Town, player: Option<&editor::Player>, ray: Ray3d, picker: &hit::HitTest) -> Option<String> {
    let m = &t.map;
    let key = player
        .and_then(|p| m.objects.get(p.index))
        .map(town_health::key)
        .unwrap_or((i32::MIN, 0, 0, false));
    let surface = picker.town_surface(ray, 4096., key);
    if let Some((i, d)) = picker.fauna_hit(ray)
        && d < surface.map_or(4096., |(p, _, _)| p.distance(ray.origin))
    {
        return fauna_prop_name(m, i);
    }
    match surface {
        Some((_, hit::TownSurface::Actor(..), _)) => return None,
        Some((_, hit::TownSurface::Vegetation(center, level, group), _)) => {
            return m
                .objects
                .iter()
                .find(|o| o.group == group && o.level == level && o.center() == center)
                .map(|o| o.kind.clone());
        }
        _ => {}
    }
    if let Some(label) = player.and_then(|p| p.hover_interaction(m)) {
        return Some(label.into());
    }
    let (id, _) = editor::pick(t, ray, false)?;
    let o = &m.objects[id];
    // Moving actors leave their editor anchors behind.
    (Some(id) != player.map(|p| p.index)
        && o.person.is_none()
        && (player.is_none() || !town::home(o))
        && !matches!(o.kind.as_str(), "Floor" | "Gap" | "Hare" | "Villager"))
    .then(|| o.kind.clone())
}

pub(crate) fn update(
    mut c: Commands,
    t: Res<Town>,
    mut edit: ResMut<editor::Edit>,
    menu: Res<menu::Menu>,
    keys: Res<ButtonInput<KeyCode>>,
    win: Single<&Window>,
    camera: Single<
        (&Camera, &GlobalTransform),
        (
            With<Camera3d>,
            Without<viewer::PortraitCamera>,
            Without<town_icons::Studio>,
        ),
    >,
    font: Res<TownTypeface>,
    river: Query<&Find>,
    picker: hit::HitTest,
    creatures: Creatures,
    mut pool: Query<(&mut Node, &mut Text, &mut TextColor), With<Nameplate>>,
) {
    // Also run when leaving town so no UI survives a mode change.
    use crate::editor::targets::Target;
    let mut labels=std::mem::take(&mut edit.item_labels);
    labels.clear();
    let mut slots = pool.iter_mut();
    let all=keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    if t.active
        && !menu.open
        && win.focused
        && (edit.player.is_some() || t.game_only)
        && !t.items_open
        && !t.map.colony.open
        && !t.map.colony.storage.open
        && (all || edit.bindings.names())
    {
        let player = edit.player.as_ref();
        let (cam, pose) = *camera;
        let factor = scale(&win);
        let screen = vec2(win.width(), win.height()) / factor;
        let mut used = vec![];
        let mut show = |at: Vec2, name: &str, qty: u16, highlight: bool, target: Option<Target>| {
            let label = caption(name, qty);
            let width = 14. + label.chars().count() as f32 * 8.5;
            let Some(rect) = reserve(at, screen, width, &mut used) else {
                return;
            };
            if let Some(id)=target {
                labels.push((Rect::from_corners(rect.min*factor,rect.max*factor),id));
            }
            let color = rgb(if highlight { 0xacebd7 } else { 0xffdf98 });
            let node = Node {
                position_type: PositionType::Absolute,
                left: Val::Px(rect.min.x),
                top: Val::Px(rect.min.y),
                width: Val::Px(width),
                height: Val::Px(ROW - 2.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            };
            if let Some((mut n, mut text, mut tint)) = slots.next() {
                *n = node;
                if text.0 != label {
                    text.0 = label;
                }
                tint.0 = color;
            } else {
                c.spawn((
                    Nameplate,
                    node,
                    Text::new(label),
                    TextLayout::new_with_justify(JustifyText::Center).with_no_wrap(),
                    TextFont {
                        font: font.0.clone(),
                        font_size: 14.,
                        ..default()
                    },
                    TextColor(color),
                    BackgroundColor(Color::srgba(0.045, 0.085, 0.075, 0.9)),
                    BorderRadius::all(Val::Px(4.)),
                    GlobalZIndex(5),
                    FocusPolicy::Pass,
                ));
            }
        };
        if let Some(cursor) = win.cursor_position().filter(|_| all && !t.over_ui && !t.zone_ui)
            && let Ok(ray) = cam.viewport_to_world(pose, cursor)
            && t.map.fog.visible(crate::editor::ground(&t.map, ray))
            && let Some(name) = hover(&t, player, ray, &picker)
        {
            show(cursor / factor, &name, 1, true, None);
        }
        let mut label_at = |p: Vec3, name: &str, count, target: Option<Target>| {
            if t.map.fog.live(p) && edit.discovered(p.xz().floor().as_ivec2()) && let Ok(at) = cam.world_to_viewport(pose, p)
                && Rect::from_corners(Vec2::ZERO, screen).contains(at / factor)
            {
                show(at / factor, name, count, target.is_none(), target);
            }
        };
        if !all {
            for (pose,visible,(actor,_,_)) in &creatures {
                if let Some(actor)=actor && !actor.0.3 && visible.get()
                    && let Some(name)=actor_name(&t.map,actor.0,player.map(|p|p.index)) {
                    label_at(pose.translation()+Vec3::Y*0.54,name,1,None);
                }
            }
        } else {
        overhead(&t.map, player.map(|p| p.index), &creatures, |at, name| {
            label_at(at, name, 1, None)
        });
        for (i,d) in t.map.drops.iter().enumerate().filter(|(_,d)| d.valid()) {
            label_at(
                Vec3::from_array(d.at),
                items::NAMES[d.loot.item],
                d.loot.qty, Some(Target::Drop(i)),
            );
        }
        for (i,d) in t.map.debris.iter().enumerate() {
            let mut item=|p,name:&str,count|label_at(p,name,count,Some(Target::Debris(i)));
            if let Some(name) = d.remains() {
                item(d.position() + Vec3::Y * 0.45, &name, 1);
            } else if d.fragments() {
                item(d.position(), items::NAMES[inventory::BONE], 3);
            } else if let Some(name) = d.wood() {
                item(d.position(), name, 1);
            }
        }
        for find in &river {
            label_at(find.aim(), items::NAMES[find.item], 1, Some(Target::River(find.cell,find.item)));
        }
        }
    }
    edit.item_labels=labels;
    for (mut node, _, _) in slots {
        if node.display != Display::None {
            node.display = Display::None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overhead_identifies_named_villagers_and_excludes_self() {
        let mut m = town::Map::blank(48);
        let mut o = town::Object::at("Villager", 2, 3, 0);
        let mut person = town_colony::Person::new(&m, &o, 1);
        person.name = "Rowan".into();
        o.person = Some(Box::new(person));
        let key = town_health::key(&o);
        m.objects.push(o);
        m.objects.push(town::Object::at("Hare", 2, 3, 0));
        assert_eq!(actor_name(&m, key, None), Some("Rowan"));
        assert_eq!(actor_name(&m, key, Some(1)), Some("Rowan"));
        assert_eq!(actor_name(&m, key, Some(0)), None);
        assert_eq!(
            actor_name(&m, town_health::key(&m.objects[1]), Some(0)),
            Some("Hare")
        );
    }

    #[test]
    fn overhead_shows_every_visible_creature_once_without_a_cursor() {
        use town_fauna_art::PickRoot;
        use town_fish::WaterCreature;
        let mut world = World::new();
        let mut m = town::Map::blank(48);
        for (i, kind) in ["Villager", "Villager", "Hare"].into_iter().enumerate() {
            let mut o = town::Object::at(kind, i as i32, 0, 0);
            if i == 1 {
                let mut p = town_colony::Person::new(&m, &o, 1);
                p.name = "Rowan".into();
                o.person = Some(Box::new(p));
            }
            world.spawn((
                GlobalTransform::IDENTITY,
                InheritedVisibility::VISIBLE,
                ActorAnchor(town_health::key(&o)),
            ));
            m.objects.push(o);
        }
        town_fauna::tick(&mut m, 0.1);
        let f = &m.colony.fauna;
        for i in 0..f.animals.len() + f.carts.len() + f.troughs.len() {
            world.spawn((
                GlobalTransform::IDENTITY,
                InheritedVisibility::VISIBLE,
                PickRoot(i),
            ));
        }
        world.spawn((
            GlobalTransform::IDENTITY,
            InheritedVisibility::HIDDEN,
            WaterCreature("Fish"),
        ));
        for x in [1., 2.] {
            world.spawn((
                GlobalTransform::from_translation(Vec3::X * x),
                InheritedVisibility::VISIBLE,
                WaterCreature("Frog"),
            ));
        }
        let mut state = bevy::ecs::system::SystemState::<Creatures>::new(&mut world);
        let mut names = vec![];
        overhead(&m, Some(0), &state.get(&world), |at, name| {
            names.push((at.x, name.to_owned()))
        });
        assert_eq!(names.len(), f.animals.len() + 4);
        for (x, name) in [(0., "Rowan"), (0., "Hare"), (1., "Frog"), (2., "Frog")] {
            assert!(names.contains(&(x, name.into())));
        }
        for a in &f.animals {
            assert!(names.contains(&(0., format!("{:?}", a.kind))));
        }
    }
    #[test]
    fn hover_matches_live_fauna_order() {
        let mut m = town::Map::blank(48);
        m.objects.push(town::Object::at("Villager", 0, 0, 0));
        town_fauna::tick(&mut m, 0.1);
        let f = &m.colony.fauna;
        assert!(!f.animals.is_empty());
        for i in 0..f.animals.len() {
            assert_eq!(fauna_prop_name(&m, i), None);
        }
        let start = f.animals.len() + f.carts.len();
        for i in f.animals.len()..start {
            assert!(matches!(
                fauna_prop_name(&m, i).as_deref(),
                Some("Covered wagon" | "Dray")
            ));
        }
        for i in start..start + f.troughs.len() {
            assert_eq!(fauna_prop_name(&m, i).as_deref(), Some("Trough"));
        }
        assert_eq!(fauna_prop_name(&m, start + f.troughs.len()), None);
    }
    #[test]
    fn labels_stack_and_stay_on_screen() {
        let mut used = vec![];
        let size = vec2(200., 150.);
        let p = vec2(198., 90.);
        let a = reserve(p, size, 60., &mut used).unwrap();
        let b = reserve(p, size, 80., &mut used).unwrap();
        assert!(a.max.y < p.y && a.max.x <= size.x);
        assert!(a.max.y <= b.min.y || b.max.y <= a.min.y);
        let c = reserve(Vec2::ZERO, size, 80., &mut used).unwrap();
        assert!(c.min.x == 0. && c.min.y > 0.);
    }
    #[test]
    fn labels_include_stack_counts() {
        assert_eq!(caption("Apple", 1), "Apple");
        assert_eq!(caption("Bone", 3), "Bone x3");
    }
}
