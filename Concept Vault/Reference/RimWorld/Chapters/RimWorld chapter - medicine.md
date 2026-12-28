# Health, injuries and treatment

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/medicine.html)

One hit can pass through armor, damage a specific body part, create an injury, cause bleeding and trigger pain. These are connected steps with different checks. A pawn can survive the hit, be unable to move, or die from a destroyed vital part without losing every last point of total health.

## From damage to injury

The damage worker resolves a body part, applies armor and creates a hediff for the remaining damage. Injuries belong to parts. A destroyed part can alter capacities or remove an organ. A pawn’s overall health summary alone does not tell whether its brain or heart is functioning.

Some attacks can fragment damage across a random number of parts when the damage type permits propagation and the amount clears its fragmentation threshold. Small pawns have a special propagation check: damage of at least 10 can also affect the struck part’s parent, when that parent still has health and coverage. This only applies at health scale 0.5001 or lower.

A large pawn taking a 10-point hit to a finger does not meet the small-pawn propagation rule. A sufficiently small pawn can receive a second application to the parent hand. The rest of the fragment rules depend on the damage definition and random roll.

DamageWorker_AddInjury.ApplyDamageToPart / ApplySmallPawnDamagePropagation / FinalizeAndAddInjury · DamageDef fragmentation properties

## Bleeding, infection and immunity

Bleed rate is accumulated from bleeding injuries. An individual injury’s contribution depends on its severity, bleed coefficient, species and body part. Blood loss and lost part hit points are separate values. Bleeding stops when its source injury is tended or otherwise removed. Severe blood loss reduces consciousness and movement before death.

Infection and immunity are competing progress values. Flu severity rises 0.2488 per day before immunity, while immunity rises 0.2388 per day when sick. At severity 1 flu is lethal. Once immune, severity falls 0.4947 per day. Tending uses a 12-hour base treatment duration and applies a severity change of −0.0773 per day while tended.

For a simple illustrative one-day interval before immunity, flu severity grows about 0.2488 and immunity about 0.2388. This is not a forecast for a patient. Tend quality, immunity gain speed, health, age, genes and random factors change the trajectory.

Hediffs_Local_Infections.xml · HediffComp_Immunizable · ImmunityRecord · TendUtility.DoTend · HealthAIUtility.FindBestMedicine

## Recovery and scars

Injuries can heal naturally over time. A tending job selects wounds that should be treated and uses the patient’s care policy to choose medicine. Medicine potency and tend quality affect care. A bed can change medical treatment conditions. One tending job may treat multiple selected injuries, so “doctor arrived” does not mean every wound received identical treatment.

Some injuries leave permanent scars instead of disappearing completely. Treatment quality and the injury’s own permanence rules affect this result. Healing speed also depends on pawn stats and definitions.

## Downing and death

Downing asks whether the pawn is in pain shock, can remain awake, and can move. The health tracker checks capacities and life-stage rules. Required-capacity failures and lethal conditions are checked separately for death. This is why incapacitation can happen well above zero total health, and why a missing vital organ can be fatal without a conventional blood-loss countdown.

## Useful triage checks

- Inspect the exact body part and injury list.
- Compare bleed rate with blood loss and remaining time to treatment.
- Check consciousness and movement capacities for downing risk.
- For infection, compare severity against immunity progress and lethal severity.
- Check medicine policy, doctor reachability, bed and tending quality.
- Check whether the target part or an ancestor is destroyed before assuming an injury can heal normally.

Installed RimWorld 1.7.5041 rev1065. Static ILSpy inspection of DamageWorker_AddInjury, Pawn_HealthTracker, HediffComp_Immunizable, ImmunityRecord, TendUtility and related XML. Random damage and treatment outcomes vary. Full surgery selection, every damage propagation rule, and live clinical timelines remain unverified.

## Natural healing and bleeding time

Ordinary non-permanent injuries heal at a rate derived from the pawn’s natural healing stat and health scale. Injury components subtract severity during their healing ticks. A scarred injury follows the permanent-injury state instead of normal recovery, while tending can temporarily suppress bleeding and alter severity.

Bleeding has an age limit. For severity from 1 through 30, its automatic stop age rises linearly from 90,000 to 180,000 ticks. Since RimWorld uses 60,000 ticks per day, that is 1.5 to 3 days. At severity 15.5, halfway between 1 and 30, the interpolation gives 135,000 ticks, or 2.25 days. Existing tending or changes to the injury can stop it sooner.

Hediff_Injury.AgeTicksToStopBleeding / TickInterval · HediffComp_TendDuration.CompPostTick

## Permanent injury risk

Each qualifying check starts with a 2% chance multiplied by the body part’s permanent-injury factor and the injury definition’s permanent chance factor. For non-delicate parts, a severity curve modifies this further. If a hand has factor 1 and the injury factor is 0.5, the pre-curve chance is 1% per check. That is not a 1% daily risk. Check cadence and later curve, treatment and pawn-specific exclusions matter.

Directly added body parts and some genes prevent this route. Delicate parts take a separate branch. When an injury becomes permanent, it receives a weighted pain category and no longer bleeds.

HediffComp_GetsPermanent.CompPostPostAdd / IsPermanent · Hediff_Injury.BleedRate

## How flu progress is actually updated

The flu definition applies its pre-immunity severity rate with a saved random factor. In the base definition that factor is 1. The immunity record modifies daily immunity gain using immunity gain speed, pawn health and the relevant infection state. Once immunity reaches 1, the infection uses its immune severity decline. Reaching lethal severity can kill before immunity wins.

At base speed while sick, one day changes flu severity by +0.2488 and immunity by +0.2388. Starting at severity 0.40 and immunity 0.30 gives 0.6488 and 0.5388 after one idealized day. Severity is 0.3512 below 1, while immunity needs another 0.4612 to reach 1. Daily tick order, health factors, random variation and tending can change the actual result.

Tending duration for flu is 12 hours. During an active tending effect, severity changes by −0.0773 multiplied by tend quality per day, in addition to the ordinary infection rate. At quality 0.5 that treatment component subtracts 0.03865 per day. The net rate remains positive before immunity under base conditions. Tending helps, but does not erase the infection.

HediffComp_Immunizable.SeverityChangePerDay · ImmunityRecord.ImmunityChangePerTick · Hediffs_Local_Infections.xml · HediffComp_TendDuration

## Surgery is a bill with an outcome roll

The Core base surgery outcome combines surgeon, bed and room, medicine and recipe factors. The environmental component applies when the patient is in bed and the recipe allows it. Consumed medicines contribute their quantity-weighted average potency. The base curve maps potency 0, 1 and 2 to multipliers 0.7, 1 and 1.3. With no recorded medicine the component supplies a neutral input of 1.

Suppose the combined quality is 0.65 before inspiration. Applicable inspired surgery multiplies by two, then the base outcome clamps to 0.98. The success roll therefore has a 2% chance to fail in this example. Failure does not imply death. The next applicable outcome can use the recipe’s separate death-on-failure chance.

Outcome checks run in order and stop at the first applied result. This is why the chance listed on a later failure type cannot be read as a percentage of every operation.

Core/Defs/RecipeDefs/SurgeryOutcomeEffectDefs.xml · SurgeryOutcomeEffectDef.GetOutcome · SurgeryOutcomeComp_MedicineQuality · SurgeryOutcomeSuccess.Apply · SurgeryOutcome_Death.Apply

Success is not equivalent to “nothing bad happened”. A failed operation can inflict extra damage or miss its intended result. Install, remove and treat recipes define different effects. Operation context, body part, medicine and recipe determine what is at stake.

Recipe_Surgery · SurgeryOutcomeComp_RecipeSuccessChance · WorkGiver_DoBill · JobDriver_DoBill
