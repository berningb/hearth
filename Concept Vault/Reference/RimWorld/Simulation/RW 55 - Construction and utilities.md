# Construction and utilities

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 55 - Construction and utilities#55.01|55.01 · When does a valid blueprint produce a blocker-removal job instead of placement failing?]]
- [[RW 55 - Construction and utilities#55.02|55.02 · Can a replacement tear down the old building without guaranteeing its successor?]]
- [[RW 55 - Construction and utilities#55.03|55.03 · What happens when an install blueprint loses its original crate or reinstallation target?]]
- [[RW 55 - Construction and utilities#55.04|55.04 · What does FullRefund do to objects under a newly completed footprint?]]
- [[RW 55 - Construction and utilities#55.05|55.05 · How does removing a floor invalidate a building plan without directly cancelling it?]]
- [[RW 55 - Construction and utilities#55.06|55.06 · Why does changing a power switch update an entire circuit instead of only one device?]]
- [[RW 55 - Construction and utilities#55.07|55.07 · What happens to a powered appliance when its specific conduit disappears?]]
- [[RW 55 - Construction and utilities#55.08|55.08 · Why can atomic refueling deliver material but leave a machine empty?]]
- [[RW 55 - Construction and utilities#55.09|55.09 · Can a deconstructed fuelled appliance return unspent fuel as well as construction materials?]]

## 55.01

- [x] **When does a valid blueprint produce a blocker-removal job instead of placement failing?**

1. The blueprint already exists, but a later construction check finds a plant, haulable object or incompatible edifice in its footprint.
2. FirstBlockingThing identifies a qualifying obstruction. HandleBlockingThingJob can generate CutPlant after willingness and reach checks, HaulAsideJobFor for a haulable item, or a designated-independent Deconstruct or Mine job for a suitable building.
3. The worker initially changes the blocker state rather than completing the plan. Once the obstruction is gone, a later scan can progress the blueprint through its ordinary workflow.

**Exceptions and recovery**  A tree marked for extraction rejects the cut branch. Disabled Construction or Mining, a forbidden building, or failed reservation or reachability can prevent the removal job. Force does not create the needed work capability.

**Evidence**  `GenConstruct.FirstBlockingThing, GenConstruct.BlocksConstruction, GenConstruct.HandleBlockingThingJob, HaulAIUtility.HaulAsideJobFor, JobDriver_Deconstruct.FinishedRemoving`

[Trace in browser](../Web/chains.html#55.01) · [GenConstruct.FirstBlockingThing](../Web/index.html#lookup=GenConstruct.FirstBlockingThing) · [GenConstruct.BlocksConstruction](../Web/index.html#lookup=GenConstruct.BlocksConstruction) · [GenConstruct.HandleBlockingThingJob](../Web/index.html#lookup=GenConstruct.HandleBlockingThingJob) · [HaulAIUtility.HaulAsideJobFor](../Web/index.html#lookup=HaulAIUtility.HaulAsideJobFor) · [JobDriver_Deconstruct.FinishedRemoving](../Web/index.html#lookup=JobDriver_Deconstruct.FinishedRemoving)

[[RW 06 - Construction#06.02|Related investigation 06.02 · Test interactions with trees, roofs, loose items and existing walls]]

## 55.02

- [x] **Can a replacement tear down the old building without guaranteeing its successor?**

1. A same-faction blueprint occupies the location of a replaceable existing building. The replacement is still only a construction plan.
2. WorkGiver_DeconstructForBlueprint scans existing deconstructible buildings beneath a same-faction blueprint. It requires an allowed, reservable target and replacement accepted by GenConstruct.CanReplace. It rejects a blueprint whose install target is that same building.
3. The dedicated deconstruct job needs no separate deconstruction designation. Its inherited completion destroys the old building in Deconstruct mode and increments the pawn’s record. Completing the replacement is a later operation on the blueprint or frame.

**Exceptions and recovery**  The same old building can be rejected if its explosive wick has started or it is forbidden. The construction plan can still be cancelled or be blocked after teardown. Teardown and successor completion do not occur as one atomic change.

**Evidence**  `WorkGiver_DeconstructForBlueprint.PotentialWorkThingsGlobal, WorkGiver_DeconstructForBlueprint.HasJobOnThing, WorkGiver_DeconstructForBlueprint.JobOnThing, GenConstruct.CanReplace, JobDriver_Deconstruct.FinishedRemoving`

[Trace in browser](../Web/chains.html#55.02) · [WorkGiver_DeconstructForBlueprint.PotentialWorkThingsGlobal](../Web/index.html#lookup=WorkGiver_DeconstructForBlueprint.PotentialWorkThingsGlobal) · [WorkGiver_DeconstructForBlueprint.HasJobOnThing](../Web/index.html#lookup=WorkGiver_DeconstructForBlueprint.HasJobOnThing) · [WorkGiver_DeconstructForBlueprint.JobOnThing](../Web/index.html#lookup=WorkGiver_DeconstructForBlueprint.JobOnThing) · [GenConstruct.CanReplace](../Web/index.html#lookup=GenConstruct.CanReplace) · [JobDriver_Deconstruct.FinishedRemoving](../Web/index.html#lookup=JobDriver_Deconstruct.FinishedRemoving)

[[RW 06 - Construction#06.08|Related investigation 06.08 · Trace failed construction, salvage, cancellation and refunds]]

## 55.03

- [x] **What happens when an install blueprint loses its original crate or reinstallation target?**

1. An install designation references a minified thing or a specific original building and retains a graphic index derived from that original.
2. Blueprint_Install registers in the map lister and rejects an already destroyed or unspawned source when normally spawned. The construction work giver resolves the exact referenced source and claims the relevant delivery. A late blocker makes the underlying replacement end as Incompletable before creating the solid thing.
3. Successful crate installation extracts the same inner thing, transfers crate designations, destroys the emptied wrapper, and spawns the inner thing at the destination. Successful replacement notifies pawn path followers to update a matching target reference.

**Exceptions and recovery**  Destroying a minified wrapper with its contents still present cancels its install blueprint and destroys the inner thing after any applicable leavings. PreTraded also cancels the install blueprint. Removal of the emptied wrapper during successful installation takes a different branch.

**Evidence**  `Blueprint_Install.SpawnSetup, Blueprint_Install.MakeSolidThing, Blueprint_Install.TryReplaceWithSolidThing, Blueprint.TryReplaceWithSolidThing, WorkGiver_ConstructDeliverResources.InstallJob, Pawn_PathFollower.NotifyThingTransformed, MinifiedThing.Destroy, MinifiedThing.PreTraded, InstallBlueprintUtility.CancelBlueprintsFor`

[Trace in browser](../Web/chains.html#55.03) · [Blueprint_Install.SpawnSetup](../Web/index.html#lookup=Blueprint_Install.SpawnSetup) · [Blueprint_Install.MakeSolidThing](../Web/index.html#lookup=Blueprint_Install.MakeSolidThing) · [Blueprint_Install.TryReplaceWithSolidThing](../Web/index.html#lookup=Blueprint_Install.TryReplaceWithSolidThing) · [Blueprint.TryReplaceWithSolidThing](../Web/index.html#lookup=Blueprint.TryReplaceWithSolidThing) · [WorkGiver_ConstructDeliverResources.InstallJob](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.InstallJob) · [Pawn_PathFollower.NotifyThingTransformed](../Web/index.html#lookup=Pawn_PathFollower.NotifyThingTransformed) · [MinifiedThing.Destroy](../Web/index.html#lookup=MinifiedThing.Destroy) · [MinifiedThing.PreTraded](../Web/index.html#lookup=MinifiedThing.PreTraded) · [InstallBlueprintUtility.CancelBlueprintsFor](../Web/index.html#lookup=InstallBlueprintUtility.CancelBlueprintsFor)

[[RW 06 - Construction#06.09|Related investigation 06.09 · Test reinstalling, uninstalling and minified buildings]]

## 55.04

- [x] **What does FullRefund do to objects under a newly completed footprint?**

1. Frame completion has reached creation of the finished building. It spawns with WipeMode.FullRefund, and some existing things overlap the occupied rectangle.
2. GenSpawn.Spawn invokes WipeAndRefundExistingThings. It only processes overlaps whose definitions satisfy SpawningWipes. Loose items are despawned and placed near but outside the new occupied rectangle. Other objects enter Refund.
3. Refund first tries to place a minifiable nonplant as a wrapped item outside the footprint. If wrapping cannot be placed, it drops resource leavings with Refund and destroys the original using WillReplace or Vanish. The explicit deconstruction job instead uses Deconstruct with its own yield.

**Exceptions and recovery**  A wiped loose stack is destroyed if no qualifying nearby placement exists. FullRefund therefore names a mode and does not promise preservation of each object. Things whose definitions do not wipe survive this pass.

**Evidence**  `Frame.CompleteConstruction, GenSpawn.Spawn, GenSpawn.WipeAndRefundExistingThings, GenSpawn.SpawningWipes, GenSpawn.Refund, GenLeaving.DoLeavingsFor, JobDriver_Deconstruct.FinishedRemoving`

[Trace in browser](../Web/chains.html#55.04) · [Frame.CompleteConstruction](../Web/index.html#lookup=Frame.CompleteConstruction) · [GenSpawn.Spawn](../Web/index.html#lookup=GenSpawn.Spawn) · [GenSpawn.WipeAndRefundExistingThings](../Web/index.html#lookup=GenSpawn.WipeAndRefundExistingThings) · [GenSpawn.SpawningWipes](../Web/index.html#lookup=GenSpawn.SpawningWipes) · [GenSpawn.Refund](../Web/index.html#lookup=GenSpawn.Refund) · [GenLeaving.DoLeavingsFor](../Web/index.html#lookup=GenLeaving.DoLeavingsFor) · [JobDriver_Deconstruct.FinishedRemoving](../Web/index.html#lookup=JobDriver_Deconstruct.FinishedRemoving)

[[RW 06 - Construction#06.08|Related investigation 06.08 · Trace failed construction, salvage, cancellation and refunds]]

## 55.05

- [x] **How does removing a floor invalidate a building plan without directly cancelling it?**

1. A worker has a RemoveFloor order or a construction-related floor-removal prerequisite, and the current cell contains a floor, foundation or removable temporary terrain.
2. JobDriver_RemoveFloor.DoEffect checks whether the top layer can be removed. It handles removable temporary terrain first. TerrainGrid.RemoveTopLayer can remove the foundation when there is no underlay, or restore the previous top terrain and clear the surface paint.
3. DoTerrainChangedEffects updates map meshes, plant and filth validity, path cost and region or district metadata. It destroys a blueprint or frame in Cancel mode when CanBuildOnTerrain fails against the newly revealed terrain.

**Exceptions and recovery**  A terrain change can cancel SmoothFloor, RemoveFloor and paint designations on that cell. A building that needed the former foundation’s affordance may need that foundation or another qualifying terrain restored before a new plan can survive.

**Evidence**  `JobDriver_RemoveFloor.DoEffect, TerrainGrid.RemoveTopLayer, TerrainGrid.RemoveTempTerrain, TerrainGrid.RemoveFoundation, TerrainGrid.DoTerrainChangedEffects, GenConstruct.CanBuildOnTerrain`

[Trace in browser](../Web/chains.html#55.05) · [JobDriver_RemoveFloor.DoEffect](../Web/index.html#lookup=JobDriver_RemoveFloor.DoEffect) · [TerrainGrid.RemoveTopLayer](../Web/index.html#lookup=TerrainGrid.RemoveTopLayer) · [TerrainGrid.RemoveTempTerrain](../Web/index.html#lookup=TerrainGrid.RemoveTempTerrain) · [TerrainGrid.RemoveFoundation](../Web/index.html#lookup=TerrainGrid.RemoveFoundation) · [TerrainGrid.DoTerrainChangedEffects](../Web/index.html#lookup=TerrainGrid.DoTerrainChangedEffects) · [GenConstruct.CanBuildOnTerrain](../Web/index.html#lookup=GenConstruct.CanBuildOnTerrain)

[[RW 06 - Construction#06.02|Related investigation 06.02 · Test interactions with trees, roofs, loose items and existing walls]]

## 55.06

- [x] **Why does changing a power switch update an entire circuit instead of only one device?**

1. A manual toggle changes the desired state of a power switch. The switch is a transmitter, not merely a consumer with its own power flag.
2. CompFlickable broadcasts a change when the physical state changes. JobDriver_Flick must reserve and touch the switch, wait 15 ticks and apply the pending flick. Building_PowerSwitch also reacts to scheduled signals and queues transmitter deregistration and registration when WantsToBeOn differs.
3. The power-net manager processes the queued transmitter changes before rebuilding nets at affected and adjacent cells, then processes connectors. Off can split a circuit when the switch was the only connection. A separate conduit path can leave the circuit connected.

**Exceptions and recovery**  Cancelling the flick designation before completion ends the manual job. For an ordinary powered device, FlickedOff directly clears PowerOn instead of making that device a transmitting edge. A desired toggle is distinct from the switch state that changes net topology.

**Evidence**  `CompFlickable.DoFlick, JobDriver_Flick.MakeNewToils, Building_PowerSwitch.ReceiveCompSignal, Building_PowerSwitch.UpdatePowerGrid, PowerNetManager.Notfiy_TransmitterTransmitsPowerNowChanged, PowerNetManager.UpdatePowerNetsAndConnections_First, CompPowerTrader.ReceiveCompSignal`

[Trace in browser](../Web/chains.html#55.06) · [CompFlickable.DoFlick](../Web/index.html#lookup=CompFlickable.DoFlick) · [JobDriver_Flick.MakeNewToils](../Web/index.html#lookup=JobDriver_Flick.MakeNewToils) · [Building_PowerSwitch.ReceiveCompSignal](../Web/index.html#lookup=Building_PowerSwitch.ReceiveCompSignal) · [Building_PowerSwitch.UpdatePowerGrid](../Web/index.html#lookup=Building_PowerSwitch.UpdatePowerGrid) · [PowerNetManager.Notfiy_TransmitterTransmitsPowerNowChanged](../Web/index.html#lookup=PowerNetManager.Notfiy_TransmitterTransmitsPowerNowChanged) · [PowerNetManager.UpdatePowerNetsAndConnections_First](../Web/index.html#lookup=PowerNetManager.UpdatePowerNetsAndConnections_First) · [CompPowerTrader.ReceiveCompSignal](../Web/index.html#lookup=CompPowerTrader.ReceiveCompSignal)

[[RW 19 - Power and utilities#19.01|Related investigation 19.01 · Trace grid split, reconnection and conduit destruction]]

## 55.07

- [x] **What happens to a powered appliance when its specific conduit disappears?**

1. A connector has a chosen transmitter even if there are other nearby conduits. Its own currently attached transmitter despawns or is deregistered.
2. The manager’s deregistration pipeline disconnects the transmitter’s attached children and queues them for reconnection. Power traders in the disconnected set get PowerOn set false. Connector reassignment later looks only when the connector is spawned and has no parent.
3. The chosen replacement is the nearest eligible transmitting building in the six-cell expanded search square, scored by squared distance. Attachments use the underlying wall cell as the search origin. On equal scores the first scanned eligible transmitter remains selected.

**Exceptions and recovery**  A transmitter with allowWireConnection false, a disabled transmitter or a disallowed net cannot be chosen. Finding no replacement leaves the connector parent null. Connecting a new transmitter does not itself prove enough generation or stored energy for the appliance to restart.

**Evidence**  `PowerNetManager.UpdatePowerNetsAndConnections_First, PowerConnectionMaker.DisconnectAllFromTransmitterAndSetWantConnect, PowerConnectionMaker.TryConnectToAnyPowerNet, PowerConnectionMaker.BestTransmitterForConnector, CompPower.ConnectToTransmitter, PowerNet.PowerNetTick`

[Trace in browser](../Web/chains.html#55.07) · [PowerNetManager.UpdatePowerNetsAndConnections_First](../Web/index.html#lookup=PowerNetManager.UpdatePowerNetsAndConnections_First) · [PowerConnectionMaker.DisconnectAllFromTransmitterAndSetWantConnect](../Web/index.html#lookup=PowerConnectionMaker.DisconnectAllFromTransmitterAndSetWantConnect) · [PowerConnectionMaker.TryConnectToAnyPowerNet](../Web/index.html#lookup=PowerConnectionMaker.TryConnectToAnyPowerNet) · [PowerConnectionMaker.BestTransmitterForConnector](../Web/index.html#lookup=PowerConnectionMaker.BestTransmitterForConnector) · [CompPower.ConnectToTransmitter](../Web/index.html#lookup=CompPower.ConnectToTransmitter) · [PowerNet.PowerNetTick](../Web/index.html#lookup=PowerNet.PowerNetTick)

[[RW 19 - Power and utilities#19.01|Related investigation 19.01 · Trace grid split, reconnection and conduit destruction]]

## 55.08

- [x] **Why can atomic refueling deliver material but leave a machine empty?**

1. An atomic refuelable needs a full amount and a pawn has received a queued multi-stack refuel job.
2. The job reserves the appliance and tries to reserve fuel entries. It recomputes the needed count, collects fuel, places it at the input and waits 240 ticks while touching the target. The finalization toil passes the placed things to CompRefuelable.Refuel.
3. That component checks total remaining item count before spending anything. If sufficient it consumes the needed units across stacks, clamps fuel to capacity and sends Refueled. Early check gates distinguish fully fueled, forbidden or disabled targets.

**Exceptions and recovery**  If someone removes a delivered ingredient and the final total is too low, the atomic branch logs and returns without spending the staged fuel. Thus delivered stacks do not imply a nonzero fuel level. The driver also checks allowAutoRefuel in a fail predicate even before finalization.

**Evidence**  `JobDriver_RefuelAtomic.TryMakePreToilReservations, JobDriver_RefuelAtomic.MakeNewToils, Toils_Haul.PlaceHauledThingInCell, Toils_Refuel.FinalizeRefueling, CompRefuelable.GetFuelCountToFullyRefuel, CompRefuelable.Refuel`

[Trace in browser](../Web/chains.html#55.08) · [JobDriver_RefuelAtomic.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_RefuelAtomic.TryMakePreToilReservations) · [JobDriver_RefuelAtomic.MakeNewToils](../Web/index.html#lookup=JobDriver_RefuelAtomic.MakeNewToils) · [Toils_Haul.PlaceHauledThingInCell](../Web/index.html#lookup=Toils_Haul.PlaceHauledThingInCell) · [Toils_Refuel.FinalizeRefueling](../Web/index.html#lookup=Toils_Refuel.FinalizeRefueling) · [CompRefuelable.GetFuelCountToFullyRefuel](../Web/index.html#lookup=CompRefuelable.GetFuelCountToFullyRefuel) · [CompRefuelable.Refuel](../Web/index.html#lookup=CompRefuelable.Refuel)

[[RW 19 - Power and utilities#19.05|Related investigation 19.05 · Measure automatic refueling, switching and repair]]

## 55.09

- [x] **Can a deconstructed fuelled appliance return unspent fuel as well as construction materials?**

1. A fuelled object is destroyed or deconstructed while it still has a nonzero fuel stat. Building leavings and the refuelable component both have access to destruction context.
2. General deconstruction runs the building cost leavings path. Separately CompRefuelable.PostDestroy checks for a previous map, non-Vanish destruction, exactly one allowable fuel def and zero initial fuel. It also skips mortar barrel logic under classic mortars.
3. If eligible, it rounds remaining fuel down, splits the returned item counts up to their stack limit and attempts nearby placement. This refund can occur independently of the construction-material fraction.

**Exceptions and recovery**  Fractional fuel is lost through flooring. An appliance with several accepted fuel defs, a definition starting with fuel, Vanish destruction or no previous map does not take this reconstruction branch. A power loss during normal fuel consumption uses a different RanOutOfFuel signal.

**Evidence**  `JobDriver_Deconstruct.FinishedRemoving, GenLeaving.DoLeavingsFor, CompRefuelable.PostDestroy, CompRefuelable.ConsumeFuel, CompRefuelable.Notify_RanOutOfFuel, GenPlace.TryPlaceThing`

[Trace in browser](../Web/chains.html#55.09) · [JobDriver_Deconstruct.FinishedRemoving](../Web/index.html#lookup=JobDriver_Deconstruct.FinishedRemoving) · [GenLeaving.DoLeavingsFor](../Web/index.html#lookup=GenLeaving.DoLeavingsFor) · [CompRefuelable.PostDestroy](../Web/index.html#lookup=CompRefuelable.PostDestroy) · [CompRefuelable.ConsumeFuel](../Web/index.html#lookup=CompRefuelable.ConsumeFuel) · [CompRefuelable.Notify_RanOutOfFuel](../Web/index.html#lookup=CompRefuelable.Notify_RanOutOfFuel) · [GenPlace.TryPlaceThing](../Web/index.html#lookup=GenPlace.TryPlaceThing)

[[RW 19 - Power and utilities#19.05|Related investigation 19.05 · Measure automatic refueling, switching and repair]]

