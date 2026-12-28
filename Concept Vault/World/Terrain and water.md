# Terrain and water

## Arena streaming

Arena Survival keeps nine 32 by 32 regions active. The 96 by 96 tile array follows the survivor and has no fixed outer wall. Map.world_center offsets tile indices, camera bounds, navigation, terrain patches and mining picks. Objects retain world coordinates. Departing regions keep terrain, drops, containers, buildings and local packs in memory. Returning restores them without restocking. Wave attackers outside the active window retire so they cannot block the next round.

The sight shader reads a discovery mask built from world coordinates. Store one bit per discovered tile per run. Keep signed region division consistent across the origin. See round_trip_keeps_terrain_loot_player_and_exploration for crossing positive and negative boundaries, retaining a terrain edit, an emptied chest and discovery.

Direct control keeps a 0.24 tile body radius against steep terrain, matching built walls. Feet still use the center for steps and drops. Player::clear_banks resolves faces before corners to prevent drift across tile seams.

Direct control uses per-mesh bounds for the ten meadow rock variants. Their tops support feet and their height follows placement, rotation and natural scale. Bushes and flowers allow passage. Direct control uses a round trunk scaled to the tree. A tree between the camera and the controlled villager fades over about 0.14 seconds and returns to full opacity as the view clears. Camera pitch, orbit and canopy dimensions determine which trees fade. Check scenery_in_a_pit_supports_feet_without_blocking_the_air_above.
[[Terraformer]] · [[Building anatomy]] · [[Weather and smoke]]

## Terrain selection
The brush follows the first visible tile top or exposed cliff face along the cursor ray. Cyan corner marks show a cut on the selected face. The green outline previews a raise. Holding still after a cut keeps the same tile until the camera or pointer moves or a new stroke begins.

## Worked example
A dig brush covers tiles at heights 0, 2 and 4 in quarter steps. With step 1 the first pass yields 0, 2, 3. Next comes 0, 2, 2, then 0, 1, 1 and 0, 0, 0. The next stroke reaches −1 across all three. Flatten targets world zero.

- R swaps raise and dig. Shift reverses the step for a stroke. Alt-wheel changes width. A stroke tracks visited cells so holding the mouse still cannot repeatedly excavate the same square.
- Each height unit is 0.25 world units. Step is 1–4. Sculpting raises to 12 and digs to −12. Generated hills may already exceed the brush ceiling.
- Ungrouped objects other than buildings, bridges and lilies can block the brush. A building group rests on the maximum height of its ground-floor bounding rectangle. A single raised tile can lift the whole building. Lowering one high tile helps only when no other tile holds the group up.
- Standalone objects use their anchor height. Group levels add 2.6 units per storey.

## Water behavior
Settlement mining used to leave a dry Path after breaching a bank. Surface slices, cuts and single-step mining now call Map::flood after placing rock drops. Covered cavities stay dry. Version 2 loads repair old Path cuts bordering higher water once. Check a row of eight cuts at height -2 joined to a pond at 0. All eight should hold depth 2, with level banks dry. Deep flooded beds can reach -120.

For Water, bed = height − depth. Digging below the surface changes depth. Raising above the surface dries that tile. Grass and Erase restore the bed and clear depth. Water painted next to lower ground spreads across orthogonally connected lower cells. It preserves the bed and levels the surface. A diagonal contact alone does not connect pools. This is a flood fill with no conserved water volume.

In direct control, water with an explicit depth of four quarter steps or more triggers swimming. Older or painted water without a stored depth uses the distance to the nearest bank. The edge is shallow and channels are darker. Map::water_depth supplies this visual and movement depth without changing the stored bed. Bridges stay walkable. Swimming consumes stamina while moving. Stop to recover, or return to shore. Residents can swim through open water during ordinary work, hauling, and return trips. Work destinations remain on walkable land, and interrupted swimmers can route back to shore.

## Lake rendering

The water-only extended material in [town_water.wgsl](../../game/src/visuals/shaders/town_water.wgsl) samples the opaque scene through a rippling normal. It traces the reflected view ray against the camera depth prepass. Scenery beyond the viewport cannot appear in screen-space reflections. Keep the daytime and nighttime lighting in the normal PBR path. Check the flat library thumbnail separately from the world material.

In town_land.rs, scatter seeds decor from world coordinates. Sculta lakebed.glb supplies ribbed shells, aquatic plants and driftwood. Existing rocks share the same bed. Sway rotates plant roots, leaving their bases fixed. The visible bed depth is compressed for legibility. [town_bed.wgsl](../../game/src/visuals/shaders/town_bed.wgsl) projects Sand.png and riverbed.png in world space so edited rectangles retain a consistent grain size. Broad sediment patches break up the repeat. Depth cools the pigment and increases gravel cover. Dry sand uses the original material. Decoration has no collision and does not alter the swim or flood rules. Check lake.png, town1255.png and town1325.png after the Town replay.

The surface must use NotShadowCaster so sunlight can reach the bed. Keep the lakebed and shoreline props in the opaque pass. At grazing angles favor the reflection. At higher camera angles check that shells, logs and kelp remain readable.

[Shoreline replay](Hearth-lake.png) · [Underwater detail](Hearth-lakebed.png)

## If a tile behaves unexpectedly
Check [editor.rs](../../game/src/editor/mod.rs) terrain_targets → sculpt_step → stroke, then [town.rs](../../game/src/world/map.rs) Tile::bed, dry, Map::base and flood. For visuals check town_land.rs. Regressions include sculpt_targets_respect_cut_plane_steps_and_occupied_tiles and connected_water_fills_depressions_only. See [[Regression tests]].

## Fish schools

Every three simulated days, each connected body of water below capacity can produce one 12 cm fry. Two adults of the same species aged 12 months or older are required. Eels pair separately. Diagonal contact and different water levels keep populations apart. Capacity starts at four or the native stock plus one per 24 water tiles, whichever is higher. Releasing a pair can restart an empty pond. The Fishing Hole starts paused. Time must advance for growth and breeding. See [population.rs](../../game/src/entities/wildlife/fish/population.rs).

[town_fish.rs](../../game/src/entities/wildlife/fish/mod.rs) spawns groups of three to five with a single species per school. The map seed and school index select golden fish, striped perch or patched koi. Clearance checks every tile covered by the swimmer’s footprint at its own surface height. The group follows a moving center with separation, staggered formation and individual tail beats. Fish flee a moving player within 1.8 tiles on the bank or up to 2.5 tiles while swimming. Each fish finishes its burst before reacting to more movement. Standing still or floating lets the school regroup. A jump into water can interrupt a burst within 3.2 tiles.

[Fish profiles](../../game/src/entities/wildlife/fish/profile.rs) assign each swimmer a length in centimeters, weight in grams and age in months. The same home cell, species and slot reproduce those traits after a reload. Each simulated town day adds one month of fish age. Sleeping and faster simulation advance growth, while pausing stops it. Length approaches an adult limit and mass increases with length. Bank clearance reserves room for adult bodies. Roughly one school in five can contain a trophy fish of 92–121 cm at spawn, growing toward 128 cm where there is sufficient room. Eels have their own length and weight curve. Size controls visible scale, school spacing and shore clearance.

Bigger, heavier fish run faster and longer. They give you shorter rests and take more effort to reel in. Release to shed tension, then hold left during the rest. Villagers also take longer to land a large fish. The catch panel shows length, weight and age. Landing freezes that fish’s age, length and mass. Each catch occupies its own inventory slot. See [[Villagers and inventory]] for weight and meat yields.

### Shore fishing

Open Fishing Hole from the menu with F to practice with a rod in hand and 24 bait. Choose Fishing Hole again for a fresh pond. Esc resumes the current session and Build returns to the town. Pond inventory and catches are temporary.

In a town, equip a fishing rod through inventory or select it on the hotbar. Carry bait in pockets or a pack. Aim at open water within 8 tiles and left-click. Hold left to retrieve the unhooked bait at 1.22 tiles per second. Let go to pause and wait at the new spot. A fish or eel within 4.5 tiles can swim over if the water path is clear. The rod spends one bait per cast. Right-click to stop at any time. Release and press right again to block. With the rod out and no line cast, aim with the cursor or turn with the camera to change sight direction.

Wait through two to four light taps. When the float plunges, left-click within 1.35 seconds. Move the mouse to the opposite side of the screen from the fish’s run. The center is neutral. Pull farther from center for more resistance. Movement keys cannot move the angler or steer the rod during a cast. The handle follows the cursor while the tip bends back toward the fish. Move the cursor opposite the run to brake the fish. Hold left with a strong opposite pull to turn it toward shore and earn progress during the run. Countering also improves the next rest window. The cord thickens and turns amber at 60% tension and red at 82%. Release left to cool it. The white marker tracks tension. The gold bar shows actual distance recovered from the farthest run. It drops when the fish pulls away and stalls if the fish stops moving. Running fish leave a wake and rings. The reel clicks while turning. Only sustained reeling builds tension. Release at any time to return toward green, even if the fish is running away. A hooked fish jumps into the angler’s hands within 1.38 tiles or once its body reaches the first water edge facing the angler. The bank rule works up to 2.5 tiles back from water along the line. The gold bar uses that same landing point. The catch display shows the species and the live model’s nose-to-tail length in centimeters as the fish reaches the hands. Once the fish is in hand, left-click to keep or right-click to release. Holding the reel button cannot confirm the choice. The angler waits for a fresh click, even with full pockets. Release tosses the original fish into clear water. It splashes down after 0.85 seconds and swims away. The rod returns after either choice. See [[Crafting and recipes]] and [[Villagers and inventory]].

With the rod stowed, aim and press E near fish, perch, koi, turtles or frogs to catch them whole. Saved catches use the home cell and individual slot. Drop the catch ashore and use an axe. See [[Animals]]. Keep shadows and night shading when tuning near-surface visibility in town_water.wgsl.

## Surface wildlife and drift

Turtles periodically raise their heads and dive when approached. Leaves drift in small clusters. Frogs keep their original catch ID while swimming between connected water cells, hopping onto free floating logs and resting on clear banks within one height step. They dive and swim deeper when approached. Taking a log leaves its frog in the water. Aim at either end to take a log or use Nearby within 2.25 units of the wood. Floating leaves are collectible items and can wash ashore.

[town_fish/river.rs](../../game/src/entities/wildlife/fish/river.rs) uses the map seed and cell for collectible river wood and rock clusters. Logs and sticks are more common near shore. Placement excludes bridges. The renderer, E target and Nearby list share the same lookup. Successful transfers mark the cell in Map.gathered, which persists even after repainting the tile. Existing saves default to an empty collection. See [[Villagers and inventory]] for pickup and crafting.

## Wind and river pickups
Pond leaves travel across connected water of the same height. River sticks and slower logs cross water at the same elevation. Their source cells identify them across saves. Map.driftwood stores actual positions. Marks and active trips hold assigned pieces in place. Open banks within one height step turn driftwood into a normal ground drop and retire the original pickup. Rocks stay fixed. Frogs travel with their logs. Rendering, labels, clicking, Nearby and reach use the displaced position. Comparing exact horizontal coordinates would break pending gather orders as wind changes. Keep source identity stable through river::Find::same_source and check that gathering still consumes one seeded cell. See [[Weather and smoke]].
