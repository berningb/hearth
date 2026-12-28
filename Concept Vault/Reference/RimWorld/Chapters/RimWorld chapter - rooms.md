# Roofs, rooms and fire

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/rooms.html)

## Can the roof stay up?

The local support test flood-fills connected roof cells within 6.9 cells of the test position. It checks the visited cell and its four cardinal neighbors for a roof-holding building, also inside the radius. The game can simulate a proposed roof while respecting no-roof designations.

A wall six cells away can support a continuous roof. A wall seven cells away fails this distance check. A support offset by five in both directions is about 7.07 cells away, also outside range. A gap in the roof can matter even when the wall looks close.

## Why furniture can make a room worse

Indoor space gives 1.4 points per standable cell, 0.5 per other normally walkable cell and zero for blocked cells, capped at 350. A room treated as psychologically outdoors gets 350 directly. Cleanliness sums applicable objects, filth and terrain and divides by cell count. Item contributions include stack count.

Impressiveness scales room wealth by 1,500, beauty by 3 and space by 125. Cleanliness starts at one and loses one point per 2.5 negative cleanliness. Values beyond a magnitude of one receive diminishing returns. The score blends 65% of the four-factor mean with 35% of the weakest factor. Very cramped rooms can then receive an extra penalty.

At the starting values all four factors equal one. Drop cleanliness to −2.5 and impressiveness falls from 100 to 48.75. Positive cleanliness gives no additional bonus in this particular calculation.

## How fire spreads

Fire size influences the interval between spread attempts. The formula starts at 150 ticks for size 1, subtracts 40 ticks per extra unit of size and has a 75-tick floor. At size 1.75 the interval is 120 ticks. The initial counter has a random offset. A spread attempt can still fail if the target cannot ignite. Fire also heats its surroundings. Extinguishing and heat movement are separate from the spread timer.

RoofCollapseUtility.WithinRangeOfRoofHolder · RoomStatWorker_Space / Cleanliness / Impressiveness.GetScore · Fire.SpreadInterval. The calculator starts with resolved room stats and omits individual pawn reactions.
