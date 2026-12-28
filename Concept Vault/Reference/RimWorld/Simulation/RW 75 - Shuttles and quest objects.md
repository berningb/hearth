# Shuttles and quest objects

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 75 - Shuttles and quest objects#75.01|75.01 · How do two loaders avoid claiming the same shipment twice?]]
- [[RW 75 - Shuttles and quest objects#75.02|75.02 · What changes when cargo merges into an existing stack inside a pod?]]
- [[RW 75 - Shuttles and quest objects#75.03|75.03 · What state does Cancel Loading clear across a pod group?]]
- [[RW 75 - Shuttles and quest objects#75.04|75.04 · Can a shuttle refuse a passenger while seats look empty?]]
- [[RW 75 - Shuttles and quest objects#75.05|75.05 · Why can a passenger leave a stationary shuttle without a launch?]]
- [[RW 75 - Shuttles and quest objects#75.06|75.06 · Can a launch report both extra colonists and satisfied requirements?]]
- [[RW 75 - Shuttles and quest objects#75.07|75.07 · How can a pawn finish a terminal objective before its work step ends?]]
- [[RW 75 - Shuttles and quest objects#75.08|75.08 · What survives an interrupted ancient-door interaction?]]

## 75.01

- [x] **How do two loaders avoid claiming the same shipment twice?**

1. A pawn with manipulation can reach a transporter that still needs cargo. The loader looks through other spawned pawns actively hauling to this exact container.
2. For each matching transfer entry it totals the other drivers’ initial counts. Only entries with positive remaining demand contribute objects to the pickup search. Eligible ground items must be reservable, allowed and fit the carrier.
3. Starting an ordinary untargeted job repeats the selection and stores the smaller of residual demand and stack size as its initial count. Subsequent workers see that planned quantity before delivery.

**Exceptions and recovery**  Demand accounting and reservation are separate. If no ordinary stack works, the search can return a qualifying spawned pawn, including a downed colonist, subject to reach, reservation and unloading checks. A preselected target follows a different count path.

**Evidence**  `LoadTransportersJobUtility.HasJobOnTransporter, LoadTransportersJobUtility.FindThingToLoad, LoadTransportersJobUtility.JobOnTransporter, JobDriver_HaulToTransporter.Notify_Starting`

[Trace in browser](../Web/chains.html#75.01) · [LoadTransportersJobUtility.HasJobOnTransporter](../Web/index.html#lookup=LoadTransportersJobUtility.HasJobOnTransporter) · [LoadTransportersJobUtility.FindThingToLoad](../Web/index.html#lookup=LoadTransportersJobUtility.FindThingToLoad) · [LoadTransportersJobUtility.JobOnTransporter](../Web/index.html#lookup=LoadTransportersJobUtility.JobOnTransporter) · [JobDriver_HaulToTransporter.Notify_Starting](../Web/index.html#lookup=JobDriver_HaulToTransporter.Notify_Starting)

[[RW 23 - Caravans and travel#23.08|Related investigation 23.08 · Test pods, launch range, delivery and return options]]

## 75.02

- [x] **What changes when cargo merges into an existing stack inside a pod?**

1. The receiving container reports a new object or an addition merged with something already aboard.
2. A normal addition submits its stack size. A merge submits only the newly merged count. The transporter looks for a matching transfer entry and subtracts at most its outstanding amount.
3. When the transfer count reaches zero the entry goes away. Group completion feedback also checks other transporters and a shuttle’s separate required-contents condition.

**Exceptions and recovery**  A removal dirties the mass calculation and can play a pawn exit sound. This notification alone does not reconstruct the old demand line. An unmatched addition cannot decrement a different line.

**Evidence**  `CompTransporter.Notify_ThingAdded, CompTransporter.Notify_ThingAddedAndMergedWith, CompTransporter.SubtractFromToLoadList, CompTransporter.Notify_ThingRemoved`

[Trace in browser](../Web/chains.html#75.02) · [CompTransporter.Notify_ThingAdded](../Web/index.html#lookup=CompTransporter.Notify_ThingAdded) · [CompTransporter.Notify_ThingAddedAndMergedWith](../Web/index.html#lookup=CompTransporter.Notify_ThingAddedAndMergedWith) · [CompTransporter.SubtractFromToLoadList](../Web/index.html#lookup=CompTransporter.SubtractFromToLoadList) · [CompTransporter.Notify_ThingRemoved](../Web/index.html#lookup=CompTransporter.Notify_ThingRemoved)

[[RW 23 - Caravans and travel#23.08|Related investigation 23.08 · Test pods, launch range, delivery and return options]]

## 75.03

- [x] **What state does Cancel Loading clear across a pod group?**

1. For a shuttle with a parent ship, the no-argument cancellation first requests an unload ship job that delays current work. The map overload then checks the loading state.
2. It tries to remove the loading lord and locates transporters with the same group. Each runs its cleanup, followed by cleanup on the initiating component.
3. Cleanup resets the group ID to minus one, attempts a nearby drop of contents, clears the remaining manifest and shuttle loading state, resets the capacity notification and dirties mass.

**Exceptions and recovery**  An inactive load returns false. A missing group can fail after lord removal. The drop is a placement attempt. The cleanup does not prove that every object found a legal cell.

**Evidence**  `CompTransporter.CancelLoad, CompTransporter.TryRemoveLord, CompTransporter.TransportersInGroup, CompTransporter.CleanUpLoadingVars`

[Trace in browser](../Web/chains.html#75.03) · [CompTransporter.CancelLoad](../Web/index.html#lookup=CompTransporter.CancelLoad) · [CompTransporter.TryRemoveLord](../Web/index.html#lookup=CompTransporter.TryRemoveLord) · [CompTransporter.TransportersInGroup](../Web/index.html#lookup=CompTransporter.TransportersInGroup) · [CompTransporter.CleanUpLoadingVars](../Web/index.html#lookup=CompTransporter.CleanUpLoadingVars)

[[RW 23 - Caravans and travel#23.08|Related investigation 23.08 · Test pods, launch range, delivery and return options]]

## 75.04

- [x] **Can a shuttle refuse a passenger while seats look empty?**

1. The boarding menu asks whether the selected pawn is allowed now. Basic eligibility and the current colonist limit are evaluated separately.
2. When a limit exists, the component counts other colonists already aboard and matching active and queued entry jobs for this shuttle on other pawns with a live driver.
3. The check succeeds only when that tally is below the cap. An order from a pawn still walking can therefore consume capacity in the menu’s calculation.

**Exceptions and recovery**  The selected pawn is excluded from the competing jobs. Minus one means no cap for this check, after eligibility passes. A required passenger can pass basic eligibility yet still encounter this second check.

**Evidence**  `CompShuttle.CompFloatMenuOptions, CompShuttle.IsAllowed, CompShuttle.IsAllowedNow`

[Trace in browser](../Web/chains.html#75.04) · [CompShuttle.CompFloatMenuOptions](../Web/index.html#lookup=CompShuttle.CompFloatMenuOptions) · [CompShuttle.IsAllowed](../Web/index.html#lookup=CompShuttle.IsAllowed) · [CompShuttle.IsAllowedNow](../Web/index.html#lookup=CompShuttle.IsAllowedNow)

[[RW 33 - Odyssey#33.07|Related investigation 33.07 · Trace orbital sites, shuttles and return routes]]

## 75.05

- [x] **Why can a passenger leave a stationary shuttle without a launch?**

1. A spawned shuttle periodically checks its occupants. The autoload check and the long-stay check use separate 120- and 600-tick hash intervals.
2. The latter checks for a positive despawn timestamp more than 60,000 ticks in the past. Qualifying contained pawns go through the ship unloading helper.
3. The pawn’s lord, if present at notification time, is told of a voluntary departure. Player shuttles with colonists aboard and no active or ready loading session can separately initiate loading.

**Exceptions and recovery**  The comparison is strictly greater than 60,000 and sampled periodically. It is not a timer that fires exactly one day after boarding. An unspawned shuttle skips this tick logic.

**Evidence**  `CompShuttle.CompTick, CompShuttle.CheckAutoload, ShipJob_Unload.UnloadThingFromShuttle, TransporterUtility.InitiateLoading`

[Trace in browser](../Web/chains.html#75.05) · [CompShuttle.CompTick](../Web/index.html#lookup=CompShuttle.CompTick) · [CompShuttle.CheckAutoload](../Web/index.html#lookup=CompShuttle.CheckAutoload) · [ShipJob_Unload.UnloadThingFromShuttle](../Web/index.html#lookup=ShipJob_Unload.UnloadThingFromShuttle) · [TransporterUtility.InitiateLoading](../Web/index.html#lookup=TransporterUtility.InitiateLoading)

[[RW 33 - Odyssey#33.07|Related investigation 33.07 · Trace orbital sites, shuttles and return routes]]

## 75.06

- [x] **Can a launch report both extra colonists and satisfied requirements?**

1. When launch signals are sent, the component traverses every transporter in its group. It collects contained colonists outside the required-pawn list.
2. If any qualify it sends SentWithExtraColonists to each transporter’s quest tags with the collected list.
3. It then independently chooses SentSatisfied or SentUnsatisfied from the requirements check and sends that signal with each transporter’s own contents. A quest can therefore receive both the extra-passenger and satisfied events.

**Exceptions and recovery**  No extra passengers skips only the first event. The quest must actually listen for the corresponding signal to produce an outcome. Merely issuing an enter order is insufficient.

**Evidence**  `CompShuttle.SendLaunchedSignals, CompShuttle.AllRequiredThingsLoaded, QuestUtility.SendQuestTargetSignals`

[Trace in browser](../Web/chains.html#75.06) · [CompShuttle.SendLaunchedSignals](../Web/index.html#lookup=CompShuttle.SendLaunchedSignals) · [CompShuttle.get_AllRequiredThingsLoaded](../Web/index.html#lookup=CompShuttle.get_AllRequiredThingsLoaded) · [QuestUtility.SendQuestTargetSignals](../Web/index.html#lookup=QuestUtility.SendQuestTargetSignals)

[[RW 26 - Quest lifecycle#26.02|Related investigation 26.02 · Follow slate inputs, references, signals and delayed parts]]

## 75.07

- [x] **How can a pawn finish a terminal objective before its work step ends?**

1. The in-game terminal job reserves its target, checks Intellectual eligibility and walks to its interaction cell or nearest touch position.
2. Each working tick applies the pawn’s HackingSpeed to progress and teaches Intellectual. Crossing the defense threshold immediately runs the component’s completion handler.
3. The component marks completion, sends configured and quest signals, broadcasts Hacked and can offer a follow-on quest if its map-based slate passes CanRun. The work step separately checks the completed state to stop further progress.

**Exceptions and recovery**  A guard prevents a second completion. If the very first increment finishes the object, the completion call precedes the first-use HackingStarted signal in this method. The completion signal alone does not guarantee a valid follow-on quest.

**Evidence**  `JobDriver_Hack.TryMakePreToilReservations, JobDriver_Hack.MakeNewToils, CompHackable.Hack, CompHackable.ProcessHacked`

[Trace in browser](../Web/chains.html#75.07) · [JobDriver_Hack.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_Hack.TryMakePreToilReservations) · [JobDriver_Hack.MakeNewToils](../Web/index.html#lookup=JobDriver_Hack.MakeNewToils) · [CompHackable.Hack](../Web/index.html#lookup=CompHackable.Hack) · [CompHackable.ProcessHacked](../Web/index.html#lookup=CompHackable.ProcessHacked)

[[RW 26 - Quest lifecycle#26.02|Related investigation 26.02 · Follow slate inputs, references, signals and delayed parts]]

## 75.08

- [x] **What survives an interrupted ancient-door interaction?**

1. An unfinished game object supports lockout and the pawn has advanced more than 3,000 progress beyond the last lockout marker. Only then can the additional random check lock it.
2. A timed result records current progress and adds the chosen number of in-game hours times 2,500 to the current tick. A permanent result instead sets a separate flag. The locked state ends the worker’s active step.
3. The component keeps progress and lockout state for saving. Timed lockout expires through component ticking. A later successful door interaction can transfer the door to the worker’s faction and allow its ordinary opening check.

**Exceptions and recovery**  A temporary expiry alone does not mark the door completed. Permanent lockout does not use the timed exit. Losing contact or the required skill can also stop a worker independently of a lockout.

**Evidence**  `CompHackable.Hack, CompHackable.LockOut, CompHackable.CompTick, CompHackable.PostExposeData, JobDriver_Hack.MakeNewToils, Building_HackableDoor.OnHacked, Building_HackableDoor.PawnCanOpen`

[Trace in browser](../Web/chains.html#75.08) · [CompHackable.Hack](../Web/index.html#lookup=CompHackable.Hack) · [CompHackable.LockOut](../Web/index.html#lookup=CompHackable.LockOut) · [CompHackable.CompTick](../Web/index.html#lookup=CompHackable.CompTick) · [CompHackable.PostExposeData](../Web/index.html#lookup=CompHackable.PostExposeData) · [JobDriver_Hack.MakeNewToils](../Web/index.html#lookup=JobDriver_Hack.MakeNewToils) · [Building_HackableDoor.OnHacked](../Web/index.html#lookup=Building_HackableDoor.OnHacked) · [Building_HackableDoor.PawnCanOpen](../Web/index.html#lookup=Building_HackableDoor.PawnCanOpen)

[[RW 26 - Quest lifecycle#26.02|Related investigation 26.02 · Follow slate inputs, references, signals and delayed parts]]

