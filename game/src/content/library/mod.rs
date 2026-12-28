use super::*;
use std::collections::BTreeMap;

#[derive(Resource)]
pub(crate) struct Type(pub Handle<Font>, pub Handle<Font>, pub Handle<Font>);
#[derive(Component)]
pub(crate) struct Letter;
pub(crate) fn fonts(font: Option<Res<Type>>, mut labels: Query<&mut TextFont, Added<Letter>>) {
    if let Some(font) = font {
        for mut t in &mut labels {
            t.font = if t.font_size >= 19. {
                font.0.clone()
            } else if t.font_size <= 14. {
                font.2.clone()
            } else {
                font.1.clone()
            };
        }
    }
}

#[derive(Component, Clone, PartialEq)]
pub(crate) struct Preview {
    pub rect: Rect,
    pub key: String,
    pub action: String,
    pub actor: bool,
    pub animal: bool,
    pub options: BTreeMap<String, String>,
    pub revision: u64,
    pub reverse: bool,
}

#[cfg(test)]
mod browser_tests {
    use super::*;
    use serde_json::Value;
    use std::collections::HashSet;

    #[derive(Default)]
    struct Shelf {
        cards: Vec<Card>,
        query: String,
        expanded: bool,
        flags: u8,
        group: String,
        filter: usize,
        pick: usize,
    }
    struct Card {
        key: String,
        name: String,
        section: String,
        group: String,
        data: Value,
        search: String,
    }
    fn load(path: &std::path::Path) -> Value {
        workshop::read_local(path, 8 * 1024 * 1024)
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
    fn cards(icons: &town_icons::Icons) -> Vec<Card> {
        let root = workshop::library_root().and_then(|p| p.canonicalize().ok());
        let states = root
            .as_ref()
            .map(|r| load(&r.join("HearthBuild/states.json")))
            .unwrap_or_default();
        let meta = root
            .as_ref()
            .and_then(|r| r.parent())
            .map(|p| load(&p.join("Catalog/Asset states.json")))
            .unwrap_or_default();
        let mut aliases = std::collections::HashMap::new();
        if let Some(entries) = meta["assets"].as_object() {
            for (k, v) in entries {
                for a in v["aliases"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                {
                    aliases.insert(a, k.as_str());
                }
            }
        }
        let catalog = town_icons::catalog(icons);
        let raw = catalog["cards"].as_array().unwrap();
        let keys: HashSet<_> = raw.iter().filter_map(|v| v["key"].as_str()).collect();
        let mut seen = HashSet::new();
        let mut rows = Vec::new();
        let pages = categories::MENU_PAGES.snapshot();
        let mut paths = std::collections::HashMap::new();
        for page in pages.iter() {
            for card in &page.cards {
                if let categories::MenuCard::Asset(key) = card {
                    paths.insert(*key, (categories::MENU_SECTIONS[page.section], page.title));
                }
            }
        }
        for mut data in raw.iter().cloned() {
            let key = data["key"].as_str().unwrap().to_owned();
            // The combined source kit has separate bird and hare cards.
            if key == "Workshop/Game/assets/wildlife" || !seen.insert(key.clone()) {
                continue;
            }
            let owner = aliases.get(key.as_str()).copied().unwrap_or(&key);
            if owner != key && keys.contains(owner) {
                continue;
            }
            if let Some(fields) = meta["assets"][owner].as_object() {
                data.as_object_mut().unwrap().extend(fields.clone());
            }
            if owner != key {
                data["variantOf"] = owner.into();
            }
            if let Some(entries) = states[owner].as_array() {
                data["playback"] = entries.clone().into();
            }
            if let Some(p) = town_species::for_placement(&key) {
                data["kind"] = "Resident".into();
                data["category"] = "People".into();
                data["traits"] = serde_json::json!({
                    "sight_multiplier": p.sight_multiplier(), "armor_scale": p.armor_scale(),
                    "ride": p.can_ride(), "wear_outfit": p.wear_outfit(),
                    "direct_control": true, "hold_item": p.capabilities.held_items,
                    "wear_armor": p.capabilities.armor
                });
            }
            let name = vault::label(owner)
                .or_else(|| crate::templates::title(&key))
                .or_else(|| crate::capabilities::display(&key))
                .map(str::to_owned)
                .or_else(|| workshop::card_metadata(&key).map(|x| x[0].clone()))
                .unwrap_or_else(|| data["name"].as_str().unwrap().replace('_', " "));
            let mut chars = name.chars();
            let name = chars
                .next()
                .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
                .unwrap_or_default();
            let old_section = data["section"].as_str().unwrap_or("Development");
            let old_group = data["category"].as_str().unwrap_or("Unclassified");
            let path = paths
                .get(key.as_str())
                .or_else(|| paths.get(owner))
                .map(|(section, group)| format!("{section}/{group}"))
                .or_else(|| crate::capabilities::path(&key).map(str::to_owned))
                .unwrap_or_else(|| format!("{} / {old_group}", fallback_section(old_section)));
            // Preserve local metadata. New resident imports also get the shared rig actions.
            if old_group == "People" && data["states"].is_null() {
                data["states"] = meta["assets"]["Villager"]["states"].clone();
            }
            let (section, group) = browse(&path);
            let capabilities = crate::capabilities::describe(&key);
            let search = format!(
                "{name} {key} {path} {capabilities} {} {} {} {} {}",
                vault::NOTES
                    .snapshot()
                    .text
                    .get(owner)
                    .map(String::as_str)
                    .unwrap_or(""),
                data["aliases"],
                data["playback"],
                data["states"],
                data["controls"]
            )
            .to_lowercase();
            data["libraryPath"] = path.into();
            data["capabilities"] = capabilities.into();
            rows.push(Card {
                key,
                name,
                section,
                group,
                data,
                search,
            });
        }
        for (name, icon, alias) in [
            ("Wolf", "Wolf carcass", "gray wolf"),
            ("Bear", "Bear carcass", "brown bear"),
        ] {
            let Some(mut data) = raw.iter().find(|v| v["name"] == icon).cloned() else {
                continue;
            };
            data["key"] = name.into();
            data["name"] = name.into();
            data["category"] = "Animals".into();
            data["libraryPath"] = "Entities/Animals".into();
            data["states"] =
                serde_json::json!(["Standing", "+Walk", "+Run", "+Strike", "+Collapse"]);
            rows.push(Card {
                key: name.into(),
                name: name.into(),
                section: "Entities".into(),
                group: "Animals".into(),
                data,
                search: format!("{name} {alias} wild predator animals").to_lowercase(),
            });
        }
        rows
    }
    use crate::town_ui::categories;
    const FILTERS: [&str; categories::MENU_SECTIONS.len() + 1] = {
        let mut names = ["All"; categories::MENU_SECTIONS.len() + 1];
        let mut i = 0;
        while i < categories::MENU_SECTIONS.len() {
            names[i + 1] = categories::MENU_SECTIONS[i];
            i += 1;
        }
        names
    };
    const NAV: f32 = 178.;
    fn fallback_section(section: &str) -> &str {
        match section {
            "Build" => "Construction",
            "Home" => "Furniture & fixtures",
            "World" => "Environment",
            "Gear" => "Equipment",
            "Items" => "Resources",
            "Clothing" => "Appearance",
            _ => "Development",
        }
    }

    fn browse(path: &str) -> (String, String) {
        let mut segments = path.split('/').map(str::trim);
        let section = segments.next().unwrap_or("Development");
        let category = segments.next().unwrap_or("General");
        (section.to_owned(), category.to_owned())
    }

    impl Shelf {
        fn model_variants(&self, index: usize) -> Vec<usize> {
            let key = self.cards[index].key.as_str();
            let parent = crate::capabilities::variant_of(key);
            self.cards
                .iter()
                .enumerate()
                .filter_map(|(i, card)| {
                    let variant = crate::capabilities::variant_of(&card.key);
                    (i != index
                        && (variant == Some(key)
                            || Some(card.key.as_str()) == parent
                            || parent.is_some_and(|key| variant == Some(key))))
                    .then_some(i)
                })
                .collect()
        }

        fn matches(&self) -> Vec<usize> {
            let q = self.query.to_lowercase();
            self.cards
                .iter()
                .enumerate()
                .filter(|(i, c)| {
                    let nested = crate::capabilities::variant_of(&c.key)
                        .is_some_and(|parent| self.cards.iter().any(|card| card.key == parent));
                    (!nested || !q.trim().is_empty() || (self.expanded && self.pick == *i))
                        && (self.filter == 0 || c.section == FILTERS[self.filter])
                        && (self.group.is_empty() || self.group == c.group)
                        && (self.flags & 1 == 0
                            || c.data["playback"]
                                .as_array()
                                .is_some_and(|r| r.iter().any(|v| v[1] == true))
                            || c.data["states"].as_array().is_some_and(|r| {
                                r.iter()
                                    .any(|v| v.as_str().is_some_and(|n| n.starts_with('+')))
                            }))
                        && (self.flags & 2 == 0
                            || c.data["controls"].is_object()
                            || !self.model_variants(*i).is_empty())
                        && (self.flags & 4 == 0
                            || c.key.starts_with("Workshop/")
                            || c.data["aliases"].is_array())
                        && q.split_whitespace().all(|t| c.search.contains(t))
                })
                .map(|(i, _)| i)
                .collect()
        }
    }

    #[derive(Clone, Copy)]
    struct Grid {
        w: f32,
        h: f32,
        side: f32,
        cols: usize,
        rows: usize,
    }
    impl Grid {
        fn new(w: f32, h: f32, expanded: bool, density: i8) -> Self {
            let side = if expanded { (w * 0.41).max(476.) } else { 0. };
            Self {
                w,
                h,
                side,
                cols: ((w - side - NAV - 24.) / (136. + density as f32 * 18.))
                    .floor()
                    .max(1.) as usize,
                rows: ((h - 139.) / (145. + density as f32 * 17.)).floor().max(1.) as usize,
            }
        }
        fn capacity(self) -> usize {
            self.cols * self.rows
        }
    }
    fn detail_y(g: Grid) -> f32 {
        (g.h * 0.58).clamp(370., 720.)
    }

    #[test]
    fn library_layout_and_search() {
        for (w, h) in [(970., 640.), (1280., 780.), (1920., 1080.)] {
            let g = Grid::new(w, h, false, 0);
            assert!(Grid::new(w, h, true, 0).side >= 476.);
            assert!(Grid::new(w, h, false, -2).capacity() > g.capacity());
            assert!(Grid::new(w, h, false, 2).capacity() < g.capacity());
            assert!(g.capacity() >= 8 && detail_y(g) + 160. < h);
        }
        let mut s = Shelf {
            cards: cards(&town_icons::Icons::default()),
            ..default()
        };
        s.query = "cottage".into();
        assert!(s.matches().iter().any(|&i| s.cards[i].key == "Cottage"));
        s.flags = 4;
        assert!(
            s.matches()
                .iter()
                .all(|&i| s.cards[i].key.starts_with("Workshop/")
                    || s.cards[i].data["aliases"].is_array())
        );
    }

    #[test]
    fn filters_combine_section_category_and_features() {
        let mut s = Shelf::default();
        for (name, group, flags) in [
            ("Fir", "Trees", 3),
            ("Oak", "Trees", 1),
            ("Bloom", "Plants", 3),
        ] {
            let mut data = serde_json::json!({"states":["+Wind"]});
            if flags & 2 != 0 {
                data["controls"] = serde_json::json!({"Weather":["Rain","Sun"]});
            }
            s.cards.push(Card {
                name: name.into(),
                group: group.into(),
                section: "Environment".into(),
                key: format!("Workshop/{name}"),
                search: name.to_lowercase(),
                data,
            });
        }
        s.filter = 2;
        s.flags = 7;
        s.group = "Trees".into();
        assert_eq!(s.matches(), vec![0]);
        s.flags = 5;
        assert_eq!(s.matches(), vec![0, 1]);
        s.query = "oa".into();
        assert_eq!(s.matches(), vec![1]);
        s.filter = 4;
        assert!(s.matches().is_empty());
    }

    #[test]
    fn library_taxonomy_and_related_model_selection() {
        let mut shelf = Shelf {
            cards: cards(&town_icons::Icons::default()),
            ..default()
        };
        for page in categories::MENU_PAGES.snapshot().iter() {
            for item in &page.cards {
                if let categories::MenuCard::Asset(key) = item
                    && let Some(card) = shelf.cards.iter().find(|card| card.key == *key)
                {
                    assert_eq!(card.section, categories::MENU_SECTIONS[page.section]);
                    assert_eq!(card.group, page.title);
                }
            }
        }
        let human = shelf
            .cards
            .iter()
            .position(|card| card.key == "Villager")
            .unwrap();
        assert_eq!(shelf.cards[human].name, "Human");
        assert_eq!(shelf.cards[human].section, "Entities");
        assert_eq!(shelf.cards[human].group, "People");
        assert_eq!(
            browse("Equipment/Weapons/Melee/Sword"),
            ("Equipment".into(), "Weapons".into())
        );
        let related = shelf.model_variants(human);
        let browsable = shelf.matches();
        assert!(related.iter().all(|i| !browsable.contains(i)));
        if let Some(&model) = related.first() {
            // Workshop may be absent in standalone test installs.
            shelf.query = shelf.cards[model].key.clone();
            assert!(shelf.matches().contains(&model));
            shelf.query.clear();
            shelf.expanded = true;
            shelf.pick = model;
            assert!(shelf.matches().contains(&model));
            assert!(shelf.model_variants(model).contains(&human));
        }
    }
}

#[cfg(test)]
#[path = "json.rs"]
mod profile_tests;
#[cfg(test)]
#[path = "sheets.rs"]
mod sheet_tests;
