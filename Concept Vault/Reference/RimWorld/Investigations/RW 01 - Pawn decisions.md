# Pawn decisions

<!-- chains start -->
**Follow the simulation**

- [[RW 52 - Orders and recovery#52.01|52.01 · Why can replacing an order lose the old queue even when the new job fails?]]
- [[RW 52 - Orders and recovery#52.03|52.03 · What wins when a target vanishes just as a step could finish?]]
- [[RW 52 - Orders and recovery#52.04|52.04 · Why can two interruption paths cause different waits?]]
- [[RW 52 - Orders and recovery#52.06|52.06 · Can turning off work leave the pawn doing it?]]
- [[RW 52 - Orders and recovery#52.10|52.10 · What happens to queued orders when a pawn jumps?]]
- [[RW 52 - Orders and recovery#52.12|52.12 · Why can a pawn reserve a work target then carry something else first?]]
- [[RW 62 - Combat orders#62.01|62.01 · What happens to queued work and carried items when Draft is toggled?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 43 - Work and machines#43.01|43.01 · How long does a prioritized work order keep generating follow-up jobs?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - behavior|Related chapter]] · 8 of 9 resolved

## 01.01

- [x] **Trace idle pawn through main and constant trees**

A new decision tries the constant tree first and falls back to the main root. Each active pawn also checks the constant tree on a staggered 30-tick interval.

An idle decision with a valid constant-root result returns before asking the main root. The 30-tick check can interrupt an already-running job only if ShouldStartJobFromThinkTree passes. A rejected fresh result is pooled unless the job is active or queued.

**Sources**  
Pawn_JobTracker.DetermineNextJob / JobTrackerTickInterval  
Pawn_JobTracker.DetermineNextJob, JobTrackerTickInterval

**Resolved** · Traced

## 01.02

- [x] **Resolve competing needs and work priorities**

Food can return 9.5, rest 8, or either zero when gated. Those numbers only compete where the tree uses a priority selector. Work runs through separate emergency and ordinary branches.

An otherwise eligible pawn at 25% rest in Anything gets rest score 8. If food in the same priority selector is eligible for 9.5 it sorts ahead, but selecting an earlier branch of the surrounding Humanlike tree bypasses that comparison.

**Sources**  
JobGiver_GetFood.GetPriority / JobGiver_GetRest.GetPriority / Humanlike.xml  
JobGiver_GetRest.GetPriority, JobGiver_GetFood.GetPriority, Humanlike.xml

**Resolved** · Traced

## 01.03

- [x] **Compare manual priorities, ties and disabled work**

Manual priorities run from 1 to 4 with 0 disabled. The sort adds 100,000 per priority grade to natural priority. Setting 0 can end a job from that work type.

At equal manual priority the comparator uses descending natural priority. Two work types with natural priorities 100 and 200 sort 200 first when both are priority 2. Giving the first priority 1 raises its composite score to 300100. Zero excludes the work type.

**Sources**  
Pawn_WorkSettings.SetPriority / CacheWorkGiversInOrder / Pawn_JobTracker.Notify_WorkTypeDisabled  
Pawn_WorkSettings.CacheWorkGiversInOrder

**Resolved** · Traced

## 01.04

- [x] **Test forced orders, queued orders and drafting**

Ordered jobs have a forced flag and use queue entries with pre-toil reservations. The drafted branch can issue orders from its own node before normal colonist behavior.

A duplicate order reports success without replacing the job. A fresh interruptible order clears the queue before attempting reservation. With queueing requested and a non-idle current job, pre-reservation precedes enqueue-last. A fire attachment makes the current job uninterruptible to the player.

**Sources**  
Pawn_JobTracker.TryTakeOrderedJob / ThinkTreeDefs/Humanlike.xml  
Pawn_JobTracker.TryTakeOrderedJob, IsCurrentJobPlayerInterruptible

**Resolved** · Traced

## 01.05

- [x] **Interrupt a job at every stage and track cleanup**

Ending an active job invokes driver cleanup and releases claims when requested. Suspension can preserve claims for a suspendable job. Carry cleanup can attempt a nearby drop.

The shared cleanup releases reservations before driver cleanup, clears the current job, then attempts a nearby item drop unless the carry override or job flag says to retain it. Interrupting before pickup cannot trigger the carried-item branch. Interrupting after pickup can.

**Sources**  
Pawn_JobTracker.EndCurrentJob / SuspendCurrentJob / CleanupCurrentJob  
Pawn_JobTracker.CleanupCurrentJob, EndCurrentJob

**Resolved** · Traced

## 01.06

- [ ] **Measure job failure retries and cooldowns**

On an errored job or path the tracker starts a 250-tick wait. It also detects excessive starts such as ten starts in a tick and invokes recovery.

Expiry requires both passage of the expiry deadline and the pawn's hash interval. Distance-scaled jobs can recompute that interval while active. Thus ordinary expiry is distinct from the fixed 250-tick error wait.

**Sources**  
Pawn_JobTracker.StartJob / EndCurrentJob  
Pawn_JobTracker.JobTrackerTickInterval, EndCurrentJob

**Still open**  
Time real recovery loops with repeated failures and other jobs eligible.

## 01.07

- [x] **Follow opportunistic jobs before and after work**

A qualifying next job can be prefixed with a haul, queuing the original job afterward. Finishing a job can also produce a finalizer. Duplicate pickup inside an ongoing haul is another mechanism.

With a 20-cell destination distance, a potential pickup 11 cells away fails the half-distance gate even when reachable. Forced jobs skip this haul-prefix search. An accepted finalizer can be returned before geometric candidate checks.

**Sources**  
Pawn_JobTracker.TryOpportunisticJob / StartJob / EndCurrentJob / Toils_Haul.CheckForGetOpportunityDuplicate  
Pawn_JobTracker.TryOpportunisticJob

**Resolved** · Traced

## 01.08

- [x] **Explain idle loops despite available tasks**

A visible fallback idle job can follow every earlier branch rejecting the pawn. Work providers can reject by priority, scan permission, forbidden target, reservation, reachability or provider-specific checks.

A pawn may have valid work on the map but skip its work giver because of work-tag or capacity requirements. A scan can also skip a target already held by the first respected reserver. Finding a candidate on one scan does not waive the job-specific check. For example, a visible stack can count as food yet fail the cook’s ingredient search while reserved. Even after release, the failed-search timestamp can still block this bill. Confirm work eligibility, target permission, reservations and cooldown independently.

**Sources**  
ThinkTreeDefs/Humanlike.xml / JobGiver_Work.TryIssueJobPackage  
JobGiver_Work.TryIssueJobPackage, PawnCanUseWorkGiver, WorkGiver_DoBill.StartOrResumeBillJob, ReservationManager.CanReserve

**Resolved** · Traced

## 01.09

- [x] **Compare colonist, guest, prisoner, slave, animal and mech decisions**

Humanlike has separate prisoner, duties and colonist branches. Animals and mechanoids have separate XML trees. Biotech mech work priorities can be set from race definitions.

A guest following a lord belongs to a different duty path from an available free colonist. Prisoner and slave conditions select different branches even with the same humanlike race. Switching to a mechanoid or animal changes the XML roots as well as the pawn's eligible work. The comparison is layered. The race supplies the tree, the status and lord duties select possible branches, then current needs and permissions choose among the survivors. A slave is not globally interchangeable with a free worker simply because both use the humanlike tree.

**Sources**  
ThinkTreeDefs/Humanlike.xml / Animal.xml / Mechanoid.xml / Pawn_WorkSettings  
Humanlike.xml, Animal.xml, Mechanoid.xml, Humanlike.xml, Animal.xml, Mechanoid.xml

**Resolved** · Traced

