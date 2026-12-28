use super::*;

fn centered(p: &mut ChildSpawnerCommands, s: &str, x: f32, y: f32, w: f32, h: f32, size: f32) {
    p.spawn((
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..rect(x, y, w, h)
        },
        FocusPolicy::Pass,
    ))
    .with_child(label(s, size, CREAM));
}
fn title(p: &mut ChildSpawnerCommands, x: f32, y: f32, w: f32, s: &str) {
    p.spawn((
        frame(x, y, w, 33.),
        BackgroundColor(rgb(0x202825)),
        BorderColor(rgb(0x363e38)),
        FocusPolicy::Pass,
    ))
    .with_child(label(s, 17., CREAM));
}
fn meter(p: &mut ChildSpawnerCommands, i: usize, x: f32, y: f32, w: f32) {
    p.spawn((
        rect(x - 1., y - 1., w + 2., 10.),
        BackgroundColor(rgb(0x171d1b)),
        FocusPolicy::Pass,
    ));
    p.spawn((
        LayoutPart::Meter(i, w),
        rect(x, y, w, 8.),
        BackgroundColor(GREEN),
        FocusPolicy::Pass,
    ));
}

fn slot(parent: &mut ChildSpawnerCommands, i: usize, node: Node, quick: bool) {
    let size = if quick {60.} else if node.height==Val::Px(59.) {52.} else {42.};
    let mut button = parent.spawn((
        Button,
        Slot(i),
        node,
        BackgroundColor(INK),
        BorderRadius::all(Val::Px(5.)),
        BorderColor(Color::NONE),
        FocusPolicy::Pass,
    ));
    if quick {
        button.insert(Quick);
    }
    button.with_children(|cell| {
        let mut icon = cell.spawn((
            ImageNode::default(),
            LayoutPart::Icon(i),
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                ..default()
            },
            FocusPolicy::Pass,
        ));
        if quick {
            icon.insert(Quick);
        }
        if i < 5 {
            cell.spawn((
                label(&(i + 1).to_string(), 12., CREAM),
                frame(2.,2.,16.,17.),BorderColor(GOLD),BorderRadius::all(Val::Px(3.)),BackgroundColor(INK),
            ));
        }
        if quick && i == inventory::HAND {
            cell.spawn((label("Hand", 12., GOLD), rect(5., 2., 55., 16.)));
        }
        let mut badge = cell.spawn((
            label("", 13., CREAM),
            Caption::Count(i),
            LayoutPart::Badge(i),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(1.),
                bottom: Val::Px(1.),
                padding: UiRect::horizontal(Val::Px(5.)),
                ..default()
            },
            BackgroundColor(Color::srgba_u8(19,24,22,217)),
            BorderRadius::all(Val::Px(5.)),
        ));
        if quick {
            badge.insert(Quick);
        }
    });
}
fn loot_column(p: &mut ChildSpawnerCommands, crate_icon: Handle<Image>) {
    p.spawn((
        LayoutPart::LootPanel,
        frame(7., 7., LOOT_WIDTH - 5., 506.),
        BackgroundColor(rgb(0x202825)),
        BorderColor(rgb(0x363e38)),
        FocusPolicy::Pass,
    ))
    .with_children(|list| {
        title(list, 7., 7., 223., "Nearby loot");
        list.spawn((LayoutPart::EmptyNearby,label("Nothing in reach",14.,MUTED),rect(54.,244.,172.,25.)));
        list.spawn((LayoutPart::EmptyNearby,ImageNode::new(crate_icon.clone()),rect(91.,180.,54.,54.),FocusPolicy::Pass));
        for row in 0..LOOT_ROWS {
            list.spawn((
                LayoutPart::LootRow(row),
                rect(7., 48. + 59. * row as f32, 223., 54.),
                FocusPolicy::Pass,
            ))
            .with_children(|wrap| {
                for vertical in [true, false] {
                    let line = if vertical { rect(-20., -6., 2., 34.) } else { rect(-20., 26., 20., 2.) };
                    wrap.spawn((LayoutPart::Branch(row, vertical), line, BackgroundColor(rgb(0xd4ae68)), FocusPolicy::Pass));
                }
                wrap.spawn((
                    Button,
                    Slot(LOOT_START + row),
                    LootIndex(row),BorderRadius::all(Val::Px(5.)),
                    Node { width: Val::Percent(100.), ..frame(0., 0., 223., 54.) },
                    BackgroundColor(INK),
                    BorderColor(GOLD),
                    FocusPolicy::Pass,
                ))
                .with_children(|cell| {
                    cell.spawn((
                        LayoutPart::LootIcon(row),
                        ImageNode::default(),
                        rect(4., 4., 44., 44.),
                        FocusPolicy::Pass,
                    ));
                    cell.spawn((
                        Caption::LootName(row),
                        label("", 15., CREAM),
                        rect(54., 6., 123., 21.),
                    ));
                    cell.spawn((
                        Caption::LootSource(row),
                        label("", 13., MUTED),
                        rect(54., 28., 123., 20.),
                    ));
                });
            });
        }
        list.spawn((
            LayoutPart::CrateTarget,
            rect(7., 402., 223., 54.),
            FocusPolicy::Pass,
        ))
        .with_child((
            Button,
            Slot(CRATE_SLOT),
            frame(0., 0., 223., 54.),
            BackgroundColor(INK),
            BorderColor(GREEN),
            FocusPolicy::Pass,
        ));
        list.spawn((
            LayoutPart::CrateTarget,
            ImageNode::new(crate_icon),
            rect(12., 407., 44., 44.),
            FocusPolicy::Pass,
        ));
        list.spawn((
            Caption::CrateTarget,
            label("", 15., CREAM),
            TextLayout::new_with_justify(JustifyText::Center),
            rect(56., 410., 174., 43.),
        ));
        list.spawn((
            Caption::LootHint,
            label("", 13., GOLD),
            TextLayout::new_with_justify(JustifyText::Center),
            rect(7., 463., 223., 39.),
        ));
    });
}
pub fn setup(mut c: Commands, mut images: ResMut<Assets<Image>>) {
    c.spawn((
        ActionPanel,
        GlobalZIndex(1500),
        Visibility::Hidden,
        frame(0., 0., 248., 166.),
        BackgroundColor(rgb(0x171d1b)),
        BorderColor(GOLD),
        FocusPolicy::Pass,
    ))
    .with_children(|p| {
        for i in 0..8 {
            let top = if i < 2 {
                6. + i as f32 * 23.
            } else {
                58. + (i - 2) as f32 * 34.
            };
            p.spawn((
                ActionLine(i),
                rect(5., top, 238., 31.),
                BackgroundColor(Color::NONE),
                FocusPolicy::Pass,
            ))
            .with_child((
                ActionText(i),
                label(
                    "",
                    if i == 1 { 13. } else { 16. },
                    if i == 0 { GOLD } else { CREAM },
                ),
                rect(8., 4., 224., 26.),
            ));
        }
    });
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    let mut icons = Icons(default());
    for (id, bytes) in [
        (POCKET_ICON, include_bytes!("../../../assets/icons/painted/pockets.png").as_slice()),
        (CRATE_ICON, include_bytes!("../../../assets/icons/painted/crate.png").as_slice()),
        (CART_ICON, include_bytes!("../../../assets/icons/painted/cart.png").as_slice()),
        (inventory::RATION, include_bytes!("../../../assets/icons/painted/ration.png").as_slice()),
        (4, include_bytes!("../../../assets/icons/painted/bandage.png").as_slice()),
    ] {
        icons.0[id] = images.add(
            Image::from_buffer(
                bytes,
                ImageType::Extension("png"),
                CompressedImageFormats::NONE,
                true,
                ImageSampler::linear(),
                default(),
            )
            .expect("Embedded hotbar PNG"),
        );
    }
    let dressing = icons.0[4].clone();
    let crate_icon = icons.0[CRATE_ICON].clone();
    c.insert_resource(icons);
    let cell = Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border: UiRect::all(Val::Px(2.)),
        ..default()
    };
    c.spawn((
        PackUi,
        GlobalZIndex(8),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(72.),
            left: Val::Px(22.),
            column_gap: Val::Px(6.),
            ..default()
        },
    ))
    .with_children(|bar| {
        for i in 0..5 {
            slot(
                bar,
                i,
                Node {
                    width: Val::Px(80.),
                    height: Val::Px(80.),
                    ..cell.clone()
                },
                true,
            );
        }
        // A pickup may reuse the selected pocket while a weapon is still held.
        bar.spawn((LayoutPart::HandOverflow, Node::default(), FocusPolicy::Pass))
            .with_children(|extra| {
                slot(
                    extra,
                    inventory::HAND,
                    Node {
                        width: Val::Px(80.),
                        height: Val::Px(80.),
                        ..cell.clone()
                    },
                    true,
                )
            });
    });
    c.spawn((
        LayoutPart::Pickup,
        PackUi,
        Caption::Pickup,
        GlobalZIndex(8),
        label("E  Recover arrow", 18., GOLD),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(22.),
            bottom: Val::Px(74.),
            padding: UiRect::all(Val::Px(12.)),
            ..default()
        },
        BackgroundColor(INK),
        BorderRadius::all(Val::Px(8.)),
    ));
    c.spawn((
        LayoutPart::Ghost,
        PackUi,
        GlobalZIndex(40),
        ImageNode::default(),
        rect(0., 0., 64., 64.),
        FocusPolicy::Pass,
    ));
    c.spawn((
        LayoutPart::PackTip, PackUi, GlobalZIndex(95), FocusPolicy::Pass,
        Node { display: Display::None, ..frame(0., 0., 316., 86.) },
        BackgroundColor(INK), BorderColor(GOLD),
    )).with_child((Caption::PackTip, label("", 14., CREAM)));
    c.spawn((PackUi,PanelArea,Interaction::None,FocusPolicy::Pass,LayoutPart::Panel,GlobalZIndex(10),
        rect(0.,0.,650.,520.),BackgroundColor(rgb(0x171d1b)), Outline::new(Val::Px(1.),Val::Px(0.),GOLD)))
    .with_children(|panel|{
        panel.spawn((Node {overflow: Overflow::clip(),..rect(0.,0.,LOOT_WIDTH+2.,520.)},FocusPolicy::Pass))
            .with_children(|clip|loot_column(clip,crate_icon));
        panel.spawn((Node {
            left: Val::Auto, right: Val::Px(0.), ..rect(0.,0.,650.,520.)
        }, FocusPolicy::Pass)).with_children(|p|{
        p.spawn((LayoutPart::HeaderBand,rect(7.,7.,636.,52.),BackgroundColor(rgb(0x202825)),FocusPolicy::Pass));
        p.spawn((LayoutPart::SheetHeader,Node{border:UiRect::all(Val::Px(1.)),..rect(-LOOT_WIDTH,-53.,650.+LOOT_WIDTH,53.)},
            BackgroundColor(rgb(0x171d1b)),BorderColor(GOLD),FocusPolicy::Block))
            .with_children(|bar|{
                bar.spawn((Caption::SheetOwner,label("",23.,CREAM),rect(22.,12.,180.,36.)));
                for (id,x,w,title) in [(1,208.,132.,"Inventory"),(2,350.,110.,"Health"),(3,470.,185.,"Wants & Needs")] {
                    bar.spawn((Button,HealthTab(id),Node{border:UiRect::bottom(Val::Px(3.)),..frame(x,3.,w,49.)},
                        BackgroundColor(Color::NONE),BorderColor(Color::NONE))).with_child(label(title,17.,CREAM));
                }
                bar.spawn((LayoutPart::BioTab,rect(665.,3.,112.,49.),FocusPolicy::Pass))
                    .with_children(|wrap|{wrap.spawn((Button,HealthTab(4),Node{border:UiRect::bottom(Val::Px(3.)),..frame(0.,0.,112.,49.)},BackgroundColor(Color::NONE),BorderColor(Color::NONE))).with_child(label("Bio",17.,CREAM));});
                bar.spawn((Button,Close,frame(839.,8.,39.,36.),BorderColor(rgb(0x606153)),BackgroundColor(INK))).with_child(label("X",18.,CREAM));
            });
        town_pack::book::ui::setup(p);
        p.spawn((LayoutPart::YardClose,rect(600.,16.,34.,34.),FocusPolicy::Pass)).with_children(|wrap|{
            wrap.spawn((Button,Close,frame(0.,0.,34.,34.),BorderColor(GOLD),BackgroundColor(INK))).with_child(label("X",19.,CREAM));
        });
        for health in [false,true] {
            p.spawn((LayoutPart::Page(health),rect(0.,0.,650.,520.),FocusPolicy::Pass)).with_children(|page|{
                let l=if health {273.} else {362.};
                page.spawn((LayoutPart::BackButton,rect(17.,15.,90.,36.),FocusPolicy::Pass))
                    .with_children(|wrap|{wrap.spawn((Button,HealthTab(0),frame(0.,0.,90.,36.),BorderColor(GOLD),BackgroundColor(rgb(0x493e27))))
                        .with_child(label("Back",16.,CREAM));});
                if health {
                    page.spawn((LayoutPart::Slide(120., 0.5),Caption::DetailsTitle,label("",22.,CREAM),TextLayout::new_with_justify(JustifyText::Center),rect(120.,18.,288.,36.)));
                } else {
                    page.spawn((LayoutPart::Slide(17., 0.5),Caption::Carry,label("",16.,CREAM),TextLayout::new_with_justify(JustifyText::Center),rect(17.,11.,443.,28.)));
                    page.spawn((LayoutPart::LoadTrack,frame(49.,39.,380.,10.),BorderColor(rgb(0x636857)),BackgroundColor(INK),FocusPolicy::Pass))
                        .with_child((LayoutPart::LoadBar,rect(0.,0.,0.,8.),BackgroundColor(GOLD),FocusPolicy::Pass));
                }
                for (a,b,bg) in [(7.,l,0x202825),(l+5.,643.,0x202825)] {
                    page.spawn((LayoutPart::Pane(a==7.,l),frame(a,65.,b-a,448.),BorderColor(rgb(0x363e38)),BackgroundColor(rgb(bg)),FocusPolicy::Pass));
                }
                page.spawn((LayoutPart::Slide(l+5., 0.25),Node { align_items:AlignItems::Center, justify_content:JustifyContent::Center,
                    ..rect(l+5.,73.,638.-l,32.) }, FocusPolicy::Pass))
                    .with_child((Caption::Owner,label("Rowan",25.,CREAM)));
                if health {

                    page.spawn((LayoutPart::Bio,rect(0.,0.,650.,520.),FocusPolicy::Pass)).with_children(|bio|{
                        title(bio,15.,73.,250.,"Playstyle");
                        bio.spawn((Caption::Bio(0),label("",18.,GOLD),rect(24.,111.,235.,28.)));
                        for (i,(name,color)) in [("Combat",0xc07165),("Survival",0x79a27a),("Stealth",0x829bb4),("Alliances",0xb492c4),("Opportunism",0xd3a151)].into_iter().enumerate(){
                            let y=153.+i as f32*46.;
                            bio.spawn((label(name,15.,CREAM),rect(24.,y,167.,22.)));
                            bio.spawn((Caption::Bio(i+1),label("",14.,CREAM),rect(214.,y,45.,22.)));
                            bio.spawn((rect(24.,y+23.,225.,8.),BackgroundColor(INK)));
                            bio.spawn((LayoutPart::TraitBar(i),rect(24.,y+23.,225.,8.),BackgroundColor(rgb(color))));
                        }
                        bio.spawn((Caption::Bio(6),label("",16.,GOLD),rect(24.,388.,236.,123.)));
                    });
                    page.spawn((LayoutPart::Details(true),rect(0.,0.,650.,520.),FocusPolicy::Pass)).with_children(needs_panel);
                    page.spawn((LayoutPart::Details(false),rect(0.,0.,650.,520.),FocusPolicy::Pass)).with_children(|page|{
                    title(page,15.,73.,250.,"Body health");
                    for i in 0..14 {
                        let y=114.+24.*i as f32;
                        page.spawn((Limb(i),Interaction::None,LayoutPart::Row(i),frame(18.,y,244.,22.),BorderColor(rgb(0x363e38)),BackgroundColor(INK),FocusPolicy::Pass));
                        page.spawn((label(health::LABEL[i],13.,CREAM),rect(25.,y+2.,86.,19.)));
                        page.spawn((Caption::Injury(i),label("",12.,CREAM),rect(112.,y+3.,69.,18.)));
                        meter(page,i,183.,y+7.,30.);
                        page.spawn((Caption::Limb(i), label("",13.,GREEN),rect(218.,y+2.,43.,19.)));
                    }
                    page.spawn((Button,Dressing,frame(18.,453.,244.,50.),BorderColor(GOLD),BackgroundColor(rgb(0x403126))))
                        .with_children(|d|{
                            d.spawn((ImageNode::new(dressing.clone()),rect(5.,3.,42.,42.),FocusPolicy::Pass));
                            d.spawn((Caption::Dressings,label("",14.,GOLD),rect(54.,4.,181.,22.)));
                            d.spawn((label("Drag to an injured limb",12.,CREAM),rect(54.,25.,186.,20.)));
                        });
                    page.spawn((LayoutPart::Slide(282., -0.5),Caption::Inspect,label("",14.,GREEN),TextLayout::new_with_justify(JustifyText::Center),rect(282.,445.,357.,24.)));
                    page.spawn((LayoutPart::Slide(285., -0.5),Caption::Feedback,label("",13.,GOLD),TextLayout::new_with_justify(JustifyText::Center),rect(285.,470.,351.,38.)));
                    });
                } else {
                    page.spawn((LayoutPart::Slide(0., 0.75),rect(0.,0.,360.,520.),FocusPolicy::Pass)).with_children(|page|{
                    page.spawn((Caption::PocketTitle,label("",17.,CREAM),rect(22.,79.,325.,28.)));
                    page.spawn((LayoutPart::ParentPane,rect(18.,118.,336.,275.),FocusPolicy::Pass)).with_children(|grid|{
                        for i in 0..carry::PAGE {
                            grid.spawn((LayoutPart::ParentCell(i),rect(69.*(i%5) as f32,52.*(i/5) as f32,59.,48.),FocusPolicy::Pass)).with_children(|cell|{
                                slot(cell,inventory::DRAG_GRID+i,frame(0.,0.,59.,48.),false);
                            });
                        }
                        for i in 0..6 {
                            grid.spawn((LayoutPart::ParentSocket(i),rect(57.*i as f32,210.,49.,64.),FocusPolicy::Pass)).with_children(|cell|{
                                cell.spawn((Caption::ParentLabel(i),label("",11.,MUTED),rect(5.,0.,46.,15.)));
                                slot(cell,inventory::DRAG_GRID+carry::MOUNT+i,frame(0.,16.,48.,48.),false);
                            });
                        }
                    });
                    for packed in [false,true]{
                        page.spawn((LayoutPart::GridPane(packed),if packed {rect(375.,246.,262.,215.)} else {rect(18.,118.,336.,275.)},FocusPolicy::Pass)).with_children(|grid|{
                            for i in 0..carry::PAGE{
                                let x=69.*(i%5) as f32;
                                let y=69.*(i/5) as f32;
                                if packed{
                                    grid.spawn((LayoutPart::BagCell(i),rect(65.*(i%5) as f32,53.*(i/5) as f32,59.,49.),FocusPolicy::Pass)).with_children(|cell|{
                                        slot(cell,inventory::GRID+i,frame(0.,0.,59.,49.),false);
                                    });
                                }else if i<5 {
                                    slot(grid,i,frame(x,y,59.,59.),false);
                                }else{
                                    grid.spawn((LayoutPart::PocketCell(i-5),rect(x,y,59.,59.),FocusPolicy::Pass)).with_children(|cell|{
                                        slot(cell,i,frame(0.,0.,59.,59.),false);
                                    });
                                }
                            }
                        });
                    }
                    page.spawn((Caption::BagPage,label("",13.,GOLD),rect(21.,395.,330.,20.)));
                    page.spawn((frame(17.,413.,338.,48.),BorderColor(rgb(0x53594d)),BackgroundColor(INK),BorderRadius::all(Val::Px(4.)),FocusPolicy::Pass));
                    page.spawn((LayoutPart::SelectedArt,ImageNode::default(),rect(20.,416.,40.,40.),FocusPolicy::Pass));
                    page.spawn((Caption::Selection,label("",14.,CREAM),rect(65.,419.,207.,40.)));
                    page.spawn((Button, DropOne,frame(275.,419.,70.,34.),BorderRadius::all(Val::Px(4.)),BackgroundColor(rgb(0x202825)),BorderColor(GOLD)))
                        .with_child(label("Drop 1",14.,CREAM));
                    page.spawn((Caption::PocketHint,label("",13.,MUTED),rect(21.,463.,328.,44.)));
                    });
                    for k in 0..7{
                        page.spawn((LayoutPart::BagTab(k),rect(18.+48.*k as f32,71.,43.,40.),FocusPolicy::Pass)).with_children(|tab|{
                            let mut button=frame(0.,0.,43.,40.);
                            button.width=Val::Percent(100.);
                            tab.spawn((Button,Slot(inventory::TAB_BASE+k),button,BackgroundColor(INK),BorderColor(GOLD)))
                                .with_children(|button|{
                                    button.spawn((LayoutPart::BagIcon(k),ImageNode::default(),rect(3.,1.,36.,36.),FocusPolicy::Pass));
                                });
                        });
                    }
                    page.spawn((Caption::BagHover,label("",13.,CREAM),rect(183.,72.,165.,40.)));
                    page.spawn((LayoutPart::BagView,rect(0.,0.,650.,520.),FocusPolicy::Pass)).with_children(|bag|{
                        bag.spawn((Caption::BagTitle,label("",16.,CREAM),TextLayout::new_with_justify(JustifyText::Center),rect(370.,79.,270.,28.)));
                        bag.spawn((LayoutPart::Straps,rect(344.,109.,322.,128.),FocusPolicy::Pass)).with_children(|straps|{
                            for side in 0..6 {
                                let x=if side%2==0 {0.}else{247.};
                                let y=(side/2) as f32*44.;
                                straps.spawn((LayoutPart::Socket(side),rect(x,y,75.,43.),FocusPolicy::Pass)).with_children(|row|{
                                    let left=side%2==0;
                                    slot(row,inventory::GRID+carry::MOUNT+side,frame(if left {0.}else{32.},0.,43.,43.),false);
                                    row.spawn((Caption::SocketLabel(side),label("",11.,CREAM),rect(if left {45.}else{0.},13.,32.,18.)));
                                });
                            }
                        });
                        bag.spawn((Caption::BagHint,label("",13.,MUTED),TextLayout::new_with_justify(JustifyText::Center),rect(374.,464.,262.,44.)));
                    });
                    page.spawn((LayoutPart::Outfit,rect(0.,0.,650.,520.),FocusPolicy::Pass)).with_children(|page|{
                    for (k,(id,name)) in [(inventory::BACKPACK,"Pack"),(inventory::WAIST,"Waist"),(6,"Helmet"),(7,"Chest"),(8,"Legs"),(9,"Boots"),(10,"Gloves"),(11,"Hand")].into_iter().enumerate(){
                        let mut wrap=page.spawn((rect(521.,108.+45.*k as f32,116.,42.),FocusPolicy::Pass));
                        if k<2 {wrap.insert(LayoutPart::TownTabs);}
                        wrap.with_children(|wrap|{
                            wrap.spawn((Button,EquipSlot(id),frame(0.,0.,116.,42.),BorderRadius::all(Val::Px(4.)),BackgroundColor(INK),BorderColor(GOLD),FocusPolicy::Pass))
                            .with_children(|e|{
                                e.spawn((ImageNode::default(),LayoutPart::Equipped(id),rect(2.,1.,38.,38.),FocusPolicy::Pass));
                                let armor_slot=crate::items::armor_slot(id);
                                e.spawn((label(name,13.,CREAM),rect(45.,if armor_slot.is_some(){4.}else{11.},67.,21.)));
                                if let Some(slot)=armor_slot{e.spawn((Caption::Condition(20+slot),label("",11.,GREEN),rect(45.,22.,63.,16.)));}
                            });
                        });
                    }
                    centered(page,"Drag to turn",369.,378.,151.,20.,13.);
                    centered(page,"Click to inspect",369.,400.,151.,20.,13.);
                    centered(page,"Shift-click gear to equip or stow",371.,478.,267.,22.,13.);
                    });
                }
            });
        }
        p.spawn((Viewer,LayoutPart::Viewer,ImageNode::default(),Interaction::None,FocusPolicy::Pass,rect(371.,168.,148.,196.)));
        });
    });
    for i in [0, 1, 3] {
        let mut node = Node {
            position_type: PositionType::Absolute,
            padding: UiRect::axes(Val::Px(19.), Val::Px(12.)),
            ..default()
        };
        if i == 1 {
            node.right = Val::Px(22.);
        } else {
            node.left = Val::Px(22.);
        }
        if i < 2 {
            node.top = Val::Px(22.);
        } else {
            node.bottom = Val::Px(20.);
        }
        c.spawn((
            node,
            LayoutPart::YardLabel(i),
            BorderRadius::all(Val::Px(9.)),
            BackgroundColor(INK),
        ))
        .with_child((
            Text::new(""),
            TextFont {
                font_size: if i == 3 { 16. } else { 19. },
                ..default()
            },
            TextColor(match i {
                0 => GOLD,
                1 => Color::srgb(1., 0.63, 0.48),
                _ => Color::WHITE,
            }),
            LabelId(i),
        ));
    }
}
fn needs_panel(page: &mut ChildSpawnerCommands) {
    title(page, 15., 73., 250., "Needs");
    for (i, name) in town_colony::LABELS.into_iter().enumerate() {
        let y = 119. + 32. * i as f32;
        page.spawn((label(name, 15., CREAM), rect(24., y, 80., 22.)));
        page.spawn((rect(105., y + 4., 103., 13.), BackgroundColor(INK)));
        page.spawn((
            LayoutPart::NeedBar(i),
            rect(106., y + 5., 101., 11.),
            BackgroundColor(GREEN),
        ));
        page.spawn((
            Caption::Need(i),
            label("", 14., CREAM),
            rect(214., y, 51., 22.),
        ));
    }
    title(page, 15., 403., 250., "Wants");
    page.spawn((
        Caption::Wants,
        label("", 15., GOLD),
        TextLayout::new_with_justify(JustifyText::Center),
        rect(15., 446., 250., 58.),
    ));
}

