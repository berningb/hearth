# Quest selection and fallback

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 94 - Quest selection and fallback#94.01|94.01 · When does a C# quest reuse a world pawn or generate a new one even when an eligible pawn exists?]]
- [[RW 94 - Quest selection and fallback#94.02|94.02 · How does the XML quest chooser fall back among a faction leader, a royal asker and no asker?]]
- [[RW 94 - Quest selection and fallback#94.03|94.03 · Why can a quest show fewer reward choices than requested or repeat an item across packages?]]
- [[RW 94 - Quest selection and fallback#94.04|94.04 · How can a quest keep reward parts shared between options and ask for the favor recipient after completion?]]
- [[RW 94 - Quest selection and fallback#94.05|94.05 · How does the Archonexus picker turn goods across maps and caravans into seven selectable item rows?]]
- [[RW 94 - Quest selection and fallback#94.06|94.06 · Which Archonexus choices take effect before the player actually picks the new tile?]]
- [[RW 94 - Quest selection and fallback#94.07|94.07 · How are ideology hair, beard and tattoo choices seeded, and what happens when all styles are filtered out?]]
- [[RW 94 - Quest selection and fallback#94.08|94.08 · How do crafting and trader generation select an Ideology style for the same item definition?]]
- [[RW 94 - Quest selection and fallback#94.09|94.09 · How does a quest letter choose its jump target or replace its recipient list at delivery?]]

## 94.01

- [x] **When does a C# quest reuse a world pawn or generate a new one even when an eligible pawn exists?**

1. Royalty shuttle-crash rescue calls the C# GetPawn helper for Empire civilians, soldiers and the titled asker.
2. The helper filters living pawns by requested kind, faction, world state, title or violence requirements, and rejects world pawns reserved by another quest. If generation is enabled, it rolls clamp(1 minus count divided by 10) for a fresh pawn.
3. With six matching candidates the generation roll is 40% before checking faction eligibility. Otherwise the helper randomly chooses an existing candidate, optionally redresses it, records its visible faction and tracks it in quest generation.

**Exceptions and recovery**  The helper accepts world-pawn-only combined with fresh generation, as the shuttle rescue demonstrates. The similarly named XML QuestNode_GetPawn rejects that combination during its test pass.

**Evidence**  `QuestNode_Root_ShuttleCrash_Rescue.RunInt, QuestGen_Pawns.GetPawn, QuestGen_Pawns.GetPawnTest, QuestGen_Pawns.ExistingUsablePawns, QuestGen_Pawns.IsGoodPawn, QuestGen_Pawns.TryFindFactionForPawnGeneration, QuestNode_GetPawn.TestRunInt, Royalty/Defs/QuestScriptDefs/Script_ShuttleCrash_Rescue.xml`

[Trace in browser](../Web/chains.html#94.01) · [QuestNode_Root_ShuttleCrash_Rescue.RunInt](../Web/index.html#lookup=QuestNode_Root_ShuttleCrash_Rescue.RunInt) · [QuestGen_Pawns.GetPawn](../Web/index.html#lookup=QuestGen_Pawns.GetPawn) · [QuestGen_Pawns.GetPawnTest](../Web/index.html#lookup=QuestGen_Pawns.GetPawnTest) · [QuestGen_Pawns.ExistingUsablePawns](../Web/index.html#lookup=QuestGen_Pawns.ExistingUsablePawns) · [QuestGen_Pawns.IsGoodPawn](../Web/index.html#lookup=QuestGen_Pawns.IsGoodPawn) · [QuestGen_Pawns.TryFindFactionForPawnGeneration](../Web/index.html#lookup=QuestGen_Pawns.TryFindFactionForPawnGeneration) · [QuestNode_GetPawn.TestRunInt](../Web/index.html#lookup=QuestNode_GetPawn.TestRunInt)

[[RW 26 - Quest lifecycle#26.01|Related investigation 26.01 · Trace random roots, special roots and supporting scripts]]

## 94.02

- [x] **How does the XML quest chooser fall back among a faction leader, a royal asker and no asker?**

1. The Royalty Util_DecideRandomAsker script has weighted null, leader and royal branches. It defaults null to 0.15, leader to 0.25 and royal to 0.60.
2. RandomNode only admits positive-weight children whose test passes on a slate copy. The XML pawn node reuses a valid prefilled asker, otherwise filters eligible pawns. The default royal seniority band is 100–850 and the royal branch can generate a new titled pawn.
3. For a fresh royal, generation selects a title within that faction and band by title commonality. Without an explicit kind it tries exact required-title kinds before kinds listing that title as an option, then falls back to a humanlike kind if necessary.

**Exceptions and recovery**  The optional bedroom research filter has a fallback within generation if no entitled title in that faction passes the research check. A generation-only same-layer settlement filter requires a valid map tile and does not retest already existing candidates.

**Evidence**  `QuestNode_RandomNode.GetNodesCanRun, QuestNode_RandomNode.RunInt, QuestNode_GetPawn.TestRunInt, QuestNode_GetPawn.RunInt, QuestNode_GetPawn.IsGoodPawn, QuestNode_GetPawn.TryFindFactionForPawnGeneration, QuestNode_GetPawn.GeneratePawn, Royalty/Defs/QuestScriptDefs/Utility/Scripts_Utility.xml`

[Trace in browser](../Web/chains.html#94.02) · [QuestNode_RandomNode.GetNodesCanRun](../Web/index.html#lookup=QuestNode_RandomNode.GetNodesCanRun) · [QuestNode_RandomNode.RunInt](../Web/index.html#lookup=QuestNode_RandomNode.RunInt) · [QuestNode_GetPawn.TestRunInt](../Web/index.html#lookup=QuestNode_GetPawn.TestRunInt) · [QuestNode_GetPawn.RunInt](../Web/index.html#lookup=QuestNode_GetPawn.RunInt) · [QuestNode_GetPawn.IsGoodPawn](../Web/index.html#lookup=QuestNode_GetPawn.IsGoodPawn) · [QuestNode_GetPawn.TryFindFactionForPawnGeneration](../Web/index.html#lookup=QuestNode_GetPawn.TryFindFactionForPawnGeneration) · [QuestNode_GetPawn.GeneratePawn](../Web/index.html#lookup=QuestNode_GetPawn.GeneratePawn)

[[RW 26 - Quest lifecycle#26.01|Related investigation 26.01 · Trace random roots, special roots and supporting scripts]]

## 94.03

- [x] **Why can a quest show fewer reward choices than requested or repeat an item across packages?**

1. GiveRewards resolves the giver, value and allowed reward types before attempting variants. It defaults to three, or one for an auto-accept root or an eligible hostile-faction goodwill reward.
2. With multiple variants and goodwill allowed, the first choice can try social-only. With at least three variants, a second qualifying attempt can try royal favor. Other attempts prefer items if permitted. Once a pawn reward exists, later passes set the item-only flag.
3. The nonrepeating generator checks overlapping inner item definitions across up to ten rolls, then returns its last result even if it overlaps. The outer pass rejects matching non-item reward type sets and identical item-definition sets for a pure item package.

**Exceptions and recovery**  A rejected attempt adds no choice, so the count can fall below the requested count. A partially overlapping package can survive, and the ten-roll check ignores minified wrappers for its item comparison.

**Evidence**  `QuestGen_Rewards.GiveRewards, QuestGen_Rewards.GenerateRewards, QuestGen_Rewards.TryGenerateRewards_SocialOnly, QuestGen_Rewards.TryGenerateRewards_RoyalFavorOnly, QuestGen_Rewards.TryGenerateRewards_ThingsOnly, QuestGen_Rewards.TryGenerateNonRepeatingRewards`

[Trace in browser](../Web/chains.html#94.03) · [QuestGen_Rewards.GiveRewards](../Web/index.html#lookup=QuestGen_Rewards.GiveRewards) · [QuestGen_Rewards.GenerateRewards](../Web/index.html#lookup=QuestGen_Rewards.GenerateRewards) · [QuestGen_Rewards.TryGenerateRewards_SocialOnly](../Web/index.html#lookup=QuestGen_Rewards.TryGenerateRewards_SocialOnly) · [QuestGen_Rewards.TryGenerateRewards_RoyalFavorOnly](../Web/index.html#lookup=QuestGen_Rewards.TryGenerateRewards_RoyalFavorOnly) · [QuestGen_Rewards.TryGenerateRewards_ThingsOnly](../Web/index.html#lookup=QuestGen_Rewards.TryGenerateRewards_ThingsOnly) · [QuestGen_Rewards.TryGenerateNonRepeatingRewards](../Web/index.html#lookup=QuestGen_Rewards.TryGenerateNonRepeatingRewards)

[[RW 26 - Quest lifecycle#26.04|Related investigation 26.04 · Compare rewards, scaling, letters and faction consequences]]

## 94.04

- [x] **How can a quest keep reward parts shared between options and ask for the favor recipient after completion?**

1. A reward script supplies a chosen-pawn signal and a node that creates the recipient prompt, as in the Core settlement trade request.
2. GiveRewards runs that node only if an actual generated reward uses the signal, then associates its new quest parts with each qualifying choice. Choosing a package removes other choices' private parts but retains parts shared with the selected package.
3. RoyalFavor with a chosen signal listens Always, so the later selection can carry a CHOSEN pawn after the quest has ended. Without that signal the favor part is set to pay the original accepter on its usual trigger.

**Exceptions and recovery**  When accepting with multiple choices unresolved, PreQuestAccept logs the problem and chooses the first remaining option. A choose-pawn letter without a usable pawn or signal does not appear as a selectable letter.

**Evidence**  `QuestGen_Rewards.GiveRewards, QuestPart_Choice.Choose, QuestPart_Choice.PreQuestAccept, Reward_RoyalFavor.GenerateQuestParts, QuestPart_GiveRoyalFavor.Notify_QuestSignalReceived, ChoiceLetter_ChoosePawn.get_CanShowInLetterStack, ChoiceLetter_ChoosePawn.Option_ChoosePawn, Core/Defs/QuestScriptDefs/Script_TradeRequest.xml`

[Trace in browser](../Web/chains.html#94.04) · [QuestGen_Rewards.GiveRewards](../Web/index.html#lookup=QuestGen_Rewards.GiveRewards) · [QuestPart_Choice.Choose](../Web/index.html#lookup=QuestPart_Choice.Choose) · [QuestPart_Choice.PreQuestAccept](../Web/index.html#lookup=QuestPart_Choice.PreQuestAccept) · [Reward_RoyalFavor.GenerateQuestParts](../Web/index.html#lookup=Reward_RoyalFavor.GenerateQuestParts) · [QuestPart_GiveRoyalFavor.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_GiveRoyalFavor.Notify_QuestSignalReceived) · [ChoiceLetter_ChoosePawn.get_CanShowInLetterStack](../Web/index.html#lookup=ChoiceLetter_ChoosePawn.get_CanShowInLetterStack) · [ChoiceLetter_ChoosePawn.Option_ChoosePawn](../Web/index.html#lookup=ChoiceLetter_ChoosePawn.Option_ChoosePawn)

[[RW 26 - Quest lifecycle#26.04|Related investigation 26.04 · Compare rewards, scaling, letters and faction consequences]]

## 94.05

- [x] **How does the Archonexus picker turn goods across maps and caravans into seven selectable item rows?**

1. The Ideology quest part opens its picker with five people, five animals, a script-selected relic limit and seven item rows.
2. The picker scans living player pawns across maps, caravans and travelling transport, excluding quest lodgers. It gets relic candidates from the primary ideology, and recursively scans wealth items on maps and in player-controlled travel holders. Drop-destroyed, fogged, ordinary-list relic and zero-allowance items are excluded from item rows.
3. Stack-compatible goods merge under one representative up to the definition's Archonexus count. Quality-bearing weapons or apparel, guns, and utility-layer apparel are separate entries. The item counter increments per checked row, independently of the represented quantity.

**Exceptions and recovery**  Items with the same definition but failing CanStackWith can occupy separate rows. The acceptance report requires at least one person and enforces each category maximum independently.

**Evidence**  `QuestPart_NewColony.Notify_QuestSignalReceived, Dialog_ChooseThingsForNewColony.PostOpen, Dialog_ChooseThingsForNewColony.DoRow, Dialog_ChooseThingsForNewColony.get_AcceptanceReport, MoveColonyUtility.IsBringableItem, MoveColonyUtility.IsDistinctArchonexusItem`

[Trace in browser](../Web/chains.html#94.05) · [QuestPart_NewColony.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_NewColony.Notify_QuestSignalReceived) · [Dialog_ChooseThingsForNewColony.PostOpen](../Web/index.html#lookup=Dialog_ChooseThingsForNewColony.PostOpen) · [Dialog_ChooseThingsForNewColony.DoRow](../Web/index.html#lookup=Dialog_ChooseThingsForNewColony.DoRow) · [Dialog_ChooseThingsForNewColony.get_AcceptanceReport](../Web/index.html#lookup=Dialog_ChooseThingsForNewColony.get_AcceptanceReport) · [MoveColonyUtility.IsBringableItem](../Web/index.html#lookup=MoveColonyUtility.IsBringableItem) · [MoveColonyUtility.IsDistinctArchonexusItem](../Web/index.html#lookup=MoveColonyUtility.IsDistinctArchonexusItem)

[[RW 29 - Ideology#29.09|Related investigation 29.09 · Run each Archonexus transfer and final result]]

## 94.06

- [x] **Which Archonexus choices take effect before the player actually picks the new tile?**

1. An eligible roster and item selection opens the confirmation dialog. Selecting an all-slave roster is valid but adds an explicit warning.
2. Confirmation warns about underfilled item choices, omitted relics or omitted equipped relics, and an existing escape ship. Once confirmed, it frees the selected slaves if every selected person was a slave, applies the stack counts and repairs items from the item list.
3. That same callback destroys the escape ship if present, then hands the roster to the cinematic and tile picker. With active nonclassic Ideology, selecting a tile then shows the new colony ideology dialog before world generation.

**Exceptions and recovery**  Canceling at the later tile picker emits the quest cancellation signal. These earlier confirmation mutations already ran and that callback has no rollback for them.

**Evidence**  `Dialog_ChooseThingsForNewColony.DoWindowContents, Dialog_ChooseThingsForNewColony.ConfirmArchonexusSettlementConsequences, MoveColonyUtility.GetAbandonedRelicsCarriedByPawns, QuestPart_NewColony.PostThingsSelected, QuestPart_NewColony.TileChosen, QuestPart_NewColony.InitMoveColony`

[Trace in browser](../Web/chains.html#94.06) · [Dialog_ChooseThingsForNewColony.DoWindowContents](../Web/index.html#lookup=Dialog_ChooseThingsForNewColony.DoWindowContents) · [Dialog_ChooseThingsForNewColony.ConfirmArchonexusSettlementConsequences](../Web/index.html#lookup=Dialog_ChooseThingsForNewColony.ConfirmArchonexusSettlementConsequences) · [MoveColonyUtility.GetAbandonedRelicsCarriedByPawns](../Web/index.html#lookup=MoveColonyUtility.GetAbandonedRelicsCarriedByPawns) · [QuestPart_NewColony.PostThingsSelected](../Web/index.html#lookup=QuestPart_NewColony.PostThingsSelected) · [QuestPart_NewColony.TileChosen](../Web/index.html#lookup=QuestPart_NewColony.TileChosen) · [QuestPart_NewColony.InitMoveColony](../Web/index.html#lookup=QuestPart_NewColony.InitMoveColony)

[[RW 29 - Ideology#29.09|Related investigation 29.09 · Run each Archonexus transfer and final result]]

## 94.07

- [x] **How are ideology hair, beard and tattoo choices seeded, and what happens when all styles are filtered out?**

1. IdeoStyleTracker builds its style tables from culture and meme tags, and invalidates counts and preview caches when frequency changes.
2. Each item receives frequency from matching weighted tags and its declared gender. Classic ideology sets tattoos to Never before mandatory fallbacks. If a whole category is unavailable the tracker enables Bald, NoBeard or the corresponding no-tattoo entry.
3. The ideology display uses its ID as the random seed and caches its selections. Tattoo preview excludes both no-tattoo entries and retries with equal weights for real tattoos when its weighted draw fails.

**Exceptions and recovery**  A pawn's actual choice also checks genes, mutant or creepjoiner form and the age filter. An empty weighted candidate pool returns the pawn picker fallback. The ideology preview can therefore show a tattoo when no real tattoo has a positive configured frequency.

**Evidence**  `IdeoStyleTracker.RecalculateAvailableStyleItems, IdeoStyleTracker.EnsureAtLeastOneStyleItemAvailable, IdeoStyleTracker.SetFrequency, IdeoStyleTracker.get_DisplayedHairDef, IdeoStyleTracker.get_DisplayedTattooDef, PawnStyleItemChooser.StyleItemChoiceLikelihoodFromTags, PawnStyleItemChooser.ChooseStyleItem, PawnStyleItemChooser.WantsToUseStyle`

[Trace in browser](../Web/chains.html#94.07) · [IdeoStyleTracker.RecalculateAvailableStyleItems](../Web/index.html#lookup=IdeoStyleTracker.RecalculateAvailableStyleItems) · [IdeoStyleTracker.EnsureAtLeastOneStyleItemAvailable](../Web/index.html#lookup=IdeoStyleTracker.EnsureAtLeastOneStyleItemAvailable) · [IdeoStyleTracker.SetFrequency](../Web/index.html#lookup=IdeoStyleTracker.SetFrequency) · [IdeoStyleTracker.get_DisplayedHairDef](../Web/index.html#lookup=IdeoStyleTracker.get_DisplayedHairDef) · [IdeoStyleTracker.get_DisplayedTattooDef](../Web/index.html#lookup=IdeoStyleTracker.get_DisplayedTattooDef) · [PawnStyleItemChooser.StyleItemChoiceLikelihoodFromTags](../Web/index.html#lookup=PawnStyleItemChooser.StyleItemChoiceLikelihoodFromTags) · [PawnStyleItemChooser.ChooseStyleItem](../Web/index.html#lookup=PawnStyleItemChooser.ChooseStyleItem) · [PawnStyleItemChooser.WantsToUseStyle](../Web/index.html#lookup=PawnStyleItemChooser.WantsToUseStyle)

[[RW 35 - Art and scale#35.04|Related investigation 35.04 · Trace pawn render trees, apparel, hair, wounds and equipment layers]]

## 94.08

- [x] **How do crafting and trader generation select an Ideology style for the same item definition?**

1. A single-product bill completes under Ideology, or a styleable item is generated for a faction trader.
2. A bill with local style uses its selected style. A global-style bill looks up that product in the player's primary ideology. Trader generation instead looks up the item in the trader faction's primary ideology.
3. The ideology lookup returns a stored ThingDef pair first. Otherwise classic mode checks selected global categories before the ideology's ordered categories. The first match is cached. Within a category, an unseeded lookup takes the first match, while a supplied precept can seed a choice among several.

**Exceptions and recovery**  The cache key is only the thing definition, so an existing cached result takes precedence on later lookups with another precept. SourcePrecept assignment skips setting a style for a definition with positive randomStyleChance.

**Evidence**  `Toils_Recipe.FinishRecipeAndStartStoringProduct, CompStyleable.PostPostGeneratedForTrader, CompStyleable.set_SourcePrecept, IdeoStyleTracker.StyleForThingDef, IdeoStyleTracker.ResetStyleForThing, StyleCategoryDef.GetStyleForThingDef`

[Trace in browser](../Web/chains.html#94.08) · [Toils_Recipe.FinishRecipeAndStartStoringProduct](../Web/index.html#lookup=Toils_Recipe.FinishRecipeAndStartStoringProduct) · [CompStyleable.PostPostGeneratedForTrader](../Web/index.html#lookup=CompStyleable.PostPostGeneratedForTrader) · [CompStyleable.set_SourcePrecept](../Web/index.html#lookup=CompStyleable.set_SourcePrecept) · [IdeoStyleTracker.StyleForThingDef](../Web/index.html#lookup=IdeoStyleTracker.StyleForThingDef) · [IdeoStyleTracker.ResetStyleForThing](../Web/index.html#lookup=IdeoStyleTracker.ResetStyleForThing) · [StyleCategoryDef.GetStyleForThingDef](../Web/index.html#lookup=StyleCategoryDef.GetStyleForThingDef)

[[RW 29 - Ideology#29.02|Related investigation 29.02 · Resolve memes, precepts, apparel, food and mood conflicts]]

## 94.09

- [x] **How does a quest letter choose its jump target or replace its recipient list at delivery?**

1. A quest letter is generated with optional look targets and optional recipient input sources, then receives its activation signal.
2. Generation accepts Things, WorldObjects, maps via their parent, and GlobalTargetInfo. At delivery, a valid preconfigured target wins. Otherwise an enabled signal fallback tries the SUBJECT argument. A choose-pawn letter can load map free colonists, then replace them with the signaled caravan's free colonists, then replace that list from saved signals if requested.
3. Delivery clones the letter, allocates its ID, formats label and text from signal arguments, and sends it to the stack. The tracked pawn list can be assembled from both SUBJECT and SENT and loses dead pawns at the point of choosing the final list.

**Exceptions and recovery**  Unsupported target objects are skipped. Empty choice-letter text suppresses delivery. The dead-pawn look-target filter applies after the signal fallback, so it can leave a previously valid target list empty.

**Evidence**  `QuestNode_Letter.RunInt, QuestGenUtility.ToLookTargets, QuestPart_Letter.Notify_QuestSignalReceived, SignalArgsUtility.TryGetLookTargets, QuestPart_Letter.ExposeData`

[Trace in browser](../Web/chains.html#94.09) · [QuestNode_Letter.RunInt](../Web/index.html#lookup=QuestNode_Letter.RunInt) · [QuestGenUtility.ToLookTargets](../Web/index.html#lookup=QuestGenUtility.ToLookTargets) · [QuestPart_Letter.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_Letter.Notify_QuestSignalReceived) · [SignalArgsUtility.TryGetLookTargets](../Web/index.html#lookup=SignalArgsUtility.TryGetLookTargets) · [QuestPart_Letter.ExposeData](../Web/index.html#lookup=QuestPart_Letter.ExposeData)

[[RW 26 - Quest lifecycle#26.04|Related investigation 26.04 · Compare rewards, scaling, letters and faction consequences]]

