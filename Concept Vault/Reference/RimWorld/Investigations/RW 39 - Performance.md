# Performance

<!-- chains start -->
**Follow the simulation**

- [[RW 53 - Colony size and simulation cost#53.01|53.01 · How does adding eligible work types change a pawn's next job search?]]
- [[RW 53 - Colony size and simulation cost#53.02|53.02 · When does looking for one working target touch the whole map rather than local regions?]]
- [[RW 53 - Colony size and simulation cost#53.03|53.03 · When does one wall or terrain edit schedule a larger connected rebuild?]]
- [[RW 53 - Colony size and simulation cost#53.04|53.04 · How much of a growing storage layout is reconsidered each tick?]]
- [[RW 53 - Colony size and simulation cost#53.05|53.05 · Can a reachability result be reused between nearby construction or hauling candidates?]]
- [[RW 53 - Colony size and simulation cost#53.07|53.07 · What work is shifted into indexing every time the colony spawns or removes an object?]]
- [[RW 53 - Colony size and simulation cost#53.08|53.08 · What continues to run on a second colony map while the camera watches the first?]]
- [[RW 53 - Colony size and simulation cost#53.09|53.09 · What changes when pawns arrive or depart and tables next request a colonist list?]]
- [[RW 53 - Colony size and simulation cost#53.10|53.10 · Does mass construction regenerate every mesh section in one shot?]]
- [[RW 66 - Shared caches and delayed work#66.01|66.01 · Can two active maps repeatedly check different halves of the same-sized storage lists?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - time|Related chapter]] · 0 of 7 resolved

## 39.01

- [ ] **Benchmark small, medium and large colonies on same map**

Use the spawned free-colonist list as the population denominator. It excludes pawns away from the map. Hold the map, time speed and work mix constant when comparing tick time. Code inspection cannot establish a throughput curve.

Tick scheduling has two bounds. One frame can run fewer ticks than requested if the clock exceeds about 45.45 ms or the count reaches twice the speed multiplier. Compare identical speed settings and distinguish ticks executed from frames displayed.

**Sources**  
MapPawns.FreeColonistsSpawned, TickManager.MeanTickTime  
TickManager.TickManagerUpdate, TickManager.TicksThisFrame

**Still open**  
A small, medium and large colony timing curve needs measured durations on the same hardware.

## 39.02

- [ ] **Separate rendering time, simulation ticks and interface costs**

Game ticks advance through TickManagerUpdate and DoSingleTick. UI updates and GUI callbacks have distinct entry points. A frame can include multiple simulation ticks.

UpdatePlay advances the tick manager before updating letters, world and each map. Game components and signals then update. Multiple simulation ticks may occur before this one sequence of per-frame updates, so dividing whole-frame time by tick count would charge UI and map updates to simulation.

**Sources**  
TickManager.TickManagerUpdate, Root_Play.UIRootUpdate and UIRootOnGUI  
Game.UpdatePlay, TickManager.TickManagerUpdate, Root_Play.UIRootOnGUI

**Still open**  
The managed call order gives no GPU duration or time spent inside each callback.

## 39.03

- [ ] **Profile job scans, path queries and failed searches**

A reachability call answers whether a route exists. A storage search tests potential destinations. Neither computes a fresh full route on every successful iteration.

Building material searches distinguish no reachable resource from no candidate yet. A failed search can be remembered for the current tick. Repeating the query in that tick and doing it again on the next tick can exercise different work. Synchronous path requests also finish pending jobs first.

**Sources**  
Reachability.CanReach, StoreUtility.TryFindBestBetterStoreCellFor, PathFinder.FindPathNow  
WorkGiver_ConstructDeliverResources.NoReachableResourceFailedThisTick, PathFinder.FindPathNow

> [!note]- Earlier observation
> 1,000 successful reachability calls took 0.1749 ms and 1,000 successful storage queries took 1.5037 ms on one warm layout. Neither loop benchmarks path construction.

**Still open**  
The cache lifetime is known. Actual hit rate and CPU cost depend on requests.

## 39.04

- [ ] **Measure region, room, power and inventory cache invalidation**

Walkability changes dirty regions. Power connections have a separate update path. A wealth recount can therefore observe a different update boundary from path availability.

While playing, the wealth getter can reuse the previous count at exactly 5,000 ticks of age. The ordinary stale check uses greater than 5,000, so a read one tick later can recount. Forced recounts bypass this boundary. Walkability dirtying and power reconnection use separate notifications. The ordinary map update refreshes power connections, runs region cleanup and tries the room rebuild before updating glow. The rebuild exits when already working, disabled or clean. MapPostTick handles network ticking and resource counts separately. Resource counts have a periodic 204-tick gate in addition to event-driven updates. These units are update phases and game ticks, not milliseconds.

**Sources**  
RegionDirtyer.Notify_WalkabilityChanged, PowerNetManager.UpdatePowerNetsAndConnections_First, WealthWatcher.RecountIfNeeded  
WealthWatcher.RecountIfNeeded, WealthWatcher.ForceRecount, RegionDirtyer.Notify_WalkabilityChanged, PowerNetManager.UpdatePowerNetsAndConnections_First, Map.MapUpdate, Map.MapPostTick, RegionAndRoomUpdater.TryRebuildDirtyRegionsAndRooms, ResourceCounter.ResourceCounterTick

**Still open**  
Wall-clock costs are outside this code-only pass.

## 39.05

- [ ] **Track memory allocation, world pawn retention and cleanup**

The world pawn collector traces critical pawns, relationships and memories independently of the managed heap. A fall in total memory does not identify which world pawns were discarded.

World pawn cleanup compares the last successful pass with the current 15,000-tick bucket. A successful pass at 15,001 prevents another at 29,999. At 30,000 the test admits another pass. An active enumerator can span updates. This schedule concerns world pawn retention rather than the managed heap collector.

**Sources**  
WorldPawnGC.GetCriticalPawnReason, WorldPawnGC.AddAllRelationships, WorldPawnGC.AddAllMemories  
WorldPawnGC.WorldPawnGCTick, WorldPawnGC.PawnGCPass

**Still open**  
Allocation totals and the number of objects surviving a collection are runtime data.

## 39.06

- [ ] **Stress multi-map play, raids, fire and mass hauling**

Map-specific reservations and power networks mean a simultaneous incident on another map adds independent work. A three-pawn delivery does not establish a stress limit.

The update loop iterates the current map list. A second active map adds another MapUpdate call even if it is not the selected map. Neither the number of updates nor the number of threats identifies path jobs or fire cells processed on that map.

**Sources**  
ReservationManager.ExposeData, PowerNetManager.PowerNetsTick  
Game.UpdatePlay, Map.MapUpdate, PathFinder.ComputeWorkThisTick

**Still open**  
No stress-test throughput follows from the loop count.

## 39.07

- [ ] **Measure long-save load time and degradation over seasons**

Saving serializes the world and maps deeply. Loading also resolves references and initializes objects. A measured write duration cannot stand in for read time.

A pre-existing save is written via a replacement file. Loading additionally reconstructs references and invokes post-load callbacks. A larger world object graph can increase the amount of reconstruction even when only the same three colonists are visible.

**Sources**  
Game.ExposeData, GameDataSaveLoader.SaveGame, ScribeLoader.FinalizeLoading  
SafeSaver.Save, ScribeLoader.FinalizeLoading, Game.ExposeData

**Still open**  
A seasonal degradation rate requires older saves and measured loading times.

