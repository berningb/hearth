# Interface and history

[[RimWorld beyond the checklist]] · [[RimWorld field guide]]

## 48.01

- [x] **What gets copied when a player rotates and pastes a colored planning selection?**

Copy snapshots the bounding rectangle and reads plan color at every cell inside it, including planned cells inside that rectangle which were absent from the input cell list. Empty cells add no corresponding output. Paste transforms local coordinates at the new rotation, groups the result by color and rejects the whole placement if a colored cell would cross the map boundary or no-build edge. A middle-button release within 0.15 real seconds rotates clockwise.

**What the earlier entry left out**  The guide follows construction previews, while the plan clipboard stores colored map annotations and has its own rotation and validation.

Related investigation · [[RW 36 - Controls and feedback#36.03|36.03 · Compare build previews with final validation]]

**Code and definitions**  Designator_Plan_CopySelectionPaste.Initialize / GetCurrentCells / CanDesignateCell / DesignateSingleCell / SelectedProcessInput

Search local code index · [Designator_Plan_CopySelectionPaste](../Web/index.html#lookup=Designator_Plan_CopySelectionPaste)

## 48.02

- [x] **What controls the order of colonist-bar portraits, and does dragging one change the saved pawn order?**

Home maps sort before other maps, then by map ID. Caravans come afterward in ID order. A non-dessicated colonist corpse can appear while lying on the map or being carried. Reordering chooses a destination within an entry group, updates displayOrder values and invalidates the bar and pawn tables, so changing a portrait can change a table sorted by that order. displayOrder is written in the pawn's settings.

**What the earlier entry left out**  Selection order was covered. Portrait-group construction and the persistent drag reorder concern a separate UI state.

Related investigation · [[RW 36 - Controls and feedback#36.01|36.01 · Trace selection hit tests, drag order and overlapping targets]]

**Code and definitions**  ColonistBar.CheckRecacheEntries / Reorder / Pawn_PlayerSettings.ExposeData

Search local code index · [ColonistBar](../Web/index.html#lookup=ColonistBar) · [Pawn_PlayerSettings](../Web/index.html#lookup=Pawn_PlayerSettings)

## 48.03

- [x] **How does the portrait cache handle scale, animation and short absences?**

Portraits are keyed by rendering parameters then pawn. Optional supersampling multiplies dimensions by 1.25 before the UI-scale multiplier. Dirty entries rerender into existing textures and animated portraits are dirtied during cache updates. After more than one second without use a portrait's texture enters an exact-size reuse pool. Full cache clear destroys textures in both active entries and the pool.

**What the earlier entry left out**  Asset atlas coverage leaves out live render textures for the same pawn at different portrait parameters.

Related investigation · [[RW 35 - Art and scale#35.08|35.08 · Check asset loading, atlases, caching and missing graphics]]

**Code and definitions**  PortraitsCache.Get / PortraitsCacheUpdate / SetAnimatedPortraitsDirty / RemoveExpiredCachedPortraits / NewRenderTexture / Clear

Search local code index · [PortraitsCache](../Web/index.html#lookup=PortraitsCache)

## 48.04

- [x] **What does screenshot mode suppress, and how is a screenshot routed to Steam or disk?**

Screenshot mode filters repaint, layout and pointer down/up/drag events while active. Its toggle handler leaves it unchanged during a gravship cutscene. Capture is separate and waits for a long event to finish. If Steam is initialized and its overlay works, it triggers Steam capture, while overlay failure falls back to local PNG capture. A silent queued screenshot suppresses the subsequent local confirmation.

**What the earlier entry left out**  The keybinding trace excludes screenshot event filtering and its output path.

Related investigation · [[RW 36 - Controls and feedback#36.07|36.07 · Test tutorial triggers, keybindings, scaling and localization]]

**Code and definitions**  ScreenshotModeHandler.FiltersCurrentEvent / ScreenshotModesOnGUI / ScreenshotTaker.Update / QueueSilentScreenshot / TakeShot / TakeNonSteamShot

Search local code index · [ScreenshotModeHandler](../Web/index.html#lookup=ScreenshotModeHandler) · [ScreenshotTaker](../Web/index.html#lookup=ScreenshotTaker)

## 48.05

- [x] **How does camera shake combine frame time, game time and pause state?**

Immediate requests add magnitude up to 0.2 times the shake-intensity preference. Duration requests set a floor until the game tick passes their expiration, and fade uses 0.5 magnitude per real second. The camera adds two sinusoidal horizontal offsets. Normal pause hides the shake offset, while a gravship cutscene can still show it. Clearing current magnitude leaves unexpired duration requests able to reapply it.

**What the earlier entry left out**  The original presentation work follows effects and lighting but leaves out the camera displacement that they can request.

Related investigation · [[RW 35 - Art and scale#35.07|35.07 · Measure shadows, lighting, weather, particles and damage feedback]]

**Code and definitions**  CameraShaker.DoShake / GetMaxShakeMag / Update / ShakeOffset / StopAllShaking / CameraDriver.ApplyPositionToGameObject

Search local code index · [CameraShaker](../Web/index.html#lookup=CameraShaker) · [CameraDriver](../Web/index.html#lookup=CameraDriver)

## 48.06

- [x] **Why do dates with no home map still accumulate flat history graph values?**

Wealth, population, mood and threat points usually append one sample per 30,000 game ticks. Adaptation uses 60,000. With no home map the recorder repeats its last sample, so a temporary absence can look like a constant measurement. The empty-history branch also calls Last when there is no home map, so a first no-map sample would need an existing record or an upstream invariant. Saving stores four bytes per recorded float.

**What the earlier entry left out**  The previous work proposes sampling state but does not explain what the shipped history graph stores between maps.

Related investigation · [[RW 42 - Long-run evidence#42.05|42.05 · Follow population, wealth, mood, nutrition and health together]]

**Code and definitions**  HistoryAutoRecorder.Tick / ExposeData / RecordsToBytes / SetRecordsFromBytes / Core/Defs/Misc/HistoryAutoRecording/HistoryAutoRecorders.xml

Search local code index · [HistoryAutoRecorder](../Web/index.html#lookup=HistoryAutoRecorder)

## 48.07

- [x] **When do separate combat histories merge, and why can the battle log contain more than twenty battles?**

A new log entry checks each involved pawn's active battle. If more than one existing battle is involved, the chosen battle absorbs the others and registers the pawns itself. Trimming requires both more than 20 unabsorbed battles and an oldest entry over 420,000 ticks old, allowing recent history to exceed twenty. The social play log uses a separate hard cap of 150 entries and removes entries that still concern a discarded pawn.

**What the earlier entry left out**  The save audit identifies serialized logs but does not explain event grouping or retention limits.

Related investigation · [[RW 40 - Persistence#40.01|40.01 · Trace IDs, references and post-load rebuilding]]

**Code and definitions**  BattleLog.Add / ReduceToCapacity / ExposeData / PlayLog.Add / ReduceToCapacity / Notify_PawnDiscarded

Search local code index · [BattleLog](../Web/index.html#lookup=BattleLog) · [PlayLog](../Web/index.html#lookup=PlayLog)

## 48.08

- [x] **What does pinning protect in the message archive, and how is it loaded?**

Adding an item sorts it by game tick and trims the oldest eligible unpinned items to 200. Pinned and currently noncullable items do not count toward that quota, so the visible archive can exceed 200. Unpin does not immediately invoke culling. A save writes archive items deeply and stores pinned entries as references, then removes null links after loading.

**What the earlier entry left out**  The letter walkthrough ends at archive insertion. Pinning and archive retention are separate from live message deduplication.

Related investigation · [[RW 36 - Controls and feedback#36.06|36.06 · Follow alerts, letters, pause rules and message deduplication]]

**Code and definitions**  Archive.Add / CheckCullArchivables / Pin / Unpin / ExposeData

Search local code index · [Archive](../Web/index.html#lookup=Archive)

