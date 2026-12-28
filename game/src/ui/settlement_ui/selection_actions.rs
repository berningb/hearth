use super::*;
use crate::{
    editor::targets::Target,
    settlement::{self, Order, Tool},
    town_colony::{
        self, LooseTarget,
        context::{self, Command as Job},
    },
    town_land::birds::nesting,
};

#[derive(Clone, Copy, PartialEq)]
pub(in crate::settlement_ui) enum Action {
    Collect(LooseTarget, Order),
    CancelPickup(Order),
    Permission([i32; 2], Tool),
    Mark(usize, Order, Tool),
    Cancel(usize, Order),
    Work(usize, Job),
    Move(usize),
    CancelMove(usize),
    Remove(usize),
}

impl Action {
    fn caption(self) -> (&'static str, &'static str) {
        match self {
            Self::Collect(
                _,
                Order {
                    kind: Kind::Haul, ..
                },
            ) => ("Haul", "Haul"),
            Self::CancelPickup(Order {
                kind: Kind::Haul, ..
            }) => ("Cancel haul", "Cancel"),
            Self::CancelPickup(_) => ("Cancel pickup", "Cancel"),
            Self::Collect(LooseTarget::Nest(n), _) if n.item == crate::inventory::EGG => {
                ("Collect egg", "Gather")
            }
            Self::Collect(LooseTarget::Nest(_), _) => ("Take nest", "Gather"),
            Self::Collect(..) => ("Collect", "Gather"),
            Self::Permission(_, Tool::Allow) => ("Allow", "Allow"),
            Self::Permission(..) => ("Forbid", "Forbid"),
            Self::Mark(_, _, Tool::Chop) => ("Chop", "Chop"),
            Self::Mark(_, _, Tool::Harvest) => ("Harvest", "Harvest"),
            Self::Mark(_, _, Tool::Gather) => ("Gather", "Gather"),
            Self::Mark(_, _, Tool::Mine) => ("Mine", "Mine"),
            Self::Mark(..) => ("Cut plants", "CutPlants"),
            Self::CancelMove(_) => ("Cancel move", "Cancel"),
            Self::Work(_, Job::Cook) => ("Work now", "Tasks"),
            Self::Work(_, Job::Crop(settlement::CropWork::Harvest)) => ("Harvest", "Harvest"),
            Self::Work(_, Job::Crop(settlement::CropWork::Sow)) => ("Sow", "Growing"),
            Self::Work(..) => ("Tend", "Growing"),
            Self::Move(_) => ("Relocate", "Haul"),
            Self::Remove(_) => ("Deconstruct", "Deconstruct"),
            Self::Cancel(..) => ("Cancel", "Cancel"),
        }
    }
}

#[derive(Resource)]
pub(in crate::settlement_ui) struct Symbols(
    pub(super) std::collections::HashMap<&'static str, Handle<Image>>,
);
impl Symbols {
    pub(in crate::settlement_ui) fn new(images: &mut Assets<Image>) -> Self {
        Self(
            [
                "Build",
                "Tasks",
                "Growing",
                "Gather",
                "Haul",
                "Allow",
                "Forbid",
                "Chop",
                "Harvest",
                "Mine",
                "CutPlants",
                "Deconstruct",
                "Cancel",
            ]
            .into_iter()
            .map(|k| (k, icons::icon(images, k)))
            .collect(),
        )
    }
}

pub(in crate::settlement_ui) fn actions(t: &Town, target: Target) -> Vec<Action> {
    let m = &t.map;
    let mut result = Vec::new();
    let loose = match target {
        Target::Drop(i) => Some(LooseTarget::Drop(i)),
        Target::Debris(i) => Some(LooseTarget::Debris(i)),
        Target::River(cell, _) => Some(LooseTarget::River(cell)),
        Target::Object(i) => m
            .objects
            .get(i)
            .filter(|o| crate::town_harvest::tree(o))
            .and_then(|o| nesting::harvest_at(m, o.pos().to_array()))
            .map(LooseTarget::Nest),
        _ => None,
    };
    if let Some(key) = loose
        && let Some(snapshot) = town_colony::pickup_snapshot(m, key)
    {
        let at = snapshot.at().to_array();
        if settlement::forbidden(m, at) {
            result.push(Action::Permission(at, Tool::Allow));
        } else {
            let collect = snapshot.collect_order();
            let haul = Order {
                kind: Kind::Haul,
                at,
            };
            let button = |order| {
                if m.plan.orders.contains(&order) {
                    Action::CancelPickup(order)
                } else {
                    Action::Collect(key, order)
                }
            };
            result.push(button(collect));
            if !matches!(key, LooseTarget::Nest(_)) {
                result.push(button(haul));
                if !matches!(key, LooseTarget::River(_)) {
                    result.push(Action::Permission(at, Tool::Forbid));
                }
            }
        }
    }
    let Target::Object(i) = target else {
        return result;
    };
    let Some(o) = m.objects.get(i) else {
        return result;
    };
    if o.person.is_some() || o.dead() || o.decor {
        return result;
    }
    let at = work::anchor(m, o);
    if !m.inside(IVec2::from_array(at)) {
        return result;
    }
    let crop = settlement::is_crop(&o.kind);
    let field = crop && settlement::in_growing_zone(m, at);
    if field && let Some(job) = settlement::crop_work(m, at) {
        result.push(Action::Work(i, Job::Crop(job)));
    }
    if crate::town_pack::book::kitchen::details(o).is_some() {
        result.push(Action::Work(i, Job::Cook));
    }
    let plant = crop
        || crate::town_harvest::tree(o)
        || crate::town_harvest::bush(&o.kind)
        || matches!(o.kind.as_str(), "Flowers" | "Sedge" | "Lily");
    if plant || o.kind == "Rock" {
        for (kind, tool) in [
            (Kind::Harvest, Tool::Harvest),
            (Kind::Gather, Tool::Gather),
            (Kind::Chop, Tool::Chop),
            (Kind::CutPlants, Tool::CutPlants),
            (Kind::Mine, Tool::Mine),
        ] {
            if field && kind == Kind::Harvest {
                continue;
            }
            if (kind == Kind::Mine) != (o.kind == "Rock") {
                continue;
            }
            if kind == Kind::CutPlants && crate::town_harvest::tree(o) {
                continue;
            }
            let order = Order { kind, at };
            let owner = if work::is_site_work(kind) {
                work::object_target(m, order)
            } else {
                town_colony::harvest_target(m, order)
            };
            if owner != Some(i) || (kind == Kind::Gather && settlement::forbidden(m, at)) {
                continue;
            }
            if m.plan.orders.contains(&order) {
                result.push(Action::Cancel(i, order));
            } else {
                result.push(Action::Mark(i, order, tool));
            }
        }
    } else if o.relocate_to.is_some() {
        result.push(Action::CancelMove(i));
    } else if let Some(order) = removal(t, o) {
        if construction_cost(&o.kind).is_none() {
            result.push(Action::Cancel(i, order));
        }
    } else {
        if town_colony::can_relocate(m, i) {
            result.push(Action::Move(i));
        }
        if work::removal_order(m, i).is_ok() {
            result.push(Action::Remove(i));
        }
    }
    result
}

pub(in crate::settlement_ui) fn run(t: &mut Town, edit: &mut Edit, action: Action) {
    let _phase = crate::frame_stats::phase(4);
    if edit.watch || !View::selected(t, edit).is_some_and(|v| v.actions.contains(&action)) {
        return;
    }
    t.notice = match action {
        Action::Collect(_, order) => {
            settlement::replace_work_orders(&mut t.map, vec![order]);
            if order.kind == Kind::Haul {
                if !t.map.plan.zones.iter().any(|z| z.stockpile())
                    && crate::town_storage::garden_stores(&t.map).next().is_none()
                {
                    "Haul marked. Create a stockpile for delivery.".into()
                } else {
                    "Marked for hauling to storage".into()
                }
            } else {
                "Marked for collection".into()
            }
        }
        Action::CancelPickup(order) => {
            t.map.plan.orders.retain(|o| *o != order);
            "Pickup order cancelled".into()
        }
        Action::Work(i, job) => {
            let at = work::anchor(&t.map, &t.map.objects[i]);
            match town_colony::assign_nearby(&mut t.map, at, |m, actor| {
                context::issue(m, actor, context::Target::Object(i), job)
            }) {
                Ok(message) => message,
                Err(reason) => {
                    t.notice = reason;
                    return;
                }
            }
        }
        Action::CancelMove(i) => {
            let o = &mut t.map.objects[i];
            o.relocate_to = None;
            o.relocate_level = None;
            "Move cancelled".into()
        }
        Action::Move(i) => {
            t.filters_open = false;
            t.selected = Some(i);
            t.tool = "Plan:Relocate".into();
            t.notice = "Choose a destination. Right-click to stop.".into();
            return;
        }
        Action::Remove(i) => match work::mark_deconstruction(&mut t.map, i) {
            Ok(_) => "Marked for deconstruction".into(),
            Err(reason) => reason.into(),
        },
        Action::Mark(_, order, tool) => {
            settlement::replace_work_orders(&mut t.map, vec![order]);
            format!("{tool:?} order marked")
        }
        Action::Permission(at, tool) => settlement::paint(&mut t.map, tool, None, at, at).1,
        Action::Cancel(_, order) => {
            t.map.plan.orders.retain(|other| *other != order);
            "Order cancelled".into()
        }
    };
    edit.dirty = true;
    t.revision += 1;
}

pub(in crate::settlement_ui) fn draw(
    p: &mut ChildSpawnerCommands,
    list: &[Action],
    top: f32,
    symbols: &Symbols,
) {
    for (i, &action) in list.iter().enumerate() {
        let count = (list.len() - i / 3 * 3).min(3);
        let width = (362. - 6. * (count - 1) as f32) / count as f32;
        let (title, key) = action.caption();
        p.spawn((
            Button::InspectAction(action),
            Interaction::None,
            BackgroundColor(TILE),
            BorderColor(RULE),
            BorderRadius::all(Val::Px(5.)),
            FocusPolicy::Block,
            Node {
                border: UiRect::all(Val::Px(1.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(5.),
                ..rect(
                    9. + (i % 3) as f32 * (width + 6.),
                    top + (i / 3) as f32 * 49.,
                    width,
                    43.,
                )
            },
        ))
        .with_children(|b| {
            b.spawn((
                ImageNode::new(symbols.0[key].clone()),
                Node {
                    width: Val::Px(25.),
                    height: Val::Px(25.),
                    ..default()
                },
                FocusPolicy::Pass,
            ));
            b.spawn(words(title, 14., INK));
        });
    }
}
