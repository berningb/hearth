use super::*;

#[test]
fn reinforced_gear_has_forty_uses_and_rejects_invalid_wear() {
    for id in [AXE, KNIFE, SPEAR].into_iter().chain(HAMMER..=BASKET) {
        assert!(
            RECIPES
                .iter()
                .any(|r| r.out == Item(id, 1) && r.reinforces())
        );
        let mut f = crate::Fighter::new(0.);
        // A new fighter starts with an axe. Isolate this specific copy.
        f.bag.fill(None);
        let slot = f.store(id, 1, None, items::REINFORCED).unwrap();
        for left in (1..=40).rev() {
            assert_eq!(items::condition(f.wear_at(slot)).0, left);
            assert!(carry::valid_state(Some(id), f.wear_at(slot)));
            assert!(f.work_use(id));
        }
        assert!(!f.work_use(id));
        assert!(!carry::valid_state(Some(id), items::REINFORCED + 40));
    }
}

#[test]
fn tools_are_single_portable_recipes_and_preserve_condition_until_breakage() {
    use crate::town_storage::{self, Place};
    for id in HAMMER..=BASKET {
        assert!(items::portable(id) && hand_item(id) && !items::CATALOG[id].stack);
        let (_, quantity, needs_bench) = camp_recipe(id).unwrap();
        assert_eq!(quantity, 1);
        assert_eq!(needs_bench, id != HAMMER);
        assert!(town_icons::Icons::default().model_item(id).is_some());
        let mut f = crate::Fighter::new(0.);
        assert!(f.store(id, 2, None, 0).is_none());
        let slot = f.store(id, 1, None, 0).unwrap();
        for _ in 0..24 {
            assert!(f.work_use(id));
        }
        let loot = f.take_slot(slot).unwrap();
        assert_eq!((loot.wear, loot.qty), (24, 1));
        let mut m = Map::blank(16);
        m.objects.push(Object::at("Shelf", 3, 0, 0));
        let place = Place::Furn(0);
        assert_eq!(
            town_storage::stow_loot(&mut m, place, loot.clone()),
            Some(1)
        );
        let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        assert!(town_storage::take_gear(&mut m, place, &loot));
        assert!(!town_storage::take_gear(&mut m, place, &loot));
        let src = f.receive_loot(loot, None).unwrap();
        f.swap_slots(src, HAND);
        f.weapon = id;
        assert!(f.work_use(id));
        assert_eq!(f.bag[HAND], None);
        assert!(!f.work_use(id));
    }
}

#[test]
fn catalog_sections_and_sort_follow_display_names() {
    let mut b = Book::default();
    let y = Yard::default();
    let stock = Stock::read(&y, Filter::All);
    b.category = 0;
    let all = visible(&b, &y, &stock, Stations::default(), false);
    assert!(!all.is_empty());
    assert!(
        all.windows(2)
            .all(|w| RECIPES[w[0].0].name() <= RECIPES[w[1].0].name())
    );
    b.sort = 1;
    let reverse = visible(&b, &y, &stock, Stations::default(), false);
    assert!(
        reverse
            .windows(2)
            .all(|w| RECIPES[w[0].0].name() >= RECIPES[w[1].0].name())
    );
    let hand = RECIPES.iter().filter(|r| !r.placed() && r.station == Station::Hand).count();
    assert_eq!(all.len(), hand);
    assert!(all.iter().all(|&(i, _)| RECIPES[i].station == Station::Hand));
    let mut total = 0;
    for section in 2..GROUPS.len() {
        b.category = section;
        let rows = visible(&b, &y, &stock, Stations::default(), false);
        total += rows.len();
        assert!(rows.iter().all(|(id, _)| RECIPES[*id].section() == section));
    }
    assert_eq!(total, hand);
}

#[test]
fn favorites_and_ready_first_are_respected() {
    let mut b = Book::default();
    let mut y = Yard::default();
    y.f[0].pack = carry::starter();
    let stock = Stock::read(&y, Filter::All);
    b.category = 1;
    let none = visible(&b, &y, &stock, Stations::default(), false);
    assert!(none.is_empty());
    let chosen = RECIPES.iter().position(|r| r.name() == "Ration").unwrap();
    b.pinned.push(chosen);
    assert_eq!(
        visible(&b, &y, &stock, Stations::default(), false)
            .iter()
            .map(|x| x.0)
            .collect::<Vec<_>>(),
        vec![chosen]
    );
    b.category = 0;
    b.filter = 0;
    b.sort = 2;
    let rows = visible(&b, &y, &stock, Stations::default(), false);
    let first_missing = rows
        .iter()
        .position(|(_, ready)| !*ready)
        .unwrap_or(rows.len());
    assert!(rows[..first_missing].iter().all(|(_, ready)| *ready));
    assert!(rows[first_missing..].iter().all(|(_, ready)| !*ready));
    b.filter = 1;
    assert!(
        visible(&b, &y, &stock, Stations::default(), false)
            .iter()
            .all(|(_, ready)| *ready)
    );
}

#[test]
fn recipe_times_match_hand_table_and_placed_work() {
    assert!(
        RECIPES
            .iter()
            .any(|r| !r.placed() && r.station == Station::Hand && r.seconds() == 1.25)
    );
    assert!(
        RECIPES
            .iter()
            .any(|r| !r.placed() && r.station == Station::Table && r.seconds() == 2.)
    );
    assert!(
        RECIPES
            .iter()
            .filter(|r| r.placed())
            .all(|r| r.seconds() == 3.)
    );
}

#[test]
fn hand_list_excludes_bench_tools_and_bench_orders_survive_reload() {
    let mut book = Book::default();
    book.open_crafting();
    let mut m = Map::blank(24);
    let mut bench = Object::at("Crafting Bench", 0, 0, 0);
    bench.batches = 2; // Legacy bow order, no string available.
    let rows = kitchen::order(&bench);
    let axe = rows.iter().copied().find(|&id| {
        kitchen::row_details(&bench, id).is_some_and(|(name, _)| name == items::NAMES[AXE])
    }).unwrap();
    let base = |id| RECIPES.iter().find(|r| r.out == Item(id, 1) && !r.reinforces()).unwrap();
    assert!(book.includes(base(HAMMER)));
    assert!(!book.includes(base(AXE)));
    assert!(kitchen::adjust(&mut bench, axe, true));
    m.objects.push(bench);
    let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
    assert_eq!(kitchen::count(&m.objects[0], 0), 2);
    assert_eq!(kitchen::count(&m.objects[0], axe), 1);
    assert!(!kitchen::available(&m, 0, axe));
    crate::town_harvest::product(&mut m, Vec3::ZERO, ROCK, 2, 0);
    crate::town_harvest::product(&mut m, Vec3::ZERO, STICK, 1, 0);
    assert!(kitchen::available(&m, 0, axe));
    assert!(kitchen::finish(&mut m, 0, Vec3::ZERO));
    assert_eq!(m.drops.last().unwrap().loot.item, AXE);
    assert_eq!(kitchen::count(&m.objects[0], axe), 0);
    assert_eq!(m.objects[0].batches, 2);
    book.open_production(0, &m.objects[0]);
    assert!(book.includes(base(AXE)));
}
