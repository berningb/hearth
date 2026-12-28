# Selecting and editing
[[Interface guide]] Â· [[Build tools and panels]]

In settlement mode, click a single item to see its actions. **Collect** marks the selected goods for pickup into a villager's inventory. **Haul** places the same blue tile order as the Haul tool. Both orders are saved, can be cancelled on the panel and wait for a worker with hauling enabled. Hauling also needs reachable storage with space. Switching orders replaces the previous mark on that tile. **Forbid** and **Allow** affect stacks on the same tile.

Plants and rocks show the applicable gathering, harvest, cutting or mining orders. Select a marked target to cancel its order. A nest offers egg or empty nest collection when available. **Relocate** starts with the selected furniture and waits for a destination. Right-click to stop choosing. Use **Cancel move** on a marked furnishing to withdraw the order. To choose a specific worker, select the villager and right-click the target instead.

Props, doors and windows move a block at a time. Hold Alt while dragging to move in half-block increments. Doors and windows follow the wall. The half offset is saved with each object.

Press V to select. Hovering over a prop or character shows a yellow ring at its base. The ring stays on each selected object and follows moving villagers. Buildings show one ground footprint. Detail editing outlines the active wall or roof area, opening or corner. Check the contextual buttons before dragging. A single click targets a component. Double-click a piece without modifiers to select the entire building. Left-drag from the selected building or its contents to preview moving the group together. Green marks an available destination and red marks a blocked one. Release to move. If a whole group stays active, deselect with Ã— and pick the component again.

| Target | Gesture and contextual actions |
| --- | --- |
| Building | Drag edge handles for footprint changes or use W and D buttons for width and depth. The floor handle, Add floor and Remove floor change storeys. Posts is available above ground. |
| Support column | Click an automatic column under a storey or balcony to outline it alone. Delete or Erase removes only that column. Remaining columns follow the structure. Double-click a connected column to select the building. |
| Storey | Click a bare wall and drag vertically. Use floor buttons to change the edited level. Inside cuts to that level. Whole building restores the exterior. Contents selects non-structural furnishings on the same level and group. |
| Wall run | Hold Alt and drag a section. Only that span is outlined while Alt is held. Double-click without modifiers to select the building. Alt+wheel adjusts the span while Alt is held. Alt+Shift targets a full run. All walls or Ctrl+A selects matching pieces on the same level and group. |
| Roof or floor | Drag out a rectangular section. Use Raise or Lower, Page Up or Page Down, or Alt-drag vertically. Roof choices are Hip, Gable, Flat and Terrace. Check the exposed strip when an upper storey covers part of the roof. |
| Corner | Y cycles Square, Rounded and Diagonal. X resets to Square. Away from a corner Y cycles finish and X deletes. Each triangular gable follows the top wall under the ridge, including local paint. For an even width the lower-coordinate middle tile supplies the finish. |
| Door or window | Drag along the building. R switches door/opening or window/casement. Window buttons select Closed, Open or Curtains. |
| Movable object | Left-drag to move, Shift-drag to duplicate. R turns 90Â° and Alt+R turns supported objects 45Â°. Contextual controls include Finish, Color and Smoke where applicable. |

In Game, left-clicking empty space outside the panels keeps the selected pawn and its open tab. A new target replaces the selection. Keep the pawn selected through both press and release until the pointer moves at least 3 pixels along either axis. Regression test `empty_click_keeps_pawn_until_drag_or_new_target`.

Hold left mouse on empty ground and drag to draw a selection box. The settlement keeps running while you hold or draw the box. Esc cancels the box. During an object move, Esc restores the map and floor cut from before the move.

Use Ctrl+C then Ctrl+V for a copy. Delete acts on the current selection, including box selections mixing placed objects with animals, carts, troughs, dropped items, debris, fish and river finds. Deleting a cart removes its cargo. Use Ctrl+Z to restore both. Erase also targets these objects directly. Check for **Delete group** before committing. After releasing an edit, use Ctrl+Z or Ctrl+Y.

## Source and check

When a world selection disappears without removing its targets, check that Delete consumes `world_selection` and `support` before clearing them. Both placed and simulated targets share one map checkpoint. Keep cart cargo aligned with cart indices. Regressions include `build_delete_world_and_mixed_selection_round_trip`, `build_delete_cart_keeps_remaining_team_and_cargo_together` and `column_click_stops_at_support_and_double_click_selects_house`.

If holding left mouse on empty ground stops the settlement clock, check that box selection uses `selection_origin`. The simulation pauses for object moves that can restore a map snapshot. The `--test-menu --workspace-review` replay checks stationary holds, box selection and Esc cancellation without resetting the clock.

In `editor.rs`, `controls` routes `pick` through `building_press` before corner and roof logic. Two plain presses must hit the same nonzero group less than 0.34 seconds apart within 7 pixels. Once whole, the next press in that group can start a drag. Inspect `Edit` fields `building_click`, `multi`, `section`, `wall`, `corner` and `drag` for stale selection. Follow `wall_bounds`, `roof_area`, `edit_section`, `drag`, `fit` and `resize_levels` for geometry.

Check a furnished building with an upper floor. Move it from a furnishing, cancel with Esc and verify both the furniture and floor return. Then deselect and move one fixture alone. The targeted test is `double_click_keeps_the_whole_building_draggable_from_its_contents`.
