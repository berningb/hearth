# Build tools and panels
[[Interface guide]] · [[Selecting and editing]] · [[Towns and saves]]

**Work → Fishing** sets automatic fishing priority per villager. Bio shows Fishing out of 20. The current activity reads **Fetching supplies** during a trip to storage. See [[Villager routines]].


## Game and Editor

Queued builds show translucent cyan models that become more opaque with each hammer milestone. Adjacent fence and palisade previews join without altering completed pieces. Gold crosses mark standalone plans only. Check queued, in-progress, cancelled and completed builds when reviewing these overlays.

Choose **Colony Manager** (G) for settlement management or **Map Designer** (E) for terrain, buildings, interiors and free placement. Both open the current map. Esc returns to the menu after closing active tools and panels. Switching modes clears edit history and selection. Map Designer suspends pawn work and the colony clock and blocks direct control. Colony Manager keeps the saved simulation speed. Use Maps to switch saves.

Build and search prefer the playable card when the Library also contains a model alias. Older outdoor Workshop outhouses become working outhouses on load. Leave the entrance clear. Select an outhouse or a static Workshop fixture and choose **Deconstruct**, press **Delete** with the object selected, or point at it and press **X**. A villager completes removal. Wait for any outhouse visit to finish. Display models return no building materials.

Build lets you place ghosts and drag full rows even with empty storage. Hover a card to compare free stored quantities against each ingredient cost. Waiting ghosts claim nothing. Builders automatically take a job when allowed stores together cover all remaining materials for that piece, after accounting for other assigned builders. Loose items and debris must be hauled into storage first. Admin placement and wall removal remain free.

**Build → Production** collects the Crafting Bench, Sawbench, Spinner, Table, Butcher Table, Grain Grinder, Stove, Fireplace, Firepit and Well. The same stations remain in their original categories. New crafting and cooking stations appear here automatically when available in the regular Build menu.

**Build → Search all** finds items by name across available categories. Admin adds its categories and Free items to results. Enter keeps the results and returns keyboard control to the game. Escape while typing, × or a category click clears the search. Select, Search all and Admin are at the right of the Build header.

**Build → Admin** reveals **Landscape**, **Buildings**, **Rooms** and **Free items**, opening Free items first. Select an item, then click a valid spot to place it without spending resources. Other Build categories remain available. Admin bypasses planned construction for direct placement, including Shift placement. Existing blueprint orders remain separate. Click **Admin on** again to leave. This mode starts off and is excluded from map saves.

See [[Crafting and recipes#Cotton and woodcraft]] for growing Cotton and making String, bows and fishing rods.

Game → Build keeps the construction categories and direct placement shelf below the villager orders. Click a piece and place it on the map. Select returns to free selection. Left-click a target to inspect it or drag from clear ground to box-select without moving objects.

Prefab buildings completed through construction come with empty rooms. Place beds and other furniture as separate blueprints so villagers can build them with materials. Multi-storey prefabs include access between floors.

In Game choose **Build → Relocate**, click movable furniture, then click a destination on its current floor or on an aligned storey above it. A gold line shows the pending move, including queued destinations that need a repaired stair route. A free worker visits the source before carrying the furnishing upstairs or to its new position. Keep the upper landing open for arrival. The original footprint stays reserved until delivery. The same object keeps its finishes, orientation and contents. Blocked routes and interruptions leave the order available to retry. Use **Build → Cancel** on the source or destination to withdraw an order. Right-click ends the tool without withdrawing existing orders.

## Fitting stairs and ladders

Choose **Build → Floors → Stairs or Ladder** and point at a room floor, deck, exposed ledge or excavated landing. Press **R** to rotate the preview. A stairway spans several tiles between the landings and gains steps as the drop increases. In a terrain cut, the tread and rail end at the lip, leaving the upper block clear for walking. A ladder spans the vertical space in the adjacent tile. Aim at either end, then click when the preview fits. For a mined route, excavate the full path and headroom first. Walk onto stairs or aim at the ladder and press **E**.

## Mining and tunnels

Orders → Mine marks one visible terrain block per click. Aim at the top or side of the block. Alt + scroll up increases the cut height and Alt + scroll down reduces it in 0.25 m steps, from a single layer to a 1 m block. The same control works in direct mining mode. Each cut is one metre across, with a partial layer where it meets a slope. Villagers need an adjacent place to stand. While aiming, yellow outlines the whole block and blue outlines the selected layers inside it. A red inner outline marks a protected or unreachable cut.

In direct control press **M** to enter or leave mining mode. Aim at a reachable block and hold the left mouse button for 0.6 seconds. The block disappears, yields loose stone, and reveals the next visible block. A change of target resets progress. A roof remains until its own block is removed. Mining can reach bedrock at −30 m.

The grid follows exposed terrain and the current cut depth in Orders Mine, direct mining mode and the underground view. Use Up or Down to choose the working depth. Place new stairways under Build after opening a route through the rock. A gallery needs 2.25 m of clear headroom for regular walking. In older saves, Page Up and Page Down still traverse previously carved shafts.

Open Build on a gallery floor to place walls, doorway frames, floors, beds, storage, lighting and furniture. Keep the footprint on excavated ground clear of stairs. Deconstruct removes pieces at the selected depth. Zones and relocation remain surface features.

Check mining_full_block_then_three_flights_and_second_level_base after placement changes. Compare mine_floor before testing footprints so a surface chest still fits above a buried one. The block tests cover mining through an opening, clipping finished marks, and reopening a save dug below −3 m. The mining review clicks two individual face blocks and captures the openings after completion.

[[RimWorld chapter - terrain]] separates a carved cave from its overhead rock. The [mining reference](https://rimworldwiki.com/wiki/Mine) uses cardinal work faces. Hearth applies that rule per elevation and keeps vertical routes explicit. A shared column must never let a pawn collect buried goods from above. Test mining_two_levels_keep_surface_paths_and_separate_work_faces with the connecting stairs present and removed.

The movement regression checks each 50 ms step against WALK_SPEED × elapsed time. When changing speed, run the stairs and mining mobility tests together. Use --build --test-town --settlement-review --mining-review to inspect a staged cutaway.

## Settlement construction

Click **Build** on the bottom bar. Pick a horizontal category tab above the full-width shelf. Admin adds four tabs in the header. Structures starts with walls, doors, fences and windows. Use the arrows on the right to page through longer categories. Click a card to arm the existing placement tool, then use it on the map. Esc leaves placement, then closes the shelf. Selecting a new category cancels the previous tool. Hover a Build card to check the material cost. Click to place a saved blueprint. Each new wall edge or floor tile in a drag gets its own job. An available villager walks up to each site, faces it and strikes with a carpentry hammer. At 25%, 55% and 85%, the ghost becomes more opaque. Each strike commits another quarter of each ingredient, rounding the cumulative quantity up to whole items. Completion spends the balance. The gold bar tracks the worker. Interrupted jobs resume from the last completed stage, including after reload. The hammer is a visual tool supplied for the job. Editor and Admin placement remain instant.

Select an undrafted villager, right-click a blueprint and choose **Build now** to assign it. Select a ghost or a completed buildable item to inspect it. Only ghosts show the materials table. **Needed** shows the remaining cost. **Stored** counts allowed bins and physical stacks on stockpile tiles. Builders use those stacks directly, including logs and sticks. Loose materials outside stockpiles and forbidden tiles are excluded. **Free** subtracts other builders’ claims. **Clone** opens normal blueprint placement with the same kind and rotation, leaving the original and its contents alone. **Cancel blueprint** refunds spent supplies at the site. On finished items **Cancel selection** closes the panel, or **Cancel removal** withdraws a pending deconstruction order. Red means too few free materials for the remaining cost. Green means enough. Counts and colors update while selected. Press **X** to cancel just that blueprint. A gold ring marks the selection. The builder stops and any materials already spent drop at the site. Clearing plans over an area also returns spent materials. A plain Orders → Plan marker also offers quick choices. Missing supplies or no accessible work position leave the plan pending. Builders recheck allowed storage before each strike, with each payment saved on the blueprint. Older saves with no recorded payments have no materials to return. When changing placement, check that a site without a worker stays empty, the builder reaches the site before the first strike, and a stock shortage at completion preserves both the plan and remaining materials. The bottom bar contains Build, Crafting, Orders, Zones, Work, People, Animals, Storage and Building. Its nine gold icons use editable SVGs and embedded 48 px PNGs together in `game/assets/icons/action-bar`, displayed at 24 px. Selected tabs darken the icons against gold.

## Settlement management

Work controls the four live priorities. Click a number to cycle through 1, 2, 3 and Off. People shows each villager's health and daily routine. Click their name to inspect them, or click an hour to cycle between free choice, work and rest. Free choice follows the usual workday. Urgent needs can interrupt a shift. Draft and explicit instructions take precedence.

Animals lists wild and domestic animals with their current condition and order. Storage lists stockpile quantities and links to their individual filters. 

## Building icons

Construction, furnishings and prefab cards use game/assets/icons/ui/build-icons.png. The [[Inventory PNG catalog]] replaces 26 matching cards and preserves the remaining tiles. Key order is in src/editor/build/icons.rs. New Workshop models and custom Studio slots retain live 3D previews. Check construction_sheet_covers_current_cards_and_tools when extending the set.

## Arrange Build panels

Hover over the upper-right corner of a movable panel and click × to hide it. The fixed Panels icon beside Weather shows which panels are enabled. Click a row to toggle it. Contextual panels appear when their tool or selection applies. Click outside or press Esc to dismiss the list. F8 also restores hidden panels. Hidden panels and the collapsed Asset library stay that way across restarts. Weather and Layers are temporary popups.

In settlement play, Tab leaves the editor and inventory closed. In a dedicated editor session, Tab toggles the Asset library. Use the Gear tab to inspect a villager. The Weather icon opens weather controls. Export remains in Maps.

Drag the green grip at the top of a panel to move it. Pull its left or right grip to change the width between the original control width and the window edge. Move the panel toward the opposite edge to make more room. The folded map button opens Maps and stays square. The Asset library uses 35% of screen height. Wallpaper expands to fit swatches. Use Categories to fold the sidebar. Scroll over the sidebar or grid separately. Use − and + to resize thumbnails. The grid adapts to the panel width. The top bars, tools, weather, floor, zoom and contextual docks have their own grips. Maps stays centered.

Hearth remembers positions, widths, the last raised panel and the window size or maximized state at the last layout change locally in `%LOCALAPPDATA%/Hearth/build-layout.json` across towns. F8 in Build restores the default arrangement.

Restart regression. A large desktop layout could pile docks against the edges of the 1280 × 780 startup window. Older layouts extending beyond that window open maximized. Keep the original coordinates when fitting panels to a smaller screen. Check with `restart_preserves_legacy_docks_hidden_panels_and_collapse`.

## From card to placement

1. Open the Asset library. Choose a section in the sidebar, then a category. Click the active section again to fold it. The cards update when you select a category.
2. Hold a card, drag onto the map and release over a green preview for one placement. For repeated use, click the card first, then click on the map. Terrain and paint accept continuous strokes. Move a blocked preview to a valid location.
3. Rotate with R or Alt+R where supported. Press V to return to Select. Use Erase for a stroke or select one or more targets and press Delete. Ctrl+Z undoes and Ctrl+Y redoes.

Scroll over the expanded library to move through the current category. Collapse it for more space. Category switches reopen the library and leave Wallpaper. Opening Terrain starts Raise unless a sculpt tool is already active.

Both libraries use Entities, Environment, Agriculture, Construction, Furnishings, Equipment, Appearance, Resources, Consumables, Transportation, Prefabs and Development. The internal name for Furnishings is Furniture & fixtures. Empty Build groups are omitted. Find Cottage in Prefabs → Buildings and Rabbit in Entities → Animals. Click the numbered badge on a model to see variants. Choose Back to family to return.

Click Search all assets to search across sections by name, category or key. Enter keeps results while returning keyboard controls to Build. Esc clears the query. Filter cycles through pickups, scenery and variants. The × next to search clears both filters. Choosing a category returns to browsing.

## Containers and attachments

Search for the bag, container or attachment by name. A bag's sockets determine which items it accepts. Local Workshop models load from `Concept Vault/Library` at launch.

## Workshop models

Each category starts with native tools and pickups followed by Workshop scenery sorted by name. Hover a scenery card for its source. Scenery uses the standard prop footprint. In Gear → Weapons choose a sword marked Pickup for a villager to collect through Nearby or a sword marked Scenery for display. World → Farming holds the grain crop. Items → Food holds loose grain. See [[Villager and item panels]].

Hearth reads Concept Vault/Library on startup. Restart after saving new models. HEARTH_LIBRARY can point to a different library root. Keep relative file names stable for saved maps. Missing files leave saved placements without art until restored. The shared atlas supports up to 1,400 compatible Workshop entries. Unrecognized models generally appear in Home → Studio.

## Floors, balconies and open walls

Choose Ground or Floor 2 through Floor 6 from the layer menu. In Build → Walls, drag Wall along the grid edges. Closing a loop on the square grid makes a room with a floor and flat ceiling. Use Doors to place an entrance. Open wall removes an entire wall segment down to the floor. Draw Wall over that edge to close it.

For a balcony on Floor 2, open Build → Floors and drag Balcony across the empty tiles outside the building. The perimeter rails update as you extend it. The first two tiles can overhang. Farther out, columns appear automatically at corners and intervals. Floor draws a bare deck. Open Walls and drag Railing along its outside edges to add rails. Hold Shift with Railing to remove rails or with Floor or Balcony to remove tiles. Each stroke can be undone with Ctrl+Z. Choose Roofs in the layer controls to inspect the full building.

See [[Building anatomy]] for connected structures and [[Camera and visibility]] for floor cutaways and the Auto setting.

## Toolbar and panels

- **Camera** — WASD or right-drag pans. Middle-drag orbits and the wheel zooms. The bottom-right controls switch to plan view or reset the camera. G toggles the grid.
- **Terrain** — Open World → Terrain or the mountain tool. Drag to raise, dig or flatten. R switches between Raise and Dig. Alt-wheel adjusts width. Open World → Water to paint water. See [[Terrain and water]].
- **Wallpaper** — Open Home → Wallpaper. Choose Walls, Roof or Floor and a swatch, then apply it to the surface. See [[Roof and wall finishes]].
- **Paint** — P opens the panel. Pick a color and wall finish. Auto resolves the hit or paints ground on a miss. Walls, Roof, Props and Ground constrain the target. Bucket paints a building group. Shift limits Bucket on a wall to its run, or extends a regular wall or roof stroke across that surface. Middle-click samples one surface. Wheel resizes Auto, Walls and Ground. Use the width buttons for explicit changes.
- **Weather** — Choose a preset or adjust the weather sliders. See [[Weather and smoke]] for the cycle and motion controls.
- **Maps** — Save or load a town. Export writes JSON to Downloads. Drop an exported map onto the game window to import it. See [[Towns and saves]].
- **Colony and Items** — Place a villager through World → People. Switch to Colony Manager, select the villager and press K to take control. Tab opens Items. Press K again to return to management. See [[Controls]] and [[Villagers and inventory]].

## Rooms and temperature

Click a room to see its active type, area, quality, bonus, and furniture counts. Use the icon buttons above the right end of the full-width action bar to toggle **Rooms**, **Temperature**, **Roofs** and **Autopilot**. Hover for names and current states. A green check marks on and a red cross marks off. The four controls share the full-screen settlement HUD parent with the bar so their right and bottom offsets use the same bounds. The action tabs span the bar. Pause, 1x, 3x and 5x sit just above the toggles. Hover to see the speed. White text shows outdoor temperature, weather, settlement day, time and current speed. The controls move left of expanded stock rules. **Building** beside Storage opens room editing and floor controls separately. Watch keeps building inspection read-only. The arrows browse 47 types for the selected room. **Use type** saves the displayed goal even while it is incomplete. **Auto** returns to automatic recognition. Click **Auto on** to lock the displayed type. The **Auto floors** button in **Building** toggles camera tracking, keeping the current floor when switched off. To plan a room, select it; while Rooms is on, pointing at another room temporarily shows that room's requirements and overview.

- **Rooms** outlines complete rooms in green, incomplete rooms in amber, and the room under the pointer in gold. Its card follows the pointer. A missing entrance, missing roof, open exterior wall, blocked item, or excess bed can prevent completion.
- **Temperature** shades tiles around the camera, with blue for cold, green for mild and red for hot. Room labels show estimated temperature near the center. The reading above the buttons compares the pointer location with ambient air. Fires, walls and floor levels affect warmth.
- **Roofs** switches between the exterior and the last cutaway floor, initially ground level. It pauses automatic floor tracking until **Auto** is selected.

## Multiple storeys

In **Building**, use **Floor -** and **Floor +** to set the visible cutaway height. **Show all** restores the complete building. A selected or hovered room anchors its building. With no room selected, floor controls use the tallest building on the map. The level label shows the current cutaway.

Choose **Building overview** to list every level of the chosen building, the recognized rooms, occupants, and estimated temperatures. Selecting an upstairs room lets the same room requirements and bonuses be inspected there. The cutaway hides storeys above its current level.

In regular management, **Double height** extends the selected room into the storey above when its footprint and roof can be opened safely. Stairs and ladders remain floor connections. Double height is unavailable in Watch.

Watch has the same floor cutaway and building overview controls. These controls only change what the observer sees.
