# Art and scale

<!-- chains start -->
**Follow the simulation**

- [[RW 78 - Genetics and appearance#78.12|78.12 · Does accepting a haircut or tattoo commit it immediately, and why can the hair color lag behind?]]
- [[RW 78 - Genetics and appearance#78.13|78.13 · How does an apparel color picked in the styling dialog become actual dyed clothing?]]
- [[RW 84 - Footprints and visual placement#84.05|84.05 · Does the visible turret gun in a placement ghost use a separate graphic and center?]]
- [[RW 84 - Footprints and visual placement#84.06|84.06 · When does hit-point damage redraw a building's scratches, and what area do they use?]]
- [[RW 84 - Footprints and visual placement#84.08|84.08 · How does fog collect a soft edge on the visible side of one map cell?]]
- [[RW 84 - Footprints and visual placement#84.09|84.09 · Why can a visual targeting line end away from the target's cell center?]]
- [[RW 87 - Rendering and feedback#87.01|87.01 · When does a hidden pawn render node suppress its whole subtree?]]
- [[RW 87 - Rendering and feedback#87.02|87.02 · Does a moving pawn reopen the draw-request list on every frame?]]
- [[RW 87 - Rendering and feedback#87.03|87.03 · How can a pawn sprite inherit its parent offset while ignoring parent rotation?]]
- [[RW 87 - Rendering and feedback#87.04|87.04 · How are body-type apparel textures chosen, and why do packs use a different path?]]
- [[RW 87 - Rendering and feedback#87.05|87.05 · Which wound graphics are allowed to show above clothing?]]
- [[RW 87 - Rendering and feedback#87.06|87.06 · How do damage tint, invisibility and statue colors affect a pawn material?]]
- [[RW 87 - Rendering and feedback#87.08|87.08 · Which flecks continue aging while simulation ticks are paused?]]
- [[RW 87 - Rendering and feedback#87.09|87.09 · Does a thrown visual fleck disappear when it hits a wall?]]
- [[RW 87 - Rendering and feedback#87.10|87.10 · Can a culled pawn in the larger shadow rectangle still enter the shadow-only draw branch?]]
- [[RW 93 - Designations and item indexing#93.09|93.09 · When can a valid source sprite be packed into an atlas at half or quarter resolution?]]
- [[RW 94 - Quest selection and fallback#94.07|94.07 · How are ideology hair, beard and tattoo choices seeded, and what happens when all styles are filtered out?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 48 - Interface and history#48.03|48.03 · How does the portrait cache handle scale, animation and short absences?]]
- [[RW new 48 - Interface and history#48.05|48.05 · How does camera shake combine frame time, game time and pause state?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - atlas|Related chapter]] · 6 of 8 resolved

## 35.01

- [x] **Reconcile source dimensions, draw size and cell footprint**

Texture dimensions are sampled in pixels. Graphic drawSize controls the mesh in map units, while GenAdj.OccupiedRect computes the rotation-dependent placement footprint from the definition's size.

The electric stove occupies 3 × 1 cells, with a 3.5 × 1.5 draw size and a 224 × 96 north texture. The simple research bench occupies 3 × 2 cells, with a 5 × 4 draw size and a 320 × 256 north texture. East rotates the footprint and uses its own texture dimensions, 96 × 224 and 256 × 320 respectively. These are texture canvas sizes and mesh extents. Transparent areas can make the visible silhouette narrower.

**Sources**  
Verse.Graphic_Multi.Init, Verse.GenAdj.OccupiedRect and RimWorld texture sizes.csv  
Buildings_Production.xml (ElectricStove, SimpleResearchBench) / RimWorld texture sizes.csv / Graphic_Multi.Init / GenAdj.OccupiedRect

**Resolved** · Traced

## 35.02

- [x] **Measure perspective, zoom thresholds and camera clipping**

The map camera is orthographic. Its clip planes are 0.5 and 65.5 units. Zoom bands compare size to configured minimum +1 and to 23%, 70% and 95% of maximum.

Exactly 23 percent of maximum size bypasses Close and enters Middle if the closest threshold no longer applies. Exactly 70 and 95 percent similarly enter the next bands. Camera depth clipping uses the planes configured in Awake.

**Sources**  
Verse.CameraDriver.Awake / ApplyPositionToGameObject / CurrentZoom / InViewOf  
CameraDriver.CurrentZoom / Awake / ApplyPositionToGameObject

**Resolved** · Traced

## 35.03

- [x] **Check sprite pivot, rotation, offsets and directional mirroring**

Multi-directional graphics load _north, _east, _south and _west. An absent east or west can reuse the other direction, setting a flip flag only if the graphic permits flipping.

With no north texture and a south texture present, the north slot reuses south and sets an extra 180-degree rotation offset. If only west exists, north falls back to west with 90 degrees. Missing east can flip west only when data allows it. DrawOffsetForRot uses per-direction overrides, falling back to drawOffset. The static mesh center is TrueCenter plus that directional offset. MeshAt swaps the two draw dimensions for a horizontal facing when the graphic is not physically rotated. It selects flipped UVs for an east or west fallback flag. These decisions leave the occupied rectangle independent.

**Sources**  
Verse.Graphic_Multi.Init / EastFlipped / WestFlipped  
Graphic_Multi.Init / EastFlipped / WestFlipped / GraphicData.DrawOffsetForRot / Graphic.Print / Graphic.MeshAt

**Resolved** · Traced

## 35.04

- [x] **Trace pawn render trees, apparel, hair, wounds and equipment layers**

Render trees discover dynamic node types, maintain ancestor links, and let node workers and subworkers prepare and alter a node's final draw request.

Pawn draw parameters carry rotation, tint, life stage offset, posture and carried object into the node tree. Cached output bypasses ParallelPreDraw on that frame. Portrait generation instead supplies separate flags and may override apparel or hair colors. The humanlike Body subtree specifies the Ideology-only body tattoo at layer 2, wounds before apparel at 8, apparel root at 20 and wounds over apparel at 30. Hair uses layer 62 and a Hair skip flag. ParallelPreDraw regenerates requests when parameters or a node request recaching and Draw later runs the request's own worker. Dynamic apparel nodes use the parent node’s base layer plus an incrementing offset for that parent. Overhead and EyeCover default to the head route. A resolved parentTagDef pointing to the body or head apparel parent can override that default. A shell without custom draw data can use north-facing layer 88. Explicit skip flags take precedence. Otherwise UpperHead suppresses hair, while FullHead also suppresses beard and eyes before exceptions. Weapons use a separate aiming transform.

**Sources**  
Verse.PawnRenderTree.InitializeDynamicNodeTypes / InitializeAncestors / Draw and PawnRenderTreeDef XML  
PawnRenderer.GetDrawParms / RenderCache / PawnRenderTree.Draw / Core/Defs/PawnRenderTreeDefs/PawnRenderTreeDefs.xml / PawnRenderTree.ParallelPreDraw / Draw, DynamicPawnRenderNodeSetup_Apparel.GetDynamicNodes, PawnRenderTree.AdjustParms, PawnRenderUtility.DrawEquipmentAiming

**Resolved** · Traced

## 35.05

- [x] **Compare walking, aiming, sleeping, carrying and job poses**

The pawn renderer builds draw parameters from posture with bed-dependent state and invisibility alpha. Tree workers handle the transforms of individual nodes.

The root matrix combines the chosen root location, life stage body draw offset and yaw. Bed, crawling, swimming and carried object are flags or fields passed through to the render tree, allowing individual node workers to alter the final pose. Standing uses angle zero and the pawn's facing. Humanlike bed poses turn the body opposite the bed rotation and optionally hide it via bed_showSleeperBody. A carried pawn instead uses 290 or 70 degrees relative to the holder's own body angle, depending on holder orientation. Carrying an item, crawling, swimming or having a live animation blocks the humanlike zoom cache path. The walking root interpolates between current and next cell centers by MovePercentage. Below a tick multiplier of five the smoothing factor is 0.09 × real frame seconds × 60 × multiplier. For frames longer than 0.05 seconds that factor is capped at one. Faster simulation resets to the root. Jitter, lean, job and flight offsets are added separately. Aiming strictly between 200 and 340 degrees flips the mesh and subtracts 180 degrees and the weapon offset after the initial 90-degree subtraction. Sleeping uses laying facing, while a carried pawn’s angle includes the carrier’s angle plus 290 or 70 degrees.

**Sources**  
Verse.PawnRenderer.GetDrawParms and Verse.PawnRenderTree.Draw  
PawnRenderer.GetDrawParms / PawnRenderTree.Draw / PawnRenderer.GetBodyPos / BodyAngle / GetDrawParms, PawnTweener.TweenedPosRoot, PawnTweener.PreDrawPosCalculation, Pawn_DrawTracker.DrawPos, PawnRenderer.BodyAngle, PawnRenderUtility.DrawEquipmentAiming

**Resolved** · Traced

## 35.06

- [x] **Trace terrain seams, wall joins, roofs and overlays**

Terrain mesh regeneration reads the terrain, pollution, snow and sand grids. The independent thing layer reads visible objects from the thing grid and filters fog and surface cover.

Despawn of a linker flags the Things mesh dirty and requests adjacent-cell rebuilds. Terrain overlays have their own regeneration inputs, so a thing layer rebuild cannot substitute for changes in snow, pollution or sand. A terrain edit marks the terrain mesh including adjacent cells. Changing a roof dirties the roof mesh and glow cell and notifies the district and map listeners. The standard linked graphic checks four cardinal neighbors, using overlapping link flags to select the atlas submaterial. At the edge it consults MapEdge. With Odyssey, opposite sides of a substructure boundary do not link even when the wall flags match.

**Sources**  
Verse.SectionLayer_Terrain.Regenerate and Verse.SectionLayer_Things.Regenerate  
Thing.DeSpawn / SectionLayer_Terrain.Regenerate / SectionLayer_Things.Regenerate, TerrainGrid.DoTerrainChangedEffects, RoofGrid.SetRoof, Graphic_Linked.LinkedDrawMatFrom, Graphic_Linked.ShouldLinkWith

**Resolved** · Traced

## 35.07

- [ ] **Measure shadows, lighting, weather, particles and damage feedback**

Glowers register affected cells with the glow grid. Weather drawing is called before camera culling, while the dynamic draw manager can draw pawn shadows separately.

Dynamic shadows can follow a separate path from the body mesh, while the pawn damage flash influences tint through draw parameters. Glower lifetime updates the light grid and does not require the same damage-flash path. The map update draws static mesh, dynamic things, game conditions and map-edge clips, then designations, overlays, temporary things and flecks. CameraDriver.OnPreCull separately renders weather only with a current map in map mode and no pending long event. The offscreen branch in DynamicDrawManager.CullJob.Execute computes shouldDrawShadow on a local struct without writing it back to the array. The visible branch does write back. The offscreen calculation alone therefore cannot enable shadow-only drawing here. Damage flash contributes the pawn render tint and invisibility alpha. Glower light instead registers in the glow grid.

**Sources**  
Verse.GlowGrid.RegisterGlower, Verse.CameraDriver.OnPreCull and Verse.DynamicDrawManager.DrawDynamicThings  
DynamicDrawManager.DrawDynamicThings / PawnRenderer.GetDrawParms / GlowGrid.RegisterGlower, Map.MapUpdate, DynamicDrawManager.DrawDynamicThings, CameraDriver.OnPreCull, PawnRenderer.GetDrawParms, GlowGrid.RegisterGlower

**Still open**  
Visual timing or costs would require measured frames and remain unverified.

## 35.08

- [ ] **Check asset loading, atlases, caching and missing graphics**

Play-data initialization clears the graphic cache and bakes static atlases after definitions resolve. Multi-directional graphics use fallback textures or report missing assets; they can insert materials into static atlases.

If all four directional textures and the unsuffixed graphic are missing, Init logs an error, assigns BadMat to every directional material slot and returns before mask resolution. A partial directional set uses fallback textures and continues.

**Sources**  
Verse.PlayDataLoader.DoPlayLoad, Verse.Graphic_Multi.Init / TryInsertIntoAtlas and Verse.GlobalTextureAtlasManager.BakeStaticAtlases  
Graphic_Multi.Init / TryInsertIntoAtlas / PlayDataLoader.DoPlayLoad

**Still open**  
Quantify memory, cache residency and restart timings.

