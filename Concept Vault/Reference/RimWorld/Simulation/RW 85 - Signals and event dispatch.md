# Signals and event dispatch

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 85 - Signals and event dispatch#85.01|85.01 · Does accepting a desperate joiner award charity development points before the pursuing threat arrives?]]
- [[RW 85 - Signals and event dispatch#85.02|85.02 · How does a settlement trade request turn its slate values and caravan delivery into a quest reward?]]
- [[RW 85 - Signals and event dispatch#85.03|85.03 · Why can recent faction goodwill history differ from the visible goodwill change?]]
- [[RW 85 - Signals and event dispatch#85.04|85.04 · What makes a sky-lantern festival target usable, and why can it still reject assigned participants?]]
- [[RW 85 - Signals and event dispatch#85.05|85.05 · When can a new colonist connect to a Gauranlen tree after its connector dies?]]
- [[RW 85 - Signals and event dispatch#85.06|85.06 · Does destroying a Void Awakening structure advance the stage like activating it?]]
- [[RW 85 - Signals and event dispatch#85.07|85.07 · What changes with each Cerebrex stabilizer destruction and with the final core choice?]]
- [[RW 85 - Signals and event dispatch#85.08|85.08 · Who reacts when an Ideology relic is lost or destroyed?]]

## 85.01

- [x] **Does accepting a desperate joiner award charity development points before the pursuing threat arrives?**

1. The Core joiner-threat root or a Royalty reward-threat variant creates a charity record node if Ideology is active.
2. When the node resolves its history definition, it listens on its supplied quest signal or the current script input signal. These scripts supply no override, so accepting the quest sends its initiation signal to the ongoing quest and records CharityFulfilled_ThreatReward_Joiner.
3. The history notification reaches player ideologies. Positive charity precepts declare two development points for this event. Only the player's fluid ideology can receive them, and receiving them puts up a positive message.

**Exceptions and recovery**  The event has no specific actor or affected faction. A missing history definition adds no quest part. A fixed ideology or fluid ideology unable to develop earns no points from the event.

**Evidence**  `Quest.Accept, Quest.Initiate, Quest.Notify_SignalReceived, QuestNode_RecordHistoryEvent.RunInt, QuestPart_RecordHistoryEvent.Notify_QuestSignalReceived, HistoryEventsManager.RecordEvent, IdeoUtility.Notify_HistoryEvent, PreceptComp_DevelopmentPoints.Notify_HistoryEvent, Core/Defs/QuestScriptDefs/Scripts_JoinerThreatCore.xml, Royalty/Defs/QuestScriptDefs/RewardThreat/Scripts_JoinerThreat.xml, Ideology/Defs/PreceptDefs/Precepts_Charity.xml`

[Trace in browser](../Web/chains.html#85.01) · [Quest.Accept](../Web/index.html#lookup=Quest.Accept) · [Quest.Initiate](../Web/index.html#lookup=Quest.Initiate) · [Quest.Notify_SignalReceived](../Web/index.html#lookup=Quest.Notify_SignalReceived) · [QuestNode_RecordHistoryEvent.RunInt](../Web/index.html#lookup=QuestNode_RecordHistoryEvent.RunInt) · [QuestPart_RecordHistoryEvent.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_RecordHistoryEvent.Notify_QuestSignalReceived) · [HistoryEventsManager.RecordEvent](../Web/index.html#lookup=HistoryEventsManager.RecordEvent) · [IdeoUtility.Notify_HistoryEvent](../Web/index.html#lookup=IdeoUtility.Notify_HistoryEvent) · [PreceptComp_DevelopmentPoints.Notify_HistoryEvent](../Web/index.html#lookup=PreceptComp_DevelopmentPoints.Notify_HistoryEvent)

[[RW 29 - Ideology#29.01|Related investigation 29.01 · Compare fixed and fluid ideologies, reforms and generated beliefs]]

## 85.02

- [x] **How does a settlement trade request turn its slate values and caravan delivery into a quest reward?**

1. The Core trade-request script knows the requested goods' market value and map wealth.
2. The script stores reward value as market value times a wealth factor of 1.15 at 0, 1 at 50,000 and 0.85 at 300,000, times a random 1.5–2.1. The human leather branch multiplies this result by 1.7. SlateRef resolves exact variables as objects and evaluates embedded math after substitutions.
3. On confirmation the settlement removes the requested cargo, attempts a separate +12 goodwill change and sends TradeRequestFulfilled with the settlement as SUBJECT and the delivery caravan as CARAVAN. The configured reward branch uses that signal and allows caravan delivery.

**Exceptions and recovery**  The command requires sufficient eligible fresh items and excludes corpse-worn apparel and quality below Normal. A missing standalone slate variable yields the target type's default, whereas a missing variable inside a math expression logs an error and substitutes zero.

**Evidence**  `QuestNode_Set.SetVars, SlateRefUtility.CheckSingleVariableSyntax, SlateRef.TryGetConvertedValue, SlateRef.RegexMatchEvaluatorConcatenateZeroIfEmpty, QuestNode_GiveRewards.RunInt, TradeRequestComp.FulfillRequestCommand, TradeRequestComp.PlayerCanGive, TradeRequestComp.Fulfill, QuestUtility.SendQuestTargetSignals, Core/Defs/QuestScriptDefs/Script_TradeRequest.xml`

[Trace in browser](../Web/chains.html#85.02) · [QuestNode_Set.SetVars](../Web/index.html#lookup=QuestNode_Set.SetVars) · [SlateRefUtility.CheckSingleVariableSyntax](../Web/index.html#lookup=SlateRefUtility.CheckSingleVariableSyntax) · [SlateRef.TryGetConvertedValue](../Web/assembly.html#0600DBC8) · [SlateRef.RegexMatchEvaluatorConcatenateZeroIfEmpty](../Web/assembly.html#0600DBCA) · [QuestNode_GiveRewards.RunInt](../Web/index.html#lookup=QuestNode_GiveRewards.RunInt) · [TradeRequestComp.FulfillRequestCommand](../Web/index.html#lookup=TradeRequestComp.FulfillRequestCommand) · [TradeRequestComp.PlayerCanGive](../Web/index.html#lookup=TradeRequestComp.PlayerCanGive) · [TradeRequestComp.Fulfill](../Web/index.html#lookup=TradeRequestComp.Fulfill) · [QuestUtility.SendQuestTargetSignals](../Web/index.html#lookup=QuestUtility.SendQuestTargetSignals)

[[RW 26 - Quest lifecycle#26.04|Related investigation 26.04 · Compare rewards, scaling, letters and faction consequences]]

## 85.03

- [x] **Why can recent faction goodwill history differ from the visible goodwill change?**

1. An operation calls TryAffectGoodwillWith with a reason and the player is one of the two factions.
2. It first adjusts the change and clamps new base goodwill within -100 to +100. When that changes the base value, it logs a HistoryEvent carrying the affected faction and the adjusted requested change, then writes the clamped relation values.
3. The faction tooltip groups remembered event definitions from the past 3,600,000 ticks and sums their stored changes. A plain adjusted +12 against base +95 can contribute +12 to the tooltip even though the clamped base rises by five.

**Exceptions and recovery**  A zero change or unchanged clamped base skips recording, as does a missing reason. The history store prunes by definition caps and periodic score checks. A group with a net-zero sum is hidden from the tooltip.

**Evidence**  `Faction.TryAffectGoodwillWith, HistoryEventsManager.RecordEvent, HistoryEventsManager.HistoryEventsManagerTick, HistoryEventsManager.CheckRemoveOldEvents, FactionUIUtility.GetRecentEvents`

[Trace in browser](../Web/chains.html#85.03) · [Faction.TryAffectGoodwillWith](../Web/index.html#lookup=Faction.TryAffectGoodwillWith) · [HistoryEventsManager.RecordEvent](../Web/index.html#lookup=HistoryEventsManager.RecordEvent) · [HistoryEventsManager.HistoryEventsManagerTick](../Web/index.html#lookup=HistoryEventsManager.HistoryEventsManagerTick) · [HistoryEventsManager.CheckRemoveOldEvents](../Web/index.html#lookup=HistoryEventsManager.CheckRemoveOldEvents) · [FactionUIUtility.GetRecentEvents](../Web/index.html#lookup=FactionUIUtility.GetRecentEvents)

[[RW 24 - Trade and factions#24.06|Related investigation 24.06 · Follow gifts, goodwill thresholds, hostility and natural drift]]

## 85.04

- [x] **What makes a sky-lantern festival target usable, and why can it still reject assigned participants?**

1. The player chooses a ritual spot or campfire as the sky-lantern target.
2. The target needs 25 unroofed cells within radius 12 in the same room, excluding the center from that count. A campfire must also have an unroofed target cell and fuel. A plain false target report hides the action on the normal visibility path, whereas a translated failure can expose a disabled action.
3. The assignment check budgets four wood for each participant after inventory credit. It tests individual reachable and reservable stacks, reducing each stack's remaining count by earlier allocations, and surfaces blocking issues for participants who cannot be supplied.

**Exceptions and recovery**  The wood test seeks one qualifying stack for each participant's remaining deficit. Split stacks with enough combined wood can fail. A ritual spot returns success after the surrounding-space check without the campfire-specific center and fuel tests.

**Evidence**  `RitualObligationTargetFilter.CanUseTarget, RitualObligationTargetWorker_SkyLanterns.CanUseTargetInternal, RitualTargetUseReport.get_ShouldShowGizmo, Precept_Ritual.ShouldShowGizmo, Precept_Ritual.GetGizmoFor, RitualObligationTargetWorker_SkyLanterns.GetBlockingIssues, RitualObligationTargetWorker_SkyLanterns.ShouldGrayOut, Ideology/Defs/Rituals/Ritual_Targets.xml`

[Trace in browser](../Web/chains.html#85.04) · [RitualObligationTargetFilter.CanUseTarget](../Web/index.html#lookup=RitualObligationTargetFilter.CanUseTarget) · [RitualObligationTargetWorker_SkyLanterns.CanUseTargetInternal](../Web/index.html#lookup=RitualObligationTargetWorker_SkyLanterns.CanUseTargetInternal) · [RitualTargetUseReport.get_ShouldShowGizmo](../Web/assembly.html#060090F1) · [Precept_Ritual.ShouldShowGizmo](../Web/index.html#lookup=Precept_Ritual.ShouldShowGizmo) · [Precept_Ritual.GetGizmoFor](../Web/index.html#lookup=Precept_Ritual.GetGizmoFor) · [RitualObligationTargetWorker_SkyLanterns.GetBlockingIssues](../Web/index.html#lookup=RitualObligationTargetWorker_SkyLanterns.GetBlockingIssues) · [RitualObligationTargetWorker_SkyLanterns.ShouldGrayOut](../Web/index.html#lookup=RitualObligationTargetWorker_SkyLanterns.ShouldGrayOut)

[[RW 29 - Ideology#29.05|Related investigation 29.05 · Test ritual scheduling, attendance, quality and outcomes]]

## 85.05

- [x] **When can a new colonist connect to a Gauranlen tree after its connector dies?**

1. The linked pawn dies and the tree's connection callback tears the bond.
2. The tree resets its dryads and active mode, clears the connector and sets a torn deadline 1,800,000 ticks away. The new-bond ritual excludes connected and torn trees from candidate selection. On direct evaluation a torn tree returns a visible failure reason with the remaining delay.
3. A later connection ritual applies quality to the initial connection strength by interpolation, resets existing dryads and tries to grow moss per participant tracked in attendance. The worker rounds 50 times quality with a minimum of one growth attempt per participant.

**Exceptions and recovery**  The tree remains torn at the exact deadline tick because its check is inclusive. Connection needs Ideology, a valid connector role and the tree connection comp.

**Evidence**  `CompTreeConnection.Notify_PawnDied, CompTreeConnection.TearConnection, CompTreeConnection.get_ConnectionTorn, RitualObligationTargetWorker_UnconnectedGauranlenTree.GetTargets, RitualObligationTargetWorker_UnconnectedGauranlenTree.CanUseTargetInternal, RitualOutcomeEffectWorker_ConnectToTree.Apply, CompTreeConnection.ConnectToPawn, Ideology/Defs/Rituals/Ritual_Targets.xml`

[Trace in browser](../Web/chains.html#85.05) · [CompTreeConnection.Notify_PawnDied](../Web/index.html#lookup=CompTreeConnection.Notify_PawnDied) · [CompTreeConnection.TearConnection](../Web/index.html#lookup=CompTreeConnection.TearConnection) · [CompTreeConnection.get_ConnectionTorn](../Web/index.html#lookup=CompTreeConnection.get_ConnectionTorn) · [RitualObligationTargetWorker_UnconnectedGauranlenTree.GetTargets](../Web/index.html#lookup=RitualObligationTargetWorker_UnconnectedGauranlenTree.GetTargets) · [RitualObligationTargetWorker_UnconnectedGauranlenTree.CanUseTargetInternal](../Web/index.html#lookup=RitualObligationTargetWorker_UnconnectedGauranlenTree.CanUseTargetInternal) · [RitualOutcomeEffectWorker_ConnectToTree.Apply](../Web/index.html#lookup=RitualOutcomeEffectWorker_ConnectToTree.Apply) · [CompTreeConnection.ConnectToPawn](../Web/index.html#lookup=CompTreeConnection.ConnectToPawn)

[[RW 29 - Ideology#29.08|Related investigation 29.08 · Test Gauranlen pruning, dryad roles and pod recovery]]

## 85.06

- [x] **Does destroying a Void Awakening structure advance the stage like activating it?**

1. The Void Awakening root registers two structures in its first stage and three in its second, with distinct stage-scoped activation and destruction tags.
2. The shared counter accepts either tag if the signal carries a Thing SUBJECT. It retrieves an ACTIVATOR pawn when present, increments progress and reports the result. The out signal fires on equality with the required total and forwards the activator.
3. The first completed counter starts the stage-two warning and darkness delays. The second starts the 10,800-tick delay before the gleaming monolith stage. Destroying a tagged structure therefore can advance the same stage count as activation.

**Exceptions and recovery**  The counter keeps a number rather than a set of seen structures. An argument with the right label but wrong type fails the typed lookup. Extra signals above the exact count do not re-emit the threshold transition.

**Evidence**  `QuestNode_Root_VoidAwakening.RunInt, QuestNode_Root_VoidAwakening.SpawnStructures, QuestPart_StructureActivated.Notify_QuestSignalReceived, QuestPart_StructureActivated.ExposeData, CompInteractable.Interact, SignalArgs.TryGetArg, Anomaly/Defs/QuestScriptDefs/Script_EndGame_VoidAwakening.xml`

[Trace in browser](../Web/chains.html#85.06) · [QuestNode_Root_VoidAwakening.RunInt](../Web/index.html#lookup=QuestNode_Root_VoidAwakening.RunInt) · [QuestNode_Root_VoidAwakening.SpawnStructures](../Web/index.html#lookup=QuestNode_Root_VoidAwakening.SpawnStructures) · [QuestPart_StructureActivated.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_StructureActivated.Notify_QuestSignalReceived) · [QuestPart_StructureActivated.ExposeData](../Web/index.html#lookup=QuestPart_StructureActivated.ExposeData) · [CompInteractable.Interact](../Web/index.html#lookup=CompInteractable.Interact) · [SignalArgs.TryGetArg](../Web/assembly.html#06006E2E)

[[RW 32 - Anomaly#32.09|Related investigation 32.09 · Exercise monolith progression, finale choices and aftermath]]

## 85.07

- [x] **What changes with each Cerebrex stabilizer destruction and with the final core choice?**

1. Entering the Mechhive site lets its quest part tag the core and three stabilizers.
2. Every matching stabilizer-destroyed signal starts a defense raid at current threat size, with a 1.5 multiplier for the last stabilizer because the check precedes decrement. The third decrement lowers the defenses and unlocks interaction.
3. Destroy and scavenge both schedule a 300-tick fade then emit CoreDefeated and notify the pursuing-mechanoids scenario. Scavenging creates the Cerebrex Node. Destroying the core spawns a wreck, deactivates the mechanoid faction and distributes the ending thoughts. Both show credits.

**Exceptions and recovery**  The core's AcceptanceReport gives a reason while defenses are up or after committing to deactivation. Choosing Postpone leaves the timer unset. Unexpected missing or extra stabilizers cause the tag setup to log an error.

**Evidence**  `QuestNode_Root_Gravcore_Mechhive.RunInt, QuestPart_CerebrexCore.SetupTags, QuestPart_CerebrexCore.Notify_QuestSignalReceived, CompCerebrexCore.Notify_StabilizerDisabled, CompCerebrexCore.CanInteract, CompCerebrexCore.OpenDialog, CompCerebrexCore.StartCoreDeactivation, CompCerebrexCore.DeactivateCore, Odyssey/Defs/QuestScriptDefs/Script_GravShip.xml`

[Trace in browser](../Web/chains.html#85.07) · [QuestNode_Root_Gravcore_Mechhive.RunInt](../Web/index.html#lookup=QuestNode_Root_Gravcore_Mechhive.RunInt) · [QuestPart_CerebrexCore.SetupTags](../Web/index.html#lookup=QuestPart_CerebrexCore.SetupTags) · [QuestPart_CerebrexCore.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_CerebrexCore.Notify_QuestSignalReceived) · [CompCerebrexCore.Notify_StabilizerDisabled](../Web/index.html#lookup=CompCerebrexCore.Notify_StabilizerDisabled) · [CompCerebrexCore.CanInteract](../Web/index.html#lookup=CompCerebrexCore.CanInteract) · [CompCerebrexCore.OpenDialog](../Web/index.html#lookup=CompCerebrexCore.OpenDialog) · [CompCerebrexCore.StartCoreDeactivation](../Web/index.html#lookup=CompCerebrexCore.StartCoreDeactivation) · [CompCerebrexCore.DeactivateCore](../Web/index.html#lookup=CompCerebrexCore.DeactivateCore)

[[RW 33 - Odyssey#33.09|Related investigation 33.09 · Run gravship quest chains and ending branches]]

## 85.08

- [x] **Who reacts when an Ideology relic is lost or destroyed?**

1. A thing's source precept is notified of loss or destruction. Thing.Destroy calls the precept destruction path.
2. The relic precept ignores definitions that do not match and ignores loss while an Archonexus new colony is being generated. It records RelicLost or RelicDestroyed with the item as SUBJECT. It builds a faction list from living spawned pawns on the held map and includes the player faction if the object has been seen.
3. It tries giving the matching memory to mood-capable living pawns of those factions across maps and world storage. The player gets a negative letter for destruction or loss outside a player home map if the player faction was on the notification list.

**Exceptions and recovery**  The list is faction-based rather than limited to the relic ideology or nearby witnesses. Losing a relic on a player home map without destroying it suppresses the letter while the memory attempt can still occur.

**Evidence**  `Thing.Destroy, Precept_Relic.Notify_ThingLost, HistoryEventsManager.RecordEvent, IdeoUtility.Notify_HistoryEvent`

[Trace in browser](../Web/chains.html#85.08) · [Thing.Destroy](../Web/index.html#lookup=Thing.Destroy) · [Precept_Relic.Notify_ThingLost](../Web/index.html#lookup=Precept_Relic.Notify_ThingLost) · [HistoryEventsManager.RecordEvent](../Web/index.html#lookup=HistoryEventsManager.RecordEvent) · [IdeoUtility.Notify_HistoryEvent](../Web/index.html#lookup=IdeoUtility.Notify_HistoryEvent)

[[RW 29 - Ideology#29.06|Related investigation 29.06 · Follow relic clues, recovery and installation]]

