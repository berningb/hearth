# Verification

## Settlement frame timing

During normal play, inspect `%LOCALAPPDATA%/Hearth/frame-times.csv`. Each row covers about 10 seconds of focused town frames. Compare p95, p99, maximum frame milliseconds and frames over 50 ms at the same speed, camera and population. The logger rotates at 512 KiB and keeps one previous file. It skips test and recording modes. These timings include rendering and frame pacing.

Large saves with repeated bird drops previously rebuilt all ground entities after one pickup. Reuse meshes by item and single-arrow state, refresh indices and transforms after removals, and share overlapping berry visuals. Check that claimed pickups stay intact, individual seeds sprout, and full or reserved stockpiles still reject deliveries. Haul searches reuse occupancy only during one immutable planning pass. Autosave queues one map snapshot and drains on menu, switch or exit. When gameplay verification is requested, check a pickup during a save, then reopen after exit and confirm the latest quantities.

Match `frame-costs.csv` to `frame-times.csv` by `unix_seconds`. Compare the same map, zoom and speed during rain, clear weather and orbit. Counts show frames with yaw changes, rain and snow. Peak elapsed milliseconds cover CPU work in weather, buildings, terrain, colony, route rebuilding and Watch planning. Routes and planning can overlap colony time. Do not sum peaks or interpret them as GPU costs.

Rain contacts used to rescan every object and resolve room transforms repeatedly. Cache ground rooms for one frame and cull offscreen effects. Orbit changes rebuild only the affected cut walls and their shadows. When gameplay verification is requested, orbit a cutaway and a diagonal room. Check floors, shadows, trees, doors, rain shelter and missing tiles. Compare p99 and frames over 50 ms across matched windows.

For late-game 20× stalls, join `frame-simulation.csv` to the other two logs by `unix_seconds`. Compare elapsed days, residents, ECS entity count, Windows private commit and working set in MiB within one process. Blank memory fields mean unavailable. Jobs, room indexing and Watch recording are peak per-frame timings that can overlap other phases. Compare the same save immediately after reload and several days later at similar populations before inferring a leak.

One 20× window without rain showed 719 ms colony and 680 ms planning peaks. Repeated bed placement scans, missing room indexes and per-obstacle ladder creation amplify costs as housing grows. Reuse slot and access candidates within a pass, retain idle retry timers during Watch map revisions and check landing connectivity once per room. When gameplay checks are requested, compare beds and occupant priority on multiple storeys, recruitment, worker retries, blocked ladders, and 20× p99 over ten days. The original peaks predate these changes.

At 5× with 26 residents, Watch planning peaked at 870 ms even without rain. Failed furniture moves could rebuild routes and search the whole map for each pickup side of each candidate. Share navigation during a single unchanged furniture pass, check for isolated rooms from the target first and reuse failed regions only for identical target footprints and floors. Discard the cache on success or at pass end. Compare housing_peak_ms with planning_peak_ms. When gameplay checks are requested, check a sealed room, reopening its door, same-room moves, upstairs beds, and displaced owners on reload.

After the first housing fix, a 10× window at 27 residents reached 657 ms for jobs while housing peaked below 0.02 ms. A save had 2,135 seed stacks among 4,328 drops. Filter by item before checking loose seed claims, snapshot claims only during the immutable query, and skip repeated failed paths to stacks on one tile. Routes use a yard bitset with separate floor and waypoint keys. Rebuild plain-ground flags whenever navigation changes. Compare supplies_peak_ms and paths_peak_ms in frame-simulation.csv, with the prior header retained in frame-simulation.v1.csv. Timings overlap. When gameplay checks are requested, compare matched day and night windows, torch fetching, claimed seeds, gates, bridges, upper floors and blocked stations. No runtime speedup follows from compile checks alone.

### Room deliveries during wildlife movement

Seed 45040, slot 16 on a copy, has a bed ordered from (2, −5) to (−13, 6). Two deer occupied the narrow delivery area. At 20×, 20 simulated seconds caused 122 failed searches from (2, −3), visiting 4,550,818 cells. A resident could reach the bed and still fail the delivery leg. Each idle worker repeated that leg. The room entrance alone was insufficient to prove that an approach remained open.

Check incoming steps from the legal sides of the fixture, including the wall direction, height changes, stairs, doorways, animal position and the middle of the stride. After 64 cells, use the usual forward search. Re-evaluate when a resident retries so an animal can leave and free the order. The regression is `moving_obstacle_at_the_only_delivery_face_releases_without_rebuilding`. Use `--watch-slot 16 20 20` with a copied slot and compare routes, jobs, path calls and total time. The phase counters overlap. A route stall alone cannot establish the trigger for a specific Windows AppHang.

The first repeat after the route fix reduced cumulative path time from 1,482 ms to 61.28 ms across the same 20 simulated seconds. Path calls dropped from 343 to 240. The slowest step still took 611.002 ms. Profile the first registry load separately from repeated movement.

## Combined release across chats

Overlapping edits used to invalidate other chats’ verification. Run `python game/tools/batch.py begin` before writing game inputs and `python game/tools/batch.py ready` after focused checks. Each parent owns one registration. The last ready parent verifies and packages. New edits during verification invalidate the earlier attempt. Other parents can finish while installation remains pending.

Use `python game/tools/batch.py status` for outstanding IDs. An interrupted or blocked writer stays registered. Resume its work or inspect its changes and confirm the writer has stopped before using `python game/tools/batch.py ready --thread ID` for that writer. Never expire active work by time alone. For failed verification or packaging, correct the cause and use `python game/tools/batch.py retry` if all entries are ready. Register any new edits first. Run `python -m unittest test_batch` from game to check concurrency, blocked jobs, interrupted builds and recovery.

When Windows PowerShell cannot find Get-FileHash after a successful Rust build, check whether a PowerShell 7 module directory precedes the native modules in Python's child environment. The batch runner lets powershell.exe build its own module path. Test with `python -m unittest test_batch` in game and verify the main release hash.

## New station catalog visibility

When a newly registered station is absent from Furniture, check that the corresponding asset note exists before exporting native cards. Vault visibility hides registered IDs without notes. Create missing reference notes with the catalog renderer before the first export, include each prop in its native category, and update the canonical profile count. Check `build_shelves_include_live_construction_tools`, `library_categories_cover_each_asset_once` and `canonical_profiles_and_model_variants_resolve`. Refresh the native preview sheet and sync the references after exporting.

## Woodcraft and pawn equipment

Run the settlement replays with `--build --test-town --settlement-review` plus each of the following.

- `--kitchen-review --woodcraft-review` selects the bench, drags Fishing rod above Bow, edits its count with the arrows, opens Work and assigns a worker by right-click. Check the resulting rod and Crafting rank.
- `--admin-review` exercises the Admin toggle, Free items and placement of a fishing rod.
- `--farm-review --cotton-review` shows successive cotton stages and five harvested stacks.
- `--pawn-panel-review` captures Gear on frame 21. Inspect equipment, stack counts and paging.
- Separately run `--test-menu --escape-review` to inspect Settings and test return from the menu.

## Fishing orders

Add `--fetch-review` to the fishing orders replay to begin without a rod or bait. Inspect target/fish-work.png, then verify the worker empties both supplies from the desk and reaches Fishing level 2 after landing the marked fish. Unit cases cover two separate stores, an interrupted pickup, bait-only stockpile retrieval, priority Off with direct override, and legacy defaults.

Run `--build --test-town --settlement-review --fish-orders-review`. The replay opens Orders, clicks Fish and a live swimmer, checks one saved mark, and waits for the worker to land the catch. Inspect target/fish-orders.png, fish-wind.png, fish-cast.png and fish-reel.png. The test `fishing_orders_follow_saved_catches_cancel_and_show_cast_and_reel` covers a nearby unmarked alternative, repeated clicks, save/load, cancellation, drag selection and both animation phases.

## Right-click coverage for new jobs

Add a test beside the job that opens its options, chooses the displayed command, verifies the assigned villager and target, and retries after the target becomes invalid. Use `right_click_fish_menu_assigns_selected_fisher_and_rejects_stale_catch` as the example. The simulation test `object_work_inherits_the_selected_villager_menu` covers ordinary placed-object work. Rust requires explicit handling of new action and picked-target variants. Also check the actual click path whenever a target uses new picking geometry.

Context jobs | Run `--build --test-town --settlement-review --jobs-review`. Check target/jobs-0.png through jobs-2.png. The replay selects a portrait and right-clicks a ripe bush, stick and planned fence. Verify Pick berries, Pick up and Build now assign the selected person. Personal pickup must try worn storage when pockets are full. Regression `direct_pickup_takes_clicked_drop_without_stockpile` checks the clicked stack and saved inventory.

Kitchen orders | Run --build --test-town --settlement-review --kitchen-review. Testing starts with both workspace flags off, so use set_workspace to enter settlement mode before clicking. Check target/kitchen-34.png, kitchen-63.png, kitchen-work.png and kitchen-context.png. The replay clicks the Firepit, adds two bread batches, removes one, selects a portrait, right-clicks the Firepit and clicks Work now. It verifies the selected worker owns the job. The direct_grinder_handoff test checks a manual batch with automatic Cooking off. Check validity before clearing the issued flag at completion or the batch will be rejected.

Tests menu | Run `--test-menu --tests-menu-review` to click Tests and launch Floor controls in a separate Hearth window. After the walkthrough, it checks real-time updates, released input, camera movement and clicking 1× before closing the replay and returning home. Inspect `tests-menu.png` and `tests-result.png`. The Draft and undraft replay starts with a legacy pawn already wearing its draft gear, then clicks through two draft cycles.

Catalog smoke, Main F731D146 | Settlement orders stops at the stockpile log filter. Inventory and loot stops at the apple pickup. Horse riding stops when the staged horse is missing. Full town stops at the roof edit. Training yard stops at targeted stitching. These entries stay runnable and show failure with a log.

Grain field | Run `--test-town --settlement-review --farm-review` from the game directory. Inspect `target/farm-growing.png` for three growth stages on continuous furrows and a visible bundle only outside the field. The scene harvests one column at frame 55 and confirms seven loose grain stacks remain. Inspect `target/farm-harvested.png` for exposed soil without bundle models in the field.

Settlement management | The settlement replay checks a nonempty route on right-click, activates Hunt at frame 636, targets a live deer, opens Work, People, Animals and Storage and orders a hunt through Animals. Check Bench and Wall cost previews at 114 and 126. Inspect frames 30, 636, 644, 652, 660, 668, 684 and 708. At 684 a click on an existing stockpile must open its filters alone. Check exposed zone edges and lightly tinted interiors, especially the concave corner on the yellow stockpile. Frames 721, 729 and 736 exercise the upper-left inventory, hover names and folding the first category. Keep ground selection and mesh picking separate for individual orders and area drags.

Alder Clearing | Run the release binary with --build --test-town --settlement-review at 1280 × 780. The replay selects Rowan, checks a right-click move and disabled K and Tab, opens Zones directly from the bottom bar without arming a brush, paints an L of six tiles, chooses yellow, opens Storage, disables Stone and individual logs, keeps sticks allowed and marks three trees. Keep zone settings separate from the order buttons so switching tabs does not move targets. A tree stroke ending under the task list was lost on release. Keep Orders in its own bottom row. Assert three marked trees at frame 87 and a collapsed row at frame 99. The same replay switches from Furniture to Structures and checks Bench and Wall selection. It selects the second portrait and cycles all six tabs, toggles Draft twice, paints a growing zone and switches sowing off and back on before ordering a tree cut. Inspect game/target/settlement-{30,38,57,67,81,92,100,114,126,143,150,157,164,171,178,187,210,217}.png and chop-{1,2}.png. When changing panel heights, update bottom-relative click coordinates and verify the selected pawn survives each tab click. Stop active autosaves before the byte comparison in existing_local_slots_load_without_writing. Use cargo test --release --locked existing_local_slots_load_without_writing with HEARTH_CHECK_LOCAL_SAVES=1.

Run Build with HEARTH_CHECK_LOCAL_SAVES=1 for read-only loading and round trips of slots 0–4. Keep this regression in editor.rs so it stays independent of optional features. Run `--test-menu --home-only` with and without `--small` to check Home and confirm S and L leave it open.

Catch decision | --fishing-review holds a fish for a fresh left click, then checks inventory and menu release. Adding --bank-review chooses right click at presentation. Camera must pull back during windup and follow the splash, otherwise the swimmer leaves the close-up. Check fishing-hands, fishing-windup, fishing-toss, fishing-impact and fishing-escape in work/pondreview. The same koi advanced 0.98 tiles after splash with no inventory entry or caught marker.

Bank landing | A fixed player radius left fish stranded when standing back. Follow the cast from the angler to the first water tile and account for swimmer clearance. Run --build --test-town --fishing-review with and without --bank-review. The 112 cm koi reached z=1.794 from 1.5 tiles back and z=1.803 from 0.5 tiles back at the same bank (z=1). The landing test now checks the bank rather than a fixed player gap.

Premature fishing jump | Accumulated reel time once bypassed the distance gate. Only live horizontal distance now triggers landing. Regression holds fish four tiles away for ten seconds. Rendered --fishing-review asserts leap range and recorded 112 cm koi at 1.375 tiles in C2C25DB5.

Fishing | Main 16C15B2B, 418 passed. If counterpull feels ineffective, check the real swim target and catch progress during a run. Replay with --build --test-town --fishing-review deliberately reels to red then eases off, lands a 112 cm koi and releases it from pockets. Check fishing-strain.png and fishing-inventory.png in work/pondreview. Release failure, growth after reload and isolated pond capacity covered by tests.

Library preview regression. If loose gear floats, apply the existing loot grip transform before the hand joint. If seated shins cross a bench, pivot lower leg pieces at the knee. Run the bow and seated preview test and capture with `--test-menu --test-state --library Villager Seated`. Frame 43 shows the initial state. Frames 59 and 74 follow the row click.

20 Dec 2026 · Truffle and live actors. 309 Rust tests passed. Release test town passed with a swimming eel, roaming residents and a controllable goblin. Confirmed the goblin skin and panel in the replay. Rechecked 483 assets, 2,725 states and 1,905 motion cases. Ashfall has 11 solo actions including Jump. Truffle has nine. The Truffle benchmark reached export at about 80.6 seconds and completed at 107.024 seconds including a paw contact repair, excluding template setup and subsequent town integration.

Ashfall · 20 Dec 2026. Reviewed 15 groups, 64 parts and eight baked actions. Corrected tail swing and grazing flexion. Checked joint continuity, hoof grounding, card playback, 482 visible assets, 2,713 states, 1,893 motion checks and 298 Rust tests. Local image reviews failed and Codex reviewed the views directly.

The handbook checks project notes. The Build suite runs Rust tests and builds Hearth. Workshop approval, snapshots and browser coverage are retired. Use `--test-menu --library Cottage` with optional `--small` for native Library captures.
[[Start Here]] · [[Token audit]] · [[Frog routing]]

Run from the repository root in PowerShell. [verify.ps1](../game/tools/verify.ps1) configures the existing Rust toolchain, uses the lockfile, runs one selected suite and shows summaries plus bounded failure context.

```powershell
# Only on explicit request to run tests
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\game\tools\verify.ps1 -Suite Unit
# One feature on explicit request
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\game\tools\verify.ps1 -Filter town_colony
# Routine package check, no game windows
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\game\tools\verify.ps1 -Suite Build
# Optional editor replay
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\game\tools\verify.ps1 -Suite Town
# Optional full visual tour
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\game\tools\verify.ps1 -Suite All
```

For player movement use `-Filter villager_tests`. For optional visual checks see the examples in [[Villager running animation]].

Default Build compiles without tests. Only run Unit or filtered tests on explicit request. Town runs the editor replay. All runs Rust tests and all three scenes. Visual runs require explicit visual permission. Logs live under game/target/hearth-checks. Read the first failing assertion and its surrounding lines. Check that the screenshot is current before diagnosing.

| Evidence under game/ | Check |
| --- | --- |
| town78.png, town96.png | map preview, library drag |
| town145.png, town158.png, town161.png | terrace, round and bevel |
| town165.png, town170.png | independent window and door clicks |
| town208.png, town215.png | second-storey wall, upward drag |
| town226.png, town258.png | room preview, paint |
| town290.png, town317.png | village and cottage at dusk |
| town330.png, town369.png | threshold and interior |
| town395.png, town725.png | inventory, upstairs sleeping |
| town925.png, town1069.png | embedded door shot, villager and hare hits |
| town1134.png, town1255.png, town1325.png | snow tracks, swimming and rain puddles |
| town1358.png | Health before the replay pulls the arrow and dresses the wound |

The replay is editor.rs review. Coordinate tests depend on a 1280 × 780 window. The frame numbers may change. Unit tests are the cheapest first check. The script does not replace the running executable. Package only tested builds. Never close an unrelated process.

## Distribute a verified local build
For the shared main game, batch.py runs `./game/tools/verify.ps1 -Suite Build` then `./game/tools/package.ps1 -Main` once when all registered writers are ready. The permanent destination is Dec 18 pre/outputs/Hearth.exe and its Hearth Settlement shortcut uses `--build`. The user authorized closing the running game for updates. Main packaging requests a normal close of that executable only and stops if the game cannot exit. Keep new feature builds in the same destination.

Packaging without arguments, with -Launch or with -IncludeCaptures updates the same main game. A custom output directory alone is rejected before any files are written. Keep only one game executable and one Settlement shortcut across chat outputs. Older builds and shortcuts are archived with original paths and hashes in work/hearth-legacy-20261218-215828/manifest.csv. Only when explicitly asked for a separate export, run `-Suite Build`. This compiles the release without running tests or launching scenes. Then use `./game/tools/package.ps1 -SeparateExport -OutputDirectory <destination>` with the game closed at that destination. Packaging checks the verified executable hash and backs up the town autosave if present. Use -Launch to open the game. Only use -Suite All and package.ps1 -IncludeCaptures when a full replay verification is requested.

## Model delivery

For a new Workshop model, run the model-pipeline finish stage after the Sculta export. Review registration.draft.json for new identities and check the hash against the model. Only the intended states belong in the reviewed contract. The delivery receipt links separate stage logs, Sculta geometry, motion checks and browser frames. Resume with the same folder and stem after interruptions. Rebuild the viewer only from view-source.txt. The eel swim titles come from the exported motion data. Check all three with the browser suite.

verify.ps1 waits for Cargo directly through verify_cargo.py, reports progress every 15 seconds and stops after the configured CargoTimeoutSec. If the final test summary appears but Cargo never exits, the guard stops that task after a minute of continued waiting. Failed Build runs leave the stamp pending. package.ps1 checks the executable, saved test evidence and build log against verified.json. Never write a stamp manually.

## Inventory playtest
For the focused rendered test, run the verified release with --test-town and set HEARTH_LOOT_TEST to an existing absolute directory for its screenshots. Use an isolated working directory. Leave that variable unset for the ordinary Town replay. This test enters a temporary settlement and uses the actual cursor, right-click menu, keys and backpack slots. It checks one apple from a corpse, eating, Take All, depositing grain, retrieving the stack, combining a bone and stick, packing a ration, changing filters, local crafting, nearby crafting, save serialization and reopening the inventory. Look for HEARTH INVENTORY REPLAY PASSED and exit code 0. Loot captures 101, 111, 121, 129, 146 and 158 show the interaction sequence.

### Creature profile checks

Check the reviewed Sculta group names, metre scale, joint placement and attachment coverage before binding. The canonical motion code is in Workshop view-source.txt. The pipeline runs template-check.cjs against these functions and exports a separate animated GLB in audit. It tests loop continuity, finite transforms, collapse settle, short-biped shoulder, head and cap attachments and step contact. Browser controls, all-state and motion tests run against the installed library. Review extreme poses and display effects by eye. Inspect full-states and motion checks again after changing the viewer.

### Batched creature cards

A shared model_finish can include reviewed related stems. It stages all contracts in one delivery lock, rolls back a failed registration, verifies and packages once per pass, takes the worker GPU lock for export and checks each card before full coverage. Inspect the per-card frame folders. A successful library check alone cannot prove the portable animation. The bake guard rejects non-representable shear and lost floor contact. Confirm the baked animation endpoints, hop apex and camera clearance. Piplet used a single body group at ground level.

### Asset-only catalog updates

The installed game discovers GLBs and reads stable key to [name, category] pairs from library/Game/cards.json at startup. Built-in names and categories remain the fallback. Check the exported category, name, file and installed hash. New labels alone should leave Rust sources unchanged. Cargo still runs on a fresh verification. Native behavior or Rust motion changes still require recompilation.

The serpent template bakes denser fast actions and checks 121 samples per clip before export. Compare contacts.json with the visible poses. The browser queue now includes individual card checks alongside full coverage and controls. Watch the GPU wait separately from export.

## Short playtests
Use the combined verified build for the current revision. Then ./game/tools/playtest.ps1 -Scene Sight replays selection, distant window, close cutaway, interaction and goblin inventory on an isolated map. See game/target/hearth-checks/replays/Sight for frames 106, 160, 193 and 229. Placement checks that dragging a cottage leaves the map unchanged until release. Residents checks live creatures and takeover. Town, Menu and Yard run longer replays. Each prints one summary and saves logs locally. Inspect images after visual changes or failures. For logic-only changes use ./game/tools/verify.ps1 -Filter building_ or another Rust test substring.

To check specific tests from the last completed run, use python "$HOME/.codex/workers/reuse.py" run test_summary game/target/hearth-checks/test.log building_drag distant_window extended_sight npc_profiles goblin_inherits. Missing tests, errors and incomplete suites fail.

Town replay maintenance — if the cottage drag picks up Door or Bedroom creates Bench, check the active library section in town55.png before changing placement logic. The Build subcategory row starts at y=226. Use Buildings x=75, Rooms x=150 and Paint x=859 in the 1280×780 replay. Keep the pre-release empty-map and post-release room/furniture assertions. For the bow test, aim at a visible door beyond the two-tile cutaway. Retain the embedded height and persistence checks.

If the Town replay misses a melee strike after the bow sequence, project the live target through contact for both swings. If mounting has no target after storage, check Items first. Storage opens the Items modal. Close it through its command before takeover and let the entry camera settle before projecting the horse. Keep mount, paired carts and dismount checks.

Deer replay — the whole carcass weighs 13 kg. Reserve room, verify the deer item and empty ground, then restore the encounter to test decay independently. One piece of meat was the old pickup rule. Verified 319 tests and Town through frame 3002. Placement 2.5 s, Sight 2.8 s, Residents 2.3 s and Town 15.1 s on the same release.

Entrance replay — ./game/tools/playtest.ps1 -Scene Entrance uses frame_diff on fresh 1280 x 780 captures. Compare 99 (level), 120 (raised), 140 (cutaway) and 163 (leveled again). Expect visible change in the stair and upper-floor regions, under 1% change in the outside shadow region and restoration of the level scene. The test uses a fixed sun and camera.

Compact Maps moved to (47, 47) in the replay. A missed click makes Escape open the main menu and the Entrance images identical. Check town78.png and the changed stair and roof regions as well as the shadow.

## Shared build checks

Run `python game/tools/dev_check.py` from Source. Overlapping callers share one successful check for matching inputs. Rerun if an input changed mid-compile. Later independent requests always ask Cargo. Use the resolved Source directory consistently to keep dependency paths stable.

Run `python game/tools/dev_check.py --crate simulation`, substituting `goods`, `fixtures`, `materials`, `rendering`, `ui` or `embedded` as needed. See [[Source map]] for ownership. Finish cross-crate edits with a full compile check.

If checks start recompiling proc-macro2 and Bevy after a small edit, look for competing Cargo commands using both the Documents junction and the physical Source path. Use dev_check.py from either directory. It resolves the physical project and toolchain paths, and keeps compile-only artifacts in target/agent-check. A first check populates this cache. Raw Cargo and development binaries still use target/debug. Confirm that repeating the check leaves Bevy fresh.

Only hearth-trials uses incremental release compilation and 256 code generation units. The Build step uses Cargo rustc to pass `-C lto=off` to that binary. Bevy and the library crates keep normal release settings. Optimization level remains 3. See `target/cargo-timings/cargo-timing.html` for the most recent build. Raw cargo build does not include the binary-specific flag. Use batch.py for the shared release.

A local edit previously caused many cached object files to be optimized again. In an isolated release-profile copy, changing a menu string took 67.92 s with 64 units and local thin LTO, then 32.24 s with 256 units and LTO off. Changing a sight-range expression took 32.40 s and 9.28 s respectively. The unchanged check took 0.54 s on the chosen configuration. To repeat the comparison, use the same two edits in a disposable copy and confirm seven fresh Hearth dependencies. Keep benchmark edits out of game sources. These timings exclude packaging and do not measure runtime performance. Check frame times before drawing runtime conclusions.

Use `python game/tools/dev_check.py --build` for an incremental development binary with Hearth crates at optimization level 1. It shares normal development dependencies. Keep shared releases on batch.py. First builds may be slow. For missing art changes, confirm that editing any kit illustration changes `python verify_cargo.py sources`. This covers the inventory-painted PNG directory, assets and all source crates.

If another verification holds verify.lock, wait for it and compare verified.json with the live source fingerprint before reusing that result.

## Shore fishing replay

Run the verified release in a capture folder with `--build --test-town --fishing-review`. A fixed 60 Hz clock drives a starter on a bank. The test casts at a fixed pond coordinate, steers with the window cursor and uses left mouse for casting, hooking and reeling. The replay holds opposing A or D input to check that the villager stays planted and only mouse input controls the rod. It checks for one catch, a second cast, right-click cancellation without blocking and a fresh right press to guard. Test mode mutes the reel loop. Check the wake on a run and confirm the catch length matches live mesh scale. The second line shows weight and age. Check fishing-inventory for the same values and meat yield after landing. The catch_keeps_measurements_through_save_pack_drop_and_axe test checks preservation and single payout for juvenile and trophy catches. Growth checks cover clock speed, pause, midnight, reload and adult limits. Inspect fishing-hands for palm contact and clearance below the face. For the current practice pond, the fixed cast hooks a 112 cm koi. Compare small and trophy fish with the same steering in large_koi_run_longer_pull_harder_and_need_more_reel_windows. The replay times its second cast from the landing because fight length depends on the catch. Test empty retrieval for 0.61 tiles in half a second and no travel after release. If the rod curls away from a taut line, steer the handle and flex the tip back toward the float. Check grip direction and tip alignment on both runs with grip_follows_mouse_and_tip_flexes_back_toward_line and inspect frames 440 and 640. When tuning resistance, check actual swimmer velocity after the speed cap. A smaller target offset can still produce the same capped speed. Inspect fishing-ready, fishing-leap, fishing-hands and numbered fishing frames for grip, windup, float, approach, hook, directional runs and landing. Use `--workshop-scenes` only when refreshing the native catalog. After catalog additions sync the pickup notes before testing visibility. The vault hides registered assets without notes. Verify with `library_categories_cover_each_asset_once`.

Use `--test-menu --pond-menu` for F, Esc resume and Build restoration. Check normal and compact `--test-menu` after changing the list. At 800 × 540 the Training Yard and Keybinds button centers moved to y=254 and y=415. Old coordinates fell between buttons.

## Cooked meat

Run `--build --test-town --settlement-review --kitchen-review --meat-review` in a review folder with a target subdirectory. Check kitchen-34.png for both recipe rows, kitchen-63.png for Cooked Meat and the final KITCHEN REPLAY PASSED result. Without the meat flag this checks bread. When testing pocket stack age, empty the starting pockets before storing test portions. Leave pockets full for the separate rollback test.

For a new pickup missing from Library after adding Asset states, check its generated asset note. Vault visibility hides registered keys without a note. Sync the catalog and rerun library_categories_cover_each_asset_once. Export one primitive per GLB node with the hex color in its name. Compare native sheet geometry with the Blender triangle count because the pickup reader takes only the first primitive per node.

## Navigation, saves and effective speed

The expanded frame-simulation.csv archives older columns in frame-simulation.v2.csv. If that archive exists or the log is locked, use frame-simulation.v3.csv. Join with frame-times.csv and frame-costs.csv by unix_seconds. A speed change, loss of focus or clock rewind discards the partial window. effective_speed reports actual game seconds advanced per wall second. path_calls counts path searches during the window and peak_path_calls gives the busiest single frame. autosave_peak_ms covers the main-thread save wait, map snapshot and dispatch. Background write time falls outside this measure. Stall phase 5 identifies autosave work.

With carts, troughs and wildlife present, long routes use two-tile buckets for animal and trough lookups and a wider footprint for carts and large creatures. Check negative coordinates, bucket seams, cart hitches, midpoint contacts and oversized wildlife. Seed 21876 had 3,732 dropped positions and ten animals. Screening those positions reduced candidates from 158 to 43 and kept every position within two tiles of an animal. These are candidate counts. Compare frame timing on the same settlement before drawing speed conclusions.

## Short Watch checkpoints

Run the release binary with `--watch-slot SLOT SECONDS SPEED` against a copy of a town. Watch reads one slot, restores ongoing orders and advances a private copy. It writes only a Watch log. Speeds 1, 5, 10 and 20 use the same 50 ms input delta. Compare equal game seconds and include startup cost. Headless timings exclude GPU and presentation. Add `shortage` after speed to remove loose cooked meals, flour, rock and hoes and cap hunger at 12. Stores, carried equipment and buildings survive the setup. Verify occupancy, ingredients and needs in the log before interpreting a shortage.

For a fresh settlement use `--watch-days 2 45040 solo` or `--watch-days 2 45040`. The depleted preset starts 26 people in an empty camp. It stresses starting logistics and differs from a mature save. Use the latter for late production and traffic comparisons.
