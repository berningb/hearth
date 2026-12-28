# Pawn generation and advancement

<!-- chains start -->
**Follow the simulation**

- [[RW 54 - Expansion interactions#54.02|54.02 · Can Royalty's Empire generate an Odyssey Starjack using Biotech xenotypes?]]
- [[RW 64 - Knowledge and unlocks#64.03|64.03 · Does a skill textbook cap training by a pawn's displayed aptitude or base level?]]
- [[RW 67 - Outfits and equipment#67.04|67.04 · Does a pawn kind’s apparel budget cap every item generated on a new pawn?]]
- [[RW 67 - Outfits and equipment#67.05|67.05 · Why can a generated pawn gain a free parka or vacuum protection after apparel selection?]]
- [[RW 68 - Character and health controls#68.01|68.01 · Does changing a starting pawn's life stage or xenotype edit that pawn or generate a replacement?]]
- [[RW 71 - Job failure conditions#71.06|71.06 · When is a carried book dropped rather than returned to storage after reading?]]
- [[RW 77 - Bills and design tools#77.13|77.13 · How does a bookcase book become a reading job and where does the book go afterward?]]
- [[RW 78 - Genetics and appearance#78.09|78.09 · When does a change in condition severity force health and mood to refresh?]]
- [[RW 78 - Genetics and appearance#78.11|78.11 · When do new traits suppress existing traits, and what keeps a trait suppressed after a gene changes?]]
- [[RW 86 - Pawn creation and development#86.01|86.01 · What happens when a pawn request combines a fixed age, age ranges and a newborn option?]]
- [[RW 86 - Pawn creation and development#86.02|86.02 · Can a pawn generation filter be relaxed when it never returns an acceptable pawn?]]
- [[RW 86 - Pawn creation and development#86.03|86.03 · How do backstory, traits and a pawn kind set the starting level of a skill?]]
- [[RW 86 - Pawn creation and development#86.04|86.04 · Can a randomly generated pawn be assigned a skill passion against the ordinary passion budget?]]
- [[RW 86 - Pawn creation and development#86.05|86.05 · How much Medicine practice does one treatment grant with each medicine tier?]]
- [[RW 86 - Pawn creation and development#86.09|86.09 · Do work speed and skill learning increase together while mining and researching?]]
- [[RW 92 - Population and daily time#92.01|92.01 · Which pawn trackers are rebuilt when a living pawn leaves and returns to a map?]]
- [[RW 92 - Population and daily time#92.02|92.02 · Which policy and control trackers does a humanlike gain through a faction or life-stage change?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - colony|Related chapter]] · 7 of 7 resolved

## 13.01

- [x] **Compare storyteller starters, recruits and world pawns**

Pawn generation validates a request and can generate or redress. Requests carry contextual constraints, so a new colonist, visitor and previously known world pawn need separate entry traces.

GenerateOrRedressPawnInternal can return an existing valid pawn and apply RedressPawn. A fresh pawn uses TryGenerateNewPawnInternal, so equipment changes on return do not identify whether the character was newly generated. Default starting colonists are player adults and must be freshly generated, alive and standing. Biotech supplies Baseliner by default. A recruit keeps the existing pawn and clears guest status before faction reassignment. World reuse can redress a former colonist, a tile inhabitant or another valid candidate when fresh generation is not mandatory.

**Sources**  
PawnGenerator.GeneratePawn / GenerateOrRedressPawnInternal · PawnGenerationRequest.ValidateAndFix  
PawnGenerator.GenerateOrRedressPawnInternal, PawnGenerator.RedressPawn, PawnGenerator.TryGenerateNewPawnInternal, StartingPawnUtility.DefaultStartingPawnRequest, RecruitUtility.Recruit, PawnGenerator.GenerateOrRedressPawnInternal

**Resolved** · Traced

## 13.02

- [x] **Trace childhood, adulthood, traits and disabled work**

Bio selection considers developmental stage and work-tag restrictions. Shuffled bios fill childhood and adulthood separately, and traits use a separate generation phase.

Trait generation has a 500-attempt cap. A chosen childhood and adulthood can affect allowed work before trait generation, so disabling work is a compound output of the character's data. Shuffled biographies select a weighted faction category, then sample up to 20 matching shuffleable definitions. An adult backstory requiring a work tag is skipped if childhood disables it. The solid-bio route assigns childhood directly and adds adulthood from age 20, with separate trait generation.

**Sources**  
PawnBioAndNameGenerator.GiveAppropriateBioAndNameTo / FillBackstorySlotShuffled / SelectionWeightFactorFromWorkTagsDisabled · PawnGenerator.GenerateTraitsFor  
PawnGenerator.GenerateTraits, PawnBioAndNameGenerator.FillBackstorySlotShuffled, PawnBioAndNameGenerator.FillBackstorySlotShuffled and TryGiveSolidBioTo, PawnGenerator.GenerateTraits, Pawn_StoryTracker.DisabledWorkTagsBackstoryTraitsAndGenes

**Resolved** · Traced

## 13.03

- [x] **Measure passions, learning limits, decay and skill thresholds**

Neutral passion multipliers are 0.35, 1 and 1.5. Ordinary learning after more than 4,000 skill XP that day uses a further 0.2 multiplier. Direct learning can take another path.

With saturating daily XP already above 4,000 and other factors held at 1, a no-passion skill gets 0.35 × 0.2 = 0.07 per ordinary base XP. At the same saturation, major passion contributes 1.5 × 0.2 = 0.30. Direct learning is a separate option. Level-up requirements are 1,000 XP from level 0, 10,000 from level 9 and 30,000 from level 19. At level 10 decay is 0.1 XP per 200 ticks, or 30 XP/day, and at level 19 it is 8 per interval, or 2,400 XP/day. Great Memory halves it and Perfect Memory under Anomaly bypasses it. The ordinary 4,000 XP saturation trigger is strict greater-than and reduces further learning to one fifth multiplicatively with passion and global learning modifiers.

**Sources**  
SkillRecord.LearnRateFactor / LearningSaturatedToday  
SkillRecord.Learn, SkillRecord.LearnRateFactor, SkillRecord.LearningSaturatedToday, SkillRecord.Interval, SkillRecord.XpRequiredToLevelUpFrom, SkillRecord.Learn and LearnRateFactor

**Resolved** · Traced

## 13.04

- [x] **Follow skill transfer into speed, success and product quality**

Skill earns XP through activity and is consumed through job stats. Production speed and output quality evaluate separate paths, and inspiration can change quality without adding levels.

The quality helper accepts relevant skill and an inspiration flag. An inspired craft can change output quality without changing the skill value used by work speed. CookMealSimple declares CookSpeed for progress and Cooking for recipe XP. Quality-bearing outputs use a separate skill-centered random roll. Its center is 3.1 at skill 10 and 4.2 at skill 20. Ordinary outputs clamp to quality indices 0–5, and Inspired Creativity adds two levels after that selection, subject to the quality ceiling.

**Sources**  
SkillRecord.Learn · StatDef.skillNeedFactors · QualityUtility.GenerateQualityCreatedByPawn  
QualityUtility.GenerateQualityCreatedByPawn, StatWorker.GetValueUnfinalized, Recipes_Meals.xml, JobDriver_DoBill.MakeNewToils, Toils_Recipe.DoRecipeWork, GenRecipe.PostProcessProduct, QualityUtility.GenerateQualityCreatedByPawn

**Resolved** · Traced

## 13.05

- [x] **Test books, learning jobs and research bonuses**

Book reading ticks use reader stats and call the configured outcomes. Research and anomaly research are distinct outcome classes, so gains depend on the specific volume.

A book's outcome classes can award skill XP or research. Each outcome runs on the same reading opportunity with its own constraints, so the reader's learning rate cannot identify which project or skill gains apply. Book research adds the stored per-project reward times the reader factor to every visible unfinished listed project each reading interval. It skips projects already finished. Skill books use a different outcome doer and award the configured XP through the skills tracker. A book can therefore teach without an assigned bench or the corresponding work giver.

**Sources**  
Book.OnBookReadTick · ReadingOutcomeDoerGainResearch.OnReadingTick · ReadingOutcomeDoerGainAnomalyResearch.OnReadingTick  
BookOutcomeDoerGainSkillExp.OnReadingTick, BookOutcomeDoerGainResearch.OnReadingTick, ReadingOutcomeDoerGainResearch.OnReadingTick, BookOutcomeDoerGainSkillExp.OnReadingTick, ResearchManager.AddProgress

**Resolved** · Traced

## 13.06

- [x] **Compare age, size, health and stat modifiers**

Age updates growth and recalculates life-stage index. Health and body size depend on pawn properties downstream and can change the effect of identical damage or taking space in a pen.

One biological year is 3,600,000 ticks. The chronological and biological getters use separate values. Body-size and health-scale effects follow the life stage indexed from the biological age. The biological age integer discards fractional years. For biological age 35,999,999 ticks, the integer still reads 9 while the fractional getter approaches 10. The life-stage props supply distinct factors for health scale and body size, so either output can change without the other having the same ratio. Body size is life-stage bodySizeFactor multiplied by race baseBodySize. Health scale separately multiplies life-stage healthScaleFactor by race baseHealthScale. Two pawns of the same age but different races can therefore have different scales. Both formulas are separate from capacity and gear-dependent stat workers.

**Sources**  
Pawn_AgeTracker.AgeTickInterval / RecalculateLifeStageIndex · Pawn HealthScale / BodySize  
Pawn_AgeTracker.AgeBiologicalYears, Pawn_AgeTracker.AgeChronologicalYears, Pawn.BodySize, Pawn.HealthScale, Pawn_AgeTracker.AgeBiologicalYears and AgeBiologicalYearsFloat, Pawn.BodySize and HealthScale, Pawn.BodySize and HealthScale, Pawn_AgeTracker.AgeBiologicalYears, StatWorker.GetValueUnfinalized

**Resolved** · Traced

## 13.07

- [x] **Check generation constraints for related pawns and factions**

A generation request is validated before reuse or creation. Relationship workers evaluate chances with a prospective relative and biographies filter categories using developmental stage and faction context.

The child relation worker tests possible relatives against the current generation request. Relation creation can also alter the request. Filtering reusable pawns therefore needs different predicates from creating a new family link. The fresh-generation gate rejects world reuse for a newborn request or ForceGenerateNewPawn. The optional forced former-colonist redress path still selects only from valid candidates. Child relation creation chooses father or mother according to generated parent gender and can amend the generation request's naming fields. World pawn reuse requires the requested race and ordinarily the requested faction, with an explicit flag to ignore faction. If dead pawns are disallowed, the candidate must be alive, undestroyed and have a brain. Active bleeding above 0.001 rejects the candidate. A request forbidding generated relations rejects a flesh candidate with an existing relation. Leader requests expand the pool to include current faction leaders. An unseen related flesh candidate receives relative reuse weight 0.1 where most others get 1, independent of the request's base reuse chance.

**Sources**  
PawnGenerationRequest.ValidateAndFix · PawnRelationWorker_Child.GenerationChance · PawnBioAndNameGenerator.GetBackstoryCategoryFiltersFor  
PawnRelationWorker_Child.GenerationChance and CreateRelation, PawnGenerator.GenerateOrRedressPawnInternal, PawnGenerator.GenerateOrRedressPawnInternal, GetValidCandidatesToRedress, PawnRelationWorker_Child.GenerationChance and CreateRelation, PawnGenerator.GetValidCandidatesToRedress, IsValidCandidateToRedress, ChanceToRedressAnyWorldPawn and WorldPawnSelectionWeight

**Resolved** · Traced

