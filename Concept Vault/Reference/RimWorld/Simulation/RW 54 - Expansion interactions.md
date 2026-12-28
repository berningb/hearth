# Expansion interactions

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 54 - Expansion interactions#54.01|54.01 · Do Ideology darklight braziers count for an Imperial throne room?]]
- [[RW 54 - Expansion interactions#54.02|54.02 · Can Royalty's Empire generate an Odyssey Starjack using Biotech xenotypes?]]
- [[RW 54 - Expansion interactions#54.03|54.03 · What changes an Ideology growth-vat precept thought in a Biotech colony?]]
- [[RW 54 - Expansion interactions#54.04|54.04 · What does an Ideology Archonexus relocation do to active Anomaly, Biotech and Odyssey progression?]]
- [[RW 54 - Expansion interactions#54.05|54.05 · Can Odyssey fishing produce Biotech or Anomaly items instead of a fish?]]
- [[RW 54 - Expansion interactions#54.06|54.06 · What does Biotech pollution do to Odyssey catches?]]
- [[RW 54 - Expansion interactions#54.07|54.07 · Can an Anomaly ghoul get Odyssey's blood warmer?]]
- [[RW 54 - Expansion interactions#54.08|54.08 · Does Anomaly ghoul infusion erase Biotech genes or displace Ideology and Royalty state?]]

## 54.01

- [x] **Do Ideology darklight braziers count for an Imperial throne room?**

1. A royal rank with a two-brazier room requirement checks the buildings in its throne room.
2. With Royalty and Ideology active, the rank's XML includes DarklightBrazier alongside Brazier in both the count and glow checks. The count worker counts eligible things from that list. The separate glow worker checks every matching room object, including extras.
3. One ordinary brazier and one darklight brazier can satisfy the quantity. A third matching brazier which is unlit can still fail the separate glow check, and the other room requirements remain in force.

**Exceptions and recovery**  Without Ideology the darklight list entries are omitted by their dual MayRequire guard. Remove or light the unlit brazier and recheck the remaining conditions.

**Evidence**  `RoomRequirement_ThingAnyOfCount.Met, RoomRequirement_ThingAnyOfCount.ThingCount, RoomRequirement_AllThingsAnyOfAreGlowing.Met, DirectXmlToObjectNew.ValidateMayRequires, RoyalTitles_Empire.xml`

[Trace in browser](../Web/chains.html#54.01) · [RoomRequirement_ThingAnyOfCount.Met](../Web/index.html#lookup=RoomRequirement_ThingAnyOfCount.Met) · [RoomRequirement_ThingAnyOfCount.ThingCount](../Web/index.html#lookup=RoomRequirement_ThingAnyOfCount.ThingCount) · [RoomRequirement_AllThingsAnyOfAreGlowing.Met](../Web/index.html#lookup=RoomRequirement_AllThingsAnyOfAreGlowing.Met) · [DirectXmlToObjectNew.ValidateMayRequires](../Web/index.html#lookup=DirectXmlToObjectNew.ValidateMayRequires)

[[RW 28 - Royalty#28.02|Related investigation 28.02 · Test throne, bedroom, apparel and work restrictions]]

## 54.02

- [x] **Can Royalty's Empire generate an Odyssey Starjack using Biotech xenotypes?**

1. An ordinary Imperial pawn generation request has no forced xenotype and uses a faction or pawn-kind xenotype pool.
2. With Biotech active, PawnGenerator gathers applicable faction, meme and pawn-kind entries and adds weights for repeated non-baseliner entries. Royalty's Imperial lists include Starjack entries guarded by both Biotech and Odyssey. The selector draws by weight after excluding incompatible combatants when violence is required.
3. Starjack can be generated in the Empire through the ordinary draw. The 0.025 or pawn-kind weight in XML is one contribution and does not alone establish the overall observed percentage.

**Exceptions and recovery**  With either dependency off that entry is omitted. Forced xenotypes bypass the weighted draw. Unallocated weight can be filled by Baseliner, which is also the final fallback if no weighted option remains.

**Evidence**  `PawnGenerator.GetXenotypeForGeneratedPawn, PawnGenerator.XenotypesAvailableFor, PawnGenerator.GenerateGenes, DirectXmlToObjectNew.ValidateMayRequires, Faction_Empire.xml, PawnKinds_Empire.xml`

[Trace in browser](../Web/chains.html#54.02) · [PawnGenerator.GetXenotypeForGeneratedPawn](../Web/index.html#lookup=PawnGenerator.GetXenotypeForGeneratedPawn) · [PawnGenerator.XenotypesAvailableFor](../Web/index.html#lookup=PawnGenerator.XenotypesAvailableFor) · [PawnGenerator.GenerateGenes](../Web/index.html#lookup=PawnGenerator.GenerateGenes) · [DirectXmlToObjectNew.ValidateMayRequires](../Web/index.html#lookup=DirectXmlToObjectNew.ValidateMayRequires)

[[RW 13 - Pawn generation and advancement#13.01|Related investigation 13.01 · Compare storyteller starters, recruits and world pawns]]

## 54.03

- [x] **What changes an Ideology growth-vat precept thought in a Biotech colony?**

1. A pawn holds a relevant precept and has a pregnancy, a child or a vat on their map, depending on its thought worker.
2. The pregnancy worker activates if the pawn has PregnantHuman. The child worker counts living nonadult children on the same map whose parent holder is not Building_GrowthVat. A distinct colony worker looks for any colonist-owned vat building.
3. Putting a child in the vat removes that child's contribution, while merely placing a vat can satisfy the building-presence thought without a child entering. The child count scales mood up to the definition's stack limit.

**Exceptions and recovery**  Either pack disabled makes these thought workers return inactive. A child on a different map does not count for this worker. Power and nutrition remain separate checks for the vat itself.

**Evidence**  `ThoughtWorker_Precept_GrowthVatEssentialPregnant.ShouldHaveThought, ThoughtWorker_Precept_ChildNotInGrowthVat.ChildrenNotInGrowthVatCount, ThoughtWorker_Precept_ChildNotInGrowthVat.MoodMultiplier, ThoughtWorker_Precept_GrowthVatInColony.ShouldHaveThought, Precepts_GrowthVat.xml`

[Trace in browser](../Web/chains.html#54.03) · [ThoughtWorker_Precept_GrowthVatEssentialPregnant.ShouldHaveThought](../Web/index.html#lookup=ThoughtWorker_Precept_GrowthVatEssentialPregnant.ShouldHaveThought) · [ThoughtWorker_Precept_ChildNotInGrowthVat.ChildrenNotInGrowthVatCount](../Web/index.html#lookup=ThoughtWorker_Precept_ChildNotInGrowthVat.ChildrenNotInGrowthVatCount) · [ThoughtWorker_Precept_ChildNotInGrowthVat.MoodMultiplier](../Web/index.html#lookup=ThoughtWorker_Precept_ChildNotInGrowthVat.MoodMultiplier) · [ThoughtWorker_Precept_GrowthVatInColony.ShouldHaveThought](../Web/index.html#lookup=ThoughtWorker_Precept_GrowthVatInColony.ShouldHaveThought)

[[RW 30 - Biotech families and genes#30.02|Related investigation 30.02 · Follow learning, school, growth moments and age restrictions]]

## 54.04

- [x] **What does an Ideology Archonexus relocation do to active Anomaly, Biotech and Odyssey progression?**

1. The player completes the survivor selection and chooses a new settlement tile on one of the two transfer cycles.
2. QuestPart_NewColony sends the selected things into MoveColonyAndReset, which reconstructs the settlement and resets progression with individual expansion checks.
3. Anomaly resets its monolith and clears its reference. Biotech resets bossgroup progress. Odyssey removes entries for the MechanoidSignal quest. A mech left behind loses its overseer relation when its overseer is among the pawns selected to transfer. Research and faction relations are separately reset.

**Exceptions and recovery**  Each pack's reset code is skipped with that pack disabled. The Odyssey predicate specifically names MechanoidSignal, so it does not demonstrate that every Odyssey quest is removed by that branch.

**Evidence**  `QuestPart_NewColony.PostThingsSelected, MoveColonyUtility.MoveColonyAndReset, QuestNode_Root_ArchonexusVictory_Cycle.PickNewColony`

[Trace in browser](../Web/chains.html#54.04) · [QuestPart_NewColony.PostThingsSelected](../Web/index.html#lookup=QuestPart_NewColony.PostThingsSelected) · [MoveColonyUtility.MoveColonyAndReset](../Web/index.html#lookup=MoveColonyUtility.MoveColonyAndReset) · [QuestNode_Root_ArchonexusVictory_Cycle.PickNewColony](../Web/index.html#lookup=QuestNode_Root_ArchonexusVictory_Cycle.PickNewColony)

[[RW 29 - Ideology#29.09|Related investigation 29.09 · Run each Archonexus transfer and final result]]

## 54.05

- [x] **Can Odyssey fishing produce Biotech or Anomaly items instead of a fish?**

1. A pawn completes the Odyssey fishing job in a water body whose biome defines a rare catches maker.
2. The catch resolver tests polluted-water toxification first. Otherwise a non-animal fisher can make a one-percent rare roll when the map-wide rare timer permits it. The generated biome pool can include MayRequire-gated PoluxSeed, HarbingerSeed or an Anomaly tome. The completion toil handles possible negative catches separately.
3. Successful placement of a rare result produces the selected items, records the map's last rare catch tick and sends the rare result letter. Ordinary fish instead decrement fish population and publish the SlaughteredFish event, so catching an unusual item does not execute that ordinary fish branch.

**Exceptions and recovery**  No Odyssey or no valid water body yields an empty catch. Disabling Biotech or Anomaly removes only their gated loot branches. An empty rare generation falls through to ordinary fish. A negative result prevents the ordinary or rare payout path on that job completion.

**Evidence**  `FishingUtility.GetCatchesFor, JobDriver_Fish.CompleteFishingToil, DirectXmlToObjectNew.ValidateMayRequires, ThingSetMakers_Fishing.xml`

[Trace in browser](../Web/chains.html#54.05) · [FishingUtility.GetCatchesFor](../Web/index.html#lookup=FishingUtility.GetCatchesFor) · [JobDriver_Fish.CompleteFishingToil](../Web/index.html#lookup=JobDriver_Fish.CompleteFishingToil) · [DirectXmlToObjectNew.ValidateMayRequires](../Web/index.html#lookup=DirectXmlToObjectNew.ValidateMayRequires)

[[RW 33 - Odyssey#33.08|Related investigation 33.08 · Test new biomes, landmarks, fishing and wildlife]]

## 54.06

- [x] **What does Biotech pollution do to Odyssey catches?**

1. A fishing attempt resolves a valid Odyssey water body carrying Biotech's terrain pollution.
2. FishingUtility reads the water body's PollutionPct and uses the tox fish curve before trying rare or ordinary fish. It gives zero tox chance at 5% pollution and 60% at 80%. The tox branch forces Fish_Toxfish and sets rare false.
3. Contaminating the shared water body can change the resulting food definition even when the fisher stands on a clear adjacent cell. Toxfish go through the regular population-limited catch and depletion logic.

**Exceptions and recovery**  Without Odyssey the fishing resolver returns no catch. With pollution absent, the curve gives no tox roll. Cleaner water reduces the tox roll and lets the normal rare and ordinary branches compete again.

**Evidence**  `FishingUtility.GetCatchesFor, WaterBody.PollutionPct, JobDriver_Fish.CompleteFishingToil, WaterBodyTracker.Notify_Fished`

[Trace in browser](../Web/chains.html#54.06) · [FishingUtility.GetCatchesFor](../Web/index.html#lookup=FishingUtility.GetCatchesFor) · [WaterBody.get_PollutionPct](../Web/index.html#lookup=WaterBody.get_PollutionPct) · [JobDriver_Fish.CompleteFishingToil](../Web/index.html#lookup=JobDriver_Fish.CompleteFishingToil) · [WaterBodyTracker.Notify_Fished](../Web/index.html#lookup=WaterBodyTracker.Notify_Fished)

[[RW 31 - Biotech mechs and waste#31.05|Related investigation 31.05 · Trace pollution spread, cleanup, freezing and disposal]]

## 54.07

- [x] **Can an Anomaly ghoul get Odyssey's blood warmer?**

1. A colony with Odyssey and Anomaly can craft the new ghoul part after Ghoul Enhancements research at the Bioferrite Shaper.
2. The Odyssey item, hediff and recipe explicitly require Anomaly. The recipe restricts the target to a ghoul and installs the hediff without anesthesia or a configured surgery outcome effect. The part definition makes the new organ solid, 0.8 efficient and offsets the pawn's minimum comfortable temperature by -26.
3. Installation changes the ghoul's temperature tolerance and installs a part with lower than full efficiency. The item's hediff names the part as a recovered thing when removed.

**Exceptions and recovery**  Without Anomaly the Odyssey blood warmer definitions are excluded. On a non-ghoul the mutant prerequisite rejects the operation. The temperature offset does not by itself give vacuum immunity.

**Evidence**  `Recipe_Surgery.AvailableOnNow, Recipe_InstallImplant.ApplyOnPawn, DirectXmlToObjectNew.ValidateMayRequires, Hediffs_BodyParts_Prosthetic.xml`

[Trace in browser](../Web/chains.html#54.07) · [Recipe_Surgery.AvailableOnNow](../Web/index.html#lookup=Recipe_Surgery.AvailableOnNow) · [Recipe_InstallImplant.ApplyOnPawn](../Web/index.html#lookup=Recipe_InstallImplant.ApplyOnPawn) · [DirectXmlToObjectNew.ValidateMayRequires](../Web/index.html#lookup=DirectXmlToObjectNew.ValidateMayRequires)

[[RW 10 - Injury and medicine#10.07|Related investigation 10.07 · Compare surgery failure types and implants]]

## 54.08

- [x] **Does Anomaly ghoul infusion erase Biotech genes or displace Ideology and Royalty state?**

1. A successful Anomaly infusion targets an adult humanlike with a Biotech Furskin gene and an existing ideology or royal title.
2. The surgery invokes mutant transformation. Turning refreshes the gene tracker, rechecks pawn needs and work, and clears the ideology when the mutant definition disables it. The ghoul inherits disableTitles and disablesIdeo, and adds a Biotech-gated Furskin suppression entry.
3. Furskin becomes inactive through the mutant's disabled-gene predicate while remaining an entry in the genome. The current ideology is cleared while turned. The Royalty tracker returns an empty list of titles in effect while the mutant flag disables them, and Turn asks the tracker to refresh available abilities.

**Exceptions and recovery**  Without Biotech the Furskin entry cannot load. Without Ideology or Royalty their respective systems are unavailable. The rule targets the listed gene and does not support treating the whole genotype as erased.

**Evidence**  `Recipe_GhoulInfusion.ApplyOnPawn, MutantUtility.SetPawnAsMutantInstantly, Pawn_MutantTracker.Turn, Gene.Active, Pawn_GeneTracker.Reset, Pawn_RoyaltyTracker.AllTitlesInEffectForReading, Mutants.xml`

[Trace in browser](../Web/chains.html#54.08) · [Recipe_GhoulInfusion.ApplyOnPawn](../Web/index.html#lookup=Recipe_GhoulInfusion.ApplyOnPawn) · [MutantUtility.SetPawnAsMutantInstantly](../Web/index.html#lookup=MutantUtility.SetPawnAsMutantInstantly) · [Pawn_MutantTracker.Turn](../Web/index.html#lookup=Pawn_MutantTracker.Turn) · [Gene.get_Active](../Web/index.html#lookup=Gene.get_Active) · [Pawn_GeneTracker.Reset](../Web/index.html#lookup=Pawn_GeneTracker.Reset) · [Pawn_RoyaltyTracker.get_AllTitlesInEffectForReading](../Web/index.html#lookup=Pawn_RoyaltyTracker.get_AllTitlesInEffectForReading)

[[RW 34 - Expansion combinations#34.03|Related investigation 34.03 · Test ideology rules on genes, children and nonhuman pawns]]

