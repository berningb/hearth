# Power and utilities

<!-- chains start -->
**Follow the simulation**

- [[RW 55 - Construction and utilities#55.06|55.06 · Why does changing a power switch update an entire circuit instead of only one device?]]
- [[RW 55 - Construction and utilities#55.07|55.07 · What happens to a powered appliance when its specific conduit disappears?]]
- [[RW 55 - Construction and utilities#55.08|55.08 · Why can atomic refueling deliver material but leave a machine empty?]]
- [[RW 55 - Construction and utilities#55.09|55.09 · Can a deconstructed fuelled appliance return unspent fuel as well as construction materials?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 43 - Work and machines#43.06|43.06 · What does a breakdown repair consume when the attempt fails?]]
- [[RW new 47 - Expansion mechanics#47.04|47.04 · What happens to the neural supercharger after use, and what pauses its recharge?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - colony|Related chapter]] · 6 of 7 resolved

## 19.01

- [x] **Trace grid split, reconnection and conduit destruction**

Despawning a transmitter queues deregistration, and transmission changes queue deregistration and registration. Power connectivity is updated through a delayed network pass.

Transmitter removal and transmission-state changes queue a network update. The first-phase rebuild processes power networks and connector registrations before consumption can be interpreted on the new topology. Deregistration destroys the old network at the recorded position, disconnects its children with a new want-connect request, then resets the removed transmitter. On registration adjacent cardinal networks are invalidated, and the reconstruction pass creates nets at affected cells before connectors attach. A severed branch can remain a separate grid if it has surviving transmitters.

**Sources**  
PowerNetManager.Notify_TransmitterDespawned; Notfiy_TransmitterTransmitsPowerNowChanged; UpdatePowerNetsAndConnections_First  
PowerNetManager.Notify_TransmitterDespawned, PowerNetManager.Notfiy_TransmitterTransmitsPowerNowChanged, PowerNetManager.UpdatePowerNetsAndConnections_First, PowerNetManager.Notify_TransmitterDespawned, PowerNetManager.UpdatePowerNetsAndConnections_First, PowerNetManager.TryCreateNetAt, PowerConnectionMaker.DisconnectAllFromTransmitterAndSetWantConnect

**Resolved** · Traced

## 19.02

- [x] **Measure generator output under wind, eclipse and fuel changes**

Wind turbines cache output after checking their wind path and apply a 20% per-obstacle reduction rule. Solar output has a roof factor and responds to sky glow. Fuel generators gate production on available fuel.

A roofed solar tile enters the panel's roof-factor calculation. An eclipse changes environmental glow, while a fuel consumer can independently stop the output of a generator. These three cases act through separate inputs and can coexist. Solar output is rated daytime capacity times current sky glow times unroofed footprint fraction. A quarter-roofed panel at 0.8 glow outputs 60% of rating. Eclipse sky target is zero. Wind multiplies its base by wind speed capped at 1.5 and loses 20% of that result per blocked cell, floored at zero. Two blocked cells at wind 1.2 yield 72% of base power. Breakdown, fuel exhaustion, switching and unpowered state can separately override desired output to zero.

**Sources**  
CompPowerPlantWind; CompPowerPlantSolar.DesiredPowerOutput; CompPowerPlantSolar.RoofedPowerOutputFactor; CompPowerPlant  
CompPowerPlantSolar.DesiredPowerOutput, CompPowerPlantWind.DesiredPowerOutput, CompPowerPlant, CompPowerPlantSolar.RoofedPowerOutputFactor, CompPowerPlantWind.CompTick, CompPowerPlant.UpdateDesiredPowerOutput, GameCondition_NoSunlight.SkyTarget

**Resolved** · Traced

## 19.03

- [x] **Test battery charge, discharge, shorts and overload conditions**

Standard batteries hold 600 watt-days and charge at 50% efficiency, with up to 5 W self-discharge. Whether a short drains storage is controlled separately by the short-circuit event.

EMP-stunned batteries contribute zero to the network's CurrentStoredEnergy read. Their charge is stored per battery, so reading zero from a disabled network does not by itself establish that every battery discharged. Battery charge applies storage efficiency to incoming energy. Draw subtracts directly and is clamped at zero on underflow. Self-discharge is 5 W converted per tick while charged. An incident short on a selected conduit drains its entire network if any battery stores more than 20 Wd. Flame radius is clamp(0.05 × sqrt(total Wd), 1.5, 14.9). With 6,400 Wd the radius is 4 and the separate bomb radius is 1.2 because flame radius exceeds 3.5.

**Sources**  
CompPowerBattery.AddEnergy; CompPowerBattery; Buildings_Power.xml; IncidentWorker_ShortCircuit  
PowerNet.CurrentStoredEnergy, CompPowerBattery.AddEnergy, IncidentWorker_ShortCircuit, CompPowerBattery.AddEnergy, CompPowerBattery.DrawPower, ShortCircuitUtility.DrainBatteriesAndCauseExplosion, IncidentWorker_ShortCircuit.TryExecuteWorker

**Resolved** · Traced

## 19.04

- [x] **Follow brownouts and device restart order**

Power shortages can switch off randomly chosen consumers. Recovery retries eligible waiting consumers at 200 divided by the waiting count, floored to 30 ticks.

On deficit or an electricity disable, the network selects random powered consumers every 20 ticks and attempts max(1, round(5% of candidates)) shutdowns. Restart candidates are unpowered, requested on and unbroken. Every max(30, floor(200 / candidates)) ticks, it attempts the same 5% minimum-one random selection and checks remaining energy after each start. A battery-backed grid with at least 0.1 stored energy keeps a 5-unit margin before trying restarts.

**Sources**  
PowerNet.PowerNetTick  
PowerNet.PowerNetTick

**Resolved** · Traced

## 19.05

- [x] **Measure automatic refueling, switching and repair**

Refueling configuration defines capacity and automatic refill behavior. A refuel job still checks a viable resource and target. Switching power off and repair are separate job paths.

Refuel, flick and repair have separate job checks. A fuel decision requires a usable fuel target, so forbidding the only fuel stock can suspend refueling while switching or repairing the same machine is still available. Target fuel is clamped to capacity. Automatic work requires fuel/target at or below the autofuel threshold and a positive target that is not effectively full. Burning, a switch set off, pending flick or pending deconstruction suppress automatic refueling. Forced work bypasses automatic eligibility but still requires compatible reachable fuel and can fail faction, cooldown or no-top-up checks. A flick job needs a Flick designation and a reservation. Repair checks RepairUtility, the player's home area, a reservation, and absence of deconstruct or applicable mine designations. These choices do not depend on a valid fuel source. Refuel requires separately finding reachable compatible allowed fuel.

**Sources**  
CompRefuelable; WorkGiver_Refuel; WorkGiver_Flick; WorkGiver_Repair, WorkGiver_Refuel.HasJobOnThing, WorkGiver_Flick.HasJobOnThing, WorkGiver_Repair.HasJobOnThing  
WorkGiver_Refuel.HasJobOnThing, WorkGiver_Flick.HasJobOnThing, WorkGiver_Repair.HasJobOnThing, CompRefuelable.TargetFuelLevel, CompRefuelable.ShouldAutoRefuelNow, CompRefuelable.ShouldAutoRefuelNowIgnoringFuelPct, RefuelWorkGiverUtility.CanRefuel, WorkGiver_Flick.HasJobOnThing, WorkGiver_Repair.HasJobOnThing, RefuelWorkGiverUtility.FindBestFuel

**Resolved** · Traced

## 19.06

- [ ] **Test cooler exhaust, freezer insulation and heat waves**

Coolers need two passable sides. At 26 °C exhaust and 0 °C cold side, their compression factor is 0.8. Active heat exhaust is 1.25 times the magnitude of requested cooling energy.

The cooler does no transfer when either facing cell is impassable. Its cooling multiplier falls to zero when the exhaust penalty reaches 130 and its hot-side heat push uses 1.25 times transferred energy. Sealing the exhaust can therefore remove cooling even with power available. Cooler penalty uses max(hot side − cold side, hot side − 40). For cold 0 °C and exhaust 65 °C, the heat penalty halves transfer before room size and target limits. Inside-room change is energy per rare tick divided by room cell count and clamped at the target. Outdoors-facing cold rooms get zero change. A successful change pushes 1.25 times available cooling energy at the exhaust and uses high power. For cold side 0 °C and exhaust 170 °C the penalty exceeds 130 and the transfer becomes zero. A heat wave can push a poorly vented exhaust toward that branch while a vented exhaust can keep extracting. Target clamping uses the cold room's size, while separate roof and wall heat terms continue between cooler updates.

**Sources**  
Building_Cooler.TickRare; RoomTempTracker.EqualizeTemperature  
Building_Cooler.TickRare, GenTemperature.ControlTemperatureTempChange, Building_Cooler.TickRare, GenTemperature.ControlTemperatureTempChange, Building_Cooler.TickRare, GenTemperature.ControlTemperatureTempChange, RoomTempTracker.EqualizeTemperature

**Still open**  
Exact coupled time series requires specific room geometry, heat wave profile and scheduled update phases.

## 19.07

- [x] **Trace network-dependent defenses and production failures**

A production gate can reject an unpowered workstation even when its recipe and ingredients qualify. Turret power state likewise gates its attack path independently of target reachability.

Power availability is read by the turret and the bill path independently. Losing power can stop automatic aim or bill work without destroying the target or removing the bill from the bench's stack. An inactive, unmanned, stunned or unspawned turret bypasses verb ticking and clears current target and warmup. This does not establish that a projectile already launched will disappear. A running bill separately tests CurrentlyUsableForBills and whether its building target is spawned. An inactive powered turret skips its normal verb tick, clears its current target and resets warmup to zero. ResetCurrentTarget does not reset the cooldown counter. Active idle targeting checks use a 15-tick hash interval once cooldown has elapsed. A bench which does not allow unpowered operation separately fails its bill usability gate when its power component is missing or off. A bound unfinished product still belongs to its bound worker.

**Sources**  
WorkGiver_DoBill; Building_TurretGun; CompPowerTrader.PowerOn  
Building_TurretGun.Tick, WorkGiver_DoBill.JobOnThing, CompPowerTrader.PowerOn, Building_TurretGun.Tick, Building_TurretGun.ResetCurrentTarget, JobDriver_DoBill.MakeNewToils, Building_TurretGun.ResetCurrentTarget, Building_TurretGun.Active, Building_WorkTable.UsableForBillsAfterFueling, WorkGiver_DoBill.StartOrResumeBillJob

**Resolved** · Traced

