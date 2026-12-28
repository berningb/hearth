use super::*;

fn pack_tip(item: usize, pack: Option<&carry::Pack>) -> String {
    let empty = carry::Pack::new(item);
    let pack = pack.unwrap_or(&empty);
    let sockets = carry::sockets(item);
    let mounts = pack.mounts();
    let free: Vec<_> = sockets.iter().enumerate()
        .filter_map(|(i, &name)| mounts[i].is_none().then_some(name))
        .collect();
    let used = pack.rows().take_while(|(i, _)| *i < carry::MOUNT).count();
    format!("{}   {:.1}/{} kg\nSlots {used}/{} used   |   Attachments {}/{} free\n{}",
        NAMES[item], pack.weight(), pack.limit(0), carry::capacity(0), free.len(), sockets.len(),
        if free.is_empty() { "All attachments occupied".into() } else { free.join(" / ") })
}

fn storage_icon(f:&Fighter,img: &mut ImageNode, id: usize, icons: &Icons, atlas: &town_icons::Icons) {
    if id == carry::POCKETS {
        img.image = icons.0[POCKET_ICON].clone();
        img.rect = None;
    } else {
        let (image, rect) = atlas.item(f.bag_icon(id)).unwrap();
        img.image = image;
        img.rect = Some(rect);
    }
}

fn branch(n: &inventory::Nearby) -> Option<town_pack::Filter> {
    use town_pack::TownLoot::*;
    match n.town_source()? {
        src @ (Furniture(_, Some(_)) | Cart(_, Some(_)) | Pile(_, Some(_)) | Pack(_, Some(_))) => Some(src.group()),
        _ => None,
    }
}
pub fn update_slots(
    (mouse,keys,town): (Res<ButtonInput<MouseButton>>, Option<Res<ButtonInput<KeyCode>>>, Option<Res<town::Town>>),
    mut drag: Local<PanelDrag>,
    y: Res<Yard>,
    session: Res<town_pack::Session>,
    win: Single<&Window>,
    icons: Res<Icons>,
    atlas: Res<town_icons::Icons>,
    wheel: Res<AccumulatedMouseScroll>,
    mut scroll: Local<f32>,
    mut ui_scale: ResMut<UiScale>,
    wounds: Query<&health::Bleed>,
    limbs: Query<(&Limb, &Interaction)>,
    mut buttons: Query<
        (
            Option<&mut Slot>,
            Option<&LootIndex>,
            Has<Quick>,
            Option<&HealthTab>,
            Option<&EquipSlot>,
            &Interaction,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<Button>,
    >,
    mut layout: Query<
        (
            &LayoutPart,
            Has<Quick>,
            &mut Node,
            Option<&mut ImageNode>,
            Option<&mut BackgroundColor>,
        ),
        Without<Button>,
    >,
    mut labels: Query<(&Caption, Has<Quick>, &mut Text, &mut TextColor)>,
) {
    let y = if session.active { &session.yard } else { &*y };
    let bio=false;
    let traits=[0usize;5];
    let f = &y.f[0];
    let target = y.crates.selected;
    let rows = LOOT_ROWS - usize::from(target.is_some());
    let show_loot = y.inventory
        && !y.health_tab
        && y.open_bag.is_none() && (!y.nearby.is_empty() || target.is_some());
    // The outer sheet remains stationary. Each pane absorbs half of Nearby.
    let t = y.zoom_health.clamp(0.,1.);
    let spread = if session.active {LOOT_WIDTH*t} else {0.};
    let width = if session.active || show_loot {
        650. + LOOT_WIDTH
    } else {
        650.
    };
    // Bevy 0.16 hit tests ignore inherited Transform scale. Scale the layout
    // itself so rendered slots, hover bounds and drag targets stay aligned.
    let scale = if y.inventory {
        (win.width() / width)
            .min(win.height() / 640.)
            .clamp(0.01, if session.active {1.46}else{1.})
    } else {
        1.
    };
    let scale = if session.active && !y.inventory {
        ui_scale.0.min(scale)
    } else {
        scale
    };
    if ui_scale.0 != scale {
        ui_scale.0 = scale;
    }
    if !show_loot {
        *scroll = 0.;
    } else if !buttons.iter().any(|(slot,_,_,_,_,hover,_,_)| {
        *hover != Interaction::None && slot.is_some_and(|s| inventory::grid_cell(s.0).is_some() || (5..20).contains(&s.0))
    }) {
        let unit = match wheel.unit {
            bevy::input::mouse::MouseScrollUnit::Line => 1.,
            bevy::input::mouse::MouseScrollUnit::Pixel => 59.,
        };
        *scroll -= wheel.delta.y / unit;
    }
    *scroll = scroll.clamp(0., y.nearby.len().saturating_sub(rows) as f32);
    let first = scroll.round() as usize;
    let nearby = |row: usize| y.nearby.get(first + row);
    let cart_header = |row| nearby(row).is_some_and(|n| matches!(n.town_source(), Some(town_pack::TownLoot::Cart(_, None))));
    let equipped = |id: usize| match id {
        inventory::BACKPACK | inventory::WAIST => f.wearing_bag(id).then_some(f.bag_icon(usize::from(id==inventory::WAIST))),
        _ => f.bag[14 + id],
    };
    let item_at = |i| y.slot_item(i);
    let fish_at = |i: usize| {
        if i >= LOOT_START { y.source_entry(i - LOOT_START).and_then(|n| n.fish) }
        else { f.fish_slots.get(&i).copied() }
    };
    let states = town_health::limb_states(town.as_deref(), &session, &wounds);
    let percent = |i: usize| 100. * f.parts[i] as f32 / health::MAX[i] as f32;
    let hovered = limbs
        .iter()
        .find(|(_, v)| **v != Interaction::None)
        .map(|(l, _)| l.0)
        .or(y.hover_part);
    let right=y.open_bag.unwrap_or(0);
    let right_kind=f.bag_icon(right);
    let backpack=y.open_bag.is_some() && carry::bag_type(right)==0;
    let inspected = if let Some((id,_))=y.parent_bag() && y.left_selected {
        inventory::DRAG_GRID+id*carry::STRIDE+y.parent_focus
    } else {y.open_bag.map_or(y.inspected, |_| inventory::GRID + y.bag_focus)};
    let mut focus = inspected;
    let bags = f.containers();
    let mut tip = None;
    let mut hover_bag = None;
    let mut hover_loot = None;
    let mut hover_crate = false;
    let mut bag_slot = None;
    let one = keys.is_some_and(|k|k.any_pressed([KeyCode::ShiftLeft,KeyCode::ShiftRight]));
    let tint = |dst:Option<usize>, gear:Option<usize>, bg:&mut BackgroundColor, line:&mut BorderColor| {
        if let Some(src) = y.drag && y.inventory && !y.health_tab && !session.placing && (dst.is_some() || gear.is_some()) {
            let valid=y.preview_drop(src,dst,gear,one,town.as_ref().map(|t|&t.map)).is_some();
            let (fill,edge)=if valid {(0x205638,0x75f390)} else {(0x6e292d,0xff7373)};
            bg.0=rgb(fill);
            line.0=rgb(edge);
        }
    };
    for (slot, row, quick, tab, gear, hover, mut bg, mut line) in &mut buttons {
        let over = *hover != Interaction::None;
        let held = slot.as_ref().is_some_and(|s| s.0 < 5 && y.hotbar_source(s.0) == inventory::HAND);
        let mut drop_slot=None;
        let active = if let Some(mut s) = slot {
            if (inventory::TAB_BASE..inventory::TAB_BASE + 7).contains(&s.0) {
                if let Some(&id) = bags.get(s.0 - inventory::TAB_BASE) {
                    if over {
                        hover_bag = Some(id);
                        if carry::bag_type(id) == 0 && let Some(pack) = f.pocket(id) {
                            tip = Some(pack_tip(pack.kind(), Some(pack)));
                        }
                    }
                    let selected = y.open_bag.unwrap_or(carry::POCKETS) == id;
                    line.0 = if over || selected {
                        GOLD
                    } else {
                        match id {
                            0 => rgb(0x8eae68),
                            1 => rgb(0xda8347),
                            _ => rgb(0xbd5d70),
                        }
                    };
                    bg.0 = if over || selected {
                        rgb(0x493e27)
                    } else {
                        rgb(0x171d1b)
                    };
                }
                if over {tint(Some(s.0),None,&mut bg,&mut line);}
                continue;
            }
            if s.0 >= CRATE_SLOT {
                hover_crate = over;
                s.0 = CRATE_SLOT + target.unwrap_or_default();
                bg.0 = if over { rgb(0x346454) } else { rgb(0x213e39) };
                line.0 = if over { GOLD } else { GREEN };
                if over {tint(Some(s.0),None,&mut bg,&mut line);}
                continue;
            }
            if let Some(row) = row {
                s.0 = LOOT_START + first + row.0;
                if over && row.0 < rows { hover_loot = Some(row.0); }
            }
            if over {
                drop_slot=Some(y.visible_slot(s.0));
                focus = y.hotbar_source(y.visible_slot(s.0));
                if let Some(item) = item_at(focus) && carry::bag_slot(item) == inventory::BACKPACK {
                    tip = Some(if focus >= LOOT_START {
                        let entry = y.source_entry(focus - LOOT_START);
                        pack_tip(item, entry.as_ref().and_then(|n| n.payload.as_ref()))
                    } else {
                        pack_tip(item, f.pack.as_ref())
                    });
                }
            }
            if quick {
                y.hotbar_source(s.0) == inventory::HAND
                    || (s.0 == y.selected && f.bag[inventory::HAND].is_none() && !f.bag[s.0].is_some_and(|id| id == 4 || inventory::hand_item(id)))
            } else {
                (s.0 < 5 && y.hotbar_source(s.0) == inventory::HAND)
                    || y.visible_slot(s.0) == inspected
                    || (session.active
                        && s.0 < LOOT_START
                        && item_at(y.visible_slot(s.0)).is_some_and(|id| f.favorite(id)))
            }
        } else if let Some(tab)=tab {
            tab.0==0 || tab.0==if !y.health_tab {1} else if bio {4} else if y.needs_tab {3} else {2}
        } else if let Some(g) = gear {
            if over {
                if matches!(g.0, inventory::BACKPACK | inventory::WAIST) {
                    if g.0 == inventory::BACKPACK && let Some(item) = equipped(g.0) {
                        tip = Some(pack_tip(item, f.pack.as_ref()));
                    }
                    bag_slot = Some(f.bag_icon(usize::from(g.0==inventory::WAIST)));
                } else {
                    focus = 14 + g.0;
                }
            }
            equipped(g.0).is_some()
        } else {
            continue;
        };
        bg.0 = if over {
            rgb(0x493e27)
        } else if tab.is_some() {
            if active { rgb(0x493e27) } else { Color::NONE }
        } else if held {
            rgb(0x493e27)
        } else if gear.is_some() && active {
            rgb(0x2b342d)
        } else if active {
            rgb(0x202825)
        } else {
            rgb(0x171d1b)
        };
        line.0 = if active && !held && !over && !quick && gear.is_none() && tab.is_none() {
            GOLD
        } else if over || active {
            GOLD
        } else if tab.is_some() {
            Color::NONE
        } else {
            rgb(0x54594c)
        };
        if over {tint(drop_slot,gear.map(|g|g.0),&mut bg,&mut line);}
    }
    let source = |i, _: bool| y.hotbar_source(y.visible_slot(i));
    for (part, quick, mut node, image, bg) in &mut layout {
        let visible = match *part {
            LayoutPart::PackTip => {
                if tip.is_some() && y.inventory && !y.health_tab && y.drag.is_none()
                    && let Some(cursor) = win.cursor_position() {
                    let pos = cursor / scale;
                    let screen = win.size() / scale;
                    let x = if pos.x + 332. <= screen.x { pos.x + 16. } else { pos.x - 332. };
                    node.left = Val::Px(x.max(0.));
                    node.top = Val::Px((pos.y - 22.).clamp(0., (screen.y - 86.).max(0.)));
                    true
                } else {
                    false
                }
            }
            LayoutPart::Panel => {
                node.width = Val::Px(width);
                let space = win.size() / scale;
                let min=vec2(0.,if session.active {53.}else{0.});
                let max = (space - vec2(width, 520.)).max(min);
                let mut pos = drag
                    .pos
                    .unwrap_or((space - vec2(width, if session.active {467.} else {680.})) * 0.5)
                    .clamp(min, max);
                if !mouse.pressed(MouseButton::Left) || !y.inventory {
                    drag.grab = None;
                }
                if y.inventory
                    && let Some(cursor) = win.cursor_position().map(|p| p / scale)
                {
                    let offset = cursor - pos;
                    let x = offset.x - (width - 650.);
                    let drag_title=if session.active {
                        (0.0..200.).contains(&offset.x) && (-52.0..0.).contains(&offset.y)
                    } else {
                        (110.0..592.).contains(&x) && (7.0..56.).contains(&offset.y)
                    };
                    if mouse.just_pressed(MouseButton::Left) && drag_title && session.menu.is_none()
                        && !session.book.open && y.drag.is_none() {
                        drag.grab = Some(offset);
                    }
                    if let Some(grab) = drag.grab {
                        pos = (cursor - grab).clamp(min, max);
                        drag.pos = Some(pos);
                    }
                }
                node.left = Val::Px(pos.x);
                node.top = Val::Px(pos.y);
                y.inventory
            }
            LayoutPart::LoadTrack=>{node.left=Val::Px(49.-spread*0.5);session.active}
            LayoutPart::LoadBar=>{
                let load=f.weight()/carry::LIMIT;
                node.width=Val::Percent((load*100.).clamp(0.,100.));
                bg.unwrap().0=if load>1.{rgb(0xe68362)}else{GOLD};
                true
            }
            LayoutPart::HeaderBand => {
                node.left=Val::Px(7.-spread);
                node.width=Val::Px(636.+spread);
                true
            }
            LayoutPart::Pane(left,split) => {
                node.left=Val::Px(if left {7.-spread} else {split+5.-spread*0.5});
                node.width=Val::Px((if left {split-7.} else {638.-split})+spread*0.5);
                true
            }
            LayoutPart::Slide(x,factor) => {
                node.left=Val::Px(x-factor*spread);
                true
            }
            LayoutPart::BackButton => {
                node.left=Val::Px(17.-spread);
                (!session.active && y.health_tab) || (!y.health_tab && y.open_bag.is_some())
            }
            LayoutPart::Viewer => {
                let target = if !y.health_tab && let Some(id)=y.open_bag {
                    // Track the selected icon from its actual side of the portrait.
                    let start=match id {
                        0|1=>542.,
                        _=>if bags.iter().filter(|&&b|b>=2 && b!=carry::POCKETS).nth(1)==Some(&id) {474.} else {407.}
                    };
                    let w=43.+128.*t;
                    let h=w*159./120.;
                    let x=start+(505.-start)*t-spread*0.25;
                    let start_y=if id<2 {129.+45.*id as f32} else {129.};
                    rect(x-w*0.5,start_y+(161.-start_y)*t-h*0.5,w,h)
                } else {rect(
                    371. - 37. * t-spread*0.25,
                    168. - 65. * t,
                    148. + 106. * t,
                    196. + 140. * t,
                )};
                if node.width != target.width || node.left != target.left || node.top != target.top {
                    *node = target;
                }
                true
            }
            LayoutPart::Outfit => {
                node.left=Val::Px(-spread*0.25);
                y.open_bag.is_none()
            }
            LayoutPart::BagView => {
                node.left=Val::Px(-spread*0.25);
                y.open_bag.is_some()
            }
            LayoutPart::Straps => backpack,
            LayoutPart::Socket(i)=>i<carry::sockets(right_kind).len(),
            LayoutPart::EmptyNearby => y.nearby.is_empty() && target.is_none(),
            LayoutPart::TownTabs => session.active,
            LayoutPart::YardClose => !session.active,
            LayoutPart::SheetHeader => session.active,
            LayoutPart::Details(needs) => {
                node.left=Val::Px(-0.75*spread);
                !bio && needs == y.needs_tab
            }
            LayoutPart::BioTab=>false,
            LayoutPart::Bio=>{node.left=Val::Px(-0.75*spread);bio}
            LayoutPart::TraitBar(i)=>{node.width=Val::Px(45.*traits[i] as f32);true}
            LayoutPart::NeedBar(i) => {
                let v = session.needs[i];
                node.width = Val::Px(101. * v.clamp(0., 100.) / 100.);
                bg.unwrap().0 = if v < 20. {
                    rgb(0xef9871)
                } else if v < 50. {
                    GOLD
                } else {
                    GREEN
                };
                true
            }
            LayoutPart::Page(health) => health == y.health_tab,
            LayoutPart::YardLabel(i) => i == 3 || !y.inventory,
            LayoutPart::Pickup => y.pickup && !y.inventory,
            LayoutPart::LootPanel => {
                node.left=Val::Px(7.-spread);
                if session.active {t < 1.} else {show_loot}
            }
            LayoutPart::ParentSocket(i)=>y.parent_bag().is_some_and(|(id,_)|id==0 && i<carry::sockets(f.bag_icon(id)).len()),
            LayoutPart::ParentPane=>y.parent_bag().is_some(),
            LayoutPart::ParentCell(k)=>y.parent_bag().is_some_and(|(parent,_)|k+y.parent_offset()<f.grid_len(parent)),
            LayoutPart::GridPane(packed) => {
                if packed {
                    node.left=Val::Px(345.+spread*0.5);
                    node.width=Val::Px(320.);
                }
                if packed {y.open_bag.is_some()} else {y.parent_bag().is_none()}
            }
            LayoutPart::PocketCell(k) => k + y.pocket_page_index()*inventory::POCKET_PAGE < f.pocket_cells(),
            LayoutPart::BagCell(k) => y.open_bag.is_some_and(|id| k + y.bag_offset() < f.grid_len(id)),
            LayoutPart::BagTab(k) => {
                let first = bags.iter().position(|&id| id >= 2 && id != carry::POCKETS).unwrap_or(bags.len());
                let i = k.saturating_sub(first);
                node.left = Val::Px(387. + 67.*i as f32-spread*0.25);
                node.top = Val::Px(109.);
                session.active && y.open_bag.is_none() && k>=first && i<2 && bags.get(k).is_some()
            }
            LayoutPart::CrateTarget => target.is_some(),
            LayoutPart::LootRow(row) => {
                let indent = if nearby(row).and_then(branch).is_some() { 44. } else { 0. };
                node.left = Val::Px(7. + indent);
                node.width = Val::Px(223. - indent);
                row < rows && nearby(row).is_some()
            }
            LayoutPart::Branch(row, vertical) => {
                let group = nearby(row).and_then(branch);
                if vertical {
                    let continues = group.is_some() && nearby(row + 1).and_then(branch) == group && row + 1 < rows;
                    node.height = Val::Px(if continues { 59. } else { 34. });
                }
                group.is_some()
            }
            LayoutPart::BagIcon(k) => {
                if let Some(&id) = bags.get(k) {
                    storage_icon(f,&mut image.unwrap(), id, &icons, &atlas);
                    true
                } else { false }
            }
            LayoutPart::LootIcon(row) if nearby(row).is_some_and(|n| n.count == 0) => {
                use town_pack::TownLoot::*;
                let n = nearby(row).unwrap();
                let mut img = image.unwrap();
                img.rect = None;
                let kind = n.label.split(" #").next().unwrap_or("");
                match n.town_source() {
                    Some(Pack(id, _)) => storage_icon(f,&mut img, id, &icons, &atlas),
                    Some(Cart(..)) => img.image = icons.0[CART_ICON].clone(),
                    Some(Furniture(..)) if kind != "Crate" && let Some((handle, tile)) = atlas.build(kind) => {
                        img.image = handle;
                        img.rect = Some(tile);
                    }
                    _ => img.image = icons.0[CRATE_ICON].clone(),
                }
                true
            }
            LayoutPart::HandOverflow => {
                f.bag[inventory::HAND].is_some() && f.bag[y.selected].is_some()
            }
            LayoutPart::Badge(i) => {
                let i = source(i, quick);
                item_at(i).is_some_and(|id|items::CATALOG[id].stack || id == 1 || items::armor_slot(id).is_some() || matches!(id,inventory::CUP|inventory::CASE|inventory::CANTEEN) || y.parent_anchor(i)) && y.drag != Some(i)
            }
            LayoutPart::Meter(i, w) => {
                let pct = percent(i);
                node.width = Val::Px(w * pct.clamp(0., 100.) / 100.);
                bg.unwrap().0 = if states[i].bleeding { rgb(0xff625d) } else if states[i].hurt || (pct < 100. && !states[i].dressed) { GOLD } else { GREEN };
                true
            }
            LayoutPart::Row(i) => {
                bg.unwrap().0 = if hovered == Some(i) {
                    rgb(0x493e27)
                } else if states[i].bleeding {
                    rgb(0x582527)
                } else {
                    rgb(0x202825)
                };
                true
            }
            _ => {
                let item = match *part {
                    LayoutPart::LootIcon(row) => {
                        nearby(row).filter(|_| y.drag != Some(LOOT_START + first + row)).map(|loot| loot.item)
                    }
                    LayoutPart::SelectedArt => item_at(y.drag.unwrap_or(focus)),
                    LayoutPart::Icon(i) => {
                        let i = source(i, quick);
                        item_at(i).filter(|_| y.drag != Some(i))
                    }
                    LayoutPart::Equipped(id) => {
                        equipped(id).filter(|_| id > 11 || y.drag != Some(14 + id))
                    }
                    _ => win.cursor_position().and_then(|p| {
                        let center = p / scale;
                        node.left = Val::Px(center.x - 32.);
                        node.top = Val::Px(center.y - 32.);
                        y.drag.and_then(item_at)
                    }),
                };
                if let Some(item) = item {
                    let mut img = image.unwrap();
                    if let Some((image, rect)) = atlas.item(item) {
                        img.image = image;
                        img.rect = Some(rect);
                    } else {
                        img.rect = None;
                        if let Some(handle)=icons.0.get(item) && img.image != *handle {
                            img.image = handle.clone();
                        }
                    }
                    true
                } else {
                    false
                }
            }
        };
        let display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (caption, quick, mut text, mut color) in &mut labels {
        let value = match *caption {
            Caption::Bio(0)=>String::new(),
            Caption::Bio(6)=>String::new(),
            Caption::Bio(i)=>format!("{}/5",traits[i-1]),
            Caption::DetailsTitle => if bio {"Bio    ·    ←  Contestants  →"} else if y.needs_tab {
                "Wants & Needs"
            } else {
                "Health"
            }
            .into(),
            Caption::SheetOwner => session.name.clone(),
            Caption::Need(i) => format!("{:.0}%", session.needs[i]),
            Caption::Wants => wants(&session.needs),
            Caption::Owner if bio=>String::new(),
            Caption::Owner if !y.health_tab && y.open_bag.is_some() => String::new(),
            Caption::Owner => {
                if session.active {
                    session.name.clone()
                } else {
                    "Rowan".into()
                }
            }
            Caption::Count(i) if inventory::grid_cell(i).is_some() => {
                if y.parent_anchor(y.visible_slot(i)) {"Open".into()} else {
                y.bag_entry(y.visible_slot(i)).map_or_else(String::new, |l| {
                    if items::armor_slot(l.item).is_some() {
                        format!("{}/3", l.wear)
                    } else if l.item == inventory::CASE {
                        format!("{}/3", carry::ring_count(l.wear))
                    } else if matches!(l.item,inventory::CUP|inventory::CANTEEN) {
                        format!("{}/3", l.wear)
                    } else {
                        l.count.to_string()
                    }
                })
            }}
            Caption::Count(i) => match item_at(source(i, quick)) {
                Some(inventory::ROCK) => f.rocks.to_string(),
                Some(item @ inventory::GRAIN..=inventory::APPLE) => {
                    f.food[item - inventory::GRAIN].to_string()
                }
                Some(inventory::BONE) => f.bones.to_string(),
                Some(id @ inventory::LOG..=inventory::STICK) => {
                    f.wood[id - inventory::LOG].to_string()
                }
                Some(4) => f.bandages.to_string(),
                Some(inventory::BAIT) => f.bait.to_string(),
                Some(item @ (inventory::COTTON..=inventory::STRING)) => {
                    f.fibers[item - inventory::COTTON].to_string()
                }
                Some(inventory::BERRIES) => f.berries.to_string(),
                Some(inventory::BLUEBERRIES) => f.blueberries.to_string(),
                Some(inventory::BLACKBERRIES) => f.blackberries.to_string(),
                Some(inventory::EGG) => f.eggs.to_string(),
                Some(inventory::BIRD_NEST) => f.nests.to_string(),
                Some(inventory::LEAF) => f.leaves.to_string(),
                Some(item) if inventory::seed_slot(item).is_some() =>
                    f.seeds[inventory::seed_slot(item).expect("known seed")].to_string(),
                Some(item @ (inventory::HERB | inventory::MEDICINE | inventory::MEDKIT)) =>
                    f.portable_stacks.get(&item).copied().unwrap_or(0).to_string(),
                Some(inventory::BONE_DUST) => f.bone_dust.to_string(),
                Some(inventory::FLOUR) => f.flour.to_string(),
                Some(inventory::COOKED_MEAT) => f.cooked_meat.to_string(),
                Some(inventory::BREAD) => f.bread.to_string(),
                Some(1 | 5) => f.arrows.to_string(),
                Some(id) if items::armor_slot(id).is_some() => format!("{}/3", f.wear_at(source(i,quick))),
                Some(_) => "1".into(),
                None => String::new(),
            },
            Caption::Condition(i) => {
                if f.bag[i].is_some() && y.drag != Some(i) {
                    let wear = f.wear_at(i);
                    color.0 = if wear <= 1 { rgb(0xef9871) } else { GREEN };
                    format!("{wear}/3")
                } else {
                    String::new()
                }
            }
            Caption::PackTip => tip.take().unwrap_or_default(),
            Caption::BagHover => hover_bag.filter(|_| bags.len() <= 3).map_or_else(String::new, |id| {
                format!("{}\n{}", f.bag_name(id), f.capacity_label(id).split("  |").next().unwrap())
            }),
            Caption::PocketHint => if let Some(stats) = fish_at(y.drag.unwrap_or(focus)) {
                format!("{}    •    {} meat\nRight-click to release near water or drop for axe.", stats.details(), stats.meat())
            } else if y.parent_bag().is_some() {
                "Shift-click to move between bags. Back returns to the outer bag.".into()
            } else if y.open_bag.is_some() {
                "Shift-click to move a stack across. Shift-drag to move one.".into()
            } else {
                "Shift-click gear to equip or unequip. Shift-drag to move one.".into()
            },
            Caption::ParentLabel(i)=>carry::sockets(f.bag_icon(0)).get(i).copied().unwrap_or("").into(),
            Caption::SocketLabel(i)=>carry::sockets(right_kind).get(i).copied().unwrap_or("").into(),
            Caption::BagHint => if backpack {
                match right_kind {
                    inventory::SCOUT=>"Water loop - cup or canteen",
                    _=>"Flex - torch, cup, canteen, cloth, rock or apple"
                }.into()
            } else { "Drag between pockets and storage".into() },
            Caption::PocketTitle if y.parent_bag().is_some()=> {
                let parent=y.parent_bag().unwrap().0;
                let pages=f.grid_len(parent).div_ceil(carry::PAGE);
                let page=if pages>1 {format!("    {} / {}",y.parent_offset()/carry::PAGE+1,pages)} else {String::new()};
                format!("{}    {}{page}",f.bag_name(parent),f.capacity_label(parent).split("  |").next().unwrap())
            }
            Caption::PocketTitle => {
                let pages=f.pocket_pages();
                let page=if pages>1 { format!("    {} / {}",y.pocket_page_index()+1,pages) } else {String::new()};
                if session.active {format!("Pockets    {}{page}",f.capacity_label(carry::POCKETS))}
                else {"Inventory".into()}
            }
            Caption::BagTitle => y.open_bag.map_or_else(String::new,|id|format!("{}    {}",f.bag_name(id),f.capacity_label(id).split("  |").next().unwrap())),
            Caption::BagPage => {
                if y.bag_pages() > 1 {
                    format!("Page {} / {}    Wheel or PgUp / PgDn", y.bag_offset()/carry::PAGE+1, y.bag_pages())
                } else { String::new() }
            }
            Caption::Carry => {
                if !session.active {
                    "Inventory".into()
                } else {
                    let w = f.weight();
                    let speed = f.carry_speed();
                    let state = if speed < 1. {
                        "Heavy"
                    } else {
                        "Carry"
                    };
                    color.0 = if speed < 1. {
                        Color::srgb(1., 0.58, 0.36)
                    } else {
                        GOLD
                    };
                    format!(
                        "{state}   {w:.1}/{:.0} kg   Speed {:.0}%",
                        carry::LIMIT,
                        speed * 100.
                    )
                }
            }
            Caption::LootName(row) => nearby(row).map_or_else(String::new, |loot| {
                use town_pack::TownLoot::*;
                if loot.count == 0 {
                    if hover_loot!=Some(row) && !cart_header(row) {return loot.label.split("  ").next().unwrap_or("").to_string();}
                    return match loot.town_source() {
                        Some(Cart(..)) if y.drag.is_some() => "Drop into cart",
                        Some(Cart(i, _)) if hover_loot != Some(row) => return format!("Cart #{}", i + 1),
                        Some(Cart(..)) if one => "Remove box",
                        Some(Cart(..)) => "Fit box (2 wood)",
                        Some(Pack(..)) => "Drag to pack",
                        _ => "Drag to store",
                    }.into();
                }
                let name = match loot.town_source() {
                    Some(Wood(name)) => name,
                    _ => NAMES[loot.item],
                };
                format!("{name} x{}", loot.count)
            }),
            Caption::LootSource(row) if hover_loot == Some(row) || cart_header(row) => nearby(row).map_or_else(String::new, |loot| {
                if cart_header(row) {
                    return loot.label.split_once("  ").map_or_else(|| loot.label.clone(), |(_, detail)| detail.to_string());
                }
                if let Some(fish) = loot.fish { return fish.details(); }
                let status = items::status(loot.item, loot.wear);
                if loot.count > 0 && !status.is_empty() { status } else { loot.label.clone() }
            }),
            Caption::LootSource(_) => String::new(),
            Caption::CrateTarget if !hover_crate => String::new(),
            Caption::CrateTarget => target.map_or_else(String::new, |id| {
                let action = if y
                    .nearby
                    .iter()
                    .any(|n| n.crate_id().is_some_and(|k| k != id))
                {
                    "Click to switch crates"
                } else {
                    "Drop items here"
                };
                format!("Store in Crate {}\n{action}", id + 1)
            }),
            Caption::LootHint => {
                if session.active {
                    let filter = match session.filter {
                        town_pack::Filter::Pile(_) => "Pile".into(),
                        town_pack::Filter::Cart(i) => format!("Cart #{}", i + 1),
                        town_pack::Filter::Pack(id) => f.bag_name(id).into(),
                        town_pack::Filter::All => "All".into(),
                        town_pack::Filter::Furniture(i) => format!("Store #{}", i + 1),
                        town_pack::Filter::Ground => "Ground".into(),
                        town_pack::Filter::Body(id) => format!("Body #{}", id + 1),
                    };
                    if let Some(progress) = session.progress() {
                        progress
                    } else if y.nearby.is_empty() {
                        "Nothing nearby".into()
                    } else {
                        nearby_hint(filter, y.nearby.iter().filter(|v| v.count > 0).count())
                    }
                } else {
                    let hint = "Click 1   Shift-click stack";
                    if y.nearby.len() > rows {
                        format!(
                            "{hint}\nScroll   {}-{} of {}",
                            first + 1,
                            first + rows,
                            y.nearby.len()
                        )
                    } else {
                        hint.into()
                    }
                }
            }
            Caption::Pickup if target.is_some() && y.loot_prompt => "E  Open crate".into(),
            Caption::Pickup if y.loot_prompt => "E  Loot nearby".into(),
            Caption::Pickup => match y.pickup_item {
                Some(5) | None => "E  Recover arrow".into(),
                Some(id) => format!("E  Pick up {}", NAMES[id]),
            },
            Caption::Dressings => format!(
                "Bandages   x {}",
                u16::from(f.bandages).saturating_add(f.packed_count(4))
            ),
            Caption::Feedback => {
                let hint = if !y.care_note.is_empty() {
                    y.care_note
                } else if y.hover_arrow.is_some() {
                    "Click arrow to pull"
                } else if session.active && f.loss==0. && f.fractures.iter().any(|v|*v>0.5) {
                    "Stand still + hold F   /   1 stick + 1 bandage"
                } else if session.active && f.loss > 0. && f.hp > 0 {
                    "Hold F for self   /   V for nearby"
                } else if session.active && !session.patient_hint.is_empty() {
                    session.patient_hint.as_str()
                } else {
                    "Drag to turn   \u{b7}   Hover to inspect"
                };
                if session.active {
                    if f.hp <= 0 {
                        "Deceased".into()
                    } else {
                        format!(
                            "{} HP   |   Blood {:.0}%   |   Loss {:.1}/s\n{hint}",
                            f.hp, f.blood, f.loss
                        )
                    }
                } else {
                    hint.into()
                }
            }
            Caption::Selection => {
                if session.active
                    && y.note_time > 0.
                    && !y.care_note.is_empty()
                    && hover_bag.is_none()
                {
                    y.care_note.into()
                } else if let Some(item) = bag_slot {
                    let action = if f.wearing_bag(item) {
                        "Click to open"
                    } else if f.bag.contains(&Some(item)) {
                        "Click to equip"
                    } else {
                        "Empty slot"
                    };
                    format!("{}  -  {action}", NAMES[item])
                } else if let Some(id) = hover_bag.filter(|_| bags.len() > 3) {
                    format!(
                        "{}  {}",
                        f.bag_name(id),
                        f.capacity_label(id).split("  |").next().unwrap()
                    )
                } else {
                    let i = y.drag.unwrap_or(focus);
                    item_at(i).map_or_else(
                        || "Empty slot".into(),
                        |id| {
                            if let Some(stats) = fish_at(i) {
                                return stats.inventory_label(NAMES[id]);
                            }
                            if items::armor_slot(id).is_some() {
                                let wear = if i >= LOOT_START {
                                    y.source_entry(i - LOOT_START).map_or(0, |n| n.wear)
                                } else {
                                    f.wear_at(i)
                                };
                                format!("{}   -   Durability {wear}/3", NAMES[id])
                            } else {
                                if let Some(n) = y.bag_entry(i) {
                                    if matches!(carry::bag_slot(id),inventory::BACKPACK|inventory::WAIST) {
                                        format!("{}  -  {}",NAMES[id],if y.parent_anchor(i) {"Open"} else {"Double-click to open"})
                                    } else {format!("{}  {}", NAMES[id], items::status(id, n.wear))}
                                } else if i == inventory::HAND {
                                    format!("In hand - {}", NAMES[id])
                                } else if session.active
                                    && inventory::is_pocket(i)
                                    && matches!(
                                        id,
                                        inventory::RATION
                                            | inventory::APPLE
                                            | inventory::BERRIES..=inventory::BLACKBERRIES
                                            | inventory::BREAD
                                            | inventory::COOKED_MEAT
                                            | inventory::MEAT
                                            | inventory::CASE
                                            | inventory::CUP | inventory::CANTEEN
                                    )
                                {
                                    format!("{}  {}", NAMES[id], items::status(id, f.wear_at(i)))
                                } else {
                                    if session.active && i < LOOT_START {
                                        let mut copy = f.clone();
                                        let weight = copy.take_slot(i).map_or(0., |l| l.mass());
                                        let star = if f.favorite(id) {
                                            "* "
                                        } else {
                                            ""
                                        };
                                        format!("{star}{}   {weight:.2} kg", NAMES[id])
                                    } else {
                                        NAMES[id].into()
                                    }
                                }
                            }
                        },
                    )
                }
            }
            Caption::Injury(i) => {
                let state = states[i];
                let (status, tint) = if state.bleeding {
                    ("BLEEDING", rgb(0xff9289))
                } else if state.hurt {
                    ("Hurt", GOLD)
                } else if state.splinted {
                    ("Splinted", GREEN)
                } else if state.dressed {
                    ("Bandaged", GREEN)
                } else if percent(i) < 100. {
                    ("Hurt", GOLD)
                } else {
                    ("", GREEN)
                };
                color.0 = tint;
                status.into()
            }
            Caption::Limb(i) => {
                color.0 = if states[i].bleeding {
                    rgb(0xff9289)
                } else if hovered == Some(i) || states[i].hurt || (percent(i) < 100. && !states[i].dressed) {
                    GOLD
                } else {
                    GREEN
                };
                format!("{:.0}%", percent(i))
            }
            Caption::Inspect if session.active && !session.patient_hint.is_empty() && f.loss>0. && hovered.is_none()=>session.patient_hint.clone(),
            
            Caption::Inspect => {
                if session.active && let Some(info)=town.as_ref().and_then(|t|t.map.objects.get(session.owner?)).and_then(|o|crate::town_health::inspect(o,hovered)){
                    info
                } else {
                let i = hovered.unwrap_or(0);
                format!(
                    "{} - {} / {} HP - {}",
                    health::LABEL[i],
                    f.parts[i],
                    health::MAX[i],
                    if f.protected(i) {
                        "Armored"
                    } else {
                        "Unarmored"
                    }
                )
                }
            }
        };
        let value=if !quick && matches!(caption,Caption::Count(_)) && value.parse::<u32>().is_ok() {format!("x{value}")}else{value};
        if text.0 != value {
            text.0 = value;
        }
    }
}

fn wants(values: &[f32; 9]) -> String {
    const WANTS: [&str; 9] = [
        "A meal",
        "A drink of water",
        "Some sleep",
        "A trip to the toilet",
        "A comfortable seat",
        "Something fun to do",
        "A chat with a neighbor",
        "A wash",
        "A moment to catch my breath",
    ];
    let mut order = [0, 1, 2, 3, 4, 5, 6, 7, 8];
    order.sort_by(|&a, &b| values[a].total_cmp(&values[b]));
    let [a, b, ..] = order;
    if values[a] >= 50. {
        "All needs met".into()
    } else if values[b] >= 50. {
        WANTS[a].into()
    } else {
        format!("{}\n{}", WANTS[a], WANTS[b])
    }
}

#[test]
fn wants_follow_lowest_unmet_needs() {
    let mut v = [50.; 9];
    assert_eq!(wants(&v), "All needs met");
    v[6] = 49.;
    assert_eq!(wants(&v), "A chat with a neighbor");
    v[1] = 10.;
    v[2] = 15.;
    assert_eq!(wants(&v), "A drink of water\nSome sleep");
}

fn nearby_hint(filter: String, count: usize) -> String {
    format!("[ ] {filter} ({count})    T Take all\nShift-click to transfer")
}
