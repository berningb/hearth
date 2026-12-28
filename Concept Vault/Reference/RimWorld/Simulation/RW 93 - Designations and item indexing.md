# Designations and item indexing

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 93 - Designations and item indexing#93.01|93.01 · How does smoothing become indexed work and what happens when its wall disappears?]]
- [[RW 93 - Designations and item indexing#93.02|93.02 · Why can creating a thing order remove its forbidden flag while loading that order keeps the saved flag?]]
- [[RW 93 - Designations and item indexing#93.03|93.03 · Which carried and contained objects can map search reveal and what does clicking their result select?]]
- [[RW 93 - Designations and item indexing#93.04|93.04 · Why can a vanished or renamed map-search result stick briefly even with a live remove callback?]]
- [[RW 93 - Designations and item indexing#93.05|93.05 · Can a reward summary group stacks that the inventory could not actually merge?]]
- [[RW 93 - Designations and item indexing#93.06|93.06 · Can a generated inhabitant pass the nominal 100 connected cells gate with only a 50-cell starting region?]]
- [[RW 93 - Designations and item indexing#93.07|93.07 · What happens if a recipe sends the object factory missing or unsuitable material?]]
- [[RW 93 - Designations and item indexing#93.08|93.08 · Why can changing material in the architect change an icon's image as well as its tint?]]
- [[RW 93 - Designations and item indexing#93.09|93.09 · When can a valid source sprite be packed into an atlas at half or quarter resolution?]]

## 93.01

- [x] **How does smoothing become indexed work and what happens when its wall disappears?**

1. A player designates a smoothable wall through the Smooth surface tool.
2. The tool delegates wall designation to SmoothSurfaceDesignatorUtility. The designation manager records the wall cell under both its definition and its indexed cell, marks its drawing cache dirty, and triggers designation feedback.
3. The smoothing work giver skips scanning when the definition has no entries. Otherwise it enumerates marked cells, verifies the mark, checks that both wall and cell can be reserved, and dispatches SmoothWall against the edifice.

**Exceptions and recovery**  If the cell is still marked when its edifice is missing or no longer smoothable, the work giver removes just that cell's smooth-wall designation as stale.

**Evidence**  `Designator_SmoothSurface.DesignateSingleCell, SmoothSurfaceDesignatorUtility.DesignateSmoothWall, DesignationManager.AddDesignation, DesignationManager.IndexDesignation, WorkGiver_ConstructSmoothWall.ShouldSkip, WorkGiver_ConstructSmoothWall.PotentialWorkCellsGlobal, WorkGiver_ConstructSmoothWall.HasJobOnCell, WorkGiver_ConstructSmoothWall.JobOnCell`

[Trace in browser](../Web/chains.html#93.01) · [Designator_SmoothSurface.DesignateSingleCell](../Web/index.html#lookup=Designator_SmoothSurface.DesignateSingleCell) · [SmoothSurfaceDesignatorUtility.DesignateSmoothWall](../Web/index.html#lookup=SmoothSurfaceDesignatorUtility.DesignateSmoothWall) · [DesignationManager.AddDesignation](../Web/index.html#lookup=DesignationManager.AddDesignation) · [DesignationManager.IndexDesignation](../Web/index.html#lookup=DesignationManager.IndexDesignation) · [WorkGiver_ConstructSmoothWall.ShouldSkip](../Web/index.html#lookup=WorkGiver_ConstructSmoothWall.ShouldSkip) · [WorkGiver_ConstructSmoothWall.PotentialWorkCellsGlobal](../Web/index.html#lookup=WorkGiver_ConstructSmoothWall.PotentialWorkCellsGlobal) · [WorkGiver_ConstructSmoothWall.HasJobOnCell](../Web/index.html#lookup=WorkGiver_ConstructSmoothWall.HasJobOnCell) · [WorkGiver_ConstructSmoothWall.JobOnCell](../Web/index.html#lookup=WorkGiver_ConstructSmoothWall.JobOnCell)

[[RW 06 - Construction#06.10|Related investigation 06.10 · Compare repairs, auto-rebuild, smoothing, mining and deconstruction]]

## 93.02

- [x] **Why can creating a thing order remove its forbidden flag while loading that order keeps the saved flag?**

1. A live thing-targeted designation is issued, or an existing designation is restored from a save.
2. AddDesignation rejects a duplicate of the same definition before doing anything, then clears the target's forbidden flag for a fresh thing designation. It indexes the order, runs the added callback and displays feedback.
3. For a haul designation the callback tells the haulable lister about the mark. Save loading instead discards null records and missing definitions, sets the manager, and rebuilds indexes directly at PostLoadInit without replaying the live unforbid or added callback.

**Exceptions and recovery**  A record needing a missing Thing or invalid cell is skipped during indexing. Old Plan designations take a migration branch that reconstructs plan cells rather than adding ordinary designation entries.

**Evidence**  `DesignationManager.AddDesignation, DesignationManager.ExposeData, DesignationManager.IndexDesignation, Designation.Notify_Added, ListerHaulables.HaulDesignationAdded, ForbidUtility.SetForbidden, Plan.CheckContiguous`

[Trace in browser](../Web/chains.html#93.02) · [DesignationManager.AddDesignation](../Web/index.html#lookup=DesignationManager.AddDesignation) · [DesignationManager.ExposeData](../Web/index.html#lookup=DesignationManager.ExposeData) · [DesignationManager.IndexDesignation](../Web/index.html#lookup=DesignationManager.IndexDesignation) · [Designation.Notify_Added](../Web/index.html#lookup=Designation.Notify_Added) · [ListerHaulables.HaulDesignationAdded](../Web/index.html#lookup=ListerHaulables.HaulDesignationAdded) · [ForbidUtility.SetForbidden](../Web/index.html#lookup=ForbidUtility.SetForbidden) · [Plan.CheckContiguous](../Web/index.html#lookup=Plan.CheckContiguous)

[[RW 03 - Zones and permissions#03.04|Related investigation 03.04 · Toggle forbidden items and doors]]

## 93.03

- [x] **Which carried and contained objects can map search reveal and what does clicking their result select?**

1. The player enters a nonempty map-search query for an object inside a holder.
2. The search tests selectable, showInSearch, current held map, fog, text match and visibility. It expands eligible player holders, non-bugged corpses and declared searchable contents. For qualifying pawns it enumerates equipment, apparel and inventory.
3. A matching held object receives an inventory or container icon. Clicking jumps toward it and selects the containing pawn, that pawn's corpse if present, or an immediate Thing holder as applicable.

**Exceptions and recovery**  Holding an item does not guarantee discovery. Non-player non-corpse holders stop before contents enumeration, and contents belonging to a hidden pawn fail visibility checks. The debug setting lifts fog and visibility checks but preserves the other entry conditions.

**Evidence**  `PlaySettings.DoMapControls, Dialog_MapSearch.CanAddThing, Dialog_MapSearch.ContentsFromThing, Dialog_MapSearch.ThingIsVisibleToPlayer, Dialog_MapSearch.DoExtraIcon, Dialog_MapSearch.ClikedOnElement`

[Trace in browser](../Web/chains.html#93.03) · [PlaySettings.DoMapControls](../Web/index.html#lookup=PlaySettings.DoMapControls) · [Dialog_MapSearch.CanAddThing](../Web/index.html#lookup=Dialog_MapSearch.CanAddThing) · [Dialog_MapSearch.ContentsFromThing](../Web/index.html#lookup=Dialog_MapSearch.ContentsFromThing) · [Dialog_MapSearch.ThingIsVisibleToPlayer](../Web/index.html#lookup=Dialog_MapSearch.ThingIsVisibleToPlayer) · [Dialog_MapSearch.DoExtraIcon](../Web/index.html#lookup=Dialog_MapSearch.DoExtraIcon) · [Dialog_MapSearch.ClikedOnElement](../Web/index.html#lookup=Dialog_MapSearch.ClikedOnElement)

[[RW 36 - Controls and feedback#36.01|Related investigation 36.01 · Trace selection hit tests, drag order and overlapping targets]]

## 93.04

- [x] **Why can a vanished or renamed map-search result stick briefly even with a live remove callback?**

1. A displayed result changes map, is destroyed, is hidden, or changes its label while the map-search window is open.
2. The dialog subscribes to map list additions and removals. The removal callback feeds through ContentsFromThing, whose CanAddThing gate excludes objects already in the result set. The base dialog independently calls the prune step on frames divisible by 20 while it is not searching.
3. That prune removes destroyed, off-map or hidden rows. A query change clears the rows and takes a fresh candidate snapshot, while rows that remain valid draw the object's current label.

**Exceptions and recovery**  A pure name change can leave a row whose live text no longer matches the query because the prune does not redo text matching. The snapshot search examines at most 500 candidates per draw pass and defers pruning during that pass.

**Evidence**  `Dialog_MapSearch.PostOpen, Dialog_MapSearch.PostClose, Dialog_MapSearch.TryRemoveElement, Dialog_MapSearch.ContentsFromThing, Dialog_MapSearch.CanAddThing, Dialog_MapSearch.CheckAnyElementRemoved, Dialog_MapSearch.DoLabel, Dialog_Search`1.WindowUpdate, Dialog_Search`1.Notify_CommonSearchChanged`

[Trace in browser](../Web/chains.html#93.04) · [Dialog_MapSearch.PostOpen](../Web/index.html#lookup=Dialog_MapSearch.PostOpen) · [Dialog_MapSearch.PostClose](../Web/index.html#lookup=Dialog_MapSearch.PostClose) · [Dialog_MapSearch.TryRemoveElement](../Web/index.html#lookup=Dialog_MapSearch.TryRemoveElement) · [Dialog_MapSearch.ContentsFromThing](../Web/index.html#lookup=Dialog_MapSearch.ContentsFromThing) · [Dialog_MapSearch.CanAddThing](../Web/index.html#lookup=Dialog_MapSearch.CanAddThing) · [Dialog_MapSearch.CheckAnyElementRemoved](../Web/index.html#lookup=Dialog_MapSearch.CheckAnyElementRemoved) · [Dialog_MapSearch.DoLabel](../Web/index.html#lookup=Dialog_MapSearch.DoLabel) · [Dialog_Search`1.WindowUpdate](../Web/index.html#lookup=Dialog_Search%601.WindowUpdate) · [Dialog_Search`1.Notify_CommonSearchChanged](../Web/index.html#lookup=Dialog_Search%601.Notify_CommonSearchChanged)

[[RW 36 - Controls and feedback#36.08|Related investigation 36.08 · Compare interface state with actual simulation state]]

## 93.05

- [x] **Can a reward summary group stacks that the inventory could not actually merge?**

1. The quest reward renderer asks for a compact description of its awarded items.
2. GenLabel builds ThingCounts then groups stackable definitions by thing def and stuff. It does not use the stack compatibility method or compare health, quality or other component state. The displayed order uses category and template market value.
3. Several stacks can appear as one name with xN and a single template controls any equipped or worn suffix. It is a summary of quantities and leaves the physical reward items untouched.

**Exceptions and recovery**  Normally stack-limit-one items keep separate lines. The list-label overload has an explicit ignoreStackLimit argument that lets a caller collapse those too.

**Evidence**  `Reward_Items.GetDescription, GenLabel.ThingsLabel, GenLabel.ThingLabel, TransferableComparer_Category.Compare, ThingWithComps.CanStackWith`

[Trace in browser](../Web/chains.html#93.05) · [Reward_Items.GetDescription](../Web/index.html#lookup=Reward_Items.GetDescription) · [GenLabel.ThingsLabel](../Web/index.html#lookup=GenLabel.ThingsLabel) · [GenLabel.ThingLabel](../Web/index.html#lookup=GenLabel.ThingLabel) · [TransferableComparer_Category.Compare](../Web/index.html#lookup=TransferableComparer_Category.Compare) · [ThingWithComps.CanStackWith](../Web/index.html#lookup=ThingWithComps.CanStackWith)

[[RW 26 - Quest lifecycle#26.04|Related investigation 26.04 · Compare rewards, scaling, letters and faction consequences]]

## 93.06

- [x] **Can a generated inhabitant pass the nominal 100 connected cells gate with only a 50-cell starting region?**

1. MapGenUtility looks for a cell for a generated pawn inside a settlement rectangle.
2. The location validator applies standability, optional roof, edifice and vacuum checks before calling ConnectedCellCountExceeds with 100. That helper initializes the count to the starting region's cell count, then enqueues that region and adds its count again on the first iteration when the initial count was less than 100.
3. A 50-cell valid starting region reaches 100 before an adjacent region must contribute, so it passes this individual check. If no cell satisfies all placement checks, the generated pawn passes to the world pawn manager.

**Exceptions and recovery**  The initial region must match the allowed GetRegion mask. Passing the size test leaves the other placement conditions and any caller-supplied cell predicate in force.

**Evidence**  `MapGenUtility.GeneratePawns, GridsUtility.ConnectedCellCountExceeds, GridsUtility.GetRegion, Region.get_CellCount, CellFinder.TryFindRandomCellInsideWith, WorldPawns.PassToWorld`

[Trace in browser](../Web/chains.html#93.06) · [MapGenUtility.GeneratePawns](../Web/index.html#lookup=MapGenUtility.GeneratePawns) · [GridsUtility.ConnectedCellCountExceeds](../Web/index.html#lookup=GridsUtility.ConnectedCellCountExceeds) · [GridsUtility.GetRegion](../Web/index.html#lookup=GridsUtility.GetRegion) · [Region.get_CellCount](../Web/index.html#lookup=Region.get_CellCount) · [CellFinder.TryFindRandomCellInsideWith](../Web/index.html#lookup=CellFinder.TryFindRandomCellInsideWith) · [WorldPawns.PassToWorld](../Web/index.html#lookup=WorldPawns.PassToWorld)

[[RW 22 - World and maps#22.05|Related investigation 22.05 · Test spawn safety, fog and reveal triggers]]

## 93.07

- [x] **What happens if a recipe sends the object factory missing or unsuitable material?**

1. A recipe makes its product using ThingMaker with the selected stuff definition, or null for a fixed-material product.
2. The factory replaces an argument that lacks IsStuff with GenStuff.DefaultStuffFor, finds a default when the definition requires stuff and got null, or clears a nonnull stuff on a definition that does not use it. It logs these corrections.
3. It instantiates the definition's thingClass, sets def and stuff, then calls PostMake and PostPostMake. A ThingWithComps initializes and notifies its comps inside PostMake before the factory returns.

**Exceptions and recovery**  The factory does not test whether a supplied genuine stuff belongs to a category accepted by this buildable. That validation belongs to the requesting path. Default selection can prefer an explicit default or compatible steel for melee weapons and cloth for apparel.

**Evidence**  `GenRecipe.MakeRecipeProducts, ThingMaker.MakeThing, GenStuff.DefaultStuffFor, Thing.SetStuffDirect, ThingWithComps.PostMake`

[Trace in browser](../Web/chains.html#93.07) · [GenRecipe.MakeRecipeProducts](../Web/index.html#lookup=GenRecipe.MakeRecipeProducts) · [ThingMaker.MakeThing](../Web/index.html#lookup=ThingMaker.MakeThing) · [GenStuff.DefaultStuffFor](../Web/index.html#lookup=GenStuff.DefaultStuffFor) · [Thing.SetStuffDirect](../Web/index.html#lookup=Thing.SetStuffDirect) · [ThingWithComps.PostMake](../Web/index.html#lookup=ThingWithComps.PostMake)

[[RW 05 - Bills and production#05.02|Related investigation 05.02 · Resolve mixed ingredients and substitutions]]

## 93.08

- [x] **Why can changing material in the architect change an icon's image as well as its tint?**

1. Definitions finish loading and the player selects a building material in the architect.
2. BuildableDef loads an explicit icon path when present. Otherwise ResolveIcon derives a texture from the graphic at the default placement rotation, with an optional predefined stack-size subgraphic. Separate icon paths can be indexed by stuff appearance.
3. Designator_Build.UpdateIcon fetches the appearance-specific icon for selected stuff, falling back to the base icon. BuildableDef.GetColorForStuff can supply a per-stuff override independently of which texture was selected.

**Exceptions and recovery**  A missing or bad graphic or a mote skips the graphic-derived icon path. The derived icon can take a UI shader variant when the material request is available.

**Evidence**  `BuildableDef.PostLoad, BuildableDef.ResolveIcon, BuildableDef.GetUIIconForStuff, BuildableDef.GetColorForStuff, Designator_Build.UpdateIcon, Designator_Build.get_IconDrawColor, Graphic_StackCount.SubGraphicForStackCount`

[Trace in browser](../Web/chains.html#93.08) · [BuildableDef.PostLoad](../Web/index.html#lookup=BuildableDef.PostLoad) · [BuildableDef.ResolveIcon](../Web/index.html#lookup=BuildableDef.ResolveIcon) · [BuildableDef.GetUIIconForStuff](../Web/index.html#lookup=BuildableDef.GetUIIconForStuff) · [BuildableDef.GetColorForStuff](../Web/index.html#lookup=BuildableDef.GetColorForStuff) · [Designator_Build.UpdateIcon](../Web/index.html#lookup=Designator_Build.UpdateIcon) · [Designator_Build.get_IconDrawColor](../Web/index.html#lookup=Designator_Build.get_IconDrawColor) · [Graphic_StackCount.SubGraphicForStackCount](../Web/index.html#lookup=Graphic_StackCount.SubGraphicForStackCount)

[[RW 36 - Controls and feedback#36.03|Related investigation 36.03 · Compare build previews with final validation]]

## 93.09

- [x] **When can a valid source sprite be packed into an atlas at half or quarter resolution?**

1. The renderer bakes a static texture atlas from its source textures.
2. The packer sorts by height, arranges rows with eight-pixel gaps, and tests page dimensions and pixel budget. If it exceeds the limit it retries at divisor two then four, then uses the older packer if it still exceeds the limit.
3. A successful packing supplies normalized UV rectangles and rebuilt tile meshes. The reduced resolution belongs to the packed sprite regions, independent of their world footprint.

**Exceptions and recovery**  Bake clears the input texture list on a rectangle-count mismatch. If the compressed color page or required mask page cannot be adopted, the bake recreates or blits pages through the fallback path.

**Evidence**  `StaticTextureAtlas.Bake, StaticTextureAtlas.CalcRectsForAtlasNew, StaticTextureAtlas.CalcRectsForAtlas, StaticTextureAtlas.BuildMeshesForUvs, StaticTextureAtlas.TryAdoptCachedPages`

[Trace in browser](../Web/chains.html#93.09) · [StaticTextureAtlas.Bake](../Web/index.html#lookup=StaticTextureAtlas.Bake) · [StaticTextureAtlas.CalcRectsForAtlasNew](../Web/index.html#lookup=StaticTextureAtlas.CalcRectsForAtlasNew) · [StaticTextureAtlas.CalcRectsForAtlas](../Web/index.html#lookup=StaticTextureAtlas.CalcRectsForAtlas) · [StaticTextureAtlas.BuildMeshesForUvs](../Web/index.html#lookup=StaticTextureAtlas.BuildMeshesForUvs) · [StaticTextureAtlas.TryAdoptCachedPages](../Web/index.html#lookup=StaticTextureAtlas.TryAdoptCachedPages)

[[RW 35 - Art and scale#35.08|Related investigation 35.08 · Check asset loading, atlases, caching and missing graphics]]

