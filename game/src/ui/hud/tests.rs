use super::*;

#[test]
fn hotbar_shows_hand_without_duplicating_or_hiding_pocket_items() {
    use inventory::*;
    let mut app = hud_test_app();
    {
        let mut s = app.world_mut().resource_mut::<town_pack::Session>();
        s.active = true;
        let y = &mut s.yard;
        y.selected = 0;
        y.f[0].bag[0] = None;
        y.f[0].bag[HAND] = Some(1);
        y.f[0].arrows = 17;
    }
    app.update();
    let w = app.world_mut();
    let bow = Some(w.resource::<town_icons::Icons>().item(1).unwrap().1);
    for (part, node, image, _quick) in w
        .query::<(&LayoutPart, &Node, Option<&ImageNode>, Has<Quick>)>()
        .iter(w)
    {
        match part {
            LayoutPart::Icon(0) => {
                assert_ne!(node.display, Display::None);
                assert_eq!(image.unwrap().rect, bow);
            }
            LayoutPart::HandOverflow => {
                assert_eq!(node.display, Display::None)
            }
            _ => {}
        }
    }
    let gold = w.query::<(&Slot, &BorderColor)>().iter(w)
        .filter(|(slot, border)| slot.0 == 0 && border.0 == GOLD).count();
    assert_eq!(gold, 2);
    let count = w
        .query_filtered::<(&Caption, &Text), With<Quick>>()
        .iter(w)
        .find(|(c, _)| matches!(c, Caption::Count(0)))
        .unwrap()
        .1;
    assert_eq!(count.0, "17");
    w.resource_mut::<town_pack::Session>().yard.f[0].bag[0] = Some(SWORD);
    app.update();
    let w = app.world_mut();
    let sword = Some(w.resource::<town_icons::Icons>().item(SWORD).unwrap().1);
    for (part, node, image) in w
        .query::<(&LayoutPart, &Node, Option<&ImageNode>)>()
        .iter(w)
    {
        match part {
            LayoutPart::HandOverflow => assert_ne!(node.display, Display::None),
            LayoutPart::Icon(0) => assert_eq!(image.unwrap().rect, sword),
            LayoutPart::Icon(HAND) => assert_eq!(image.unwrap().rect, bow),
            _ => {}
        }
    }
}

#[cfg(test)]
fn hud_test_app() -> App {
    let mut app = App::new();
    app.init_resource::<Assets<Image>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Yard>()
        .init_resource::<town_pack::Session>()
        .init_resource::<town_icons::Icons>()
        .init_resource::<AccumulatedMouseScroll>()
        .init_resource::<UiScale>()
        .add_systems(Startup, setup)
        .add_systems(Update, update_slots);
    app.world_mut().spawn(Window::default());
    app
}

#[test]
fn bag_tabs_and_worn_items_use_model_tiles() {
    use inventory::*;
    let mut app = hud_test_app();
    {
        let mut s = app.world_mut().resource_mut::<town_pack::Session>();
        s.active = true;
        s.yard.inventory = true;
        let f = &mut s.yard.f[0];
        f.pack = carry::starter();
        f.waist = carry::starter();
        f.bag[8] = Some(CASE);
        f.bag[21] = Some(7);
    }
    app.update();
    let w = app.world_mut();
    let mut query = w.query::<(&LayoutPart, &ImageNode)>();
    let atlas = w.resource::<town_icons::Icons>();
    let mut seen = 0;
    for (part, image) in query.iter(w) {
        let item = match *part {
            LayoutPart::BagIcon(1) => BACKPACK,
            LayoutPart::BagIcon(2) => WAIST,
            LayoutPart::BagIcon(3) => CASE,
            LayoutPart::Equipped(id @ (BACKPACK | WAIST | 7)) => id,
            _ => continue,
        };
        let (handle, rect) = atlas.item(item).unwrap();
        assert_eq!(image.image, handle);
        assert_eq!(image.rect, Some(rect));
        seen += 1;
    }
    assert_eq!(seen, 6);
    assert_ne!(atlas.rect("Chest"), Some(atlas.item(7).unwrap().1));
}

#[test]
fn container_zoom_starts_at_each_worn_icon_and_fills_the_same_sheet() {
    let mut app=hud_test_app();
    for (id,origin) in [(0,542.),(1,542.)] {
        for t in [0.,0.5,1.] {
            let mut s=app.world_mut().resource_mut::<town_pack::Session>();
            s.active=true;
            s.yard.inventory=true;
            s.yard.open_bag=Some(id);
            s.yard.zoom_health=t;
            app.update();
            let w=app.world_mut();
            for (part,node) in w.query::<(&LayoutPart,&Node)>().iter(w) {
                match part {
                    LayoutPart::Panel => assert_eq!(node.width,Val::Px(894.)),
                    LayoutPart::HeaderBand => assert_eq!(node.width,Val::Px(636.+244.*t)),
                    LayoutPart::Pane(true,_) => assert_eq!(node.left,Val::Px(7.-244.*t)),
                    LayoutPart::Viewer => {
                        let width=43.+128.*t;
                        assert_eq!(node.width,Val::Px(width));
                        assert_eq!(node.left,Val::Px(origin+(444.-origin)*t-width/2.));
                        let y=129.+45.*id as f32;
                        assert_eq!(node.top,Val::Px(y+(161.-y)*t-width*159./240.));
                    }
                    _ => {}
                }
            }
        }
    }
}

#[test]
fn fitted_pack_loop_labels_follow_equipment() {
    use inventory::*;
    let mut app=hud_test_app();
    for (kind,n) in [(PORTER,6),(SCOUT,1),(RANGER,4),(TRAIL,2),(BACKPACK,2)] {
        let mut s=app.world_mut().resource_mut::<town_pack::Session>();
        s.active=true;
        s.yard.inventory=true;
        s.yard.f[0].pack=Some(carry::Pack::new(kind));
        s.yard.open_bag=Some(0);
        app.update();
        let w=app.world_mut();
        assert_eq!(w.query::<(&LayoutPart,&Node)>().iter(w).filter(|(p,node)|matches!(p,LayoutPart::Socket(_)) && node.display!=Display::None).count(),n);
        for (c,t) in w.query::<(&Caption,&Text)>().iter(w) {
            if let Caption::SocketLabel(k)=c {
                assert_eq!(t.0,carry::sockets(kind).get(*k).copied().unwrap_or(""));
            }
        }
    }
}
#[test]
fn focused_panels_never_reserve_a_hidden_loot_column() {
    let mut app=hud_test_app();
    for (health,bag) in [(false,None),(true,None),(false,Some(0))] {
        let mut s=app.world_mut().resource_mut::<town_pack::Session>();
        s.active=true;
        s.yard.inventory=true;
        s.yard.health_tab=health;
        s.yard.f[0].pack=carry::starter();
        s.yard.open_bag=bag;
        s.yard.zoom_health=if health || bag.is_some() {1.} else {0.};
        app.update();
        let w=app.world_mut();
        for (part,node) in w.query::<(&LayoutPart,&Node)>().iter(w) {
            match part {
                LayoutPart::Panel => assert_eq!(node.width,Val::Px(894.)),
                LayoutPart::LootPanel => assert_eq!(node.display==Display::None,health || bag.is_some()),
                LayoutPart::Straps => assert_eq!(node.display!=Display::None,bag==Some(0)),
                LayoutPart::GridPane(false) => assert_ne!(node.display,Display::None),
                _ => {}
            }
        }
    }
}

#[test]
fn switching_bags_keeps_pockets_and_hides_nearby() {
    use inventory::*;
    let mut app = hud_test_app();
    {
        let mut s = app.world_mut().resource_mut::<town_pack::Session>();
        s.active = true;
        s.yard.inventory = true;
        let f = &mut s.yard.f[0];
        f.pack = carry::starter();
        f.waist = carry::starter();
        let l = Loot {
            fish: None,
            item: BONE,
            qty: 3,
            wear: 0,
            origin: 0,
            pack: None,
        };
        f.put_in(0, l.clone()).unwrap();
        f.put_in(
            1,
            Loot {
                item: CUP,
                qty: 1,
                wear: 2,
                ..l.clone()
            },
        )
        .unwrap();
        s.yard.nearby.push(Nearby::town(
            town_pack::TownLoot::Ground(0),
            "Ground".into(),
            Some(l),
            0.,
        ));
    }
    for (id, badge, count) in [(0, "x3", 5), (1, "2/3", 5), (carry::POCKETS, "", 0)] {
        app.world_mut()
            .resource_mut::<town_pack::Session>()
            .yard
            .select_container(id);
        app.world_mut().resource_mut::<town_pack::Session>().yard.zoom_health=if count>0 {1.} else {0.};
        app.update();
        let w = app.world_mut();
        let mut cells = 0;
        for (part, node) in w.query::<(&LayoutPart, &Node)>().iter(w) {
            match part {
                LayoutPart::GridPane(packed) => {
                    assert_eq!(node.display != Display::None, !*packed || count > 0)
                }
                LayoutPart::LootPanel => {
                    assert_eq!(node.display != Display::None, count == 0)
                }
                LayoutPart::BagCell(_) if node.display != Display::None => cells += 1,
                _ => {}
            }
        }
        assert_eq!(cells, count);
        let text = w
            .query::<(&Caption, &Text)>()
            .iter(w)
            .find(|(c, _)| matches!(c, Caption::Count(GRID)))
            .unwrap()
            .1;
        assert_eq!(text.0, badge);
    }
}

#[test]
fn nested_pack_grid_replaces_pockets_and_shows_both_sets_of_loops() {
    use inventory::*;
    let mut app=hud_test_app();
    let s=app.world_mut().resource_mut::<town_pack::Session>().into_inner();
    s.active=true;
    let y=&mut s.yard;
    y.inventory=true;
    y.f[0].pack=Some(carry::Pack::new(PORTER));
    y.f[0].put_in(0,Loot{ fish: None,item:SCOUT,qty:1,wear:0,origin:0,pack:Some(carry::Pack::new(SCOUT))}).unwrap();
    y.open_inner(0,0,SCOUT).unwrap();
    app.update();
    let w=app.world_mut();
    let mut counts=[0;2];
    for (part,node) in w.query::<(&LayoutPart,&Node)>().iter(w) {
        let visible=node.display!=Display::None;
        match part {
            LayoutPart::GridPane(false)=>assert!(!visible),
            LayoutPart::ParentPane|LayoutPart::GridPane(true)=>assert!(visible),
            LayoutPart::Socket(_) if visible=>counts[1]+=1,
            LayoutPart::ParentSocket(_) if visible=>counts[0]+=1,
            _=>{}
        }
    }
    assert_eq!(counts,[6,1]);
    for (caption,text) in w.query::<(&Caption,&Text)>().iter(w) {
        match caption {
            Caption::PocketTitle=>assert!(text.0.starts_with("Porter pack")),
            Caption::BagTitle=>assert!(text.0.starts_with("Scout pack")),
            Caption::Count(DRAG_GRID)=>assert_eq!(text.0,"Open"),
            _=>{}
        }
    }
}
#[test]
fn bag_page_draws_and_targets_the_same_item() {
    use inventory::*;
    let mut app=hud_test_app();
    {
        let mut s=app.world_mut().resource_mut::<town_pack::Session>();
        s.active=true;
        let y=&mut s.yard;
        y.inventory=true;
        y.f[0].pack=carry::starter();
        y.f[0].put_at(0,Some(100),Loot{ fish: None,item:CUP,qty:1,wear:2,origin:0,pack:None}).unwrap();
        y.select_container(0);
        y.bag_focus=100;
        assert_eq!(y.bag_pages(),6);
        assert_eq!(y.slot_item(y.visible_slot(GRID)),Some(CUP));
    }
    app.update();
    let w=app.world_mut();
    assert!(w.query::<(&Caption,&Text)>().iter(w).any(|(c,t)|matches!(c,Caption::Count(GRID)) && t.0=="2/3"));
    let mut s=w.resource_mut::<town_pack::Session>();
    let y=&mut s.yard;
    y.f[0].pull(0,100,false).unwrap();
    assert_eq!(y.bag_offset(),0);
}


#[test]
fn nearby_container_tree_keeps_slots_and_reveals_hover_text() {
    use inventory::*;
    use town_pack::TownLoot::Furniture;
    let mut app = hud_test_app();
    {
        let mut session = app.world_mut().resource_mut::<town_pack::Session>();
        session.active = true;
        let y = &mut session.yard;
        y.inventory = true;
        let mut root = Nearby::town(Furniture(17, None), "Crate #18   1/20".into(), None, 0.);
        root.count = 0;
        y.nearby.push(root);
        let item = Loot { fish: None, item: BONE, qty: 3, wear: 0, origin: 0, pack: None };
        y.nearby.push(Nearby::town(Furniture(17, Some(4)), "Crate #18".into(), Some(item), 0.));
    }
    app.update();
    let w = app.world_mut();
    let icon = w.resource::<Icons>().0[CRATE_ICON].clone();
    for (slot, mut interaction) in w.query::<(&Slot, &mut Interaction)>().iter_mut(w) {
        if slot.0 == TAB_BASE { *interaction = Interaction::Hovered; }
    }
    for (part, node, img) in w.query::<(&LayoutPart, &Node, Option<&ImageNode>)>().iter(w) {
        match part {
            LayoutPart::LootRow(0) => assert_eq!(node.left, Val::Px(7.)),
            LayoutPart::LootRow(1) => assert_eq!(node.left, Val::Px(51.)),
            LayoutPart::Branch(1, true) => assert_eq!(node.display, Display::Flex),
            LayoutPart::LootIcon(0) => assert_eq!(img.unwrap().image, icon),
            _ => {}
        }
    }
    for (caption, value) in w.query::<(&Caption, &Text)>().iter(w) {
        if matches!(caption,Caption::LootName(1)) {assert_eq!(value.0,"Bone x3");}
        if matches!(caption, Caption::LootSource(_) | Caption::BagHover) {
            assert!(value.0.is_empty());
        }
    }
    for (row, slot, mut interaction) in w.query::<(&LootIndex, &Slot, &mut Interaction)>().iter_mut(w) {
        if row.0 == 1 {
            assert_eq!(slot.0, LOOT_START + 1);
            *interaction = Interaction::Hovered;
        }
    }
    app.update();
    let w = app.world_mut();
    assert!(w.query::<(&Caption, &Text)>().iter(w).any(|(c,t)| matches!(c, Caption::BagHover) && t.0.starts_with("Pockets\n")));
    assert!(w.query::<(&Caption, &Text)>().iter(w).any(|(c,t)| matches!(c, Caption::LootName(1)) && t.0 == "Bone x3"));
}

#[test]
fn drag_tint_tracks_the_hovered_cell_and_clears_on_release() {
    use inventory::*;
    let mut app = hud_test_app();
    {
        let mut s = app.world_mut().resource_mut::<town_pack::Session>();
        s.active = true;
        let y = &mut s.yard;
        y.inventory = true;
        y.f[0].pack = carry::starter();
        y.f[0].put_in(0, Loot { fish: None, item:CUP, qty:1, wear:1, origin:0, pack:None }).unwrap();
        y.open_bag = Some(0);
        y.f[0].bag[8] = Some(CLOTH);
        y.drag = Some(8);
    }
    app.update();
    for (cell, color) in [(GRID, 0xff7373), (GRID+1, 0x75f390), (GRID+1, 0x000000)] {
        let w = app.world_mut();
        if color == 0 {w.resource_mut::<town_pack::Session>().yard.drag = None;}
        for (s, mut i) in w.query::<(&Slot,&mut Interaction)>().iter_mut(w) {
            *i = if s.0 == cell {Interaction::Hovered} else {Interaction::None};
        }
        app.update();
        let w = app.world_mut();
        let (_, edge) = w.query::<(&Slot,&BorderColor)>().iter(w).find(|(s,_)|s.0 == cell).unwrap();
        assert_eq!(edge.0, if color == 0 {GOLD} else {rgb(color)});
        let y = &w.resource::<town_pack::Session>().yard;
        assert_eq!(y.f[0].bag[8], Some(CLOTH));
        assert_eq!(y.f[0].contents(0).len(), 1);
    }
}


#[test]
fn all_portable_items_share_inventory_and_recipe_art(){
    let atlas=town_icons::Icons::default();
    for id in (0..items::CATALOG.len()).filter(|&i|items::portable(i)){
        let (_,tile)=atlas.item(id).unwrap_or_else(||panic!("Missing item preview {}",items::NAMES[id]));
        assert_eq!(tile.size(),Vec2::splat(160.));
    }
}

#[test]
fn town_sheet_keeps_tabs_inside_viewport_and_exclusive(){
    let mut app=hud_test_app();
    for (health,needs,bio,index) in [(false,false,false,1),(true,false,false,2),(true,true,false,3),(true,true,true,3)] {
        let w=app.world_mut();
        let mut s=w.resource_mut::<town_pack::Session>();
        s.active=true;
        s.yard.inventory=true;
        s.yard.health_tab=health;
        s.yard.needs_tab=needs;
        s.yard.bio_tab=bio;
        app.update();
        let w=app.world_mut();
        let mut tabs=0;
        for (tab,color) in w.query::<(&HealthTab,&BorderColor)>().iter(w){
            if tab.0>0 {
                assert_eq!(color.0==GOLD,tab.0==index);
                tabs+=1;
            }
        }
        assert_eq!(tabs,4);
        for (part,n) in w.query::<(&LayoutPart,&Node)>().iter(w){
            if matches!(part,LayoutPart::Panel) { assert!(matches!(n.top,Val::Px(y) if y>=53.)); }
            if matches!(part,LayoutPart::SheetHeader) {assert_eq!(n.display,Display::Flex);}
        }
    }
}
