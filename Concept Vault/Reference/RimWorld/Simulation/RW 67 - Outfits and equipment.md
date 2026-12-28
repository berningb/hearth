# Outfits and equipment

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 67 - Outfits and equipment#67.01|67.01 · Is Swap Outfit a guaranteed exchange of everything on the stand?]]
- [[RW 67 - Outfits and equipment#67.02|67.02 · What happens when an ordered garment clashes with clothes already stored on an outfit stand?]]
- [[RW 67 - Outfits and equipment#67.03|67.03 · How does Force Wear from a stand differ from a whole-outfit swap?]]
- [[RW 67 - Outfits and equipment#67.04|67.04 · Does a pawn kind’s apparel budget cap every item generated on a new pawn?]]
- [[RW 67 - Outfits and equipment#67.05|67.05 · Why can a generated pawn gain a free parka or vacuum protection after apparel selection?]]
- [[RW 67 - Outfits and equipment#67.06|67.06 · Can generated clothing start locked or unusable by another pawn?]]

## 67.01

- [x] **Is Swap Outfit a guaranteed exchange of everything on the stand?**

1. The stand contains apparel or a weapon. The player selects Swap Outfit from the colonist menu or uses the stand’s target gizmo.
2. The menu requires a reachable nonempty stand. The target gizmo also checks downing and reserve-and-reach. The callbacks disable ordinary haul-source removal before the ordered job starts. The driver reserves the stand and snapshots apparel transfers based on body-part, wear and biocode checks.
3. Its delay combines the relevant EquipDelay values. At transfer it removes queued worn items, wears eligible stand pieces and marks them forced, then attempts to place the removed clothing on the stand. A held weapon takes a separate equip path.

**Exceptions and recovery**  An unreachable, forbidden, despawned or burning stand can stop the job before completion. A locked conflicting worn item can exclude a stand garment. The initial scan does not roll back other conflicts already added to the outgoing set, and the final transfer calls do not form a single checked transaction.

**Evidence**  `Building_OutfitStand.GetFloatMenuOptions, Building_OutfitStand.GetGizmos, Building_OutfitStand.SetAllowHauling, JobDriver_UseOutfitStand.TryMakePreToilReservations, JobDriver_UseOutfitStand.Notify_Starting, JobDriver_UseOutfitStand.MakeNewToils, JobDriver_UseOutfitStand.DoTransfer`

[Trace in browser](../Web/chains.html#67.01) · [Building_OutfitStand.GetFloatMenuOptions](../Web/index.html#lookup=Building_OutfitStand.GetFloatMenuOptions) · [Building_OutfitStand.GetGizmos](../Web/index.html#lookup=Building_OutfitStand.GetGizmos) · [Building_OutfitStand.SetAllowHauling](../Web/index.html#lookup=Building_OutfitStand.SetAllowHauling) · [JobDriver_UseOutfitStand.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_UseOutfitStand.TryMakePreToilReservations) · [JobDriver_UseOutfitStand.Notify_Starting](../Web/index.html#lookup=JobDriver_UseOutfitStand.Notify_Starting) · [JobDriver_UseOutfitStand.MakeNewToils](../Web/index.html#lookup=JobDriver_UseOutfitStand.MakeNewToils) · [JobDriver_UseOutfitStand.DoTransfer](../Web/index.html#lookup=JobDriver_UseOutfitStand.DoTransfer)

[[RW 08 - Daily routines#08.08|Related investigation 08.08 · Measure clothing score changes, forced gear and temperature]]

## 67.02

- [x] **What happens when an ordered garment clashes with clothes already stored on an outfit stand?**

1. An apparel transfer job targets a stand, and the incoming piece conflicts with one or more displayed garments.
2. PutApparelOnOutfitStand reserves an apparel-source building if the garment is held in one, otherwise the item itself, and separately reserves the destination. After pickup it approaches the destination interaction cell and checks HasRoomForApparelOfDef.
3. The room test compares body slots and layers against the human body definition. If layers conflict, the driver attempts to drop each conflicting garment nearby, then transfers the carried item into the stand’s holder.

**Exceptions and recovery**  If a later conflicting garment cannot be dropped, the driver ends Errored and leaves the incoming garment in carry for ordinary cleanup. Earlier successful removals are not rolled back. For a forbidden or despawned stand, the arrival toil can fail before replacing anything.

**Evidence**  `JobDriver_PutApparelOnOutfitStand.TryMakePreToilReservations, JobDriver_PutApparelOnOutfitStand.MakeNewToils, Building_OutfitStand.HasRoomForApparelOfDef, Building_OutfitStand.TryDropThingsToMakeRoomForThingOfDef, Building_OutfitStand.AddApparel, Pawn_JobTracker.CleanupCurrentJob`

[Trace in browser](../Web/chains.html#67.02) · [JobDriver_PutApparelOnOutfitStand.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_PutApparelOnOutfitStand.TryMakePreToilReservations) · [JobDriver_PutApparelOnOutfitStand.MakeNewToils](../Web/index.html#lookup=JobDriver_PutApparelOnOutfitStand.MakeNewToils) · [Building_OutfitStand.HasRoomForApparelOfDef](../Web/index.html#lookup=Building_OutfitStand.HasRoomForApparelOfDef) · [Building_OutfitStand.TryDropThingsToMakeRoomForThingOfDef](../Web/index.html#lookup=Building_OutfitStand.TryDropThingsToMakeRoomForThingOfDef) · [Building_OutfitStand.AddApparel](../Web/index.html#lookup=Building_OutfitStand.AddApparel) · [Pawn_JobTracker.CleanupCurrentJob](../Web/index.html#lookup=Pawn_JobTracker.CleanupCurrentJob)

[[RW 04 - Hauling and storage#04.06|Related investigation 04.06 · Trace overcapacity and partial drop-offs]]

## 67.03

- [x] **How does Force Wear from a stand differ from a whole-outfit swap?**

1. The player selects an individual garment in the stand menu, perhaps replacing a locked garment or mechanitor-bandwidth apparel.
2. The menu checks reachability, burning, locked conflicts, mutant restrictions, body parts and CanEquip. The callback asks for bandwidth-loss confirmation when applicable. Wear reserves its source entity and computes duration from the new garment and incompatible worn garments.
3. During the wait, the wear driver tries to drop conflicting apparel near the pawn. At finalization it removes the selected item from the stand, equips it and marks forced jobs as forced apparel. Removed clothing is not queued to go back into the stand in this path.

**Exceptions and recovery**  If a drop fails, the driver ends Errored, and any garment already dropped remains dropped. Cancelled bandwidth confirmation never starts Wear. Menu disapproval and mid-job failure occur at different points.

**Evidence**  `Building_OutfitStand.GetFloatMenuOptionToWear, MechanitorUtility.TryConfirmBandwidthLossFromDroppingThing, JobDriver_Wear.TryMakePreToilReservations, JobDriver_Wear.Notify_Starting, JobDriver_Wear.MakeNewToils, JobDriver_Wear.TryUnequipSomething`

[Trace in browser](../Web/chains.html#67.03) · [Building_OutfitStand.GetFloatMenuOptionToWear](../Web/index.html#lookup=Building_OutfitStand.GetFloatMenuOptionToWear) · [MechanitorUtility.TryConfirmBandwidthLossFromDroppingThing](../Web/index.html#lookup=MechanitorUtility.TryConfirmBandwidthLossFromDroppingThing) · [JobDriver_Wear.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_Wear.TryMakePreToilReservations) · [JobDriver_Wear.Notify_Starting](../Web/index.html#lookup=JobDriver_Wear.Notify_Starting) · [JobDriver_Wear.MakeNewToils](../Web/index.html#lookup=JobDriver_Wear.MakeNewToils) · [JobDriver_Wear.TryUnequipSomething](../Web/index.html#lookup=JobDriver_Wear.TryUnequipSomething)

[[RW 08 - Daily routines#08.08|Related investigation 08.08 · Measure clothing score changes, forced gear and temperature]]

## 67.04

- [x] **Does a pawn kind’s apparel budget cap every item generated on a new pawn?**

1. Starting apparel is generated for a flesh tool-user that is not an Anomaly entity. The pawn kind defines an apparel-money range and may require specific gear.
2. GenerateStartingApparelFor draws a budget and headgear flag and filters ordinary pairs by initial price, wearability, tags and a seeded generate-allow roll. GenerateWorkingPossibleApparelSetFor adds qualifying nonoverlapping requirements first and subtracts their price. It then samples still-usable pairs by commonality and removes newly unaffordable or overlapping candidates after each addition.
3. The apparel-money value shapes ordinary selection, while required apparel uses its own gates. A required pair can spend more than the initial budget. Post-selection environmental additions also sit outside ordinary spending.

**Exceptions and recovery**  The first ordinary draw is selected from candidates screened against the original budget, with no extra price check after the required gear subtracts its cost. Do not treat the field as an invariant on final item value.

**Evidence**  `PawnApparelGenerator.GenerateStartingApparelFor, PawnApparelGenerator.CanUsePair, PawnApparelGenerator.GenerateWorkingPossibleApparelSetFor, PawnApparelGenerator.GenerateSpecificRequiredApparel, PawnApparelGenerator.PossibleApparelSet.PairOverlapsAnything`

[Trace in browser](../Web/chains.html#67.04) · [PawnApparelGenerator.GenerateStartingApparelFor](../Web/index.html#lookup=PawnApparelGenerator.GenerateStartingApparelFor) · [PawnApparelGenerator.CanUsePair](../Web/index.html#lookup=PawnApparelGenerator.CanUsePair) · [PawnApparelGenerator.GenerateWorkingPossibleApparelSetFor](../Web/index.html#lookup=PawnApparelGenerator.GenerateWorkingPossibleApparelSetFor) · [PawnApparelGenerator.GenerateSpecificRequiredApparel](../Web/index.html#lookup=PawnApparelGenerator.GenerateSpecificRequiredApparel)

[[RW 13 - Pawn generation and advancement#13.01|Related investigation 13.01 · Compare storyteller starters, recruits and world pawns]]

## 67.05

- [x] **Why can a generated pawn gain a free parka or vacuum protection after apparel selection?**

1. A pawn generation request and tile state indicate cold, polluted air or vacuum. The initial apparel set may fall short even if its items all passed ordinary generation filters.
2. The generator tests and retries sets with attempt-specific checks. Warmth can reject a candidate through attempt 49, with stricter safety during the first 17. Toxic resistance is checked during the first ten attempts with Biotech. After selection the generator separately calls the applicable free-equipment adjustments.
3. Qualifying season-aware requests can add warmth. Toxic protection may be added above pollution 0.05 when allowed, and must meet age and cold-replacement constraints for the supplied extra validator. Vacuum-resistant gear can also be added when the request needs it. The resulting objects are created and worn, then post-processed.

**Exceptions and recovery**  Kinds can ignore ordinary seasonal or pollution outfitting. ForceAddFreeWarmLayerIfNeeded can override season handling. Candidate checks are phased and probabilistic, so a rejected set can be followed by an acceptable set under relaxed late-attempt gates.

**Evidence**  `PawnApparelGenerator.GenerateStartingApparelFor, PawnApparelGenerator.ApparelWarmthNeededNow, PawnApparelGenerator.NeedVacuumResistance, PawnApparelGenerator.PossibleApparelSet.AddFreeWarmthAsNeeded, PawnApparelGenerator.PossibleApparelSet.AddFreeToxicEnvironmentResistanceAsNeeded, PawnApparelGenerator.PossibleApparelSet.AddFreeVacuumResistanceAsNeeded`

[Trace in browser](../Web/chains.html#67.05) · [PawnApparelGenerator.GenerateStartingApparelFor](../Web/index.html#lookup=PawnApparelGenerator.GenerateStartingApparelFor) · [PawnApparelGenerator.ApparelWarmthNeededNow](../Web/index.html#lookup=PawnApparelGenerator.ApparelWarmthNeededNow) · [PawnApparelGenerator.NeedVacuumResistance](../Web/index.html#lookup=PawnApparelGenerator.NeedVacuumResistance)

[[RW 13 - Pawn generation and advancement#13.01|Related investigation 13.01 · Compare storyteller starters, recruits and world pawns]]

## 67.06

- [x] **Can generated clothing start locked or unusable by another pawn?**

1. The apparel generator has picked a provisional set and is applying its pawn kind’s properties and specific requirements to newly instantiated items.
2. PossibleApparelSet.GiveToPawn creates each apparel item with its chosen stuff, post-processes generated gear and checks that the pawn has the necessary body parts to wear it. PostProcessApparel applies pawn-kind color and ideology style, then processes matching specific requirements.
3. A specific rule can override color or style, lock the item in the apparel tracker and biocode it to that pawn. Generation can separately apply the request’s random biocoding chance to a compatible uncoded item.

**Exceptions and recovery**  These checks have later UI consequences. An individually ordered stand garment can be rejected if it would replace locked apparel. A whole swap excludes stand clothing biocoded to another pawn and can skip pieces conflicting with locked gear.

**Evidence**  `PawnApparelGenerator.PossibleApparelSet.GiveToPawn, PawnGenerator.PostProcessGeneratedGear, ApparelUtility.HasPartsToWear, PawnApparelGenerator.PostProcessApparel, PawnApparelGenerator.GenerateStartingApparelFor, Pawn_ApparelTracker.Lock, Building_OutfitStand.GetFloatMenuOptionToWear, JobDriver_UseOutfitStand.Notify_Starting`

[Trace in browser](../Web/chains.html#67.06) · [PawnGenerator.PostProcessGeneratedGear](../Web/index.html#lookup=PawnGenerator.PostProcessGeneratedGear) · [ApparelUtility.HasPartsToWear](../Web/index.html#lookup=ApparelUtility.HasPartsToWear) · [PawnApparelGenerator.PostProcessApparel](../Web/index.html#lookup=PawnApparelGenerator.PostProcessApparel) · [PawnApparelGenerator.GenerateStartingApparelFor](../Web/index.html#lookup=PawnApparelGenerator.GenerateStartingApparelFor) · [Pawn_ApparelTracker.Lock](../Web/index.html#lookup=Pawn_ApparelTracker.Lock) · [Building_OutfitStand.GetFloatMenuOptionToWear](../Web/index.html#lookup=Building_OutfitStand.GetFloatMenuOptionToWear) · [JobDriver_UseOutfitStand.Notify_Starting](../Web/index.html#lookup=JobDriver_UseOutfitStand.Notify_Starting)

[[RW 08 - Daily routines#08.08|Related investigation 08.08 · Measure clothing score changes, forced gear and temperature]]

