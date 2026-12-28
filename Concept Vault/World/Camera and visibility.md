# Camera and visibility
[[Controls]] Â· [[Building anatomy]] Â· [[Interface guide]]

In editor.rs the camera separates target zoom from current zoom. Wheel input multiplies the target by exp(âˆ’0.105 Ã— scroll), clamped between 2.5 and 360 tiles. Pitch stays between 0.25 and 1.48 radians. If an active brush or modifier consumes the wheel, camera zoom should remain unchanged.

## Auto floors

In Game, use Floor - and Floor + in Building to browse floors. Show all restores the exterior. The Roofs icon above the action bar resumes automatic floors when switched on. It stays lit while zoom hides roofs. Switching it off holds the current cutaway or restores the last floor from the exterior. Selecting a building floor pauses automatic cutaways until you enable Roofs or Auto floors. At a cave cutaway, Down and Up browse the actual cave levels near the camera. Page Down and Page Up also access cave levels. Up above the highest cave level closes the cutaway. Auto resumes zoom-based cutaways.
cut_for_zoom uses current zoom and the highest floor index. Above 19 the exterior is visible (cut 99). Below 13.5 the ground floor is visible. Single-storey maps go straight to the interior at 19. Multi-storey maps divide the intermediate range into bands of width min(5.5 / top, 2.75). A manual layer choice overrides auto selection.

**Example** Â· In a three-storey town, zoom 20 shows roofs, 18 shows floor 3, 15 shows floor 2 and 12 shows the ground floor. Stored indices start at zero.

In Auto, center the camera near a cave and zoom to 12 tiles or closer. Aiming over water closes the automatic opening. Water stays visible at every zoom, including beside an open cave. See zoom_cutaway_opens_nearby_caves_but_keeps_water_visible. The local opening stays in place across small pans and until the view widens beyond 13.5 tiles. A locked cave floor stays open at any zoom. Terrain outside the local opening keeps its surface. Mining previews follow the visible terrain.

Apply the local cutaway when floor controls change the depth. A frame that mixes the old camera cutaway and new floor depth can otherwise expose the rest of the map. The Mining and tunnels replay checks a fitted stair mark, a wider locked view, and surface restoration at close zoom.

## Direct control follow
While controlling a villager, the look-at eases toward head height. Horizontal tracking uses a faster blend than vertical so banks, pits and water beds pan instead of snapping. Takeover eases focus, pitch and orthographic height from the current build view for 0.48 seconds. EntryCamera scales the remaining offset by viewport height to keep the villager moving toward screen center during zoom. Orbit or scroll interrupts entry. Normal follow then continues in town_player::walk.

In Select, a gold diamond marks each living villager on a visible floor. Click the diamond through trees or roofs to select without dragging, then press K or Control. Map::live_level uses the occupied floor footprint and elevation or the sleeping bed. Outdoor hills stay on level zero. The renderer, pick test, marker and selection ring share this check.

Hares, fish, frogs and turtles use Player::sees at their moving roots in town_land::wildlife_visibility before visibility propagates to meshes, names and picking. The same 1.2-unit close awareness as livestock applies behind you. Leaving direct control restores uncaught wildlife. Test wildlife_tracks_facing_and_stays_hidden_after_capture.

## Debugging a jump
Compare zoom, target_zoom, auto mode and t.cut before and after the event. Test with the same focus point on empty ground and on a roof. Check front-wall cutaway in geometry and picking together. Direct villager control also follows the active storey. The arena camera belongs to main.rs. Avoid changing both cameras to address an editor issue.

Run the verified build with `--build --test-town --settlement-review --floor-review` to click through the ground floor, upper floor, roofs and Auto at 1280 Ã— 780. The replay also checks the compact time controls and captures the roof and automatic views.

## Looking through doors

Aligned tower windows once exposed strips of terrain and actors behind the building. Direct control now lets each sight ray cross one clear pane and stops it at the second, regardless of wall order. The clear half-width is 0.39 tiles. This applies to all buildings and still allows looking out from inside. Check tower_windows_show_room_but_hide_ground_beyond for straight and diagonal towers.

In direct control, keep the full facade beyond two tiles from the occupied footprint, including rotated and irregular rooms. Closed windows use translucent glass with solid frames. Curtains still obstruct vision. Within two tiles, cut the roof and upper floors when a forward sight ray reaches the active storey's interior through a door, window or gap. The close awareness radius behind the player does not trigger the cut. Looking away restores the exterior unless the player is inside or the building obstructs the camera. Window vaults retain their timed transition. Check rotated_window_reveals_only_visible_house_and_upper_floor and roofs_follow_camera_occlusion_and_indoors.

In direct control the 512 horizontal rays in town_player.rs use the same open-door keys as town_light.rs. A door stays open while its key is in the controlled player's set or an autonomous villager is following a crossing step. Test from the same floor while facing the doorway. The normal facing cone and other opaque walls still limit the view. Open curtains stop blocking the sight rays when the scene is rebuilt.

Camera turns, floor cuts and edits may replace the rendered building. Keep swing progress on the logical key (group, level, cell, side) even while its leaf is absent. In kit.glb the dark 543c34 backing spans the entire door. Hinge that slab together with the wood and hardware at local X âˆ’0.655. Only the c7b79d stone doorstep stays fixed. A black rectangle after opening is a reason to inspect the slab and ray mask separately.

Check sight_respects_doors_windows_and_facing, door_progress_survives_rebuilt_leaf_and_releases_after_crossing and open_door_clears_center_and_keeps_its_hinge_fixed. In a replay open the door outside, orbit, then cross the threshold. Check the door stays open during the camera change and clears the center before walking in.


## Direct control range
Scroll spans 4â€“88 tiles vertically. Interaction choices center horizontally at 30% above the bottom. Base forward sight reaches 48 tiles. Multiply by the species profile (human 1, goblin 1.15), add 0.5 tile per Hunt rank above one, then 6 for a worn Scout pack or 8 for Ranger. The additive effect input is reserved for spells. No spell is granted. Occlusion, facing and storey rules still apply. Bow reach remains 26.

Regression â€” a long ray through a distant pane used to cut the whole facade. Gate cutaways by occupied floor distance, then check the ray. The kit wood backing also obscured glazing. Reuse the existing open frame and translucent glass in live rooms. Run distant_window_passes_sight_without_peeling_facade and the Sight replay.
