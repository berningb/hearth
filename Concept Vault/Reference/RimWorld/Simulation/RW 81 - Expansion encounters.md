# Expansion encounters

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 81 - Expansion encounters#81.01|81.01 · Why can an unnatural corpse return after destruction or escape a container?]]
- [[RW 81 - Expansion encounters#81.02|81.02 · How does an unnatural corpse turn into an awoken attacker and complete its lethal action?]]
- [[RW 81 - Expansion encounters#81.03|81.03 · Can the awoken corpse pursue its victim between maps, and when does downing defeat it?]]
- [[RW 81 - Expansion encounters#81.04|81.04 · What happens if a creepjoiner is attacked, arrested, released or breaks out?]]
- [[RW 81 - Expansion encounters#81.05|81.05 · Can arrest prevent a creepjoiner's latent psychic agony or other downside?]]
- [[RW 81 - Expansion encounters#81.06|81.06 · How does carrying a downed shambler affect its attempt to rise?]]
- [[RW 81 - Expansion encounters#81.07|81.07 · How does one shambler seeing or taking a hit alert the others?]]
- [[RW 81 - Expansion encounters#81.08|81.08 · How does a fleshmass source choose a growth cell and recover from cut tendrils?]]
- [[RW 81 - Expansion encounters#81.09|81.09 · When does tearing down active fleshmass provoke a fleshbeast counterattack?]]
- [[RW 81 - Expansion encounters#81.10|81.10 · What happens to a fleshmass source's network if the source leaves on an Odyssey gravship?]]
- [[RW 81 - Expansion encounters#81.11|81.11 · What happens after a colony mech loses effective control, and can it pull nearby mechs into a feral event?]]
- [[RW 81 - Expansion encounters#81.12|81.12 · How does a warqueen release war urchins and what happens to them when the carrier is destroyed?]]
- [[RW 81 - Expansion encounters#81.13|81.13 · How does warqueen steel autofill select a hauling job and why can its low-resources warning stay on?]]
- [[RW 81 - Expansion encounters#81.14|81.14 · What does the recurring mental break from an unnatural corpse make its victim target?]]

## 81.01

- [x] **Why can an unnatural corpse return after destruction or escape a container?**

1. A haunted pawn has a linked corpse and the corpse is destroyed outside the tracker's removal path, or placed inside an escapable holder.
2. Destruction clears the corpse reference and queues the haunted pawn's destruction thought and Corpse Torment for the next tick. While the haunted pawn is present, the missing corpse and held corpse use separate random checks with 24-hour mean times.
3. Replacement requires a nearby unseen cell and produces a forbidden duplicate and letter. Escape from an eligible building or transporter requires the held cell to be out of camera view before a casket is opened or the corpse is dropped.

**Exceptions and recovery**  If no valid cell exists the pending reappearance remains armed. A generic holder does not by itself satisfy the escapable-container test. Tracker-initiated removal does not queue Corpse Torment.

**Evidence**  `UnnaturalCorpse.Destroy, UnnaturalCorpseTracker.Notify_CorpseDestroyed, UnnaturalCorpseTracker.ApplyCorpseDestroyedThoughts, UnnaturalCorpseTracker.UpdateCorpseState, UnnaturalCorpseTracker.InEscapableContainer, UnnaturalCorpseTracker.SpawnNewCorpse, UnnaturalCorpseTracker.BreakoutOfContainer`

[Trace in browser](../Web/chains.html#81.01) · [UnnaturalCorpse.Destroy](../Web/index.html#lookup=UnnaturalCorpse.Destroy) · [UnnaturalCorpseTracker.Notify_CorpseDestroyed](../Web/index.html#lookup=UnnaturalCorpseTracker.Notify_CorpseDestroyed) · [UnnaturalCorpseTracker.ApplyCorpseDestroyedThoughts](../Web/index.html#lookup=UnnaturalCorpseTracker.ApplyCorpseDestroyedThoughts) · [UnnaturalCorpseTracker.UpdateCorpseState](../Web/index.html#lookup=UnnaturalCorpseTracker.UpdateCorpseState) · [UnnaturalCorpseTracker.InEscapableContainer](../Web/index.html#lookup=UnnaturalCorpseTracker.InEscapableContainer) · [UnnaturalCorpseTracker.SpawnNewCorpse](../Web/index.html#lookup=UnnaturalCorpseTracker.SpawnNewCorpse) · [UnnaturalCorpseTracker.BreakoutOfContainer](../Web/index.html#lookup=UnnaturalCorpseTracker.BreakoutOfContainer)

[[RW 32 - Anomaly#32.06|Related investigation 32.06 · Test darkness, pit gates, unnatural corpses and other map effects]]

## 81.02

- [x] **How does an unnatural corpse turn into an awoken attacker and complete its lethal action?**

1. The tracker rolls a warning deadline 11–13 days after creation. With corpse and victim present after that deadline, it sends the warning and adds a 1–3 day delay.
2. If the corpse and an awake, non-downed victim are on the same map, the first rising branch gives a 420-tick warning stage. After the deadline the transformation consumes the corpse and spawns a hostile unclothed duplicate. The attack job follows the victim into melee and begins hypnosis.
3. The job keeps hypnosis active during its killing stage. On completion it applies 99,999 Psychic damage to the brain if one exists and signals the tracker. The threat curve shortens the duration from 25 seconds at 300 points to 10 at 3,000. The victim-killed signal schedules disappearance after 600 ticks.

**Exceptions and recovery**  The attack job fails on a missing or despawned victim. The transformation branch can run without the 420-tick warning if the warning prerequisites fail after the initial letter. Death before completion and defeat are handled by tracker state.

**Evidence**  `UnnaturalCorpseTracker.AwakeningTick, UnnaturalCorpseTracker.MakeNewAwoken, UnnaturalCorpseTracker.TurnAwoken, JobDriver_UnnaturalCorpseAttack.MakeNewToils, GameComponent_Anomaly.Notify_PawnKilledViaAwoken, UnnaturalCorpseTracker.Notify_PawnKilledViaAwoken, Anomaly/Defs/JobDefs/Jobs_Misc.xml`

[Trace in browser](../Web/chains.html#81.02) · [UnnaturalCorpseTracker.AwakeningTick](../Web/index.html#lookup=UnnaturalCorpseTracker.AwakeningTick) · [UnnaturalCorpseTracker.MakeNewAwoken](../Web/index.html#lookup=UnnaturalCorpseTracker.MakeNewAwoken) · [UnnaturalCorpseTracker.TurnAwoken](../Web/index.html#lookup=UnnaturalCorpseTracker.TurnAwoken) · [JobDriver_UnnaturalCorpseAttack.MakeNewToils](../Web/index.html#lookup=JobDriver_UnnaturalCorpseAttack.MakeNewToils) · [GameComponent_Anomaly.Notify_PawnKilledViaAwoken](../Web/index.html#lookup=GameComponent_Anomaly.Notify_PawnKilledViaAwoken) · [UnnaturalCorpseTracker.Notify_PawnKilledViaAwoken](../Web/index.html#lookup=UnnaturalCorpseTracker.Notify_PawnKilledViaAwoken)

[[RW 32 - Anomaly#32.06|Related investigation 32.06 · Test darkness, pit gates, unnatural corpses and other map effects]]

## 81.03

- [x] **Can the awoken corpse pursue its victim between maps, and when does downing defeat it?**

1. The corpse has awakened. The haunted pawn may leave the attacker's map or the duplicate may become downed.
2. A spawned duplicate on a different map is despawned and destroyed. While the victim is held on a map and the duplicate is absent, a six-hour mean-time roll arms a return. The cell must be reachable within 70 cells, standable and unfogged.
3. The return creates a new awoken duplicate. A downed duplicate without Rapid Regeneration is killed. A dead duplicate marks the encounter finished, sends a defeat letter and drops a shard with meat splatter if it has a held map.

**Exceptions and recovery**  Lack of a suitable cell delays return after the roll. Downing while Rapid Regeneration remains does not trigger the forced-kill branch.

**Evidence**  `UnnaturalCorpseTracker.AwokenTick, UnnaturalCorpseTracker.IsValidAwokenSpawnCell, UnnaturalCorpseTracker.TurnAwoken, UnnaturalCorpseTracker.get_ShouldDisappear, Anomaly/Defs/Misc/Mutants.xml`

[Trace in browser](../Web/chains.html#81.03) · [UnnaturalCorpseTracker.AwokenTick](../Web/index.html#lookup=UnnaturalCorpseTracker.AwokenTick) · [UnnaturalCorpseTracker.IsValidAwokenSpawnCell](../Web/index.html#lookup=UnnaturalCorpseTracker.IsValidAwokenSpawnCell) · [UnnaturalCorpseTracker.TurnAwoken](../Web/index.html#lookup=UnnaturalCorpseTracker.TurnAwoken) · [UnnaturalCorpseTracker.get_ShouldDisappear](../Web/index.html#lookup=UnnaturalCorpseTracker.get_ShouldDisappear)

[[RW 32 - Anomaly#32.06|Related investigation 32.06 · Test darkness, pit gates, unnatural corpses and other map effects]]

## 81.04

- [x] **What happens if a creepjoiner is attacked, arrested, released or breaks out?**

1. A live original creepjoiner has a configured aggressive response and rejection response.
2. An attack from a pawn outside a SocialFight job and a failed arrest request aggression immediately, subject to the worker gate. Successful arrest clears the initial lord. Release schedules rejection and breakout schedules aggression, each 60–180 ticks later.
3. The non-colonist tick checks due aggression before rejection. Accepted responses mark their flags, clear the current lord and call their configured worker. The basic aggressive worker changes faction to Entities, disables recruiting and creates an assault lord.

**Exceptions and recovery**  Rejection cannot trigger after aggression, departure or prior rejection. Duplicates, pawns that lost ego and pawns without a spawned parent are disabled. A death callback can trigger aggression only if its worker allows it.

**Evidence**  `Pawn_CreepJoinerTracker.Notify_Arrested, Pawn_CreepJoinerTracker.Notify_Released, Pawn_CreepJoinerTracker.Notify_PrisonBreakout, Pawn_CreepJoinerTracker.Notify_CreepJoinerAttacked, Pawn_CreepJoinerTracker.Notify_CreepJoinerKilled, Pawn_CreepJoinerTracker.CheckTriggersTickInterval, Pawn_CreepJoinerTracker.DoAggressive, Pawn_CreepJoinerTracker.DoRejection, CreepJoinerWorker_AggressionBasic.DoResponse, Anomaly/Defs/CreepjoinerDefs/Aggressive.xml`

[Trace in browser](../Web/chains.html#81.04) · [Pawn_CreepJoinerTracker.Notify_Arrested](../Web/index.html#lookup=Pawn_CreepJoinerTracker.Notify_Arrested) · [Pawn_CreepJoinerTracker.Notify_Released](../Web/index.html#lookup=Pawn_CreepJoinerTracker.Notify_Released) · [Pawn_CreepJoinerTracker.Notify_PrisonBreakout](../Web/index.html#lookup=Pawn_CreepJoinerTracker.Notify_PrisonBreakout) · [Pawn_CreepJoinerTracker.Notify_CreepJoinerAttacked](../Web/index.html#lookup=Pawn_CreepJoinerTracker.Notify_CreepJoinerAttacked) · [Pawn_CreepJoinerTracker.Notify_CreepJoinerKilled](../Web/index.html#lookup=Pawn_CreepJoinerTracker.Notify_CreepJoinerKilled) · [Pawn_CreepJoinerTracker.CheckTriggersTickInterval](../Web/index.html#lookup=Pawn_CreepJoinerTracker.CheckTriggersTickInterval) · [Pawn_CreepJoinerTracker.DoAggressive](../Web/index.html#lookup=Pawn_CreepJoinerTracker.DoAggressive) · [Pawn_CreepJoinerTracker.DoRejection](../Web/index.html#lookup=Pawn_CreepJoinerTracker.DoRejection) · [CreepJoinerWorker_AggressionBasic.DoResponse](../Web/index.html#lookup=CreepJoinerWorker_AggressionBasic.DoResponse)

[[RW 32 - Anomaly#32.08|Related investigation 32.08 · Follow cultist assaults, abductions and rescues]]

## 81.05

- [x] **Can arrest prevent a creepjoiner's latent psychic agony or other downside?**

1. Changing to colonist faction records a join tick and sets the timers for the assigned downside.
2. A 15,000-tick hash check evaluates the scheduled or random trigger. It checks repeatability, minimum interval, permitted imprisonment and downed states, map presence and consciousness for the chosen definition. Psychic Agony may trigger in prison, has a five-day minimum and thirty-day mean time.
3. Agony hits the source and all spawned pawns in horizontal radius 14.9, applying or refreshing Agony Pulse with 2,000–4,000 seconds before disappearance. A repeating trigger resets its minimum interval. Organ Decay instead schedules 3–5 days and can replace its already present undiagnosed hediff when triggered.

**Exceptions and recovery**  The non-colonist prisoner branch requires the release and breakout timers both be zero. Agony cannot trigger when downed or unable to be conscious. Arrest does not suppress definitions that explicitly permit imprisoned triggers.

**Evidence**  `Pawn_CreepJoinerTracker.Notify_ChangedFaction, Pawn_CreepJoinerTracker.CheckTriggersTickInterval, Pawn_CreepJoinerTracker.CheckDownsideOccurs, Pawn_CreepJoinerTracker.DoDownside, CreepJoinerWorker_PsychicAgony.DoResponse, CreepJoinerWorker_PsychicAgony.ApplyOrRefreshHediff, Anomaly/Defs/CreepjoinerDefs/Downsides.xml`

[Trace in browser](../Web/chains.html#81.05) · [Pawn_CreepJoinerTracker.Notify_ChangedFaction](../Web/index.html#lookup=Pawn_CreepJoinerTracker.Notify_ChangedFaction) · [Pawn_CreepJoinerTracker.CheckTriggersTickInterval](../Web/index.html#lookup=Pawn_CreepJoinerTracker.CheckTriggersTickInterval) · [Pawn_CreepJoinerTracker.CheckDownsideOccurs](../Web/index.html#lookup=Pawn_CreepJoinerTracker.CheckDownsideOccurs) · [Pawn_CreepJoinerTracker.DoDownside](../Web/index.html#lookup=Pawn_CreepJoinerTracker.DoDownside) · [CreepJoinerWorker_PsychicAgony.DoResponse](../Web/index.html#lookup=CreepJoinerWorker_PsychicAgony.DoResponse) · [CreepJoinerWorker_PsychicAgony.ApplyOrRefreshHediff](../Web/index.html#lookup=CreepJoinerWorker_PsychicAgony.ApplyOrRefreshHediff)

[[RW 32 - Anomaly#32.05|Related investigation 32.05 · Follow infections, hidden entities and detection]]

## 81.06

- [x] **How does carrying a downed shambler affect its attempt to rise?**

1. Downing a shambler starts a 3–4 game-hour self-rise timer.
2. After expiry, the self-rise condition requires a downed pawn who is not a baby and is not being carried. Starting a rise restores body parts, interrupts its job and applies a 5–10 second Rising stage. The dead-pawn path additionally requires successful resurrection.
3. Finishing removes Rising, turns the mutant if needed, restores health until it can stand and stuns a spawned pawn for 1–3 seconds. If it was picked up during an already active rise, the carrier tries to drop it and has its job interrupted.

**Exceptions and recovery**  Carrying blocks starting a self-rise but does not stop a rise already under way. A rise canceled by death or hediff removal clears the Rising marker and kills a surviving pawn.

**Evidence**  `Hediff_Shambler.Notify_Downed, Hediff_Shambler.StartSelfRaiseTimer, Hediff_Shambler.ShouldSelfRaise, Hediff_Shambler.StartRising, Hediff_Shambler.FinishRising, Hediff_Shambler.CancelRising, Hediff_Shambler.Notify_PawnDied, Hediff_Shambler.PostRemoved, Anomaly/Defs/HediffDefs/Hediffs_Mutants.xml`

[Trace in browser](../Web/chains.html#81.06) · [Hediff_Shambler.Notify_Downed](../Web/index.html#lookup=Hediff_Shambler.Notify_Downed) · [Hediff_Shambler.StartSelfRaiseTimer](../Web/index.html#lookup=Hediff_Shambler.StartSelfRaiseTimer) · [Hediff_Shambler.ShouldSelfRaise](../Web/index.html#lookup=Hediff_Shambler.ShouldSelfRaise) · [Hediff_Shambler.StartRising](../Web/index.html#lookup=Hediff_Shambler.StartRising) · [Hediff_Shambler.FinishRising](../Web/index.html#lookup=Hediff_Shambler.FinishRising) · [Hediff_Shambler.CancelRising](../Web/index.html#lookup=Hediff_Shambler.CancelRising) · [Hediff_Shambler.Notify_PawnDied](../Web/index.html#lookup=Hediff_Shambler.Notify_PawnDied) · [Hediff_Shambler.PostRemoved](../Web/index.html#lookup=Hediff_Shambler.PostRemoved)

[[RW 32 - Anomaly#32.04|Related investigation 32.04 · Run each entity’s reveal, attack, containment and countermeasure]]

## 81.07

- [x] **How does one shambler seeing or taking a hit alert the others?**

1. A spawned, active, undrafted shambler checks for targets every 900–1,800 ticks, or a shambler receives damage from a hostile instigator.
2. Search asks the attack target finder for a threatening, reachable and auto-targetable target up to 20 cells away, with line of sight needed for pawns. A visible spawned hostile instigator that is an attack target can become the victim's immediate enemy on damage. Either path can activate same-faction shamblers within 10 cells.
3. A nearby active, undrafted shambler without a current enemy gets a 0.5–3 second delayed alert and notifies its lord. Once the timer elapses it adopts the enemy, interrupts its job and plays the alert sound.

**Exceptions and recovery**  A passive, drafted or already-targeting neighbor declines the delayed alert. A hidden instigator can still be relayed to neighbors even when the directly damaged shambler cannot take it as an immediate target.

**Evidence**  `Hediff_Shambler.TickInterval, Hediff_Shambler.Notify_PawnPostApplyDamage, Hediff_Shambler.Notify_DelayedAlert, MutantUtility.FindShamblerTarget, MutantUtility.ActivateNearbyShamblers, Anomaly/Defs/Misc/Mutants.xml`

[Trace in browser](../Web/chains.html#81.07) · [Hediff_Shambler.TickInterval](../Web/index.html#lookup=Hediff_Shambler.TickInterval) · [Hediff_Shambler.Notify_PawnPostApplyDamage](../Web/index.html#lookup=Hediff_Shambler.Notify_PawnPostApplyDamage) · [Hediff_Shambler.Notify_DelayedAlert](../Web/index.html#lookup=Hediff_Shambler.Notify_DelayedAlert) · [MutantUtility.FindShamblerTarget](../Web/index.html#lookup=MutantUtility.FindShamblerTarget) · [MutantUtility.ActivateNearbyShamblers](../Web/index.html#lookup=MutantUtility.ActivateNearbyShamblers)

[[RW 32 - Anomaly#32.04|Related investigation 32.04 · Run each entity’s reveal, attack, containment and countermeasure]]

## 81.08

- [x] **How does a fleshmass source choose a growth cell and recover from cut tendrils?**

1. A new source evaluates storyteller threat points against its starting-growth curve and seeds tendrils from its footprint.
2. Every 5–15 ticks with growth budget, it tries up to ten candidate selections. Growth can spread from the core, thicken an established network above 100 connected cells, or advance a tendril. A tendril favors outward cardinal steps and can branch after its length exceeds a rerolled 20–50-cell threshold.
3. A successful cell receives sourced active fleshmass. A destruction notification flags the network to flood-fill from the source before its next growth, remove detached tendril heads and reseed from the footprint if fewer than ten connected cells remain.

**Exceptions and recovery**  Each attempt cycle costs one point even if every candidate fails. Terrain support, bounds and occupancy can veto placement, including a humanlike pawn in a candidate cell. Doors, clearable free buildings, blueprints, conduits and attachments bypass the normal per-thing vetoes.

**Evidence**  `CompGrowsFleshmassTendrils.PostSpawnSetup, CompGrowsFleshmassTendrils.CompTick, CompGrowsFleshmassTendrils.Grow, CompGrowsFleshmassTendrils.FindValidGrowthPoint, CompGrowsFleshmassTendrils.GrowTendril, CompGrowsFleshmassTendrils.CanPlaceFleshmass, CompGrowsFleshmassTendrils.CheckForDetachedTendrils, Anomaly/Defs/ThingDefs_Buildings/Buildings_Fleshmass.xml`

[Trace in browser](../Web/chains.html#81.08) · [CompGrowsFleshmassTendrils.PostSpawnSetup](../Web/index.html#lookup=CompGrowsFleshmassTendrils.PostSpawnSetup) · [CompGrowsFleshmassTendrils.CompTick](../Web/index.html#lookup=CompGrowsFleshmassTendrils.CompTick) · [CompGrowsFleshmassTendrils.Grow](../Web/index.html#lookup=CompGrowsFleshmassTendrils.Grow) · [CompGrowsFleshmassTendrils.FindValidGrowthPoint](../Web/index.html#lookup=CompGrowsFleshmassTendrils.FindValidGrowthPoint) · [CompGrowsFleshmassTendrils.GrowTendril](../Web/index.html#lookup=CompGrowsFleshmassTendrils.GrowTendril) · [CompGrowsFleshmassTendrils.CanPlaceFleshmass](../Web/index.html#lookup=CompGrowsFleshmassTendrils.CanPlaceFleshmass) · [CompGrowsFleshmassTendrils.CheckForDetachedTendrils](../Web/index.html#lookup=CompGrowsFleshmassTendrils.CheckForDetachedTendrils)

[[RW 32 - Anomaly#32.04|Related investigation 32.04 · Run each entity’s reveal, attack, containment and countermeasure]]

## 81.09

- [x] **When does tearing down active fleshmass provoke a fleshbeast counterattack?**

1. A source with the birth counter in its definition initializes a threshold. The installed fleshmass definition with this feature gives it a range of 125–200 removals.
2. A killed sourced tile reports removal while the source is spawned if the damage instigator is player faction or has no faction. The counter runs down, then seeks active fleshmass within 30 cells of the killed tile with an adjacent standable cell.
3. The responder budget uses a storyteller-threat curve. The worker uses selected active tiles to stage stunned pawn flyers, queues spawning into an assault lord and sends a threat letter. The threshold is rerolled after the call.

**Exceptions and recovery**  If no eligible emergence tile exists, the response returns without a spawn but the counter still resets. A tile destroyed via a path that does not call Notify_Killed flags growth connectivity without directly advancing the birth counter.

**Evidence**  `CompFleshmass.Notify_Killed, CompFleshmass.PostDestroy, CompGrowsFleshmassTendrils.Notify_FleshmassDestroyedByPlayer, FleshbeastUtility.DoFleshbeastResponse, Anomaly/Defs/ThingDefs_Buildings/Buildings_Fleshmass.xml`

[Trace in browser](../Web/chains.html#81.09) · [CompFleshmass.Notify_Killed](../Web/index.html#lookup=CompFleshmass.Notify_Killed) · [CompFleshmass.PostDestroy](../Web/index.html#lookup=CompFleshmass.PostDestroy) · [CompGrowsFleshmassTendrils.Notify_FleshmassDestroyedByPlayer](../Web/index.html#lookup=CompGrowsFleshmassTendrils.Notify_FleshmassDestroyedByPlayer) · [FleshbeastUtility.DoFleshbeastResponse](../Web/index.html#lookup=FleshbeastUtility.DoFleshbeastResponse)

[[RW 32 - Anomaly#32.04|Related investigation 32.04 · Run each entity’s reveal, attack, containment and countermeasure]]

## 81.10

- [x] **What happens to a fleshmass source's network if the source leaves on an Odyssey gravship?**

1. An Anomaly fleshmass source has active tiles linked to it and is collected for an Odyssey map swap.
2. The source comp's PreSwapMap path queues only active tiles with that source reference on the old map, using a 60,000-tick destruction window with chunk spawning disabled. Source destruction uses the same cleanup entry point.
3. The old map processes due survivors by KillFinalize without the Kill branch. Gravship respawn preserves the source's saved growth budget and tendrils, recalculates connectivity and then removes detached tendril heads through PostSwapMap.

**Exceptions and recovery**  Cleanup does not queue tiles linked to other sources. Queue entries whose thing is already destroyed are skipped. An ordinary first spawn takes the separate route that initializes growth points and seeds the footprint.

**Evidence**  `CompGrowsFleshmassTendrils.PreSwapMap, CompGrowsFleshmassTendrils.PostSwapMap, CompGrowsFleshmassTendrils.PostDestroy, CompGrowsFleshmassTendrils.PostSpawnSetup, CompGrowsFleshmassTendrils.PostExposeData, GravshipUtility.GenerateGravship, FleshmassMapComponent.DestroyFleshmass, FleshmassMapComponent.MapComponentTick`

[Trace in browser](../Web/chains.html#81.10) · [CompGrowsFleshmassTendrils.PreSwapMap](../Web/index.html#lookup=CompGrowsFleshmassTendrils.PreSwapMap) · [CompGrowsFleshmassTendrils.PostSwapMap](../Web/index.html#lookup=CompGrowsFleshmassTendrils.PostSwapMap) · [CompGrowsFleshmassTendrils.PostDestroy](../Web/index.html#lookup=CompGrowsFleshmassTendrils.PostDestroy) · [CompGrowsFleshmassTendrils.PostSpawnSetup](../Web/index.html#lookup=CompGrowsFleshmassTendrils.PostSpawnSetup) · [CompGrowsFleshmassTendrils.PostExposeData](../Web/index.html#lookup=CompGrowsFleshmassTendrils.PostExposeData) · [GravshipUtility.GenerateGravship](../Web/index.html#lookup=GravshipUtility.GenerateGravship) · [FleshmassMapComponent.DestroyFleshmass](../Web/index.html#lookup=FleshmassMapComponent.DestroyFleshmass) · [FleshmassMapComponent.MapComponentTick](../Web/index.html#lookup=FleshmassMapComponent.MapComponentTick)

[[RW 34 - Expansion combinations#34.05|Related investigation 34.05 · Move mechs, prisoners, animals and contained entities on ships where allowed]]

## 81.11

- [x] **What happens after a colony mech loses effective control, and can it pull nearby mechs into a feral event?**

1. A direct disconnection or a bandwidth recalculation displaces a previously controlled mech.
2. The disconnection callback undrafts it, drops carried goods and forces a job interruption before resetting its feral grace period. Spawned awake player mechs without effective overseen status count down 60,000 ticks, then roll a ten-day mean time. Both missing overseer and insufficient bandwidth qualify.
3. A successful roll also collects other eligible mechs within 25 cells of the initiating mech. It removes their overseer links, changes faction to Mechanoids, sends a threat letter and puts them in a new exit lord that can defend itself.

**Exceptions and recovery**  Inactive or unspawned mechs do not progress the countdown. A restored controlled state stops eligibility, and the event searches one radius around the initial mech instead of chaining outward from each participant.

**Evidence**  `CompOverseerSubject.Notify_DisconnectedFromOverseer, CompOverseerSubject.get_State, CompOverseerSubject.CompTick, CompOverseerSubject.CanGoFeral, CompOverseerSubject.TryMakeFeral, CompOverseerSubject.ForceFeral, Pawn_MechanitorTracker.Notify_BandwidthChanged, MechanitorUtility.IsColonyMechRequiringMechanitor, Core/Defs/ThingDefs_Races/Races_Mechanoid.xml`

[Trace in browser](../Web/chains.html#81.11) · [CompOverseerSubject.Notify_DisconnectedFromOverseer](../Web/index.html#lookup=CompOverseerSubject.Notify_DisconnectedFromOverseer) · [CompOverseerSubject.get_State](../Web/index.html#lookup=CompOverseerSubject.get_State) · [CompOverseerSubject.CompTick](../Web/index.html#lookup=CompOverseerSubject.CompTick) · [CompOverseerSubject.CanGoFeral](../Web/index.html#lookup=CompOverseerSubject.CanGoFeral) · [CompOverseerSubject.TryMakeFeral](../Web/index.html#lookup=CompOverseerSubject.TryMakeFeral) · [CompOverseerSubject.ForceFeral](../Web/index.html#lookup=CompOverseerSubject.ForceFeral) · [Pawn_MechanitorTracker.Notify_BandwidthChanged](../Web/index.html#lookup=Pawn_MechanitorTracker.Notify_BandwidthChanged) · [MechanitorUtility.IsColonyMechRequiringMechanitor](../Web/index.html#lookup=MechanitorUtility.IsColonyMechRequiringMechanitor)

[[RW 31 - Biotech mechs and waste#31.02|Related investigation 31.02 · Test command groups, zones, drafted actions and controller loss]]

## 81.12

- [x] **How does a warqueen release war urchins and what happens to them when the carrier is destroyed?**

1. A warqueen has an internal steel stock and either the overseen colony carrier's release command is invoked or the AI's release job is selected.
2. The action checks cooldown, spawn state, consciousness and resources, with extra control restrictions on colony mechs. Paid batch size is capped at three using a configured 25-steel cost per war urchin, and the cooldown starts at 900 ticks.
3. Spawned war urchins use the carrier's faction and are added to its lord when present. The carrier tracks them by reference across saves and draws selection lines to living ones. Destroying the carrier discards remaining resources and kills living tracked spawns.

**Exceptions and recovery**  SelfShutdown, being downed, insufficient resources or a remaining cooldown block the ordinary release action. With one stack of 50 steel and a ready eligible carrier the batch cap is two. If payment spans stacks, each withdrawal caps against 25 rather than the remaining charge, so taking 10 from one stack and 25 from the next spends 35 for that pawn. Post-load cleanup removes missing pawn references.

**Evidence**  `CompMechCarrier.get_CanSpawn, CompMechCarrier.get_MaxCanSpawn, CompMechCarrier.CompGetGizmosExtra, CompMechCarrier.TrySpawnPawns, CompMechCarrier.CompTick, CompMechCarrier.PostDestroy, CompMechCarrier.PostExposeData, ThingOwner.Take, CompProperties_MechCarrier..ctor, JobGiver_AIReleaseMechs.TryGiveJob, JobDriver_ReleaseMechs.MakeNewToils, Biotech/Defs/ThingDefs_Races/Races_Mechanoids_SuperHeavy.xml`

[Trace in browser](../Web/chains.html#81.12) · [CompMechCarrier.get_CanSpawn](../Web/index.html#lookup=CompMechCarrier.get_CanSpawn) · [CompMechCarrier.get_MaxCanSpawn](../Web/index.html#lookup=CompMechCarrier.get_MaxCanSpawn) · [CompMechCarrier.CompGetGizmosExtra](../Web/index.html#lookup=CompMechCarrier.CompGetGizmosExtra) · [CompMechCarrier.TrySpawnPawns](../Web/index.html#lookup=CompMechCarrier.TrySpawnPawns) · [CompMechCarrier.CompTick](../Web/index.html#lookup=CompMechCarrier.CompTick) · [CompMechCarrier.PostDestroy](../Web/index.html#lookup=CompMechCarrier.PostDestroy) · [CompMechCarrier.PostExposeData](../Web/index.html#lookup=CompMechCarrier.PostExposeData) · [ThingOwner.Take](../Web/index.html#lookup=ThingOwner.Take) · [JobGiver_AIReleaseMechs.TryGiveJob](../Web/index.html#lookup=JobGiver_AIReleaseMechs.TryGiveJob) · [JobDriver_ReleaseMechs.MakeNewToils](../Web/index.html#lookup=JobDriver_ReleaseMechs.MakeNewToils)

[[RW 31 - Biotech mechs and waste#31.07|Related investigation 31.07 · Run boss calls, waves, rewards and unlocks]]

## 81.13

- [x] **How does warqueen steel autofill select a hauling job and why can its low-resources warning stay on?**

1. The player sets the carrier gauge target. A warqueen starts with a 600-steel capacity and autofill target.
2. The gauge rounds the target fraction times capacity to an integer. The work giver scans same-faction spawned pawns, checks for a non-downed colony carrier, a positive target deficit, reservation and available steel. It creates a HaulToContainer job capped to that deficit and queues extra source stacks.
3. The low-resources alert checks separately for any spawned player carrier below 250 units. Lowering the target changes future hauling demand without clearing resources already in the container or changing that alert threshold.

**Exceptions and recovery**  Below the hauling target with no reservable carrier or suitable steel yields no job. A carrier set to autofill only 200 steel can reach its target while still appearing in the low-resources alert.

**Evidence**  `MechCarrierGizmo.GizmoOnGUI, CompMechCarrier.get_AmountToAutofill, CompMechCarrier.get_LowIngredientCount, WorkGiver_HaulResourcesToCarrier.PotentialWorkThingsGlobal, WorkGiver_HaulResourcesToCarrier.HasJobOnThing, WorkGiver_HaulResourcesToCarrier.JobOnThing, Alert_WarqueenHasLowResources.CalculateTargets, Biotech/Defs/ThingDefs_Races/Races_Mechanoids_SuperHeavy.xml`

[Trace in browser](../Web/chains.html#81.13) · [MechCarrierGizmo.GizmoOnGUI](../Web/index.html#lookup=MechCarrierGizmo.GizmoOnGUI) · [CompMechCarrier.get_AmountToAutofill](../Web/index.html#lookup=CompMechCarrier.get_AmountToAutofill) · [CompMechCarrier.get_LowIngredientCount](../Web/index.html#lookup=CompMechCarrier.get_LowIngredientCount) · [WorkGiver_HaulResourcesToCarrier.PotentialWorkThingsGlobal](../Web/index.html#lookup=WorkGiver_HaulResourcesToCarrier.PotentialWorkThingsGlobal) · [WorkGiver_HaulResourcesToCarrier.HasJobOnThing](../Web/index.html#lookup=WorkGiver_HaulResourcesToCarrier.HasJobOnThing) · [WorkGiver_HaulResourcesToCarrier.JobOnThing](../Web/index.html#lookup=WorkGiver_HaulResourcesToCarrier.JobOnThing) · [Alert_WarqueenHasLowResources.CalculateTargets](../Web/index.html#lookup=Alert_WarqueenHasLowResources.CalculateTargets)

[[RW 31 - Biotech mechs and waste#31.07|Related investigation 31.07 · Run boss calls, waves, rewards and unlocks]]

## 81.14

- [x] **What does the recurring mental break from an unnatural corpse make its victim target?**

1. The haunted pawn and its corpse must be available on a map for the tracker to evaluate the five-day mean-time roll.
2. A pending trigger tries Corpse Obsession first, falling back to an available random Major mental break. Starting either branch clears the pending flag and applies a 150,000-tick retrigger gate.
3. Corpse Obsession prefers the victim's own linked unnatural corpse if valid. Otherwise it searches for the closest reachable grave containing a valid humanlike corpse. Until hauling succeeds, each 500-tick check can replace an invalid target or end the mental state if none remain.

**Exceptions and recovery**  A corpse must be in the victim's hands, on the ground or held by a spawned grave to qualify. If no mental-break branch qualifies, the pending trigger remains armed.

**Evidence**  `UnnaturalCorpseTracker.UpdateMentalBreak, UnnaturalCorpseTracker.TryTriggerMentalBreak, MentalState_CorpseObsession.PostStart, MentalState_CorpseObsession.MentalStateTick, CorpseObsessionMentalStateUtility.GetClosestCorpseToDigUp, CorpseObsessionMentalStateUtility.IsCorpseValid`

[Trace in browser](../Web/chains.html#81.14) · [UnnaturalCorpseTracker.UpdateMentalBreak](../Web/index.html#lookup=UnnaturalCorpseTracker.UpdateMentalBreak) · [UnnaturalCorpseTracker.TryTriggerMentalBreak](../Web/index.html#lookup=UnnaturalCorpseTracker.TryTriggerMentalBreak) · [MentalState_CorpseObsession.PostStart](../Web/index.html#lookup=MentalState_CorpseObsession.PostStart) · [MentalState_CorpseObsession.MentalStateTick](../Web/index.html#lookup=MentalState_CorpseObsession.MentalStateTick) · [CorpseObsessionMentalStateUtility.GetClosestCorpseToDigUp](../Web/index.html#lookup=CorpseObsessionMentalStateUtility.GetClosestCorpseToDigUp) · [CorpseObsessionMentalStateUtility.IsCorpseValid](../Web/index.html#lookup=CorpseObsessionMentalStateUtility.IsCorpseValid)

[[RW 32 - Anomaly#32.06|Related investigation 32.06 · Test darkness, pit gates, unnatural corpses and other map effects]]

