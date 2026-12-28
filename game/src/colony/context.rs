use super::*;
use crate::{
    settlement::{self, Kind, Order, animals, work as site},
    town_harvest as harvest,
    town_pack::book::kitchen,
};

#[path = "context/torch.rs"]
pub(crate) mod torch;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Target {
    Object(usize),
    Ground([i32; 2]),
    Loose(LooseTarget),
    Animal(usize),
    Trough(usize),
    Fish(crate::town_fish::Catch, Vec3),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Command {
    Cook,
    Orders,
    Build,
    Plan(&'static str),
    Pick(bool),
    CollectNest(crate::town_land::birds::nesting::Harvest),
    Designation(Order),
    Crop(settlement::CropWork),
    MarkStockpile,
    MarkField,
    ObjectWork,
    Care([i32; 4], Option<medicine::Task>),
    MoveFurniture,
    Animal(animals::Order),
    Lead,
    Fill,
    Fish,
    Sit,
    Drink,
    Wash,
    Toilet,
    PlaceTorch(torch::Target),
    WalkHere,
}

pub(crate) struct Entry {
    pub command: Command,
    pub label: String,
    pub blocked: Option<String>,
}
impl Entry {
    fn new(command: Command, label: impl Into<String>) -> Self {
        Self {
            command,
            label: label.into(),
            blocked: None,
        }
    }
    fn blocked(mut self, reason: Option<String>) -> Self {
        self.blocked = reason;
        self
    }
}

fn site_label(k: Kind) -> &'static str {
    match k {
        Kind::Deconstruct | Kind::RemoveBelow(_) | Kind::RemoveAccess { .. } => "Deconstruct now",
        Kind::CutPlants => "Cut plant down",
        Kind::Smooth => "Smooth now",
        Kind::PaintBuilding | Kind::PaintFloor => "Paint now",
        Kind::RemovePaint => "Remove paint",
        Kind::Claim => "Claim now",
        Kind::Stairs(_) | Kind::Shaft(..) => "Carve stairs now",
        Kind::Chop => "Chop down",
        Kind::Gather => "Gather for sticks",
        Kind::Harvest => "Harvest now",
        Kind::Haul => "Haul to stockpile",
        Kind::Collect(_) => "Collect",
        Kind::Mine | Kind::Cut(_) | Kind::Tunnel(_) | Kind::Slice(..) => "Mine now",
    }
}

// Every new simulation action must choose its player-facing command here.
// Object jobs returned by work() flow straight through this mapping. Other
// sources (live catches, designations, etc.) supply their own target below.
impl Job {
    fn menu_entry(self) -> Option<Entry> {
        let designation = |kind| {
            Command::Designation(Order {
                kind,
                at: self.at.to_array(),
            })
        };
        let (command, label) = match self.action {
            Chop | FellMarked => (designation(Kind::Chop), "Chop down"),
            Hunt | HuntMarked | Track => (Command::Animal(animals::Order::Hunt), "Hunt now"),
            Lead { .. } => (Command::Lead, "Lead to pasture"),
            TameMarked => (Command::Animal(animals::Order::Tame), "Tame now"),
            SlaughterMarked => (Command::Animal(animals::Order::Slaughter), "Slaughter now"),
            Harvest => (designation(Kind::Harvest), "Harvest grain"),
            Plant => (Command::ObjectWork, "Plant grain"),
            Tend => (Command::ObjectWork, "Tend grain"),
            GatherMarked => (designation(Kind::Gather), "Gather for sticks"),
            PickMarked => (designation(Kind::Harvest), "Harvest now"),
            SiteWork(kind) => (designation(kind), site_label(kind)),
            SowGrowing => (Command::Crop(settlement::CropWork::Sow), "Sow now"),
            TendGrowing => (Command::Crop(settlement::CropWork::Tend), "Tend now"),
            HarvestGrowing => (Command::Crop(settlement::CropWork::Harvest), "Harvest now"),
            Fish => (Command::Fish, "Fish here"),
            Feed => (Command::Fill, "Fill trough"),
            BuildAt => (Command::Build, "Build now"),
            Cook { .. } | Craft { .. } => (Command::Cook, "Work now"),
            Relocate { .. } => (Command::MoveFurniture, "Relocate now"),
            TakeLoose => (Command::Pick(false), "Pick up"),
            LoadStockpile => (Command::Pick(true), "Haul to stockpile"),
            Sit => (Command::Sit, "Sit here"),
            Privy => (Command::Toilet, "Use outhouse"),
            Wash => (Command::Wash, "Wash"),
            Drink => (Command::Drink, "Drink"),
            // Delivery follows pickup. Personal needs and ground walking use separate controls.
            Clinic(_) | Camp(_) | Haul | UnloadStockpile | Chat | Play | Eat | Rest | Walk => return None,
        };
        Some(Entry::new(command, label))
    }
}

pub(crate) fn options(m: &Map, actor: usize, target: Target) -> Option<(String, Vec<Entry>)> {
    let mut rows = Vec::new();
    let mut title = String::new();
    let mut tile_target = None;
    let mut object = None;
    match target {
        Target::Loose(key) => {
            let item = pickup_snapshot(m, key)?;
            title = item.name()?.into();
            for action in [TakeLoose, LoadStockpile] {
                rows.extend(
                    Job {
                        action,
                        at: item.at(),
                    }
                    .menu_entry(),
                );
            }
        }
        Target::Animal(i) => {
            let a = m.colony.fauna.animals.get(i)?;
            title = format!("{:?}", a.kind);
            if fauna::ridden(m) != Some(i) {
                if let Some(zone) = a.zone && (a.tamed || a.kind.domestic()) {
                    let job = Job { action: Lead { animal:i, zone, attached:false }, at:tile(a.position) };
                    if let Some(entry) = job.menu_entry() {
                        rows.push(entry.blocked(escort::blocked(m,i).map(str::to_owned)));
                    }
                }
                for order in [
                    animals::Order::Hunt,
                    animals::Order::Tame,
                    animals::Order::Slaughter,
                ] {
                    if animals::herd_eligible(a, order) {
                        rows.extend(
                            Job {
                                action: animal_work::order_action(order),
                                at: tile(a.position),
                            }
                            .menu_entry(),
                        );
                    }
                }
            }
        }
        Target::Trough(i) => {
            m.colony.fauna.troughs.get(i)?;
            title = "Trough".into();
            if fauna::keeper(m).is_some() {
                rows.extend(
                    Job {
                        action: Feed,
                        at: tile(m.colony.fauna.troughs[i]),
                    }
                    .menu_entry(),
                );
            }
        }
        Target::Fish(catch, pos) => {
            fishing::Target::new(catch, pos)?;
            if m.caught.contains(&catch.key) {
                return None;
            }
            title = if catch.is_eel() {
                "Eel".into()
            } else {
                crate::items::NAMES[catch.item].into()
            };
            rows.extend(
                Job {
                    action: Fish,
                    at: tile(pos),
                }
                .menu_entry(),
            );
            if catch.is_eel() {
                rows.extend(
                    Job {
                        action: Hunt,
                        at: tile(pos),
                    }
                    .menu_entry(),
                );
            }
        }
        Target::Ground(at) => {
            if !m.inside(IVec2::from_array(at)) {
                return None;
            }
            tile_target = Some(at);
            rows.extend(torch::options(m,actor,None,at));
            if let Some(job) = watch::founding_job(m).filter(|j| j.at.to_array() == at) {
                let (command, label) = match job.action {
                    Camp(watch::Task::MarkStockpile) => (Command::MarkStockpile, "Mark stockpile here"),
                    Camp(watch::Task::MarkField) => (Command::MarkField, "Mark growing zone here"),
                    _ => unreachable!(),
                };
                let taken = m.objects.iter().enumerate().any(|(i, o)| i != actor
                    && o.person.as_ref().and_then(|p| p.job()).is_some_and(|j| j.at == job.at));
                rows.push(Entry::new(command, label).blocked(taken.then(|| "Site already reserved".into())));
            }
            if let Some(i) = blueprint_at(m, at) {
                title = m.plan.blueprints[i].kind.clone();
                rows.push(
                    Job {
                        action: BuildAt,
                        at: IVec2::from_array(at),
                    }
                    .menu_entry()?
                    .blocked(build_now::blocker_for(m, i, Some(actor))),
                );
            } else if m.plan.plans.contains(&at) {
                title = "Construction plan".into();
                let plans = [
                    "Fence",
                    "Palisade",
                    "Gate",
                    "Stakes",
                    "Firepit",
                    "Crate",
                    "Grain Grinder",
                    "Crafting Bench",
                    "Spinner",
                    "Tanning Rack",
                    "Sawbench", "Butcher Table",
                ];
                for kind in plans {
                    let cost = crate::town_pack::book::construction_cost(kind)?
                        .iter()
                        .map(|&(id, n)| format!("{n} {}", crate::items::NAMES[id]))
                        .collect::<Vec<_>>()
                        .join(", ");
                    rows.push(Entry::new(
                        Command::Plan(kind),
                        format!("Build {kind}  \u{b7}  {cost}"),
                    ));
                }
            }
        }
        Target::Object(i) => {
            let o = m.objects.get(i)?;
            let at = site::anchor(m, o);
            object = Some(i);
            tile_target = Some(at);
            title = crate::town_ui::card_name(&o.kind).to_owned();
            if let Some(patient) = medicine::patient_at(m, i)
                && let Some(q) = beds::eligible(patient)
                && let Some(worker) = m.objects.get(actor).and_then(beds::eligible)
                && worker.origin != q.origin
            {
                let mut preview = worker.clone();
                let mut routes = Routes::default();
                routes.rebuild(m, 0);
                let result = medicine::visit_patient(m, &mut preview, &routes, patient, true);
                let task = result.ok().and_then(|_| medicine::task(&preview));
                let mut label = format!("Care for {}", q.name);
                if let Some(t) = task {
                    label.push_str(" - ");
                    label.push_str(t.label());
                }
                rows.push(Entry::new(Command::Care(q.origin, task), label)
                    .blocked(result.err().map(|why| medicine::care_blocker(m, actor, patient, why))));
            }
            rows.extend(torch::options(m,actor,Some(o),at));
            if harvest::tree(o) && let Some(n)=crate::town_land::birds::nesting::harvest_at(m,o.pos().to_array()) {
                let label=if n.item==crate::inventory::EGG {"Collect egg"}else{"Take empty nest"};
                rows.push(Entry::new(Command::CollectNest(n),label).blocked(
                    settlement::forbidden(m,n.at).then(||"Collection forbidden".to_owned())));
            }
            if let Some(job) = relocation::task(o, false) {
                rows.push(job.menu_entry()?.blocked(
                    if relocation::reserved_by_worker(m, o, Some(actor)) {
                        Some("Another villager is moving this item".into())
                    } else if relocation_destination(m, i).is_none() {
                        Some("Destination blocked".into())
                    } else {
                        None
                    }
                ));
            }
            if kitchen::details(o).is_some() {
                let mut entry = Job {
                    action: cooking::station_action(o, i),
                    at: o.pos(),
                }.menu_entry()?;
                if o.kind == "Tanning Rack" { entry.label = "Hang hide".into(); }
                rows.push(entry.blocked(cook_blocker(m, actor, i)));
                rows.push(Entry::new(
                    Command::Orders,
                    if kitchen::any_keep(o) {
                        "Manage orders".to_owned()
                    } else {
                        format!("Manage orders  ({})", o.batches)
                    },
                ));
            }
            if let Some(at) = needs::seat_tile(m, o) {
                rows.extend(Job { action: Sit, at }.menu_entry());
            }
            if needs::toilet_at(m, o.pos()) && o.kind == "Outhouse" {
                rows.extend(
                    Job {
                        action: Privy,
                        at: o.pos(),
                    }
                    .menu_entry(),
                );
            }
            if o.group == 0 && o.level == 0 && o.elevation == 0. && !o.decor && !o.dead() {
                let mut add = |kind, label| {
                    rows.push(Entry::new(Command::Designation(Order { kind, at }), label))
                };
                if harvest::ripe_apples(o) {
                    add(Kind::Harvest, "Pick apples");
                }
                if harvest::bush_ready(o) {
                    if harvest::fruit(o) == harvest::Fruit::Ripe {
                        add(Kind::Harvest, "Pick berries");
                    } else {
                        add(Kind::Gather, "Gather for sticks");
                    }
                }
                if !(settlement::is_crop(&o.kind) && settlement::in_growing_zone(m, at)) {
                    rows.extend(work(o).and_then(Job::menu_entry));
                }
            }
        }
    }
    if let Some(at) = tile_target {
        let mut add_site = |order: Order| {
            if !site::is_site_work(order.kind)
                || rows
                    .iter()
                    .any(|e| e.command == Command::Designation(order))
            {
                return;
            }
            if let Some(i) = object
                && site::object_target(m, order) != Some(i)
            {
                return;
            }
            if matches!(order.kind, Kind::Deconstruct | Kind::RemoveBelow(_))
                && site::object_target(m, order).is_some_and(|i| m.objects[i].kind == "Floor")
            {
                return;
            }
            if site::valid(m, order) {
                rows.extend(
                    Job {
                        action: SiteWork(order.kind),
                        at: IVec2::from_array(order.at),
                    }
                    .menu_entry(),
                );
            }
        };
        for &order in m.plan.orders.iter().filter(|o| o.at == at) {
            add_site(order);
        }
        if object.is_some() {
            for kind in [Kind::Mine, Kind::CutPlants, Kind::Deconstruct] {
                add_site(Order { kind, at });
            }
        }
        if let Some(action) = settlement::crop_work(m, at) {
            let job = Job {action: crop_action(action),at: IVec2::from_array(at)};
            if let Some(entry) = job.menu_entry() {
                let reason = if action == settlement::CropWork::Sow {
                    m.plan.area_at(at).and_then(|z| z.growing.as_ref())
                        .filter(|g| settlement::seed_stock(m, g.crop) == 0
                            && !tools::ground_seed_available(m, g.crop.seed()))
                        .map(|g| format!("Need {}", crate::items::NAMES[g.crop.seed()]))
                } else {None};
                rows.push(entry.blocked(reason));
            }
            if title.is_empty() {
                title = "Growing zone".into();
            }
        }
        if needs::source(m, IVec2::from_array(at)) {
            for action in [Drink, Wash] {
                rows.extend(
                    Job {
                        action,
                        at: IVec2::from_array(at),
                    }
                    .menu_entry(),
                );
            }
            if title.is_empty() {
                title = "Water".into();
            }
        }
    }
    if title.is_empty() {
        title = "Work site".into();
    }
    if m.objects.get(actor).and_then(|o| o.person.as_deref()).is_some_and(designated::returning) {
        for row in &mut rows {
            if matches!(row.command, Command::Animal(animals::Order::Hunt | animals::Order::Slaughter)) {
                row.blocked = Some("Deliver the previous kill first".into());
            }
        }
    }
    (!rows.is_empty()).then_some((title, rows))
}

pub(crate) fn issue(
    m: &mut Map,
    actor: usize,
    target: Target,
    command: Command,
) -> Result<String, String> {
    let o = m
        .objects
        .get(actor)
        .filter(|o| o.kind == "Villager" && !o.dead() && !o.undead())
        .ok_or("Select a living villager")?;
    let mut p = o.person.clone().ok_or("Select a villager")?;
    if p.controlled || p.drafted {
        return Err("Leave direct control or undraft first".into());
    }
    let entry = options(m, actor, target)
        .and_then(|(_, v)| v.into_iter().find(|e| e.command == command))
        .ok_or("Job no longer available")?;
    if let Some(reason) = entry.blocked {
        return Err(reason);
    }
    let at = match target {
        Target::Object(i) => IVec2::from_array(site::anchor(m, &m.objects[i])),
        Target::Ground(cell) => IVec2::from_array(cell),
        Target::Animal(i) => tile(m.colony.fauna.animals[i].position),
        Target::Trough(i) => tile(m.colony.fauna.troughs[i]),
        Target::Fish(_, pos) => tile(pos),
        Target::Loose(key) => {
            if let Command::Pick(haul) = command {
                return direct_pickup(m, actor, key, haul);
            } else {
                return Err("Choose a pickup".into());
            }
        }
    };
    match (target, command) {
        (Target::Object(_), Command::CollectNest(n)) => return direct_pickup(m,actor,LooseTarget::Nest(n),false),
        (Target::Object(i), Command::Cook) => return direct_cook(m, actor, i),
        (_, Command::Designation(order)) => {
            return Ok(direct(m, actor, order.at, Some(order.kind)));
        }
        (Target::Ground(cell), Command::Build | Command::Plan(_)) => {
            if let Command::Plan(kind) = command {
                queue_blueprint(m, Object::at(kind, at.x, at.y, 0))?;
                if let Some(reason) = build_now::blocker_for(m, m.plan.blueprints.len() - 1, Some(actor)) {
                    return Ok(format!("Planned {kind} · {reason}"));
                }
            }
            let i = blueprint_at(m, cell).ok_or("Plan no longer available")?;
            return direct_build(m, actor, i);
        }
        _ => {}
    }
    let mut routes = Routes::default();
    routes.rebuild(m, 0);
    let mut claim = None;
    let mut job = Job { at, action: Walk };
    match (target, command) {
        (Target::Ground(cell), Command::WalkHere) => return Ok(direct(m,actor,cell,None)),
        (Target::Ground(_) | Target::Object(_), Command::PlaceTorch(site)) => {
            job.at=site.approach;
            let path=routes.find(m,p.position,job).ok_or("No route to torch placement")?;
            let end=path.back().map_or(p.position,|step|step.dest);
            if end.distance(site.base)>1.55 {return Err("Torch placement out of reach".into());}
            p.assign(job);
            p.path=path;
            p.torch_target=Some(site);
        }
        (Target::Object(i), Command::Care(key, expected)) => {
            let patient = medicine::patient_at(m, i)
                .filter(|o| beds::eligible(o).is_some_and(|q| q.origin == key))
                .ok_or("Patient moved")?;
            medicine::visit_patient(m, &mut p, &routes, patient, true)
                .map_err(|why| medicine::care_blocker(m, actor, patient, why))?;
            if medicine::task(&p) != expected { return Err("Patient needs changed".into()); }
        }
        (Target::Animal(i), Command::Lead) => {
            escort::start(m,&mut p,&routes,i).ok_or("No safe route to lead this animal")?;
        }
        (Target::Fish(catch, pos), Command::Fish) => {
            let fish = fishing::Target::new(catch, pos).ok_or("Fish unavailable")?;
            if !fishing::plan(m, &mut p, &routes, &[fish]) || !fishing::can_continue(m, &p, actor) {
                return Err(
                    "Fishing needs daylight, rest, a reachable bank, and rod and bait carried or in reachable storage"
                        .into(),
                );
            }
        }
        (Target::Fish(catch, pos), Command::Animal(animals::Order::Hunt)) => {
            let fish = fishing::Target::new(catch, pos).ok_or("Eel unavailable")?;
            fishing::issue_hunt(m, &mut p, &routes, fish)?;
        }
        (Target::Object(i), Command::MoveFurniture) => {
            let o = &m.objects[i];
            job = relocation::task(o, false).ok_or("No destination")?;
            if relocation::reserved_by_worker(m, o, Some(actor)) {
                return Err("Another villager is moving this item".into());
            }
            let end = relocation_destination(m, i).ok_or("Destination blocked")?;
            let path = relocation::pickup_path(m, &routes, p.position, i, &end)
                .ok_or("Furniture in use or destination unreachable")?;
            p.assign(job);
            p.path = path;
        }
        _ => {
            job.action = match command {
                Command::Animal(order) => {
                    let mark = animals::Mark {
                        id: m.colony.fauna.next_order + 1,
                        order,
                    };
                    claim = Some(mark);
                    animal_work::action(mark)
                }
                Command::ObjectWork => {
                    work(
                        &m.objects[match target {
                            Target::Object(i) => i,
                            _ => unreachable!(),
                        }],
                    )
                    .ok_or("Crop unavailable")?
                    .action
                }
                Command::Crop(c) => crop_action(c),
                Command::MarkStockpile => Camp(watch::Task::MarkStockpile),
                Command::MarkField => Camp(watch::Task::MarkField),
                Command::Fill => Feed,
                Command::Sit => {
                    if let Target::Object(i) = target {
                        job.at = needs::seat_tile(m, &m.objects[i]).ok_or("Seat unavailable")?;
                    }
                    Sit
                }
                Command::Toilet => {
                    if privy::occupied(m, at, Some(actor)) {
                        return Err("Outhouse occupied".into());
                    }
                    Privy
                }
                Command::Drink => Drink,
                Command::Wash => Wash,
                Command::Care(..) | Command::Pick(_) | Command::CollectNest(_)
                | Command::Lead
                | Command::Cook
                | Command::Orders
                | Command::Build
                | Command::Plan(_)
                | Command::Designation(_)
                | Command::MoveFurniture
                | Command::Fish => return Err("Job unavailable".into()),
                Command::WalkHere | Command::PlaceTorch(_) => return Err("Torch placement target changed".into()),
            };
            if matches!(command, Command::Crop(_)) {
                assign_crop(m, &mut p, &routes, job)?;
            } else {
                let (supplies,from)=tools::trip(m,&p,&routes,job.action).ok_or_else(||match job.action{
                    Plant=>"Need wheat seeds and a hoe or digging stick",
                    Hunt|HuntMarked|Track=>"Need a spear, sword, axe or bow with arrows",
                    SlaughterMarked=>"Need a knife",
                    _=>"Need a reachable tool",
                })?;
                let path = routes.find(m, from, job).ok_or("No route to work")?;
                p.assign(job);
                supplies.start(&mut p,path);
            }
        }
    }
    let old = if let Some(mark) = claim {
        m.colony.fauna.next_order = mark.id;
        p.animal_order = Some(mark.id);
        match target {
            Target::Animal(i) => m.colony.fauna.animals[i].order.replace(mark),
            Target::Object(i) => m.objects[i].animal_order.replace(mark),
            _ => unreachable!(),
        }
    } else {
        None
    };
    for (i, o) in m.objects.iter_mut().enumerate() {
        if i != actor
            && let Some(other) = o.person.as_mut()
            && (old.is_some_and(|mark| other.animal_order == Some(mark.id))
                || matches!(
                    command,
                    Command::ObjectWork | Command::Crop(_) | Command::Fill | Command::MoveFurniture
                ) && other.job() == Some(job))
        {
            other.cancel();
        }
    }
    designated::drop_cargo(m, &mut p);
    p.stay = false;
    p.issued = true;
    let msg = format!("{} · {}", p.name, entry.label);
    m.objects[actor].person = Some(p);
    Ok(msg)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> Town {
        let mut town = Town {
            map: Map::blank(24),
            ..default()
        };
        let mut o = Object::at("Villager", -3, 0, 0);
        o.person = Some(Box::new(Person::new(&town.map, &o, 0)));
        town.map.objects.push(o);
        town
    }
    #[test]
    fn forced_river_rock_uses_bank_reach_without_stockpile() {
        use crate::{inventory::ROCK, town_fish::river};
        let mut town = setup();
        let m = &mut town.map;
        let at = IVec2::ZERO;
        for x in -1..=1 {
            for z in -1..=1 {
                m.cell(ivec2(x, z)).kind = "Water".into();
            }
        }
        let bank = vec3(-1.5, 0., 0.5);
        let rock = (0..1024).find_map(|seed| {
            m.seed = Some(seed);
            river::find(m, at).filter(|r| r.item == ROCK && r.in_reach(bank))
        }).unwrap();
        let target = Target::Loose(LooseTarget::River(at));
        let pick = Command::Pick(false);
        assert!(options(m, 0, target).unwrap().1.iter().any(|row| row.command == pick));
        assert!(issue(m, 0, target, Command::Pick(true)).is_err());
        assert!(direct(m, 0, at.to_array(), Some(Kind::Gather)).contains("Picking up"));
        issue(m, 0, target, pick).unwrap();
        let p = m.objects[0].person.as_ref().unwrap();
        assert_eq!(p.job().unwrap().at, at);
        assert!(rock.in_reach(p.path.back().unwrap().dest));
        assert!(p.path.iter().all(|step| m.water_depth(tile(step.dest)) == 0));
        test_advance(&mut town, &mut Edit::default(), 80);
        assert!(town.map.gathered.contains(&at.to_array()));
        assert!(issue(&mut town.map, 0, target, pick).is_err());
        let mut f = crate::town_health::fighter(&town.map.objects[0]);
        assert_eq!(f.carried(&[ROCK]).unwrap().qty, 1);
    }

    #[test]
    fn floor_click_walks_over_water_and_preserves_deconstruction_tool() {
        let mut town = setup();
        let m = &mut town.map;
        let at = IVec2::ZERO;
        m.cell(at).kind = "Water".into();
        let ground = Target::Ground([0, 0]);
        let (_, rows) = options(m, 0, ground).unwrap();
        assert!(rows.iter().any(|e| e.command == Command::Drink));
        assert!(rows.iter().any(|e| e.command == Command::Wash));
        m.objects.push(Object::at("Floor", 0, 0, 0));
        assert!(options(m, 0, Target::Object(1)).is_none());
        assert!(options(m, 0, ground).is_none());
        assert!(issue(m, 0, ground, Command::Drink).is_err());
        for action in [Drink, Wash] {
            assert!(needs::choices(m, m.objects[0].person.as_ref().unwrap(), action).is_empty());
        }
        assert!(site::mark_deconstruction(m, 1).unwrap());
        assert!(options(m, 0, ground).is_none());
        assert!(walk_floor(m, 0, 1).contains("Walking"));
        let p = m.objects[0].person.as_ref().unwrap();
        assert_eq!(p.job().unwrap().action, Walk);
        assert_eq!(p.path.back().unwrap().dest, vec3(0.5, m.base(&m.objects[1]) + 0.12, 0.5));
    }

    #[test]
    fn object_work_inherits_the_selected_villager_menu() {
        let mut town = setup();
        let m = &mut town.map;
        for (kind, progress, label) in [
            ("Pine", None, "Chop down"),
            ("Hare", None, "Hunt now"),
            ("Bird", None, "Hunt now"),
            (fauna::CAT, None, "Hunt now"),
            ("Grain", Some(0.), "Plant grain"),
            ("Grain", Some(0.4), "Tend grain"),
            ("Grain", Some(1.), "Harvest grain"),
        ] {
            let mut o = Object::at(kind, 2, 0, 0);
            o.work_order = progress;
            let job = work(&o).unwrap();
            let entry = job.menu_entry().unwrap();
            m.objects.push(o);
            let (_, rows) = options(m, 0, Target::Object(1)).unwrap();
            assert_eq!(
                rows.iter()
                    .filter(|r| r.command == entry.command && r.label == label)
                    .count(),
                1,
                "{kind}"
            );
            m.objects.pop();
        }
    }

    #[test]
    fn bird_hunt_follows_saved_mark_and_fails_safely_after_removal() {
        let mut town = setup();
        let m = &mut town.map;
        m.objects.push(Object::at("Bird", 2, 0, 0));
        let command = Command::Animal(animals::Order::Hunt);
        issue(m, 0, Target::Object(1), command).unwrap();
        let id = m.objects[1].animal_order.unwrap().id;
        assert_eq!(m.objects[0].person.as_ref().unwrap().animal_order, Some(id));
        m.objects[1].x = 3;
        assert!(animals::jobs(m).any(|(mark, at)| mark.id == id && at == ivec2(3,0)));
        let mut loaded: Map = serde_json::from_str(&serde_json::to_string(m).unwrap()).unwrap();
        assert_eq!(animals::finish(&mut loaded,id), (true,Some(1)));
        loaded.objects.remove(1);
        let count = loaded.drops.len();
        assert!(count > 0);
        assert_eq!(animals::finish(&mut loaded,id), (false,None));
        assert_eq!(count,loaded.drops.len());
        assert!(issue(&mut loaded,0,Target::Object(1),command).is_err());
    }

    #[test]
    fn bush_options_recheck_ripeness_and_keep_plant_after_harvest() {
        let mut town = setup();
        let m = &mut town.map;
        m.objects.push(Object::at("Red berry bush", 2, 0, 0));
        let target = Target::Object(1);
        let (_, opts) = options(m, 0, target).unwrap();
        assert_eq!(opts[0].label, "Pick berries");
        assert!(opts.iter().any(|e| e.label == "Cut plant down"));
        issue(m, 0, target, opts[0].command).unwrap();
        test_advance(&mut town, &mut Edit::default(), 120);
        assert!(town.map.drops.is_empty());
        let mut f = crate::town_health::fighter(&town.map.objects[0]);
        assert_eq!(std::iter::from_fn(|| f.carried(&[crate::inventory::BERRIES])).count(), 2);
        assert!(issue(&mut town.map, 0, target, opts[0].command).is_err());
        assert_eq!(
            options(&town.map, 0, target).unwrap().1[0].label,
            "Gather for sticks"
        );
    }
    #[test]
    fn pick_berries_keeps_each_variety_and_respects_forbidden_and_distant_plants() {
        let mut town = setup();
        let m = &mut town.map;
        for (x, kind) in [(0, "Red berry bush"), (2, "Blueberry bush"), (4, "Blackberry bush"),
            (5, "Red berry bush"), (9, "Blueberry bush"), (6, harvest::APPLE_TREE)] {
            m.objects.push(Object::at(kind, x, 0, 0));
        }
        m.plan.forbidden.insert([5, 0]);
        let clicked = Target::Object(1);
        let command = options(m, 0, clicked).unwrap().1.into_iter()
            .find(|e| e.label == "Pick berries").unwrap().command;
        issue(m, 0, clicked, command).unwrap();
        assert_eq!(m.objects[0].person.as_ref().unwrap().job().unwrap().at, IVec2::ZERO);
        test_advance(&mut town, &mut Edit::default(), 240);
        let saved = serde_json::to_vec(&town.map).unwrap();
        let loaded: Map = serde_json::from_slice(&saved).unwrap();
        assert!(loaded.drops.is_empty());
        let mut f = crate::town_health::fighter(&loaded.objects[0]);
        for item in crate::inventory::BERRIES..=crate::inventory::BLACKBERRIES {
            assert_eq!(std::iter::from_fn(|| f.carried(&[item])).count(), 2);
        }
        for o in &loaded.objects[4..=6] { assert_eq!(harvest::fruit(o), harvest::Fruit::Ripe); }
    }

    #[test]
    fn animal_command_targets_one_animal_even_when_they_share_a_tile() {
        let mut town = setup();
        let m = &mut town.map;
        for _ in 0..2 {
            m.colony.fauna.animals.push(fauna::new_animal(
                fauna::Kind::Deer,
                0,
                vec3(2.5, 0., 0.5),
                0.,
                0.,
            ));
        }
        issue(
            m,
            0,
            Target::Animal(1),
            Command::Animal(animals::Order::Tame),
        )
        .unwrap();
        assert!(m.colony.fauna.animals[0].order.is_none());
        let id = m.colony.fauna.animals[1].order.unwrap().id;
        m.colony.fauna.animals[1].position.x += 1.;
        let mut routes = Routes::default();
        routes.rebuild(m, 0);
        let mut person = m.objects[0].person.take().unwrap();
        animal_work::refresh(m, &mut person, &routes);
        assert_eq!(person.animal_order, Some(id));
        assert!(person.issued);
        assert_eq!(person.job().unwrap().at, ivec2(3, 0));
    }
    #[test]
    fn hunter_finishes_return_before_another_hunt_now() {
        let mut town = setup();
        town.map.colony.store = [-4, 0];
        town.map.colony.fauna = crate::town_fauna::wilderness();
        for x in [2, 6] {
            town.map.colony.fauna.animals.push(fauna::new_animal(
                fauna::Kind::Deer, 0, vec3(x as f32 + 0.5, 0., 0.5), 0., 0.,
            ));
        }
        let hunt = Command::Animal(animals::Order::Hunt);
        issue(&mut town.map, 0, Target::Animal(0), hunt).unwrap();
        let mut edit = Edit::default();
        let mut routes = Routes::default();
        for _ in 0..300 {
            simulate(&mut town, &mut edit, &mut routes, 0.1);
            if town.map.colony.fauna.animals.len() == 1 { break; }
        }
        assert_eq!(town.map.colony.fauna.animals.len(), 1, "{:?} {:?}", town.map.objects[0].person.as_ref().unwrap().job(), town.map.colony.fauna.animals[0].position);
        assert!(issue(&mut town.map, 0, Target::Animal(0), hunt).is_err());
        assert!(town.map.colony.fauna.animals[0].order.is_none());
        // Stop at delivery, before another villager can cook or haul the yield.
        for _ in 0..240 {
            simulate(&mut town, &mut edit, &mut routes, 0.1);
            if !designated::returning(town.map.objects[0].person.as_ref().unwrap()) { break; }
        }
        assert!(!designated::returning(town.map.objects[0].person.as_ref().unwrap()));
        let (_, _, products) = crate::town_harvest::butcher_yield(crate::inventory::DEER, 0);
        let meat = town.map.drops.iter().filter(|d| d.loot.item == crate::inventory::MEAT)
            .map(|d| d.loot.qty).sum::<u16>();
        assert_eq!(u32::from(meat) + town.map.colony.stock[2], 7);
        for &(item, count) in products {
            assert_eq!(town.map.drops.iter().filter(|d| d.loot.item == item)
                .map(|d| d.loot.qty).sum::<u16>(), count);
        }
        assert!(town.map.drops.iter().all(|d| d.at[0] < 0.));
        issue(&mut town.map, 0, Target::Animal(0), hunt).unwrap();
        assert!(issue(&mut town.map, 0, Target::Animal(1), hunt).is_err());
    }

    #[test]
    fn plan_choice_retains_site_until_materials_arrive() {
        let mut town = setup();
        let m = &mut town.map;
        m.plan.plans.insert([2, 0]);
        let t = Target::Ground([2, 0]);
        assert!(options(m, 0, t).unwrap().1.iter().any(|e|
            e.command == Command::Plan("Fence") && e.blocked.is_none()));
        issue(m, 0, t, Command::Plan("Fence")).unwrap();
        let (_, rows) = options(m, 0, t).unwrap();
        assert_eq!(rows[0].command, Command::Build);
        assert!(rows[0].blocked.is_some());
        harvest::product(m, vec3(0., 0., 2.), crate::inventory::STICK, 4, 0);
        assert!(issue(m, 0, t, Command::Build).is_err());
        crate::town_storage::store_sticks(m, 4);
        let p = m.objects[0].person.as_mut().unwrap();
        let mut f = crate::Fighter::new(0.);
        p.equipment.apply(&mut f);
        for slot in 0..20 { f.take_slot(slot); }
        f.store(crate::inventory::HAMMER, 1, None, 0).unwrap();
        p.equipment.sync(&f);
        issue(m, 0, t, Command::Build).unwrap();
        test_advance(&mut town, &mut Edit::default(), 180);
        assert_eq!(town.map.objects[1].kind, "Fence");
    }
}
