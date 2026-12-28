# Towns and saves
[[Start Here]] · [[Source map]]

## Settlement fog of war

Living villagers share sight within 18 tiles in settlement play. Lit ground and wall torches add nine tiles of shared sight. See [[Villagers and inventory]] for rain and shelter. Never-seen ground is black. Explored terrain and structures remain dim blue beyond current sight. Wildlife and ground loot require current sight. Exploration saves one bit per tile. Older saves start with the present villagers' locations because earlier routes were never recorded. Direct control keeps its facing and obstruction mask. Arena exploration, map editing and fishing practice are separate.

The settlement mask tracks explored locations, not a historical inventory of every object. Simulation continues offscreen. Terrain, structures, most static props and ground item models skip unexplored 4×4 patches. When checking performance, compare entity counts and timings at the same speed and stage of exploration. When gameplay checks are requested, verify that overlapping observers reveal the union, leaving dims a tile, saving and reloading preserves it, and a new map starts fresh. Check moving items, animals, player control, camera orbit and the return to editing.

## Starting a settlement

Normal launch and `--build` open Maps. The previous settlement stays paused until Play. Select a save to continue, or choose New map, pick River, Lake, Mountains, Coast or Dry Plains, then name the settlement and edit or reroll its seed. Switching terrain keeps the seed and any custom name. Dry Plains has no surface water. Place a Well from Utilities for drinking and washing. New settlement drafts and Watch use Dry Plains by default when the seed leaves remainder 3 after division by 4 (for example 731), otherwise River. An explicit player choice overrides the default. Lake starts on the west shore, Mountains in a pass beside a tarn, and Coast south of a sandy bay. Each page shows six saves with terrain thumbnails, seeds and sizes. The selected map has a larger preview and eight world details. Choose situation opens two illustrated cards. Click anywhere on Naked and alone (one settler) or Naked with friends (three settlers total). The gold border and check mark mark the current choice. Both groups start empty-handed without clothes, farms or stockpiles. Choose Zones → Growing to lay out a field. Reset reuses the saved terrain, seed and starting group. Older wilderness saves default to River. Back to map keeps the draft. Start settlement creates the named save. Main menu returns to the other game modes.

Map Designer keeps its existing terrain presets. Situation applies only to new game settlements.

## Alder Clearing

Choose Build → Maps → Clearing → Play. The fixed 50 × 50 preset opens with three villagers, a cottage, a well, a pond, harvestable plants, trees and nine loose piles. The asset library starts folded to keep the meadow visible. Use [[Storage]] for stockpiles and [[Villager routines]] for orders. Renaming the settlement preserves planning tools. Existing maps keep their contents.


## Continuing unfinished work

Saving records the walk, remaining supply stops, work progress and delivery instructions. Building, furniture relocation, station work, bedside visits and surgery resume at the unfinished stage. Beds and resting or carried patients retain their assignments. Doctors recheck patients, orders and anaesthesia. Watch workers preserve resource trips, farming, baking and construction stages. Designated animals use their saved mark and update the route when the animal moves. A cancelled mark releases the worker. Fishing rechecks the live catch and retains elapsed cast time and previously spent bait. Torch placement rechecks wall support on arrival. Unmarked prey, pasture escort routes and combat return to the planner. See [[Crafting and recipes]] for personal crafting queues.

A worker owns each fetched supply exactly once in equipment or cargo. A pickup still waiting on the ground has to match its original source. Loading removes claims on missing targets. Older towns with only a marked order use the original target lookup. Switching towns copies pending orders to autosave before activating the new slot.

Check before and after pickup and during surgery. Compare loose, packed, carried and stored quantities across repeated loads. Verify the bed, operation request, anaesthesia and remaining operation time. The loader keeps the last published slot when a temporary write fails. Regression checks live in `town_colony/saved_work.rs` and `editor.rs`.

## Reset a map

Choose Maps → a saved map → Reset map. Review the replacement preview and choose Confirm reset. Cancel or Esc leaves progress intact. Alder Clearing restores the starting camp even after a rename. The original 64 × 64 seed-0 village restores its starter layout. Other maps reset to blank terrain of the same size. The name and slot stay the same. Resetting the current map also replaces its autosave and clears undo history. Resetting another map keeps the active settlement open. Export first to keep a copy.

Maps opens the named save list and terraformer. Edit the name, choose Plains, Highlands, Beach, River, Lake or Blank. Preview seed, dimensions, trees, rocks, hills, water and animals. Reroll updates the draft. Play saves the active map before switching. Ctrl+S saves. Export creates JSON in Downloads. Drag a native map JSON into the editor to import it.

- Local map folder is `%LOCALAPPDATA%/Hearth`. Autosave is town-0.json. Named maps use town-1.json through town-255.json.
- Legacy native saves load through editor.rs read_map. Missing new fields need serde defaults. Imported maps receive a new slot on save.
- Arena crate data is separate in yard-storage.json. Avoid overwriting a player's active save when testing. The automated town replay uses a temporary folder.
- [Map state](../game/src/world/map.rs) holds people, settlement and drop data. [Atlas](../game/src/world/maps.rs) handles previews. Web saves are a different format.

See [[Verification]] for the two-map round trip.

## Settlement minimap

The upper-right minimap follows camera focus in town and Watch. Direct control shows the player and heading. North is up. Unknown terrain stays black, explored ground dims outside shared sight, and the town panel closes for map choice and the main menu. Arena keeps its hazard and survivor overlays. See [[Roadmap]] for the captured view.
