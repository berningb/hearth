# Quest references and tile rules

[[RimWorld class review]] · [[RimWorld simulation chains]] · [[RimWorld code coverage]]

## 99.01

### Can a quest retain a faction reservation after its faction disappears?

A newly added quest enters active tracking and registers for signals before part callbacks. The manager asks active quests. A nonhistorical quest checks its parts. The faction part compares the non-null candidate with its saved reference.

**Result**  
A matching removal notification clears the stored faction. Further checks against that part fail even if the quest remains active.

**Limits and recovery**  
Another quest can still reserve the faction. Historical quests reject the query before scanning parts. Removing the quest also unregisters its signal receiver.

**Evidence**  
QuestManager.Add, QuestManager.IsReservedByAnyQuest, Quest.QuestReserves, QuestPart_ReserveFaction.QuestPartReserves, QuestPart_ReserveFaction.Notify_FactionRemoved, QuestManager.Remove

[QuestPart_ReserveFaction](../Web/review.html#RimWorld.QuestPart_ReserveFaction) · [Trace](../Web/chains.html#99.01)

## 99.02

### How do missing pawn references affect a restored quest?

The pawn reservation part serializes its list by reference. PostLoadInit removes null entries. Membership in the surviving list answers a pawn query when the active quest manager reaches this part.

**Result**  
A surviving match can protect a world pawn during collection, as traced in 59.08.

**Limits and recovery**  
Historical status blocks the reservation even before the manager moves the quest between lists. Other retention reasons still apply.

**Evidence**  
QuestPart_ReservePawns.ExposeData, QuestPart_ReservePawns.QuestPartReserves, Quest.QuestReserves, QuestManager.QuestManagerTick, WorldPawnGC.GetCriticalPawnReason

[QuestPart_ReservePawns](../Web/review.html#RimWorld.QuestPart_ReservePawns) · [Trace](../Web/chains.html#99.02)

## 99.03

### What does an empty tile mutator entry mean?

The custom XML loader reads an element named for a tile mutator. It registers the element name for deferred definition resolution and compares the Required attribute with true ignoring case.

**Result**  
The record stores the first child’s parsed float as chance. An element without children sets chance to 1.

**Limits and recovery**  
Absent Required defaults to false. A present child goes through float parsing, so the empty-element default does not guarantee recovery from malformed content.

**Evidence**  
MutatorChance.LoadDataFromXmlCustom, DirectXmlCrossRefLoader.RegisterObjectWantsCrossRef

[MutatorChance](../Web/review.html#RimWorld.MutatorChance) · [Trace](../Web/chains.html#99.03)

## 99.04

### Can the aurora incident fire without benefiting every colony?

After base game-condition checks, at least one player home must allow ordinary darkness and have sun glow at most 0.5 now and 5,000 ticks ahead. The worker registers the condition with a duration drawn in days and rounded to ticks. The personal thought checks the map or world condition, placement, roof and blindness.

**Result**  
An unroofed, sighted pawn spawned directly or through a parent can qualify. The worker rejects a permanently dark map even when another home enabled the incident.

**Limits and recovery**  
A nonpermanent aurora with more than 200 ticks left shortens to 200 if all maps are bright or all have perpetual darkness. A hidden condition can suppress a letter independently.

**Evidence**  
IncidentWorker_Aurora.CanFireNowSub, IncidentWorker_Aurora.AuroraWillEndSoon, IncidentWorker_MakeGameCondition.TryExecuteWorker, IncidentWorker_MakeGameCondition.TryFireLetter, GameCondition_Aurora.GameConditionTick, ThoughtWorker_GameCondition.CurrentStateInternal, ThoughtWorker_Aurora.CurrentStateInternal

[IncidentWorker_Aurora](../Web/review.html#RimWorld.IncidentWorker_Aurora) · [IncidentWorker_MakeGameCondition](../Web/review.html#RimWorld.IncidentWorker_MakeGameCondition) · [GameCondition_Aurora](../Web/review.html#RimWorld.GameCondition_Aurora) · [ThoughtWorker_GameCondition](../Web/review.html#RimWorld.ThoughtWorker_GameCondition) · [ThoughtWorker_Aurora](../Web/review.html#RimWorld.ThoughtWorker_Aurora) · [Trace](../Web/chains.html#99.04)

## 99.05

### Does a successful incident return always mean cargo landed?

The incident wrapper receives a target map. If the definition requires colonists and no free colonists are spawned there, it returns true immediately. When reached, the resource worker generates the resource set, picks a drop spot, requests pods with a 110-tick delay and slag, prevents instant initialization drops and sends a positive letter.

**Result**  
Worker success enables tale handling. After a normal worker return the wrapper records the incident and can discover an Anomaly codex entry even if a worker returned false.

**Limits and recovery**  
The earlier colonist guard bypasses both worker and record call. Applicability depends on the actual definition’s requirement. A drop request alone says nothing about eventual retrieval.

**Evidence**  
IncidentWorker.TryExecute, IncidentWorker_ResourcePodCrash.TryExecuteWorker, DropPodUtility.DropThingsNear, Storyteller.RecordIncidentFired

[IncidentWorker_ResourcePodCrash](../Web/review.html#RimWorld.IncidentWorker_ResourcePodCrash) · [Trace](../Web/chains.html#99.05)

## 99.06

### Does a successful arithmetic quest preflight calculate the result?

The quest generator asks an Add node to test against a slate. TestRun invokes an optional slate callback and the node tests only whether the destination key is nonempty.

**Result**  
RunInt resolves the two double operands from the current quest slate and stores their sum under the resolved key.

**Limits and recovery**  
Test exceptions log and return false. Run logs exceptions with the slate. Passing preflight alone establishes neither operand resolution nor a write.

**Evidence**  
QuestNode.TestRun, QuestNode.Run, QuestNode_Add.TestRunInt, QuestNode_Add.RunInt

[QuestNode_Add](../Web/review.html#RimWorld.QuestGen.QuestNode_Add) · [Trace](../Web/chains.html#99.06)

## 99.07

### When is a random quest delay drawn and what can postpone it?

The random delay part receives an enable request. It draws delayTicks before delegating to the base enable method, which records the current tick. Both range and selected delay have serialization paths.

**Result**  
At or beyond enableTick plus delayTicks the delay completes if its optional player-home requirement is satisfied. Completion disables the part before sending the main and additional nonempty signals.

**Limits and recovery**  
A missing required home holds completion past the deadline. The base duplicate-enable guard runs after the subclass draw. The debug assignment of 833 to 2,500 is not a universal duration.

**Evidence**  
QuestPart_DelayRandom.Enable, QuestPart_DelayRandom.ExposeData, QuestPart_DelayRandom.AssignDebugData, QuestPartActivable.Enable, QuestPart_Delay.QuestPartTick, QuestPart_Delay.DelayFinished, QuestPartActivable.Complete

[QuestPart_DelayRandom](../Web/review.html#RimWorld.QuestPart_DelayRandom) · [Trace](../Web/chains.html#99.07)

## 99.08

### Does hiding the shuttle countdown stop the timer?

Quest signal delivery filters non-global tags by quest prefix and parts by listening mode. The shuttle leave delay delegates to the base handler first. If still enabled, a matching disable tag disables it. The alert independently requires a spawned shuttle and becomes critical below 60,000 ticks.

**Result**  
The shuttle inspection text uses remaining time. Replacing a pawn reference updates the required-pawn list on a surviving shuttle.

**Limits and recovery**  
Missing shuttle suppresses the alert without invoking Disable there. A missing disable list is rebuilt after loading. Signal handler exceptions are logged per part.

**Evidence**  
Quest.Notify_SignalReceived, QuestPart_ShuttleLeaveDelay.Notify_QuestSignalReceived, QuestPart_ShuttleLeaveDelay.get_AlertReport, QuestPart_ShuttleLeaveDelay.get_AlertCritical, QuestPart_ShuttleLeaveDelay.ExposeData, QuestPart_ShuttleLeaveDelay.ReplacePawnReferences

[QuestPart_ShuttleLeaveDelay](../Web/review.html#RimWorld.QuestPart_ShuttleLeaveDelay) · [Trace](../Web/chains.html#99.08)

## 99.09

### Why can a water devourer assault use more than its discounted budget?

Both variants request an entity-faction devourer group. Land uses edge walk-in. Water uses emergence. Water multiplies group points by 0.7 first. Below minimum it replaces that result with twice the minimum. Land checks the unscaled budget and raises both incident and group points when below minimum.

**Result**  
Water assigns the new lord to the incident before arrival. Land creates its lord with the generated list after arrival. The graph’s sole toil assigns DevourerAssault duty to all owned pawns.

**Limits and recovery**  
Both generate the group before trying to resolve a spawn center. Failure returns false before arrival or the standard letter.

**Evidence**  
IncidentWorker_DevourerAssault.TryExecuteWorker, IncidentWorker_DevourerWaterAssault.TryExecuteWorker, LordJob_DevourerAssault.CreateGraph, LordToil_DevourerAssault.UpdateAllDuties

[IncidentWorker_DevourerAssault](../Web/review.html#RimWorld.IncidentWorker_DevourerAssault) · [IncidentWorker_DevourerWaterAssault](../Web/review.html#RimWorld.IncidentWorker_DevourerWaterAssault) · [LordJob_DevourerAssault](../Web/review.html#RimWorld.LordJob_DevourerAssault) · [LordToil_DevourerAssault](../Web/review.html#RimWorld.LordToil_DevourerAssault) · [Trace](../Web/chains.html#99.09)

## 99.10

### Can an accepted meteorite incident succeed before the crash letter arrives?

The meteorite worker searches for a light-terrain target and reruns the search at execution. It requires enough standable space for the maximum mineable count at the selected footprint. The meteorite maker draws 8 to 20 buildings by default and uses a single mineable definition for the group. The worker spawns an incoming skyfaller and attaches an impact letter based on its first item.

**Result**  
The skyfaller's impact handler tries to spawn the contents, clears what remains in its container and delivers the attached letter before destroying itself. Resource rock gets a positive letter and other rock a neutral one.

**Limits and recovery**  
The search allows roofed cells, rejects buildings and items at the landing cell and requests colonist avoidance. With Royalty it rejects a footprint overlapping a completed monument's expanded area. Failure to find the execution cell returns false before generating contents.

**Evidence**  
IncidentWorker_MeteoriteImpact.CanFireNowSub, IncidentWorker_MeteoriteImpact.TryFindCell, IncidentWorker_MeteoriteImpact.SpawnMeteoriteIncoming, IncidentWorker_MeteoriteImpact.TryExecuteWorker, IncidentWorker_MeteoriteImpact.MakeLetter, ThingSetMaker_Meteorite.Generate, Skyfaller.Impact

[IncidentWorker_MeteoriteImpact](../Web/review.html#RimWorld.IncidentWorker_MeteoriteImpact) · [Trace](../Web/chains.html#99.10)

## 99.11

### Can a trade caravan announce its arrival without getting a trade lord?

The neutral group resolver chooses an entry point and faction when those are missing. The trader worker chooses an unspecified trader kind by the map- and faction-specific commonality. Faction mismatches, slaver ideology objections and missing faction-specific permits can reduce a kind to zero weight. After resolving parameters, the worker rejects a hostile faction or an empty generated group.

**Result**  
It spawns the group, fills each available food need and sends the caravan letter. Then it searches for a spot just outside the colony reachable by every member before creating the trade lord.

**Limits and recovery**  
A meeting-spot failure returns false after the spawn and letter. This branch does not roll back either action.

**Evidence**  
IncidentWorker_NeutralGroup.TryResolveParmsGeneral, IncidentWorker_NeutralGroup.SpawnPawns, IncidentWorker_TraderCaravanArrival.TryResolveParmsGeneral, IncidentWorker_TraderCaravanArrival.TraderKindCommonality, IncidentWorker_TraderCaravanArrival.TryExecuteWorker, IncidentWorker_TraderCaravanArrival.SendLetter, LordMaker.MakeNewLord

[IncidentWorker_NeutralGroup](../Web/review.html#RimWorld.IncidentWorker_NeutralGroup) · [IncidentWorker_TraderCaravanArrival](../Web/review.html#RimWorld.IncidentWorker_TraderCaravanArrival) · [Trace](../Web/chains.html#99.11)

## 99.12

### Can an orbital trader arrive without a working communications console?

Preflight applies the base conditions and rejects a map with five or more passing ships. Execution selects an unspecified orbital trader kind by commonality. Factionless kinds qualify directly. A faction-bound kind must find a matching faction and at least one free colonist who can trade with it. The ship creation path resolves the kind's faction again.

**Result**  
An eligible powered console, or one without a power component, enables the arrival letter and sets WasAnnounced. Either way, execution registers the ship and generates stock for the trader definition and current tile.

**Limits and recovery**  
Failure to draw an unspecified kind returns false. A prefilled kind skips this local selection and eligibility filter. The five-ship test is in preflight and is not repeated in the execution body.

**Evidence**  
IncidentWorker_OrbitalTraderArrival.CanFireNowSub, IncidentWorker_OrbitalTraderArrival.TryExecuteWorker, IncidentWorker_OrbitalTraderArrival.CanSpawn, IncidentWorker_OrbitalTraderArrival.GetFaction, PassingShipManager.AddShip, TradeShip.GenerateThings

[IncidentWorker_OrbitalTraderArrival](../Web/review.html#RimWorld.IncidentWorker_OrbitalTraderArrival) · [Trace](../Web/chains.html#99.12)

## 99.13

### What happens when the abasia joiner letter is accepted, rejected or left waiting?

The wanderer quest creates a refugee with abasia, passes the pawn to the world when needed and adds delivery by drop pod. The subclass puts quest-qualified accept and reject signals in a choice letter. Accept sends its signal and removes the letter. The associated quest branch changes the pawn to the player faction and ends the quest successfully. Reject instead requests the denied-joining thought and ends in failure.

**Result**  
The quest independently adds a 60,000-tick failure delay. The letter also starts a 60,000-tick timeout.

**Limits and recovery**  
The accept option is disabled when no usable map resolves or the selected map is on a space layer. Archived letters expose only Close.

**Evidence**  
QuestNode_Root_WandererJoin.RunInt, QuestNode_Root_WandererJoin.AddSpawnPawnQuestParts, QuestNode_Root_WandererJoinAbasia.GeneratePawn_NewTemp, QuestNode_Root_WandererJoinAbasia.AddSpawnPawnQuestParts, QuestNode_Root_WandererJoinAbasia.SendLetter_NewTemp, QuestNode_Root_WandererJoinAbasia.RunInt, ChoiceLetter_AcceptJoiner.get_Choices, QuestPart_SetFaction.Notify_QuestSignalReceived

[QuestNode_Root_WandererJoin](../Web/review.html#RimWorld.QuestGen.QuestNode_Root_WandererJoin) · [QuestNode_Root_WandererJoinAbasia](../Web/review.html#RimWorld.QuestGen.QuestNode_Root_WandererJoinAbasia) · [QuestPart_SetFaction](../Web/review.html#RimWorld.QuestPart_SetFaction) · [Trace](../Web/chains.html#99.13)

## 99.14

### Does a site keep every threat point assigned during quest generation?

The default-parameter node calls SiteMakerHelper with the slate's points. The helper divides those points evenly among parts marked wantsThreatPoints and passes zero to the other workers. The ambush worker scales its default share to 80 percent. The threat-points node stores the sum from the existing site when given one, otherwise it adds the supplied part parameters.

**Result**  
On the configured signal, a quest part can overwrite every matching part's points with the current threat points of a specified map multiplied by its factor. Later reads of ActualThreatPoints sum the modified parameters.

**Limits and recovery**  
Missing site, part definition or loaded source map prevents that overwrite. In the absence of a site and supplied parameters, the getter writes zero.

**Evidence**  
QuestNode_GetDefaultSitePartsParams.SetVars, SiteMakerHelper.GenerateDefaultParams, SitePartWorker_Ambush.GenerateDefaultParams, QuestNode_GetSiteThreatPoints.RunInt, Site.get_ActualThreatPoints, QuestPart_SetSitePartThreatPointsToCurrent.Notify_QuestSignalReceived

[QuestNode_GetDefaultSitePartsParams](../Web/review.html#RimWorld.QuestGen.QuestNode_GetDefaultSitePartsParams) · [SiteMakerHelper](../Web/review.html#RimWorld.Planet.SiteMakerHelper) · [SitePartWorker_Ambush](../Web/review.html#RimWorld.Planet.SitePartWorker_Ambush) · [QuestNode_GetSiteThreatPoints](../Web/review.html#RimWorld.QuestGen.QuestNode_GetSiteThreatPoints) · [QuestPart_SetSitePartThreatPointsToCurrent](../Web/review.html#RimWorld.QuestPart_SetSitePartThreatPointsToCurrent) · [Trace](../Web/chains.html#99.14)

## 99.15

### Can the quest site-part selector use a definition above its usual point threshold?

The tag node tries up to two selections. It rolls optional tags first, then admits only guaranteed tags on the fallback pass. For each resulting tag it computes a subset whose minimum points fit the slate budget. If that subset is empty, it restores the full candidate list for the tag. The helper then selects available, nonduplicate, compatible parts with an eligible owner, or checks shared faction eligibility when none was supplied.

**Result**  
Success writes the parts and their count to the slate and optionally stores the resolved faction. Active quest generation also publishes a description constant for each chosen part.

**Limits and recovery**  
A candidate list that cannot produce a compatible part or a shared eligible faction can fail either attempt. The test returns false and the run wrapper logs unresolved site parts when both attempts fail.

**Evidence**  
QuestNode_GetSitePartDefsByTagsAndFaction.TestRunInt, QuestNode_GetSitePartDefsByTagsAndFaction.RunInt, QuestNode_GetSitePartDefsByTagsAndFaction.TrySetVars, SiteMakerHelper.SitePartDefsWithTag, SiteMakerHelper.TryFindSiteParams_MultipleSiteParts, SiteMakerHelper.TryFindNewRandomSitePartFor, SiteMakerHelper.TryFindRandomFactionFor

[QuestNode_GetSitePartDefsByTagsAndFaction](../Web/review.html#RimWorld.QuestGen.QuestNode_GetSitePartDefsByTagsAndFaction) · [Trace](../Web/chains.html#99.15)

## 99.16

### Does a quest skyfaller node use the specialized skyfaller quest part?

The SpawnSkyfaller node makes a skyfaller from the definition and contents, then puts that object in a SpawnThing part along with its signal, map parent and optional landing cell and flags. On its matching signal SpawnThing uses a valid explicit cell first, otherwise it can try the ship landing area and other fallback searches. A missing or destroyed map parent causes a retarget attempt and clears the old cell.

**Result**  
SpawnThing requests near placement and sets its spawned flag immediately afterward. With a single contained item it uses that item as the quest look target. The separate Skyfaller part instead discards destroyed payload entries and spawns on its stored drop spot.

**Limits and recovery**  
SpawnThing exits for a valid parent without a map and does not gate its spawned flag on the placement result. The separate Skyfaller part can attempt retargeting before checking whether the received signal matches.

**Evidence**  
QuestNode_SpawnSkyfaller.RunInt, SkyfallerMaker.MakeSkyfaller, QuestPart_SpawnThing.Notify_QuestSignalReceived, QuestPart_SpawnThing.get_QuestLookTargets, QuestPart_Skyfaller.Notify_QuestSignalReceived

[QuestNode_SpawnSkyfaller](../Web/review.html#RimWorld.QuestGen.QuestNode_SpawnSkyfaller) · [QuestPart_SpawnThing](../Web/review.html#RimWorld.QuestPart_SpawnThing) · [QuestPart_Skyfaller](../Web/review.html#RimWorld.QuestPart_Skyfaller) · [Trace](../Web/chains.html#99.16)

## 99.17

### Which class actually drives an ancient heat vent?

The Odyssey heat vent tile worker selects AncientHeatVent. The base worker rejects invalid or overlapping sites and creates the chosen definition with ThingMaker before spawning it. Odyssey/Defs/ThingDefs_Buildings/Buildings_Natural.xml lines 164–166 and 265–292 give the definition its parent’s Building_AncientVent class and a CompAncientHeatVent component. The similarly named empty Building_AncientHeatVent subclass is not selected by that definition.

**Result**  
At spawn the base building checks whether the associated condition is active when it has a long-term emitter. While on, the component maintains sound and pushes configured nonzero heat at 20-tick hash intervals. Separate interval code drives the visual ramp and pulse.

**Limits and recovery**  
Turning off ends the sound. The heat subtype opts into the pawn scan but inherits an empty ApplyPawnEffect here. A pawn passing through that loop alone does not establish direct damage.

**Evidence**  
TileMutatorWorker_AncientHeatVent.get_AncientVentDef, TileMutatorWorker_AncientVent.GenerateNonCriticalStructures, ThingMaker.MakeThing, Building_AncientVent.SpawnSetup, CompAncientVent.CompTick, CompAncientVent.ApplyPawnEffect, CompAncientHeatVent.get_AppliesEffectsToPawns, CompAncientHeatVent.CompTickInterval

[TileMutatorWorker_AncientHeatVent](../Web/review.html#RimWorld.TileMutatorWorker_AncientHeatVent) · [TileMutatorWorker_AncientVent](../Web/review.html#RimWorld.TileMutatorWorker_AncientVent) · [Building_AncientVent](../Web/review.html#RimWorld.Building_AncientVent) · [Building_AncientHeatVent](../Web/review.html#RimWorld.Building_AncientHeatVent) · [CompAncientHeatVent](../Web/review.html#RimWorld.CompAncientHeatVent) · [CompAncientVent](../Web/review.html#RimWorld.CompAncientVent) · [CompProperties_AncientHeatVent](../Web/review.html#RimWorld.CompProperties_AncientHeatVent) · [Trace](../Web/chains.html#99.17)

## 99.18

### Are the two blood-rain overlays recreated each time weather starts?

BloodRain lists both blood fog and rain overlay classes. The weather worker requests each listed type through a generic pool method during construction. The pool returns the first instance compatible with the requested type or constructs and retains a new one. Rain uses speeds 0.015 and 0.022. The fog layer uses 0.0005 and 0.0004.

**Result**  
The worker resets its overlay entries when weather starts. Weather ticks pass the blend factor to the overlays, and drawing invokes each overlay with the map.

**Limits and recovery**  
Weather end resets those entries again. A reset here does not remove the pooled instance. The visual speeds do not determine pawn exposure.

**Evidence**  
WeatherWorker constructor, WeatherPartPool.GetInstanceOf, WeatherOverlay_BloodRain constructor, WeatherOverlay_BloodFog constructor, WeatherWorker.OnWeatherStart, WeatherWorker.WeatherTick, WeatherWorker.DrawWeather, WeatherWorker.OnWeatherEnd

[WeatherWorker](../Web/review.html#Verse.WeatherWorker) · [WeatherPartPool](../Web/review.html#RimWorld.WeatherPartPool) · [WeatherOverlay_BloodRain](../Web/review.html#RimWorld.WeatherOverlay_BloodRain) · [WeatherOverlay_BloodFog](../Web/review.html#RimWorld.WeatherOverlay_BloodFog) · [Trace](../Web/chains.html#99.18)

## 99.19

### Why does the undercave collapse component not run on every map?

Map initialization scans concrete map component subclasses but skips descendants of CustomMapComponent. The Undercave generator lists its own component explicitly. The second pass considers generator-specific types and constructs a component with the map only when missing. The undercave component persists references to the pit gate and exit.

**Result**  
Beginning collapse requests chunked fleshmass destruction if that component exists, plays rumbling audio and asks for a 120-tick shake at amplitude 0.2.

**Limits and recovery**  
The tick callback ends its running sustainer when the player views another map and returns when the pit gate is absent or the map is not current. Creation exceptions are logged by the map factory.

**Evidence**  
Map.FillComponents, UndercaveMapComponent.Notify_BeginCollapsing, UndercaveMapComponent.MapComponentTick, UndercaveMapComponent.ExposeData

[UndercaveMapComponent](../Web/review.html#RimWorld.UndercaveMapComponent) · [Trace](../Web/chains.html#99.19)

