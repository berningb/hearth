# Villagers and inventory

## Colony Watch performance

At 10x and 20x, live Watch carries fractional time across frames and runs 0.1-second simulation steps. After 14 ms of simulation work it yields between steps. Up to two simulated seconds carry over. Sustained overload can reduce effective speed. Changing speed clears pending time. Headless day runs have no frame budget.

When checking fast-forward stalls, keep shoreline candidates and floor transforms tied to navigation rebuilds. Room roles follow construction order. Long wilderness searches can skip distant animals only when no resident fixtures, carts or troughs need collision checks. Both the midpoint and destination still need the exact collision check near animals. Check a busy village at 20x, then pause and resume at 1x to verify there is no catch-up burst.

## Watch construction materials

Watch lays floors before walls. Each wooden tile or timber wall takes two delivered planks. A stone floor takes one rock per tile and a stone wall takes two per segment. Stone requires enough camp rock for all remaining pieces of that surface, reserved on the blueprints at placement. Cancellation drops the payment at the site. If stone is short, builders can start with affordable timber batches. An unfinished surface keeps its material. Check a bare camp, planks only, and a fully stocked camp. The completed room must retain both paid finishes when the last wall closes it.

## Drinking and wells

Urgent Watch trips used to ignore wells. Use refill sources and a cached empty-source check to avoid repeated searches across dry terrain. Dry Plains founders bring two canteen charges each plus a well kit. Place a well under Utilities or have Watch build one. Compare the wells and dry_pct columns on day one and after newcomers arrive. A day-end snapshot can hide thirst during building work.

## Travelers and prisoners

Offers show skills and a deadline. Set Warden in Work priorities (Off or ranks 1–3, 1 highest). Mark an unoccupied bed inside an enclosed room as a prison bed and order Capture on a downed bandit. Selecting the bed or captive highlights the usable room in gold. Doors are locked to prisoners even during staff entry. Keep the cell entrance reachable for workers. Removing the bed or breaching the boundary frees its occupant.

Prisoners try routes to reachable food, beds, water, sanitation, company and recreation inside their assigned area. Put meals inside and build a Water Bucket under Utilities. Each bucket stores eight drinking or washing uses. Wardens bring missing supplies, refill empty buckets from real water sources, provide care and attend to unmet needs. Recruitment requires an explicit order and five trust-building conversations after recovery. Neglect drives unrest. Prison Bars on the cell perimeter slow breakouts.

When visits seem excessive, check whether a closed partition blocks access and whether food has spoiled. Compare bare and stocked Watch scenarios on seed 42 for five days. Compare visits with the same staffing, then inspect drinks, meals_taken, bucket, held and escaped. The custody scenario requests recruitment. Escape disables wardening after the escort.

## Watch food and growth

When prepared food disappears around day four, compare demand against the first harvest. Settlement residents use 150 hunger points per day. Watch gives kitchens priority below one portion per resident and pauses automatic hunting at four raw meats per resident. Compare matching peaceful and bandit seeds with `--watch-days 6 731 peaceful` and `--watch-days 6 731 bandits`. In Watch Runs, empty_pct samples living villagers every ten game seconds. The dead column counts bodies still on the map.

### Bandit camps

Civilian gathering once triggered full camp fights before the first raid. Hunters avoid occupied camps and sentries tolerate passing workers. Drafted expeditions can initiate combat. Check that camp growth reaches eight parts, that raids take supplies on some maps and that defenders can repel theft on others. A lone surviving guard cannot raid. Camp defense uses human melee timing. Each raid has a fixed party so losing a thief leaves the sentries at home. At a completed camp each three stolen items can fund a replacement for a lone survivor, up to two replacements total. A wiped camp stays defeated.

### Settlement routines


Watch settlers used to finish one recovery timer and wait upright through the rest of the sleep schedule. Watch now uses energy at every hour. Settlers seek normal rest below 30 energy and can resume available work at 100, including construction and farming before dawn. Urgent food, water, bathroom or predator needs can interrupt sleep. Medical rest and regular settlement schedules remain separate. When checking night idleness, compare the end of rest with the next available job in the Watch log. The first room is a barracks. Covered Watch beds grant 80 comfort with three or more ordinary beds, 90 with two and 100 with one. Medical rest keeps its own rules. Workers move unoccupied beds indoors before other furnishings, keeping the original owner. Later bedrooms expand with population. The clinic and storeroom can each receive multiple pieces of furniture when space permits.

The three-tile camp stockpile separates wood and stone, tools and meals, and other materials. Grain haulers try reachable chests with available space before using camp overflow. Seed extraction, baking preparation, recruitment and animal feed use the combined grain supply. Watch records chest grain, camp grain and the number of stockpile tiles. When checking stock flow, compare total grain with chest grain plus camp grain after a harvest and again after milling.

Wild grain, cotton and healwort retain natural terrain. Both scattered Watch grain and the three fixed starter plants use the same wild marker as natural sprouts. A growth timer alone cannot distinguish wild plants from planted crops. Growing zones and deliberately prepared plots display tilled soil. If isolated brown squares reappear, check the running executable against the last packaged build before changing the soil selector.

Raw grain is planting stock, milling input and animal feed. Pawns cannot eat it, even during emergencies. The camp saves seed grain and aims for two prepared portions per resident. Milling consumes two grain per flour. Baking consumes one flour and a stick for two bread at a stove or burning fire. Unclaimed portions come first. Workers above 14 hunger can cook or wait for an active cook before eating raw meat.

Watch reserves one lot through successive construction batches. A 7×3 barracks fits six beds along the rear wall with a central aisle and clear front row. Smaller footprints are used where space is tight. Gables, hips, windows and finishes vary by building. Centered doors face cross streets. Check bed positions against the outer walls and paving against the actual doorway when changing room sizes. After the barracks come a kitchen, workshop, storeroom, clinic and a 5x6 chapel before private cottages when space permits. Watch uses the Chapel room goal, never converts existing cottages, and reserves two rows of paired pews around a clear aisle. Move eligible outdoor benches first, then craft up to one bench per three residents (minimum two, maximum four), an altar and two lamps. No outdoor bench fallback. Check both door orientations, relocation and full seating before changing the layout. Downtime allows a 24-tile trip to chapel seats. Each cottage takes one bed. The barracks retires one slot every other cottage until one remains. A spare bed no longer generates a resident. Travelers walk onto the map and request permission to join. Headless Watch simulates that choice using supplies and housing, with a food-only exception for the fourth worker. Exclude occupied, medical, prison and relocating beds from spare capacity. Settlers move existing furnishings using normal relocation jobs. They pay eight stones and two sticks to build a kitchen stove. No fixed house or population ceiling applies. Food, workers, terrain and material supply can still stall growth.

Workers can lay plank paths, stock spare tools, repair worn tools with parts, train with real equipment, socialize, sit and tame deer with carried grain. The herd grazes automatically. Hunters target wild deer. When a tree falls for camp stock it also drops branches and leaves. A reachable rock can supply four stones. The settlement expands seating, lighting and storage as population grows.

## Roof effects

Check coverage at the bed or production station. Per-tile roof openings matter. An overhead floor also counts. Covered work and rest retain normal speed. Uncovered production runs at 95% in dry weather and 75% in precipitation. Outdoor rest runs at 90% and 75% respectively. Sleeping in a bed sets comfort to 95 under cover, 75 outdoors or 50 outdoors while wet. Gathering and travel are unaffected by this rule.

## Medical care and exposure

When hunger reaches zero, food exhaustion gradually lowers productive work by up to 15% over 180 simulation seconds. Empty water adds up to 25% over 90 seconds. Each penalty clears independently over 30 seconds with that need replenished. The Health panel shows the combined loss. The timers survive a reload. Settlement travel and arena matches keep their existing need rules.

Rescue-enabled helpers can interrupt ordinary work to carry a critical patient even with Doctor disabled. Among critical cases, higher blood loss or infection ranks first. Doctors can deliver fruit and eggs under the same meal rules as other villagers. A repeated surgery preparation while adequate anesthesia remains costs no extra kit. The doctor checks the bed again before operating and clears anesthesia after completion.

Watch and live settlements advance wounds, illness, beds, fires and weather effects on the colony clock. Watch has seeded rain fronts after the first day. A roofless Room has roof value 3 and provides no rain protection. Hearth fuel burns down in simulation time. Wet fires stop providing heat and cooking. Steam and a short synthesized hiss play on the transition to wet and extinguished. Warmth dries people and worn garments. When a garment leaves its slot the portable state stores moisture in 2% steps above two durability bits.

Comfort scales productive work from 80% through 100% at half comfort to 110% at full comfort. Walking uses its own modifiers. Default meals favor nearby cooked food and allow raw fallback. Strict cooked meals can allow emergency raw food below 10 hunger. Watch turns one stored meat into one physical cooked portion at a burning fire.

Healwort grows in the wild and in growing zones. Watch gathers two leaves, replants and tends its patch, and keeps a target of one prepared dose per resident plus two. Two leaves make one herbal medicine. Two medicines and a cloth make medical supplies at a table. A hospital bed costs six planks, three cloth and two sticks. Hospital beds stay outside normal housing counts. Use [[Interface guide]] for patient controls.

Doctors reserve a patient through their active job, fetch supplies and check the target again at completion. A rescue moves an immobile patient to a medical or ordinary bed. A caregiver can bring food and water. Work and Health share the saved Doctor rank. High checks for routine visits during ordinary work. Normal and Low check during work selection. Enabled doctors can interrupt ordinary work or sleep for emergencies. Rescue remains a separate permission. Doctors start with the fastest bleeding wound and follow the same steps as manual care. They recover arrows, stitch deep wounds, spend one bandage per dressing and add one stick for a fracture. One cloth crafts two bandages. A medicine dose treats illness separately and has a 20-second cooldown. Food and water visits start below 35. Filling a vessel keeps the patient reserved for delivery.

**Bedside regression** A single treatment used to flag every wound as dressed without charging bandages. Check the occupied bed and patient menus, an interrupted trip, duplicate claims and a stale order after dressing. The selected worker must spend one bandage only on successful dressing. Hauling must leave the patient and caregiver in place. Injury, infection checks, local and systemic infection, wet illness, immunity, scars, lost parts and implants persist on the actor. An approved operation needs a bed, medical skill 8, a knife, medical supplies and any requested replacement. Preparation consumes the kit. Completion consumes the physical replacement. Cancelling does not reimburse administered anesthesia. Watch uses conservative care.

**Regression** A distant deer carcass drew settlers about 90 tiles from camp into bear attacks. The butcher now checks the same 28-tile radius as hunting and avoids bears and wolves near the destination. Arrivals are counted over the lifetime of the colony. Death cannot reissue a room invitation and duplicate the previous resident's name and spawn key. Check the living count, individual pawn snapshots and unique arrivals separately.

## Watch sanitation, bedding, hunting and clothing

Outhouse odor reduces comfort by up to 0.4 points per second and lowers bed comfort by up to 15 points. Both penalties taper to zero at four tiles, including height. Only the nearest finished outhouse contributes. Hover an affected room tile to see the warning. Watch leaves at least four tiles between outhouses and houses, including future housing lots. See privy_smell_fades_without_stacking_and_follows_relocation and stockpile_leaves_the_street_open_and_privies_keep_their_distance.

Use Relocate on finished freestanding items including outhouses. An outhouse needs open ground with a dry approach. Wait until its user leaves before moving it. Building parts, creatures, crops and terrain stay outside the hauling tool.

The camp plans one native outhouse per four living settlers. Each requires six planks, two sticks and a hammer. The normal entrance, privacy, bladder and hygiene rules apply. The camp expands sleeping places with population and assigns free beds through the existing resident and owner IDs. New beds can go indoors. Moving an outdoor bed preserves its owner. Multi-floor rooms keep the role of their ground-floor room and count for Watch only when connected by a fitted stair or ladder. Watch reuses an available outdoor bed before planning another bed; a queued relocation reserves its destination and pauses new bedding until the move completes. Shared bunk capacity scales with reachable sleeping floors, and each private home can receive one bed per reachable floor.

Watch starts with wild deer near the western woods. Up to two more can migrate in each elapsed day when fewer than five wild deer are nearby. Hunters carry spears and must be within two tiles when striking. The kill creates a deer carcass through the usual death system. A worker with a knife can process any available deer carcass. The actual remaining meat, hide, bones and fat travel in inventory. Overflow stays on the ground. Watch settlers prefer prepared portions.

The tailor uses a table and needle to sew a linen shirt, leather vest or chest armor according to available materials, then leg armor. Finished pieces enter the pile, are collected separately and use the normal worn torso and leg slots with full initial condition. Fully dressed in Watch reports means both of these slots are filled. Boots and helmets are outside this target.

The 50-day seed 731 record in LocalAppData/Hearth/Watch Runs/Livelihood 731 confirms eight unique assigned beds, sixteen equipped pieces and 655 delivered meat portions. When comparing kills and butcher jobs, include carcasses already present for other reasons. These events can have different totals.

## Night work and torches

Planted and wall-mounted torches provide nine tiles of shared sight, half the villager radius. Loose inventory items provide none. Rain puts out exposed torches, including hand and backpack torches. A finished roof or overhead floor protects the flame. Building plans and unfinished upper floors leave beds, workstations and torches exposed. Each wall face uses the tile occupied by the torch handle. Pure snow leaves it lit. Torches automatically relight when sheltered or when rain clears. Workers skip outdoor torch crafting and placement for automatic lighting while exposed. Nearby lamps and burning hearths can still light work.

When gameplay verification is requested, leave a planted torch behind, trigger rain and check that its circle dims to remembered terrain. Compare both faces of a roofed wall and move a torch carrier under cover. Check that dry weather restores light and removing the torch removes its sight.

Between 18:00 and 06:00, workers seek a torch or fetch one stick and one animal fat or cloth from accessible supplies. Lighting is an automatic part of the work trip. Workers prefer a compatible free backpack loop, then the hand. When a tool needs the hand, a worker without a usable loop can plant the torch at the job. Nearby torches, lamps, lanterns and burning hearths support normal work within four metres on the same side of a wall. Unlit work proceeds at 25% speed. Rest, care and direct control are exempt.

Select a villager carrying a torch and right-click dry ground or a built wall. Choose ground placement or a wall face. The worker walks to the chosen side and checks support and inventory again before placing it. Placed lights are pass-through pickups, excluded from automatic hauling. Recover them through Nearby. Removing the wall leaves a loose torch. No extra recipe or separate item is required.

## Work tools and Watch supplies

The nine single-item hand tools use saved IDs 77 through 85. The carpenter's hammer, pickaxe, stone hoe, digging stick, shovel, sickle, hand saw, sewing needle and woven basket share the portable equipment path, Gear filter, pickup keys, painted additions atlas, weight templates and held or dropped models. The old reserved Hoe ID stays reserved.

An axe fells trees. An axe or hand saw splits a log into four planks and two sticks. A hammer is required for blueprint construction. A pickaxe enables mining and tunneling. A hoe or slower digging stick tills a plot, consuming one seed. Grain yields two wheat seeds. The knife shapes digging sticks and enables butchering at a table. A needle is required for armor recipes. Sickle, shovel and basket speed harvesting, soil cutting and gathering. Hunting accepts a spear, sword, axe or bow with ammunition. A slaughter order requires a knife.

Handmade tools last 25 uses. At a crafting table, use the Reinforce recipe with a pocketed tool, leather and string for 40 uses. Reinforced tools speed matching villager jobs by 20 percent. The high bit of the wear byte marks reinforcement. The lower seven bits count uses. Validate each tool with the shared condition check when moving between pockets, hand, gear storage and saves. The final use removes one item. Recipe work uses a staged inventory so failed output placement leaves the tool and materials intact.

Watch begins with finite loose stone, sticks, leaves, wild grain and trees. New Watch camps place the stockpile from (1, 1) through (3, 1). Paving follows the north–south street at x=0 through the central crossing, including the junction tile. Furniture avoids the street and receiving area. Upper floors do not add lots or street entrances. Gatherers return ingredients to the corresponding tile. Three leaves make one string. The firepit uses the usual five stones and two sticks. Watch bedding uses eight leaves, four sticks and one string per sleeping place and reuses the Bed object. Two plots per resident plus two reserve plots need seeds, with planting paused once shared grain reaches nine per living settler. Wild grain harvest removes the wild plant. Each Watch floor and wall needs two delivered planks before a builder can start. Cancellation leaves paid materials on site. Regular settlements retain their existing construction stock accounting.

When the barracks and private homes have no open sleeping place, Watch can extend a sleeping room one storey upward. Builders gather 24 planks and six sticks and use a hammer; completion creates a separate room on the same home group and a level-aware ladder with reachable landings. Only barracks and private homes can expand, and an outdoor bed gets a relocation attempt before floor work begins. Tall rooms do not trigger this expansion.

Regression checks cover ingredient reachability, equipment transfer, shelf storage, condition on reload, breakage, seed consumption and construction prerequisites. These checks were compiled only. Interactive Nearby, full packs, body loot, hand poses and rendered placement still need a live pass.

## Arena equipment drops

Drag a hand item from Pockets or Nearby to Hand or the portrait. Axe, bow, sword, staff, fishing rod and bandages use the same eligibility rule for highlighting and release. From an open bag, hover the Pockets tab to reveal equipment while dragging.

## Arena body armor

Drag armor from Nearby or a bag to its matching slot or the character portrait. The preview and transfer use the same armor swap. Empty equipment slots need no pocket space. Replaced armor returns to the source bag cell or, for body loot, goes to pockets. If it cannot fit, the transfer leaves both sides unchanged. Dragging to an empty pocket keeps the piece unequipped and selects that pocket.

The Nearby release handler previously handled bag slots but skipped armor. Keep the preview and release paths aligned. The opt-in regression in loot_one_craft_equip_and_reload_two_bodies covers a refused drop, boots in a specific pocket after reload, and a direct helmet swap.

## Character sheet

In town, **Tab** opens the selected resident. Use the header to switch between Inventory, Health and Wants & Needs. Drag the name to move the sheet. Gold marks selected slots, shortcuts and actions. Counts appear at bottom right on stacks. Nearby names stay visible and hover reveals source details. Worn gear and bags share a column beside the portrait. Select **Craft book** for the recipe list. See [[Villager and item panels]] and [[Crafting and recipes]].
[[Controls]] Ãƒâ€šÃ‚Â· [[Source map]]

## Returning a catch

While holding up a catch, left-click to keep it or right-click to throw it back. Only keeping adds it to inventory. Right-click a whole caught fish in pockets or an open bag and select **Release into water**. Stand within three tiles of suitable water with room for the adult. Eels need deep water. A failed release leaves the item intact. Fish resume growing from the saved length, weight and age at release. Dropping a catch still allows cutting it for meat. See [[Terrain and water]].

**Yard save retry** | A failed pending-file write or rename must keep the last committed snapshot. Retry after one second while inventory differs. Regression test failed_save_retries_unchanged_inventory_after_backoff forces a write error and verifies the same inventory reaches disk after recovery.

Fresh villages start with two villagers. Existing towns retain their population. Add one through NPC ÃƒÂ¢Ã¢â‚¬Â Ã¢â‚¬â„¢ Villager. Select the person and use Control or K. Movement follows the camera. E interacts at doors and vertical links. Returning to the editor keeps the landing position. Autonomous work resumes unless Stay here is on.

## NPC species

Settlers use the species registry in [town_species.rs](../game/src/entities/player/species.rs). Each species has a stable save identity, placement key, body model and shared capabilities. Humanoids inherit armor, hand items and horse riding. A species can change these defaults or use a different armor fit and sight multiplier. To add a settler, register its model, verify the body part names, and test placement, save and reload, inventory portrait, equipped gear, and permitted movement. Add a separate capability for a new movement type when its gameplay path is ready.

Goblin settlers use the existing Goblin warrior body in the town and Items portrait. They wear their built-in outfit and use fitted shared armor. A helmet hides the hood. Staff visibility follows the active hand item. Goblins inherit horse riding and have a 1.15 sight multiplier. Saves with the older goblin flag still resolve to this species.

## Berries

Pick ripe red berries, blueberries or blackberries from a bush in character mode. Each variety stacks separately in pockets, bags and storage. Eat one from the item menu to restore 18 hunger when fresh. Any variety can supply one ration through the recipe book.

## Dragging and storage

Open cargo pins that cart first in Nearby. Drag directly between nearby containers or from loose loot onto a cart. Scroll while dragging. See [[Storage]] for capacity and box upgrades.

Drag either inventory header to reposition the sheet. Shift-click equips weapons, armor and wearable bags from Pockets or stows them from Equipped, Back, Waist and Hand. Click Pack or Waist beside the portrait to open it alongside Pockets. Drop items on either worn bag for quick storage. Shift-click to stow the loaded bag or drag it to an empty pocket or the world. Nearby lists the dropped bag and its contents separately. Taking the bag recovers whatever remains inside. While a container is open, Shift-click moves a whole stack or piece of gear to the opposite pane. Shift-drag moves one. Outside that view, other pocket stacks retain Shift-click storage. In character mode on foot, drag a carried item out of the sheet to hide it, then move the cursor to a screen edge to pan. Release over a land tile or table to place it. A distant drop starts a walk to within three tiles. Items stay in their source slot until arrival. Right-click or manual movement cancels. See [[Villager and item panels]].

A green outline while dragging selects storage. Release to walk over and deposit the item. A gold outline selects a loose drop. Only intermediate waypoints allow a corner cut. The last step continues until the live range and access checks pass.

## Ground labels

Hold Alt in settlement view or direct control with panels closed. Alt-click keeps names visible during selection until Alt is released. Gold names mark loose drops, salvage and river finds across the viewport, including items beyond pickup reach. Green names appear automatically above visible villagers and creatures, including hares, livestock, fish and frogs. Villagers use personal names. Creatures use their species. Only props such as carts and troughs need the cursor. Reachable room openings, beds and climbing links also use the current interaction. The controlled character is excluded. Labels do not change pickup rules or reveal container contents.

## Town archery
Equip a bow with 2 in the starter layout or use Items. Hold left mouse or J, aim with the cursor, then release. Full draw takes 0.52 seconds and sends the arrow to the visible surface under the crosshair. Partial draw falls short. Each shot uses the arena flight sweep and sticks at first mesh contact with scenery or terrain. The saved entry point, direction and penetration restore the single shaft. Use E nearby to collect it. Legacy single arrows without impact data lie loose. Villagers have 100 HP and individual body-part health. Hares have 45 HP. A full draw deals 33 points to an unprotected target. Armor deflects incoming arrows until the relevant slot breaks. Lodged arrows follow the struck body part. Wounds cause blood loss, arm damage weakens draw and leg damage slows direct control. Torso, head or total HP reaching zero, or blood reaching zero, kills the target.

## Wounds and field care

Press **H** with a villager selected or controlled. Hold **F** to treat yourself. Hold **V** to help the closest villager or animal needing treatment within two metres and a clear path. Watch the patient name and blood percentage. Walk with WASD while bandaging. Stand still to pull arrows, stitch or fit a splint. Movement interrupts those steps without spending supplies. Release the treatment key to interrupt. The caregiver supplies the bandage. For manual self care, click a lodged shaft on the portrait and drag a bandage onto the damaged limb once per remaining step.

| Injury | Cause | Recovery |
| --- | --- | --- |
| Fracture | Heavy limb impact or hard landing | Stand still for 2 seconds with one stick and one bandage. Heals in 30 seconds once splinted. |
| Bruise | Blunt impact | No bleeding. Heals in 20 seconds. |
| Cut | Light blade hit | 70% chance to clot after 10 seconds. Bandage any time, especially if bleeding persists. |
| Laceration | Moderate slash | Needs a bandage. |
| Bite | Zombie or attacking wildlife | Needs a bandage. |
| Puncture | Lower power arrow | Remove any lodged shaft, then dress. |
| Deep wound | Heavy blade or arrow hit | Remove any lodged shaft, stitch, then dress. |

A fracture can accompany an open wound. Treat bleeding first. Hold F or V again or keep holding to fit a splint. A broken arm weakens attacks and a broken leg slows walking. The splint reduces those penalties during recovery. A fracture alone causes no blood loss. The caregiver uses carried supplies, including packed items. A fitted splint is a treatment, not a separate inventory stack.

Extraction takes 0.65 seconds and needs room for the arrow. Stitching takes 3 seconds and reduces the rate by 70%. This action needs no separate tool. Dressing takes 1.2 seconds and consumes one bandage on completion. That wound stops bleeding and heals after 14 seconds. Other wounds continue to bleed. Once loss stops, blood recovers by 0.5 percentage points per second. Each creature starts with 100% blood. At zero it dies. See [[Arena injuries and treatment]] for rates.

[Town health](../game/src/colony/health.rs) saves wound type, treatment, healing time and blood. Legacy arrow wounds load as punctures. Herd animals (horse, deer, turkey and chicken) track low impacts as leg fractures alongside their whole-body wounds. Splint state affects mobility. Their models do not show a separate limb attachment. Their arrows remain world pickups. Hares and other actor models use their existing hit regions. Fish caught as resources have no combat target. Healing never revives a dead animal.

## Injury decisions

Autonomous villagers keep working through bruises and light cuts. A cut takes priority if still open at 10 seconds, blood falls below 65% or combined cut loss reaches 0.5 percentage points per second. Other open injuries and fractures take priority immediately. Villagers pause jobs, show **Treating wound**, and use the most urgent treatment they can perform with their gear. They resume normal tasks if they cannot treat themselves. Taking control interrupts automatic care. See [triage](../game/src/colony/triage.rs).

The cut outcome is saved once per injury. Loading never rerolls it. A failed cut keeps bleeding until dressed. Living animals use the same urgency thresholds to decide when to rest. See [[Animals]].

## Simulation
Open [[Villager routines]] for the nine needs, individual priorities and field brush. L opens [[Storage]]. [[Animals]] covers troughs, hunting, riding and carts. [town_colony.rs](../game/src/colony/mod.rs) stores persistent ratings and reconstructs current work after loading.

## Inventory
[town_pack.rs](../game/src/colony/pack.rs) connects individual inventories to the same item and portrait UI as the arena. Each villager owns their own data. In Build, use Items to access equipment. Tab no longer opens inventory. Colony is the separate needs and work panel. Stored wood, grain and meat belong to the colony. Personal planks can be transferred to stock as wood.

Armor mask bits 0ÃƒÂ¢Ã¢â€šÂ¬Ã¢â‚¬Å“4 mean helmet, chest, legs, boots and gloves. Item IDs used in hand are axe 0, bow 1, empty 3, bandage 4 and town sword 11. Arrows are a separate stack. Use [items.rs](../game/src/editor/build/items.rs) for stable saved IDs, stack policy, inspect text and actions. Follow the gameplay item checklist in AGENTS.md. Check [inventory.rs](../game/src/items/inventory/mod.rs) for quantity handling. Keep native bag and colony storage ownership separate.

Do not assume the town runs arena combat. [[Design backlog]] covers the long-term goal.

In direct control, Tab shows carried logs, planks and sticks as ordinary stackable backpack items. Drag them to move or drop a stack, or select one and use Drop 1. Old counts move into free slots on load and retry when space opens. Click a Nearby loot row to put one item straight into the backpack. Shift-click takes the whole stack within 2.25 units. E still takes one aimed piece. P splits a carried log. An axe strike on a dropped stack splits one log into four planks and two sticks. Remaining logs stay in the stack, including across saves. See [[Animals]].


## Nearby and crafting

Pockets stay on the left. The selected bag replaces the portrait on the right. Back restores the portrait. Health and bag views keep the 894 Ãƒâ€” 520 sheet in place. The two panels expand across Nearby as the portrait or container zooms in over one sixth of a second. Nearby shows container icons with a branch to each draggable stack. Hover a row for details. Drop onto the container to store an item. Empty containers keep their drop target. Tree indentation preserves the original loot slots and scrolling order.

Inventory, hotbar, Nearby, equipment, recipe and colony item slots share [[Inventory PNG catalog]]. The ten-column inventory.png uses 160 px tiles in saved ID order 0Ã¢â‚¬â€œ58, including Cotton and String. Pockets also occupy spare tile 59. Keep the atlas handle and rectangle paired. Test painted_items_have_unique_padded_tiles and all_portable_items_share_inventory_and_recipe_art after changes.
See [[Villager and item panels]] for controls. Town checks the 2.25-unit radius, elevation and wall edges when discovering and transferring loot. Ground, fragments and body slots are re-read before the transfer. The Town filter and action popup live in Session. Use snapshot validation for immediate input. Delayed actions will need durable source IDs before they can be queued.

Weave 3 string into cloth by hand or use 2 string at a Spinner. String comes from leaves or spun cotton. Raw hides go only to a tanning rack. All five armor pieces and the backpack require finished leather. At a table or crafting bench, use a sewing needle to make a Leather vest (95) from 2 leather and 1 string or a Linen shirt (96) from 2 cloth and 1 string. Both use the chest slot and start with 3 durability. Torso and arm damage reduction is 7% for linen, 14% for the vest and 28% for chest armor.

Horses start without saddles, including horses in older saves. Build a Tanning Rack under Production for 2 planks and 4 sticks. Butcher a deer and choose **Tan hide into leather** at the rack. One hide dries unattended for 120 simulation seconds and drops one Leather (71) at the rack. The overhead bar tracks progress through speed changes and reloads. Draw the frame, gold fill and remaining track in separate spans to prevent a black bar from overlapping lines at equal depth. Halfway through drying, 30 of 60 inner pixels should be gold. Each rack holds one hide. Watch camps can build their first rack after shelter when hides are available. Crafting workers fetch loose hides automatically. Queue orders to draw from storage. Keep targets count hides already drying and finished leather at racks. In the arena press E at the rack. In settlement select the rack to queue Make or Keep orders for Crafting workers. Turn one Leather into one Horse saddle (72) by hand. Personal crafting accepts Nearby materials. Other hide sources work too. Both items take one slot each. Approach a grown horse, choose Equip saddle with E, then Mount horse. Scroll to Remove saddle after dismounting. The saddle stays on that horse across saves, stays fitted if inventory is full, and drops if the horse dies. Cart benches still work without saddles.

Whole game uses portable IDs 28 and 35Ã¢â‚¬â€œ43. Each occupies one slot, cannot stack or equip, and keeps the remaining yield, cut progress and approximate age. Ground decay pauses in storage. E and Nearby collect whole carcasses. Automatic pickup tries a worn backpack when pockets are full. Large game can be butchered in place. Dry hides on a tanning rack. Use the item menu to make a torch from fat and a stick, fletch three arrows from feathers and a stick, or turn a turtle shell into a water cup. See [[Animals]].

Bones use portable ID 16, a saved quantity and a backpack slot. The existing fragments.glb supplies the world mesh and atlas icon. Legacy supply bones move to available space. Grain (17), meat (18) and apples (19) use saved backpack stacks. Existing food counters migrate as room opens. Unassigned cargo stays available for autonomous hauling. The grain and meat models come from groundItems.glb. Apple art lives in game/assets/models/forage/apple/apple.sculta and apple.glb, with an editable Workshop copy in Parts/apple. L still manages settlement logistics.

Run the town_pack two-body reload, old bone migration and full-pack tests, town_harvest deer/fragments test, town_player door test and items catalog validation after changing this flow.

## River pickups

Point at river wood or a rock cluster and tap E within 2.25 units from shore or while swimming. Nearby also lists River entries in Ground. Each find yields one Log, Stick or Rock. Collected cells stay cleared across reloads. Existing logs still split with P. Rock uses portable ID 20, the Rock atlas icon and rocks.glb. It stacks in the backpack, can be dropped or looted from bodies and has no equipment slot or dedicated stockpile category.

Drag a rock onto a stick or choose Craft 3 arrows on a rock. B prefers the existing bone recipe and falls back to a rock. Both use one stick. The river tests cover E through the player controller, blocked transfers, duplicate claims, saved quantities, death loot, split stacks, recovery and crafting. Check the rendered HUD and river appearance in a live session.


### Ingredients near the villager
B spends carried materials. Shift+B tries the pack first, then the ground in All or Ground. Filter to a single body or piece of furniture with the bracket keys to allow that source instead. A failed combination leaves the supplied items in place. A searched villager stays in the world until normal decay. The empty body drops out of Nearby immediately.


## Carry weight and backpacks

Back and Waist beside the portrait show equipped bag icons. A stowed bag occupies a Pockets cell and adds the full weight of its contents. The save retains one payload per type in pack or waist. The corresponding pocket item marks it as stowed. Only worn bags appear on the character and accept direct deposits. Removing a bag leaves its contents intact, including condition and jewelry box positions. When Pockets is full the bag stays equipped. See the wearable_bags and town_bag_button tests.

[carry.rs](../game/src/editor/build/carry.rs) defines mass, speed and backpack transactions. Backpack ID 21 uses the Herbalist Satchel from Workshop, exported from game/assets/models/equipment/backpack/backpack.sculta. Town villagers have a backpack (1 kg, 18 kg capacity) and waist pack (0.35 kg, 5 kg capacity). Town Pockets normally hold 16 kg including hotbar and Hand once. Stowing a wearable bag can exceed that limit. Speed uses the stronger slowdown from pocket weight over 16 kg or total weight over 24 kg, with a 35% minimum. Worn gear is excluded from Pockets and still affects total carry. New town outfits put spare armor in the backpack, leaving the 6.6 kg starter kit in Pockets with 9.4 kg free. A 7 kg log fits with 2.4 kg left. The 24 kg slowdown threshold is unchanged. Existing saves keep their gear even above the limit. Remove weight before adding more. Legacy stock transfers only the quantity that fits. Bag storage grows by weight. Old eight-cell arrays load in place, including gaps. With Pockets selected, ordinary Nearby pickups that cannot fit try the worn backpack and then the waist pack. Explicit bag targets stay strict. Missing bag fields on an older save get empty bags. On the first load of a legacy living villager with both bags present and empty, supplies from slots 6 through 20 move as whole stacks into compatible bags if they fit. The hotbar, favorite types and equipped items stay in place. The saved organized flag prevents repeating the sort. An explicit null remains empty after removal. Worn bags count only their own weight. Other storage and loose bags retain the full load. Over 24 kg, movement scales down to a minimum of 35%. A bag can contain another loaded bag one layer deep. Its entire mass counts against the outer limit. A jewelry box holds three identical amber rings and can travel inside a bag. No second weight reduction applies.

Double-click a backpack or waist pack in Pockets to inspect it without equipping it. Double-click one stored in another bag to show the outer cargo and its loops on the left and the inner model, loops and cargo on the right. Both panels use the actual saved contents. The Open badge marks the fixed parent cell. Drag to a specific cell, Shift-click to send the stack across or Shift-drag for one. Scroll the panels independently. Back returns to the page containing the inner bag, then to the character. A nested transfer checks both weight limits and cannot create another level of nesting. See double_click_nested_bag_moves_between_panes_and_returns_to_page and inner_bag_limit_sockets_and_ancestor_mass_survive_reload.

Scout (29) weighs 0.45 kg and holds 7 kg with one water loop. Trail (30) weighs 0.85 kg and holds 12 kg with light and flex loops. Ranger (31) weighs 1.4 kg and holds 18 kg with light, water, roll and flex loops. Porter (32) weighs 2.2 kg and holds 25 kg with two more loops for cloth and an apple. The original pack keeps its two flex loops. Cells 720 through 725 hold one attachment apiece and count toward capacity. Water accepts a cup or canteen. Flex accepts either vessel, a torch, cloth, rock or apple. The waist pack has separate art and no loops.

Right-click cloth for Waist, Scout (+1 stick) or Trail (+2 sticks). Right-click a stick for Ranger (+1 cloth) or Porter (+2 cloth). Right-click a bone with cloth for a bedroll (33, 1.2 kg) or a rock with cloth for a canteen (34, 0.3 kg empty, 300 ml). Find the result in Nearby. Take and equip places the previous worn pack at your feet with contents intact. A pocketed pack still reserves its equipment type. Move it to storage or re-equip it before swapping. New saves record the model and cargo. Existing arrays still load.

The portrait and the villager share the strap transforms. In town, viewer::show_pack runs after viewer::show. The portrait camera uses layer 18 alone for an open container and layer 17 for the character after Back. See town_container_camera_excludes_character_and_restores_it_on_back. Right-click a stick and choose Make torch with one cloth carried. A packed stick yields a torch in the same bag. Attach a torch to light the area at night. Torch is portable ID 27. See torch_recipe_straps_and_loaded_pack_roundtrip. Manual visual verification of the mounted light and individual torch death recovery are pending.

The open bag is independent of the Nearby filter. Container grid cells use the actual slot indices, including gaps. The same pack travels with ground loot, bodies and storage. Body contents can also be taken individually. The main grid, armor, hand and worn bags contribute to carried weight. See [[Villager and item panels]] for bulk controls. Bulk processes one stack every 0.32 seconds and rechecks reach and source before each move. Favorites are per villager and item type. See [[Storage]] for carts and tabletop placement.

## Item condition and starting loot

The saved condition byte means armor durability, cup portions of 100 ml, rings inside a box, or food quality according to the catalog ID. Apples, meat and rations age at noon and midnight. Aging food provides 75% of normal hunger recovery, stale food 40%. A heated fresh ration gives 125% and cools at the next hour. Grain is shelf stable. Packing a ration preserves age. Mixed personal meat and apple stacks keep the older condition, while worn bags stack only identical conditions. Check the item menu for state and available actions.

At initial creation, villagers receive a full cup and cloth plus sticks for woodcutters, apples for growers or bones for hunters. Generated permanent storage receives supplies by room type. Bedroom chests have a jewelry box and ring. Market crates hold apples and cloth. Kitchen and bakery counters have a cup and ration. Workshop counters have repair supplies. Tower and keep chests have gear and ammunition. Loading, reopening and moving an existing villager do not replenish supplies.

### Whole fish

Hover over a freshly caught fish in pockets or a bag to see length, weight, age and expected meat. The catch keeps these measurements when moved, saved, reloaded or dropped. The measured mass counts toward carrying limits. If a trophy cannot fit in a bag, landing it can overload a free pocket and slow travel. Ordinary transfers still check capacity.

Drop the fish ashore and use an axe. Each 2.5 kg or part thereof gives one meat, with a minimum of one. A 20.46 kg koi yields nine meat. A dropped fish still spoils on the normal carcass timer. Fish from older saves without measurements keep the old species-based yield.

### Autonomous fishing

During the day, free villagers with a fishing rod and bait can follow a dry route to a bank by a visible fish. Existing needs, hauling and work orders get first priority. A cast spends one bait after checking that the fish can fit in the villager's gear. The villager stops to cast and reel, then keeps the whole fish. The same fish cannot be caught twice. Movement, taking control, combat, treatment, leaving range or losing the fish can interrupt the trip. A catch and inventory changes persist. Trips start afresh after loading.


At two days, a decaying villager leaves remaining belongings at the body location. Worn bags drop intact. Each body item can instead be taken separately before decay. The inventory action code stages changes before writing to the map, so insufficient output space or missing ingredients leave both sources untouched.

### River eels

Roomy, continuous water supports non-blocking eels independently of fish schools. They alternate Slow glide and Steady swim. Nearby movement or a splash triggers Burst and coast. Catch with E for one Whole fish. The existing land processing recipe applies. The catch persists at habitat slot 7 across reloads. Placing decorative scenery does not create a catchable swimmer.

## Reusable capabilities

Keep saved keys and Workshop field parents stable. The primary browsing path in game/definitions/capabilities.py supplies roles through INHERIT. Add shared roles in ROLES and attach them in EXTRA when unrelated objects share a behavior. LOCAL is reserved for individual actions. Bench gets Seat from Seating and adds Storage. The separate field parent supplies capacity. Model variants organize related appearances. A placed sword model cannot inherit the pickup's melee permission. Native handlers still enforce item IDs, range, state, ownership and rig requirements.

When changing profiles or registering assets, run python game/definitions/capabilities.py to update game/src/content/workshop/capability_catalog.json. Sync the reference catalog, then rebuild the text tree from Source with python ../.archify/assets/text_tree.py . and run the Build suite. The generator checks profile consistency and resolves native source references. Check the saved keys, pack sockets, menu navigation and cosmetic exclusions in the regressions. See [[Controls]].

### Inventory regression

Adding sticks to the default Yard player also changed Town inventory fixtures. Seed sticks only at Yard startup and on legacy snapshot migration. Check legacy_yard_save_gets_sticks_and_consumption_survives_reload, wood_moves_merges_drops_and_splits_without_loss and dropped_armor_cannot_be_toggled_back_on.

[[H-pickup-string-c8490216|String]] uses the shared roll mesh for drops and Library previews. Inventory tile 58 shows only the word String. Cotton at 57 still uses its model preview.

## Stockpile corpses and Bone Dust

Stockpile totals, hover locations and stored rows use town_harvest::ground_stacks. Dropped animals become physical carcasses on the next tick. Count their remaining loot once across that transition. Corpses and skeletons appear as read-only world rows. In direct control, choose **Break down into 3 bones** on a body or skeleton. Body removal also spills belongings. Use an axe or Butcher Table for animal carcasses, including one bone per chicken or turkey.

Queue Bone Dust at a Grain Grinder or use the craft book with a nearby grinder. One bone produces one stackable Bone Dust (ID 59). One dust and one animal fat make eight bait by hand. The saved second grinder row shares the station selection flag with the oven. Existing queues default to flour. The painted icon is in custom/pickup-bone-dust.png. World drops reuse the smaller flour sack. Regression sources cover carcass conversion through milling and body spill without duplicate skeletons. Gameplay and visual checks remain opt-in.

### Forest pickups
Select a loose item for its quantity and use. Select a villager and right-click a nesting tree to collect an egg or take an empty nest. In direct control use E near the trunk. An egg restores 12 hunger. Salvage an empty nest for two sticks or twist three leaves into one string. All three items stack and save in equipment.

### Seeds

Right-click grain, cotton, berries, blueberries, blackberries or apples in Items and choose **Extract seeds**. One portion makes two seeds. A full pack keeps the source intact. Gather acorns and pinecones outdoors. Use the Seeds storage filter to accept or reject seeds independently from Supplies. Each seed has a distinct saved stack and matches its own crop in a grow zone.

### World item selection
In Select mode click the item or hold Alt and click its label. The shared Target::pickup resolver supplies the catalog ID, stack count and position to the inspection panel. Future portable items inherit the same icon, title and description through the catalog. New world representations should route through that resolver. Animal remains retain their dedicated information panel.

Small pickups could lose clicks to overlapping crop bounds or the tile underneath a displaced label. Center picking and the displayed label rectangle now resolve the drop directly. When other items disappear, track the selected stack through changes in the drop list. Regression coverage lives in every_portable_catalog_item_opens_its_own_panel and small_seed_click_tracks_stack_when_other_items_disappear.

## Stick as a weapon

Drag a stick to Hand or select its hotbar slot. Left-click to swing for 2 base damage against people or wildlife. The whole stack shares a slot and stays available for crafting. Swings consume no sticks. The right-click crafting options remain available.

## Arena field weapons

Knife (73) and spear (74) use standard hand equipment, individual stacks, the crafting book, loot and body storage. The knife can also butcher fallen animals. Spear thrust reach drops near side obstacles. Existing axe (0), bow (1), arrows (5) and sword (11) keep their IDs. Held and dropped field blades use fitted parts from the native sword and axe. Painted sources are hunting-knife.png and spear.png. See [[Arena and training]]. Retrieval, combat and save round trips remain unplayed.

Camp setup jobs visit the stockpile approach, then walk to the chosen site and build there. Placement rechecks the target and builder reach before spending shared supplies.
Bandits use human poses and patrol camp in staggered shifts. At 35 HP or less they withdraw from raids. Select a living bandit for activity, gear, skills, needs and health. Hostile inspection grants no settlement commands.
