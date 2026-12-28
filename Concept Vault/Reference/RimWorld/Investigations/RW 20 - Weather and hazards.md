# Weather and hazards

<!-- chains start -->
**Follow the simulation**

- [[RW 58 - Map changes and hazards#58.01|58.01 · How do gas clouds spread through a doorway and dissipate differently under a roof?]]
- [[RW 58 - Map changes and hazards#58.02|58.02 · What happens when deadlife dust reaches a corpse, grave or active shambler?]]
- [[RW 58 - Map changes and hazards#58.03|58.03 · When do snow and sand alter route costs, and do their penalties stack?]]
- [[RW 58 - Map changes and hazards#58.09|58.09 · Can escalating fire danger cause a weather roll earlier than the default duration?]]
- [[RW 92 - Population and daily time#92.08|92.08 · Can the same quadrum show different seasons at different colonies?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 45 - Combat and environmental hazards#45.04|45.04 · How does a foam turret choose between burning targets?]]
- [[RW new 45 - Combat and environmental hazards#45.07|45.07 · What protects a cell from tornado damage?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - rooms|Related chapter]] · 7 of 7 resolved

## 20.01

- [x] **Follow weather transitions, climate, altitude and seasons**

Weather durations are sampled after transition. Biome commonalities supply candidates, with eligibility restrictions including temperature and expansion progression. World scale climate and local weather selection are separate.

First weather has a 10,000-tick setup duration. Later selections draw with biome commonality and use the chosen definition's duration range. A weather condition with preventRain or an active rain lock can zero eligible rain weights before a choice. Global elevation and rainfall are assigned before biome selection. Weather selection then uses biome commonality and active condition restrictions. A different elevation can change generation without dictating an identical weather outcome because the latter draws independently from weighted eligible defs. Weather score first excludes nonrepeating current weather, temperatures outside the definition's range and disfavored weather during the first eight settled days. A matching biome weight then multiplies by 15 for rain during large fire danger, any rainfall curve and local condition factors, before world tile mutators adjust the score. Biome selection reflects altitude indirectly via generated temperature and rainfall.

**Sources**  
WeatherDecider.StartNextWeather; WeatherDecider.ChooseNextWeather; WorldGenStep_Terrain  
WeatherDecider.StartNextWeather, WeatherDecider.CurrentWeatherCommonality, WeatherDecider.ChooseNextWeather, WorldGenStep_Terrain.SetupRainfallNoise, WorldGenStep_Terrain.BiomeFrom, WeatherDecider.CurrentWeatherCommonality, WeatherDecider.CurrentWeatherCommonality, WorldGenStep_Terrain.BiomeFrom

**Resolved** · Traced

## 20.02

- [x] **Measure rain, snow, lightning and visibility**

Weather definitions describe visual glow and effects as well as rain, snow and combat-relevant modifiers. The weather manager transitions between last and current weather.

Lightning creates a 1.9-cell Flame explosion only when the strike tile is unfogged. Thus a weather event and a strike that actually damages the visible map are distinguishable. Weather's visibility and movement multipliers are separate definition fields. Snow accumulation tests outdoor exposure and adds a weather-rate-scaled value to the snow grid. The base addition is 0.046 times weather snow rate before per-cell noise. Lightning has a separate unfogged damage test and does not require snow or rain accumulation. Core defaults for movement and accuracy are 1. Rain uses 0.9 and 0.8 respectively. Halfway through the transition from clear to rain these inputs are 0.95 and 0.9. Fog leaves the movement multiplier at 1 and sets accuracy to 0.5. Hard snow uses 0.8 for each and a snow rate of 1.2. Accuracy is a shot calculation input rather than a guarantee about line of sight.

**Sources**  
WeatherDef; WeatherManager; WeatherEvent_LightningStrike.FireEvent  
WeatherEvent_LightningStrike.FireEvent, WeatherDef, SteadyEnvironmentEffects.DoCellSteadyEffects, SteadyEnvironmentEffects.AddFallenSnowAt, WeatherEvent_LightningStrike.FireEvent, WeatherManager.CurMoveSpeedMultiplier, WeatherManager.CurWeatherAccuracyMultiplier, Weathers.xml

**Resolved** · Traced

## 20.03

- [x] **Test ignition, spread, firefighting and rain extinction**

Fire spread tries periodically, with an interval falling from 150 ticks at size one toward a 75-tick floor. A valid ignitable target is still required.

Fire starts with a randomized offset within its spread interval, so equal-size neighboring fires can first spread on different ticks. Rain above 0.01 damage-gates through VulnerableToRain and applies 10 Extinguish damage on the eligible fire update. Steady effects inspect ceil(0.0006 × area) cells per tick. Autoignition from heat uses an inverse lerp between 240 and 1,000 °C times 0.7, then cell flammability. Roofed and exposed fires still take different rain vulnerability branches. Each spread attempt selects the close branch with probability 0.8, using manual radial indices 1 through 8. The other branch draws indices 10 through 20. Both must be in bounds and pass the target ignition roll. Close spread attempts a size 0.1 fire. Long spread also requires line of sight and launches a spark. Eight in ten is a branch weight, not an ignition probability.

**Sources**  
Fire.SpreadInterval; Fire.TrySpread; WorkGiver_FightFires  
Fire.SpreadInterval, Fire.TickInterval, Fire.VulnerableToRain, Fire.TrySpread, SteadyEnvironmentEffects.SteadyEnvironmentEffectsTick, SteadyEnvironmentEffects.DoCellSteadyEffects, Fire.VulnerableToRain, WorkGiver_FightFires.HasJobOnThing, Fire.TrySpread, FireUtility.ChanceToStartFireIn

**Resolved** · Traced

## 20.04

- [x] **Distinguish smoke effects from persistent hazards if present**

A weather overlay draws a visual effect and does not by itself add a pawn health effect. Drawn fallout and toxic buildup use separate branches. Smoke hazards need to be traced per explicit effect or condition.

Fallout's condition runs pawn toxicity and cell tests independently of its overlay renderer. The presence of fallout particles is therefore not the exposure test. Damage must be traced to the active condition or the specific smoke attack's gas definition. Blind smoke on the shot path sets covering gas factor to 0.7 in shot reporting. Toxic gas has a different branch, using density/255 for its damage factor and reducing that factor to one quarter at the highest buildup stage. It can also apply Toxic Gas Exposure separately. Fallout instead comes from the game condition and checks roof exposure.

**Sources**  
GameCondition_ToxicFallout.DoPawnsToxicDamage; WeatherOverlay_Fallout; WeatherManager  
GameCondition_ToxicFallout.GameConditionTick, GameCondition_ToxicFallout.DoPawnsToxicDamage, ShotReport.HitReportFor, GasUtility.PawnGasEffectsTickInterval, GameCondition_ToxicFallout.DoPawnsToxicDamage, ToxicUtility.DoAirbornePawnToxicDamage

**Resolved** · Traced

## 20.05

- [x] **Measure toxic fallout, exposure and shelter**

Airborne toxicity skips spawned pawns under roofs. Unprotected buildup starts at 0.023006668 before toxic and environmental resistance, extra factor and pawn-specific variation. Crop death has a separate roll.

Fallout samples pawns every 3,451 ticks and skips kinds immune to game conditions. Its plant path checks roofing, the plant's death-susceptibility flag and the 0.0065 roll. Pawn resistance and roof exposure affect separate code from the plant roll. The steady environment cycle visits ceil(area × 0.0006) cells per tick. At 250 × 250 it visits 38 cells per tick, so each exposed susceptible crop gets approximately 36 rolls per day. Approximate one-day survival after 36 independent checks is 0.9935^36 = 79.1%, ignoring other causes. The pawn calculation multiplies 0.023006668 by one minus toxic resistance, one minus environmental resistance and a pawn-stable 0.85–1.15 factor. A roof prevents the airborne check on a spawned pawn.

**Sources**  
ToxicUtility.DoAirbornePawnToxicDamage; ToxicUtility.DoPawnToxicDamage; GameCondition_ToxicFallout  
GameCondition_ToxicFallout.GameConditionTick, GameCondition_ToxicFallout.DoPawnsToxicDamage, ToxicUtility.DoAirbornePawnToxicDamage, SteadyEnvironmentEffects.SteadyEnvironmentEffectsTick, GameConditionManager.DoSteadyEffects, GameCondition_ToxicFallout.DoCellSteadyEffects, ToxicUtility.DoPawnToxicDamage

**Resolved** · Traced

## 20.06

- [x] **Test volcanic winter, eclipse, solar flare and concurrent conditions**

Volcanic winter fades in sky and temperature changes through condition interpolation. Eclipse and solar flare have separate effects on light and electrical disruption, so the player can see similar shortages through different paths.

Active temperature offsets add through the condition-manager hierarchy. Electricity is disabled if a visible applicable disabling condition exists locally or a parent disables it. Ending one condition need not restore power if another still applies. Eclipse fades toward zero glow over a 200-tick transition. Volcanic winter uses 50,000 ticks, a sky target glow of 0.55 with a 0.3 lerp limit and up to −7 °C. A local power check can still succeed if the solar flare is masked or outside its applicable map even while the temperature offset persists. NoSunlight and VolcanicWinter provide separate sky targets, transition times and maximum lerp while the power-disabling condition is independently queried from the map. A successful temperature or sky transition does not imply that power should recover on that tick. SkyManager blends old and new weather first. It folds applicable local conditions, then parents, into the result via LerpDarken. Each glow blend targets the smaller of current and condition glow, so volcanic winter cannot brighten an eclipse after glow has fallen below 0.55.

**Sources**  
GameCondition_VolcanicWinter.TemperatureOffset; GameCondition_NoSunlight; GameCondition_DisableElectricity; GameConditions_Misc.xml  
GameConditionManager.AggregateTemperatureOffset, GameConditionManager.ElectricityDisabled, GameConditions_Misc.xml, GameCondition_NoSunlight.TransitionTicks, GameCondition_VolcanicWinter.TransitionTicks, GameCondition_VolcanicWinter.TemperatureOffset, GameCondition_NoSunlight.SkyTarget, GameCondition_VolcanicWinter.SkyTarget, GameConditionManager.ElectricityDisabled, SkyManager.CurrentSkyTarget, SkyTarget.LerpDarken, GameConditionManager.GetAllGameConditionsAffectingMap

**Resolved** · Traced

## 20.07

- [x] **Trace flood or water behavior where supported**

Water terrain can enter through permanent terrain, foundation and temporary terrain branches. Traversal tests use terrain passability and actor-specific movement. Dynamic flooding needs evidence for the particular event or tile mechanic.

Temporary flooding has an explicit plant branch. A flood leaves a plant with destroyedByFlooding disabled alone in the terrain-change path, even where an ordinary unsuitable terrain change would destroy it. Removal can set replacement terrain from terrainOnRemoved. Setting temporary water can remove nonnatural flooring when the water definition requests it. A fertility loss is what enters the plant destruction branch. The flood exception protects plants with destroyedByFlooding disabled at that gate. When temporary terrain clears, a defined terrainOnRemoved may place a fresh temporary or ordinary layer. SeasonalFlood places ShallowFloodwater directly. TorrentialRainFlood instead uses the source water's floodTerrain link, allowing marsh, toxic and spring variants. Flood spread rejects existing water, foundations and edifices. TerrainAt exposes the temporary layer to pathing, so ShallowFloodwater and MarshFlood contribute 30 to ordinary terrain path cost and ToxicFlood and SpringFlood contribute 100. These are terrain inputs, not net movement time. ToxicFlood inherits toxic buildup factor 3 and SpringFlood inherits heatPerTick 0.01 and a snow melt radius of 4. Terrain change rechecks plants, filth and incompatible frames or blueprints, and does not generally destroy existing buildings. The four flood terrain declarations do not request the destroysFloors behavior defined for shallow lava. Odyssey defines ShallowFloodwater, MarshFlood, ToxicFlood and SpringFlood as temporary terrain. SeasonalFlood expands over 240,000 ticks then schedules recession after 240,000–360,000 additional ticks, with per-cell removal staggered. The flood terrain cannot freeze while occupying the temporary slot. The seasonal incident requires a surface tile with rivers, outdoor temperature of at least −7 °C and a spring or permanent-summer season. In this installed implementation the season latitude is read through WorldSelector.SelectedTile. It spawns SeasonalFlood at map center. That flood seeks nearby river tiles, expands on a duration-derived interval, waits its drawn 240,000–360,000 ticks after expansion and queues staggered temporary-terrain removal. TorrentialRainFlood is separate and has a 4,000-tick initial delay.

**Sources**  
TerrainGrid.SetTerrain; TerrainGrid.SetTempTerrain; PathGrid; GenStep_Terrain  
TerrainGrid.SetTempTerrain, TerrainGrid.RemoveTempTerrain, TerrainGrid terrain-change plant checks, TerrainGrid.SetTempTerrain, TerrainGrid.RemoveTempTerrain, TerrainGrid.DoTerrainChangedEffects, Flood.CanFloodSpreadInto, SeasonalFlood.SpreadFlood, TorrentialRainFlood.SpreadFlood, TerrainGrid.TerrainAt, TerrainGrid.DoTerrainChangedEffects, PathGrid.CalculatedCostAt, Core/Defs/TerrainDefs/Terrain_Water.xml, Odyssey/Defs/TerrainDefs/Terrain_Water.xml, Terrain_Temporary.xml, geography.csv, Terrain_Temporary.xml, SeasonalFlood.SpreadFlood, SeasonalFlood.MaxFloodDurationTicks, Flood.Tick, IncidentWorker_SeasonalFlooding.CanFireNowSub, IncidentWorker_SeasonalFlooding.TryExecuteWorker, Flood.Tick, SeasonalFlood.GetInitialCells, SeasonalFlood.SpreadFlood, TorrentialRainFlood.StartDelayTicks, Terrain_Temporary.xml

**Resolved** · Traced

