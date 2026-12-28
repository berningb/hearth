# Storage and hauling

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 49 - Storage and hauling#49.01|49.01 · How does a shelf keep its settings from blueprint through completion?]]
- [[RW 49 - Storage and hauling#49.02|49.02 · How do cancellation and failed construction differ for linked storage that is still being built?]]
- [[RW 49 - Storage and hauling#49.03|49.03 · What happens to shared settings when linking or unlinking shelves?]]
- [[RW 49 - Storage and hauling#49.04|49.04 · How does a storage priority edit reach the hauling and merging lists?]]
- [[RW 49 - Storage and hauling#49.05|49.05 · What happens when a chosen storage cell changes before the hauler reaches it?]]
- [[RW 49 - Storage and hauling#49.06|49.06 · Can two pawns claim the last shelf cell for different stacks?]]
- [[RW 49 - Storage and hauling#49.07|49.07 · What happens when a carried stack only partly fits on arrival?]]
- [[RW 49 - Storage and hauling#49.08|49.08 · How does a stack merge free a slot and when can the merge still fail?]]
- [[RW 49 - Storage and hauling#49.09|49.09 · How does deleting a stockpile change both stored items and a bill’s chosen output?]]
- [[RW 49 - Storage and hauling#49.10|49.10 · How can an in-flight material delivery survive another pawn turning its blueprint into a frame?]]

## 49.01

- [x] **How does a shelf keep its settings from blueprint through completion?**

1. A placed storage blueprint starts with the built definition’s default filter. The player can edit it or link it before any completed shelf exists.
2. Blueprint_Storage.MakeSolidThing calls the base solid conversion, assigns the frame to the same storage group, copies the effective settings, then removes the old blueprint from the group without the usual automatic dissolution. WorkGiver_ConstructFinishFrames can issue FinishFrame after the frame is ready.
3. Completing the frame clears the construction materials, creates and spawns the built thing, joins it to the referenced group and copies stored per-object settings. Its effective settings come from the current group while linked. The frame then leaves without dissolving the group.

**Exceptions and recovery**  If a linked group’s settings changed during construction, the newly built shelf gets the group’s current settings while linked. The saved per-object copy matters after unlinking. A blueprint or frame tracks settings but does not add functioning stockpile capacity.

**Evidence**  `GenConstruct.PlaceBlueprintForBuild, Blueprint_Storage.PostMake, Blueprint_Storage.MakeSolidThing, WorkGiver_ConstructFinishFrames.JobOnThing, Frame.CompleteConstruction, StorageGroupUtility.SetStorageGroup, Building_Storage.GetStoreSettings`

[Trace in browser](../Web/chains.html#49.01) · [GenConstruct.PlaceBlueprintForBuild](../Web/index.html#lookup=GenConstruct.PlaceBlueprintForBuild) · [Blueprint_Storage.PostMake](../Web/index.html#lookup=Blueprint_Storage.PostMake) · [Blueprint_Storage.MakeSolidThing](../Web/index.html#lookup=Blueprint_Storage.MakeSolidThing) · [WorkGiver_ConstructFinishFrames.JobOnThing](../Web/index.html#lookup=WorkGiver_ConstructFinishFrames.JobOnThing) · [Frame.CompleteConstruction](../Web/index.html#lookup=Frame.CompleteConstruction) · [StorageGroupUtility.SetStorageGroup](../Web/index.html#lookup=StorageGroupUtility.SetStorageGroup) · [Building_Storage.GetStoreSettings](../Web/index.html#lookup=Building_Storage.GetStoreSettings)

[[RW 06 - Construction#06.03|Related investigation 06.03 · Trace blueprint to frame to finished structure]]

## 49.02

- [x] **How do cancellation and failed construction differ for linked storage that is still being built?**

1. A linked shelf exists as a blueprint or a partially supplied frame. The player cancels it or the construction worker fails.
2. The cancel designator destroys a blueprint or frame with Cancel. Blueprint_Storage.Destroy explicitly removes the blueprint from its group. GenLeaving.GetBuildingResourcesLeaveCalculator returns the deposited frame materials under Cancel. Frame.FailConstruction instead destroys with FailConstruction and creates a replacement blueprint if the definition has one.
3. Failure preserves planned stuff, faction and style, assigns a storage group reference and copies available frame storage settings. FailConstruction refunds a random-rounded half per stored stack with at least one, while cancellation refunds all deposited units.

**Exceptions and recovery**  The failure path is distinct from rebuilding a destroyed finished shelf. Frame.FailConstruction assigns the replacement Group before calling SetStorageGroup, so an already-equal Group reference makes that helper a no-op. Treat reference preservation and membership-list registration as distinct.

**Evidence**  `Designator_Cancel.DesignateThing, Blueprint_Storage.Destroy, StorageGroup.RemoveMember, Frame.FailConstruction, GenLeaving.GetBuildingResourcesLeaveCalculator, StorageGroupUtility.SetStorageGroup`

[Trace in browser](../Web/chains.html#49.02) · [Designator_Cancel.DesignateThing](../Web/index.html#lookup=Designator_Cancel.DesignateThing) · [Blueprint_Storage.Destroy](../Web/index.html#lookup=Blueprint_Storage.Destroy) · [StorageGroup.RemoveMember](../Web/index.html#lookup=StorageGroup.RemoveMember) · [Frame.FailConstruction](../Web/index.html#lookup=Frame.FailConstruction) · [GenLeaving.GetBuildingResourcesLeaveCalculator](../Web/index.html#lookup=GenLeaving.GetBuildingResourcesLeaveCalculator) · [StorageGroupUtility.SetStorageGroup](../Web/index.html#lookup=StorageGroupUtility.SetStorageGroup)

[[RW 06 - Construction#06.08|Related investigation 06.08 · Trace failed construction, salvage, cancellation and refunds]]

## 49.03

- [x] **What happens to shared settings when linking or unlinking shelves?**

1. Compatible same-map storage members, including unfinished ones, are selected. An existing link group or the first selected member supplies initial settings.
2. The link command reuses the first selected member’s group if present. Otherwise it initializes a new group from that member. SetStorageGroup detaches an old group and copies its current settings to the member before joining the new one.
3. A group provides effective settings to linked members and its first member supplies parent limits. Removing a member notifies the store owner and bill utility. At one or zero members, StorageGroupManager detaches remaining members and removes the group.

**Exceptions and recovery**  The unlink UI directly copies shared settings back on a completed Building_Storage. An unfinished Blueprint_Storage or Frame is a different branch, so the command should not be assumed to copy that same fallback settings snapshot for the selected unfinished object.

**Evidence**  `StorageGroupUtility.StorageGroupMemberGizmos, StorageGroupUtility.SetStorageGroup, StorageGroup.InitFrom, StorageGroup.GetParentStoreSettings, StorageGroup.RemoveMember, StorageGroupManager.Notify_MemberRemoved`

[Trace in browser](../Web/chains.html#49.03) · [StorageGroupUtility.StorageGroupMemberGizmos](../Web/index.html#lookup=StorageGroupUtility.StorageGroupMemberGizmos) · [StorageGroupUtility.SetStorageGroup](../Web/index.html#lookup=StorageGroupUtility.SetStorageGroup) · [StorageGroup.InitFrom](../Web/index.html#lookup=StorageGroup.InitFrom) · [StorageGroup.GetParentStoreSettings](../Web/index.html#lookup=StorageGroup.GetParentStoreSettings) · [StorageGroup.RemoveMember](../Web/index.html#lookup=StorageGroup.RemoveMember) · [StorageGroupManager.Notify_MemberRemoved](../Web/index.html#lookup=StorageGroupManager.Notify_MemberRemoved)

[[RW 03 - Zones and permissions#03.06|Related investigation 03.06 · Test linked shelves and copied filters]]

## 49.04

- [x] **How does a storage priority edit reach the hauling and merging lists?**

1. A player raises a shelf’s effective priority during play while stacks already occupy storage, and another pawn has a stored target.
2. StorageSettings.Priority triggers destination, source and slot-group sorting in descending priority. Affected group cells and haul-source inventories are rechecked by ListerHaulables. A filter callback follows a different route via the owner’s settings-change notification.
3. A later storage search can prefer the new priority, and an existing haulable item may leave or enter the haulable list. Merger eligibility is maintained separately by slot-group add/remove, spawn, forbid and stack-change notifications.

**Exceptions and recovery**  Priority change itself does not rerun ListerMergeables or rewrite an in-progress destination. Merger candidacy depends on being nonforbidden, in a slot group and below stack limit. It is possible for a listed candidate to have no valid merge partner.

**Evidence**  `StorageSettings.set_Priority, StorageSettings.TryNotifyChanged, HaulDestinationManager.Notify_HaulDestinationChangedPriority, ListerHaulables.RecalcAllInCells, ListerMergeables.ShouldBeMergeable, ListerMergeables.Notify_ThingStackChanged, WorkGiver_Merge.JobOnThing`

[Trace in browser](../Web/chains.html#49.04) · [StorageSettings.set_Priority](../Web/index.html#lookup=StorageSettings.set_Priority) · [StorageSettings.TryNotifyChanged](../Web/index.html#lookup=StorageSettings.TryNotifyChanged) · [HaulDestinationManager.Notify_HaulDestinationChangedPriority](../Web/index.html#lookup=HaulDestinationManager.Notify_HaulDestinationChangedPriority) · [ListerHaulables.RecalcAllInCells](../Web/index.html#lookup=ListerHaulables.RecalcAllInCells) · [ListerMergeables.ShouldBeMergeable](../Web/index.html#lookup=ListerMergeables.ShouldBeMergeable) · [ListerMergeables.Notify_ThingStackChanged](../Web/index.html#lookup=ListerMergeables.Notify_ThingStackChanged) · [WorkGiver_Merge.JobOnThing](../Web/index.html#lookup=WorkGiver_Merge.JobOnThing)

[[RW 03 - Zones and permissions#03.08|Related investigation 03.08 · Measure when edits invalidate jobs]]

## 49.05

- [x] **What happens when a chosen storage cell changes before the hauler reaches it?**

1. A pawn has an existing HaulToCell job while another action removes or refilters the destination, fills it, or lowers its priority.
2. The approach-to-source toil checks IsValidStorageFor for storage haul jobs. The carry-to-cell toil checks again with the carried thing. Validity requires compatible space and an accepting slot group, separate from initial ranking and search reservations.
3. A removed zone cell, newly incompatible filter or fully blocked target can fail the active step before placement. A priority-only change can leave the target valid, so the existing job can continue to the original cell.

**Exceptions and recovery**  Ordinary job cleanup releases claims and tries a nearby drop unless carry should be retained. If the job reaches direct placement and only that placement fails, the placement toil has its own retarget or haul-aside branch. These are separate failure points.

**Evidence**  `JobDriver_HaulToCell.MakeNewToils, StoreUtility.IsValidStorageFor, StoreUtility.NoStorageBlockersIn, Toils_Haul.CarryHauledThingToCell, Toils_Haul.PlaceHauledThingInCell, Pawn_JobTracker.CleanupCurrentJob`

[Trace in browser](../Web/chains.html#49.05) · [JobDriver_HaulToCell.MakeNewToils](../Web/index.html#lookup=JobDriver_HaulToCell.MakeNewToils) · [StoreUtility.IsValidStorageFor](../Web/index.html#lookup=StoreUtility.IsValidStorageFor) · [StoreUtility.NoStorageBlockersIn](../Web/index.html#lookup=StoreUtility.NoStorageBlockersIn) · [Toils_Haul.CarryHauledThingToCell](../Web/index.html#lookup=Toils_Haul.CarryHauledThingToCell) · [Toils_Haul.PlaceHauledThingInCell](../Web/index.html#lookup=Toils_Haul.PlaceHauledThingInCell) · [Pawn_JobTracker.CleanupCurrentJob](../Web/index.html#lookup=Pawn_JobTracker.CleanupCurrentJob)

[[RW 04 - Hauling and storage#04.07|Related investigation 04.07 · Fill destination during travel]]

## 49.06

- [x] **Can two pawns claim the last shelf cell for different stacks?**

1. The final available slot cell can accept two different candidate stacks in principle, and two pawns review hauling work before either deposits its item.
2. StoreUtility.IsGoodStoreCell checks CanReserveNew. At start HaulToCell reserves the destination cell first and then the source. A normal job requests one reserver at the destination cell, independent of the room count or the item def.
3. The successful reservation bars the other pawn's competing respected reservation for the same cell. This does not allocate a share of stack capacity. Its result differs from two jobs targeting distinct cells of the same multi-cell shelf.

**Exceptions and recovery**  If the search sees the competing reservation, the candidate cell is rejected then. If the claim is lost only at start, the active job’s reservation failure ends the startup path and cleanup releases any claim already acquired. A valid forced override is a distinct policy.

**Evidence**  `StoreUtility.IsGoodStoreCell, ReservationUtility.CanReserveNew, JobDriver_HaulToCell.TryMakePreToilReservations, ReservationManager.CanReserve, ReservationManager.Reserve, Pawn_JobTracker.StartJob, Pawn_JobTracker.CleanupCurrentJob`

[Trace in browser](../Web/chains.html#49.06) · [StoreUtility.IsGoodStoreCell](../Web/index.html#lookup=StoreUtility.IsGoodStoreCell) · [ReservationUtility.CanReserveNew](../Web/index.html#lookup=ReservationUtility.CanReserveNew) · [JobDriver_HaulToCell.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_HaulToCell.TryMakePreToilReservations) · [ReservationManager.CanReserve](../Web/index.html#lookup=ReservationManager.CanReserve) · [ReservationManager.Reserve](../Web/index.html#lookup=ReservationManager.Reserve) · [Pawn_JobTracker.StartJob](../Web/index.html#lookup=Pawn_JobTracker.StartJob) · [Pawn_JobTracker.CleanupCurrentJob](../Web/index.html#lookup=Pawn_JobTracker.CleanupCurrentJob)

[[RW 02 - Reservations and races#02.01|Related investigation 02.01 · Race two pawns for one stack]]

## 49.07

- [x] **What happens when a carried stack only partly fits on arrival?**

1. A storage haul was sized using the space in a linked or local group. The first destination cell can absorb only part of the carried quantity.
2. HaulToCellStorageJob sizes the job from the available group cells, while StartCarryThing caps pickup by current carry space, requested count and actual source quantity. At the destination, direct placement can absorb some units into an existing compatible stack up to its limit.
3. The receiving stack grows and the carried remainder stays available. The placement toil searches for another cell from Unstored priority, updates the target and loops to the carry step. Merge and storage output can shift to a second stack or cell instead of waiting for a fresh job.

**Exceptions and recovery**  If no replacement storage qualifies, the toil tries haul-aside, switches to nonstorage and disables duplicate pickup. There is a final destruction branch for a remainder when it cannot store or haul aside. A failed carry-to-destination check may prevent this direct-placement branch from running at all.

**Evidence**  `HaulAIUtility.HaulToCellStorageJob, Toils_Haul.StartCarryThing, Pawn_CarryTracker.TryDropCarriedThing, GenPlace.TryPlaceDirect, Thing.TryAbsorbStack, Toils_Haul.PlaceHauledThingInCell, HaulAIUtility.CanHaulAside`

[Trace in browser](../Web/chains.html#49.07) · [HaulAIUtility.HaulToCellStorageJob](../Web/index.html#lookup=HaulAIUtility.HaulToCellStorageJob) · [Toils_Haul.StartCarryThing](../Web/index.html#lookup=Toils_Haul.StartCarryThing) · [Pawn_CarryTracker.TryDropCarriedThing](../Web/index.html#lookup=Pawn_CarryTracker.TryDropCarriedThing) · [GenPlace.TryPlaceDirect](../Web/index.html#lookup=GenPlace.TryPlaceDirect) · [Thing.TryAbsorbStack](../Web/index.html#lookup=Thing.TryAbsorbStack) · [Toils_Haul.PlaceHauledThingInCell](../Web/index.html#lookup=Toils_Haul.PlaceHauledThingInCell) · [HaulAIUtility.CanHaulAside](../Web/index.html#lookup=HaulAIUtility.CanHaulAside)

[[RW 04 - Hauling and storage#04.06|Related investigation 04.06 · Trace overcapacity and partial drop-offs]]

## 49.08

- [x] **How does a stack merge free a slot and when can the merge still fail?**

1. Two compatible partial stacks occupy one stockpile or two shelves sharing a linked storage group.
2. The merge work giver scans indexed mergeable sources and considers local or linked held things. An ordinary candidate destination must be at least as large as the source, nonfull, allowed and reservable, and the carry step still needs a route there. It requests the lesser of source count and receiver free space.
3. A stack of 70 out of 75 accepts five from a stack of 12, leaving seven at the source. Absorption adjusts the receiving hit points by quantity and rounds up, then marks stack changes. A source fully transferred leaves its former item slot free.

**Exceptions and recovery**  Forcing can relax the relative-size test but does not make incompatible quality or stuff stackable. A candidate removed or refilled before drop can still invalidate the job. A full receiving stack is removed from merger candidacy.

**Evidence**  `ListerMergeables.ShouldBeMergeable, WorkGiver_Merge.JobOnThing, Thing.CanStackWith, ThingWithComps.CanStackWith, Thing.SplitOff, Thing.TryAbsorbStack, ListerMergeables.Notify_ThingStackChanged`

[Trace in browser](../Web/chains.html#49.08) · [ListerMergeables.ShouldBeMergeable](../Web/index.html#lookup=ListerMergeables.ShouldBeMergeable) · [WorkGiver_Merge.JobOnThing](../Web/index.html#lookup=WorkGiver_Merge.JobOnThing) · [Thing.CanStackWith](../Web/index.html#lookup=Thing.CanStackWith) · [ThingWithComps.CanStackWith](../Web/index.html#lookup=ThingWithComps.CanStackWith) · [Thing.SplitOff](../Web/index.html#lookup=Thing.SplitOff) · [Thing.TryAbsorbStack](../Web/index.html#lookup=Thing.TryAbsorbStack) · [ListerMergeables.Notify_ThingStackChanged](../Web/index.html#lookup=ListerMergeables.Notify_ThingStackChanged)

[[RW 04 - Hauling and storage#04.09|Related investigation 04.09 · Trace merging, deterioration, ownership and metadata]]

## 49.09

- [x] **How does deleting a stockpile change both stored items and a bill’s chosen output?**

1. A bill uses SpecificStockpile and may separately count finished items within a selected group. The user removes cells or deletes the entire stockpile.
2. Removing a zone cell clears its slot-group lookup and recalculates hauling and merger membership for things at that cell. When the zone is deregistered, it tells BillUtility to validate group references on global bills.
3. The items are not consumed by the storage designation edit. If the selected output group becomes invalid, Bill_Production clears the group and falls back to DropOnFloor. An invalid counting group is cleared as a separate field, so valid product counting can widen to the ordinary search.

**Exceptions and recovery**  Deleting one cell while leaving a valid stockpile does not by itself erase the entire bill link. During gravship generation normal group-removal validation is suppressed to permit relocation handling.

**Evidence**  `Zone_Stockpile.RemoveCell, SlotGroup.Notify_LostCell, Zone_Stockpile.PostDeregister, BillUtility.Notify_ISlotGroupRemoved, Bill_Production.ValidateSettings, Bill_Production.ValidateGroup, RecipeWorkerCounter.CountProducts`

[Trace in browser](../Web/chains.html#49.09) · [Zone_Stockpile.RemoveCell](../Web/index.html#lookup=Zone_Stockpile.RemoveCell) · [SlotGroup.Notify_LostCell](../Web/index.html#lookup=SlotGroup.Notify_LostCell) · [Zone_Stockpile.PostDeregister](../Web/index.html#lookup=Zone_Stockpile.PostDeregister) · [BillUtility.Notify_ISlotGroupRemoved](../Web/index.html#lookup=BillUtility.Notify_ISlotGroupRemoved) · [Bill_Production.ValidateSettings](../Web/index.html#lookup=Bill_Production.ValidateSettings) · [Bill_Production.ValidateGroup](../Web/index.html#lookup=Bill_Production.ValidateGroup) · [RecipeWorkerCounter.CountProducts](../Web/index.html#lookup=RecipeWorkerCounter.CountProducts)

[[RW 05 - Bills and production#05.08|Related investigation 05.08 · Trace output placement, return trips and blocked drops]]

## 49.10

- [x] **How can an in-flight material delivery survive another pawn turning its blueprint into a frame?**

1. A pawn is delivering building materials to a blueprint while a different pawn reaches the same project and creates the frame first.
2. The container-haul driver can replace a stale Blueprint_Build target when the edifice at its old cell is a Frame with the same BuildDef. It sets target B to the resolved frame. En-route accounting and actual resource ownership are separate from the old blueprint identity.
3. The delivery can target the live frame instead of issuing a new hauling order. A frame reports outstanding material from its contained counts and subtracts claims en route, while the resolved target itself is still rechecked before transfer.

**Exceptions and recovery**  An empty old cell or a different build definition does not qualify as a replacement. The driver’s failure checks clean up stale targets or move to a queued recipient when available. A finished building is not a frame substitute.

**Evidence**  `JobDriver_HaulToContainer.TryMakePreToilReservations, JobDriver_HaulToContainer.TryReplaceWithFrame, JobDriver_HaulToContainer.MakeNewToils, JobDriver_HaulToContainer.UpdateEnrouteTrackers, Frame.ThingCountNeededWithEnroute`

[Trace in browser](../Web/chains.html#49.10) · [JobDriver_HaulToContainer.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_HaulToContainer.TryMakePreToilReservations) · [JobDriver_HaulToContainer.TryReplaceWithFrame](../Web/index.html#lookup=JobDriver_HaulToContainer.TryReplaceWithFrame) · [JobDriver_HaulToContainer.MakeNewToils](../Web/index.html#lookup=JobDriver_HaulToContainer.MakeNewToils) · [JobDriver_HaulToContainer.UpdateEnrouteTrackers](../Web/index.html#lookup=JobDriver_HaulToContainer.UpdateEnrouteTrackers) · [Frame.ThingCountNeededWithEnroute](../Web/index.html#lookup=Frame.ThingCountNeededWithEnroute)

[[RW 06 - Construction#06.05|Related investigation 06.05 · Test partial frames and shared material shortages]]

