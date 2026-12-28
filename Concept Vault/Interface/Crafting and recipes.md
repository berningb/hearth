# Hearth crafting book

## Controls

In the overhead settlement view, open **Crafting** beside **Build**. The full-width shelf shows the crafter, search and Ready switch above horizontal category tabs and a row of recipes. The arrows at the right page through results. The selected output and its ingredients appear above the shelf. Select a recipe, choose a quantity and click **Craft**. This list only shows hand recipes, even beside a workstation. Toggle **Ready** to limit the current category or search to available recipes. Grey cards show shortages. In Build, a grey card still lets you place a blueprint at a valid site. Workers wait for supplies before building. The roster, action bar and time controls stay visible. Select a portrait to change the crafter. Closing the panel keeps the assigned worker crafting. Select that worker to issue additional orders. The selected crafter walks to storage as needed, then stops for the timed craft.

Under direct control, open inventory with Tab and choose Craft book for hand recipes. Interact with a workstation to open its own recipes. Search by output or ingredient. Choose a category at left. Use the filter for all, craftable or missing recipes and sort by name in either direction or by availability. Favorite marks one specific recipe in the current book. These marks are temporary and independent of protected inventory items. Each row shows its output, material cost and readiness. Select the exact result, including alternatives that share an ingredient list. The right side shows owned and required quantities, shortage, station and batch size. The preview rotates the existing icon studio meshes and falls back to the catalog thumbnail.

Hand crafting defaults to **Pack + storage** in inventory and **Auto storage** overhead. Ready and Craft max count pockets, worn packs, inner bags and reachable storage. Carried materials pay first. The crafter visits furniture, carts and stockpiles for the remainder, checks the actual stack on arrival and carries it before crafting. Leave room for the inputs. Canceling keeps collected items in the pack and leaves unvisited stacks untouched. Required tools still need to be on the crafter. The automatic trips are part of the selected recipe, with no separate job to assign.

Workstations and explicit Nearby selections use local supplies. Pockets, worn packs and their inner bags count automatically. Mounted equipment, favorites and bodies are excluded. Cycle Nearby to opt into one reachable ground group, cart, pile or furniture store. The selected Nearby source pays first. Pockets and bags cover the balance. No grid or manual ingredient layout is required.

Use the quantity buttons and Craft, or Craft max for the largest supported batch. New bags appear in Nearby so an existing worn pack stays equipped. Portable results go into pockets, then worn bags if needed. Plan furniture and structures in the overhead Build tab. A table unlocks advanced recipes without becoming storage.

## Room furnishings

Use the overhead Build groups to plan furnishings. Hover over a card to see its material cost.

New choices include stools, cribs, animal beds, nesting boxes, bathtubs, feeding and water troughs, weapon racks, armor stands, forges, anvils, fermentation barrels, medicine cabinets, herbalist tables, training dummies, altars, instruments, thrones, banners, artwork, games tables, bar counters, stonecutting and fine workbenches, water barrels, large tables, locked chests, and door bars. Storage capacities use the normal furniture storage interface. Door bars are separate furnishings and do not currently lock a door.

## First tools

Twist 3 leaves into 1 string by hand. Combine it with 1 rock and 1 stick to make a basic hammer. Use **Build â†’ Furniture â†’ Crafting Bench** with 6 sticks and 2 rocks. Select the finished bench and queue an axe with 2 rocks and 1 stick. A villager with Crafting enabled can make it. Use the axe to fell a tree and split the log.

Other work tools, spears, swords and reinforcement require the Crafting Bench. Ordinary tables still support table recipes. Watch builds a bench before making tools and checks reach again before spending ingredients. Partially built benches with planks paid retain the original cost.

## Bench orders

Select a Crafting Bench in settlement view. The top arrows change recipe pages. Use the arrows beside a recipe to change its order. **Make** orders a fixed number of batches. **Keep** maintains a stock target. Grey recipes can wait in the queue for supplies. Drag rows to reorder them on a page or click a recipe to give it first priority across pages.

Old bow and fishing rod orders keep their counts. Extra bench orders track the item and whether it is reinforced. After changes to station production, verify that a missing ingredient does not block a later ready order, that a saved queue keeps its priority and that reinforcement consumes a basic tool.

## Butcher Table

Choose **Build â†’ Kitchen â†’ Butcher Table** or find it in **Utilities**. Construction takes 3 planks and 2 rocks. Select the completed table and queue **Butcher game** for turkey, deer, horse, chicken or hare, or **Clean catch** for frog, fish, perch, koi or turtle. Drag the preferred order to the top. A worker with Cooking enabled uses one available carcass or catch per batch from allowed storage or ground and leaves raw meat and byproducts beside the table. Cook the meat at a stove or fire.

In direct control, interact with the **Butcher Table** to pick a specific species. Meat portions and freshness follow the carcass state. Hides, bones, fat, feathers and shells follow the same species rules as field dressing with an axe.

## Sawbench

Choose **Build â†’ Utilities â†’ Sawbench** or **Build â†’ Furniture â†’ Sawbench** on the surface. Look for the wooden trestle with two planks and a hand saw. Search for saw, sawmill, logs, planks or sticks. A worker builds the trestle from 2 logs and 2 rocks. It needs no planks to get started. Select the finished bench and use the arrows to queue batches. Drag either row to the top for priority. The first ready order runs. Enable Crafting in Work or select a villager, right-click the bench and choose **Work now**.

- Saw one log into four planks and four sticks. The sticks come from offcuts.
- Split one spare plank into eight sticks.
- Without a bench, hand splitting gives four planks and two sticks per log.

Workers spend allowed stock or loose wood at completion and leave both products by the work position. In direct control, interact with the Sawbench. When changing saw yields, compare the station and direct recipes, including stick output, capacity checks and a saved two-row queue.

## Timed crafting

Overhead Crafting stays with its worker after the panel closes and after selecting another worker. Open the personal book under direct control to choose whether to keep orders there or hand them back to settlement control. A paused personal queue waits until resumed.

Craft adds an order. Hand batches take 1.25 seconds, station batches take 2 seconds and placement takes 3 seconds at normal speed. Closing the panel preserves ongoing work. Inventory and storage totals exclude quantities promised to earlier orders. The number in parentheses shows how much the queue already needs. The material list supports up to four ingredients including the prosthetic recipe.

Use the arrows to select an order. Pause and resume the queue, move the selected order to the front with its progress intact or remove only that order. Escape clears the queue while the book is open. Each completion checks health, station, access and materials again before spending. Save data records each order's recipe, quantity, source, pause setting and partial work. Routes are planned again on load.

See [[Villager routines]] for shared timing. Regression tests in town_pack/book.rs cover batch duration, recipe changes, interruption and insufficient stock.

## Milling and baking

Build a Grain Grinder for 4 rocks and 2 planks. Build a Firepit for 5 rocks and 2 sticks, a Fireplace for 6 rocks and 2 sticks, or use an existing Stove. Light the fire before cooking at a firepit or fireplace.

| Station | Ingredients | Output |
| --- | --- | --- |
| Grain Grinder | 2 grain | 1 flour |
| Grain Grinder | 1 bone | 1 bone dust |
| Stove, Fireplace or Firepit | 1 flour and 1 stick | 2 bread |
| Stove, Fireplace or Firepit | 1 raw meat | 1 cooked meat |

Choose an order on the station and adjust its batch count. Drag rows to change priority. Keep orders count finished supplies, including items waiting to reach storage. Enable Cooking in Work or select a villager and choose **Work now** at the station.

In direct control, interact with the station and choose the exact recipe. The grinder and baking station are separate steps. Carry flour to the fire or select a nearby source that holds it.

## Cotton and equipment

Select a growing area and use **Plant Grain** to switch to Cotton. Each harvest gives 3 Cotton. Existing plants finish their current cycle. In **Build â†’ Furniture**, choose **Spinner** or **Crafting Bench**. Click to queue villager construction from settlement supplies. A Spinner costs 2 planks and 3 sticks. A Crafting Bench costs 6 sticks and 2 rocks.

| Station | Ingredients | Output |
| --- | --- | --- |
| Spinner | 1 Cotton | 2 String |
| Spinner | 2 String | 1 Cloth |
| Crafting Bench | 3 sticks and 1 String | Bow |
| Crafting Bench | 2 sticks and 1 String | Fishing rod |

Select a station to see its outputs and costs per batch. Use each rowâ€™s arrows independently. String stays String in storage until spent. Only a separate Cloth order uses it for fabric. Weave cloth from 3 string by hand or 2 at a Spinner. Hide can only be tanned. A Tanning Rack costs 2 planks and 4 sticks. Choose **Hang hide** or let a crafter load a loose hide automatically. The worker leaves after loading. One leather appears at the rack after 120 simulation seconds. Armor, leather vests and backpacks use finished leather. Linen shirts use cloth and string. See the spinner storage regression for save and reload coverage. The settlement spends ingredients at completion and drops finished items next to the worker. Enable **Crafting** in Work, or select a villager, right-click the station and choose **Work now**. Each finished batch adds one Crafting level up to 20. In direct control interact with the station. A Crafting Bench also supports ordinary table recipes.

## Fishing supplies

Craft a fishing rod at a Crafting Bench using 2 sticks and 1 String. Turn 1 grain into 5 bait by hand. Rods are single tools, and bait stacks. Equip the rod from inventory or select it on your hotbar. Bait can stay in pockets or a carried pack. The second starter loadout includes a rod and 5 bait. Tools and bait can also be placed from the Build catalog.

## Implementation

The recipe registry in game/src/colony/pack/book.rs defines costs, stations, retained tools and output. Direct control uses town_pack/book/ui.rs and overhead Crafting uses town_pack/book/overhead.rs. Both check the same station requirements. Station production orders use town_pack/book/kitchen.rs. Watch uses camp_recipe for basic recipes and excludes reinforcement.

The preview stages a copy of carried inventory. Crafting refreshes proximity, rechecks the station and withdraws from a staged map. Failure discards the staged state. Ground stacks and container rows are rediscovered after withdrawals. The next coverage pass should review Workshop imports, structural Build tools and existing shortcut parity.

See [[Villager and item panels]].

## Cooked meat

Interact with a stove, fireplace or firepit and choose Food â†’ Cooked Meat. One raw Meat from butchering makes one fresh portion in 2 seconds. No tool or additional fuel required. Use carried supplies or a reachable nearby source.


## Settlement defenses and orders

Personal orders can be paused and resumed individually. Pause queue stops the entire list. Urgent inserts a new batch at the front. A held batch keeps its promised supplies and partial work. Cancel it to release its claim.
