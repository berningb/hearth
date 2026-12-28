# Rendering and feedback

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 87 - Rendering and feedback#87.01|87.01 · When does a hidden pawn render node suppress its whole subtree?]]
- [[RW 87 - Rendering and feedback#87.02|87.02 · Does a moving pawn reopen the draw-request list on every frame?]]
- [[RW 87 - Rendering and feedback#87.03|87.03 · How can a pawn sprite inherit its parent offset while ignoring parent rotation?]]
- [[RW 87 - Rendering and feedback#87.04|87.04 · How are body-type apparel textures chosen, and why do packs use a different path?]]
- [[RW 87 - Rendering and feedback#87.05|87.05 · Which wound graphics are allowed to show above clothing?]]
- [[RW 87 - Rendering and feedback#87.06|87.06 · How do damage tint, invisibility and statue colors affect a pawn material?]]
- [[RW 87 - Rendering and feedback#87.07|87.07 · How do simultaneous forbidden, unpowered and burning-wick icons combine?]]
- [[RW 87 - Rendering and feedback#87.08|87.08 · Which flecks continue aging while simulation ticks are paused?]]
- [[RW 87 - Rendering and feedback#87.09|87.09 · Does a thrown visual fleck disappear when it hits a wall?]]
- [[RW 87 - Rendering and feedback#87.10|87.10 · Can a culled pawn in the larger shadow rectangle still enter the shadow-only draw branch?]]

## 87.01

- [x] **When does a hidden pawn render node suppress its whole subtree?**

1. A pawn's render tree rebuilds draw requests and starts traversal at its root node.
2. A node's main worker can reject drawing. Each subworker can veto the node too. If accepted, the main worker attempts to append a request using a mesh and finalized material.
3. A graphic-bearing node descends to its children only if its worker appended a request. Each child is checked by its worker before recursion. Missing material can thus suppress an entire branch rather than merely leaving an isolated blank sprite.

**Exceptions and recovery**  A structural node with useGraphic false may still descend without adding its own draw. Overlay workers can intentionally add a mesh request without a material to run their PostDraw path.

**Evidence**  `PawnRenderTree.ParallelPreDraw, PawnRenderNode.AppendRequests, PawnRenderNodeWorker.CanDrawNow, PawnRenderSubWorker.CanDrawNowSub, PawnRenderNodeWorker.AppendDrawRequests, PawnRenderNodeWorker_Overlay.AppendDrawRequests`

[Trace in browser](../Web/chains.html#87.01) · [PawnRenderTree.ParallelPreDraw](../Web/index.html#lookup=PawnRenderTree.ParallelPreDraw) · [PawnRenderNode.AppendRequests](../Web/index.html#lookup=PawnRenderNode.AppendRequests) · [PawnRenderNodeWorker.CanDrawNow](../Web/index.html#lookup=PawnRenderNodeWorker.CanDrawNow) · [PawnRenderSubWorker.CanDrawNowSub](../Web/index.html#lookup=PawnRenderSubWorker.CanDrawNowSub) · [PawnRenderNodeWorker.AppendDrawRequests](../Web/index.html#lookup=PawnRenderNodeWorker.AppendDrawRequests) · [PawnRenderNodeWorker_Overlay.AppendDrawRequests](../Web/index.html#lookup=PawnRenderNodeWorker_Overlay.AppendDrawRequests)

[[RW 35 - Art and scale#35.04|Related investigation 35.04 · Trace pawn render trees, apparel, hair, wounds and equipment layers]]

## 87.02

- [x] **Does a moving pawn reopen the draw-request list on every frame?**

1. The live render tree is resolved and receives current draw parameters before drawing.
2. ShouldRecache compares fields such as facing, apparel-related flags, bed, carried thing, posture and statue color. Matrix and tint changes alone do not trigger it. A node request can independently invalidate the list.
3. On an invalidation the tree clears the node requests and rebuilds the list. Either way it attempts matrices for the retained requests and rechecks material on nodes with more than one graphic.

**Exceptions and recovery**  An animation graphic state can select an alternative material without a list rebuild. Portrait requests suppress animation-state selection. If matrix recovery fails for a node, pre-draw logs and breaks the loop.

**Evidence**  `PawnDrawParms.ShouldRecache, PawnRenderNode.get_RecacheRequested, PawnRenderNode.get_CheckMaterialEveryDrawRequest, PawnRenderTree.ParallelPreDraw, PawnRenderTree.TryGetMatrix, PawnRenderNodeWorker.GetGraphicState, PawnRenderNode.GraphicForState`

[Trace in browser](../Web/chains.html#87.02) · [PawnDrawParms.ShouldRecache](../Web/assembly.html#06001BA4) · [PawnRenderNode.get_RecacheRequested](../Web/index.html#lookup=PawnRenderNode.get_RecacheRequested) · [PawnRenderNode.get_CheckMaterialEveryDrawRequest](../Web/index.html#lookup=PawnRenderNode.get_CheckMaterialEveryDrawRequest) · [PawnRenderTree.ParallelPreDraw](../Web/index.html#lookup=PawnRenderTree.ParallelPreDraw) · [PawnRenderTree.TryGetMatrix](../Web/index.html#lookup=PawnRenderTree.TryGetMatrix) · [PawnRenderNodeWorker.GetGraphicState](../Web/index.html#lookup=PawnRenderNodeWorker.GetGraphicState) · [PawnRenderNode.GraphicForState](../Web/index.html#lookup=PawnRenderNode.GraphicForState)

[[RW 35 - Art and scale#35.04|Related investigation 35.04 · Trace pawn render trees, apparel, hair, wounds and equipment layers]]

## 87.03

- [x] **How can a pawn sprite inherit its parent offset while ignoring parent rotation?**

1. The renderer prepares a root transform, and the tree looks up the ancestor chain for a node.
2. Each worker and its subworkers produce offset, pivot, rotation and scale. The tree multiplies each ancestor's offset and pivot, then allowed rotation, scale and inverse pivot translation.
3. With rotateIndependently, only the final node's rotation on that ancestor chain is applied. Parent offsets and scales still contribute. The tree then adds the final node's altitude based on its layer.

**Exceptions and recovery**  The root transform already contains the pawn orientation supplied by the renderer. Independent rotation skips ancestor node rotations after that transform. The layer-to-altitude conversion clamps layer values to minus 10 through 100.

**Evidence**  `PawnRenderer.GetDrawParms, PawnRenderTree.TryGetMatrix, PawnRenderTree.ComputeMatrix, PawnRenderNode.GetTransform, PawnRenderNodeWorker.AltitudeFor, PawnRenderUtility.AltitudeForLayer`

[Trace in browser](../Web/chains.html#87.03) · [PawnRenderer.GetDrawParms](../Web/index.html#lookup=PawnRenderer.GetDrawParms) · [PawnRenderTree.TryGetMatrix](../Web/index.html#lookup=PawnRenderTree.TryGetMatrix) · [PawnRenderTree.ComputeMatrix](../Web/index.html#lookup=PawnRenderTree.ComputeMatrix) · [PawnRenderNode.GetTransform](../Web/index.html#lookup=PawnRenderNode.GetTransform) · [PawnRenderNodeWorker.AltitudeFor](../Web/index.html#lookup=PawnRenderNodeWorker.AltitudeFor) · [PawnRenderUtility.AltitudeForLayer](../Web/index.html#lookup=PawnRenderUtility.AltitudeForLayer)

[[RW 35 - Art and scale#35.05|Related investigation 35.05 · Compare walking, aiming, sleeping, carrying and job poses]]

## 87.04

- [x] **How are body-type apparel textures chosen, and why do packs use a different path?**

1. The apparel render path requests the item's worn graphic for the pawn's body type and statue state.
2. Most body apparel appends the body type def name to its base path. Overhead, EyeCover, items rendered as packs and standard placeholder paths skip that suffix.
3. The selected path becomes a directional Graphic_Multi, tinted with the apparel's draw color. A style shader can take precedence over worn-mask CutoutComplex. Pack offsets and scales may separately come from belt data keyed by facing and body type.

**Exceptions and recovery**  An undefined body type falls back to Male with an error. An empty worn graphic path prevents the ordinary apparel record. Statue requests use Cutout without the style or worn mask shader override.

**Evidence**  `DynamicPawnRenderNodeSetup_Apparel.ProcessApparel, PawnRenderNode_Apparel.GraphicsFor, ApparelGraphicRecordGetter.TryGetGraphicApparel, PawnRenderNodeWorker_Apparel_Body.OffsetFor, PawnRenderNodeWorker_Apparel_Body.ScaleFor`

[Trace in browser](../Web/chains.html#87.04) · [DynamicPawnRenderNodeSetup_Apparel.ProcessApparel](../Web/index.html#lookup=DynamicPawnRenderNodeSetup_Apparel.ProcessApparel) · [PawnRenderNode_Apparel.GraphicsFor](../Web/index.html#lookup=PawnRenderNode_Apparel.GraphicsFor) · [ApparelGraphicRecordGetter.TryGetGraphicApparel](../Web/index.html#lookup=ApparelGraphicRecordGetter.TryGetGraphicApparel) · [PawnRenderNodeWorker_Apparel_Body.OffsetFor](../Web/index.html#lookup=PawnRenderNodeWorker_Apparel_Body.OffsetFor) · [PawnRenderNodeWorker_Apparel_Body.ScaleFor](../Web/index.html#lookup=PawnRenderNodeWorker_Apparel_Body.ScaleFor)

[[RW 35 - Art and scale#35.04|Related investigation 35.04 · Trace pawn render trees, apparel, hair, wounds and equipment layers]]

## 87.05

- [x] **Which wound graphics are allowed to show above clothing?**

1. The humanlike render tree XML defines body wound overlays at base layers 8 and 30, with the latter marked over-apparel.
2. The wound drawer assembles cached calls keyed by body mesh, facing and overlay layer. It considers only visible displayWound hediffs with parts, filters applicable anchors, and chooses a flesh-type graphic.
3. The two overlay node workers render their respective subsets in PostDraw. RenderPawnOverlay filters calls by their displayOverApparel flag against the node's setting. That means the two nodes do not necessarily draw the same wound.

**Exceptions and recovery**  An apparel item configured to block added-part wound graphics can discard a covered added part. Desiccated pawns skip the wound overlay worker. A graphic that disallows permanent wounds can omit a permanent injury.

**Evidence**  `PawnRenderNodeWorker_OverlayWounds.CanDrawNow, PawnRenderNodeWorker_Overlay.AppendDrawRequests, PawnRenderNodeWorker_Overlay.PostDraw, PawnWoundDrawer.WriteCache, PawnOverlayDrawer.RenderPawnOverlay, PawnRenderTree.Draw`

[Trace in browser](../Web/chains.html#87.05) · [PawnRenderNodeWorker_OverlayWounds.CanDrawNow](../Web/index.html#lookup=PawnRenderNodeWorker_OverlayWounds.CanDrawNow) · [PawnRenderNodeWorker_Overlay.AppendDrawRequests](../Web/index.html#lookup=PawnRenderNodeWorker_Overlay.AppendDrawRequests) · [PawnRenderNodeWorker_Overlay.PostDraw](../Web/index.html#lookup=PawnRenderNodeWorker_Overlay.PostDraw) · [PawnWoundDrawer.WriteCache](../Web/index.html#lookup=PawnWoundDrawer.WriteCache) · [PawnOverlayDrawer.RenderPawnOverlay](../Web/index.html#lookup=PawnOverlayDrawer.RenderPawnOverlay) · [PawnRenderTree.Draw](../Web/index.html#lookup=PawnRenderTree.Draw)

[[RW 35 - Art and scale#35.04|Related investigation 35.04 · Trace pawn render trees, apparel, hair, wounds and equipment layers]]

## 87.06

- [x] **How do damage tint, invisibility and statue colors affect a pawn material?**

1. PawnRenderer constructs a tint from the damage flasher color and the invisibility alpha, and flags psychological invisibility separately.
2. For a nonportrait invisible node the worker asks InvisibilityMatPool for a cached replacement per original material. The replacement uses the Invisible shader, distortion texture and its own tint, separate from the per-draw pawn tint.
3. The draw property block applies pawn tint times material color, except statue rendering supplies statue color. CutoutWithOverlay also receives faction allegiance color only if a faction and mask are present.

**Exceptions and recovery**  A portrait avoids substitution of the Invisible material in this worker. The invisible tint alpha is a separate calculation. Each draw clears the node's property block after submission.

**Evidence**  `PawnRenderer.GetDrawParms, PawnRenderer.PawnNeedsHediffMaterial, InvisibilityUtility.GetAlpha, PawnRenderNodeWorker.GetMaterial, InvisibilityMatPool.GetInvisibleMat, PawnRenderNodeWorker.GetMaterialPropertyBlock, PawnRenderTree.Draw`

[Trace in browser](../Web/chains.html#87.06) · [PawnRenderer.GetDrawParms](../Web/index.html#lookup=PawnRenderer.GetDrawParms) · [PawnRenderer.PawnNeedsHediffMaterial](../Web/index.html#lookup=PawnRenderer.PawnNeedsHediffMaterial) · [InvisibilityUtility.GetAlpha](../Web/index.html#lookup=InvisibilityUtility.GetAlpha) · [PawnRenderNodeWorker.GetMaterial](../Web/index.html#lookup=PawnRenderNodeWorker.GetMaterial) · [InvisibilityMatPool.GetInvisibleMat](../Web/index.html#lookup=InvisibilityMatPool.GetInvisibleMat) · [PawnRenderNodeWorker.GetMaterialPropertyBlock](../Web/index.html#lookup=PawnRenderNodeWorker.GetMaterialPropertyBlock) · [PawnRenderTree.Draw](../Web/index.html#lookup=PawnRenderTree.Draw)

[[RW 35 - Art and scale#35.07|Related investigation 35.07 · Measure shadows, lighting, weather, particles and damage feedback]]

## 87.07

- [x] **How do simultaneous forbidden, unpowered and burning-wick icons combine?**

1. A spawned thing has overlay handles enabled by one or more producers. Each handle has an ID and one or more icon bits.
2. The per-thing handle recomputes its combined mask when dirty. Each draw collects nonfogged handled things, ORs their masks with direct requests and draws each accumulated thing.
3. A burning wick replaces the block that normally renders no-power, power-off, broken-down and out-of-fuel icons. Independently handled forbidden and question-mark icons can still draw. The active map calls the overlay pass before temporary things and flecks.

**Exceptions and recovery**  A gravship cutscene suppresses the overlay pass. Thing despawn disposes and removes its handle. The accumulated per-frame overlay requests are cleared even when drawing throws.

**Evidence**  `ThingOverlaysHandle.Enable, ThingOverlaysHandle.Disable, ThingOverlaysHandle.get_OverlayTypes, OverlayDrawer.DrawOverlay, OverlayDrawer.DrawAllOverlays, OverlayDrawer.DisposeHandle, Thing.DeSpawn, Map.MapUpdate`

[Trace in browser](../Web/chains.html#87.07) · [ThingOverlaysHandle.Enable](../Web/index.html#lookup=ThingOverlaysHandle.Enable) · [ThingOverlaysHandle.Disable](../Web/index.html#lookup=ThingOverlaysHandle.Disable) · [ThingOverlaysHandle.get_OverlayTypes](../Web/index.html#lookup=ThingOverlaysHandle.get_OverlayTypes) · [OverlayDrawer.DrawOverlay](../Web/index.html#lookup=OverlayDrawer.DrawOverlay) · [OverlayDrawer.DrawAllOverlays](../Web/index.html#lookup=OverlayDrawer.DrawAllOverlays) · [OverlayDrawer.DisposeHandle](../Web/index.html#lookup=OverlayDrawer.DisposeHandle) · [Thing.DeSpawn](../Web/index.html#lookup=Thing.DeSpawn) · [Map.MapUpdate](../Web/index.html#lookup=Map.MapUpdate)

[[RW 36 - Controls and feedback#36.05|Related investigation 36.05 · Check overlays, inspect panes, tooltips and resource counts]]

## 87.08

- [x] **Which flecks continue aging while simulation ticks are paused?**

1. Fleck creation looks up a handler by the def's declared system class. The fleck system places state in its real-time or game-time list according to the realTime flag.
2. Map update advances real-time items by frame delta seconds. Map post-tick advances the game-time list by 1/60 second per tick. The receiving item's life is fade-in plus solid time plus fade-out.
3. Core Fleck_Meta.xml makes FeedbackGoto inherit realTime, 0.25 seconds solid and 0.15 seconds fade-out. A game-time fleck does not advance without simulation ticks. The manager batches draw requests and flushes even if a system draw throws.

**Exceptions and recovery**  FleckStatic tests age against lifespan before adding the interval. An update can cross the lifespan boundary and leave the item for the next update to remove. The fleck manager does not serialize individual flecks.

**Evidence**  `Map.MapUpdate, Map.MapPostTick, FleckManager.CreateFleck, FleckManager.FleckManagerUpdate, FleckManager.FleckManagerTick, FleckManager.FleckManagerDraw, FleckManager.ExposeData, FleckSystemBase`1.CreateFleck, FleckSystemBase`1.Update, FleckSystemBase`1.Tick, FleckStatic.TimeInterval, FleckStatic.get_Lifespan`

[Trace in browser](../Web/chains.html#87.08) · [Map.MapUpdate](../Web/index.html#lookup=Map.MapUpdate) · [Map.MapPostTick](../Web/index.html#lookup=Map.MapPostTick) · [FleckManager.CreateFleck](../Web/index.html#lookup=FleckManager.CreateFleck) · [FleckManager.FleckManagerUpdate](../Web/index.html#lookup=FleckManager.FleckManagerUpdate) · [FleckManager.FleckManagerTick](../Web/index.html#lookup=FleckManager.FleckManagerTick) · [FleckManager.FleckManagerDraw](../Web/index.html#lookup=FleckManager.FleckManagerDraw) · [FleckManager.ExposeData](../Web/index.html#lookup=FleckManager.ExposeData) · [FleckSystemBase`1.CreateFleck](../Web/index.html#lookup=FleckSystemBase%601.CreateFleck) · [FleckSystemBase`1.Update](../Web/index.html#lookup=FleckSystemBase%601.Update) · [FleckSystemBase`1.Tick](../Web/index.html#lookup=FleckSystemBase%601.Tick) · [FleckStatic.TimeInterval](../Web/assembly.html#060011FA) · [FleckStatic.get_Lifespan](../Web/assembly.html#060011F4)

[[RW 35 - Art and scale#35.07|Related investigation 35.07 · Measure shadows, lighting, weather, particles and damage feedback]]

## 87.09

- [x] **Does a thrown visual fleck disappear when it hits a wall?**

1. A thrown fleck is still alive and has remaining air time or skid velocity.
2. The interval advances its base age, updates rotation and velocity, then calculates the next position from its movement and any attachment or orbit. Cell checks happen when the proposed position enters a different integer cell.
3. If collide is enabled and the destination cell is filled, WallHit zeros air time, speed and rotation rate and the interval returns without committing the new position. The fleck stays at the old position and continues aging.

**Exceptions and recovery**  Leaving map bounds requests removal immediately. A normal air-time expiry can emit a land sound during integration. That sound is separate from WallHit, which just stops motion.

**Evidence**  `FleckThrown.Setup, FleckThrown.TimeInterval, FleckThrown.NextPosition, FleckThrown.WallHit, FleckStatic.TimeInterval, GenGrid.InBounds`

[Trace in browser](../Web/chains.html#87.09) · [FleckThrown.Setup](../Web/assembly.html#0600120E) · [FleckThrown.TimeInterval](../Web/assembly.html#0600120F) · [FleckThrown.NextPosition](../Web/assembly.html#06001210) · [FleckThrown.WallHit](../Web/assembly.html#06001213) · [FleckStatic.TimeInterval](../Web/assembly.html#060011FA) · [GenGrid.InBounds](../Web/index.html#lookup=GenGrid.InBounds)

[[RW 35 - Art and scale#35.07|Related investigation 35.07 · Measure shadows, lighting, weather, particles and damage feedback]]

## 87.10

- [x] **Can a culled pawn in the larger shadow rectangle still enter the shadow-only draw branch?**

1. DynamicDrawManager prepares a struct per object with both output flags initially false, a loose draw rectangle and a larger sun-shadow rectangle.
2. CullJob checks bounds, fog and snow, then decides normal visibility. If offscreen, the shadow branch computes shouldDrawShadow on a struct copied from the NativeArray.
3. The raw IL stores the shadow value in that local struct and returns. Only the visible branch writes its updated struct back to the NativeArray. DrawDynamicThings reads the array flags, so the computed shadow-only flag is lost on this path.

**Exceptions and recovery**  The separate shadow draw case exists in DrawDynamicThings but the installed CullJob path does not make it reachable for a shadow-only pawn. This finding concerns dynamic culling, apart from section-mesh sun shadows.

**Evidence**  `DynamicDrawManager.ComputeCulledThings, DynamicDrawManager/CullJob.Execute, DynamicDrawManager.DrawDynamicThings, SectionLayer_SunShadows.GetSunShadowsViewRect`

[Trace in browser](../Web/chains.html#87.10) · [DynamicDrawManager.ComputeCulledThings](../Web/index.html#lookup=DynamicDrawManager.ComputeCulledThings) · [CullJob.Execute](../Web/assembly.html#0600F0F8) · [DynamicDrawManager.DrawDynamicThings](../Web/index.html#lookup=DynamicDrawManager.DrawDynamicThings) · [SectionLayer_SunShadows.GetSunShadowsViewRect](../Web/index.html#lookup=SectionLayer_SunShadows.GetSunShadowsViewRect)

[[RW 35 - Art and scale#35.07|Related investigation 35.07 · Measure shadows, lighting, weather, particles and damage feedback]]

