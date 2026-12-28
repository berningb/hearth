# Controls and feedback

<!-- chains start -->
**Follow the simulation**

- [[RW 60 - Coordination and ownership#60.01|60.01 · Why can changing a mech’s group stop it charging?]]
- [[RW 63 - Schedule and policy controls#63.01|63.01 · Does copying a schedule also copy the source pawn's active rest or work state?]]
- [[RW 63 - Schedule and policy controls#63.02|63.02 · Can copying work priorities cancel work that the receiving pawn already started?]]
- [[RW 63 - Schedule and policy controls#63.05|63.05 · Why can a policy be undeletable while a pawn is away, and what happens to old references?]]
- [[RW 63 - Schedule and policy controls#63.06|63.06 · How does dragging a policy dropdown over multiple pawns apply changes while respecting each target's available menu?]]
- [[RW 79 - Travel and cargo decisions#79.10|79.10 · Why can a cargo row show a mass threshold without blocking a larger selection?]]
- [[RW 80 - Interface and settings#80.05|80.05 · When does a screen resolution change roll back automatically?]]
- [[RW 80 - Interface and settings#80.07|80.07 · Does the stat search remove nonmatches or navigate within the full list?]]
- [[RW 80 - Interface and settings#80.08|80.08 · What does changing materials in a buildable's info card actually recalculate?]]
- [[RW 80 - Interface and settings#80.09|80.09 · Which History entries survive the 200-entry limit and what does pinning persist?]]
- [[RW 80 - Interface and settings#80.10|80.10 · How do History graph samples and historical event markers turn into dates?]]
- [[RW 84 - Footprints and visual placement#84.03|84.03 · Why can an attached monolith piece select the parent and show brackets wider than its base?]]
- [[RW 87 - Rendering and feedback#87.07|87.07 · How do simultaneous forbidden, unpowered and burning-wick icons combine?]]
- [[RW 91 - Hostility and targeting#91.03|91.03 · How does Force Wear decide between a pawn and another outfit stand?]]
- [[RW 93 - Designations and item indexing#93.03|93.03 · Which carried and contained objects can map search reveal and what does clicking their result select?]]
- [[RW 93 - Designations and item indexing#93.04|93.04 · Why can a vanished or renamed map-search result stick briefly even with a live remove callback?]]
- [[RW 93 - Designations and item indexing#93.08|93.08 · Why can changing material in the architect change an icon's image as well as its tint?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 48 - Interface and history#48.01|48.01 · What gets copied when a player rotates and pastes a colored planning selection?]]
- [[RW new 48 - Interface and history#48.02|48.02 · What controls the order of colonist-bar portraits, and does dragging one change the saved pawn order?]]
- [[RW new 48 - Interface and history#48.04|48.04 · What does screenshot mode suppress, and how is a screenshot routed to Steam or disk?]]
- [[RW new 48 - Interface and history#48.08|48.08 · What does pinning protect in the message archive, and how is it loaded?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - index|Related chapter]] · 8 of 8 resolved

## 36.01

- [x] **Trace selection hit tests, drag order and overlapping targets**

Click dispatch handles context-specific selections before ordinary hit cycling. Drag selection queries map colonists or corpses inside the screen rectangle and separately checks caravan representation.

Cycling requires one selected object. The next selectable object is the index after the current one and wraps at the list end. If the current object is elsewhere and absent from the local list, IndexOf returns −1 and choice starts at the first local object. Dragging checks colonist-bar colonists or corpses first, then bar caravans. Only if both are empty does it try map objects in order of colony pawns, humanlikes, resources, other pawns and selectable objects. It falls through to zones and plans, then a normal click. Shift preserves the selection. A cell-cycle enumerates selectable things followed by their selectable contents, then the zone and the plan.

**Sources**  
RimWorld.Selector.HandleMapClicks / SelectUnderMouse / SelectNextAt / SelectInsideDragBox  
Selector.SelectNextAt / SelectableObjectsAt / Selector.SelectInsideDragBox / SelectNextAt

**Resolved** · Traced

## 36.02

- [x] **Test context menu priorities and disabled reasons**

A clicked location and selected pawn gate float menu creation. Each applicable provider offers options and can reject invalid targets. Automatic selection examines the assembled options separately.

The context menu first obtains applicable options through providers, then checks whether an option should be taken automatically. A disabled provider option remains diagnostic data in this assembled list rather than proving the click has no target. For Equip, an incapacity for violence or shooting can win before a no-path message. If an equip action survives the checks, the reservation decorator compares normal and ignore-reservation eligibility. A conflict may add the reserver’s name without disabling the action. Selecting the action clears the item’s forbidden flag and requests the equip job. This explains why a forbidden item can have a usable order while an unreachable one cannot.

**Sources**  
RimWorld.FloatMenuMakerMap.GetOptions / GetProviderOptions / GetAutoTakeOption and Verse.FloatMenuOption.Disabled  
FloatMenuMakerMap.GetOptions / GetProviderOptions / GetAutoTakeOption / FloatMenuOption.Disabled, FloatMenuOptionProvider_Equip, FloatMenuUtility.DecoratePrioritizedTask, Pawn_JobTracker.TryTakeOrderedJob

**Resolved** · Traced

## 36.03

- [x] **Compare build previews with final validation**

Ghost drawing delegates visual overlays to comps and placement workers. The build designator validates the cell through GenConstruct.CanPlaceBlueprintAt before a separate designation handler creates the order.

A valid ghost can still fail to create a blueprint if the tutorial gate declines the designation. Eyedrop mode routes the same cell to the eyedropper. Geometry acceptance and operation selection are separate. A drag buffer can contain a formerly valid cell. The standard multi-cell commit calls CanDesignateCell again for each cell and invokes DesignateSingleCell only for accepted cells. Thus a new obstruction can suppress one placement while others still succeed. The building designator uses the current rotation and material for its placement report. The tutorial gate runs before the loop.

**Sources**  
Verse.GhostDrawer.DrawGhostThing and RimWorld.Designator_Build.CanDesignateCell / DesignateSingleCell  
Designator_Build.CanDesignateCell / DesignateSingleCell / GhostDrawer.DrawGhostThing, Designator.DesignateMultiCell, Designator_Build.CanDesignateCell, Designator_Build.DesignateSingleCell

**Resolved** · Traced

## 36.04

- [x] **Trace work, schedule, assign, animals and mech panels**

Work, Assign, Animals and Mechs use distinct PawnTableDef bindings. Work adds its manual-priority checkbox and relevant controls around the shared pawn table.

The work window adds a manual-priority control around its pawn table. Each other window has its own table definition, so a pawn visible in the animals table does not automatically appear in assign. Table columns own their specific edit logic. Work uses free colonists on the current map excluding babies. Assign includes alive free colonists across maps, caravans and travelling transports and also excludes babies. Schedule uses the Restrict table and adds controllable subhumans to the current map colonists before filtering babies. Animals uses ColonyAnimals and Mechs requires a colony mechanoid with OverseerSubject. Dragging a different chosen assignment over a schedule hour directly calls SetAssignment.

**Sources**  
MainTabWindow_Work.DoWindowContents and MainTabWindow_Assign / MainTabWindow_Animals / MainTabWindow_Mechs.PawnTableDef  
MainTabWindow_Work.DoWindowContents / MainTabWindow_Assign.PawnTableDef / MainTabWindow_Animals.PawnTableDef / MainTabWindow_Mechs.PawnTableDef / MainTabWindow_PawnTable.Pawns / MainTabWindow_Work.Pawns / MainTabWindow_Assign.Pawns / MainTabWindow_Schedule.Pawns / MainTabWindow_Animals.Pawns / MainTabWindow_Mechs.Pawns / PawnColumnWorker_Timetable.DoTimeAssignment

**Resolved** · Traced

## 36.05

- [x] **Check overlays, inspect panes, tooltips and resource counts**

The inspect pane uses the object's inspect text plus its lower-priority detail. Resource counts periodically scan held things in haul destination groups and skip stale resources and fogged spawned items.

ResourceCounter unwraps minified items before checking CountAsResource, freshness and fog. The inspect pane asks the inspected object for its own text separately. A visible inspect description does not require the item to count in resources. The resource counter excludes non-fresh things and things at fogged held positions. A successful carrying transfer can request a refresh before the regular 204-tick update. Tooltip regions submit separate signals. The tooltip comparator sorts by descending numeric priority. A tooltip, an inspect string and the resource count can therefore differ while examining one item.

**Sources**  
InspectPaneFiller.DrawInspectStringFor and ResourceCounter.ResourceCounterTick / UpdateResourceCounts / ShouldCount  
ResourceCounter.UpdateResourceCounts / ShouldCount / InspectPaneFiller.DrawInspectStringFor, ResourceCounter.ShouldCount, ResourceCounter.ResourceCounterTick, TooltipHandler.CompareTooltipsByPriority, Pawn_CarryTracker.TryDropCarriedThing

**Resolved** · Traced

## 36.06

- [x] **Follow alerts, letters, pause rules and message deduplication**

Letters can play a sound, pause or request a temporary speed reduction, and enter the archive. Messages reject empty text and check repeated identical text and targets against live message timing.

Equal text and targets in the starting frame cause a duplicate to be discarded immediately. On a later frame the existing message timer resets, flashes and replays its sound. Distinct targets bypass this duplicate pair test. A positive delay queues a letter for the current tick plus delay. When shown, a letter can play its arrival sound, pause if the preference meets its pause mode, or otherwise request slowdown if configured. Arrival records both real time and tick and sends the letter to the stack and archive. ThreatBig uses MajorThreat and LetterArrive_BadUrgentBig. ThreatSmall uses AnyThreat and LetterArrive_BadUrgent.

**Sources**  
Verse.LetterStack.ReceiveLetter and Verse.Messages.AcceptsMessage  
Messages.AcceptsMessage / LetterStack.ReceiveLetter / Core/Defs/Misc/LetterDefs/StandardLetters.xml

**Resolved** · Traced

## 36.07

- [x] **Test tutorial triggers, keybindings, scaling and localization**

The tutorial gate can veto an action and supply a message. Play-data loading performs early and later language injection, and loads keyboard preferences after definitions are finalized.

The build command itself queries the tutorial gate with an EventPack for the target cell. Thus hiding a tutorial reminder does not remove the action check. Language injection follows separate passes and key preferences load after final definitions. Language selection queues a full play-data clear and reload after storing the folder preference. A key collision checks either binding slot, category conflict rules and shared extra tags, with explicit ignored pairs. The scale safety check divides screen dimensions by preference times DPI scale and requires at least 1024 by 768 usable units. At 1920 by 1080 and DPI scale one, 1.25 passes while 1.5 fails on height.

**Sources**  
RimWorld.TutorSystem.AllowAction and Verse.PlayDataLoader.DoPlayLoad  
Designator_Build.DesignateSingleCell / TutorSystem.AllowAction / PlayDataLoader.DoPlayLoad, LanguageDatabase.SelectLanguage, KeyPrefsData.ConflictingBindings, ResolutionUtility.UIScaleSafeWithResolution

**Resolved** · Traced

## 36.08

- [x] **Compare interface state with actual simulation state**

Resource display can lag storage changes because ResourceCounter has a 204-tick periodic refresh plus immediate refresh paths. Its count is deliberately restricted to eligible stacks in destination groups.

The periodic check uses TicksGame modulo 204, so it follows elapsed simulation ticks rather than TicksAbs. A qualifying CheckUpdateResource can force the same recomputation sooner. An item counted by its detail pane can be absent from the count when held outside destination groups. ResourceCounterTick refreshes at multiples of 204 game ticks. TryStartCarry and successful TryDropCarriedThing have direct update paths, as do map finalization and gravship placement. CheckUpdateResource unwraps a minified thing and checks CountAsResource and ShouldCount first. A transfer can therefore change a counter before the next periodic pass, while wealth can still be cached.

**Sources**  
RimWorld.ResourceCounter.ResourceCounterTick / CheckUpdateResource / UpdateResourceCounts  
ResourceCounter.ResourceCounterTick / UpdateResourceCounts / CheckUpdateResource, ResourceCounter.ResourceCounterTick, ResourceCounter.CheckUpdateResource, Pawn_CarryTracker.TryStartCarry, Pawn_CarryTracker.TryDropCarriedThing, WorldComponent_GravshipController.PlaceGravship

**Resolved** · Traced

