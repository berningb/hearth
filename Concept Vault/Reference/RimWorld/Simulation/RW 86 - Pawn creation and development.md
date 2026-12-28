# Pawn creation and development

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 86 - Pawn creation and development#86.01|86.01 · What happens when a pawn request combines a fixed age, age ranges and a newborn option?]]
- [[RW 86 - Pawn creation and development#86.02|86.02 · Can a pawn generation filter be relaxed when it never returns an acceptable pawn?]]
- [[RW 86 - Pawn creation and development#86.03|86.03 · How do backstory, traits and a pawn kind set the starting level of a skill?]]
- [[RW 86 - Pawn creation and development#86.04|86.04 · Can a randomly generated pawn be assigned a skill passion against the ordinary passion budget?]]
- [[RW 86 - Pawn creation and development#86.05|86.05 · How much Medicine practice does one treatment grant with each medicine tier?]]
- [[RW 86 - Pawn creation and development#86.06|86.06 · Whose bedroom triggers the Jealous trait's mood penalty?]]
- [[RW 86 - Pawn creation and development#86.07|86.07 · Does the Joyous Presence mood boost need conversation, proximity or an awake source?]]
- [[RW 86 - Pawn creation and development#86.08|86.08 · Does Work Drive duration use the caster's or the target's ideology?]]
- [[RW 86 - Pawn creation and development#86.09|86.09 · Do work speed and skill learning increase together while mining and researching?]]

## 86.01

- [x] **What happens when a pawn request combines a fixed age, age ranges and a newborn option?**

1. The request constructor and generation entry validate the settings.
2. Newborn mixed with other stages becomes newborn only. Fixed biological age discards the include and exclude ranges. When both ranges are supplied without a fixed age the validator clears both.
3. Newborns take zero for both ages, receive a 60,000-tick naming deadline and use the fresh generation route. A fixed biological age otherwise converts directly to ticks. The ordinary random route checks pawn kind bounds, allowed stages and surviving age range.

**Exceptions and recovery**  If the requested stages include an always-downed life stage, the validator turns on AllowDowned. A fixed ideology for a baby or newborn is removed. If ordinary random age repeatedly misses constraints, the age loop logs at over 300 samples and uses its last sample.

**Evidence**  `PawnGenerationRequest.ValidateAndFix, PawnGenerationRequest.AlwaysDownedLifeStages, PawnGenerator.GeneratePawn, PawnGenerator.GenerateOrRedressPawnInternal, PawnGenerator.GenerateRandomAge`

[Trace in browser](../Web/chains.html#86.01) · [PawnGenerationRequest.ValidateAndFix](../Web/assembly.html#06002450) · [PawnGenerationRequest.AlwaysDownedLifeStages](../Web/assembly.html#06002456) · [PawnGenerator.GeneratePawn](../Web/index.html#lookup=PawnGenerator.GeneratePawn) · [PawnGenerator.GenerateOrRedressPawnInternal](../Web/index.html#lookup=PawnGenerator.GenerateOrRedressPawnInternal) · [PawnGenerator.GenerateRandomAge](../Web/index.html#lookup=PawnGenerator.GenerateRandomAge)

[[RW 13 - Pawn generation and advancement#13.07|Related investigation 13.07 · Check generation constraints for related pawns and factions]]

## 86.02

- [x] **Can a pawn generation filter be relaxed when it never returns an acceptable pawn?**

1. Fresh generation begins with scenario rules and optional pre-gear and post-gear filters.
2. Scenario rejection or a failed validator discards that candidate. For a fresh pawn, the pre-gear test runs before gear generation and the post-gear test after it. A world reuse candidate instead has both predicates checked on the existing pawn before redress.
3. After 70 failed attempts, fresh generation stops enforcing scenario requirements. After 100 it also stops enforcing both validators. Each attempt starts from a copy of the request and only the successful copy is kept.

**Exceptions and recovery**  Other generation checks still apply. If 120 attempts fail, the generation logs its last error and returns null.

**Evidence**  `PawnGenerator.GenerateNewPawnInternal, PawnGenerator.TryGenerateNewPawnInternal, PawnGenerator.DiscardGeneratedPawn, PawnGenerator.GenerateGearFor, PawnGenerator.IsValidCandidateToRedress`

[Trace in browser](../Web/chains.html#86.02) · [PawnGenerator.GenerateNewPawnInternal](../Web/index.html#lookup=PawnGenerator.GenerateNewPawnInternal) · [PawnGenerator.TryGenerateNewPawnInternal](../Web/index.html#lookup=PawnGenerator.TryGenerateNewPawnInternal) · [PawnGenerator.DiscardGeneratedPawn](../Web/index.html#lookup=PawnGenerator.DiscardGeneratedPawn) · [PawnGenerator.GenerateGearFor](../Web/index.html#lookup=PawnGenerator.GenerateGearFor) · [PawnGenerator.IsValidCandidateToRedress](../Web/index.html#lookup=PawnGenerator.IsValidCandidateToRedress)

[[RW 13 - Pawn generation and advancement#13.01|Related investigation 13.01 · Compare storyteller starters, recruits and world pawns]]

## 86.03

- [x] **How do backstory, traits and a pawn kind set the starting level of a skill?**

1. Fresh generation initializes each skill before distributing passions.
2. The skill starts from a random curve or 0–4 for skills normally defined by backstories. Each matching backstory gain is scaled by a 1–1.4 roll and added. Matching unsuppressed trait gains are added before age multipliers and the final adjustment curve.
3. A positive result receives the pawn kind's extra skill levels. An out-of-range result for a skill explicitly configured on the kind is rerolled within that range, then rounded and constrained to 0–20.

**Exceptions and recovery**  The newborn route returns zero before any of those bonuses. A suppressed trait contributes no level gain through this routine.

**Evidence**  `PawnGenerator.GenerateSkills, PawnGenerator.FinalLevelOfSkill`

[Trace in browser](../Web/chains.html#86.03) · [PawnGenerator.GenerateSkills](../Web/index.html#lookup=PawnGenerator.GenerateSkills) · [PawnGenerator.FinalLevelOfSkill](../Web/index.html#lookup=PawnGenerator.FinalLevelOfSkill)

[[RW 13 - Pawn generation and advancement#13.04|Related investigation 13.04 · Follow skill transfer into speed, success and product quality]]

## 86.04

- [x] **Can a randomly generated pawn be assigned a skill passion against the ordinary passion budget?**

1. After initializing skill levels, the generator rolls a pool based on 5 plus a Gaussian clamped to ±4, paying 1 for minor or 1.5 for major.
2. Trait-required passions on enabled skills run first. A forced assignment uses a remaining major if available, otherwise assigns minor even when the minor budget is depleted.
3. For ages 13 and older, enabled skills are then processed in descending base level, excluding trait-blocked passions and active Biotech DropAll passion genes in the ordinary allocation pass.

**Exceptions and recovery**  Under age 13 the ordinary high-skill allocation is skipped. The generator instead simulates zero to three potential increases for each earlier eligible growth birthday using gene-aware passion choices and can simulate growth points with Biotech.

**Evidence**  `PawnGenerator.GenerateSkills, SkillRecord.GetLevel, ChoiceLetter_GrowthMoment.PassionOptions, Pawn_AgeTracker.TrySimulateGrowthPoints`

[Trace in browser](../Web/chains.html#86.04) · [PawnGenerator.GenerateSkills](../Web/index.html#lookup=PawnGenerator.GenerateSkills) · [SkillRecord.GetLevel](../Web/index.html#lookup=SkillRecord.GetLevel) · [ChoiceLetter_GrowthMoment.PassionOptions](../Web/index.html#lookup=ChoiceLetter_GrowthMoment.PassionOptions) · [Pawn_AgeTracker.TrySimulateGrowthPoints](../Web/index.html#lookup=Pawn_AgeTracker.TrySimulateGrowthPoints)

[[RW 13 - Pawn generation and advancement#13.03|Related investigation 13.03 · Measure passions, learning limits, decay and skill thresholds]]

## 86.05

- [x] **How much Medicine practice does one treatment grant with each medicine tier?**

1. A tend completes and the final tending toil reads the medicine target.
2. Base practice per completed tend is 500 for a non-animal patient and 175 for an animal. No medicine gives a 0.5 multiplier. The medicine definition computes its factor as potency × 0.7, bounded to 0.5–1.
3. From Items_Resource_Manufactured.xml potency values, no medicine or herbal yields 250 raw XP for non-animals or 87.5 for animals, industrial yields 350 or 122.5, and glitterworld yields 500 or 175. The doctor learns before TendUtility applies the treatment.

**Exceptions and recovery**  The award is per completed tending action. A doctor without a skill tracker gets no practice. Ordinary learning can apply passion, daily saturation and other skill modifiers to these raw amounts.

**Evidence**  `Toils_Tend.FinalizeTend, ThingDef.get_MedicineTendXpGainFactor, Pawn_SkillTracker.Learn, SkillRecord.Learn, TendUtility.DoTend`

[Trace in browser](../Web/chains.html#86.05) · [Toils_Tend.FinalizeTend](../Web/index.html#lookup=Toils_Tend.FinalizeTend) · [ThingDef.get_MedicineTendXpGainFactor](../Web/index.html#lookup=ThingDef.get_MedicineTendXpGainFactor) · [Pawn_SkillTracker.Learn](../Web/index.html#lookup=Pawn_SkillTracker.Learn) · [SkillRecord.Learn](../Web/index.html#lookup=SkillRecord.Learn) · [TendUtility.DoTend](../Web/index.html#lookup=TendUtility.DoTend)

[[RW 13 - Pawn generation and advancement#13.03|Related investigation 13.03 · Measure passions, learning limits, decay and skill thresholds]]

## 86.06

- [x] **Whose bedroom triggers the Jealous trait's mood penalty?**

1. The situational thought handler refreshes the Jealous thought from Thoughts_Situation_Traits.xml, which requires the Jealous trait and defines a -8 mood stage.
2. The worker requires a colonist and compares their owned room's impressiveness, or zero without a room, with different rooms belonging to spawned player-faction pawns without a host faction. A room must exceed the baseline by at least 10% of its absolute value. The most impressive qualifying room wins.
3. The worker returns stage zero with the selected pawn's short name as the reason, which the thought keeps for its label.

**Exceptions and recovery**  The same room never qualifies. The comparison is inclusive, so a baseline of zero allows an equally impressive zero-valued different room. On refresh, losing all qualifying rooms deactivates the thought.

**Evidence**  `ThoughtUtility.CanGetThought, ThoughtWorker.CurrentState, ThoughtWorker_BedroomJealous.CurrentStateInternal, ThoughtState.ActiveWithReason, SituationalThoughtHandler.UpdateAllMoodThoughts, Thought_Situational.RecalculateState, Thought_Situational.get_LabelCap`

[Trace in browser](../Web/chains.html#86.06) · [ThoughtUtility.CanGetThought](../Web/index.html#lookup=ThoughtUtility.CanGetThought) · [ThoughtWorker.CurrentState](../Web/index.html#lookup=ThoughtWorker.CurrentState) · [ThoughtWorker_BedroomJealous.CurrentStateInternal](../Web/index.html#lookup=ThoughtWorker_BedroomJealous.CurrentStateInternal) · [ThoughtState.ActiveWithReason](../Web/assembly.html#06005FC9) · [SituationalThoughtHandler.UpdateAllMoodThoughts](../Web/index.html#lookup=SituationalThoughtHandler.UpdateAllMoodThoughts) · [Thought_Situational.RecalculateState](../Web/index.html#lookup=Thought_Situational.RecalculateState) · [Thought_Situational.get_LabelCap](../Web/index.html#lookup=Thought_Situational.get_LabelCap)

[[RW 12 - Mood and relationships#12.06|Related investigation 12.06 · Measure memory stacking, decay and thought refresh]]

## 86.07

- [x] **Does the Joyous Presence mood boost need conversation, proximity or an awake source?**

1. Anomaly's JoyousPresence situational definition is eligible while despawned and has a +3 mood stage in Thoughts_Situational.xml.
2. The recipient must have a held map and be player-controlled or a colony prisoner. The worker scans the held map's spawned free colonists and activates for the first other one with an active Joyous trait who is non-hostile to the recipient.
3. The resulting stage and reason are stored by the situational thought. No interaction, distance, line of sight, room or awake check appears in the worker.

**Exceptions and recovery**  A pawn cannot support its own mood through this thought. A recipient without a held map or a source removed from the spawned free-colonist list fails on refresh.

**Evidence**  `ThoughtWorker_JoyousPresence.CurrentStateInternal, ThoughtState.ActiveWithReason, ThoughtState.ActiveFor, SituationalThoughtHandler.TryCreateThought, Thought_Situational.RecalculateState, TraitSet.HasTrait`

[Trace in browser](../Web/chains.html#86.07) · [ThoughtWorker_JoyousPresence.CurrentStateInternal](../Web/index.html#lookup=ThoughtWorker_JoyousPresence.CurrentStateInternal) · [ThoughtState.ActiveWithReason](../Web/assembly.html#06005FC9) · [ThoughtState.ActiveFor](../Web/assembly.html#06005FCB) · [SituationalThoughtHandler.TryCreateThought](../Web/index.html#lookup=SituationalThoughtHandler.TryCreateThought) · [Thought_Situational.RecalculateState](../Web/index.html#lookup=Thought_Situational.RecalculateState) · [TraitSet.HasTrait](../Web/index.html#lookup=TraitSet.HasTrait)

[[RW 12 - Mood and relationships#12.06|Related investigation 12.06 · Measure memory stacking, decay and thought refresh]]

## 86.08

- [x] **Does Work Drive duration use the caster's or the target's ideology?**

1. A successful Work Drive cast applies a hediff. The base ability has Ability_Duration 3000 seconds in Ideology's Abilities.xml.
2. The duration comp creates a stat request carrying the caster. StatWorker applies ability factors and the caster's general precept stat factors plus any special factor matching WorkDrive. Precepts_WorkDrive.xml defines WorkDrive_Tripled as ×3.
3. With factors otherwise neutral, the hediff lasts 180,000 ticks normally or 540,000 ticks with WorkDrive_Tripled. The comp converts seconds to ticks and stores the effect in the target's disappearing hediff component.

**Exceptions and recovery**  The target's precept cannot apply the caster's ×3 logic. Other duration components can specify a random override or multiply by a target stat. Work Drive configures neither duration option.

**Evidence**  `CompAbilityEffect_GiveHediff.ApplyInner, CompAbilityEffect_WithDuration.GetDurationSeconds, StatExtension.GetStatValueAbstract, StatRequest.For, StatWorker.GetBaseValueFor, StatWorker.GetValueUnfinalized, AbilityDef.EffectDuration`

[Trace in browser](../Web/chains.html#86.08) · [CompAbilityEffect_GiveHediff.ApplyInner](../Web/index.html#lookup=CompAbilityEffect_GiveHediff.ApplyInner) · [CompAbilityEffect_WithDuration.GetDurationSeconds](../Web/index.html#lookup=CompAbilityEffect_WithDuration.GetDurationSeconds) · [StatExtension.GetStatValueAbstract](../Web/index.html#lookup=StatExtension.GetStatValueAbstract) · [StatRequest.For](../Web/assembly.html#0600CE2F) · [StatWorker.GetBaseValueFor](../Web/index.html#lookup=StatWorker.GetBaseValueFor) · [StatWorker.GetValueUnfinalized](../Web/index.html#lookup=StatWorker.GetValueUnfinalized) · [AbilityDef.EffectDuration](../Web/index.html#lookup=AbilityDef.EffectDuration)

[[RW 29 - Ideology#29.02|Related investigation 29.02 · Resolve memes, precepts, apparel, food and mood conflicts]]

## 86.09

- [x] **Do work speed and skill learning increase together while mining and researching?**

1. The pawn spends an active work interval mining or researching.
2. Mining awards 0.07 raw Mining XP per work tick when eligible. Research awards 0.1 raw Intellectual XP per work tick while separately passing work based on the pawn's ResearchSpeed and the bench's ResearchSpeedFactor to the research manager.
3. 100 eligible work ticks yield 7 raw Mining XP or 10 raw Intellectual XP before the skill tracker applies learning factors. Research benches can increase progress without increasing raw XP per tick. SkillTuning's 0.035 research constant differs from the 0.1 literal in this installed job driver.

**Exceptions and recovery**  Mining excludes a target that shares the miner's non-null faction. The tracker also blocks XP for Anomaly mutants whose definition forbids gaining it and the skill record rejects a disabled skill.

**Evidence**  `JobDriver_Mine.MakeNewToils, JobDriver_Research.MakeNewToils, ResearchManager.ResearchPerformed, Pawn_SkillTracker.CanGainXP, Pawn_SkillTracker.Learn, SkillRecord.Learn`

[Trace in browser](../Web/chains.html#86.09) · [JobDriver_Mine.MakeNewToils](../Web/index.html#lookup=JobDriver_Mine.MakeNewToils) · [JobDriver_Research.MakeNewToils](../Web/index.html#lookup=JobDriver_Research.MakeNewToils) · [ResearchManager.ResearchPerformed](../Web/index.html#lookup=ResearchManager.ResearchPerformed) · [Pawn_SkillTracker.CanGainXP](../Web/index.html#lookup=Pawn_SkillTracker.CanGainXP) · [Pawn_SkillTracker.Learn](../Web/index.html#lookup=Pawn_SkillTracker.Learn) · [SkillRecord.Learn](../Web/index.html#lookup=SkillRecord.Learn)

[[RW 13 - Pawn generation and advancement#13.05|Related investigation 13.05 · Test books, learning jobs and research bonuses]]

