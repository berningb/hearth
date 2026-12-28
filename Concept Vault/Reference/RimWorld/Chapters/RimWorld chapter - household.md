# Beds, outfits and kitchen safety

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/household.html)

A cook can collect rice in a field, a tired colonist can seek a partner’s bed, and a pawn choosing a coat can ignore a perfectly usable one on the ground. Each decision starts with different eligibility rules.

## Choosing where to sleep

The ordinary rest job first looks for a bed. When medical rest is appropriate, the bed search can keep a patient in a valid medical bed or look for another suitable one. The search considers bed type and danger. A traveler carrying someone to bed must be able to get there, while the sleeper determines who may use it.

For ordinary sleep the search can return the pawn’s own valid bed, then inspect the bed of the most liked living love partner. Remaining candidates are searched in passes by danger and bed type. If a suitable bed cannot be found, the rest job can look for a ground sleeping spot.

An empty bed nearby may be medically designated, claimed by someone else or inaccessible. A free tile for sleeping can therefore win over a visible bed. Check eligibility before interpreting the choice as a preference for sleeping outdoors.

RestUtility.FindBedFor / IsValidBedFor · JobGiver_GetRest.TryGiveJob / TryFindGroundSleepSpotFor

## Why a pawn ignores a better jacket

The ordinary outfit optimizer checks permitted apparel in storage. It rejects forbidden or burning items, incompatible developmental stages, mismatched biocoding and items the pawn cannot reserve and reach. It can also remove unwanted clothing when permitted. Forced or locked garments block automatic replacement.

The raw score considers armor, condition, cold insulation and special offsets. Each conflicting garment that must come off subtracts its score from the candidate’s gain. With no conflict the candidate score instead gets a tenfold multiplier. The ordinary minimum improvement is 0.05. An optimization retry can be scheduled 6,000–9,000 ticks later.

A coat scoring 0.70 displacing one scoring 0.68 has a gain of 0.02. That misses the threshold. A compatible hat scoring 0.08 with no replacement has a gain of 0.8. The optimizer can favor filling a gap. These are example scores after the raw scoring rules.

JobGiver_OptimizeApparel.ApparelScoreRaw / ApparelScoreGain / SetNextOptimizeTick. The storage rule concerns the automatic outfit search. A direct order can take a different path.

## Contamination from cooking to eating

For a product with the food-poisoning component, the kitchen roll comes first. Only when it fails does the cook’s own stat get a roll. The Core room curve gives a 5% chance at cleanliness −5, 2.5% at −3.5 and zero at −2. A roomless cook uses 2% for this check.

At −3.5 cleanliness with a 1% cook risk, the chance of marking the product is 2.5% + 97.5% × 1% = 3.475%. Improving cleanliness to −2 removes the first contribution. The cook’s own 1% remains.

Stacking uses a quantity-weighted contamination fraction. Splitting copies the fraction and cause. Eating then tests that fraction times the eater’s food-poisoning factor. A separate food-type check can also apply.

Hypothetical compatible quantities with a neutral eater factor. This shows the stack calculation alone. It does not simulate stack limits, eating order or other causes.

CompFoodPoisonable.Notify_RecipeProduced / PreAbsorbStack / PostSplitOff / PostIngested · FoodUtility.GetFoodPoisonChanceFactor · Core room definition FoodPoisonChance.
