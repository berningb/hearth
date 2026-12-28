# Storage
[[Villager routines]] · [[Villager and item panels]] · [[Indoor routes and direct control]]

## Stored items

Click **Storage** in the upper left to see every stocked item grouped by type. Click a group to fold or expand it. Hover an item icon to read its name in the header and see gold outlines and pointers on every matching storage container or stocked tile. Moving the pointer away clears the highlights. Totals include settlement reserves, storage furniture, carts, ground bins and loose goods inside stockpiles. Changing an acceptance rule leaves existing goods counted until they move. Goods carried by villagers or loose outside storage are excluded.

## Painted stockpiles

**Storage rules** opens on **Contents**, which lists every item type currently in the selected stockpile with its total quantity. Items stay visible here if their rule is turned **Off**. Choose a group to see all of its rules, including items with no stock. The table shows **Item**, **Amount** and **Accepted** in separate columns. Use **Prev** and **Next** for lists longer than eight rows. Click **Storage** to collapse or reopen the rules above the settings.

Choose **Zones** on the bottom bar. Click **Stockpile** and drag across dry ground. Choose Freehand to paint or Rectangle to draw a box. Shift temporarily draws a box. Starting a freehand stroke inside a stockpile extends it. Click an existing stockpile directly or use **Inspect**. The right-hand settings open with **Storage** selected, including a count beside each stored item. Choose **Expand** or **Shrink** beside the tile count on a stockpile or growing zone, then drag over the ground. Switching brushes keeps the same zone. **X** closes the panel and deselects the zone. Click **Zones** during inspection to return to the brushes with the current zone selected. Click a group name to see its items. Toggle the group or click individual items. **Some** means the group has mixed permissions. Copy rules and Paste rules transfer settings between stockpiles. Group changes reset item exceptions within that group. Older stockpiles keep their five saved category defaults. Expand adds tiles to the selected zone and Shrink removes tiles. Choose Remove and click a zone to erase it while keeping its goods. Right-click to finish painting. Click the active Zones tab to collapse the brush row.

Click the upper-left storage display to inspect grouped item counts. Hover an icon for the item name. The six colors are teal, yellow, green, blue, violet and coral. Allowed items accept deliveries. Per-item choices override their category default. Growing areas do not accept stored goods. Priority ranges from Low through Normal, Preferred, Important and Critical. Equal priorities do not cause shuffling.

Each ground tile holds one loose stack. Compatible items merge up to 75 units. Workers reserve the source and delivery cell, check access and carry the actual stack. A higher-priority zone can draw goods from a lower one. Food in a permitted zone supplies meals. Items stay accessible via Nearby. Zone cells, filters, marked orders and carried cargo survive save and reload. Active routes are recalculated. Ground stockpiles use loose items separately from furniture and legacy overflow counts.

When testing a delivery, count both carried and ground items while it is underway. A snapshot of the ground alone can look like a missing item. Verify all four logs arrive with the two-worker regression in town_colony/designated.rs.


Take control of a villager and press **Tab** to open inventory. **Open cargo** brings that cart to the top of Nearby while keeping loose items and other reachable containers visible.

Drag a stack from Nearby onto a cart, furniture, or a ground store, including its contents rows. Hold Shift while dragging to move one. Scroll the list while holding the item to reach another destination. A failed Nearby transfer leaves the source intact. Drag back into a pocket to take the item.

## Capacity and cargo

| Location | Capacity |
| --- | ---: |
| Bench or desk | 8 |
| Counter or bookcase | 16 |
| Crate or ground pile | 20 |
| Shelf or cabinet | 32 |
| Chest or closet | 48 |
| Cart | 4 bare, then 20 per box (4 boxes on a cart, 12 on a covered wagon) |
| Villager resource bag | 14 for incoming transfers |

A gear stack occupies one slot. Clicking the cart header spends two wood from stock or ground-floor furniture. Shift-clicking the header refunds two wood once the load fits in the remaining space. A box weighs 6 kg. Each wood unit adds 3 kg, grain 1 kg and meat 1.5 kg. Gear adds weight by quantity. New carts and ground piles default to manual deliveries.

## Storage furniture controls

Select any furniture with positive storage capacity to open the same right-hand **Storage rules** panel used for painted stockpiles. Contents counts only stacks in that container. Change priority, toggle groups or individual items, or copy and paste rules between containers and stockpiles. Turning an item off blocks new deposits and leaves stored stacks available for removal. The rules stay with the furniture when moved or saved. Selection and panel visibility share the same capacity check so new storage kinds do not need a separate name list.

Use the eye button to control a villager. Walk within 2.25 units with a clear path, aim at the crate and press **E** to open Nearby filtered to that crate. Drag from pockets onto the crate header to store a stack, or drag a stored stack back to pockets.

If crate selection stops showing filters, check game_selection_press and the shared filters::Target before adding any separate inspector. Regression coverage includes selection and close, item toggles, preserving disabled stacks through reload and object reordering, and withdrawal.

## Nearby furniture

Tables have no storage. Older table bins become loose tabletop drops on load. Drag from the grid to the exposed table surface to place an item. E and Nearby can pick it up again.

In direct control, drag a carried item onto storage in the world. Green outlines identify storage destinations. The villager walks within normal storage reach (2.25 units) and checks access again before depositing. A moving cart or blocked step can trigger a new route. Rejected items stay with the villager. Gold marks loose placements, which finish within three tiles.

Open Tab within 2.25 units of furniture, existing ground stores or a cart. A cart header offers a box for two wood from stock or ground-floor furniture. The first box increases capacity from 4 to 20. Later boxes add 20 each. Hovering the source or its contents outlines the furniture or cart. Shift-click a stack in either direction. Without a selected store or bag, deposits try the nearest reachable compatible store first. Use the bracket keys to isolate a single store. An empty store still has a drop target. Drag an item onto that store to deposit it. Grain, meat and planks use the same stock, capacity and saved acceptance settings as automatic deliveries. Other portable stacks use the equipment list and retain wear. Apples require a store accepting grain or meat. A blocked or full transfer leaves the remainder in the pack. Take All acts on the current filter, including accessible stores when All is selected.

## Limits and checks

Manual transfers in Nearby require both ends to be in reach. Automatic hauling and meals use ground-level stores, including rooms reached through doors. Upper floors are manual and excluded from village totals. Hover over a stored stack to see its quantity. Loose food and equipment have individual world models. Move loaded furniture to preserve contents. Copying retains its policy and clears the contents. Empty a container before deleting it.

See [storage and tests](../../game/src/colony/storage.rs), [room routing](../../game/src/colony/nav.rs) and [editor paste](../../game/src/editor/mod.rs). Check a blocked mixed load, a full desk, gear after save and reload, and a cart too full to remove a box.
