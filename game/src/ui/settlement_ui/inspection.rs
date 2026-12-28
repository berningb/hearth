#[path = "selection_actions.rs"]
mod controls;
pub(super) use controls::{Action, Symbols, run};
use super::*;
use crate::{settlement::work, town::Object, town_pack::book::construction_cost};

const ENOUGH: Color = Color::srgb_u8(133, 226, 150);
const SHORT: Color = Color::srgb_u8(255, 133, 125);

fn selected<'a>(t: &'a Town, edit: &Edit) -> Option<(&'a Object, bool)> {
    if !t.game_only || t.dock != Dock::Closed || t.tool != "Select" || edit.multi.len() > 1 {
        return None;
    }
    if let Some(site) = edit.selected_blueprint(t) {
        return Some((site, true));
    }
    let o = t.map.objects.get(t.selected?)?;
    construction_cost(&o.kind)?;
    Some((o, false))
}

fn removal(t: &Town, o: &Object) -> Option<crate::settlement::Order> {
    let index = t.selected?;
    let at = work::anchor(&t.map, o);
    t.map.plan.orders.iter().copied().find(|order| {
        order.at == at
            && matches!(
                order.kind,
                Kind::Deconstruct | Kind::RemoveBelow(_) | Kind::RemoveAccess { .. }
            )
            && work::object_target(&t.map, *order) == Some(index)
    })
}

pub(super) fn act(t: &mut Town, edit: &mut Edit, clone: bool) {
    let Some((o, ghost)) = selected(t, edit) else {
        return;
    };
    if clone {
        let (kind, yaw, diagonal, level) = (o.kind.clone(), o.yaw, o.diagonal, o.level);
        if construction_cost(&kind).is_none()
            || !crate::templates::flag(&kind, "build_enabled", true)
        {
            return;
        }
        crate::editor::command(t, edit, "Deselect");
        t.filters_open = false;
        t.build_admin = false;
        t.dock = Dock::Catalog;
        t.command = None;
        crate::editor::command(t, edit, &kind);
        t.rotation = yaw;
        t.diagonal = diagonal;
        if crate::construction::tool(&kind) && t.cut != level {
            t.cut = level;
            t.revision += 1;
        }
    } else if ghost {
        edit.cancel_selected_blueprint(t);
    } else {
        let order = removal(t, o);
        crate::editor::command(t, edit, "Deselect");
        t.filters_open = false;
        if let Some(order) = order {
            t.map.plan.orders.retain(|&other| other != order);
            t.revision += 1;
            edit.dirty = true;
            t.notice = "Deconstruction cancelled".into();
        }
    }
}

#[derive(Clone, PartialEq)]
pub(super) struct View {
    feedback: String,
    actions: Vec<Action>,
    item: Option<(usize,String,bool)>,
    title: String,
    status: String,
    build: bool,
    ghost: bool,
    removing: bool,
    right: bool,
    bottom: f32,
    rows: Vec<(usize, u16, u32, u32)>,
}

impl View {
    pub(super) fn selected(t: &Town, edit: &Edit) -> Option<Self> {
        let mut actions = Vec::new();
        let feedback = t.notice.clone();
        if t.game_only && t.dock==Dock::Closed && t.tool=="Select" && edit.multi.len()<=1 {
            use crate::editor::targets::Target;
            use crate::town_land::birds::nesting;
            let target=edit.single_world().or_else(||t.selected.map(Target::Object));
            if !edit.watch && edit.selected_blueprint(t).is_none() && let Some(id) = target {
                actions = controls::actions(t, id);
            }
            let info=target.and_then(|id|id.pickup(&t.map)).map(|(item,qty,pos)| {
                let tile=t.map.tile(pos.x.floor() as i32,pos.z.floor() as i32);
                let place=if tile.kind=="Water" {"In water"}else{"On ground"};
                (item,format!("{place}  ·  Quantity {qty}"),false)
            }).or_else(|| {
                let Target::Object(i)=target? else {return None};
                let tree=t.map.objects.get(i).filter(|o|crate::town_harvest::tree(o))?;
                nesting::inspection(&t.map,tree.pos().to_array()).map(|(_,id,state)|(id,state,true))
            });
            if let Some((id,status,in_tree))=info {
                let def=crate::items::CATALOG.get(id)?;
                let egg=in_tree && id==crate::inventory::EGG;
                let description=if egg {"Collect this egg or leave it to hatch."}
                    else if in_tree && status.starts_with("Under") {"Birds gather loose sticks from the ground."}
                    else if in_tree && status.starts_with("Occupied") {"The nest can be taken after the chick leaves."}
                    else {def.inspect};
                return Some(Self{feedback,actions,item:Some((id,description.into(),egg)),
                    title: if egg {"Bird nest  ·  Egg".into()}else{def.name.into()}, status,
                    build:false,ghost:false,removing:false,right:false,bottom:54.,rows:Vec::new()});
            }
        }
        if selected(t, edit).is_none() && !actions.is_empty() {
            let o = t.map.objects.get(t.selected?)?;
            return Some(Self {
                feedback, actions, item: None, title: crate::town_ui::card_name(&o.kind).into(),
                status: format!("Location   ·   {}, {}", o.x, o.z),
                build: false, ghost: false, removing: false, right: false, bottom: 54., rows: Vec::new(),
            });
        }
        let (o, ghost) = selected(t, edit)?;
        let removing = !ghost && removal(t, o).is_some();
        let mut rows = Vec::new();
        let status = if ghost {
            let stock = crate::town_colony::BuildStock::for_site(&t.map, o);
            for &(id, total) in crate::town_pack::book::build_cost(&o.kind, &o.build_paid)? {
                let paid = o.build_paid.iter().find(|p| p.0 == id).map_or(0, |p| p.1);
                rows.push((
                    id,
                    total.saturating_sub(paid),
                    stock.stored(id),
                    stock.available(id),
                ));
            }
            let stage = usize::from(o.build_step.unwrap_or(0));
            let percent = [0, 25, 55, 85][stage.min(3)];
            let state = if rows
                .iter()
                .any(|&(_, need, _, free)| free < u32::from(need))
            {
                "Waiting for materials"
            } else {
                "Materials ready"
            };
            format!("Blueprint   ·   {percent}% built   ·   {state}")
        } else if removing {
            "Marked for deconstruction".into()
        } else if o.kind == "Water Bucket" {
            format!("Water {}/{}   -   Prison drinking and washing", o.bucket_water, crate::town::BUCKET_CAPACITY)
        } else if crate::ecology::scarecrow(o) {
            format!("Deters birds   ·   {}-tile radius", crate::ecology::SCARECROW_RADIUS)
        } else {
            format!("Built   ·   {} × {} tiles", o.w, o.d)
        };
        let right = !ghost && crate::town_pack::book::kitchen::row_details(o, 0).is_some();
        let bottom = if !ghost && crate::town_colony::beds::is_bed(o) {
            292.
        } else if !ghost && matches!(o.kind.as_str(), "Fence" | "Fence Gate" | "Outhouse") {
            124.
        } else {
            54.
        };
        Some(Self {
            feedback, actions, item: None,
            title: crate::town_ui::card_name(&o.kind).into(),
            status,
            build: true,
            ghost,
            removing,
            rows,
            right,
            bottom,
        })
    }

    pub(super) fn draw(&self, commands: &mut Commands, entity: Entity, node: &mut Node, icons:&crate::town_icons::Icons, symbols: &Symbols) {
        let message = if self.feedback.is_empty() || self.actions.is_empty() { 0. } else { 37. };
        let extra = self.actions.len().div_ceil(3) as f32 * 49. + message;
        if let Some((id,description,egg))=&self.item {
            node.height=Val::Px(127. + extra);
            node.bottom=Val::Px(54.);
            node.left=Val::Px(10.);
            node.right=Val::Auto;
            commands.entity(entity).despawn_related::<Children>().with_children(|p| {
                let mut icon=|id,x,y,w| {
                    if let Some((image,tile))=icons.item(id) {
                        p.spawn((rect(x,y,w,w),ImageNode{image,rect:Some(tile),..default()},FocusPolicy::Pass));
                    }
                };
                if *egg {icon(crate::inventory::BIRD_NEST,9.,6.,62.); icon(*id,45.,31.,32.);}
                else {icon(*id,10.,6.,62.);}
                label(p,83.,12.,283.,&self.title,19.,INK);
                label(p,83.,39.,284.,&self.status,14.,GOLD);
                p.spawn((rect(15.,70.,347.,48.),words(description,14.,MUTED)));
                if message > 0. { label(p, 15., 120., 349., &self.feedback, 13., GOLD); }
                controls::draw(p, &self.actions, 124. + message, symbols);
            });
            return;
        }
        let y = if self.ghost {
            95. + self.rows.len() as f32 * 24.
        } else {
            62.
        };
        let footer = self.ghost || self.removing || self.build;
        node.height = Val::Px(y + extra + if footer { 52. } else { 4. });
        node.bottom = Val::Px(self.bottom);
        node.left = if self.right { Val::Auto } else { Val::Px(10.) };
        node.right = if self.right { Val::Px(10.) } else { Val::Auto };
        commands
            .entity(entity)
            .despawn_related::<Children>()
            .with_children(|p| {
                let title_size = if self.title.chars().count() > 30 {
                    15.
                } else {
                    19.
                };
                label(p, 14., 9., 354., &self.title, title_size, INK);
                label(p, 14., 35., 354., &self.status, 14., GOLD);
                if self.ghost {
                    p.spawn((
                        rect(1., 59., 378., 26.),
                        BackgroundColor(TILE),
                        FocusPolicy::Pass,
                    ));
                    for (x, name) in [
                        (14., "Material"),
                        (159., "Needed"),
                        (233., "Stored"),
                        (310., "Free"),
                    ] {
                        label(p, x, 63., 70., name, 13., MUTED);
                    }
                    for (i, &(id, need, stored, free)) in self.rows.iter().enumerate() {
                        let top = 89. + i as f32 * 24.;
                        let color = if free >= u32::from(need) {
                            ENOUGH
                        } else {
                            SHORT
                        };
                        label(p, 14., top, 142., crate::items::NAMES[id], 14., color);
                        for (x, value) in [(159., u32::from(need)), (233., stored), (310., free)] {
                            label(p, x, top, 70., &value.to_string(), 14., color);
                        }
                    }
                }
                if message > 0. { label(p, 14., y, 349., &self.feedback, 13., GOLD); }
                controls::draw(p, &self.actions, y + message, symbols);
                if !footer { return; }
                let y = y + extra;
                let cancel = if self.ghost {
                    "Cancel blueprint [X]"
                } else if self.removing {
                    "Cancel removal"
                } else {
                    "Cancel selection"
                };
                for (x, width, title, action) in [
                    (13., 150., "Clone", Button::CloneBuild),
                    (171., 196., cancel, Button::CancelBuild),
                ] {
                    p.spawn((
                        action,
                        Interaction::None,
                        BackgroundColor(TILE),
                        BorderColor(RULE),
                        BorderRadius::all(Val::Px(5.)),
                        FocusPolicy::Block,
                        Node {
                            border: UiRect::all(Val::Px(1.)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(6.),
                            ..rect(x, y, width, 36.)
                        },
                    ))
                    .with_children(|b| {
                        let key = if matches!(action, Button::CloneBuild) { "Build" } else { "Cancel" };
                        b.spawn((ImageNode::new(symbols.0[key].clone()), Node {
                            width: Val::Px(21.), height: Val::Px(21.), ..default()
                        }, FocusPolicy::Pass));
                        b.spawn(words(title, 14., INK));
                    });
                }
            });
    }
}

#[test]
fn every_portable_catalog_item_opens_its_own_panel() {
    use crate::editor::targets::Target;
    let mut town=Town { game_only:true, map:crate::town::Map::blank(16), ..default() };
    let mut edit=Edit::default();
    for (item,def) in crate::items::CATALOG.iter().enumerate() {
        if !crate::items::portable(item) {continue;}
        town.map.drops.clear();
        let count=if def.stack {3} else {1};
        crate::town_harvest::product(&mut town.map,vec3(0.5,0.,0.5),item,count,0);
        town.dock=Dock::Zones;
        town.zone=Some(1);
        edit.inspect_target(&mut town,Target::Drop(0));
        let view=View::selected(&town,&edit).unwrap_or_else(||panic!("Missing panel for {}",def.name));
        assert!(town.zone.is_none());
        assert_eq!(view.title,def.name);
        assert!(view.status.ends_with(&count.to_string()));
        assert_eq!(view.item,Some((item,def.inspect.to_owned(),false)));
    }
}
