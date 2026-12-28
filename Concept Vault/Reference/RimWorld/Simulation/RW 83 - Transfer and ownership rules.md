# Transfer and ownership rules

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 83 - Transfer and ownership rules#83.01|83.01 · Why can normal sarcophagus hauling register a burial without granting the first-burial memory?]]
- [[RW 83 - Transfer and ownership rules#83.02|83.02 · When does the drafted corpse menu offer burial even though the corpse is already stored?]]
- [[RW 83 - Transfer and ownership rules#83.03|83.03 · How does a drafted corpse-display order pick a cage and produce blood and visual feedback on delivery?]]
- [[RW 83 - Transfer and ownership rules#83.04|83.04 · Can a player-forced haul displace other haulers who already claimed all remaining container space?]]
- [[RW 83 - Transfer and ownership rules#83.05|83.05 · What happens to a whole food unit that contains more nutrition than a biosculpter pod still needs?]]
- [[RW 83 - Transfer and ownership rules#83.06|83.06 · Can gear that pawns are barred from taking still count toward a production target?]]
- [[RW 83 - Transfer and ownership rules#83.07|83.07 · Can two recipe requirements allocate from one physical stack without sending two pickups for that stack?]]
- [[RW 83 - Transfer and ownership rules#83.08|83.08 · Why does cancelling a gestator bill return materials during gathering but destroy an unreleased finished mech?]]

## 83.01

- [x] **Why can normal sarcophagus hauling register a burial without granting the first-burial memory?**

1. A pawn hauls a corpse to an empty sarcophagus using HaulToContainer.
2. The job tests destination Accepts then deposits through its ThingOwner. The successful amount triggers Notify_HauledTo without calling TryAcceptThing.
3. The base grave callback updates graphics, records and burial tale, and may initialize art. The sarcophagus callback separately requires thisIsFirstBodyEver, which its TryAcceptThing override sets.

**Exceptions and recovery**  On a fresh sarcophagus the generic transfer path alone leaves the first-body flag false. Even when a direct accept has set it, the memory additionally requires a colonist hauler and a humanlike corpse previously uncredited for this memory.

**Evidence**  `JobDriver_HaulToContainer.MakeNewToils, Toils_Haul.DepositHauledThingInContainer, ThingOwnerUtility.TryGetInnerInteractableThingOwner, Building_Grave.Notify_HauledTo, Building_Sarcophagus.TryAcceptThing, Building_Sarcophagus.Notify_HauledTo, Core/Defs/ThingDefs_Buildings/Buildings_Misc.xml`

[Trace in browser](../Web/chains.html#83.01) · [JobDriver_HaulToContainer.MakeNewToils](../Web/index.html#lookup=JobDriver_HaulToContainer.MakeNewToils) · [Toils_Haul.DepositHauledThingInContainer](../Web/index.html#lookup=Toils_Haul.DepositHauledThingInContainer) · [ThingOwnerUtility.TryGetInnerInteractableThingOwner](../Web/index.html#lookup=ThingOwnerUtility.TryGetInnerInteractableThingOwner) · [Building_Grave.Notify_HauledTo](../Web/index.html#lookup=Building_Grave.Notify_HauledTo) · [Building_Sarcophagus.TryAcceptThing](../Web/index.html#lookup=Building_Sarcophagus.TryAcceptThing) · [Building_Sarcophagus.Notify_HauledTo](../Web/index.html#lookup=Building_Sarcophagus.Notify_HauledTo)

[[RW 10 - Injury and medicine#10.09|Related investigation 10.09 · Check corpse handling, burial, preservation and revival]]

## 83.02

- [x] **When does the drafted corpse menu offer burial even though the corpse is already stored?**

1. A manipulation-capable drafted pawn opens the menu on a corpse already in valid storage.
2. The menu reads its existing destination priority and searches eligible non-cell containers with equal priority allowed. It exposes Prioritize Burying only if the selected destination is a grave of exactly that priority.
3. The command issues an ordered HaulToContainer job despite the absence of a strict storage priority increase.

**Exceptions and recovery**  If a higher-priority container wins the search, this particular menu branch does not expose its equal-priority burial option. An assigned grave admits only the assigned pawn's corpse, whereas an unassigned grave uses its storage filter.

**Evidence**  `FloatMenuOptionProvider_HandleCorpse.GetOptionsFor, StoreUtility.TryFindBestBetterNonSlotGroupStorageFor, Building_Grave.Accepts, HaulAIUtility.HaulToContainerJob`

[Trace in browser](../Web/chains.html#83.02) · [FloatMenuOptionProvider_HandleCorpse.GetOptionsFor](../Web/index.html#lookup=FloatMenuOptionProvider_HandleCorpse.GetOptionsFor) · [StoreUtility.TryFindBestBetterNonSlotGroupStorageFor](../Web/index.html#lookup=StoreUtility.TryFindBestBetterNonSlotGroupStorageFor) · [Building_Grave.Accepts](../Web/index.html#lookup=Building_Grave.Accepts) · [HaulAIUtility.HaulToContainerJob](../Web/index.html#lookup=HaulAIUtility.HaulToContainerJob)

[[RW 10 - Injury and medicine#10.09|Related investigation 10.09 · Check corpse handling, burial, preservation and revival]]

## 83.03

- [x] **How does a drafted corpse-display order pick a cage and produce blood and visual feedback on delivery?**

1. The player selects a manipulation-capable drafted pawn and opens the menu on a corpse.
2. The search looks for an empty accepting cage reachable from the corpse position at its interaction cell and reservable by the pawn. It returns the first matching cage definition's nearest candidate and the menu queues a haul.
3. The deposit callback randomizes corpse rotation between −45 and 45 degrees, uses the cage's optional placement effect, and for a non-desiccated corpse attempts blood on two or three distinct cells in a radius of 1.5 cells.

**Exceptions and recovery**  Desiccated corpses skip the blood branch. Normal despawn ejects the corpse while WillReplace skips that ejection path.

**Evidence**  `FloatMenuOptionProvider_HandleCorpse.GetOptionsFor, Building_GibbetCage.FindGibbetCageFor, Building_GibbetCage.Accepts, Toils_Haul.DepositHauledThingInContainer, Building_GibbetCage.Notify_HauledTo, Building_GibbetCage.DeSpawn, Ideology/Defs/ThingDefs_Buildings/Buildings_Misc.xml`

[Trace in browser](../Web/chains.html#83.03) · [FloatMenuOptionProvider_HandleCorpse.GetOptionsFor](../Web/index.html#lookup=FloatMenuOptionProvider_HandleCorpse.GetOptionsFor) · [Building_GibbetCage.FindGibbetCageFor](../Web/index.html#lookup=Building_GibbetCage.FindGibbetCageFor) · [Building_GibbetCage.Accepts](../Web/index.html#lookup=Building_GibbetCage.Accepts) · [Toils_Haul.DepositHauledThingInContainer](../Web/index.html#lookup=Toils_Haul.DepositHauledThingInContainer) · [Building_GibbetCage.Notify_HauledTo](../Web/index.html#lookup=Building_GibbetCage.Notify_HauledTo) · [Building_GibbetCage.DeSpawn](../Web/index.html#lookup=Building_GibbetCage.DeSpawn)

[[RW 10 - Injury and medicine#10.09|Related investigation 10.09 · Check corpse handling, burial, preservation and revival]]

## 83.04

- [x] **Can a player-forced haul displace other haulers who already claimed all remaining container space?**

1. A player-forced HaulToContainer job reaches pre-toil en-route registration for a destination implementing IHaulEnroute.
2. If available space after claims is exactly zero, UpdateTracker calls InterruptEnroutePawns before recomputing capacity and recording the forced pawn's allocation.
3. The tracker walks every tracked definition. For others targeting the destination as B with a nonempty queue it extracts queued jobs or force-ends the active job. With no such queue it clears B. If the destination is only in the queue it removes that entry.

**Exceptions and recovery**  The condition reacts to zero space rather than a merely undersized allocation. If real space stays at zero after claims vanish, the forced pawn receives no positive allocation.

**Evidence**  `JobDriver_HaulToContainer.TryMakePreToilReservations, JobDriver_HaulToContainer.UpdateTracker, EnrouteUtility.GetSpaceRemainingWithEnroute, EnrouteManager.InterruptEnroutePawns, ThingCountTracker.InterruptEnroutePawns`

[Trace in browser](../Web/chains.html#83.04) · [JobDriver_HaulToContainer.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_HaulToContainer.TryMakePreToilReservations) · [JobDriver_HaulToContainer.UpdateTracker](../Web/index.html#lookup=JobDriver_HaulToContainer.UpdateTracker) · [EnrouteUtility.GetSpaceRemainingWithEnroute](../Web/index.html#lookup=EnrouteUtility.GetSpaceRemainingWithEnroute) · [EnrouteManager.InterruptEnroutePawns](../Web/index.html#lookup=EnrouteManager.InterruptEnroutePawns) · [ThingCountTracker.InterruptEnroutePawns](../Web/index.html#lookup=ThingCountTracker.InterruptEnroutePawns)

[[RW 04 - Hauling and storage#04.07|Related investigation 04.07 · Fill destination during travel]]

## 83.05

- [x] **What happens to a whole food unit that contains more nutrition than a biosculpter pod still needs?**

1. A powered pod is loading nutrition and a pawn finds reservable reachable food permitted by the pod's filter.
2. The work giver divides the remaining nutrition by nutrition per unit and rounds up, using a ThingCount bounded by the source stack and the haul job's own capacity.
3. After a successful transfer the component's haul callback liquefies positive-nutrition non-pawn contents and destroys those food items. Nutrition is capped at 5, so an overshooting fraction from the last unit is lost.

**Exceptions and recovery**  Under normal automation the work giver also requires auto-load. A manual force can bypass auto-load, but still requires power and the correct loading state. Cancelled loading is also checked by the driver.

**Evidence**  `WorkGiver_HaulToBiosculpterPod.HasJobOnThing, WorkGiver_HaulToBiosculpterPod.FindNutrition, WorkGiver_HaulToBiosculpterPod.JobOnThing, Toils_Haul.DepositHauledThingInContainer, CompBiosculpterPod.Notify_HauledTo, CompBiosculpterPod.LiquifyNutrition, JobDriver_HaulToContainer.MakeNewToils, Ideology/Defs/ThingDefs_Buildings/Buildings_Ideo.xml`

[Trace in browser](../Web/chains.html#83.05) · [WorkGiver_HaulToBiosculpterPod.HasJobOnThing](../Web/index.html#lookup=WorkGiver_HaulToBiosculpterPod.HasJobOnThing) · [WorkGiver_HaulToBiosculpterPod.FindNutrition](../Web/index.html#lookup=WorkGiver_HaulToBiosculpterPod.FindNutrition) · [WorkGiver_HaulToBiosculpterPod.JobOnThing](../Web/index.html#lookup=WorkGiver_HaulToBiosculpterPod.JobOnThing) · [Toils_Haul.DepositHauledThingInContainer](../Web/index.html#lookup=Toils_Haul.DepositHauledThingInContainer) · [CompBiosculpterPod.Notify_HauledTo](../Web/index.html#lookup=CompBiosculpterPod.Notify_HauledTo) · [CompBiosculpterPod.LiquifyNutrition](../Web/index.html#lookup=CompBiosculpterPod.LiquifyNutrition) · [JobDriver_HaulToContainer.MakeNewToils](../Web/index.html#lookup=JobDriver_HaulToContainer.MakeNewToils)

[[RW 10 - Injury and medicine#10.08|Related investigation 10.08 · Trace chronic conditions, aging, scars and prosthetic tradeoffs]]

## 83.06

- [x] **Can gear that pawns are barred from taking still count toward a production target?**

1. An outfit stand holds a matching product and the player disables removal.
2. SetAllowHauling flips the IHaulSource gate and recalculates its haulable contents. Bill ingredient discovery explicitly skips disabled haul sources.
3. The unrestricted general item-count branch still visits registered haul-source contents and applies its product filters. It can count qualifying gear in the disabled stand toward the target while ingredient search rejects that source.

**Exceptions and recovery**  An explicit Count in selection instead enumerates that ISlotGroup's HeldThings. The unconstrained CountAsResource fast path is separate from the general gear-count branch.

**Evidence**  `Building_OutfitStand.GetGizmos, Building_OutfitStand.SetAllowHauling, ListerHaulables.RecalculateAllInHaulSource, ListerHaulables.ShouldBeHaulable, WorkGiver_DoBill.TryFindBestIngredientsHelper, Bill_Production.GetIncludeSlotGroup, RecipeWorkerCounter.CountProducts`

[Trace in browser](../Web/chains.html#83.06) · [Building_OutfitStand.GetGizmos](../Web/index.html#lookup=Building_OutfitStand.GetGizmos) · [Building_OutfitStand.SetAllowHauling](../Web/index.html#lookup=Building_OutfitStand.SetAllowHauling) · [ListerHaulables.RecalculateAllInHaulSource](../Web/index.html#lookup=ListerHaulables.RecalculateAllInHaulSource) · [ListerHaulables.ShouldBeHaulable](../Web/index.html#lookup=ListerHaulables.ShouldBeHaulable) · [WorkGiver_DoBill.TryFindBestIngredientsHelper](../Web/index.html#lookup=WorkGiver_DoBill.TryFindBestIngredientsHelper) · [Bill_Production.GetIncludeSlotGroup](../Web/index.html#lookup=Bill_Production.GetIncludeSlotGroup) · [RecipeWorkerCounter.CountProducts](../Web/index.html#lookup=RecipeWorkerCounter.CountProducts)

[[RW 05 - Bills and production#05.05|Related investigation 05.05 · Verify do-until counts across equipped, reserved and damaged items]]

## 83.07

- [x] **Can two recipe requirements allocate from one physical stack without sending two pickups for that stack?**

1. A non-mixing recipe has multiple ingredient requirements that can both use units from the same stack.
2. For each candidate stack the picker subtracts the amount already chosen for that exact Thing. If it takes more, ThingCountUtility.AddToList updates the existing entry rather than adding a duplicate target.
3. TryStartNewDoBillJob builds one queued target and count per resulting ThingCount. For a ten-item stack and fitting four- and five-item requirements that share its def, that source can contribute one queue entry for nine.

**Exceptions and recovery**  If the remaining per-stack quantities cannot satisfy a requirement, the helper reports it missing or fails. The ignoreIngredientCountTakeEntireStacks recipe flag instead takes the remaining units of the first matched stack and returns early.

**Evidence**  `WorkGiver_DoBill.TryFindBestIngredientsInSet_NoMixHelper, ThingCountUtility.CountOf, ThingCountUtility.AddToList, ThingCount.WithCount, WorkGiver_DoBill.TryStartNewDoBillJob`

[Trace in browser](../Web/chains.html#83.07) · [WorkGiver_DoBill.TryFindBestIngredientsInSet_NoMixHelper](../Web/index.html#lookup=WorkGiver_DoBill.TryFindBestIngredientsInSet_NoMixHelper) · [ThingCountUtility.CountOf](../Web/index.html#lookup=ThingCountUtility.CountOf) · [ThingCountUtility.AddToList](../Web/index.html#lookup=ThingCountUtility.AddToList) · [ThingCount.WithCount](../Web/assembly.html#0600365D) · [WorkGiver_DoBill.TryStartNewDoBillJob](../Web/index.html#lookup=WorkGiver_DoBill.TryStartNewDoBillJob)

[[RW 05 - Bills and production#05.02|Related investigation 05.02 · Resolve mixed ingredients and substitutions]]

## 83.08

- [x] **Why does cancelling a gestator bill return materials during gathering but destroy an unreleased finished mech?**

1. The player deletes the active bill on a mech gestator, before or after formation.
2. BillStack.Delete notifies the table. Earlier deliveries are held in the table and play insertion feedback. On completion the gestator clears that material container, puts the generated pawn inside it, reports completion and produces waste.
3. Deletion ejects through the gestator override. It destroys held pawns before the base method drops anything remaining at the interaction cell and resets the bill. The active bill reference is then cleared.

**Exceptions and recovery**  Deleting an inactive bill does not eject this table's active contents. A formed pawn still inside is subject to destruction, while materials already consumed at formation cannot be returned through the ejection routine.

**Evidence**  `BillStack.Delete, Building_WorkTableAutonomous.Notify_BillDeleted, Building_WorkTableAutonomous.EjectContents, Building_MechGestator.Notify_HauledTo, Building_MechGestator.Notify_FormingCompleted, Building_MechGestator.EjectContents, Bill_Mech.Reset`

[Trace in browser](../Web/chains.html#83.08) · [BillStack.Delete](../Web/index.html#lookup=BillStack.Delete) · [Building_WorkTableAutonomous.Notify_BillDeleted](../Web/index.html#lookup=Building_WorkTableAutonomous.Notify_BillDeleted) · [Building_WorkTableAutonomous.EjectContents](../Web/index.html#lookup=Building_WorkTableAutonomous.EjectContents) · [Building_MechGestator.Notify_HauledTo](../Web/index.html#lookup=Building_MechGestator.Notify_HauledTo) · [Building_MechGestator.Notify_FormingCompleted](../Web/index.html#lookup=Building_MechGestator.Notify_FormingCompleted) · [Building_MechGestator.EjectContents](../Web/index.html#lookup=Building_MechGestator.EjectContents) · [Bill_Mech.Reset](../Web/index.html#lookup=Bill_Mech.Reset)

[[RW 31 - Biotech mechs and waste#31.03|Related investigation 31.03 · Run gestation, interruption, resurrection and repair]]

