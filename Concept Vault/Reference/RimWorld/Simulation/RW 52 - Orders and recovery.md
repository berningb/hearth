# Orders and recovery

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 52 - Orders and recovery#52.01|52.01 · Why can replacing an order lose the old queue even when the new job fails?]]
- [[RW 52 - Orders and recovery#52.02|52.02 · What happens if a previously accepted order can no longer reserve its target?]]
- [[RW 52 - Orders and recovery#52.03|52.03 · What wins when a target vanishes just as a step could finish?]]
- [[RW 52 - Orders and recovery#52.04|52.04 · Why can two interruption paths cause different waits?]]
- [[RW 52 - Orders and recovery#52.05|52.05 · Can a melee attacker change targets instead of waiting after path failure?]]
- [[RW 52 - Orders and recovery#52.06|52.06 · Can turning off work leave the pawn doing it?]]
- [[RW 52 - Orders and recovery#52.07|52.07 · How does a forced reservation displace another worker?]]
- [[RW 52 - Orders and recovery#52.08|52.08 · Which claims disappear when a job ends on one of several maps?]]
- [[RW 52 - Orders and recovery#52.09|52.09 · How can a drafted move displace an allied pawn?]]
- [[RW 52 - Orders and recovery#52.10|52.10 · What happens to queued orders when a pawn jumps?]]
- [[RW 52 - Orders and recovery#52.11|52.11 · Does every hit make a worker reconsider its task?]]
- [[RW 52 - Orders and recovery#52.12|52.12 · Why can a pawn reserve a work target then carry something else first?]]

## 52.01

- [x] **Why can replacing an order lose the old queue even when the new job fails?**

1. An interruptible pawn receives an immediate order. The tracker marks the new job player-forced. An equivalent current job returns success immediately.
2. Unless the current job must finish first, an immediate order or an idle pawn enters the replace branch. It clears queued orders before testing the new reservations.
3. Success puts the order at the front and requests interruption or an override. Cleanup of the old queue has already released its claims.

**Exceptions and recovery**  A failed reservation clears the new job’s claims and returns false. There is no restoration of the discarded queue. A queued append to a busy pawn instead tests before appending.

**Evidence**  `Pawn_JobTracker.TryTakeOrderedJob, JobQueue.Clear, QueuedJob.Cleanup`

[Trace in browser](../Web/chains.html#52.01) · [Pawn_JobTracker.TryTakeOrderedJob](../Web/index.html#lookup=Pawn_JobTracker.TryTakeOrderedJob) · [JobQueue.Clear](../Web/index.html#lookup=JobQueue.Clear) · [QueuedJob.Cleanup](../Web/index.html#lookup=QueuedJob.Cleanup)

[[RW 01 - Pawn decisions#01.04|Related investigation 01.04 · Test forced orders, queued orders and drafting]]

## 52.02

- [x] **What happens if a previously accepted order can no longer reserve its target?**

1. A queued job is selected. Earlier acceptance did not guarantee that it can still begin.
2. StartJob constructs the driver and asks it to make its pre-work reservations before setting up the steps.
3. A failed queued or explicitly fallible attempt ends as QueuedNoLongerValid. Ordinary end processing clears claims and can seek another job.

**Exceptions and recovery**  An unexpected failure for a fresh, non-fallible job instead reports Errored. With automatic restart enabled that branch starts Wait for 250 ticks. Neither branch promises a retry of the same order.

**Evidence**  `Pawn_JobTracker.StartJob, Pawn_JobTracker.EndCurrentJob, Pawn_JobTracker.CleanupCurrentJob`

[Trace in browser](../Web/chains.html#52.02) · [Pawn_JobTracker.StartJob](../Web/index.html#lookup=Pawn_JobTracker.StartJob) · [Pawn_JobTracker.EndCurrentJob](../Web/index.html#lookup=Pawn_JobTracker.EndCurrentJob) · [Pawn_JobTracker.CleanupCurrentJob](../Web/index.html#lookup=Pawn_JobTracker.CleanupCurrentJob)

[[RW 02 - Reservations and races#02.04|Related investigation 02.04 · Remove a target mid-walk]]

## 52.03

- [x] **What wins when a target vanishes just as a step could finish?**

1. The driver checks its job-wide failure list and the current step’s end conditions.
2. It evaluates global delegates in order. The first result other than Ongoing ends the job and returns immediately. Only a still-running job reaches the step-specific list.
3. Ordinary end processing notifies the lord, releases claims, runs driver finish actions and cleans the active step. The carry rule decides whether to attempt a nearby drop.

**Exceptions and recovery**  An exception during the checks enters explicit error recovery. Exceptions in individual global finish actions are logged separately so later finish actions can still run.

**Evidence**  `JobDriver.CheckCurrentToilEndOrFail, JobDriver.EndJobWith, Pawn_JobTracker.CleanupCurrentJob, JobDriver.Cleanup`

[Trace in browser](../Web/chains.html#52.03) · [JobDriver.CheckCurrentToilEndOrFail](../Web/index.html#lookup=JobDriver.CheckCurrentToilEndOrFail) · [JobDriver.EndJobWith](../Web/index.html#lookup=JobDriver.EndJobWith) · [Pawn_JobTracker.CleanupCurrentJob](../Web/index.html#lookup=Pawn_JobTracker.CleanupCurrentJob) · [JobDriver.Cleanup](../Web/index.html#lookup=JobDriver.Cleanup)

[[RW 01 - Pawn decisions#01.05|Related investigation 01.05 · Interrupt a job at every stage and track cleanup]]

## 52.04

- [x] **Why can two interruption paths cause different waits?**

1. An ordinary path failure reaches the base driver, or an exception occurs inside a job condition.
2. The base path failure ends with ErroredPather. Normal automatic restart selects a 250-tick Wait. A thrown condition uses the error utility instead.
3. The utility ends any current job with automatic restart suppressed and explicitly starts a 150-tick Wait. These are requested durations, not observed idle times.

**Exceptions and recovery**  If recovery itself reenters the utility, the guard refuses another recovery launch. A pawn without a job tracker cannot enter the wait. Ordinary invalidation is a separate path.

**Evidence**  `JobDriver.Notify_PatherFailed, JobDriver.CheckCurrentToilEndOrFail, Pawn_JobTracker.EndCurrentJob, JobUtility.TryStartErrorRecoverJob`

[Trace in browser](../Web/chains.html#52.04) · [JobDriver.Notify_PatherFailed](../Web/index.html#lookup=JobDriver.Notify_PatherFailed) · [JobDriver.CheckCurrentToilEndOrFail](../Web/index.html#lookup=JobDriver.CheckCurrentToilEndOrFail) · [Pawn_JobTracker.EndCurrentJob](../Web/index.html#lookup=Pawn_JobTracker.EndCurrentJob) · [JobUtility.TryStartErrorRecoverJob](../Web/index.html#lookup=JobUtility.TryStartErrorRecoverJob)

[[RW 01 - Pawn decisions#01.06|Related investigation 01.06 · Measure job failure retries and cooldowns]]

## 52.05

- [x] **Can a melee attacker change targets instead of waiting after path failure?**

1. The melee driver receives a failed route and its attackDoorIfTargetLost flag is set.
2. It probes a path to the target with PassDoors and deadly danger allowed. A found route supplies the first blocking building.
3. A blocker within six cells replaces target A. The job gets a random limit of two to five melee attacks and an expiry of 2,000 to 3,999 ticks.

**Exceptions and recovery**  If the probe finds no path, this override returns directly. A found route with no qualifying blocker falls through to the base path-error handler, as does a job without the flag.

**Evidence**  `Pawn_PathFollower.PatherFailed, JobDriver_AttackMelee.Notify_PatherFailed, JobDriver.Notify_PatherFailed`

[Trace in browser](../Web/chains.html#52.05) · [Pawn_PathFollower.PatherFailed](../Web/index.html#lookup=Pawn_PathFollower.PatherFailed) · [JobDriver_AttackMelee.Notify_PatherFailed](../Web/index.html#lookup=JobDriver_AttackMelee.Notify_PatherFailed) · [JobDriver.Notify_PatherFailed](../Web/index.html#lookup=JobDriver.Notify_PatherFailed)

[[RW 02 - Reservations and races#02.05|Related investigation 02.05 · Block destination after pickup]]

## 52.06

- [x] **Can turning off work leave the pawn doing it?**

1. The player sets the work type priority to zero. The settings mark the work-giver list dirty and notify the job tracker.
2. The tracker checks whether the pawn is actually incapable of that work type. Both the queue and the active job are checked through their work-giver definitions.
3. Matching ordinary jobs are removed or interrupted. Removed queue entries run cleanup and release their claims.

**Exceptions and recovery**  A player-forced matching order survives a simple priority disable. A true incapability removes even a forced match. Jobs without a corresponding work giver do not match this filter.

**Evidence**  `Pawn_WorkSettings.SetPriority, Pawn_JobTracker.Notify_WorkTypeDisabled, JobQueue.RemoveAllWorkType, QueuedJob.Cleanup`

[Trace in browser](../Web/chains.html#52.06) · [Pawn_WorkSettings.SetPriority](../Web/index.html#lookup=Pawn_WorkSettings.SetPriority) · [Pawn_JobTracker.Notify_WorkTypeDisabled](../Web/index.html#lookup=Pawn_JobTracker.Notify_WorkTypeDisabled) · [JobQueue.RemoveAllWorkType](../Web/index.html#lookup=JobQueue.RemoveAllWorkType) · [QueuedJob.Cleanup](../Web/index.html#lookup=QueuedJob.Cleanup)

[[RW 01 - Pawn decisions#01.03|Related investigation 01.03 · Compare manual priorities, ties and disabled work]]

## 52.07

- [x] **How does a forced reservation displace another worker?**

1. Normal reservation fails. The job is player-forced and the same request passes when competing reservations are ignored.
2. The manager inserts the new reservation before iterating a snapshot. It skips the same pawn, other layers and claims this pawn does not respect.
3. For a matching target it ends the other job, extracting and cleaning up queued work or interrupting active work. An interaction cell or an edifice at that cell can also cause displacement.

**Exceptions and recovery**  A destroyed target or a request that still fails the relaxed check cannot use this takeover. Direct conflicts forward the caller’s restart flag, while the interaction-cell calls use the default.

**Evidence**  `ReservationManager.Reserve, ReservationManager.CanReserve, Pawn_JobTracker.EndCurrentOrQueuedJob`

[Trace in browser](../Web/chains.html#52.07) · [ReservationManager.Reserve](../Web/index.html#lookup=ReservationManager.Reserve) · [ReservationManager.CanReserve](../Web/index.html#lookup=ReservationManager.CanReserve) · [Pawn_JobTracker.EndCurrentOrQueuedJob](../Web/index.html#lookup=Pawn_JobTracker.EndCurrentOrQueuedJob)

[[RW 02 - Reservations and races#02.07|Related investigation 02.07 · Compare forced and ordinary reservation conflicts]]

## 52.08

- [x] **Which claims disappear when a job ends on one of several maps?**

1. Normal job cleanup requests reservation release before the driver finishes.
2. The pawn visits every map and calls the destination, normal, en-route, physical-interaction and attack-target reservation managers.
3. Destination, ordinary, physical and attack claims are released with the pawn and job. En-route claims use a broader pawn-wide release on each map.

**Exceptions and recovery**  Suspending a suspendable job instead queues it at the front and cleans the driver with release disabled. A later removal of that queue entry can release its claims. Keeping a job does not preserve its live driver.

**Evidence**  `Pawn.ClearReservationsForJob, Pawn_JobTracker.CleanupCurrentJob, Pawn_JobTracker.SuspendCurrentJob, QueuedJob.Cleanup`

[Trace in browser](../Web/chains.html#52.08) · [Pawn.ClearReservationsForJob](../Web/index.html#lookup=Pawn.ClearReservationsForJob) · [Pawn_JobTracker.CleanupCurrentJob](../Web/index.html#lookup=Pawn_JobTracker.CleanupCurrentJob) · [Pawn_JobTracker.SuspendCurrentJob](../Web/index.html#lookup=Pawn_JobTracker.SuspendCurrentJob) · [QueuedJob.Cleanup](../Web/index.html#lookup=QueuedJob.Cleanup)

[[RW 02 - Reservations and races#02.09|Related investigation 02.09 · Check for stranded items or leaked claims]]

## 52.09

- [x] **How can a drafted move displace an allied pawn?**

1. A Goto driver reserves a destination. Destination reservations are tracked by faction separately from ordinary item reservations.
2. Player searchers test their own faction’s set. Other faction members check nonhostile sets. The drafted player reservation path checks for a different, nonhostile faction’s occupant of the reservation.
3. A qualifying other claimant has its current job interrupted. The moving pawn marks its previous destinations obsolete and records the new one.

**Exceptions and recovery**  Aggressive and malicious mental states protect the other claimant from this interruption. A factionless mover records no destination through this method. A reservation still does not prove that the path is open.

**Evidence**  `JobDriver_Goto.TryMakePreToilReservations, PawnDestinationReservationManager.CanReserve, PawnDestinationReservationManager.Reserve`

[Trace in browser](../Web/chains.html#52.09) · [JobDriver_Goto.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_Goto.TryMakePreToilReservations) · [PawnDestinationReservationManager.CanReserve](../Web/index.html#lookup=PawnDestinationReservationManager.CanReserve) · [PawnDestinationReservationManager.Reserve](../Web/index.html#lookup=PawnDestinationReservationManager.Reserve)

[[RW 02 - Reservations and races#02.03|Related investigation 02.03 · Test simultaneous use of beds, workstations and interaction cells]]

## 52.10

- [x] **What happens to queued orders when a pawn jumps?**

1. PawnFlyer creation ends CastJump successfully or requests suspension of another active job. Suspendable work goes to the front.
2. The flyer captures new queue wrappers referring to the same jobs and tags. Clearing the original queue releases claims without returning those jobs to the pool.
3. After respawn, restoration resubmits orders with queueing requested. The pawn then checks for a job override with the queue enabled.

**Exceptions and recovery**  Once one resubmission fails, subsequent captured jobs are skipped and can return to the pool. A jump therefore does not guarantee that every order survives landing.

**Evidence**  `PawnFlyer.MakeFlyer, Pawn_JobTracker.CaptureAndClearJobQueue, JobQueue.Capture, PawnFlyer.RespawnPawn, Pawn_JobTracker.RestoreCapturedJobs`

[Trace in browser](../Web/chains.html#52.10) · [PawnFlyer.MakeFlyer](../Web/index.html#lookup=PawnFlyer.MakeFlyer) · [Pawn_JobTracker.CaptureAndClearJobQueue](../Web/index.html#lookup=Pawn_JobTracker.CaptureAndClearJobQueue) · [JobQueue.Capture](../Web/index.html#lookup=JobQueue.Capture) · [PawnFlyer.RespawnPawn](../Web/index.html#lookup=PawnFlyer.RespawnPawn) · [Pawn_JobTracker.RestoreCapturedJobs](../Web/index.html#lookup=Pawn_JobTracker.RestoreCapturedJobs)

[[RW 01 - Pawn decisions#01.04|Related investigation 01.04 · Test forced orders, queued orders and drafting]]

## 52.11

- [x] **Does every hit make a worker reconsider its task?**

1. A pawn takes damage during work. The active driver gets the first notification.
2. The tracker checks that the same job survived, damage is interrupting external violence, work is not forced and at least 180 ticks have elapsed since its last damage override check.
3. The job’s policy may always allow a check or require an instigator outside its targets. A qualifying hit records the tick, then runs an override search that normally ignores queued orders.

**Exceptions and recovery**  A check need not change the job. An equivalent continuation from the same source can be rejected. A driver that already changed jobs bypasses this second decision.

**Evidence**  `Pawn_JobTracker.Notify_DamageTaken, Pawn_JobTracker.CheckForJobOverride, Pawn_JobTracker.ShouldStartJobFromThinkTree`

[Trace in browser](../Web/chains.html#52.11) · [Pawn_JobTracker.Notify_DamageTaken](../Web/index.html#lookup=Pawn_JobTracker.Notify_DamageTaken) · [Pawn_JobTracker.CheckForJobOverride](../Web/index.html#lookup=Pawn_JobTracker.CheckForJobOverride) · [Pawn_JobTracker.ShouldStartJobFromThinkTree](../Web/index.html#lookup=Pawn_JobTracker.ShouldStartJobFromThinkTree)

[[RW 02 - Reservations and races#02.06|Related investigation 02.06 · Interrupt by injury, sleep, fire or mental break]]

## 52.12

- [x] **Why can a pawn reserve a work target then carry something else first?**

1. The new job has passed pre-work reservations. An eligible pawn may take a prefix task before the driver starts its steps.
2. For ordinary opportunistic hauling, let D be distance to the main target. D must be at least three. Pickup distance must be at most both 30 and half D. The storage-to-goal leg must be at most both 50 and 0.6D.
3. The full three-leg distance must fit 1.7D, the outer legs together must fit D, and both outer region tests use a bound of 25. A qualifying haul queues the original job at the front and starts the detour.

**Exceptions and recovery**  These are geometric filters before travel. Forbidden or claimed items can fail. A permitted finalizer is considered before the ordinary hauling filters. Forced main work skips the ordinary haul branch.

**Evidence**  `Pawn_JobTracker.StartJob, Pawn_JobTracker.TryOpportunisticJob, Pawn_JobTracker.CanPawnTakeOpportunisticJob, JobQueue.EnqueueFirst`

[Trace in browser](../Web/chains.html#52.12) · [Pawn_JobTracker.StartJob](../Web/index.html#lookup=Pawn_JobTracker.StartJob) · [Pawn_JobTracker.TryOpportunisticJob](../Web/index.html#lookup=Pawn_JobTracker.TryOpportunisticJob) · [Pawn_JobTracker.CanPawnTakeOpportunisticJob](../Web/index.html#lookup=Pawn_JobTracker.CanPawnTakeOpportunisticJob) · [JobQueue.EnqueueFirst](../Web/index.html#lookup=JobQueue.EnqueueFirst)

[[RW 01 - Pawn decisions#01.07|Related investigation 01.07 · Follow opportunistic jobs before and after work]]

