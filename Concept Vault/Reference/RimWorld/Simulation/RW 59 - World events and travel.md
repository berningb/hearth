# World events and travel

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 59 - World events and travel#59.01|59.01 · How does a long-range scanner create a mineable world site?]]
- [[RW 59 - World events and travel#59.02|59.02 · How do settlement abandonment and gravship departure affect remaining pawns and quest tags?]]
- [[RW 59 - World events and travel#59.03|59.03 · When can a destroyed quest map redirect a scheduled reward or arriving pawn?]]
- [[RW 59 - World events and travel#59.04|59.04 · How does a new faction leader replace an absent quest asker?]]
- [[RW 59 - World events and travel#59.05|59.05 · How does a prisoner-rescue site turn a named prisoner into a recruited colonist?]]
- [[RW 59 - World events and travel#59.06|59.06 · When does a stranded caravan stop moving versus disappear after its last owner dies?]]
- [[RW 59 - World events and travel#59.07|59.07 · When does an emptied temporary encounter map disappear while its world site stays?]]
- [[RW 59 - World events and travel#59.08|59.08 · Can a quest keep a missing pawn eligible for later world events after its map is gone?]]

## 59.01

- [x] **How does a long-range scanner create a mineable world site?**

1. A researcher uses a powered and unroofed long-range mineral scanner on a selected material. Gold is initial target.
2. Each use adds ResearchSpeed divided by 60,000 to working days. The check runs on a 59-tick hash with a speed-adjusted four-day mean and eight work-day guarantee. A find passes the target mineable and material plus map and worker into LongRangeMineralScannerLump.
3. The quest generates a world site with the selected mineable rather than placing resources under the colony. An unopened site times out in 30 days and fails. Generating the destination map disables the timeout.

**Exceptions and recovery**  The scanner resets its progress after DoFind even when the root cannot generate a valid site, so the guarantee covers a find attempt. Later site removal concludes through NoWorldObject without proving that the material was mined.

**Evidence**  `CompScanner.CanUseNow, CompScanner.Used, CompScanner.TickDoesFind, CompLongRangeMineralScanner.SetDefaultTargetMineral, CompLongRangeMineralScanner.DoFind, Buildings_Misc.xml, Script_LongRangeMineralScannerLump.xml`

[Trace in browser](../Web/chains.html#59.01) · [CompScanner.get_CanUseNow](../Web/index.html#lookup=CompScanner.get_CanUseNow) · [CompScanner.Used](../Web/index.html#lookup=CompScanner.Used) · [CompScanner.TickDoesFind](../Web/index.html#lookup=CompScanner.TickDoesFind) · [CompLongRangeMineralScanner.SetDefaultTargetMineral](../Web/index.html#lookup=CompLongRangeMineralScanner.SetDefaultTargetMineral) · [CompLongRangeMineralScanner.DoFind](../Web/index.html#lookup=CompLongRangeMineralScanner.DoFind)

[[RW 21 - Research and progression#21.04|Related investigation 21.04 · Check discovery, unlock notifications and substitutions]]

## 59.02

- [x] **How do settlement abandonment and gravship departure affect remaining pawns and quest tags?**

1. The colony abandons a loaded settlement through the world command or leaves it by gravship without preserving the map.
2. The ordinary interface guards against abandoning the only place with colonists and warns when colonists remain. MapParent.Abandon checks whether another player home exists. When this was the last home it issues new-colony gene notifications and refreshes Hope and Optimism memories for eligible colonists.
3. Destroying the map parent sends LeftBehind notifications to its map things. A surface gravship abandonment also creates a GravshipLaunch world marker. Pawns already being transported skip the old-map optimism-memory refresh.

**Exceptions and recovery**  Pawns in a separate caravan or on another map can make ordinary abandonment available. The last-home mood branch does not run if another home exists. The LeftBehind tag and marker do not keep the original map loaded.

**Evidence**  `SettlementAbandonUtility.AbandonCommand, SettlementAbandonUtility.AllColonistsThere, SettlementAbandonUtility.TryAbandonWithColonyCheck, MapParent.Abandon, MapParent.Destroy, Thing.Notify_LeftBehind`

[Trace in browser](../Web/chains.html#59.02) · [SettlementAbandonUtility.AbandonCommand](../Web/index.html#lookup=SettlementAbandonUtility.AbandonCommand) · [SettlementAbandonUtility.AllColonistsThere](../Web/index.html#lookup=SettlementAbandonUtility.AllColonistsThere) · [SettlementAbandonUtility.TryAbandonWithColonyCheck](../Web/index.html#lookup=SettlementAbandonUtility.TryAbandonWithColonyCheck) · [MapParent.Abandon](../Web/index.html#lookup=MapParent.Abandon) · [MapParent.Destroy](../Web/index.html#lookup=MapParent.Destroy) · [Thing.Notify_LeftBehind](../Web/index.html#lookup=Thing.Notify_LeftBehind)

[[RW 22 - World and maps#22.07|Related investigation 22.07 · Trace map removal, abandonment and return]]

## 59.03

- [x] **When can a destroyed quest map redirect a scheduled reward or arriving pawn?**

1. A matching completion signal arrives after the part's original map parent was destroyed, lost its map or became unsuitable for the root.
2. Pawn arrivals try the usual quest-specific retargeter and clear the old spawn-near cell on a retarget. DropPods does likewise unless canRetargetAnyMap is set, in which case it may select a player home without the script layer check. Either path may fall back to a loaded map with a player grav engine.
3. A surviving suitable map receives the same queued reward items or pawns. Parts remove destroyed entries and spawn or deliver only remaining payload. The drop pod path can publish a separate result signal after delivery.

**Exceptions and recovery**  If no eligible loaded map exists, the part returns without dropping or sending its result. A delay such as the refugee reward can explicitly wait for a home map, but generic arrivals do not inherently reschedule. Cleanup can destroy undelivered reward items when configured.

**Evidence**  `QuestPart_DropPods.Notify_QuestSignalReceived, QuestPart_DropPods.Cleanup, QuestPart_PawnsArrive.Notify_QuestSignalReceived, Quest.TryFindNewSuitablePlayerMapParentForRetarget, QuestScriptDef.TryFindNewSuitableMapParentForRetarget, QuestNode_Root_RefugeeDelayedReward.RunInt`

[Trace in browser](../Web/chains.html#59.03) · [QuestPart_DropPods.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_DropPods.Notify_QuestSignalReceived) · [QuestPart_DropPods.Cleanup](../Web/index.html#lookup=QuestPart_DropPods.Cleanup) · [QuestPart_PawnsArrive.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_PawnsArrive.Notify_QuestSignalReceived) · [Quest.TryFindNewSuitablePlayerMapParentForRetarget](../Web/index.html#lookup=Quest.TryFindNewSuitablePlayerMapParentForRetarget) · [QuestScriptDef.TryFindNewSuitableMapParentForRetarget](../Web/index.html#lookup=QuestScriptDef.TryFindNewSuitableMapParentForRetarget) · [QuestNode_Root_RefugeeDelayedReward.RunInt](../Web/index.html#lookup=QuestNode_Root_RefugeeDelayedReward.RunInt)

[[RW 26 - Quest lifecycle#26.06|Related investigation 26.06 · Remove required pawns, items, sites and maps]]

## 59.04

- [x] **How does a new faction leader replace an absent quest asker?**

1. A faction loses its current leader, and an existing quest still points to that leader.
2. The faction clears the old leader and either picks another eligible loaded member when required or generates a leader from configured combat or fixed leader kinds. It publishes NoLongerFactionLeader with the old pawn and adds NEWFACTIONLEADER only on success.
3. QuestPart_ReplaceLostLeaderReferences asks each quest part to rewrite its old pawn references and copies quest tags to the replacement. Royal ascent listens to this substitution only before acceptance, so the person to be hosted can change without regenerating the offer.

**Exceptions and recovery**  If no new leader is produced the replacement listener returns without changing references. Once the ascent is accepted, its ordinary asker loss and failure signals govern the original guest. Temporary factions suppress the public succession letter.

**Evidence**  `Faction.TryGenerateNewLeader, Faction.Notify_LeaderLost, QuestPart_ReplaceLostLeaderReferences.Notify_QuestSignalReceived, Script_EndGame_RoyalAscent.xml`

[Trace in browser](../Web/chains.html#59.04) · [Faction.TryGenerateNewLeader](../Web/index.html#lookup=Faction.TryGenerateNewLeader) · [Faction.Notify_LeaderLost](../Web/index.html#lookup=Faction.Notify_LeaderLost) · [QuestPart_ReplaceLostLeaderReferences.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_ReplaceLostLeaderReferences.Notify_QuestSignalReceived)

[[RW 24 - Trade and factions#24.08|Related investigation 24.08 · Test faction destruction and world pawn persistence]]

## 59.05

- [x] **How does a prisoner-rescue site turn a named prisoner into a recruited colonist?**

1. OpportunitySite_PrisonerWillingToJoin generates a pawn and stores it in its site part with the local faction as prisoner host.
2. On entry, the prison gen step takes that same pawn from the holder, builds its cell and sets WillJoinColonyIfRescued. The dedicated Free Prisoner or Offer Help menu requires a reachable flagged pawn. OfferHelp walks to touch range, then invokes JoinColonyBecauseRescuedBy.
3. The helper clears the willing flag and directly recruits an eligible pawn, adding rescue memories and a letter. Map entry disables the original 12–28 day timeout and marks the advertised reward used before the physical rescue.

**Exceptions and recovery**  An unopened timeout ends in Fail. An invalid target can fail the job or clear willingness without recruiting. A prisoner whose host is no longer hostile is an explicit disqualifier. The no-world-object endpoint does not require that the pawn joined.

**Evidence**  `SitePartWorker_PrisonerWillingToJoin.Notify_GeneratedByQuestGen, PrisonerWillingToJoinQuestUtility.GeneratePrisoner, GenStep_PrisonerWillingToJoin.ScatterAt, FloatMenuOptionProvider_OfferHelp.GetSingleOptionFor, JobDriver_OfferHelp.MakeNewToils, Pawn_MindState.JoinColonyBecauseRescuedBy, Script_PrisonerWillingToJoin.xml`

[Trace in browser](../Web/chains.html#59.05) · [SitePartWorker_PrisonerWillingToJoin.Notify_GeneratedByQuestGen](../Web/index.html#lookup=SitePartWorker_PrisonerWillingToJoin.Notify_GeneratedByQuestGen) · [PrisonerWillingToJoinQuestUtility.GeneratePrisoner](../Web/index.html#lookup=PrisonerWillingToJoinQuestUtility.GeneratePrisoner) · [GenStep_PrisonerWillingToJoin.ScatterAt](../Web/index.html#lookup=GenStep_PrisonerWillingToJoin.ScatterAt) · [FloatMenuOptionProvider_OfferHelp.GetSingleOptionFor](../Web/index.html#lookup=FloatMenuOptionProvider_OfferHelp.GetSingleOptionFor) · [JobDriver_OfferHelp.MakeNewToils](../Web/index.html#lookup=JobDriver_OfferHelp.MakeNewToils) · [Pawn_MindState.JoinColonyBecauseRescuedBy](../Web/index.html#lookup=Pawn_MindState.JoinColonyBecauseRescuedBy)

[[RW 26 - Quest lifecycle#26.06|Related investigation 26.06 · Remove required pawns, items, sites and maps]]

## 59.06

- [x] **When does a stranded caravan stop moving versus disappear after its last owner dies?**

1. A player caravan contains one owner and may still have nonowners and cargo. The owner is incapacitated or dies while travelling.
2. Movement requires at least one owner capable of moving under the downing and mental-state checks. Owner definition excludes slaves, hosted members, wild people and nonhumanlikes, and requires matching faction. On a death the caravan checks for a different surviving owner.
3. Downing all owners stops movement without exercising the death cleanup. With another owner still present, death strips and removes just that member. With none remaining, caravan inventory receives abandonment notifications, the caravan membership clears and the world object is destroyed.

**Exceptions and recovery**  Healthy slaves or animals do not substitute for a dead owner. The death letter has a slave-specific branch when Ideology is active. An immobile live caravan can regain movement when a blocker clears or it reunites with a valid owner.

**Evidence**  `Caravan.CantMove, Caravan.AllOwnersDowned, Caravan.Notify_MemberDied, CaravanUtility.IsOwner, Caravan_PathFollower.MovingNow`

[Trace in browser](../Web/chains.html#59.06) · [Caravan.get_CantMove](../Web/index.html#lookup=Caravan.get_CantMove) · [Caravan.get_AllOwnersDowned](../Web/index.html#lookup=Caravan.get_AllOwnersDowned) · [Caravan.Notify_MemberDied](../Web/index.html#lookup=Caravan.Notify_MemberDied) · [CaravanUtility.IsOwner](../Web/index.html#lookup=CaravanUtility.IsOwner) · [Caravan_PathFollower.get_MovingNow](../Web/index.html#lookup=Caravan_PathFollower.get_MovingNow)

[[RW 23 - Caravans and travel#23.07|Related investigation 23.07 · Follow combat survivors, map exit and abandoned supplies]]

## 59.07

- [x] **When does an emptied temporary encounter map disappear while its world site stays?**

1. The last caravan member leaves a temporary Site which may contain a condition causer, quest relic, enemies or transport activity.
2. Site.ShouldRemoveMapNow first refuses map removal for blocking pawns, occupied linked pocket maps, blocking buildings or an incoming transporter that prevents removal. If those gates clear, it separately decides whether the world object should also be removed.
3. A live condition-causer part, active raid-source defenders or a relic remaining on the altar map can preserve the world object even as its active map is unloaded. Map removal invokes map-parent hooks and sends the tagged MapRemoved signal before normal optional object destruction.

**Exceptions and recovery**  The force-remove flag can override world-object retention after map removal. A blocked map stays loaded rather than merely leaving a world marker. Keeping the site does not mean the original live map continues ticking.

**Evidence**  `Site.ShouldRemoveMapNow, MapParent.CheckRemoveMapNow, MapParent.Notify_MyMapRemoved, SitePartWorker_AncientAltar.ShouldKeepMapForRelic, TransporterUtility.IncomingTransporterPreventingMapRemoval`

[Trace in browser](../Web/chains.html#59.07) · [Site.ShouldRemoveMapNow](../Web/index.html#lookup=Site.ShouldRemoveMapNow) · [MapParent.CheckRemoveMapNow](../Web/index.html#lookup=MapParent.CheckRemoveMapNow) · [MapParent.Notify_MyMapRemoved](../Web/index.html#lookup=MapParent.Notify_MyMapRemoved) · [SitePartWorker_AncientAltar.ShouldKeepMapForRelic](../Web/index.html#lookup=SitePartWorker_AncientAltar.ShouldKeepMapForRelic) · [TransporterUtility.IncomingTransporterPreventingMapRemoval](../Web/index.html#lookup=TransporterUtility.IncomingTransporterPreventingMapRemoval)

[[RW 22 - World and maps#22.07|Related investigation 22.07 · Trace map removal, abandonment and return]]

## 59.08

- [x] **Can a quest keep a missing pawn eligible for later world events after its map is gone?**

1. A nonspawned pawn survives in the world pawn tracker. A site, quest offer or active quest may still hold a pawn reference.
2. The world-pawn collector snapshots members and checks protected reasons. Active quest parts can reserve the pawn, and the generation-time path also protects a pawn referenced by the current quest or generated for it. Relationship and memory links can independently keep referenced pawns in the pass.
3. A qualifying reservation preserves the pawn without keeping their map loaded. Ending the quest makes it historical, so its parts stop reserving the pawn even before their eventual removal. The next collection can discard unprotected members.

**Exceptions and recovery**  Quest completion is not proof of discard. Former colonist, kidnapped, caravan, leader, referenced relationship or another quest can still protect the same pawn. Once no retention path remains, the collector marks and discards the pawn and cleans unused relationship records.

**Evidence**  `QuestUtility.IsReservedByQuestOrQuestBeingGenerated, QuestManager.IsReservedByAnyQuest, Quest.QuestReserves, WorldPawnGC.GetCriticalPawnReason, WorldPawnGC.PawnGCPass, WorldPawnGC.AddAllRelationships, WorldPawnGC.AddAllMemories`

[Trace in browser](../Web/chains.html#59.08) · [QuestUtility.IsReservedByQuestOrQuestBeingGenerated](../Web/index.html#lookup=QuestUtility.IsReservedByQuestOrQuestBeingGenerated) · [QuestManager.IsReservedByAnyQuest](../Web/index.html#lookup=QuestManager.IsReservedByAnyQuest) · [Quest.QuestReserves](../Web/index.html#lookup=Quest.QuestReserves) · [WorldPawnGC.GetCriticalPawnReason](../Web/index.html#lookup=WorldPawnGC.GetCriticalPawnReason) · [WorldPawnGC.PawnGCPass](../Web/index.html#lookup=WorldPawnGC.PawnGCPass) · [WorldPawnGC.AddAllRelationships](../Web/index.html#lookup=WorldPawnGC.AddAllRelationships) · [WorldPawnGC.AddAllMemories](../Web/index.html#lookup=WorldPawnGC.AddAllMemories)

[[RW 40 - Persistence#40.04|Related investigation 40.04 · Check map transitions and off-map storage]]

