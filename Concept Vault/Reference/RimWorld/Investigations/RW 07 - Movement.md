# Movement

<!-- chains start -->
**Follow the simulation**

- [[RW 76 - Path scoring and obstructions#76.01|76.01 · Why can two pawns with the same goal explore different cells?]]
- [[RW 76 - Path scoring and obstructions#76.02|76.02 · How does touching a multi-cell workbench change the goal?]]
- [[RW 76 - Path scoring and obstructions#76.03|76.03 · How are a forbidden grid offset, dangerous ground and fog combined?]]
- [[RW 76 - Path scoring and obstructions#76.04|76.04 · How do water costs change when a pawn has a special swimming cost?]]
- [[RW 76 - Path scoring and obstructions#76.05|76.05 · When does a destroyable wall become a route candidate?]]
- [[RW 76 - Path scoring and obstructions#76.06|76.06 · How does a doorway compete with ordinary terrain cost?]]
- [[RW 76 - Path scoring and obstructions#76.07|76.07 · Why can a pawn reconsider blockers far from both ends of a route?]]
- [[RW 76 - Path scoring and obstructions#76.08|76.08 · Why might two walkable endpoints fail to permit a diagonal step?]]
- [[RW 76 - Path scoring and obstructions#76.09|76.09 · What happens to an older frontier entry after a cheaper route reaches the same cell?]]
- [[RW 76 - Path scoring and obstructions#76.10|76.10 · How can a completed path request still end in a failed job?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - paths|Related chapter]] · 8 of 9 resolved

## 07.01

- [x] **Measure terrain, doors, diagonal corners and fences**

Execution adds path grid cost to cardinal or diagonal move ticks. Search accounts for diagonal connectivity, fence traversal and doors via its grid and traversal context.

Movement pays the chosen step cost tick by tick. Door wait is an independent condition from that numeric cost. A step can be selected in a path yet wait for a door to open before advancing, while a fence can be absent from the traversal context entirely. At four cells per second on a neutral grid the base costs are 15 ticks cardinal and about 21.21 diagonal. Add the live grid cost and edifice walk cost, divide by each applicable terrain tag factor, then cap at 450 before urgency. Door waiting is separate. Roamers normally use fence blocking unless the job ignores it. A handler can inherit avoidance through ropees.

**Sources**  
Pawn_PathFollower.CostToMoveIntoCell / PathFinderJob.Execute / Pathing.For  
Pawn_PathFollower.CostToMoveIntoCell, PatherTick, NextCellDoorToWaitForOrManuallyOpen, Pathing.For, Pawn.TicksPerMove, Pawn.FenceBlocked, Pawn.ShouldAvoidFences, Pawn_PathFollower.CostToMoveIntoCell

**Resolved** · Traced

## 07.02

- [x] **Test forbidden, dangerous and hostile cells**

Path grid construction can take area, avoid grid, danger/darkness and fog parameters. A cell can fail a forbid or job check independently of travel scoring.

Drafting bypasses the generic forbidden item/cell check but leaves the door-specific forbid path active. Danger and avoidance parameters participate in path generation separately from those access rules. Allowed-area penalties add 600 per outside cell if the request includes its grid. Avoid grid values add eight times their value, optional fog avoidance adds 600, and persistent-danger and darkness branches add the configured danger cost at most once per cell. Faction costs are suppressed inside the requested target buildable rectangle. The drafted door exception is separate from these route costs.

**Sources**  
PathFinder.UnmanagedGridTraverseParams / MapGridRequest / ForbidUtility.IsForbidden  
ForbidUtility.CaresAboutForbidden, IsForbiddenToPass, PathFinder.MapGridRequest, PathGridJob.CostForCell, PathUtility.GetAllowedArea, ForbidUtility.IsForbiddenToPass

**Resolved** · Traced

## 07.03

- [x] **Separate reachability from route scoring**

Reachability answers whether traversal can reach a destination with given parms. The finder draws a path using cost, parent and heuristic data after the request is created.

StartPath first uses a PassDoors reachability precheck. A successful precheck proceeds to path request, where current grid and blockers can still yield no valid path. The initial success therefore guarantees neither a route result nor route cost.

**Sources**  
Reachability.CanReach / PathFinderJob.Execute  
Pawn_PathFollower.StartPath, PatherTick, PathFinder.FindPathNow

> [!note]- Earlier observation
> Adding a wall turned on-cell reachability false. Removing it restored reachability. No route cost was measured.

**Resolved** · Traced

## 07.04

- [x] **Compare short and long routes with equal costs**

The search maintains a frontier ordered by priority with accumulated and heuristic cost. Equal path-cost outcomes can depend on traversal and queue ordering.

The frontier ranks nodes by accumulated costs and heuristic priority. Two options with the same final total need not enter the frontier in the same order. Equal totals are insufficient to predict the chosen side without the node visitation and priority queue behavior. The A-star search enumerates reachable neighbor offsets in connection-bit order. A second route to an already opened node with equal g cost does not replace its parent. The binary priority heap does not bubble an equal priority ahead of its parent on insert and does not promise first-in-first-out after removals. Equal paths therefore depend on actual visit and heap state, with no independent shortest-route tie rule.

**Sources**  
PathFinderJob.Execute / PathFinderJob.CalcNode, PathFinder.FindPathNow, PathFinder.DetermineHeuristicStrength  
PathFinder.FindPathNow, PathFinderJob.Execute, PathFinderJob.Execute, NativePriorityQueue.Enqueue, Dequeue

**Resolved** · Traced

## 07.05

- [x] **Invalidate routes during construction and collapse**

Pathing recalculates perceived cost at dirty cells. Followers can invalidate changed or blocked steps and periodically check for a new path at a staggered 30-tick interval.

A pending path request can complete with no result and fail the current path. Once moving, the follower can request a replacement when it detects path problems. The map-side dirty grid and the pawn-side stale path checks therefore happen at separate points. NeedNewPath checks up to 20 upcoming nodes for changed walkability, doors and blocked diagonal corners. An obstruction 21 nodes ahead can initially lie outside the scan. Reaching the scan does not require discarding every path on the map. Region-heuristic paths also request renewal at 75 consumed nodes. The exact frame depends on scheduling.

**Sources**  
Pathing.RecalculatePerceivedPathCostAt / Pawn_PathFollower.PatherTick / NeedNewPath  
Pawn_PathFollower.PatherTick, NeedNewPath, Pathing.RecalculatePerceivedPathCostAt, Pawn_PathFollower.NeedNewPath, Pathing.RecalculatePerceivedPathCostUnderThing

**Resolved** · Traced

## 07.06

- [x] **Test congestion, pawn collision, passing and narrow corridors**

Collisions depend on pawn/job collision settings. The follower checks next steps and can react to pawns in its route, while its same-tile escape can be temporarily throttled after failure.

A chosen next cell can still be occupied by a pawn once the movement step begins. A restart clears the partial step when the next cell would collide, while a job that opts out of pawn collision can traverse the same geometry differently. The collision memory window uses a strict comparison with 15 ticks for a player-controlled mover and 100 otherwise. In the same-position check with useId enabled, a lower-ID mover ignores the other pawn if that other pawn was not recently full-body busy. Do not apply this tie rule to every next-cell check. For two friendly movers in a narrow corridor, a blocked next cell prevents advancement during that pass. With fewer than 15 nodes left and collision memory clear, the follower records the blocker and requests a fresh path. A persistent hostile blocker can instead trigger a single melee attack with a 300-tick expiry or an incomplete job. That hostile check becomes available after 180 ticks without movement or after a blocker has already been recorded. No general rule guarantees which friendly pawn passes first.

**Sources**  
Pawn_PathFollower.WillCollideWithPawnAt / NeedNewPath / FailedToFindCloseUnoccupiedCellRecently  
Pawn_PathFollower.StartPath, WillCollideWithPawnAt, NeedNewPath, PawnUtility.PawnBlockedBy, Pawn_PathFollower.BestPathHadPawnsInTheWayRecently, Pawn_PathFollower.PatherTick, PawnUtility.PawnBlockedBy

**Resolved** · Traced

## 07.07

- [x] **Trace carrying, injuries, weather and movement speed**

Movement starts from MoveSpeed or CrawlSpeed and can scale by applicable weather and diagonal multiplier. Path grid cost and urgency then affect per-cell movement.

After base and grid costs, a 20-tick step becomes 60 for Amble, 50 for Walk, 20 for Jog and 15 for Sprint. A job matching another spawned pawn's urgency instead raises its computed cost to the other pawn's step cost if higher. A downed pawn capable of crawling uses CrawlSpeed instead of MoveSpeed. Restraints multiply speed by 0.35. Carrying another pawn multiplies it by 0.6. The latter multiplier does not apply to an ordinary item stack. For speed 4, carrying a pawn changes the base cardinal cost from 15 to 25 ticks. With an outdoor weather multiplier of 0.8 it becomes 31.25. The weather division uses the roof state at the current position. Injury modifiers enter through the selected speed stat.

**Sources**  
Pawn.TicksPerMove / Pawn_PathFollower.CostToMoveIntoCell  
Pawn_PathFollower.CostToMoveIntoCell, Pawn.TicksPerMove, Pawn.TicksPerMove, Pawn_PathFollower.CostToMoveIntoCell

**Resolved** · Traced

## 07.08

- [x] **Check animal, mech, flying and swimming traversal where available**

Pathing has distinct normal, fence-blocked and flying contexts, and Odyssey includes a SwimPathFinder type. Type presence alone leaves pawn-specific selection and costs to trace.

A fence-blocking context can produce a different path from normal traversal on the same grid, and flying has its own context. A swimmer type in the assembly does not establish which pawn state selects it. Check the starting path request and context before comparing terrain prices. The pawn overload first selects the flying context for an active flight tracker, then considers fence avoidance unless the job permits fence bashing. An ordinary mech without flight or fence avoidance gets the normal context. Swimming comes from a job flag. The separate swim helper tries twelve extensions through standable water with line of sight, no forbidden marker, zero toxic buildup factor and no known danger.

**Sources**  
Pathing.For / WalkPathFinder / SwimPathFinder  
Pathing.For, WalkPathFinder, SwimPathFinder, Pawn.GetPathContext, Pawn.Flying, Pawn.Swimming, SwimPathFinder.TryFindSwimPath

**Resolved** · Traced

## 07.09

- [ ] **Measure failed path retries and region rebuilds**

A follower failure notifies the job driver, and the tracker can start a 250-tick wait for an errored path. Region reachability invalidation is a separate map-side operation.

A path failure stops current movement and notifies the job driver only when its path request has not become stale against the job. Thus a late failure on a replaced request need not interrupt the new job. Rebuilding topology is map work separate from this notification. A non-stale failure normally calls Notify_PatherFailed and ends the job as ErroredPather. The ordinary error recovery path starts a 250-tick Wait. This is independent of the 15 or 100 tick collision memory window.

**Sources**  
Pawn_PathFollower.PatherFailed / Pawn_JobTracker.EndCurrentJob / Pathing  
Pawn_PathFollower.PatherFailed, PatherTick, RegionDirtyer.Notify_WalkabilityChanged, JobDriver.Notify_PatherFailed, Pawn_JobTracker.EndCurrentJob

**Still open**  
The number of rebuilds and retries in a particular layout needs the affected regions and actual job sequence.

