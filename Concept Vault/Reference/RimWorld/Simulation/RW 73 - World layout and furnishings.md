# World layout and furnishings

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 73 - World layout and furnishings#73.01|73.01 · Where does the wreckage quest place its engine when a 20×20 site cannot fit?]]
- [[RW 73 - World layout and furnishings#73.02|73.02 · How does an outpost generator choose a location and turn the generated buildings into a derelict site?]]
- [[RW 73 - World layout and furnishings#73.03|73.03 · What does a procedural room keep intact before adding its furniture?]]
- [[RW 73 - World layout and furnishings#73.04|73.04 · Why can a generated room contain fewer furniture pieces than its requested count?]]
- [[RW 73 - World layout and furnishings#73.05|73.05 · How does a generated loot crate handle a blocked location or loot it cannot contain?]]
- [[RW 73 - World layout and furnishings#73.06|73.06 · When does a procedural scatter pass relax its placement rules or give up?]]
- [[RW 73 - World layout and furnishings#73.07|73.07 · Which placement rules survive when the preferred pawn spawn cell is blocked?]]

## 73.01

- [x] **Where does the wreckage quest place its engine when a 20×20 site cannot fit?**

1. Odyssey opens a gravship wreckage quest map after the elevation grid and reserved rectangles are available.
2. The generation step asks MapGenUtility for a clear 20×20 rectangle. A local validator rejects an edifice, terrain without Medium affordance, or overlap with a used rectangle. The helper enumerates elevation-constrained candidates, tests random inner rectangles, then tries grid-aligned inner offsets.
3. On success the engine spawns southeast of the selected rectangle center. Nearby craters, filth, chunks, corpses, panels and defenders use that origin. The engine receives the site quest tags and the rectangle expanded by eight is reserved after generation.

**Exceptions and recovery**  On failure this particular generator still spawns at map center and does not add the failed rectangle reservation. A blocked nearby prop search may give up before placing its full count. A failed rectangle search does not cancel the quest site's engine.

**Evidence**  `GenStep_GravshipWreckage.Generate, GenStep_GravshipWreckage.SpawnCraters, GenStep_GravshipWreckage.SpawnFilth, MapGenUtility.TryGetRandomClearRect, MapGenUtility.GetClearRects, MapGenUtility.ComputeLargestRects, GenSpawn.Spawn`

[Trace in browser](../Web/chains.html#73.01) · [GenStep_GravshipWreckage.Generate](../Web/index.html#lookup=GenStep_GravshipWreckage.Generate) · [GenStep_GravshipWreckage.SpawnCraters](../Web/index.html#lookup=GenStep_GravshipWreckage.SpawnCraters) · [GenStep_GravshipWreckage.SpawnFilth](../Web/index.html#lookup=GenStep_GravshipWreckage.SpawnFilth) · [MapGenUtility.TryGetRandomClearRect](../Web/index.html#lookup=MapGenUtility.TryGetRandomClearRect) · [MapGenUtility.GetClearRects](../Web/index.html#lookup=MapGenUtility.GetClearRects) · [MapGenUtility.ComputeLargestRects](../Web/index.html#lookup=MapGenUtility.ComputeLargestRects) · [GenSpawn.Spawn](../Web/index.html#lookup=GenSpawn.Spawn)

[[RW 22 - World and maps#22.06|Related investigation 22.06 · Check map edges, special sites and temporary maps]]

## 73.02

- [x] **How does an outpost generator choose a location and turn the generated buildings into a derelict site?**

1. An outpost map step can receive a defended rectangle, a forced outpost rectangle and optional post-processing parameters.
2. Without an existing RectOfInterest it searches for a clear rectangle nearest center, then tries the random rectangle helper. The validator rejects over 10% water, used-rectangle overlaps and overly distant centers. Placement derives a nearby rectangle unless a forced one was provided. BaseGen then processes a settlement symbol with faction, defenders and room settings.
3. With post-processing, the generator snapshots preexisting buildings and passes only new ones to PostProcessSettlement. Optional changes strip faction, drain fuel, age contained corpses and damage the placed buildings. An unfogged step also adds each placed-rectangle cell to unfog roots.

**Exceptions and recovery**  If all area searches fail before the generator obtains its reference rectangle, it logs and returns before making the outpost. When clearing ownership, turrets skip that per-building loop’s remaining operations. Optional wall protection removes ordinary walls from the damage pass.

**Evidence**  `GenStep_Outpost.Generate, GenStep_Outpost.GetOutpostRect, MapGenUtility.TryGetClosestClearRectTo, MapGenUtility.TryGetRandomClearRect, MapGenUtility.PostProcessSettlement, MapGenUtility.DamageBuildings, CompRefuelable.ConsumeFuel`

[Trace in browser](../Web/chains.html#73.02) · [GenStep_Outpost.Generate](../Web/index.html#lookup=GenStep_Outpost.Generate) · [GenStep_Outpost.GetOutpostRect](../Web/index.html#lookup=GenStep_Outpost.GetOutpostRect) · [MapGenUtility.TryGetClosestClearRectTo](../Web/index.html#lookup=MapGenUtility.TryGetClosestClearRectTo) · [MapGenUtility.TryGetRandomClearRect](../Web/index.html#lookup=MapGenUtility.TryGetRandomClearRect) · [MapGenUtility.PostProcessSettlement](../Web/index.html#lookup=MapGenUtility.PostProcessSettlement) · [MapGenUtility.DamageBuildings](../Web/index.html#lookup=MapGenUtility.DamageBuildings) · [CompRefuelable.ConsumeFuel](../Web/index.html#lookup=CompRefuelable.ConsumeFuel)

[[RW 22 - World and maps#22.04|Related investigation 22.04 · Follow generation step order for terrain, caves, resources and ruins]]

## 73.03

- [x] **What does a procedural room keep intact before adding its furniture?**

1. A generated layout assigns a room definition to one or more rectangles that may already include doors, walls and natural roof.
2. LayoutRoomDef delegates to RoomContentsWorker. FillRoom tries roofing, wall removal, terrain scatter, pre-fill parts, prefabs, edge and interior filling, scattered objects and wall attachments in that order. PostResolveContents invokes the separate post-fill part pass.
3. Planned roofing uses the configured or constructed roof but retains natural roof. Removable boundary walls are destroyed and unroofed only when they pass the room rule, are not beside a door and do not border a room whose rules protect that edge.

**Exceptions and recovery**  Missing room definition skips the main fill. A part participates only when its FillOnPost matches the invoked pass and its count or chance permits. Missing threat points default to 300 for that part calculation.

**Evidence**  `LayoutRoomDef.ResolveContents, LayoutRoomDef.PostResolveContents, RoomContentsWorker.FillRoom, RoomContentsWorker.PostFillRooms, RoomContentsWorker.SpawnRoof, RoomContentsWorker.RemoveWalls, RoomContentsWorker.TrySpawnParts`

[Trace in browser](../Web/chains.html#73.03) · [LayoutRoomDef.ResolveContents](../Web/index.html#lookup=LayoutRoomDef.ResolveContents) · [LayoutRoomDef.PostResolveContents](../Web/index.html#lookup=LayoutRoomDef.PostResolveContents) · [RoomContentsWorker.FillRoom](../Web/index.html#lookup=RoomContentsWorker.FillRoom) · [RoomContentsWorker.PostFillRooms](../Web/index.html#lookup=RoomContentsWorker.PostFillRooms) · [RoomContentsWorker.SpawnRoof](../Web/index.html#lookup=RoomContentsWorker.SpawnRoof) · [RoomContentsWorker.RemoveWalls](../Web/index.html#lookup=RoomContentsWorker.RemoveWalls) · [RoomContentsWorker.TrySpawnParts](../Web/index.html#lookup=RoomContentsWorker.TrySpawnParts)

[[RW 22 - World and maps#22.04|Related investigation 22.04 · Follow generation step order for terrain, caves, resources and ruins]]

## 73.04

- [x] **Why can a generated room contain fewer furniture pieces than its requested count?**

1. A room definition requests furnishings along an edge or inside the room with placement padding, orientation and occupancy constraints.
2. FillWithPadding shuffles room cells and rotations, optionally aligns the item to room geometry or snaps it to a size-based grid, then checks the complete candidate footprint. FillAroundEdges chooses an edge origin and alternates group offsets along the wall while enforcing containment and door clearance.
3. Successful spawns consume their placement cells and increment the placed count. Room filling checks for existing edifices. Nonstandable objects also require clearance beside the footprint, with the permitted boundary-wall exception in the edge algorithm.

**Exceptions and recovery**  A crowded room can exhaust candidates or abandon an edge group at its first invalid padded site. The requested count is an upper target. Wall-mounted placements separately try rotations through the actual placement workers and can skip an incompatible wall or occupied cell.

**Evidence**  `RoomContentsWorker.TryFillContents, RoomContentsWorker.TryPlaceWallAttachments, RoomGenUtility.FillWithPadding, RoomGenUtility.FillAroundEdges, RoomGenUtility.IsFillValidCell, RoomGenUtility.CanPlaceWallAttachment, RoomGenUtility.CanPlace`

[Trace in browser](../Web/chains.html#73.04) · [RoomContentsWorker.TryFillContents](../Web/index.html#lookup=RoomContentsWorker.TryFillContents) · [RoomContentsWorker.TryPlaceWallAttachments](../Web/index.html#lookup=RoomContentsWorker.TryPlaceWallAttachments) · [RoomGenUtility.FillWithPadding](../Web/index.html#lookup=RoomGenUtility.FillWithPadding) · [RoomGenUtility.FillAroundEdges](../Web/index.html#lookup=RoomGenUtility.FillAroundEdges) · [RoomGenUtility.IsFillValidCell](../Web/index.html#lookup=RoomGenUtility.IsFillValidCell) · [RoomGenUtility.CanPlaceWallAttachment](../Web/index.html#lookup=RoomGenUtility.CanPlaceWallAttachment) · [RoomGenUtility.CanPlace](../Web/index.html#lookup=RoomGenUtility.CanPlace)

[[RW 18 - Buildings and rooms#18.07|Related investigation 18.07 · Check furniture links, interaction spots and facility bonuses]]

## 73.05

- [x] **How does a generated loot crate handle a blocked location or loot it cannot contain?**

1. A generation worker requests one or more room crates with a rotated footprint, optional reward maker and optional signal.
2. SpawnCratesInRoom samples the count and repeatedly asks for a random room cell. IsValidCrateCell rejects an occupied footprint and an edifice just outside its edge. Accepted cells are spawned as the configured crate def.
3. With rewards enabled, the crate generates contents and attempts to accept each item without special effects. It assigns an optional opened signal. With rewards disabled, the crate opens immediately.

**Exceptions and recovery**  When no eligible room cell remains, the loop stops without forcing the remaining crate count. Things the reward crate cannot accept are destroyed, rather than being placed on the surrounding floor by this method.

**Evidence**  `RoomGenUtility.SpawnCratesInRoom, LayoutRoom.TryGetRandomCellInRoom, RoomGenUtility.IsValidCrateCell, RoomGenUtility.SpawnCrate, Building_Crate.Open`

[Trace in browser](../Web/chains.html#73.05) · [RoomGenUtility.SpawnCratesInRoom](../Web/index.html#lookup=RoomGenUtility.SpawnCratesInRoom) · [LayoutRoom.TryGetRandomCellInRoom](../Web/index.html#lookup=LayoutRoom.TryGetRandomCellInRoom) · [RoomGenUtility.IsValidCrateCell](../Web/index.html#lookup=RoomGenUtility.IsValidCrateCell) · [RoomGenUtility.SpawnCrate](../Web/index.html#lookup=RoomGenUtility.SpawnCrate) · [Building_Crate.Open](../Web/index.html#lookup=Building_Crate.Open)

[[RW 22 - World and maps#22.06|Related investigation 22.06 · Check map edges, special sites and temporary maps]]

## 73.06

- [x] **When does a procedural scatter pass relax its placement rules or give up?**

1. A scatter generation step passes its map-level gates and requests objects near center, near the player start, or in map interior.
2. Generate computes the desired count and tries to find distinct valid locations under the primary validator. If a search reports failure and fallback validators exist, it retries with useFallback true. In that mode configured minimum distance tests to the center are omitted and the fallback validators replace the original set.
3. Successful scatter cells enter usedSpots, so later objects still respect spacing. Shared standability, roof and fog gates remain. Once fallback is chosen, the remainder of that generation call continues in fallback mode.

**Exceptions and recovery**  Without fallback validators, or when the fallback search also fails, the call returns early. The near-player-start route calls RandomClosewalkCellNear, which may return its root when no candidate passes, and then reports success to the scatter loop. This route does not exercise the normal reported-failure fallback.

**Evidence**  `GenStep_Scatterer.Generate, GenStep_Scatterer.ShouldSkipMap, GenStep_Scatterer.TryFindScatterCell, GenStep_Scatterer.CanScatterAt, GenStep_Scatterer.NearUsedSpot, CellFinder.RandomClosewalkCellNear`

[Trace in browser](../Web/chains.html#73.06) · [GenStep_Scatterer.Generate](../Web/index.html#lookup=GenStep_Scatterer.Generate) · [GenStep_Scatterer.ShouldSkipMap](../Web/index.html#lookup=GenStep_Scatterer.ShouldSkipMap) · [GenStep_Scatterer.TryFindScatterCell](../Web/index.html#lookup=GenStep_Scatterer.TryFindScatterCell) · [GenStep_Scatterer.CanScatterAt](../Web/index.html#lookup=GenStep_Scatterer.CanScatterAt) · [GenStep_Scatterer.NearUsedSpot](../Web/index.html#lookup=GenStep_Scatterer.NearUsedSpot) · [CellFinder.RandomClosewalkCellNear](../Web/index.html#lookup=CellFinder.RandomClosewalkCellNear)

[[RW 22 - World and maps#22.04|Related investigation 22.04 · Follow generation step order for terrain, caves, resources and ruins]]

## 73.07

- [x] **Which placement rules survive when the preferred pawn spawn cell is blocked?**

1. A site worker requests a safe insertion cell near a known point or around a generated rectangle.
2. With a preferred point, TryFindSpawnCellAroundOrNear calls the pawn spawn finder with radius ten. The finder first returns an empty standable root. Its next three searches double radius and require standability, no current pawn, matching fog exposure, no closed-door passage and the optional validator.
3. If those attempts fail, it expands a closewalk search from the initial radius plus one. With no preferred point, the site helper picks a standable unfogged cell in the eight-cell surrounding rectangle outside the original footprint.

**Exceptions and recovery**  The broad closewalk fallback still needs standable reachable space, but the call omits the original fog, pawn occupancy and extra-validator predicate. The try method returns false if even that fails. The separate convenience wrapper can return the original root despite failure.

**Evidence**  `SiteGenStepUtility.TryFindSpawnCellAroundOrNear, CellFinder.TryFindRandomSpawnCellForPawnNear, CellFinder.TryFindRandomReachableNearbyCell, CellFinder.TryRandomClosewalkCellNear, CellFinder.RandomSpawnCellForPawnNear, CellFinder.TryFindRandomCellInsideWith`

[Trace in browser](../Web/chains.html#73.07) · [SiteGenStepUtility.TryFindSpawnCellAroundOrNear](../Web/index.html#lookup=SiteGenStepUtility.TryFindSpawnCellAroundOrNear) · [CellFinder.TryFindRandomSpawnCellForPawnNear](../Web/index.html#lookup=CellFinder.TryFindRandomSpawnCellForPawnNear) · [CellFinder.TryFindRandomReachableNearbyCell](../Web/index.html#lookup=CellFinder.TryFindRandomReachableNearbyCell) · [CellFinder.TryRandomClosewalkCellNear](../Web/index.html#lookup=CellFinder.TryRandomClosewalkCellNear) · [CellFinder.RandomSpawnCellForPawnNear](../Web/index.html#lookup=CellFinder.RandomSpawnCellForPawnNear) · [CellFinder.TryFindRandomCellInsideWith](../Web/index.html#lookup=CellFinder.TryFindRandomCellInsideWith)

[[RW 22 - World and maps#22.05|Related investigation 22.05 · Test spawn safety, fog and reveal triggers]]

