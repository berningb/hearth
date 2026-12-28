# Path costs, zones and signals

[[RimWorld class review]] · [[RimWorld simulation chains]] · [[RimWorld code coverage]]

## 101.01

### How much path cost does one visible turret add?

A dangerous building or sight-blocking building appearing or disappearing marks the avoidance grid dirty. Regeneration starts from zero and examines dangerous colonist turret guns. The turret pass scans radial cells through weapon range plus four, skipping the inner radius when the effective minimum is at least one. The cell must be inside the map, normally walkable and visible to the turret.

**Result**  
The grid adds 45 per qualifying turret and clamps to 255. Both cell-cost implementations multiply supplied avoidance by eight. One isolated contribution is 360 cost units and the saturated term is 2,040.

**Limits and recovery**  
A path without an avoidance grid skips this term. Neither figure is an observed movement delay. The constants agree with the tuning declaration, while compiled literals alone cannot identify their original symbolic spelling.

**Evidence**  
AvoidGrid.Notify_BuildingSpawned, AvoidGrid.Notify_BuildingDespawned, AvoidGrid.Regenerate, AvoidGrid.PrintAvoidGridAroundTurret, AvoidGrid.IncrementAvoidGrid, PathGridJob.CostForCell, RegionCostCalculator.GetCellCostFast

[AvoidGridTuning](../Web/review.html#RimWorld.AvoidGridTuning) · [RegionCostCalculator](../Web/review.html#Verse.AI.RegionCostCalculator) · [Trace](../Web/chains.html#101.01)

## 101.02

### Can adding one zone cell enlarge the home area by more than one cell?

The zone helper iterates a supplied collection and calls the zone’s AddCell for each element. The base method checks for duplicates and incompatible things first. A successful addition updates both the zone list and grid, dirties the mesh and calls the home-area helper. During play with automatic home enabled, that helper clips a radius-four square to the map.

**Result**  
Each included home cell is set true. The zone invalidates its shuffled order. Overlap and map borders reduce the number of newly marked home cells.

**Limits and recovery**  
A duplicate or incompatible addition logs and returns from that call. The helper can continue to later cells and returns the supplied zone even for a null collection. The helper’s own stock caller remains unconfirmed.

**Evidence**  
ZoneMaker.MakeZoneWithCells, Zone.AddCell, AutoHomeAreaMaker.Notify_ZoneCellAdded, AutoHomeAreaMaker.ShouldAdd

[ZoneMaker](../Web/review.html#Verse.ZoneMaker) · [AutoHomeAreaMaker](../Web/review.html#RimWorld.AutoHomeAreaMaker) · [Trace](../Web/chains.html#101.02)

## 101.03

### Why might the second regional exit be cheaper for this particular cell?

The regional cost wrapper looks up the region containing the requested cell and checks whether it is a destination region. A destination region uses octile distance with rounded movement costs. Elsewhere the wrapper asks for the two best links when changing regions. Each candidate’s cached cost is combined with the distance from the current cell to that link.

**Result**  
The smaller combined value wins, with an additional octile term using two and three as step weights. A cached ranking alone cannot predict the chosen exit.

**Limits and recovery**  
A missing second link leaves only the first route. No best link returns 10,000. This explains the wrapper’s result without claiming a stock caller selected it.

**Evidence**  
RegionCostCalculatorWrapper.GetPathCostFromDestToRegion, RegionCostCalculatorWrapper.OctileDistanceToEnd, RegionCostCalculatorWrapper.OctileDistanceToEndEps, RegionCostCalculator.GetRegionBestDistances, RegionCostCalculator.RegionLinkDistance

[RegionCostCalculator](../Web/review.html#Verse.AI.RegionCostCalculator) · [RegionCostCalculatorWrapper](../Web/review.html#Verse.AI.RegionCostCalculatorWrapper) · [Trace](../Web/chains.html#101.03)

## 101.04

### Does marking overlay geometry dirty also draw it?

CellDrawer has independent requests to mark for drawing and to invalidate geometry. Update checks the draw flag. Draw rebuilds only when dirty, clears old mesh data and queries cell colors. A missing color skips a cell. Each included cell supplies a quad at overlay altitude.

**Result**  
After regeneration the dirty flag clears and the meshes are submitted. Update then clears the draw request. Another draw can reuse the meshes.

**Limits and recovery**  
SetDirty alone leaves Update free to skip drawing. The local state transitions are established even though an external stock caller was not recovered.

**Evidence**  
CellDrawer.MarkForDraw, CellDrawer.SetDirty, CellDrawer.Update, CellDrawer.Draw, CellDrawer.RegenerateMesh, CellDrawer.FinalizeWorkingDataIntoMesh

[CellDrawer](../Web/review.html#Verse.CellDrawer) · [Trace](../Web/chains.html#101.04)

## 101.05

### Do all signals carry the same arguments?

The signal argument constants include SUBJECT, POSITION and OUTCOME. Individual senders decide which values to provide. The skip helper tags a destination as POSITION and an initiator as SUBJECT. Quest completion instead adds OUTCOME only if the configured end outcome differs from Unknown.

**Result**  
The quest part disables itself and sends its completion signal with the resulting argument set. Further nonempty completion tags reuse the set.

**Limits and recovery**  
Completion exits early if the part was not enabled. An absent OUTCOME is therefore possible even for a valid completion signal. The literal keys match the declaration but do not prove how the compiler obtained them.

**Evidence**  
CompAbilityEffect_Teleport.SendSkipUsedSignal, QuestPartActivable.Complete

[SignalArgsNames](../Web/review.html#RimWorld.SignalArgsNames) · [Trace](../Web/chains.html#101.05)

