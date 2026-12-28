use super::*;

/// One portable recipe shown in the overhead Crafting tab.
#[derive(Clone, Debug)]
pub(crate) struct CraftRow {
    pub id: usize,
    pub item: usize,
    pub group: usize,
    pub title: String,
    pub cost: String,
    pub ready: bool,
    pub reason: String,
}

/// UI-facing state for crafting without opening personal inventory.
#[derive(Resource, Default)]
pub(crate) struct Overhead {
    pub rows: Vec<CraftRow>,
    pub actor: String,
    pub status: String,
    message_until: f32,
    pub source: String,
    pub qty: u16,
    pub busy: bool,
    pub request: Option<usize>,
    pub cycle_source: bool,
    pub cancel: bool,
    owner: Option<usize>,
    book: Book,
    yard: Yard,
    scene: Option<(u64, crate::editor::LootScene)>,
}

fn output_item(recipe: &Recipe) -> Option<usize> {
    match recipe.out {
        Item(id, _) => Some(id),
        Prop(_) => None,
    }
}

pub(crate) fn update(
    mut state: ResMut<Overhead>,
    mut t: ResMut<Town>,
    mut edit: ResMut<crate::editor::Edit>,
    menu: Res<crate::menu::Menu>,
    time: Res<Time>,
    mut pending_check: Local<f32>,
) {
    let settlement = t.active
        && !t.editor_only && !edit.watch && edit.player.is_none();
    let visible = settlement && t.dock == crate::settlement_ui::Dock::Crafting;
    // The same worker keeps this queue after panel close or a selection change.
    // Check the displayed name too, since removing an object can shift indices.
    let continuing = settlement && state.busy && state.owner == t.crafting_actor
        && state.owner.is_some_and(|i| {
            t.map.objects.get(i).and_then(|o| o.person.as_ref())
                .is_some_and(|p| p.name == state.actor && !p.controlled && !p.drafted)
        });
    if state.busy && !continuing {
        *state = Overhead::default();
        t.crafting_actor = None;
    }
    // Avoid an object scan on every frame when the player has no active handoff.
    let next_check = &mut *pending_check;
    let check = settlement && !continuing && (visible || time.elapsed_secs() >= *next_check);
    if check { *next_check = time.elapsed_secs() + 0.5; }
    let pending = check.then(|| t.map.objects.iter().position(|o| {
        o.person.as_ref().is_some_and(|p| !p.controlled && !p.drafted
            && p.saved_book.as_ref().is_some_and(|q| q.handoff && !q.paused)
            && !o.dead() && !o.undead())
    })).flatten();
    let actor = if continuing { state.owner } else { pending.or(t.selected) }.filter(|&i| (visible || continuing || pending.is_some()) && t.map.objects.get(i).is_some_and(|o| {
        o.person.is_some() && o.kind == "Villager" && !o.dead() && !o.undead()
    }));
    let Some(index) = actor else {
        if t.crafting_actor.is_some() { t.crafting_actor = None; }
        if state.owner.is_some() || state.request.is_some() {
            *state = Overhead::default();
        }
        if visible { state.status = "Select a living villager to craft".into(); }
        return;
    };
    if menu.open { return; }
    let state = &mut *state;
    let t = &mut *t;
    if state.owner != Some(index) || pending.is_some() {
        *state = Overhead { owner: Some(index), qty: 1, ..default() };
        state.book.open_crafting();
        if let Some(saved) = &t.map.objects[index].person.as_ref().unwrap().saved_book
            && saved.handoff {
            state.book.restore(saved, &t.map);
        }
    }
    let person = t.map.objects[index].person.as_ref().unwrap();
    state.actor.clone_from(&person.name);
    person.equipment.load(&mut state.yard);
    crate::town_health::load(&t.map.objects[index], &mut state.yard.f[0]);
    state.yard.f[0].p = person.position;
    state.yard.f[0].yaw = person.heading;
    if state.qty == 0 { state.qty = 1; }
    if state.scene.as_ref().is_none_or(|(rev, _)| *rev != t.revision) {
        state.scene = Some((t.revision, crate::editor::LootScene::build(t)));
    }
    let Overhead { scene, yard, book, .. } = state;
    let scene = &scene.as_ref().expect("scene initialized").1;
    let from = yard.f[0].p;
    yard.nearby.clear();
    discover(yard, &t.map, index, |at| scene.loot_path(&t.map, from, at, None));
    let clear = |m: &Map, at| scene.loot_path(m, from, at, None);
    let stations = Stations::default();

    let opts = sources(yard);
    if !opts.contains(&book.source) {
        book.source = Filter::All;
        state.request = None;
        book.message = "Nearby source out of reach".into();
    }
    if visible && state.owner != t.selected {
        state.request = None;
        state.cycle_source = false;
    }
    if state.cycle_source {
        let pos = opts.iter().position(|v| *v == book.source).unwrap_or(0);
        book.source = opts[(pos + 1) % opts.len()];
        state.cycle_source = false;
    }
    if state.cancel {
        book.orders.cancel();
        state.cancel = false;
        book.message = "Craft queue canceled".into();
    }
    book.qty = state.qty.max(1);
    if let Some(id) = state.request.take() {
        let stock = book.available_stock(yard, t, book.source);
        let stock = book.free_stock(stock);
        if let Some(recipe) = book.recipes().get(id)
            && book.includes(recipe)
        {
            match availability(yard, &stock, recipe, stations, false, book.qty) {
                Ok(()) => {
                    book.selected = id;
                    book.enqueue_ready(yard, &t.map, false);
                }
                Err(reason) => book.message = reason.into(),
            }
        }
    }
    let dt = time.delta_secs().min(0.1)
        * f32::from(t.map.colony.speed.min(5));
    let fetching = book.fetching(yard, t, index, dt);
    if fetching { edit.dirty = true; }
    let completed = !fetching && book.advance(
        yard,
        &mut t.map,
        index,
        dt,
        clear,
        |m, at| scene.loot_path(m, from, at, None),
    );
    if completed {
        if let Some(person) = t.map.objects[index].person.as_mut() {
            person.equipment = Equipment::capture(&yard.f[0], yard.selected);
        }
        edit.dirty = true;
        t.revision += 1;
        state.scene = None;
    }
    state.busy = !book.paused && book.orders.iter().any(|row| !row.task.held);
    if book.orders.len() > 0 || t.crafting_actor == Some(index) || pending.is_some() {
        book.handoff = state.busy;
        t.map.objects[index].person.as_mut().unwrap().saved_book = book.snapshot();
        edit.dirty = true;
    }
    t.crafting_actor = state.busy.then_some(index);
    state.status = if state.busy {
        let mut progress = book.status().lines().next().unwrap_or_default().to_owned();
        if t.map.colony.speed == 0 { progress.push_str("  (paused)"); }
        progress
    } else {
        if !book.message.is_empty() {
            state.message_until = time.elapsed_secs() + 2.5;
            std::mem::take(&mut book.message)
        } else if time.elapsed_secs() < state.message_until {
            state.status.clone()
        } else {
            String::new()
        }
    };
    // Recipe availability is needed only while the list is on screen.
    if !visible { return; }
    state.source = if book.source == Filter::All { "Auto storage".into() } else { source_name(book.source, &t.map) };
    if completed { yard.nearby.clear(); }
    let stock = book.available_stock(yard, t, book.source);
    let stock = book.free_stock(stock);
    state.rows = book.recipes().iter().enumerate().filter_map(|(id, recipe)| {
        if !book.includes(recipe) { return None; }
        let item = output_item(recipe)?;
        let result = availability(yard, &stock, recipe, stations, false, state.qty);
        Some(CraftRow {
            id,
            item,
            group: recipe.section(),
            title: recipe.title(),
            cost: format!("{} â€¢ {}", recipe.cost(), recipe.station.label()),
            ready: result.is_ok(),
            reason: result.err().unwrap_or_default().into(),
        })
    }).collect();
}
