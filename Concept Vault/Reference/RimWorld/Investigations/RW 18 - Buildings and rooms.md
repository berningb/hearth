# Buildings and rooms

<!-- chains start -->
**Follow the simulation**

- [[RW 58 - Map changes and hazards#58.04|58.04 · Why can ground glow differ from the visual brightness of the lamp?]]
- [[RW 58 - Map changes and hazards#58.06|58.06 · Can dirt spill sideways when a tile cannot hold more of its own filth?]]
- [[RW 58 - Map changes and hazards#58.07|58.07 · How does a pawn with serious temperature injury find shelter?]]
- [[RW 58 - Map changes and hazards#58.08|58.08 · Which part of a roof collapse damages occupants, and when is the roof tile cleared?]]
- [[RW 66 - Shared caches and delayed work#66.04|66.04 · Why does closing a room sometimes create no roof work?]]
- [[RW 66 - Shared caches and delayed work#66.05|66.05 · Why can newly included dirt wait even with a free cleaner?]]
- [[RW 73 - World layout and furnishings#73.04|73.04 · Why can a generated room contain fewer furniture pieces than its requested count?]]
- [[RW 77 - Bills and design tools#77.09|77.09 · How does a sketch suggest roofing for closed rooms without roofing an open courtyard?]]
- [[RW 91 - Hostility and targeting#91.08|91.08 · What distinguishes a skyfaller punching a roof from its actual impact?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - rooms|Related chapter]] · 7 of 7 resolved

## 18.01

- [x] **Rebuild room boundaries after doors, holes and walls change**

Region rebuilding regenerates dirty cells, groups regions into districts, joins eligible districts into rooms and notifies affected rooms. Temperature and vacuum can be recovered from cached averages.

The rebuild first handles dirty regions, then creates or updates rooms and forwards changes to temperature and vacuum state. A change to thermal connectivity can follow a rebuild even when the wall adjacency being examined looks unchanged. Dirty cells regenerate regions first. The updater groups contiguous regions into districts, creates or attaches them to existing districts, then groups new and reused districts into contiguous rooms and creates or attaches those rooms. It finishes by notifying affected districts and rooms and recomputing temperature and vacuum. A topology change is not required to discard every old room identity.

**Sources**  
RegionAndRoomUpdater.TryRebuildDirtyRegionsAndRooms; CreateOrUpdateRooms; NotifyAffectedDistrictsAndRoomsAndUpdateTemperatureVacuum  
RegionAndRoomUpdater.TryRebuildDirtyRegionsAndRooms, RegionAndRoomUpdater.NotifyAffectedDistrictsAndRoomsAndUpdateTemperatureVacuum, RegionAndRoomUpdater.TryRebuildDirtyRegionsAndRooms, RegionAndRoomUpdater.CreateOrUpdateRooms

**Resolved** · Traced

## 18.02

- [x] **Trace room role, wealth, cleanliness and impressiveness**

Room stats and roles recalculate separately from occupancy. Impressiveness uses 65% of the mean and 35% of the weakest scaled factor. Positive cleanliness beyond neutral gives no additional bonus in that calculation.

Room stats and role are marked dirty and refreshed on demand. Border cells have a separate 120-tick cache. A furniture addition can change the role when the role getter resolves dirtiness, independently of the cached border-cell list. Wealth, beauty, space and cleanliness enter via wealth/1500, beauty/3, space/125 and 1 + min(cleanliness, 0)/2.5. Magnitudes over one are logarithmically compressed. The resulting score blends 65% mean and 35% minimum, then moves 75% toward five times the space factor if above that threshold. Wealth 1,500, beauty 3, space 25 and cleanliness 0 yield factors 1, 1, 0.2 and 1 and an impressiveness score of 59. MaxBy updates its winner only for a strictly greater score, so equal scores favor the first room role in definition order. An improper room or one with more than 60 regions takes None.

**Sources**  
Room.UpdateRoomStatsAndRole; RoomStatWorker_Impressiveness.GetScore; RoomStatWorker_Cleanliness.GetScore  
Room.UpdateRoomStatsAndRole, Room cachedBorderCellsTick, RoomStatWorker_Impressiveness.GetScore, RoomStatWorker_Impressiveness.GetFactor, RoomStatWorker_Impressiveness.GetScore, Room.UpdateRoomStatsAndRole, GenCollection.MaxBy

**Resolved** · Traced

## 18.03

- [x] **Measure temperature transfer through walls, doors and vents**

Outdoor rooms receive ambient temperature directly. Other rooms sample boundary cells, scale their wall exchange by cell count and account for roof-specific heat transfer. Doorways use a separate equalization branch.

Wall exchange samples ceil(20% of equalize cells) from a cycling list each 120 ticks. The sampled mean temperature difference is multiplied by total equalize cells × 120 × 0.00017 and divided by room size. Doubling area with the same boundary samples halves that term. Doors collect neighboring rooms in four cardinal directions at distinct open and closed intervals. Active vents operate on rare ticks, look in only the two facing directions and use rate 14. Equal 20-cell rooms at 0 and 20 °C shift by +7 and −7 °C per unconstrained vent update. Each shift is limited by room size and a no-overshoot check.

**Sources**  
RoomTempTracker.EqualizeTemperature; RoomTempTracker.RegenerateEqualizeCells  
RoomTempTracker.RegenerateEqualizeCells, RoomTempTracker.EqualizeTemperature, Building_Door.Tick, Building_Vent.TickRare, GenTemperature.EqualizeTemperaturesThroughBuilding

**Resolved** · Traced

## 18.04

- [x] **Test roof support, collapse chains and injury**

Roof support is a flood-fill over roofed cells within 6.9 cells, probing cardinal neighbors for supports. Distance alone cannot bridge a discontinuity in the roof.

Support is found by flooding roof-connected cells and looking for a roof-holding edifice on a flooded cell or cardinal neighbor. Both the flood and candidate support must stay within 6.9 cells of the checked tile. An isolated pillar inside the radius can fail if roof continuity is lost. Holder removal buffers collapsible tiles failing support range and scans adjacent disconnected roof components. Resolution drops the buffered cells and clears the list. The thin-roof branch rolls Crush damage and vanishing roofs clear the tile. Thick roof can inflict fatal Crush and spawn its configured collapse leaving.

**Sources**  
RoofCollapseUtility.WithinRangeOfRoofHolder; RoofCollapseUtility.RoofMaxSupportDistance  
RoofCollapseUtility.WithinRangeOfRoofHolder, RoofCollapseCellsFinder.ProcessRoofHolderDespawned, RoofCollapseBufferResolver.CollapseRoofsMarkedToCollapse, RoofCollapserImmediate.DropRoofInCells

**Resolved** · Traced

## 18.05

- [x] **Measure lighting, darkness and work penalties**

Light on the ground is a computed map value. Plants apply a light growth multiplier while pawn activity can use a separate glow-derived stat. Plant and task thresholds should be measured independently.

Light-sensitive work stats sample the thing's cell glow with a configured curve, while plant growth queries its own species light curve. Identical glow can produce different speed ratios across work and growth even at the same cell. WorkSpeedGlobal multiplies an affected pawn by 0.80 at zero glow, reaches 1.00 at 0.30 glow and gives 0.90 halfway at 0.15. The installed definition asks to ignore the glow part for blindness and darkness preference. Plant growth independently uses a species curve from minimum to optimal glow, so the same tile need not yield that work-speed factor for agriculture.

**Sources**  
GlowGrid; Plant.GrowthRateFactor_Light; StatPart_Glow  
StatPart_Glow.TransformValue, StatPart_Glow.FactorFromGlow, Plant.GrowthRateFactor_Light, Stats_Pawns_WorkGeneral.xml, StatPart_Glow.ActiveFor, StatPart_Glow.FactorFromGlow, PlantUtility.GrowthRateFactorFor_Light

**Resolved** · Traced

## 18.06

- [x] **Trace dirt creation, cleaning priority and sterility**

Cleanliness sums terrain, filth and contributions from objects, then divides by size. Stack count can change the result for the same occupied cell.

Cleaning eligibility is checked through the filth work giver, while cleanliness is a room-score read. Creating cleanable filth does not assign an immediate cleaner. Eligibility and dirty-score effects may therefore become visible on different updates. Cleanliness divides the sum of each eligible contained or adjacent item's cleanliness times stack count plus each cell's terrain cleanliness by area. Adding filth with a total modifier of −4 to 20 cells lowers the score by 0.2, holding room size and all other inputs fixed. An ordinary cleaning target needs to be in the home area, unfogged, reservable and at least 600 ticks after its last thickening. Cleaning can queue more filth and sorts sufficiently large queues by squared distance to the pawn. The room cleanliness calculation can already include that fresh filth before it becomes a cleaning target. Movement can pick up dirt from terrain, thin existing filth and later redeposit carried filth. FilthMaker thickens a matching pile or spawns a new one. The cleaning scanner requires Home area, unfogged filth, reservation and at least 600 ticks since thickening, and sorts batches of five or more by squared distance. SterileTile contributes +0.6 per tile before averaging and divides cleaning progress by 0.6, so equal filth requires 60% as long as on 1.0 terrain. Cleaning a tile does not itself grant the room the +0.6 terrain modifier.

**Sources**  
RoomStatWorker_Cleanliness.GetScore; WorkGiver_CleanFilth; FilthMaker  
FilthMaker.TryMakeFilth, WorkGiver_CleanFilth, RoomStatWorker_Cleanliness.GetScore, RoomStatWorker_Cleanliness.GetScore, WorkGiver_CleanFilth.HasJobOnThing, WorkGiver_CleanFilth.JobOnThing, RoomStatWorker_Cleanliness.GetScore, Pawn_FilthTracker.Notify_EnteredNewCell, Pawn_FilthTracker.TryPickupFilth, FilthMaker.TryMakeFilth, WorkGiver_CleanFilth.HasJobOnThing, WorkGiver_CleanFilth.JobOnThing, JobDriver_CleanFilth, RoomStatWorker_Cleanliness.GetScore, Terrain_Floors.xml

**Resolved** · Traced

## 18.07

- [x] **Check furniture links, interaction spots and facility bonuses**

Research facilities must be linked to an appropriate bench to satisfy project checks. A pawn also needs a reachable and reservable interaction target to work there.

A research project can reject a bench for missing a linked facility even after the work giver finds the bench. Blocking the interaction spot can separately keep a pawn from exercising a bench that still satisfies the project's facility requirement. For facilities without special adjacency rules, link range uses distance between rotated true centers including altitude. A maximum distance is inclusive. Competing facilities of the same definition favor the nearer one, then lower X, then lower Z. Research requires every named facility to be both linked and active. An extra facility of the same definition must win the distance then coordinate tie-break or satisfy separate link capacity. Research uses exact required active facility defs. For ordinary beds, adjacent, head-adjacent and head-facing variants override the normal distance test according to the comp properties. An occupied interaction target therefore remains a distinct reason a pawn cannot use an otherwise fully linked building.

**Sources**  
ResearchProjectDef.CanBeResearchedAt; CompAffectedByFacilities; WorkGiver_Researcher.HasJobOnThing  
ResearchProjectDef.CanBeResearchedAt, CompAffectedByFacilities, WorkGiver_Researcher.HasJobOnThing, CompAffectedByFacilities.CanPotentiallyLinkTo_Static, CompAffectedByFacilities.IsBetter, ResearchProjectDef.CanBeResearchedAt, CompAffectedByFacilities.CanPotentiallyLinkTo_Static, CompAffectedByFacilities.IsBetter, ResearchProjectDef.CanBeResearchedAt, WorkGiver_Researcher.HasJobOnThing

**Resolved** · Traced

