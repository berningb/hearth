# Path scoring and obstructions

[[RimWorld simulation chains]] · [[RimWorld field guide]]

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

## 76.01

- [x] **Why can two pawns with the same goal explore different cells?**

1. PathFinder parameterizes a search with the pawn’s rounded cardinal and diagonal move times. A request without a pawn uses 18 for each.
2. On first discovery the heuristic uses 13 times strength times the sum of absolute horizontal offsets minus 0.58579004 times their minimum, with the subtraction inside the distance term. Animals get strength 1.75. Colonists normally get 1, or 1.5 when affected by unnatural darkness. Other pawn types use a rounded distance curve.
3. The priority combines accumulated cost and that estimate. For offsets three and four the distance term is about 5.243, giving about 68.15 at strength one and 119.27 at 1.75 before accumulated cost.

**Exceptions and recovery**  This affects expansion order. It does not multiply walking time by the same factor. An absent pawn uses strength one. A weighted search does not establish globally cheapest travel for every pawn.

**Evidence**  `PathFinder.ParameterizePathJob, PathFinder.DetermineHeuristicStrength, PathFinderJob.Execute`

[Trace in browser](../Web/chains.html#76.01) · [PathFinder.ParameterizePathJob](../Web/index.html#lookup=PathFinder.ParameterizePathJob) · [PathFinder.DetermineHeuristicStrength](../Web/index.html#lookup=PathFinder.DetermineHeuristicStrength) · [PathFinderJob.Execute](../Web/assembly.html#06001AAE)

[[RW 07 - Movement#07.04|Related investigation 07.04 · Compare short and long routes with equal costs]]

## 76.02

- [x] **How does touching a multi-cell workbench change the goal?**

1. A job requests a route to a thing using Touch. The initial rectangle comes from the occupied footprint unless the request is OnCell.
2. Touch expands the rectangle one cell on each side. The pathfinder checks the four internal corners against adjacent access and records disallowed indices before clipping the rectangle to the map.
3. The search can stop when it removes an eligible cell inside the multi-cell rectangle from its frontier. For a three-by-one footprint in open bounds the geometric test begins with a five-by-three rectangle.

**Exceptions and recovery**  Blocked positions remain subject to movement checks. A one-cell goal takes the exact destination-index branch. A Touch request and an interaction-cell order can therefore end at different positions.

**Evidence**  `PathFinder.CalculateDestinationRect, PathFinder.MakeDestination, PathFinder.ParameterizePathJob, PathFinderJob.Execute`

[Trace in browser](../Web/chains.html#76.02) · [PathFinder.CalculateDestinationRect](../Web/index.html#lookup=PathFinder.CalculateDestinationRect) · [PathFinder.MakeDestination](../Web/index.html#lookup=PathFinder.MakeDestination) · [PathFinder.ParameterizePathJob](../Web/index.html#lookup=PathFinder.ParameterizePathJob) · [PathFinderJob.Execute](../Web/assembly.html#06001AAE)

[[RW 07 - Movement#07.03|Related investigation 07.03 · Separate reachability from route scoring]]

## 76.03

- [x] **How are a forbidden grid offset, dangerous ground and fog combined?**

1. The map grid receives a traversal request and any custom offset, allowed-area, avoidance and group grids supplied for it.
2. A custom value at least 10,000 fails passability. For a passable cell the avoidance byte contributes eight times its value. Being outside a supplied allowed area adds 600. Avoiding a fogged cell adds another 600. A supplied lord walk grid can contribute its own penalty.
3. Persistent danger and darkness danger use an if/else-if pair. With the default danger cost, qualifying for both adds 300 once. For an avoidance value of two, both 600 penalties and that danger test, these terms add 1,516 before other costs.

**Exceptions and recovery**  An allowed-area penalty here does not make the cell categorically impassable. Job selection can still reject the target for separate reasons. A final index cost of 10,000 or more prevents expansion.

**Evidence**  `PathGridJob.CellIsPassable, PathGridJob.CostForCell, PathFinderCostTuning.For, PathFinderJob.IndexCost, PathFinderJob.Execute`

[Trace in browser](../Web/chains.html#76.03) · [PathGridJob.CellIsPassable](../Web/assembly.html#06001ACC) · [PathGridJob.CostForCell](../Web/assembly.html#06001ACD) · [PathFinderCostTuning.For](../Web/assembly.html#06001AA6) · [PathFinderJob.IndexCost](../Web/assembly.html#06001AAF) · [PathFinderJob.Execute](../Web/assembly.html#06001AAE)

[[RW 07 - Movement#07.02|Related investigation 07.02 · Test forbidden, dangerous and hostile cells]]

## 76.04

- [x] **How do water costs change when a pawn has a special swimming cost?**

1. Per-pawn tuning copies the default and can replace costWater. Travel mode is checked before scoring the terrain.
2. NoPassClosedDoorsOrWater and PassAllDestroyableThingsNotWater reject water. On an otherwise passable water cell a nonnegative custom water cost replaces the ordinary direct grid cost.
3. A positive water override also skips the usual perceptual term on that water cell. Zero replaces the direct base but still adds the perceptual term. Negative keeps the direct grid value.

**Exceptions and recovery**  Other offsets such as avoidance and fog still apply. A water override does not reopen a cell rejected by traversal mode or another passability check.

**Evidence**  `PathFinderCostTuning.For, PathGridJob.Execute, PathGridJob.CellIsPassable, PathGridJob.CostForCell`

[Trace in browser](../Web/chains.html#76.04) · [PathFinderCostTuning.For](../Web/assembly.html#06001AA6) · [PathGridJob.Execute](../Web/assembly.html#06001ACA) · [PathGridJob.CellIsPassable](../Web/assembly.html#06001ACC) · [PathGridJob.CostForCell](../Web/assembly.html#06001ACD)

[[RW 07 - Movement#07.08|Related investigation 07.08 · Check animal, mech, flying and swimming traversal where available]]

## 76.05

- [x] **When does a destroyable wall become a route candidate?**

1. The direct grid marks a cell blocked. The search evaluates fence bashing and building destruction before rejecting it.
2. A blocked bashable fence can qualify first. Other buildings require the building and destroyable flags, then a matching destruction mode. The player-owned-only branch also checks the player flag.
3. With ordinary tuning the wall contribution is 70 plus rounded hit points times 0.2. A 200-hit-point example costs 110 before other adjustments, including a possible separate fence cost.

**Exceptions and recovery**  A high custom offset, prohibited water or an unbashable blocking fence can still exclude the cell. The movement driver checks the actual blocker again when approaching it.

**Evidence**  `PathGridJob.DestroyableBuilding, PathGridJob.CellIsPassable, PathGridJob.CostForCell, Pawn_PathFollower.TryEnterNextPathCell`

[Trace in browser](../Web/chains.html#76.05) · [PathGridJob.DestroyableBuilding](../Web/assembly.html#06001ACB) · [PathGridJob.CellIsPassable](../Web/assembly.html#06001ACC) · [PathGridJob.CostForCell](../Web/assembly.html#06001ACD) · [Pawn_PathFollower.TryEnterNextPathCell](../Web/index.html#lookup=Pawn_PathFollower.TryEnterNextPathCell)

[[RW 07 - Movement#07.01|Related investigation 07.01 · Measure terrain, doors, diagonal corners and fences]]

## 76.06

- [x] **How does a doorway compete with ordinary terrain cost?**

1. A per-request pass clears provider and blocked arrays. It fills each door footprint with the calculated door value and adds applicable pawn-specific provider costs.
2. For a normal index the search takes the larger of the grid cost and provider cost. A blocked pawn flag then adds 175. A provider value of 65,535 produces the impassable value directly.
3. For example, a grid cost of 80 and provider value of 120 on a flagged cell give 295 before movement. The step adds the cardinal or diagonal time only after testing the index threshold.

**Exceptions and recovery**  A candidate with index cost at least 10,000 is skipped. A step cost crossing that number solely after movement time is added is a different case. This scoring rule does not instantly open the door.

**Evidence**  `PathGridDoorsBlockedJob.Execute, PathFinderJob.IndexCost, PathFinderJob.Execute`

[Trace in browser](../Web/chains.html#76.06) · [PathGridDoorsBlockedJob.Execute](../Web/index.html#lookup=PathGridDoorsBlockedJob.Execute) · [PathFinderJob.IndexCost](../Web/assembly.html#06001AAF) · [PathFinderJob.Execute](../Web/assembly.html#06001AAE)

[[RW 07 - Movement#07.01|Related investigation 07.01 · Measure terrain, doors, diagonal corners and fences]]

## 76.07

- [x] **Why can a pawn reconsider blockers far from both ends of a route?**

1. When collision handling applies, a blocking pass considers other spawned pawns. It avoids repeatedly marking an already flagged position.
2. Without a recent path containing other pawns, it skips candidates whose Manhattan distances from both start and destination exceed 32. A recent collision-prone route bypasses this particular distance screen.
3. After a successful result, the path follower inspects up to 20 upcoming cells. A collision can record a timestamp for later searches. Known danger records its own timestamp and breaks this inspection loop.

**Exceptions and recovery**  Destroyed, discarded and unspawned candidates fail before distance is considered. A candidate still has to qualify under collision rules. The recorded cost is a planning penalty, so moving pawns can still interfere later.

**Evidence**  `PathGridDoorsBlockedJob.CanBlockEver, PathGridDoorsBlockedJob.Execute, Pawn_PathFollower.PatherTick, Pawn_PathFollower.BestPathHadPawnsInTheWayRecently`

[Trace in browser](../Web/chains.html#76.07) · [PathGridDoorsBlockedJob.CanBlockEver](../Web/index.html#lookup=PathGridDoorsBlockedJob.CanBlockEver) · [PathGridDoorsBlockedJob.Execute](../Web/index.html#lookup=PathGridDoorsBlockedJob.Execute) · [Pawn_PathFollower.PatherTick](../Web/index.html#lookup=Pawn_PathFollower.PatherTick) · [Pawn_PathFollower.BestPathHadPawnsInTheWayRecently](../Web/index.html#lookup=Pawn_PathFollower.BestPathHadPawnsInTheWayRecently)

[[RW 07 - Movement#07.06|Related investigation 07.06 · Test congestion, pawn collision, passing and narrow corridors]]

## 76.08

- [x] **Why might two walkable endpoints fail to permit a diagonal step?**

1. A connection bit allows considering the diagonal neighbor. The neighbor itself must pass the index-cost threshold.
2. The search then constructs both orthogonal side positions. A side at cost 10,000 or higher, a side marked as a building, or a fence on either side without bashing permission disqualifies the diagonal.
3. A legal diagonal uses the diagonal move time. If it loses this check, the frontier can still expand a different connection, including an orthogonal route.

**Exceptions and recovery**  Permission to bash fences only relaxes the fence tests. It does not waive separate building or high-cost side checks. The follower can also detect later changes in route geometry.

**Evidence**  `PathFinderJob.Execute, PathFinderJob.IndexCost, Pawn_PathFollower.NeedNewPath`

[Trace in browser](../Web/chains.html#76.08) · [PathFinderJob.Execute](../Web/assembly.html#06001AAE) · [PathFinderJob.IndexCost](../Web/assembly.html#06001AAF) · [Pawn_PathFollower.NeedNewPath](../Web/index.html#lookup=Pawn_PathFollower.NeedNewPath)

[[RW 07 - Movement#07.01|Related investigation 07.01 · Measure terrain, doors, diagonal corners and fences]]

## 76.09

- [x] **What happens to an older frontier entry after a cheaper route reaches the same cell?**

1. The search starts with the start cell as its own parent. A candidate for an already open cell has a newly computed accumulated cost.
2. An equal or worse accumulated cost is skipped. An improvement overwrites the parent and priority and enqueues the index again. On removal stale priorities fail an approximate equality check, and closed entries are skipped.
3. The surviving parent chain determines the returned path. Finalization appends cells from the goal back to the self-parented start and records accumulated cost at the final index.

**Exceptions and recovery**  Closed neighbors are skipped before the later improvement logic. This does not guarantee a particular tie order across two equal-priority frontier entries. The expansion guard uses the number of grid cells.

**Evidence**  `PathFinderJob.InitalizeSearch, PathFinderJob.Execute, PathFinderJob.FinalizePath`

[Trace in browser](../Web/chains.html#76.09) · [PathFinderJob.InitalizeSearch](../Web/assembly.html#06001AB0) · [PathFinderJob.Execute](../Web/assembly.html#06001AAE) · [PathFinderJob.FinalizePath](../Web/assembly.html#06001AB1)

[[RW 07 - Movement#07.04|Related investigation 07.04 · Compare short and long routes with equal costs]]

## 76.10

- [x] **How can a completed path request still end in a failed job?**

1. A path request validates the start, destination and map. A pawn on a different map fails validation. A failed validation sets the nullable found flag to false.
2. Readiness is whether that flag has a value. TryGetPath can therefore return true when Found is false. The movement tick checks that state before consuming a path.
3. A successful handoff disposes the previous path, transfers the new path to the follower, clears the request’s path reference and disposes the request. This avoids releasing the newly adopted route.

**Exceptions and recovery**  A failed result triggers path failure. An invalid returned path is disposed. Disposing a canceled request also releases any path it still owns. Driver-specific failure handling then decides what the pawn does next.

**Evidence**  `PathRequest.ValidateInt, PathRequest.Validate, PathRequest.TryGetPath, PathRequest.ClaimCalculatedPath, PathRequest.Dispose, Pawn_PathFollower.PatherTick, Pawn_PathFollower.PatherFailed`

[Trace in browser](../Web/chains.html#76.10) · [PathRequest.ValidateInt](../Web/index.html#lookup=PathRequest.ValidateInt) · [PathRequest.Validate](../Web/index.html#lookup=PathRequest.Validate) · [PathRequest.TryGetPath](../Web/index.html#lookup=PathRequest.TryGetPath) · [PathRequest.ClaimCalculatedPath](../Web/index.html#lookup=PathRequest.ClaimCalculatedPath) · [PathRequest.Dispose](../Web/index.html#lookup=PathRequest.Dispose) · [Pawn_PathFollower.PatherTick](../Web/index.html#lookup=Pawn_PathFollower.PatherTick) · [Pawn_PathFollower.PatherFailed](../Web/index.html#lookup=Pawn_PathFollower.PatherFailed)

[[RW 07 - Movement#07.05|Related investigation 07.05 · Invalidate routes during construction and collapse]]

