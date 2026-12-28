# Construction

<!-- chains start -->
**Follow the simulation**

- [[RW 49 - Storage and hauling#49.01|49.01 · How does a shelf keep its settings from blueprint through completion?]]
- [[RW 49 - Storage and hauling#49.02|49.02 · How do cancellation and failed construction differ for linked storage that is still being built?]]
- [[RW 49 - Storage and hauling#49.10|49.10 · How can an in-flight material delivery survive another pawn turning its blueprint into a frame?]]
- [[RW 55 - Construction and utilities#55.01|55.01 · When does a valid blueprint produce a blocker-removal job instead of placement failing?]]
- [[RW 55 - Construction and utilities#55.02|55.02 · Can a replacement tear down the old building without guaranteeing its successor?]]
- [[RW 55 - Construction and utilities#55.03|55.03 · What happens when an install blueprint loses its original crate or reinstallation target?]]
- [[RW 55 - Construction and utilities#55.04|55.04 · What does FullRefund do to objects under a newly completed footprint?]]
- [[RW 55 - Construction and utilities#55.05|55.05 · How does removing a floor invalidate a building plan without directly cancelling it?]]
- [[RW 66 - Shared caches and delayed work#66.02|66.02 · Can the first construction query change the answer for a second material quantity?]]
- [[RW 66 - Shared caches and delayed work#66.03|66.03 · Why might several blueprints trigger only one failed material search?]]
- [[RW 66 - Shared caches and delayed work#66.06|66.06 · Why can a damaged building be indexed but receive no repair order?]]
- [[RW 77 - Bills and design tools#77.06|77.06 · Why does Place Blueprints on a monument sometimes create only part of the plan?]]
- [[RW 84 - Footprints and visual placement#84.01|84.01 · How does a rotated multi-cell object move between cell-grid entries?]]
- [[RW 84 - Footprints and visual placement#84.02|84.02 · Does a billiards table need clear diagonal corners as well as clear sides?]]
- [[RW 84 - Footprints and visual placement#84.07|84.07 · What happens to smoothing orders when a solid building appears or disappears over their cells?]]
- [[RW 88 - Storage and bill exceptions#88.05|88.05 · Why can a queued construction order decline to reuse material already in the builder's hands?]]
- [[RW 88 - Storage and bill exceptions#88.06|88.06 · Why can dispatching material for one new floor first strip a different floor nearby?]]
- [[RW 93 - Designations and item indexing#93.01|93.01 · How does smoothing become indexed work and what happens when its wall disappears?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 43 - Work and machines#43.04|43.04 · What does a deep drill spend when a miner produces a portion or the deposit runs out?]]
- [[RW new 43 - Work and machines#43.05|43.05 · How does a paint designation consume dye and change an existing structure or floor?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - index|Related chapter]] · 10 of 10 resolved

## 06.01

- [x] **Check placement footprints, rotation, terrain and clearance**

Preview validation checks a rotated occupied rectangle, terrain support, placement interactions and blockers before creating the build blueprint.

The preview rotates the complete footprint and interaction cell offsets, checks edge and terrain restrictions and evaluates each configured placement worker. A cooler fails when its rotated hot or cold side is impassable or occupied by an impassable frame. A geothermal building can require the geyser's actual origin cell and explicitly permit placement over it.

**Sources**  
GenConstruct.CanPlaceBlueprintAt_NewTemp / CanBuildOnTerrain / InteractionCellStandable  
GenConstruct.CanPlaceBlueprintAt_NewTemp, InteractionCellStandable, PlaceWorker_Cooler.AllowsPlacing, PlaceWorker_OnSteamGeyser.AllowsPlacing, ForceAllowPlaceOver

> [!note]- Earlier observation
> The placement report accepted a clear cell and rejected an identical overlapping wall.

**Resolved** · Traced

## 06.02

- [x] **Test interactions with trees, roofs, loose items and existing walls**

Placement and construction obstruction are separate. Build work can issue a plant-cutting job for a blocker if the pawn is willing and able. Constructing can also clear loose objects or remove blocking buildings depending on blocker type.

A permissible obstruction can survive placement and produce a separate prerequisite job at construction time. A growing plant can yield a cut job. Buildings can require deconstruction and loose items can require moving aside. An overhead roof has separate checks from a spawned blocker. A blueprint can be placed over haulable items. An impassable plant can prevent placement unless the building allows it, while an allowed constructible can later trigger a cut job if the pawn is willing and can reach and reserve the plant. A terrain replacement must preserve the affordance required by a building or pending frame above it. Wall overlap is restricted to specified classes, and roof construction uses a separate area designation.

**Sources**  
GenConstruct.BlocksConstruction / HandleBlockingThingJob / CanPlaceBlueprintOver  
GenConstruct.CanPlaceBlueprintOver, HandleBlockingThingJob, BlocksConstruction, GenConstruct.CanPlaceBlueprintOver, HandleBlockingThingJob, Designator_AreaBuildRoof

**Resolved** · Traced

## 06.03

- [x] **Trace blueprint to frame to finished structure**

An order creates a blueprint. The construction workflow converts it to a frame for material delivery and work. The frame tracks its resource container and WorkLeft, then completes into the built object.

Blueprint, frame and completed object are different map objects. The frame owns a material container and work count. Completing it consumes the frame and creates a result at its position and rotation. Retaining the same coordinates does not imply object ID continuity.

**Sources**  
GenConstruct.PlaceBlueprintForBuild / Blueprint / Frame.CompleteConstruction  
GenConstruct.PlaceBlueprintForBuild, Blueprint.TryReplaceWithSolidThing, Frame.CompleteConstruction

**Resolved** · Traced

## 06.04

- [x] **Order material deliveries across adjacent blueprints**

A material job starts with a reachable source and can add resources within five cells of it. Compatible nearby build targets can share a delivery queue.

The main build delivery picks additional resource stacks near the first stack within five cells and valid same-material targets within eight cells of the first project. It selects target B by the lowest flat Manhattan distance from the first resource stack, while target C remains the original project. The other targets become the destination queue, with no extra geometric sort in this job creator. Before dispatch, spare supply on a terrain project can cause a nearby qualifying floor within three cells to receive a RemoveFloor job first. See 88.06. Before dispatch, spare supply on a terrain project can cause a nearby qualifying floor within three cells to receive a RemoveFloor job first. See 88.06.

**Sources**  
WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor / FindAvailableNearbyResources / FindNearbyNeeders  
WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor, FindAvailableNearbyResources, FindNearbyNeeders

**Resolved** · Traced

## 06.05

- [x] **Test partial frames and shared material shortages**

Frames report need net of deposited stock and separately expose need with en-route deliveries. DeliverResource limits cargo by availability, capacity and combined need.

A plan requiring 20 items with six deposited reports 14 outstanding. If nine more are en route, a different worker sees five remaining. The en-route method clamps after subtraction and can exclude that worker's own claim.

**Sources**  
Frame.ThingCountNeeded / ThingCountNeededWithEnroute / WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor  
Frame.ThingCountNeeded, ThingCountNeededWithEnroute

**Resolved** · Traced

## 06.06

- [x] **Compare construction priorities and skill gates**

Construction checks skill eligibility and whether the pawn can reserve and work the target. Work types and priority determine which construction work giver is tried first.

Construction checks the Construction and Artistic prerequisites when its checkSkills flag is on. The nearby-needer test specifically sets checkSkills false when constructing a haul queue. A pawn able to assist with delivery need not qualify to finish the build.

**Sources**  
GenConstruct.CanConstruct / Pawn_WorkSettings / WorkGiverDefs  
GenConstruct.CanConstruct, WorkGiver_ConstructDeliverResources.IsNewValidNearbyNeeder

**Resolved** · Traced

## 06.07

- [x] **Block access during the last wall placement**

Construction asks for a valid adjacent touch position. Removing the last such position can prevent further work. The rotating interaction footprint matters independently for usable buildings.

The first pass checks eight-way adjacency, destination suitability, reachability to the standing cell and immediate Touch reachability from it. A fallback checks walkability and reachability in random order without the first pass’s immediate-touch check. If enclosing the frame makes all adjacent cells unreachable, both passes fail.

**Sources**  
GenConstruct.CanTouchTargetFromValidCell / InteractionCellStandable  
GenConstruct.CanTouchTargetFromValidCell, RCellFinder.TryFindGoodAdjacentSpotToTouch

**Resolved** · Traced

## 06.08

- [x] **Trace failed construction, salvage, cancellation and refunds**

A failed frame is destroyed using FailConstruction mode and can be replaced with a blueprint that preserves stuff, faction and style. Cancellation has separate destruction semantics.

For six units deposited in a frame, cancellation or deconstructing the frame returns all six. Failed construction returns three and can recreate a blueprint. A single deposited unit survives failure because the failure calculator returns at least one per stored stack. Deconstructing a completed building uses that def’s resource fraction and its adjusted cost list instead.

**Sources**  
Frame.FailConstruction / Frame.Destroy / Designator_Cancel  
Frame.FailConstruction, GenLeaving.GetBuildingResourcesLeaveCalculator, DoLeavingsFor

**Resolved** · Traced

## 06.09

- [x] **Test reinstalling, uninstalling and minified buildings**

Install blueprints can point to a minified item or an existing building for reinstallation. Delivery must reserve the linked item or building.

Uninstall is a designated removal job whose completion invokes Uninstall on the source building. Reinstall instead builds an install blueprint linked to the original building, while ordinary install can reference its minified instance. The install giver refuses a source already carried, forbidden, unreachable or already reserved and issues a HaulToContainer job when it passes.

**Sources**  
GenConstruct.PlaceBlueprintForInstall / PlaceBlueprintForReinstall / WorkGiver_ConstructDeliverResources.InstallJob  
JobDriver_Uninstall.FinishedRemoving, GenConstruct.PlaceBlueprintForInstall, PlaceBlueprintForReinstall, WorkGiver_ConstructDeliverResources.InstallJob

**Resolved** · Traced

## 06.10

- [x] **Compare repairs, auto-rebuild, smoothing, mining and deconstruction**

Repair, smooth, mine and deconstruct have distinct work giver/job definitions. Auto-rebuild is considered after destruction, with frame storage members able to preserve settings when replacement is created.

Within ordinary Construction work for these givers, deconstruct at priority 50 precedes repair at 40, smooth floor at 20 and smooth wall at 10 when each is eligible. Mining is a different work type, so its giver priority 100 does not outrank Construction by itself. With equal pawn priority, Core Construction natural priority 900 precedes Mining 600. Auto-rebuild is evaluated separately after KillFinalize and requires a valid researched player blueprint in a Home cell.

**Sources**  
Core WorkGiverDefs / ThingUtility.CheckAutoRebuildOnDestroyed / Frame.Destroy  
Core WorkGivers.xml, WorkTypes.xml, Pawn_WorkSettings.CacheWorkGiversInOrder, ThingUtility.CheckAutoRebuildOnDestroyed

**Resolved** · Traced

