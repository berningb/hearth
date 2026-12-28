# Incidents and quest workers

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 89 - Incidents and quest workers#89.01|89.01 · Why do work sites become rarer even when a colony grows stronger?]]
- [[RW 89 - Incidents and quest workers#89.02|89.02 · Why can a work site belong to a faction absent from ordinary diplomacy?]]
- [[RW 89 - Incidents and quest workers#89.03|89.03 · What actually starts a work site's surprise reinforcement roll?]]
- [[RW 89 - Incidents and quest workers#89.04|89.04 · Why do beggars ask for resources the colony can plausibly provide?]]
- [[RW 89 - Incidents and quest workers#89.05|89.05 · When do delivered gifts count for the beggars' request?]]
- [[RW 89 - Incidents and quest workers#89.06|89.06 · Can the sanguophage meeting use a bedroom or a prison cell?]]
- [[RW 89 - Incidents and quest workers#89.07|89.07 · Why does allowed xenogerm reimplantation complete a sanguophage hosting quest while absorption can betray it?]]
- [[RW 89 - Incidents and quest workers#89.08|89.08 · Does opening the loot complete an Ancient Complex loot quest?]]
- [[RW 89 - Incidents and quest workers#89.09|89.09 · Can an Ancient Complex terminal be destroyed after its data has been collected?]]
- [[RW 89 - Incidents and quest workers#89.10|89.10 · Why can completing every terminal still leave a shuttle Ancient Complex mission unfinished?]]

## 89.01

- [x] **Why do work sites become rarer even when a colony grows stronger?**

1. Ideology's WorkSite storyteller checks a possible incident after settling.
2. The component waits until at least 600,000 ticks, derives frequency from the best eligible home map and uses base mean-days divided by that frequency. Candidate area comes from a passable flood fill within nine world tiles, keeping tiles at least three away and excluding landmarks.
3. The map frequency uses mean biome camp weight and existing work-site count. The count multiplier is 1 at two camps, 0.3 at three and 0.1 at four. Two free colonists halve that result. One or fewer gives zero.

**Exceptions and recovery**  Even a nonzero interval roll still needs IncidentDef target compatibility and worker permission. The root additionally rejects nonviolent quest difficulty or adjusted points below 40 in TestRunInt.

**Evidence**  `StorytellerComp_WorkSite.MakeIntervalIncidents, QuestNode_Root_WorkSite.BestAppearanceFrequency, QuestNode_Root_WorkSite.AppearanceFrequency, QuestNode_Root_WorkSite.PotentialSiteTiles, QuestNode_Root_WorkSite.TestRunInt, Script_WorkSite.xml`

[Trace in browser](../Web/chains.html#89.01) · [StorytellerComp_WorkSite.MakeIntervalIncidents](../Web/index.html#lookup=StorytellerComp_WorkSite.MakeIntervalIncidents) · [QuestNode_Root_WorkSite.BestAppearanceFrequency](../Web/index.html#lookup=QuestNode_Root_WorkSite.BestAppearanceFrequency) · [QuestNode_Root_WorkSite.AppearanceFrequency](../Web/index.html#lookup=QuestNode_Root_WorkSite.AppearanceFrequency) · [QuestNode_Root_WorkSite.PotentialSiteTiles](../Web/index.html#lookup=QuestNode_Root_WorkSite.PotentialSiteTiles) · [QuestNode_Root_WorkSite.TestRunInt](../Web/index.html#lookup=QuestNode_Root_WorkSite.TestRunInt)

[[RW 25 - Storyteller and difficulty#25.01|Related investigation 25.01 · Compare storyteller components and scheduling windows]]

## 89.02

- [x] **Why can a work site belong to a faction absent from ordinary diplomacy?**

1. A work-site root finds a site candidate and selects a faction strategy.
2. GenerateSite starts with weights 0.60 temporary, 0.25 enemy and 0.15 ally-or-neutral. Existing choices must be humanlike and support settlement and appropriate worker-group generation. If a chosen existing-faction branch has no valid candidate, it creates a hidden temporary faction with generated relations instead.
3. The site uses that faction and its camp part, adds a loot-def hyperlink when available and snapshots actual threat points as desired threat. The quest reserves the faction and gives the spawned world site a 30-day timeout.

**Exceptions and recovery**  Hidden faction probability can exceed the initial 60% once missing existing-faction candidates fall back. The root draws eligible home maps by appearance frequency.

**Evidence**  `QuestNode_Root_WorkSite.GenerateSite, QuestNode_Root_WorkSite.RunInt, FactionGenerator.NewGeneratedFactionWithRelations, QuestGen_Sites.GenerateSite, Script_WorkSite.xml, WorkSites.xml`

[Trace in browser](../Web/chains.html#89.02) · [QuestNode_Root_WorkSite.GenerateSite](../Web/index.html#lookup=QuestNode_Root_WorkSite.GenerateSite) · [QuestNode_Root_WorkSite.RunInt](../Web/index.html#lookup=QuestNode_Root_WorkSite.RunInt) · [FactionGenerator.NewGeneratedFactionWithRelations](../Web/index.html#lookup=FactionGenerator.NewGeneratedFactionWithRelations) · [QuestGen_Sites.GenerateSite](../Web/index.html#lookup=QuestGen_Sites.GenerateSite)

[[RW 26 - Quest lifecycle#26.01|Related investigation 26.01 · Trace random roots, special roots and supporting scripts]]

## 89.03

- [x] **What actually starts a work site's surprise reinforcement roll?**

1. A generated work site has at least 400 adjusted quest points and its map has just been generated.
2. The root adds a surprise reinforcement part with 0.35 chance enabled by MapGenerated. The part waits for a killed pawn from the correct faction on that map parent. That first qualifying death spends the entire chance, even if the roll fails.
3. A success schedules the raid attempt 300–900 ticks later, using local threat points × 2.5 and the camp faction. The base work-site quest separately treats NoActiveThreats as success and MapRemoved as failure.

**Exceptions and recovery**  This is a one-shot death-triggered roll, not a timed detection raid or an extra roll for each later casualty.

**Evidence**  `QuestNode_Root_WorkSite.RunInt, QuestPart_SurpriseReinforcement.Notify_PawnKilled, QuestPart_SurpriseReinforcement.QuestPartTick, StorytellerUtility.DefaultThreatPointsNow, Script_WorkSite.xml`

[Trace in browser](../Web/chains.html#89.03) · [QuestNode_Root_WorkSite.RunInt](../Web/index.html#lookup=QuestNode_Root_WorkSite.RunInt) · [QuestPart_SurpriseReinforcement.Notify_PawnKilled](../Web/index.html#lookup=QuestPart_SurpriseReinforcement.Notify_PawnKilled) · [QuestPart_SurpriseReinforcement.QuestPartTick](../Web/index.html#lookup=QuestPart_SurpriseReinforcement.QuestPartTick) · [StorytellerUtility.DefaultThreatPointsNow](../Web/index.html#lookup=StorytellerUtility.DefaultThreatPointsNow)

[[RW 25 - Storyteller and difficulty#25.03|Related investigation 25.03 · Check cooldowns, forced incidents and category conflicts]]

## 89.04

- [x] **Why do beggars ask for resources the colony can plausibly provide?**

1. A beggars root tests a local map, selected points and outdoor temperature.
2. TestRunInt checks the faction's allowable arrival temperature, then asks TryFindRandomRequestedThing to identify allowed player-acquirable defs. Each candidate gets a quantity based on request value divided by base market value, rounded through the resource-stack helper and checked for map accessibility.
3. One passing def is selected at random with its calculated count. The same logic runs during generation, and generated lodger count is derived separately from adult free-colonist population ranges.

**Exceptions and recovery**  Huge quantities of inaccessible or unacquirable resources cannot satisfy the root test. An empty candidate list blocks the offer.

**Evidence**  `QuestNode_Root_Beggars.TestRunInt, QuestNode_Root_Beggars.TryFindRandomRequestedThing, QuestNode_Root_Beggars.LodgerCountFromPopulation, PlayerItemAccessibilityUtility.Accessible, ThingUtility.RoundedResourceStackCount, Script_Beggars.xml`

[Trace in browser](../Web/chains.html#89.04) · [QuestNode_Root_Beggars.TestRunInt](../Web/index.html#lookup=QuestNode_Root_Beggars.TestRunInt) · [QuestNode_Root_Beggars.TryFindRandomRequestedThing](../Web/index.html#lookup=QuestNode_Root_Beggars.TryFindRandomRequestedThing) · [QuestNode_Root_Beggars.LodgerCountFromPopulation](../Web/index.html#lookup=QuestNode_Root_Beggars.LodgerCountFromPopulation) · [PlayerItemAccessibilityUtility.Accessible](../Web/index.html#lookup=PlayerItemAccessibilityUtility.Accessible) · [ThingUtility.RoundedResourceStackCount](../Web/index.html#lookup=ThingUtility.RoundedResourceStackCount)

[[RW 26 - Quest lifecycle#26.01|Related investigation 26.01 · Trace random roots, special roots and supporting scripts]]

## 89.05

- [x] **When do delivered gifts count for the beggars' request?**

1. The visitor group is traveling to its wait spot or waiting, and a colony pawn offers the requested goods.
2. The wait toil exposes gift options on its designated requester. The remaining count subtracts actual matching items in that requester's inventory, while related UI can separately report items in transit. The lord's transition triggers once the requested inventory total is reached, including while still traveling.
3. The successful transfer causes the group to exit and emits ItemsReceived to the quest. Charity feedback and history can follow. The root separately waits for departure and despawn to close success.

**Exceptions and recovery**  Becoming an enemy or a member being killed diverts to exit and self-defense. Dangerous temperature can also force departure. Starting a hauling job alone does not satisfy the request.

**Evidence**  `LordToil_WaitForItems.ExtraFloatMenuOptions, LordToil_WaitForItems.CountRemaining.get, GiveItemsToPawnUtility.GetCountRemaining, GiveItemsToPawnUtility.ItemCountLeftToCollect, LordJob_BegForItems.CreateGraph, QuestNode_Root_Beggars.RunInt, Script_Beggars.xml`

[Trace in browser](../Web/chains.html#89.05) · [LordToil_WaitForItems.ExtraFloatMenuOptions](../Web/index.html#lookup=LordToil_WaitForItems.ExtraFloatMenuOptions) · [LordToil_WaitForItems.get_CountRemaining](../Web/index.html#lookup=LordToil_WaitForItems.get_CountRemaining) · [GiveItemsToPawnUtility.GetCountRemaining](../Web/index.html#lookup=GiveItemsToPawnUtility.GetCountRemaining) · [GiveItemsToPawnUtility.ItemCountLeftToCollect](../Web/index.html#lookup=GiveItemsToPawnUtility.ItemCountLeftToCollect) · [LordJob_BegForItems.CreateGraph](../Web/index.html#lookup=LordJob_BegForItems.CreateGraph) · [QuestNode_Root_Beggars.RunInt](../Web/index.html#lookup=QuestNode_Root_Beggars.RunInt)

[[RW 26 - Quest lifecycle#26.05|Related investigation 26.05 · Exercise success, partial success and failure where defined]]

## 89.06

- [x] **Can the sanguophage meeting use a bedroom or a prison cell?**

1. The host root has a selected map and needs a placement spot before it can make the offer.
2. TestRunInt first requires acceptable arrival temperature and a successful TryFindGatheringSpot. The spot finder collects rooms from player buildings. It scores ordinary rooms by impressiveness plus beauty, penalizes bedrooms and small or psychologically outdoor rooms to minus 100, and prison rooms to minus 1,000.
3. Eligible rooms are tried in score order. Each candidate cell must have no edifice, clear in-bounds unfogged standable neighbors and a route to the colony. The lord later travels to the chosen spot and starts the meeting there.

**Exceptions and recovery**  Penalized rooms are lower priority, not categorically excluded by RoomScore. If no candidate survives the ten attempts per room, quest eligibility fails.

**Evidence**  `QuestNode_Root_SanguophageMeetingHost.TestRunInt, QuestNode_Root_SanguophageMeetingHost.TryFindGatheringSpot, QuestPart_SagnuophageMeeting.MakeLord, LordJob_SanguophageMeeting.CreateGraph, Script_SanguophageMeetingHost.xml`

[Trace in browser](../Web/chains.html#89.06) · [QuestNode_Root_SanguophageMeetingHost.TestRunInt](../Web/index.html#lookup=QuestNode_Root_SanguophageMeetingHost.TestRunInt) · [QuestNode_Root_SanguophageMeetingHost.TryFindGatheringSpot](../Web/index.html#lookup=QuestNode_Root_SanguophageMeetingHost.TryFindGatheringSpot) · [QuestPart_SagnuophageMeeting.MakeLord](../Web/index.html#lookup=QuestPart_SagnuophageMeeting.MakeLord) · [LordJob_SanguophageMeeting.CreateGraph](../Web/index.html#lookup=LordJob_SanguophageMeeting.CreateGraph)

[[RW 26 - Quest lifecycle#26.03|Related investigation 26.03 · Test acceptance, refusal, expiration and automatic start]]

## 89.07

- [x] **Why does allowed xenogerm reimplantation complete a sanguophage hosting quest while absorption can betray it?**

1. An active hosting quest tracks guest meeting, arrests, surgery and xenogerm-specific signals.
2. The root connects either the tracked reimplantation signal or meeting completion to quest success. It separately connects arrest, surgery violation, xenogerm absorption and being attacked to its betrayal and failure paths. The lord can leave on meeting duration or explicit success or failure signals.
3. A correctly authorized reimplant action can reach the same reward and positive-letter path as ordinary meeting completion. An absorption signal is handled as a hostile act instead of satisfying that success condition.

**Exceptions and recovery**  Host failure can also come from removal of the home map, all guests gone or guests swapping maps. A pending meeting outcome does not shield the quest from these discrete failure signals.

**Evidence**  `QuestNode_Root_SanguophageMeetingHost.RunInt, QuestPart_SagnuophageMeeting.MakeLord, LordJob_SanguophageMeeting.CreateGraph, Script_SanguophageMeetingHost.xml`

[Trace in browser](../Web/chains.html#89.07) · [QuestNode_Root_SanguophageMeetingHost.RunInt](../Web/index.html#lookup=QuestNode_Root_SanguophageMeetingHost.RunInt) · [QuestPart_SagnuophageMeeting.MakeLord](../Web/index.html#lookup=QuestPart_SagnuophageMeeting.MakeLord) · [LordJob_SanguophageMeeting.CreateGraph](../Web/index.html#lookup=LordJob_SanguophageMeeting.CreateGraph)

[[RW 26 - Quest lifecycle#26.05|Related investigation 26.05 · Exercise success, partial success and failure where defined]]

## 89.08

- [x] **Does opening the loot complete an Ancient Complex loot quest?**

1. The loot variant reaches a suitable map site, has an enemy faction candidate and builds its complex sketch.
2. The root generates a layout without terminals and assigns the Better room loot maker. GenStep_AncientComplex consumes its saved sketch from the site params, spawns the complex and sets a fogged-room check rectangle when the caravan component exists.
3. The loot variant resolves success upon NoActiveThreats and Unknown on MapRemoved. No direct loot pickup condition is registered here, even though specific rooms can contain valuable things. It can expose detection-raid alerts on the site's component.

**Exceptions and recovery**  A nonviolent quest difficulty sets the site's threat points to zero. If the saved sketch is absent the generation step has a separate recovery branch. This root differs from terminal and shuttle mission variants.

**Evidence**  `QuestNode_Root_Loot_AncientComplex.RunInt, QuestNode_Root_Loot_AncientComplex.QuestSetupComplex, GenStep_AncientComplex.Generate, GenStep_AncientComplex.GenerateAndSpawn, Ideology/Defs/QuestScriptDefs/Script_Loot_AncientComplex.xml`

[Trace in browser](../Web/chains.html#89.08) · [QuestNode_Root_Loot_AncientComplex.RunInt](../Web/index.html#lookup=QuestNode_Root_Loot_AncientComplex.RunInt) · [QuestNode_Root_Loot_AncientComplex.QuestSetupComplex](../Web/index.html#lookup=QuestNode_Root_Loot_AncientComplex.QuestSetupComplex) · [GenStep_AncientComplex.Generate](../Web/index.html#lookup=GenStep_AncientComplex.Generate) · [GenStep_AncientComplex.GenerateAndSpawn](../Web/index.html#lookup=GenStep_AncientComplex.GenerateAndSpawn)

[[RW 26 - Quest lifecycle#26.08|Related investigation 26.08 · Finish the generated item stash by collection and separately by timeout]]

## 89.09

- [x] **Can an Ancient Complex terminal be destroyed after its data has been collected?**

1. The relic-info hack variant has generated terminals and assigned each a quest tag.
2. QuestSetupComplex takes all individual Hacked signals through a pass-all part. A Destroyed signal separately checks the destroyed subject's CompHackable.IsHacked via QuestPart_Filter_Hacked. Each generated defense target is set to either 300 or 1,800.
3. Hacking all terminals emits AllTerminalsHacked, completes the quest and can queue a configured raid. A destroyed subject that already reports hacked passes the filter, while an uncollected terminal reaches failure via outSignalElse.

**Exceptions and recovery**  If a destruction signal supplies no valid subject or no hackable comp, it fails the filter. Removing the map can also fail this variant before success.

**Evidence**  `QuestNode_Root_Hack_AncientComplex.RunInt, QuestNode_Root_Hack_AncientComplex.QuestSetupComplex, QuestPart_Filter_Hacked.Pass, QuestPart_PassAllActivable.ProcessQuestSignal, Script_Hack_AncientComplex.xml`

[Trace in browser](../Web/chains.html#89.09) · [QuestNode_Root_Hack_AncientComplex.RunInt](../Web/index.html#lookup=QuestNode_Root_Hack_AncientComplex.RunInt) · [QuestNode_Root_Hack_AncientComplex.QuestSetupComplex](../Web/index.html#lookup=QuestNode_Root_Hack_AncientComplex.QuestSetupComplex) · [QuestPart_Filter_Hacked.Pass](../Web/index.html#lookup=QuestPart_Filter_Hacked.Pass) · [QuestPart_PassAllActivable.ProcessQuestSignal](../Web/index.html#lookup=QuestPart_PassAllActivable.ProcessQuestSignal)

[[RW 26 - Quest lifecycle#26.06|Related investigation 26.06 · Remove required pawns, items, sites and maps]]

## 89.10

- [x] **Why can completing every terminal still leave a shuttle Ancient Complex mission unfinished?**

1. The mission variant gives the expedition a shuttle and tracks load checks, hacked terminals and site destruction separately.
2. Its shuttle content gate waits for required things loaded and a passenger capable of hacking. When requirements are otherwise met without that passenger, the alternate path opens a dialog to send anyway or empty the shuttle. The return path tracks satisfied shuttle departure separately from relic terminal progress.
3. The mission's pass-all requires AllTerminalsHacked and site.Destroyed before MissionSuccess. The site destruction failure listener is disabled by AllTerminalsHacked, so removal before hacking and removal after hacking can resolve differently. This differs from the hack-only variant's terminal success. Loss of the shuttle or leaving it behind can trigger a separate failure and destroyed shuttle can turn the requester faction hostile.

**Exceptions and recovery**  Before launching, the quest runs a required-things check at the site with requireAllColonistsOnMap enabled for the associated transport departure signal. Successful hacking does not recover an invalid expedition manifest.

**Evidence**  `QuestNode_Root_Mission_AncientComplex.RunInt, QuestPart_Filter_AllRequiredThingsLoaded.Pass, QuestPart_Filter_AnyOnTransporterCapableOfHacking.Pass, QuestPart_RequiredShuttleThings.Notify_QuestSignalReceived, QuestPart_PassAll.Notify_QuestSignalReceived`

[Trace in browser](../Web/chains.html#89.10) · [QuestNode_Root_Mission_AncientComplex.RunInt](../Web/index.html#lookup=QuestNode_Root_Mission_AncientComplex.RunInt) · [QuestPart_Filter_AllRequiredThingsLoaded.Pass](../Web/index.html#lookup=QuestPart_Filter_AllRequiredThingsLoaded.Pass) · [QuestPart_Filter_AnyOnTransporterCapableOfHacking.Pass](../Web/index.html#lookup=QuestPart_Filter_AnyOnTransporterCapableOfHacking.Pass) · [QuestPart_RequiredShuttleThings.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_RequiredShuttleThings.Notify_QuestSignalReceived) · [QuestPart_PassAll.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_PassAll.Notify_QuestSignalReceived)

[[RW 26 - Quest lifecycle#26.05|Related investigation 26.05 · Exercise success, partial success and failure where defined]]

