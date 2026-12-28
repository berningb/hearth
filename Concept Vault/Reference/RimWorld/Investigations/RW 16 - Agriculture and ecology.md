# Agriculture and ecology

<!-- chains start -->
**Follow the simulation**

- [[RW 61 - Farms and animal management#61.01|61.01 · Why can a crop appear selected after the game warns it cannot be grown there?]]
- [[RW 61 - Farms and animal management#61.02|61.02 · What actually stops when Allow Sowing and Allow Cutting are toggled?]]
- [[RW 61 - Farms and animal management#61.03|61.03 · How do manual harvest and plant-cut designations differ from automatic crop harvesting?]]
- [[RW 77 - Bills and design tools#77.10|77.10 · What happens after confirming where to plant a special seed item?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 45 - Combat and environmental hazards#45.08|45.08 · Can an uprooted tree die without an alert?]]
- [[RW new 45 - Combat and environmental hazards#45.10|45.10 · What trips a hidden insect ambush?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - ecology|Related chapter]] · 7 of 7 resolved

## 16.01

- [x] **Trace soil, light, temperature, seasons and growth curves**

Plants stop growing while resting or out of season. Fertility, temperature, light, haze and drought multiply, so one zero factor stops progress regardless of the others.

Ordinary plants rest outside the 25–80% local-day interval, even if an artificial lamp is bright enough. Growth outside that rest period multiplies five independent factors including fertility, light and temperature. A zero factor stops accumulation. For fertility F and sensitivity S the soil multiplier is F × S + 1 − S unless the plant ignores fertility. Light maps the minimum-to-optimal glow interval to 0–1. Temperature ramps up from minimum to the lower optimum, stays at one across the optimal band, then ramps down to the upper limit. A growing non-vacuum-resistant crop also stops at vacuum 0.5 or higher. A hypothetical five-day crop with fertility factor 1.2, light factor 0.5, temperature factor 0.5 and both condition multipliers 1 gains 0.25 growth percentage points per 2,500 active ticks. Over the nominal 13.2-hour ordinary growth window it gains 3.3 percentage points before update rounding.

**Sources**  
Plant.GrowthRate; Plant.GrowthPerTick; PlantUtility.GrowthSeasonNow  
Plant.Resting, Plant.GrowthPerTick, Plant.GrowthRate, PlantUtility.GrowthRateFactorFor_Fertility, PlantUtility.GrowthRateFactorFor_Light, PlantUtility.GrowthRateFactorFor_Temperature

**Resolved** · Traced

## 16.02

- [x] **Compare planting windows, harvest thresholds and plant cutting**

Sowing checks growing season, vacuum, planting cell and desired crop. Auto-harvest requires an auto-harvestable crop with a current yield. Harvest yield scales from half at the crop threshold to full at maturity.

Harvestability uses a strict comparison. Exactly harvestMinGrowth fails, while a greater value passes if the species is harvestable. Cutting is a separate plant destruction mode and removes blight when a blighted plant is cut. Autonomous harvesting from a grow zone requires a mature plant, a positive yield and the auto-harvestable def flag. Forced grower work can bypass the auto-harvest flag and a cutting-prevention comp but keeps the maturity gate. Yield itself starts above harvestMinGrowth, scales from 50–100% with growth and 50–100% with hit points, then applies configured crop-yield difficulty and randomized rounding. A fully healthy mature Rice yields six at difficulty factor one.

**Sources**  
WorkGiver_GrowerSow.JobOnCell; WorkGiver_GrowerHarvest.HasJobOnCell; Plant.YieldNow  
Plant.HarvestableNow, Plant.PlantCollected, WorkGiver_GrowerHarvest.HasJobOnCell, WorkGiver_GrowerSow.JobOnCell, Plant.YieldNow, Plant.PlantCollected, Plants_Cultivated_Farm.xml

**Resolved** · Traced

## 16.03

- [x] **Test blight, disease, grazing and fire loss**

Blight, fire and grazing use separate processes. Withering and other environmental checks also run during the plant long tick. A heat or soil problem can therefore coexist with a spreading blight.

Blight can start only on susceptible, sown plants past the sowing stage that are not already blighted. The growth-rate getter returns zero when blighted. Crop failure does not require the plant to reach zero hit points first. Blight stops growth and makes CanYieldNow false even when HarvestableNow is true, so blighted plants must be distinguished from harvestable damaged plants. Ordinary damage affects yield without stopping growth through the same gate. Animals and fire use distinct ingestion and flammability paths. Each long tick increases active blight severity by one thirtieth. An eligible reproduction roll uses 2,000 elapsed ticks and an hour length of 2,500. Spread checks equidistant groups within four cells, picking randomly among eligible plants in the first successful group. Harm checks wait at least 60,000 ticks and inflict five rotting damage. A five-hit-point susceptible crop taking the full hit is destroyed. Removing the host by grazing or fire also ends the blight object when no plant remains.

**Sources**  
Plant.TickLong; Plant.TickInterval; FoodUtility.BestFoodSourceOnMap; Fire.TrySpread  
Plant.BlightableNow, Plant.GrowthRate, Plant.CanYieldNow, Plant.GrowthRate, Plant.YieldNow, FoodUtility.BestFoodSourceOnMap, Fire.TrySpread, Blight.TickLong, Blight.TryReproduceNow, Blight.CheckHarmPlant, Blight.HarmPlant, Blight.Notify_PlantDeSpawned

**Resolved** · Traced

## 16.04

- [x] **Measure hydroponics during power outages**

An unpowered plant grower rejects sowing and gives each resident plant one point of rotting damage per rare tick. It does not immediately destroy the crop when power is cut.

Each unpowered rare tick applies 1 point of Rotting damage to each plant on the basin and the basin refuses new sowing. An outage containing four rare ticks issues four damage events per continuously present crop. Restoring power skips future events.

**Sources**  
Building_PlantGrower.CanAcceptSowNow; Building_PlantGrower.TickRare  
Building_PlantGrower.TickRare, Building_PlantGrower.CanAcceptSowNow

**Resolved** · Traced

## 16.05

- [x] **Trace wild plant spawning, competition and regrowth**

Wild plant attempts use fertility and biome density. The candidate cell must allow spawning, including snow and sand checks. Species selection includes nearby proportions and saturation, so a clear cell is not enough.

Plant density is normalized against the map's positive-fertility cells and local saturation scans use a 20-cell radius. Map mutators can override the density-by-fertility curve. Removing one crop changes local occupancy without turning sterile ground into fertile ground. Sparse local targets of at most four or the specified unmixed biome case compare whole-map plant counts against the whole-map target. Otherwise the spawner breadth-first traverses regions near a 20-cell radius and checks local desired versus current counts. Species selection compares actual map proportions with biome target shares, applies a respawn modifier and adds a distance preference for nearby clusters.

**Sources**  
WildPlantSpawner.WildPlantSpawnerTickInternal; CheckSpawnWildPlantAt; PlantChoiceWeight; SaturatedAt  
WildPlantSpawner.CheckSpawnWildPlantAt, WildPlantSpawner.SaturatedAt, WildPlantSpawner.OverrideDensityForFertilityCurve, WildPlantSpawner.SaturatedAt, WildPlantSpawner.PlantChoiceWeight, WildPlantSpawner.CheckSpawnWildPlantAt

**Resolved** · Traced

## 16.06

- [x] **Follow animal population caps, migration and predation**

Wild entry checks season and desired density before looking for an edge cell. Predation independently filters prey, including hostility and invisibility checks. Animal arrival and hunting do not use the same roll.

Natural entry has one opportunity on ticks divisible by 1,213. At each opportunity the ecosystem must have space, the density-scaled chance must pass, and the entry cell must reach the edge using a fence-blocked, no-closed-doors check. Wild choices also filter races by seasonal suitability. Predators reject non-flesh or prey-disabled targets, humanlikes when difficulty disallows that hunting, and prey above species size limits. Standing prey also faces combat-power checks. One compares prey kind power to twice predator kind power, then compares power × health fraction × body size between both. The standing tests are skipped for downed prey. A wild animal can exit through wrong-season or starvation branches. The separate random wandering departure has a 60-day mean interval when eligible. It requests a random reachable exit and walking urgency. This is a chance gate, not an eviction at age 60 days. The population cap and predator filters do not schedule an exact departure date.

**Sources**  
WildAnimalSpawner.WildAnimalSpawnerTick; FoodUtility.IsAcceptablePreyFor  
WildAnimalSpawner.WildAnimalSpawnerTick, WildAnimalSpawner.SpawnRandomWildAnimalAt, FoodUtility.IsAcceptablePreyFor, WildAnimalSpawner.WildAnimalSpawnerTick, WildAnimalSpawner.SpawnRandomWildAnimalAt, Animal.xml, JobGiver_ExitMapRandom.TryFindGoodExitDest, RCellFinder.TryFindRandomExitSpot

**Resolved** · Traced

## 16.07

- [x] **Check terrain changes from weather and player actions**

Permanent terrain and temporary terrain have distinct setters. Terrain replacement updates the glow grid and runs terrain change effects. Snow can prevent planting without replacing the ground tile.

Terrain changes belong to terrain layers, while snow is a separate condition consulted by planting. Clearing snow can restore planting permission without replacing the tile's underlying terrain. Temporary terrain and a constructed layer require separate inspection. The temporary layer can coexist with a top floor. Where its definition has destroysFloors, setting it removes a constructed nonnatural top floor if an under-terrain exists, promotes the under-terrain and clears its floor color. Snow accumulation instead updates the snow grid and can restrict planting without flooring replacement.

**Sources**  
TerrainGrid.SetTerrain; TerrainGrid.SetTempTerrain; PlantUtility.SnowAllowsPlanting  
TerrainGrid.SetTerrain, TerrainGrid.SetTempTerrain, PlantUtility.SnowAllowsPlanting, TerrainGrid.SetTempTerrain, SteadyEnvironmentEffects.DoCellSteadyEffects, PlantUtility.SnowAllowsPlanting

**Resolved** · Traced

