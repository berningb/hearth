# Raids, endings, audio and randomness

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 95 - Raids, endings, audio and randomness#95.01|95.01 · Who takes over a sapper raid when its specialists disappear?]]
- [[RW 95 - Raids, endings, audio and randomness#95.02|95.02 · Why might a destructive breacher be assigned to guard someone else?]]
- [[RW 95 - Raids, endings, audio and randomness#95.03|95.03 · Can a player block siege placement with an unbuilt blueprint?]]
- [[RW 95 - Raids, endings, audio and randomness#95.04|95.04 · Does twice the siege budget guarantee twice as many guns?]]
- [[RW 95 - Raids, endings, audio and randomness#95.05|95.05 · Which launch consequences happen before the screen fades?]]
- [[RW 95 - Raids, endings, audio and randomness#95.06|95.06 · Can two endings show similar credits yet remove passengers at different times?]]
- [[RW 95 - Raids, endings, audio and randomness#95.07|95.07 · Why can a valid one-shot sound be skipped a second time?]]
- [[RW 95 - Raids, endings, audio and randomness#95.08|95.08 · How does a sound variant become part of the recent-play history?]]
- [[RW 95 - Raids, endings, audio and randomness#95.09|95.09 · Can a looping sound start if the object making it has disappeared?]]
- [[RW 95 - Raids, endings, audio and randomness#95.10|95.10 · Does a seeded choice advance the surrounding simulation random sequence?]]
- [[RW 95 - Raids, endings, audio and randomness#95.11|95.11 · Why can rare event checks use two draws instead of one?]]

## 95.01

- [x] **Who takes over a sapper raid when its specialists disappear?**

1. The duty update chooses a destination if none exists and there are members. It gathers qualified sappers when that destination is valid.
2. With no specialist and at least two members, it scans eligible backups for the highest Mining level. A tie retains the first already selected pawn.
3. Chosen sappers receive the destination. Others escort a random sapper at a radius drawn from 15–19 for ranged primaries or 23–26 otherwise.

**Exceptions and recovery**  With no valid sapper the group assigns ordinary colony assault duties. Reaching the duty location invalidates the destination and triggers another update. A lone survivor cannot use the two-member backup search.

**Evidence**  `LordToil_AssaultColonySappers.UpdateAllDuties, SappersUtility.IsGoodSapper, SappersUtility.IsGoodBackupSapper, LordToil_AssaultColonySappers.Notify_ReachedDutyLocation`

[Trace in browser](../Web/chains.html#95.01) · [LordToil_AssaultColonySappers.UpdateAllDuties](../Web/index.html#lookup=LordToil_AssaultColonySappers.UpdateAllDuties) · [SappersUtility.IsGoodSapper](../Web/index.html#lookup=SappersUtility.IsGoodSapper) · [SappersUtility.IsGoodBackupSapper](../Web/index.html#lookup=SappersUtility.IsGoodBackupSapper) · [LordToil_AssaultColonySappers.Notify_ReachedDutyLocation](../Web/index.html#lookup=LordToil_AssaultColonySappers.Notify_ReachedDutyLocation)

[[RW 11 - Enemy groups#11.03|Related investigation 11.03 · Follow assault, staging, sapper, breacher and siege transitions]]

## 95.02

- [x] **Why might a destructive breacher be assigned to guard someone else?**

1. The breaching duty update constructs its path and classifies the available attackers. The balancing method receives breachers, solo attackers and three possible escort lists.
2. If every escort list is empty, available solo attackers are reassigned as escorts first. Otherwise, with no solo attacker and multiple breachers, one breacher is moved to the escort list.
3. The remaining breachers receive breach duties, retained solo attackers receive their own task, and escorts are assigned using the breacher list as their targets.

**Exceptions and recovery**  An existing escort prevents this redistribution. With one breacher and no solo attackers the balancing step does not take the last breacher away.

**Evidence**  `LordToil_AssaultColonyBreaching.UpdateAllDuties, LordToil_AssaultColonyBreaching.BalanceAndSetDuties, LordToil_AssaultColonyBreaching.SetEscortDuty`

[Trace in browser](../Web/chains.html#95.02) · [LordToil_AssaultColonyBreaching.UpdateAllDuties](../Web/index.html#lookup=LordToil_AssaultColonyBreaching.UpdateAllDuties) · [LordToil_AssaultColonyBreaching.BalanceAndSetDuties](../Web/index.html#lookup=LordToil_AssaultColonyBreaching.BalanceAndSetDuties) · [LordToil_AssaultColonyBreaching.SetEscortDuty](../Web/index.html#lookup=LordToil_AssaultColonyBreaching.SetEscortDuty)

[[RW 11 - Enemy groups#11.05|Related investigation 11.05 · Track group focus, defenders and reinforcements]]

## 95.03

- [x] **Can a player block siege placement with an unbuilt blueprint?**

1. A siege planner tests a proposed footprint with a callback that can ignore hostile plans. It checks blueprints and frames belonging to a different hostile faction.
2. Once a valid site is chosen it inspects the occupied cells in reverse thing-list order and removes incompatible hostile plans. A cover line stops at the first failed placement.
3. Cover is placed before artillery. A wall plan alone can therefore disappear under an accepted siege placement. Compatible plans are not cleared by the incompatibility test.

**Exceptions and recovery**  A finished building, a factionless plan and a nonhostile plan do not qualify for the hostile-plan exception. The rest of the placement checks still apply.

**Evidence**  `SiegeBlueprintPlacer.CanPlaceBlueprintAt, SiegeBlueprintPlacer.IsHostilePlanToIgnore, SiegeBlueprintPlacer.ClearHostilePlansAt, SiegeBlueprintPlacer.MakeCoverLine`

[Trace in browser](../Web/chains.html#95.03) · [SiegeBlueprintPlacer.CanPlaceBlueprintAt](../Web/index.html#lookup=SiegeBlueprintPlacer.CanPlaceBlueprintAt) · [SiegeBlueprintPlacer.IsHostilePlanToIgnore](../Web/index.html#lookup=SiegeBlueprintPlacer.IsHostilePlanToIgnore) · [SiegeBlueprintPlacer.ClearHostilePlansAt](../Web/index.html#lookup=SiegeBlueprintPlacer.ClearHostilePlansAt) · [SiegeBlueprintPlacer.MakeCoverLine](../Web/index.html#lookup=SiegeBlueprintPlacer.MakeCoverLine)

[[RW 11 - Enemy groups#11.04|Related investigation 11.04 · Test traps, chokepoints and alternate paths]]

## 95.04

- [x] **Does twice the siege budget guarantee twice as many guns?**

1. The siege planner receives an artillery budget after entering the relevant placement path. Definitions are selected using the Artillery_BaseDestroyer building tag.
2. It rounds budget divided by 60, then clamps the desired count to one or two. Each attempt picks a rotation and a definition and asks for a site.
3. A successful placement clears incompatible hostile plans and creates a steel blueprint. The target count was determined before this loop.

**Exceptions and recovery**  An invalid site stops the loop even when budget remains. The clamp sets a target for attempted placement here, not the number of finished, staffed guns or the total raid-point budget.

**Evidence**  `SiegeBlueprintPlacer.PlaceBlueprints, SiegeBlueprintPlacer.PlaceArtilleryBlueprints, SiegeBlueprintPlacer.FindArtySpot`

[Trace in browser](../Web/chains.html#95.04) · [SiegeBlueprintPlacer.PlaceBlueprints](../Web/index.html#lookup=SiegeBlueprintPlacer.PlaceBlueprints) · [SiegeBlueprintPlacer.PlaceArtilleryBlueprints](../Web/index.html#lookup=SiegeBlueprintPlacer.PlaceArtilleryBlueprints) · [SiegeBlueprintPlacer.FindArtySpot](../Web/index.html#lookup=SiegeBlueprintPlacer.FindArtySpot)

[[RW 11 - Enemy groups#11.01|Related investigation 11.01 · Trace raid points into factions, pawn kinds and equipment]]

## 95.05

- [x] **Which launch consequences happen before the screen fades?**

1. The computer’s command checks launch failure reasons and disables itself during a countdown. The ordinary action checks eligibility again before launch.
2. ForceLaunch starts a building-root countdown and sends LaunchedShip to the map parent’s quest tags when spawned. The countdown plays a takeoff sound and sets a 7.2-second white fade.
3. The update subtracts frame delta time. At expiry the building route collects attached ship buildings, records occupied casket contents, shows credits and destroys those buildings.

**Exceptions and recovery**  Opening the game menu cancels the countdown and clears the fade. That cancellation method does not retract the previously emitted quest signal. The timer is separate from reactor warmup.

**Evidence**  `Building_ShipComputerCore.GetGizmos, Building_ShipComputerCore.ForceLaunch, ShipCountdown.InitiateCountdown, ShipCountdown.ShipCountdownUpdate, ShipCountdown.CountdownEnded, MainTabWindow_Menu.PreOpen`

[Trace in browser](../Web/chains.html#95.05) · [Building_ShipComputerCore.GetGizmos](../Web/index.html#lookup=Building_ShipComputerCore.GetGizmos) · [Building_ShipComputerCore.ForceLaunch](../Web/index.html#lookup=Building_ShipComputerCore.ForceLaunch) · [ShipCountdown.InitiateCountdown](../Web/index.html#lookup=ShipCountdown.InitiateCountdown) · [ShipCountdown.ShipCountdownUpdate](../Web/index.html#lookup=ShipCountdown.ShipCountdownUpdate) · [ShipCountdown.CountdownEnded](../Web/index.html#lookup=ShipCountdown.CountdownEnded) · [MainTabWindow_Menu.PreOpen](../Web/index.html#lookup=MainTabWindow_Menu.PreOpen)

[[RW 27 - Endings and recovery#27.02|Related investigation 27.02 · Test startup raids and interrupted launch]]

## 95.06

- [x] **Can two endings show similar credits yet remove passengers at different times?**

1. A physical ship uses a building root. A quest ending receives its configured signal and optionally reads a SENTCOLONISTS list.
2. The physical route waits until countdown completion to enumerate occupied cryptosleep caskets. The quest part builds its text and increments the launch statistic by list size before starting a custom-string countdown.
3. The quest part destroys surviving listed pawns immediately after initiating that countdown. The custom completion route uses the prepared credits and has no building root to enumerate.

**Exceptions and recovery**  A nonmatching quest signal or already running countdown returns early. Missing SENTCOLONISTS allows the credits route to proceed without the list processing. Canceling a fade does not restore destroyed pawns.

**Evidence**  `QuestPart_EndGame.Notify_QuestSignalReceived, ShipCountdown.InitiateCountdown, ShipCountdown.CountdownEnded, ShipCountdown.CancelCountdown`

[Trace in browser](../Web/chains.html#95.06) · [QuestPart_EndGame.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_EndGame.Notify_QuestSignalReceived) · [ShipCountdown.InitiateCountdown](../Web/index.html#lookup=ShipCountdown.InitiateCountdown) · [ShipCountdown.CountdownEnded](../Web/index.html#lookup=ShipCountdown.CountdownEnded) · [ShipCountdown.CancelCountdown](../Web/index.html#lookup=ShipCountdown.CancelCountdown)

[[RW 27 - Endings and recovery#27.03|Related investigation 27.03 · Trace passenger selection, pets and survivors]]

## 95.07

- [x] **Why can a valid one-shot sound be skipped a second time?**

1. A sound request reaches the main-thread one-shot entry point. Camera requests can specify a map, which must be current and in map view.
2. A named slot compares its next allowed time with realtimeSinceStartup. When a clip starts successfully the slot records current real time plus the clip length, preserving a later existing deadline.
3. A subsequent request sharing the same slot can be blocked before it tries any sub-sound. An empty slot bypasses this gate. Simulation tick rate is not the timer for this particular check.

**Exceptions and recovery**  Each sub-sound also checks the one-shot manager and the configured game-speed range. A failed clip start returns before registering the slot deadline. This does not predict measured loudness.

**Evidence**  `SoundStarter.PlayOneShotOnCamera, SoundStarter.PlayOneShot, SoundSlotManager.CanPlayNow, SubSoundDef.TryPlay, SoundSlotManager.Notify_Played`

[Trace in browser](../Web/chains.html#95.07) · [SoundStarter.PlayOneShotOnCamera](../Web/index.html#lookup=SoundStarter.PlayOneShotOnCamera) · [SoundStarter.PlayOneShot](../Web/index.html#lookup=SoundStarter.PlayOneShot) · [SoundSlotManager.CanPlayNow](../Web/index.html#lookup=SoundSlotManager.CanPlayNow) · [SubSoundDef.TryPlay](../Web/index.html#lookup=SubSoundDef.TryPlay) · [SoundSlotManager.Notify_Played](../Web/index.html#lookup=SoundSlotManager.Notify_Played)

[[RW 37 - Sound and music#37.01|Related investigation 37.01 · Trace audio triggers, variants and repeated events]]

## 95.08

- [x] **How does a sound variant become part of the recent-play history?**

1. A sub-sound has resolved variants, passes the playback-manager and speed gates and selects a randomized grain.
2. For a clip, creation must succeed before the history update. With multiple distinct grains, NeverTwice remembers the last played grain. NeverLastHalf removes older entries to keep the avoidance queue within its configured size.
3. A later selection can consult that history. A single distinct grain skips this bookkeeping. The state belongs to the sub-sound rather than a global list of all game sounds.

**Exceptions and recovery**  An empty resolved list logs an error. A rejected clip does not update that history. A sustained definition sent to the one-shot route is rejected separately.

**Evidence**  `SubSoundDef.TryPlay, SubSoundDef.RandomizedResolvedGrain, SubSoundDef.Notify_GrainPlayed, SoundStarter.PlayOneShot`

[Trace in browser](../Web/chains.html#95.08) · [SubSoundDef.TryPlay](../Web/index.html#lookup=SubSoundDef.TryPlay) · [SubSoundDef.RandomizedResolvedGrain](../Web/index.html#lookup=SubSoundDef.RandomizedResolvedGrain) · [SubSoundDef.Notify_GrainPlayed](../Web/index.html#lookup=SubSoundDef.Notify_GrainPlayed) · [SoundStarter.PlayOneShot](../Web/index.html#lookup=SoundStarter.PlayOneShot)

[[RW 37 - Sound and music#37.01|Related investigation 37.01 · Trace audio triggers, variants and repeated events]]

## 95.09

- [x] **Can a looping sound start if the object making it has disappeared?**

1. The sustainer factory receives a sound definition and a SoundInfo identifying a camera or world source.
2. The definition must resolve and be marked as sustained. For an off-camera source with an associated thing, the factory checks whether the thing has already been destroyed.
3. A valid request can play a separate start sound and then construct a sustainer. A destroyed world maker returns null before that start sound.

**Exceptions and recovery**  An on-camera request bypasses that specific destroyed-thing guard. A start sound has its own one-shot gating, so hearing an initial clip is not a prerequisite for constructing the sustained object.

**Evidence**  `SoundStarter.TrySpawnSustainer, SoundStarter.PlayOneShot, SoundSlotManager.CanPlayNow`

[Trace in browser](../Web/chains.html#95.09) · [SoundStarter.TrySpawnSustainer](../Web/index.html#lookup=SoundStarter.TrySpawnSustainer) · [SoundStarter.PlayOneShot](../Web/index.html#lookup=SoundStarter.PlayOneShot) · [SoundSlotManager.CanPlayNow](../Web/index.html#lookup=SoundSlotManager.CanPlayNow)

[[RW 37 - Sound and music#37.03|Related investigation 37.03 · Follow ambient layers under time, biome and weather changes]]

## 95.10

- [x] **Does a seeded choice advance the surrounding simulation random sequence?**

1. A caller asks for a seeded value or chance. The helper saves the current seed and iteration counter together on a stack.
2. It assigns the replacement seed, resetting the iteration counter, calculates the result and restores the saved state. The disposable RandBlock uses the same push and pop operations around a scoped sequence.
3. A normally completed seeded helper can therefore produce a stable local value without consuming the next draw of the surrounding sequence. Unscoped draws advance the current counter.

**Exceptions and recovery**  This local guarantee does not fix job order, the sequence of unscoped calls or a complete colony history. The experiment comparing repeated runs stays open.

**Evidence**  `Rand.ChanceSeeded, Rand.ValueSeeded, Rand.PushState, Rand.PopState, RandBlock.Dispose`

[Trace in browser](../Web/chains.html#95.10) · [Rand.ChanceSeeded](../Web/index.html#lookup=Rand.ChanceSeeded) · [Rand.ValueSeeded](../Web/index.html#lookup=Rand.ValueSeeded) · [Rand.PushState](../Web/index.html#lookup=Rand.PushState) · [Rand.PopState](../Web/index.html#lookup=Rand.PopState) · [RandBlock.Dispose](../Web/assembly.html#060006F7)

[[RW 42 - Long-run evidence#42.01|Related investigation 42.01 · Repeat with fixed and varied seeds]]

## 95.11

- [x] **Why can rare event checks use two draws instead of one?**

1. A mean-time-between-events check receives a positive mean, unit length and elapsed interval. Its starting per-check ratio is elapsed divided by the product of mean and unit length.
2. Below 0.0001 it repeatedly scales the ratio up by eight and a secondary gate down by eight. A first draw above that gate exits. The remaining draw must fall below the scaled ratio.
3. For a starting ratio of 0.00002 one scaling step produces a 0.125 gate and a 0.00016 comparison. Their product reproduces the input ratio in exact arithmetic.

**Exceptions and recovery**  Positive infinity returns false and zero mean returns true before ordinary interval checks. Invalid nonpositive units or elapsed time fail for a normal positive mean. Code probabilities do not supply measured event frequencies or confidence intervals.

**Evidence**  `Rand.MTBEventOccurs, Rand.Value`

[Trace in browser](../Web/chains.html#95.11) · [Rand.MTBEventOccurs](../Web/index.html#lookup=Rand.MTBEventOccurs) · [Rand.get_Value](../Web/index.html#lookup=Rand.get_Value)

[[RW 42 - Long-run evidence#42.03|Related investigation 42.03 · Measure rare outcomes with sample size and uncertainty]]

