# Asset catalog

[[Reuse library]] · [[Reference workflow]]

Read [[Workshop acceptance]] before adding, importing or changing assets. It defines canonical cards, required states and validation.
[[Start Here]] · [[Controls]] · [[Lighting and art]] · [[Source map]]

The builder groups native tools, inventory pickups and Workshop scenery by purpose across Build, Home, World, Gear, Items and Clothing. See [[Build tools and panels]] for navigation and game/src/editor/build/categories.rs for the mapping. Empty categories are hidden. Names in code formatting match the library IDs. For future features see [[Design backlog]].

- [[#Buildings]] · [[#Rooms]] · [[#Doors]] · [[#Surface variations]]
- [[Props and scenery#Props|Props]] · [[Props and scenery#Water|Water]] · [[Props and scenery#Terrain|Terrain]]
- [[Props and scenery#Creatures|Creatures]] · [[Props and scenery#NPC|NPC]] · [[Props and scenery#Items|Items]] · [[Props and scenery#Defense|Defense]]

Sizes are width × depth in tiles before rotation. Odd quarter turns swap the axes. Buildings and rooms must fit inside the map and avoid other interiors on the same level. Placement clears overlapping outdoor trees, bushes, flowers and rocks. Each storey rises 2.6 world units.

## Buildings

| ID | Tiles | Floors | Roof | Per-floor furnishing targets |
|---|---|---:|---|---|
| `Cottage` | 5×4 | 1 | Gable | Bed, Shelf, Table, Chair |
| `Bakery` | 5×4 | 1 | Gable | Counter, Table |
| `Inn` | 7×6 | 2 | Gable | Bed, Shelf, Table, Chair |
| `Market` | 7×6 | 2 | Gable | Counter, Crate, Shelf |
| `Workshop` | 6×4 | 1 | Gable | Counter, Table |
| `Tower` | 3×3 | 3 | Hip | Chest, Crate |

The Defense tab adds [[Props and scenery#Defense|Keep]]. All buildings above except Tower try to add a ground-floor stove. Workshop starts in Timber, Tower and Keep in Stone, the rest in Plaster. Building names describe layouts. Colony work orders are listed under [[Props and scenery#Items|Items]].

## Rooms

Each room starts as one uncovered storey. Furnishing skips occupied or missing tiles. At 30 usable tiles, furnished interiors can gain extra decor. Resizing preserves hand-placed and hand-moved pieces.

| ID | Tiles | Starting contents or use |
|---|---|---|
| `Bedroom` | 6×5 | Bed, Chest, Desk, Chair, Rug |
| `Kitchen` | 6×5 | Two Counters, Shelf, Table, two Chairs, ground-floor Stove if space permits |
| `Lounge` | 7×6 | Sofa, Table, Chair, Shelf, Rug, Lamp |
| `Library` | 6×6 | Four Shelves, Desk, Chair, Lamp |
| `Room` | 5×4 | Empty, excluded from automatic extra decor |
| `Stairs` | 1×3 | Floor link, automatic choice when width ≥5 and depth ≥4 |
| `Ladder` | 1×1 | Compact floor link for smaller storeys |

Keep a route open from the entrance to the link and the bed. See [[Villagers and inventory]].

## Doors

The Door card owns automatic stone entry steps. They use the building's existing stone and sill finish, follow terrain at runtime, and cost no separate item. See [[Building anatomy]] for movement checks. Workshop's flat preview shows the standard sill.

Each targets one building edge. The wall renderer supplies automatic features. A placed fixture overrides that edge. Use [[Props and scenery#Props|Wall]] to fill an opening.

| ID | Effect |
|---|---|
| `Door` | Passable doorway with a door |
| `Opening` | Open passage without a door |
| `Window` | Standard pane |
| `Casement` | Casement pane |
| `Curtains` | Curtained pane |

All three pane styles retain the wall barrier and support exterior window lighting. Rotate on an attached fixture swaps Door with Opening or Window with Casement. Curtains rotate to Window.

## Surface variations

Building assemblies use `game/assets/kit.glb`, `curves.glb` and `support.glb`. The builder combines these pieces at runtime. Corners can be Square, Rounded or Diagonal. Roof shape is separate from texture. Saved roof codes are 0 automatic, 1 Flat, 2 Terrace, 3 uncovered, 4 Hip and 5 Gable.

Wallpaper reads 30 PNGs from `game/assets/textures/house/`. The UI shows Roof before Floor. The following indices follow the shared texture array.

| Picker | Array indices | Files without extension |
|---|---|---|
| Walls | 0–11 | `wallPlaster`, `wallTimber`, `wallStone`, `wallClay`, then the same order with suffix 2, then 3 |
| Floor | 12–20 | `floor1` through `floor9` |
| Roof | 21–29 | `roof1` through `roof9` |

The nine tint values in palette order are `ffffff b24c36 467975 ca883d 465677 728349 965675 643f2c f5dcaa`.

Source checks under `game/src/` · `town_ui.rs` GROUPS and SURFACES · `town.rs` Object::at, Map::place, furnish and connector · `town_buildings.rs` wall_layout and storey · `editor.rs` proposal and Rotate.

## Workshop wardrobe

Use the local Hearth Wardrobe shortcut to start a fresh Workshop server. The Asset library presents only models. Source files remain beside the GLBs in library/Wardrobe. The collection contains 220 distinct models, including 20 preset outfits and 10 material samples. Select Sets and Customize outfit or use Wear in Character maker on individual pieces. The fitting room compiles temporary Sculta previews. Randomize changes colors, hair and compatible wardrobe pieces. Save to Library stores the current preview and recipe under Characters regardless of Variants. View Characters opens that collection. Build characters saves a six-joint character with its recipe. The Oak Pathfinder example shows a custom outfit.

Character jobs accept skinTone 1–8 or Custom, skin and hair colors and ward-prefixed slot names. See forge.py WARDROBE and sets.json. Hair dye also tints mustaches. Headwear covers hair. Armor replaces clothing, handcuffs replace gloves and capes replace back equipment. Necklaces, rings and earrings use independent slots. The cuffs follow separate arms. The 48 hand-held weapons and 10 shields are cosmetic models. Clear hand-held props before publishing a character with gameplay gear. Publishing a villager affects every map. No shared game override was installed.

materials.json describes possible gathering and processing for oak, flint, basalt, obsidian, copper, bronze, iron, steel, cotton and leather. Actual harvesting and crafting remain future work. Workshop search and the model shelf filters can locate assets by material.

