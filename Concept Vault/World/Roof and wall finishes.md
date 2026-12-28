# Roof and wall finishes
[[Building anatomy]] · [[Asset catalog]] · [[Lighting and art]]

## What is being edited
| Scope | Stored data |
|---|---|
| Storey | finish, floor_finish, roof_finish, color, roof |
| Roof tile | roofs for style and roof_colors for tint |
| Wall tile and direction | walls for tint and wall_finishes for material |
| Exposed outside corner | corners keyed by local tile and adjacent side pair |

Roofs use 0 default pitch, 1 flat, 2 terrace, 3 uncovered, 4 explicit hip, 5 explicit gable. Tower and Keep default to hips. Corner absence means square, 1 round and 2 bevel. The corner occupies the tile transition between adjacent runs. Preserve the opening width on the remaining straight cells.

## How the renderer decides what to draw
The floor above covers part of a lower footprint. Check uncovered and roof_sections in town_buildings.rs before changing the roof mesh. Painting a tile must not expose the attic or grow a railing on an interior seam. Keep roof structure and tint independent. A railing belongs at an exposed drop.

## Common regressions
- If one tile edits a whole roof, inspect selection bounds passed to edit_section and whether a whole-storey command consumed the event.
- If a color stops at older painted tiles, inspect paint.rs roof_cells. Check brush width at the map edge and sample both tint and finish.
- If Y changes plaster when targeting a corner, compare corner hit priority with the wall and whole-building state.
- If a window preview turns red near a curve, inspect available straight cells, existing openings and side orientation.

See [[Regression tests]] for exact filter names. [Brush code](../../game/src/editor/build/paint.rs) · [Geometry](../../game/src/world/buildings.rs)
