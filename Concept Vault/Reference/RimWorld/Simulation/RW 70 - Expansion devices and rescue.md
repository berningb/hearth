# Expansion devices and rescue

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 70 - Expansion devices and rescue#70.01|70.01 · What does ordering a colonist to pilot the Odyssey gravship actually start?]]
- [[RW 70 - Expansion devices and rescue#70.02|70.02 · When does the Odyssey destination picker charge fuel and what happens if the player declines the settlement warning?]]
- [[RW 70 - Expansion devices and rescue#70.03|70.03 · How does a Biotech subcore scanner choose an occupant, consume ingredients and create a core?]]
- [[RW 70 - Expansion devices and rescue#70.04|70.04 · What happens to a Biotech ripscanner occupant when Odyssey moves the occupied building?]]
- [[RW 70 - Expansion devices and rescue#70.05|70.05 · How does the Royalty shuttle-crash rescue schedule pursuers and the replacement shuttle?]]
- [[RW 70 - Expansion devices and rescue#70.06|70.06 · Can a Royalty shuttle-crash rescue pay out if some passengers miss departure?]]

## 70.01

- [x] **What does ordering a colonist to pilot the Odyssey gravship actually start?**

1. A colonist is selected and the player opens the pilot console float menu.
2. The console checks its engine connection, breakdown and interaction-cell support before delegating ship-level checks to the engine. The float menu rejects an unavailable Intellectual skill and an unreachable interaction cell. Navigator validation also requires a player-controlled colonist who can move and is not downed.
3. The menu callback queues a PilotConsole job. The job reserves the console, walks to its interaction cell and opens the Gravship Launch ritual dialog with that pawn preselected.

**Exceptions and recovery**  A null, despawned or forbidden console aborts the job before the dialog opens. Each preflight failure is returned through the menu or acceptance checks.

**Evidence**  `CompPilotConsole.CanUseNow, CompPilotConsole.ValidateNavigator, CompPilotConsole.CompFloatMenuOptions, CompPilotConsole/<>c__DisplayClass19_0.<CompFloatMenuOptions>b__0, JobDriver_PilotConsole.TryMakePreToilReservations, JobDriver_PilotConsole.MakeNewToils, JobDriver_PilotConsole.<MakeNewToils>b__2_0, Precept_Ritual.ShowRitualBeginWindow`

[Trace in browser](../Web/chains.html#70.01) · [CompPilotConsole.CanUseNow](../Web/index.html#lookup=CompPilotConsole.CanUseNow) · [CompPilotConsole.ValidateNavigator](../Web/index.html#lookup=CompPilotConsole.ValidateNavigator) · [CompPilotConsole.CompFloatMenuOptions](../Web/index.html#lookup=CompPilotConsole.CompFloatMenuOptions) · [JobDriver_PilotConsole.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_PilotConsole.TryMakePreToilReservations) · [JobDriver_PilotConsole.MakeNewToils](../Web/index.html#lookup=JobDriver_PilotConsole.MakeNewToils) · [Precept_Ritual.ShowRitualBeginWindow](../Web/index.html#lookup=Precept_Ritual.ShowRitualBeginWindow)

[[RW 33 - Odyssey#33.02|Related investigation 33.02 · Test disconnected tiles, ownership and launch blockers]]

## 70.02

- [x] **When does the Odyssey destination picker charge fuel and what happens if the player declines the settlement warning?**

1. A launch enters destination selection or the player opens the same picker with View Range.
2. The target validator evaluates route feasibility, destination jammer requirement, fuel and range in that order. Same-tile selection requires a grav anchor somewhere on the current map. Existing generated maps pass this final placement check directly, while ungenerated tiles are checked by TileFinder.
3. Only a launch selection runs the settlement-proximity confirmation. Its continuation clears nearby trees, leaves the world view, consumes destination fuel, initializes takeoff and plays the launch sound in that order.

**Exceptions and recovery**  Declining the proximity prompt restarts destination selection. View Range invokes the picker with launching false and cannot reach the fuel or takeoff callbacks.

**Evidence**  `CompPilotConsole.StartChoosingDestination_NewTemp, CompPilotConsole.CompGetGizmosExtra, CompPilotConsole/<>c__DisplayClass14_0.<StartChoosingDestination_NewTemp>b__0, CompPilotConsole/<>c__DisplayClass14_0.<StartChoosingDestination_NewTemp>b__1, CompPilotConsole/<>c__DisplayClass14_1.<StartChoosingDestination_NewTemp>b__5, SettlementProximityGoodwillUtility.CheckConfirmSettle, Building_GravEngine.ConsumeFuel, WorldComponent_GravshipController.InitiateTakeoff`

[Trace in browser](../Web/chains.html#70.02) · [CompPilotConsole.StartChoosingDestination_NewTemp](../Web/index.html#lookup=CompPilotConsole.StartChoosingDestination_NewTemp) · [CompPilotConsole.CompGetGizmosExtra](../Web/index.html#lookup=CompPilotConsole.CompGetGizmosExtra) · [SettlementProximityGoodwillUtility.CheckConfirmSettle](../Web/index.html#lookup=SettlementProximityGoodwillUtility.CheckConfirmSettle) · [Building_GravEngine.ConsumeFuel](../Web/index.html#lookup=Building_GravEngine.ConsumeFuel) · [WorldComponent_GravshipController.InitiateTakeoff](../Web/index.html#lookup=WorldComponent_GravshipController.InitiateTakeoff)

[[RW 33 - Odyssey#33.03|Related investigation 33.03 · Calculate fuel, range, passengers and cargo eligibility]]

## 70.03

- [x] **How does a Biotech subcore scanner choose an occupant, consume ingredients and create a core?**

1. The player initializes the scanner with its Start action. Power and loaded ingredient counts govern whether it can receive a pawn.
2. Once loaded, it accepts a colonist, colony prisoner or slave subject to the selected-pawn requirement. Quest lodgers, babies and pawns with Scanning Sickness are excluded. Its selection UI asks for destructive confirmation on the ripscanner. Admission transfers the occupant into the scanner's container and initializes the fabrication timer.
3. Powered occupied ticks advance the timer. Completion ejects the occupant, destroys remaining contents and places the configured core near the interaction cell. Biotech XML sets the softscanner to produce a regular core and the ripscanner to kill the occupant and produce a high core.

**Exceptions and recovery**  Power loss stops timer progression. Canceling before admission drops the loaded ingredients. Canceling an occupied ripscan while powered prompts for confirmation, then takes the lethal ejection path without producing a core. During an outage the state is Inactive, so the same control appears as Cancel Load and takes the lethal path directly, without the occupied-state confirmation.

**Evidence**  `Building_SubcoreScanner.GetGizmos, Building_SubcoreScanner.get_State, Building_SubcoreScanner.GetRequiredCountOf, Building_SubcoreScanner.GetFloatMenuOptions, Building_SubcoreScanner.CanAcceptPawn, Building_SubcoreScanner.TryAcceptPawn, Building_SubcoreScanner.Tick, Building_SubcoreScanner.EjectContents, Building_SubcoreScanner.KillOccupant, Biotech/Defs/ThingDefs_Buildings/Buildings_Production.xml`

[Trace in browser](../Web/chains.html#70.03) · [Building_SubcoreScanner.GetGizmos](../Web/index.html#lookup=Building_SubcoreScanner.GetGizmos) · [Building_SubcoreScanner.get_State](../Web/index.html#lookup=Building_SubcoreScanner.get_State) · [Building_SubcoreScanner.GetRequiredCountOf](../Web/index.html#lookup=Building_SubcoreScanner.GetRequiredCountOf) · [Building_SubcoreScanner.GetFloatMenuOptions](../Web/index.html#lookup=Building_SubcoreScanner.GetFloatMenuOptions) · [Building_SubcoreScanner.CanAcceptPawn](../Web/index.html#lookup=Building_SubcoreScanner.CanAcceptPawn) · [Building_SubcoreScanner.TryAcceptPawn](../Web/index.html#lookup=Building_SubcoreScanner.TryAcceptPawn) · [Building_SubcoreScanner.Tick](../Web/index.html#lookup=Building_SubcoreScanner.Tick) · [Building_SubcoreScanner.EjectContents](../Web/index.html#lookup=Building_SubcoreScanner.EjectContents) · [Building_SubcoreScanner.KillOccupant](../Web/index.html#lookup=Building_SubcoreScanner.KillOccupant)

[[RW 31 - Biotech mechs and waste#31.03|Related investigation 31.03 · Run gestation, interruption, resurrection and repair]]

## 70.04

- [x] **What happens to a Biotech ripscanner occupant when Odyssey moves the occupied building?**

1. An occupied lethal scanner is either despawned in place or collected by the launching ship.
2. Normal despawn clears the scanner effects and checks the gravship-transport flag before executing the occupant. Gravship extraction marks collected things with PreSwapMap before despawning them.
3. The flag bypasses the lethal despawn branch during transfer, preserving the contained pawn. PostSwapMap clears the transport flag. The fabrication countdown is part of scanner state alongside the held contents, and normal powered completion remains lethal.

**Exceptions and recovery**  The exception is scoped to gravship transport. An ordinary scanner despawn still kills its occupant. Power loss pauses occupied processing without clearing the countdown.

**Evidence**  `GravshipUtility.GenerateGravship, Thing.PreSwapMap, Thing.PostSwapMap, Building_SubcoreScanner.DeSpawn, Building_SubcoreScanner.KillOccupant, Building_SubcoreScanner.ExposeData, Building_SubcoreScanner.Tick, Biotech/Defs/ThingDefs_Buildings/Buildings_Production.xml`

[Trace in browser](../Web/chains.html#70.04) · [GravshipUtility.GenerateGravship](../Web/index.html#lookup=GravshipUtility.GenerateGravship) · [Thing.PreSwapMap](../Web/index.html#lookup=Thing.PreSwapMap) · [Thing.PostSwapMap](../Web/index.html#lookup=Thing.PostSwapMap) · [Building_SubcoreScanner.DeSpawn](../Web/index.html#lookup=Building_SubcoreScanner.DeSpawn) · [Building_SubcoreScanner.KillOccupant](../Web/index.html#lookup=Building_SubcoreScanner.KillOccupant) · [Building_SubcoreScanner.ExposeData](../Web/index.html#lookup=Building_SubcoreScanner.ExposeData) · [Building_SubcoreScanner.Tick](../Web/index.html#lookup=Building_SubcoreScanner.Tick)

[[RW 34 - Expansion combinations#34.05|Related investigation 34.05 · Move mechs, prisoners, animals and contained entities on ships where allowed]]

## 70.05

- [x] **How does the Royalty shuttle-crash rescue schedule pursuers and the replacement shuttle?**

1. The script tests whether violent quests are allowed, the Empire is present and nonhostile, a common enemy exists, and a map supports crash and raid arrival. Accepting starts the first delay.
2. At 120 ticks the crash callback spawns the wreck via skyfaller and the passengers via drop pods, assigns the soldiers to defend and the civilians to await escort. The 10,000-tick raid delay starts with that callback. Pursuer size uses the greater of the faction minimum and 37% of the sum of quest points and the soldiers' combined combat power.
3. A separate 20,000-tick rescue delay queues a replacement shuttle. Its spawn signal enables boarding. The ship waits up to 30,000 ticks with early departure when satisfied. Pursuers target the original crash passengers.

**Exceptions and recovery**  Raid placement first searches for an edge approach avoiding the colony with a valid route, then tries another qualifying edge cell. The replacement attempts up to 20 outdoor landing searches to avoid overlap with the wreck.

**Evidence**  `QuestNode_Root_ShuttleCrash_Rescue.TestRunInt, QuestNode_Root_ShuttleCrash_Rescue.TryFindRaidWalkInPosition, QuestNode_Root_ShuttleCrash_Rescue.RunInt, QuestNode_Root_ShuttleCrash_Rescue/<>c__DisplayClass16_0.<RunInt>b__4, QuestNode_Root_ShuttleCrash_Rescue/<>c__DisplayClass16_1.<RunInt>b__5, DropCellFinder.TryFindDropSpotNear, Royalty/Defs/QuestScriptDefs/Script_ShuttleCrash_Rescue.xml`

[Trace in browser](../Web/chains.html#70.05) · [QuestNode_Root_ShuttleCrash_Rescue.TestRunInt](../Web/index.html#lookup=QuestNode_Root_ShuttleCrash_Rescue.TestRunInt) · [QuestNode_Root_ShuttleCrash_Rescue.TryFindRaidWalkInPosition](../Web/index.html#lookup=QuestNode_Root_ShuttleCrash_Rescue.TryFindRaidWalkInPosition) · [QuestNode_Root_ShuttleCrash_Rescue.RunInt](../Web/index.html#lookup=QuestNode_Root_ShuttleCrash_Rescue.RunInt) · [DropCellFinder.TryFindDropSpotNear](../Web/index.html#lookup=DropCellFinder.TryFindDropSpotNear)

[[RW 26 - Quest lifecycle#26.06|Related investigation 26.06 · Remove required pawns, items, sites and maps]]

## 70.06

- [x] **Can a Royalty shuttle-crash rescue pay out if some passengers miss departure?**

1. The rescue shuttle initially requires all passengers. A soldier can be independently rescued before takeoff.
2. The soldiers.Rescued signal removes its SUBJECT from the shuttle's required list only if that pawn is one of the tracked soldiers. Satisfied departure passes the success signal directly. Unsatisfied departure checks first for any original passenger aboard and then for the asker.
3. Unsatisfied departure still gives success and the standard quest-points reward path if the asker is aboard. Separate watchers charge -5 goodwill per missing tracked non-asker civilian and -10 if the asker is missing. Shuttle destruction charges each tracked amount for every pawn on that watchlist.

**Exceptions and recovery**  An unsatisfied departure with an empty original passenger manifest or without the asker fails. Asker destruction, civilian destruction, rescue shuttle destruction, shuttle left behind and map removal have explicit failure branches.

**Evidence**  `QuestNode_Root_ShuttleCrash_Rescue.RunInt, QuestPart_PawnsNoLongerRequiredForShuttleOnRescue.Notify_QuestSignalReceived, QuestPart_FactionGoodwillChange_ShuttleSentThings.ProcessQuestSignal, Royalty/Defs/QuestScriptDefs/Script_ShuttleCrash_Rescue.xml`

[Trace in browser](../Web/chains.html#70.06) · [QuestNode_Root_ShuttleCrash_Rescue.RunInt](../Web/index.html#lookup=QuestNode_Root_ShuttleCrash_Rescue.RunInt) · [QuestPart_PawnsNoLongerRequiredForShuttleOnRescue.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_PawnsNoLongerRequiredForShuttleOnRescue.Notify_QuestSignalReceived) · [QuestPart_FactionGoodwillChange_ShuttleSentThings.ProcessQuestSignal](../Web/index.html#lookup=QuestPart_FactionGoodwillChange_ShuttleSentThings.ProcessQuestSignal)

[[RW 26 - Quest lifecycle#26.05|Related investigation 26.05 · Exercise success, partial success and failure where defined]]

