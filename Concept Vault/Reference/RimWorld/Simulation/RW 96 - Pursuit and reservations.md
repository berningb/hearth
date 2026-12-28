# Pursuit and reservations

[[RimWorld class review]] · [[RimWorld simulation chains]] · [[RimWorld code coverage]]

## 96.01

### When does an escort start following again?

The thinker reads the escort duty’s focus and radius. An overseer follower instead resolves its overseer and uses five cells. The followee must be spawned, reachable on its cell at Deadly danger tolerance and far enough for FollowClose. The driver accepts the job without reserving the pawn.

**Result**  
The order carries the radius and asks for an override check after 120 ticks for escort duty or 200 for overseer duty. The base default is 140.

**Limits and recovery**  
A missing overseer yields no job. Despawning the target fails the toil. Losing the touch route during pursuit can end it as incompletable.

**Evidence**  
JobGiver_AIFollowEscortee.GetFollowee, JobGiver_AIFollowOverseer.TryGiveJob, JobGiver_AIFollowPawn.TryGiveJob, JobDriver_FollowClose.TryMakePreToilReservations, JobDriver_FollowClose.MakeNewToils

[JobGiver_AIFollowEscortee](../Web/review.html#RimWorld.JobGiver_AIFollowEscortee) · [JobGiver_AIFollowOverseer](../Web/review.html#RimWorld.JobGiver_AIFollowOverseer) · [JobGiver_AIFollowPawn](../Web/review.html#RimWorld.JobGiver_AIFollowPawn) · [Trace](../Web/chains.html#96.01)

## 96.02

### Where can a defender stand when its charge is carried?

A guard resolves its first direct overseer relation, or itself for self-defense. A carried charge redirects the reach check to its carrier. The defender passes its charge’s held position to the cast search, with a five-cell radius for an overseer or the duty radius for itself.

**Result**  
The request limits the search to 50 regions and asks for cover above seven cells of verb range. The combat job giver uses the chosen cell for movement or waits when already positioned.

**Limits and recovery**  
A missing charge or unreachable carrier blocks the job. Without a verb the search returns an invalid cell.

**Evidence**  
JobGiver_AIDefendOverseer.GetDefendee, JobGiver_AIDefendSelf.GetFlagRadius, JobGiver_AIDefendPawn.TryGiveJob, JobGiver_AIDefendPawn.TryFindShootingPosition, JobGiver_AIFightEnemy.TryGiveJob

[JobGiver_AIDefendOverseer](../Web/review.html#RimWorld.JobGiver_AIDefendOverseer) · [JobGiver_AIDefendSelf](../Web/review.html#RimWorld.JobGiver_AIDefendSelf) · [Trace](../Web/chains.html#96.02)

## 96.03

### When can a shooter stop without looking for better cover?

The ordinary ranged branch has an enemy and an attack verb. A hittable target at squared horizontal distance below 25 passes the close-range branch even if the covered-position branch fails.

**Result**  
The shooter stops moving and gets an expiring combat wait with an override check. A new cast search uses effective range and requests cover above five cells.

**Limits and recovery**  
No verb means no shooting position. A failed position search returns no job on this branch.

**Evidence**  
JobGiver_AIFightEnemy.TryGiveJob, JobGiver_AIFightEnemies.TryFindShootingPosition

[JobGiver_AIFightEnemies](../Web/review.html#RimWorld.JobGiver_AIFightEnemies) · [Trace](../Web/chains.html#96.03)

## 96.04

### Can attack claims exceed the preferred number of attackers?

A target selector asks whether another pawn can reserve an attack target. An existing claimant passes. Otherwise the manager compares same-faction claims with standable, in-bounds cells in the one-cell perimeter outside the footprint.

**Result**  
The instant attack toil calls Reserve directly for an attack target. It records claimant, job and target without repeating the capacity test. Duplicate claimant and target pairs are suppressed even across jobs.

**Limits and recovery**  
Release needs the matching job too. Target cleanup can remove all matches. Loading drops missing targets and destroyed or missing claimants.

**Evidence**  
AttackTargetReservationManager.CanReserve, AttackTargetReservationManager.GetReservationsCount, AttackTargetReservationManager.GetMaxPreferredReservationsCount, Toils_ReserveAttackTarget.TryReserve, AttackTargetReservationManager.Reserve, AttackTargetReservationManager.Release, AttackTargetReservationManager.ExposeData

[AttackTargetReservationManager](../Web/review.html#Verse.AI.AttackTargetReservationManager) · [Toils_ReserveAttackTarget](../Web/review.html#Verse.AI.Toils_ReserveAttackTarget) · [Trace](../Web/chains.html#96.04)

## 96.05

### What happens if an ordinary reservation fails midway through work?

An instant toil resolves a target from the current job. The thing branch attempts a claim for the actor and job. The cell branch delegates to the destination manager. ReserveQueue walks the supplied list with pawn, stack and layer limits.

**Result**  
A failed thing claim ends the current job as incompletable. The cell branch has no equivalent result check here.

**Limits and recovery**  
A null queue does nothing. Explicit release calls the map reservation manager and then the pawn job tracker for that target.

**Evidence**  
Toils_Reserve.ReserveDestinationOrThing, Toils_Reserve.ReserveQueue, Toils_Reserve.Release

[Toils_Reserve](../Web/review.html#Verse.AI.Toils_Reserve) · [Trace](../Web/chains.html#96.05)

## 96.06

### Why can a follower start moving even while close to the leader?

The follow job checks a positive radius and a route to the followee. Adjacency always counts as near. Otherwise the start check uses 1.2 times the radius and line of sight. A near follower can still qualify if the leader is moving away and its last passable path cell is reachable.

**Result**  
During pursuit the driver checks when stationary or on a 30-tick hash interval. A pawn actively walking to the leader uses the smaller base radius. Being near the leader and satisfying the destination test ends the job successfully.

**Limits and recovery**  
An invalid start radius logs once and rejects the candidate. The pursuit branch can fail if a new touch route is impossible.

**Evidence**  
JobDriver_FollowClose.FarEnoughAndPossibleToStartJob, JobDriver_FollowClose.NearFollowee, JobDriver_FollowClose.NearDestinationOrNotMoving, JobDriver_FollowClose.MakeNewToils

[JobDriver_FollowClose](../Web/review.html#Verse.AI.JobDriver_FollowClose) · [Trace](../Web/chains.html#96.06)

## 96.07

### Does defending a fixed point use the same search center as protecting an escortee?

A ranged combat job needs a new firing position. Point defense casts the duty focus to a cell. Escort defense resolves the focus as a pawn and uses its held position. Both constrain the search by the duty radius and request cover when effective range exceeds seven.

**Result**  
Movement toward a new cast cell therefore stays tied to the duty center supplied for this search. An escortee can move that center between searches.

**Limits and recovery**  
An invalid pawn focus fails the defendee check. A missing verb returns an invalid destination for point defense.

**Evidence**  
JobGiver_AIDefendPoint.TryFindShootingPosition, JobGiver_AIDefendEscortee.GetDefendee, JobGiver_AIDefendEscortee.GetFlagRadius, JobGiver_AIDefendPawn.TryFindShootingPosition, JobGiver_AIFightEnemy.TryGiveJob

[JobGiver_AIDefendPoint](../Web/review.html#RimWorld.JobGiver_AIDefendPoint) · [JobGiver_AIDefendEscortee](../Web/review.html#RimWorld.JobGiver_AIDefendEscortee) · [Trace](../Web/chains.html#96.07)

## 96.08

### Can a seasonal animal check dispatch work for a non-animal?

A conditional node evaluates the pawn before traversing child jobs. For animals it negates the map temperature season check for that definition. For other pawns it returns false. The wrapper compares this with the opposite of the invert flag.

**Result**  
When inverted, a non-animal passes this particular gate. Priority evaluation then returns the first valid child result.

**Limits and recovery**  
Child exceptions are logged and scanning continues. A blocked gate or exhausted list yields NoJob.

**Evidence**  
ThinkNode_ConditionalAnimalWrongSeason.Satisfied, ThinkNode_Conditional.TryIssueJobPackage, ThinkNode_Priority.TryIssueJobPackage

[ThinkNode_ConditionalAnimalWrongSeason](../Web/review.html#RimWorld.ThinkNode_ConditionalAnimalWrongSeason) · [Trace](../Web/chains.html#96.08)

## 96.09

### Can an always-active thought be inactive?

A normal or social thought query first checks whether the pawn can get that thought. Failure supplies an inactive state and bypasses the worker. The always-active implementation returns true in either internal route when reached.

**Result**  
The wrapper then applies inversion. Active becomes inactive and inactive becomes active at stage zero, even when the inactive state came from the eligibility check.

**Limits and recovery**  
This describes the returned thought state. A caller can filter the pawn separately before calling the worker.

**Evidence**  
ThoughtWorker.CurrentState, ThoughtWorker.CurrentSocialState, ThoughtWorker.FailState, ThoughtWorker.PostProcessedState, ThoughtWorker_AlwaysActive.CurrentStateInternal, ThoughtWorker_AlwaysActive.CurrentSocialStateInternal

[ThoughtWorker_AlwaysActive](../Web/review.html#RimWorld.ThoughtWorker_AlwaysActive) · [Trace](../Web/chains.html#96.09)

## 96.10

### Can a jump start even though the job giver returns NoJob?

A pawn has a castable jump and a different current job. The configured target index defaults to A. The job giver checks the original target, range and sight. For a thing it looks for a nearby touch position. Validation still uses the original target. The rescue variant accepts a pawn or a bed when the jumper carries a pawn.

**Result**  
The job giver starts the ability directly using the chosen cell for both arguments, requests resumption of interrupted work and draws feedback. It then returns null, which the wrapper translates to NoJob.

**Limits and recovery**  
No adjacent spot or failed verb validation leaves the direct start uncalled. A null result alone cannot distinguish those failures from the successful side effect.

**Evidence**  
JobGiver_AIJumpToJobTarget.TryGiveJob, JobGiver_AIJumpToJobRescueTarget.CanJumpToTarget, ThinkNode_JobGiver.TryIssueJobPackage, Pawn_JobTracker.StartJob

[JobGiver_AIJumpToJobTarget](../Web/review.html#RimWorld.JobGiver_AIJumpToJobTarget) · [JobGiver_AIJumpToJobRescueTarget](../Web/review.html#RimWorld.JobGiver_AIJumpToJobRescueTarget) · [Trace](../Web/chains.html#96.10)

## 96.11

### Does an occupied escape destination disqualify a jump?

An AI escape node finds a castable ability and collects potential threats that are not disabled. It searches up to 20 regions within effective range. Cells must pass verb validation, be standable and be at least five cells from both the origin and nearest threat.

**Result**  
The score starts at distance from the nearest threat. A failed destination reservation check halves that term before surrounding cover is added. The best cell supplies both job arguments.

**Limits and recovery**  
This is scoring only. An empty threat list leaves nearest distance squared at zero, failing this five-cell minimum. The scratch list is cleared after the search and an invalid position yields no job.

**Evidence**  
JobGiver_AIJumpEscapeEnemies.TryGiveJob, JobGiver_AIJumpEscapeEnemies.TryFindRelocatePosition, CellFinderLoose.GetFallbackDest

[JobGiver_AIJumpEscapeEnemies](../Web/review.html#RimWorld.JobGiver_AIJumpEscapeEnemies) · [Trace](../Web/chains.html#96.11)

## 96.12

### Does reaching an ambush cell always produce a short wait?

The ambush thinker ranks enabled, auto-targetable threats by squared distance with configured combatant and human filters and pass-door reachability without bashing. It searches a path to the chosen threat and samples a region near the final cell before the blocking door. If the random cell equals the pawn position, the code constructs a 30-tick wait.

**Result**  
The next assignment overwrites that provisional job. The pawn flips nextMoveOrderIsWait and returns either Goto or a 300-tick wait. Nearby-enemy expiry mode sets the resulting job’s expiry to 30 and requests an override check.

**Limits and recovery**  
A missing target or failed path returns null. Missing door information uses the reversed path’s second entry only if the target stands on a door. Otherwise the method logs and stops.

**Evidence**  
JobGiver_AIWaitAmbush.FindBestTarget, JobGiver_AIWaitAmbush.TryGiveJob

[JobGiver_AIWaitAmbush](../Web/review.html#RimWorld.JobGiver_AIWaitAmbush) · [Trace](../Web/chains.html#96.12)

## 96.13

### When does pursuit clear an invalid enemy from memory?

The movement node reads the stored enemy. An absent target, shared position or immediate touch returns no job before validity checks. For other targets a disabled pawn threat or failed touch route at Deadly tolerance invalidates pursuit.

**Result**  
Invalidation clears the stored enemy. A valid target produces a collision-enabled Goto with an override check on expiry.

**Limits and recovery**  
A positive configured interval sets expiry. Otherwise the job uses A for interval scaling. The early proximity exits leave the stored target untouched.

**Evidence**  
JobGiver_AIGotoTarget.TryGiveJob, JobGiver_AIGotoTarget.IsTargetStillValid

[JobGiver_AIGotoTarget](../Web/review.html#RimWorld.JobGiver_AIGotoTarget) · [Trace](../Web/chains.html#96.13)

## 96.14

### Does an AI self-cast always ask whether the caster is a valid target?

The base cast node first compares the current job’s ability definition with the configured ability. It rejects duplicates and missing or unavailable abilities. The self-target override short-circuits when the definition requires no target. Otherwise it calls CanApplyOn for the caster.

**Result**  
A valid self target is passed to both arguments of the ability job request.

**Limits and recovery**  
If self-application is required and fails, the override returns an invalid target and the base node returns no job.

**Evidence**  
JobGiver_AICastAbility.TryGiveJob, JobGiver_AICastAbilityOnSelf.GetTarget, Ability.GetJob

[JobGiver_AICastAbility](../Web/review.html#RimWorld.JobGiver_AICastAbility) · [JobGiver_AICastAbilityOnSelf](../Web/review.html#RimWorld.JobGiver_AICastAbilityOnSelf) · [Trace](../Web/chains.html#96.14)

## 96.15

### Can a forced egg-box order bypass the minimum egg count and still fail to start?

The egg-box scanner requires a spawned reservable box whose container still holds a stack. The component normally allows emptying when eggs are ruined or the stack reaches its configured minimum. A forced order bypasses CanEmpty but still searches for storage above Unstored. Job creation repeats that search and builds EmptyThingContainer for the whole current stack, using the returned cell as target C.

**Result**  
The driver claims the box and destination, approaches, waits 120 ticks to extract, drops the contents near the pawn and then reserves and hauls the released stack.

**Limits and recovery**  
A storage search can succeed with a non-slot destination and an invalid cell. The work giver discards the destination object, so target C is invalid and the driver's destination reservation cannot succeed.

**Evidence**  
WorkGiver_EmptyEggBox.HasJobOnThing, WorkGiver_EmptyEggBox.JobOnThing, CompEggContainer.get_CanEmpty, StoreUtility.TryFindBestBetterStorageFor, JobDriver_EmptyThingContainer.TryMakePreToilReservations, JobDriver_EmptyThingContainer.MakeNewToils, ReservationManager.Reserve

[WorkGiver_EmptyEggBox](../Web/review.html#RimWorld.WorkGiver_EmptyEggBox) · [CompEggContainer](../Web/review.html#RimWorld.CompEggContainer) · [JobDriver_EmptyThingContainer](../Web/review.html#RimWorld.JobDriver_EmptyThingContainer) · [Trace](../Web/chains.html#96.15)

## 96.16

### Why can a deep-drilling job expire before a resource stack appears?

A same-faction pawn can be assigned a reservable drill that can operate and is neither burning nor marked for uninstall. The job is issued with a 1500-tick expiry and an override check. After reserving the drill the driver walks to its interaction cell. The work toil has no fixed completion and passes elapsed ticks to the component while granting Mining experience.

**Result**  
Progress accumulates on the drill at DeepDrillingSpeed times elapsed ticks. Its independent yield sum includes MiningYield. Production is attempted only above 10000 progress, then both accumulators reset.

**Limits and recovery**  
Job expiry and the portion threshold are separate. The job can end without a portion while component progress persists. Despawning the drill clears progress and yield, and the driver can fail if operation becomes impossible or uninstall is designated.

**Evidence**  
WorkGiver_DeepDrill.HasJobOnThing, WorkGiver_DeepDrill.JobOnThing, JobDriver_OperateDeepDrill.TryMakePreToilReservations, JobDriver_OperateDeepDrill.MakeNewToils, CompDeepDrill.DrillWorkDone, CompDeepDrill.PostDeSpawn, CompDeepDrill.CanDrillNow

[WorkGiver_DeepDrill](../Web/review.html#RimWorld.WorkGiver_DeepDrill) · [JobDriver_OperateDeepDrill](../Web/review.html#RimWorld.JobDriver_OperateDeepDrill) · [Trace](../Web/chains.html#96.16)

## 96.17

### What changes which marked roof tile is removed first?

The prioritized work scanner considers roofed cells in the no-roof area that the pawn can reserve on the Ceiling layer. An adjacent edifice that holds roofs sets the cell score to -60. Other eligible cells score minus their roofed-neighbor count capped at three. The work scheduler compares priority first and distance on a tie.

**Result**  
The job reserves the same Ceiling layer, approaches by closest touch and works through a 65-unit budget at ConstructionSpeed times 1.7 times elapsed ticks. Completion clears the roof and checks neighboring flying roofs for collapse in removal mode.

**Limits and recovery**  
Removing the no-roof marking, losing access to the cell, or finding the roof already gone can fail the job before its own removal effect.

**Evidence**  
WorkGiver_RemoveRoof.HasJobOnCell, WorkGiver_RemoveRoof.GetPriority, JobGiver_Work.TryIssueJobPackage, JobDriver_AffectRoof.TryMakePreToilReservations, JobDriver_AffectRoof.MakeNewToils, JobDriver_RemoveRoof.MakeNewToils, JobDriver_RemoveRoof.DoWorkFailOn, JobDriver_RemoveRoof.DoEffect

[WorkGiver_RemoveRoof](../Web/review.html#RimWorld.WorkGiver_RemoveRoof) · [JobDriver_AffectRoof](../Web/review.html#RimWorld.JobDriver_AffectRoof) · [JobDriver_RemoveRoof](../Web/review.html#RimWorld.JobDriver_RemoveRoof) · [Trace](../Web/chains.html#96.17)

## 96.18

### Does ejecting a partly filled tank return the fractional fuel?

Work scans spawned EjectFuel designations. A candidate requires a reservation and a CanEjectFuel success from its refuelable component. The component rejects definitions that forbid ejection, a started explosive wick and exactly zero fuel. At job start another failed check deletes the designation. The approach requires the designation to remain present.

**Result**  
After reaching the interaction cell and waiting 120 ticks, the job deletes the designation and ejects. The component uses the first allowed fuel def, floors stored fuel to whole units, splits by stack limit, attempts near placement and marks the output forbidden.

**Limits and recovery**  
Positive fuel below one can pass the eligibility check and produce no stack. The operation zeros fuel and runs its ran-out notification regardless of the fractional remainder.

**Evidence**  
WorkGiver_EjectFuel.HasJobOnThing, WorkGiver_EjectFuel.JobOnThing, JobDriver_EjectFuel.TryMakePreToilReservations, JobDriver_EjectFuel.MakeNewToils, CompRefuelable.CanEjectFuel, CompRefuelable.EjectFuel

[WorkGiver_EjectFuel](../Web/review.html#RimWorld.WorkGiver_EjectFuel) · [JobDriver_EjectFuel](../Web/review.html#RimWorld.JobDriver_EjectFuel) · [Trace](../Web/chains.html#96.18)

## 96.19

### When can a mechanitor ignore a mech's automatic repair toggle?

The work giver's automatic scan considers spawned members of the worker's faction and skips workers who are not mechanitors. The target needs a repairable mech component, energy need and damage or a missing expected weapon. The target also must be reservable, nonhostile and neither aggressive, fighting nor burning. A forced job bypasses the final autoRepair flag. The touch driver reserves the mech and approaches before beginning periodic repairs.

**Result**  
Each repair interval is 120 divided by the worker's MechRepairSpeed, rounded to an integer number of ticks. It deducts the mech's MechEnergyLossPerHP amount and either heals one point, removes a missing-part marker or attempts to generate a missing weapon.

**Limits and recovery**  
An attacking target fails the active job. When the repair utility no longer finds repair work the toil succeeds. Finishing interrupts any current mech job and the worker's countdown is saved.

**Evidence**  
WorkGiver_RepairMech.ShouldSkip, WorkGiver_RepairMech.HasJobOnThing, WorkGiver_RepairMech.JobOnThing, JobDriver_RepairMech.MakeNewToils, JobDriver_RepairMech.get_TicksPerHeal, JobDriver_RepairMech.ExposeData, MechRepairUtility.CanRepair, MechRepairUtility.RepairTick

[WorkGiver_RepairMech](../Web/review.html#RimWorld.WorkGiver_RepairMech) · [Trace](../Web/chains.html#96.19)

## 96.20

### Does clearing the deeper of snow or sand leave the other deposit behind?

The scanner checks cells marked for snow or sand clearing. Either deposit reaching 0.2 is enough if the cell can be reserved. It issues ClearSnow for either material. The driver approaches within touch and chooses the sand effect only when sand depth exceeds snow depth. Each work callback adds GeneralLaborSpeed without using its elapsed tick argument.

**Result**  
The work target is 50 times the current combined depth when a sand grid exists. On completion the job sets both snow and any sand to zero.

**Limits and recovery**  
If the map has no sand grid, the lifted nullable sum defaults to zero in the work threshold. An inaccessible target fails the touch condition. Effect and report selection do not restrict which deposit is cleared.

**Evidence**  
WorkGiver_ClearSnowOrSand.PotentialWorkCellsGlobal, WorkGiver_ClearSnowOrSand.HasJobOnCell, WorkGiver_ClearSnowOrSand.JobOnCell, JobDriver_ClearSnowAndSand.get_TotalNeededWork, JobDriver_ClearSnowAndSand.MakeNewToils, JobDriver_ClearSnowAndSand.IsSand

[WorkGiver_ClearSnowOrSand](../Web/review.html#RimWorld.WorkGiver_ClearSnowOrSand) · [JobDriver_ClearSnowAndSand](../Web/review.html#RimWorld.JobDriver_ClearSnowAndSand) · [Trace](../Web/chains.html#96.20)

## 96.21

### What can stop a strip order after a pawn has been assigned?

The scanner walks spawned Strip designations and requires a reservable target that the colony can strip. A designation without a thing logs once and yields no candidate. The job claims the target again before its toils. It approaches by closest touch, checks despawn and forbidden state during approach, and shows a progress bar during a 60-tick wait.

**Result**  
The final toil deletes the designation, calls Strip on IStrippable and increments the worker's BodiesStripped record.

**Limits and recovery**  
An aggressive mental state, a missing target or loss of colony stripping eligibility can fail the driver after selection. The active driver has no separate failure condition for the Strip designation disappearing on its own.

**Evidence**  
WorkGiver_Strip.PotentialWorkThingsGlobal, WorkGiver_Strip.HasJobOnThing, WorkGiver_Strip.JobOnThing, JobDriver_Strip.TryMakePreToilReservations, JobDriver_Strip.MakeNewToils, StrippableUtility.CanBeStrippedByColony

[WorkGiver_Strip](../Web/review.html#RimWorld.WorkGiver_Strip) · [JobDriver_Strip](../Web/review.html#RimWorld.JobDriver_Strip) · [Trace](../Web/chains.html#96.21)

## 96.22

### Can a saved trigger reason decide whether a tick transition fires?

A lord saves each non-null trigger data object under its flattened trigger index. TriggerData_Reason would serialize its string under reason if assigned. The loader deep-reads the records, rebuilds the graph and looks up each trigger by index. The tick-condition class has a typed getter but its activation code does not read that reason.

**Result**  
Only a tick signal at a game-tick multiple of the configured interval evaluates the condition delegate. Other signals or intervening ticks return false.

**Limits and recovery**  
A missing important job reference removes the lord. A missing trigger index logs a mismatch. The serialization contract does not establish a stock producer for the reason object or demonstrate a reload.

**Evidence**  
Lord.ExposeData_StateGraph, Lord.GetTriggerByIndex, TriggerData_Reason.ExposeData, Trigger_TickCondition.get_Data, Trigger_TickCondition.ActivateOn, ScribeExtractor.SaveableFromNode

[TriggerData_Reason](../Web/review.html#Verse.AI.Group.TriggerData_Reason) · [Trigger_TickCondition](../Web/review.html#Verse.AI.Group.Trigger_TickCondition) · [Trace](../Web/chains.html#96.22)

