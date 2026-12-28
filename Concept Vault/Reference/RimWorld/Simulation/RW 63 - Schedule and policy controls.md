# Schedule and policy controls

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 63 - Schedule and policy controls#63.01|63.01 · Does copying a schedule also copy the source pawn's active rest or work state?]]
- [[RW 63 - Schedule and policy controls#63.02|63.02 · Can copying work priorities cancel work that the receiving pawn already started?]]
- [[RW 63 - Schedule and policy controls#63.03|63.03 · When does dragging a new allowed-area assignment immediately stop a pawn's job?]]
- [[RW 63 - Schedule and policy controls#63.04|63.04 · What does copying, inverting or deleting an allowed area do to pawn assignments?]]
- [[RW 63 - Schedule and policy controls#63.05|63.05 · Why can a policy be undeletable while a pawn is away, and what happens to old references?]]
- [[RW 63 - Schedule and policy controls#63.06|63.06 · How does dragging a policy dropdown over multiple pawns apply changes while respecting each target's available menu?]]
- [[RW 63 - Schedule and policy controls#63.07|63.07 · When does the save dialog show its confirmation compared with writing the save file?]]
- [[RW 63 - Schedule and policy controls#63.08|63.08 · Why can two saves list the same game version but only one prompts for a mod mismatch?]]

## 63.01

- [x] **Does copying a schedule also copy the source pawn's active rest or work state?**

1. The Schedule copy/paste column is available only for a pawn with a timetable who is not subhuman.
2. The copy callback snapshots the timetable list. The paste callback writes all 24 destination hours directly and the direct hour painter also only writes one list element through SetAssignment.
3. CurrentAssignment looks up local hour for an eligible colonist. Pasting changes subsequent reads without directly interrupting the current job or transferring any need level. A non-colonist or colony prisoner returns Anything despite stored hours.

**Exceptions and recovery**  No clipboard means no paste button. If Royalty is disabled during post-load initialization, stored Meditate hours are replaced with Anything.

**Evidence**  `PawnColumnWorker_CopyPaste.DoCell, PawnColumnWorker_CopyPaste/<>c__DisplayClass2_0.<DoCell>b__0, PawnColumnWorker_CopyPasteTimetable.CopyFrom, PawnColumnWorker_CopyPasteTimetable.PasteTo, Pawn_TimetableTracker.SetAssignment, Pawn_TimetableTracker.get_CurrentAssignment, Pawn_TimetableTracker.ExposeData`

[Trace in browser](../Web/chains.html#63.01) · [PawnColumnWorker_CopyPaste.DoCell](../Web/index.html#lookup=PawnColumnWorker_CopyPaste.DoCell) · [PawnColumnWorker_CopyPasteTimetable.CopyFrom](../Web/index.html#lookup=PawnColumnWorker_CopyPasteTimetable.CopyFrom) · [PawnColumnWorker_CopyPasteTimetable.PasteTo](../Web/index.html#lookup=PawnColumnWorker_CopyPasteTimetable.PasteTo) · [Pawn_TimetableTracker.SetAssignment](../Web/index.html#lookup=Pawn_TimetableTracker.SetAssignment) · [Pawn_TimetableTracker.get_CurrentAssignment](../Web/index.html#lookup=Pawn_TimetableTracker.get_CurrentAssignment) · [Pawn_TimetableTracker.ExposeData](../Web/index.html#lookup=Pawn_TimetableTracker.ExposeData)

[[RW 36 - Controls and feedback#36.04|Related investigation 36.04 · Trace work, schedule, assign, animals and mech panels]]

## 63.02

- [x] **Can copying work priorities cancel work that the receiving pawn already started?**

1. A living pawn with an initialized work settings tracker and some work eligibility can use the Work table copy/paste column.
2. Copy runs through all WorkTypeDefs and stores zero for a source-disabled type. Paste skips recipient-disabled types and calls SetPriority for every eligible type, including the source's zero values.
3. SetPriority dirties the cached work-giver order. On a zero it notifies Pawn_JobTracker to remove queued jobs in that type as appropriate and ends a matching active non-forced job. Copying from a pawn who cannot do a type can therefore disable an allowed type for the target pawn.

**Exceptions and recovery**  A merely zero priority can leave a player-forced current job in place. An actual disabled work type changes the cancellation condition. The Work column does not copy active jobs or what the pawn is carrying.

**Evidence**  `PawnColumnWorker_CopyPaste.DoCell, PawnColumnWorker_CopyPasteWorkPriorities.CopyFrom, PawnColumnWorker_CopyPasteWorkPriorities.PasteTo, Pawn_WorkSettings.SetPriority, Pawn_JobTracker.Notify_WorkTypeDisabled`

[Trace in browser](../Web/chains.html#63.02) · [PawnColumnWorker_CopyPaste.DoCell](../Web/index.html#lookup=PawnColumnWorker_CopyPaste.DoCell) · [PawnColumnWorker_CopyPasteWorkPriorities.CopyFrom](../Web/index.html#lookup=PawnColumnWorker_CopyPasteWorkPriorities.CopyFrom) · [PawnColumnWorker_CopyPasteWorkPriorities.PasteTo](../Web/index.html#lookup=PawnColumnWorker_CopyPasteWorkPriorities.PasteTo) · [Pawn_WorkSettings.SetPriority](../Web/index.html#lookup=Pawn_WorkSettings.SetPriority) · [Pawn_JobTracker.Notify_WorkTypeDisabled](../Web/index.html#lookup=Pawn_JobTracker.Notify_WorkTypeDisabled)

[[RW 36 - Controls and feedback#36.04|Related investigation 36.04 · Trace work, schedule, assign, animals and mech panels]]

## 63.03

- [x] **When does dragging a new allowed-area assignment immediately stop a pawn's job?**

1. An area selector starts a shared drag state on left mouse down and keeps it until release. Each hovered row cell identifies one pawn and an assignable area, including null for unrestricted.
2. The selector writes the new area into AreaRestrictionInPawnCurrentMap. The setter stores a reference per held map, using a parent's held map for a baby when necessary. It checks the live job only for spawned, undrafted pawns whose new area is effective and nonempty.
3. If a current job has a target outside the new area, the setter ends it with InterruptForced. A drag across several rows therefore can cancel jobs independently per pawn. This is distinct from changing cells on an existing area object without replacing the assigned reference.

**Exceptions and recovery**  Unrestricted, empty, ignored and drafted restrictions skip this cancellation branch. With no valid map key the assignment is not stored.

**Evidence**  `AreaAllowedGUI.DoAllowedAreaSelectors, AreaAllowedGUI.DoAreaSelector, Pawn_PlayerSettings.set_AreaRestrictionInPawnCurrentMap, Pawn_PlayerSettings.get_EffectiveAreaRestrictionInPawnCurrentMap, Job.AnyTargetOutsideArea`

[Trace in browser](../Web/chains.html#63.03) · [AreaAllowedGUI.DoAllowedAreaSelectors](../Web/index.html#lookup=AreaAllowedGUI.DoAllowedAreaSelectors) · [AreaAllowedGUI.DoAreaSelector](../Web/index.html#lookup=AreaAllowedGUI.DoAreaSelector) · [Pawn_PlayerSettings.set_AreaRestrictionInPawnCurrentMap](../Web/index.html#lookup=Pawn_PlayerSettings.set_AreaRestrictionInPawnCurrentMap) · [Pawn_PlayerSettings.get_EffectiveAreaRestrictionInPawnCurrentMap](../Web/index.html#lookup=Pawn_PlayerSettings.get_EffectiveAreaRestrictionInPawnCurrentMap) · [Job.AnyTargetOutsideArea](../Web/index.html#lookup=Job.AnyTargetOutsideArea)

[[RW 03 - Zones and permissions#03.08|Related investigation 03.08 · Measure when edits invalidate jobs]]

## 63.04

- [x] **What does copying, inverting or deleting an allowed area do to pawn assignments?**

1. The manage-areas dialog operates on each area's own grid. The map limits new user-allowed areas to ten.
2. Copy allocates a new allowed area and sets the source's active cells in the new grid. Invert flips the existing grid and dirties its drawer. Delete calls the map area manager to remove the area and notify pawn settings.
3. An area copy creates an independent area and does not reassign a pawn. Inverting changes the shape under an existing reference. Deletion clears map entries that reference the removed object across all alive and dead pawn settings and clears the designator selection if applicable.

**Exceptions and recovery**  Reaching ten custom areas makes copy fail with a message. UI copy reads only active cells, and does not clone pawn ownership or automatically replace the original area.

**Evidence**  `Dialog_ManageAreas.DoAreaRow, AreaManager.TryMakeNewAllowed, AreaManager.CanMakeNewAllowed, Area.Invert, Area.Delete, AreaManager.Remove, AreaManager.NotifyEveryoneAreaRemoved, Pawn_PlayerSettings.Notify_AreaRemoved`

[Trace in browser](../Web/chains.html#63.04) · [Dialog_ManageAreas.DoAreaRow](../Web/index.html#lookup=Dialog_ManageAreas.DoAreaRow) · [AreaManager.TryMakeNewAllowed](../Web/index.html#lookup=AreaManager.TryMakeNewAllowed) · [AreaManager.CanMakeNewAllowed](../Web/index.html#lookup=AreaManager.CanMakeNewAllowed) · [Area.Invert](../Web/index.html#lookup=Area.Invert) · [Area.Delete](../Web/index.html#lookup=Area.Delete) · [AreaManager.Remove](../Web/index.html#lookup=AreaManager.Remove) · [AreaManager.NotifyEveryoneAreaRemoved](../Web/index.html#lookup=AreaManager.NotifyEveryoneAreaRemoved) · [Pawn_PlayerSettings.Notify_AreaRemoved](../Web/index.html#lookup=Pawn_PlayerSettings.Notify_AreaRemoved)

[[RW 03 - Zones and permissions#03.01|Related investigation 03.01 · Trace drag, erase, merge, split and deletion]]

## 63.05

- [x] **Why can a policy be undeletable while a pawn is away, and what happens to old references?**

1. The policy dialog asks the food restriction database to remove the selected policy, which is stored as a reference in pawn settings.
2. TryDelete first checks living pawns on maps, caravans and travelling transporters. An active match returns an in-use report. A broader second scan clears references in map, world and temporary pawns including dead pawns, then deletes the policy from its list.
3. The next null policy lookup assigns the current default. Changing the default swaps policy list entries, without rewriting pawns already assigned to another policy. Drug policies have the same two-pass removal pattern.

**Exceptions and recovery**  A referenced policy can be blocked by an off-map traveller. A mutant may expose no current food policy by its definition. If the database is empty, querying the default creates a policy.

**Evidence**  `Dialog_ManageFoodPolicies.TryDeletePolicy, FoodRestrictionDatabase.TryDelete, FoodRestrictionDatabase.SetDefault, FoodRestrictionDatabase.DefaultFoodRestriction, Pawn_FoodRestrictionTracker.get_CurrentFoodPolicy, DrugPolicyDatabase.TryDelete`

[Trace in browser](../Web/chains.html#63.05) · [Dialog_ManageFoodPolicies.TryDeletePolicy](../Web/index.html#lookup=Dialog_ManageFoodPolicies.TryDeletePolicy) · [FoodRestrictionDatabase.TryDelete](../Web/index.html#lookup=FoodRestrictionDatabase.TryDelete) · [FoodRestrictionDatabase.SetDefault](../Web/index.html#lookup=FoodRestrictionDatabase.SetDefault) · [FoodRestrictionDatabase.DefaultFoodRestriction](../Web/index.html#lookup=FoodRestrictionDatabase.DefaultFoodRestriction) · [Pawn_FoodRestrictionTracker.get_CurrentFoodPolicy](../Web/index.html#lookup=Pawn_FoodRestrictionTracker.get_CurrentFoodPolicy) · [DrugPolicyDatabase.TryDelete](../Web/index.html#lookup=DrugPolicyDatabase.TryDelete)

[[RW 36 - Controls and feedback#36.04|Related investigation 36.04 · Trace work, schedule, assign, animals and mech panels]]

## 63.06

- [x] **How does dragging a policy dropdown over multiple pawns apply changes while respecting each target's available menu?**

1. Starting a drag on a paintable dropdown stores the source payload and its type. Merely clicking opens a menu instead.
2. Each hovered target with the same payload type regenerates its menu. Widgets.Dropdown finds an enabled option with equal payload and invokes that existing option callback. Food assignment writes CurrentFoodPolicy. The outfit callback uses CurrentApparelPolicy, whose setter notifies the mind state on change.
3. Outfit changes advance the next apparel optimization tick to the current tick. Food assignment only updates its reference. The click sound plays when the before and after payloads differ. Clearing forced apparel is a separate button that clears the forced list without taking items off by itself.

**Exceptions and recovery**  A target without a matching enabled option is skipped. The outfit column shows Unchangeable for a quest lodger rather than allowing the paintable dropdown. Mouse release clears painting state.

**Evidence**  `Widgets.Dropdown, Widgets.WidgetsOnGUI, PawnColumnWorker_FoodRestriction/<>c__DisplayClass4_1.<Button_GenerateMenu>b__0, PawnColumnWorker_Outfit/<>c__DisplayClass4_1.<Button_GenerateMenu>b__0, Pawn_OutfitTracker.set_CurrentApparelPolicy, Pawn_MindState.Notify_OutfitChanged, OutfitForcedHandler.Reset`

[Trace in browser](../Web/chains.html#63.06) · [Widgets.Dropdown](../Web/index.html#lookup=Widgets.Dropdown) · [Widgets.WidgetsOnGUI](../Web/index.html#lookup=Widgets.WidgetsOnGUI) · [Pawn_OutfitTracker.set_CurrentApparelPolicy](../Web/index.html#lookup=Pawn_OutfitTracker.set_CurrentApparelPolicy) · [Pawn_MindState.Notify_OutfitChanged](../Web/index.html#lookup=Pawn_MindState.Notify_OutfitChanged) · [OutfitForcedHandler.Reset](../Web/index.html#lookup=OutfitForcedHandler.Reset)

[[RW 36 - Controls and feedback#36.04|Related investigation 36.04 · Trace work, schedule, assign, animals and mech panels]]

## 63.07

- [x] **When does the save dialog show its confirmation compared with writing the save file?**

1. Pressing Enter or the save button sends the typed name to the derived save interaction. A listed overwrite action can call the same interaction with the filename stem.
2. Dialog_SaveFileList_Save sanitizes the name and queues a non-asynchronous long event. The generated queued delegate calls SaveGame later. The UI immediately posts SavedAs, saves the player knowledge database and closes the dialog.
3. The actual SaveGame handler writes through SafeSaver with a meta header plus deep Game data. It updates lastSaveTick only after the save call returns. The UI message reports the request path, so it can appear before any successful file write.

**Exceptions and recovery**  An empty name receives the NeedAName message before dispatch. SaveGame catches and logs exceptions, so a failed write can leave the earlier confirmation visible. This ordering is distinct from archive and autosave retention.

**Evidence**  `Dialog_FileList.DoTypeInField, Dialog_SaveFileList_Save.DoFileInteraction, Dialog_SaveFileList_Save/<>c__DisplayClass3_0.<DoFileInteraction>b__0, GameDataSaveLoader.SaveGame, SafeSaver.Save`

[Trace in browser](../Web/chains.html#63.07) · [Dialog_FileList.DoTypeInField](../Web/index.html#lookup=Dialog_FileList.DoTypeInField) · [Dialog_SaveFileList_Save.DoFileInteraction](../Web/index.html#lookup=Dialog_SaveFileList_Save.DoFileInteraction) · [GameDataSaveLoader.SaveGame](../Web/index.html#lookup=GameDataSaveLoader.SaveGame) · [SafeSaver.Save](../Web/index.html#lookup=SafeSaver.Save)

[[RW 40 - Persistence#40.06|Related investigation 40.06 · Test autosaves, backups and version migration on copies]]

## 63.08

- [x] **Why can two saves list the same game version but only one prompts for a mod mismatch?**

1. The save list initially constructs file entries then asks a background task to read metadata for those files. Clicking Load takes an independent header-check path.
2. File metadata loading calls SaveFileInfo.LoadData per file in Parallel.ForEach. The actual click delegates to CheckVersionAndLoadGame and reads the header separately. Mismatch logic compares the saved mod list to either loaded package IDs or loaded folder names, position by position and case-insensitively.
3. The same mod count and names in a different order still mismatch. The mod mismatch dialog is checked before the separate game-version warning, and both hold a callback rather than starting the load immediately.

**Exceptions and recovery**  Metadata failures in the list are caught per file. A preload exception logs a warning and force-stops Scribe, then the ordinary mismatch and continuation decision still runs. A listing version alone cannot establish the load outcome.

**Evidence**  `Dialog_SaveFileList.ReloadFiles, Dialog_SaveFileList/<>c.<ReloadFilesTask>b__3_0, SaveFileInfo.LoadData, Dialog_SaveFileList_Load.DoFileInteraction, GameDataSaveLoader.CheckVersionAndLoadGame, PreLoadUtility.CheckVersionAndLoad, ScribeMetaHeaderUtility.TryCreateDialogsForVersionMismatchWarnings, ScribeMetaHeaderUtility.ModListsMatch`

[Trace in browser](../Web/chains.html#63.08) · [Dialog_SaveFileList.ReloadFiles](../Web/index.html#lookup=Dialog_SaveFileList.ReloadFiles) · [SaveFileInfo.LoadData](../Web/index.html#lookup=SaveFileInfo.LoadData) · [Dialog_SaveFileList_Load.DoFileInteraction](../Web/index.html#lookup=Dialog_SaveFileList_Load.DoFileInteraction) · [GameDataSaveLoader.CheckVersionAndLoadGame](../Web/index.html#lookup=GameDataSaveLoader.CheckVersionAndLoadGame) · [PreLoadUtility.CheckVersionAndLoad](../Web/index.html#lookup=PreLoadUtility.CheckVersionAndLoad) · [ScribeMetaHeaderUtility.TryCreateDialogsForVersionMismatchWarnings](../Web/index.html#lookup=ScribeMetaHeaderUtility.TryCreateDialogsForVersionMismatchWarnings) · [ScribeMetaHeaderUtility.ModListsMatch](../Web/index.html#lookup=ScribeMetaHeaderUtility.ModListsMatch)

[[RW 40 - Persistence#40.07|Related investigation 40.07 · Document unsupported missing-content cases and diagnostic messages]]

