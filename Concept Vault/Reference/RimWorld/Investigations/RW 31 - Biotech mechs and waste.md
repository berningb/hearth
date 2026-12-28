# Biotech mechs and waste

<!-- chains start -->
**Follow the simulation**

- [[RW 54 - Expansion interactions#54.06|54.06 · What does Biotech pollution do to Odyssey catches?]]
- [[RW 60 - Coordination and ownership#60.02|60.02 · Which mechs stay controlled when apparel reduces bandwidth?]]
- [[RW 60 - Coordination and ownership#60.03|60.03 · Why can an active mech bill pause while another still fits?]]
- [[RW 60 - Coordination and ownership#60.04|60.04 · How does losing a control group move its members?]]
- [[RW 60 - Coordination and ownership#60.05|60.05 · How can a single escort order change a departing caravan?]]
- [[RW 60 - Coordination and ownership#60.06|60.06 · How do imprisonment, manual disconnection and mechlink removal differ?]]
- [[RW 64 - Knowledge and unlocks#64.05|64.05 · How does analyzing a Biotech signal chip unlock the next research tier without using the chip up?]]
- [[RW 64 - Knowledge and unlocks#64.06|64.06 · Why does finishing mechtech send a boss warning before any boss appears?]]
- [[RW 70 - Expansion devices and rescue#70.03|70.03 · How does a Biotech subcore scanner choose an occupant, consume ingredients and create a core?]]
- [[RW 71 - Job failure conditions#71.02|71.02 · Can a disabled mech still be delivered to a charger after it despawns into a colonist's carry slot?]]
- [[RW 71 - Job failure conditions#71.03|71.03 · Why can a wastepack loading job succeed with empty space still in the atomizer?]]
- [[RW 81 - Expansion encounters#81.11|81.11 · What happens after a colony mech loses effective control, and can it pull nearby mechs into a feral event?]]
- [[RW 81 - Expansion encounters#81.12|81.12 · How does a warqueen release war urchins and what happens to them when the carrier is destroyed?]]
- [[RW 81 - Expansion encounters#81.13|81.13 · How does warqueen steel autofill select a hauling job and why can its low-resources warning stay on?]]
- [[RW 83 - Transfer and ownership rules#83.08|83.08 · Why does cancelling a gestator bill return materials during gathering but destroy an unreleased finished mech?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 47 - Expansion mechanics#47.06|47.06 · What stops a Polux tree from cleaning pollution, and does it make wastepacks?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - mechs|Related chapter]] · 7 of 7 resolved

## 31.01

- [x] **Trace mechanitor creation, bandwidth and control range**

A mechlink establishes mechanitor eligibility. Bandwidth includes active overseen mechs and reserved gestations. The separate direct-command gate checks bounds on the held map of the overseer and squared horizontal distance strictly below 620.01 (24.9 cells).

For a valid cell offset 24,6, squared horizontal distance is 612 and the command passes the distance test. Offset 24,7 gives 625 and fails. The check is centered on the overseer's position.

**Sources**  
MechanitorUtility.IsMechanitor / CanControlMech and Pawn_MechanitorTracker.UsedBandwidth / CanCommandTo  
Pawn_MechanitorTracker.CanCommandTo

**Resolved** · Traced

## 31.02

- [x] **Test command groups, zones, drafted actions and controller loss**

A mech's work mode comes from its assigned control group. Direct commands use the overseer's command gate. Bandwidth reductions can disconnect assigned mechs.

Removing the link explicitly deletes each direct Overseer relation before dynamic components refresh. Changing bandwidth instead recomputes the controlled list from ordered assignments. These events act on different state. GetMechWorkMode resolves the control group through the direct Overseer relation and returns null without a group. The departure warning checks spawned, non-downed, non-Escort mechs on the same map. Confirming sets each affected group to Escort, which can also influence other group members. Adding a mech to a group removes it from its previous group, then updates its work mode, wakes it and checks for job override. Leaving Recharge interrupts an active charge job. Map allowed-area restrictions are a separate player-settings rule and can be suppressed when under a lord or with a host faction. An ordinary direct-command target must be in the overseer's held map bounds and have squared distance below 620.01. Losing a mechlink removes overseer relations; imprisoning a controller instead undrafts their mechs and switches groups to SelfShutdown. Mechlink removal removes all overseer relations and updates dynamic components. Prisoner status instead undrafts the existing overseen mechs and sets every control group to SelfShutdown. A mech's effective mode comes from the current group, so removing the entire overseer relation differs from retaining it under restricted control.

**Sources**  
MechanitorUtility.GetMechWorkMode / GetMechControlGroup and Pawn_MechanitorTracker.Notify_MechlinkRemoved  
Pawn_MechanitorTracker.Notify_MechlinkRemoved / Notify_BandwidthChanged / MechanitorUtility.GetMechWorkMode / GetMechControlGroup / GetOverseer, MechanitorControlGroup.Assign and SetWorkModeForPawn, Pawn_PlayerSettings.RespectsAllowedArea, Pawn_MechanitorTracker.CanCommandTo, Notify_MechlinkRemoved and Notify_ChangedGuestStatus, Pawn_MechanitorTracker.Notify_MechlinkRemoved, Notify_ChangedGuestStatus, MechanitorUtility.GetMechWorkMode and GetMechControlGroup

**Resolved** · Traced

## 31.03

- [x] **Run gestation, interruption, resurrection and repair**

Power and the bound mechanitor's state gate forming. Resurrection uses dedicated recipes that require a mech corpse and matching gestator tier.

A powered gestator calls BillTick only while an active bill exists and its bound pawn is alive and unsuspended. Restoring power can resume the same bill when the pawn is valid. A different pawn at the controls cannot bypass a dead binding. The forming completion callback creates a pawn, clears the gestator's ingredient container, adds the product, then generates waste based on its WastepacksPerRecharge stat. EjectContents explicitly destroys a pawn in the gestator before ejecting other contents. Power loss or a suspended/dead bound controller stops BillTick. Completion creates the mech inside the gestator, replaces stored ingredients and produces waste based on its recharge stat. A forced ejection destroys a contained pawn before normal contents ejection. Resurrection picks reachable nonforbidden corpses allowed by that specific recipe and additionally checks bandwidth based on the corpse's pawn. Field repair instead loops RepairTick at round(120 / MechRepairSpeed) intervals until CanRepair becomes false. A gestator ticks its active bill only while powered and its bound pawn exists, is alive and is not suspended. Field repair instead waits round(120 / MechRepairSpeed) ticks between MechRepairUtility.RepairTick calls, and succeeds when CanRepair becomes false. Corpse resurrection selects a separate bill path and requires a corpse in the gestator.

**Sources**  
Building_MechGestator.BoundPawnStateAllowsForming / Tick and Recipes_MechResurrection.xml  
Building_MechGestator.Tick / BoundPawnStateAllowsForming / Building_MechGestator.Notify_FormingCompleted / EjectContents, Building_MechGestator.Tick, Notify_FormingCompleted and EjectContents, Bill_ResurrectMech.AllAvailableResurrectionCorpses, Pawn_MechanitorTracker.HasBandwidthToResurrect, JobDriver_RepairMech.MakeNewToils, Building_MechGestator.BoundPawnStateAllowsForming and Tick, JobDriver_RepairMech.MakeNewToils, Recipes_MechResurrection.xml, Bill_ResurrectMech

**Resolved** · Traced

## 31.04

- [x] **Measure energy drain, charger choice and waste per cycle**

A working mech loses a base 10 energy per day versus 3 when idle. Standard charging adds about 50 per day. The charger's waste progress scales with the energy restored and the mech's WastepacksPerRecharge stat.

Waste per active charge tick equals WastepacksPerRecharge times 0.00083333335 divided by maximum energy. At a cycle threshold the accumulator waits if waste remains in the inner container. CanPawnChargeCurrently rejects a full waste container. Need intervals divide daily energy change by 400. In the ordinary active 1× case an interval removes 0.025 energy, while idle removes 0.0075. Self-shutdown instead gains 0.0025 and clears at 15 energy or when charging. Autonomous charging searches for the closest reachable and reservable compatible charger, excluding forbidden or full ones. Basic accepts Light while Standard accepts Medium, Heavy and UltraHeavy. Both restore 0.00083333335 per powered tick. A charge restores 50 energy per 60,000 uninterrupted ticks and accumulates WastepacksPerRecharge × energy restored divided by maximum energy. The job stops at the group-dependent limit.

**Sources**  
Need_MechEnergy.FallPerDay and Building_MechCharger.ChargePerTick / WasteProducedPerTick / CanPawnChargeCurrently  
Building_MechCharger.WasteProducedPerTick / Tick / CanPawnChargeCurrently, Need_MechEnergy.NeedInterval / JobGiver_GetEnergy_Charger.GetClosestCharger / JobGiver_GetEnergy.GetMaxRechargeLimit / JobDriver_MechCharge.MakeNewToils / Building_MechCharger.Tick / Buildings_Rechargers.xml

**Resolved** · Traced

## 31.05

- [x] **Trace pollution spread, cleanup, freezing and disposal**

Map pollution spread prioritizes cells around the origin. Cleanup jobs target polluted cells. A powered atomizer consumes one pack per 30,000 ticks and retains partial progress when power stops.

Map spread passes an optional adjacent-cell validator into growth and defaults to four cells. This applies to local terrain, so put a rupture on an all-clean footprint to distinguish the source's requested count from eligibility of its neighboring cells. The Wastepack definition requests six local cells per dissolution. Stored freezing suppresses rot progress through the ambient-temperature multiplier. On the planet layer, adding 0.25 to a tile at 0.9 clamps it to 1 and recursively attempts to assign the remaining 0.15 at another eligible tile. When the selected tile has a loaded map the code also increases map pollution toward the updated tile percentage. Each wastepack specifies 8 days between dissolutions, 0.5 indoor rate and double rain rate. At fixed conditions this gives 16 days indoors and 4 while rained on, with progression stopped at 0 C or below. A dissolution pollutes six map cells or adds 0.0005 pollution to a world tile before water's eightfold modifier. Damage can also release tox gas, independent of dissolution.

**Sources**  
Verse.PollutionUtility.GrowPollutionAt and Verse.PollutionGrid, JobDriver_ClearPollution.CanUnpollute and CompAtomizer.TicksPerAtomize  
PollutionUtility.GrowPollutionAt, Items_Resource_Manufactured.xml / CompRottable.TickInterval / WorldPollutionUtility.PolluteWorldAtTile / FindBestTileToPollute, Items_Resource_Manufactured.xml, CompDissolution.IsFrozen and DissolutionIntervalTicks, CompDissolutionEffect_Pollution.DoDissolutionEffectMap and DoDissolutionEffectWorld

**Resolved** · Traced

## 31.06

- [x] **Test toxic adaptation and retaliation for dumping**

A spawned eligible pawn on polluted ground can gain PollutionStimulus on a 60-tick hash check. Insects spawning from a tunnel in polluted terrain have a separate pollution check.

A pawn in a carrier fails the spawned requirement for the ground-stimulus path. A spawned eligible pawn on polluted terrain can acquire the stimulus at its staggered 60-tick check only if it lacks the hediff. The pollution retaliation quest requires a suitable map and a supplied hostile non-player faction above tech level 2. The root rolls a delay, waits for a player home map, and sends one to three drop groups using its threat-point-to-waste-pack curve. The pod count divides the quantity into equal integer stacks, so some remainder can be discarded. Total antitoxic lungs adds 1 to ToxicEnvironmentResistance and declares tox-gas immunity separately. Goodwill losses from waste disposal are batched by world tile and scale with pack count and distance to the affected settlement. After the adjustment, retaliation checks outside player territory, hostile faction, an eligible player home map and a roll equal to loss magnitude divided by 100 capped at 1.

**Sources**  
Verse.PollutionUtility.Notify_TunnelHiveSpawnedInsect and Verse.PollutionUtility.PawnPollutionTickInterval  
PollutionUtility.PawnPollutionTickInterval / StimulatedByPollution, QuestNode_Root_PollutionRetaliation.TestRunInt / RunInt / IsValidFaction, GeneDefs_Health.xml, CompDissolutionEffect_Goodwill.WorldUpdate and TriggerRetaliationEvent, QuestNode_Root_PollutionRetaliation.TestRunInt

**Resolved** · Traced

## 31.07

- [x] **Run boss calls, waves, rewards and unlocks**

A summon job requires a reachable reservable usable caller. The boss group worker checks availability, marks the group called, then creates its quest. The group tracker receives boss death notifications.

A second call 119,999 ticks after the previous call fails the cooldown. At 120,000 ticks it passes that check and can still fail if a group is pending. Resolution gives the quest a wave number and a map along with group and reward definitions. An incoming group still blocks a call after its 120,000-tick cooldown. The separate summon-now gate rejects a map with a trade, visit or bestowing lord. The resolve method records the call and starts the group's quest with the caller-selected wave. The worker blocks new calls within 120,000 ticks of the prior group or when another is pending. It forwards group, map, wave index and reward into the quest. Diabolus, War Queen and Apocriton define SignalChip, PowerfocusChip and NanostructuringChip rewards respectively. Their chip requirements gate the subsequent mech research projects, while the boss manager records the first kill separately by BossDef.

**Sources**  
CallBossgroupUtility.TryStartSummonBossgroupJob and BossgroupWorker.CanResolve / Resolve and GameComponent_Bossgroup.Notify_PawnKilled  
BossgroupWorker.CanResolve / Resolve, BossgroupWorker.CanResolve / ShouldSummonNow / Resolve, Bossgroups.xml, BossgroupWorker.CanResolve and Resolve, GameComponent_Bossgroup.Notify_PawnKilled, ResearchProjects_Mechanitor.xml

**Resolved** · Traced

