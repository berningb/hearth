# Farms and animal management

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 61 - Farms and animal management#61.01|61.01 · Why can a crop appear selected after the game warns it cannot be grown there?]]
- [[RW 61 - Farms and animal management#61.02|61.02 · What actually stops when Allow Sowing and Allow Cutting are toggled?]]
- [[RW 61 - Farms and animal management#61.03|61.03 · How do manual harvest and plant-cut designations differ from automatic crop harvesting?]]
- [[RW 61 - Farms and animal management#61.04|61.04 · Does pen auto-cut remove plants immediately when the button is pressed?]]
- [[RW 61 - Farms and animal management#61.05|61.05 · Does adding an example animal in the pen’s Food tab change which livestock gets moved there?]]
- [[RW 61 - Farms and animal management#61.06|61.06 · What does the training checkbox schedule when a new ability has prerequisites?]]
- [[RW 61 - Farms and animal management#61.07|61.07 · When do Follow Drafted and Follow Fieldwork give a pet an actual follow job?]]
- [[RW 61 - Farms and animal management#61.08|61.08 · Does editing a herd limit immediately mark the animal for a manual slaughter order?]]

## 61.01

- [x] **Why can a crop appear selected after the game warns it cannot be grown there?**

1. The player opens the crop menu for one or several growing zones or benches and chooses a listed plant.
2. The merged command gathers the settables, lists valid plant types, then calls SetPlantDefToGrow on each upon selection. Roof incompatibility and the absence of a skilled grower are warnings in this callback. The crop choice is written before its warnings.
3. A later sow scan independently computes the wanted plant from the cell's settable and checks the required skill and site. The menu therefore changes the requested crop even if the zone currently has no one able to sow it.

**Exceptions and recovery**  A missing crop choice defaults to potatoes, or toxipotatoes when the whole zone is polluted. A plant grower with power off rejects sowing even after its crop setting changes.

**Evidence**  `PlantToGrowSettableUtility.SetPlantToGrowCommand, Command_SetPlantToGrow.ProcessInput, Command_SetPlantToGrow.WarnAsAppropriate, Zone_Growing.SetPlantDefToGrow, Zone_Growing.get_PlantDefToGrow, WorkGiver_Grower.CalculateWantedPlantDef, WorkGiver_GrowerSow.JobOnCell, Building_PlantGrower.CanAcceptSowNow`

[Trace in browser](../Web/chains.html#61.01) · [PlantToGrowSettableUtility.SetPlantToGrowCommand](../Web/index.html#lookup=PlantToGrowSettableUtility.SetPlantToGrowCommand) · [Command_SetPlantToGrow.ProcessInput](../Web/index.html#lookup=Command_SetPlantToGrow.ProcessInput) · [Command_SetPlantToGrow.WarnAsAppropriate](../Web/index.html#lookup=Command_SetPlantToGrow.WarnAsAppropriate) · [Zone_Growing.SetPlantDefToGrow](../Web/index.html#lookup=Zone_Growing.SetPlantDefToGrow) · [Zone_Growing.get_PlantDefToGrow](../Web/index.html#lookup=Zone_Growing.get_PlantDefToGrow) · [WorkGiver_Grower.CalculateWantedPlantDef](../Web/index.html#lookup=WorkGiver_Grower.CalculateWantedPlantDef) · [WorkGiver_GrowerSow.JobOnCell](../Web/index.html#lookup=WorkGiver_GrowerSow.JobOnCell) · [Building_PlantGrower.CanAcceptSowNow](../Web/index.html#lookup=Building_PlantGrower.CanAcceptSowNow)

[[RW 16 - Agriculture and ecology#16.02|Related investigation 16.02 · Compare planting windows, harvest thresholds and plant cutting]]

## 61.02

- [x] **What actually stops when Allow Sowing and Allow Cutting are toggled?**

1. A growing zone already contains preferred crops and unrelated vegetation. The player uses one or both zone toggles.
2. Zone_Growing.GetGizmos only flips the corresponding saved boolean. The sow scanner rejects a zone with allowSow false. In the sow job search allowCut false prevents cutting a blocking plant needed for the next sowing.
3. The harvest scanner still considers mature wanted crops even when allowCut is off. The allowCut gate there rejects a different plant def, and the zone remains a growing zone even with sowing off.

**Exceptions and recovery**  Turning both off can leave eligible chosen crops harvestable while withholding new sowing and incidental clearing. Separately designated harvest and cut use their own scanner and are not deleted by these toggles.

**Evidence**  `Zone_Growing.GetGizmos, Zone_Growing.ExposeData, WorkGiver_GrowerSow.ExtraRequirements, WorkGiver_GrowerSow.JobOnCell, WorkGiver_GrowerHarvest.HasJobOnCell, WorkGiver_PlantsCut.JobOnThing`

[Trace in browser](../Web/chains.html#61.02) · [Zone_Growing.GetGizmos](../Web/index.html#lookup=Zone_Growing.GetGizmos) · [Zone_Growing.ExposeData](../Web/index.html#lookup=Zone_Growing.ExposeData) · [WorkGiver_GrowerSow.ExtraRequirements](../Web/index.html#lookup=WorkGiver_GrowerSow.ExtraRequirements) · [WorkGiver_GrowerSow.JobOnCell](../Web/index.html#lookup=WorkGiver_GrowerSow.JobOnCell) · [WorkGiver_GrowerHarvest.HasJobOnCell](../Web/index.html#lookup=WorkGiver_GrowerHarvest.HasJobOnCell) · [WorkGiver_PlantsCut.JobOnThing](../Web/index.html#lookup=WorkGiver_PlantsCut.JobOnThing)

[[RW 16 - Agriculture and ecology#16.02|Related investigation 16.02 · Compare planting windows, harvest thresholds and plant cutting]]

## 61.03

- [x] **How do manual harvest and plant-cut designations differ from automatic crop harvesting?**

1. The player designates a standing plant rather than waiting for its growing zone to queue work.
2. The standard Harvest designator requires HarvestableNow and the Standard harvest tag. Cut Plants checks plant protection and substitutes the CutPlant designation. Its non-order mode avoids mature trees that can be harvested. The PlantCut work giver reads both designation lists and chooses the matching designated job.
3. Automatic growing-area harvest has its own mature, yield and auto-harvest checks. It can batch nearby targets in the same room, searches up to 40 radial entries and limits accumulated extra harvest work to 2,400. Manual jobs use the relevant designation as a prerequisite.

**Exceptions and recovery**  A target can remain designated while unavailable to the worker because it is burning, protected, reserved or now fails HarvestableNow. The designated drivers require their designation to continue.

**Evidence**  `Designator_PlantsHarvest.CanDesignateThing, Designator_PlantsCut.CanDesignateThing, Designator_PlantsCut.DesignateThing, WorkGiver_PlantsCut.PotentialWorkThingsGlobal, WorkGiver_PlantsCut.JobOnThing, WorkGiver_GrowerHarvest.HasJobOnCell, WorkGiver_GrowerHarvest.JobOnCell, JobDriver_PlantHarvest_Designated.get_RequiredDesignation, JobDriver_PlantCut_Designated.get_RequiredDesignation`

[Trace in browser](../Web/chains.html#61.03) · [Designator_PlantsHarvest.CanDesignateThing](../Web/index.html#lookup=Designator_PlantsHarvest.CanDesignateThing) · [Designator_PlantsCut.CanDesignateThing](../Web/index.html#lookup=Designator_PlantsCut.CanDesignateThing) · [Designator_PlantsCut.DesignateThing](../Web/index.html#lookup=Designator_PlantsCut.DesignateThing) · [WorkGiver_PlantsCut.PotentialWorkThingsGlobal](../Web/index.html#lookup=WorkGiver_PlantsCut.PotentialWorkThingsGlobal) · [WorkGiver_PlantsCut.JobOnThing](../Web/index.html#lookup=WorkGiver_PlantsCut.JobOnThing) · [WorkGiver_GrowerHarvest.HasJobOnCell](../Web/index.html#lookup=WorkGiver_GrowerHarvest.HasJobOnCell) · [WorkGiver_GrowerHarvest.JobOnCell](../Web/index.html#lookup=WorkGiver_GrowerHarvest.JobOnCell) · [JobDriver_PlantHarvest_Designated.get_RequiredDesignation](../Web/index.html#lookup=JobDriver_PlantHarvest_Designated.get_RequiredDesignation) · [JobDriver_PlantCut_Designated.get_RequiredDesignation](../Web/index.html#lookup=JobDriver_PlantCut_Designated.get_RequiredDesignation)

[[RW 16 - Agriculture and ecology#16.02|Related investigation 16.02 · Compare planting windows, harvest thresholds and plant cutting]]

## 61.04

- [x] **Does pen auto-cut remove plants immediately when the button is pressed?**

1. The player opens a pen marker’s Auto-cut tab with shrubs and intentionally cultivated crops in connected pen cells.
2. The checkbox stores marker.autoCut. Auto-cut Now invokes DesignatePlantsToCut immediately for an enclosed pen, while sustained auto-cut invokes it on the component’s long ticks. The marker enumerates cells from directly connected regions.
3. The operation adds ordinary CutPlant designations for plants with allowAutoCut, in the selected filter, not deliberately cultivated, and without an existing designation. A plant-cut worker later reserves and cuts each eligible target.

**Exceptions and recovery**  The button is unavailable when unenclosed. A checked auto-cut preference also cannot make an unenclosed marker issue designations. Turning the checkbox off stops future periodic designations but does not explicitly delete ones already created.

**Evidence**  `ITab_PenAutoCut.DrawAutoCutOptions, CompAutoCut.CompTickLong, CompAutoCut.DesignatePlantsToCut, CompAutoCut.CanDesignatePlant, CompAnimalPenMarker.get_CanDesignatePlants, CompAnimalPenMarker.GetAutoCutCells, WorkGiver_PlantsCut.JobOnThing`

[Trace in browser](../Web/chains.html#61.04) · [ITab_PenAutoCut.DrawAutoCutOptions](../Web/index.html#lookup=ITab_PenAutoCut.DrawAutoCutOptions) · [CompAutoCut.CompTickLong](../Web/index.html#lookup=CompAutoCut.CompTickLong) · [CompAutoCut.DesignatePlantsToCut](../Web/index.html#lookup=CompAutoCut.DesignatePlantsToCut) · [CompAutoCut.CanDesignatePlant](../Web/index.html#lookup=CompAutoCut.CanDesignatePlant) · [CompAnimalPenMarker.get_CanDesignatePlants](../Web/index.html#lookup=CompAnimalPenMarker.get_CanDesignatePlants) · [CompAnimalPenMarker.GetAutoCutCells](../Web/index.html#lookup=CompAnimalPenMarker.GetAutoCutCells) · [WorkGiver_PlantsCut.JobOnThing](../Web/index.html#lookup=WorkGiver_PlantsCut.JobOnThing)

[[RW 17 - Animal husbandry#17.01|Related investigation 17.01 · Test pen assignment, gates, ropes and escape]]

## 61.05

- [x] **Does adding an example animal in the pen’s Food tab change which livestock gets moved there?**

1. The player is inspecting pasture capacity and adds a species from the Food tab dropdown. A separate Animals tab controls actual pen admission.
2. ITab_PenFood adds the species to the marker’s force-displayed list. PenFoodCalculator builds an example row from its last life stage and simulated daily nutrition use. The Animals tab instead edits the marker’s actual ThingFilter.
3. A displayed example changes the planning display without creating an animal or admitting that species. Actual pen selection uses CompAnimalPenMarker.AcceptsToPen and the fixed filter, then checks allowed and reachable enclosure conditions before issuing a rope job.

**Exceptions and recovery**  Changing the actual filter can make a former pen unusable for an animal, but the new match still needs a reachable enclosure, a roper and a valid attachment interaction cell. No example entry can satisfy those gates.

**Evidence**  `ITab_PenFood.DrawAnimalPane, ITab_PenFood.AddExampleAnimal, CompAnimalPenMarker.AddForceDisplayedAnimal, PenFoodCalculator.ComputeExampleAnimals, ITab_PenAnimals.FillTab, CompAnimalPenMarker.AcceptsToPen, AnimalPenUtility.CheckUseAndReach, WorkGiver_TakeToPen.JobOnThing`

[Trace in browser](../Web/chains.html#61.05) · [ITab_PenFood.DrawAnimalPane](../Web/index.html#lookup=ITab_PenFood.DrawAnimalPane) · [ITab_PenFood.AddExampleAnimal](../Web/index.html#lookup=ITab_PenFood.AddExampleAnimal) · [CompAnimalPenMarker.AddForceDisplayedAnimal](../Web/index.html#lookup=CompAnimalPenMarker.AddForceDisplayedAnimal) · [PenFoodCalculator.ComputeExampleAnimals](../Web/index.html#lookup=PenFoodCalculator.ComputeExampleAnimals) · [ITab_PenAnimals.FillTab](../Web/index.html#lookup=ITab_PenAnimals.FillTab) · [CompAnimalPenMarker.AcceptsToPen](../Web/index.html#lookup=CompAnimalPenMarker.AcceptsToPen) · [AnimalPenUtility.CheckUseAndReach](../Web/index.html#lookup=AnimalPenUtility.CheckUseAndReach) · [WorkGiver_TakeToPen.JobOnThing](../Web/index.html#lookup=WorkGiver_TakeToPen.JobOnThing)

[[RW 17 - Animal husbandry#17.02|Related investigation 17.02 · Trace food search, grazing, malnutrition and hay storage]]

## 61.06

- [x] **What does the training checkbox schedule when a new ability has prerequisites?**

1. The player checks or unchecks an allowed trainable in the animal training card.
2. TrainingCardUtility compares the old and new checkbox state and calls SetWantedRecursive. Enabling a trainable recursively enables its prerequisite flags. Disabling a trainable recursively disables dependent wanted entries.
3. NextTrainableToTrain returns the first wanted and presently eligible trainable in list order. WorkGiver_Train checks a same-faction animal with a training tracker, interaction eligibility and food. It may first issue a food-acquisition job rather than Train.

**Exceptions and recovery**  The checkbox does not supply progress or erase learned progress merely by changing the wanted flag. A recent training interaction can prevent work, and the driver can fail if the animal no longer has any trainable candidate.

**Evidence**  `TrainingCardUtility.DoTrainableCheckbox, Pawn_TrainingTracker.SetWantedRecursive, Pawn_TrainingTracker.NextTrainableToTrain, WorkGiver_Train.JobOnThing, JobDriver_Train.MakeNewToils, TrainableUtility.TrainedTooRecently`

[Trace in browser](../Web/chains.html#61.06) · [TrainingCardUtility.DoTrainableCheckbox](../Web/index.html#lookup=TrainingCardUtility.DoTrainableCheckbox) · [Pawn_TrainingTracker.SetWantedRecursive](../Web/index.html#lookup=Pawn_TrainingTracker.SetWantedRecursive) · [Pawn_TrainingTracker.NextTrainableToTrain](../Web/index.html#lookup=Pawn_TrainingTracker.NextTrainableToTrain) · [WorkGiver_Train.JobOnThing](../Web/index.html#lookup=WorkGiver_Train.JobOnThing) · [JobDriver_Train.MakeNewToils](../Web/index.html#lookup=JobDriver_Train.MakeNewToils) · [TrainableUtility.TrainedTooRecently](../Web/index.html#lookup=TrainableUtility.TrainedTooRecently)

[[RW 17 - Animal husbandry#17.03|Related investigation 17.03 · Measure taming, training, decay and bonds]]

## 61.07

- [x] **When do Follow Drafted and Follow Fieldwork give a pet an actual follow job?**

1. An obedient player animal has an assigned trainer or master. The player uses the master dropdown or changes a follow checkbox in the animal table.
2. The dropdown updates Master when the candidate is eligible. Each follow checkbox sets its own saved follow flag. The animal’s conditional checks an available respected master and a reachable drafted or Fieldwork-tagged state, then the follow node resolves the actual Master as the followee.
3. The follow job uses radius three, or 50 when the master has released the animal and it has learned Release. The job expires after 200 ticks for reevaluation. This selection is separate from a hauling or rescue command.

**Exceptions and recovery**  An unreachable master can suppress ordinary follow selection even with the checkbox on. A master unspawned because a hostile pawn carries them is a separate conditional case and still requires reachability to that carrier.

**Evidence**  `PawnColumnWorker_Master.DoCell, TrainableUtility.MasterSelectButton_GenerateMenu, PawnColumnWorker_FollowDrafted.SetValue, PawnColumnWorker_FollowFieldwork.SetValue, ThinkNode_ConditionalShouldFollowMaster.ShouldFollowMaster, JobGiver_AIFollowMaster.GetFollowee, JobGiver_AIFollowMaster.GetRadius`

[Trace in browser](../Web/chains.html#61.07) · [PawnColumnWorker_Master.DoCell](../Web/index.html#lookup=PawnColumnWorker_Master.DoCell) · [TrainableUtility.MasterSelectButton_GenerateMenu](../Web/index.html#lookup=TrainableUtility.MasterSelectButton_GenerateMenu) · [PawnColumnWorker_FollowDrafted.SetValue](../Web/index.html#lookup=PawnColumnWorker_FollowDrafted.SetValue) · [PawnColumnWorker_FollowFieldwork.SetValue](../Web/index.html#lookup=PawnColumnWorker_FollowFieldwork.SetValue) · [ThinkNode_ConditionalShouldFollowMaster.ShouldFollowMaster](../Web/index.html#lookup=ThinkNode_ConditionalShouldFollowMaster.ShouldFollowMaster) · [JobGiver_AIFollowMaster.GetFollowee](../Web/index.html#lookup=JobGiver_AIFollowMaster.GetFollowee) · [JobGiver_AIFollowMaster.GetRadius](../Web/index.html#lookup=JobGiver_AIFollowMaster.GetRadius)

[[RW 17 - Animal husbandry#17.06|Related investigation 17.06 · Compare hauling, rescue, guarding and release behavior]]

## 61.08

- [x] **Does editing a herd limit immediately mark the animal for a manual slaughter order?**

1. The player edits a numeric herd limit or directly clicks the slaughter column on one animal.
2. The herd limit UI changes a config and marks the auto-slaughter cache dirty when a numeric value changes. The manager recomputes candidate membership on the next getter read. The individual animal column instead adds a Slaughter designation, with a separate bonded warning or outside-home-faction confirmation.
3. The slaughter work giver scans the union of spawned explicit designations and cached automatic candidates. It still checks faction, violence, reservation, aggression and applicable history-event permission. The driver reserves the animal, waits 180 ticks and then attempts execution by cut.

**Exceptions and recovery**  Automatic selection is not a manual designation. Removing candidate status or the manual designation can make the job fail through ShouldBeSlaughtered, unless that job ignores designations. An aggressive mental state can also invalidate the job.

**Evidence**  `Dialog_AutoSlaughter.DoMaxColumn, AutoSlaughterManager.Notify_ConfigChanged, AutoSlaughterManager.get_AnimalsToSlaughter, PawnColumnWorker_Slaughter.Notify_DesignationAdded, PawnColumnWorker_Slaughter.ShouldConfirmDesignation, WorkGiver_Slaughter.PotentialWorkThingsGlobal, WorkGiver_Slaughter.HasJobOnThing, JobDriver_Slaughter.MakeNewToils`

[Trace in browser](../Web/chains.html#61.08) · [Dialog_AutoSlaughter.DoMaxColumn](../Web/index.html#lookup=Dialog_AutoSlaughter.DoMaxColumn) · [AutoSlaughterManager.Notify_ConfigChanged](../Web/index.html#lookup=AutoSlaughterManager.Notify_ConfigChanged) · [AutoSlaughterManager.get_AnimalsToSlaughter](../Web/index.html#lookup=AutoSlaughterManager.get_AnimalsToSlaughter) · [PawnColumnWorker_Slaughter.Notify_DesignationAdded](../Web/index.html#lookup=PawnColumnWorker_Slaughter.Notify_DesignationAdded) · [PawnColumnWorker_Slaughter.ShouldConfirmDesignation](../Web/index.html#lookup=PawnColumnWorker_Slaughter.ShouldConfirmDesignation) · [WorkGiver_Slaughter.PotentialWorkThingsGlobal](../Web/index.html#lookup=WorkGiver_Slaughter.PotentialWorkThingsGlobal) · [WorkGiver_Slaughter.HasJobOnThing](../Web/index.html#lookup=WorkGiver_Slaughter.HasJobOnThing) · [JobDriver_Slaughter.MakeNewToils](../Web/index.html#lookup=JobDriver_Slaughter.MakeNewToils)

[[RW 17 - Animal husbandry#17.05|Related investigation 17.05 · Test automatic slaughter, shearing and milking]]

