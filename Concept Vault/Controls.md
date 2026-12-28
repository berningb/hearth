# Controls

[[Start Here]] Â· [[Villagers and inventory]]

**Control and HUD modules** | Town controls now live in game/src/editor/controls.rs. Keep command handling, camera, pointer release and tool priority in order. HUD layout and hotbar images live in hud/build.rs, inventory updates in hud/inventory_panel.rs and panel regressions in hud/tests.rs. When moving a Rust module, rebase include_bytes! paths relative to the new file and run the Build suite.

| Goal | Input |
| --- | --- |
| Plant fruit | Carry apples or berries in pockets or a bag. Aim at open grass beside you. Scroll to choose Plant apple or a berry variety, then tap E. The green ring marks the planting spot. Move or press E again to cancel. |
| Pick apples | Aim at a ripe apple tree and tap E. Stay close for 2.5 seconds to pick four apples. |
| Search bush or pick berries | Aim close and tap E. Walk away or tap E again to cancel. Searching for sticks clears the bush, including unripe fruit. Picking ripe berries leaves the bush to regrow. |
| Fish in town | Select a villager, right-click a visible fish and choose Fish here, or control a villager with a rod and cast at water. Right-click an eel and choose Hunt now to kill it from the bank. |
| Browse assets | The main menu has Colony Manager, Watch, Map Designer, Settings and Quit. Asset records live in the vault catalog and `Concept Vault/Library`. |
| Preview an action | In Library, click a row under Animations. The highlighted row drives the model above. Click again to replay. Use Variants for appearance or environment changes. Back view turns the model around. |
| Read asset details | Select Details for capabilities, appearance options, animated and still states, playback sources and file information. Click section headings to collapse or expand them. Use A+ and A- for text size. Expand fills the window. Esc returns to split view. Scroll with the wheel, arrows, Page Up, Page Down, Home or End. |
| Filter assets | Open Filters to combine Animated, Has variants and Add-ons with a collection and category. Done closes the panel. Reset clears filters and search. |
| Place one asset | Hold its library card, drag onto map, release at green preview |
| Choose a tool repeatedly | Click its card, then click or paint on the map |
| Move camera | WASD or right drag. Middle drag orbits. Wheel zooms |
| See inside | Zoom closer in Auto floors, or lock a floor |
| Whole building | Double-click a piece, then left-drag the selection |
| Specific storey | Click a bare wall. Drag vertically or use the floor handle |
| Change a wall section | Alt-drag. Alt-wheel grows selection. Alt-Shift selects the full run |
| Roof and floor | Drag to select a rectangle. Use style buttons or Alt-drag vertically |
| Corner | Select corner, Y cycles square, round and bevel. X resets |
| Doors and windows | Drag along the wall. Hold Alt for half-block steps on fixtures and props. R changes variation |
| Rotate | R for 90 degrees. Alt+R for 45 degrees on supported objects |
| Duplicate | Shift-drag, or Ctrl+C then Ctrl+V |
| Edit | X or Delete, Ctrl+Z / Ctrl+Y, G grid, V select |
| Mark deconstruction | In Colony Manager, point at a removable structure or placed item and press X to queue it for villagers. Use F8 during direct control if X is bound to jump or crouch. Use Orders → Cancel to remove the mark. |
| Paint | P opens targets, middle click samples, Shift fills wall or roof, wheel changes width |
| Terrain | Raise, dig or flatten. R reverses raise/dig, Alt-wheel changes width, step 1â€“4 quarter tiles |
| Build and Crafting | Use Build from the overhead view to plan structures and furniture. Crafting uses the selected villager or the first living villager when none is selected. The inventory Craft Book lists the same portable recipes. |
| Storage | Take control of a villager and press Tab for inventory or aim at [[Storage]] and press E. Drag stacks between Nearby containers. Shift-drag moves one. |
| Mine blocks | In Orders → Mine, click an exposed block to mark it. While controlling a villager, press M and hold left-click on a reachable block. Alt + scroll changes the cut height in either mode. Use F7 if M is bound to jump or crouch. |
| Team | In direct-control modes, point at the horse and tap E to mount or dismount. Scroll for other actions. Backslash hitches, Shift + Backslash releases, ] mounts or dismounts, Shift + ] drives, [ feeds. See [[Animals]]. |
| Fields | Colony â†’ Grow field. Drag on grass. Alt + wheel sets size. See [[Villager routines]]. |
| Villager | Select a villager and right-click ground or a resource to issue an order. In Colony Manager, click the eye in the villager panel or press K for direct control. Press Tab for inventory. K returns to the overhead view. Map Designer blocks takeover and releases any controlled villager on entry. |
| While walking | WASD, Shift sprint, Space jump, hold C to crouch or C + WASD to sneak, point at a reachable target and tap E, wheel cycles loot and interaction options centered 20 UI pixels above the lightning meter. Face the cursor while standing or moving on foot. WASD stays camera-relative, so you can sidestep or backpedal without holding a mouse button. Hold right mouse to block toward the cursor while walking, strafing or backing up. Right mouse interrupts a sprint. Keep Shift held and release right mouse to sprint again. Middle-drag to orbit. Z toggles Colony. Walk onto stairs in the direction of travel. K exits direct control in Colony Manager and Arena Survival. |
| Ground items | Hold either Alt in settlement view or direct control, including while clicking, to show loose items, quantities and overhead names for visible NPCs and creatures. Hover over a prop to identify it. Release Alt to hide the labels. Alt + wheel still changes hotbar slots. |
| Town melee | 1 axe, 3 sword on a new villager. Click or press J to swing. Aim with the cursor while walking or standing. The swing tracks until contact. Hold to repeat. The white lightning bar fills during each swing and disappears when you can attack again. |
| Town bow | Equip with 2 in a starter pack. Hold left mouse or J to draw, aim with the cursor while standing, strafing or backing up, and release to shoot. Drawing slows walking by 42% and pauses sprinting until release. Point at an arrow within reach and press E to recover it |

Esc closes the current panel first. With no panel or tool active, Esc pauses play and opens Settings over the scene. Press Esc again to resume, or choose Main menu (M) to switch modes. Settings lets you change jump and crouch/sneak. Select a row and press a free letter or Space. Esc cancels key capture before closing Settings. Duplicate and reserved keys are rejected. Restore defaults returns to Space and C. The two settings live in %LOCALAPPDATA%/Hearth/town-keys.txt independently of town saves. See [[Villager running animation]] for the movement reference.

Arena Survival uses direct settlement controls. Arena and Fishing Hole restart on entry from Home. Resume from pause preserves the active session. See [README](../game/README.md).

## Nearby actions

While controlling a villager, use a directional Space jump to land on a crate or chest. Point at a door or window and tap E to open or close it from either side. Keep the cursor on the window and hold E, scroll to Break and release with an axe or sword. With an open window hold E and scroll to Vault through, then release E. Tap E at broken glass to vault. Aim through the clear part of an open or broken window or through an open doorway. [[Indoor routes and direct control]] has the test cases.

## Asset families and capabilities

Build and Library share 12 sections. Open People for Human (the Villager save ID) or Goblin. Use Model variants to reach older models. The terrain shortcut still includes sculpting tools. Library search can also find a hidden model by name, an ability or a role. In Details, Capabilities pairs actions with the role that grants them. Local means the individual asset defines that action.

Open the text tree to compare profiles. Select a role such as Seat to see every matching asset. Open Native rules and template settings for state restrictions, source locations and the values inherited from Workshop. The tree is a snapshot. See [[Villagers and inventory]] for regeneration.
