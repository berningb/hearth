# Colony size and simulation cost

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 53 - Colony size and simulation cost#53.01|53.01 · How does adding eligible work types change a pawn's next job search?]]
- [[RW 53 - Colony size and simulation cost#53.02|53.02 · When does looking for one working target touch the whole map rather than local regions?]]
- [[RW 53 - Colony size and simulation cost#53.03|53.03 · When does one wall or terrain edit schedule a larger connected rebuild?]]
- [[RW 53 - Colony size and simulation cost#53.04|53.04 · How much of a growing storage layout is reconsidered each tick?]]
- [[RW 53 - Colony size and simulation cost#53.05|53.05 · Can a reachability result be reused between nearby construction or hauling candidates?]]
- [[RW 53 - Colony size and simulation cost#53.06|53.06 · What happens when many pawns request paths before the next tick?]]
- [[RW 53 - Colony size and simulation cost#53.07|53.07 · What work is shifted into indexing every time the colony spawns or removes an object?]]
- [[RW 53 - Colony size and simulation cost#53.08|53.08 · What continues to run on a second colony map while the camera watches the first?]]
- [[RW 53 - Colony size and simulation cost#53.09|53.09 · What changes when pawns arrive or depart and tables next request a colonist list?]]
- [[RW 53 - Colony size and simulation cost#53.10|53.10 · Does mass construction regenerate every mesh section in one shot?]]

## 53.01

- [x] **How does adding eligible work types change a pawn's next job search?**

1. A work priority edit marks that pawn's sorted work-giver lists dirty. The next search asks for either the normal list or emergency list.
2. The cache loops over all enabled work types, sorts by naturalPriority plus 100000 per manual priority grade, then walks the workers twice to split the lists. A later job scan walks a cached list. A NonScanJob can win before any target search for that giver. A thing scanner can choose a validated carried target, and a valid target can stop the scan at a different priorityInType.
3. More eligible work givers can expand unsuccessful searches even when the cache stays valid. The cache saves repeated ordering, not scanning for legal work. Emergency workers whose priority is lower than the best ordinary work type join the normal list.

**Exceptions and recovery**  Disabled and skipped givers cannot supply a normal candidate. Rebuilding occurs again when a settings change dirties the list. Target validity is checked before issuing and the final JobOnThing or JobOnCell still has to construct a job.

**Evidence**  `Pawn_WorkSettings.SetPriority, Pawn_WorkSettings.CacheWorkGiversInOrder, JobGiver_Work.TryIssueJobPackage, JobGiver_Work.PawnCanUseWorkGiver`

[Trace in browser](../Web/chains.html#53.01) · [Pawn_WorkSettings.SetPriority](../Web/index.html#lookup=Pawn_WorkSettings.SetPriority) · [Pawn_WorkSettings.CacheWorkGiversInOrder](../Web/index.html#lookup=Pawn_WorkSettings.CacheWorkGiversInOrder) · [JobGiver_Work.TryIssueJobPackage](../Web/index.html#lookup=JobGiver_Work.TryIssueJobPackage) · [JobGiver_Work.PawnCanUseWorkGiver](../Web/index.html#lookup=JobGiver_Work.PawnCanUseWorkGiver)

[[RW 39 - Performance#39.03|Related investigation 39.03 · Profile job scans, path queries and failed searches]]

## 53.02

- [x] **When does looking for one working target touch the whole map rather than local regions?**

1. A reachable-target scan normally starts with a thing request and optional custom set, and can reject a request outright if neither has any candidates.
2. GenClosest uses region BFS with a default local budget of 30 regions for region-indexed requests. If there is no match and the search exhausts the connected region graph before the budget, it suppresses the fallback. When global search is allowed and the local budget has been reached, it can loop through the custom set or map lister and test reachability for candidates.
3. A dispersed colony can cross the regional budget and enter a broader candidate scan. A closed component explored in 12 regions can avoid the wider scan even with many targets elsewhere. The budget is regions, not cells or elapsed time.

**Exceptions and recovery**  A request group absent from region indexes requires permission to use a global search. Supplying a custom set with a nonnegative region cap and global search disabled logs a warning. A later call can use an appropriate global request or group.

**Evidence**  `GenClosest.ClosestThingReachable, GenClosest.EarlyOutSearch, GenClosest.RegionwiseBFSWorker, Reachability.CanReach, ListerThings.ThingsMatching`

[Trace in browser](../Web/chains.html#53.02) · [GenClosest.ClosestThingReachable](../Web/index.html#lookup=GenClosest.ClosestThingReachable) · [GenClosest.EarlyOutSearch](../Web/index.html#lookup=GenClosest.EarlyOutSearch) · [GenClosest.RegionwiseBFSWorker](../Web/index.html#lookup=GenClosest.RegionwiseBFSWorker) · [Reachability.CanReach](../Web/index.html#lookup=Reachability.CanReach) · [ListerThings.ThingsMatching](../Web/index.html#lookup=ListerThings.ThingsMatching)

[[RW 39 - Performance#39.03|Related investigation 39.03 · Profile job scans, path queries and failed searches]]

## 53.03

- [x] **When does one wall or terrain edit schedule a larger connected rebuild?**

1. A change in walkability inspects up to nine nearby cells. An object affecting regions instead checks its occupied footprint expanded by one and clipped to the map.
2. The dirtyer caches old temperature and vacuum data, invalidates eligible regions, disconnects links, clears each affected region's thing lister and adds all of its cells to a hash set. The updater generates regions for dirty cells that lack valid regions, attaches contiguous regions to districts and updates rooms.
3. An edit can invalidate a region much larger than the edited cell. Repeated edits before rebuild share dirty cells, and the rebuild also triggers district/room notifications and clears temporary cell cache entries.

**Exceptions and recovery**  The update exits early if already working, disabled or clean. The catch logs rebuild exceptions and the routine clears the dirty set on its normal exit path even after the catch, so that specific set is not queued for an immediate retry.

**Evidence**  `RegionDirtyer.Notify_WalkabilityChanged, RegionDirtyer.DirtyRegionForThing, RegionDirtyer.SetRegionDirty, RegionAndRoomUpdater.TryRebuildDirtyRegionsAndRooms, RegionAndRoomUpdater.CreateOrUpdateRooms`

[Trace in browser](../Web/chains.html#53.03) · [RegionDirtyer.Notify_WalkabilityChanged](../Web/index.html#lookup=RegionDirtyer.Notify_WalkabilityChanged) · [RegionDirtyer.DirtyRegionForThing](../Web/index.html#lookup=RegionDirtyer.DirtyRegionForThing) · [RegionDirtyer.SetRegionDirty](../Web/index.html#lookup=RegionDirtyer.SetRegionDirty) · [RegionAndRoomUpdater.TryRebuildDirtyRegionsAndRooms](../Web/index.html#lookup=RegionAndRoomUpdater.TryRebuildDirtyRegionsAndRooms) · [RegionAndRoomUpdater.CreateOrUpdateRooms](../Web/index.html#lookup=RegionAndRoomUpdater.CreateOrUpdateRooms)

[[RW 39 - Performance#39.04|Related investigation 39.04 · Measure region, room, power and inventory cache invalidation]]

## 53.04

- [x] **How much of a growing storage layout is reconsidered each tick?**

1. The map pre-tick asks ListerHaulables to advance its periodic cycling independently of individual pawn requests.
2. Each tick increments the cycle index and chooses one slot group by modulo. If it has cells, the lister examines four cell indices and iterates all things in each cell. It separately inspects up to four haul sources in a sliding window and recalculates the contents of nonempty sources.
3. With one loaded map, ten stable groups and no counter reset, the selected group recurs every ten ticks. The cycle is shared across maps. See 66.01 for the multi-map case. The budget is four cells per visit, not four things. A tiny group can revisit the same cell within one pass.

**Exceptions and recovery**  Empty group/source lists skip the periodic work. Current code bases the source window start on cycleIndex modulo ceil(sourceCount divided by four), with no multiplication by four before adding the offsets. For nine entries the periodic window therefore reaches indices zero through five. Source-change notification is a separate rescan path.

**Evidence**  `Map.MapPreTick, ListerHaulables.ListerHaulablesTick, ListerHaulables.CellsCheckTick, ListerHaulables.HaulSourcesCheckTick, ListerHaulables.Notify_HaulSourceChanged`

[Trace in browser](../Web/chains.html#53.04) · [Map.MapPreTick](../Web/index.html#lookup=Map.MapPreTick) · [ListerHaulables.ListerHaulablesTick](../Web/index.html#lookup=ListerHaulables.ListerHaulablesTick) · [ListerHaulables.CellsCheckTick](../Web/index.html#lookup=ListerHaulables.CellsCheckTick) · [ListerHaulables.HaulSourcesCheckTick](../Web/index.html#lookup=ListerHaulables.HaulSourcesCheckTick) · [ListerHaulables.Notify_HaulSourceChanged](../Web/index.html#lookup=ListerHaulables.Notify_HaulSourceChanged)

[[RW 39 - Performance#39.06|Related investigation 39.06 · Stress multi-map play, raids, fire and mass hauling]]

## 53.05

- [x] **Can a reachability result be reused between nearby construction or hauling candidates?**

1. A caller asks if a start cell reaches a destination under a given PathEndMode and TraverseParms.
2. Reachability resolves allowed start and destination regions then checks all relevant district pairs in an unordered pair cache keyed by both district IDs and TraverseParms. A cached true or definitive false can return before graph traversal. On misses it chooses either a cell-based check for certain traverse modes or a region-based search and records applicable results.
3. A second point-to-point question can share district connectivity with the first, but a different pawn or traversal flags can use a different key. The cached result does not contain a route. Things that affect reachability can clear the map cache when spawned, despawned or moved.

**Exceptions and recovery**  PassAllDestroyableThingsNotWater and NoPassClosedDoorsOrWater bypass this cache altogether. Invalid destinations or absent admissible start regions can fail before caching.

**Evidence**  `Reachability.CanReach, Reachability.GetCachedResult, Reachability.CanUseCache, ReachabilityCache.CachedResultFor, ReachabilityCache.AddCachedResult, Thing.SpawnSetup, Thing.DeSpawn`

[Trace in browser](../Web/chains.html#53.05) · [Reachability.CanReach](../Web/index.html#lookup=Reachability.CanReach) · [Reachability.GetCachedResult](../Web/index.html#lookup=Reachability.GetCachedResult) · [Reachability.CanUseCache](../Web/index.html#lookup=Reachability.CanUseCache) · [ReachabilityCache.CachedResultFor](../Web/index.html#lookup=ReachabilityCache.CachedResultFor) · [ReachabilityCache.AddCachedResult](../Web/index.html#lookup=ReachabilityCache.AddCachedResult) · [Thing.SpawnSetup](../Web/index.html#lookup=Thing.SpawnSetup) · [Thing.DeSpawn](../Web/index.html#lookup=Thing.DeSpawn)

[[RW 39 - Performance#39.03|Related investigation 39.03 · Profile job scans, path queries and failed searches]]

## 53.06

- [x] **What happens when many pawns request paths before the next tick?**

1. Each map's pathfinder has a grid-size batch allocated per max job worker and one extra immediate batch.
2. The tick completes prior scheduled jobs, then walks the entire pending request list backward, removing cancelled and invalid entries and collecting every valid ready request. Path data gathering deduplicates dirty cells, updates only changed data after the initial gather and runs at most once per map per game tick. Grid jobs are shared by MapGridRequest key. Path jobs are divided among batches using ceiling of ready count divided by batch count. Each batch chains its own door-blocking and path jobs after the grid dependency.
3. A burst can increase the number of jobs in a batch without changing worker count. For 17 ready requests and four batches, the chunk size is five, not a cap of five total path requests. Resolved path state and output objects are returned to pools.

**Exceptions and recovery**  A completed noncancelled request with no nodes resolves null and warns. Cancelled results and results for a pawn no longer spawned do not apply a path. FindPathNow can force completion outside the normal tick.

**Evidence**  `PathFinder.PathFinderTick, PathFinder.ComputeWorkThisTick, PathFinderMapData.GatherData, PathFinder.ScheduleGridJobs, PathFinder.ScheduleBatchedPathJobs, PathFinder.FinalizeRecyclePathJobData, PathFinder.FindPathNow`

[Trace in browser](../Web/chains.html#53.06) · [PathFinder.PathFinderTick](../Web/index.html#lookup=PathFinder.PathFinderTick) · [PathFinder.ComputeWorkThisTick](../Web/index.html#lookup=PathFinder.ComputeWorkThisTick) · [PathFinderMapData.GatherData](../Web/index.html#lookup=PathFinderMapData.GatherData) · [PathFinder.ScheduleGridJobs](../Web/index.html#lookup=PathFinder.ScheduleGridJobs) · [PathFinder.ScheduleBatchedPathJobs](../Web/index.html#lookup=PathFinder.ScheduleBatchedPathJobs) · [PathFinder.FinalizeRecyclePathJobData](../Web/index.html#lookup=PathFinder.FinalizeRecyclePathJobData) · [PathFinder.FindPathNow](../Web/index.html#lookup=PathFinder.FindPathNow)

[[RW 38 - Engine and data loading#38.08|Related investigation 38.08 · Check which work runs asynchronously and how results rejoin simulation]]

## 53.07

- [x] **What work is shifted into indexing every time the colony spawns or removes an object?**

1. A spawned thing registers in nearby region listers and then adds to the map's ListerThings. A despawn unregisters both.
2. ListerThings inserts into an exact-def list, tracks haul sources and loops over request-group definitions to collect memberships. Matching groups increment per-group state counters on both add and remove. Exact-def and approved group requests can then pick a stored list directly.
3. Frequent spawn/despawn has write-side cost even if no pawn queries the object. Existing query readers can avoid scanning AllThings when their request is indexed. Removal still calls IndexOf to find the entry but swaps in the last entry rather than shifting the ordered tail.

**Exceptions and recovery**  A region lister never stores unsupported groups. A job asking that region index for unsupported membership gets an empty result and needs a supported request or a global scan.

**Evidence**  `Thing.SpawnSetup, Thing.DeSpawn, ListerThings.Add, ListerThings.Remove, ListerThings.RemoveSwap, ListerThings.ThingsMatching, ListerThings.StateHashOfGroup`

[Trace in browser](../Web/chains.html#53.07) · [Thing.SpawnSetup](../Web/index.html#lookup=Thing.SpawnSetup) · [Thing.DeSpawn](../Web/index.html#lookup=Thing.DeSpawn) · [ListerThings.Add](../Web/index.html#lookup=ListerThings.Add) · [ListerThings.Remove](../Web/index.html#lookup=ListerThings.Remove) · [ListerThings.RemoveSwap](../Web/index.html#lookup=ListerThings.RemoveSwap) · [ListerThings.ThingsMatching](../Web/index.html#lookup=ListerThings.ThingsMatching) · [ListerThings.StateHashOfGroup](../Web/index.html#lookup=ListerThings.StateHashOfGroup)

[[RW 39 - Performance#39.04|Related investigation 39.04 · Measure region, room, power and inventory cache invalidation]]

## 53.08

- [x] **What continues to run on a second colony map while the camera watches the first?**

1. Multiple loaded maps appear in Game's active map list even though exactly one is CurrentMap.
2. TickManager visits each map in pre-tick and post-tick. Per-map work includes item availability, haul lister, roof collapse, temperature, path scheduling and power network ticks. Once per UpdatePlay it loops all maps again for MapUpdate, including region and room repair and power connection updates. The drawing branch requires DrawingMap and a matching CurrentMap.
3. With three maps and two simulation ticks in one frame, the outer loops make six map pre-tick and six post-tick calls plus three frame-level MapUpdate calls. At most the selected map executes the map mesh, dynamic things, overlays and fleck drawing branch. More active maps can add both simulation and nonrendering frame work.

**Exceptions and recovery**  A disposed map returns from MapUpdate before the per-frame work. Several subsystem tick calls are individually caught and logged. Switching to world view skips the selected map's drawing branch but retains active-map simulation.

**Evidence**  `TickManager.DoSingleTick, Game.UpdatePlay, Map.MapPreTick, Map.MapPostTick, Map.MapUpdate`

[Trace in browser](../Web/chains.html#53.08) · [TickManager.DoSingleTick](../Web/index.html#lookup=TickManager.DoSingleTick) · [Game.UpdatePlay](../Web/index.html#lookup=Game.UpdatePlay) · [Map.MapPreTick](../Web/index.html#lookup=Map.MapPreTick) · [Map.MapPostTick](../Web/index.html#lookup=Map.MapPostTick) · [Map.MapUpdate](../Web/index.html#lookup=Map.MapUpdate)

[[RW 39 - Performance#39.06|Related investigation 39.06 · Stress multi-map play, raids, fire and mass hauling]]

## 53.09

- [x] **What changes when pawns arrive or depart and tables next request a colonist list?**

1. A pawn spawn, despawn or registry update changes the map's pawns and group membership.
2. MapPawns keeps a per-faction spawned list. Deregistration walks the faction list to remove the pawn from each potentially cached bucket, removes prisoner and slave references and notifies pawn tables and colonist bar. A later FreeHumanlikesSpawnedOfFaction read clears a reusable result list and refills it from the faction list by filtering hosted pawns, nonhumanlikes and active-pack subhumans.
3. Repeated reads save a new list allocation for the result but still revisit the faction list. The all-pawn variant scans the broader AllPawns list and its host test differs for enslaved pawns. Mechs or animals in the faction bucket therefore affect the number of inspected entries even when they cannot be returned as free humanlikes.

**Exceptions and recovery**  UpdateRegistryForPawn only registers the object back when it is spawned on that same map. UI cache updates are requested through notifications rather than assuming the now-invalid rows are still current.

**Evidence**  `MapPawns.RegisterPawn, MapPawns.DeRegisterPawn, MapPawns.UpdateRegistryForPawn, MapPawns.DoListChangedNotifications, MapPawns.FreeHumanlikesSpawnedOfFaction, MapPawns.FreeHumanlikesOfFaction`

[Trace in browser](../Web/chains.html#53.09) · [MapPawns.RegisterPawn](../Web/index.html#lookup=MapPawns.RegisterPawn) · [MapPawns.DeRegisterPawn](../Web/index.html#lookup=MapPawns.DeRegisterPawn) · [MapPawns.UpdateRegistryForPawn](../Web/index.html#lookup=MapPawns.UpdateRegistryForPawn) · [MapPawns.DoListChangedNotifications](../Web/index.html#lookup=MapPawns.DoListChangedNotifications) · [MapPawns.FreeHumanlikesSpawnedOfFaction](../Web/index.html#lookup=MapPawns.FreeHumanlikesSpawnedOfFaction) · [MapPawns.FreeHumanlikesOfFaction](../Web/index.html#lookup=MapPawns.FreeHumanlikesOfFaction)

[[RW 39 - Performance#39.01|Related investigation 39.01 · Benchmark small, medium and large colonies on same map]]

## 53.10

- [x] **Does mass construction regenerate every mesh section in one shot?**

1. A viewable map receives building, roof, terrain or fog changes that set mesh-dirty bits on sections.
2. MapMeshDirty ORs bits into the local and global flags. Flags such as fog, buildings and roofs mark sections at up to eight neighboring cells too. The map drawer examines global layers and visits sections. Section.TryUpdate marks affected layers and only regenerates them immediately if the section overlaps the view. An offscreen section can retain pending layer dirties until its DrawSection invokes RegenerateDirtyLayers.
3. Changes within one section can fold into a single pending flag set. Building near a section border can dirty neighbors, while a large viewport can make multiple dirty sections regenerate in the same frame. DrawMapMesh can extend the view to contain the gravship render bounds during flight.

**Exceptions and recovery**  Calls made outside Playing or before section allocation skip dirtying. If an immediate layer regeneration throws, it logs the error and clears the layer dirty flag on that path. A later invalidation can request regeneration again.

**Evidence**  `MapDrawer.MapMeshDirty, MapDrawer.MapMeshDrawerUpdate_First, Section.TryUpdate, Section.DrawSection, MapDrawer.DrawMapMesh`

[Trace in browser](../Web/chains.html#53.10) · [MapDrawer.MapMeshDirty](../Web/index.html#lookup=MapDrawer.MapMeshDirty) · [MapDrawer.MapMeshDrawerUpdate_First](../Web/index.html#lookup=MapDrawer.MapMeshDrawerUpdate_First) · [Section.TryUpdate](../Web/index.html#lookup=Section.TryUpdate) · [Section.DrawSection](../Web/index.html#lookup=Section.DrawSection) · [MapDrawer.DrawMapMesh](../Web/index.html#lookup=MapDrawer.DrawMapMesh)

[[RW 39 - Performance#39.02|Related investigation 39.02 · Separate rendering time, simulation ticks and interface costs]]

