# Villager running animation
[[Character rigs and equipment]] · [[Indoor routes and direct control]] · [[Verification]]

## Arena gait in town and Build

[Shared gait](../../game/src/visuals/animation/gait.rs) drives Arena fighters and [town limbs](../../game/src/visuals/animation/stride.rs). Town players and autonomous people accumulate cycles from travel after collision. One cycle uses 1.14 + 0.24 × speed units of travel, with cadence capped by using 4.1 in the numerator above that speed. Backward travel reverses phase. Gait strength ramps from 0.01 to 1.6 units/s and run from 1.9 to 4.0. The separate player run field still controls the legacy action blends.

The original six frames gain elbow, knee and ankle children on each side. Mesh bounds in rest space choose each hinge once at placement or dressing. Goblins use smaller pivots. Gear, held items and hit surfaces follow the corresponding segment. The hinge transform rotates around its pin and preserves the parent coordinate system at rest. HINGE wound IDs distinguish these segments from old saves. Special actions fade or clear the hinges. The old six-pivot pose remains for actions and Library previews.

Run ./game/tools/verify.ps1 -Filter town_land::stride for contact, recovery and actual body and armor attachment checks. Set HEARTH_CAPTURE to a writable folder and run the release binary with --test-town --stride-review to inspect walking and sprinting.

### Replay lane

If sprint speed drops to zero six tiles east even after moving the start, check town_fauna::populate. The first villager anchors the yard, including a turkey at (+6, 0). Clear the seeded animals and carts only in the isolated replay. Keep live collision enabled. The stride replay checks walking above 2 and sprinting above 4 units/s through frame 214.

## Previous rigid gait reference

The earlier walk and sprint used a rigid six-pivot gait. Current town motion uses the shared hinge gait above.

## Review the next change

From the project root run `python game/tools/handbook.py --resume "animation"` and open this note. Run `./game/tools/verify.ps1 -Filter villager_tests` for contact and flight checks. Run `./game/tools/verify.ps1 -Suite Build` before shipping.

- Launch the freshly built `game/target/release/hearth-trials.exe --build`. Verify the running executable path. Select a villager, press K, then alternate WASD and Shift on flat ground in daylight. Watch from the side and behind. Start, stop, turn and run into a wall.
- Check that the waist stays connected, boots clear the ground, and the head remains readable. Try a carried tool, bow draw, water entry and release of control. Automated height checks cannot detect sliding, stiff timing or a floating belt.
- To recreate the reference, sample 60 frames with pace 1. For frame i from 0 through 59, use distance 5i/60 and run 0 for the original, then distance 2i/60 and run 1 for the sprint. Apply each joint transform to its mesh vertices relative to the corresponding JOINTS pivot. The original preview used Python, NumPy and Pillow with a fixed three-quarter camera and 50 ms per frame. For later revisions compare the same phase, framing and playback speed against the approved sprint.

## Jump, crouch and sneak

A directional jump over a dry drop greater than 0.26 within one unit uses launch speed 6.6 to clear diagonal gaps. Encumbrance still reduces horizontal range.

On dry ground, walk up two quarter-height increments. Space starts a 0.12 second wind-up. A grounded press stays valid if you cross the rim during wind-up. Hold movement to jump across a one-tile pit or release early to drop inside. spring_load lowers the hips before the boots push off and relaxes over the first 0.068 seconds of flight. Flat-ground launch speed is 5.15 with gravity 19, peaking near 0.68 units. Hold a direction at takeoff to clear a nearby dry bank. On level zero, the first rise above 0.61 within one unit ahead gets 0.16 units of extra clearance if the rise is at most one unit. Taller cliffs stay blocked. Tests cover half, three-quarter, full and 1.25-unit banks.

In town_player.rs track time off the ground, vertical velocity, the leading leg at takeoff and time left in the landing. In town_land.rs movement_pose layers the arms and legs over ground_pose. Air time fades out the running cycle over 0.10 seconds. Tuck peaks near zero vertical velocity. Reach the boots down on descent and let the arms settle over the 0.24 second landing. Keep vertical travel in the simulation so a jump onto a raised bank ends at the correct height.

Hold C to ease into a crouch. Moving in that stance becomes a sneak with reduced swing, lateral weight transfer and low boot clearance. Full crouch speed is 1.31 units per second. Rigid legs shorten visually and the sole correction uses their scaled length. Check the belt at the lowest pose. The crouch leaves collision height, sound and detection rules unchanged. Test stationary jumps, sprint jumps, releasing C mid-step and landing with C held. Check that drawing a bow takes priority over the arm motion.

For a local preview set HEARTH_POSE_PREVIEW to a writable text path and run verify.ps1 with -Filter movement_preview. The test exports 90 frames of six column-major matrices for jump then six for crouch/sneak at each sample. Its jump path is illustrative. Test actual landings with jump_has_rise_fall_and_landing and walk_two_height_steps_and_jump_three and jump_across_or_into_one_tile_hole_and_back_out. Check sneak_stays_low_and_has_support, town_bindings_reject_conflicts and the menu replay after input changes.

## Weapon check

See [[Character rigs and equipment]] for the wrist pivot and input path. Use a side view of a fully armored villager with a clear foreground. Check that the blade points forward at the moment damage is applied and that it returns to the identical grip. Replay a normal standing jump immediately afterwards to check the spring and the landing. Set HEARTH_CAPTURE to an existing writable folder before the Town replay for a PNG every second frame from 1670 through 1806.
