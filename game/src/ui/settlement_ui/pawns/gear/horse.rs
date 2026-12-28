use super::{Icon, Line, Loot, Map, inventory, ops};
use crate::{carry, items::NAMES, town_fauna as fauna, town_health};

const PAGE: usize = 6;
#[derive(Clone, PartialEq)]
enum Choice {
    Handler,
    Saddle(bool),
    Pack(bool),
    Switch,
    Next,
    Store(ops::Source, Loot),
    Take(usize, Loot),
    None,
}

#[derive(Default)]
pub(in crate::settlement_ui::pawns) struct PanelState {
    horse: Option<usize>,
    actor: Option<usize>,
    store: bool,
    page: usize,
    pages: usize,
    message: &'static str,
    choices: Vec<Choice>,
}

fn nearby(m: &Map, h: usize) -> Vec<usize> {
    let at = m.colony.fauna.animals[h].position;
    let mut people: Vec<_> = m
        .objects
        .iter()
        .enumerate()
        .filter_map(|(i, o)| {
            let p = o.person.as_ref()?;
            let d = p.position.distance_squared(at);
            (o.kind == "Villager" && !o.dead() && o.resident() && o.mine_floor.is_none() && d <= 9.)
                .then_some((i, d))
        })
        .collect();
    people.sort_by(|a, b| a.1.total_cmp(&b.1));
    people.into_iter().map(|p| p.0).collect()
}

impl PanelState {
    pub(in crate::settlement_ui::pawns) fn draw(
        &mut self,
        m: &Map,
        h: usize,
        lines: &mut Vec<Line>,
        aside: &mut String,
        hint: &mut String,
    ) {
        let a = &m.colony.fauna.animals[h];
        self.horse = Some(h);
        let people = nearby(m, h);
        if !self.actor.is_some_and(|i| people.contains(&i)) {
            self.actor = people.first().copied();
            self.message = "";
            self.page = 0;
        }
        self.choices.clear();
        let mut row = |line, choice| {
            lines.push(line);
            self.choices.push(choice);
        };
        let name = self
            .actor
            .map(|i| m.objects[i].person.as_ref().unwrap().name.as_str());
        row(
            Line::new(
                name.unwrap_or("No villager nearby"),
                if people.len() > 1 {
                    "Change villager"
                } else {
                    "Handler"
                },
            ),
            Choice::Handler,
        );
        let saddle = a.saddle_wear.is_some();
        row(
            Line::new(
                "Horse saddle",
                if saddle {
                    "Equipped    ·    Remove"
                } else {
                    "Empty    ·    Equip"
                },
            )
            .icon(Icon::Item(inventory::SADDLE)),
            Choice::Saddle(!saddle),
        );
        let pack = a.saddle_pack.as_ref();
        let id = pack.map_or(inventory::BACKPACK, carry::Pack::kind);
        row(
            Line::new(
                if pack.is_some() {
                    NAMES[id]
                } else {
                    "Saddle pack"
                },
                if pack.is_some() {
                    "Attached    ·    Remove"
                } else if saddle {
                    "Attach backpack"
                } else {
                    "Needs saddle"
                },
            )
            .icon(Icon::Item(id)),
            Choice::Pack(pack.is_none()),
        );
        *hint = if name.is_none() {
            "Bring a villager within 3 tiles."
        } else if !self.message.is_empty() {
            self.message
        } else if pack.is_none() {
            "Attach the handler’s backpack with its contents."
        } else {
            "Click a stack to move it. Shift-click moves one."
        }
        .into();
        let Some(pack) = pack else { return };
        *aside = format!("{:.1} / {} kg", pack.weight(), pack.limit(0));
        row(
            Line::new(
                if self.store {
                    "Villager inventory"
                } else {
                    "Pack contents"
                },
                if self.store {
                    "View pack contents"
                } else {
                    "Add supplies"
                },
            ),
            Choice::Switch,
        );
        let mut entries = vec![];
        if self.store {
            if let Some(i) = self.actor {
                let mut f = town_health::fighter(&m.objects[i]);
                for slot in (0..f.bag.len()).filter(|&s| inventory::is_pocket(s)) {
                    if let Some(l) = f.take_slot(slot)
                        && l.pack.is_none()
                    {
                        entries.push((l.item, l.qty, Choice::Store(ops::Source::Slot(slot), l)));
                    }
                }
                for b in 0..2 {
                    if f.wearing_bag(carry::icon(b)) {
                        for (k, l) in f.contents(b) {
                            if l.pack.is_none() && k < carry::MOUNT {
                                entries.push((
                                    l.item,
                                    l.qty,
                                    Choice::Store(ops::Source::Bag(b, k), l),
                                ));
                            }
                        }
                    }
                }
            }
        } else {
            for (k, l) in pack.rows() {
                entries.push((l.item, l.qty, Choice::Take(k, l)));
            }
        }
        let pages = entries.len().div_ceil(PAGE).max(1);
        self.pages = pages;
        self.page = self.page.min(pages - 1);
        if entries.is_empty() {
            row(
                Line::new(
                    if self.store {
                        "No loose supplies"
                    } else {
                        "Pack empty"
                    },
                    "",
                ),
                Choice::None,
            );
        }
        for (id, qty, choice) in entries.into_iter().skip(self.page * PAGE).take(PAGE) {
            row(
                Line::new(
                    NAMES[id],
                    format!(
                        "×{qty}     ·     {}",
                        if self.store { "Store" } else { "Take" }
                    ),
                )
                .icon(Icon::Item(id)),
                choice,
            );
        }
        if pages > 1 {
            row(
                Line::new(format!("Page {} of {pages}", self.page + 1), "Next page"),
                Choice::Next,
            );
        }
    }

    pub(in crate::settlement_ui::pawns) fn click(
        &mut self,
        m: &mut Map,
        h: usize,
        row: usize,
        one: bool,
    ) -> bool {
        if self.horse != Some(h)
            || !m
                .colony
                .fauna
                .animals
                .get(h)
                .is_some_and(|a| a.kind == fauna::Kind::Horse && a.wounds < fauna::life::hp(a))
        {
            return false;
        }
        let Some(choice) = self.choices.get(row).cloned() else {
            return false;
        };
        self.message = "";
        let people = nearby(m, h);
        match choice {
            Choice::Handler => {
                if let Some(pos) = people.iter().position(|&i| Some(i) == self.actor) {
                    self.actor = Some(people[(pos + 1) % people.len()]);
                    self.page = 0;
                }
                return false;
            }
            Choice::Switch => {
                self.store = !self.store;
                self.page = 0;
                return false;
            }
            Choice::Next => {
                self.page += 1;
                if self.page >= self.pages {
                    self.page = 0;
                }
                return false;
            }
            Choice::None => return false,
            _ => {}
        }
        let Some(i) = self.actor.filter(|i| people.contains(i)) else {
            return false;
        };
        match transfer(m, h, i, choice, one) {
            Ok(msg) => {
                self.message = msg;
                true
            }
            Err(msg) => {
                self.message = msg;
                false
            }
        }
    }
}

fn transfer(
    m: &mut Map,
    h: usize,
    i: usize,
    choice: Choice,
    one: bool,
) -> Result<&'static str, &'static str> {
    if fauna::ridden(m) == Some(h) {
        return Err("Dismount first");
    }
    if let Choice::Saddle(equip) = choice {
        let msg = fauna::change_saddle(m, i, h, equip);
        return if m.colony.fauna.animals[h].saddle_wear.is_some() == equip {
            Ok(msg)
        } else {
            Err(msg)
        };
    }
    let a = &mut m.colony.fauna.animals[h];
    if a.saddle_wear.is_none() {
        return Err("Equip a saddle first");
    }
    let mut f = town_health::fighter(&m.objects[i]);
    let mut pack = a.saddle_pack.clone();
    let changed = "Gear changed. Try again.";
    let msg = match choice {
        Choice::Pack(true) if pack.is_none() => {
            let slot = f
                .bag
                .iter()
                .position(|x| x.is_some_and(|id| carry::bag_slot(id) == inventory::BACKPACK))
                .unwrap_or(26);
            let loot = f
                .take_slot(slot)
                .ok_or("Give the handler a backpack first")?;
            pack = Some(loot.pack.ok_or(changed)?);
            "Backpack attached"
        }
        Choice::Pack(false) => {
            let p = pack.take().ok_or(changed)?;
            let l = Loot {
                item: p.kind(),
                pack: Some(p),
                qty: 1,
                wear: 0,
                origin: 26,
                fish: None,
            };
            if f.receive_loot(l, None).is_none() {
                return Err("Choose a handler without a backpack");
            }
            "Backpack returned to handler"
        }
        Choice::Store(src, expected) => {
            let mut check = f.clone();
            if ops::take(&mut check, src, false).as_ref() != Some(&expected) {
                return Err(changed);
            }
            let l = ops::take(&mut f, src, one).ok_or(changed)?;
            pack.as_mut()
                .ok_or(changed)?
                .insert(l)
                .ok_or("Pack full. Shift-click to store one.")?;
            "Stored in saddle pack"
        }
        Choice::Take(k, expected) => {
            let p = pack.as_mut().ok_or(changed)?;
            if p.entry(k) != Some(expected) {
                return Err(changed);
            }
            let l = p.remove(k, one).ok_or(changed)?;
            if !ops::put_away(&mut f, l) {
                return Err("No room. Shift-click to take one.");
            }
            "Returned to handler"
        }
        _ => return Err(changed),
    };
    m.objects[i]
        .person
        .as_mut()
        .unwrap()
        .equipment
        .sync_readied_gear(&f);
    a.saddle_pack = pack;
    Ok(msg)
}

#[test]
fn loaded_pack_survives_horse_reload_and_drops_once() {
    use crate::{town::Object, town_colony::Person};
    let mut m = Map::blank(16);
    let mut o = Object::at("Villager", 0, 0, 0);
    o.person = Some(Box::new(Person::new(&m, &o, 0)));
    let mut f = town_health::fighter(&o);
    f.pack = Some(carry::Pack::new(inventory::RANGER));
    let stack = Loot {
        item: inventory::ROCK,
        qty: 2,
        wear: 0,
        origin: 0,
        fish: None,
        pack: None,
    };
    f.put_in(0, stack.clone()).unwrap();
    o.person.as_mut().unwrap().equipment.sync_readied_gear(&f);
    m.objects.push(o);
    let mut horse = fauna::new_animal(fauna::Kind::Horse, 0, bevy::prelude::Vec3::ZERO, 0., 0.);
    horse.saddle_wear = Some(0);
    m.colony.fauna.animals.push(horse);
    transfer(&mut m, 0, 0, Choice::Pack(true), false).unwrap();
    assert!(town_health::fighter(&m.objects[0]).pack.is_none());
    assert_eq!(
        fauna::change_saddle(&mut m, 0, 0, false),
        "Remove the saddle pack first"
    );
    let mut m: Map = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
    transfer(&mut m, 0, 0, Choice::Take(0, stack), true).unwrap();
    fauna::remove_animal(&mut m, 0);
    let bags: Vec<_> = m
        .drops
        .iter()
        .filter(|d| d.loot.item == inventory::RANGER)
        .collect();
    assert_eq!(bags.len(), 1);
    assert_eq!(bags[0].loot.pack.as_ref().unwrap().entry(0).unwrap().qty, 1);
}
