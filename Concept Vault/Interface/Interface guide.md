# Interface guide

## Health and care

In settlement management, select a villager and open **Health**. Care orders appear beside the condition panel. Doctor, Patient, Bed rest and Rescue cycle through 1, 2, 3 and Off. **Work > Doctor** shows the same priority with the villager's medical level. Select a caregiver and right-click the resting patient or occupied bed. **Care for** shows the next available task or a reason it is blocked. A direct order overrides the worker's priority for that visit. The patient's medicine permission still applies to doses and surgery. The Meals control cycles Prefer cooked, Anything and Cooked only. Emergency raw allows a fallback below 10 hunger. Medicine controls permission to use doses. Watch displays these settings read-only.

Use the body part arrows to choose a side and joint. Stage an amputation on an injured limb or fit a replacement on a missing part. Check the projected function, then confirm or cancel. A healthy limb is ineligible. Switching patients clears an unconfirmed choice.

Select a normal bed to reserve it for patients. This clears personal ownership. A dedicated hospital bed always serves patients. Select a fire to douse it with carried water, add a stick, or relight it once dry. Orders require a worker and accessible supplies.
[[Start Here]] · [[Controls]] · [[Source map]] · [[Verification]]

This manual covers the native Bevy app. File names below are relative to `game/src/`. Open `Hearth Settlement.lnk` or `Hearth.exe` for the main menu. Passing `--build` opens Maps directly.

The menu reuses `assets/menu.png`. In `menu.rs`, `animate_landscape` places fireflies, lamp and window light and moving stream glints inside the cropped picture. The effects pause outside the menu and in Library. When checking a new package, inspect the saved shortcut arguments and run both menu sizes.

Colony Manager opens Maps. Select a save or choose New map → Situation → Play. Play opens settlement management. Free founders gather, farm and build automatically. Select a villager and press K for direct control. Press K again to return to management. The lower-right **Autopilot** icon and Escape → Controls → Start autopilot let the Watch AI run the current settlement. A paused settlement resumes at 1x. Existing speeds are retained. Watch and Colony Manager start without zones. A founder walks to the site and marks a three-cell stockpile. A worker then marks a growing zone. You can draw zones yourself or right-click the proposed site with a villager selected. Existing designations survive takeover. With no selection, the Watch AI bar shows current work, plots, planks and building sites. Autosave continues. Toggling **Autopilot** off returns to management if started there. If started in direct control, it returns to the same villager or the first living villager if they died. With no survivors the settlement stays in management view.

The player designates fields, buildings and work. Villagers follow schedules and priorities, meet personal needs and carry out orders. Watch shares the clock and wildlife but makes its own settlement decisions. Select a villager and press K to take control or release them. Active orders take priority over autonomous work until completed, cancelled, replaced or invalidated. Needs and injuries continue. Pending individual routes are transient across reloads.

Watch uses the same selection and inspection panels. Select a pawn, animal, building or item to browse details. Orders, drafting, inventory transfers and rule changes are disabled. Click empty ground to return to the log and fast speeds.

Watch runs a fresh, unsaved 200 x 200 river valley. Three settlers start at skill 10 of 20 with no clothes, items, supplies, livestock or carts. They plant and harvest grain, cut trees, haul planks and expand housing as population grows. The first line of the Watch log shows what the next settler needs. Count one regular indoor bed and one prepared portion per person, including the newcomer, plus one outhouse per four people. Arrivals spend no grain. A shared barracks gives way to individual homes as workers move beds into cottages. Raw grain feeds animals and supplies seed and flour. Colony logs track bread separately from cooked meat, plus indoor beds, stoves, grinders, tables, benches, chests, hospital beds and tame deer. The log announces room roles as construction finishes. Check indoor counts to see when furnishings actually arrive. See `town_colony/watch.rs`.

Click **Log** at the bottom left to show each settler’s activity, start time, elapsed game time, immediate goal, food, water and energy. Four recent events appear below the settlers. Recording continues while the panel is collapsed.

In Colony Manager, choose Pause, 1x, 3x or 5x on the bottom bar. At 1x a day lasts 1,000 seconds and villagers walk at a base pace of 2 tiles per second. Watch also offers 10x and 20x. Click a portrait to center the camera, pan with WASD or right drag, orbit with middle drag and zoom with the wheel. Escape opens settings. Choosing Colony Manager restores the prior settlement.

**REC** indicates an open event log in `%LOCALAPPDATA%\Hearth\Watch Runs`. Each run creates a separate `watch-<Unix milliseconds>-seed-<seed>.jsonl`. **LOG ERROR** means writing failed. Return to Main Menu for final summaries. The log records events for analysis. The valley remains temporary.

For an unattended benchmark use `Hearth.exe --watch-days 50 731`. The last argument is the optional seed. The same Watch clock, needs, ecology, inventory and recorder run without the renderer. The runner simulates 1,000 seconds per day with ten substeps per second. Verify a final `run_end` at 4,320,000 game seconds for 50 days. The colony record tracks beds, assigned beds, outhouses and fully dressed settlers. Hourly snapshots list each resident's own bed tile. Use confirmed deer kills, butchered carcasses, delivered meat and clothing equips for counts.

For Watch crafting and camp setup, sum `qty` on `produced` events by item. Use the build results to distinguish completed work from attempts.

Watch arrivals need distinct permanent origin coordinates. Reusing the same origin can make two villagers share an identity.

| Menu choice | Key | First action |
| --- | --- | --- |
| Watch | Mouse | Observe an autonomous colony. |
| Colony Manager | G or B | Select a settlement or start a new map. |
| Map Designer | E | Place objects and shape terrain. See [[Build tools and panels]] and [[Selecting and editing]]. |
| Arena Survival | Z | Survive the waves. See [[Arena and training]]. |
| Hunger Games | H | Select a kit for the contest. |
| Fishing Hole | F | Start with a rod and 24 bait. |
| Settings | Click | Rebind Jump and Crouch or set camera speed. |

## Settings

Escape closes the active panel or opens Settings. Choose Town or Direct control under Controls. Click Back to resume or Main menu to switch modes. See [[Controls]] for shortcuts.

## Visual design

The native catalog and Build use the section order and placement groups from `build/categories.rs`. The catalog retains inspection-only records. Build shows placeable assets and tools. Main menu options use full-color 32 px images from assets/menu-navigation.png. [[Inventory PNG catalog]] records the six source icons and tile order. The earlier SVG and VectorCraft sources are archived. Keep the wordmark and scenery intact. Graphite backgrounds use #171D1B and #202825, borders #363E38, brass #D4AE68, text #F0E8D7 and #9DA8A2. Keep status colors and asset art legible.

## Where input goes

- **Menu** — `main.rs` initializes `Menu`. In `menu.rs`, `setup` builds the screen, `input` handles key presses and mouse release over entries, and `playing` gates yard systems.
- **Build** — Esc closes Maps, Help, Weather or Layers, cancels a selection drag, or closes Items as applicable. During direct control Esc opens Settings and K returns to editing. Settings saves Jump and Crouch bindings and independent Slow, Normal or Fast choices for keyboard map movement, wheel zoom and orbit. Restore defaults resets both keys and all three speeds. See [[Controls]]. From a placement tool it returns to Select. Press again from Select for Settings. Colony has its own toggle. See [[Villager and item panels]].
- **Yard** — Esc closes the character sheet or leaves fortification mode before opening Settings. See [[Arena and training]] for overlapping keys. Both modes use [[Villager and item panels#Inventory and equipment]].

For a binding change, test both the active screen and the frame after it closes. Check that a UI click never also places a prop or swings a weapon. The Menu, Town and Yard checks in [[Verification]] cover different paths.
