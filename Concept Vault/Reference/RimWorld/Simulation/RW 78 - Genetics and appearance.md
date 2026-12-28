# Genetics and appearance

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 78 - Genetics and appearance#78.01|78.01 · What is saved when the custom xenotype editor accepts a design?]]
- [[RW 78 - Genetics and appearance#78.02|78.02 · How can an editor show selected genes that do not count toward the biostat totals?]]
- [[RW 78 - Genetics and appearance#78.03|78.03 · Can a loaded xenogerm design start assembly without every pack in its saved template?]]
- [[RW 78 - Genetics and appearance#78.04|78.04 · What can make the xenogerm assembler accept a plan but wait or cancel after starting?]]
- [[RW 78 - Genetics and appearance#78.05|78.05 · Why can a gene still appear in the inspection panel while contributing zero to totals?]]
- [[RW 78 - Genetics and appearance#78.06|78.06 · What happens to a held ovum if genetic assignment fails at fertilization?]]
- [[RW 78 - Genetics and appearance#78.07|78.07 · How does selecting a surrogate bind an embryo item to one surgery, and what can fail after selection?]]
- [[RW 78 - Genetics and appearance#78.08|78.08 · Which growth vat is chosen for a loose embryo, and what happens if power or food runs out?]]
- [[RW 78 - Genetics and appearance#78.09|78.09 · When does a change in condition severity force health and mood to refresh?]]
- [[RW 78 - Genetics and appearance#78.10|78.10 · Can a hidden condition progress before it appears and when will doctors consider it?]]
- [[RW 78 - Genetics and appearance#78.11|78.11 · When do new traits suppress existing traits, and what keeps a trait suppressed after a gene changes?]]
- [[RW 78 - Genetics and appearance#78.12|78.12 · Does accepting a haircut or tattoo commit it immediately, and why can the hair color lag behind?]]
- [[RW 78 - Genetics and appearance#78.13|78.13 · How does an apparel color picked in the styling dialog become actual dyed clothing?]]

## 78.01

- [x] **What is saved when the custom xenotype editor accepts a design?**

1. The editor holds selected gene definitions, name, icon and inheritable flag in its current window.
2. Acceptance checks base constraints, nonempty genes, conflicting deterministic groups, file count under 200 and a tutorial violence constraint for applicable starter requests. AcceptInner builds a CustomXenotype, trims its name and sanitizes the filename.
3. The game queues a local xenotype file save. In starting pawn context it clears the forced built-in xenotype and writes this custom one to the generation request, then invokes the caller callback. This is a template save, not a direct gene implant on the current pawn.

**Exceptions and recovery**  Rejected validation leaves the design unsaved. With ignoreRestrictions the dialog can require a save-anyway confirmation for archite inheritance or out-of-range metabolism. Canceling that confirmation skips AcceptInner.

**Evidence**  `Dialog_CreateXenotype.CanAccept, Dialog_CreateXenotype.GetWarnings, Dialog_CreateXenotype.Accept, Dialog_CreateXenotype.AcceptInner, GameDataSaveLoader.SaveXenotype, StartingPawnUtility.SetGenerationRequest`

[Trace in browser](../Web/chains.html#78.01) · [Dialog_CreateXenotype.CanAccept](../Web/index.html#lookup=Dialog_CreateXenotype.CanAccept) · [Dialog_CreateXenotype.GetWarnings](../Web/index.html#lookup=Dialog_CreateXenotype.GetWarnings) · [Dialog_CreateXenotype.Accept](../Web/index.html#lookup=Dialog_CreateXenotype.Accept) · [Dialog_CreateXenotype.AcceptInner](../Web/index.html#lookup=Dialog_CreateXenotype.AcceptInner) · [GameDataSaveLoader.SaveXenotype](../Web/index.html#lookup=GameDataSaveLoader.SaveXenotype) · [StartingPawnUtility.SetGenerationRequest](../Web/index.html#lookup=StartingPawnUtility.SetGenerationRequest)

[[RW 30 - Biotech families and genes#30.03|Related investigation 30.03 · Compare germline, implanted and overridden genes]]

## 78.02

- [x] **How can an editor show selected genes that do not count toward the biostat totals?**

1. A selected raw list can contain duplicates or multiple conflicting gene definitions.
2. OnGenesChanged clears prior caches and groups random-choice conflicts separately from deterministic groups. For deterministic conflicts, the earliest gene in GenesInOrder is displayed as the winner and later genes are marked overridden. Overall complexity, metabolism and archite totals sum distinct genes returned by NonOverriddenGenes.
3. The preview can retain selected icons while excluding their inactive cost contributions. The shared accept gate independently rejects missing prerequisite definitions and metabolism below its minimum. A custom xenotype dialog also rejects deterministic conflict groups under normal restrictions.

**Exceptions and recovery**  Random-choice groups are separate from the leftmost-choice display. Neither the number of visible icons nor a passed prerequisite check proves that each selected gene will contribute an active effect.

**Evidence**  `Dialog_CreateXenotype.OnGenesChanged, GeneCreationDialogBase.OnGenesChanged, GeneCreationDialogBase.WithinAcceptableBiostatLimits, GeneCreationDialogBase.CanAccept, Dialog_CreateXenotype.CanAccept`

[Trace in browser](../Web/chains.html#78.02) · [Dialog_CreateXenotype.OnGenesChanged](../Web/index.html#lookup=Dialog_CreateXenotype.OnGenesChanged) · [GeneCreationDialogBase.OnGenesChanged](../Web/index.html#lookup=GeneCreationDialogBase.OnGenesChanged) · [GeneCreationDialogBase.WithinAcceptableBiostatLimits](../Web/index.html#lookup=GeneCreationDialogBase.WithinAcceptableBiostatLimits) · [GeneCreationDialogBase.CanAccept](../Web/index.html#lookup=GeneCreationDialogBase.CanAccept) · [Dialog_CreateXenotype.CanAccept](../Web/index.html#lookup=Dialog_CreateXenotype.CanAccept)

[[RW 30 - Biotech families and genes#30.04|Related investigation 30.04 · Test inheritance conflicts, metabolism and complexity]]

## 78.03

- [x] **Can a loaded xenogerm design start assembly without every pack in its saved template?**

1. The recombination editor loads a custom xenogerm design made of saved gene sets. Current genebank inventory may differ from the saved design.
2. The load callback finds library packs matching the saved sets, replaces the selected object list with those matches and recalculates aggregate stats. It identifies each saved set that did not match an available pack.
3. The dialog reports missing packs and leaves only the matched selections in the working plan. Accept later uses those actual selected pack references. It does not materialize missing packs or reserve the saved definitions themselves.

**Exceptions and recovery**  An empty matched list cannot be accepted. Partial matches can change metabolism, complexity, archites or prerequisite coverage, which are checked against the currently selected plan.

**Evidence**  `Dialog_CreateXenogerm.DrawSearchRect, CustomXenogermUtility.GetMatchingGenepacks, GeneSet.Matches, GeneCreationDialogBase.OnGenesChanged, Dialog_CreateXenogerm.CanAccept`

[Trace in browser](../Web/chains.html#78.03) · [Dialog_CreateXenogerm.DrawSearchRect](../Web/index.html#lookup=Dialog_CreateXenogerm.DrawSearchRect) · [CustomXenogermUtility.GetMatchingGenepacks](../Web/index.html#lookup=CustomXenogermUtility.GetMatchingGenepacks) · [GeneSet.Matches](../Web/index.html#lookup=GeneSet.Matches) · [GeneCreationDialogBase.OnGenesChanged](../Web/index.html#lookup=GeneCreationDialogBase.OnGenesChanged) · [Dialog_CreateXenogerm.CanAccept](../Web/index.html#lookup=Dialog_CreateXenogerm.CanAccept)

[[RW 30 - Biotech families and genes#30.05|Related investigation 30.05 · Trace extraction, storage, assembly and implantation]]

## 78.04

- [x] **What can make the xenogerm assembler accept a plan but wait or cancel after starting?**

1. The UI checks real selected packs, current maximum complexity and Archogenetics for an archite-bearing recipe. It counts the visible archite capsules on the map, independently of whether those capsules are already held by the machine.
2. StartAssembly passes the selected pack objects, name, icon and required archite count. The assembler resets old progress before recording a new plan and derives work requirement from complexity. Choosing to replace an in-progress plan requires confirmation.
3. The operation records a new pending work state. Actual work and finish handle physical capsule availability and use. Missing or no longer connected pack sources can make CheckAllContainersValid cancel and reset the plan.

**Exceptions and recovery**  A visible capsule total does not by itself establish a reachable or delivered stack. Declining the replacement confirmation retains the existing project. Caps, research, missing prerequisites or missing capsules can reject acceptance before anything starts.

**Evidence**  `Dialog_CreateXenogerm.CanAccept, Dialog_CreateXenogerm.ColonyHasEnoughArchites, Dialog_CreateXenogerm.Accept, Dialog_CreateXenogerm.StartAssembly, Building_GeneAssembler.Start, Building_GeneAssembler.CheckAllContainersValid, Building_GeneAssembler.Finish`

[Trace in browser](../Web/chains.html#78.04) · [Dialog_CreateXenogerm.CanAccept](../Web/index.html#lookup=Dialog_CreateXenogerm.CanAccept) · [Dialog_CreateXenogerm.ColonyHasEnoughArchites](../Web/index.html#lookup=Dialog_CreateXenogerm.ColonyHasEnoughArchites) · [Dialog_CreateXenogerm.Accept](../Web/index.html#lookup=Dialog_CreateXenogerm.Accept) · [Dialog_CreateXenogerm.StartAssembly](../Web/index.html#lookup=Dialog_CreateXenogerm.StartAssembly) · [Building_GeneAssembler.Start](../Web/index.html#lookup=Building_GeneAssembler.Start) · [Building_GeneAssembler.CheckAllContainersValid](../Web/index.html#lookup=Building_GeneAssembler.CheckAllContainersValid) · [Building_GeneAssembler.Finish](../Web/index.html#lookup=Building_GeneAssembler.Finish)

[[RW 30 - Biotech families and genes#30.05|Related investigation 30.05 · Trace extraction, storage, assembly and implantation]]

## 78.05

- [x] **Why can a gene still appear in the inspection panel while contributing zero to totals?**

1. Inspection accepts a pawn, a gene-set holder such as a pack or embryo, or a supplied pregnancy gene set.
2. For a pawn the panel recaches endogenes and xenogenes separately. It retains overridden entries in the section but only adds biostats for the non-overridden ones. If another endogene supplies a skin-color override it omits the melanin entries from that display pass.
3. Rendering distinguishes pawn endogene and xenogene sections. Embryos and the supplied pregnancy-gene view use the endogene visual category, while an ordinary pack uses xenogene styling. The rendering decision does not change inherited membership.

**Exceptions and recovery**  A gene's presence in the detail panel does not establish its active contribution. Absence of the ordinary melanin tile under a skin override also does not show that the underlying gene was deleted.

**Evidence**  `GeneUIUtility.DrawGenesInfo, GeneUIUtility.DrawGeneSections, GeneUIUtility.RecacheGenes, GeneUIUtility.DrawGene, GeneUIUtility.DrawGeneDef`

[Trace in browser](../Web/chains.html#78.05) · [GeneUIUtility.DrawGenesInfo](../Web/index.html#lookup=GeneUIUtility.DrawGenesInfo) · [GeneUIUtility.DrawGeneSections](../Web/index.html#lookup=GeneUIUtility.DrawGeneSections) · [GeneUIUtility.RecacheGenes](../Web/index.html#lookup=GeneUIUtility.RecacheGenes) · [GeneUIUtility.DrawGene](../Web/index.html#lookup=GeneUIUtility.DrawGene) · [GeneUIUtility.DrawGeneDef](../Web/index.html#lookup=GeneUIUtility.DrawGeneDef)

[[RW 30 - Biotech families and genes#30.03|Related investigation 30.03 · Compare germline, implanted and overridden genes]]

## 78.06

- [x] **What happens to a held ovum if genetic assignment fails at fertilization?**

1. A Biotech ovum gizmo builds options for spawned male colonists. The chosen pawn must reach it, be at least 14, fertile and able to manipulate.
2. The driver reserves and approaches the specific ovum, carries it and waits 180 ticks. The final action calls HumanOvum.ProduceEmbryo with the fertilizing pawn. The proposed embryo's stored source pawns feed TryPopulateGenes.
3. An embryo with a valid gene set is placed nearby and the carried ovum is destroyed. An invalid gene assignment destroys the provisional embryo and returns null. The driver's success-only ovum destruction is skipped in that branch.

**Exceptions and recovery**  Canceling or losing the source before the final step performs neither mutation. An incompatible inheritance result can report metabolic limits and leave the ovum available for a later legal attempt.

**Evidence**  `HumanOvum.GetGizmos, HumanOvum.CanFertilizeReport, HumanOvum.ProduceEmbryo, JobDriver_FertilizeOvum.MakeNewToils, HumanEmbryo.TryPopulateGenes, PregnancyUtility.GetInheritedGeneSet`

[Trace in browser](../Web/chains.html#78.06) · [HumanOvum.GetGizmos](../Web/index.html#lookup=HumanOvum.GetGizmos) · [HumanOvum.CanFertilizeReport](../Web/index.html#lookup=HumanOvum.CanFertilizeReport) · [HumanOvum.ProduceEmbryo](../Web/index.html#lookup=HumanOvum.ProduceEmbryo) · [JobDriver_FertilizeOvum.MakeNewToils](../Web/index.html#lookup=JobDriver_FertilizeOvum.MakeNewToils) · [HumanEmbryo.TryPopulateGenes](../Web/index.html#lookup=HumanEmbryo.TryPopulateGenes) · [PregnancyUtility.GetInheritedGeneSet](../Web/index.html#lookup=PregnancyUtility.GetInheritedGeneSet)

[[RW 30 - Biotech families and genes#30.04|Related investigation 30.04 · Test inheritance conflicts, metabolism and complexity]]

## 78.07

- [x] **How does selecting a surrogate bind an embryo item to one surgery, and what can fail after selection?**

1. The embryo gizmo offers potential surrogates only when children are allowed and it has a held map. The candidate check excludes nonfemale pawns, quest lodgers, reserved patients, a patient with another implant bill, biological age below 16, pregnancy and sterility.
2. The selection callback prepares an ImplantEmbryo surgery bill with that embryo as a unique required ingredient. A displayed implantation chance below 100% requires another confirmation first. The embryo stores the selected patient reference and can later clear it by deleting its matching bill.
3. The operation receives this embryo’s stored mother, father and gene set. After the surgery succeeds, a separate fertility roll can add pregnancy and transfer those sources to its hediff. Choosing a surrogate does not replace the genetic parents.

**Exceptions and recovery**  Cancel can delete the specific queued bill and clear the embryo target. If the surgeon later fails or the implantation roll fails, an accepted assignment does not produce pregnancy. A missing embryo in the surgery input triggers the warning path.

**Evidence**  `HumanEmbryo.GetGizmos, HumanEmbryo.CanImplantReport, HumanEmbryo.CanImplantFloatOption, HumanEmbryo.ImplantPawnValid, HealthCardUtility.CreateSurgeryBill, Recipe_ImplantEmbryo.ApplyOnPawn, PregnancyUtility.PregnancyChanceImplantEmbryo`

[Trace in browser](../Web/chains.html#78.07) · [HumanEmbryo.GetGizmos](../Web/index.html#lookup=HumanEmbryo.GetGizmos) · [HumanEmbryo.CanImplantReport](../Web/index.html#lookup=HumanEmbryo.CanImplantReport) · [HumanEmbryo.CanImplantFloatOption](../Web/index.html#lookup=HumanEmbryo.CanImplantFloatOption) · [HumanEmbryo.ImplantPawnValid](../Web/index.html#lookup=HumanEmbryo.ImplantPawnValid) · [HealthCardUtility.CreateSurgeryBill](../Web/index.html#lookup=HealthCardUtility.CreateSurgeryBill) · [Recipe_ImplantEmbryo.ApplyOnPawn](../Web/index.html#lookup=Recipe_ImplantEmbryo.ApplyOnPawn) · [PregnancyUtility.PregnancyChanceImplantEmbryo](../Web/index.html#lookup=PregnancyUtility.PregnancyChanceImplantEmbryo)

[[RW 30 - Biotech families and genes#30.01|Related investigation 30.01 · Trace fertility, pregnancy, childbirth and infant care]]

## 78.08

- [x] **Which growth vat is chosen for a loose embryo, and what happens if power or food runs out?**

1. The embryo's insert command resolves a vat on its held map.
2. Filter player vats to idle ones without a selected embryo or pawn. Sort powered vats first, then by horizontal distance. Selecting it marks both objects; gestation starts at delivery only if the vat has power.
3. The powered start sets a 540,000-tick deadline, with 6 nutrition per day before the starvation surcharge. Delivery uses newborn outcome quality 0.7 and passes the stored parents and genes. Existing embryo biostarvation is transferred to the newborn.

**Exceptions and recovery**  An unpowered empty vat can still be selected. A loose embryo can cancel and clear both references. No power or nutrition adds 0.5 starvation per day and powered feeding removes 0.1. At severity 1 the vat destroys the embryo.

**Evidence**  `HumanEmbryo.GetGizmos, HumanEmbryo.BestAvailableGrowthVat, HumanEmbryo.ImplantVatValid, Building_GrowthVat.SelectEmbryo, Building_GrowthVat.TryGrowEmbryo, Building_GrowthVat.Tick, Building_GrowthVat.Fail, Building_GrowthVat.EmbryoBirth`

[Trace in browser](../Web/chains.html#78.08) · [HumanEmbryo.GetGizmos](../Web/index.html#lookup=HumanEmbryo.GetGizmos) · [HumanEmbryo.BestAvailableGrowthVat](../Web/index.html#lookup=HumanEmbryo.BestAvailableGrowthVat) · [HumanEmbryo.ImplantVatValid](../Web/index.html#lookup=HumanEmbryo.ImplantVatValid) · [Building_GrowthVat.SelectEmbryo](../Web/index.html#lookup=Building_GrowthVat.SelectEmbryo) · [Building_GrowthVat.TryGrowEmbryo](../Web/index.html#lookup=Building_GrowthVat.TryGrowEmbryo) · [Building_GrowthVat.Tick](../Web/index.html#lookup=Building_GrowthVat.Tick) · [Building_GrowthVat.Fail](../Web/index.html#lookup=Building_GrowthVat.Fail) · [Building_GrowthVat.EmbryoBirth](../Web/index.html#lookup=Building_GrowthVat.EmbryoBirth)

[[RW 30 - Biotech families and genes#30.01|Related investigation 30.01 · Trace fertility, pregnancy, childbirth and infant care]]

## 78.09

- [x] **When does a change in condition severity force health and mood to refresh?**

1. A condition's severity setter receives a new value.
2. Cap at the lethal threshold if lethal and clamp to the definition's severity bounds. Recompute the stage and notify its stage change callback if crossed.
3. An attached condition calls health's change handler after a stage transition, reaching the lethal threshold, or an injury increasing across a rounded severity boundary. Situational mood thoughts are dirtied for a surviving pawn with mood.

**Exceptions and recovery**  A change within the same stage can update the stored severity without the health-change notification from this setter; adding or healing a condition can notify separately.

**Evidence**  `Hediff.set_Severity, Hediff.get_CurStageIndex, Hediff.Heal, Pawn_HealthTracker.Notify_HediffChanged`

[Trace in browser](../Web/chains.html#78.09) · [Hediff.set_Severity](../Web/index.html#lookup=Hediff.set_Severity) · [Hediff.get_CurStageIndex](../Web/index.html#lookup=Hediff.get_CurStageIndex) · [Hediff.Heal](../Web/index.html#lookup=Hediff.Heal) · [Pawn_HealthTracker.Notify_HediffChanged](../Web/index.html#lookup=Pawn_HealthTracker.Notify_HediffChanged)

[[RW 13 - Pawn generation and advancement#13.06|Related investigation 13.06 · Compare age, size, health and stat modifiers]]

## 78.10

- [x] **Can a hidden condition progress before it appears and when will doctors consider it?**

1. A hediff tick processes its age, definition givers and current stage.
2. Definition and stage givers can run on the pawn's 60-tick hash cadence; there is no visibility gate for them. A newly visible condition records its configured tale and stays flagged visible.
3. The condition can progress while hidden, but TendableNow rejects it as a candidate until visible. Reaching a stage with mental-state givers can roll a mental-state start at the same cadence if the pawn has no active state.

**Exceptions and recovery**  Skipping the tend timer bypasses only the duration comp. Hidden, immune, permanent, nonflesh and other hard exclusions still apply.

**Evidence**  `Hediff.TickInterval, Hediff.get_Visible, Hediff.TendableNow, MentalStateHandler.TryStartMentalState`

[Trace in browser](../Web/chains.html#78.10) · [Hediff.TickInterval](../Web/index.html#lookup=Hediff.TickInterval) · [Hediff.get_Visible](../Web/index.html#lookup=Hediff.get_Visible) · [Hediff.TendableNow](../Web/index.html#lookup=Hediff.TendableNow) · [MentalStateHandler.TryStartMentalState](../Web/index.html#lookup=MentalStateHandler.TryStartMentalState)

[[RW 10 - Injury and medicine#10.05|Related investigation 10.05 · Trace doctor choice, medicine policy, tending and self-tend]]

## 78.11

- [x] **When do new traits suppress existing traits, and what keeps a trait suppressed after a gene changes?**

1. A caller adds a trait with conflict suppression enabled; gene changes can separately recompute suppression.
2. Biotech or Anomaly permit trait conflict suppression. If a matching incumbent cannot be suppressed, flag the new trait, otherwise flag the incumbents. Biotech then checks whether the source gene is overridden or an active gene suppresses the exact trait and degree.
3. Trait records remain present but HasTrait excludes suppressed entries. Adding or removing a trait also refreshes disabled work, skill disables and aptitude, and relevant mood and graphics caches.

**Exceptions and recovery**  Ordinary same-def additions are rejected. The exact duplicate check allows a same-degree gene trait through when its source gene overrides the incumbent's. Removing a gene runs the sourced-trait cleanup and recomputes gene suppression; RemoveTrait first checks for an active trait of that def.

**Evidence**  `TraitSet.GainTrait, TraitSet.HasNonSuppressedTrait, TraitSet.RecalculateSuppression, TraitSet.HasTrait, TraitSet.RemoveTrait, TraitSet.Notify_GeneRemoved`

[Trace in browser](../Web/chains.html#78.11) · [TraitSet.GainTrait](../Web/index.html#lookup=TraitSet.GainTrait) · [TraitSet.HasNonSuppressedTrait](../Web/index.html#lookup=TraitSet.HasNonSuppressedTrait) · [TraitSet.RecalculateSuppression](../Web/index.html#lookup=TraitSet.RecalculateSuppression) · [TraitSet.HasTrait](../Web/index.html#lookup=TraitSet.HasTrait) · [TraitSet.RemoveTrait](../Web/index.html#lookup=TraitSet.RemoveTrait) · [TraitSet.Notify_GeneRemoved](../Web/index.html#lookup=TraitSet.Notify_GeneRemoved)

[[RW 13 - Pawn generation and advancement#13.02|Related investigation 13.02 · Trace childhood, adulthood, traits and disabled work]]

## 78.12

- [x] **Does accepting a haircut or tattoo commit it immediately, and why can the hair color lag behind?**

1. A player previews new style and presses Accept at the styling station.
2. The normal dialog stores proposed style in the pawn's next-look fields, resets the preview, and requests a station job. Its actor walks to the interaction cell and spends 300 ticks there before applying the queued style items and notifying graphics.
3. Hair dye uses its own job: fetch dye, return to the station and wait 300 ticks, consume one dye and finalize hair color. A completed haircut can therefore coexist with pending dye.

**Exceptions and recovery**  Cancel restores the previewed pawn fields. If the station despawns before the work completes, the styling job fails. The dev path applies the look immediately.

**Evidence**  `Dialog_StylingStation.DrawBottomButtons, Dialog_StylingStation.Reset, Pawn_StyleTracker.SetupNextLookChangeData, JobDriver_UseStylingStation.MakeNewToils, Toils_StyleChange.DoLookChange, Toils_StyleChange.FinalizeLookChange, JobDriver_DyeHair.MakeNewToils, Pawn_StyleTracker.FinalizeHairColor`

[Trace in browser](../Web/chains.html#78.12) · [Dialog_StylingStation.DrawBottomButtons](../Web/index.html#lookup=Dialog_StylingStation.DrawBottomButtons) · [Dialog_StylingStation.Reset](../Web/index.html#lookup=Dialog_StylingStation.Reset) · [Pawn_StyleTracker.SetupNextLookChangeData](../Web/index.html#lookup=Pawn_StyleTracker.SetupNextLookChangeData) · [JobDriver_UseStylingStation.MakeNewToils](../Web/index.html#lookup=JobDriver_UseStylingStation.MakeNewToils) · [Toils_StyleChange.DoLookChange](../Web/index.html#lookup=Toils_StyleChange.DoLookChange) · [Toils_StyleChange.FinalizeLookChange](../Web/index.html#lookup=Toils_StyleChange.FinalizeLookChange) · [JobDriver_DyeHair.MakeNewToils](../Web/index.html#lookup=JobDriver_DyeHair.MakeNewToils) · [Pawn_StyleTracker.FinalizeHairColor](../Web/index.html#lookup=Pawn_StyleTracker.FinalizeHairColor)

[[RW 35 - Art and scale#35.04|Related investigation 35.04 · Trace pawn render trees, apparel, hair, wounds and equipment layers]]

## 78.13

- [x] **How does an apparel color picked in the styling dialog become actual dyed clothing?**

1. Accept runs ApplyApparelColors even if no body style change is required.
2. Normal edits mark changed garments with DesiredColor. Recolor work looks for worn garments with pending colors, searches dye stacks in distance order, skips forbidden and unreachable dye, and only queues as many items as reservable dye permits.
3. The apparel job collects dye, then consumes one unit per finished item. CompColorable.SetColor sets the actual color, clears the desire and fires the parent color-change notification when the color differs.

**Exceptions and recovery**  A station or accessible dye shortage leaves requests pending. The dev editing path changes the actual color directly rather than queueing dye.

**Evidence**  `Dialog_StylingStation.DrawBottomButtons, Dialog_StylingStation.ApplyApparelColors, JobGiver_OptimizeApparel.TryCreateRecolorJob, JobDriver_RecolorApparel.MakeNewToils, CompColorable.Recolor, CompColorable.SetColor`

[Trace in browser](../Web/chains.html#78.13) · [Dialog_StylingStation.DrawBottomButtons](../Web/index.html#lookup=Dialog_StylingStation.DrawBottomButtons) · [Dialog_StylingStation.ApplyApparelColors](../Web/index.html#lookup=Dialog_StylingStation.ApplyApparelColors) · [JobGiver_OptimizeApparel.TryCreateRecolorJob](../Web/index.html#lookup=JobGiver_OptimizeApparel.TryCreateRecolorJob) · [JobDriver_RecolorApparel.MakeNewToils](../Web/index.html#lookup=JobDriver_RecolorApparel.MakeNewToils) · [CompColorable.Recolor](../Web/index.html#lookup=CompColorable.Recolor) · [CompColorable.SetColor](../Web/index.html#lookup=CompColorable.SetColor)

[[RW 35 - Art and scale#35.04|Related investigation 35.04 · Trace pawn render trees, apparel, hair, wounds and equipment layers]]

