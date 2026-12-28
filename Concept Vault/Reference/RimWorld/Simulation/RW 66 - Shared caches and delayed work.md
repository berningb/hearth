# Shared caches and delayed work

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 66 - Shared caches and delayed work#66.01|66.01 · Can two active maps repeatedly check different halves of the same-sized storage lists?]]
- [[RW 66 - Shared caches and delayed work#66.02|66.02 · Can the first construction query change the answer for a second material quantity?]]
- [[RW 66 - Shared caches and delayed work#66.03|66.03 · Why might several blueprints trigger only one failed material search?]]
- [[RW 66 - Shared caches and delayed work#66.04|66.04 · Why does closing a room sometimes create no roof work?]]
- [[RW 66 - Shared caches and delayed work#66.05|66.05 · Why can newly included dirt wait even with a free cleaner?]]
- [[RW 66 - Shared caches and delayed work#66.06|66.06 · Why can a damaged building be indexed but receive no repair order?]]
- [[RW 66 - Shared caches and delayed work#66.07|66.07 · How can a distant hostile prevent automatic undrafting?]]
- [[RW 66 - Shared caches and delayed work#66.08|66.08 · Why can planned ritual furniture affect placement guidance?]]

## 66.01

- [x] **Can two active maps repeatedly check different halves of the same-sized storage lists?**

1. DoSingleTick loops over loaded maps in order. Every MapPreTick increments the same static groupCycleIndex in the hauling lister, even when that map has no groups.
2. With two maps in fixed order, initial counter zero and ten groups on each, the first map visits indices 1, 3, 5, 7, 9 and the second visits 2, 4, 6, 8, 0. Each selected group gets four cell checks when nonempty.
3. The same pattern repeats after five game ticks, while a single-map ten-group list needs ten ticks for all ten indices. The per-index cell counters are static too. This affects periodic maintenance independently of pawn count.

**Exceptions and recovery**  This example holds list order and map count fixed before the reset threshold. Reordering, map changes and direct notifications can change coverage. It does not establish that an item becomes permanently unreachable.

**Evidence**  `TickManager.DoSingleTick, Map.MapPreTick, ListerHaulables.ListerHaulablesTick, ListerHaulables.CellsCheckTick, ListerHaulables.Notify_SlotGroupChanged`

[Trace in browser](../Web/chains.html#66.01) · [TickManager.DoSingleTick](../Web/index.html#lookup=TickManager.DoSingleTick) · [Map.MapPreTick](../Web/index.html#lookup=Map.MapPreTick) · [ListerHaulables.ListerHaulablesTick](../Web/index.html#lookup=ListerHaulables.ListerHaulablesTick) · [ListerHaulables.CellsCheckTick](../Web/index.html#lookup=ListerHaulables.CellsCheckTick) · [ListerHaulables.Notify_SlotGroupChanged](../Web/index.html#lookup=ListerHaulables.Notify_SlotGroupChanged)

[[RW 39 - Performance#39.06|Related investigation 39.06 · Stress multi-map play, raids, fire and mass hauling]]

## 66.02

- [x] **Can the first construction query change the answer for a second material quantity?**

1. A builder tests whether enough units of a definition exist anywhere on a map. The first cache miss sums nonforbidden stacks for that pawn until it reaches the requested amount or runs out.
2. The map caches a Boolean by a hash of the item definition and the pawn’s faction. The amount and the particular pawn are absent from that key.
3. With five accessible units and a shared key, asking for two then eight yields true twice within the same cache lifetime. Asking for eight then two yields false twice. This is a code-derived example of the early availability test.

**Exceptions and recovery**  MapPreTick clears the results. A positive test still requires an actual resource search or usable carried material. A negative answer can stop a delivery scan early. This example does not prove a completed delivery or a lost resource.

**Evidence**  `Map.MapPreTick, ItemAvailability.Tick, ItemAvailability.ThingsAvailableAnywhere, GenConstruct.CanGetResources_NewTemp, WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor`

[Trace in browser](../Web/chains.html#66.02) · [Map.MapPreTick](../Web/index.html#lookup=Map.MapPreTick) · [ItemAvailability.Tick](../Web/index.html#lookup=ItemAvailability.Tick) · [ItemAvailability.ThingsAvailableAnywhere](../Web/index.html#lookup=ItemAvailability.ThingsAvailableAnywhere) · [GenConstruct.CanGetResources_NewTemp](../Web/index.html#lookup=GenConstruct.CanGetResources_NewTemp) · [WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor)

[[RW 06 - Construction#06.05|Related investigation 06.05 · Test partial frames and shared material shortages]]

## 66.03

- [x] **Why might several blueprints trigger only one failed material search?**

1. After the availability gate, delivery first checks whether carried material can be used. Otherwise it asks about a previous failed search.
2. The failure set is keyed by pawn ID, material definition and forced flag. A reachable-thing search that returns null records that key. Subsequent matching requests in that tick can bypass the search even for another blueprint.
3. Missing materials are recorded. Ordinary scanning can break while the float-menu path for this pawn can continue checking other requirements. A success can instead gather nearby materials and group destinations.

**Exceptions and recovery**  The failure set clears lazily when the game tick changes. A different pawn or forced flag can miss this set while sharing the earlier faction-wide availability result. The two caches answer different questions.

**Evidence**  `WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor, WorkGiver_ConstructDeliverResources.NoReachableResourceFailedThisTick, WorkGiver_ConstructDeliverResources.NotifyNoReachableResourceFound, WorkGiver_ConstructDeliverResources.FindAvailableNearbyResources`

[Trace in browser](../Web/chains.html#66.03) · [WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor) · [WorkGiver_ConstructDeliverResources.NoReachableResourceFailedThisTick](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.NoReachableResourceFailedThisTick) · [WorkGiver_ConstructDeliverResources.NotifyNoReachableResourceFound](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.NotifyNoReachableResourceFound) · [WorkGiver_ConstructDeliverResources.FindAvailableNearbyResources](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.FindAvailableNearbyResources)

[[RW 06 - Construction#06.04|Related investigation 06.04 · Order material deliveries across adjacent blueprints]]

## 66.04

- [x] **Why does closing a room sometimes create no roof work?**

1. During play a shape change on an unfogged valid room queues automatic roof consideration unless gravship placement is active.
2. The queue resolves during map preparation. It refreshes dirty regions and rejects dereferenced rooms, edge rooms, doorways, more than 26 regions or more than 320 cells. Border structures must permit automatic roofing, with player support present and no disqualifying foreign holder.
3. The algorithm expands the footprint around multi-cell holders, derives candidate cells and marks qualifying cells in the BuildRoof area. This schedules work instead of placing the roof itself.

**Exceptions and recovery**  Already roofed cells, NoRoof cells and unsupported positions are skipped. A queued room is checked against its state at resolution, so the shape at the instant the wall appeared is insufficient evidence.

**Evidence**  `Room.Notify_RoomShapeChanged, Map.MapPreTick, AutoBuildRoofAreaSetter.TryGenerateAreaFor, AutoBuildRoofAreaSetter.ResolveQueuedGenerateRoofs, AutoBuildRoofAreaSetter.TryGenerateAreaNow`

[Trace in browser](../Web/chains.html#66.04) · [Room.Notify_RoomShapeChanged](../Web/index.html#lookup=Room.Notify_RoomShapeChanged) · [Map.MapPreTick](../Web/index.html#lookup=Map.MapPreTick) · [AutoBuildRoofAreaSetter.TryGenerateAreaFor](../Web/index.html#lookup=AutoBuildRoofAreaSetter.TryGenerateAreaFor) · [AutoBuildRoofAreaSetter.ResolveQueuedGenerateRoofs](../Web/index.html#lookup=AutoBuildRoofAreaSetter.ResolveQueuedGenerateRoofs) · [AutoBuildRoofAreaSetter.TryGenerateAreaNow](../Web/index.html#lookup=AutoBuildRoofAreaSetter.TryGenerateAreaNow)

[[RW 18 - Buildings and rooms#18.04|Related investigation 18.04 · Test roof support, collapse chains and injury]]

## 66.05

- [x] **Why can newly included dirt wait even with a free cleaner?**

1. A home-area edit adds existing filth at the cell to a tracked list or removes the cell’s entries. An empty list lets the work giver skip its scan.
2. Each candidate must be in Home, visible, reservable and at least 600 ticks past its last thickening. The job starts with one target and considers 100 radial indices around it.
3. It accepts eligible nearby filth in the same room or on qualifying connected doors. The loop checks for at least 15 targets after processing a cell. A queue with at least five entries is sorted by squared distance from the pawn.

**Exceptions and recovery**  Another thickening can postpone eligibility. Several entries at the final cell can make the queue exceed 15 because the stop check runs after the cell. Reaching Home alone does not override those tests.

**Evidence**  `ListerFilthInHomeArea.Notify_HomeAreaChanged, WorkGiver_CleanFilth.ShouldSkip, WorkGiver_CleanFilth.HasJobOnThing, WorkGiver_CleanFilth.JobOnThing`

[Trace in browser](../Web/chains.html#66.05) · [ListerFilthInHomeArea.Notify_HomeAreaChanged](../Web/index.html#lookup=ListerFilthInHomeArea.Notify_HomeAreaChanged) · [WorkGiver_CleanFilth.ShouldSkip](../Web/index.html#lookup=WorkGiver_CleanFilth.ShouldSkip) · [WorkGiver_CleanFilth.HasJobOnThing](../Web/index.html#lookup=WorkGiver_CleanFilth.HasJobOnThing) · [WorkGiver_CleanFilth.JobOnThing](../Web/index.html#lookup=WorkGiver_CleanFilth.JobOnThing)

[[RW 18 - Buildings and rooms#18.06|Related investigation 18.06 · Trace dirt creation, cleaning priority and sterility]]

## 66.06

- [x] **Why can a damaged building be indexed but receive no repair order?**

1. Spawn, damage and repair notifications update a faction’s repairable list and membership set for repairable buildings.
2. A building below maximum hit points can enter the list. The repair work giver skips an empty faction list, then checks current repair eligibility, player Home membership and reservation.
3. An eligible building produces a Repair job. Returning to full health removes it from the damaged set on update, while despawn has a separate removal path.

**Exceptions and recovery**  Deconstruction, a relevant mine or mine-vein designation and active burning veto the repair. This index is about hit points. A component breakdown can require a different job.

**Evidence**  `ListerBuildingsRepairable.Notify_BuildingTookDamage, ListerBuildingsRepairable.UpdateBuilding, WorkGiver_Repair.ShouldSkip, WorkGiver_Repair.HasJobOnThing, WorkGiver_Repair.JobOnThing`

[Trace in browser](../Web/chains.html#66.06) · [ListerBuildingsRepairable.Notify_BuildingTookDamage](../Web/index.html#lookup=ListerBuildingsRepairable.Notify_BuildingTookDamage) · [ListerBuildingsRepairable.UpdateBuilding](../Web/index.html#lookup=ListerBuildingsRepairable.UpdateBuilding) · [WorkGiver_Repair.ShouldSkip](../Web/index.html#lookup=WorkGiver_Repair.ShouldSkip) · [WorkGiver_Repair.HasJobOnThing](../Web/index.html#lookup=WorkGiver_Repair.HasJobOnThing) · [WorkGiver_Repair.JobOnThing](../Web/index.html#lookup=WorkGiver_Repair.JobOnThing)

[[RW 06 - Construction#06.10|Related investigation 06.10 · Compare repairs, auto-rebuild, smoothing, mining and deconstruction]]

## 66.07

- [x] **How can a distant hostile prevent automatic undrafting?**

1. Drafting records a last-active tick. During eligible checks, work other than combat waiting or an active hostile threat refreshes it.
2. The undrafter queries the map’s candidate cache and checks active threat status. The cache includes faction-hostility lists and special pawn sets, with hostility checked for the searcher.
3. A non-colony-mech pawn needs at least 10,000 ticks since that timestamp and no qualifying threat before automatic undrafting. This check has no local distance test of its own.

**Exceptions and recovery**  A cached candidate is not sufficient by itself. The threat predicate must pass. Faction hostility changes update affected targets and their host-faction cases. Colony mechs fail this automatic-undraft test.

**Evidence**  `AutoUndrafter.Notify_Drafted, AutoUndrafter.AutoUndraftTickInterval, AutoUndrafter.ShouldAutoUndraft, AutoUndrafter.AnyHostilePreventingAutoUndraft, AttackTargetsCache.GetPotentialTargetsFor, AttackTargetsCache.Notify_FactionHostilityChanged`

[Trace in browser](../Web/chains.html#66.07) · [AutoUndrafter.Notify_Drafted](../Web/index.html#lookup=AutoUndrafter.Notify_Drafted) · [AutoUndrafter.AutoUndraftTickInterval](../Web/index.html#lookup=AutoUndrafter.AutoUndraftTickInterval) · [AutoUndrafter.ShouldAutoUndraft](../Web/index.html#lookup=AutoUndrafter.ShouldAutoUndraft) · [AutoUndrafter.AnyHostilePreventingAutoUndraft](../Web/index.html#lookup=AutoUndrafter.AnyHostilePreventingAutoUndraft) · [AttackTargetsCache.GetPotentialTargetsFor](../Web/index.html#lookup=AttackTargetsCache.GetPotentialTargetsFor) · [AttackTargetsCache.Notify_FactionHostilityChanged](../Web/index.html#lookup=AttackTargetsCache.Notify_FactionHostilityChanged)

[[RW 09 - Combat targeting#09.01|Related investigation 09.01 · Trace threat detection and target switching]]

## 66.08

- [x] **Why can planned ritual furniture affect placement guidance?**

1. Ritual placement asks for tagged focus buildings within 4.9 cells. The proximity lookup uses the planned building definition for a blueprint or frame.
2. The lookup tests tag and room, excludes the supplied object, sorts by distance and caches the result. Building spawn and despawn clear this cache.
3. The seat search can use a separate 18-cell tagged lookup. The whole-room alternative instead walks contained and adjacent things with a ritual-seat component.

**Exceptions and recovery**  Seats still need to pass gathering-area and facing checks. A placement connection does not guarantee that the completed ceremony can use that seat or that a participant will be assigned to it.

**Evidence**  `PlaceWorker_RitualPosition.GetRitualFocusInRange, ListerBuildingWithTagInProximity.GetForCell, ListerBuildingWithTagInProximity.Notify_BuildingSpawned, PlaceWorker_RitualPosition.RitualSeatsInRange, PlaceWorker_RitualPosition.DrawRitualSeatConnections`

[Trace in browser](../Web/chains.html#66.08) · [PlaceWorker_RitualPosition.GetRitualFocusInRange](../Web/index.html#lookup=PlaceWorker_RitualPosition.GetRitualFocusInRange) · [ListerBuildingWithTagInProximity.GetForCell](../Web/index.html#lookup=ListerBuildingWithTagInProximity.GetForCell) · [ListerBuildingWithTagInProximity.Notify_BuildingSpawned](../Web/index.html#lookup=ListerBuildingWithTagInProximity.Notify_BuildingSpawned) · [PlaceWorker_RitualPosition.RitualSeatsInRange](../Web/index.html#lookup=PlaceWorker_RitualPosition.RitualSeatsInRange) · [PlaceWorker_RitualPosition.DrawRitualSeatConnections](../Web/index.html#lookup=PlaceWorker_RitualPosition.DrawRitualSeatConnections)

[[RW 29 - Ideology#29.05|Related investigation 29.05 · Test ritual scheduling, attendance, quality and outcomes]]

