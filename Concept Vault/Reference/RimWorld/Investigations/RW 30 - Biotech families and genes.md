# Biotech families and genes

<!-- chains start -->
**Follow the simulation**

- [[RW 54 - Expansion interactions#54.03|54.03 · What changes an Ideology growth-vat precept thought in a Biotech colony?]]
- [[RW 56 - Care and relationships#56.01|56.01 · How does a hungry baby's feed source change who moves or consumes supplies?]]
- [[RW 56 - Care and relationships#56.02|56.02 · How does an urgent childcare job pick a safer place if the crib is too cold?]]
- [[RW 56 - Care and relationships#56.03|56.03 · How do a child's birthday options become actual passions, and what if a gene suppresses one?]]
- [[RW 65 - Guests and captivity#65.06|65.06 · What makes a permitted prisoner bloodfeed consume hemogen and change recruitment resistance?]]
- [[RW 68 - Character and health controls#68.05|68.05 · How does choosing a specific xenogerm replace the old patient's surgery queue?]]
- [[RW 74 - Social and ritual decisions#74.06|74.06 · Does the Social-card pregnancy switch belong to one pawn or the pair?]]
- [[RW 78 - Genetics and appearance#78.01|78.01 · What is saved when the custom xenotype editor accepts a design?]]
- [[RW 78 - Genetics and appearance#78.02|78.02 · How can an editor show selected genes that do not count toward the biostat totals?]]
- [[RW 78 - Genetics and appearance#78.03|78.03 · Can a loaded xenogerm design start assembly without every pack in its saved template?]]
- [[RW 78 - Genetics and appearance#78.04|78.04 · What can make the xenogerm assembler accept a plan but wait or cancel after starting?]]
- [[RW 78 - Genetics and appearance#78.05|78.05 · Why can a gene still appear in the inspection panel while contributing zero to totals?]]
- [[RW 78 - Genetics and appearance#78.06|78.06 · What happens to a held ovum if genetic assignment fails at fertilization?]]
- [[RW 78 - Genetics and appearance#78.07|78.07 · How does selecting a surrogate bind an embryo item to one surgery, and what can fail after selection?]]
- [[RW 78 - Genetics and appearance#78.08|78.08 · Which growth vat is chosen for a loose embryo, and what happens if power or food runs out?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 44 - Needs and life events#44.01|44.01 · How does the Kill Thirst gene refill its need, and can a shooting kill satisfy it?]]
- [[RW new 47 - Expansion mechanics#47.05|47.05 · How does a Biotech growth vat age a child and what happens if its supplies fail?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - biotech|Related chapter]] · 7 of 7 resolved

## 30.01

- [x] **Trace fertility, pregnancy, childbirth and infant care**

Partner pregnancy chance, implantation chance and birth quality use distinct calculations. Birth outcome takes assigned doctor, genetic contributors and the birther, so IVF and ordinary pregnancy can share birth handling while sourcing genes differently.

Partner pregnancy multiplies the shared base chance by the relationship approach. Holding fertility fixed, Trying produces 16 times the Avoiding result because the factors are four and one quarter. IVF and delivery quality use other functions. Natural pregnancy uses both partners' fertility and their pregnancy-approach multiplier. Implantation instead uses twice the surrogate's fertility clamped to 1. Birth passes genetic mother, birther and father separately and notifies quests on completion. Afterward, an ordinary autonomous breastfeed requires eligible mother and baby, ability to auto-breastfeed and a valid carrying interaction, plus the baby's Childcare autofeed setting for that caregiver. The bottle-feed branch instead finds eligible baby food and issues a job or reports NoBabyFood. The partner chance multiplies both fertility stats and the female pawn's selected pregnancy-approach factor, with no fertility if children are disabled or the pawn is sterile. The separate embryo implant calculation doubles surrogate fertility and clamps to 1, so an otherwise eligible surrogate at 0.7 gives 1. Birth quality uses ritual assignments that force the mother role; genetic mother and birther are distinct inputs to birth processing.

**Sources**  
PregnancyUtility.PregnancyChanceForPartners / PregnancyChanceImplantEmbryo / ApplyBirthOutcome  
PregnancyUtility.PregnancyChanceForPartners, PregnancyUtility.GetPregnancyChanceFactor, PregnancyUtility.GetBirthQualityFor, PregnancyUtility.PregnancyChanceForPartners, PregnancyChanceImplantEmbryo and ApplyBirthOutcome, ChildcareUtility.CanMomAutoBreastfeedBabyNow, WorkGiver_Breastfeed.JobOnThing, WorkGiver_BottleFeedBaby.JobOnThing, PregnancyUtility.PregnancyChanceForPawn, PregnancyChanceForPartners, PregnancyChanceImplantEmbryo, RitualAssignmentsForBirth and ApplyBirthOutcome

**Resolved** · Traced

## 30.02

- [x] **Follow learning, school, growth moments and age restrictions**

Learning is a need used by eligible children. Growth points accrue with learning and aging factors. Tier boundaries are 30, 55, 80, 100, 120, 135, 150 and 162.

The learning need selects colonist children. The learning think node requires an assignment allowing joy and a child with a learning tracker, after the first 5,000 ticks. The job giver starts an activity below 95%, and ordinary learning can finish at 99.9%. A desk with three connected blackboards gives 1.6 times effective learning speed. At a fixed learning level of 0.5 with aging multiplier 1, an under-seven child earns 0.375 points per day. From age seven the formula gives 0.5, and a vat instead returns a fixed two. Growth moments occur at ages 7, 10 and 13, and a 150-point threshold gives two passion increases and four skill choices.

**Sources**  
Need_Learning.NeedInterval, Pawn_AgeTracker.GrowthPointsPerDay, GrowthUtility.GrowthTiers  
Biotech/Defs/NeedDefs/Needs.xml, ThinkNode_Priority_Learn.GetPriority, JobGiver_Learn.TryGiveJob, LearningUtility.SchoolDeskLearningRate, LearningUtility.LearningSatisfied, Pawn_AgeTracker.GrowthPointsPerDay, GrowthUtility.GrowthTiers

**Resolved** · Traced

## 30.03

- [x] **Compare germline, implanted and overridden genes**

The gene tracker separates endogenes and xenogenes, and references can remain even while their effects are overridden. HasGene and HasActiveGene answer different questions for the same pawn.

The tracker holds germline endogenes and implanted xenogenes separately. For two ordinary conflicting genes of different types, the xenogene overrides the endogene. Matching types are ordered by the global gene order. The losing definition can still be present and HasActiveGene returns only active matches. Removing the winner can restore a retained endogene on recomputation. Random-choice genes skip the ordinary pairwise override branch.

**Sources**  
Pawn_GeneTracker.Endogenes / Xenogenes / HasActiveGene / CheckForOverrides  
Pawn_GeneTracker.CheckForOverrides, Pawn_GeneTracker.HasActiveGene, GeneUtility.Overrides, Verse.Gene.OverrideBy

**Resolved** · Traced

## 30.04

- [x] **Test inheritance conflicts, metabolism and complexity**

With eligible contributors, one-parent membership gives a base 0.5 inheritance chance. Shared membership gives base 1.0. Assignment can retry up to 50 times. Metabolism and complexity are separate gene-set values.

The ordinary parental inheritance pool enumerates endogenes and excludes melanin and genes with positive archite cost from that pool. A shared eligible entry starts at certainty but can encounter conflict resolution or metabolism retries. Metabolism is separate from gene assembler complexity. Standard inheritance pools parental endogenes, excluding melanin and archite genes from the ordinary random draws. Shared genes move from 0.5 draw probability to 1. After applying conflict overrides, only active inherited candidates contribute to the −5 through +5 metabolic constraint. Fifty failed draws report failure. Skin color is added through its own parent-color selection afterward. Genepack creation work uses complexity, a separate sum with its own curve.

**Sources**  
PregnancyUtility.GetInheritedGenes / MaxGeneAssignmentTries, GeneDef.biostatMet / biostatCpx  
PregnancyUtility.GetInheritedGenes, Verse.GeneDef.biostatArc, Building_GeneAssembler.TotalGCX, PregnancyUtility.GetInheritedGenes, GeneTuning.BiostatRange and ComplexityToCreationHoursCurve

**Resolved** · Traced

## 30.05

- [x] **Trace extraction, storage, assembly and implantation**

Normal extraction has a 30,000-tick nominal duration and can add regrowth. Assembler work scales by complexity, builds a xenogerm from selected packs and consumes the required archite capsules on finish.

Gene extraction refuses an unpowered or occupied machine and requires applicable extractable genes. Assembler work is the complexity curve in hours times 2,500 ticks and its completion consumes archites across stacks. Selection and duration are therefore independent checks. The gene assembler enumerates packs from linked facilities containing CompGenepackContainer, with different options for powered and unpowered facilities. Its new order availability requires at least one powered-accessible pack. Successful implant surgery uses the selected bill xenogerm. It refreshes XenogermReplicating, resets base xenotype to Baseliner, loads the assembled name and icon, then adds the selected genes as xenogenes. Failed surgery does not enter that success branch. Extraction progresses for 30,000 powered ticks and ejects after the accumulated unpowered timer reaches 60,000 ticks. Successful extraction schedules a 12–20 day regrowing interval. An assembler with total complexity 8 requires 8 hours or 20,000 work units. Finish creates a xenogerm from selected packs, consumes required archite capsules and resets. Installed bank eligibility is filtered separately from comp extraction and manual implantation.

**Sources**  
Building_GeneExtractor.CanAcceptPawn / Finish, Building_GeneAssembler.Start / Finish / GetGenepacks  
Building_GeneExtractor.CanAcceptPawn, Building_GeneAssembler.Start, Building_GeneAssembler.Finish, Building_GeneExtractor.Finish, Building_GeneAssembler.GetGenepacks, Start and Finish, Recipe_ImplantXenogerm.ApplyOnPawn, GeneUtility.ImplantXenogermItem and UpdateXenogermReplication, Building_GeneExtractor.Tick and Finish, GeneTuning.GeneExtractorRegrowingDurationDaysRange and ComplexityToCreationHoursCurve, Building_GeneAssembler.Start, Finish and GetGenepacks

**Resolved** · Traced

## 30.06

- [x] **Follow xenotype-specific needs and abilities**

Active genes may enable or disable a need, and abilities can come from individual gene definitions. The pawn's xenotype label and list membership do not alone guarantee either effect.

Need caches contain active gene effects keyed by NeedDef and are rebuilt by RecacheNeeds. An overridden gene is skipped. During the needs check, a gene disabling a need can reject it early, while an active enabling gene can satisfy a need's gene-only gate. AddOrRemoveNeedsAsAppropriate applies that verdict to actual tracker contents. A xenotype display label alone does none of this. Sanguophage defines Hemogenic and Deathrest, which respectively provide a gene resource and a need. The pawn gene tracker rebuilds need caches from active genes and separately grants abilities supplied by gene defs. A gene present in an overridden state does not enable that need, even if the xenotype name and UI gene list are unchanged.

**Sources**  
Pawn_GeneTracker.TryGetNeedEnablingGene / TryGetNeedDisablingGene / HasActiveGene, GeneDefs_Abilities.xml  
Pawn_GeneTracker.RecacheNeeds, Pawn_NeedsTracker.ShouldHaveNeed, Pawn_NeedsTracker.AddOrRemoveNeedsAsAppropriate, XenotypeDefs.xml, GeneDefs_Sanguophage.xml, Pawn_GeneTracker.RecacheNeeds and HasActiveGene, Pawn_NeedsTracker.ShouldHaveNeed

**Resolved** · Traced

## 30.07

- [x] **Test hemogen, deathrest, gene regrowth and resurrection conditions**

Hemogen uses a gene resource with ingestion and periodic updates. Deathrest duration is 240,000 base ticks divided by efficiency. Deathrest and death-refusal resurrection are separate mechanisms with different checks.

At efficiency two, the minimum duration rounds to 120,000 ticks and completion fraction reaches one there. Before completion a manual wake can take the exhaustion-confirmation route. Critical sanguophage condition disables the wake command independently of the countdown. Hemogen food automation wants a dose below its configured target. Deathrest pauses the duration counter when paused; eligible binding equipment changes the 240,000-tick base. Deathless can replace fatal health state with deathrest or coma only if the brain exists, is present and retains positive part health. Xenogerm implantation refreshes the replicating hediff separately. Death Refusal is a different hediff: it consumes a use, starts a three-second resurrection timer and uses the corpse for resurrection effects. Hemogen food automation runs when current value is below target. A deathrest efficiency of 1.25 reduces the 240,000-tick target to 192,000 ticks, and paused rest does not increment its timer. Binding buildings contribute multiplicatively only when eligible to gain presence. Death refusal instead stores remaining uses and its own corpse resurrection timer.

**Sources**  
Gene_Hemogen.Notify_IngestedThing / TickInterval, Gene_Deathrest.MinDeathrestTicks / TickDeathresting, DeathRefusalUtility  
Gene_Deathrest.MinDeathrestTicks, Gene_Deathrest.DeathrestPercent, Gene_Deathrest.GetGizmos, SanguophageUtility.ShouldBeDeathrestingOrInComaInsteadOfDead, Gene_Hemogen.ShouldConsumeHemogenNow, Gene_Deathrest.MinDeathrestTicks and TickDeathresting, SanguophageUtility.ShouldBeDeathrestingOrInComaInsteadOfDead, GeneUtility.UpdateXenogermReplication, Hediff_DeathRefusal, Gene_Hemogen.ShouldConsumeHemogenNow, Gene_Deathrest.DeathrestEfficiency and TickDeathresting, Hediff_DeathRefusal.ExposeData and TickInterval

**Resolved** · Traced

