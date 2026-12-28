# Injury and medicine

<!-- chains start -->
**Follow the simulation**

- [[RW 50 - Inventory and supplies#50.01|50.01 · How does changing medical stock affect the pawn’s next pickup?]]
- [[RW 50 - Inventory and supplies#50.06|50.06 · How does a doctor take medicine from stock or a carrier, and when is it actually spent?]]
- [[RW 54 - Expansion interactions#54.07|54.07 · Can an Anomaly ghoul get Odyssey's blood warmer?]]
- [[RW 56 - Care and relationships#56.05|56.05 · Can a rescue quest count its pickup before the patient reaches bed?]]
- [[RW 56 - Care and relationships#56.09|56.09 · Which parts of a surgery are committed if the bill is interrupted after anesthesia?]]
- [[RW 62 - Combat orders#62.06|62.06 · How does a drafted field-tend order pick medicine and keep a patient still?]]
- [[RW 62 - Combat orders#62.08|62.08 · Why can Capture be unavailable while Rescue is possible for the same downed pawn?]]
- [[RW 68 - Character and health controls#68.03|68.03 · What happens when a downed patient's medicine category or a doctor's self-tend checkbox changes mid-job?]]
- [[RW 78 - Genetics and appearance#78.10|78.10 · Can a hidden condition progress before it appears and when will doctors consider it?]]
- [[RW 82 - Targeting and injury#82.05|82.05 · How do actual target, intended target and shooter guilt survive a bullet interception?]]
- [[RW 82 - Targeting and injury#82.06|82.06 · How can one DamageInfo packet create multiple injury attempts?]]
- [[RW 83 - Transfer and ownership rules#83.01|83.01 · Why can normal sarcophagus hauling register a burial without granting the first-burial memory?]]
- [[RW 83 - Transfer and ownership rules#83.02|83.02 · When does the drafted corpse menu offer burial even though the corpse is already stored?]]
- [[RW 83 - Transfer and ownership rules#83.03|83.03 · How does a drafted corpse-display order pick a cage and produce blood and visual feedback on delivery?]]
- [[RW 83 - Transfer and ownership rules#83.05|83.05 · What happens to a whole food unit that contains more nutrition than a biosculpter pod still needs?]]
- [[RW 91 - Hostility and targeting#91.06|91.06 · Why can a single damage definition remove different HP from a wall, door, plant and corpse?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 44 - Needs and life events#44.03|44.03 · How far can a biosculpter roll back biological age, and how does tuning affect its speed?]]
- [[RW new 44 - Needs and life events#44.04|44.04 · What sickness and capacity effects occur when a pawn exits a cryptosleep casket?]]
- [[RW new 47 - Expansion mechanics#47.03|47.03 · When does a biosculpter consume ingredients and eject its occupant after a power cut?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - medicine|Related chapter]] · 9 of 9 resolved

## 10.01

- [x] **Follow damage through clothing, armor, body parts and organs**

The injury worker resolves a hit part and checks applicable apparel against armor penetration before innate armor. The surviving damage and possibly changed damage category determine the injury.

The incoming worker exits for nonpositive damage. ApplyAllDamage uses a bounded loop. It tries one portion first, then up to 25 more while damage remains, subtracting the cumulative reported damage on each pass. Otherwise AllowDamagePropagation and an amount at or above the fragmentation threshold enable an evenly divided series of attempts. The fallback is one direct attempt. The selected body part controls which worn apparel receives the attack. The game iterates covering layers in reverse apparel-list order, then applies innate armor. A layer with 0.60 effective armor after penetration deflects below 0.30, halves from 0.30 up to 0.60 and otherwise passes full damage. Sharp can become blunt before the next layer. Damage flagged to propagate all layers can affect ancestors of an internal hit.

**Sources**  
DamageWorker_AddInjury.ApplyDamageToPart · ArmorUtility.GetPostArmorDamage / ApplyArmor  
DamageWorker_AddInjury.Apply, ArmorUtility.GetPostArmorDamage, DamageWorker_AddInjury.ApplyDamageToPart, ArmorUtility.GetPostArmorDamage, ApplyArmor, DamageWorker_AddInjury

**Resolved** · Traced

## 10.02

- [x] **Measure overflow, missing limbs and permanent wounds**

Special effects check propagation and can add multiple injuries. Small-pawn parent propagation has a health scale ceiling of 0.5001 and a damage floor of 10. Permanent injury uses a separate component and part-specific chance factor.

Permanence is screened out on a directly added part or ancestor and under the wound-preventing gene. The eligible initial chance starts at 0.02 multiplied by the part and comp factors. A successful permanence roll on a delicate part applies immediately. On other eligible parts, the roll sets a threshold chosen from 1 to half the severity. A later heal crossing that threshold restores severity to the threshold and sets permanence. An injury is compared with the selected part's remaining health before finalization. Propagation is a damage-def and damage-info decision rather than one universal rule. Small pawns can receive an extra parent hit when propagation is allowed, the hit is at least 10, health scale is at most 0.5001 and the parent is viable. Permanent injury uses a specific component, and natural scarring is suppressed for a directly added part or a protected gene. For a non-core outside part, damage equal to or greater than remaining health enters an overkill preservation check. The input is excess damage divided by maximum part health. A failing destruction roll reduces the injury to remaining part health minus one. If a non-core part reaches zero health after adding a hediff, the health set can add MissingBodyPart. Small pawns at health scale no greater than 0.5001 have a separate parent-propagation path for damage of at least 10, provided the parent remains healthy and exposed. Scar-capable eligible delicate parts may become permanent immediately. Other eligible parts can set a severity threshold where later healing makes the injury permanent.

**Sources**  
DamageWorker_AddInjury.ApplySmallPawnDamagePropagation / FinalizeAndAddInjury · HediffComp_GetsPermanent.CompPostPostAdd  
HediffComp_GetsPermanent.PreFinalizeInjury, DamageWorker_AddInjury.ApplyDamageToPart, HediffComp_GetsPermanent.PreFinalizeInjury and CompPostInjuryHeal, DamageWorker_AddInjury.ApplySmallPawnDamagePropagation, FinalizeAndAddInjury, HediffComp_GetsPermanent.PreFinalizeInjury, DamageWorker_AddInjury.ReduceDamageToPreserveOutsideParts and Apply, HediffSet.AddDirect, HediffComp_GetsPermanent.PreFinalizeInjury and CompPostInjuryHeal

**Resolved** · Traced

## 10.03

- [x] **Compare pain shock, capacity loss, downing and death**

Downing can follow pain shock, loss of ability to stay awake or loss of movement. Death has independent checks for lethal conditions and required capacities.

The required-capacity death path and lethal-total-damage path are both evaluated in ShouldBeDead. A pain-shock exception on pawn kind separately suppresses that cause of downing. A stationary race can satisfy the movement requirement through its doesntMove flag. An always-downed life stage still downs it. Death evaluation honors a prevents-death hediff before testing specific lethal hediffs, required capacities, core efficiency at or below 0.0001 and lethal damage total. Lethal capacities use different flags for flesh and mechanoids.

**Sources**  
Pawn_HealthTracker.ShouldBeDowned / ShouldBeDead  
Pawn_HealthTracker.ShouldBeDead, Pawn_HealthTracker.ShouldBeDowned, Pawn_HealthTracker.InPainShock, Pawn_HealthTracker.ShouldBeDowned, ShouldBeDead and ShouldBeDeadFromRequiredCapacity

**Resolved** · Traced

## 10.04

- [x] **Test blood loss, rescue order and unreachable beds**

Blood loss accumulates separately from part damage. Rescue checks the downed target and the job selects an eligible bed through the carrier's route. Bleeding wounds can cease bleeding with age if untreated or after tending.

Urgent medical rest uses predicted time to fatal blood loss below 45,000 ticks as one gate. When no bed is reachable, a hypothetical 44,000-tick prediction cannot by itself make the rescue carrying job valid. The timer estimates ticks to lethal blood loss from the remaining severity margin divided by the current total bleed rate, times 60,000. At severity 0.4 and bleed rate 1.2 per day it gives 30,000 ticks. The rescue giver separately checks victim eligibility, resolves a bed and verifies a bed reservation. A pawn bleeding faster does not bypass an unreachable or unreservable bed.

**Sources**  
Hediff_Injury.BleedRate / AgeTicksToStopBleeding · WorkGiver_RescueDowned.JobOnThing · RestUtility.FindBedFor  
HealthAIUtility.ShouldSeekMedicalRestUrgent, HealthUtility.TicksUntilDeathDueToBloodLoss, JobDriver_TakeToBed.TryMakePreToilReservations, HealthUtility.TicksUntilDeathDueToBloodLoss, WorkGiver_RescueDowned.HasJobOnThing, JobGiver_RescueNearby.TryGiveJob, RestUtility.FindBedFor

**Resolved** · Traced

## 10.05

- [x] **Trace doctor choice, medicine policy, tending and self-tend**

The tending job uses patient care restrictions to search medicine. The doctor must meet reachability and work checks, while self-tend is controlled separately by player settings.

No medicine uses 0.3 potency and a 0.7 quality cap. Self-tending separately multiplies quality by 0.7 before the final clamp. So medicine availability and caregiver choice affect distinct inputs. Without medicine a hypothetical medical tend quality of 2 gives 0.6 before the bed offset. With no bed offset and self-tend, final quality is 0.42. The medicine-specific or no-medicine quality cap applies last. The highest potency medicine allowed by policy wins among valid inventory or reachable map options. Own inventory wins an equal-potency tie. Only when neither exists does a colonist try suitable medicines carried by reachable colony animals. NoMeds falls through to tending without medicine if the job is otherwise eligible.

**Sources**  
WorkGiver_Tend · HealthAIUtility.FindBestMedicine · TendUtility.DoTend · Pawn_PlayerSettings.selfTend  
TendUtility.CalculateBaseTendQuality, HealthAIUtility.ShouldEverReceiveMedicalCareFromPlayer, TendUtility.CalculateBaseTendQuality, WorkGiver_Tend.HasJobOnThing and JobOnThing, HealthAIUtility.FindBestMedicine, TendUtility.CalculateBaseTendQuality

**Resolved** · Traced

## 10.06

- [x] **Measure immunity, infection and disease progression over time**

Base untreated flu severity rises 0.2488/day before immunity and immunity grows 0.2388/day before patient factors. The severity rate switches to −0.4947/day once immune. Tending modifies severity separately.

Immunity history can reduce the infection chance factor from 1 to 0 as recorded immunity reaches 0.6. Full immunity granted by a gene or health condition follows an earlier separate branch. Cut and Gunshot both declare a 0.15 chance to schedule infection. The delayed roll then uses severity, immunity and regeneration gates, and, while tended, room factor times a quality factor interpolating 0.7 to 0.4. For a hypothetical severity-12 player cut, full-quality active tend, neutral room and difficulty, no immunity or regeneration, the two rolls multiply to 0.15 × 0.4 = 0.06 if those conditions hold to the delayed check. WoundInfection advances 0.84/day before immunity and grants 0.6441 immunity/day at neutral factors. A 0.8-quality maintained tend subtracts 0.424/day, leaving 0.416 severity/day before immunity. At full immunity the untreated rate switches to −0.70/day.

**Sources**  
Hediffs_Local_Infections.xml · HediffComp_Immunizable.SeverityChangePerDay · ImmunityRecord.ImmunityChangePerTick  
ImmunityHandler.DiseaseContractChanceFactor, ImmunityHandler.AnyGeneMakesFullyImmuneTo, Hediffs_Local_Injuries.xml, Hediffs_Local_Infections.xml, HediffComp_Infecter.CompPostPostAdd and CheckMakeInfection, HediffComp_Immunizable.SeverityChangePerDay, HediffComp_TendDuration.SeverityChangePerDay

**Resolved** · Traced

## 10.07

- [x] **Compare surgery failure types and implants**

Surgery is an operation recipe. Its outcome roll uses bed or room conditions when applicable, surgeon performance, medicine and the recipe. Failure processing can add injuries rather than applying the intended treatment.

The surgery effect evaluates quality and iterates its ordered outcome definitions. Once a failing outcome is returned, the surgery recipe may add its configured hediff on failure. A surgery computes quality once, runs matching pre-application effects and tries outcome workers in declared order until one applies. The artificial limb installation uses that surgery approval path before restoring the target part, recovering any former part where applicable and applying the added-part hediff. This replaces a part rather than healing every wound on the patient. Base surgery quality multiplies surgeon, bed and room, medicine and recipe components, doubles the value for applicable Inspired Surgery and clamps it to at most 0.98. The outcome list checks success, recipe-specific death, then conditional failures in order. The 0.45 and 0.05 chances are sequential after earlier outcomes fail. Both can assign 65 damage, with one aimed at the operating part and the other unrestricted. The fallback assigns 20 damage to the part. InstallBionicLeg uses the artificial-part recipe path and on success adds the BionicLeg hediff with 1.25 part efficiency.

**Sources**  
Recipe_Surgery.CheckSurgeryFail · SurgeryOutcomeEffectDef.GetOutcome · RecipeDef surgery fields  
SurgeryOutcomeEffectDef.GetQuality and GetOutcome, Recipe_Surgery.CheckSurgeryFail, SurgeryOutcomeEffectDef.GetOutcome, Recipe_Surgery, Recipe_InstallArtificialBodyPart.ApplyOnPawn, SurgeryOutcomeEffectDefs.xml, SurgeryOutcomeEffectDef.GetQuality and GetOutcome, SurgeryOutcome_Death.Apply, SurgeryOutcome_Failure.Apply, Hediffs_BodyParts_Bionic.xml, Recipe_InstallArtificialBodyPart.ApplyOnPawn

**Resolved** · Traced

## 10.08

- [x] **Trace chronic conditions, aging, scars and prosthetic tradeoffs**

Life-stage recalculation and injury permanence operate separately. Permanent injury stops bleeding and acquires a pain category. Applied artificial body parts can prevent permanence on that part.

There is a separate crossing check for the permanent damage threshold when an injury heals. The injury can become permanent when its current severity lies from threshold minus the healing amount through the threshold. On ordinary injury healing, a successful old scar roll is still deferred until the randomly chosen threshold is crossed. Once the permanent flag sets, the injury’s bleeding calculation returns zero independent of that part's normal bleed factor. Biological age advancement can trigger birthdays and birthday-specific hediff givers. Permanent wounds use distinct pain and bleeding treatment from fresh injuries, and directly added parts or protective genes can suppress normal scar creation. Artificial part replacement changes the affected part and its installed hediff, whose part-efficiency values govern its capacity effect. The human birthday hediff giver assigns BadBack to the spine through an age-fraction curve. Its chance is zero at 0.5 of expected lifespan and 0.0093 at 0.625. BadBack applies −0.30 Moving and −0.10 Manipulation, and Frail applies −0.30 to both. A permanent injury stops bleeding and retains its part-specific pain state. An added artificial part excludes itself and its descendants from new ordinary injury permanence checks. A bionic leg's 1.25 efficiency applies to its own part calculation and does not remove chronic effects on a different body part.

**Sources**  
Pawn_AgeTracker.RecalculateLifeStageIndex · HediffComp_GetsPermanent.IsPermanent · Hediff_Injury.BleedRate  
HediffComp_GetsPermanent.CompPostInjuryHeal, HediffComp_GetsPermanent.PreFinalizeInjury, HediffComp_GetsPermanent.CompPostInjuryHeal, Hediff_Injury.BleedRate, Pawn_AgeTracker.AgeTickInterval, BirthdayBiological, Hediff_Injury, HediffComp_GetsPermanent.PreFinalizeInjury, Hediff_AddedPart, HediffGiverSets.xml, Hediffs_Local_Chronic.xml, Hediffs_BodyParts_Bionic.xml, HediffComp_GetsPermanent.PreFinalizeInjury, Hediff_Injury.BleedRate

**Resolved** · Traced

## 10.09

- [x] **Check corpse handling, burial, preservation and revival**

A corpse still carries its inner pawn. Rot stage changes invalidate corpse graphics, and resurrection can apply additional hediffs after returning the pawn.

The corpse inner container holds the pawn and time since death is computed from the game tick. A ritual execution can suppress ordinary observed-corpse thoughts for 60,000 ticks via its own gate. A corpse contains the dead pawn, and grave acceptance is a container operation. Rot state is tracked on the corpse independently of death time. Ordinary resurrection extracts the pawn, destroys the corpse wrapper and notifies the health tracker with restore-missing-parts defaulting true. The side-effect version samples accumulated rot progress divided by 60,000 and uses it in separate curves for dementia, blindness and psychosis. An empty grave can accept a corpse only under its assignment rules. On successful burial it can clear conflicting grave ownership. Cold storage pauses the corpse's temperature-driven rot progress at 0 C or below. The resurrection job uses the corpse's InnerPawn and chooses a side-effect path from its item comp. That path bases dementia, blindness and psychosis rolls on accumulated rot progress divided by 60,000, applies resurrection sickness where survivable, and skips natural-eye blindness for directly replaced eyes. At 0.1 rot days, the dementia curve gives 0.02. At five it gives 0.8.

**Sources**  
Corpse.TickRare / RotStageChanged · ResurrectionUtility.TryResurrect / TryResurrectWithSideEffects  
Corpse.InnerPawn, Corpse.TimeSinceDeath, Corpse.GiveObservedThought, Corpse.PostCorpseDestroy, TickRareInt, Building_Grave.TryAcceptThing, ResurrectionUtility.TryResurrect, TryResurrectWithSideEffects, Building_Grave.Accepts and TryAcceptThing, CompRottable.TickInterval, JobDriver_Resurrect, ResurrectionUtility.TryResurrectWithSideEffects

**Resolved** · Traced

