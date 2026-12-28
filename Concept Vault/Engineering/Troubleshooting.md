# Troubleshooting
[[Agent lookup]] · [[Regression tests]] · [[Verification]]

| Symptom | First comparison | Next note |
|---|---|---|
| A wall drag moves the entire house | Single hit, Alt state and last double-click position | [[Selecting and editing]] |
| Only part of the roof changes color | Brush scope, occupied cells, prior overrides | [[Roof and wall finishes]] |
| Raising a terrace fails | Group above, selected level, max floor, footprint holes | [[Building anatomy]] |
| Front wall vanishes or cursor hits an invisible face | Manual cut, camera direction and pick height | [[Camera and visibility]] |
| Water drains or seems too high | Surface height versus bed, connected neighbors | [[Terrain and water]] |
| A villager waits outdoors | Stay here, clock, door state, reservations and connector landings | [[Indoor routes and direct control]] |
| Tab shows the wrong bag | Selected object, possession, active overlay, town adapter | [[Runtime order]] |
| Equipment duplicates or disappears | Held slot, worn slots, quantity, durability and save owner | [[Save format]] |
| An arrow floats or rotates incorrectly | Local hit coordinates and rig attachment during pose | [[Character rigs and equipment]] |
| An injury cannot be treated | Lodged arrow, target part, supplies and treatment state | [[Arena injuries and treatment]] |
| A thumbnail shows an extra creature | Shared studio visibility and cleanup | [[Art files]] |
| Warm windows disappear at night | Emissive mask, depth and pipeline state | [[Lighting and art]] |
| A map fails import | File size, dimensions, tile count, enum ranges and legacy defaults | [[Save format]] |

## Small bug report
Record mode, world or seed, selected object, active input modifiers, expected outcome, observed outcome and the shortest reproduction. Include a single useful screenshot or assertion. Save the failing case as a test when practical. Keep large logs under the existing checks directory.

## Workshop library junction

If every model reports an invalid path after moving the library into the vault, compare the resolved model and resolved library root for containment. Convert the validated path back to a Workshop-relative name before writing references. Check with python game/tools/hearth_refs.py sync --full and python game/tools/hearth_refs.py check. A model outside the resolved library must still fail.

## Settlement freeze during pickup planning

Windows recorded AppHangB1 on 23 December at 17:48 with no stack. The last save had 402 drops, 2,680 objects and one worker. The specific cause remains unconfirmed. The item panel now queues pickup orders without building routes on click. Failed delivery searches exclude all unreachable storage approaches together. Pickup planning resumes across passes. If frames stop during active play, check the local Hearth save folder for last-stall.txt and compare its timestamp with frame-times.csv. The phase is a clue, not proof of cause.
