# RimWorld Anomaly entities

[[RimWorld field guide]] · [[RimWorld open questions]]

The 27 codex entries mix creatures, objects and map conditions. A discovery incident can reveal an entry. Provocation is a separate route. Listed holding values come from local XML and may omit inherited values. See the [full index](Web/monster-index.csv) for definitions and research links.

**Basic** · [[RimWorld Anomaly entities#VoidMonolith|VoidMonolith]] · [[RimWorld Anomaly entities#HarbingerTree|HarbingerTree]] · [[RimWorld Anomaly entities#Fleshbeasts|Fleshbeasts]] · [[RimWorld Anomaly entities#Sightstealer|Sightstealer]] · [[RimWorld Anomaly entities#Shambler|Shambler]] · [[RimWorld Anomaly entities#Ghoul|Ghoul]] · [[RimWorld Anomaly entities#Gorehulk|Gorehulk]] · [[RimWorld Anomaly entities#Deathpall|Deathpall]]

**Advanced** · [[RimWorld Anomaly entities#PitGate|PitGate]] · [[RimWorld Anomaly entities#Dreadmeld|Dreadmeld]] · [[RimWorld Anomaly entities#FleshmassHeart|FleshmassHeart]] · [[RimWorld Anomaly entities#FleshmassNucleus|FleshmassNucleus]] · [[RimWorld Anomaly entities#Chimera|Chimera]] · [[RimWorld Anomaly entities#Devourer|Devourer]] · [[RimWorld Anomaly entities#Noctolith|Noctolith]] · [[RimWorld Anomaly entities#Noctol|Noctol]] · [[RimWorld Anomaly entities#Revenant|Revenant]] · [[RimWorld Anomaly entities#Metalhorror|Metalhorror]] · [[RimWorld Anomaly entities#Nociosphere|Nociosphere]] · [[RimWorld Anomaly entities#BloodRain|BloodRain]] · [[RimWorld Anomaly entities#TwistedObelisk|TwistedObelisk]] · [[RimWorld Anomaly entities#CorruptedObelisk|CorruptedObelisk]] · [[RimWorld Anomaly entities#WarpedObelisk|WarpedObelisk]] · [[RimWorld Anomaly entities#GoldenCube|GoldenCube]] · [[RimWorld Anomaly entities#UnnaturalCorpse|UnnaturalCorpse]]

**Ultimate** · [[RimWorld Anomaly entities#VoidStructure|VoidStructure]] · [[RimWorld Anomaly entities#VoidNode|VoidNode]]

## VoidMonolith

Basic · Starts discovered

Starts discovered in the codex, except visibility rules hide it in Ambient Horror. Activation may open the linked finale quest and increases monolith level.

Discoveries and active-condition restrictions are checked before progression.

- **Local XML**  VoidMonolith: knowledgeCategory=Basic
- **Evidence**  Building_VoidMonolith.CanActivate / Activate / CheckAndGenerateQuest

## HarbingerTree

Basic · Spawn (enum default)

Spawned consumables outside building-backed storage are checked every 250 ticks. A qualifying item in root range feeds after 5,000 eligible ticks, sharing nutrition equally among nearby trees. Corpse feeding excludes non-flesh bodies and takes an eligible outside part until the remaining core path. Item stacks can lose 4–12 units per feed, capped by stack size. Root range is 3.9 cells at 15% growth and 5.9 at 85%. At a sampled 65–95 accumulated nutrition, the tree spends its budget and tries to sprout another. Codex provocation instead checks for a valid home-map spawn cell, spawns a 15%-grown tree and sends a letter.

Move edible corpses and meat outside root range or put them in building-backed storage to stop feeding. Ground stockpiles remain eligible. Placing food nearby accelerates the tree’s growth and can lead to another tree if a spawn cell exists.

- **Provocation**  HarbingerTreeProvoked
- **Evidence**  CompHarbingerTreeConsumable.CanBeConsumed, ConsumedRootsLazy, CompTickRare, GetNutritionFromCorpse, GetNutritionFromItemStack, HarbingerTree.AddNutrition, SpawnNewTree, IncidentWorker_HarbingerTreeProvoked.CanFireNowSub, TryExecuteWorker

## Fleshbeasts

Basic · Spawn (enum default)

On death, a Bulbfreak spawns four independently chosen Toughspikes or Trispikes. Each Trispike spawns three Fingerspikes on its own death. Toughspikes and Fingerspikes have no divide action. The worker removes the original corpse, assigns offspring to the previous lord when available, and attempts nearby jumps of up to five cells.

Expect a second wave after killing a Trispike and potentially four such splits from one Bulbfreak. The offspring initially spawn at the corpse cell and can spread to nearby standable cells in line of sight.

- **Provocation**  FleshbeastAttack
- **Research**  SummonFleshbeastsPlayer
- **Local XML**  Fingerspike: MinimumContainmentStrength=20, knowledgeCategory=Basic, requiresHoldingPlatform=true / Trispike: MinimumContainmentStrength=40, knowledgeCategory=Basic, requiresHoldingPlatform=true / Toughspike: MinimumContainmentStrength=50, knowledgeCategory=Basic, requiresHoldingPlatform=true / Bulbfreak: MinimumContainmentStrength=75, knowledgeCategory=Advanced, requiresHoldingPlatform=true
- **Evidence**  Races_Fleshbeasts.xml, DeathActionWorker_Divide.PawnDied, DeathActionWorker_Divide.SpawnPawn, FleshbeastUtility.SpawnPawnAsFlyer

## Sightstealer

Basic · BecameVisible

The creature reevaluates detection on a seven-tick hash and can turn invisible again after the 1,200-tick recent detection interval.

Visibility triggers discovery. Finding it opens the ProximityDetector research entry.

- **Provocation**  SightstealerArrival
- **Research**  ProximityDetector
- **Local XML**  Sightstealer: MinimumContainmentStrength=30, baseEscapeIntervalMtbDays=60, knowledgeCategory=Basic, requiresHoldingPlatform=true
- **Evidence**  CompSightstealer.CompTick / EntityCodexEntryDefs.xml

## Shambler

Basic · Special hook or not linked in XML

Shambler fight and swarm handlers combine local attack choice with group duties. The expiration comp uses a death effect outside containment.

A holding platform pauses expiration. Removing the expiry hediff can immediately kill an active shambler.

- **Provocation**  ShamblerSwarmAnimals, SmallShamblerSwarm, ShamblerSwarm, ShamblerAssault
- **Research**  SummonShamblers
- **Evidence**  HediffComp_DisappearsAndKills_Shambler.Paused / CompPostPostRemoved / JobGiver_ShamblerFight

## Ghoul

Basic · Special hook or not linked in XML

Strict carnivore diet accepts meat and corpses. At zero food the hunger giver adds 0.0009 severity per check, otherwise removes 0.024. At severity 0.5 and 0.8 the betrayal check uses mean intervals of eight and two hours respectively. A successful check changes a colony subhuman's faction to Entities.

Keep eligible food reachable. Ghoul Resurrection Serum targets a flesh Ghoul corpse. Its job revives without ordinary serum side effects, applies a 10,000–15,000 tick coma and consumes one dose.

- **Provocation**  GhoulAttack
- **Research**  GhoulInfusion, GhoulEnhancements, GhoulResurrection
- **Evidence**  Mutants.xml, Hediffs_Mutants.xml, HediffGiver_MeatHunger.OnIntervalPassed, Hediff_MeatHunger.TickInterval, Items_Resource_Manufactured.xml, JobDriver_Resurrect

## Gorehulk

Basic · Spawn (enum default)

Assault and free AI prioritize retreat at sampled 2.9–7.9 cells, then close melee response within 2.9 cells, then spine pursuit. Acquisition and retention radii are 65 and 72 cells, but the spine casts at 17.9 cells with a 130-tick cooldown. Nonpawn targets also need line of sight to acquire. The job may keep seeking a position when immediate casting is unavailable.

Distance alone does not end pursuit. Walls can block acquisition and casting. The assault duty can fall back to nearby or distant structure attacks, including its inert-building fallback; the free tree instead falls through to wandering.

- **Provocation**  GorehulkAssault
- **Research**  BlissLobotomy
- **Local XML**  Gorehulk: MinimumContainmentStrength=60, baseEscapeIntervalMtbDays=60, knowledgeCategory=Basic, requiresHoldingPlatform=true
- **Evidence**  Gorehulk.xml, Duties_Misc.xml, Abilities.xml, LordToil_GorehulkAssault.UpdateAllDuties, JobGiver_AIFightEnemy.FindAttackTarget, JobGiver_AIAbilityFight.TryGiveJob and TryFindShootingPosition

## Deathpall

Basic · Linked incident

This condition looks for eligible corpses at least 15,000 ticks old. On the reschedule it revisits the map after a 600–1,800-tick delay and only tests on 60-tick boundaries.

The reanimation path requires a corpse from the map lister and MutantUtility.CanResurrectAsShambler.

- **Discovery incidents**  DeathPall
- **Provocation**  DeathPall
- **Research**  DeadlifeDust
- **Evidence**  GameCondition_DeathPall.GameConditionTick / ResurrectPawn

## PitGate

Advanced · Spawn (enum default)

Its first incident waits 450 ticks after opening. Later checks use a twelve-day minimum since last incident and a two-day mean between eligible attempts.

Pocket map collapse warns the undercave manager before the gate collapses.

- **Provocation**  PitGate
- **Evidence**  PitGate.Tick / TryFireIncident / BeginCollapsing

## Dreadmeld

Advanced · Unfog

First damage spawns one to three Fingerspikes. Crossing a cumulative 200-damage boundary rolls another fleshbeast group. Its death definition forces one Toughspike, one Trispike and one Bulbfreak through the ordinary divide worker, separate from the fleshbeasts released during earlier damage.

Expect the three offspring even after the parent dies, with subsequent Trispike or Bulbfreak splits. Pit collapse after an undercave Dreadmeld dies is a separate callback.

- **Provocation**  PitGate
- **Research**  SummonPitGate
- **Evidence**  Races_Fleshbeasts.xml, DeathActionWorker_Divide.PawnDied, CompDreadmeld.PostPostApplyDamage, CompDreadmeld.Notify_Killed

## FleshmassHeart

Advanced · Spawn (enum default)

The heart periodically grows its structures and can spawn fleshbeasts at 60–240-tick intervals while it has spawn points left.

Spawning spends points. Growth can add nerve bundles and spitter structures.

- **Provocation**  FleshmassHeart
- **Evidence**  CompFleshmassHeart.CompTick / TrySpawnSpecialMass / SpawnFleshBeast

## FleshmassNucleus

Advanced · Spawn (enum default)

At activity 1 the normal transition checks support for the heart's 2-by-2 footprint. Activation destroys the nucleus and spawns a hostile Fleshmass Heart at its held position with half the map's current threat points. Meat creation uses a separate roll. Downing kills the nucleus without calling the activation callback.

A sealed room removes its outside-activity contribution of 0.05 per day. Psychic suppression zeroes the normal activity gain while effective. Roof collapse can move the nucleus and add 0.4 activity, so a blocked footprint alone is temporary protection if the pawn moves.

- **Provocation**  FleshmassHeart
- **Research**  MutationWeaponry
- **Local XML**  FleshmassNucleus: knowledgeCategory=Advanced, requiresHoldingPlatform=true
- **Evidence**  Races_Entities_Misc.xml, CompActivity.SetActivity, CompFleshmassNucleus.CanActivate, CompFleshmassNucleus.OnActivityActivated, CompFleshmassNucleus.Notify_Downed, CompFleshmassNucleus.Notify_OnBeforeRoofCollapse, PawnActivityWorker.GetChangeRatePerDay

## Chimera

Advanced · Spawn (enum default)

The lord can move from stalking to attacking. The rage-speed hediff has its own health-based lifecycle.

Downing removes RageSpeed. Recovery to the configured threshold clears it as well.

- **Provocation**  ChimeraAssault
- **Research**  JuggernautSerum
- **Local XML**  Chimera: MinimumContainmentStrength=70, baseEscapeIntervalMtbDays=60, knowledgeCategory=Advanced, requiresHoldingPlatform=true
- **Evidence**  CompChimera.Notify_Downed / CompTickRare / LordToil_ChimeraStalk

## Devourer

Advanced · Spawn (enum default)

Its victim is held by the digestion component. Finishing digestion can complete it or abort if the job ends before the required digestion ticks.

Death aborts digestion and drops the victim. The time-dependent acid damage can still apply on rescue.

- **Provocation**  DevourerAssault, DevourerWaterAssault
- **Local XML**  Devourer: MinimumContainmentStrength=90, baseEscapeIntervalMtbDays=60, knowledgeCategory=Advanced, requiresHoldingPlatform=true
- **Evidence**  CompDevourer.Notify_Killed / DigestJobFinished / AbortDigestion

## Noctolith

Advanced · Spawn (enum default)

The tracker checks sampled health thresholds and can spawn Noctols once per recorded damaged object, for up to three triggering structures.

Removing every tracked Noctolith ends the quest successfully.

- **Provocation**  UnnaturalDarkness
- **Evidence**  QuestPart_Noctoliths.Notify_QuestSignalReceived / SpawnNoctols

## Noctol

Advanced · Spawn (enum default)

On a staggered 60-tick interval LightExposure rises 0.4 in non-dark cells and falls 0.25 in darkness. Its eye brightness tracks one minus exposure when the pawn is not downed.

Lighting changes the exposure hediff and eye brightness. The platform values are separate.

- **Provocation**  UnnaturalDarkness
- **Local XML**  Noctol: MinimumContainmentStrength=60, baseEscapeIntervalMtbDays=50, knowledgeCategory=Advanced, requiresHoldingPlatform=true
- **Evidence**  Hediff_LightExposure.TickInterval / CompNoctolEyes.EyeBrightness

## Revenant

Advanced · BecameVisible

Visibility, attack and escape are different states. Damage during its attack sets an interruption flag.

A forced visibility event produces a warning at a rate limited by 2,400 ticks. Holding escape can re-enter a Revenant-specific escape state.

- **Provocation**  Revenant
- **Research**  RevenantInvisibility, Brainwipe
- **Local XML**  Revenant: MinimumContainmentStrength=80, baseEscapeIntervalMtbDays=45, knowledgeCategory=Advanced, requiresHoldingPlatform=true
- **Evidence**  CompRevenant.PostPostApplyDamage / Notify_ForcedVisible / CompHoldingPlatformTarget.Escape

## Metalhorror

Advanced · Spawn (enum default)

Its implant can transmit via co-sleeping, contaminated cooked meals, hand feeding, operations or unnatural healing. Initial infection can originate from an incident or creep joiner.

Surgical analysis must match the biosignature, and an infected surgeon conceals it. See the separate 32.05 trace.

- **Provocation**  CreepJoinerJoin_Metalhorror
- **Research**  MetalbloodSerum
- **Local XML**  Metalhorror: MinimumContainmentStrength=110, baseEscapeIntervalMtbDays=60, knowledgeCategory=Advanced, requiresHoldingPlatform=true
- **Evidence**  MetalhorrorUtility / Hediff_MetalhorrorImplant / HediffComp_SurgeryInspectableMetalhorror.DoSurgicalInspection

## Nociosphere

Advanced · Spawn (enum default)

Dormant PainField has radius 5.9. Onslaught expands it to the larger map dimension, with no line-of-sight or faction test. It refreshes the hediff on living non-mech pawns and carried pawns in range, excluding itself. Active pain starts from a minimum input of 0.15 before activity and target sensitivity scale it. Direct attacks instead choose a random visible non-downed pawn other than a Nociosphere within 24.9 cells, regardless of faction, with visible artificial turrets as fallback. Heatspikes fires 12 bolts at six-tick spacing. AgonyPulse adds a resistible pain hediff in radius 2.9. FleshmelterBolt deals 150 base damage in radius 2.49 with a 75% fire chance. Autonomous skips seek hostile standing targets beyond six cells and use a clear destination within 19.9 cells, or a random nearby cell.

Study progress two on a holding platform enables manual sending to an unfogged selected cell. Moving friendly pawns away removes nearby direct targets but may leave them inside the expanded PainField. Onslaught lasts 90–120 game seconds, with a minimum of 1,800 ticks before an early stop. Uncommanded attacks may stop sooner on the colonist casualty threshold. A stable sphere then tries to return near its origin and starts a 120,000-tick cooldown. Full instability blocks suppression and leads to departure after the attack. Downing triggers death and a radius-4.9 explosion that excludes its generated leavings.

- **Provocation**  Nociosphere
- **Research**  InsanityWeaponry
- **Local XML**  Nociosphere: knowledgeCategory=Advanced, requiresHoldingPlatform=true
- **Evidence**  CompNociosphere.CanSend / TargetLocation / OnInteracted / OnActivityActivated / ShouldGoPassive / OnPassive / CanBeSuppressed / Notify_Downed / Notify_Killed, NociosphereUtility.FindTarget / CheckForTargets, JobGiver_NociosphereFight.TryGiveJob / GetRandomPossibleAbility, JobGiver_NociosphereSkip.TryGiveJob / IsValidTeleportCell, JobDriver_NociosphereDepart.MakeNewToils, CompCauseHediff_AoE.IsPawnAffected / CompTick, Hediff_PainField.CalculateSeverity, CompAbilityEffect_GiveHediffPsychic.TryResist, Abilities.xml, Races_Entities_Misc.xml

## BloodRain

Advanced · Linked incident

After the condition passes 2,000 ticks, exposed humanlikes and animals can gain Blood Rage. Exposure requires an unroofed spawned pawn, excludes flyers in transit and is suspended if another condition hides Blood Rain. Dryads do not acquire it. Severity starts at 0.001, changes stages at 0.05, 0.4, 0.6, 0.8 and 1, and attempts Berserk Short in humanlikes or Manhunter Blood Rain in animals at 1. Gain is 0.000088 per tick scaled by psychic sensitivity and a random humanlike factor of 0.75–1.25 or animal factor of 0.1–0.8. Kind and Wimp each halve humanlike gain.

Roofed shelter stops exposure. Outside exposure, severity falls by 0.000132 per tick. The interval checks the threshold before applying that tick’s recovery.

- **Discovery incidents**  BloodRain
- **Provocation**  BloodRain
- **Research**  BloodRain, NeurosisPulse
- **Evidence**  BloodRainUtility.ExposedToBloodRain, BloodRainTick, TryTriggerBerserkShort, Hediff_BloodRage.PostAdd, TickInterval, Hediffs_Global_Misc.xml BloodRage

## TwistedObelisk

Advanced · Spawn (enum default)

A player-triggered mutation rolls among four body changes. Automatic effects may instead transform an animal or tree.

Activity suppression and study-based deactivation operate separately from manually triggering it.

- **Provocation**  WarpedObelisk_Mutator
- **Evidence**  CompObelisk_Mutator.TriggerInteractionEffect / CompObelisk.StudyFinished / ActivitySuppressionUtility.CanBeSuppressed

## CorruptedObelisk

Advanced · Spawn (enum default)

The Duplicator searches for a valid spawn cell within sixteen tiles and attempts a pawn duplicate. An entity-faction copy joins its lord.

A failed player-triggered duplicate resets the trigger cooldown in its failure branch.

- **Provocation**  WarpedObelisk_Duplicator
- **Evidence**  CompObelisk_Duplicator.TriggerInteractionEffect

## WarpedObelisk

Advanced · Spawn (enum default)

Triggered interaction can abduct a pawn into a 90 × 90 pocket labyrinth after a 240-tick warmup, or immediately if that labyrinth already exists. Activation can queue colonists and other pawns for mass abduction.

Open jammed doors to reveal corridors and find the interior obelisk. Interacting with it starts closure. After each 6–60 tick delay, it attempts a safe cell on the source map, the exterior obelisk's map or a player home. It sends pawns out before loose items, then destroys the pocket map and any still-spawned exterior obelisk. Destroying the exterior alone does not evacuate trapped colonists.

- **Provocation**  WarpedObelisk_Abductor
- **Evidence**  CompObelisk_Abductor.TriggerInteractionEffect, CompObelisk_Abductor.GenerateLabyrinth, CompObelisk_Abductor.PostDestroy, CompLabyrinthDoor.OnInteracted, CompObelisk_Labyrinth.OnInteracted, LabyrinthMapComponent.TeleportPawnsClosing, Buildings_Obelisks.xml, LabyrinthMapGenerator.xml

## GoldenCube

Advanced · Spawn (enum default)

A 2,500-tick hash check may give CubeInterest to an eligible pawn. While an existing pawn has interest the check uses a twelve-day mean event.

The deactivation interaction requires finished study. Killing the item and the studied deactivation command are separate hooks.

- **Provocation**  GoldenCubeArrival
- **Research**  PleasurePulse
- **Local XML**  GoldenCube: knowledgeCategory=Advanced
- **Evidence**  CompGoldenCube.CompTickInterval / Deactivatable / Notify_Killed

## UnnaturalCorpse

Advanced · Special hook or not linked in XML

RegisterUnnaturalCorpse discovers the entry. The corpse can disappear while outside view or leave a container by a different route.

Studied deactivation gives a Shard, removes CorpseTorment and unregisters the tracker.

- **Provocation**  UnnaturalCorpseArrival
- **Research**  DeathRefusal
- **Evidence**  GameComponent_Anomaly.RegisterUnnaturalCorpse / UnnaturalCorpse.DoStudiedDeactivation / DoDisappear

## VoidStructure

Ultimate · Spawn (enum default)

The finale schedules waves and structure placement across stages with two initial structures and three in the next stage.

The structure objective and cleanup use distinct activation and destruction signals.

- **Evidence**  QuestNode_Root_VoidAwakening.RunInt / SpawnStructures

## VoidNode

Ultimate · Spawn (enum default)

Postpone dismisses the choice dialog. Embrace and disrupt both issue NodeClosed and use different close timers and aftermath routines.

The two outcomes are mapped separately in the finale entry. Neither requires an ordinary holding-platform job.

- **Evidence**  CompVoidNode.OpenDialog / CloseNode / CompTick / VoidAwakeningUtility.EmbraceTheVoid / DisruptTheLink

