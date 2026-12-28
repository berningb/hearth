# Developer actions and state

[[RimWorld class review]] · [[RimWorld simulation chains]] · [[RimWorld code coverage]]

## 100.01

### Why can a developer pawn tool affect a pawn inside a holder?

Entering a debug node first resolves lazy children. A branch opens navigation while a pawn-tool leaf installs a callback. On activation the callback checks map bounds, walks cell things implementing IThingHolder and recursively descends directly held things, yielding pawns along the way.

**Result**  
The callback materializes the pawn list before applying the action to each entry. Changes made by the first action therefore leave the enumeration snapshot intact.

**Limits and recovery**  
An out-of-bounds cell does nothing. A missing contents collection ends that branch. This path requires developer input.

**Evidence**  
DebugActionNode.Enter, DebugActionNode.TrySetupChildren, DebugActionNode.PawnsAt, DebugActionNode.PawnsInside

[DebugActionNode](../Web/review.html#LudeonTK.DebugActionNode) · [Trace](../Web/chains.html#100.01)

## 100.02

### Does the developer charge control actually offer subtraction?

The mech resurrection component yields its cached charge display. Its drawing method reads the current balance. With developer gizmos enabled the iterator creates and yields an increment command, then constructs a decrement command with a zero clamp.

**Result**  
The second yield points to the same increment command. Invoking that action adds one charge. The displayed balance reads the component field through its property.

**Limits and recovery**  
The decrement command is never yielded on this path. UI grouping could change how many controls appear. No on-screen count was measured.

**Evidence**  
CompAbilityEffect_ResurrectMech.CompGetGizmosExtra, Gizmo_MechResurrectionCharges.GizmoOnGUI, CompAbilityEffect_ResurrectMech.PostExposeData

[Gizmo_MechResurrectionCharges](../Web/review.html#RimWorld.Gizmo_MechResurrectionCharges) · [Trace](../Web/chains.html#100.02)

## 100.03

### What switches the devourer to its closed body graphic?

The animal body node queries the devourer component when resolving its graphic. Digesting depends on whether the inner container has a first item. The renderer reads the current life stage’s body path and appends the closed suffix.

**Result**  
The closed variant uses the original draw size, a cutout shader and white tint. Starting, aborting and completing digestion dirty the graphics for refresh.

**Limits and recovery**  
When the component is absent or empty the node delegates to its base. The saved container, elapsed ticks and draft flag are separate from the presentation.

**Evidence**  
PawnRenderNode_Devourer.GraphicFor, CompDevourer.get_DigestingThing, CompDevourer.StartDigesting, CompDevourer.AbortDigestion, CompDevourer.CompleteDigestion, CompDevourer.PostExposeData

[PawnRenderNode_Devourer](../Web/review.html#Verse.PawnRenderNode_Devourer) · [Trace](../Web/chains.html#100.03)

## 100.04

### Does a chair warning prove every seat is unusable?

Chess and poker alerts each supply a joy giver and their own labels. The shared report clears its scratch list, scans every map for that giver’s building definitions and checks player-owned examples. It examines the cardinal cells around each footprint.

**Result**  
One adjacent edifice marked sittable suppresses the warning for that building. The remaining buildings become report culprits.

**Limits and recovery**  
The predicate does not check reservations, assignment, orientation or a pawn’s route. A diagonal-only seat fails this specific check.

**Evidence**  
Alert_ChessTableNoChairs.get_JoyGiver, Alert_PokerTableNoChairs.get_JoyGiver, Alert_JoyBuildingNoChairs.get_BadBuildings, Alert_JoyBuildingNoChairs.JoyBuildingUsable, Alert_JoyBuildingNoChairs.GetReport

[Alert_ChessTableNoChairs](../Web/review.html#RimWorld.Alert_ChessTableNoChairs) · [Alert_PokerTableNoChairs](../Web/review.html#RimWorld.Alert_PokerTableNoChairs) · [Alert_JoyBuildingNoChairs](../Web/review.html#RimWorld.Alert_JoyBuildingNoChairs) · [Trace](../Web/chains.html#100.04)

## 100.05

### Why does a second request to open the inspection tab leave it open?

The type-based entry searches current inspect tabs for the first runtime type assignable to the requested type. If it finds a tab, it selects the Inspect main button when necessary and compares the tab’s actual type with the pane’s open type before toggling.

**Result**  
Only a closed tab runs OnOpen, updates OpenTabType and plays the opening sound. The method returns the matching instance even if it was already open.

**Limits and recovery**  
A missing match returns null. Calling the toggle helper directly on an open tab would instead clear the type and play the closing sound. The local function called Find is distinct from the Verse.Find registry, confirmed by IL tokens 0600C2E5 and 0600375B.

**Evidence**  
InspectPaneUtility.OpenTab, InspectPaneUtility.IsOpen, InspectPaneUtility.ToggleTab, MainTabsRoot.SetCurrentTab

[InspectPaneUtility](../Web/review.html#RimWorld.InspectPaneUtility) · [Trace](../Web/chains.html#100.05)

## 100.06

### Does one failed startup initializer stop all later initializers?

The startup attribute applies to classes and is not inherited. The utility requests the set of marked types. GenTypes caches the list by attribute type after scanning loaded types. The startup loop asks the runtime to run each class constructor.

**Result**  
After iterating the list it ends its profiling section and sets coreStaticAssetsLoaded.

**Limits and recovery**  
Each constructor call has its own exception handler. A failure is logged and later entries are still attempted. The completion flag alone cannot establish that every initializer succeeded.

**Evidence**  
StaticConstructorOnStartup constructor, StaticConstructorOnStartupUtility.CallAll, GenTypes.AllTypesWithAttribute

[StaticConstructorOnStartup](../Web/review.html#Verse.StaticConstructorOnStartup) · [StaticConstructorOnStartupUtility](../Web/review.html#Verse.StaticConstructorOnStartupUtility) · [Trace](../Web/chains.html#100.06)

## 100.07

### Does accepting a new key binding immediately save it?

Opening Key Bindings clones the live preferences. Left-clicking a slot opens a capture dialog over that working copy. Keyboard and mouse events supply a key code. Escape closes the capture dialog without changing it. On other codes the dialog finds conflicts by category, conflict tags and per-binding exclusions.

**Result**  
Each conflicting slot with that code is cleared and an overwrite message is shown per affected binding. The selected slot is then updated in the working copy.

**Limits and recovery**  
Cancel closes the parent without publishing the copy. OK publishes it and attempts to save XML. Save catches failures and reports a file problem after the in-memory copy was assigned.

**Evidence**  
Dialog_KeyBindings constructor, Dialog_KeyBindings.SettingButtonClicked, Dialog_DefineBinding.DoWindowContents, Dialog_DefineBinding.ApplyBindingAndClose, KeyPrefsData.ConflictingBindings, KeyPrefsData.EraseConflictingBindingsForKeyCode, KeyPrefsData.SetBinding, Dialog_KeyBindings.DoWindowContents, KeyPrefs.Save

[Dialog_KeyBindings](../Web/review.html#RimWorld.Dialog_KeyBindings) · [Dialog_DefineBinding](../Web/review.html#RimWorld.Dialog_DefineBinding) · [KeyPrefs](../Web/review.html#Verse.KeyPrefs) · [Trace](../Web/chains.html#100.07)

## 100.08

### Does painting a snow-clearing area remove snow immediately?

The two area tools choose Add or Remove. The Odyssey setting selects snow-or-sand translation keys in the toolbar. The designator accepts only in-bounds cells whose current bit differs from the requested bit. Applying it writes the shared SnowOrSandClear area and the selection preview draws that area.

**Result**  
The work giver scans active area cells and offers a job only when snow or sand depth reaches 0.2 and the pawn can reserve the cell. The job reserves it and walks into touch range.

**Limits and recovery**  
The work toil fails if touch range is lost. Completion sets snow and any sand depth to zero. The designator itself only sets the area bit.

**Evidence**  
Designator_AreaSnowClearExpand constructor, Designator_AreaSnowClearClear constructor, Designator_AreaSnowClear.CanDesignateCell, Designator_AreaSnowClear.DesignateSingleCell, Designator_AreaSnowClear.SelectedUpdate, WorkGiver_ClearSnowOrSand.PotentialWorkCellsGlobal, WorkGiver_ClearSnowOrSand.HasJobOnCell, JobDriver_ClearSnowAndSand.TryMakePreToilReservations, JobDriver_ClearSnowAndSand.MakeNewToils

[WorkGiver_ClearSnowOrSand](../Web/review.html#RimWorld.WorkGiver_ClearSnowOrSand) · [JobDriver_ClearSnowAndSand](../Web/review.html#RimWorld.JobDriver_ClearSnowAndSand) · [Designator_AreaSnowClearExpand](../Web/review.html#RimWorld.Designator_AreaSnowClearExpand) · [Designator_AreaSnowClearClear](../Web/review.html#RimWorld.Designator_AreaSnowClearClear) · [Designator_AreaSnowClear](../Web/review.html#RimWorld.Designator_AreaSnowClear) · [Trace](../Web/chains.html#100.08)

## 100.09

### What changes when Claim accepts a building?

The Claim rectangle rejects out-of-bounds and fogged cells. A remaining cell needs at least one thing accepted by the thing-level check. That check excludes already-player things. A building must have a claimable definition, pass its components' claim restrictions and pass the faction restriction check.

**Result**  
For each accepted thing in the cell the designator assigns the player faction and emits a puff in each occupied cell. A spawned building's faction change refreshes its building listers and dirties the local power grid mesh.

**Limits and recovery**  
Changing a spawned building to player ownership calls the automatic Home-area maker. The per-thing acceptance check still applies even when the cell also contains other claimable objects.

**Evidence**  
Designator_Claim.CanDesignateCell, Designator_Claim.CanDesignateThing, Building.ClaimableBy, Designator_Claim.DesignateSingleCell, Designator_Claim.DesignateThing, Building.SetFaction

[Designator_Claim](../Web/review.html#RimWorld.Designator_Claim) · [Trace](../Web/chains.html#100.09)

## 100.10

### When does confirming a dryad caste change the tree's active mode?

The caste dialog snapshots the tree's desired mode as its reference mode when opened. Clicking a caste only changes the dialog selection. The dialogue offers Accept when the chosen caste differs and meets its predecessor and meme rules. The predecessor check uses the dialog's reference mode. Classic ideology mode skips the meme check.

**Result**  
The confirmation callback sets desiredMode, plays its sound and closes the dialogue. The connected pawn's work giver offers a change job when the active mode differs from desiredMode.

**Limits and recovery**  
The job fails if the tree despawns, approaches to touch range and waits 120 ticks before finalizing. Finalization copies desiredMode into the active mode and creates a mote when connected. A 60-tick wait follows.

**Evidence**  
Dialog_ChangeDryadCaste constructor, Dialog_ChangeDryadCaste.DrawDryadStage, Dialog_ChangeDryadCaste.MeetsRequirements, Dialog_ChangeDryadCaste.MeetsMemeRequirements, Dialog_ChangeDryadCaste.DrawLeftRect, Dialog_ChangeDryadCaste.StartChange, WorkGiver_ChangeTreeMode.HasJobOnThing, JobDriver_ChangeTreeMode.MakeNewToils, CompTreeConnection.FinalizeMode

[WorkGiver_ChangeTreeMode](../Web/review.html#RimWorld.WorkGiver_ChangeTreeMode) · [JobDriver_ChangeTreeMode](../Web/review.html#RimWorld.JobDriver_ChangeTreeMode) · [Dialog_ChangeDryadCaste](../Web/review.html#RimWorld.Dialog_ChangeDryadCaste) · [Trace](../Web/chains.html#100.10)

## 100.11

### Can Cut Now add a plant-cut order with wind turbine auto-cut disabled?

The turbine tab offers its immediate Cut Now button alongside a separate auto-cut checkbox. Clicking Cut Now invokes the designation scan and plays the cut designator sound when configured. The turbine supplies wind cells. The scan considers plants whose defs allow auto-cut, excludes deliberately cultivated plants and applies the saved plant filter.

**Result**  
Qualifying plants without an existing map designation receive a CutPlant designation. The work giver can issue CutPlantDesignated after checking reservations, fire, willingness and, for unforced work, cutting prevention.

**Limits and recovery**  
Disabling the checkbox stops the automatic passes controlled by it. The button calls the scan without reading that checkbox and can play its sound even if every plant is skipped.

**Evidence**  
ITab_WindTurbineAutoCut.DrawAutoCutOptions, CompAutoCutWindTurbine.GetAutoCutCells, CompAutoCutWindTurbine.CompTick, CompAutoCut.CompTickLong, CompAutoCut.DesignatePlantsToCut, CompAutoCut.CanDesignatePlant, WorkGiver_PlantsCut.JobOnThing

[ITab_WindTurbineAutoCut](../Web/review.html#RimWorld.ITab_WindTurbineAutoCut) · [CompAutoCutWindTurbine](../Web/review.html#RimWorld.CompAutoCutWindTurbine) · [Trace](../Web/chains.html#100.11)

## 100.12

### Does accepting the portal dialog move selected pawns at once?

Opening the portal dialog assembles pawns and items and carries forward requests already waiting on the portal. Accept also runs from the accept key. Acceptance replaces the pending list and adds selected quantities, skipping entries without things or a positive count. It updates the linked portal lord with eligible spawned and nondowned colonists and player-controlled colony mechs that are not self-shut down.

**Result**  
The lord adds each eligible member before interrupting its job. The assigned duty focuses on the portal. Duties_Misc.xml lines 602–618 connect it to the enter job giver, which requires a reachable same-map portal. The driver waits 90 ticks in touch range. Success moves the pawn, updates inventory unloading and draft state, clears priority work and queued jobs and reports departure to the lord.

**Limits and recovery**  
The enter job can fail if the portal despawns, becomes unusable or cannot be touched. If neither the arrival location nor its five-cell search yields a standable cell, the job reports UnableToEnterPortal and leaves the pawn on the source map.

**Evidence**  
Dialog_EnterPortal.CalculateAndRecacheTransferables, Dialog_EnterPortal.OnAcceptKeyPressed, Dialog_EnterPortal.TryAccept, MapPortal.AddToTheToLoadList, EnterPortalUtility.MakeLordsAsAppropriate, LordJob_LoadAndEnterPortal.CreateGraph, LordToil_LoadAndEnterPortal.UpdateAllDuties, JobGiver_EnterPortal.TryGiveJob, JobDriver_EnterPortal.MakeNewToils

[Dialog_EnterPortal](../Web/review.html#RimWorld.Dialog_EnterPortal) · [EnterPortalUtility](../Web/review.html#RimWorld.EnterPortalUtility) · [JobDriver_EnterPortal](../Web/review.html#RimWorld.JobDriver_EnterPortal) · [LordJob_LoadAndEnterPortal](../Web/review.html#RimWorld.LordJob_LoadAndEnterPortal) · [LordToil_LoadAndEnterPortal](../Web/review.html#RimWorld.LordToil_LoadAndEnterPortal) · [JobGiver_EnterPortal](../Web/review.html#RimWorld.JobGiver_EnterPortal) · [Trace](../Web/chains.html#100.12)

## 100.13

### Does the legacy world-label implementation receive the shared mesh callbacks?

A world-label rebuild reaches the text creation routine. Its collection is typed as the shared mesh abstraction. The routine destroys old entries, clears the collection and creates a TextMeshPro implementation for each feature. Each receives Init before being added.

**Result**  
Calls through that list can use the shared interface, yet the creation site here always chooses TextMeshPro. The legacy class separately implements creation of a legacy text object and destruction of its game object.

**Limits and recovery**  
An override match alone overstates the evidence for the legacy path. No alternative stock creation site for this implementation was recovered in the build.

**Evidence**  
WorldFeatures.CreateTextsAndSetPosition, WorldFeatures.CreateOrDestroyTexts, WorldFeatureTextMesh_Legacy.Init, WorldFeatureTextMesh_Legacy.Destroy

[WorldFeatureTextMesh_Legacy](../Web/review.html#RimWorld.Planet.WorldFeatureTextMesh_Legacy) · [Trace](../Web/chains.html#100.13)

## 100.14

### How does a planet information tab appear without a direct constructor call?

The Surface definition lists WITab_Planet in Core/Defs/PlanetLayerDefs/PlanetLayers.xml at line 48. Odyssey lists it for the orbit layer at line 42. The static world object template also lists it at Core/Defs/WorldObjectDefs/WorldObjects.xml line 32. Layer post-load instantiates the declared types. World objects instead resolve shared tab instances. The world pane takes the selected object’s tabs for one object or the selected layer’s tabs for a valid tile with no object selected.

**Result**  
A valid selected planet tile makes this tab visible. Its drawing callback uses the world name, seed string and coverage percentage.

**Limits and recovery**  
The pane returns no tabs for other selection states. The shared tab wrapper skips invalid or invisible content and logs drawing exceptions. The Odyssey entry at line 78 is commented out.

**Evidence**  
PlanetLayerDef.PostLoad, WorldObjectDef.ResolveReferences, InspectTabManager.GetSharedInstance, WorldInspectPane.get_CurTabs, WITab_Planet.get_IsVisible, WITab_Planet.FillTab, InspectTabBase.DoTabGUI

[WITab_Planet](../Web/review.html#RimWorld.Planet.WITab_Planet) · [WorldInspectPane](../Web/review.html#RimWorld.Planet.WorldInspectPane) · [PlanetLayerDef](../Web/review.html#RimWorld.PlanetLayerDef) · [WorldObjectDef](../Web/review.html#RimWorld.WorldObjectDef) · [Trace](../Web/chains.html#100.14)

## 100.15

### Where are the continuous zoom presets actually selected?

The world developer action enumerates subclasses of WorldCameraConfig. The map equivalent enumerates CameraMapConfig descendants. Each menu captures the selected type and constructs it when clicked. The world car and continuous-pan zoom variants set speed to 0.03, preservation to one and smoothing on. The simple world smooth preset turns smoothing on. The map car and continuous-pan variants set speed to 0.043, preservation to one and smoothing on.

**Result**  
The callback replaces the matching driver configuration. The world driver uses the speed for input and interpolates 5% toward the desired altitude on the smooth branch, adjusting the target by preservation. The map driver applies its settings to camera size.

**Limits and recovery**  
The two actions are gated to different game views. Merely listing a type leaves the existing configuration unchanged. These are developer selections, not evidence for the default camera.

**Evidence**  
DebugToolsSpawning.ChangeCameraConfigWorld, DebugActionsMisc.ChangeCameraConfig, WorldCameraConfig_CarWithContinuousZoom constructor, WorldCameraConfig_ContinuousPanAndZoom constructor, WorldCameraConfig_SmoothZoom constructor, CameraMapConfig_CarWithContinuousZoom constructor, CameraMapConfig_ContinuousPanAndZoom constructor, WorldCameraDriver.WorldCameraDriverOnGUI, WorldCameraDriver.Update, CameraDriver.CameraDriverOnGUI, CameraDriver.Update

[DebugToolsSpawning](../Web/review.html#Verse.DebugToolsSpawning) · [DebugActionsMisc](../Web/review.html#Verse.DebugActionsMisc) · [WorldCameraConfig_CarWithContinuousZoom](../Web/review.html#RimWorld.Planet.WorldCameraConfig_CarWithContinuousZoom) · [WorldCameraConfig_ContinuousPanAndZoom](../Web/review.html#RimWorld.Planet.WorldCameraConfig_ContinuousPanAndZoom) · [WorldCameraConfig_SmoothZoom](../Web/review.html#RimWorld.Planet.WorldCameraConfig_SmoothZoom) · [CameraMapConfig_CarWithContinuousZoom](../Web/review.html#Verse.CameraMapConfig_CarWithContinuousZoom) · [CameraMapConfig_ContinuousPanAndZoom](../Web/review.html#Verse.CameraMapConfig_ContinuousPanAndZoom) · [WorldCameraDriver](../Web/review.html#RimWorld.Planet.WorldCameraDriver) · [Trace](../Web/chains.html#100.15)

## 100.16

### Can the legacy font setting affect the current world labels?

The developer tweak window discovers the legacy mesh’s static TextScaleFactor by its TweakValue annotation. After a field change the window looks up a public or private static method named after that field with the suffix _Changed. The legacy handler clears the world feature manager’s textsCreated flag.

**Result**  
A subsequent update that reaches label creation rebuilds the collection. The creation loop explicitly uses TextMeshPro. The reflected change callback is reachable independently of constructing the legacy renderer.

**Limits and recovery**  
Without a matching method the tweak window skips invocation. Rebuilding does not establish that the legacy font-size formula controls the TextMeshPro labels.

**Evidence**  
EditWindow_TweakValues.FindAllTweakables, EditWindow_TweakValues.DoWindowContents, WorldFeatureTextMesh_Legacy.TextScaleFactor_Changed, WorldFeatures.UpdateFeatures, WorldFeatures.CreateOrDestroyTexts

[WorldFeatureTextMesh_Legacy](../Web/review.html#RimWorld.Planet.WorldFeatureTextMesh_Legacy) · [EditWindow_TweakValues](../Web/review.html#LudeonTK.EditWindow_TweakValues) · [WorldFeatures](../Web/review.html#RimWorld.Planet.WorldFeatures) · [Trace](../Web/chains.html#100.16)

## 100.17

### Can a drafted ghoul use the medical rest command just because its provider is allowed?

The Ghoul definition lists the rest provider. The common pawn filter checks a mutant’s provider list against the current provider’s actual type. The ghoul provider permits either draft state, requires a ghoul and disallows multi-selection. A bed click delegates to the bed’s own rest menu. That method requires an undrafted humanlike pawn, a usable player medical bed and no prisoner designation.

**Result**  
The callback rechecks the bed and reservation route. It sets restUntilHealed on an existing same-bed LayDown job or orders a new one, then resets the disturbance tick.

**Limits and recovery**  
Drafting still blocks the bed’s option. Failure to need medical rest can instead produce an inert explanation about injury or an unavailable doctor. The provider list alone does not authorize the job.

**Evidence**  
FloatMenuOptionProvider.SelectedPawnValid, FloatMenuOptionProvider_GhoulRest.AppliesInt, FloatMenuOptionProvider_GhoulRest.GetSingleOptionFor, Building_Bed.GetBedRestFloatMenuOption

[FloatMenuOptionProvider](../Web/review.html#RimWorld.FloatMenuOptionProvider) · [FloatMenuOptionProvider_GhoulRest](../Web/review.html#RimWorld.FloatMenuOptionProvider_GhoulRest) · [Trace](../Web/chains.html#100.17)

## 100.18

### When can manually erased home cells return?

The Zone category names the expand and clear tools. Category resolution constructs each special designator and marks it as an order. Expand passes Add and accepts an unmarked in-bounds cell. Clear passes Remove and requires an existing mark. The shared handler writes the selected boolean to the home area.

**Result**  
Success records HomeArea knowledge. Later building claims or zone additions can write true over a cleared cell. A zone addition marks a clipped radius-four square when automatic home expansion is active during play.

**Limits and recovery**  
Clearing does not disable automatic expansion. The building path additionally requires a player building configured to expand home. A failed special designator constructor logs and the resolver can continue.

**Evidence**  
DesignationCategoryDef.ResolveDesignators, Designator_AreaHomeExpand constructor, Designator_AreaHomeClear constructor, Designator_AreaHome.CanDesignateCell, Designator_AreaHome.DesignateSingleCell, Designator_AreaHome.FinalizeDesignationSucceeded, AutoHomeAreaMaker.Notify_ZoneCellAdded, AutoHomeAreaMaker.Notify_BuildingClaimed

[AutoHomeAreaMaker](../Web/review.html#RimWorld.AutoHomeAreaMaker) · [Designator_AreaHome](../Web/review.html#RimWorld.Designator_AreaHome) · [Designator_AreaHomeExpand](../Web/review.html#RimWorld.Designator_AreaHomeExpand) · [Designator_AreaHomeClear](../Web/review.html#RimWorld.Designator_AreaHomeClear) · [Trace](../Web/chains.html#100.18)

