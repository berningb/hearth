use super::{GOLD, INK, Panel, TILE, panel, rect, words};
use crate::{
    settlement::filters,
    town::{Map, Town},
    town_storage as storage,
};
use bevy::{prelude::*, ui::FocusPolicy};
use std::collections::BTreeMap;

const WIDTH: f32 = 300.;
#[derive(Component)]
struct Tree(Handle<Image>);
#[derive(Component, Copy, Clone)]
enum Key {
    Header,
    Group(usize),
    Item(usize),
}
#[derive(Component)]
struct Caption(bool);
#[derive(Default, PartialEq)]
struct View {
    open: bool,
    folded: [bool; filters::GROUPS.len()],
    items: BTreeMap<usize, u32>,
}

#[derive(Resource, Default)]
pub(crate) struct StockList(pub bool);

pub(super) fn install(app: &mut App) {
    app.init_resource::<StockList>();
    app.add_systems(Update, refresh.before(super::click));
}
pub(super) fn setup(root: &mut ChildSpawnerCommands, imgs: &mut Assets<Image>) {
    root.spawn((
        Tree(super::icons::icon(imgs, "Storage")),
        panel(rect(8., 10., WIDTH, 38.)),
        ZIndex(5),
    ));
}

#[cfg(test)]
fn counts(m: &Map) -> BTreeMap<usize, u32> {
    scan(m, None, |_| {})
}

// Resolve locations in the same pass as totals, even when only the location changed.
fn scan(
    m: &Map,
    hover: Option<usize>,
    mut highlight: impl FnMut(storage::Place),
) -> BTreeMap<usize, u32> {
    let mut result = BTreeMap::new();
    for place in storage::stores(m) {
        let mut matched = false;
        for (id, n) in [
            crate::inventory::PLANK,
            crate::inventory::GRAIN,
            crate::inventory::MEAT,
        ]
        .into_iter()
        .zip(storage::goods(m, place))
        {
            if n > 0 {
                matched |= hover == Some(id);
                *result.entry(id).or_default() += n;
            }
        }
        // The first three slots mirror bulk goods. Only count the remaining gear here.
        for (slot, loot) in storage::contents(m, place) {
            if slot >= 3 {
                matched |= hover == Some(loot.item) && loot.qty > 0;
                *result.entry(loot.item).or_default() += u32::from(loot.qty);
            }
        }
        if matched {
            highlight(place);
        }
    }
    for (cell, item, qty) in crate::town_harvest::ground_stacks(m) {
        if m.plan.zone_at(cell).is_some() {
            if hover == Some(item) && qty > 0 {
                highlight(storage::Place::Ground(cell));
            }
            *result.entry(item).or_default() += u32::from(qty);
        }
    }
    result
}
fn refresh(
    mut commands: Commands,
    t: Res<Town>,
    icons: Res<crate::town_icons::Icons>,
    mut tree: Single<(Entity, &Tree, &mut Node)>,
    mut prev: Local<Option<View>>,
    mut rows: Query<(&Key, &Interaction, &mut BorderColor)>,
    mut title: Query<(&Caption, &mut Text)>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut list: ResMut<StockList>,
    root: Single<&Visibility, With<super::Root>>,
    mut lines: Gizmos<crate::editor::SelectionLines>,
) {
    let (entity, tree, node) = &mut *tree;
    if !t.active || super::management::active(t.dock) || t.dock == super::Dock::Build {
        list.0 = false;
        node.display = Display::None;
        return;
    }
    node.display = Display::Flex;
    let mut view = View::default();
    if let Some(old) = prev.as_ref() {
        view.open = list.0;
        view.folded = old.folded;
    }
    let mut hover = None;
    for (key, i, mut border) in &mut rows {
        border.0 = if *i == Interaction::None {
            Color::NONE
        } else {
            GOLD
        };
        if *i != Interaction::None {
            if let Key::Item(id) = *key {
                hover = Some(id);
            }
            if *i == Interaction::Pressed && mouse.just_pressed(MouseButton::Left) {
                match *key {
                    Key::Header => view.open = !view.open,
                    Key::Group(g) => view.folded[g] = !view.folded[g],
                    _ => {}
                }
            }
        }
    }
    list.0 = view.open;
    hover = hover.filter(|id| {
        view.open && **root == Visibility::Visible && !view.folded[filters::group_index(*id)]
    });
    view.items = scan(&t.map, hover, |place| {
        use crate::town_pack::delivery::Destination;
        let place = match place {
            storage::Place::Base => storage::Place::Ground(t.map.colony.store),
            other => other,
        };
        if let storage::Place::Ground(cell) = place {
            let at = IVec2::from_array(cell);
            if !t.map.inside(at) || t.terrain_peel.is_some_and(|p| p.hides_surface(&t.map, at)) {
                return;
            }
        }
        if let Some(outline) = Destination::Store(place).outline(&t) {
            let gold = Color::srgb_u8(255, 222, 92);
            lines.cuboid(outline, gold);
            let tip = outline.translation + Vec3::Y * (outline.scale.y * 0.5 + 0.14);
            let side = Vec3::new(0.22, 0., 0.);
            let lift = Vec3::Y * 0.28;
            lines.linestrip([tip + lift - side, tip, tip + lift + side], gold);
        }
    });
    hover = hover.filter(|id| view.items.contains_key(id));
    let caption = hover.map(filters::item_name).unwrap_or("Storage");
    let n = hover
        .and_then(|id| view.items.get(&id).copied())
        .unwrap_or_else(|| view.items.values().sum::<u32>());
    let amount = format!("{}   {}", n, if view.open { "-" } else { "+" });
    for (part, mut text) in &mut title {
        let value = if part.0 { amount.as_str() } else { caption };
        if text.0 != value {
            text.0 = value.into();
        }
    }
    if prev.as_ref() == Some(&view) {
        return;
    }
    let mut y = 36.;
    commands
        .entity(*entity)
        .despawn_related::<Children>()
        .with_children(|p| {
            let key = |k: Key, x, y, w, h| {
                let mut n = rect(x, y, w, h);
                n.border = UiRect::all(Val::Px(1.));
                n.align_items = AlignItems::Center;
                n.padding = UiRect::horizontal(Val::Px(6.));
                n.column_gap = Val::Px(6.);
                (
                    k,
                    Panel,
                    Interaction::None,
                    n,
                    FocusPolicy::Block,
                    BackgroundColor(TILE),
                    BorderColor(Color::NONE),
                    BorderRadius::all(Val::Px(3.)),
                )
            };
            let icon = |image, region| {
                (
                    Node {
                        width: Val::Px(25.),
                        height: Val::Px(25.),
                        ..default()
                    },
                    ImageNode {
                        image,
                        rect: region,
                        ..default()
                    },
                    FocusPolicy::Pass,
                )
            };
            p.spawn(key(Key::Header, 3., 3., 292., 32.))
                .with_children(|r| {
                    r.spawn(icon(tree.0.clone(), None));
                    r.spawn((
                        Caption(false),
                        words(caption, 15., INK),
                        Node {
                            flex_grow: 1.,
                            ..default()
                        },
                    ));
                    r.spawn((Caption(true), words(&amount, 15., GOLD)));
                });
            if !view.open {
                return;
            }
            if view.items.is_empty() {
                super::label(p, 12., 44., 260., "Nothing stored", 14., super::MUTED);
                y += 32.;
            }
            for (g, group) in filters::GROUPS.iter().enumerate() {
                let items: Vec<_> = view
                    .items
                    .iter()
                    .filter(|(id, _)| filters::group_index(**id) == g)
                    .collect();
                if items.is_empty() {
                    continue;
                }
                let qty: u32 = items.iter().map(|(_, n)| **n).sum();
                p.spawn(key(Key::Group(g), 3., y, 292., 26.))
                    .with_children(|r| {
                        r.spawn(words(if view.folded[g] { "+" } else { "-" }, 14., GOLD));
                        r.spawn((
                            words(group.label, 14., INK),
                            Node {
                                flex_grow: 1.,
                                ..default()
                            },
                        ));
                        r.spawn(words(&qty.to_string(), 14., GOLD));
                    });
                y += 28.;
                if view.folded[g] {
                    continue;
                }
                // Keep the similar-looking fibers identifiable without hovering.
                let named = items.iter().any(|(id, _)| {
                    matches!(
                        **id,
                        crate::town_harvest::CORPSE_ROW | crate::town_harvest::SKELETON_ROW
                            | crate::inventory::COTTON
                            | crate::inventory::STRING
                            | crate::inventory::CLOTH
                    )
                });
                let columns = if named { 2 } else { 4 };
                let stride = 292. / columns as f32;
                for (i, (&id, &qty)) in items.iter().copied().enumerate() {
                    p.spawn(key(
                        Key::Item(id),
                        4. + (i % columns) as f32 * stride,
                        y + (i / columns) as f32 * 35.,
                        stride - 2.,
                        33.,
                    ))
                    .with_children(|r| {
                        if let Some((img, region)) = icons.item(id) {
                            r.spawn(icon(img, Some(region)));
                        } else {
                            r.spawn(words(
                                &filters::item_name(id).chars().take(2).collect::<String>(),
                                12.,
                                INK,
                            ));
                        }
                        if named {
                            r.spawn((
                                words(filters::item_name(id), 12., INK),
                                Node {
                                    flex_grow: 1.,
                                    ..default()
                                },
                            ));
                        }
                        r.spawn(words(
                            &qty.to_string(),
                            if qty >= 100 { 11. } else { 14. },
                            INK,
                        ));
                    });
                }
                y += items.len().div_ceil(columns) as f32 * 35.;
            }
        });
    node.height = Val::Px(y + 4.);
    *prev = Some(view);
}

#[test]
fn inventory_ignores_field_drops_and_counts_stored_items_once() {
    use crate::{
        inventory::PLANK,
        settlement::{Tool, paint},
        town_harvest::product,
    };
    let mut m = Map::blank(48);
    m.colony.stock = [5, 0, 0];
    paint(&mut m, Tool::Stockpile, None, [2, 2], [3, 3]);
    product(&mut m, vec3(2.5, 0., 2.5), PLANK, 4, 0);
    product(&mut m, vec3(-2.5, 0., 2.5), PLANK, 7, 0);
    assert_eq!(counts(&m)[&PLANK], 9);
}

#[test]
fn stockpiled_carcass_feeds_grinder_once() {
    use crate::{inventory::{BONE, BONE_DUST, CHICKEN}, settlement::{Tool, paint},
        town::Object, town_harvest as harvest, town_pack::book::kitchen};
    let mut m = Map::blank(24);
    let at = vec3(2.5, 0., 2.5);
    paint(&mut m, Tool::Stockpile, None, [2, 2], [3, 3]);
    harvest::product(&mut m, at, CHICKEN, 1, 0);
    assert_eq!(counts(&m)[&CHICKEN], 1);
    harvest::advance(&mut m, 0.01);
    assert_eq!(counts(&m)[&CHICKEN], 1);
    m.objects.push(Object::at("Butcher Table", 0, 0, 0));
    m.objects.push(Object::at("Grain Grinder", 4, 0, 0));
    assert!(kitchen::adjust(&mut m.objects[0], 0, true));
    assert!(kitchen::adjust(&mut m.objects[1], 1, true));
    assert!(!kitchen::finish(&mut m, 1, at));
    assert!(kitchen::finish(&mut m, 0, at));
    assert!(!counts(&m).contains_key(&CHICKEN));
    assert_eq!(counts(&m)[&BONE], 1);
    let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
    assert!(kitchen::finish(&mut m, 1, at));
    assert!(!kitchen::finish(&mut m, 1, at));
    assert!(!counts(&m).contains_key(&BONE));
    assert_eq!(counts(&m)[&BONE_DUST], 1);
}

#[test]
fn spinner_storage_keeps_string_until_cloth_is_ordered() {
    use crate::{
        inventory::{CLOTH, COTTON, STRING},
        town::Object,
        town_harvest::product,
        town_pack::book::kitchen,
    };
    let mut m = Map::blank(24);
    m.objects.push(Object::at("Spinner", 0, 0, 0));
    m.objects.push(Object::at("Crate", 2, 0, 0));
    let place = storage::Place::Furn(1);
    product(&mut m, Vec3::ZERO, COTTON, 1, 0);
    m.objects[0].batches = 1;
    assert!(!kitchen::select(&mut m.objects[0], 1));
    assert!(kitchen::finish(&mut m, 0, Vec3::ZERO));
    let string = m.drops.pop().unwrap().loot;
    assert_eq!(string.item, STRING);
    assert_eq!(storage::stow_loot(&mut m, place, string), Some(2));
    assert!(kitchen::select(&mut m.objects[0], 1));
    m.objects[0].batches = 1;
    let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
    assert_eq!(counts(&m).get(&STRING), Some(&2));
    assert!(!counts(&m).contains_key(&CLOTH));
    assert_eq!(
        kitchen::details(&m.objects[0]),
        Some(("Cloth".into(), "2 String".into()))
    );
    assert!(kitchen::finish(&mut m, 0, Vec3::ZERO));
    let cloth = m.drops.pop().unwrap().loot;
    assert_eq!(cloth.item, CLOTH);
    assert_eq!(storage::stow_loot(&mut m, place, cloth), Some(1));
    assert_eq!(counts(&m).get(&CLOTH), Some(&1));
    assert!(!counts(&m).contains_key(&STRING));
}
