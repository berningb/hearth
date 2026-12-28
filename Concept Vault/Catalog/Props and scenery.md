# Props and scenery
[[Asset catalog]] · [[Start Here]] · [[Villagers and inventory]]

Each listed model defaults to **1×1 tile** unless marked. Source names refer to GLBs under `game/assets/`. The renderer groups pieces by node prefix. New room furnishings use native procedural pieces in `game/src/world/room_furniture.rs`. Placement footprints can differ from the visible mesh.

Floating animal sleep Zs are pass-through UI effects in `town_ui/snooze.rs`. They follow sleeping herd animals, birds, registered wildlife and aquatic animals. They have no inventory item or separate recipe.

## Meadow collection

Town selects one of ten models per scenery type using `scatter(x, z) % 10`. The Yard uses the rock and flower families. Placement IDs, navigation and save data stay unchanged. These decorative meshes have no inventory actions. The original forestkit flowers, rocks and sedge remain available. Find the 30 meadow Sculta sources and matching GLBs together in `game/assets/models/meadow`, with pairs in Workshop under Meadow.

## Props

Walking and route searches sample live cart beds, wheels, shafts, covered wagons, hitch bars, troughs and livestock via `yard_blocks`. Bounds use the current pose and allow escape from initial overlaps. Bushes and small ground props use finite heights. Grass, flowers, lilies and rugs allow passage. Gate openings allow passage. See AGENTS.md for required asset physics.

In direct control, a successful axe hit shows a three-segment bar above the tree. Each filled segment represents one hit left. The bar stays visible for 30 seconds after the latest hit, then fades over 1.5 seconds. It disappears as soon as the tree falls. Saving keeps the cuts, and loading leaves the bar hidden until the next hit.

| Library IDs | Source | Use |
|---|---|---|
| `Wall` | Building kit | Draw a freestanding barrier or close a building edge. Opposite faces of the same straight freestanding edge cannot stack. |
| `Stove` | stovekit | Dedicated model with pipe and cap replaces the kit stove. Smoke settings are Auto, Light, Heavy and Off. |
| `Tree`, `Pine` | kit | Chop for four wood each. |
| `Fir`, `Maple` | forestkit | Same chop yield. |
| `Bush`, `Rock` | kit, meadow/rock0-9 respectively | Outdoor obstacles. |
| `Flowers` | meadow/flowers0-9 | Walkable wildflower scenery. |
| `Sedge` | meadow/sedge0-9 | Walkable grass tufts in Water. The lawn texture is separate. |
| `Lamp` | kit | Tall light, range 5.6 world units. |
| `Lantern` | pixlantern | Low light, range 2.65 units. |
| `Fence` | kit | 2×1 barrier. |
| `Bench`, `Sofa`, `Desk` | kit | 2×1 furniture. |
| `Well` | kit | 2×2 outdoor fixture. |
| `Path` | house/floor7.png | Shortcut to [[#Terrain]]. |
| `Table`, `Chair`, `Shelf`, `Counter`, `Plant` | kit | Interior furnishings that block walking. |
| `Bowl`, `Mug` | forestkit | Low solid decorations with finite walking collision. |
| `Vase`, `Crate` | forestkit | Solid decorations. |
| `Stool`, `Crib`, `Bathtub`, `Feeding trough`, `Water trough`, `Weapon rack`, `Armor stand`, `Forge`, `Anvil`, `Fermentation barrel`, `Medicine cabinet`, `Herbalist table`, `Training dummy`, `Altar`, `Instrument`, `Throne`, `Banner`, `Artwork`, `Games table`, `Bar counter`, `Stonecutting bench`, `Fine workbench`, `Water barrel`, `Large table`, `Locked chest`, `Animal bed`, `Nesting box`, `Door bar` | `town_room_furniture.rs` | Native composite models for room requirements. See [Asset states](Asset%20states.json) for recipe and physics registration. |

The sliced 160×160 furniture icons are under `game/assets/icons/painted/custom/`.
| `Chest` | pixchest | Furniture with named material swatches. Set the colony store separately in Colony. |
| `Bed` | kit | 1×2 rest destination. Villagers can seek beds upstairs via a reachable floor link. |
| `Rug` | kit | Walkable floor covering. |

For resizing, Alt targets Bridge, Table, Desk, Bench, Palisade, Rug and Fence directly. See [[Controls]].

## Water

- Workshop Imports contains editable Sculta and GLB versions of river_snag, river_birch and river_twig. These are pickup models for Log and Stick. River rock clusters reuse rocks.glb. Loose sticks reuse the forked river_twig at 89% scale. Ground position sets a stable direction for drops and newly scattered sticks. Existing debris retains its saved angle. Sticks allow passage and supply arrow and torch recipes. Fitted splints still use straight wood.
- pond_frog, pond_turtle, pond_leaves, pond_perch and pond_koi are scenery. See [[Terrain and water]].

- `Water` paints terrain. `Bridge` marks its footprint as a crossing for both villagers and controlled walking.
- `Lily` floats near the surface. `Sedge` adds shoreline foliage. Both allow passage.
- Bridge and Lily come from `waterkit.glb`. Sedge comes from `sedge.glb`.

## Creatures

[[H-workshop-parts-bird-bird-43e72ede|Bird]] • Saved wildlife from wildlife.glb. Flying birds pass over ground navigation, land on trees or dry ground and support inspection, combat and Hunt now. One meat and one feather supply cooking and crafting. See [[Animals#Birds]].

Nest layers reuse river twigs. A pale egg sits inside the rim. Select the supporting tree or crown for the nest panel. Tree loss drops unfinished sticks or a finished Bird nest and any unhatched Egg. Chicks remain individual Birds.

[[H-workshop-game-assets-truffle-64974aa3|Truffle]] • Longhair calico. Animals, art/truffle.sculta. Feline rig, 15 groups and nine Workshop actions. Standing, Walk, Trot, Gallop, Jump, Rest, Hit reaction, Collapse and Sleep. Select Standing to reset. Ground roaming uses Standing and Walk. No gathering, inventory or combat. For live movement see [[Animals#Placed creatures]].

[[H-workshop-game-assets-ashfall-94e6846c|Ashfall]] • Animals. A volcanic equine with a swept mane, tapered tail and ash marks, adapted from the courser in art/ashfall.sculta. Live roaming, including jumps onto reachable banks and swimming. Workshop has 11 actions including Jump, Swim and Rest. Standing, Walk, Trot, Gallop and Sleep loop. Graze and Hit reaction return to rest. Collapse settles until reset. Select Standing to reset. In game, use the existing horse controls to ride, feed, tie or hitch Ashfall. See [[Animals]].

[[H-workshop-game-assets-dunecoil-04699607|Dunecoil python]] • World → Animals. Sculta source art/dunecoil.sculta. The 33-group serpent profile loops Rest, coiled Slither and Sleep, returns from Strike and Hit reaction and settles in Collapse. Select Rest to reset. On open ground the python explores using Slither. Strike is a preview. No equipment or loot.

[[H-workshop-game-assets-piplet-b7dac59d|Piplet]] uses the Hearth apple palette, a leafy stem and a petal crown. This World → Animals library character is a Sculta slime with an origin at floor level. Its single body group keeps the face and leaf attached through Standing, Hop, Squash, Hit reaction, Collapse and Sleep. Hop returns to the ground. Collapse holds its endpoint. Switch to Standing to reset. [[H-workshop-game-assets-orchardbed-735b9e4c|Orchard blossom bed]] is fixed Home → Decor turf with fallen flowers. Piplet hops on the map. The bed stays fixed. No survival acquisition, inventory or combat.

[[H-workshop-game-assets-morel-81b9c8f9|Mushroom monster]] • World → Animals. The short-biped template moves seven rigid groups on the editable morel model. Standing, Walk and Run loop. Headbutt, Spore burst and Hit reaction recover to rest. Collapse stays down and Sleep shows Zs. Switch to Standing to reset. Morel walks on the map. No equipment, damage, pickups or survival recipe. [[H-workshop-game-assets-mossring-16733dc8|Woodland mushroom ring]] is a separate fixed display base in Home → Decor. Both are Sculta assets. See [[Verification]] for profile checks.

Whole game IDs 28 and 35–43 reuse gobbler, stag, courser, hen, hare, pond_frog, shoal, pond_perch, pond_koi and pond_turtle respectively. Product icons and drops 44–47 reuse the stag coat, pale groundItems meat pieces, gobbler tail fan and pond_turtle shell pieces. Source assets and Workshop slots are unchanged.

Ginger cat (`Workshop/Game/assets/cat`) uses `art/cat.sculta` and `assets/cat.glb`. Find one near the village path, in the first available animal slot on generated maps, or under World → Animals. Existing saves can add one in Build. A loose ground-level cat pauses, looks around and walks on dry tiles. Small companions allow player and villager passage. No gear, hunting or combat behavior. After five completed steps it leaves one loose feather. The saved tended counter caps this at one gift per cat. Pick it up or use Nearby with one stick to make three arrows in Essentials, no table needed. Workshop Standing and Walk use the game transforms. Hit reaction, Collapse and Sleep are staged previews.

Goblin warrior (`Workshop/Game/assets/goblin`) uses `art/goblin.sculta` and `assets/goblin.glb`. Find the card under World → Animals. Standing and Walk use the Workshop transforms in town_goblin.rs. Hit reaction, Collapse and Sleep are staged previews. In town the placed goblin becomes a saved settler. Select it and press K for direct control. The staff is a melee weapon with its own thrust and sweep.

Hares hop between tiles and swim across water. Colony hunters bring back three meat and leave hide and bone. A player can carry or butcher the hare.

## NPC

`Villager` uses `villager.glb`. Select one for colony work, needs and equipment, or press K to take control.

## Items

Wearable containers and fittings are portable gear. The editable Sculta recipes and game GLBs share the names beltbag, scoutbag, trailbag, rangerbag, porterbag, canteen and bedroll under game/assets and Workshop library/Game. Backpacks retain Herbalist Satchel shoulder anchors. The bedroll reuses the roll and bindings from Wardrobe/Equipment/Camp Bedroll. See [[Villagers and inventory]] for IDs, recipes and socket rules.

`Wood` and `Grain` use `groundItems.glb`. Wood is a placed prop. Harvesting Grain adds three grain to the bag and resets the plot for planting. Trees, hares and grain qualify for orders when ungrouped, on level 0 and at zero object elevation. Hauling transfers bag resources to colony stock. Equipment is tracked separately.

## Defense

| ID | Source | Use |
|---|---|---|
| `Stakes` | palisade / stakes | Solid obstacle |
| `Palisade` | palisade / braced | Resizable barrier. Free-standing 1x1 pieces join across edges and diagonals on the same level and grid offset. Bends follow four posts along a curve. Resized pieces retain manual alignment. |
| `Gate` | palisade / fortgate | 3×1 passable span |
| `Keep` | [[Asset catalog#Buildings|Building assembly]] | 7×6, two floors, Stone walls and Terrace roof, Stairs, Chest and Crate |

These pieces shape movement and shelter. Town combat remains outside this catalog.

## Terrain

Terrain edits change map cells. `earthblock.glb` supplies the ground mesh.

| Tool | Effect |
|---|---|
| `Raise`, `Dig` | Change height in steps of 1–4 quarter units. Shift reverses direction. Dig trims high spots first on uneven ground. |
| `Flatten` | Set eligible heights to zero. Sculpting under water changes bed depth and triggers a flood check. |
| `Grass` | Dry the tile and restore grass.png. |
| `Sand` | Dry sand using Sand.png. |
| `Path` | Dry paving using house/floor7.png. |
| `Water` | Paint water with animated refraction.png. Use Bridge for a crossing. |

Source checks under `game/src/` · `town_land.rs` PROPS and load · `town_light.rs` · `town_smoke.rs` · `town_nav.rs` · `town_player.rs` · `town_colony.rs` work · `editor.rs` terrain_targets and stroke.


## Portable gear and supplies

See [[Villagers and inventory]] for rules. The new portable models use existing assets in game/assets. Cloth (22) uses bandage_roll.glb. Water cup (23) uses the Workshop mug in watercup.glb. Waist pack (24) reuses backpack.glb at hip scale. Jewelry box (25) uses the Workshop chest in jewelcase.glb with its named material colors. Amber ring (26) uses the Workshop Amber Band in amber.glb. These share the atlas and ground previews. No Workshop slot changed.

## Portable torch

Item 27 uses torch.glb and art/torch.sculta. Workshop imports torch-2d2da7f and torch-c96124c contain the model and source. A stick and cloth make one torch. Equip in Hand or attach to a compatible light or flex loop. Arena and settlement share the raised grip, animated flame, seven rising embers and 18 m light range (2,100 lm by day and 75,000 lm at night before flicker). Visual effects have no collision. See [[Villagers and inventory]].

### Goblin staff
Pickup Staff (item 48) reuses the staff pieces of the existing goblin GLB. A newly awakened goblin carries it. Unequip to store or drop, pick up and equip to strike. Workshop drop, fracture, held, walk and swing are staged previews. This is existing NPC equipment, with no new crafting recipe. Use the embedded model for both the inventory portrait and settlement so a missing external Workshop does not substitute a human. Check the Sight replay and goblin save tests.

## Garden fixtures

Build a Bird feeder with two planks and two sticks, a Seed basket with three sticks and string, or a Scarecrow with three sticks and two cloth. The feeder accepts grain, fruit and seeds. Store seeds in baskets to keep them available for planting. Deposit from inventory or use the existing Haul to stockpile command on loose food or seeds. Seed baskets have higher default haul priority than feeders. Change each store's filters and priority from its storage panel. The feeder must contain a food the visiting bird prefers. Scarecrows protect nearby plants.

The geometry uses the same native wood palette and cuboid parts as the other craft fixtures. The tray has a visible open top, the basket uses alternating weave rows, and the scarecrow has a straw hat and belted coat.
