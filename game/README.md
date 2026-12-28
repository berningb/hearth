# Hearth

Hearth is a colony sim. Choose Colony Manager (G) to run a settlement, Watch to let settlers build on their own, or Map Designer (E) to edit towns. Launch with `--build` to go directly to the colony. Browser saves are not imported.

## Folder layout

[Source directory](src/README.md)

- `src` holds the Rust game. `main.rs` is the entry. Feature folders are colony, combat, content, editor, entities, items, ui, visuals, and world.
- `src/editor` is Map Designer. `src/visuals/animation` is pose and stride. `src/entities` is player, fauna, and wildlife, with fish under wildlife.
- `src/world` is maps, terrain, buildings, weather, fire, and light. `src/colony` is jobs, needs, pack, storage, raids, and health.
- `src/ui/interface`, `src/ui/hud`, `src/ui/menu`, and `src/ui/settlement_ui` hold the matching screens.
- `src/combat`, `src/editor/replay`, `src/editor/build`, `src/content/library`, and `src/content/workshop` hold the matching gameplay modules.
- `src/items/goods`, `src/world/simulation`, `src/visuals/rendering`, `src/visuals/materials`, `src/items/fixtures`, `src/ui`, and `src/content/embedded` are the extracted crates.
- `assets` holds packed files by type: `models`, `icons`, `audio`, and `textures`. Each model folder keeps its GLB, Sculta source, and animation data together, such as `models/characters/hero` and `models/fishing/catches/eel`.
- `definitions` holds the shipped asset rules, alias map, mass table, and the two compilers that refresh them.
- `tools` holds check, package, catalog, and lookup scripts. See [tools/README.md](tools/README.md).
- `workshop` holds the Workshop command-line tools. Its `library` shortcut points at `Concept Vault/Library`.
- `work` holds the local Rust toolchain, batch state, and sheet raster library.
- `target` is the Cargo build cache and verification output.
- The playable install lives at the Hearth root as `Hearth.exe`.

## Town editor

- Click a library tool and place it on the grid, or hold the left button on an asset and drag out of the panel. Green previews are valid and red previews are blocked. Release to place. Rooms includes furnished Bedroom, Kitchen, Lounge and Library presets. V returns to selection. Drag objects to move, Shift-drag to copy, and drag across empty space for a group.
- WASD or right drag pans. Middle drag orbits. Scroll zooms through floors in Auto mode. The floor menu locks a floor view. Zoom stays anchored at the cursor.
- Click a window or door to select it. R switches its variation. Drag on roofs and exposed floors to mark tiles, then use the roof style or height controls. Double-click a building piece to select the building.
- Click a bare wall face to select that side of that storey. Drag straight up or down on it or the floor handle to add or remove levels. Each 44 pixels of travel changes one level. Use the Posts control on upper levels for underpasses.
- Click a corner and press Y to cycle square, round and bevel. X resets a corner. On a roof, drag to mark tiles and Alt-drag vertically to change their height.
- Alt-drag a wall to move a one-tile section. Hold Alt and scroll to adjust width, or hold Alt+Shift for the full wall. Page Up and Page Down change storeys. R turns buildings and props 90 degrees, Alt+R turns them 45 degrees. Y changes finish, X deletes, G toggles grid.
- Select a stove or its building to cycle smoke between automatic, light, heavy and off. The flue follows the stove.
- Export writes a native map JSON file to Downloads. Drag the exported file into the builder to import it.
- P opens Paint. Choose walls, roofs, props, ground or the building bucket. Middle click samples a color and finish. Shift paints a whole wall or roof. Wallpaper has separate swatches for walls, roofing and flooring. Pick a swatch with a building selected to change that storey, or choose a swatch first and click multiple buildings. The terrain panel includes Flatten and a height slider in quarter-tile steps. R switches between Raise and Dig. Alt-scroll changes brush width.
- Weather offers nine presets and sliders for wind, precipitation and temperature. Digging below adjacent water fills connected depressions. Water gets darker as you lower its bed.
- Ctrl+C and Ctrl+V copy and paste. Ctrl+Z and Ctrl+Y undo and redo. Ctrl+S saves. Use Maps to name and save towns, preview saved maps, reroll terrain and play. Play saves the current town first. Autosave uses %LOCALAPPDATA%/Hearth/town-0.json and named towns use numbered files 1 through 255.
- The moon button switches to dusk. The native glow pass uses the emission mask, three zoom-scaled halos and screen blend. Lamps, windows and stoves cast warm local light.

## Walking and colony

- Select NPC > Villager to place one. Select a villager, then use Control or K. WASD moves relative to the camera. Shift runs, Space jumps, right click guards, middle drag orbits, and the wheel zooms. Point at a reachable target and press E. Point at a horse to mount or dismount. When several actions appear in the center, scroll to highlight one before pressing E. Keep the cursor on a window through release. For town melee use 1 for axe or 3 for sword in a new pack. Left click attacks toward the pointer. J attacks forward. Hold C to crouch and move to sneak. K returns to the editor. Escape opens the menu. Keybinds remaps jump and crouch for town control.
- Press Tab with a villager selected or under direct control to open their inventory. Choose Colony for needs, food, skills and work. Select a tree, hare or grain plot with Colony open to assign work. Set a store point for hauling. Villagers can navigate doors and floor links to reach beds. Use Stay here to keep a villager in place.
- Run `cargo run --release --locked -- --test-town` for the native editor smoke test. It bypasses autosave.

Escape closes inventory or leaves construction first, then opens the pause menu. Press Escape again to resume or choose Quit.

## Construction and storage

Open Tab near a crate. Drag to the green storage area to deposit, or drag a stored item into a backpack slot. Shift-click transfers the whole stack. When two crates are in reach, click the storage area to change the destination.

## Build and verify

With stable Rust and the platform linker installed, run the following from this directory.

```sh
cargo run --release --locked
cargo run --release --locked -- --test-town
```

## Art and animation

The Sculta GLBs use rigid parts. The runtime imports the node transforms and builds a hierarchy with 14 moving joints and separate grip transforms. Pose code solves knee angles against the flat floor and blends stride, torso motion, wind-up, contact, recovery and guard. The raw GLBs contain no baked motion clips. See src/visuals/art/mod.rs for the rest positions, src/visuals/animation/mod.rs for motion and src/main.rs for combat timing. The editable Sculta files live beside each GLB under assets/models.
