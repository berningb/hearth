# Knowledge and unlocks

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 64 - Knowledge and unlocks#64.01|64.01 · What does a techprof subpersona core finish when its use job completes?]]
- [[RW 64 - Knowledge and unlocks#64.02|64.02 · Can a queued techprint be consumed after its project becomes researched?]]
- [[RW 64 - Knowledge and unlocks#64.03|64.03 · Does a skill textbook cap training by a pawn's displayed aptitude or base level?]]
- [[RW 64 - Knowledge and unlocks#64.04|64.04 · Can an Anomaly research book finish a project outside the colony's selected study topic?]]
- [[RW 64 - Knowledge and unlocks#64.05|64.05 · How does analyzing a Biotech signal chip unlock the next research tier without using the chip up?]]
- [[RW 64 - Knowledge and unlocks#64.06|64.06 · Why does finishing mechtech send a boss warning before any boss appears?]]
- [[RW 64 - Knowledge and unlocks#64.07|64.07 · How does Philophagy pick and transfer a skill when both ritual pawns have different strengths?]]
- [[RW 64 - Knowledge and unlocks#64.08|64.08 · Does Chronophagy age both pawns by the same amount when the invoker reaches the age floor?]]

## 64.01

- [x] **What does a techprof subpersona core finish when its use job completes?**

1. A pawn selects the single-use core while the ordinary research queue has a selected project.
2. JobDriver_UseItem.Use binds the finish callback to CompUsable.UsedBy, which rechecks its effects and executes them. The item's research effect reads ResearchManager.GetProject at execution, despite the RandomResearchProject name, and directly calls FinishProject.
3. The active project completes and sends the item-use message. FinishProject can also complete missing prerequisite projects, fill techprint counts and mark required analyses complete. The next use effect destroys the core.

**Exceptions and recovery**  No active ordinary project blocks use. If the selected project changes while the job is pending, the worker uses the selection at execution. The item awards direct completion, not an ordinary research-work tick.

**Evidence**  `JobDriver_UseItem.Use, CompUsable.UsedBy, CompUseEffect_FinishRandomResearchProject.CanBeUsedBy, CompUseEffect_FinishRandomResearchProject.FinishInstantly, ResearchManager.FinishProject, Items_Exotic.xml`

[Trace in browser](../Web/chains.html#64.01) · [JobDriver_UseItem.Use](../Web/index.html#lookup=JobDriver_UseItem.Use) · [CompUsable.UsedBy](../Web/index.html#lookup=CompUsable.UsedBy) · [CompUseEffect_FinishRandomResearchProject.CanBeUsedBy](../Web/index.html#lookup=CompUseEffect_FinishRandomResearchProject.CanBeUsedBy) · [CompUseEffect_FinishRandomResearchProject.FinishInstantly](../Web/index.html#lookup=CompUseEffect_FinishRandomResearchProject.FinishInstantly) · [ResearchManager.FinishProject](../Web/index.html#lookup=ResearchManager.FinishProject)

[[RW 21 - Research and progression#21.03|Related investigation 21.03 · Test gated projects, techprints and specialist research]]

## 64.02

- [x] **Can a queued techprint be consumed after its project becomes researched?**

1. A pawn already owns reservations for a research bench and a Royalty techprint, while another route can complete that same project.
2. The generated job toils haul one print to the bench and wait 600 ticks. Failure predicates recheck forbidden, destroyed and unreachable physical targets. The final MakeNewToils callback calls ApplyTechprint and then destroys the specific print without a fresh project-finished predicate in that callback.
3. If the project is now finished, ApplyTechprint can send the already-researched letter and the job still consumes the print. If it remains unfinished, the print fills a missing requirement or grants the excess-print research bonus instead.

**Exceptions and recovery**  A failed bench or item validity check interrupts before the consumption toil. The no-reward finished case differs from a physical interruption because the job still reaches Destroy and the completion sound.

**Evidence**  `JobDriver_ApplyTechprint.TryMakePreToilReservations, JobDriver_ApplyTechprint.MakeNewToils, JobDriver_ApplyTechprint.<MakeNewToils>b__11_1, ResearchManager.ApplyTechprint`

[Trace in browser](../Web/chains.html#64.02) · [JobDriver_ApplyTechprint.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_ApplyTechprint.TryMakePreToilReservations) · [JobDriver_ApplyTechprint.MakeNewToils](../Web/index.html#lookup=JobDriver_ApplyTechprint.MakeNewToils) · [ResearchManager.ApplyTechprint](../Web/index.html#lookup=ResearchManager.ApplyTechprint)

[[RW 21 - Research and progression#21.03|Related investigation 21.03 · Test gated projects, techprints and specialist research]]

## 64.03

- [x] **Does a skill textbook cap training by a pawn's displayed aptitude or base level?**

1. A generated skill textbook has saved skill outcomes and a pawn takes a reading job.
2. OnBookGenerated draws one skill or two on a 25% roll, divides its quality-scaled XP among them and multiplies the total by 1.25 if two are drawn. The ReadBook tick routes through Book.OnBookReadTick to the skill outcome. CanProgressSkill takes the skill level with includeAptitudes false.
3. An ordinary-quality volume checks base level below 10, so a displayed aptitude-adjusted level can differ from the learning cutoff. Reading also sends separate Intellectual XP from the job toiler, even when the book outcome cannot advance a recorded subject.

**Exceptions and recovery**  Disabled skills do not gain subject XP. Each check gates the next XP grant rather than imposing a hard clamp on the result of that grant. Recreation, eligibility and forced-order settings can independently stop or continue reading.

**Evidence**  `JobDriver_Reading.<ReadBook>b__17_1, Book.OnBookReadTick, BookOutcomeDoerGainSkillExp.OnBookGenerated, BookOutcomeDoerGainSkillExp.OnReadingTick, BookOutcomeDoerGainSkillExp.CanProgressSkill`

[Trace in browser](../Web/chains.html#64.03) · [Book.OnBookReadTick](../Web/index.html#lookup=Book.OnBookReadTick) · [BookOutcomeDoerGainSkillExp.OnBookGenerated](../Web/index.html#lookup=BookOutcomeDoerGainSkillExp.OnBookGenerated) · [BookOutcomeDoerGainSkillExp.OnReadingTick](../Web/index.html#lookup=BookOutcomeDoerGainSkillExp.OnReadingTick) · [BookOutcomeDoerGainSkillExp.CanProgressSkill](../Web/index.html#lookup=BookOutcomeDoerGainSkillExp.CanProgressSkill)

[[RW 13 - Pawn generation and advancement#13.05|Related investigation 13.05 · Test books, learning jobs and research bonuses]]

## 64.04

- [x] **Can an Anomaly research book finish a project outside the colony's selected study topic?**

1. A pawn reads a book with an Anomaly research outcome listing stored project values.
2. The reading job dispatches the configured outcome. Unlike the ordinary book doer, the Anomaly implementation checks CanStartNow for each listed project each reading tick and calls ApplyKnowledge with that explicit project and reader-scaled amount.
3. An eligible listed project accrues Anomaly knowledge independently of the current study category selection. If the reading tick finishes it, FinishProject emits the global study signal. The book caller does not route remainder through the category overload's overflow chain.

**Exceptions and recovery**  A locked or already finished listed project is skipped. If ordinary bench project or study-topic selection changes, neither rewrites the book's stored set. Overflow is handled in the category-based method for other callers and is not implied by the book.

**Evidence**  `Book.OnBookReadTick, ReadingOutcomeDoerGainAnomalyResearch.DoesProvidesOutcome, ReadingOutcomeDoerGainAnomalyResearch.OnReadingTick, ResearchManager.ApplyKnowledge, ResearchManager.FinishProject`

[Trace in browser](../Web/chains.html#64.04) · [Book.OnBookReadTick](../Web/index.html#lookup=Book.OnBookReadTick) · [ReadingOutcomeDoerGainAnomalyResearch.DoesProvidesOutcome](../Web/index.html#lookup=ReadingOutcomeDoerGainAnomalyResearch.DoesProvidesOutcome) · [ReadingOutcomeDoerGainAnomalyResearch.OnReadingTick](../Web/index.html#lookup=ReadingOutcomeDoerGainAnomalyResearch.OnReadingTick) · [ResearchManager.ApplyKnowledge](../Web/index.html#lookup=ResearchManager.ApplyKnowledge) · [ResearchManager.FinishProject](../Web/index.html#lookup=ResearchManager.FinishProject)

[[RW 21 - Research and progression#21.02|Related investigation 21.02 · Compare benches, facilities, researcher availability and books]]

## 64.05

- [x] **How does analyzing a Biotech signal chip unlock the next research tier without using the chip up?**

1. The colony has a SignalChip, StandardMechtech still has its analysis prerequisite, and a mechanitor can reach an analysis work spot.
2. The analyzable worker requires a mechanitor. The job's wait uses the half-hour XML duration divided by ResearchSpeed. Its generated atomic callback invokes CompAnalyzable.OnAnalyzed, incrementing the global counter for that analysis ID.
3. The completed letter names the research projects whose requiredAnalyzed definitions contain a signal chip. Analysis satisfies that gate rather than researching the project for free. The chip's XML keeps the same item after analysis.

**Exceptions and recovery**  A nonmechanitor cannot start this interaction. An interrupted wait does not increment the counter. A repeated completed analysis uses the repeat branch rather than advancing past required count. StandardMechtech still needs BasicMechtech and its ordinary research work.

**Evidence**  `CompAnalyzableUnlockResearch.CanInteract, JobDriver_AnalyzeItem.GetStudyToils, JobDriver_AnalyzeItem.<GetStudyToils>b__2_2, CompAnalyzable.OnAnalyzed, AnalysisManager.TryIncrementAnalysisProgress, ResearchProjectDef.CanStartNow, Items_Resource_Manufactured.xml, ResearchProjects_Mechanitor.xml`

[Trace in browser](../Web/chains.html#64.05) · [CompAnalyzableUnlockResearch.CanInteract](../Web/index.html#lookup=CompAnalyzableUnlockResearch.CanInteract) · [JobDriver_AnalyzeItem.GetStudyToils](../Web/index.html#lookup=JobDriver_AnalyzeItem.GetStudyToils) · [CompAnalyzable.OnAnalyzed](../Web/index.html#lookup=CompAnalyzable.OnAnalyzed) · [AnalysisManager.TryIncrementAnalysisProgress](../Web/index.html#lookup=AnalysisManager.TryIncrementAnalysisProgress) · [ResearchProjectDef.get_CanStartNow](../Web/index.html#lookup=ResearchProjectDef.get_CanStartNow)

[[RW 31 - Biotech mechs and waste#31.07|Related investigation 31.07 · Run boss calls, waves, rewards and unlocks]]

## 64.06

- [x] **Why does finishing mechtech send a boss warning before any boss appears?**

1. The colony finishes a Biotech research project that unlocks a boss caller building such as the mechband antenna or dish.
2. FinishProject iterates unlocked ThingDefs. The ThingDef forwards the research event to its CompProperties hooks. The caller component checks a positive game tick and both configured unlock text keys before building a neutral letter.
3. The letter identifies the callable boss, its configured killed-leavings rewards and the relevant caller building. This is discovery feedback. The boss spawns through a separate later use job and the bossgroup resolver.

**Exceptions and recovery**  An unlock processed at tick zero or missing either text key skips the letter. A letter does not bypass the later requirements for an available mechanoid faction, a mechanitor or the boss worker's own resolution gate.

**Evidence**  `ResearchManager.FinishProject, ThingDef.Notify_UnlockedByResearch, CompProperties_Useable_CallBossgroup.Notify_PostUnlockedByResearch, CompProperties_Useable_CallBossgroup.SendBossgroupDetailsLetter, CompUseEffect_CallBossgroup.CanBeUsedBy, CompUseEffect_CallBossgroup.CallBossgroup, Buildings_Misc.xml`

[Trace in browser](../Web/chains.html#64.06) · [ResearchManager.FinishProject](../Web/index.html#lookup=ResearchManager.FinishProject) · [ThingDef.Notify_UnlockedByResearch](../Web/index.html#lookup=ThingDef.Notify_UnlockedByResearch) · [CompProperties_Useable_CallBossgroup.Notify_PostUnlockedByResearch](../Web/index.html#lookup=CompProperties_Useable_CallBossgroup.Notify_PostUnlockedByResearch) · [CompProperties_Useable_CallBossgroup.SendBossgroupDetailsLetter](../Web/index.html#lookup=CompProperties_Useable_CallBossgroup.SendBossgroupDetailsLetter) · [CompUseEffect_CallBossgroup.CanBeUsedBy](../Web/index.html#lookup=CompUseEffect_CallBossgroup.CanBeUsedBy) · [CompUseEffect_CallBossgroup.CallBossgroup](../Web/index.html#lookup=CompUseEffect_CallBossgroup.CallBossgroup)

[[RW 31 - Biotech mechs and waste#31.07|Related investigation 31.07 · Run boss calls, waves, rewards and unlocks]]

## 64.07

- [x] **How does Philophagy pick and transfer a skill when both ritual pawns have different strengths?**

1. Research unlocks the Anomaly ritual. A completed invocation has an assigned invoker and target and one shard offering.
2. The ritual's final toil evaluates its quality curve, then selects the target's highest XP skill among skills enabled for both pawns. Near ties in the target within 0.01 XP prefer the invoker's higher XP skill. At half power the XML transfers 30% of the chosen target experience.
3. The toil adds and subtracts the same XP directly, targeting neither a work task nor a study bench. It adds shock, attacks the target's brain when present and records guilt and result letters. A prisoner who dies triggers the execution feedback branch.

**Exceptions and recovery**  No common eligible skill yields null and aborts the outcome before its state changes. Role assignment can fail beforehand, and the early target-only issue check is narrower than the two-pawn outcome filter.

**Evidence**  `PsychicRitualDef_Philophagy.CreateToils, PsychicRitualDef_Philophagy.BlockingIssues, PsychicRitualToil_Philophagy.Start, PsychicRitualToil_Philophagy.ApplyOutcome, PsychicRitualUtility.GetPhilophagySkillAndXpTransfer, PsychicRitualUtility.RegisterAsExecutionIfPrisoner, PsychicRituals.xml`

[Trace in browser](../Web/chains.html#64.07) · [PsychicRitualDef_Philophagy.CreateToils](../Web/index.html#lookup=PsychicRitualDef_Philophagy.CreateToils) · [PsychicRitualDef_Philophagy.BlockingIssues](../Web/index.html#lookup=PsychicRitualDef_Philophagy.BlockingIssues) · [PsychicRitualToil_Philophagy.Start](../Web/index.html#lookup=PsychicRitualToil_Philophagy.Start) · [PsychicRitualToil_Philophagy.ApplyOutcome](../Web/index.html#lookup=PsychicRitualToil_Philophagy.ApplyOutcome) · [PsychicRitualUtility.GetPhilophagySkillAndXpTransfer](../Web/index.html#lookup=PsychicRitualUtility.GetPhilophagySkillAndXpTransfer) · [PsychicRitualUtility.RegisterAsExecutionIfPrisoner](../Web/index.html#lookup=PsychicRitualUtility.RegisterAsExecutionIfPrisoner)

[[RW 32 - Anomaly#32.07|Related investigation 32.07 · Trace psychic ritual roles, quality, outcomes and failure]]

## 64.08

- [x] **Does Chronophagy age both pawns by the same amount when the invoker reaches the age floor?**

1. Chronophagy research is complete, 20 bioferrite have been offered, and both selected roles meet the age-13 check.
2. The outcome toil maps power through the one-to-25-year range, reverses the invoker's age with a floor at 13 and then passes the original years value to AgePawn for the target. For example a 15-year-old receiving nominally 10 years only loses two years, while the target still gains 10.
3. The invoker's age-reversal demand resets and eligible age-related hediffs may be removed. The target takes psychic brain damage based on their original age, runs birthday hediff checks for each whole year, receives shock and receives victim memories when those trackers exist.

**Exceptions and recovery**  A role under 13 blocks normal initiation. Missing pawns at outcome prevents application. Lethal brain damage is tracked separately from later aging death, with prisoner-execution consequences where applicable.

**Evidence**  `PsychicRitualDef_Chronophagy.BlockingIssues, PsychicRitualDef_Chronophagy.CreateToils, PsychicRitualToil_Chronophagy.Start, PsychicRitualToil_Chronophagy.ReverseAgePawn, PsychicRitualToil_Chronophagy.AgePawn, AgeInjuryUtility.RandomHediffsToGainOnBirthday, PsychicRituals.xml`

[Trace in browser](../Web/chains.html#64.08) · [PsychicRitualDef_Chronophagy.BlockingIssues](../Web/index.html#lookup=PsychicRitualDef_Chronophagy.BlockingIssues) · [PsychicRitualDef_Chronophagy.CreateToils](../Web/index.html#lookup=PsychicRitualDef_Chronophagy.CreateToils) · [PsychicRitualToil_Chronophagy.Start](../Web/index.html#lookup=PsychicRitualToil_Chronophagy.Start) · [PsychicRitualToil_Chronophagy.ReverseAgePawn](../Web/index.html#lookup=PsychicRitualToil_Chronophagy.ReverseAgePawn) · [PsychicRitualToil_Chronophagy.AgePawn](../Web/index.html#lookup=PsychicRitualToil_Chronophagy.AgePawn) · [AgeInjuryUtility.RandomHediffsToGainOnBirthday](../Web/index.html#lookup=AgeInjuryUtility.RandomHediffsToGainOnBirthday)

[[RW 32 - Anomaly#32.07|Related investigation 32.07 · Trace psychic ritual roles, quality, outcomes and failure]]

