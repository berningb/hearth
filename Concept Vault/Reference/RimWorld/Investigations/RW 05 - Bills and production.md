# Bills and production

<!-- chains start -->
**Follow the simulation**

- [[RW 49 - Storage and hauling#49.09|49.09 · How does deleting a stockpile change both stored items and a bill’s chosen output?]]
- [[RW 51 - Bills and unfinished work#51.01|51.01 · What becomes persistent when a pawn starts long crafting work?]]
- [[RW 51 - Bills and unfinished work#51.02|51.02 · Why does reassigning a bill sometimes block a replacement crafter, then later let them start fresh?]]
- [[RW 51 - Bills and unfinished work#51.03|51.03 · Can a compatible bill on a different bench finish an orphaned item?]]
- [[RW 51 - Bills and unfinished work#51.04|51.04 · What survives deleting an active ordinary crafting bill?]]
- [[RW 51 - Bills and unfinished work#51.05|51.05 · Does pasting a bill duplicate its unfinished item or just its settings?]]
- [[RW 51 - Bills and unfinished work#51.06|51.06 · Why can a bill start and then fail when another pawn consumes part of a selected stack?]]
- [[RW 51 - Bills and unfinished work#51.07|51.07 · Who clears a bench, and why can selecting a recipe cause hauling instead of production?]]
- [[RW 51 - Bills and unfinished work#51.08|51.08 · Why might a crafting pawn bring fuel before taking ingredients, or abandon a partly completed job after a blackout?]]
- [[RW 51 - Bills and unfinished work#51.09|51.09 · When does a produced item count as completed if delivery fails?]]
- [[RW 51 - Bills and unfinished work#51.10|51.10 · Why can a target-count bill remain paused below its production target?]]
- [[RW 77 - Bills and design tools#77.01|77.01 · Why does increasing a bill’s target also move its unpause threshold?]]
- [[RW 77 - Bills and design tools#77.02|77.02 · Why might a shelf appear only through a submenu in a bill’s destination selector?]]
- [[RW 83 - Transfer and ownership rules#83.06|83.06 · Can gear that pawns are barred from taking still count toward a production target?]]
- [[RW 83 - Transfer and ownership rules#83.07|83.07 · Can two recipe requirements allocate from one physical stack without sending two pickups for that stack?]]
- [[RW 93 - Designations and item indexing#93.07|93.07 · What happens if a recipe sends the object factory missing or unsuitable material?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 43 - Work and machines#43.03|43.03 · What does suspending a bill do to an autonomous machine with materials already loaded?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - index|Related chapter]] · 10 of 10 resolved

## 05.01

- [x] **Trace ingredient search radius and region order**

Ingredient search starts around the bill giver. Spawned candidates must fall strictly inside the squared radius. Region traversal is breadth-first with optional bounds pruning, and valid haul-source inventories can also be queried.

A ground stack six horizontal cells from the bench fails at radius 6 and passes the distance gate at 7. The strict comparison applies to spawned candidates. The breadth-first region scan can terminate once it has enough ingredients, before visiting a geometrically closer item in another region.

**Sources**  
WorkGiver_DoBill.TryFindBestIngredientsHelper  
WorkGiver_DoBill.TryFindBestIngredientsHelper

> [!note]- Earlier observation
> A fixed ingredient six cells away failed at radii five and six and passed at seven.

**Resolved** · Traced

## 05.02

- [x] **Resolve mixed ingredients and substitutions**

Recipe allowMixingIngredients selects the mixed algorithm. No-mix can total multiple stacks of a def for a requirement. Fixed ingredients can bypass the bill's optional ingredient filter.

A five-unit no-mix requirement can use stacks of two and three of the same def. Two compatible defs supplying two and three do not jointly fill it unless the recipe uses the mixed algorithm. Recipe-dependent ingredient values still determine the required count.

**Sources**  
WorkGiver_DoBill.TryFindBestBillIngredientsInSet / TryFindBestIngredientsInSet_NoMixHelper  
WorkGiver_DoBill.TryFindBestIngredientsInSet_NoMixHelper, TryFindBestIngredientsInSet_AllowMix, IngredientCount.CountRequiredOfFor

**Resolved** · Traced

## 05.03

- [x] **Compare stockpile-specific sourcing with unrestricted sourcing**

Bill include group belongs to output counting. The ordinary ingredient search uses ingredient filters, search radius and reservations regardless of the bill's output stockpile.

With a bill counting finished goods in a selected stockpile, matching ingredients outside that group remain candidates. The counting branch reads the include slot group. The ingredient search takes the bill giver, ingredient list and radius without that group argument.

**Sources**  
Bill_Production.GetIncludeSlotGroup / RecipeWorkerCounter.CountProducts / WorkGiver_DoBill.TryFindBestBillIngredients  
RecipeWorkerCounter.CountProducts, WorkGiver_DoBill.TryFindBestBillIngredients

**Resolved** · Traced

## 05.04

- [x] **Test ingredient competition between bills**

Bills build ingredient target and count queues from reservable candidates. The driver rechecks availability on pickup and can fail if the stack is smaller than required.

The bill driver reserves its bench and interaction spot exclusively but only reserves as many ingredient targets as possible. Two separate benches can claim independently while neither has a promise of holding every ingredient. For the same exclusively claimed ingredient stack, the first reservation wins. The later job then has to pass the collection check again and can fail when the target is reserved or smaller than the promised amount.

**Sources**  
WorkGiver_DoBill.TryFindBestIngredientsHelper / JobDriver_DoBill.CollectIngredientsToils  
WorkGiver_DoBill.TryFindBestIngredientsHelper, JobDriver_DoBill.TryMakePreToilReservations, CollectIngredientsToils

**Resolved** · Traced

## 05.05

- [x] **Verify do-until counts across equipped, reserved and damaged items**

The product counter can include equipment and carried goods, filter by condition and quality, and limit counting to a selected group. It counts actual things without using reservation quantity as a deduction.

Include equipped adds equipment, worn apparel and private inventories of spawned free colonists even after selecting the include-slot-group counting path. A worn qualifying item can therefore count outside that group. HP and taint affect qualification, while a reservation on an otherwise qualifying object does not subtract it.

**Sources**  
RecipeWorkerCounter.CountProducts / CountValidThing / Bill_Production.ShouldDoNow  
RecipeWorkerCounter.CountProducts, CountValidThing

**Resolved** · Traced

## 05.06

- [x] **Resume unfinished work with another pawn**

For a bill with bound unfinished work, the bound worker must pass reservation, reachability and forbid checks. Searches for unbound unfinished things also check creator and recipe.

An explicitly bound unfinished object can only be resumed by its BoundWorker. The unbound-object candidate search still requires that object's Creator equal the current pawn. Merely changing the bill's allowed worker does not transfer authorship.

**Sources**  
WorkGiver_DoBill.StartOrResumeBillJob / UnfinishedThing.Creator  
WorkGiver_DoBill.StartOrResumeBillJob, ClosestUnfinishedThingForBill

**Resolved** · Traced

## 05.07

- [x] **Change recipe or destroy bench mid-job**

The job fails on a burning immobile station and checks the ongoing bill and station. During recipe work it also fails when the actor can no longer touch the interaction cell or required placed things become invalid.

A job whose building is gone can become Incompletable before recipe work. Deleting or dereferencing its bill is an independent fail condition while the bench remains. Removing access to the interaction cell can fail the work toil even when both bill and bench survive. For the destruction case the loss of the spawned bench alone is sufficient to end the job as Incompletable. Ordinary cleanup releases its claims. Items already placed and the currently held stack have different owners. The latter gets a near-drop attempt unless the carry override applies.

**Sources**  
JobDriver_DoBill.MakeNewToils / Toils_Recipe.DoRecipeWork  
JobDriver_DoBill.MakeNewToils, Toils_Recipe.DoRecipeWork, JobDriver_DoBill.MakeNewToils, Pawn_JobTracker.CleanupCurrentJob

**Resolved** · Traced

## 05.08

- [x] **Trace output placement, return trips and blocked drops**

Completion chooses Drop on Floor, Best Stockpile or a specific group. The latter starts with a group-specific cell search. The placement helper can retarget an incomplete haul.

Drop on Floor attempts nearby placement for every product immediately. A stockpile delivery tracks the first product and drops extra product entries nearby. If the first stack exceeds capacity, the excess is split and dropped before the delivery.

**Sources**  
Toils_Recipe.FinishRecipeAndStartStoringProduct / Toils_Haul.PlaceHauledThingInCell  
Toils_Recipe.FinishRecipeAndStartStoringProduct

**Resolved** · Traced

## 05.09

- [x] **Compare worker restrictions, skill, quality and inspiration**

Work-giver eligibility checks allowed pawn and minimum recipe skill. Quality is resolved in production from its applicable creator stats and inspiration state, separate from selecting a recipe.

A skill 10 recipe uses a quality-curve input of 3.1, and the result is a random category. Active Inspired Creativity adds two quality levels and consumes the inspiration on a call that permits consumption. An Ideology production role can then add its offset. The generic product path calls this only for an item with CompQuality.

**Sources**  
WorkGiver_DoBill.StartOrResumeBillJob / Bill_Production.PawnAllowedToStartAnew / GenRecipe.PostProcessProduct  
WorkGiver_DoBill.StartOrResumeBillJob, GenRecipe.PostProcessProduct, QualityUtility.GenerateQualityCreatedByPawn

**Resolved** · Traced

## 05.10

- [x] **Measure production starvation and repeated failed searches**

A failed ingredient search in normal work schedules a retry 500–600 ticks later on the bill. The float-menu search can bypass the wait for a requested diagnosis.

At tick 1000, a failed autonomous ingredient scan sets the next ingredient-search timestamp to 1500–1600. The gate uses less-than-or-equal, so the first ordinary eligible tick is 1501–1601. The same pawn selected for the diagnostic float menu skips that cooldown and can immediately detect restocked ingredients. Actual work still requires the pawn to become available.

**Sources**  
WorkGiver_DoBill.ReCheckFailedBillTicksRange / StartOrResumeBillJob, WorkGiver_DoBill.StartOrResumeBillJob  
WorkGiver_DoBill.StartOrResumeBillJob, ReCheckFailedBillTicksRange

**Resolved** · Traced

