use super::*;

/// Stable traits for a home cell and slot. Rebuilding the water or reloading
/// a town must never reroll an individual just because it swam offscreen.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct FishStats {
    pub length_cm: u16,
    pub weight_g: u32,
    pub age_months: u16,
    #[serde(default)]
    pub adult_cm: u16,
}

impl FishStats {
    pub(crate) fn stage(self) -> &'static str {
        crate::town_fauna::life::stage(self.age_months as f32, 18., 110.)
    }
}

impl Catch {
    #[cfg(test)]
    pub(crate) fn stats(self) -> FishStats {
        self.stats_after(0.)
    }

    pub(crate) fn stats_at(self, m: &Map) -> FishStats {
        if let Some(resident) = population::lookup(m, self) {
            return resident.grown(m.colony.fish_growth_days);
        }
        self.stats_after(m.colony.fish_growth_days)
    }

    fn stats_after(self, days: f64) -> FishStats {
        let [x, z, slot] = self.key;
        let school = crate::town_land::scatter(x, z);
        let roll = crate::town_land::scatter(x + 37 * slot, z - 73 * slot);
        let eel = self.is_eel();
        // Age cohorts share habitat. Only one slot in roughly one school
        // in five can grow into a trophy, including the practice pond.
        let age_months = if eel {
            18 + roll % 142
        } else {
            match slot {
                0 => 5 + roll % 11,
                1 => 18 + roll % 19,
                2 if school % 5 == 2 => 110 + roll % 91,
                2 => 46 + roll % 45,
                _ => 10 + roll % 54,
            }
        } as u16;
        let age = age_months as f32;
        let variation = ((roll >> 10) % 7) as f32 - 3.;
        let cm = if eel { 55. + age * 0.44 } else if age >= 110. {
            95. + (age - 110.) * 0.26
        } else { 14. + 0.76 * age };
        // A town day is a month of fish age. Size approaches adulthood
        // continuously, and age keeps rising after growth slows.
        let days = days.max(0.);
        let initial_length = cm + variation;
        let growth = (days / (days + 36.)) as f32;
        let length_cm = (initial_length + (self.adult_length() - initial_length) * growth).round() as u16;
        let age_months = age_months.saturating_add(days.floor() as u16);
        // Gameplay allometry. Round-bodied koi carry more mass at equal length.
        let build = if eel { 0.0016 } else if self.item == KOI { 0.016 }
            else if self.item == PERCH { 0.012 } else { 0.0135 };
        let condition = 0.90 + ((roll >> 20) % 21) as f32 * 0.01;
        let weight_g = (build * condition * (length_cm as f32).powi(3)).round() as u32;
        FishStats { length_cm, weight_g, age_months, adult_cm: self.adult_length() as u16 }
    }

    pub(super) fn adult_length(self) -> f32 {
        let [x, z, slot] = self.key;
        if slot >= 256 {
            (slot % 256) as f32
        } else if self.is_eel() {
            138.
        } else if slot == 2 && crate::town_land::scatter(x, z) % 5 == 2 {
            128.
        } else {
            match slot {
                0 => 56.,
                1 => 72.,
                _ => 86.,
            }
        }
    }

    pub(crate) fn model_scale_at(self, m: &Map) -> f32 {
        self.scale_for(self.stats_at(m))
    }

    pub(crate) fn scale_for(self, stats: FishStats) -> f32 {
        stats.length_cm as f32 / if self.is_eel() { 165. } else { 39.9 }
    }

    // Reserve room for the adult from spawn so growing at the bank never
    // strands a swimmer or makes it disappear when a town reloads.
    pub(super) fn radius(self) -> f32 {
        (self.adult_length() * 0.0058).max(0.24)
    }
}

impl FishStats {
    pub(crate) fn meat(self) -> u32 {
        // One portion per 2.5 kg of whole catch, with a minimum of one.
        self.weight_g.div_ceil(2500).clamp(1, u16::MAX as u32)
    }
    pub(crate) fn inventory_label(self, name: &str) -> String {
        format!("{name}   {} cm", self.length_cm)
    }
    pub(crate) fn power(self) -> f32 {
        let length = (self.length_cm as f32 - 20.) / 100.;
        let mass = (self.weight_g as f32 / 24000.).sqrt();
        (0.68 * length + 0.32 * mass).clamp(0., 1.)
    }

    pub(crate) fn details(self) -> String {
        let years = self.age_months / 12;
        let months = self.age_months % 12;
        let age = match (years, months) {
            (0, m) => format!("{m} mo"),
            (y, 0) => format!("{y} yr"),
            (y, m) => format!("{y} yr {m} mo"),
        };
        if self.weight_g < 1000 { format!("{} g    {age}", self.weight_g) }
        else { format!("{:.2} kg    {age}", self.weight_g as f32 / 1000.) }
    }
}

#[test]
fn school_has_distinct_stable_ages_lengths_and_mass() {
    let fish = |i| Catch { key: [1, 3, i], item: KOI };
    let [young, mature, old] = [0, 1, 2].map(|i| fish(i).stats());
    for (a, b) in [(young, mature), (mature, old)] {
        assert!(a.age_months < b.age_months && a.length_cm < b.length_cm);
        assert!(a.weight_g < b.weight_g && a.power() < b.power());
    }
    assert!(old.length_cm >= 90 && old.weight_g > 10000);
    assert_eq!(old, fish(2).stats());
    for i in 0..3 {
        assert!((fish(i).scale_for(fish(i).stats()) * 39.9 - fish(i).stats().length_cm as f32).abs() < 0.001);
    }
}


#[test]
fn growth_survives_reload_and_asymptotes_to_adult_size() {
    let fish = Catch { key: [1, 3, 0], item: KOI };
    let mut map = Map::blank(32);
    let young = fish.stats_at(&map);
    map.colony.fish_growth_days = 30.5;
    let grown = fish.stats_at(&map);
    assert_eq!(grown.age_months, young.age_months + 30);
    assert!(grown.length_cm > young.length_cm);
    assert!(grown.weight_g > young.weight_g);
    assert!(fish.model_scale_at(&map) > fish.scale_for(young));
    let save = serde_json::to_string(&map).unwrap();
    let mut loaded: Map = serde_json::from_str(&save).unwrap();
    assert_eq!(fish.stats_at(&loaded), grown);
    loaded.colony.fish_growth_days = 10_000.;
    let adult = fish.stats_at(&loaded);
    assert!(adult.age_months > grown.age_months);
    assert_eq!(adult.length_cm as f32, fish.adult_length());
}
