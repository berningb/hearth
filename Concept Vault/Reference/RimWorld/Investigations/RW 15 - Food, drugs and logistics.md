# Food, drugs and logistics

<!-- chains start -->
**Follow the simulation**

- [[RW 50 - Inventory and supplies#50.04|50.04 · How can a scheduled dose bring spare drugs into personal stock?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - household|Related chapter]] · 4 of 7 resolved

## 15.01

- [ ] **Measure spoilage under fluctuating temperatures**

CompRottable advances stored rot progress over ticks using the temperature-dependent multiplier. Live helper outputs were 0 at −1 and 0 °C, 0.5 at 5 °C and 1 at 10 and 20 °C.

For an eligible item, two 250-tick intervals at 5 C then 10 C contribute 125 plus 250 room-temperature-equivalent ticks before rot thresholds. The estimate display rounds temperature separately from the progression calculation. Rot progress accumulates temperature rate times elapsed ticks per update, so 250 ticks at 10 C plus 250 at 0 C contributes 250 of progress. For damage-type rot, crossing a 60,000-progress boundary can trigger rot damage. A building holder with preventDeteriorationInside suppresses that damage check without bypassing the separate rot-destroys branch.

**Sources**  
CompRottable.TickInterval · GenTemperature.RotRateAtTemperature · live.html  
CompRottable.TickInterval, CompRottable.TicksUntilRotAtTemp, GenTemperature.RotRateAtTemperature, CompRottable.TickInterval and ShouldTakeRotDamage, GenTemperature.RotRateAtTemperature

**Still open**  
Real freezer-outage temperature histories and outcome verification require measurements.

## 15.02

- [ ] **Sample actual illness after merging meals**

One contaminated meal merged with three clean meals produced a live contamination fraction of 0.25, retained on split. Eating uses that fraction with the eater's factor plus an independent food-type path where applicable.

If the recipient's susceptibility factor is 1, a 0.25 stored poison fraction gives a 25% roll through the component path. That fraction is evaluated per ingestion, so it cannot specify exactly which four-meal portions cause disease. Difficulty, health stages and Biotech genes multiply the tainted-stack roll. An Anomaly mutant with preventIllnesses yields zero chance from that branch. At total factor 0.5, a 0.25 marked stack yields 0.125 per ingestion, conditional on the food component path. The stack merge and split logic are distinct from chance of actual illness. A 25% marked fraction and 0.5 susceptibility multiplier imply 12.5% per eligible consumption. Four independent eligible consumptions under that hypothetical would give one or more component rolls with probability 1−0.875^4 ≈ 41.4%, conditional on unchanged inputs.

**Sources**  
CompFoodPoisonable.PreAbsorbStack / PostSplitOff / PostIngested · FoodUtility.GetFoodPoisonChanceFactor · live.html  
CompFoodPoisonable.PostIngested, FoodUtility.GetFoodPoisonChanceFactor, CompFoodPoisonable.PostIngested, FoodUtility.GetFoodPoisonChanceFactor, CompFoodPoisonable.PreAbsorbStack, PostSplitOff and PostIngested, FoodUtility.GetFoodPoisonChanceFactor

> [!note]- Earlier observation
> The food component retained 0.25 on both portions after splitting a merged stack.

**Still open**  
Observed illnesses and observed sample frequencies require sampling outside the source-only pass.

## 15.03

- [x] **Trace raw ingredients, butchering, nutrition and waste**

Hunting can end by collecting a corpse. Butchering converts the corpse into products and cooking consumes eligible ingredients. Nutrition is then determined by the resulting food and selecting pawn's diet.

A hunt job can skip to collecting the corpse after the living target despawns. The corpse and cooked meal are different inputs to nutrition selection and to ingredient filters. Edible food searching does not itself authorize recipe use. ButcherCorpseFlesh routes each corpse ingredient through ButcherProducts with the worker's efficiency. CookMealSimple allows mixing eligible raw food and consumes 0.5 nutrition to produce one MealSimple with 0.9 nutrition. Whole-item inputs can exceed the recipe's minimum, so compare consumed nutrition with the rounded ingredient selection.

**Sources**  
JobDriver_Hunt.StartCollectCorpseToil · GenRecipe.MakeRecipeProducts · FoodUtility.GetNutrition  
JobDriver_Hunt.MakeNewToils, GenRecipe.MakeRecipeProducts, FoodUtility.NutritionForEater, Recipes_Butchery.xml, Recipes_Meals.xml, Items_Food.xml, GenRecipe.MakeRecipeProducts, WorkGiver_DoBill.TryFindBestBillIngredients

**Resolved** · Traced

## 15.04

- [x] **Compare food chains during shortages and starvation**

Food job priority checks whether another pawn should feed this pawn. Food source search and resulting ingestion depend on eligibility, reach and nourishment, with handling for alternative source jobs such as fishing.

The food giver can search both pawn and pack-animal inventories. If a chosen source is in another pawn's inventory it can issue TakeFromOtherInventory. A nutrient dispenser with insufficient hoppers has another branch. The food job can draw from the eater or pack animal's inventory, search the map, or issue TakeFromOtherInventory when a different pawn holds the chosen food. Paste with insufficient stock has a distinct refilling branch. Malnutrition contributes to desperation and relaxes food-search inputs, while a pawn who should be fed uses the feeding path. Starving sets the desperation flag. For an ordinary colonist, corpse permission separately requires malnutrition strictly above 0.4. Animals and wild people bypass that threshold, and eligible mutants can lower the minimum preference. A failed initial search returns no food job. If the selected paste machine is empty, a reachable hopper can supply a refill job. The fallback excludes paste, corpses and harvesting, so starvation still does not guarantee that the pawn can find food.

**Sources**  
JobGiver_GetFood.GetPriority / TryGiveJob · FoodUtility.TryFindBestFoodSourceFor  
JobGiver_GetFood.TryGiveJob, FoodUtility.TryFindBestFoodSourceFor, JobGiver_GetFood.GetPriority and TryGiveJob, FoodUtility.TryFindBestFoodSourceFor, WorkGiver_FeedPatient.JobOnThing, JobGiver_GetFood.TryGiveJob, FoodUtility.TryFindBestFoodSourceFor

**Resolved** · Traced

## 15.05

- [x] **Trace scheduled drugs, social use and emergency medicine**

Scheduled drug use checks policy time before seeking a reservable, permitted and socially proper source. Ingestion, social use and medical administration have different job entry points.

The scheduled giver uses closest reachable search with a dedicated drug validator. Policy readiness cannot by itself make a reachable but socially improper stack eligible, and a selected drug can be ingested or obtained from another inventory through drug-policy jobs separate from medical bills. Scheduled policy work has priority 7.5 when an eligible drug is due. Current overdose severity above 0.5 can delay another overdose-capable drug until at least 1,250 ticks since the previous such drug. Sub-day schedules distribute slots across awake hours and impose a spacing check, while regular multi-day schedules use a seeded 0.1–0.35 threshold of the waking day after policy eligibility. A scheduled use requires a due drug under policy and emits priority 7.5. At overdose severity above 0.5, an overdose-capable dose is delayed for 1,250 ticks from the last such dose. Medicine administered to a target follows a bill and applies an ingestion outcome to the patient. Recreational or chemical-need driven choices can instead use the ingest job via a distinct giver.

**Sources**  
JobGiver_TakeDrugsForDrugPolicy.TryGiveJob / DrugValidator · Pawn_DrugPolicyTracker.ShouldTryToTakeScheduledNow  
JobGiver_TakeDrugsForDrugPolicy.TryGiveJob, DrugAIUtility.IngestAndTakeToInventoryJob, JobGiver_TakeDrugsForDrugPolicy.GetPriority, Pawn_DrugPolicyTracker.ShouldTryToTakeScheduledNow, Pawn_DrugPolicyTracker.ShouldTryToTakeScheduledNow, JobGiver_TakeDrugsForDrugPolicy.GetPriority and TryGiveJob, DrugAIUtility.IngestAndTakeToInventoryJob, Recipe_AdministerIngestible.ApplyOnPawn

**Resolved** · Traced

## 15.06

- [ ] **Measure tolerance, addiction, withdrawal and overdose**

Drug ingestion can increase existing addiction severity or roll a new addiction subject to tolerance. An overdose path can use active genes and special chemical dependency exceptions. Withdrawal follows the addiction or chemical need state.

For a fresh addiction roll, tolerance must meet the chemical's minimum, and genes can scale the chance. An existing addiction instead receives a severity offset. The large-overdose branch independently checks its own chance and current severity below 0.9. Beer needs at least 0.25 alcohol tolerance and starts with base addictiveness 0.010. At tolerance 0.5 the curve gives ×5, or 0.05 before genes. Smokeleaf instead needs 0.15 tolerance and starts at 0.020. Yayo declares 0.01 large-overdose chance and 0.18–0.35 ordinary overdose severity divided by body size. After the separate overdose gate, the large-overdose roll can set severity to 0.85–0.99 when current severity is below 0.9 and a matching chemical dependency does not block it. The chemical need categorizes level above 0.1 as satisfied, above 0.01 as desire, and 0.01 or below as withdrawal. When not frozen it drops by fallPerDay × 150/60,000 each need interval. Psychite addiction itself changes by −0.0333 severity per day without the positive effects of new doses. This is a second timer separate from the need crossing into withdrawal.

**Sources**  
CompDrug.PrePostIngested / PostIngested · DrugStatsUtility.GetAddictivenessAtTolerance · Hediff_Addiction  
CompDrug.PostIngested, DrugStatsUtility.GetAddictivenessAtTolerance, Alcohol_Beer.xml, Smokeleaf.xml, Psychite_Yayo.xml, DrugStatsUtility.GetAddictivenessAtTolerance, CompDrug.PrePostIngested and PostIngested, Need_Chemical.CurCategory and NeedInterval, Hediff_Addiction, Psychite_Yayo.xml, CompDrug.PostIngested

**Still open**  
Actual dose histories and stochastic overdose frequencies remain empirical.

## 15.07

- [x] **Test stock decay in rain, roofs, containers and outdoors**

Deterioration and temperature-driven rot are separate. Steady environmental effects evaluate deterioration protection and damage, while CompRottable retains its own rot progress.

Deterioration queries receive roof state, whether a room uses outdoor temperatures, and underlying terrain. Rot progression uses the actual ambient temperature, so roofing alone can change deterioration without stopping spoilage. Map deterioration computes a stat rate and uses its value divided by 36 as the health-damage roll for checked items. The explanation lists unroofed, rain and outdoor room conditions, but does not itself apply extra multiplication. A preserved gene pack returns zero before the roll. Corpse deterioration also visits worn apparel. Deterioration receives roof, outdoor room and terrain state, and reports rain only on the unroofed path when RainRate is positive. The resulting rate drives deterioration damage selection. Rot instead follows ambient temperature. Storage within a building with preventDeteriorationInside blocks the rot-damage branch, while general spoilage of rot-destroys food still occurs.

**Sources**  
SteadyEnvironmentEffects.ProtectedByEdifice / FinalDeteriorationRate / TryDoDeteriorate · CompRottable.TickInterval  
SteadyEnvironmentEffects.FinalDeteriorationRate, CompRottable.TickInterval, SteadyEnvironmentEffects.FinalDeteriorationRate and TryDoDeteriorate, SteadyEnvironmentEffects.FinalDeteriorationRate and TryDoDeteriorate, CompRottable.ShouldTakeRotDamage and TickInterval

**Resolved** · Traced

