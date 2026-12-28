# Indoor routes and direct control
[[Character guide]] · [[Villager routines]]

## Follow one sleeper

[town_nav.rs](../../game/src/colony/nav.rs) defines `Routes`. A map revision rebuilds the route data and triggers replanning for autonomous villagers. The breadth-first search visits four cardinal neighbors and explicit links. It skips blocked cells, walls and missing surfaces. Height differences above 0.37 within one room or yard, and above 0.62 across yard thresholds, stop the route.

- Ordinary work can finish on the target yard tile or a cardinal neighbor. Walking requires the exact tile.
- Door links carry a key. `advance` requests the door while approaching that step and moves toward the waypoint at 1.15 world units per simulation second.
- Stairs connect opposite sides of the stair center according to yaw. Ladders connect the same tile one level up. Check the upper floor and both approaches if a room looks connected but nobody enters.
- A bed blocks its footprint. The search looks for a reachable adjacent tile, skipping beds already reserved by other villagers. Reservation begins before arrival. Only an empty path with a Rest job and bed activates the sleeping pose. Without a reachable bed the villager rests in place.

## Assign beds

Select a bed to open its resident panel. Choose any resident from the list, using the mouse wheel or page buttons for larger settlements. The panel names the current owner and highlights their row. **Unassign** makes the bed shared. A villager can own one bed, and claiming another bed frees their previous one. Only the owner can use a claimed bed. An owner whose bed is unreachable rests in place. Assignments persist in saves and travel with relocated beds. A deleted or deceased owner frees the bed for shared use.

The bed panel belongs directly under the shared town UI. Game hides the editor controls subtree, so a panel parented there stays invisible even when the bed is selected. The `bed_panel_is_independent_of_editor_visibility` test checks the hierarchy created by UI setup.

## Player sleep and stair openings

In direct control, point at a free bed on your floor within 1.25 units of its edge and tap E. Sleep reserves the bed and shows the sleeping pose. The clock and colony advance at 30x in small simulation steps. The walking panel shows HH:MM and the wake control. Press E anywhere to wake beside the bed and restore the selected speed. Leaving direct control also releases the bed.

Walking sideways into either open cell below the top stair tread triggers gravity when the feet cross the floor. Approaching along the flight still climbs. Regression tests in town_player.rs cover the sideways fall, both climb directions, midnight rollover and waking off target.

## Take control

In Colony Manager, select a villager and press **K**. Map Designer blocks direct control. Move with camera-relative WASD, jump with Space and press **E** to interact. Hold C to crouch and move to sneak. **K** returns to management. Escape opens the menu. See [[Controls]] for rebinding. The person keeps the landing position and resumes planning unless Stay here is set. See [editor.rs](../../game/src/editor/mod.rs) and [town_player.rs](../../game/src/entities/player/mod.rs), especially `Scene::build`, `interact` and `step`.

Manual movement uses its own collision scene. K and Control start at the villager’s live position and heading. If a tile route left them overlapping a prop, walk away from it. Each step must reduce the overlap until clear. Lamps use a narrow post. Arrows use their own clearance so a nearby obstacle need not block both feet and arrows. Walk onto the foot facing up the stairs or onto the head facing down. The landing must be clear. E still works for stairs and ladders. Within 1.6 units the closest eligible stair or ladder competes with the nearest same-level door. The climb checks the approach, destination surface and clearance. Shift favors descending at a tie. A door cannot close on its occupant.

Point at a dropped item within 2.25 units and press E to take that specific item. For an aimed job tile E calls `town_colony::manual`. Aim at ground-floor seating and press E to sit, then move or press E on the seat again to stand. Empty ground never offers relaxation. Water and cleanliness prompts appear below 65. Stand on the tile in front of an unoccupied Outhouse and aim at its door for Bathroom. Move to interrupt the visit. Otherwise it tries unloading near storage, then the aimed farm job. Manual hunting and woodcutting use combat swings. Range is 1.45 horizontally with less than 0.8 height difference to terrain. Moving more than 1.45 horizontally from the job center cancels it.

## Check a change

Run the filters `bed_assignment`, `tired_worker_opens_door_reaches_bed_and_returns`, `no_bed_through_walls_or_missing_stairs`, `one_sleeper_per_bed`, `automatic_door_blocks_until_used` and `stairs_require_clear_upper_landing` as relevant. Test both routes through the same house.

## Running

See [[Villager running animation]] for settings and visual checks.

Grounded direct control faces the cursor even during WASD movement. The bow and normal walking use the same torso-height cursor plane. Travel stays camera-relative and backward travel reverses the stride. Hold Shift while moving to sprint. Direct control blends from walking into a jog and sprint using actual travel speed. In town_player.rs the player accumulates stride cycles in distance. In town_land.rs ground_pose adds push-off, brief flight, shoulder follow-through and head stabilization. Autonomous walkers keep their original timing.

## Jumping onto boxes

Move toward a nearby crate or chest and press Space. Only a lid in the direction of travel gets the extra launch speed. The visible tops are 0.8 and 0.90304 units above the base. Stop moving to stand on top. Walk off to drop back to the floor. Check box_jump_lands_holds_and_steps_off for both props and keep the ordinary jump height test passing.

## Window actions

Closed casements use the flat four-pane window from kit.glb on both faces. The decorative casement mesh has permanently angled leaves. Keep it out of the closed wall path. Editor buttons, R and E use room-relative pane state. The Town replay checks the same casement outside at 2084, open at 2094 and closed inside at 2339.

Approach a standard window, casement or curtained window from either side. Point at the opening and tap E to open or close it. Moving off the opening cancels the selection. Hold E and scroll to Break, then release E with an axe or sword equipped. The break happens at swing contact and leaves a permanent opening in that pane. A window still has a sill and frame. Doors and windows take priority over E pickup. Use Items to collect nearby arrows if needed.

[town_interaction.rs](../../game/src/entities/player/interaction.rs) intersects the cursor ray with reachable openings, checks animal meshes and tracks the wheel selection per target. town_windows.rs executes the selected pane action. Room-relative window state in town.rs saves open and broken panes. town_buildings.rs keeps the frame in place. Arrow sweeps check the actual mesh and the physical wall plane, even when the camera hides the wall. Test closed, opened, broken, both sides, and shots below the sill. See [[Camera and visibility]].

## Window vault

Stand on dry ground on either side. With open glass, tap E to close or hold E and scroll to Vault through or Break. Release to commit. Broken glass defaults to Vault through. Closed panes must be opened or broken first. A blocked approach, occupied exit or missing same-level floor cancels the move.

The existing climb controller in town_player.rs aligns to the wall normal, lifts over the sill and releases onto solid ground. town_land.rs animates the six joints over 0.83 seconds. Both gloves plant on the sill before takeoff. vault_sill transforms the fixed window center into the moving player’s local coordinates each frame. vault_pose pins the palms at 0.244 units either side of center and 1.015 above the base. The lead hand releases at 31% and the support hand at 49%. The torso leans across the opening as the pelvis turns and the boots sweep sideways with a 7.5% phase offset. The six rigid joints approximate bent knees with foreshortening. Show the sill before hand contact on exit. Keep side_vault_plants_gloves_and_sweeps_both_boots_laterally passing. Verify with vault_menu_checks_landing_and_crosses_both_ways and the Town replay at frames 2212–2330.

## Walking over bodies

Direct control refreshes villager and hare blockers every movement tick. Only living actors block walking. A dead villager, zombie or hare can stay in place for looting without stopping movement. Regression test `walking_crosses_corpses_but_stops_at_living_actors` walks into a live actor, kills it, then crosses the same spot without rebuilding the scene.
