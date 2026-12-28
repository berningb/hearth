# Prepare, move and arrive

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/travel.html)

A caravan is a travelling group with an inventory, shared route and member needs. Before leaving, the game gathers selected pawns, animals and goods. Once on the world map, terrain and load affect speed, while food and rest continue to matter.

## Formation is a logistics job

Items selected in the formation dialog do not teleport into a shared bag. Pawns collect them at the colony and load carrier animals or caravan inventory. The preparation flow handles food, animals and downed pawns in separate steps. An unreachable item, missing carrier or invalid participant can delay formation. The gathered count, carried count and final caravan inventory can differ.

Pack animals increase available carrying mass. A rideable animal can separately improve movement speed. An animal may contribute to both if its stats and role qualify. Carry capacity is not a promise of faster travel: filling that capacity slows the caravan.

Dialog_FormCaravan · CaravanFormingUtility · LordJob_FormAndSendCaravan · TransferableUtility · Caravan.GiveSoldThingToCaravan

## Mass changes speed nonlinearly

A fallback of 3,300 ticks per tile corresponds to about 18.18 tiles per full day of continuous travel. The ordinary group calculation uses human movement ticks, the group and its load. For positive capacity, the mass multiplier goes from 2 when empty to 1 at capacity.

At 50 of 100 mass, the speed multiplier is 1.5. At 100 it is 1. At 101 the caravan is immobilized. The movement gate checks whether mass exceeds capacity, independently of the speed calculation. That result can be cached for 60 ticks. Night rest, a manual pause or all owners being downed can also stop movement.

Caravan.ImmobilizedByMass / CantMove · Caravan_PathFollower.MovingNow · CaravanTicksPerMoveUtility.GetMoveSpeedFactorFromMass

For ridden animals, the calculation takes the fastest eligible animal factors up to the number of humanlike pawns, fills remaining slots with 1.0 and averages them. More rideable animals than humanlike pawns do not all boost this calculation. The caravan-bonus factor is averaged separately across pawns with that bonus. A shuttle returns zero movement ticks in this calculator.

CaravanTicksPerMoveUtility.GetTicksPerMove / GetMoveSpeedFactorFromMass · CaravanInfo.MassUsage / MassCapacity

## Food comes from the travelling inventory

When a caravan member is hungry, the needs tracker looks for edible goods already in the caravan and selects the eligible item with the highest food score. If none is available, the caravan can notify the player that it ran out of food. The route planner does not conjure supplies or make a stockpile accessible from the road.

Foraging can add food from the terrain, but depends on plants, biome, season and pawns capable of gathering. Pack animals that cannot forage, or a caravan outside a useful growing season, should not be treated as an assured food source. Bring a reserve calculated from the trip duration and the actual members.

## Rest and bedrolls

Ordinary walkers recover rest while the caravan is stopped. The tracker also ticks rest for a pawn in a caravan bed or carried by the group, even while moving. It uses the current bed’s effectiveness when available and a fallback otherwise. An exhausted walker and a carried passenger can therefore have different rest trajectories on the same route.

Caravan_NeedsTracker.TrySatisfyRestNeed / TrySatisfyFoodNeed · CaravanInventoryUtility.TryGetBestFood · CaravanPawnsNeedsUtility · Pawn.CurrentCaravanBed

## Foraging under a load limit

The base progress rate is 0.0001 per tick. Stopping outside night rest doubles that rate. At a constant base rate this gives six intervals per game day, versus twelve at the doubled rate. The biome supplies a food type and forageability. The game rolls a whole-item quantity and checks spare carrying mass. With 2 mass units free and food weighing 0.5 each, at most four fit, even if the roll yielded six. The forecast and the inventory gain can differ.

ForagedFoodPerDayCalculator.GetProgressPerTick / GetForagedFoodCountPerInterval · Caravan_ForageTracker.ForageTrackerTickInterval / Forage

## Terrain and the route

World pathfinding compares tile movement difficulty and road multipliers. Roads can reduce the expected cost. The tile path is separate from the pace formula above. A short route across difficult terrain can take longer than a longer road route. Weather, biome hazards, route events and the group’s speed make arrival estimates vary.

Before forming, compare the planned route with food and rest reserves. Add enough mass for useful supplies, then check how much that load slows the group. After departure, inspect actual movement and needs rather than assuming the formation estimate remains exact.

WorldPathing.FindPath · CaravanTicksPerMoveUtility · Caravan_NeedsTracker · Data/Core/Defs for pawn and item stats. Static inspection only. Food calculations and every foraging modifier remain incompletely traced. No live caravan or save was run.
