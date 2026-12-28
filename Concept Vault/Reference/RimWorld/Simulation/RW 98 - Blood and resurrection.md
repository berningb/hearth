# Blood and resurrection

[[RimWorld class review]] · [[RimWorld simulation chains]] · [[RimWorld code coverage]]

## 98.01

### Does coagulation tend every condition on the patient?

The effect checks a pawn for a tendable wound before base validation. It scans the health list backward. Each currently tendable injury or missing part gets its own quality draw and the configured range maximum.

**Result**  
Each eligible condition receives Tended. A positive count produces floating text and the pawn receives a flash.

**Limits and recovery**  
A missing pawn exits after base application. A condition that stopped being tendable before the scan is skipped.

**Evidence**  
CompProperties_AbilityCoagulate constructor, CompAbilityEffect_Coagulate.Valid, CompAbilityEffect_Coagulate.Apply

[CompProperties_AbilityCoagulate](../Web/review.html#RimWorld.CompProperties_AbilityCoagulate) · [CompAbilityEffect_Coagulate](../Web/review.html#RimWorld.CompAbilityEffect_Coagulate) · [Trace](../Web/chains.html#98.01)

## 98.02

### Why can a bite give less hemogen than the ability panel suggests?

A bite targets a human or wild person. The properties show the nominal hemogen percentage. Validation screens resisting hostiles, outsiders, unrestrained standing wild people, mental states, prison breaks and nonbleeding mutants. With Biotech, the bite multiplies nominal gain by victim body size and the blood-loss factor.

**Result**  
Opposite hemogen offsets are requested. Nutrition uses the factor without body size. Positive blood loss adds a mark and blood loss. Configured memories and blood filth can follow.

**Limits and recovery**  
Prisoner resistance gain is capped at the kind’s initial maximum. Missing food need skips nutrition and a missing target skips the bite.

**Evidence**  
CompProperties_AbilityBloodfeederBite.ExtraStatSummary, CompAbilityEffect_BloodfeederBite.Valid, CompAbilityEffect_BloodfeederBite.Apply, SanguophageUtility.DoBite, SanguophageUtility.HemogenGainBloodlossFactor

[CompProperties_AbilityBloodfeederBite](../Web/review.html#RimWorld.CompProperties_AbilityBloodfeederBite) · [CompAbilityEffect_BloodfeederBite](../Web/review.html#RimWorld.CompAbilityEffect_BloodfeederBite) · [Trace](../Web/chains.html#98.02)

## 98.03

### Does one blindness roll cover both eyes after resurrection?

The ability rejects a desiccated corpse and delegates its inner pawn to the side-effect routine. It saves rot progress divided by 60,000 before revival. After success one blindness draw governs all remaining eyes, skipping eyes with directly added parts on themselves or ancestors.

**Result**  
Separate dementia and psychosis checks involve the brain. Each risk curve has points at 2% for 0.1 rot days and 80% for five. The ability reports success and flashes only on a true result.

**Limits and recovery**  
A living or discarded pawn fails revival. Sickness, dementia and psychosis have prospective death checks. The eye loop lacks that guard.

**Evidence**  
CompProperties_Resurrect constructor, CompAbilityEffect_Resurrect.Valid, CompAbilityEffect_Resurrect.Apply, ResurrectionUtility.TryResurrectWithSideEffects, ResurrectionUtility.TryResurrect

[CompProperties_Resurrect](../Web/review.html#RimWorld.CompProperties_Resurrect) · [CompAbilityEffect_Resurrect](../Web/review.html#RimWorld.CompAbilityEffect_Resurrect) · [Trace](../Web/chains.html#98.03)

## 98.04

### How do two resurrectors avoid choosing the same body?

A spawned pawn with a castable ability clears its old target and sorts map corpses by squared distance. It excludes corpse references in spawned faction mates’ current targets, checks the ordinary reservation predicate, faction, map, resurrection ability exclusion and application rules, then searches for a cast position without requesting cover.

**Result**  
The first success stores corpse and cast cell together and supplies both to the ability job. Defaults are 50 search regions and 500 ticks to expiry. The record serializes corpse by reference and position by value.

**Limits and recovery**  
Failed searches continue to the next candidate. No selection means no job. The separate ResurrectMech driver must reserve corpse then destination before ordering an ability job. These are distinct entry paths.

**Evidence**  
JobGiver_AIResurrectTarget.TryGiveJob, JobGiver_AIResurrectTarget.UpdateResurrectTarget, JobGiver_AIResurrectTarget.ReservedCorpsesForResurrection, JobGiver_AIResurrectTarget.ShouldResurrectCorpse, ResurrectCorpseData.ExposeData, JobDriver_ResurrectMech.TryMakePreToilReservations, JobDriver_ResurrectMech.MakeNewToils

[JobGiver_AIResurrectTarget](../Web/review.html#RimWorld.JobGiver_AIResurrectTarget) · [ResurrectCorpseData](../Web/review.html#RimWorld.ResurrectCorpseData) · [JobDriver_ResurrectMech](../Web/review.html#RimWorld.JobDriver_ResurrectMech) · [Trace](../Web/chains.html#98.04)

## 98.05

### Can a mech spend charges even if revival fails?

The effect builds a cost lookup by weight class. A positive balance alone only passes the component’s cast gate. The corpse must be an eligible same-faction mech within the age limit, without the resurrection ability on its kind. Its weight class must have an affordable cost.

**Result**  
Apply checks again, subtracts the cost before calling TryResurrect, triggers and cleans up an optional effect and requests 60 ticks of stagger. The charge field is saved with default 30.

**Limits and recovery**  
The component ignores the revival return value and has no refund branch. A missing cost prevents the attempt entirely.

**Evidence**  
CompProperties_ResurrectMech.ConfigErrors, CompAbilityEffect_ResurrectMech.Initialize, CompAbilityEffect_ResurrectMech.CanResurrect, CompAbilityEffect_ResurrectMech.Apply, CompAbilityEffect_ResurrectMech.PostExposeData

[CompProperties_ResurrectMech](../Web/review.html#RimWorld.CompProperties_ResurrectMech) · [CompAbilityEffect_ResurrectMech](../Web/review.html#RimWorld.CompAbilityEffect_ResurrectMech) · [Trace](../Web/chains.html#98.05)

## 98.06

### Does a death explosion necessarily destroy both gear and body?

A health definition binds the explosion component through its properties. HediffWithComps forwards separate kill and death notifications. The kill callback starts an explosion at the pawn with configured radius, damage type and amount. The pawn is the instigator.

**Result**  
The destroyGear flag clears equipment and apparel in the kill callback. The separate death callback destroys the corpse only when destroyBody is set.

**Limits and recovery**  
The two switches are independent. Initialization failures remove the failed component from the list. No blast result is assumed.

**Evidence**  
HediffCompProperties_ExplodeOnDeath constructor, HediffWithComps.InitializeComps, HediffWithComps.Notify_PawnKilled, HediffWithComps.Notify_PawnDied, HediffComp_ExplodeOnDeath.Notify_PawnKilled, HediffComp_ExplodeOnDeath.Notify_PawnDied

[HediffCompProperties_ExplodeOnDeath](../Web/review.html#RimWorld.HediffCompProperties_ExplodeOnDeath) · [HediffComp_ExplodeOnDeath](../Web/review.html#RimWorld.HediffComp_ExplodeOnDeath) · [Trace](../Web/chains.html#98.06)

## 98.07

### Is roar target validation deterministic for the same hearing level?

The ability properties bind a hearing curve to the animal roar effect. Each Valid call on a pawn reads hearing capacity, evaluates the configured curve and passes the result to a chance draw.

**Result**  
The boolean is local to this validation. After area application the effect requests an aggressive call from the caster’s caller component.

**Limits and recovery**  
A non-pawn fails before any draw. The sound request is skipped if the caster has no caller. This method does not cache the validation result.

**Evidence**  
CompProperties_AbilityAnimalRoar constructor, Ability.Initialize, CompAbilityEffect_AnimalRoar.Valid, Ability.ApplyEffects, CompAbilityEffect_AnimalRoar.PostApplied

[CompProperties_AbilityAnimalRoar](../Web/review.html#RimWorld.CompProperties_AbilityAnimalRoar) · [CompAbilityEffect_AnimalRoar](../Web/review.html#RimWorld.CompAbilityEffect_AnimalRoar) · [Trace](../Web/chains.html#98.07)

## 98.08

### Does Chunkskip always select the geometrically closest rocks?

Target validation requires standable unfilled ground, a chunk and an available landing cell. A breadth-first region walk collects distinct unfogged chunks in lister order up to the configured count. The same frame can reuse a cached list without checking the new target cell.

**Result**  
Each chunk gets another landing search using rounded scatter radius minus one and line of sight. Successful moves generate clamor at both ends and send the skip signal with position and caster.

**Limits and recovery**  
Occupied item cells and most edifices block landing. Item or eating surfaces and open doors pass the edifice check. A failed landing skips that chunk, so a valid preview need not move every rock.

**Evidence**  
CompProperties_AbilityChunkskip constructor, CompAbilityEffect_Chunkskip.Valid, CompAbilityEffect_Chunkskip.FindClosestChunks, CompAbilityEffect_Chunkskip.FindFreeCell, CompAbilityEffect_WithDest.CanTeleportThingTo, CompAbilityEffect_Chunkskip.Apply, CompAbilityEffect_Teleport.SendSkipUsedSignal

[CompProperties_AbilityChunkskip](../Web/review.html#RimWorld.CompProperties_AbilityChunkskip) · [CompAbilityEffect_Chunkskip](../Web/review.html#RimWorld.CompAbilityEffect_Chunkskip) · [CompAbilityEffect_WithDest](../Web/review.html#RimWorld.CompAbilityEffect_WithDest) · [Trace](../Web/chains.html#98.08)

## 98.09

### What damage does the brain damage chance effect actually request?

The properties constructor binds the component and initializes a 0.3 chance before definition overrides. After base application the effect checks for a living pawn, draws against the configured chance using less than or equal and asks the health tracker for a brain.

**Result**  
It requests one through five points inclusive of Flame damage with the brain as hit part and the caster as instigator.

**Limits and recovery**  
No brain means no damage request. Passing the random gate does not establish how much injury survives downstream damage processing.

**Evidence**  
CompProperties_AbilityBrainDamageChance constructor, CompAbilityEffect_BrainDamageChance.Apply, Thing.TakeDamage

[CompProperties_AbilityBrainDamageChance](../Web/review.html#RimWorld.CompProperties_AbilityBrainDamageChance) · [CompAbilityEffect_BrainDamageChance](../Web/review.html#RimWorld.CompAbilityEffect_BrainDamageChance) · [Trace](../Web/chains.html#98.09)

## 98.10

### What happens if a devourer’s target disappears during the leap?

The AI requires a pawn within the body-size cap, which defaults to two. The jump verb uses a specialized flyer. After landing, the flyer restores captured jobs and checks for overrides before calling jump-completion components. The effect forwards the original target to the devourer.

**Result**  
For a spawned victim it saves draft state when present, despawns the victim, attempts containment, resets elapsed time and forces the digestion job. The 99-point damage object here informs the victim’s lord.

**Limits and recovery**  
If the target no longer resolves to a spawned pawn the devourer resets its leap cooldown. Without the component the forwarding callback does nothing.

**Evidence**  
CompProperties_ConsumeLeap constructor, CompAbilityEffect_ConsumeLeap.AICanTargetNow, Verb_CastAbilityConsumeLeap.get_JumpFlyerDef, Verb_CastAbilityJump.TryCastShot, PawnFlyer.RespawnPawn, CompAbilityEffect_ConsumeLeap.OnJumpCompleted, CompDevourer.StartDigesting

[CompProperties_ConsumeLeap](../Web/review.html#RimWorld.CompProperties_ConsumeLeap) · [CompAbilityEffect_ConsumeLeap](../Web/review.html#RimWorld.CompAbilityEffect_ConsumeLeap) · [Verb_CastAbilityConsumeLeap](../Web/review.html#RimWorld.Verb_CastAbilityConsumeLeap) · [Trace](../Web/chains.html#98.10)

## 98.11

### Can interrupted digestion count as complete before the progress bar ends?

The digestion driver accepts without a pre-toil claim and waits for the ceiling of the body-size curve in seconds multiplied by 60. The component stores a completion threshold 30 ticks shorter than that wait. Its tick increments elapsed digestion. The finishing action compares elapsed time to the shorter threshold.

**Result**  
At or past the threshold the release applies configured complete acid damage, default 125. Earlier release uses the time-damage curve. A living pawn dropped normally is stunned for 60 ticks and its saved draft state is restored.

**Limits and recovery**  
Downing or killing the devourer directly aborts. The finish action skips the comparison during gravship transport. A map swap restarts the job if still digesting. A dead victim can trigger completion from the component tick.

**Evidence**  
CompProperties_Devourer constructor, JobDriver_DevourerDigest.MakeNewToils, CompDevourer.StartDigesting, CompDevourer.GetDigestionTicks, CompDevourer.CompTick, CompDevourer.DigestJobFinished, CompDevourer.AbortDigestion, CompDevourer.CompleteDigestion, CompDevourer.DropPawn, CompDevourer.PostSwapMap

[CompProperties_Devourer](../Web/review.html#RimWorld.CompProperties_Devourer) · [JobDriver_DevourerDigest](../Web/review.html#RimWorld.JobDriver_DevourerDigest) · [Trace](../Web/chains.html#98.11)

## 98.12

### Does the clotting gene use the same eligibility checks as a tending job?

The pawn gene tracker dispatches interval ticks to active xenogenes and endogenes. Clotting acts at each 360-tick pawn hash check. The gene scans the health list backward, tests Bleeding and calls Tended with a random quality from 0.2 to 0.7, a maximum of 0.7 and batch position 1. It does not call TendableNow.

**Result**  
A hediff with components forwards Tended to each component. A TendDuration component adds random variance from -0.25 to 0.25, clamps the result between zero and the passed maximum, then adds it to cumulative quality and sets or extends the treatment timer.

**Limits and recovery**  
The component still notifies health of the change, but its ordinary treatment floating text requires batch position zero. A permanent treatment sets its timer to 1 instead of extending it.

**Evidence**  
Pawn_GeneTracker.GeneTrackerTickInterval, Gene_Clotting.TickInterval, HediffWithComps.Tended, HediffCompProperties_TendDuration constructor, HediffComp_TendDuration.CompTended

[Gene_Clotting](../Web/review.html#Verse.Gene_Clotting) · [HediffCompProperties_TendDuration](../Web/review.html#Verse.HediffCompProperties_TendDuration) · [Trace](../Web/chains.html#98.12)

## 98.13

### Can tending a wound from a scaria attack still prevent infection?

After a damage worker returns, Thing.TakeDamage notifies the attacking pawn's hediffs with the actual result. Scaria sets fromScaria on the infecter attached to each resulting wound from Bite, Scratch or ScratchToxic. At wound creation, the infecter skips permanent wounds, solid parts and parts with an implant on the part itself or any ancestor. Otherwise its first chance draw may schedule a check after 15,000 to 45,000 ticks. The attacker flag does not bypass that draw.

**Result**  
The delayed check can fail from the recipient's disease contraction factor or regeneration. If currently tended, the final chance is multiplied by the saved tending-room factor and a factor derived from tend quality. Wound severity and applicable player difficulty also affect the final draw.

**Limits and recovery**  
A successful final draw adds ScariaInfection instead of WoundInfection when the attacker flag was set. Tending outside a room does not update the saved room factor. The infecter saves the countdown, factor and attacker flag.

**Evidence**  
Thing.TakeDamage, Hediff_Scaria.Notify_PawnDamagedThing, HediffCompProperties_Infecter constructor, HediffComp_Infecter.CompPostPostAdd, HediffComp_Infecter.CompTended, HediffComp_Infecter.CompPostTickInterval, HediffComp_Infecter.CheckMakeInfection, HediffComp_Infecter.CompExposeData

[Hediff_Scaria](../Web/review.html#Verse.Hediff_Scaria) · [HediffCompProperties_Infecter](../Web/review.html#Verse.HediffCompProperties_Infecter) · [Trace](../Web/chains.html#98.13)

## 98.14

### Can a permanent-wound cure remove more than one hediff?

The healing gene starts a random interval of 900,000 to 1,800,000 ticks on addition. The healing component has its own timer initialized to an integer from 15 to 29 days, each 60,000 ticks. Each interval update subtracts elapsed ticks. On expiry, both routes call the same helper, which draws one health entry from permanent or chronic hediffs, then resets the source's timer whether or not an entry was found.

**Result**  
HealthUtility.Cure removes the selected entry. If the definition has cureAllAtOnceIfCuredByItem, it repeatedly removes other hediffs of the same definition. The helper sends one positive message when pawn notifications are enabled.

**Limits and recovery**  
The additional removals are by definition and need not pass the original permanent-or-chronic predicate. The cure has a 10,000-iteration guard. Both timers are serialized independently.

**Evidence**  
Gene_Healing.PostAdd, Gene_Healing.TickInterval, Gene_Healing.ResetInterval, Gene_Healing.ExposeData, HediffComp_HealPermanentWounds.ResetTicksToHeal, HediffComp_HealPermanentWounds.CompPostTickInterval, HediffComp_HealPermanentWounds.TryHealRandomPermanentWound, HediffComp_HealPermanentWounds.CompExposeData, HealthUtility.Cure

[Gene_Healing](../Web/review.html#Verse.Gene_Healing) · [HediffComp_HealPermanentWounds](../Web/review.html#Verse.HediffComp_HealPermanentWounds) · [HediffCompProperties_HealPermanentWounds](../Web/review.html#Verse.HediffCompProperties_HealPermanentWounds) · [Trace](../Web/chains.html#98.14)

## 98.15

### What stops deathrest from counting down after lethal injuries?

The shared pause predicate requires Biotech, a pawn whose health would cause death, an active Deathless gene and a present, nonmissing brain with positive health. The lethal-injury disappearance component checks the predicate at its 120-tick pawn hash interval and subtracts 120 ticks only when the predicate is false. Deathrest also computes the predicate and forwards the result to its gene on interval updates.

**Result**  
When paused, the gene returns before adding ordinary or efficiency-adjusted deathrest ticks. The deathrest hediff adds a warning about lethal injuries and falls back to the base bracket label instead of printing the gene progress percentage.

**Limits and recovery**  
When the predicate clears, progress can resume from its accumulated values. The gene's safe-wake and sunlight logic is after the early return and therefore does not run on a paused interval through this path.

**Evidence**  
SanguophageUtility.ShouldBeDeathrestingOrInComaInsteadOfDead, HediffComp_DisappearsPausable_LethalInjuries.CompPostTick, Hediff_Deathrest.get_Paused, Hediff_Deathrest.get_LabelInBrackets, Hediff_Deathrest.get_TipStringExtra, Hediff_Deathrest.PostTickInterval, Gene_Deathrest.TickDeathresting

[HediffComp_DisappearsPausable_LethalInjuries](../Web/review.html#Verse.HediffComp_DisappearsPausable_LethalInjuries) · [Hediff_Deathrest](../Web/review.html#Verse.Hediff_Deathrest) · [Trace](../Web/chains.html#98.15)

## 98.16

### Can an immune pawn's toxic condition stop improving outdoors?

The immunizable component chooses its immune or nonimmune daily severity change. Full immunity means an immunity value of at least 1. Its result also includes configured factors from other hediffs. The toxic override can clamp a negative change to zero when the pawn is spawned with Biotech enabled. It checks for polluted ground with Toxic Environment Resistance below 1, or an unroofed cell during an active toxic fallout condition with Toxic Resistance below 1.

**Result**  
The severity modifier checks on a 200-tick pawn hash interval and scales the daily value by 0.0033333334 before adding it to the shared adjustment. HediffWithComps applies the nonzero net adjustment after all components run.

**Limits and recovery**  
Roofing blocks the fallout test. A polluted cell has its own test regardless of roof. The override suppresses only this component's negative contribution, so the net severity can still change through other components.

**Evidence**  
HediffComp_Immunizable.get_FullyImmune, HediffComp_Immunizable.SeverityChangePerDay, HediffComp_ImmunizableToxic.SeverityChangePerDay, HediffComp_SeverityModifierBase.CompPostTickInterval, HediffWithComps.PostTickInterval

[HediffComp_ImmunizableToxic](../Web/review.html#Verse.HediffComp_ImmunizableToxic) · [HediffComp_SeverityModifierBase](../Web/review.html#Verse.HediffComp_SeverityModifierBase) · [Trace](../Web/chains.html#98.16)

## 98.17

### Does rot gas exposure immediately infect both lungs?

The gas tick checks spawned pawns on a 50-tick hash interval. Rot stink can add LungRotExposure to susceptible animals or humanlikes if they lack that exposure and have at least one eligible lung. The Core LungRotExposure definition adjusts severity every 60 ticks from gas density and Toxic Environment Resistance. Its infection component checks every 600 hash ticks at severity 0.5 or higher. It requires current gas, no existing LungRot and no fully protective gene, then rolls with mean intervals of 8 hours at severity 0.5 and 0.5 hours at severity 1.

**Result**  
It recomputes eligible lungs and adds LungRot to each. Eligible means a nonmissing Lung body part without a local hediff whose definition prevents lung rot. The component can send a new-disease letter under the pawn notification predicate.

**Limits and recovery**  
Exposure alone does not guarantee infection. Leaving the gas or losing all eligible lungs blocks the later application. An existing LungRot hediff on any part blocks this entire component pass.

**Evidence**  
GasUtility.PawnGasEffectsTickInterval, GasUtility.GetLungRotAffectedBodyParts, HediffComp_SeverityFromGas.CompPostTick, HediffCompProperties_GiveHediffLungRot constructor, HediffComp_GiveHediffLungRot.CompPostTickInterval, Rand.MTBEventOccurs

[HediffCompProperties_SeverityFromGas](../Web/review.html#Verse.HediffCompProperties_SeverityFromGas) · [HediffComp_SeverityFromGas](../Web/review.html#Verse.HediffComp_SeverityFromGas) · [HediffCompProperties_GiveHediffLungRot](../Web/review.html#Verse.HediffCompProperties_GiveHediffLungRot) · [HediffComp_GiveHediffLungRot](../Web/review.html#Verse.HediffComp_GiveHediffLungRot) · [Trace](../Web/chains.html#98.17)

## 98.18

### Does suppressing the poisoning message also suppress the health change?

The food utility receives a pawn, an ingestible and a cause. It looks up an existing food poisoning condition before preparing any message. A missing condition is created and added. An existing one outside stage index two is set to the minimum severity of stage two minus 0.001. An existing case at index two is left alone.

**Result**  
Only after that change does the utility check whether the pawn merits a notification and whether the repeat filter allows the pawn-specific key. The text helper translates the cook, kitchen, rot and food-type causes.

**Limits and recovery**  
Suppression skips the message and leaves the prior health logic intact. Unknown has a localized fallback. An unrecognized enum value falls back to its string representation.

**Evidence**  
FoodUtility.AddFoodPoisoningHediff, FoodPoisonCauseExtension.ToStringHuman, MessagesRepeatAvoider.MessageShowAllowed

[FoodPoisonCauseExtension](../Web/review.html#RimWorld.FoodPoisonCauseExtension) · [Trace](../Web/chains.html#98.18)

## 98.19

### Does the 0.5 in cut damage mean a coin flip to spread injury?

For an internal cut the damage worker collects the hit part and its ancestors through the first outside part. It gives the initial part half weight and each ancestor full weight. For other cuts a definition curve evaluated at a random value can choose an extra-target count. Randomized anatomical candidates are taken before conceptual and zero-coverage entries are excluded.

**Result**  
The original target joins the list. The cleave bonus and final count determine the share applied to each part. With zero extra targets, the outside-part preservation adjustment can reduce the damage.

**Limits and recovery**  
The reviewed cut branch uses 0.5 as a weight. Blunt damage separately rolls its configured inner-hit chance. Stab can request a forced inside part and falls back to its original choice if none exists. No direct use of DamageTuning.SpreadDamageChance was established.

**Evidence**  
DamageWorker_Cut.ApplySpecialEffectsToPart, DamageWorker_Blunt.ApplySpecialEffectsToPart, DamageWorker_Stab.ChooseHitPart, DamageWorker_AddInjury.ApplyToPawn, DamageWorker_AddInjury.ApplySmallPawnDamagePropagation

[DamageWorker_Cut](../Web/review.html#Verse.DamageWorker_Cut) · [DamageWorker_Blunt](../Web/review.html#Verse.DamageWorker_Blunt) · [DamageWorker_Stab](../Web/review.html#Verse.DamageWorker_Stab) · [Trace](../Web/chains.html#98.19)

