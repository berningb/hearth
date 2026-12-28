# Odyssey

<!-- chains start -->
**Follow the simulation**

- [[RW 54 - Expansion interactions#54.05|54.05 · Can Odyssey fishing produce Biotech or Anomaly items instead of a fish?]]
- [[RW 58 - Map changes and hazards#58.05|58.05 · How do fish populations follow a terrain edit that connects or disconnects water?]]
- [[RW 70 - Expansion devices and rescue#70.01|70.01 · What does ordering a colonist to pilot the Odyssey gravship actually start?]]
- [[RW 70 - Expansion devices and rescue#70.02|70.02 · When does the Odyssey destination picker charge fuel and what happens if the player declines the settlement warning?]]
- [[RW 75 - Shuttles and quest objects#75.04|75.04 · Can a shuttle refuse a passenger while seats look empty?]]
- [[RW 75 - Shuttles and quest objects#75.05|75.05 · Why can a passenger leave a stationary shuttle without a launch?]]
- [[RW 85 - Signals and event dispatch#85.07|85.07 · What changes with each Cerebrex stabilizer destruction and with the final core choice?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - odyssey|Related chapter]] · 8 of 9 resolved

## 33.01

- [x] **Trace engine acquisition, substructure and extension limits**

An early distress quest offers the engine. Subsequent quests offer gravcores and gravlite extensions. Substructure discovery builds a connected cell set bounded by configured capacity and an optional footprint constraint.

The scan starts from the engine position and accepts only in-bounds substructure. With footprint validation enabled, a cell requires coverage by a valid spawned footprint component. A remote engine extension contributes no cells when no qualifying contiguous path reaches it. Mechanoid Signal generates incoming chunks with an engine and ends on its inspection signal. Wreckage instead requires Basic Gravtech unless the scenario disabled the signal, rejects already owning an engine, and creates a claimable site. The scenario named The Gravship starts by gravship arrival. The engine's base support is 500 cells and a linked extender contributes 250 through its facility stat offset. Valid floor count is limited by the SubstructureSupport stat and a contiguous flood fill inside the engine or extender footprints.

**Sources**  
Script_GravShip.xml and GravshipUtility.GetConnectedSubstructure  
GravshipUtility.GetConnectedSubstructure / InsideFootprint / Script_GravShip.xml, QuestNode_Root_MechanoidSignal.RunInt, QuestNode_Root_Gravship_Wreckage.TestRunInt, Scenarios.xml, Buildings_Gravship.xml, Building_GravEngine.UpdateSubstructureIfNeeded, GravshipUtility.GetConnectedSubstructure

**Resolved** · Traced

## 33.02

- [x] **Test disconnected tiles, ownership and launch blockers**

The scan takes an explicit maximum and can require cells inside the footprint. Flight independently needs the selected engine, usable facilities and fuel.

Removing the only qualifying bridge breaks the flood-fill path even if each island is inside a footprint. An unspawned engine returns an empty result. Route fuel eligibility and powered facility checks occur separately from this geometry. The engine checks pocket-map prohibition, zero valid cells, disconnected console, fuel below 10, nonpositive launch distance and cooldown in that order. Thus a disconnected console is reported before fuel. The destination path has its own later minimum fuel floor of 50. Removing the only substructure bridge can disconnect the console while leaving a nonempty valid engine footprint.

**Sources**  
GravshipUtility.GetConnectedSubstructure and Dialog_BeginGravshipLaunch  
GravshipUtility.GetConnectedSubstructure / Dialog_BeginGravshipLaunch, Building_GravEngine.CanLaunch / TryGetPathFuelCost

**Resolved** · Traced

## 33.03

- [x] **Calculate fuel, range, passengers and cargo eligibility**

Fuel combines any layer transfer charge with distance, per-tile cost and multipliers, with a base minimum of 50. Cargo filtering is separate and excludes motes, skyfallers and definitions that disable ship transfer.

With same-layer distance 3, distance factor 1 and base cost 10, the raw 30 cost rises to the 50 fuel floor. At distance 8 the same defaults yield 80. The origin and destination cache does not include changed fuel arguments, so back-to-back custom calls can reuse the earlier value. TotalFuel sums usable spawned facilities marked providesFuel. Fuel consumption draws a proportional share from each active tank. For an 80-unit route with total fuel 200, a 120-unit tank contributes 48 and an 80-unit tank contributes 32. The launch ritual separately offers boarding for colony animals and mechs and removal of nonhostile visitors. Boarding requests do not replace the collection step. Route calculation adds layer connection cost where applicable, then destination-layer distance factor times tile distance and per-tile fuel, with a 50-fuel floor. Active fuel tanks spend the same fraction of their current contents, so a 100-fuel trip from tanks containing 300 and 200 spends 60 and 40. A pawn or object is selected at its origin cell on valid substructure, with allowed attached buildings carried too. Nonportable definitions, motes and skyfallers are skipped, and ordinary ethereal things are excluded except blueprints and frames. Carried objects are dropped and taken into the ship record if possible.

**Sources**  
GravshipUtility.TryGetPathFuelCost and RimWorld.Planet.Gravship.ShouldBringOnGravship  
GravshipUtility.TryGetPathFuelCost / MaxDistForFuel, Building_GravEngine.TotalFuel / ConsumeFuel / RitualBehaviorWorker_GravshipLaunch.TryExecuteOn / Gravship.AddThing, GravshipUtility.TryGetPathFuelCost, Building_GravEngine.ConsumeFuel, Building_GravEngine.FuelPerTile, Gravship.CopyCellContents, Gravship.ShouldBringOnGravship, Gravship.AddThing

**Resolved** · Traced

## 33.04

- [x] **Measure landing footprint, obstacles, damage and recovery**

Placement reconstructs rotated ship coordinates and has a roof-removal policy. Landing outcome definitions can independently alter buildings, cooldown, thrusters or pawn health.

Rotation operates on recorded relative coordinates. Roof removal is a separate placement policy and outcome workers run after footprint validation. A legal footprint can therefore still land with damage or a longer cooldown. Under NaturalRockOnly placement clearing, a proper room's roof survives the clearing test. Other clear modes return true for removal. Engine overheating adds a random 120,000–239,999 ticks to the existing launch cooldown, and a thruster breakdown samples thruster facilities before invoking breakdown on those with the required component. The selected origin is adjusted by rotation and each footprint cell must be in bounds, outside the no-build edge and protected rectangles, unroofed and unfogged, then pass object, pawn and terrain checks. At least one footprint cell must be non-space terrain. A landing can still roll a weighted negative outcome after geometric approval. Minor crash rolls 25–30 crush damage within a 5.9–11.9 radius once to each building in range of a randomly chosen thruster, overheating adds 120,000–240,000 cooldown ticks and flesh passengers can receive grav nausea. Aborting searches progressively wider ranges for an alternate tile and doubles the negative-outcome probability input.

**Sources**  
RimWorld.Planet.Gravship.GetPlacementValues, GravshipPlacementUtility.ShouldRemoveRoof and LandingOutcomes.xml  
Gravship.GetPlacementValues / GravshipPlacementUtility.ShouldRemoveRoof / LandingOutcomes.xml, GravshipPlacementUtility.ShouldRemoveRoof / LandingOutcomeWorker_OverheatedGravEngine.ApplyOutcome / LandingOutcomeWorker_ThrusterBreakdown.ApplyOutcome, Designator_MoveGravship.ValidGravshipLocation, Designator_MoveGravship.IsValidCell, WorldComponent_GravshipController.LandingEnded, WorldComponent_GravshipController.AbortLanding, LandingOutcomeWorker_MinorGravshipCrash.ApplyOutcome, LandingOutcomeWorker_OverheatedGravEngine.ApplyOutcome, LandingOutcomeWorker_GravNausea.ApplyOutcome

**Resolved** · Traced

## 33.05

- [x] **Track launched rooms, contents, zones, power and active jobs**

Ship construction copies supported terrain, roofing, indoor room temperature and vacuum, storage links, valid area cells, and relevant zones. Placement separately restores recorded power state. Bill destinations may need refreshing.

Area transfer copies only active cells present among engine floors and subtracts the launch origin. A storage group is included only once a moved member is found, so a detached shelf can stay behind even though the group continues on the ship. Ship cargo recording saves each moved power trader's on/off state. It preserves the actual connection parent only if that parent also sits on valid substructure. A carried thing can be dropped before collection. A dropped stack that merges away ceases to exist as the original object and the resulting thing must still qualify for collection. Takeoff snapshots relative floors, roofs, gases and one temperature/vacuum sample for each enclosed room. It transfers zones and clips area cells to moved floor. Placement restores retained power links where possible and prior on/off values, rebuilds power nets and then invokes map-swap hooks. Specific bill destinations rebind by storage group or stockpile label, falling back to drop on floor when no match exists. Pawn despawn stops its current jobs and clears reservations, so a saved passenger identity is distinct from restoring its active task.

**Sources**  
RimWorld.Planet.Gravship.CopyCellContents / TransferZones / CopyAreas / CopyStorageGroups and GravshipUtility.UpdateBillDestinations  
Gravship.CopyAreas / CopyStorageGroups / CopyCellContents, Gravship.AddThing / CopyCellContents / CopyAreas / CopyStorageGroups, Gravship.CopyCellContents, Gravship.CopyAreas, Gravship.CopyStorageGroups, GravshipPlacementUtility.PowerBuildings, GravshipUtility.UpdateBillDestinations, WorldComponent_GravshipController.PlaceGravship, GravshipUtility.GenerateGravship, Pawn.DeSpawn

**Resolved** · Traced

## 33.06

- [ ] **Measure vacuum, oxygen, temperature and suit behavior**

The oxygen job checks exposure stage and the projected job destination or current cell. A vacuum value under 0.5 or a current or imminent forced job prevents oxygen seeking.

Projected vacuum below 0.5 returns before oxygen selection. A forced job separately blocks the job giver. Improving the pawn's projected destination below the threshold can avoid a detour even with vacuum around the pawn's current cell. The destination guess tests bare cells A, B and C first, followed by thing-backed positions A, B and C. Exactly 0.5 vacuum can trigger a search. A traversable region needs an allowed unfogged cell, a room vacuum under 0.5 and a location outside a doorway. The game uses breadth-first traversal to find the first qualifying region. On a vacuum biome at vacuum 0.75 and resistance 0.45, an eligible pawn gains 0.00825 exposure severity per 60-tick check. Full resistance prevents this buildup. Burns use a separate threshold and choose only uncovered burnable external parts, with 20 seconds at vacuum 0.5 and 5 at full vacuum between checks. An active oxygen pusher reduces room vacuum every rare tick by 100 divided by cell count times its configured per-hundred-cell rate times 4.1666665. The vacuum component rebuilds dirty room adjacency and exchanges vacuum on a 250-tick hash. Open doors can connect rooms and nearby space suppresses containment. The oxygen job begins checking at projected vacuum 0.5, and the pawn health check adds 0.02 times vacuum times one minus resistance per 60-tick interval on a vacuum biome. Full vacuum at resistance 0.45 adds 0.011 per interval. The separate recovery component subtracts 0.10 per unexposed interval. Affected pawns at 0.5 vacuum can receive 1–2 burn damage with minimum timing from a 20-second curve point, dropping to five seconds at full vacuum. The vacsuit body and helmet declarations add 0.32 and 0.69 before other stat rules. A nonbreathing mutant's stat worker returns full resistance.

**Sources**  
JobGiver_FindOxygen.TryGiveJob and CompOxygenPusher  
JobGiver_FindOxygen.TryGiveJob / CompOxygenPusher / JobGiver_FindOxygen.GuessJobDestination / ClosestOxygenatedRegion / TryGetAllowedCellInRegion, VacuumUtility.PawnVacuumTickInterval / TryGetVacuumBurnablePart / HediffGiver_VacuumBurn.OnIntervalPassed / CompOxygenPusher.CompTickRare, VacuumComponent.MapComponentTick, VacuumComponent.ExchangeRoomVacuum, JobGiver_FindOxygen.TryGiveJob, VacuumUtility.PawnVacuumTickInterval, HediffComp_VacuumExposure.CompPostTickInterval, Hediffs_Global_Misc.xml, HediffGiver_VacuumBurn.OnIntervalPassed, Apparel_Various.xml, Apparel_Headgear.xml, StatWorker_VacuumResistance.GetValueUnfinalized

**Still open**  
Temperature and exposure over a chosen leak layout require concrete room state or a complete numerical model.

## 33.07

- [x] **Trace orbital sites, shuttles and return routes**

The orbital fugitive script chooses a site 2–8 orbital tiles away. Several orbital sites use separate expiry or approach conditions, including inaccessible high orbit and signal-jammer checks.

Fugitive placement samples a limited annulus on the orbital layer. A surface-near tile can still be outside that layer's target set. Signal-jammer and high-orbit flags are site-side restrictions after a target exists. Advanced orbital platform, wreck, mechanoid platform and satellite scripts attach 45–60 day world-object timeouts. Timeout removal happens through the quest part. The satellite describes expiry as an inaccessible higher orbit. Scanning starts separately with a 60,000-tick mean find event, then one scanner tracks for 480,000–600,000 ticks. A global 1,080,000-tick cooldown follows the detection before another signal can be assigned. Orbit targets use their own layer and world objects. SpaceSettlement and Mechhive are jammer-gated until a map exists, because WorldObject reports the requirement only without an active map. Gravships land on an existing map when present and generate a destination map otherwise. A shuttle's arrival route can preserve the shuttle to permit a later launch, while ordinary transport pod landing creates incoming pods and supplies no fresh launcher. Fugitive sites spawn the fugitive and escort on map generation and that root fails on map removal.

**Sources**  
Script_OrbitalFugitive.xml, Script_SpaceSites.xml and Odyssey WorldObjectDefs/WorldObjects.xml  
Script_OrbitalFugitive.xml / Script_SpaceSites.xml / Odyssey WorldObjectDefs/WorldObjects.xml, Script_SpaceSites.xml, QuestPart_WorldObjectTimeout.DelayFinished, OrbitalScannerWorldComponent.WorldComponentTick, OnCooldown, CompOrbitalScanner.ReceiveSignal, WorldObjects.xml, WorldObject.RequiresSignalJammerToReach, Gravship.TickInterval, GravshipUtility.ArriveNewMap, TransportersArrivalAction_LandInSpecificCell.Arrived, QuestNode_Root_OrbitalFugitive.RunInt

**Resolved** · Traced

## 33.08

- [x] **Test new biomes, landmarks, fishing and wildlife**

Landmark generation scales with landmark density and valid tiles. Fishing zones require eligible water cells and a fish population, then update resource-driven pause state when fished.

Fishing designation requires a suitable water cell and fish population. Population protection and stock targets use separate gates. A TargetCount stop can pause when OwnedFishCount reaches targetCount and resume at or below unpauseAtCount. OwnedFishCount includes currently carried fish as well as the map lister. RepeatCount instead decrements after a catch. One drag can split saltwater and freshwater cells into independent designation passes. Landmark generation targets roughly one per 450 tiles before the world density scale, excludes occupied map-parent tiles and picks among valid landmark defs by commonality. Wild animal selection gates on seasonal temperature, adds coastal commonality, applies tile-mutator factors and divides by expected group size. A water-seeking species has zero weight on a map without water. A fishing job reserves water and standing spots, waits 7,500 ticks divided by fishing speed, then applies a negative outcome or places the catch. Ordinary successfully placed catches reduce stock, rare ones use a separate cooldown. geography.csv indexes 1,676 source rows for seven biome definitions, 45 landmarks, 82 tile mutators and six temporary terrains. Biome rows separate ordinary wildlife, coastal wildlife, pollution wildlife, wildlife density and freshwater or saltwater fish tiers. Grasslands gives Muffalo 1.0 and Mastodon 0.2 in its ordinary wildlife table before runtime weighting. Landmark entries link required and optional mutators. Oasis requires the Oasis mutator and declares AnimalLife_Increased at 0.75. That modifier's configured density factor is 1.5 where eligible. The Lake variants use distinct worker classes, and LakeWithIslands clears its inherited mutator-chance list with Inherit=False. This index records XML configuration and selected named-template fields. Actual generated combinations still depend on code eligibility, randomized selection, packs and tile state. Biome maximums differ even before computing individual water-body capacities. Glacial Plain has 600, Grasslands 540, Lava Field 480, while Scarlands and Space have zero. Once per 2,500 map ticks the water-body tracker adds that body's maximum times the condition-adjusted daily offset divided by 24. Catching reduces the relevant body's population. Fisher eligibility checks a compatible water cell and stock constraints, while the zone can separately stop on its repeat or a target count of owned fish.

**Sources**  
RimWorld.Planet.WorldGenStep_Landmarks.GenerateFresh and Designator_ZoneAdd_Fishing.CanDesignateCell / Zone_Fishing.Notify_Fished  
Designator_ZoneAdd_Fishing.CanDesignateCell / Zone_Fishing.Notify_Fished / WorldGenStep_Landmarks.GenerateFresh / Zone_Fishing.ShouldFishNow / Notify_Fished / RecheckPausedDueToResourceCount / Designator_ZoneAdd_Fishing.DesignateMultiCell, WorldGenStep_Landmarks.GenerateFresh, LandmarkDef.IsValidTile, WildAnimalSpawner.SpawnRandomWildAnimalAt, CommonalityOfAnimalNow, JobDriver_Fish.MakeNewToils, CompleteFishingToil, WorldGenStep_Landmarks.GenerateFresh, LandmarkDef.IsValidTile, WildAnimalSpawner.CommonalityOfAnimalNow, Grasslands.xml, Landmarks.xml, TileMutators_Natural.xml, TileMutators_Modifiers.xml, geography.csv, BiomeDefs/GlacialPlain.xml, BiomeDefs/Grasslands.xml, BiomeDefs/LavaField.xml, BiomeDefs/Scarlands.xml, BiomeDefs/Space.xml, WaterBodyTracker.Tick, WaterBodyTracker.Notify_Fished, Zone_Fishing.ShouldFishNow

**Resolved** · Traced

## 33.09

- [x] **Run gravship quest chains and ending branches**

The engine and upgrade chain, orbital fugitive and orbital site chains have separate scripts. They supply different parts, locations, rewards and timeouts.

Upgrade nodes are distinct roots for the mechanoid relay, insect lair, ancient reactor, orbital platform, ancient stockpile, frozen terraformer and mechhive. GravshipWreckage has a 120-day refire interval. These roots do not advance a single universal quest state. Ancient Reactor, Ancient Stockpile, Frozen Terraformer, Insect Lair, Crashed Mechanoid Platform and the two orbital platform children end successfully on map generation and wire map removal to Unknown. The Relay instead needs every stabilizer hacked or destroyed. The abandoned settlement can end successfully in the last scheduled raid callback when violent quests are enabled. The Mechhive needs CoreDefeated, which completes both that child and the parent. Its map removal branch is Fail. Inspecting the engine completes Mechanoid Signal, while the wreckage quest marks map generation as success and also has a claim signal and unknown removal path. The GravEngine parent creates a running subquest generator with up to three active children and nine configured roots. Children have different layer and progression requirements. In the Mechhive branch CoreDefeated ends both the child and its parent successfully. Map removal before that signal fails the child, so recovering an earlier gravcore does not by itself end the chain.

**Sources**  
Script_GravShip.xml, Script_OrbitalFugitive.xml and Script_SpaceSites.xml  
Script_GravShip.xml, GravshipWreckage and Gravcore_* / Script_SpaceSites.xml, QuestNode_Root_Gravcore_AncientReactor.RunInt, QuestNode_Root_Gravcore_AncientStockpile.RunInt, QuestNode_Root_Gravcore_FrozenTerraformer.RunInt, QuestNode_Root_Gravcore_InsectLair.RunInt, QuestNode_Root_Gravcore_CrashedMechanoidPlatform.RunInt, QuestNode_Root_Gravcore_OrbitalAncientPlatform.RunInt, QuestNode_Root_Gravcore_OrbitalMechanoidPlatform.RunInt, QuestNode_Root_Gravcore_MechanoidRelay.RunInt, QuestNode_Root_Gravcore_AbandonedSettlement.RunInt, QuestNode_Root_Gravcore_Mechhive.RunInt, QuestNode_Root_MechanoidSignal.RunInt, QuestNode_Root_Gravship_Wreckage.RunInt, QuestPart_EngineClaimed.Notify_QuestSignalReceived, QuestNode_Root_GravShip.RunInt, QuestPart_SubquestGenerator_Gravcores.GetPossibleSubquests, Script_GravShip.xml, QuestNode_Root_Gravcore_Mechhive.RunInt

**Resolved** · Traced

