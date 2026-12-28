# Work and machines

[[RimWorld beyond the checklist]] · [[RimWorld field guide]]

## 43.01

- [x] **How long does a prioritized work order keep generating follow-up jobs?**

A work giver with prioritizeSustains can save the pawn’s work giver and target cell after a successful order. The emergency work branch tries related givers at that same cell and marks the next job player-forced. It clears the saved state if none can issue. The state also expires at 30,000 ticks, even when the cell remains valid.

**What the earlier entry left out**  Queueing and forced orders were covered. The saved priority-work state and its timeout were separate.

Related investigation · [[RW 01 - Pawn decisions#01.04|01.04 · Test forced orders, queued orders and drafting]]

**Code and definitions**  Pawn_JobTracker.TryTakeOrderedJobPrioritizedWork, PriorityWork.Set, IsPrioritized, ClearPrioritizedWorkAndJobQueue, JobGiver_Work.TryIssueJobPackage

Search local code index · [Pawn_JobTracker](../Web/index.html#lookup=Pawn_JobTracker) · [PriorityWork](../Web/index.html#lookup=PriorityWork) · [JobGiver_Work](../Web/index.html#lookup=JobGiver_Work)

## 43.02

- [x] **How does a nutrient paste dispenser combine hoppers and choose how much food to consume?**

The powered dispenser counts qualifying feed at cardinally adjacent hopper cells. Loose food beside the machine and a diagonally touching hopper do not satisfy that scan. Dispensing walks hopper inputs, consumes whole units rounded up to cover the remaining nutrition cost and records each used ingredient def in the resulting meal. The Core cost is 0.3 nutrition and can be supplied across multiple hoppers.

**What the earlier entry left out**  Food choice and power eligibility were covered. The dispenser’s physical input layout and conversion routine were not.

Related investigation · [[RW 08 - Daily routines#08.05|08.05 · Test inventories, tables, dispensers and food policies]]

**Code and definitions**  Building_NutrientPasteDispenser.CanDispenseNow, AdjCellsCardinalInBounds, HasEnoughFeedstockInHoppers, FindFeedInAnyHopper, TryDispenseFood, Buildings_Production.xml

Search local code index · [Building_NutrientPasteDispenser](../Web/index.html#lookup=Building_NutrientPasteDispenser)

## 43.03

- [x] **What does suspending a bill do to an autonomous machine with materials already loaded?**

Starting the bill binds it to the worktable. A competing bill can take over only if the incumbent is suspended, still Gathering and the container is empty. In a mech bill, suspension stops the forming countdown. Deleting the active bill attempts to eject contents at the interaction cell, resets the bill and clears the active binding. Normal completion clears the input container and inserts the product.

**What the earlier entry left out**  Unfinished worker-made items were covered. Machines that retain both an active bill and an internal container were not.

Related investigation · [[RW 05 - Bills and production#05.06|05.06 · Resume unfinished work with another pawn]]

**Code and definitions**  Bill_Autonomous.PawnAllowedToStartAnew, Notify_DoBillStarted, Bill_Mech.BillTick, Building_WorkTableAutonomous.Notify_BillDeleted, EjectContents, Notify_FormingCompleted

Search local code index · [Bill_Autonomous](../Web/index.html#lookup=Bill_Autonomous) · [Bill_Mech](../Web/index.html#lookup=Bill_Mech) · [Building_WorkTableAutonomous](../Web/index.html#lookup=Building_WorkTableAutonomous)

## 43.04

- [x] **What does a deep drill spend when a miner produces a portion or the deposit runs out?**

Each work interval contributes drilling speed times ticks to portion progress. Yield credits use MiningYield over the same work. Crossing 10,000 work spends one portion from the local deposit up to its remaining count. The spawned stack uses that portion times the accumulated yield factor with stochastic rounding and a minimum of one. A drill can yield base stone if no valuable deposit remains. The depletion branch can forbid neighboring exhausted drills, and despawning clears partial work and output credit.

**What the earlier entry left out**  Surface mining and deconstruction priorities were covered. The underground resource grid and depletion-to-fallback behavior were not.

Related investigation · [[RW 06 - Construction#06.10|06.10 · Compare repairs, auto-rebuild, smoothing, mining and deconstruction]]

**Code and definitions**  CompDeepDrill.DrillWorkDone, TryProducePortion, CanDrillNow, PostDeSpawn, DeepDrillUtility.GetNextResource, GetBaseResource

Search local code index · [CompDeepDrill](../Web/index.html#lookup=CompDeepDrill) · [DeepDrillUtility](../Web/index.html#lookup=DeepDrillUtility)

## 43.05

- [x] **How does a paint designation consume dye and change an existing structure or floor?**

The paint jobs collect dye targets, then move through their designated targets. At completion they take one unit of carried dye and apply the designation’s color to the building or the terrain grid. Painting advances by WorkSpeedGlobal divided by 60 per tick and trains Artistic. If the target is invalid or the designation is removed before completion, the job jumps away from that painting step.

**What the earlier entry left out**  The guide traced construction and placement. Painting changes existing objects or terrain via separate designations and jobs.

Related investigation · [[RW 06 - Construction#06.02|06.02 · Test interactions with trees, roofs, loose items and existing walls]]

**Code and definitions**  Designator_Paint, JobDriver_PaintBuilding.MakeNewToils, CollectDyeToils, JobDriver_PaintFloor.MakeNewToils, TerrainGrid.SetTerrainColor

Search local code index · [JobDriver_PaintBuilding](../Web/index.html#lookup=JobDriver_PaintBuilding) · [JobDriver_PaintFloor](../Web/index.html#lookup=JobDriver_PaintFloor) · [TerrainGrid](../Web/index.html#lookup=TerrainGrid)

## 43.06

- [x] **What does a breakdown repair consume when the attempt fails?**

A breakdown-capable powered machine can roll for failure only while it is powered and has not already broken down. The dedicated fix job claims the building and its replacement component, brings the component to the building and waits 1,000 ticks. It consumes the component before rolling the pawn's success stat, so a failed attempt spends the material and leaves the breakdown state active. Success clears that state.

**What the earlier entry left out**  General damage repair, refueling and switching were covered. Breakdown state and its repair attempt have separate material and timing rules.

Related investigation · [[RW 19 - Power and utilities#19.05|19.05 · Measure automatic refueling, switching and repair]]

**Code and definitions**  CompBreakdownable.CanBreakdownNow, CheckForBreakdown, Notify_Repaired, JobDriver_FixBrokenDownBuilding.TryMakePreToilReservations, MakeNewToils

Search local code index · [CompBreakdownable](../Web/index.html#lookup=CompBreakdownable) · [JobDriver_FixBrokenDownBuilding](../Web/index.html#lookup=JobDriver_FixBrokenDownBuilding)

