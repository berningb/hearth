# Interface and settings

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 80 - Interface and settings#80.01|80.01 · Can the research search find a project by an item it unlocks?]]
- [[RW 80 - Interface and settings#80.02|80.02 · Can research start when it unlocks structures the colony's ideologies cannot design?]]
- [[RW 80 - Interface and settings#80.03|80.03 · Does dragging a mod while searching change its actual load order?]]
- [[RW 80 - Interface and settings#80.04|80.04 · What happens when a saved mod list includes packages missing from this installation?]]
- [[RW 80 - Interface and settings#80.05|80.05 · When does a screen resolution change roll back automatically?]]
- [[RW 80 - Interface and settings#80.06|80.06 · How does Options discover and save an individual mod's settings panel?]]
- [[RW 80 - Interface and settings#80.07|80.07 · Does the stat search remove nonmatches or navigate within the full list?]]
- [[RW 80 - Interface and settings#80.08|80.08 · What does changing materials in a buildable's info card actually recalculate?]]
- [[RW 80 - Interface and settings#80.09|80.09 · Which History entries survive the 200-entry limit and what does pinning persist?]]
- [[RW 80 - Interface and settings#80.10|80.10 · How do History graph samples and historical event markers turn into dates?]]
- [[RW 80 - Interface and settings#80.11|80.11 · What changes immediately when the player chooses another storyteller mid-save?]]
- [[RW 80 - Interface and settings#80.12|80.12 · How are Custom difficulty values initialized and reset from a preset?]]

## 80.01

- [x] **Can the research search find a project by an item it unlocks?**

1. Editing the Research search refreshes its match list and resets the per-tab match state.
2. It tests visible project labels and the labels of unlocks grouped by prerequisites. It skips projects marked hidden and computes the leftmost match by ResearchViewX on each tab.
3. Tabs with no matches are greyed. If the current tab has no matches it switches to the first tab with one, selects that tab's first result and arms scrolling.

**Exceptions and recovery**  Clearing the filter resets matches without taking the auto-select branch. An active search with no project matches marks the search as having no results.

**Evidence**  `MainTabWindow_Research.DrawSearchRect, MainTabWindow_Research.UpdateSearchResults, MainTabWindow_Research.MatchesUnlockedDef, MainTabWindow_Research.UnlockedDefsGroupedByPrerequisites`

[Trace in browser](../Web/chains.html#80.01) · [MainTabWindow_Research.DrawSearchRect](../Web/index.html#lookup=MainTabWindow_Research.DrawSearchRect) · [MainTabWindow_Research.UpdateSearchResults](../Web/index.html#lookup=MainTabWindow_Research.UpdateSearchResults) · [MainTabWindow_Research.MatchesUnlockedDef](../Web/index.html#lookup=MainTabWindow_Research.MatchesUnlockedDef) · [MainTabWindow_Research.UnlockedDefsGroupedByPrerequisites](../Web/index.html#lookup=MainTabWindow_Research.UnlockedDefsGroupedByPrerequisites)

[[RW 21 - Research and progression#21.03|Related investigation 21.03 · Test gated projects, techprints and specialist research]]

## 80.02

- [x] **Can research start when it unlocks structures the colony's ideologies cannot design?**

1. Starting an available project calls the Research tab's confirmation path. Missing-meme inspection runs only with Ideology and a primary player ideology.
2. It checks unlocked buildables that cannot generate a default designator. It lists designator memes found on those buildables when no player ideology has the meme being examined.
3. A nonempty list opens a confirmation with the listed buildables and memes. Accepting starts research and writes the current project through ResearchManager. An empty list starts directly.

**Exceptions and recovery**  The warning is optional confirmation. Ordinary benchless research can still be selected and emits a caution. A project with an Anomaly knowledge category avoids that bench caution.

**Evidence**  `MainTabWindow_Research.AttemptBeginResearch, MainTabWindow_Research.ComputeUnlockedDefsThatHaveMissingMemes, MainTabWindow_Research.DoBeginResearch, ResearchManager.SetCurrentProject`

[Trace in browser](../Web/chains.html#80.02) · [MainTabWindow_Research.AttemptBeginResearch](../Web/index.html#lookup=MainTabWindow_Research.AttemptBeginResearch) · [MainTabWindow_Research.ComputeUnlockedDefsThatHaveMissingMemes](../Web/index.html#lookup=MainTabWindow_Research.ComputeUnlockedDefsThatHaveMissingMemes) · [MainTabWindow_Research.DoBeginResearch](../Web/index.html#lookup=MainTabWindow_Research.DoBeginResearch) · [ResearchManager.SetCurrentProject](../Web/index.html#lookup=ResearchManager.SetCurrentProject)

[[RW 21 - Research and progression#21.03|Related investigation 21.03 · Test gated projects, techprints and specialist research]]

## 80.03

- [x] **Does dragging a mod while searching change its actual load order?**

1. The mods page shows a filtered list but stores pending moves by package ID. It processes that queue on its next contents pass.
2. A requested position after a visible row resolves that row's package ID against the actual active list. With no visible active rows, the insertion index is the active list's count.
3. TryReorder inserts/removes the package in the underlying active order and invalidates the order cache on each successful move.

**Exceptions and recovery**  Conflict checks can reject a move, such as dragging Core behind an installed expansion. A rejection with an explanation produces a nonhistorical message. Pending entries are processed separately.

**Evidence**  `Page_ModsConfig.DoWindowContents, Page_ModsConfig.DoPendingReorder, ModsConfig.TryReorder, ModsConfig.ReorderConflict`

[Trace in browser](../Web/chains.html#80.03) · [Page_ModsConfig.DoWindowContents](../Web/index.html#lookup=Page_ModsConfig.DoWindowContents) · [Page_ModsConfig.DoPendingReorder](../Web/index.html#lookup=Page_ModsConfig.DoPendingReorder) · [ModsConfig.TryReorder](../Web/index.html#lookup=ModsConfig.TryReorder) · [ModsConfig.ReorderConflict](../Web/index.html#lookup=ModsConfig.ReorderConflict)

[[RW 38 - Engine and data loading#38.01|Related investigation 38.01 · Map initialization order from content packs through game start]]

## 80.04

- [x] **What happens when a saved mod list includes packages missing from this installation?**

1. Loading a named list clears the page selection and deactivates installed packages before iterating the saved IDs.
2. An exact installed PackageId match activates the package. Missing IDs are collected and displayed with the names saved in the list.
3. The page now shows the available subset and marks its lists dirty. Closing through Save writes ModsConfig and asks for a restart if the active-order hash changed.

**Exceptions and recovery**  Closing with unsaved changes asks for discard. Discard deactivates current packages and reactivates the snapshot from opening the page. Missing packages are reported without being installed by this path.

**Evidence**  `Page_ModsConfig.PreOpen, Page_ModsConfig.LoadModList, Page_ModsConfig.OnCloseRequest, Page_ModsConfig.DiscardChanges, Page_ModsConfig.PostClose, ModLister.InstalledModsListHash`

[Trace in browser](../Web/chains.html#80.04) · [Page_ModsConfig.PreOpen](../Web/index.html#lookup=Page_ModsConfig.PreOpen) · [Page_ModsConfig.LoadModList](../Web/index.html#lookup=Page_ModsConfig.LoadModList) · [Page_ModsConfig.OnCloseRequest](../Web/index.html#lookup=Page_ModsConfig.OnCloseRequest) · [Page_ModsConfig.DiscardChanges](../Web/index.html#lookup=Page_ModsConfig.DiscardChanges) · [Page_ModsConfig.PostClose](../Web/index.html#lookup=Page_ModsConfig.PostClose) · [ModLister.InstalledModsListHash](../Web/index.html#lookup=ModLister.InstalledModsListHash)

[[RW 38 - Engine and data loading#38.01|Related investigation 38.01 · Map initialization order from content packs through game start]]

## 80.05

- [x] **When does a screen resolution change roll back automatically?**

1. The Video page lists distinct screen sizes at least 1024 by 768 and evaluates the selected size against the current UI scale preference.
2. The safe-scale test divides both dimensions by UI scale times DPI scale and requires a usable 1024 by 768. A valid size differing from the current one is applied and remembered before the confirmation opens.
3. Keep closes the confirmation. Revert or ten seconds of real time restores the old size, fullscreen mode and UI scale and clears cached label widths.

**Exceptions and recovery**  An undersized effective viewport triggers a rejection message before applying the setting. Choosing the current size opens no confirmation.

**Evidence**  `Dialog_Options.DoVideoOptions, ResolutionUtility.UIScaleSafeWithResolution, ResolutionUtility.SafeSetResolution, Dialog_ResolutionConfirm.DoWindowContents, Dialog_ResolutionConfirm.WindowUpdate, Dialog_ResolutionConfirm.Revert`

[Trace in browser](../Web/chains.html#80.05) · [Dialog_Options.DoVideoOptions](../Web/index.html#lookup=Dialog_Options.DoVideoOptions) · [ResolutionUtility.UIScaleSafeWithResolution](../Web/index.html#lookup=ResolutionUtility.UIScaleSafeWithResolution) · [ResolutionUtility.SafeSetResolution](../Web/index.html#lookup=ResolutionUtility.SafeSetResolution) · [Dialog_ResolutionConfirm.DoWindowContents](../Web/index.html#lookup=Dialog_ResolutionConfirm.DoWindowContents) · [Dialog_ResolutionConfirm.WindowUpdate](../Web/index.html#lookup=Dialog_ResolutionConfirm.WindowUpdate) · [Dialog_ResolutionConfirm.Revert](../Web/index.html#lookup=Dialog_ResolutionConfirm.Revert)

[[RW 36 - Controls and feedback#36.07|Related investigation 36.07 · Test tutorial triggers, keybindings, scaling and localization]]

## 80.06

- [x] **How does Options discover and save an individual mod's settings panel?**

1. Opening Options scans loaded mod handles for a nonempty SettingsCategory and sorts by category.
2. The Mods page is available when such a mod exists. Its search checks the settings category or the mod's content name, and a matching button opens its settings dialog.
3. The dialog delegates drawing to the mod's DoSettingsWindowContents. PreClose writes that mod's settings. Closing Options itself saves global preferences.

**Exceptions and recovery**  Nonofficial OptionCategoryDef entries are logged and ignored in the category list. A mod without a settings category supplies no tile through this path.

**Evidence**  `Dialog_Options.PostOpen, Dialog_Options.DoWindowContents, Dialog_Options.DoModOptions, Dialog_Options.PreClose, Dialog_ModSettings.DoWindowContents, Dialog_ModSettings.PreClose`

[Trace in browser](../Web/chains.html#80.06) · [Dialog_Options.PostOpen](../Web/index.html#lookup=Dialog_Options.PostOpen) · [Dialog_Options.DoWindowContents](../Web/index.html#lookup=Dialog_Options.DoWindowContents) · [Dialog_Options.DoModOptions](../Web/index.html#lookup=Dialog_Options.DoModOptions) · [Dialog_Options.PreClose](../Web/index.html#lookup=Dialog_Options.PreClose) · [Dialog_ModSettings.DoWindowContents](../Web/index.html#lookup=Dialog_ModSettings.DoWindowContents) · [Dialog_ModSettings.PreClose](../Web/index.html#lookup=Dialog_ModSettings.PreClose)

[[RW 38 - Engine and data loading#38.03|Related investigation 38.03 · Trace class factories and callbacks missing from static references]]

## 80.07

- [x] **Does the stat search remove nonmatches or navigate within the full list?**

1. Changing the info card's stats search invalidates its cached rows and formatted values.
2. The next draw sorts by category order, descending stat priority, then label. It attempts to preserve the equivalent selected entry, then selects the first label match and arms scrolling.
3. Matched rows are highlighted. Other rows stay in the list with lowlight styling. The explanation prefers the selected row, then the hovered one, then the first available row.

**Exceptions and recovery**  The matching predicate checks LabelCap, so formatted values and explanation text are outside this search. Finalization sets the no-results flag from an empty row cache, separately from the label match test.

**Evidence**  `Dialog_InfoCard.Notify_CommonSearchChanged, StatsReportUtility.Notify_QuickSearchChanged, StatsReportUtility.FinalizeCachedDrawEntries, StatsReportUtility.Matches, StatsReportUtility.DrawStatsWorker`

[Trace in browser](../Web/chains.html#80.07) · [Dialog_InfoCard.Notify_CommonSearchChanged](../Web/index.html#lookup=Dialog_InfoCard.Notify_CommonSearchChanged) · [StatsReportUtility.Notify_QuickSearchChanged](../Web/index.html#lookup=StatsReportUtility.Notify_QuickSearchChanged) · [StatsReportUtility.FinalizeCachedDrawEntries](../Web/index.html#lookup=StatsReportUtility.FinalizeCachedDrawEntries) · [StatsReportUtility.Matches](../Web/index.html#lookup=StatsReportUtility.Matches) · [StatsReportUtility.DrawStatsWorker](../Web/index.html#lookup=StatsReportUtility.DrawStatsWorker)

[[RW 36 - Controls and feedback#36.05|Related investigation 36.05 · Check overlays, inspect panes, tooltips and resource counts]]

## 80.08

- [x] **What does changing materials in a buildable's info card actually recalculate?**

1. A definition info card for a buildable enumerates GenStuff.AllowedStuffsFor. It shows the materials button only if that list has a member.
2. The clicked option sets the card's stuff reference and runs Setup, which resets the shared stat entries, formatted values, selection and search.
3. The rebuilt definition report creates a StatRequest for the buildable and chosen stuff. Actual thing cards request stats for the real instance, with minified things unpacked for that request.

**Exceptions and recovery**  This picker changes the material being previewed. It appears on the definition branch, and the callback never mutates an actual thing's material.

**Evidence**  `Dialog_InfoCard.DoWindowContents, Dialog_InfoCard.Setup, Dialog_InfoCard.FillCard, StatsReportUtility.Reset, StatsReportUtility.DrawStatsReport, GenStuff.AllowedStuffsFor`

[Trace in browser](../Web/chains.html#80.08) · [Dialog_InfoCard.DoWindowContents](../Web/index.html#lookup=Dialog_InfoCard.DoWindowContents) · [Dialog_InfoCard.Setup](../Web/index.html#lookup=Dialog_InfoCard.Setup) · [Dialog_InfoCard.FillCard](../Web/index.html#lookup=Dialog_InfoCard.FillCard) · [StatsReportUtility.Reset](../Web/index.html#lookup=StatsReportUtility.Reset) · [StatsReportUtility.DrawStatsReport](../Web/index.html#lookup=StatsReportUtility.DrawStatsReport) · [GenStuff.AllowedStuffsFor](../Web/index.html#lookup=GenStuff.AllowedStuffsFor)

[[RW 36 - Controls and feedback#36.08|Related investigation 36.08 · Compare interface state with actual simulation state]]

## 80.09

- [x] **Which History entries survive the 200-entry limit and what does pinning persist?**

1. History shows newest archived entries first. The pin icon toggles the record's membership in a pinned set.
2. Each addition sorts by creation tick and invokes culling. The count includes only unpinned entries currently eligible to be culled, and removal proceeds oldest first until that count is at most 200.
3. Pinned entries can push the total above 200. Saves serialize archive entries as objects and pins as references to those entries, then clean null references at post-load.

**Exceptions and recovery**  Pin or unpin only changes membership. Unpinning an old entry leaves it visible until later culling, and an entry whose CanCullArchivedNow is false is outside the cap meanwhile.

**Evidence**  `MainTabWindow_History.DoMessagesPage, MainTabWindow_History.DoArchivableRow, Archive.Add, Archive.Pin, Archive.Unpin, Archive.CheckCullArchivables, Archive.ExposeData`

[Trace in browser](../Web/chains.html#80.09) · [MainTabWindow_History.DoMessagesPage](../Web/index.html#lookup=MainTabWindow_History.DoMessagesPage) · [MainTabWindow_History.DoArchivableRow](../Web/index.html#lookup=MainTabWindow_History.DoArchivableRow) · [Archive.Add](../Web/index.html#lookup=Archive.Add) · [Archive.Pin](../Web/index.html#lookup=Archive.Pin) · [Archive.Unpin](../Web/index.html#lookup=Archive.Unpin) · [Archive.CheckCullArchivables](../Web/index.html#lookup=Archive.CheckCullArchivables) · [Archive.ExposeData](../Web/index.html#lookup=Archive.ExposeData)

[[RW 36 - Controls and feedback#36.06|Related investigation 36.06 · Follow alerts, letters, pause rules and message deduplication]]

## 80.10

- [x] **How do History graph samples and historical event markers turn into dates?**

1. History recorders sample by their def's tick frequency, with an early sample when empty. Core HistoryAutoRecorders.xml sets Wealth_Total to 30,000 ticks per sample.
2. The group turns sample index into game days via index times frequency divided by 60,000. The History tab converts visible permanent historical tale ticks from absolute to game time and divides by 60,000 for markers.
3. The 30, 100 and 300 day buttons set a window ending at the current game day, clamped to zero at the start. Graph curves are rebuilt when the game tick changes.

**Exceptions and recovery**  A single sample gets a duplicate point at one tick on the x-axis for drawing. Hidden tales never create marks. A no-home-map sampling tick reuses the last sample when one exists.

**Evidence**  `HistoryAutoRecorder.Tick, HistoryAutoRecorderGroup.DrawGraph, MainTabWindow_History.DoGraphPage`

[Trace in browser](../Web/chains.html#80.10) · [HistoryAutoRecorder.Tick](../Web/index.html#lookup=HistoryAutoRecorder.Tick) · [HistoryAutoRecorderGroup.DrawGraph](../Web/index.html#lookup=HistoryAutoRecorderGroup.DrawGraph) · [MainTabWindow_History.DoGraphPage](../Web/index.html#lookup=MainTabWindow_History.DoGraphPage)

[[RW 36 - Controls and feedback#36.05|Related investigation 36.05 · Check overlays, inspect panes, tooltips and resource counts]]

## 80.11

- [x] **What changes immediately when the player chooses another storyteller mid-save?**

1. The in-game page resets the widget at open and passes the existing storyteller's def and both difficulty fields by reference.
2. The shared portrait panel orders defs by listOrder and only draws listVisible entries. Clicking a portrait replaces the existing storyteller's def.
3. The page compares against the def from before the draw and calls Notify_DefChanged on a change, which initializes storyteller components. Difficulty-related construction cost and recipe ingredients are refreshed when closing the page.

**Exceptions and recovery**  An unchanged storyteller def skips component reinitialization. The Commitment and Reload Anytime controls appear only in Entry state.

**Evidence**  `Page_SelectStorytellerInGame.PreOpen, Page_SelectStorytellerInGame.DoWindowContents, Page_SelectStorytellerInGame.PreClose, StorytellerUI.DrawStorytellerSelectionInterface, Storyteller.Notify_DefChanged, RecipeDefGenerator.ResetRecipeIngredientsForDifficulty`

[Trace in browser](../Web/chains.html#80.11) · [Page_SelectStorytellerInGame.PreOpen](../Web/index.html#lookup=Page_SelectStorytellerInGame.PreOpen) · [Page_SelectStorytellerInGame.DoWindowContents](../Web/index.html#lookup=Page_SelectStorytellerInGame.DoWindowContents) · [Page_SelectStorytellerInGame.PreClose](../Web/index.html#lookup=Page_SelectStorytellerInGame.PreClose) · [StorytellerUI.DrawStorytellerSelectionInterface](../Web/index.html#lookup=StorytellerUI.DrawStorytellerSelectionInterface) · [Storyteller.Notify_DefChanged](../Web/index.html#lookup=Storyteller.Notify_DefChanged) · [RecipeDefGenerator.ResetRecipeIngredientsForDifficulty](../Web/index.html#lookup=RecipeDefGenerator.ResetRecipeIngredientsForDifficulty)

[[RW 25 - Storyteller and difficulty#25.01|Related investigation 25.01 · Compare storyteller components and scheduling windows]]

## 80.12

- [x] **How are Custom difficulty values initialized and reset from a preset?**

1. Difficulty selection holds a DifficultyDef for the selected radio button and a separate Difficulty object for field values.
2. Clicking a regular preset copies its fields. Entering Custom from a different selection instead seeds the fields from Rough, named Strive to Survive in Core Difficulties.xml with threatScale 1 and adaptationEffectFactor 0.9.
3. While Custom remains selected, the reset menu lists only non-custom presets and copies the chosen preset's fields into the existing object. The custom sliders can then edit those fields again.

**Exceptions and recovery**  Clicking Custom while it is already selected leaves current edits intact. Selecting a regular preset and then re-entering Custom takes the Rough initialization branch again.

**Evidence**  `StorytellerUI.DrawStorytellerSelectionInterface, StorytellerUI.MakeResetDifficultyFloatMenu, StorytellerUI.DrawCustomLeft, Difficulty.CopyFrom`

[Trace in browser](../Web/chains.html#80.12) · [StorytellerUI.DrawStorytellerSelectionInterface](../Web/index.html#lookup=StorytellerUI.DrawStorytellerSelectionInterface) · [StorytellerUI.MakeResetDifficultyFloatMenu](../Web/index.html#lookup=StorytellerUI.MakeResetDifficultyFloatMenu) · [StorytellerUI.DrawCustomLeft](../Web/index.html#lookup=StorytellerUI.DrawCustomLeft) · [Difficulty.CopyFrom](../Web/index.html#lookup=Difficulty.CopyFrom)

[[RW 25 - Storyteller and difficulty#25.02|Related investigation 25.02 · Trace wealth, population, adaptation and difficulty multipliers]]

