//! Meal policies shared by colony eating and autonomous settlement work.
use super::*;

/// What a colonist is willing to eat when choosing a meal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum MealPolicy {
    /// Prefer prepared food, but eat raw food when that is all that is available.
    #[default]
    PreferCooked,
    /// Choose any edible food.
    Anything,
    /// Wait for prepared food; starvation must be handled by an explicit emergency override.
    CookedOnly,
}

impl MealPolicy {
    pub(crate) fn next(self) -> Self {
        match self {
            Self::PreferCooked => Self::Anything,
            Self::Anything => Self::CookedOnly,
            Self::CookedOnly => Self::PreferCooked,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::PreferCooked => "Prefer cooked",
            Self::Anything => "Anything",
            Self::CookedOnly => "Cooked only",
        }
    }
}

pub(crate) fn cooked(item: usize) -> bool {
    matches!(item, crate::inventory::BREAD | crate::inventory::COOKED_MEAT | crate::inventory::RATION)
}

/// Whether this food is allowed by the selected policy.
pub(crate) fn may_eat(policy: MealPolicy, item: usize) -> bool {
    human_food(item) && (policy != MealPolicy::CookedOnly || cooked(item))
}

pub(crate) fn human_food(item: usize) -> bool {
    use crate::inventory::{FOOD_ITEMS, GRAIN, RATION};
    item == RATION || (item != GRAIN && FOOD_ITEMS.contains(&item))
}

/// Higher scores are selected first; a score of zero means disallowed.
pub(crate) fn preference(policy: MealPolicy, item: usize) -> u8 {
    if !may_eat(policy, item) { return 0; }
    match (policy, cooked(item)) {
        (MealPolicy::PreferCooked, true) => 2,
        (MealPolicy::PreferCooked, false) => 1,
        (MealPolicy::Anything, _) => 1,
        (MealPolicy::CookedOnly, _) => 1,
    }
}

/// Eating raises comfort slightly; a proper meal is more satisfying than raw food.
pub(crate) fn comfort_bonus(item: usize) -> f32 {
    if cooked(item) { 8. } else { 3. }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn medical_emergency_meal_policy_prefers_cooked_but_allows_raw_fallback() {
        assert_eq!(preference(MealPolicy::PreferCooked, crate::inventory::COOKED_MEAT), 2);
        assert_eq!(preference(MealPolicy::PreferCooked, crate::inventory::MEAT), 1);
    }

    #[test]
    fn medical_emergency_cooked_only_preserves_food_until_meal_is_available() {
        assert!(!may_eat(MealPolicy::CookedOnly, crate::inventory::MEAT));
        assert!(may_eat(MealPolicy::CookedOnly, crate::inventory::BREAD));
    }

    #[test]
    fn human_meals_exclude_grain_under_every_policy() {
        for policy in [MealPolicy::PreferCooked, MealPolicy::Anything, MealPolicy::CookedOnly] {
            assert!(!may_eat(policy, crate::inventory::GRAIN));
        }
    }
}
