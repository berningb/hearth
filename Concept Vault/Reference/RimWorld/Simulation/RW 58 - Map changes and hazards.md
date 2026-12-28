# Map changes and hazards

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 58 - Map changes and hazards#58.01|58.01 · How do gas clouds spread through a doorway and dissipate differently under a roof?]]
- [[RW 58 - Map changes and hazards#58.02|58.02 · What happens when deadlife dust reaches a corpse, grave or active shambler?]]
- [[RW 58 - Map changes and hazards#58.03|58.03 · When do snow and sand alter route costs, and do their penalties stack?]]
- [[RW 58 - Map changes and hazards#58.04|58.04 · Why can ground glow differ from the visual brightness of the lamp?]]
- [[RW 58 - Map changes and hazards#58.05|58.05 · How do fish populations follow a terrain edit that connects or disconnects water?]]
- [[RW 58 - Map changes and hazards#58.06|58.06 · Can dirt spill sideways when a tile cannot hold more of its own filth?]]
- [[RW 58 - Map changes and hazards#58.07|58.07 · How does a pawn with serious temperature injury find shelter?]]
- [[RW 58 - Map changes and hazards#58.08|58.08 · Which part of a roof collapse damages occupants, and when is the roof tile cleared?]]
- [[RW 58 - Map changes and hazards#58.09|58.09 · Can escalating fire danger cause a weather roll earlier than the default duration?]]

## 58.01

- [x] **How do gas clouds spread through a doorway and dissipate differently under a roof?**

1. Gas doses enter passable cells with per-gas byte density capped at 255.
2. An overflow flood visits as many cells as the radial count at 40 tiles. Ongoing diffusion checks ceil(map area divided by 32) cells per tick. Tox gas, rot stink and deadlife dust use shuffled cardinal neighbors and transfer half the difference rounded down when at least 17 can move downhill. Blind smoke is excluded from this recurring transfer path.
3. Dissipation visits ceil(area divided by 64) cells per tick. The multiplier is 0.5 when roofed and 1 when unroofed, plus 25 times cell vacuum. At unroofed full vacuum an eligible visit removes 78 tox density if present.

**Exceptions and recovery**  Closed full-fill doors and full-fill non-door edifices block movement. Excess gas can run out of eligible cells or hit the flood budget.

**Evidence**  `GasGrid.AddGas, GasGrid.Overflow, GasGrid.Tick, GasGrid.TryDiffuseGases, GasGrid.TryDiffuseIndividualGas, GasGrid.TryDissipateGases, GasGrid.GasCanMoveTo`

[Trace in browser](../Web/chains.html#58.01) · [GasGrid.AddGas](../Web/index.html#lookup=GasGrid.AddGas) · [GasGrid.Overflow](../Web/index.html#lookup=GasGrid.Overflow) · [GasGrid.Tick](../Web/index.html#lookup=GasGrid.Tick) · [GasGrid.TryDiffuseGases](../Web/index.html#lookup=GasGrid.TryDiffuseGases) · [GasGrid.TryDiffuseIndividualGas](../Web/index.html#lookup=GasGrid.TryDiffuseIndividualGas) · [GasGrid.TryDissipateGases](../Web/index.html#lookup=GasGrid.TryDissipateGases) · [GasGrid.GasCanMoveTo](../Web/index.html#lookup=GasGrid.GasCanMoveTo)

[[RW 20 - Weather and hazards#20.04|Related investigation 20.04 · Distinguish smoke effects from persistent hazards if present]]

## 58.02

- [x] **What happens when deadlife dust reaches a corpse, grave or active shambler?**

1. Adding deadlife gas with a faction estimates the footprint and marks reachable corpse inner pawns for that faction. The estimate uses 48 density per cell rather than the actual 255 cap.
2. A spawned qualifying corpse checks its cell on its rare tick, then resurrects for 15,000 ticks with the marked faction. A separate steady cell path checks occupied graves and ejects and reanimates qualifying corpses.
3. An active shambler that has the expiry component extends its remaining duration to at least 15,000 ticks at the 50-tick gas check. The floor leaves any longer duration intact.

**Exceptions and recovery**  Both corpse and grave reanimation pass ignoreIndoors to their eligibility check. The estimated faction-marking footprint and subsequent actual diffusion may differ.

**Evidence**  `GasUtility.AddDeadifeGas, GasUtility.MarkDeadlifeCorpsesForFaction, GasGrid.EstimateGasDiffusion, GasUtility.CorpseGasEffectsTickRare, GasUtility.DoSteadyEffects, GasUtility.PawnGasEffectsTickInterval`

[Trace in browser](../Web/chains.html#58.02) · [GasUtility.AddDeadifeGas](../Web/index.html#lookup=GasUtility.AddDeadifeGas) · [GasUtility.MarkDeadlifeCorpsesForFaction](../Web/index.html#lookup=GasUtility.MarkDeadlifeCorpsesForFaction) · [GasGrid.EstimateGasDiffusion](../Web/index.html#lookup=GasGrid.EstimateGasDiffusion) · [GasUtility.CorpseGasEffectsTickRare](../Web/index.html#lookup=GasUtility.CorpseGasEffectsTickRare) · [GasUtility.DoSteadyEffects](../Web/index.html#lookup=GasUtility.DoSteadyEffects) · [GasUtility.PawnGasEffectsTickInterval](../Web/index.html#lookup=GasUtility.PawnGasEffectsTickInterval)

[[RW 20 - Weather and hazards#20.04|Related investigation 20.04 · Distinguish smoke effects from persistent hazards if present]]

## 58.03

- [x] **When do snow and sand alter route costs, and do their penalties stack?**

1. Steady weather effects change separate snow and sand depth values. A warm indoor room can melt snow and reduces sand by 1/180 per eligible cell sample.
2. Both grids store depth between zero and one with category boundaries at 0.03, 0.25, 0.50 and 0.75. Category changes request a cost recalculation. Thin, medium and thick have 4, 8 and 12 added ticks.
3. The path grid raises its interim cost component to the larger of the existing cost and each buildup penalty. Thin snow and thick sand thus offer one maximum of 12, before later terms, rather than 16.

**Exceptions and recovery**  Small depth changes may avoid redrawing, and a same-category edit does not trigger the path recalc. Bigger visual changes and some zero-depth changes use separate dirty flags.

**Evidence**  `SteadyEnvironmentEffects.DoCellSteadyEffects, SnowGrid.CheckVisualOrPathCostChange, SandGrid.CheckVisualOrPathCostChange, WeatherBuildupUtility.GetBuildupCategory, WeatherBuildupUtility.MovementTicksAddOn, PathGrid.CalculatedCostAt`

[Trace in browser](../Web/chains.html#58.03) · [SteadyEnvironmentEffects.DoCellSteadyEffects](../Web/index.html#lookup=SteadyEnvironmentEffects.DoCellSteadyEffects) · [SnowGrid.CheckVisualOrPathCostChange](../Web/index.html#lookup=SnowGrid.CheckVisualOrPathCostChange) · [SandGrid.CheckVisualOrPathCostChange](../Web/index.html#lookup=SandGrid.CheckVisualOrPathCostChange) · [WeatherBuildupUtility.GetBuildupCategory](../Web/index.html#lookup=WeatherBuildupUtility.GetBuildupCategory) · [WeatherBuildupUtility.MovementTicksAddOn](../Web/index.html#lookup=WeatherBuildupUtility.MovementTicksAddOn) · [PathGrid.CalculatedCostAt](../Web/index.html#lookup=PathGrid.CalculatedCostAt)

[[RW 20 - Weather and hazards#20.02|Related investigation 20.02 · Measure rain, snow, lightning and visibility]]

## 58.04

- [x] **Why can ground glow differ from the visual brightness of the lamp?**

1. Glower registration dirties an affected extent. The glow manager completes dirty-light jobs and then recombines accumulated color in dirty cells.
2. GroundGlowAt takes the larger of unroofed sky glow and ordinary artificial glow computed from the strongest color channel and capped at 0.5. A marked overlight cell returns 1. VisualGlowAt returns accumulated color instead.
3. PsychGlow uses strictly greater than 0.3 to count as Lit and strictly greater than 0.9 to count as Overlit. Thus exactly 0.3 stays Dark and an ordinary saturated lamp while roofed gives at most 0.5.

**Exceptions and recovery**  Roof suppresses sky contribution. A caller can separately ignore sky or cave plants. Recompute before allocation returns early, and dirty cells also flag roof and ground-glow meshes.

**Evidence**  `GlowGrid.RegisterGlower, GlowGrid.GlowGridUpdate_First, GlowGrid.DirtyCell, GlowGrid.VisualGlowAt, GlowGrid.GroundGlowAt, GlowGrid.PsychGlowAtGlow`

[Trace in browser](../Web/chains.html#58.04) · [GlowGrid.RegisterGlower](../Web/index.html#lookup=GlowGrid.RegisterGlower) · [GlowGrid.GlowGridUpdate_First](../Web/index.html#lookup=GlowGrid.GlowGridUpdate_First) · [GlowGrid.DirtyCell](../Web/index.html#lookup=GlowGrid.DirtyCell) · [GlowGrid.VisualGlowAt](../Web/index.html#lookup=GlowGrid.VisualGlowAt) · [GlowGrid.GroundGlowAt](../Web/index.html#lookup=GlowGrid.GroundGlowAt) · [GlowGrid.PsychGlowAtGlow](../Web/index.html#lookup=GlowGrid.PsychGlowAtGlow)

[[RW 18 - Buildings and rooms#18.05|Related investigation 18.05 · Measure lighting, darkness and work penalties]]

## 58.05

- [x] **How do fish populations follow a terrain edit that connects or disconnects water?**

1. The tracker receives a playing-map terrain change that changes water-body type. It stores each water body and a cell-to-body lookup.
2. A new water tile searches four cardinal neighbors of matching type, preferring a body with fish, and flood-fills matching cells missing from that body, including cells assigned to other bodies or starts a new body. Removing a water cell also clears a fishing zone's membership there and can remove a body whose count reaches zero.
3. Changing CellCount invalidates population-factor and bounds caches. Fishers on one body share its population. Every 2,500 ticks qualifying bodies add MaxPopulation times the daily condition factor divided by 24, capped at their maximum.

**Exceptions and recovery**  Removing a bridge cell does not partition the remaining water in this handler. It removes the cell and reassigns the root if needed. Pollution updates separate water-body counters and can modify available fish types.

**Evidence**  `WaterBodyTracker.Notify_TerrainChanged, WaterBodyTracker.TryCreateBodyOrAddToExisting, WaterBodyTracker.FloodFillBody, WaterBodyTracker.RemoveCellFromExistingBody, WaterBodyTracker.Tick, WaterBodyTracker.Notify_Fished, WaterBody.Notify_PollutionChanged`

[Trace in browser](../Web/chains.html#58.05) · [WaterBodyTracker.Notify_TerrainChanged](../Web/index.html#lookup=WaterBodyTracker.Notify_TerrainChanged) · [WaterBodyTracker.TryCreateBodyOrAddToExisting](../Web/index.html#lookup=WaterBodyTracker.TryCreateBodyOrAddToExisting) · [WaterBodyTracker.FloodFillBody](../Web/index.html#lookup=WaterBodyTracker.FloodFillBody) · [WaterBodyTracker.RemoveCellFromExistingBody](../Web/index.html#lookup=WaterBodyTracker.RemoveCellFromExistingBody) · [WaterBodyTracker.Tick](../Web/index.html#lookup=WaterBodyTracker.Tick) · [WaterBodyTracker.Notify_Fished](../Web/index.html#lookup=WaterBodyTracker.Notify_Fished) · [WaterBody.Notify_PollutionChanged](../Web/index.html#lookup=WaterBody.Notify_PollutionChanged)

[[RW 33 - Odyssey#33.08|Related investigation 33.08 · Test new biomes, landmarks, fishing and wildlife]]

## 58.06

- [x] **Can dirt spill sideways when a tile cannot hold more of its own filth?**

1. A filth creation request checks the target and discovers whether there is an existing pile with matching definition.
2. For an unwalkable cell or maximum-thickness pile, the maker optionally tries eight shuffled neighbors. Recursive attempts suppress further propagation. On ordinary ground it thickens existing filth or validates terrain before spawning a fresh pile.
3. A request can create filth one tile away without a pawn entering that tile. A successful placement notifies the filth monitor. Later an unroofed steady sample can thin a rain-washable pile, or finite-duration filth can expire.

**Exceptions and recovery**  Vacuum fails before propagation. Acceptance reads foundation terrain first and may roll FilthMultiplier on nonnatural dirt. Failed thickening can still add a source record to the matching filth.

**Evidence**  `FilthMaker.TryMakeFilth, FilthMaker.CanMakeFilth, FilthMaker.TerrainAcceptsFilth, SteadyEnvironmentEffects.DoCellSteadyEffects`

[Trace in browser](../Web/chains.html#58.06) · [FilthMaker.TryMakeFilth](../Web/index.html#lookup=FilthMaker.TryMakeFilth) · [FilthMaker.CanMakeFilth](../Web/index.html#lookup=FilthMaker.CanMakeFilth) · [FilthMaker.TerrainAcceptsFilth](../Web/index.html#lookup=FilthMaker.TerrainAcceptsFilth) · [SteadyEnvironmentEffects.DoCellSteadyEffects](../Web/index.html#lookup=SteadyEnvironmentEffects.DoCellSteadyEffects)

[[RW 18 - Buildings and rooms#18.06|Related investigation 18.06 · Trace dirt creation, cleaning priority and sterility]]

## 58.07

- [x] **How does a pawn with serious temperature injury find shelter?**

1. The default job giver requires serious temperature injury and tests the pawn's current ambient temperature against its comfortable range.
2. If already comfortable and configured to wait, it starts a 500-tick Wait_SafeTemperature with override on expiry. Otherwise a breadth-first search of up to 9,999 regions looks for a non-doorway room with comfortable temperature and an allowed cell.
3. The region helper tries up to 100 random cells before checking the whole region in shuffled order. The movement job targets an allowed cell found by the same helper. A comfortable room can lose eligibility under a pawn's area restriction.

**Exceptions and recovery**  No safe region results in no job. The search signature accepts maxRadius, but this path does not forward it to the allowed-cell check, so that argument is not a distance bound here.

**Evidence**  `JobGiver_SeekSafeTemperature.TryGiveJob, JobGiver_SeekSafeTemperature.ClosestRegionWithinTemperatureRange, JobGiver_SeekSafeTemperature.TryGetAllowedCellInRegion`

[Trace in browser](../Web/chains.html#58.07) · [JobGiver_SeekSafeTemperature.TryGiveJob](../Web/index.html#lookup=JobGiver_SeekSafeTemperature.TryGiveJob) · [JobGiver_SeekSafeTemperature.ClosestRegionWithinTemperatureRange](../Web/index.html#lookup=JobGiver_SeekSafeTemperature.ClosestRegionWithinTemperatureRange) · [JobGiver_SeekSafeTemperature.TryGetAllowedCellInRegion](../Web/index.html#lookup=JobGiver_SeekSafeTemperature.TryGetAllowedCellInRegion)

[[RW 18 - Buildings and rooms#18.03|Related investigation 18.03 · Measure temperature transfer through walls, doors and vents]]

## 58.08

- [x] **Which part of a roof collapse damages occupants, and when is the roof tile cleared?**

1. A roof component has marked cells in the collapse buffer, resolved during map pre-tick.
2. The list-based routine runs phase one for all in-bounds roofed cells before phase two for those still roofed. Thin roof rolls 15–30 base Crush and checks a building-specific multiplier. An impassable leaving uses two high-damage passes with an explicit brain hit on pawns.
3. The initial phase can spawn the collapse leaving. Phase two can scatter the configured filth and removes the roof only when VanishOnCollapse applies. The resolver deduplicates impacted names, uses a negative letter for damage and a silent message when nothing was crushed, then clears the buffer.

**Exceptions and recovery**  Already cleared tiles are skipped per phase. A thick-roof collapse notification can return RemoveThing to exit phase one for that tile before ordinary processing.

**Evidence**  `Map.MapPreTick, RoofCollapseBufferResolver.CollapseRoofsMarkedToCollapse, RoofCollapserImmediate.DropRoofInCells, RoofCollapserImmediate.DropRoofInCellPhaseOne, RoofCollapserImmediate.DropRoofInCellPhaseTwo`

[Trace in browser](../Web/chains.html#58.08) · [Map.MapPreTick](../Web/index.html#lookup=Map.MapPreTick) · [RoofCollapseBufferResolver.CollapseRoofsMarkedToCollapse](../Web/index.html#lookup=RoofCollapseBufferResolver.CollapseRoofsMarkedToCollapse) · [RoofCollapserImmediate.DropRoofInCells](../Web/index.html#lookup=RoofCollapserImmediate.DropRoofInCells) · [RoofCollapserImmediate.DropRoofInCellPhaseOne](../Web/index.html#lookup=RoofCollapserImmediate.DropRoofInCellPhaseOne) · [RoofCollapserImmediate.DropRoofInCellPhaseTwo](../Web/index.html#lookup=RoofCollapserImmediate.DropRoofInCellPhaseTwo)

[[RW 18 - Buildings and rooms#18.04|Related investigation 18.04 · Test roof support, collapse chains and injury]]

## 58.09

- [x] **Can escalating fire danger cause a weather roll earlier than the default duration?**

1. WeatherDecider reads current weather age, the sampled duration and active map conditions.
2. Large fire danger, unsuitable outdoor temperature or changing Anomaly map brightness cuts the duration gate to 25 percent. A different forced weather overrides that with a default 4,000-tick gate or its configured Anomaly override value. Age must strictly exceed the adjusted duration.
3. A sampled 20,000-tick weather can roll again at age 5,001 under fire danger. An eligible rain entry can receive the separate 15 times fire weighting. Forced weather does not use the ordinary draw.

**Exceptions and recovery**  Rain lockouts can zero rain weights before fire weighting. With an all-zero ordinary draw, the code warns and chooses a random biome commonality entry if supplied. Without one it uses Clear.

**Evidence**  `WeatherDecider.WeatherDeciderTick, WeatherDecider.ChooseNextWeather, WeatherDecider.CurrentWeatherCommonality, WeatherDecider.StartNextWeather`

[Trace in browser](../Web/chains.html#58.09) · [WeatherDecider.WeatherDeciderTick](../Web/index.html#lookup=WeatherDecider.WeatherDeciderTick) · [WeatherDecider.ChooseNextWeather](../Web/index.html#lookup=WeatherDecider.ChooseNextWeather) · [WeatherDecider.CurrentWeatherCommonality](../Web/index.html#lookup=WeatherDecider.CurrentWeatherCommonality) · [WeatherDecider.StartNextWeather](../Web/index.html#lookup=WeatherDecider.StartNextWeather)

[[RW 20 - Weather and hazards#20.01|Related investigation 20.01 · Follow weather transitions, climate, altitude and seasons]]

