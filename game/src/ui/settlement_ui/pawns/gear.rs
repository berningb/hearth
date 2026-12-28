use super::*;
pub(super) mod input;
mod ops;
pub(super) mod horse;
use crate::{
    inventory::{self, Loot},
    town::{Map, Object},
};
use input::Hit;

const EQUIPMENT: [(&str, Option<usize>); 9] = [
    ("Head", Some(20)),
    ("Torso", Some(21)),
    ("Legs", Some(22)),
    ("Feet", Some(23)),
    ("Hands", Some(24)),
    ("Back", Some(26)),
    ("Waist", Some(27)),
    ("Main hand", Some(inventory::HAND)),
    ("Off hand", None),
];
const TILES: usize = 18;
const TILE_TOP: f32 = 83.;
const TILE_HEIGHT: f32 = 76.;
const TILE_STEP: f32 = 84.;

#[derive(Clone, Copy)]
pub(super) enum Part {
    Panel,
    Capacity,
    Pawn,
    Figure,
    Divider,
    EquipmentItem(usize),
    EquipmentIcon(usize),
    Tile(usize),
    ItemIcon(usize),
    ItemName(usize),
    Quantity(usize),
    Footer,
}

fn centered() -> TextLayout {
    TextLayout::new_with_justify(JustifyText::Center)
}

pub(super) fn setup(root: &mut ChildSpawnerCommands) {
    root.spawn((
        super::Part::Gear(Part::Panel),
        Panel,
        Node {
            border: UiRect::all(Val::Px(1.5)),
            ..bottom(12., 102., 1030., 378.)
        },
        BackgroundColor(PAPER),
        BorderColor(GOLD),
        BorderRadius::all(Val::Px(12.)),
        Interaction::None,
        FocusPolicy::Block,
    ))
    .with_children(|p| {
        p.spawn((
            rect(19., 10., 305., 30.),
            words("Gear & inventory", 23., INK),
        ));
        p.spawn((
            super::Part::Gear(Part::Capacity),
            rect(0., 15., 375., 22.),
            words("", 14., GOLD),
            TextLayout::new_with_justify(JustifyText::Right),
        ));
        p.spawn((
            super::Part::Gear(Part::Divider),
            rect(10., 46., 0., 1.),
            BackgroundColor(RULE),
            FocusPolicy::Pass,
        ));

        p.spawn((
            super::Part::Gear(Part::Pawn),
            rect(10., 57., 138., 27.),
            words("", 19., GOLD),
            centered(),
        ));
        p.spawn((
            super::Part::Gear(Part::Figure),
            Hit::Figure,
            Interaction::None,
            rect(9., 109., 145., 161.),
            ImageNode::default(),
            FocusPolicy::Pass,
        ));
        p.spawn((
            Hit::Drop,
            Interaction::None,
            Node {
                border: UiRect::all(Val::Px(1.)),
                ..rect(22., 310., 119., 32.)
            },
            BackgroundColor(SHADE),
            BorderColor(RULE),
            BorderRadius::all(Val::Px(5.)),
            FocusPolicy::Pass,
        ))
        .with_children(|b| {
            b.spawn((
                rect(0., 6., 117., 21.),
                words("Drop here", 14., GOLD),
                centered(),
            ));
        });
        stripe(p, rect(163., 55., 1., 296.), RULE);
        p.spawn((rect(179., 57., 230., 23.), words("EQUIPMENT", 15., GOLD)));
        stripe(p, rect(437., 55., 1., 296.), RULE);
        p.spawn((rect(455., 57., 180., 23.), words("INVENTORY", 15., GOLD)));

        for (index, (name, _)) in EQUIPMENT.iter().enumerate() {
            let y = TILE_TOP + index as f32 * 30.;
            p.spawn((
                Hit::Row(index),
                Interaction::None,
                rect(177., y, 246., 27.),
                BackgroundColor(SHADE),
                BorderRadius::all(Val::Px(5.)),
                FocusPolicy::Pass,
            ))
            .with_children(|row| {
                row.spawn((rect(10., 5., 83., 21.), words(name, 13., MUTED)));
                row.spawn((
                    super::Part::Gear(Part::EquipmentIcon(index)),
                    rect(98., 1., 25., 25.),
                    ImageNode::default(),
                    FocusPolicy::Pass,
                ));
                row.spawn((
                    super::Part::Gear(Part::EquipmentItem(index)),
                    rect(127., 5., 117., 21.),
                    words("", 13., INK),
                ));
            });
        }

        for i in 0..TILES {
            p.spawn((
                Hit::Tile(i),
                Interaction::None,
                super::Part::Gear(Part::Tile(i)),
                Node {
                    border: UiRect::all(Val::Px(1.)),
                    ..rect(0., 0., 0., TILE_HEIGHT)
                },
                BorderColor(RULE),
                BorderRadius::all(Val::Px(7.)),
                BackgroundColor(SHADE),
                FocusPolicy::Pass,
            ))
            .with_children(|cell| {
                cell.spawn((
                    super::Part::Gear(Part::ItemIcon(i)),
                    rect(0., 3., 38., 38.),
                    ImageNode::default(),
                    FocusPolicy::Pass,
                ));
                cell.spawn((
                    super::Part::Gear(Part::ItemName(i)),
                    rect(2., 39., 0., 34.),
                    words("", 12., INK),
                    centered(),
                ));
                cell.spawn((
                    super::Part::Gear(Part::Quantity(i)),
                    rect(0., 3., 34., 18.),
                    words("", 11., GOLD),
                    TextLayout::new_with_justify(JustifyText::Right),
                ));
            });
        }
        p.spawn((
            super::Part::Gear(Part::Footer),
            rect(452., 0., 260., 23.),
            words("", 13., MUTED),
        ));
        action(p, rect(0., 0., 60., 29.), Action::GearPage(false), "Prev");
        action(p, rect(0., 0., 60., 29.), Action::GearPage(true), "Next");
        input::setup(p);
    });
}

#[derive(Clone)]
struct Item {
    id: usize,
    qty: u16,
    origin: Option<(ops::Source, Loot)>,
}
impl Item {
    fn from_loot(l: &Loot, source: ops::Source) -> Self {
        Self {
            id: l.item,
            qty: l.qty,
            origin: Some((source, l.clone())),
        }
    }

    fn address(&self) -> Option<(usize, usize, usize)> {
        match self.origin.as_ref()?.0 {
            ops::Source::Slot(slot) => Some((self.id, 0, slot)),
            ops::Source::Bag(bag, cell) => Some((self.id, bag + 1, cell)),
        }
    }

    fn name(&self) -> &'static str {
        crate::items::NAMES
            .get(self.id)
            .copied()
            .unwrap_or("Unknown")
    }
}

fn add(items: &mut Vec<Item>, loot: Loot, source: ops::Source) {
    items.push(Item::from_loot(&loot, source));
    if let Some(pack) = loot.pack {
        let child = match source {
            ops::Source::Bag(bag, cell) => crate::carry::child_id(bag, cell, loot.item),
            _ => None,
        };
        for (cell, item) in pack.rows() {
            if let Some(bag) = child {
                add(items, item, ops::Source::Bag(bag, cell));
            } else {
                items.push(Item {
                    id: item.item,
                    qty: item.qty,
                    origin: None,
                });
            }
        }
    }
}

struct Gear {
    equipment: [Option<Item>; EQUIPMENT.len()],
    items: Vec<Item>,
    grid: Vec<Option<usize>>,
    pocket_load: String,
    hauling: bool,
}

impl Gear {
    fn inspect(o: &Object, m: &Map) -> Self {
        let p = o.person.as_ref().unwrap();
        let mut fighter = crate::town_health::fighter(o);
        let pocket_load = format!(
            "{:.1} / {} kg in pockets",
            fighter.pocket_weight(),
            crate::carry::POCKET_KG
        );
        let mut packed = Vec::new();
        let equipment = EQUIPMENT.map(|(name, index)| {
            let loot = index.and_then(|slot| fighter.take_slot(slot));
            if let Some(loot) = loot {
                let slot = index.unwrap();
                let equipped = Item::from_loot(&loot, ops::Source::Slot(slot));
                if let Some(pack) = loot.pack {
                    for (cell, item) in pack.rows() {
                        add(&mut packed, item, ops::Source::Bag(slot - 26, cell));
                    }
                }
                Some(equipped)
            } else if name == "Main hand"
                && matches!(p.work_pose(m), Some(crate::town_colony::WorkPose::Chop(_)))
            {
                Some(Item {
                    id: crate::town_colony::CHOPPING_AXE,
                    origin: None,
                    qty: 1,
                })
            } else {
                None
            }
        });
        let mut items = Vec::new();
        for index in (0..fighter.bag.len()).filter(|&slot| inventory::is_pocket(slot)) {
            if let Some(item) = fighter.take_slot(index) {
                add(&mut items, item, ops::Source::Slot(index));
            }
        }
        items.extend(packed);
        for (quantity, item) in
            p.bag
                .into_iter()
                .zip([inventory::PLANK, inventory::GRAIN, inventory::MEAT])
        {
            if quantity > 0 {
                items.push(Item {
                    id: item,
                    origin: None,
                    qty: quantity.min(u16::MAX as u32) as u16,
                });
            }
        }
        // Retain explicit gaps and fill vacated cells with new arrivals.
        let mut grid = vec![None; p.gear_grid.len()];
        let mut placed = vec![false; items.len()];
        for (cell, address) in p.gear_grid.iter().enumerate() {
            if address.is_some()
                && let Some(index) = items.iter().position(|i| i.address() == *address)
                && !placed[index]
            {
                grid[cell] = Some(index);
                placed[index] = true;
            }
        }
        let mut next = 0;
        for (i, used) in placed.into_iter().enumerate() {
            if used {
                continue;
            }
            while grid.get(next).is_some_and(Option::is_some) {
                next += 1;
            }
            if next == grid.len() {
                grid.push(Some(i));
            } else {
                grid[next] = Some(i);
            }
        }
        while grid.last() == Some(&None) {
            grid.pop();
        }
        Self {
            equipment,
            grid,
            items,
            pocket_load,
            hauling: p.holds_stock(),
        }
    }
}

pub(super) struct View {
    gear: Gear,
    width: f32,
    columns: usize,
}

impl View {
    pub(super) fn new(o: &Object, m: &Map, viewport: f32) -> Self {
        let width = (viewport - 24.).clamp(715., 1040.);
        let columns = (((width - 467.) / 77.).floor() as usize).clamp(3, 6);
        Self {
            gear: Gear::inspect(o, m),
            width,
            columns,
        }
    }

    fn tile(&self, cell: usize) -> Option<&Item> {
        self.gear.items.get((*self.gear.grid.get(cell)?)?)
    }

    fn swap(&self, o: &mut Object, from: usize, to: usize) {
        let mut cells: Vec<_> = (0..self.gear.grid.len())
            .map(|cell| self.tile(cell).and_then(Item::address))
            .collect();
        cells.resize(cells.len().max(to + 1), None);
        cells.swap(from, to);
        while cells.last() == Some(&None) {
            cells.pop();
        }
        o.person.as_mut().unwrap().gear_grid = cells;
    }

    fn page_size(&self) -> usize {
        self.columns * 3
    }

    pub(super) fn pages(&self) -> usize {
        self.gear.grid.len().div_ceil(self.page_size()).max(1)
    }

    pub(super) fn button(&self, next: bool, node: &mut Node) {
        node.left = Val::Px(self.width - if next { 73. } else { 140. });
        node.top = Val::Px(340.);
    }

    pub(super) fn render(
        &self,
        part: Part,
        node: &mut Node,
        text: Option<Mut<Text>>,
        image: Option<Mut<ImageNode>>,
        mut ink: Option<Mut<TextColor>>,
        art: &Art,
        icons: &crate::town_icons::Icons,
        who: &str,
        slot: usize,
        page: usize,
    ) {
        let actual_tile_width = ((self.width - 465.) / self.columns as f32 - 8.).max(44.);
        let item_at = |i| self.tile(page * self.page_size() + i);
        let display = |show| if show { Display::Flex } else { Display::None };
        let glyph = |node: &mut Node, image: Option<Mut<ImageNode>>, id: Option<usize>| {
            let icon = id.and_then(|id| icons.item(id));
            node.display = display(icon.is_some());
            if let (Some(mut image), Some((handle, uv))) = (image, icon) {
                image.image = handle;
                image.rect = Some(uv);
            }
        };
        let value = match part {
            Part::Panel => {
                node.width = Val::Px(self.width);
                node.display = Display::Flex;
                return;
            }
            Part::Divider => {
                node.width = Val::Px(self.width - 22.);
                return;
            }
            Part::Pawn => who.into(),
            Part::Capacity => {
                node.left = Val::Px(self.width - 391.);
                format!(
                    "{} stacks   ·   {}",
                    self.gear.items.len(),
                    self.gear.pocket_load
                )
            }
            Part::Figure => {
                node.display = display(slot < 12);
                if let Some(mut image) = image {
                    image.image = art.atlas.clone();
                    image.rect = Some(portrait(slot));
                }
                return;
            }
            Part::EquipmentItem(i) => {
                node.display = Display::Flex;
                if let Some(mut color) = ink.take() {
                    color.0 = if self.gear.equipment[i].is_some() {
                        INK
                    } else {
                        MUTED
                    };
                }
                self.gear.equipment[i]
                    .as_ref()
                    .map_or("Empty", Item::name)
                    .into()
            }
            Part::EquipmentIcon(i) => {
                glyph(
                    node,
                    image,
                    self.gear.equipment[i].as_ref().map(|item| item.id),
                );
                return;
            }
            Part::Tile(i) => {
                node.display = display(i < self.page_size());
                node.left = Val::Px(452. + (i % self.columns) as f32 * (actual_tile_width + 8.));
                node.top = Val::Px(TILE_TOP + (i / self.columns) as f32 * TILE_STEP);
                node.width = Val::Px(actual_tile_width);
                return;
            }
            Part::ItemIcon(i) => {
                node.left = Val::Px((actual_tile_width - 38.) * 0.5);
                glyph(node, image, item_at(i).map(|item| item.id));
                return;
            }
            Part::ItemName(i) => {
                node.width = Val::Px(actual_tile_width - 6.);
                item_at(i).map_or("", Item::name).into()
            }
            Part::Quantity(i) => {
                node.left = Val::Px(actual_tile_width - 39.);
                item_at(i)
                    .filter(|item| item.qty > 1)
                    .map_or(String::new(), |item| format!("×{}", item.qty))
            }
            Part::Footer => {
                node.top = Val::Px(344.);
                if self.gear.items.is_empty() {
                    "Inventory empty".into()
                } else if self.pages() > 1 {
                    format!("Page {} / {}", page + 1, self.pages())
                } else if self.gear.hauling {
                    "Hauling to storage".into()
                } else {
                    "Drag to move or equip  ·  Right-click".into()
                }
            }
        };
        if let Some(mut text) = text
            && text.0 != value
        {
            text.0 = value;
        }
    }
}

#[test]
fn pawn_grid_swaps_and_gaps_survive_reload_without_moving_pack_contents() {
    let mut map = crate::town_maps::clearing();
    let actor = map.objects.iter().position(|o| o.person.is_some()).unwrap();
    let view = View::new(&map.objects[actor], &map, 1280.);
    let equipment = map.objects[actor]
        .person
        .as_ref()
        .unwrap()
        .equipment
        .clone();
    let first = view.tile(0).unwrap().address();
    let second = view.tile(1).unwrap().address();
    view.swap(&mut map.objects[actor], 0, 1);
    let view = View::new(&map.objects[actor], &map, 1280.);
    assert_eq!(view.tile(0).unwrap().address(), second);
    let end = view.gear.items.len() + 2;
    view.swap(&mut map.objects[actor], 1, end);
    let pawn: crate::town_colony::Person = serde_json::from_slice(
        &serde_json::to_vec(map.objects[actor].person.as_ref().unwrap()).unwrap(),
    )
    .unwrap();
    assert_eq!(equipment, pawn.equipment);
    map.objects[actor].person = Some(Box::new(pawn));
    let view = View::new(&map.objects[actor], &map, 800.);
    assert!(view.tile(1).is_none());
    assert_eq!(view.tile(end).unwrap().address(), first);
}

#[test]
fn inspecting_gear_preserves_ownership_and_lists_a_pawn_inventory() {
    let m = crate::town_maps::clearing();
    let o = m.objects.iter().find(|o| o.person.is_some()).unwrap();
    let before = o.person.as_ref().unwrap().equipment.clone();
    let wide = View::new(o, &m, 1280.);
    let narrow = View::new(o, &m, 800.);
    assert_eq!(wide.page_size(), 18);
    assert_eq!(narrow.page_size(), 12);
    assert!(!wide.gear.items.is_empty());
    assert_eq!(before, o.person.as_ref().unwrap().equipment);
}
