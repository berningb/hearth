# Travel and cargo decisions

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 79 - Travel and cargo decisions#79.01|79.01 · What happens to later waypoints when a forming caravan accepts a planned route?]]
- [[RW 79 - Travel and cargo decisions#79.02|79.02 · How does the world route planner keep multi-leg travel estimates consistent?]]
- [[RW 79 - Travel and cargo decisions#79.03|79.03 · What happens to replaced clothing and weapons when equipping caravan gear from the world tab?]]
- [[RW 79 - Travel and cargo decisions#79.04|79.04 · Where does dragged gear go when unequipped into caravan inventory?]]
- [[RW 79 - Travel and cargo decisions#79.05|79.05 · Why does removing one uncollected item from a forming caravan stop multiple haulers?]]
- [[RW 79 - Travel and cargo decisions#79.06|79.06 · Does removing a loaded item from a forming caravan drop it into the world or edit the manifest?]]
- [[RW 79 - Travel and cargo decisions#79.07|79.07 · Why does the transport loading window sometimes warn about movement even though the pods can hold the cargo?]]
- [[RW 79 - Travel and cargo decisions#79.08|79.08 · How does editing a loading group preserve or discard work already done?]]
- [[RW 79 - Travel and cargo decisions#79.09|79.09 · How are unassigned cargo counts spread across multiple transporters?]]
- [[RW 79 - Travel and cargo decisions#79.10|79.10 · Why can a cargo row show a mass threshold without blocking a larger selection?]]
- [[RW 79 - Travel and cargo decisions#79.11|79.11 · Why can a food row show a short spoilage estimate even if the freshest stacks will be loaded?]]
- [[RW 79 - Travel and cargo decisions#79.12|79.12 · Who comes along when a pawn casts Farskip from a map versus a world caravan?]]
- [[RW 79 - Travel and cargo decisions#79.13|79.13 · What does Farskip do differently when aimed at a loaded map or at an allied caravan?]]

## 79.01

- [x] **What happens to later waypoints when a forming caravan accepts a planned route?**

1. The formation dialog opens the planner with planned passengers and supplies, and the player builds a multi-leg route.
2. The planner snapshots CaravanInfo, removes the dialog from the stack and inserts a protected first waypoint at the map tile. Its accept callback passes waypoint index 1 to Notify_ChoseRoute and then stops the planner.
3. The formation dialog commits that first destination and chooses a map exit toward it. It dirties arrival and food estimates and can reselect travel supplies. Later legs are useful for planning estimates but are not committed as a sequence of travel orders.

**Exceptions and recovery**  Acceptance needs at least two waypoints. Stopping deletes temporary waypoints and releases path objects. A longer preview can therefore show a valid ETA while only the first leg becomes the caravan's destination.

**Evidence**  `WorldRoutePlanner.Start, WorldRoutePlanner.DoChooseRouteButton, WorldRoutePlanner.Stop, Dialog_FormCaravan.Notify_ChoseRoute, CaravanExitMapUtility.BestExitTileToGoTo`

[Trace in browser](../Web/chains.html#79.01) · [WorldRoutePlanner.Start](../Web/index.html#lookup=WorldRoutePlanner.Start) · [WorldRoutePlanner.DoChooseRouteButton](../Web/index.html#lookup=WorldRoutePlanner.DoChooseRouteButton) · [WorldRoutePlanner.Stop](../Web/index.html#lookup=WorldRoutePlanner.Stop) · [Dialog_FormCaravan.Notify_ChoseRoute](../Web/index.html#lookup=Dialog_FormCaravan.Notify_ChoseRoute) · [CaravanExitMapUtility.BestExitTileToGoTo](../Web/index.html#lookup=CaravanExitMapUtility.BestExitTileToGoTo)

[[RW 23 - Caravans and travel#23.03|Related investigation 23.03 · Compare carried mass, terrain, roads and seasonal travel]]

## 79.02

- [x] **How does the world route planner keep multi-leg travel estimates consistent?**

1. The player adds or removes a waypoint while looking at the world map.
2. Add rejects the wrong layer, impassable tiles, unreachable links and waypoints past 25. Remove rejects the protected first waypoint when applicable and deletes consecutive duplicates that result. Every accepted edit rebuilds path segments through the layer pather.
3. The ETA accumulates segment by segment, feeding each later segment the current absolute time plus travel time already accrued. It uses the formation snapshot, an existing caravan at the first waypoint, or the 3,464 ticks-per-move fallback.

**Exceptions and recovery**  A planner path is generated with a null caravan argument, while the time estimate uses caravan speed where available. This is an estimate generated under planner inputs rather than the live caravan's future route response.

**Evidence**  `WorldRoutePlanner.TryAddWaypoint, WorldRoutePlanner.TryRemoveWaypoint, WorldRoutePlanner.RecreatePaths, WorldRoutePlanner.CaravanTicksPerMove.get, CaravanArrivalTimeEstimator.EstimatedTicksToArrive`

[Trace in browser](../Web/chains.html#79.02) · [WorldRoutePlanner.TryAddWaypoint](../Web/index.html#lookup=WorldRoutePlanner.TryAddWaypoint) · [WorldRoutePlanner.TryRemoveWaypoint](../Web/index.html#lookup=WorldRoutePlanner.TryRemoveWaypoint) · [WorldRoutePlanner.RecreatePaths](../Web/index.html#lookup=WorldRoutePlanner.RecreatePaths) · [WorldRoutePlanner.get_CaravanTicksPerMove](../Web/index.html#lookup=WorldRoutePlanner.get_CaravanTicksPerMove) · [CaravanArrivalTimeEstimator.EstimatedTicksToArrive](../Web/index.html#lookup=CaravanArrivalTimeEstimator.EstimatedTicksToArrive)

[[RW 23 - Caravans and travel#23.03|Related investigation 23.03 · Compare carried mass, terrain, roads and seasonal travel]]

## 79.03

- [x] **What happens to replaced clothing and weapons when equipping caravan gear from the world tab?**

1. The user drags a carried item onto an intended caravan wearer.
2. The gear tab calls EquipmentUtility.CanEquip and applies weapon-specific prisoner, violence, shooting and manipulation checks. Clothing also checks body parts, locked source apparel and locked conflicting apparel.
3. It removes conflicting clothes or existing equipment, tries to put those objects in a caravan member's inventory, and equips a split-off item on the target. Apparel is flagged as forced for outfit control when available.

**Exceptions and recovery**  The weapon path can ask for persona confirmation before replacing gear. If it cannot find a recipient for removed gear, its fallback logs and destroys the removed object. Locked apparel normally prevents reaching that point.

**Evidence**  `WITab_Caravan_Gear.TryEquipDraggedItem, EquipmentUtility.CanEquip, EquipmentUtility.GetPersonaWeaponConfirmationText, Pawn_ApparelTracker.WouldReplaceLockedApparel, CaravanInventoryUtility.FindPawnToMoveInventoryTo, Pawn_EquipmentTracker.AddEquipment`

[Trace in browser](../Web/chains.html#79.03) · [WITab_Caravan_Gear.TryEquipDraggedItem](../Web/index.html#lookup=WITab_Caravan_Gear.TryEquipDraggedItem) · [EquipmentUtility.CanEquip](../Web/index.html#lookup=EquipmentUtility.CanEquip) · [EquipmentUtility.GetPersonaWeaponConfirmationText](../Web/index.html#lookup=EquipmentUtility.GetPersonaWeaponConfirmationText) · [Pawn_ApparelTracker.WouldReplaceLockedApparel](../Web/index.html#lookup=Pawn_ApparelTracker.WouldReplaceLockedApparel) · [CaravanInventoryUtility.FindPawnToMoveInventoryTo](../Web/index.html#lookup=CaravanInventoryUtility.FindPawnToMoveInventoryTo) · [Pawn_EquipmentTracker.AddEquipment](../Web/index.html#lookup=Pawn_EquipmentTracker.AddEquipment)

[[RW 23 - Caravans and travel#23.05|Related investigation 23.05 · Test splitting, merging, trading and returning]]

## 79.04

- [x] **Where does dragged gear go when unequipped into caravan inventory?**

1. The player drags a worn or equipped object into the caravan inventory pane.
2. The tab first invalidates destroyed objects and objects that are neither equipped or worn nor in the caravan inventories. A mouse release marks a pending drop. Moving to inventory checks whether clothing is locked, then finds a caravan recipient.
3. One unit is transferred from the old holder to the chosen pawn's inventory container. Recipient selection prefers eligible unencumbered members, then has increasingly broad fallback pools. The UI does not reserve a named person's inventory simply because the gear came from them.

**Exceptions and recovery**  Locked clothing is rejected and the drag is cleared. No eligible destination yields a warning and leaves the item in its old holder.

**Evidence**  `WITab_Caravan_Gear.CheckDraggedItemStillValid, WITab_Caravan_Gear.CheckDropDraggedItem, WITab_Caravan_Gear.MoveDraggedItemToInventory, CaravanInventoryUtility.FindPawnToMoveInventoryTo, ThingOwner.TryTransferToContainer`

[Trace in browser](../Web/chains.html#79.04) · [WITab_Caravan_Gear.CheckDraggedItemStillValid](../Web/index.html#lookup=WITab_Caravan_Gear.CheckDraggedItemStillValid) · [WITab_Caravan_Gear.CheckDropDraggedItem](../Web/index.html#lookup=WITab_Caravan_Gear.CheckDropDraggedItem) · [WITab_Caravan_Gear.MoveDraggedItemToInventory](../Web/index.html#lookup=WITab_Caravan_Gear.MoveDraggedItemToInventory) · [CaravanInventoryUtility.FindPawnToMoveInventoryTo](../Web/index.html#lookup=CaravanInventoryUtility.FindPawnToMoveInventoryTo) · [ThingOwner.TryTransferToContainer](../Web/index.html#lookup=ThingOwner.TryTransferToContainer)

[[RW 23 - Caravans and travel#23.05|Related investigation 23.05 · Test splitting, merging, trading and returning]]

## 79.05

- [x] **Why does removing one uncollected item from a forming caravan stop multiple haulers?**

1. The forming-caravan tab still lists a pending manifest quantity for a particular item definition.
2. Removing some pending units decrements CountToTransfer directly. It interrupts each free colonist gathering that def for the same caravan lord, rather than limiting interruption to a specific physical stack or count.
3. Future gathering runs against the smaller manifest. Two people collecting different stacks of the same def can both be interrupted by one edit.

**Exceptions and recovery**  The displayed row first distinguishes items already held by a carrier. The manifest decrement branch does not run for a single identifiable thing still in that carrier's hands or inventory.

**Evidence**  `ITab_Pawn_FormingCaravan.DoThingRow, ITab_Pawn_FormingCaravan.DropThingToLoad, ITab_Pawn_FormingCaravan.EndJobForEveryoneHauling, Transferable.ForceTo, Pawn_JobTracker.EndCurrentJob`

[Trace in browser](../Web/chains.html#79.05) · [ITab_Pawn_FormingCaravan.DoThingRow](../Web/index.html#lookup=ITab_Pawn_FormingCaravan.DoThingRow) · [ITab_Pawn_FormingCaravan.DropThingToLoad](../Web/index.html#lookup=ITab_Pawn_FormingCaravan.DropThingToLoad) · [ITab_Pawn_FormingCaravan.EndJobForEveryoneHauling](../Web/index.html#lookup=ITab_Pawn_FormingCaravan.EndJobForEveryoneHauling) · [Transferable.ForceTo](../Web/index.html#lookup=Transferable.ForceTo) · [Pawn_JobTracker.EndCurrentJob](../Web/index.html#lookup=Pawn_JobTracker.EndCurrentJob)

[[RW 23 - Caravans and travel#23.02|Related investigation 23.02 · Interrupt formation and resolve missing members]]

## 79.06

- [x] **Does removing a loaded item from a forming caravan drop it into the world or edit the manifest?**

1. The forming-caravan tab row represents one identifiable object already held by a pawn.
2. Choosing a specific count opens a slider, while abandoning the row can ask for confirmation. The callback checks the object's current holder. A carry tracker drops it near its pawn and an inventory tracker drops it from its container.
3. These held branches create a physical dropped item on the active map. If the row is a pending uncollected aggregate instead, the UI finds the manifest entry and decrements its requested amount rather than moving a physical stack.

**Exceptions and recovery**  Count to remove is taken from the dialog and the callback rechecks current holder when activated. Loaders can therefore be interrupted or supplies dropped according to the live holder branch.

**Evidence**  `ITab_Pawn_FormingCaravan.DoThingRow, ITab_Pawn_FormingCaravan.DropThingToLoad, Pawn_CarryTracker.TryDropCarriedThing, ThingOwner.TryDrop`

[Trace in browser](../Web/chains.html#79.06) · [ITab_Pawn_FormingCaravan.DoThingRow](../Web/index.html#lookup=ITab_Pawn_FormingCaravan.DoThingRow) · [ITab_Pawn_FormingCaravan.DropThingToLoad](../Web/index.html#lookup=ITab_Pawn_FormingCaravan.DropThingToLoad) · [Pawn_CarryTracker.TryDropCarriedThing](../Web/index.html#lookup=Pawn_CarryTracker.TryDropCarriedThing) · [ThingOwner.TryDrop](../Web/index.html#lookup=ThingOwner.TryDrop)

[[RW 23 - Caravans and travel#23.02|Related investigation 23.02 · Interrupt formation and resolve missing members]]

## 79.07

- [x] **Why does the transport loading window sometimes warn about movement even though the pods can hold the cargo?**

1. A launch group has a legal mass for its transporters but the desired world party would carry too much after landing.
2. CheckForErrors applies the actual pod mass cap, empty-selection rules and reach checks. ErrorsRequireConfirmation separately compares caravan mass to caravan capacity and exempts shuttles. For ordinary TransportPod it asks only when the selection includes a free colonist.
3. A warning can allow an immobile destination caravan while acceptance cannot bypass the physical transporter capacity gate. The warning's confirm callback reruns TryAccept and its error checks.

**Exceptions and recovery**  A party with zero caravan capacity bypasses this particular warning branch. This does not convert zero capacity into a larger physical pod limit.

**Evidence**  `Dialog_LoadTransporters.onAcceptButton, Dialog_LoadTransporters.ErrorsRequireConfirmation, Dialog_LoadTransporters.CheckForErrors, Dialog_LoadTransporters.TryAccept`

[Trace in browser](../Web/chains.html#79.07) · [Dialog_LoadTransporters.onAcceptButton](../Web/index.html#lookup=Dialog_LoadTransporters.onAcceptButton) · [Dialog_LoadTransporters.ErrorsRequireConfirmation](../Web/index.html#lookup=Dialog_LoadTransporters.ErrorsRequireConfirmation) · [Dialog_LoadTransporters.CheckForErrors](../Web/index.html#lookup=Dialog_LoadTransporters.CheckForErrors) · [Dialog_LoadTransporters.TryAccept](../Web/index.html#lookup=Dialog_LoadTransporters.TryAccept)

[[RW 23 - Caravans and travel#23.08|Related investigation 23.08 · Test pods, launch range, delivery and return options]]

## 79.08

- [x] **How does editing a loading group preserve or discard work already done?**

1. The transport window is reopened with units already loaded and units remaining on each transporter's load list.
2. SetLoadedItemsToLoad reconstructs display counts from actual inner-container contents and matching outstanding transferables. An accepted edit clears and recreates load lists, preferentially allocating matching prior requests and already-held quantities before distributing the remainder.
3. Existing matching cargo can stay with its transporter, while the changed plan is assigned. Active HaulToTransporter jobs directed at affected transporters are interrupted so later work uses the revised plan.

**Exceptions and recovery**  The reconstruction uses a matching item and CanAdjustBy gate. Destroyed or changed contents can therefore fail to recreate the exact pending display count from an old plan.

**Evidence**  `Dialog_LoadTransporters.SetLoadedItemsToLoad, Dialog_LoadTransporters.AssignTransferablesToRandomTransporters, Dialog_LoadTransporters.TryAccept, TransferableUtility.TransferableMatchingDesperate, Pawn_JobTracker.EndCurrentJob`

[Trace in browser](../Web/chains.html#79.08) · [Dialog_LoadTransporters.SetLoadedItemsToLoad](../Web/index.html#lookup=Dialog_LoadTransporters.SetLoadedItemsToLoad) · [Dialog_LoadTransporters.AssignTransferablesToRandomTransporters](../Web/index.html#lookup=Dialog_LoadTransporters.AssignTransferablesToRandomTransporters) · [Dialog_LoadTransporters.TryAccept](../Web/index.html#lookup=Dialog_LoadTransporters.TryAccept) · [TransferableUtility.TransferableMatchingDesperate](../Web/index.html#lookup=TransferableUtility.TransferableMatchingDesperate) · [Pawn_JobTracker.EndCurrentJob](../Web/index.html#lookup=Pawn_JobTracker.EndCurrentJob)

[[RW 23 - Caravans and travel#23.08|Related investigation 23.08 · Test pods, launch range, delivery and return options]]

## 79.09

- [x] **How are unassigned cargo counts spread across multiple transporters?**

1. The loader has completed validation and some requested units have no preserved prior assignment.
2. AssignTransferablesToRandomTransporters orders remaining groups by unit mass times remaining count. It starts a group at an empty list or fewest-list-entries transporter, estimates ceil(remaining count divided by transporter count) and rotates across transporters.
3. This is a distribution heuristic based on group mass ordering and list entry counts. Two groups of equal total mass can split by units differently and prior assignments are kept where possible.

**Exceptions and recovery**  The list balancing logic does not calculate an equal total mass per container. The loading dialog's mass error checks and subsequent hauling are distinct stages.

**Evidence**  `Dialog_LoadTransporters.AssignTransferablesToRandomTransporters, Dialog_LoadTransporters.CheckForErrors, CompTransporter.AddToTheToLoadList, TransporterUtility.MakeLordsAsAppropriate`

[Trace in browser](../Web/chains.html#79.09) · [Dialog_LoadTransporters.AssignTransferablesToRandomTransporters](../Web/index.html#lookup=Dialog_LoadTransporters.AssignTransferablesToRandomTransporters) · [Dialog_LoadTransporters.CheckForErrors](../Web/index.html#lookup=Dialog_LoadTransporters.CheckForErrors) · [CompTransporter.AddToTheToLoadList](../Web/index.html#lookup=CompTransporter.AddToTheToLoadList) · [TransporterUtility.MakeLordsAsAppropriate](../Web/index.html#lookup=TransporterUtility.MakeLordsAsAppropriate)

[[RW 23 - Caravans and travel#23.08|Related investigation 23.08 · Test pods, launch range, delivery and return options]]

## 79.10

- [x] **Why can a cargo row show a mass threshold without blocking a larger selection?**

1. A transfer widget knows the remaining allowable mass and renders a row with a count already selected.
2. It adds back the selected units' estimated mass to compute the row's available budget. The resulting floor of available budget divided by unit mass is passed to DoCountAdjustInterface as a stopping point. The actual count control still receives 0 and the transferable's available maximum.
3. Mass can split the count control into useful snap targets without acting as the dialog's final capacity check. A noninteractive or player-read-only pawn row renders a disabled checkbox or read-only count independently of that marker.

**Exceptions and recovery**  The threshold is omitted when outside the useful count range. The enclosing dialog still rejects overweight transport cargo even if the widget allowed setting that number.

**Evidence**  `TransferableOneWayWidget.DoRow, TransferableOneWayWidget.GetMass, TransferableUIUtility.DoCountAdjustInterface, TransferableUIUtility.DoCountAdjustInterfaceInternal, TransferableOneWay.MaxCount.get, Dialog_LoadTransporters.CheckForErrors`

[Trace in browser](../Web/chains.html#79.10) · [TransferableOneWayWidget.DoRow](../Web/index.html#lookup=TransferableOneWayWidget.DoRow) · [TransferableOneWayWidget.GetMass](../Web/index.html#lookup=TransferableOneWayWidget.GetMass) · [TransferableUIUtility.DoCountAdjustInterface](../Web/index.html#lookup=TransferableUIUtility.DoCountAdjustInterface) · [TransferableUIUtility.DoCountAdjustInterfaceInternal](../Web/index.html#lookup=TransferableUIUtility.DoCountAdjustInterfaceInternal) · [TransferableOneWay.get_MaxCount](../Web/index.html#lookup=TransferableOneWay.get_MaxCount) · [Dialog_LoadTransporters.CheckForErrors](../Web/index.html#lookup=Dialog_LoadTransporters.CheckForErrors)

[[RW 36 - Controls and feedback#36.08|Related investigation 36.08 · Compare interface state with actual simulation state]]

## 79.11

- [x] **Why can a food row show a short spoilage estimate even if the freshest stacks will be loaded?**

1. Multiple compatible food stacks are grouped in one transferable and the packing widget displays spoilage.
2. DrawDaysUntilRot computes approximate time to rot for every rottable stack in the row and caches the minimum under the transferable key. It uses the dialog's tile for a traveling-time estimate.
3. The readout is the earliest projected rot among the candidate stacks. A smaller count or fresher subset does not turn that display into a prediction for the actually selected instances.

**Exceptions and recovery**  Non-nutrition items do not display the value, and an estimate at or above 36 million ticks is suppressed. This preview is distinct from actual nutrition endurance and the loaded inventory's later temperature.

**Evidence**  `TransferableOneWayWidget.DrawDaysUntilRot, TransferableOneWayWidget.CacheTransferables, DaysUntilRotCalculator.ApproxTicksUntilRot_AssumeTimePassesBy, Dialog_LoadTransporters.CountToTransferChanged`

[Trace in browser](../Web/chains.html#79.11) · [TransferableOneWayWidget.DrawDaysUntilRot](../Web/index.html#lookup=TransferableOneWayWidget.DrawDaysUntilRot) · [TransferableOneWayWidget.CacheTransferables](../Web/index.html#lookup=TransferableOneWayWidget.CacheTransferables) · [DaysUntilRotCalculator.ApproxTicksUntilRot_AssumeTimePassesBy](../Web/index.html#lookup=DaysUntilRotCalculator.ApproxTicksUntilRot_AssumeTimePassesBy) · [Dialog_LoadTransporters.CountToTransferChanged](../Web/index.html#lookup=Dialog_LoadTransporters.CountToTransferChanged)

[[RW 23 - Caravans and travel#23.04|Related investigation 23.04 · Measure food choice, forage, rest, sickness and starvation]]

## 79.12

- [x] **Who comes along when a pawn casts Farskip from a map versus a world caravan?**

1. A Royalty caster is on a map with nearby allies or is a member of a world caravan.
2. On a map, PawnsToSkip enumerates the definition's 4.9-cell radius and includes living colonists, colony prisoners and colony subhumans. Player animals are included only outside home maps. Quest lodgers are excluded with a message. From a caravan it enumerates every pawn already in the party, so a lodger in that party enters the confirmation branch.
3. The applied list follows the caster through the appropriate destination and spawned pawns perform their map-exit path before teleport arrival or caravan joining. Animals at the home-map origin are consequently handled differently from animals already in a caravan.

**Exceptions and recovery**  A weight-immobilized source caravan fails Valid, and targeting the source caravan itself fails. A quest lodger near a map caster does not enter the same confirmation path as one in the existing party.

**Evidence**  `CompAbilityEffect_Farskip.PawnsToSkip, CompAbilityEffect_Farskip.Valid, CompAbilityEffect_Farskip.ConfirmationDialog, CompAbilityEffect_Farskip.Apply, Royalty/Defs/AbilityDefs/Abilities.xml`

[Trace in browser](../Web/chains.html#79.12) · [CompAbilityEffect_Farskip.PawnsToSkip](../Web/index.html#lookup=CompAbilityEffect_Farskip.PawnsToSkip) · [CompAbilityEffect_Farskip.Valid](../Web/index.html#lookup=CompAbilityEffect_Farskip.Valid) · [CompAbilityEffect_Farskip.ConfirmationDialog](../Web/index.html#lookup=CompAbilityEffect_Farskip.ConfirmationDialog) · [CompAbilityEffect_Farskip.Apply](../Web/index.html#lookup=CompAbilityEffect_Farskip.Apply)

[[RW 28 - Royalty#28.06|Related investigation 28.06 · Test psycasts, implants, anima trees and linking]]

## 79.13

- [x] **What does Farskip do differently when aimed at a loaded map or at an allied caravan?**

1. A caster targets a viable existing map or a separate same-faction caravan.
2. ShouldEnterMap distinguishes a loaded parent and searches for the first eligible spawned player home-faction colonist outside the teleport list. CanApplyOn separately requires an allied pawn for a map target. A same-faction caravan uses the join branch instead.
3. Map arrivals spawn near the ally in the same room, with newly drafted controllable colonists, stun and prisoner escape delay. On a home map qualifying pawns mark their inventories for unloading. Caravan-to-caravan casting moves members into the destination holder, signals a merge and destroys the source party.

**Exceptions and recovery**  Despite the generic random-ally label, AlliedPawnOnMap uses FirstOrDefault. A world tile without a qualifying mapped ally or separate same-faction caravan does not pass ordinary target validation.

**Evidence**  `CompAbilityEffect_Farskip.ShouldEnterMap, CompAbilityEffect_Farskip.CanApplyOn, CompAbilityEffect_Farskip.AlliedPawnOnMap, CompAbilityEffect_Farskip.Valid, CompAbilityEffect_Farskip.Apply, Caravan.Notify_Merged, CompAbilityEffect_Teleport.SendSkipUsedSignal`

[Trace in browser](../Web/chains.html#79.13) · [CompAbilityEffect_Farskip.ShouldEnterMap](../Web/index.html#lookup=CompAbilityEffect_Farskip.ShouldEnterMap) · [CompAbilityEffect_Farskip.CanApplyOn](../Web/index.html#lookup=CompAbilityEffect_Farskip.CanApplyOn) · [CompAbilityEffect_Farskip.AlliedPawnOnMap](../Web/index.html#lookup=CompAbilityEffect_Farskip.AlliedPawnOnMap) · [CompAbilityEffect_Farskip.Valid](../Web/index.html#lookup=CompAbilityEffect_Farskip.Valid) · [CompAbilityEffect_Farskip.Apply](../Web/index.html#lookup=CompAbilityEffect_Farskip.Apply) · [Caravan.Notify_Merged](../Web/index.html#lookup=Caravan.Notify_Merged) · [CompAbilityEffect_Teleport.SendSkipUsedSignal](../Web/index.html#lookup=CompAbilityEffect_Teleport.SendSkipUsedSignal)

[[RW 28 - Royalty#28.06|Related investigation 28.06 · Test psycasts, implants, anima trees and linking]]

