use super::*;
use serde::{Deserialize, Serialize};

// Save intent and elapsed work only. Routes and carried goods have their own owners.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct SavedBook {
    orders: Vec<SavedOrder>,
    pub(super) paused: bool,
    pub(super) handoff: bool,
    production: Option<(usize, String, IVec2)>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct SavedOrder {
    #[serde(default)]
    held: bool,
    recipe: usize,
    title: String,
    qty: u16,
    progress: f32,
    source: Filter,
    anchor: Option<Vec3>,
    start: Vec3,
    hp: i32,
}

impl Book {
    pub(super) fn snapshot(&self) -> Option<SavedBook> {
        if self.orders.len() == 0 { return None; }
        let orders = self.orders.iter().map(|a| SavedOrder {
            held: a.task.held,
            recipe: a.task.recipe,
            title: self.recipes()[a.task.recipe].title(),
            qty: a.task.qty,
            progress: a.fraction(),
            source: a.task.source,
            anchor: a.task.anchor,
            start: a.task.start,
            hp: a.task.hp,
        }).collect();
        Some(SavedBook {
            orders, paused: self.paused, handoff: self.handoff,
            production: self.production.map(|(i, key, at)| (i, key.to_string(), at)),
        })
    }

    pub(crate) fn restore(&mut self, saved: &SavedBook, map: &Map) {
        self.arena_catalog();
        self.orders.cancel();
        self.paused = saved.paused;
        self.handoff = saved.handoff;
        self.production = None;
        if let Some((id, kind, at)) = &saved.production {
            let Some(o) = map.objects.get(*id).filter(|o| o.kind == *kind && o.pos() == *at) else {
                self.message = "Station removed or moved".into();
                return;
            };
            self.production = Some((*id, crate::vault::intern(&o.kind), *at));
        }
        for row in &saved.orders {
            let Some(r) = self.recipes().get(row.recipe) else { continue };
            if row.qty == 0 || r.title() != row.title || !self.includes(r) || !row.start.is_finite() {
                continue;
            }
            let seconds = r.seconds() * f32::from(row.qty);
            self.orders.push(CraftOrder {
                held: row.held, walk: None, gathered: false, anchor: row.anchor, recipe: row.recipe,
                qty: row.qty, source: row.source, site: None, start: row.start, hp: row.hp,
            }, seconds);
            self.orders.restore_progress(row.progress);
        }
    }

    pub(super) fn select_order(&mut self, amount: isize) {
        self.cursor = self.cursor.saturating_add_signed(amount).min(self.orders.len().saturating_sub(1));
    }

    pub(super) fn selected_held(&self) -> bool {
        self.orders.iter().nth(self.cursor).is_some_and(|row| row.task.held)
    }

    pub(super) fn activate_next(&mut self, at: Vec3) -> bool {
        if self.orders.front().is_none_or(|row| !row.task.held) { return true; }
        let next = self.orders.iter().position(|row| !row.task.held);
        let Some(index) = next else { return false };
        self.orders.promote(index);
        if self.cursor == index { self.cursor = 0; }
        else if self.cursor < index { self.cursor += 1; }
        self.reset_walk(at);
        true
    }

    pub(super) fn toggle_selected(&mut self, at: Vec3) {
        if self.selected_held() {
            self.prioritize(at);
            return;
        }
        // Holding a row preserves its own timer
        // and inputs, but the route must be planned again when it resumes.
        let Some(row) = self.orders.iter().nth(self.cursor) else { return };
        let progress = row.fraction();
        let seconds = self.recipes()[row.task.recipe].seconds() * f32::from(row.task.qty);
        let mut task = self.orders.remove(self.cursor).unwrap();
        task.held = true;
        task.walk = None;
        task.gathered = false;
        self.orders.push(task, seconds);
        self.orders.restore_progress(progress);
        if self.cursor == 0 { self.reset_walk(at); }
        self.cursor = self.orders.len() - 1;
    }

    pub(super) fn prioritize(&mut self, at: Vec3) {
        if self.cursor != 0 { self.reset_walk(at); }
        self.orders.promote(self.cursor);
        if let Some(task) = self.orders.current_mut() { task.held = false; }
        self.cursor = 0;
        self.reset_walk(at);
    }

    pub(super) fn enqueue_ready(&mut self, y: &Yard, m: &Map, urgent: bool) {
        let previous = self.orders.len();
        self.enqueue(y, m, None);
        if self.orders.len() == previous { return; }
        if urgent {
            self.cursor = previous;
            self.prioritize(y.f[0].p);
        } else {
            self.activate_next(y.f[0].p);
        }
    }

    pub(super) fn remove_selected(&mut self, at: Vec3) {
        self.orders.remove(self.cursor);
        if self.cursor == 0 { self.reset_walk(at); }
        self.activate_next(at);
        self.select_order(0);
        if self.orders.len() == 0 {
            self.paused = false;
            self.message = "Craft queue empty".into();
        }
    }

    pub(super) fn reset_walk(&mut self, at: Vec3) {
        if let Some(task) = self.orders.current_mut() {
            task.walk = None;
            task.gathered = false;
            if task.source == Filter::All { task.start = at; }
        }
    }

    pub(super) fn reserved(&self, item: usize) -> u32 {
        self.orders.iter().map(|a| {
            self.recipes()[a.task.recipe].inputs.iter()
                .filter(|&&(id, _)| id == item)
                .map(|&(_, n)| u32::from(n) * u32::from(a.task.qty))
                .sum::<u32>()
        }).fold(0u32, u32::saturating_add)
    }

    /// Reduce the available rows as well as the totals so a storage trip cannot
    /// allocate a bundle already promised earlier in this queue.
    pub(super) fn free_stock(&self, mut stock: Stock) -> Stock {
        if self.orders.len() == 0 { return stock; }
        let mut promised = [0u32; items::CATALOG.len()];
        for order in self.orders.iter() {
            for &(item, count) in self.recipes()[order.task.recipe].inputs {
                promised[item] = promised[item].saturating_add(u32::from(count) * u32::from(order.task.qty));
            }
        }
        for (_, item, qty, _) in &mut stock.entries {
            let held = promised[*item].min(u32::from(*qty));
            *qty -= held as u16;
            stock.counts[*item] -= held;
            promised[*item] -= held;
        }
        stock.entries.retain(|e| e.2 != 0);
        stock
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_batch_survives_urgent_insertion_and_reload_without_extra_claims() {
        let m = Map::blank(32);
        let y = Yard::default();
        let mut book = Book::default();
        book.open_crafting();
        book.selected = book.recipes().iter().position(|r| book.includes(r) && !r.inputs.is_empty()).unwrap();
        let (item, count) = book.recipes()[book.selected].inputs[0];
        book.enqueue_ready(&y, &m, false);
        book.orders.advance(0.5);
        let progress = book.orders.front().unwrap().fraction();
        book.toggle_selected(Vec3::ZERO);
        assert!(!book.activate_next(Vec3::ZERO));
        book.qty = 2;
        book.enqueue_ready(&y, &m, false);
        book.qty = 3;
        book.enqueue_ready(&y, &m, true);
        let saved = book.snapshot().unwrap();
        let mut restored = Book::default();
        restored.restore(&saved, &m);
        assert_eq!(restored.reserved(item), u32::from(count) * 6);
        assert_eq!(restored.orders.front().unwrap().task.qty, 3);
        restored.remove_selected(Vec3::ZERO);
        assert_eq!(restored.orders.front().unwrap().task.qty, 2);
        restored.remove_selected(Vec3::ZERO);
        assert!(restored.selected_held());
        assert!(!restored.activate_next(Vec3::ZERO));
        restored.toggle_selected(Vec3::ZERO);
        assert!(restored.activate_next(Vec3::ZERO));
        assert!((restored.orders.front().unwrap().fraction() - progress).abs() < 1e-6);
        assert_eq!(restored.reserved(item), u32::from(count));
    }

    #[test]
    fn saved_queue_keeps_partial_work_and_releases_only_canceled_inputs() {
        let m = Map::blank(32);
        let y = Yard::default();
        let mut book = Book::default();
        book.open_crafting();
        book.selected = book.recipes().iter().position(|r| book.includes(r) && !r.inputs.is_empty()).unwrap();
        let (item, count) = book.recipes()[book.selected].inputs[0];
        book.enqueue(&y, &m, None);
        book.orders.advance(0.5);
        book.enqueue(&y, &m, None);
        let old = book.orders.front().unwrap().fraction();
        book.paused = true;
        book.cursor = 1;
        book.prioritize(Vec3::ZERO);
        let bytes = serde_json::to_vec(&book.snapshot().unwrap()).unwrap();
        let mut restored = Book::default();
        restored.restore(&serde_json::from_slice(&bytes).unwrap(), &m);
        assert!(restored.paused);
        assert_eq!(restored.reserved(item), u32::from(count) * 2);
        restored.remove_selected(Vec3::ZERO);
        assert_eq!(restored.reserved(item), u32::from(count));
        assert_eq!(restored.orders.front().unwrap().fraction(), old);
        restored.remove_selected(Vec3::ZERO);
        assert!(restored.snapshot().is_none());
    }
}
