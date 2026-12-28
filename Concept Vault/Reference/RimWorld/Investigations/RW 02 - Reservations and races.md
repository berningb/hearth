# Reservations and races

<!-- chains start -->
**Follow the simulation**

- [[RW 49 - Storage and hauling#49.06|49.06 · Can two pawns claim the last shelf cell for different stacks?]]
- [[RW 52 - Orders and recovery#52.02|52.02 · What happens if a previously accepted order can no longer reserve its target?]]
- [[RW 52 - Orders and recovery#52.05|52.05 · Can a melee attacker change targets instead of waiting after path failure?]]
- [[RW 52 - Orders and recovery#52.07|52.07 · How does a forced reservation displace another worker?]]
- [[RW 52 - Orders and recovery#52.08|52.08 · Which claims disappear when a job ends on one of several maps?]]
- [[RW 52 - Orders and recovery#52.09|52.09 · How can a drafted move displace an allied pawn?]]
- [[RW 52 - Orders and recovery#52.11|52.11 · Does every hit make a worker reconsider its task?]]
- [[RW 71 - Job failure conditions#71.04|71.04 · Does an ordinary item use continue if the user is moved off its interaction cell during warmup?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - live|Related chapter]] · 9 of 9 resolved

## 02.01

- [x] **Race two pawns for one stack**

Ordinary HaulToCell initially reserves destination and source, each for one pawn and the whole target. A second ordinary hauler cannot get an identical respected reservation.

**Sources**  
JobDriver_HaulToCell.TryMakePreToilReservations / ReservationManager.CanReserve

> [!note]- Earlier observation
> The competing pawn’s actual reservation failed while the first pawn held an exclusive claim on the ten rice.

**Resolved** · Verified

## 02.02

- [x] **Split claims across partial stacks**

For claims on the same target/layer, both claimant limit and total reserved quantity must permit the new claim. An All claim consumes the whole stack for the check.

**Sources**  
ReservationManager.CanReserve / CanReserveStack

> [!note]- Earlier observation
> For a stack of ten and a two-pawn limit, reserving six left room for four. Requests for five or a mismatched one-pawn limit failed. Releasing the first claim restored ordinary eligibility.

**Resolved** · Verified

## 02.03

- [x] **Test simultaneous use of beds, workstations and interaction cells**

A bill job checks the workbench and its sittable or interaction spot. Beds use bed-specific availability and bed-slot assignment in addition to reservation checks.

A double bed is limited by its sleeping slot count and slot occupancy. A one-seat chair is reserved as an edifice, while an empty spot or multi-sittable edifice is reserved by individual cell. A job also rejects a seat if a neighboring reserved building uses the same interaction cell and its other reserver is spawned. A bench job claims its bench and then this seat or spot, so two different benches can still conflict.

**Sources**  
WorkGiver_DoBill.JobOnThing / RestUtility.IsValidBedFor / GetBedSleepingSlotPosFor  
RestUtility.IsValidBedFor, ReservationUtility.CanReserveSittableOrSpot, ReserveSittableOrSpot, JobDriver_DoBill.TryMakePreToilReservations

**Resolved** · Traced

## 02.04

- [x] **Remove a target mid-walk**

The haul driver fails when its source becomes destroyed or null. Navigation and physical interaction checks can independently end the approach.

**Sources**  
JobDriver_HaulToCell.MakeNewToils / Toils_Goto.GotoThing

> [!note]- Earlier observation
> The source disappeared at tick 253. At 260 the pawn had switched to wandering and the destination was free.

**Resolved** · Verified

## 02.05

- [x] **Block destination after pickup**

A blocked or disallowed storage cell can fail the carry step before placement. A different branch handles a failed or incomplete drop. Only that second branch explicitly searches again within the placement step.

**Sources**  
Toils_Haul.CarryHauledThingToCell, Toils_Haul.PlaceHauledThingInCell

> [!note]- Earlier observation
> Steel occupied the intended cell after pickup at 362. At 452 all ten rice were in the other storage cell.

**Resolved** · Verified

## 02.06

- [x] **Interrupt by injury, sleep, fire or mental break**

Job interruption policy determines whether claims persist: suspendable jobs can keep them on suspension, and regular ending requests release.

An incapacitating injury while carrying can end the active job with InterruptForced. Losing the ability to crawl while downed and out of bed stops the pather and jobs. A mental state only uses StopAll and attempts a nearby drop when its def sets stopsJobs. A force-wake state can separately end a sleeping job. The constant-tree fire branch starts with resume disabled, whereas a direct player order is rejected while a fire attachment remains. A schedule change alone does not release every reservation. A replacement job must win the decision and end or suspend the previous one. Ending a job with ordinary release clears its claims. A pause can explicitly retain them, and a carrying override can suppress the normal drop. Thus classify the stop reason and the cleanup flags before predicting what the next pawn can claim.

**Sources**  
Pawn_JobTracker.SuspendCurrentJob / EndCurrentJob  
Pawn_HealthTracker.CheckForStateChange, MentalStateHandler.TryStartMentalState, Pawn_JobTracker.JobTrackerTickInterval, IsCurrentJobPlayerInterruptible, Pawn_JobTracker.CleanupCurrentJob, Pawn_JobTracker.ShouldStartJobFromThinkTree

**Resolved** · Traced

## 02.07

- [x] **Compare forced and ordinary reservation conflicts**

A forced job that fails the ordinary claim retries eligibility while ignoring other reservations. If eligible it adds a claim and interrupts respected conflicting jobs on the same layer. Ignoring reservations does not bypass invalid targets or make a missing item available.

**Sources**  
ReservationManager.Reserve, ReservationManager.CanReserve, Pawn_JobTracker.EndCurrentOrQueuedJob

**Resolved** · Traced

## 02.08

- [x] **Reload with outstanding claims**

Saved reservations retain job and target references plus quantity and layer. Load cleanup removes records whose job reference resolves to null.

**Sources**  
ReservationManager.ExposeData / Reservation.ExposeData

> [!note]- Earlier observation
> The checkpoint taken during carriage preserved the destination claim, which cleared after delivery.

**Resolved** · Verified

## 02.09

- [x] **Check for stranded items or leaked claims**

End-of-job cleanup can drop carried things nearby and release by claimant and job. Placement has a separate last-resort destruction branch when it cannot store or haul aside.

Ending an ordinary job releases all claims tied to that pawn and job before attempting the carried-item drop. Near placement rates nearby cells in expanding radial passes. A full item cell is unusable unless it has a compatible nonfull stack. Rejecting storage is also unusable. Other rooms and doors are downgraded. If no candidate can take the remaining item, the drop can fail after all claims are already released.

**Sources**  
Pawn_JobTracker.CleanupCurrentJob / ReservationManager.ReleaseClaimedBy / Toils_Haul.PlaceHauledThingInCell  
Pawn_JobTracker.CleanupCurrentJob, ReservationManager.ReleaseClaimedBy, GenPlace.TryFindPlaceSpotNear, PlaceSpotQualityAt

> [!note]- Earlier observation
> After ordinary delivery and a separate replay from the carry phase, destination reservations cleared. An interrupted job could behave differently.

**Resolved** · Traced

