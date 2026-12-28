# Research and progression

<!-- chains start -->
**Follow the simulation**

- [[RW 59 - World events and travel#59.01|59.01 · How does a long-range scanner create a mineable world site?]]
- [[RW 64 - Knowledge and unlocks#64.01|64.01 · What does a techprof subpersona core finish when its use job completes?]]
- [[RW 64 - Knowledge and unlocks#64.02|64.02 · Can a queued techprint be consumed after its project becomes researched?]]
- [[RW 64 - Knowledge and unlocks#64.04|64.04 · Can an Anomaly research book finish a project outside the colony's selected study topic?]]
- [[RW 80 - Interface and settings#80.01|80.01 · Can the research search find a project by an item it unlocks?]]
- [[RW 80 - Interface and settings#80.02|80.02 · Can research start when it unlocks structures the colony's ideologies cannot design?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - colony|Related chapter]] · 4 of 5 resolved

## 21.01

- [x] **Trace prerequisites, tech level and research points**

Visible and hidden prerequisites must finish. Incoming research work is multiplied by 0.00825 and difficulty speed, then divided by the faction tech cost factor.

Cost factor is 1 plus 0.5 per tech tier below the project's level capped at tier 4. The researcher amount is multiplied by storyteller research speed and divided by cost factor. One effective tier of difference at 80% difficulty yields 0.8/1.5 = 53.33% of the input before subsequent researcher-independent constants.

**Sources**  
ResearchProjectDef.PrerequisitesCompleted; ResearchProjectDef.CostFactor; ResearchManager.ResearchPerformed  
ResearchProjectDef.CostFactor, ResearchManager.ResearchPerformed, ResearchProjectDef.ProgressApparent

**Resolved** · Traced

## 21.02

- [x] **Compare benches, facilities, researcher availability and books**

Project eligibility can require a particular bench and linked facilities. Pawn work assignment then checks access to that bench. Knowledge-category projects have distinct book-related data from bench work.

Books and a bench are distinct acquisition paths. The bench is checked against the project and linked facilities. A book can award knowledge or research through reading properties without reserving a particular research bench. Benches with the wrong required building definition are rejected before power and linked-facility checks. A powered-off bench can still satisfy structural project availability, but work requires an actually usable bench. Books enter progress through reading and can carry their own project list independently of bench availability. ReadingOutcomeDoerGainResearch adds each visible unfinished title's configured progress times reading factor. Book content selection draws from eligible project defs and in the default branch requires completed prerequisites. The reading update does not route through WorkGiver_Researcher or reserve a bench.

**Sources**  
ResearchProjectDef.CanBeResearchedAt; WorkGiver_Researcher; ResearchProjectDef.knowledgeCategory  
ResearchProjectDef.CanBeResearchedAt, WorkGiver_Researcher.HasJobOnThing, ResearchManager.AddProgress, ResearchProjectDef.CanBeResearchedAt, ResearchProjectDef.PlayerHasAnyAppropriateResearchBench, ResearchManager.AddProgress, ReadingOutcomeDoerGainResearch.OnReadingTick, BookOutcomeProperties_GainResearch.DoerClass

**Resolved** · Traced

## 21.03

- [x] **Test gated projects, techprints and specialist research**

CanStartNow gates techprints, required analyses, a mechanitor and any required grav engine inspection. A techprint is applied through ResearchManager.

CanStartNow checks finished status, prerequisites, techprint requirement, bench, mechanitor, analyzed things and hidden state before inspecting the final inspection gate. Presence of a bench cannot satisfy techprints. TechprintCount is zero when the Royalty availability test fails. Below the required techprint count, applying a techprint adds one and reports whether it unlocked the requirement. At the threshold, an extra print for unfinished positive-base-cost research grants half its remaining base progress. Odyssey's grav engine inspection gate separately reads gravEngineInspected when required.

**Sources**  
ResearchProjectDef.CanStartNow; ResearchProjectDef.InspectionRequirementsMet; ResearchManager.ApplyTechprint  
ResearchProjectDef.CanStartNow, ResearchProjectDef.TechprintCount, ResearchProjectDef.TechprintRequirementMet, ResearchManager.ApplyTechprint, ResearchManager.ApplyTechprint, ResearchProjectDef.InspectionRequirementsMet, ResearchProjectDef.CanStartNow

**Resolved** · Traced

## 21.04

- [x] **Check discovery, unlock notifications and substitutions**

Project completion flows through ResearchManager, updates effects and sends a completion signal. A project definition can specify its own discovery letter, unlock text and output links.

FinishProject has a discovery-letter branch using the project's custom title and text. Unlocked definitions are a separate computed list. A project announcement can therefore differ from the set of concrete recipes or buildings made available. FinishProject recursively finishes missing prerequisites, fills missing techprint counts and force-completes required analyses before storing completion. Its discovery-letter path is independent of the list of newly unlocked defs. Discovery letters require a configured title, completion lettering enabled and the difficulty predicate to allow the letter. Bench selection uses exact required ThingDef and active facilities, not a broad technology tier. For example Royalty's Implants project file names HiTechResearchBench where that explicit requirement applies. Reading research can use its own progress path instead of reserving a substitute bench.

**Sources**  
ResearchManager.FinishProject; ResearchProjectDef.discoveredLetterText; ResearchProjectDef.UnlockedDefs  
ResearchManager.FinishProject, ResearchProjectDef.UnlockedDefs, ResearchManager.FinishProject, ResearchProjectDef.UnlockedDefs, ResearchManager.FinishProject, ResearchProjectDef.CanBeResearchedAt, ResearchProjects_Implants.xml, ReadingOutcomeDoerGainResearch.OnReadingTick

**Resolved** · Traced

## 21.05

- [ ] **Measure critical shortages during progression**

Meeting project gates and making actual progress are separate. A selected project can stall when no eligible bench or worker can contribute, and apparent cost can vary by faction tech level.

Project selection eligibility and worker eligibility are separate. Even after the bench requirements pass, a researcher needs a viable work target. Only performed research reaches the progress calculation, so queue state cannot establish actual throughput. The project checks whether some appropriate bench exists with bench power ignored. The worker path evaluates the selected bench under actual power status. The colony may therefore keep a project available while every unpowered bench rejects work. Missing an active facility can fail both structural and runtime checks. Project selection checks for benches ignoring power, while actual work assignment checks the usable bench and available working pawn. Removing active required facilities or all usable benches thus blocks work even when the project remains selected.

**Sources**  
ResearchProjectDef.PlayerHasAnyAppropriateResearchBench; WorkGiver_Researcher; ResearchManager.ResearchPerformed  
ResearchProjectDef.PlayerHasAnyAppropriateResearchBench, WorkGiver_Researcher.HasJobOnThing, ResearchManager.ResearchPerformed, ResearchProjectDef.PlayerHasAnyAppropriateResearchBench, ResearchProjectDef.CanBeResearchedAt, ResearchProjectDef.PlayerHasAnyAppropriateResearchBench, ResearchProjectDef.CanBeResearchedAt, WorkGiver_Researcher.HasJobOnThing

**Still open**  
Aggregate shortage duration depends on colonist availability, scheduling and map access.

