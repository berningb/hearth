# Anomaly

<!-- chains start -->
**Follow the simulation**

- [[RW 64 - Knowledge and unlocks#64.07|64.07 · How does Philophagy pick and transfer a skill when both ritual pawns have different strengths?]]
- [[RW 64 - Knowledge and unlocks#64.08|64.08 · Does Chronophagy age both pawns by the same amount when the invoker reaches the age floor?]]
- [[RW 65 - Guests and captivity#65.04|65.04 · How does selecting Interrogate differ from a medical inspection for a hidden entity?]]
- [[RW 69 - Manned weapons and threats#69.05|69.05 · Why can the revenant reveal during approach, then change victims before hypnosis?]]
- [[RW 69 - Manned weapons and threats#69.06|69.06 · What connects a successful revenant hypnosis, the flesh sample and its escape state?]]
- [[RW 81 - Expansion encounters#81.01|81.01 · Why can an unnatural corpse return after destruction or escape a container?]]
- [[RW 81 - Expansion encounters#81.02|81.02 · How does an unnatural corpse turn into an awoken attacker and complete its lethal action?]]
- [[RW 81 - Expansion encounters#81.03|81.03 · Can the awoken corpse pursue its victim between maps, and when does downing defeat it?]]
- [[RW 81 - Expansion encounters#81.04|81.04 · What happens if a creepjoiner is attacked, arrested, released or breaks out?]]
- [[RW 81 - Expansion encounters#81.05|81.05 · Can arrest prevent a creepjoiner's latent psychic agony or other downside?]]
- [[RW 81 - Expansion encounters#81.06|81.06 · How does carrying a downed shambler affect its attempt to rise?]]
- [[RW 81 - Expansion encounters#81.07|81.07 · How does one shambler seeing or taking a hit alert the others?]]
- [[RW 81 - Expansion encounters#81.08|81.08 · How does a fleshmass source choose a growth cell and recover from cut tendrils?]]
- [[RW 81 - Expansion encounters#81.09|81.09 · When does tearing down active fleshmass provoke a fleshbeast counterattack?]]
- [[RW 81 - Expansion encounters#81.14|81.14 · What does the recurring mental break from an unnatural corpse make its victim target?]]
- [[RW 85 - Signals and event dispatch#85.06|85.06 · Does destroying a Void Awakening structure advance the stage like activating it?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 47 - Expansion mechanics#47.07|47.07 · Who can undergo ghoul infusion and how does it affect faction membership?]]
- [[RW new 47 - Expansion mechanics#47.08|47.08 · How does the bioferrite harvester decide which held entities produce material and when it unloads?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - anomaly|Related chapter]] · 8 of 9 resolved

## 32.01

- [x] **Compare monolith, ambient and other supported playstyles**

Ambient Anomaly disables monolith generation while permitting incidents. Monolith play links stage gates to a physical monolith and its endgame.

The playstyles are Standard, AmbientHorror and Disabled. Ambient removes the physical monolith route and still enables the incidental threats. Disabling threat selection therefore requires the third playstyle. World structure and threat incidence are distinct configuration choices.

**Sources**  
AnomalyPlaystyles.xml and Building_VoidMonolith.CheckAndGenerateQuest  
AnomalyPlaystyles.xml

**Resolved** · Traced

## 32.02

- [x] **Trace entity discovery and research gates**

The monolith tests counts of distinct discovered codex records, with a seven-entry Basic gate and a twelve-entry Advanced gate. Research study uses separate knowledge progression.

Activation consults codex discovery counts and the next level definition. Accumulating knowledge by studying a known entity can advance research without creating another distinct codex entry. A seventh Basic discovery can satisfy the Basic gate even with unfinished research. SetDiscovered marks both entry and category visible, then sends EntityDiscovered. Another ThingDef sharing a discovered entry cannot increment the distinct count. The monolith advances from the required seven Basic or twelve Advanced entries at its corresponding stage, with a separate condition blacklist. StudyUnlocked checks the highest monolith level reached only when the playstyle generates a monolith, and also rejects destroyed or deactivated subjects. Current study checks enabled state, time since study, and platform or prisoner requirements. Successful anomaly study sends knowledge to ResearchManager.ApplyKnowledge and broadcasts ThingStudied. Discovery and research use separate counters and signals. SetDiscovered sets the entry and its category visible before sending EntityDiscovered. An already discovered entry returns early, so discovering a second ThingDef for one existing entry cannot add another entry to the level count. The notification path also checks Playing and AnomalyStudyEnabled independently.

**Sources**  
MonolithLevels.xml, Building_VoidMonolith.CanActivate and CompStudiableMonolith  
Building_VoidMonolith.CanActivate / MonolithLevels.xml / CompStudiableMonolith, EntityCodex.SetDiscovered / DiscoveredCount / CompStudiable.StudyUnlocked / CurrentlyStudiable / StudyManager.StudyAnomaly, EntityCodex.SetDiscovered

**Resolved** · Traced

## 32.03

- [x] **Measure containment, escape timing, study and suppression**

Movement, containment strength, time held and an entity-specific cold modifier adjust the mean escape interval. Study uses a different curve and returns 1.3× knowledge gain at +100 strength surplus.

For a base interval of 30 days, a 1.5 cold multiplier at −30°C produces 45 days before other modifiers. The same temperature gives no such increase for entities without the qualifying cold rule. An interval is a mean, so it cannot predict a single escape time. Escape attempts run on staggered 2,500-tick checks. A valid entity uses MTBEventOccurs with the mean in days, 60,000 ticks per day and a 2,500-tick sample. For a 30-day base, 50% movement, 60 captivity days, +100 containment and −30°C cold bonus, the mean is 324 days. The study multiplier at +100 is 1.3, but an attached electroharvester reduces this to 0.65 before other factors. Suppression rejects a downed pawn, an entity outside its required platform, or an initial activity below 0.05. Forced work can bypass the suppression toggle. The work subtracts ActivitySuppressionRate times elapsed ticks divided by 2,500 and succeeds below 0.01. Suppressed activity can alter research yield through the entity's activity curve. An entity with a 30-day base mean, 50 percent movement, 60 captivity days, +100 containment strength and a cold bonus at −30°C gets 30 × 2 × 1.2 × 3 × 1.5 = 324 days. At the same strength surplus its knowledge multiplier is 1.3. A downed pawn, a pawn outside a platform or an entity with a nonpositive base interval cannot participate. These are source rules for mean escape and knowledge multipliers, not observed timings.

**Sources**  
ContainmentUtility.GetEscapeIntervalMultiplier / TryGetColdContainmentBonus and StatWorker_ContainmentStrength  
ContainmentUtility.GetEscapeIntervalMultiplier / TryGetColdContainmentBonus, CompHoldingPlatformTarget.CaptivityTick / ContainmentUtility.InitiateEscapeMtbDays / CompStudiable.AdjustedAnomalyKnowledge / CompActivity.ActivityResearchFactor / ActivitySuppressionUtility.CanBeSuppressed / JobDriver_ActivitySuppression.TrySuppress, ContainmentUtility.InitiateEscapeMtbDays / CanParticipateInEscape / GetStudyKnowledgeAmountMultiplier

**Resolved** · Traced

## 32.04

- [ ] **Run each entity’s reveal, attack, containment and countermeasure**

The roster includes specialized job givers for sightstealer targeting, metalhorror fighting and unnatural-corpse approach. Shared containment eligibility applies after capture. Species behavior uses additional state and jobs.

Sightstealers and metalhorrors resolve combat targets in different job givers. The unnatural corpse has an attack job giver of its own, so object tracking can lead directly into a pursuit without the shared containment selector deciding its target. A non-shambler Sightstealer gets HoraxianInvisibility. While spawned it checks detection every seven staggered ticks after the reveal timeout and can become invisible again after 1,200 ticks. A Revenant uses a different visibility and attack state machine. Damage during its attack records an interruption flag, and a forced visibility event has a 2,400-tick notification interval. A captured entity uses generic holding conditions, but escape can set a Revenant-specific escape state and force visibility. A Devourer places the victim in its internal holder and starts DevourerDigest. Downing or killing the Devourer aborts digestion, applies acid damage scaled by elapsed digestion time and tries to drop the victim nearby. Full digestion applies a separate complete-damage amount. An escape from an Abductor obelisk can instead involve a 90×90 labyrinth map. Destroying the obelisk only removes that map immediately if no colonist or colony slave remains there. The companion index covers all 27 installed codex entries and separates linked discovery incidents from provocation incidents. Dreadmeld damage can spawn one to three Fingerspikes on the first hit and rolls reinforcements when cumulative damage crosses a 200-damage bucket. Its death starts pit collapse. Devourer death interrupts digestion and drops a victim with elapsed-time acid damage. A damaged Noctolith can spawn a defense wave at its sampled threshold. Destroying all registered Noctoliths ends that quest. The three obelisk identities map to mutation, duplication and labyrinth abduction rather than one universal effect. The linked entity guide also traces fleshbeast splitting, nucleus conversion, ghoul hunger and revival, gorehulk targeting, sphere attacks, blood rain, tree feeding and escape from the warped obelisk. The interior obelisk starts evacuation. Breaking the exterior alone does not return abductees.

**Sources**  
JobGiver_SightstealerAttack.FindPawnTarget, JobGiver_MetalhorrorFight.FindAttackTarget, JobGiver_UnnaturalCorpseAttack and ContainmentUtility  
JobGiver_SightstealerAttack.FindPawnTarget / JobGiver_MetalhorrorFight.FindAttackTarget / JobGiver_UnnaturalCorpseAttack, CompSightstealer.CompTick / CompRevenant.PostPostApplyDamage / Notify_ForcedVisible / CompHoldingPlatformTarget.Escape, CompDevourer.StartDigesting, Notify_Downed, Notify_Killed, AbortDigestion, CompleteDigestion, CompObelisk_Abductor.GenerateLabyrinth, PostDestroy, monster-index.csv / EntityCodexEntryDef.ResolveReferences / CompDreadmeld.PostPostApplyDamage / Notify_Killed / CompDevourer.AbortDigestion / QuestPart_Noctoliths.Notify_QuestSignalReceived / CompObelisk classes, monster-index.csv, LabyrinthMapComponent.TeleportPawnsClosing, CompObelisk_Labyrinth.OnInteracted

**Still open**  
Code and definitions cover the 27 codex entries. Actual encounter outcomes for each variant, including escape and countermeasure success, remain unobserved.

## 32.05

- [x] **Follow infections, hidden entities and detection**

Metalhorror infection adds an implant hediff after eligibility checks. Detection and emergence have separate methods and state. Retained world/map-transition logic explicitly checks infected pawns leaving a map.

Map exit explicitly intercepts a spawned infected pawn marked Released by its guest tracker. That combination attempts emergence and returns false. A normal departure without the Released flag passes this particular exit gate. Random emergence has a separate 300-tick hash gate. The implant can try transmission to the other occupants of the host's current bed and leaves gray flesh tagged with its biosignature. Co-occupants pass normal infection checks. Surgical inspection yields nothing until that biosignature analysis is satisfied. An infected surgeon then lies and yields nothing, while a clean surgeon triggers emergence. Emergence creates a Metalhorror in a nearby room cell or at the host position, assigns age-linked life stage, removes the implant and stuns the emergent pawn for 60 ticks. A spawned infected released prisoner trying to exit is intercepted independently of physical inspection. A first Metalhorror emergence scans the map’s living pawns and corpses for implants with the same biosignature. Other matching hosts queue sympathetic emergence after 60–600 ticks. Different biosignatures do not match this wave. Inspection detection can expose an implant without triggering emergence when the implant did not notice. Passive bed transmission and filth evidence use different gates from this collective emergence. In the installed game a new implant normally requires an uninfected non-baby humanlike. The initial event samples historical pathways weighted by age, while the creep joiner downside installs a seed directly. After infection, the host tries the bed-sharing route, a contaminated meal can result from a 4% production roll with an infected cook, hand feeding can transmit on a 30% roll and a completed operation can transmit on a 50% roll. An infected Unnatural Healing user tries direct implant transmission. The meal component carries source markers on stack merges, moves one marker during splitting, and consumes one on eating before trying to infect the eater. Gray flesh preserves a biosignature. Inspection requires a satisfied analysis of that signature and an uninfected surgeon. Emergence can trigger same-signature infections among present humans and corpses on the same map. The natural emergence check is separate and uses the infection fraction among eligible player or player-hosted humanlikes across loaded maps, caravans and transports. The common gate requires Anomaly, a humanlike non-baby pawn without an existing implant, and a biosignature that has not already emerged. The medical bill completion branch has a 50% roll for an infected operator. The patient feeding branch uses 30%. The food component uses a 4% roll when an infected cook produces the recipe, storing an infector for ingestion. Other calls include unnatural healing, the creepjoiner downside and an implantation incident weighted by pathway age. These are separate game event gates.

**Sources**  
MetalhorrorUtility.CanBeInfected / Infect / Detect / ShouldRandomEmerge / TryPawnExitMap  
MetalhorrorUtility.TryPawnExitMap / ShouldRandomEmerge / Infect, Hediff_MetalhorrorImplant.PostTickInterval / DoPassiveTransmission / TryPlaceFilth / HediffComp_SurgeryInspectableMetalhorror.DoSurgicalInspection / MetalhorrorUtility.SpawnMetalhorror / TryPawnExitMap, Hediff_MetalhorrorImplant.Emerge, TryTriggerSympatheticEmergence, Detect, DoPassiveTransmission, TryPlaceFilth, MetalhorrorUtility.CanBeInfected / IncidentWorker_MetalhorrorImplantation.TryExecuteWorker / CreepJoinerWorker_MetalhorrorDownside.OnCreated / Hediff_MetalhorrorImplant.DoPassiveTransmission / TryTriggerSympatheticEmergence / CompMetalhorrorInfectible.Notify_RecipeProduced / PostSplitOff / PreAbsorbStack / PostIngested / JobDriver_FoodFeedPatient.MakeNewToils / Bill_Medical.Notify_IterationCompleted / CompAbilityEffect_UnnaturalHealing.Apply / HediffComp_SurgeryInspectableMetalhorror.DoSurgicalInspection, MetalhorrorUtility.CanBeInfected, MetalhorrorUtility.Infect, Bill_Medical.Notify_IterationCompleted, JobDriver_FoodFeedPatient.MakeNewToils, CompMetalhorrorInfectible.Notify_RecipeProduced, CompMetalhorrorInfectible.PostIngested, CompAbilityEffect_UnnaturalHealing.Apply, IncidentWorker_MetalhorrorImplantation.TryExecuteWorker

**Resolved** · Traced

## 32.06

- [x] **Test darkness, pit gates, unnatural corpses and other map effects**

Pit gates host their own incident workers and link to pocket-map generation. Unnatural corpse arrival registers a tracker, and study can trigger deactivation on its own path.

The pocket map is retrieved through the portal layer. The pit gate has its own incident issue path, while the unnatural corpse can deactivate from a study-related callback without interacting with that map. Unnatural darkness requires its condition active and map brightness at or below 0.01. For a doorway the adjacent passable non-corner ground-glow cells are averaged. Positive glow prevents the darkness-cell predicate. Ordinary cells test their own glow. A pit gate first tries an incident after its 450-tick opening gate and waits at least 12 days between incidents, then can roll a 2-day mean for another warning with a 1,800–3,600-tick delay. Collapse schedules 25,000–27,500 ticks and notifies the undercave map. Studied corpse deactivation destroys the corpse, yields a Shard, removes CorpseTorment and unregisters the tracker. Unstudied disappearance instead may eject a casket or wait for the spawned corpse to leave view. The undercave exit binds to the entrance at map generation and resolves the destination to that entrance’s surface map and position. When the pit gate’s collapse fires, it applies 99,999 Crush damage to every pawn in the pocket map, explicitly kills survivors of that damage, destroys the pocket map and deconstructs the entrance. Evacuation before that tick is the relevant survival branch.

**Sources**  
PitGate.TryFireIncident, MapPortal.GetOtherMap / GeneratePocketMap and Verse.UnnaturalCorpse.DoStudiedDeactivation  
PitGate.TryFireIncident / MapPortal.GetOtherMap / UnnaturalCorpse.DoStudiedDeactivation, GameCondition_UnnaturalDarkness.UnnaturalDarknessOnMap / UnnaturalDarknessAt / PitGate.Tick / TryFireIncident / BeginCollapsing / UnnaturalCorpse.DoStudiedDeactivation / DoDisappear, PocketMapExit.SpawnSetup, GetOtherMap, GetDestinationLocation, PitGate.Collapse, PocketMapUtility.DestroyPocketMap

**Resolved** · Traced

## 32.07

- [x] **Trace psychic ritual roles, quality, outcomes and failure**

Psychic ritual role assignment validates the pawn against role conditions. On finished jobs the role can reevaluate reachability and conditions, yielding a player-readable failure reason. Each ritual's toil defines its own outcome.

Assigning a role ahead of travel or work does not guarantee completion. When a participant job ends, the role notification can choose a failure reason based on current reachability and eligibility. This state transition occurs before the ritual-specific outcome toil. A role above its minimum can shed one participant only when nonRequiredPawnsMayLeave is enabled. Losing a required role cancels before success. Player cancellation clears its cooldown and sends a reason. A removed map or destroyed target independently cancels. For a variable role, normalized attendance is assigned minus minimum divided by maximum minus minimum, multiplied by rolePowerFactor. Applicable participant stats add their average PsychicRitualQualityOffset, and the result clamps to 0–1. InvokeHorax records this power and consumes the offering before the effect-specific toil. Half power on the player skip-abduction curve gives ten days of coma.

**Sources**  
Verse.AI.Group.PsychicRitualRoleAssignments.TryAssign and PsychicRitualRoleDef.Notify_PawnJobDone  
PsychicRitualRoleAssignments.TryAssign / PsychicRitualRoleDef.Notify_PawnJobDone, PsychicRitual.LeaveOrCancelPsychicRitual / Notify_PawnLost / CancelPsychicRitual / PsychicRitualDef.CalculateMaxPower / CheckPsychicRitualCancelConditions / PsychicRitualToil_InvokeHorax / LordJob_PsychicRitual.Notify_MapRemoved / PsychicRituals.xml

**Resolved** · Traced

## 32.08

- [x] **Follow cultist assaults, abductions and rescues**

Skip abduction has separate psychic ritual outcome handlers for caster-side contexts. The handlers run after the ritual's prerequisites and have their own relocation outcome.

Abduction effects have distinct player and non-player toils. The target must survive the upstream assignment and completion gates to reach the relocation outcome. Removing the target first exercises role failure instead of the relocation result. The hostile ritual selects free colonists and enslaved colonists, removes already shocked pawns, and relocates a random remaining pawn to the ritual cell or near the invoker if the cell is blocked. It applies 30,000 ticks of shock. The player ritual prefers local hostile humanlikes and skips held and subhuman targets. If none qualify it can draw a world faction leader at 8%, try a nonleader with 40% times the candidate count divided by 20 capped at 40%, or generate a hostile pawn. Its shock duration scales with ritual power. A psychic siege selects an AI-castable ritual with minThreatPoints at or below raid points and requires the Horax cult faction. Its SkipAbduction variant has a four-hour outcome and permits extra role members to leave. It relocates a random eligible colony member or slave to the ritual spot and gives 30,000 ticks of psychic shock. Killing or driving off enough required casters before outcome can cancel the ritual. The colony's own abduction ritual is a separate two-hour variant with 60 Bioferrite and a 240-hour cooldown. Cultists assign one invoker and defenders and plan three to five ritual iterations. Between iterations the group defends the ritual cell. The final ritual completion, cancellation or a tracked death can transition to ordinary assault. Skip Abduction itself relocates a free colonist or slave without existing DarkPsychicShock to the ritual spot and adds the 30,000-tick effect. It does not invoke the physical kidnapping driver or directly move the victim off map. Cultist Skip Abduction is an on-map teleport. It selects a spawned colony member or slave without DarkPsychicShock, moves them to the ritual cell or a nearby fallback, and applies 30,000 ticks of shock. Canceling the siege ritual or reaching its final completion can switch the cult lord to AssaultColony. For an eligible shocked pawn left on-map, ordinary Rescue reserves both casualty and bed, and autonomous Rescue rejects enemy proximity within 25 cells. Actual off-map kidnapping is separate: TakeAndExitMap carries the casualty to the edge and Pawn.ExitMap records a carried foreign pawn in the carrier faction's KidnappedPawnsTracker. Core RansomDemand scans that tracker across all factions for player humanlikes without an outstanding letter and requires powered comms. Its 60,000-tick letter consumes launchable silver on acceptance and returns the same pawn by map edge for lower-tech factions or drop pod for higher-tech factions. HoraxCult is Spacer and the worker contains no faction exclusion. This is a conditional generic recovery route for actual kidnapping. The ritual's relocation does not register its target in the tracker.

**Sources**  
Verse.AI.Group.PsychicRitualToil_SkipAbduction.ApplyOutcome and PsychicRitualToil_SkipAbductionPlayer.ApplyOutcome  
PsychicRitualRoleDef.Notify_PawnJobDone / PsychicRitualToil_SkipAbduction.ApplyOutcome / PsychicRitualToil_SkipAbductionPlayer.ApplyOutcome / PsychicRitualToil_SkipAbductionPlayer.ApplyOutcome, IncidentWorker_PsychicRitualSiege.TryExecuteWorker / TryResolveRaidFaction / PsychicRituals.xml / PsychicRitual.Notify_PawnLost, RaidStrategyWorker_PsychicRitualSiege.MakeLordJob, LordJob_PsychicRitualRepeating.CreateGraph, PsychicRitualToil_SkipAbduction.ApplyOutcome, JobDriver_Kidnap.MakeNewToils, PsychicRitualToil_SkipAbduction.ApplyOutcome, LordJob_PsychicRitualRepeating.CreateGraph, HealthAIUtility.CanRescueNow, JobDriver_TakeToBed.TryMakePreToilReservations, JobDriver_TakeAndExitMap.MakeNewToils, Pawn.ExitMap, KidnappedPawnsTracker.Kidnap, IncidentWorker_RansomDemand.CanFireNowSub and RandomKidnappedColonist, ChoiceLetter_RansomDemand.Choices, Factions_Misc.xml

**Resolved** · Traced

## 32.09

- [x] **Exercise monolith progression, finale choices and aftermath**

Manual activation reads the next monolith level's discovery and activation conditions. Activation can generate the finale once applicable. A dedicated finale cleanup handler destroys defined objects and removes defined terrain on its signal.

Monolith activation and finale cleanup execute in different owners. Activation can start the quest. Cleanup waits for the quest signal and acts only on the recorded structures and terrain, so an activation success alone does not remove those objects. The finale graph expects two structures in the first stage, three in the second and gleaming monolith activation in the third. Loss of the monolith map fails the quest. Removing the activator by death or downing interrupts the pocket-map transfer. The void node's postpone option closes only the dialog. Embrace and disrupt both send NodeClosed immediately for surface cleanup and then finish after their configured fade. Embrace marks the monolith Embraced, gives the activator VoidTouched, Inhumanized and four Death Refusal charges. Disrupt marks it Disrupted, collapses the monolith and rehumanizes living affected faction pawns across maps, caravans and transports. Both close the pocket map, queue its pawns to return and show credits. The finale quest is autoaccepted. It registers stages for two structures, three structures, then the gleaming monolith. The NodeClosed signal ends the quest in success and invokes cleanup, whereas removal of the monolith map sends failure. Cleanup destroys selected void structures and masses, removes voidmetal terrain, ends unnatural darkness and kills free entities on that map. It persists both the signal name and map reference.

**Sources**  
Building_VoidMonolith.Activate / CheckAndGenerateQuest and QuestPart_CleanUpVoidAwakening.Notify_QuestSignalReceived  
Building_VoidMonolith.Activate / CheckAndGenerateQuest / QuestPart_CleanUpVoidAwakening.Notify_QuestSignalReceived, QuestNode_Root_VoidAwakening.RunInt / QuestPart_MetalHell.QuestPartTick / CompVoidNode.OpenDialog / CloseNode / CompTick / VoidAwakeningUtility.EmbraceTheVoid / DisruptTheLink / CloseMetalHell, Script_EndGame_VoidAwakening.xml / QuestNode_Root_VoidAwakening.RunInt / QuestPart_CleanUpVoidAwakening.Notify_QuestSignalReceived / ExposeData

**Resolved** · Traced

