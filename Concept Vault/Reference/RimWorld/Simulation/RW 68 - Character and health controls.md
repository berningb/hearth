# Character and health controls

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 68 - Character and health controls#68.01|68.01 · Does changing a starting pawn's life stage or xenotype edit that pawn or generate a replacement?]]
- [[RW 68 - Character and health controls#68.02|68.02 · What does confirming Banish on the Character card actually change?]]
- [[RW 68 - Character and health controls#68.03|68.03 · What happens when a downed patient's medicine category or a doctor's self-tend checkbox changes mid-job?]]
- [[RW 68 - Character and health controls#68.04|68.04 · Why can a meal policy shown in the Health card fail to constrain a meal choice?]]
- [[RW 68 - Character and health controls#68.05|68.05 · How does choosing a specific xenogerm replace the old patient's surgery queue?]]
- [[RW 68 - Character and health controls#68.06|68.06 · Does confirming an unauthorized royal implant immediately trigger a faction penalty?]]

## 68.01

- [x] **Does changing a starting pawn's life stage or xenotype edit that pawn or generate a replacement?**

1. The starting Character card has Biotech life-stage and xenotype controls. Life-stage entries are constrained by the scenario's permitted stages.
2. Selecting a changed stage edits the index's PawnGenerationRequest, sets AllowDowned true for Baby and false for Child or Adult, then calls the randomize callback. Choosing a specific xenotype updates ForcedXenotype or ForcedCustomXenotype in the request. The first rerolling change can require confirmation before either action.
3. StartingPawnUtility regenerates the slot, clears the outgoing pawn’s relations, removes starting possessions, passes it to world tracking with discard and generates a new pawn. This can replace skills, name and relationships as well as xenotype or age.

**Exceptions and recovery**  Declining the xenotype warning leaves the existing request. Scenario-disabled or already-selected life stages do not invoke the stage callback. The any-xenotype path has a special request update which can avoid immediate reroll.

**Evidence**  `CharacterCardUtility.LifestageAndXenotypeOptions, CharacterCardUtility.SetupGenerationRequest, CharacterCardUtility/<>c__DisplayClass37_0.<SetupGenerationRequest>b__0, StartingPawnUtility.SetGenerationRequest, StartingPawnUtility.RegenerateStartingPawnInPlace`

[Trace in browser](../Web/chains.html#68.01) · [CharacterCardUtility.LifestageAndXenotypeOptions](../Web/index.html#lookup=CharacterCardUtility.LifestageAndXenotypeOptions) · [CharacterCardUtility.SetupGenerationRequest](../Web/index.html#lookup=CharacterCardUtility.SetupGenerationRequest) · [StartingPawnUtility.SetGenerationRequest](../Web/index.html#lookup=StartingPawnUtility.SetGenerationRequest) · [StartingPawnUtility.RegenerateStartingPawnInPlace](../Web/index.html#lookup=StartingPawnUtility.RegenerateStartingPawnInPlace)

[[RW 13 - Pawn generation and advancement#13.01|Related investigation 13.01 · Compare storyteller starters, recruits and world pawns]]

## 68.02

- [x] **What does confirming Banish on the Character card actually change?**

1. The Character card presents a Banish button only in the appropriate context. It rejects downed pawns from this entry. The dialog previews likely consequences and items the pawn will take.
2. The confirmation callback calls Banish. It checks health, bleed rate above 0.4, unsafe mean local seasonal temperature or life-threatening effects for the left-to-die branch. It applies different social thought passes and clears guest status and player faction affiliation.
3. Caravan inventory moves to another carrier before the pawn is removed. The player ideology roster is recalculated and Banished is sent to tagged quests. Other colonists can receive banishment versus left-to-die thoughts, with ordinary thoughts skipped for quest lodgers.

**Exceptions and recovery**  Cancel has no banishment invocation. An eligible caravan pawn condemned by the left-to-die check can die on the separate 0.8 roll. A map pawn is not removed from a caravan or subject to that exact caravan branch.

**Evidence**  `CharacterCardUtility.DrawCharacterCard, PawnBanishUtility.ShowBanishPawnConfirmationDialog, PawnBanishUtility.GetBanishPawnDialogText, PawnBanishUtility.WouldBeLeftToDie, PawnBanishUtility.Banish, CaravanInventoryUtility.MoveAllInventoryToSomeoneElse, PawnDiedOrDownedThoughtsUtility.TryGiveThoughts`

[Trace in browser](../Web/chains.html#68.02) · [CharacterCardUtility.DrawCharacterCard](../Web/index.html#lookup=CharacterCardUtility.DrawCharacterCard) · [PawnBanishUtility.ShowBanishPawnConfirmationDialog](../Web/index.html#lookup=PawnBanishUtility.ShowBanishPawnConfirmationDialog) · [PawnBanishUtility.GetBanishPawnDialogText](../Web/index.html#lookup=PawnBanishUtility.GetBanishPawnDialogText) · [PawnBanishUtility.WouldBeLeftToDie](../Web/index.html#lookup=PawnBanishUtility.WouldBeLeftToDie) · [PawnBanishUtility.Banish](../Web/index.html#lookup=PawnBanishUtility.Banish) · [CaravanInventoryUtility.MoveAllInventoryToSomeoneElse](../Web/index.html#lookup=CaravanInventoryUtility.MoveAllInventoryToSomeoneElse) · [PawnDiedOrDownedThoughtsUtility.TryGiveThoughts](../Web/index.html#lookup=PawnDiedOrDownedThoughtsUtility.TryGiveThoughts)

[[RW 14 - Captivity and visitors#14.06|Related investigation 14.06 · Follow escaped, rescued and returned pawns off map]]

## 68.03

- [x] **What happens when a downed patient's medicine category or a doctor's self-tend checkbox changes mid-job?**

1. The Health overview edits medical care through a paintable five-category dropdown. Self-tend is a separate checkbox for a living nonbaby colonist.
2. Changing medical care writes the patient's category immediately. It filters medicine by potency, with no-medicine and no-care rejecting medicines. Enabling self-tend is rejected and reset for intrinsically disabled Doctor work, while priority zero leaves the choice on and displays a caution.
3. Subsequent medicine selection uses the new category. An ongoing player tend job checks it again and can fail if its reserved medicine is now disallowed. A self-tend job likewise fails when the flag is turned off. Successful self-tend quality applies its own 0.7 multiplier.

**Exceptions and recovery**  A flag or care category grants permission, not reachability, capacity or work priority. Enabling it will not restart a currently failed job by itself. A medicine pickup or treatment wait before completion does not commit the tend outcome.

**Evidence**  `HealthCardUtility.DrawOverviewTab, MedicalCareUtility.MedicalCareSelectButton, MedicalCareUtility.MedicalCareSelectButton_GenerateMenu, MedicalCareUtility.AllowsMedicine, HealthAIUtility.FindBestMedicine, JobDriver_TendPatient.MakeNewToils, TendUtility.CalculateBaseTendQuality`

[Trace in browser](../Web/chains.html#68.03) · [HealthCardUtility.DrawOverviewTab](../Web/index.html#lookup=HealthCardUtility.DrawOverviewTab) · [MedicalCareUtility.MedicalCareSelectButton](../Web/index.html#lookup=MedicalCareUtility.MedicalCareSelectButton) · [MedicalCareUtility.MedicalCareSelectButton_GenerateMenu](../Web/index.html#lookup=MedicalCareUtility.MedicalCareSelectButton_GenerateMenu) · [MedicalCareUtility.AllowsMedicine](../Web/index.html#lookup=MedicalCareUtility.AllowsMedicine) · [HealthAIUtility.FindBestMedicine](../Web/index.html#lookup=HealthAIUtility.FindBestMedicine) · [JobDriver_TendPatient.MakeNewToils](../Web/index.html#lookup=JobDriver_TendPatient.MakeNewToils) · [TendUtility.CalculateBaseTendQuality](../Web/index.html#lookup=TendUtility.CalculateBaseTendQuality)

[[RW 10 - Injury and medicine#10.05|Related investigation 10.05 · Trace doctor choice, medicine policy, tending and self-tend]]

## 68.04

- [x] **Why can a meal policy shown in the Health card fail to constrain a meal choice?**

1. The Health overview shows a food policy dropdown for an eligible nonbaby with a food need and a configurable food tracker. Its nested choice action assigns the selected policy immediately.
2. FoodUtility.WillEat evaluates food using GetCurrentRespectedRestriction. That helper returns null when configuration is invalid, the eater and getter are both outside player control for this test, or the eater is in a mental state. The map search uses WillEat along with reach, freshness, social propriety and other constraints.
3. Assignment changes future filtering without automatically moving or destroying existing inventory. A player feeder can enforce a nonplayer eater's configured restriction under conditions where that eater alone would not respect it.

**Exceptions and recovery**  Changing policy from the overview does not force an existing eater out of a mental state or guarantee suitable nearby food. Babies use a distinct feeding filter, and a mutant with disablePolicies has no effective food policy from this tracker.

**Evidence**  `HealthCardUtility.DrawOverviewTab, HealthCardUtility/<>c__DisplayClass30_1.<DrawOverviewTab>b__1, Pawn_FoodRestrictionTracker.set_CurrentFoodPolicy, Pawn_FoodRestrictionTracker.GetCurrentRespectedRestriction, FoodUtility.WillEat, FoodUtility.BestFoodSourceOnMap`

[Trace in browser](../Web/chains.html#68.04) · [HealthCardUtility.DrawOverviewTab](../Web/index.html#lookup=HealthCardUtility.DrawOverviewTab) · [Pawn_FoodRestrictionTracker.set_CurrentFoodPolicy](../Web/index.html#lookup=Pawn_FoodRestrictionTracker.set_CurrentFoodPolicy) · [Pawn_FoodRestrictionTracker.GetCurrentRespectedRestriction](../Web/index.html#lookup=Pawn_FoodRestrictionTracker.GetCurrentRespectedRestriction) · [FoodUtility.WillEat](../Web/index.html#lookup=FoodUtility.WillEat) · [FoodUtility.BestFoodSourceOnMap](../Web/index.html#lookup=FoodUtility.BestFoodSourceOnMap)

[[RW 08 - Daily routines#08.05|Related investigation 08.05 · Test inventories, tables, dispensers and food policies]]

## 68.05

- [x] **How does choosing a specific xenogerm replace the old patient's surgery queue?**

1. The Operations list builds a body operation menu and disables entries with a rejection reason or missing supplies. Selecting Implant Xenogerm invokes a second selector for a physical xenogerm object.
2. The selected item callback calls SetTargetPawn, which previews coma length, overridden xenogenes and projected metabolism. Confirming looks up any prior bill referencing that same item, deletes it, creates a new ImplantXenogerm bill and stores the item on that bill and its target pawn on the item.
3. This commits a queue retarget and sends an implantation letter, without implanting immediately. A successful future medical bill runs the implant worker, refreshes the replication hediff and installs the selected gene set.

**Exceptions and recovery**  Declining the warning does not delete the old assignment. A missing supply or surgeon can block performance after the new bill exists. Failed surgery does not enter the implantation branch.

**Evidence**  `HealthCardUtility.GenerateSurgeryOption, HealthCardUtility/<>c__DisplayClass28_0.<GenerateSurgeryOption>b__3, Xenogerm.SetTargetPawn, BillStack.Delete, HealthCardUtility.CreateSurgeryBill, Recipe_ImplantXenogerm.ApplyOnPawn, GeneUtility.ImplantXenogermItem`

[Trace in browser](../Web/chains.html#68.05) · [HealthCardUtility.GenerateSurgeryOption](../Web/index.html#lookup=HealthCardUtility.GenerateSurgeryOption) · [Xenogerm.SetTargetPawn](../Web/index.html#lookup=Xenogerm.SetTargetPawn) · [BillStack.Delete](../Web/index.html#lookup=BillStack.Delete) · [HealthCardUtility.CreateSurgeryBill](../Web/index.html#lookup=HealthCardUtility.CreateSurgeryBill) · [Recipe_ImplantXenogerm.ApplyOnPawn](../Web/index.html#lookup=Recipe_ImplantXenogerm.ApplyOnPawn) · [GeneUtility.ImplantXenogermItem](../Web/index.html#lookup=GeneUtility.ImplantXenogermItem)

[[RW 30 - Biotech families and genes#30.05|Related investigation 30.05 · Trace extraction, storage, assembly and implantation]]

## 68.06

- [x] **Does confirming an unauthorized royal implant immediately trigger a faction penalty?**

1. The health-card surgery callback checks a recipe's proposed hediff and level offset. Royal permission warning is only relevant for player pawns, a royal implant comp and a qualifying visible faction that is not hostile.
2. A rule violation shows a Yes/No prompt. Yes creates the medical bill. The bill stores a body part and can report missing appropriate beds or skilled colony workers, but these warnings occur after adding the queued bill.
3. The permission warning does not itself report use. The implant-use component later rolls the supplied detection chance, then checks which factions' rules were violated and notifies them on detected use. Queue creation and faction reaction are separate state changes.

**Exceptions and recovery**  No leaves the bill uncreated. Level reductions skip this particular warning. An authorized implant or failed detection roll can produce no violation notification even when the implant action occurs.

**Evidence**  `HealthCardUtility.GenerateSurgeryOption, HealthCardUtility/<>c__DisplayClass28_0.<GenerateSurgeryOption>b__2, CompRoyalImplant.CheckForViolations, HealthCardUtility.CreateSurgeryBill, HediffComp_RoyalImplant.Notify_ImplantUsed, Faction.Notify_RoyalThingUseViolation`

[Trace in browser](../Web/chains.html#68.06) · [HealthCardUtility.GenerateSurgeryOption](../Web/index.html#lookup=HealthCardUtility.GenerateSurgeryOption) · [CompRoyalImplant.CheckForViolations](../Web/index.html#lookup=CompRoyalImplant.CheckForViolations) · [HealthCardUtility.CreateSurgeryBill](../Web/index.html#lookup=HealthCardUtility.CreateSurgeryBill) · [HediffComp_RoyalImplant.Notify_ImplantUsed](../Web/index.html#lookup=HediffComp_RoyalImplant.Notify_ImplantUsed) · [Faction.Notify_RoyalThingUseViolation](../Web/index.html#lookup=Faction.Notify_RoyalThingUseViolation)

[[RW 28 - Royalty#28.04|Related investigation 28.04 · Trace permit points, targeting, cooldown and honor spending]]

