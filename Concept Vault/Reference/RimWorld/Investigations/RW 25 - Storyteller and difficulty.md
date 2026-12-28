# Storyteller and difficulty

<!-- chains start -->
**Follow the simulation**

- [[RW 57 - Production and exchange#57.07|57.07 · When can an incoming purchase change the colony's tracked wealth?]]
- [[RW 80 - Interface and settings#80.11|80.11 · What changes immediately when the player chooses another storyteller mid-save?]]
- [[RW 80 - Interface and settings#80.12|80.12 · How are Custom difficulty values initialized and reset from a preset?]]
- [[RW 89 - Incidents and quest workers#89.01|89.01 · Why do work sites become rarer even when a colony grows stronger?]]
- [[RW 89 - Incidents and quest workers#89.03|89.03 · What actually starts a work site's surprise reinforcement roll?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 46 - Travel and world events#46.03|46.03 · How does a detected caravan site schedule follow-up raids?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - events|Related chapter]] · 6 of 8 resolved

## 25.01

- [x] **Compare storyteller components and scheduling windows**

Storyteller components produce attempts using distinct schedules. The Random main component uses a 1.35-day mean interval and minimum age, with point-bearing events multiplied by a 0.5–1.5 roll.

RandomMain polls its MTB with a 1,000-tick interval and 60,000-tick days. Space scales the mean and also rejects a candidate inside its minimum spacing from the last incident, giving two independent brakes. Cassandra's ordinary large-threat cycle starts after day 11 with 4.6 on and 6 off days, one to two incidents, and 1.9 days minimum spacing. Phoebe starts after day 13, with eight on and eight off days and one large threat. Randy starts after day one and uses a 1.35-day mean-time-between roll at 1,000-tick intervals. Tutorial uses its own configured components. Colony incident times remain conditional on eligibility and execution.

**Sources**  
Storytellers.xml, StorytellerComp_RandomMain, StorytellerComp_CategoryMTB.MakeIntervalIncidents  
StorytellerComp_RandomMain.MakeIntervalIncidents, Storytellers.xml, Storytellers.xml, Storyteller.MakeIncidentsForInterval, StorytellerComp_OnOffCycle.MakeIntervalIncidents, StorytellerComp_RandomMain.MakeIntervalIncidents

**Resolved** · Traced

## 25.02

- [x] **Trace wealth, population, adaptation and difficulty multipliers**

Default threat points sum wealth and pawn contributions, then multiply target random factor, interpolated adaptation effect, threat scale and age-of-colony curve. Quest lodgers are excluded and the upper clamp is 10,000.

The pre-cap score multiplies the sum of wealth and pawn contributions, so doubling threatScale doubles that score at unchanged adaptation and age. The final upper clamp yields the same 10,000 when both scaled results exceed the cap. For each contributing pawn, health applies the factor 0.35 plus 0.65 times summary health, so 50% health counts as 67.5% of the pre-health value. Cryptosleep applies 0.3, slaves apply 0.75, and age can apply another curve. A trainable fighting animal contributes 8% of combat power on-map or 5.6% in a caravan before health. The combined wealth and pawn score uses target randomness, interpolated adaptation, difficulty and days settled. The lower clamp is seeded in 2,500-tick bands from 35 to the difficulty ceiling, while the upper cap is 10,000.

**Sources**  
StorytellerUtility.DefaultThreatPointsNow  
StorytellerUtility.DefaultThreatPointsNow, StorytellerUtility.DefaultThreatPointsNow, StorytellerUtility.GlobalPointsMin

**Resolved** · Traced

## 25.03

- [x] **Check cooldowns, forced incidents and category conflicts**

Queued execution and naturally scheduled component attempts use separate paths. Category selection filters usable incidents before execution, and an execution path can still fail after a selection.

Natural category attempts first enumerate usable definitions. A queued FiringIncident has a concrete def and parameters and therefore has no weighted fallback to another definition if execution fails. Recent-fire protection uses the target's recorded incident ticks and tests both the candidate and its configured comparison incidents against the candidate's cooldown. Forced parameters bypass the generic target, cooldown and population checks but still call worker feasibility. A queued incident retries its same entry until its configured duration expires and polls on an 833-tick phase seeded by FireTick. It never chooses a replacement category or definition.

**Sources**  
Storyteller.MakeIncidentsForInterval / TryFire, IncidentQueue, StorytellerComp.UsableIncidentsInCategory  
StorytellerComp.UsableIncidentsInCategory, IncidentQueue, Storyteller.TryFire, IncidentWorker.CanFireNow, IncidentWorker.FiredTooRecently, IncidentQueue.IncidentQueueTick, Storyteller.TryFire

**Resolved** · Traced

## 25.04

- [x] **Trace points to final incident choices**

Threat budget arrives in IncidentParms, then the storyteller picks among usable weighted defs. Raid execution separately resolves a faction pawn group and arrival cells, so increasing points does not force one threat definition.

RandomMain multiplies nonnegative incident points by its random factor before selection. A negative sentinel bypasses this multiplication. The raid then resolves actual pawns and arrival using worker choices, so a scaled budget is an input rather than a head count. The storyteller filters by category and worker eligibility, then weights candidates by base chance, population and intent factors, worker multiplier and the target's recent incidence history. Enemy raid generation next resolves points and faction, chooses strategy and arrival mode, resolves age and spawn center, adjusts points for those choices, and spawns that strategy's threats or a combat pawn group. Empty generated groups fail. The final pawn count is recorded separately from the initial budget.

**Sources**  
StorytellerUtility.DefaultParmsNow, StorytellerComp.TrySelectRandomIncident, IncidentWorker_Raid  
StorytellerComp_RandomMain.GenerateParms, StorytellerComp.TrySelectRandomIncident, IncidentWorker_Raid, StorytellerComp.UsableIncidentsInCategory, StorytellerComp.IncidentChanceFinal, IncidentWorker_Raid.TryGenerateRaidInfo

**Resolved** · Traced

## 25.05

- [ ] **Measure recovery after deaths and population losses**

Violent downings and pawn losses use separate population curves. A death in the same tick removes the pending downing before calculating the loss. Adaptation growth is evaluated every 30,000 ticks.

Downing creates a pending pawn event. Death in the same tick removes that entry and uses the lost-colonist curve at Population minus one. For a surviving downed pawn, the regular tick processes the downed curve before checking growth on the 30,000-tick boundary. Growth can skip while nonnegative adaptation is inside the starting grace window. Adaptation loss comes from separate storyteller curves for violent downs and permanent losses. A death in the same tick removes the queued downing and evaluates the loss curve at population minus one. Every 30,000 ticks, eligible growth adds half the growth-curve value, multiplied by difficulty only above zero, and caps at the storyteller maximum. An early run with nonnegative adaptation can defer this growth through its grace period.

**Sources**  
StoryWatcher_Adaptation.Notify_PawnEvent / ResolvePawnEvent / AdaptationWatcherTick  
StoryWatcher_Adaptation.ResolvePawnEvent, StoryWatcher_Adaptation.AdaptationWatcherTick, StoryWatcher_Adaptation.ResolvePawnEvent, StoryWatcher_Adaptation.AdaptationWatcherTick, Storytellers.xml

**Still open**  
A measured recovery trajectory still depends on the chosen colonist losses, storyteller, difficulty and follow-up state.

## 25.06

- [ ] **Compare eligible incidents with executed events and failed starts**

CanFireNow is a feasibility check. TryExecute applies its own checks and can fail while finding the actual location or group. The existing startup probe sampled 42 eligible map incidents and seven eligible world incidents without executing them.

TryExecute even returns true without invoking its worker when a colonist-required map has zero free colonists spawned. A logged boolean alone can therefore overcount actual spawned incidents. Workers can also fail while constructing their concrete group or site. TryFire tests feasibility again before executing. An eligible raid can still return false when faction, arrival mode, arrival site or a nonempty fallback pawn group cannot be resolved. Separately, IncidentWorker.TryExecute reports true without invoking its worker when a colonist-required map has no free colonists spawned. Storyteller updates incident records only after true, so a record does not prove that actors spawned.

**Sources**  
IncidentWorker.CanFireNow / TryExecute, live.html  
IncidentWorker.TryExecute, IncidentWorker.CanFireNow, IncidentWorker_Raid, Storyteller.TryFire, IncidentWorker.TryExecute, IncidentWorker_Raid.TryGenerateRaidInfo

**Still open**  
Counts of eligibility, worker failure and materialized incidents are empirical and remain unmeasured.

## 25.07

- [x] **Track multi-map target selection and concurrent threats**

The storyteller supplies a list of targets to each component. Map and caravan contexts can have different target tags, and a pocket map borrows its source map for default threat points.

RandomMain evaluates targets individually. A space target applies a space timing factor and global last-incident spacing while a land target does not apply that branch. A pocket map can inherit its source map's threat point calculation without becoming the same incident target. Each component iterates all loaded maps, then player-controlled caravans, then world. A disallowed tag vetoes a target even if another tag allows it. Ongoing enabled quest incident parts run afterward. The iterator can produce multiple threats in one interval. TryFire updates that target's history and global lastIncidentTick between yields, so a later global-spacing branch can observe earlier success in the same interval.

**Sources**  
Storyteller.AllIncidentTargets / MakeIncidentsForInterval, StorytellerUtility.DefaultThreatPointsNow  
Storyteller.AllIncidentTargets, StorytellerComp_RandomMain.MakeIntervalIncidents, StorytellerUtility.DefaultThreatPointsNow, Storyteller.AllIncidentTargets, Storyteller.MakeIncidentsForInterval, Storyteller.TryFire, StorytellerComp_RandomMain.MakeIntervalIncidents

**Resolved** · Traced

## 25.08

- [x] **Test scenario overrides and starting conditions**

Scenario scheduled events choose a home map at execution time. A failed worker attempt ends that scenario part, even when it was set to repeat. Disable Incident is checked in worker eligibility against the specific definition.

The scenario part returns before any deadline handling while there is no player home map. At or after the deadline it picks a currently valid home map and calls TryExecute directly. A worker false result ends even a repeating part. On success, repeat advances the previous deadline by 60,000 times the sampled interval if the interval configuration permits. The normal disabled-incident gate belongs to CanFireNow, so it is not automatically checked by that direct call.

**Sources**  
ScenPart_CreateIncident.PostGameStart / Tick, IncidentWorker.CanFireNow  
ScenPart_CreateIncident.Tick, IncidentWorker.TryExecute, IncidentWorker.CanFireNow

**Resolved** · Traced

