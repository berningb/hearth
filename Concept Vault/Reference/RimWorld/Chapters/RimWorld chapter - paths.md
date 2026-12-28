# Local and world pathfinding

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/paths.html)

RimWorld answers two separate questions. Can this pawn reach a target under the current rules? If yes, which route does the cost search favor? The colony grid and planet map use different pathfinders.

## Colony map

### Reachability before routing

Walkable cells are grouped into regions. Reachability floods between connected regions through usable doors and passages. It can reject unreachable destinations without searching every tile. Results cache by pawn and traversal settings. Doors, walls, pawn capabilities, map changes, and danger options can make two pawns disagree about reachability.

Path requests carry a pawn, traversal mode, maximum danger, door and fence permissions, and settings for persistent danger, darkness, fog, and the buildable destination area. A door that is passable for a worker may be unavailable to another pawn or job. A search with a higher danger limit may accept a route an ordinary task would reject.

### Cost chooses the route

The path grid uses 10,000 as impassable. Walkable terrain and buildings contribute perceived movement cost. A* explores promising cells and can use region-level estimates. Pawn paths record total cost and whether region heuristics were used. The resulting route is a sequence of cells, not a straight line.

Example. A worker needs to reach a machine east of a closed door. If the job allows opening it, the direct path may win. A traversal mode can prohibit closed doors and route through an open corridor. If that corridor crosses cells above the job's danger limit, the request can fail even though a visible corridor exists. The target's interaction cell can also be reachable while its occupied center is not a valid standing tile.

### Movement and rerouting

Reachability and the path grid are updated when map blockers or costs change. Pawn movement follows the current path node by node. Jobs can separately fail when a target disappears, becomes forbidden, loses its reservation, catches fire, or can no longer be reached. A failed job may be replaced by another job or reissued through its think tree. That is not a universal live reroute of every path.

Reservations answer whether a pawn may claim a target. They do not mark a walking corridor as exclusively owned. Multiple pawns can plan through the same corridor. Physical interaction claims can prevent two workers using the same target at once. Avoidance and collision behavior is a separate movement layer, so a short path can still involve waits.

## How a detour wins

The search frontier orders cells by accumulated cost plus a weighted estimate of remaining travel. An ordinary cell takes the larger of grid and provider cost, adds 175 when flagged as blocked, and includes cardinal or diagonal movement ticks. An impassable provider value can veto it entirely. For a diagonal, the search tests both side cells for obstructions, including buildings and relevant fences.

Suppose every cardinal step costs 13, with no terrain surcharge. Four steps through one passable cell carrying the 175 penalty cost 227. Six clear steps cost 78. The longer route is cheaper. These are illustrative costs, not a universal pawn speed.

During movement the follower recalculates step time from the pawn’s speed, grid and building cost and terrain-tag modifiers. A 450-tick cap applies before job urgency adjustments. A periodic 30-tick check can request a replacement path. An approaching door or collision can also interrupt a step.

Verse.PathFinderJob.IndexCost and frontier update · Verse.AI.Pawn_PathFollower.CostToMoveIntoCell / NeedNewPath

## World routes

Caravans route across planet tiles with a separate A* search. The path cost includes tile movement difficulty and a road movement multiplier. The heuristic estimates remaining travel from tile distance and terrain difficulty. Best-road estimates receive a 0.5 discount. Search has a 500,000-step cap and may return no route when limits or impassable tiles prevent reaching the destination.

This produces a route preference, not the final calendar estimate. Caravan speed and actual travel duration depend on the group, carried load, terrain, weather and other world travel rules. A local pawn path cannot be used to infer caravan route cost.

## Useful distinction

| Question | Mechanism |
| --- | --- |
| Is any allowed route possible? | Region connectivity and reachability checks |
| Which colony cells should be crossed? | Pawn-aware path grid and cost search |
| Can this pawn claim the job target? | Reservation and work-giver checks |
| How does a caravan cross the planet? | WorldPathing over planet tiles |
| Will the visible shortest route be safe? | Job traversal danger settings and area restrictions |

When a villager stalls, inspect the job's end mode, danger limit, allowed area, target reservation and target reachability. When a caravan takes a surprising route, inspect planet tile costs and roads instead of colony movement settings.

Local evidence from Verse.Reachability, Verse.ReachabilityCache, Verse.PathFinder, Verse.AI.PathGrid, Verse.AI.PawnPath, Verse.TraverseParms, Verse.AI.PawnPathUtility, Verse.AI.JobDriver, RimWorld.Planet.WorldPathing and RimWorld.Planet.WorldPath.

Static inspection of installed RimWorld 1.7.5041. Exact path costs vary with pawn, job, map, mods and current state. This page does not measure live route selection or explain every avoidance collision rule.
