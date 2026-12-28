# Job failure conditions

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 71 - Job failure conditions#71.01|71.01 · What prevents a relic container from being opened when another pawn starts interacting with it?]]
- [[RW 71 - Job failure conditions#71.02|71.02 · Can a disabled mech still be delivered to a charger after it despawns into a colonist's carry slot?]]
- [[RW 71 - Job failure conditions#71.03|71.03 · Why can a wastepack loading job succeed with empty space still in the atomizer?]]
- [[RW 71 - Job failure conditions#71.04|71.04 · Does an ordinary item use continue if the user is moved off its interaction cell during warmup?]]
- [[RW 71 - Job failure conditions#71.05|71.05 · What happens to animals already on ropes when a pen marker goes away during delivery?]]
- [[RW 71 - Job failure conditions#71.06|71.06 · When is a carried book dropped rather than returned to storage after reading?]]

## 71.01

- [x] **What prevents a relic container from being opened when another pawn starts interacting with it?**

1. ExtractToInventory targets a container as A and its selected contents as B. The pawn must claim the container through the normal reservation system.
2. The walk uses InteractionCell for a container with one and Touch otherwise. It also checks the separate physical interaction reservation manager. Upon entering the 300-tick opening toil, the pre-init callback sends StartedExtractingFromContainer to the contents' quest tags.
3. On completion the container attempts to drop all its contents near the actor. The inventory toil then attempts to take the selected B stack, limited by count and by encumbrance when requested.

**Exceptions and recovery**  Both targets are checked globally for destruction. A must remain spawned on this map during the walk and wait. The extra physical interaction and forbidden checks are attached to the walk only, so an opening that has already started can continue after either state changes. The initial quest signal is sent before the contents are delivered.

**Evidence**  `JobDriver_ExtractToInventory.TryMakePreToilReservations, JobDriver_ExtractToInventory.MakeNewToils, ToilFailConditions.FailOnSomeonePhysicallyInteracting, ToilFailConditions.DespawnedOrNull, Toils_General.WaitWhileExtractingContents, Toils_Haul.TakeToInventory, JobDriver.CheckCurrentToilEndOrFail`

[Trace in browser](../Web/chains.html#71.01) · [JobDriver_ExtractToInventory.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_ExtractToInventory.TryMakePreToilReservations) · [JobDriver_ExtractToInventory.MakeNewToils](../Web/index.html#lookup=JobDriver_ExtractToInventory.MakeNewToils) · [ToilFailConditions.FailOnSomeonePhysicallyInteracting](../Web/index.html#lookup=ToilFailConditions.FailOnSomeonePhysicallyInteracting) · [ToilFailConditions.DespawnedOrNull](../Web/index.html#lookup=ToilFailConditions.DespawnedOrNull) · [Toils_General.WaitWhileExtractingContents](../Web/index.html#lookup=Toils_General.WaitWhileExtractingContents) · [Toils_Haul.TakeToInventory](../Web/index.html#lookup=Toils_Haul.TakeToInventory) · [JobDriver.CheckCurrentToilEndOrFail](../Web/index.html#lookup=JobDriver.CheckCurrentToilEndOrFail)

[[RW 29 - Ideology#29.06|Related investigation 29.06 · Follow relic clues, recovery and installation]]

## 71.02

- [x] **Can a disabled mech still be delivered to a charger after it despawns into a colonist's carry slot?**

1. The Biotech work giver considers a spawned colony mech that is downed or in low-energy self-shutdown when it has an energy need. It excludes the commanded self-shutdown mode in that branch and finds a charger.
2. The job records the mech, charger and charger interaction cell. It reserves both objects, approaches the mech with a physical interaction guard, and then carries and places it at the chosen cell.
3. The mech's global check is destruction/null only, so normal carrying despawn does not abort the job. On placement the hauler releases its charger reservation and starts MechCharge on the mech.

**Exceptions and recovery**  A missing or forbidden charger can stop the haul before the handoff, subject to the normal ignoreForbidden flag. Job cleanup releases reservations and drops anything still carried if the job definition does not keep it. MechCharge separately checks that the charger can currently charge this mech.

**Evidence**  `WorkGiver_HaulMechToCharger.HasJobOnThing, WorkGiver_HaulMechToCharger.JobOnThing, JobDriver_HaulMechToCharger.TryMakePreToilReservations, JobDriver_HaulMechToCharger.MakeNewToils, ToilFailConditions.FailOnDestroyedOrNull, ToilFailConditions.FailOnDespawnedNullOrForbidden, Pawn_JobTracker.CleanupCurrentJob, JobDriver_MechCharge.MakeNewToils`

[Trace in browser](../Web/chains.html#71.02) · [WorkGiver_HaulMechToCharger.HasJobOnThing](../Web/index.html#lookup=WorkGiver_HaulMechToCharger.HasJobOnThing) · [WorkGiver_HaulMechToCharger.JobOnThing](../Web/index.html#lookup=WorkGiver_HaulMechToCharger.JobOnThing) · [JobDriver_HaulMechToCharger.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_HaulMechToCharger.TryMakePreToilReservations) · [JobDriver_HaulMechToCharger.MakeNewToils](../Web/index.html#lookup=JobDriver_HaulMechToCharger.MakeNewToils) · [ToilFailConditions.FailOnDestroyedOrNull](../Web/index.html#lookup=ToilFailConditions.FailOnDestroyedOrNull) · [ToilFailConditions.FailOnDespawnedNullOrForbidden](../Web/index.html#lookup=ToilFailConditions.FailOnDespawnedNullOrForbidden) · [Pawn_JobTracker.CleanupCurrentJob](../Web/index.html#lookup=Pawn_JobTracker.CleanupCurrentJob) · [JobDriver_MechCharge.MakeNewToils](../Web/index.html#lookup=JobDriver_MechCharge.MakeNewToils)

[[RW 31 - Biotech mechs and waste#31.04|Related investigation 31.04 · Measure energy drain, charger choice and waste per cycle]]

## 71.03

- [x] **Why can a wastepack loading job succeed with empty space still in the atomizer?**

1. Automatic selection requires autoload on and fill at or below one half. A full atomizer is rejected even for forced work. Job creation fills its queue with candidate wastepack stacks up to the space required.
2. Each cycle removes missing, despawned or forbidden queued things, checks whether the remaining queue is empty, then extracts, reserves and collects the next stack before depositing and looping.
3. An empty queue ends the job as Succeeded without testing whether storage is full. A separate global condition also succeeds once the atomizer has no space left.

**Exceptions and recovery**  A missing or forbidden destination fails through the global guard. The queue cleanup checks the wastepack's own forbidden state directly, so it can discard listed stacks even though a forced job bypasses FailOnForbidden. A physical-interaction conflict after extraction can abort the current job instead of skipping that stack.

**Evidence**  `WorkGiver_HaulToAtomizer.HasJobOnThing, WorkGiver_HaulToAtomizer.JobOnThing, JobDriver_HaulToAtomizer.MakeNewToils, Toils_JobTransforms.ClearDespawnedNullOrForbiddenQueuedTargets, Toils_JobTransforms.SucceedOnNoTargetInQueue, ToilFailConditions.EndOnNoTargetInQueue, ToilFailConditions.FailOnSomeonePhysicallyInteracting, Pawn_JobTracker.StartJob`

[Trace in browser](../Web/chains.html#71.03) · [WorkGiver_HaulToAtomizer.HasJobOnThing](../Web/index.html#lookup=WorkGiver_HaulToAtomizer.HasJobOnThing) · [WorkGiver_HaulToAtomizer.JobOnThing](../Web/index.html#lookup=WorkGiver_HaulToAtomizer.JobOnThing) · [JobDriver_HaulToAtomizer.MakeNewToils](../Web/index.html#lookup=JobDriver_HaulToAtomizer.MakeNewToils) · [Toils_JobTransforms.ClearDespawnedNullOrForbiddenQueuedTargets](../Web/index.html#lookup=Toils_JobTransforms.ClearDespawnedNullOrForbiddenQueuedTargets) · [Toils_JobTransforms.SucceedOnNoTargetInQueue](../Web/index.html#lookup=Toils_JobTransforms.SucceedOnNoTargetInQueue) · [ToilFailConditions.EndOnNoTargetInQueue](../Web/index.html#lookup=ToilFailConditions.EndOnNoTargetInQueue) · [ToilFailConditions.FailOnSomeonePhysicallyInteracting](../Web/index.html#lookup=ToilFailConditions.FailOnSomeonePhysicallyInteracting) · [Pawn_JobTracker.StartJob](../Web/index.html#lookup=Pawn_JobTracker.StartJob)

[[RW 31 - Biotech mechs and waste#31.05|Related investigation 31.05 · Trace pollution spread, cleanup, freezing and disposal]]

## 71.04

- [x] **Does an ordinary item use continue if the user is moved off its interaction cell during warmup?**

1. The use job reserves the item and any valid extra target and reads the warmup length from CompUsable. The driver checks ongoing manipulation and ability to use the item.
2. The pawn approaches the item, then a progress-bar wait calls preparation hooks. That wait checks current immediate reach to the item in InteractionCell or Touch mode, depending on its definition.
3. If the wait completes, the next toil calls CompUsable.UsedBy. It rechecks usability and invokes use effects in descending priority, catching and logging an exception from each effect.

**Exceptions and recovery**  Losing immediate contact makes the wait Incompletable before the effect toil. If an extra target is supplied it must remain spawned, and a nonDownedPawnOnly component adds destruction and downing checks. Immediate reach during the wait is checked against the item, apart from those separate extra-target guards.

**Evidence**  `JobDriver_UseItem.Notify_Starting, JobDriver_UseItem.TryMakePreToilReservations, JobDriver_UseItem.MakeNewToils, JobDriver_UseItem.PrepareToUse, JobDriver_UseItem.Use, ToilFailConditions.FailOnCannotTouch, ToilFailConditions.FailOnDespawnedOrNull, ToilFailConditions.FailOnDowned, CompUsable.UsedBy`

[Trace in browser](../Web/chains.html#71.04) · [JobDriver_UseItem.Notify_Starting](../Web/index.html#lookup=JobDriver_UseItem.Notify_Starting) · [JobDriver_UseItem.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_UseItem.TryMakePreToilReservations) · [JobDriver_UseItem.MakeNewToils](../Web/index.html#lookup=JobDriver_UseItem.MakeNewToils) · [JobDriver_UseItem.PrepareToUse](../Web/index.html#lookup=JobDriver_UseItem.PrepareToUse) · [JobDriver_UseItem.Use](../Web/index.html#lookup=JobDriver_UseItem.Use) · [ToilFailConditions.FailOnCannotTouch](../Web/index.html#lookup=ToilFailConditions.FailOnCannotTouch) · [ToilFailConditions.FailOnDespawnedOrNull](../Web/index.html#lookup=ToilFailConditions.FailOnDespawnedOrNull) · [ToilFailConditions.FailOnDowned](../Web/index.html#lookup=ToilFailConditions.FailOnDowned) · [CompUsable.UsedBy](../Web/index.html#lookup=CompUsable.UsedBy)

[[RW 02 - Reservations and races#02.03|Related investigation 02.03 · Test simultaneous use of beds, workstations and interaction cells]]

## 71.05

- [x] **What happens to animals already on ropes when a pen marker goes away during delivery?**

1. A pen roping job targets the marker as C and an animal as A. The marker's despawn and forbidden conditions are global, while each current rope attachment target is checked during approach and attachment.
2. While moving to the destination the leader periodically processes arrivals. In an enclosed pen an animal counts as arrived when its region is connected inside that pen. An unenclosed marker accepts any ropee when the arrival check runs.
3. Arrived animals are detached individually and their active FollowRoper job is interrupted. A finish action on the leader drops any remaining ropes at job end, including when the marker is gone.

**Exceptions and recovery**  The walk-to-destination toil fails if the leader has no ropes. At the destination, the wait processes the rope list in 60-tick waits and only loops while some are still attached. If the approach cell at the animal becomes unsuitable, the approach toil repaths to a replacement or ends Incompletable.

**Evidence**  `JobDriver_RopeToPen.MakeNewToils, JobDriver_RopeToPen.HasRopeeArrived, JobDriver_RopeToDestination.MakeNewToils, JobDriver_RopeToDestination.ProcessRopeesThatHaveArrived, Toils_Rope.GotoRopeAttachmentInteractionCell, Toils_Rope.RopePawn, ToilFailConditions.FailOnDespawnedNullOrForbidden`

[Trace in browser](../Web/chains.html#71.05) · [JobDriver_RopeToPen.MakeNewToils](../Web/index.html#lookup=JobDriver_RopeToPen.MakeNewToils) · [JobDriver_RopeToPen.HasRopeeArrived](../Web/index.html#lookup=JobDriver_RopeToPen.HasRopeeArrived) · [JobDriver_RopeToDestination.MakeNewToils](../Web/index.html#lookup=JobDriver_RopeToDestination.MakeNewToils) · [JobDriver_RopeToDestination.ProcessRopeesThatHaveArrived](../Web/index.html#lookup=JobDriver_RopeToDestination.ProcessRopeesThatHaveArrived) · [Toils_Rope.GotoRopeAttachmentInteractionCell](../Web/index.html#lookup=Toils_Rope.GotoRopeAttachmentInteractionCell) · [Toils_Rope.RopePawn](../Web/index.html#lookup=Toils_Rope.RopePawn) · [ToilFailConditions.FailOnDespawnedNullOrForbidden](../Web/index.html#lookup=ToilFailConditions.FailOnDespawnedNullOrForbidden)

[[RW 17 - Animal husbandry#17.01|Related investigation 17.01 · Test pen assignment, gates, ropes and escape]]

## 71.06

- [x] **When is a carried book dropped rather than returned to storage after reading?**

1. The reading job reserves one copy. Its start records whether the book begins in inventory or in the hands, so it can skip or choose the matching pickup route.
2. The reading wait uses destruction/null/forbidden rather than a spawned-object requirement. The forbidden helper skips the target cell check for a carry/inventory holder and still checks the thing's own forbidden status unless the job bypasses the guard.
3. The wait opens the book and grants reading effects at intervals. Its finish closes the book and records the reading tale. A still-carried book is offered to a haul-to-storage finalizer after success.

**Exceptions and recovery**  If a running reader is interrupted or fails and still holds the book, the finalizer tries to drop it directly at the reader's cell. Separately, CanReadBook becoming false ends the reading wait as InterruptForced. Neither the finalizer nor the tale requires that a valid stockpile is found.

**Evidence**  `JobDriver_Reading.Notify_Starting, JobDriver_Reading.MakeNewToils, JobDriver_Reading.PrepareToReadBook, JobDriver_Reading.ReadBook, ToilFailConditions.FailOnDestroyedNullOrForbidden, ToilFailConditions.FailOnForbidden, Pawn_JobTracker.EndCurrentJob`

[Trace in browser](../Web/chains.html#71.06) · [JobDriver_Reading.Notify_Starting](../Web/index.html#lookup=JobDriver_Reading.Notify_Starting) · [JobDriver_Reading.MakeNewToils](../Web/index.html#lookup=JobDriver_Reading.MakeNewToils) · [JobDriver_Reading.PrepareToReadBook](../Web/index.html#lookup=JobDriver_Reading.PrepareToReadBook) · [JobDriver_Reading.ReadBook](../Web/index.html#lookup=JobDriver_Reading.ReadBook) · [ToilFailConditions.FailOnDestroyedNullOrForbidden](../Web/index.html#lookup=ToilFailConditions.FailOnDestroyedNullOrForbidden) · [ToilFailConditions.FailOnForbidden](../Web/index.html#lookup=ToilFailConditions.FailOnForbidden) · [Pawn_JobTracker.EndCurrentJob](../Web/index.html#lookup=Pawn_JobTracker.EndCurrentJob)

[[RW 13 - Pawn generation and advancement#13.05|Related investigation 13.05 · Test books, learning jobs and research bonuses]]

