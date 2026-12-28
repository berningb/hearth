# Bills and unfinished work

[[RimWorld simulation chains]] · [[RimWorld field guide]]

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

## 51.01

- [x] **What becomes persistent when a pawn starts long crafting work?**

1. A recipe uses an unfinished thing and Target B is still raw material.
2. The recipe toil creates the unfinished def, selects required stuff, records the creator, links it to the bill and assigns the gathered ingredients. Work starts from saved workLeft when initialized.
3. The proxy spawns at the bench as reserved Target B. WorkLeft is updated on the proxy so the item retains progress across job interruptions and stores the ingredients that went into it.

**Exceptions and recovery**  An interruption can leave that snapshot available to its author. Explicitly cancelling the object returns a randomized-round 75% of each ingredient stack, then clears the ingredients and destroys the proxy.

**Evidence**  `Toils_Recipe.MakeUnfinishedThingIfNeeded, Toils_Recipe.DoRecipeWork, UnfinishedThing.BoundBill.set, UnfinishedThing.ExposeData, UnfinishedThing.Destroy`

[Trace in browser](../Web/chains.html#51.01) · [Toils_Recipe.MakeUnfinishedThingIfNeeded](../Web/index.html#lookup=Toils_Recipe.MakeUnfinishedThingIfNeeded) · [Toils_Recipe.DoRecipeWork](../Web/index.html#lookup=Toils_Recipe.DoRecipeWork) · [UnfinishedThing.get_BoundBill](../Web/index.html#lookup=UnfinishedThing.get_BoundBill) · [UnfinishedThing.ExposeData](../Web/index.html#lookup=UnfinishedThing.ExposeData) · [UnfinishedThing.Destroy](../Web/index.html#lookup=UnfinishedThing.Destroy)

[[RW 05 - Bills and production#05.06|Related investigation 05.06 · Resume unfinished work with another pawn]]

## 51.02

- [x] **Why does reassigning a bill sometimes block a replacement crafter, then later let them start fresh?**

1. Pawn A owns the unfinished item and the bill is restricted to Pawn B or A's work becomes unavailable.
2. WorkGiver_DoBill first checks scheduling and worker eligibility. A nonnull bound item goes through BoundWorker and then reachability, reservation and forbiddance. BoundWorker clears the bill-side binding when A is downed, hosted, absent, destroyed or inactive in the matching fixed-bench work type.
3. A healthy active A can remain bound while the bill restriction blocks A's selection and B cannot resume. Clearing the binding during this branch still skips the bill on that scan. On a later scan B can start a fresh item with new ingredients.

**Exceptions and recovery**  The old item's author remains A even when BoundBill lazily detects and clears the stale link. B cannot resume the old object through the ordinary search. Re-enable A or cancel the old object to recover some materials.

**Evidence**  `WorkGiver_DoBill.StartOrResumeBillJob, WorkGiver_DoBill.ClosestUnfinishedThingForBill, Bill_ProductionWithUft.BoundWorker.get, UnfinishedThing.BoundBill.get`

[Trace in browser](../Web/chains.html#51.02) · [WorkGiver_DoBill.StartOrResumeBillJob](../Web/index.html#lookup=WorkGiver_DoBill.StartOrResumeBillJob) · [WorkGiver_DoBill.ClosestUnfinishedThingForBill](../Web/index.html#lookup=WorkGiver_DoBill.ClosestUnfinishedThingForBill) · [Bill_ProductionWithUft.get_BoundWorker](../Web/index.html#lookup=Bill_ProductionWithUft.get_BoundWorker) · [UnfinishedThing.get_BoundBill](../Web/index.html#lookup=UnfinishedThing.get_BoundBill)

[[RW 05 - Bills and production#05.06|Related investigation 05.06 · Resume unfinished work with another pawn]]

## 51.03

- [x] **Can a compatible bill on a different bench finish an orphaned item?**

1. An unfinished item still has a saved recipe and creator, and an appropriate bill lacks its own bound item.
2. The scan requires the matching unfinished def and recipe, same creator, ingredient allowance, reachability, reservation and nonforbidden state. The giver can first issue bench-clearing work, then DoBill with the unfinished item as its queued input.
3. Its original author continues from workLeft without reselecting raw ingredients and recipe completion consumes the saved contents. FinishUftJob itself also checks creator identity.

**Exceptions and recovery**  A bench with the same recipe does not transfer authorship. A new bill whose ingredients exclude the original stuff will not find this item through the ordinary search.

**Evidence**  `WorkGiver_DoBill.ClosestUnfinishedThingForBill, WorkGiver_DoBill.StartOrResumeBillJob, WorkGiver_DoBill.FinishUftJob, WorkGiverUtility.HaulStuffOffBillGiverJob, Toils_Recipe.DoRecipeWork, Toils_Recipe.CalculateIngredients`

[Trace in browser](../Web/chains.html#51.03) · [WorkGiver_DoBill.ClosestUnfinishedThingForBill](../Web/index.html#lookup=WorkGiver_DoBill.ClosestUnfinishedThingForBill) · [WorkGiver_DoBill.StartOrResumeBillJob](../Web/index.html#lookup=WorkGiver_DoBill.StartOrResumeBillJob) · [WorkGiver_DoBill.FinishUftJob](../Web/index.html#lookup=WorkGiver_DoBill.FinishUftJob) · [WorkGiverUtility.HaulStuffOffBillGiverJob](../Web/index.html#lookup=WorkGiverUtility.HaulStuffOffBillGiverJob) · [Toils_Recipe.DoRecipeWork](../Web/index.html#lookup=Toils_Recipe.DoRecipeWork) · [Toils_Recipe.CalculateIngredients](../Web/index.html#lookup=Toils_Recipe.CalculateIngredients)

[[RW 05 - Bills and production#05.06|Related investigation 05.06 · Resume unfinished work with another pawn]]

## 51.04

- [x] **What survives deleting an active ordinary crafting bill?**

1. A normal worktable has an active bill and an unfinished item with retained ingredients and partial work.
2. Delete marks and removes the bill and calls the bench hook. The normal worktable hook is empty. The job driver separately fails the current job when the bill is deleted or dereferenced.
3. The unfinished object remains, and its binding getter or save path clears the obsolete bill reference without erasing the author, recipe, ingredients or workLeft. Deleting this ordinary bill does not trigger the 75% object-cancel refund.

**Exceptions and recovery**  Other bench types can override the hook. At a normal worktable a compatible bill can later resume with the original author, or the player can explicitly cancel the item to recover some ingredients.

**Evidence**  `Bill.DoInterface, BillStack.Delete, Building_WorkTable.Notify_BillDeleted, JobDriver_DoBill.MakeNewToils, UnfinishedThing.BoundBill.get, UnfinishedThing.ExposeData, UnfinishedThing.Destroy`

[Trace in browser](../Web/chains.html#51.04) · [Bill.DoInterface](../Web/index.html#lookup=Bill.DoInterface) · [BillStack.Delete](../Web/index.html#lookup=BillStack.Delete) · [Building_WorkTable.Notify_BillDeleted](../Web/index.html#lookup=Building_WorkTable.Notify_BillDeleted) · [JobDriver_DoBill.MakeNewToils](../Web/index.html#lookup=JobDriver_DoBill.MakeNewToils) · [UnfinishedThing.get_BoundBill](../Web/index.html#lookup=UnfinishedThing.get_BoundBill) · [UnfinishedThing.ExposeData](../Web/index.html#lookup=UnfinishedThing.ExposeData) · [UnfinishedThing.Destroy](../Web/index.html#lookup=UnfinishedThing.Destroy)

[[RW 05 - Bills and production#05.07|Related investigation 05.07 · Change recipe or destroy bench mid-job]]

## 51.05

- [x] **Does pasting a bill duplicate its unfinished item or just its settings?**

1. The source bill has a proxy, a repeat count, a worker constraint and configured ingredient and storage settings.
2. Copy stores a clone in BillUtility.Clipboard. Paste checks the selected bench's recipe list, recipe availability and 15-bill cap, then clones a second time, assigns a new bill ID and attaches it to that stack.
3. The new bill gets an independent ingredient filter and copied repeat, pause, worker and stockpile settings. Bill_ProductionWithUft.Clone does not copy its proxy. A compatible original-author object can still be found through the ordinary search.

**Exceptions and recovery**  Full lists and unavailable recipes disable paste. A copied worker constraint can preserve the original bottleneck. Future completions mutate the copy's own repeat count.

**Evidence**  `Bill.DoInterface, Bill.Clone, Bill.InitializeAfterClone, Bill_Production.Clone, Bill_ProductionWithUft.Clone, ITab_Bills.FillTab, BillStack.AddBill`

[Trace in browser](../Web/chains.html#51.05) · [Bill.DoInterface](../Web/index.html#lookup=Bill.DoInterface) · [Bill.Clone](../Web/index.html#lookup=Bill.Clone) · [Bill.InitializeAfterClone](../Web/index.html#lookup=Bill.InitializeAfterClone) · [Bill_Production.Clone](../Web/index.html#lookup=Bill_Production.Clone) · [Bill_ProductionWithUft.Clone](../Web/index.html#lookup=Bill_ProductionWithUft.Clone) · [ITab_Bills.FillTab](../Web/index.html#lookup=ITab_Bills.FillTab) · [BillStack.AddBill](../Web/index.html#lookup=BillStack.AddBill)

[[RW 05 - Bills and production#05.06|Related investigation 05.06 · Resume unfinished work with another pawn]]

## 51.06

- [x] **Why can a bill start and then fail when another pawn consumes part of a selected stack?**

1. The work giver found enough legal ingredients, but the chosen stack can change before this crafter picks it up.
2. Ingredient selection makes a target and count queue. Starting requires the bench and its interaction spot, but ingredient reservations use ReserveAsManyAsPossible and do not make job startup fail if a stack reservation fails. Collection walks to the target and checks forbiddance and physical interaction.
3. The ordinary DoBill collection sets failIfStackCountLessThanJobCount. If the stack has shrunk below the planned count the carry toil ends the job as Incompletable. When the stack still has enough but exceeds carrying space, the original target and quantity can be requeued for a second trip.

**Exceptions and recovery**  The successful work search is neither a guarantee of a complete reservation nor a replacement search on this pickup. A later autonomous scan can select other stacks. If that new ingredient search fails, the bill's normal cooldown delays the next scan.

**Evidence**  `WorkGiver_DoBill.TryStartNewDoBillJob, JobDriver_DoBill.TryMakePreToilReservations, ReservationUtility.ReserveAsManyAsPossible, JobDriver_DoBill.CollectIngredientsToils, Toils_Haul.StartCarryThing, WorkGiver_DoBill.StartOrResumeBillJob`

[Trace in browser](../Web/chains.html#51.06) · [WorkGiver_DoBill.TryStartNewDoBillJob](../Web/index.html#lookup=WorkGiver_DoBill.TryStartNewDoBillJob) · [JobDriver_DoBill.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_DoBill.TryMakePreToilReservations) · [ReservationUtility.ReserveAsManyAsPossible](../Web/index.html#lookup=ReservationUtility.ReserveAsManyAsPossible) · [JobDriver_DoBill.CollectIngredientsToils](../Web/index.html#lookup=JobDriver_DoBill.CollectIngredientsToils) · [Toils_Haul.StartCarryThing](../Web/index.html#lookup=Toils_Haul.StartCarryThing) · [WorkGiver_DoBill.StartOrResumeBillJob](../Web/index.html#lookup=WorkGiver_DoBill.StartOrResumeBillJob)

[[RW 05 - Bills and production#05.04|Related investigation 05.04 · Test ingredient competition between bills]]

## 51.07

- [x] **Who clears a bench, and why can selecting a recipe cause hauling instead of production?**

1. A pawn finds a runnable bill, but a loose object or another unfinished item is occupying the selected workstation.
2. TryStartNewDoBillJob calls HaulStuffOffBillGiverJob before creating the DoBill target queue. When clearing is needed the default branch returns that haul job. The continuation branch passes the desired unfinished item as the clearing exception.
3. The pawn takes a separate job to clear the conflicting occupant. No new batch work or ingredient reservation is created through the rejected DoBill construction branch.

**Exceptions and recovery**  When clearing cannot produce a job, later correctable access and storage conditions still govern the production job. A bill can look eligible while the immediate work selected is workstation cleanup.

**Evidence**  `WorkGiver_DoBill.TryStartNewDoBillJob, WorkGiver_DoBill.FinishUftJob, WorkGiverUtility.HaulStuffOffBillGiverJob, JobDriver_DoBill.TryMakePreToilReservations`

[Trace in browser](../Web/chains.html#51.07) · [WorkGiver_DoBill.TryStartNewDoBillJob](../Web/index.html#lookup=WorkGiver_DoBill.TryStartNewDoBillJob) · [WorkGiver_DoBill.FinishUftJob](../Web/index.html#lookup=WorkGiver_DoBill.FinishUftJob) · [WorkGiverUtility.HaulStuffOffBillGiverJob](../Web/index.html#lookup=WorkGiverUtility.HaulStuffOffBillGiverJob) · [JobDriver_DoBill.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_DoBill.TryMakePreToilReservations)

[[RW 05 - Bills and production#05.07|Related investigation 05.07 · Change recipe or destroy bench mid-job]]

## 51.08

- [x] **Why might a crafting pawn bring fuel before taking ingredients, or abandon a partly completed job after a blackout?**

1. A usable worktable has an active bill but is configured to require power or fuel.
2. WorkGiver_DoBill checks usability after fueling, bench reservation and interaction spot, then returns a refuel job when the bench has a refuelable comp without fuel and a legal supply exists. After the DoBill job starts, the job driver rechecks CurrentlyUsableForBills throughout work.
3. Fuel delivery is an independent job. Losing required power or fuel during production can fail DoBill after the pawn has already completed some work. For an unfinished-item recipe, progress written into the item can survive that failure.

**Exceptions and recovery**  The work giver cannot refuel without a reachable allowed fuel supply. A restored power or fuel supply does not bypass the creator, item reservation and bill policy needed to resume.

**Evidence**  `WorkGiver_DoBill.JobOnThing, Building_WorkTable.UsableForBillsAfterFueling, Building_WorkTable.CurrentlyUsableForBills, RefuelWorkGiverUtility.CanRefuel, RefuelWorkGiverUtility.RefuelJob, JobDriver_DoBill.MakeNewToils, Toils_Recipe.DoRecipeWork`

[Trace in browser](../Web/chains.html#51.08) · [WorkGiver_DoBill.JobOnThing](../Web/index.html#lookup=WorkGiver_DoBill.JobOnThing) · [Building_WorkTable.UsableForBillsAfterFueling](../Web/index.html#lookup=Building_WorkTable.UsableForBillsAfterFueling) · [Building_WorkTable.CurrentlyUsableForBills](../Web/index.html#lookup=Building_WorkTable.CurrentlyUsableForBills) · [RefuelWorkGiverUtility.CanRefuel](../Web/index.html#lookup=RefuelWorkGiverUtility.CanRefuel) · [RefuelWorkGiverUtility.RefuelJob](../Web/index.html#lookup=RefuelWorkGiverUtility.RefuelJob) · [JobDriver_DoBill.MakeNewToils](../Web/index.html#lookup=JobDriver_DoBill.MakeNewToils) · [Toils_Recipe.DoRecipeWork](../Web/index.html#lookup=Toils_Recipe.DoRecipeWork)

[[RW 05 - Bills and production#05.07|Related investigation 05.07 · Change recipe or destroy bench mid-job]]

## 51.09

- [x] **When does a produced item count as completed if delivery fails?**

1. Work has reached zero and the bill's final completion check passes. The output mode requests a storage destination.
2. Finishing generates products, consumes ingredients, calls bill iteration and record logic, and signals quests that things were produced. Only afterward does it branch to immediate placement or select storage for the first product. Extra products and carry overage are dropped near the maker.
3. When a cell is found, the actor starts a new haul with the first stack and keeps carrying it across that job switch. If no cell is valid, the product is placed nearby and DoBill finishes. Repeat-count decrement and quest production have already taken effect without a successful storage delivery.

**Exceptions and recovery**  A later rejected drop may reroute through normal hauling. Failure that occurs before CheckIfRecipeCanFinishNow passes can end work without generating and counting a product.

**Evidence**  `Toils_Recipe.DoRecipeWork, Toils_Recipe.CheckIfRecipeCanFinishNow, Toils_Recipe.FinishRecipeAndStartStoringProduct, Bill_Production.Notify_IterationCompleted, QuestManager.Notify_ThingsProduced, HaulAIUtility.HaulToCellStorageJob, Toils_Haul.PlaceHauledThingInCell`

[Trace in browser](../Web/chains.html#51.09) · [Toils_Recipe.DoRecipeWork](../Web/index.html#lookup=Toils_Recipe.DoRecipeWork) · [Toils_Recipe.CheckIfRecipeCanFinishNow](../Web/index.html#lookup=Toils_Recipe.CheckIfRecipeCanFinishNow) · [Toils_Recipe.FinishRecipeAndStartStoringProduct](../Web/index.html#lookup=Toils_Recipe.FinishRecipeAndStartStoringProduct) · [Bill_Production.Notify_IterationCompleted](../Web/index.html#lookup=Bill_Production.Notify_IterationCompleted) · [QuestManager.Notify_ThingsProduced](../Web/index.html#lookup=QuestManager.Notify_ThingsProduced) · [HaulAIUtility.HaulToCellStorageJob](../Web/index.html#lookup=HaulAIUtility.HaulToCellStorageJob) · [Toils_Haul.PlaceHauledThingInCell](../Web/index.html#lookup=Toils_Haul.PlaceHauledThingInCell)

[[RW 05 - Bills and production#05.08|Related investigation 05.08 · Trace output placement, return trips and blocked drops]]

## 51.10

- [x] **Why can a target-count bill remain paused below its production target?**

1. The bill uses target count with pause-when-satisfied and an unpause threshold.
2. ShouldDoNow counts products through the recipe worker counter. The broad resource-count fast path includes carried items. When constraints require detailed counting it applies item quality, damage, allowed stuff and visibility, and can consider selected stockpiles and equipment according to bill settings.
3. Reaching target sets paused. A target of 20 with unpause-at 10 stays paused at 19, and resumes at 10 if below target. Recipe completion refreshes resource counts for this repeat mode.

**Exceptions and recovery**  An item may be physically available but excluded from the bill's filtered count. Disabling pause-when-satisfied clears the paused state at a check, but a count already at target still blocks production.

**Evidence**  `Bill_Production.ShouldDoNow, RecipeWorkerCounter.CountProducts, RecipeWorkerCounter.CountValidThing, RecipeWorkerCounter.GetCarriedCount, Toils_Recipe.FinishRecipeAndStartStoringProduct`

[Trace in browser](../Web/chains.html#51.10) · [Bill_Production.ShouldDoNow](../Web/index.html#lookup=Bill_Production.ShouldDoNow) · [RecipeWorkerCounter.CountProducts](../Web/index.html#lookup=RecipeWorkerCounter.CountProducts) · [RecipeWorkerCounter.CountValidThing](../Web/index.html#lookup=RecipeWorkerCounter.CountValidThing) · [RecipeWorkerCounter.GetCarriedCount](../Web/index.html#lookup=RecipeWorkerCounter.GetCarriedCount) · [Toils_Recipe.FinishRecipeAndStartStoringProduct](../Web/index.html#lookup=Toils_Recipe.FinishRecipeAndStartStoringProduct)

[[RW 05 - Bills and production#05.05|Related investigation 05.05 · Verify do-until counts across equipped, reserved and damaged items]]

