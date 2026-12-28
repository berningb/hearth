# Long-run evidence

<!-- chains start -->
**Follow the simulation**

- [[RW 95 - Raids, endings, audio and randomness#95.10|95.10 · Does a seeded choice advance the surrounding simulation random sequence?]]
- [[RW 95 - Raids, endings, audio and randomness#95.11|95.11 · Why can rare event checks use two draws instead of one?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 48 - Interface and history#48.06|48.06 · Why do dates with no home map still accumulate flat history graph values?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - live|Related chapter]] · 0 of 8 resolved

## 42.01

- [ ] **Repeat with fixed and varied seeds**

World generation converts a seed string into a seed. Loading uses a separate world reconstruction path. A saved checkpoint repeats an existing world and does not exercise fresh world generation.

World generation saves the surrounding random state. It derives the world seed from the seed string and combines it with setup or generation step seed parts. Changing one step’s random draw count need not shift every later step because each is reseeded. The surrounding state is restored afterward.

**Sources**  
WorldGenerator.GetSeedFromSeedString, WorldGenerator.GenerateFromScribe, WorldInfo.ExposeData  
WorldGenerator.GenerateWorld, WorldGenerator.GeneratePlanetLayer, WorldGenerator.GetSeedFromSeedString

**Still open**  
A fixed generation seed alone cannot guarantee identical asynchronous scheduling or subsequent player decisions.

## 42.02

- [ ] **Compare early, established and late colonies**

Threat calculations read current target conditions. Wealth and pawn population have separate trackers, so matching elapsed days alone does not control for progression.

The progression score adds 0.0001 per point of storyteller wealth to its count term. Holding the count constant, 10,000 more storyteller wealth adds one point. Actual threat points use separate nonlinear curves and difficulty scaling. This distinction matters when defining comparable milestones.

**Sources**  
StorytellerUtility.DefaultThreatPointsNow, WealthWatcher.WealthTotal, MapPawns.FreeColonistsSpawned  
StorytellerUtility.GetProgressScore, StorytellerUtility.DefaultThreatPointsNow

**Still open**  
Early, middle and late colony outcomes need specified populations and economies.

## 42.03

- [ ] **Measure rare outcomes with sample size and uncertainty**

Positive selection weight and event frequency are different measurements. The six ordered interaction pairs share three pawns and cannot serve as six independent colony trials.

A useful denominator for a weighted choice is the sum of positive weights left after all gates on that draw. Two surviving weights of one and three give the first a conditional share of one quarter. That share omits the chance of reaching the draw and subsequent worker failure.

**Sources**  
InteractionWorker.RandomSelectionWeight, live interaction probe  
NaturalRandomQuestChooser.ChooseNaturalRandomQuest, QuestScriptDef.CanRun

**Still open**  
A confidence interval for observed events requires independent trials and counts.

## 42.04

- [ ] **Track distribution of idle time, walking, useful work and failures**

A pawn can be walking during a wander job. Movement and job classification overlap. An interval sample cannot recover very short jobs between observations.

Movement is a separate state from the current job. A walking delivery and a stationary delivery share a job definition. Counting both walking time and all delivery time in a single additive budget would double-count some ticks. Classify each interval by the pair of job and movement state.

**Sources**  
Pawn_PathFollower.Moving, Pawn.CurJobDef, sample series every 500 ticks  
Pawn_PathFollower.Moving, Pawn_JobTracker.StartJob, Pawn_JobTracker.EndCurrentJob

> [!note]- Earlier observation
> 483 pawn samples, including 145 GotoWander, 137 LayDown and 41 HaulToCell. Movement was true in 244 samples. These categories overlap.

**Still open**  
Code defines categories but supplies no population-wide duration distribution.

## 42.05

- [ ] **Follow population, wealth, mood, nutrition and health together**

Population, current wealth, food need, mood and summary health can be sampled on the same tick. Food need measures individual satiety, not stored nutrition.

A snapshot of FreeColonistsSpawned excludes members traveling off map. A pawn entering a caravan can change the sampled averages without a change to anyone’s food or mood. The wealth getter also has a 5,000-tick cache gate, so paired readings can have different effective ages.

**Sources**  
MapPawns.FreeColonistsSpawned, WealthWatcher.WealthTotal, needs and health trackers  
MapPawns.FreeColonistsSpawned, WealthWatcher.RecountIfNeeded, Caravan.ExposeData

> [!note]- Earlier observation
> From tick 500 through 80,500 the three starting pawns ranged from 6–100% food and 23–82% mood. Recorded summary health stayed at 100%.

**Still open**  
Longitudinal correlations require repeated observations or a specified full model.

## 42.06

- [ ] **Compare peaceful, hostile, extreme climate and resource-poor starts**

Biome temperature and threat settings can change independently. Comparing an ice sheet at high difficulty with a peaceful forest would not isolate either factor.

Rainfall and temperature are passed to world generation, while threat scale is applied later to storyteller points. Holding a seed fixed while changing both temperature and difficulty still changes two independent inputs. A climate comparison should hold the difficulty multiplier and starting roster fixed.

**Sources**  
World generation and StorytellerUtility.DefaultThreatPointsNow  
WorldGenerator.GenerateWorld, StorytellerUtility.DefaultThreatPointsNow

**Still open**  
The classes alone cannot predict survival rates for four colony populations.

## 42.07

- [ ] **Record contradictions between code, UI and observed outcomes**

A cached wealth reading and a forced recount are different observations. Differences between two readings need an item and pawn breakdown before attributing them to a UI issue.

Two readings made at the same tick can differ if one path forced a recount and another retained a still-valid cached total. The stale boundary is strict. A difference at age 5,000 is consistent with caching, but identifying its cause needs the last recount tick and a component breakdown.

**Sources**  
WealthWatcher.RecountIfNeeded, WealthWatcher.ForceRecount, WealthWatcher.CalculateWealthItems  
WealthWatcher.RecountIfNeeded, WealthWatcher.ForceRecount

**Still open**  
No new interface observations were collected. A possible explanation is not a confirmed discrepancy.

## 42.08

- [ ] **Repeat after version updates and isolate changed definitions**

The local baseline is build 1.7.5041 rev1065. Runtime records are keyed by family and name because identical names exist in several families. A changed count alone cannot identify a changed worker.

A version comparison needs to separate changes to definition names from patch operations that edit an existing record and changes inside its worker. A stable family and name pair can mask a new parent or a changed recipe prerequisite, as in the Royalty prosthetics patch.

**Sources**  
Script explorer, definition atlas, ModsConfig.xml, LoadedModManager.LoadAllActiveMods  
LoadedModManager.ApplyPatches, LoadedModManager.ParseAndProcessXML, Recipes_Prosthetics.xml

**Still open**  
Only build 1.7.5041 rev1065 is in this comparison.

