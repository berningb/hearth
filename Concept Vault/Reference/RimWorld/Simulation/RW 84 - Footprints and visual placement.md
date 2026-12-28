# Footprints and visual placement

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 84 - Footprints and visual placement#84.01|84.01 · How does a rotated multi-cell object move between cell-grid entries?]]
- [[RW 84 - Footprints and visual placement#84.02|84.02 · Does a billiards table need clear diagonal corners as well as clear sides?]]
- [[RW 84 - Footprints and visual placement#84.03|84.03 · Why can an attached monolith piece select the parent and show brackets wider than its base?]]
- [[RW 84 - Footprints and visual placement#84.04|84.04 · Why does a royal shuttle preview reject a clear footprint when its doorway cell is blocked?]]
- [[RW 84 - Footprints and visual placement#84.05|84.05 · Does the visible turret gun in a placement ghost use a separate graphic and center?]]
- [[RW 84 - Footprints and visual placement#84.06|84.06 · When does hit-point damage redraw a building's scratches, and what area do they use?]]
- [[RW 84 - Footprints and visual placement#84.07|84.07 · What happens to smoothing orders when a solid building appears or disappears over their cells?]]
- [[RW 84 - Footprints and visual placement#84.08|84.08 · How does fog collect a soft edge on the visible side of one map cell?]]
- [[RW 84 - Footprints and visual placement#84.09|84.09 · Why can a visual targeting line end away from the target's cell center?]]

## 84.01

- [x] **How does a rotated multi-cell object move between cell-grid entries?**

1. A spawned object changes rotation. The thing grid has one list per flattened map cell.
2. The rotation setter removes a multi-cell thing from its old regions and cell lists before storing the new value. The new grid registration iterates both inclusive bounds of the rotated occupied rectangle.
3. Each occupied cell receives the same object reference at index z times map width plus x. The setter re-registers regions, notifies gas and clears reachability when required.

**Exceptions and recovery**  Unchanged or debug-locked rotation returns early, and the grid has a direct anchor path for 1 by 1 things. RegisterInCell checks coordinate bounds before flattening, so an out-of-bounds x cannot silently alias the next row. It warns and destroys an out-of-bounds object. Rotation warns for region-affecting multi-cell objects.

**Evidence**  `Thing.set_Rotation, ThingGrid.Deregister, ThingGrid.Register, ThingGrid.RegisterInCell, GenAdj.OccupiedRect, GenAdj.AdjustForRotation, GenGrid.InBounds, CellIndices.CellToIndex, CellIndicesUtility.CellToIndex`

[Trace in browser](../Web/chains.html#84.01) · [Thing.set_Rotation](../Web/index.html#lookup=Thing.set_Rotation) · [ThingGrid.Deregister](../Web/index.html#lookup=ThingGrid.Deregister) · [ThingGrid.Register](../Web/index.html#lookup=ThingGrid.Register) · [ThingGrid.RegisterInCell](../Web/index.html#lookup=ThingGrid.RegisterInCell) · [GenAdj.OccupiedRect](../Web/index.html#lookup=GenAdj.OccupiedRect) · [GenAdj.AdjustForRotation](../Web/index.html#lookup=GenAdj.AdjustForRotation) · [GenGrid.InBounds](../Web/index.html#lookup=GenGrid.InBounds) · [CellIndices.CellToIndex](../Web/assembly.html#06003513) · [CellIndicesUtility.CellToIndex](../Web/index.html#lookup=CellIndicesUtility.CellToIndex)

[[RW 06 - Construction#06.01|Related investigation 06.01 · Check placement footprints, rotation, terrain and clearance]]

## 84.02

- [x] **Does a billiards table need clear diagonal corners as well as clear sides?**

1. Core Buildings_Joy.xml gives BilliardsTable a 2 by 3 footprint and the NeverAdjacentUnstandable placement worker.
2. The worker expands the rotated occupied rectangle by one cell and checks every in-bounds cell in it. For a north-facing table this is a 4 by 5 rectangle, including the four outer corners and the footprint itself.
3. Its ghost draws field edges for that expanded rectangle. Placement rejects a checked cell containing a thing whose passability differs from Standable.

**Exceptions and recovery**  The worker skips out-of-bounds cells and the explicit thing-to-ignore. This particular clearance worker checks thing passability. Other placement checks still control footprint validity and terrain.

**Evidence**  `GenAdj.OccupiedRect, CellRect.ExpandedBy, PlaceWorker_NeverAdjacentUnstandable.DrawGhost, PlaceWorker_NeverAdjacentUnstandable.AllowsPlacing, GenGrid.InBounds, ThingGrid.ThingsListAt`

[Trace in browser](../Web/chains.html#84.02) · [GenAdj.OccupiedRect](../Web/index.html#lookup=GenAdj.OccupiedRect) · [CellRect.ExpandedBy](../Web/assembly.html#06000302) · [PlaceWorker_NeverAdjacentUnstandable.DrawGhost](../Web/index.html#lookup=PlaceWorker_NeverAdjacentUnstandable.DrawGhost) · [PlaceWorker_NeverAdjacentUnstandable.AllowsPlacing](../Web/index.html#lookup=PlaceWorker_NeverAdjacentUnstandable.AllowsPlacing) · [GenGrid.InBounds](../Web/index.html#lookup=GenGrid.InBounds) · [ThingGrid.ThingsListAt](../Web/index.html#lookup=ThingGrid.ThingsListAt)

[[RW 06 - Construction#06.01|Related investigation 06.01 · Check placement footprints, rotation, terrain and clearance]]

## 84.03

- [x] **Why can an attached monolith piece select the parent and show brackets wider than its base?**

1. The spawned monolith changes progression level, whose XML can provide attachments with relative X/Z offsets and a separate selector size.
2. The level callback destroys previous attachments, replaces unsuitable terrain on the new attachments' north-facing occupied footprints and spawns the new defs at the offset positions with a selection proxy pointing to the parent.
3. Selecting a proxy object redirects selection to the parent. Hit-testing can separately include the parent anywhere in its custom selector rectangle, and the bracket drawer uses that rectangle's center and dimensions. Anomaly MonolithLevels.xml includes a 5 by 3 example with attachments offset two cells left and right.

**Exceptions and recovery**  A level without an attachment list leaves none after cleanup. The selector uses the monolith def's size when the level has no size override. The individual objects remain distinct grid occupants.

**Evidence**  `Building_VoidMonolith.SetLevel, Building_VoidMonolith.UpdateAttachments, Building_VoidMonolith.get_CustomRectForSelector, GenAdj.OccupiedRect, CompSelectProxy.PostExposeData, Selector.SelectInternal, GenUI.ThingsUnderMouse, SelectionDrawer.DrawSelectionBracketFor`

[Trace in browser](../Web/chains.html#84.03) · [Building_VoidMonolith.SetLevel](../Web/index.html#lookup=Building_VoidMonolith.SetLevel) · [Building_VoidMonolith.UpdateAttachments](../Web/index.html#lookup=Building_VoidMonolith.UpdateAttachments) · [Building_VoidMonolith.get_CustomRectForSelector](../Web/index.html#lookup=Building_VoidMonolith.get_CustomRectForSelector) · [GenAdj.OccupiedRect](../Web/index.html#lookup=GenAdj.OccupiedRect) · [CompSelectProxy.PostExposeData](../Web/index.html#lookup=CompSelectProxy.PostExposeData) · [Selector.SelectInternal](../Web/index.html#lookup=Selector.SelectInternal) · [GenUI.ThingsUnderMouse](../Web/index.html#lookup=GenUI.ThingsUnderMouse) · [SelectionDrawer.DrawSelectionBracketFor](../Web/index.html#lookup=SelectionDrawer.DrawSelectionBracketFor)

[[RW 36 - Controls and feedback#36.01|Related investigation 36.01 · Trace selection hit tests, drag order and overlapping targets]]

## 84.04

- [x] **Why does a royal shuttle preview reject a clear footprint when its doorway cell is blocked?**

1. Selecting the shuttle permit starts local targeting. The ghost uses the shuttle's default placement rotation and places a separate mark at its interaction cell.
2. Validation walks every cell in the rotated occupied rectangle, then applies the same cell report helper to the interaction cell computed from the shuttle def and rotation.
3. The preview changes color with the result. In the accepted player path the cell becomes the transport ship's arrival target, and the permit is charged if the caller remains spawned.

**Exceptions and recovery**  Out-of-bounds, fogged, unwalkable, unaffordable and natural or thick-roof cells reject. Buildings block except for conduits under the building rule. Trees, skyfallers and active transporters also block. An ordinary thin artificial roof is not rejected by that roof predicate.

**Evidence**  `RoyalTitlePermitWorker_CallShuttle.BeginCallShuttle, RoyalTitlePermitWorker_CallShuttle.DrawShuttleGhost, RoyalTitlePermitWorker_CallShuttle.ValidateTarget, RoyalTitlePermitWorker_CallShuttle.ShuttleCanLandHere, RoyalTitlePermitWorker_CallShuttle.GetReportFromCell, RoyalTitlePermitWorker_CallShuttle.CallShuttle, ThingUtility.InteractionCellWhenAt, GenAdj.OccupiedRect`

[Trace in browser](../Web/chains.html#84.04) · [RoyalTitlePermitWorker_CallShuttle.BeginCallShuttle](../Web/index.html#lookup=RoyalTitlePermitWorker_CallShuttle.BeginCallShuttle) · [RoyalTitlePermitWorker_CallShuttle.DrawShuttleGhost](../Web/index.html#lookup=RoyalTitlePermitWorker_CallShuttle.DrawShuttleGhost) · [RoyalTitlePermitWorker_CallShuttle.ValidateTarget](../Web/index.html#lookup=RoyalTitlePermitWorker_CallShuttle.ValidateTarget) · [RoyalTitlePermitWorker_CallShuttle.ShuttleCanLandHere](../Web/index.html#lookup=RoyalTitlePermitWorker_CallShuttle.ShuttleCanLandHere) · [RoyalTitlePermitWorker_CallShuttle.GetReportFromCell](../Web/index.html#lookup=RoyalTitlePermitWorker_CallShuttle.GetReportFromCell) · [RoyalTitlePermitWorker_CallShuttle.CallShuttle](../Web/index.html#lookup=RoyalTitlePermitWorker_CallShuttle.CallShuttle) · [ThingUtility.InteractionCellWhenAt](../Web/index.html#lookup=ThingUtility.InteractionCellWhenAt) · [GenAdj.OccupiedRect](../Web/index.html#lookup=GenAdj.OccupiedRect)

[[RW 28 - Royalty#28.04|Related investigation 28.04 · Trace permit points, targeting, cooldown and honor spending]]

## 84.05

- [x] **Does the visible turret gun in a placement ghost use a separate graphic and center?**

1. A turret build preview uses a def with a PlaceWorker_TurretTop, as used by turrets in Core Buildings_Security_Turrets.xml.
2. GhostDrawer places the base graphic at TrueCenter from anchor, rotation and footprint. TrueCenter adds half-cell offsets for even rotated axes with signs set by facing. The worker separately loads the gun graphic and its turretTopDrawSize.
3. The worker places the gun at that same horizontal footprint center on MetaOverlays and draws it with the fixed artwork rotation of minus 90 degrees. It does not need an existing turret with a current aim.

**Exceptions and recovery**  GhostDrawer can suppress place-worker drawing while leaving the base and component previews on. A worker is only invoked when configured on that def.

**Evidence**  `GhostDrawer.DrawGhostThing, PlaceWorker_TurretTop.DrawGhost, GenThing.TrueCenter, Graphic.DrawFromDef, IntVec3.ToVector3ShiftedWithAltitude`

[Trace in browser](../Web/chains.html#84.05) · [GhostDrawer.DrawGhostThing](../Web/index.html#lookup=GhostDrawer.DrawGhostThing) · [PlaceWorker_TurretTop.DrawGhost](../Web/index.html#lookup=PlaceWorker_TurretTop.DrawGhost) · [GenThing.TrueCenter](../Web/index.html#lookup=GenThing.TrueCenter) · [Graphic.DrawFromDef](../Web/index.html#lookup=Graphic.DrawFromDef) · [IntVec3.ToVector3ShiftedWithAltitude](../Web/assembly.html#060003B1)

[[RW 35 - Art and scale#35.03|Related investigation 35.03 · Check sprite pivot, rotation, offsets and directional mirroring]]

## 84.06

- [x] **When does hit-point damage redraw a building's scratches, and what area do they use?**

1. A spawned building with hit points and damage overlays changes health.
2. The setter compares integer overlay counts before and after, using available count minus floor of count times health fraction. Crossing a count threshold dirties the BuildingsDamage mesh at the anchor cell.
3. Regeneration visits grid cells but emits one set per building at its anchor. Scratch bounds begin at the occupied rectangle and may be overridden by damage graphic data, including facing-specific rectangles. Scratch placement and graphic choices use seeds derived from the object's ID.

**Exceptions and recovery**  A hit that leaves overlay count unchanged does not dirty the layer via this health hook. Disabled damage graphic data skips printing, and a degenerate contracted scratch rectangle yields no scratches.

**Evidence**  `Building.set_HitPoints, BuildingsDamageSectionLayerUtility.Notify_BuildingHitPointsChanged, BuildingsDamageSectionLayerUtility.GetDamageOverlaysCount, BuildingsDamageSectionLayerUtility.GetDamageRect, SectionLayer_BuildingsDamage.Regenerate, SectionLayer_BuildingsDamage.PrintDamageVisualsFrom, SectionLayer_BuildingsDamage.PrintScratches`

[Trace in browser](../Web/chains.html#84.06) · [Building.set_HitPoints](../Web/index.html#lookup=Building.set_HitPoints) · [BuildingsDamageSectionLayerUtility.Notify_BuildingHitPointsChanged](../Web/index.html#lookup=BuildingsDamageSectionLayerUtility.Notify_BuildingHitPointsChanged) · [BuildingsDamageSectionLayerUtility.GetDamageOverlaysCount](../Web/index.html#lookup=BuildingsDamageSectionLayerUtility.GetDamageOverlaysCount) · [BuildingsDamageSectionLayerUtility.GetDamageRect](../Web/index.html#lookup=BuildingsDamageSectionLayerUtility.GetDamageRect) · [SectionLayer_BuildingsDamage.Regenerate](../Web/index.html#lookup=SectionLayer_BuildingsDamage.Regenerate) · [SectionLayer_BuildingsDamage.PrintDamageVisualsFrom](../Web/index.html#lookup=SectionLayer_BuildingsDamage.PrintDamageVisualsFrom) · [SectionLayer_BuildingsDamage.PrintScratches](../Web/index.html#lookup=SectionLayer_BuildingsDamage.PrintScratches)

[[RW 35 - Art and scale#35.06|Related investigation 35.06 · Trace terrain seams, wall joins, roofs and overlays]]

## 84.07

- [x] **What happens to smoothing orders when a solid building appears or disappears over their cells?**

1. A building spawns over designated floor cells or despawns with wall-smoothing designations on its footprint.
2. The spawn callback tests whether floor smoothing is allowed beneath it. If the building is both full-fill and impassable, it walks the occupied rectangle and removes every SmoothFloor designation it finds.
3. The despawn callback independently removes SmoothWall designations in the old footprint. By contrast, a normal SmoothWall order adds a wall designation and clears a competing Mine designation on that cell.

**Exceptions and recovery**  A building that passes CanSmoothFloorUnder leaves the floor designations alone via this hook. God mode directly smooths valid surfaces instead of adding the regular designation.

**Evidence**  `Building.SpawnSetup, Building.DeSpawn, GenAdj.OccupiedRect, SmoothSurfaceDesignatorUtility.CanSmoothFloorUnder, SmoothSurfaceDesignatorUtility.Notify_BuildingSpawned, SmoothSurfaceDesignatorUtility.Notify_BuildingDespawned, SmoothSurfaceDesignatorUtility.DesignateSmoothWall, SmoothSurfaceDesignatorUtility.DesignateSmoothFloor`

[Trace in browser](../Web/chains.html#84.07) · [Building.SpawnSetup](../Web/index.html#lookup=Building.SpawnSetup) · [Building.DeSpawn](../Web/index.html#lookup=Building.DeSpawn) · [GenAdj.OccupiedRect](../Web/index.html#lookup=GenAdj.OccupiedRect) · [SmoothSurfaceDesignatorUtility.CanSmoothFloorUnder](../Web/index.html#lookup=SmoothSurfaceDesignatorUtility.CanSmoothFloorUnder) · [SmoothSurfaceDesignatorUtility.Notify_BuildingSpawned](../Web/index.html#lookup=SmoothSurfaceDesignatorUtility.Notify_BuildingSpawned) · [SmoothSurfaceDesignatorUtility.Notify_BuildingDespawned](../Web/index.html#lookup=SmoothSurfaceDesignatorUtility.Notify_BuildingDespawned) · [SmoothSurfaceDesignatorUtility.DesignateSmoothWall](../Web/index.html#lookup=SmoothSurfaceDesignatorUtility.DesignateSmoothWall) · [SmoothSurfaceDesignatorUtility.DesignateSmoothFloor](../Web/index.html#lookup=SmoothSurfaceDesignatorUtility.DesignateSmoothFloor)

[[RW 06 - Construction#06.02|Related investigation 06.02 · Test interactions with trees, roofs, loose items and existing walls]]

## 84.08

- [x] **How does fog collect a soft edge on the visible side of one map cell?**

1. Fog regeneration obtains a per-section mesh. On first build the shared geometry helper clips its 17 by 17 cell rectangle to the map and adds nine vertices and eight triangles for each included cell.
2. For a fogged cell all nine vertices are opaque. For an unfogged cell neighboring cardinal fog marks three vertices along the corresponding edge and neighboring diagonal fog marks the corresponding corner. Lookup indexes are flattened across X and Z.
3. The layer writes an alpha of 255 or 0 per vertex. A clear cell can therefore carry opaque boundary vertices even though the cell's own fog bit is clear.

**Exceptions and recovery**  Out-of-map neighbor probes are skipped by coordinate comparisons. When no vertex in the section is marked the mesh is disabled, and later regeneration reuses its geometry if present.

**Evidence**  `SectionLayer_FogOfWar.Regenerate, SectionLayerGeometryMaker_Solid.MakeBaseGeometry, CellRect.ClipInsideMap, CellIndices.CellToIndex, CellIndicesUtility.CellToIndex`

[Trace in browser](../Web/chains.html#84.08) · [SectionLayer_FogOfWar.Regenerate](../Web/index.html#lookup=SectionLayer_FogOfWar.Regenerate) · [SectionLayerGeometryMaker_Solid.MakeBaseGeometry](../Web/index.html#lookup=SectionLayerGeometryMaker_Solid.MakeBaseGeometry) · [CellRect.ClipInsideMap](../Web/assembly.html#060002E8) · [CellIndices.CellToIndex](../Web/assembly.html#06003513) · [CellIndicesUtility.CellToIndex](../Web/index.html#lookup=CellIndicesUtility.CellToIndex)

[[RW 35 - Art and scale#35.06|Related investigation 35.06 · Trace terrain seams, wall joins, roofs and overlays]]

## 84.09

- [x] **Why can a visual targeting line end away from the target's cell center?**

1. An ability with the connecting-fleck effect and a configured fleck def applies to a LocalTargetInfo.
2. The source is the user's DrawPos. CenterVector3 takes a spawned target's DrawPos, a held target's holder-root cell shifted to center, or a plain target cell shifted to center. The target's Cell property separately reports the held integer location.
3. The fleck helper places the line at the endpoint midpoint, scales its length by horizontal separation and rotates it using the horizontal displacement. A moving spawned target can have a draw position within or between its grid cells.

**Exceptions and recovery**  An unspawned thing with no spawned parent uses its own saved position shifted to center. An invalid bare target gives the zero vector through CenterVector3. The effect hook does not create a line when its fleck def is null.

**Evidence**  `CompAbilityEffect_ConnectingFleckLine.Apply, LocalTargetInfo.get_CenterVector3, LocalTargetInfo.get_Cell, Thing.get_PositionHeld, IntVec3.ToVector3Shifted, FleckMaker.ConnectingLine`

[Trace in browser](../Web/chains.html#84.09) · [CompAbilityEffect_ConnectingFleckLine.Apply](../Web/index.html#lookup=CompAbilityEffect_ConnectingFleckLine.Apply) · [LocalTargetInfo.get_CenterVector3](../Web/assembly.html#060035B8) · [LocalTargetInfo.get_Cell](../Web/assembly.html#060035B7) · [Thing.get_PositionHeld](../Web/index.html#lookup=Thing.get_PositionHeld) · [IntVec3.ToVector3Shifted](../Web/assembly.html#060003B0) · [FleckMaker.ConnectingLine](../Web/index.html#lookup=FleckMaker.ConnectingLine)

[[RW 35 - Art and scale#35.05|Related investigation 35.05 · Compare walking, aiming, sleeping, carrying and job poses]]

