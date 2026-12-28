# Building anatomy
[[Asset catalog]] · [[Interface guide]] · [[Save format]]

## Storey access and inspection
Stacked rooms can share coordinates. A floating exterior door or a blocked ladder used to give misleading room status. The entrance flood now crosses supported stairs, ladders and open decks. Elevated decks provide transit only. Count furniture and bed capacity on each accessible storey. New floors start without an inherited room goal. See stacked_rooms_need_a_clear_landing_and_count_their_own_beds.

In Watch or management, open the overlays and hover or click a room. Use the floor arrows to cut away higher levels and Show all to restore roofs. Building overview includes isolated storeys in the selected group so access problems stay visible. Temperature uses the selected height and supported openings. See [[Weather and smoke]].

Management can raise an unobstructed room ceiling with Double height. The saved double_height flag reserves the space above without a second floor or a second room bonus. Clear upstairs rooms, plans and connectors first. See double_height_reserves_air_after_reload_and_rejects_existing_floors.

Watch checks outdoor beds before spending supplies on bedding. A move retains the owner and reserves its destination floor. Sleeping villagers keep their beds until they wake. Barracks and private homes can grow to four storeys when sleeping slots run out and a landing is reachable. See [[Villagers and inventory]] and outside_bed_takes_priority_over_new_bedding.

## How a building fits together
A group has a shared numeric ID. Each storey has its own Object and footprint. Furnishings, connectors and fixtures refer to the same group and level. The minimum X/Z corner plus width and depth defines a rectangle. Missing local cells carve irregular shapes. A selected object index can change after removals. Re-resolve references after rebuilding the vector.

1. Map::place assigns the group, creates storeys, adds connectors and calls furnish. Tower starts with three levels. Inn, Market and Keep start with two. Other homes start at one.
2. Map::connector prefers stairs for rooms at least 5 by 4 and falls back to a ladder. Keep the footprint clear on both floors, including during automatic furnishing. The connector belongs to the lower level. Manual stairs and ladders use the editor preview to choose a landing and fit the rise from the lower surface. The optional access_top save field records the fitted landing level. Connectors with mine_floor use terrain heights in quarter metres for both landings. Construction, rendering, collision and routes use the same endpoints. Check the floor opening, landing rail and routes together when changing the fit.
3. Map::refresh_decor distinguishes generated decor from player placements. Check the regression for user props surviving resize.
4. Map::frame handles diagonal orientation. Never derive an edited cell from screen coordinates alone. Invert the same group transform used for rendering.
5. In [editor.rs](../../game/src/editor/mod.rs), edit_section clips the drag rectangle to occupied cells. Up can extend the next storey of the same group. A different building at that height can block it. The highest native index is 15. resize_levels repeats edits from the selected level. Lower on an overhang fills missing selected cells one storey below, retaining the upper deck. A blocked expansion leaves both levels unchanged. A fully supported section trims back. If it covers the entire top storey, the down arrow, Page Down and a downward drag remove that storey and select the one below. A downward section drag from above stops at ground level.

## Selection and placement
Build uses one live object list in editor/targets.rs. A cart has several selectable parts and one selection key. Click or box-select carts, wagons, animals, troughs, dropped items, debris, remains, visible catches and river finds together with placed objects. An outline follows each selected entity. Simulation records retain their cargo, movement and save data. Build transforms and deletion still apply only to placed objects. If a visible object cannot be selected, check its entry and frame in targets.rs, then run one_builder_list_includes_placed_and_simulated_objects and build_cart_click_obeys_depth_and_clears_old_object_selection.

In Build → Select, drag from empty space in any direction. The gold rectangle follows the pointer. A drag of at least 3 pixels selects objects whose projected bounds touch the rectangle on active and lower levels. Release uses the final cursor position. Escape cancels. Placement and movement keep their existing snap rules.

A selected building shows one perimeter around its ground footprint. Angled and cut-out footprints follow the same transform and occupied cells as the floor. Hold Alt for wall and roof editing highlights. Corner editing keeps its own marker.

Double-click to select the whole building. Drag it to preview the destination with a green outline for a free footprint or a red outline for a blocked one. The building stays at the source until release. Escape or release over a panel cancels the move. Place new buildings by pressing in the world or dragging from the library, then release at the previewed location.

## Openings
In [town_buildings.rs](../../game/src/world/buildings.rs), perimeter produces wall runs. shared_passage and wall_layout resolve openings. automatic exposes generated fixtures for interaction. barriers passes the same layout to movement. For an opening that looks correct but blocks a person, trace that cell through all four stages and check town_nav.rs and town_player.rs. Test both sides of a shared room and try a diagonal building.

## Roofs and corners
See [[Roof and wall finishes]]. For jumping between floors see [[Camera and visibility]]. For character behavior see [[Character guide]].

## Raised entrances
When one tile raises a foundation or the yard drops, the old doorstep could hang over empty ground. Ground-floor exterior doors now generate half-tile stone treads with quarter-tile risers. The door edge and building frame set direction, including half-cell offsets and diagonal rooms. Rebuild from terrain on revision. No extra fixture or save entry. A solid obstruction stops the run. A resident route needs a reachable dry landing. Check exterior_door_steps_follow_edits_and_support_walking, entry_treads_rotate_with_shifted_doors_and_stop_at_land and settlers_use_door_steps_after_terrain_edit.

## Shadows while approaching
A flat ceiling could not cast the silhouette of the pitched roof or hidden upper floors. Keep those surfaces and peeled wall faces on the sun and moon layer 26. Omit interaction hits and duplicate window lights. Use ./game/tools/playtest.ps1 -Scene Entrance to compare a raised bakery before and during cutaway from a fixed camera. Compare the exterior shadow and stairway, then check that leveling removes the steps.

## Fences and gates

Each new Fence occupies one tile. Rails meet at a single post at corners and junctions. Diagonal runs connect across empty corners only. Recompute joins after placement and removal. On loading older maps, split spaced two-tile fences and collapse overlapping strokes to one anchor per tile. Extending each dense stroke into a deleted neighbor used to conceal gaps. Check a removed tile between two runs for clear ground and a walkable opening.

Gate appears beside Fence in Structures and remains available in Defense. It spans three tiles. Align fences with the two outer jambs. Aim at the middle and press E to swing both leaves open or closed. Step clear before closing. Villagers use the center and hold the gate through both crossing steps. Returning pasture animals can pass. The gate still counts as a pen boundary.

Regression checks cover fence corners, legacy runs, gate clearance in all four rotations and villager crossing steps. When a gate looks open but blocks movement, check the tagged center collider separately from the fixed jambs and the two open leaves.

## Furnished room bonuses

[town_rooms.rs](../../game/src/world/rooms.rs) defines 47 roles and 20 building combinations. A role needs a roof or storey above, a usable entrance, and its required furnishings on the same level. Missing footprint tiles and construction plans do not count. The room graph uses the building barrier layout plus stair and ladder endpoints. A flood from entrances finds adjacent usable furniture. The first qualifying role in the ranked list supplies one bonus. A saved room_goal overrides recognition and suspends bonuses until the selected type qualifies. The room index is transient and rebuilt on revision or storage rule changes.

A connected component counts completed rooms. Each participant gets the first matching building benefit, reducing one need's decay by ten percentage points. For example, a completed bedroom and kitchen make a Cottage. The bedroom improves rest, the kitchen improves cooking, and both reduce comfort loss. A blocked passage or missing item removes the combination. Library and Study give an Academy. Clinic and Apothecary give an Infirmary. Adding a Hospital ward upgrades this to Hospital.

Basic through Magnificent scale the room effect from 100% to 200% in 25% steps. Light and space, decorations, and a finished floor unlock the higher ranks. Resident benefits reduce comfort, fun, stamina, company or hygiene loss where the proposed specialist activity has no simulation yet. Animal rooms accelerate sleeping animal recovery. Pantry, cellar and granary slow existing food aging ticks using saved fractional credits. Grain itself does not age. Use cabinets or filter containers to food without planks. Use grain without other foods for granaries, and closets or cloth without planks for tailoring. A cellar needs no heating appliance and a below-grade site, including a sunken building with three sides banked by at least 1.5 m.

When changing recognition, check shared doors, blocked aisles, displaced beds, level boundaries and save/reload. Regression sources in town_rooms.rs cover shared wall closure, missing lighting, forced role persistence and heat isolation.
