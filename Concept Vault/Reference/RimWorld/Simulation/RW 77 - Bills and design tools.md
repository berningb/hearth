# Bills and design tools

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 77 - Bills and design tools#77.01|77.01 · Why does increasing a bill’s target also move its unpause threshold?]]
- [[RW 77 - Bills and design tools#77.02|77.02 · Why might a shelf appear only through a submenu in a bill’s destination selector?]]
- [[RW 77 - Bills and design tools#77.03|77.03 · When does choosing a style or graphic variant affect the next item a bill produces?]]
- [[RW 77 - Bills and design tools#77.04|77.04 · What does a category checkbox change when the thing-filter tree is searched or collapsed?]]
- [[RW 77 - Bills and design tools#77.05|77.05 · What does toggling an Undiscovered Item row do without revealing its name?]]
- [[RW 77 - Bills and design tools#77.06|77.06 · Why does Place Blueprints on a monument sometimes create only part of the plan?]]
- [[RW 77 - Bills and design tools#77.07|77.07 · When does a completed monument count as destroyed even if its planned parts still stand?]]
- [[RW 77 - Bills and design tools#77.08|77.08 · Does spawning a sketch fail as a whole when one element cannot be placed?]]
- [[RW 77 - Bills and design tools#77.09|77.09 · How does a sketch suggest roofing for closed rooms without roofing an open courtyard?]]
- [[RW 77 - Bills and design tools#77.10|77.10 · What happens after confirming where to plant a special seed item?]]
- [[RW 77 - Bills and design tools#77.11|77.11 · Which planting orders survive merging or splitting a seed stack?]]
- [[RW 77 - Bills and design tools#77.12|77.12 · Can a full bookcase treat one of its own books differently from a book waiting to be hauled in?]]
- [[RW 77 - Bills and design tools#77.13|77.13 · How does a bookcase book become a reading job and where does the book go afterward?]]

## 77.01

- [x] **Why does increasing a bill’s target also move its unpause threshold?**

1. A production bill is in TargetCount mode. The player edits the main target in the config window with pause-on-satisfied enabled.
2. The window stores the previous target before editing, then adds the target delta to unpauseWhenYouHave and floors the result at zero. Both entries receive the recipe’s targetCountAdjustment. A separate check keeps the unpause threshold below the target.
3. A bill edited from 20 target and 10 unpause to 30 target normally moves unpause to 20. Subsequent ShouldDoNow decisions use the updated thresholds and the current product count. Toggling equipment, taint, condition or quality changes the count independently.

**Exceptions and recovery**  A large downward edit can hit the floor or the below-target clamp. The threshold change is relative to the actual edit, so reading only the final main target cannot reconstruct what its former unpause value was.

**Evidence**  `Dialog_BillConfig.DoWindowContents, Bill_Production.ShouldDoNow, RecipeWorkerCounter.CountProducts, RecipeWorkerCounter.CountValidThing`

[Trace in browser](../Web/chains.html#77.01) · [Dialog_BillConfig.DoWindowContents](../Web/index.html#lookup=Dialog_BillConfig.DoWindowContents) · [Bill_Production.ShouldDoNow](../Web/index.html#lookup=Bill_Production.ShouldDoNow) · [RecipeWorkerCounter.CountProducts](../Web/index.html#lookup=RecipeWorkerCounter.CountProducts) · [RecipeWorkerCounter.CountValidThing](../Web/index.html#lookup=RecipeWorkerCounter.CountValidThing)

[[RW 05 - Bills and production#05.05|Related investigation 05.05 · Verify do-until counts across equipped, reserved and damaged items]]

## 77.02

- [x] **Why might a shelf appear only through a submenu in a bill’s destination selector?**

1. The player opens a specific output or counting-group dropdown with several shelves, some linked together.
2. FillOutputDropdownOptions walks ordered slot groups. Linked shelves are represented by their unique group, while supported unlinked storage appears individually. Group labels with more than two choices get submenus when another nonempty category exists.
3. The selected action updates either SetStoreMode with SpecificStockpile or SetIncludeGroup, depending on which dropdown was opened. The same menu generator is reused for these two distinct fields.

**Exceptions and recovery**  A listed group can show Incompatible and have no selection action when the recipe counter says it cannot possibly store the bill output. Passing that static compatibility still does not guarantee a free or reachable cell at completion.

**Evidence**  `Dialog_BillConfig.FillOutputDropdownOptions, Dialog_BillConfig.ShouldCollapseGroup, Dialog_BillConfig.FillSlotGroupOptions, RecipeWorkerCounter.CanPossiblyStore, Bill_Production.SetStoreMode, Bill_Production.SetIncludeGroup`

[Trace in browser](../Web/chains.html#77.02) · [Dialog_BillConfig.FillOutputDropdownOptions](../Web/index.html#lookup=Dialog_BillConfig.FillOutputDropdownOptions) · [Dialog_BillConfig.ShouldCollapseGroup](../Web/index.html#lookup=Dialog_BillConfig.ShouldCollapseGroup) · [Dialog_BillConfig.FillSlotGroupOptions](../Web/index.html#lookup=Dialog_BillConfig.FillSlotGroupOptions) · [RecipeWorkerCounter.CanPossiblyStore](../Web/index.html#lookup=RecipeWorkerCounter.CanPossiblyStore) · [Bill_Production.SetStoreMode](../Web/index.html#lookup=Bill_Production.SetStoreMode) · [Bill_Production.SetIncludeGroup](../Web/index.html#lookup=Bill_Production.SetIncludeGroup)

[[RW 05 - Bills and production#05.08|Related investigation 05.08 · Trace output placement, return trips and blocked drops]]

## 77.03

- [x] **When does choosing a style or graphic variant affect the next item a bill produces?**

1. Ideology classic mode is active. A bill has a produced definition with style categories and the player changes its style in the config menu.
2. The menu sets globalStyle, style and graphicIndexOverride as distinct fields. Basic clears them. A chosen style with randomized subgraphics can instead record one exact index. The global choice records that mode and clears the fixed index.
3. On recipe completion the product flow chooses the current ideology style in global mode or the stored style otherwise. It passes the style and optional override into generated product processing.

**Exceptions and recovery**  The UI also displays a no-styles case. The completion style selection is gated on one product entry. A global style selection can resolve differently after the player ideology’s style changes.

**Evidence**  `Dialog_BillConfig.DoWindowContents, Toils_Recipe.FinishRecipeAndStartStoringProduct, GenRecipe.MakeRecipeProducts, GenRecipe.PostProcessProduct`

[Trace in browser](../Web/chains.html#77.03) · [Dialog_BillConfig.DoWindowContents](../Web/index.html#lookup=Dialog_BillConfig.DoWindowContents) · [Toils_Recipe.FinishRecipeAndStartStoringProduct](../Web/index.html#lookup=Toils_Recipe.FinishRecipeAndStartStoringProduct) · [GenRecipe.MakeRecipeProducts](../Web/index.html#lookup=GenRecipe.MakeRecipeProducts) · [GenRecipe.PostProcessProduct](../Web/index.html#lookup=GenRecipe.PostProcessProduct)

[[RW 29 - Ideology#29.02|Related investigation 29.02 · Resolve memes, precepts, apparel, food and mood conflicts]]

## 77.04

- [x] **What does a category checkbox change when the thing-filter tree is searched or collapsed?**

1. A storage or ingredient filter shows a category whose rows can be collapsed or shaded by Quick Search.
2. Listing_TreeThingFilter computes the mixed checkbox state and sends changes to ThingFilter.SetAllow with the category def and hidden-def and hidden-special exclusions. A special-filter row instead edits that individual special rule.
3. The category operation modifies the eligible category descendants independently of which individual rows happen to be expanded. The search display alters matching and presentation, while the category checkbox still acts on the category as passed to SetAllow.

**Exceptions and recovery**  Hidden special filters can be computed by asking whether any parent-allowed descendant could match the worker. A special filter unavailable in that context is excluded from bulk mutation. The final storage acceptance still combines the selected filter with its parent.

**Evidence**  `Listing_TreeThingFilter.DoCategory, Listing_TreeThingFilter.AllowanceStateOf, Listing_TreeThingFilter.DoSpecialFilter, Listing_TreeThingFilter.CalculateHiddenSpecialFilters, ThingFilter.SetAllow, StorageSettings.AllowedToAccept`

[Trace in browser](../Web/chains.html#77.04) · [Listing_TreeThingFilter.DoCategory](../Web/index.html#lookup=Listing_TreeThingFilter.DoCategory) · [Listing_TreeThingFilter.AllowanceStateOf](../Web/index.html#lookup=Listing_TreeThingFilter.AllowanceStateOf) · [Listing_TreeThingFilter.DoSpecialFilter](../Web/index.html#lookup=Listing_TreeThingFilter.DoSpecialFilter) · [Listing_TreeThingFilter.CalculateHiddenSpecialFilters](../Web/index.html#lookup=Listing_TreeThingFilter.CalculateHiddenSpecialFilters) · [ThingFilter.SetAllow](../Web/index.html#lookup=ThingFilter.SetAllow) · [StorageSettings.AllowedToAccept](../Web/index.html#lookup=StorageSettings.AllowedToAccept)

[[RW 03 - Zones and permissions#03.07|Related investigation 03.07 · Resolve quality, hit points, freshness, taint and special filters]]

## 77.05

- [x] **What does toggling an Undiscovered Item row do without revealing its name?**

1. A thing-filter branch contains definitions hidden by discovery rules. The tree presents a generic undiscovered entry.
2. DoCategoryChildren collects the applicable undiscovered definitions. DoUndiscoveredEntry initializes its control from the first grouped definition and applies a checkbox change to every definition passed in that grouped row.
3. The underlying allowed-def list changes even though the visible UI continues to hide individual names. Real storage and ingredient checks later read the actual def allowances, not the placeholder label.

**Exceptions and recovery**  The checkbox is based on the first grouped def rather than a separate tri-state across them. A grouped display can therefore show one state even when the definitions originally had mixed states.

**Evidence**  `Listing_TreeThingFilter.DoCategoryChildren, Listing_TreeThingFilter.DoUndiscoveredEntry, ThingFilter.Allows, ThingFilter.SetAllow, StorageSettings.AllowedToAccept`

[Trace in browser](../Web/chains.html#77.05) · [Listing_TreeThingFilter.DoCategoryChildren](../Web/index.html#lookup=Listing_TreeThingFilter.DoCategoryChildren) · [Listing_TreeThingFilter.DoUndiscoveredEntry](../Web/index.html#lookup=Listing_TreeThingFilter.DoUndiscoveredEntry) · [ThingFilter.Allows](../Web/index.html#lookup=ThingFilter.Allows) · [ThingFilter.SetAllow](../Web/index.html#lookup=ThingFilter.SetAllow) · [StorageSettings.AllowedToAccept](../Web/index.html#lookup=StorageSettings.AllowedToAccept)

[[RW 03 - Zones and permissions#03.07|Related investigation 03.07 · Resolve quality, hit points, freshness, taint and special filters]]

## 77.06

- [x] **Why does Place Blueprints on a monument sometimes create only part of the plan?**

1. A Royalty monument marker is spawned with a rotated sketch. The player orders all missing plans or a selected family of similar parts.
2. The command loops over matching sketch entities and skips parts already present as a matching structure, blueprint or frame. It also requires an unblocked spawn position and an allowed designator. Preferred stuff can temporarily fill a missing sketch material during the blueprint spawn call.
3. Only the passing parts become player blueprints. The temporary preferred stuff is cleared from the sketch after spawning, so a choice can drive that placement without replacing the quest’s underlying flexible requirement.

**Exceptions and recovery**  A blocked or unavailable part remains missing while other parts can still be placed. Ordinary outside work can also fail a monument overlap test when its footprint collides with an unbuilt part and does not match the permitted alignment and material conditions.

**Evidence**  `MonumentMarker.GetGizmos, MonumentMarker.PlaceAllBlueprints, MonumentMarker.PlaceBlueprintsSimilarTo, MonumentMarker.PlaceBlueprint, MonumentMarker.AllowsPlacingBlueprint, BuildCopyCommandUtility.FindAllowedDesignator`

[Trace in browser](../Web/chains.html#77.06) · [MonumentMarker.GetGizmos](../Web/index.html#lookup=MonumentMarker.GetGizmos) · [MonumentMarker.PlaceAllBlueprints](../Web/index.html#lookup=MonumentMarker.PlaceAllBlueprints) · [MonumentMarker.PlaceBlueprintsSimilarTo](../Web/index.html#lookup=MonumentMarker.PlaceBlueprintsSimilarTo) · [MonumentMarker.PlaceBlueprint](../Web/index.html#lookup=MonumentMarker.PlaceBlueprint) · [MonumentMarker.AllowsPlacingBlueprint](../Web/index.html#lookup=MonumentMarker.AllowsPlacingBlueprint) · [BuildCopyCommandUtility.FindAllowedDesignator](../Web/index.html#lookup=BuildCopyCommandUtility.FindAllowedDesignator)

[[RW 06 - Construction#06.01|Related investigation 06.01 · Check placement footprints, rotation, terrain and clearance]]

## 77.07

- [x] **When does a completed monument count as destroyed even if its planned parts still stand?**

1. The last matching structure or terrain piece is complete and the monument marker is still active.
2. The marker tests AllDone every 177 staggered ticks and sends MonumentCompleted when it first passes. If an existing completed part later fails the same match, the marker sends MonumentDestroyed. While the planned monument remains complete, it scans for disallowed extra artificial buildings on its sketch terrain cells.
3. The disallowed-building counter advances by 177 at each positive check. Reaching 60,000 sends the same destruction signal and removes the marker. A Royalty heir-change script can consume this signal to apply its configured goodwill penalty.

**Exceptions and recovery**  Removing the extra building resets the counter on the next clean check. Blueprints, frames and power conduits are excluded by the disallowed-building scan. A construction plan’s visible outline does not count as AllDone.

**Evidence**  `MonumentMarker.Tick, MonumentMarker.get_AllDone, MonumentMarker.get_FirstDisallowedBuilding, QuestUtility.SendQuestTargetSignals, Royalty/Defs/QuestScriptDefs/Script_ChangeRoyalHeir.xml`

[Trace in browser](../Web/chains.html#77.07) · [MonumentMarker.Tick](../Web/index.html#lookup=MonumentMarker.Tick) · [MonumentMarker.get_AllDone](../Web/index.html#lookup=MonumentMarker.get_AllDone) · [MonumentMarker.get_FirstDisallowedBuilding](../Web/index.html#lookup=MonumentMarker.get_FirstDisallowedBuilding) · [QuestUtility.SendQuestTargetSignals](../Web/index.html#lookup=QuestUtility.SendQuestTargetSignals)

[[RW 26 - Quest lifecycle#26.05|Related investigation 26.05 · Exercise success, partial success and failure where defined]]

## 77.08

- [x] **Does spawning a sketch fail as a whole when one element cannot be placed?**

1. A generator has a sketch with terrain, objects and optional per-element spawn and failure callbacks.
2. Sketch.Spawn computes its position offset, optionally clears edifices where layerable floor is planned, orders entities by SpawnOrder and invokes each entity’s Spawn with the selected mode and collision flags. A failed predicate or failed spawn calls the failure callback for only that element.
3. Later elements still execute. Normal mode can also place inferred roofs after objects are processed, with an in-bounds and already-roofed check. TransportPod mode keeps the spawned objects list and checks pairwise conflicting footprints when configured without wiping.

**Exceptions and recovery**  In pod mode if two spawned footprints could wipe one another, the code clears each applicable held transporter’s spawn wipe override. There is no plan-wide rollback of already placed terrain or objects after an individual failure.

**Evidence**  `Sketch.Spawn, Sketch.GetOffset, SketchThing.Spawn, SketchTerrain.Spawn, Sketch.GetSuggestedRoofCells, GenSpawn.SpawningWipes`

[Trace in browser](../Web/chains.html#77.08) · [Sketch.Spawn](../Web/index.html#lookup=Sketch.Spawn) · [Sketch.GetOffset](../Web/index.html#lookup=Sketch.GetOffset) · [SketchThing.Spawn](../Web/index.html#lookup=SketchThing.Spawn) · [SketchTerrain.Spawn](../Web/index.html#lookup=SketchTerrain.Spawn) · [Sketch.GetSuggestedRoofCells](../Web/index.html#lookup=Sketch.GetSuggestedRoofCells) · [GenSpawn.SpawningWipes](../Web/index.html#lookup=GenSpawn.SpawningWipes)

[[RW 22 - World and maps#22.04|Related investigation 22.04 · Follow generation step order for terrain, caves, resources and ruins]]

## 77.09

- [x] **How does a sketch suggest roofing for closed rooms without roofing an open courtyard?**

1. A sketch describes walls and other things, and a generator requests inferred roofs while spawning in Normal mode.
2. GetSuggestedRoofCells flood-fills cells inside the sketch occupied rectangle while treating sketch edifices that hold roofs as barriers. A discovered component touching the rectangle edge is classified as open and skipped.
3. An enclosed component yields its interior cells plus adjoining roof-holder cells within bounds, deduplicated. Normal generation can place constructed roofs over these cells if they are not already roofed.

**Exceptions and recovery**  This is inferred from the sketch, with no roofing in blueprint or pod spawn mode from this step. It is not a live map roof-support check and does not overwrite an existing roof.

**Evidence**  `Sketch.GetSuggestedRoofCells, Sketch.FloodFill, Sketch.EdificeAt, Sketch.Spawn, RoofGrid.SetRoof`

[Trace in browser](../Web/chains.html#77.09) · [Sketch.GetSuggestedRoofCells](../Web/index.html#lookup=Sketch.GetSuggestedRoofCells) · [Sketch.FloodFill](../Web/index.html#lookup=Sketch.FloodFill) · [Sketch.EdificeAt](../Web/index.html#lookup=Sketch.EdificeAt) · [Sketch.Spawn](../Web/index.html#lookup=Sketch.Spawn) · [RoofGrid.SetRoof](../Web/index.html#lookup=RoofGrid.SetRoof)

[[RW 18 - Buildings and rooms#18.04|Related investigation 18.04 · Test roof support, collapse chains and injury]]

## 77.10

- [x] **What happens after confirming where to plant a special seed item?**

1. The player selects a seed with CompPlantable and issues its Plant gizmo with an unused target slot on the stack.
2. The targeting callback validates the destination and can ask for confirmation when a nearby building would weaken the tree connection. Confirmation appends the cell to the seed’s list. Later WorkGiver_PlantSeed can issue clearing of an existing cuttable plant before sowing, or it can reserve a single seed and issue PlantSeed.
3. The job collects a seed, rechecks destination and order, approaches it and works using PlantWorkSpeed. DoPlant places the selected plant at growth 0.0001, marks it sown, records sowing and destroys the seed only following successful placement.

**Exceptions and recovery**  The UI can reject fog, roof, adjacent blockers, another seed or plant inside the spacing radius and grower buildings. The later work check also rejects unsuitable vacuum. Cancel Plant clears the list, which can invalidate active work. Failed placement does not enter the success-and-consume branch.

**Evidence**  `CompPlantable.CompGetGizmosExtra, CompPlantable.BeginTargeting, CompPlantable.CanPlantAt, WorkGiver_PlantSeed.HasJobOnThing, WorkGiver_PlantSeed.JobOnThing, JobDriver_PlantSeed.MakeNewToils, CompPlantable.DoPlant, Plants_Special.xml`

[Trace in browser](../Web/chains.html#77.10) · [CompPlantable.CompGetGizmosExtra](../Web/index.html#lookup=CompPlantable.CompGetGizmosExtra) · [CompPlantable.BeginTargeting](../Web/index.html#lookup=CompPlantable.BeginTargeting) · [CompPlantable.CanPlantAt](../Web/index.html#lookup=CompPlantable.CanPlantAt) · [WorkGiver_PlantSeed.HasJobOnThing](../Web/index.html#lookup=WorkGiver_PlantSeed.HasJobOnThing) · [WorkGiver_PlantSeed.JobOnThing](../Web/index.html#lookup=WorkGiver_PlantSeed.JobOnThing) · [JobDriver_PlantSeed.MakeNewToils](../Web/index.html#lookup=JobDriver_PlantSeed.MakeNewToils) · [CompPlantable.DoPlant](../Web/index.html#lookup=CompPlantable.DoPlant)

[[RW 16 - Agriculture and ecology#16.02|Related investigation 16.02 · Compare planting windows, harvest thresholds and plant cutting]]

## 77.11

- [x] **Which planting orders survive merging or splitting a seed stack?**

1. Two stacks of the same plantable item already have target cells set in their components, or a pawn takes a seed as one unit.
2. PreAbsorbStack copies all valid unique target cells from the source stack into the receiver. PostSplitOff similarly copies valid unique cells to the split piece. These callbacks do not distribute plant-cell lists in proportion to the number of units transferred.
3. The PlantSeed job records the original stack if it takes only part. After pickup it removes the chosen destination from that original and resets the carried seed’s list to just the chosen cell.

**Exceptions and recovery**  Outside that job-specific transfer path, splitting can leave both resulting stacks with the same queued cell. The work driver rechecks that a destination is still listed and plantable, so copied order metadata alone cannot create a second plant in an already invalidated spot.

**Evidence**  `ThingWithComps.TryAbsorbStack, ThingWithComps.SplitOff, CompPlantable.PreAbsorbStack, CompPlantable.PostSplitOff, CompPlantable.Notify_SeedRemovedFromStackForPlantingAt, CompPlantable.Notify_RemovedFromStackForPlantingAt, JobDriver_PlantSeed.MakeNewToils`

[Trace in browser](../Web/chains.html#77.11) · [ThingWithComps.TryAbsorbStack](../Web/index.html#lookup=ThingWithComps.TryAbsorbStack) · [ThingWithComps.SplitOff](../Web/index.html#lookup=ThingWithComps.SplitOff) · [CompPlantable.PreAbsorbStack](../Web/index.html#lookup=CompPlantable.PreAbsorbStack) · [CompPlantable.PostSplitOff](../Web/index.html#lookup=CompPlantable.PostSplitOff) · [CompPlantable.Notify_SeedRemovedFromStackForPlantingAt](../Web/index.html#lookup=CompPlantable.Notify_SeedRemovedFromStackForPlantingAt) · [CompPlantable.Notify_RemovedFromStackForPlantingAt](../Web/index.html#lookup=CompPlantable.Notify_RemovedFromStackForPlantingAt) · [JobDriver_PlantSeed.MakeNewToils](../Web/index.html#lookup=JobDriver_PlantSeed.MakeNewToils)

[[RW 04 - Hauling and storage#04.09|Related investigation 04.09 · Trace merging, deterioration, ownership and metadata]]

## 77.12

- [x] **Can a full bookcase treat one of its own books differently from a book waiting to be hauled in?**

1. A bookcase reaches capacity, calculated from maxItemsInCell times building footprint. A storage search or filter check considers a book already inside or a new book nearby.
2. Building_Bookcase.Accepts rejects a new external item at capacity, but allows an item already in its own book holder to continue to the filter and holder acceptance checks. The case is both a haul source and a non-slot destination.
3. Adding or removing books invalidates the cached contained-book beauty and room stats. Adding also registers the item with the haulable list. Changing storage settings explicitly rechecks the haul source inventory.

**Exceptions and recovery**  Ordinary despawn tries to drop its books nearby, while WillReplace keeps the container contents through that despawn path. Changing map while linked detaches the group and copies the prior group settings.

**Evidence**  `Building_Bookcase.get_MaximumBooks, Building_Bookcase.Accepts, Building_Bookcase.Notify_ItemAdded, Building_Bookcase.Notify_ItemRemoved, Building_Bookcase.Notify_SettingsChanged, Building_Bookcase.DeSpawn, Building_Bookcase.SpawnSetup`

[Trace in browser](../Web/chains.html#77.12) · [Building_Bookcase.get_MaximumBooks](../Web/index.html#lookup=Building_Bookcase.get_MaximumBooks) · [Building_Bookcase.Accepts](../Web/index.html#lookup=Building_Bookcase.Accepts) · [Building_Bookcase.Notify_ItemAdded](../Web/index.html#lookup=Building_Bookcase.Notify_ItemAdded) · [Building_Bookcase.Notify_ItemRemoved](../Web/index.html#lookup=Building_Bookcase.Notify_ItemRemoved) · [Building_Bookcase.Notify_SettingsChanged](../Web/index.html#lookup=Building_Bookcase.Notify_SettingsChanged) · [Building_Bookcase.DeSpawn](../Web/index.html#lookup=Building_Bookcase.DeSpawn) · [Building_Bookcase.SpawnSetup](../Web/index.html#lookup=Building_Bookcase.SpawnSetup)

[[RW 04 - Hauling and storage#04.04|Related investigation 04.04 · Test shelves, ground stacks and containers]]

## 77.13

- [x] **How does a bookcase book become a reading job and where does the book go afterward?**

1. A pawn has a reading policy, and both books on the map and books held by bookcases are potential candidates.
2. BookUtility collects allowed, reservable, reachable and visible books from both sources and prefers the subset that ProvidesOutcome for this pawn, sampling the broader list only if that subset is empty. Joy and learning can both call this selector.
3. The job goes to the book’s held position, carries the book, chooses a reading spot and checks the reading room bonus. A successful job finalizer asks HaulAIUtility for an ordinary storage job, so the return destination need not be its source bookcase.

**Exceptions and recovery**  An interrupted read tries a direct nearby drop rather than taking the normal completion return path. A bookcase location can still fail because of policy filters, political propriety, vacuum concern or the holder’s forbidden status.

**Evidence**  `Building_Bookcase.GetFloatMenuOptions, BookUtility.TryGetRandomBookToRead, BookUtility.IsValidBook, JoyGiver_Read.TryGiveJob, JobDriver_Reading.MakeNewToils, JobDriver_Reading.PrepareToReadBook, JobDriver_Reading.ReadBook, HaulAIUtility.HaulToStorageJob`

[Trace in browser](../Web/chains.html#77.13) · [Building_Bookcase.GetFloatMenuOptions](../Web/index.html#lookup=Building_Bookcase.GetFloatMenuOptions) · [BookUtility.TryGetRandomBookToRead](../Web/index.html#lookup=BookUtility.TryGetRandomBookToRead) · [BookUtility.IsValidBook](../Web/index.html#lookup=BookUtility.IsValidBook) · [JoyGiver_Read.TryGiveJob](../Web/index.html#lookup=JoyGiver_Read.TryGiveJob) · [JobDriver_Reading.MakeNewToils](../Web/index.html#lookup=JobDriver_Reading.MakeNewToils) · [JobDriver_Reading.PrepareToReadBook](../Web/index.html#lookup=JobDriver_Reading.PrepareToReadBook) · [JobDriver_Reading.ReadBook](../Web/index.html#lookup=JobDriver_Reading.ReadBook) · [HaulAIUtility.HaulToStorageJob](../Web/index.html#lookup=HaulAIUtility.HaulToStorageJob)

[[RW 13 - Pawn generation and advancement#13.05|Related investigation 13.05 · Test books, learning jobs and research bonuses]]

