# Terraformer
[[Start Here]] · [[Towns and saves]] · [[Terrain and water]]

## Make a world
Use Maps to start a draft, choose a landscape and adjust size, trees, rocks, hills, water and animals. Reroll changes the seed. Review the preview before Play. To keep two distinct worlds, give each a name and save separately. Changing the seed cannot reproduce edits made after generation.

| Preset | Actual generation rule |
|---|---|
| River | A winding strip near X = 12, widening with the water setting |
| Beach | Coast follows Z near −12. Water shifts the shoreline |
| Lake | Circular basin centered at the origin |
| Highlands | More pronounced relief and a narrow winding channel near X = −8 |
| Plains | Open land. Adding water uses the lake basin |
| Blank | Empty square, bypassing all density sliders |

## Reproducibility
[Atlas::generate](../../game/src/world/maps.rs) builds the preview draft. Density array order is vegetation, rocks, hills, water, animals. [Map::generate](../../game/src/world/map.rs) uses a seeded integer generator and sine waves. Zero water suppresses water features. The shore strip is under 1.3 tile units. Hills ramp up beyond the central ten tiles. Natural scenery starts beyond nine tiles on dry land. The vegetation slider also influences bushes and flowers.

The Atlas suppresses random animals in the first pass, then tries to place the requested number of hares on unique unoccupied dry cells. A crowded map can run out of candidates. The default village uses its own 64 × 64 river setup with paths and bridges. Check the draft_matches_preview test before changing seed consumption.

[[Visual atlas]] · [[Save format]]
