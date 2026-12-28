# Cross-system failure tests

<!-- chains start -->
**Follow the simulation**

- [[RW 72 - Sleep and survival#72.06|72.06 · Can a forced extinguish order retarget a nearby fire on the way to its original target?]]
- [[RW 72 - Sleep and survival#72.07|72.07 · How does extinguishing an ally differ from clearing a burning cell?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - live|Related chapter]] · 8 of 9 resolved

## 41.01

- [x] **Starve a kitchen with food present but unavailable**

The normal ingredient validator requires an eligible spawned item within the search radius that the pawn may reserve and is allowed to use. The colony inventory total does not satisfy those gates.

For the ordinary spawned ingredient path the squared distance must be strictly below the squared radius. A stack six cells away fails a radius of six even when allowed and unclaimed. At seven it passes this gate. A forbidden or exclusively claimed stack still fails. A failed ordinary search schedules another attempt 500–600 ticks later. A context-menu diagnosis can take a different path.

**Sources**  
WorkGiver_DoBill.TryFindBestIngredientsHelper  
WorkGiver_DoBill.TryFindBestIngredientsHelper, WorkGiver_DoBill.StartOrResumeBillJob

> [!note]- Earlier observation
> The fixed ingredient helper found ten rice, rejected them when forbidden or reserved, and succeeded after release. Nine candidates for ten required still returned false. This used the helper, not a complete cooking job.

**Resolved** · Traced

## 41.02

- [x] **Race builders and cooks for a scarce resource**

The ingredient validator checks reservations. A construction claim on shared material can remove it from a recipe search. The quantity and claimant limits matter before any pawn picks up the stack.

For a recipe actually consuming wood, the two searches can both see one stack before either claim is made. The building delivery validator requires the correct material, permission and automatic haul eligibility. The recipe validator checks reservation eligibility. A respected exclusive claim can therefore block the second worker even if some units would remain after consumption.

**Sources**  
WorkGiver_DoBill.TryFindBestIngredientsHelper, ReservationManager.CanReserve  
WorkGiver_ConstructDeliverResources.ResourceValidator_NewTemp, WorkGiver_DoBill.TryFindBestIngredientsHelper, JobDriver_HaulToContainer.TryMakePreToilReservations

**Resolved** · Traced

## 41.03

- [x] **Cut power to a hospital and freezer during a raid**

The cooler and powered hospital equipment depend on active power. A power interruption and the room temperature response are separate events. Stored meals then use their current temperature to determine rot rate.

A cooler skips its cooling logic when power is off. The food rate is zero below freezing, rises linearly from 0 to 10 °C and caps at one. If internal temperature spends equal intervals at 0 and 10 °C, accumulated rot corresponds to half the elapsed time at full rate. A blackout alone gives no room temperature curve. For a hospital bed linked to one powered vitals monitor, loss of power disables the facility. The monitor stops contributing its 0.07 tend quality offset, 0.02 immunity speed factor offset and 0.05 surgery success factor offset. The bed remains, and the cooler stops its own active transfer independently. The power checks do not require a raid flag.

**Sources**  
CompPowerTrader.PowerOn, GenTemperature.RotRateAtTemperature  
Building_Cooler.TickRare, GenTemperature.RotRateAtTemperature, CompRottable.TickInterval, CompFacility.CanBeActive, CompAffectedByFacilities.IsFacilityActive, Buildings_Misc.xml

**Resolved** · Traced

## 41.04

- [x] **Block a route while a rescuer carries a patient**

The bed transfer driver has a separate bed target and reservation step. Successfully reaching the patient only establishes the pickup leg.

Before pickup the driver checks if the bed can be reached. During transport it checks that the pawn is carrying the patient and that the bed remains usable. If rerouting fails, the normal path failure callback ends with ErroredPather, which leads to a 250-tick Wait on the ordinary job error path. The standard cleanup attempts a Near drop at the rescuer’s position if still carrying and no carry override applies. Near placement searches candidate cells out to 12.9 cells and can fail. The resulting cell depends on the surviving terrain and occupants.

**Sources**  
JobDriver_TakeToBed.TryMakePreToilReservations and MakeNewToils, Pawn_PathFollower.StartPath  
JobDriver_TakeToBed.MakeNewToils, Pawn_PathFollower.PatherFailed, JobDriver.Notify_PatherFailed, Pawn_JobTracker.EndCurrentJob, Pawn_JobTracker.CleanupCurrentJob, Pawn_CarryTracker.TryDropCarriedThing, GenPlace.TryFindPlaceSpotNear

**Resolved** · Traced

## 41.05

- [x] **Destroy a workshop while ingredients are reserved**

The recipe job returns Incompletable when its building target is no longer spawned. The work step separately checks contact and placed ingredients. A work interruption need not imply a failed ingredient search.

The driver treats an unspawned building target as Incompletable. When the current job ends normally through EndCurrentJob the cleanup call requests release, and CleanupCurrentJob clears reservations for that job. This differs from pausing a job in a path that explicitly retains claims. Releasing a reservation does not consume its material.

**Sources**  
JobDriver_DoBill.MakeNewToils  
JobDriver_DoBill.MakeNewToils, Pawn_JobTracker.EndCurrentJob, Pawn_JobTracker.CleanupCurrentJob

**Resolved** · Traced

## 41.06

- [x] **Interrupt caravan packing with a mental break**

Caravan formation supports removing an individual member and stopping the entire formation through separate methods. A lost packer and a cancelled departure are distinguishable outcomes.

Item gathering has a matching paused state. The mental-state trigger moves gathering to that state and ends group jobs. The no-mental-state trigger returns to the gathering phase and again ends current jobs. This resumes the phase with new jobs instead of resuming each pawn at its previous carry step.

**Sources**  
CaravanFormingUtility.RemovePawnFromCaravan and StopFormingCaravan  
LordJob_FormAndSendCaravan.CreateGraph, LordJob_FormAndSendCaravan.PauseTransition, LordJob_FormAndSendCaravan.UnpauseTransition

**Resolved** · Traced

## 41.07

- [x] **Remove the last eligible worker from a production chain**

Work-giver eligibility and the bill’s allowed starter are separate checks. An unfinished product can also carry an existing creator restriction. Replacing a specialist with any idle worker may leave the chain stalled.

A bound unfinished product requires the bound worker, a reservable reachable product and permission to use it. A replacement who can start an equivalent new bill does not thereby acquire this specific product. Test eligibility on the bill and the binding separately when diagnosing an idle bench.

**Sources**  
JobGiver_Work.PawnCanUseWorkGiver, WorkGiver_DoBill.ClosestUnfinishedThingForBill and StartOrResumeBillJob  
WorkGiver_DoBill.StartOrResumeBillJob, WorkGiver_DoBill.FinishUftJob, Bill.PawnAllowedToStartAnew

**Resolved** · Traced

## 41.08

- [x] **Compare fire response during sleep, drafting and medical care**

Fire detection, the work-giver check and whether another pawn is handling a fire are separate steps. The same hazard can produce different job counts.

A distant fire beyond squared distance 225 has an extra reservation check. An ordinary request also checks whether it is already handled. A fire on another pawn can receive a proximity exception outside the home area. None of these checks alone orders a sleeping, drafted or tending pawn to abandon the current job. On an ordinary job search, queued orders precede the drafted branch, which can return Wait_Combat before emergency work. A laying pawn with lookForOtherJobs enabled requests an override at its 211-tick hash interval. The tend wait checks patient reach and other driver failures but does not itself run that laying-pawn override. An outside interrupt or later job choice is a different route into emergency work.

**Sources**  
FireWatcher.UpdateObservations, WorkGiver_FightFires.HasJobOnThing and FireIsBeingHandled  
WorkGiver_FightFires.HasJobOnThing, WorkGiver_FightFires.FireIsBeingHandled, Humanlike.xml, JobGiver_Orders.TryGiveJob, Toils_LayDown.LayDown, JobDriver_TendPatient.MakeNewToils, Pawn_JobTracker.CheckForJobOverride

**Resolved** · Traced

## 41.09

- [ ] **Track colony recovery after simultaneous food and labor losses**

A combined loss changes food availability, available labor and potentially the storyteller’s threat calculation. Tracking wealth alone misses those distinct effects.

The threat score uses a wealth curve plus separate pawn contributions. Adaptation is blended from one toward the watcher factor using the difficulty setting. The result is multiplied by difficulty threat scale and a days-since-settlement factor, then clamped between the global minimum and 10,000. Losing a cook can reduce labor immediately without an equivalent proportional drop in threats.

**Sources**  
StorytellerUtility.DefaultThreatPointsNow, WealthWatcher.WealthTotal, JobGiver_Work.TryIssueJobPackage  
StorytellerUtility.DefaultThreatPointsNow, StorytellerUtility.GlobalPointsMin

**Still open**  
The recovery trajectory depends on the remaining roster, food and next event sequence.

