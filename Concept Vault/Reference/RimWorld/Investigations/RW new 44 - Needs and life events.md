# Needs and life events

[[RimWorld beyond the checklist]] · [[RimWorld field guide]]

## 44.01

- [x] **How does the Kill Thirst gene refill its need, and can a shooting kill satisfy it?**

The installed gene enables Kill Thirst. A qualifying kill resets its need to full only if the damage record identifies a weapon body-part group, linked hediff, or melee weapon. A plain ranged weapon kill does not satisfy that test. The need is hidden and frozen below age 13, falls by 1/30 per day when active, and its thought worker checks for 0.3 or below.

**What the earlier entry left out**  The gene review follows hemogen and deathrest but omits the separate kill-specific need and its age gate.

Related investigation · [[RW 30 - Biotech families and genes#30.06|30.06 · Follow xenotype-specific needs and abilities]]

**Code and definitions**  GeneDefs_Misc.xml, Biotech Needs.xml, Need_KillThirst.Notify_KilledPawn, Need_KillThirst.NeedInterval, ThoughtWorker_KillThirst.CurrentStateInternal

Search local code index · [Need_KillThirst](../Web/index.html#lookup=Need_KillThirst) · [ThoughtWorker_KillThirst](../Web/index.html#lookup=ThoughtWorker_KillThirst)

## 44.02

- [x] **When does the neural-supercharge demand create a thought and when will the pawn use the machine?**

The thought worker waits until Microelectronics is finished, then activates for an eligible pawn who has never received a charge or last used one at least 30,000 ticks ago. Autonomous use requires a charged, allowed, reachable machine and its auto-use setting, then a reservation. AutoUseWithDesire checks the matching precept, and a quest lodger can be barred by the separate guest toggle.

**What the earlier entry left out**  The ideology review names precept checks without distinguishing this demand clock from the machine's use policy.

Related investigation · [[RW 29 - Ideology#29.02|29.02 · Resolve memes, precepts, apparel, food and mood conflicts]]

**Code and definitions**  ThoughtWorker_NeedNeuralSupercharge.ShouldHaveThought, JobGiver_GetNeuralSupercharge.GetPriority, JobGiver_GetNeuralSupercharge.TryGiveJob, CompNeuralSupercharger.CanAutoUse, Precepts_Transhumanism.xml

See also [[RW new 47 - Expansion mechanics#47.04|47.04 · Machine operation]]

Search local code index · [ThoughtWorker_NeedNeuralSupercharge](../Web/index.html#lookup=ThoughtWorker_NeedNeuralSupercharge) · [JobGiver_GetNeuralSupercharge](../Web/index.html#lookup=JobGiver_GetNeuralSupercharge) · [CompNeuralSupercharger](../Web/index.html#lookup=CompNeuralSupercharger)

## 44.03

- [x] **How far can a biosculpter roll back biological age, and how does tuning affect its speed?**

The age cycle removes 3,600,000 biological ticks times the pawn’s adult aging multiplier, floors age at adult minimum, and resets the age-reversal demand. The pod’s base cycle speed multiplies cleanliness by its biotuned speed factor. The installed pod applies a 1.25 tuning factor. The age assignment uses biological ticks and leaves the birth date alone.

**What the earlier entry left out**  The age and chronic illness review covers natural aging and prosthetics but leaves the active age-reversal device and its pawn-specific tuning out.

Related investigation · [[RW 10 - Injury and medicine#10.08|10.08 · Trace chronic conditions, aging, scars and prosthetic tradeoffs]]

**Code and definitions**  CompBiosculpterPod_AgeReversalCycle.CycleCompleted, CompBiosculpterPod.CycleSpeedFactorNoPawn, CompBiosculpterPod.BiotunedSpeedFactor, Buildings_Ideo.xml

See also [[RW new 47 - Expansion mechanics#47.03|47.03 · Machine operation]]

Search local code index · [CompBiosculpterPod_AgeReversalCycle](../Web/index.html#lookup=CompBiosculpterPod_AgeReversalCycle) · [CompBiosculpterPod](../Web/index.html#lookup=CompBiosculpterPod)

## 44.04

- [x] **What sickness and capacity effects occur when a pawn exits a cryptosleep casket?**

Casket ejection restores spawn components and adds slime filth. Flesh occupants receive CryptosleepSickness. The definition lasts 8,000–12,000 ticks, multiplies consciousness by 0.8 and movement and manipulation by 0.9, and specifies a 0.125-day vomiting mean interval. Nonflesh occupants skip the hediff branch.

**What the earlier entry left out**  The guide discusses cryptosleep as a storyteller wealth factor but does not trace its direct health effects on exit.

Related investigation · [[RW 10 - Injury and medicine#10.08|10.08 · Trace chronic conditions, aging, scars and prosthetic tradeoffs]]

**Code and definitions**  Building_CryptosleepCasket.EjectContents, Hediffs_Global_Misc.xml

Search local code index · [Building_CryptosleepCasket](../Web/index.html#lookup=Building_CryptosleepCasket)

## 44.05

- [x] **How does low light become a mood penalty, and what prevents it?**

RecentMemoryInterval records the last non-dark glow at the pawn’s cell. The darkness thought needs an awake pawn, more than 240 ticks since that record, a pawn who is not blind, and an ideology that does not prefer darkness. The definition gives −5 mood and nullifies for Night Owl, Undergrounder and the Biotech DarkVision gene.

**What the earlier entry left out**  The comfort and environment review treats room thoughts and light penalties broadly. It omits the cached last-light timer and cross-expansion exemptions.

Related investigation · [[RW 08 - Daily routines#08.06|08.06 · Track comfort, beauty, outdoors and room thoughts]]

**Code and definitions**  PawnRecentMemory.RecentMemoryInterval, PawnRecentMemory.TicksSinceLastLight, ThoughtWorker_Dark.CurrentStateInternal, Thoughts_Situation_General.xml

Search local code index · [PawnRecentMemory](../Web/index.html#lookup=PawnRecentMemory) · [ThoughtWorker_Dark](../Web/index.html#lookup=ThoughtWorker_Dark)

## 44.06

- [x] **What makes clothing tainted, and how does wearing several pieces affect mood?**

On pawn death, an item is flagged WornByCorpse only when its apparel definition cares about corpse wear. The apparel worker counts worn flagged items. One produces −5 mood and two −8 from distinct stages. Five or more share the fifth stage instead of stacking indefinitely. The thought is valid while despawned.

**What the earlier entry left out**  Apparel optimization covers score and ownership filters but does not trace provenance changes on death or the independent wearer's thought calculation.

Related investigation · [[RW 08 - Daily routines#08.08|08.08 · Measure clothing score changes, forced gear and temperature]]

**Code and definitions**  Apparel.Notify_PawnKilled, ThoughtWorker_DeadMansApparel.ApparelCounts, ThoughtWorker_ApparelThought.CurrentStateInternal, Thoughts_Situation_General.xml

Search local code index · [Apparel](../Web/index.html#lookup=Apparel) · [ThoughtWorker_DeadMansApparel](../Web/index.html#lookup=ThoughtWorker_DeadMansApparel) · [ThoughtWorker_ApparelThought](../Web/index.html#lookup=ThoughtWorker_ApparelThought)

## 44.07

- [x] **What makes a pawn a witness to a death, and how is that different from hearing that a colonist died?**

A witness must be awake and sighted. On the map, both pawns must be spawned and within 12 horizontal cells with line of sight. In a caravan, same-caravan membership substitutes for map geometry. Witnesses can receive ally, nonally and family memories depending on the victim, whereas an eligible off-scene colony member can get KnowColonistDied. The ordinary witness pass skips execution-marked damage.

**What the earlier entry left out**  Death relation cleanup is documented. The visibility geometry and memories assigned to bystanders are separate and previously omitted.

Related investigation · [[RW 12 - Mood and relationships#12.04|12.04 · Follow family generation, adoption if present and bereavement]]

**Code and definitions**  ThoughtUtility.Witnessed, PawnDiedOrDownedThoughtsUtility.GetThoughts

Search local code index · [ThoughtUtility](../Web/index.html#lookup=ThoughtUtility) · [PawnDiedOrDownedThoughtsUtility](../Web/index.html#lookup=PawnDiedOrDownedThoughtsUtility)

## 44.08

- [x] **Why can the Authority need appear in the definitions without being added to current Royalty pawns?**

Royalty’s need definition explicitly marks Authority as a dummy for older saves. The ordinary need-admission method immediately rejects defName Authority, so a pawn gaining a title does not acquire this bar from the current need tracker. Reading the old class in isolation would misstate current gameplay.

**What the earlier entry left out**  The title guide describes live room and apparel demands. It does not flag the old Authority class retained for compatibility.

Related investigation · [[RW 28 - Royalty#28.02|28.02 · Test throne, bedroom, apparel and work restrictions]]

**Code and definitions**  Royalty Needs.xml, Pawn_NeedsTracker.ShouldHaveNeed

Search local code index · [Pawn_NeedsTracker](../Web/index.html#lookup=Pawn_NeedsTracker)

