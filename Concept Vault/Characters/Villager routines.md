# Villager routines
[[Character guide]] Â· [[Indoor routes and direct control]] Â· [[Storage]] Â· [[Animals]]

A dressed villager and a bare founder on the same tile can share species and transform. The prop cache must include the bare body flag. Check switching from a clothed villager at (0, 0) to a solo founder there and back. Empty inventory alone cannot replace a cached mesh.

## Settlement roster

Up to twelve living villagers appear in a centered portrait strip at the top of active settlement views. Portraits share the current villager meshes, materials, equipped items, cargo and joint poses. The portrait camera uses layer 27 and stays separate from the library thumbnail pass. Click a portrait to select that villager and open the character inspector. The selected portrait gets a gold border. Empty slots remain hidden. The strip is suppressed while the full Build editor is open.

## Player-led settlements

Seed 45040 reached day 7 with 556 grain, 21 floors and two walls. Repeated field work outranked first shelter. Until the first ground-floor room exists, defer automatic farming at two grain per living villager plus four. Keep needs, food preparation, fire and basic bedding ahead of construction. Try the first home before spare medicine and facilities. Check that a stocked founder supplies and builds walls despite available field work, a spare farmer can still work when construction is blocked, and low reserves restore farming priority.

Colony Manager founder situations, Watch and live Autopilot share the camp planner for grain, supplies, shelter and new arrivals. On the first running tick, identify situation saves by solo_start or positive watch_arrivals and choose a stockpile site without painting it. Only completed MarkStockpile and MarkField jobs draw camp zones. Recheck the site on arrival. Native sowing uses the camp hoe and seed supply chain. Check that no zones appear with all founders unavailable, then release one worker and check storage before growing. Keep the Watch interface flag separate so Manager accepts player orders. Seed 50148 had three founders and no field orders or stockpile after 0.238 days. Check for a marked stockpile, growing zone and a planned lot after workers finish marking, including after stopping Autopilot. When one founder must do every job, reserve gathering can delay both farming and building. Tool and seed preparation now precede surplus foraging. Active building sites get supplies before extra wood is gathered. Camp pickups check pocket space and split oversized stacks. If the solo builder spends days collecting logs, check the timber targets. Previously, every loose log took priority over felling a nearby tree. Compare both in the same route search. The focused solo regression entered direct control and toggled Autopilot on an isolated save copy. Seed 29984 reached harvest and completed a room on day 4 after the change. When live pawns wander without planting, check camp initialization and field orders. A direct planner test bypasses the upper-right button. The button now checks a physical press inside its visible bounds and ignores a held press. A simulated press without a Bevy hover event on a copy of solo seed 29248 produced a hammer, hoe, planting and harvest on day 1, the first floor on day 2 and a room on day 5. Wilderness describes wildlife. Never use it to turn on the Watch planner.

Regression trigger was bare founders starting on a wilderness map. Check a solo and a three-person save through the first planning ticks. No zones, tilled rows, blueprints or camp errands should appear. Painting a growing zone must still work. See `new_settlements_preserve_the_chosen_founders`.

## Shortage response

Watch requires two prepared portions for each current resident and two for the next arrival, along with housing and sanitation. Busy kitchens leave other hands free for field work. Below one portion per resident, cooking takes priority over new development after deliveries. An exhausted worker can mill when no ready meal is available, with grain reserved for restarting the crop. Stone collection searches reachable faces together. Repeat the 27-resident checkpoint in [[Verification]] when the order of these jobs changes.

## Settlement orders

For a river rock, stick or log, right-click **Pick up** or force **Gather** to put it in the villagerâ€™s pack. **Haul to stockpile** still requires storage. Villagers prefer banks and bridges within 2.25 units. For deeper orders they wade or swim into reach and return to land. Incidental pickups do not start new swims. When shore pickups work but deeper marks remain, check both pickup and delivery routes from the water. See `forced_river_rock_uses_bank_reach_without_stockpile` and `deep_river_marks_allow_swimming_and_a_dry_delivery`.

Right-click a built floor with a selected villager to walk to that floor tile. Use the Deconstruct tool to mark floors for removal. A floor covering water blocks Drink and Wash for both direct orders and automatic trips, including trips already underway. Wells remain usable. Regression tests cover the floor destination, menu, removal tool and interrupted water trip.

**Order priority.** Newly placed blueprints, station batches, relocation orders and work marks get an immediate assignment pass on the next simulation step. Idle eligible villagers go first. Busy villagers can switch from routine jobs once a route and supplies are available. A selected villagerâ€™s direct order takes precedence over shared assignments. When switching construction sites, release only that builderâ€™s unpaid reservation. Check with two fence plans and enough sticks for one. Progress paid into the old site stays there.

**Work reassignment.** Reassigning a pickup or marked task names the previous worker in the order feedback. After a successful route check, the previous worker releases the task. Stations skip loose stacks with a living pickup worker until release. Mark searches resume after expensive route failures, with independent mining and general work cursors. A worker reserves one unit for each pending tool or medicine pickup. Cooking, station work, personal storage gathering and hauling check these claims. A material blocker can name the worker and give the source coordinates. Workers assigned to different stations account for the other station's current batch when choosing ingredients. Canceling the assignment releases its reservation. Builders reserve only unpaid materials. Haulers reserve the entire stack for the trip. Changing a plan, removing a source or canceling work updates availability immediately. Blocked orders show the holder, source coordinates and free quantity. Check this by assigning the last stove ingredient to a hauler, canceling the haul and starting the stove again.

Harvest delivery uses the harvest list before ordinary stockpile cargo handling, including the final trip for picked fruit. A direct stick-gather order continues from ready bare bushes to loose sticks while retaining its harvest delivery list. Check stockpile quantities and the original items left in the worker's inventory after delivery.


**Direct work is standard for targetable jobs.** Select an undrafted villager, right-click the actual target, then choose the action. For fishing, right-click a visible catch and choose **Fish here**. Right-click an eel and choose **Hunt now** to kill it from the bank. The selected worker needs a rod, bait, daylight and a reachable bank. The command follows the clicked catch. New work uses this same menu and leaves permanent priorities unchanged. See [[Verification#Right-click coverage for new jobs]].

Open **Orders** on the bottom bar. Choose a tool and drag across resources. Chop marks trees, Gather marks bushes, loose items, portable debris including old logs, and river finds reachable from shore, Harvest marks ripe bushes and apple trees, and Haul interrupts current work for every available villager with Haul set to 1, 2 or 3. Each reserves a reachable marked pickup and storage space before switching. Extra stops on these trips must also have a Haul mark. Workers finish cargo in hand, then take another available mark or resume their normal schedules. Off excludes the villager. Blocked or reserved marks do not hold up other work. Cancel clears marks in the rectangle. Right-click or Escape leaves the brush. Loose goods require an accepting stockpile for automatic hauling, even without a designation.

**Fishing** starts at level 1 and normal priority for new and existing villagers. Set Work to 1 to seek fish before ordinary work, 2 for marked fish and idle fishing, 3 for spare time, or Off to stop automatic fishing. A direct **Fish here** command overrides Off for one trip. Each landed catch earns one level up to 20. Higher levels shorten the fight after a bite. Check the level in Bio.

A fisher carrying only part of the kit visits reachable stores or permitted stockpile tiles for missing items. The rod stays with the fisher. Each trip fetches at most one bait, consumed on casting. The worker checks space and a bank route before leaving. If a supply disappears, the pickup fails safely and a painted order stays marked.

Choose **Orders â†’ Fish** and click a visible fish or drag across a school. Turquoise marks follow the fish and survive saving. Eligible villagers prioritize marked catches during daylight, walk to a reachable bank, cast and reel in the fish. Each cast uses one bait and needs a rod and room for the catch. **Cancel** over a marked fish removes its order. Bait already cast stays spent. Without fishing orders, idle villagers can still fish on their own.

Hunt marks eligible prey. Use Animals for Tame and Slaughter. See [[Animals]]. Deconstruct salvages supported freestanding structures and fixtures. Mine turns rock objects into loose stone. Cut plants clears vegetation. Plan marks a site. Clear removes the marker and cancels its blueprint. Forbid and Allow operate on loose goods by tile. See [[Build tools and panels]] for priorities and routines.

For a queued production order, select a villager or their portrait and right-click a Grain Grinder, Firepit, Fireplace or Stove. Choose **Work now** for one batch. **Manage orders** opens that station's queue. Escape dismisses the menu. See [[Crafting and recipes#Kitchen orders]].

Select a living villager or their overhead diamond. Right-click open ground to walk. Right-click a job target to choose an action. A ripe berry bush offers picking or cutting. Picking leaves the bush to regrow. Gathering sticks from a bare bush consumes it and can yield nothing. Apple trees offer picking when ripe and chopping. **Pick up** uses personal inventory, including worn bags. **Haul to stockpile** requires a reachable accepting destination. Forbidden items must be allowed first.

**Pick up** starts with the clicked item, then collects matching loose goods within eight tiles of that first target, nearest reachable first. Each stop takes walking and pickup time. Full pockets and worn bags end the trip. Excess stays on the ground. **Haul to stockpile** and automatic hauling combine matching goods when carrying capacity and reachable storage allow. Gear and other separate items retain their individual state. Follow-ups skip forbidden, reserved and already stored goods. Cancelling stops collection.

**Pick berries** collects nearby ripe red berries, blueberries and blackberries into the villager's inventory as separate varieties. **Pick apples** follows ripe apple trees. **Gather for sticks** also searches nearby bare bushes. Direct crop harvests continue to ready plants of the same crop. Painted fruit and bush orders stay within the marked plants. Farmers keep each pick in pockets and worn bags while working through reachable ripe plants. When finished or full they head straight to accepting storage with the new yield. They keep earlier personal supplies. Seeds and overflow stay beside the plant. If storage is unavailable or the trip is cancelled, carried produce stays in inventory. Watch grain goes to a chest or camp for milling and planting. Older field plots and wild grain use the ten-unit work bag.

Right-click eligible crops, fields, animals, fish, troughs, wells, seats, outhouses, furniture marked for relocation or designated work sites for their available actions. Available jobs depend on the clicked target. A worker still needs a path and any required equipment. See [[Build tools and panels]] for **Build now**. A move leaves a six-second pause before ordinary work resumes. A dashed line follows the actual remaining route. A circled X marks the last waypoint and disappears on arrival. Right-drag pans. Orders assigned to a specific villager are temporary. See [[Storage]] for the persistent zone and cargo rules.


Automatic and right-click work share the direct-control axe swing, bush search and overhead apple reach. Motion starts on arrival and follows the job timer, including pause and fast speed. Chopping uses a visible work axe for the job. Equipping, carrying capacity and inventory remain unchanged. A hauler reaches toward the stack and carries it between both hands until delivery.

## Growing zones

Use **Zones â†’ Growing** on open soil. Choose Freehand or Rectangle. Inspect the zone and choose a crop from its plant buttons. Grain, cotton, red berries, blueberries, blackberries, apple trees, oak and pine each use their own seed. A gray button shows that nobody has those seeds and no stockpile has them. Click an available crop to set the next sowing. Farmers fetch matching seeds from storage or loose supplies and spend one per tile. Seeds put in a bird feeder stay available to birds. Planted crops finish their cycle when a selection changes. Grain and cotton harvests each return two seeds beside the crop. Berry bushes and trees remain in place and mature as individual plants. Switch sowing and harvesting independently. Removing a zone leaves its plants in place.

Worked grain tiles show brown furrows. Green shoots fill out and turn gold as they ripen. Harvest clears the stalks and leaves the furrows visible until the next sowing. Fields are walkable. Grain waiting on a tilled tile stays available to haulers and Nearby with its bundle model hidden.

Use **Add** to extend a selected growing zone. Added soil follows the zone's sowing setting. Villagers harvest ripe grain first, then sow untouched ground before tending or replanting existing rows.

## Drafted villagers

Select a villager and click **Draft**. The villager stops their current job, sets down any stack they were hauling and readies armor and a weapon from their own equipment. A drafted villager holds their position and uses the normal raid attacks against undead within reach. Right-click the map to send them to another position. Click **Undraft** to stow the gear readied during the draft and resume civilian work. Gear goes into pockets or carried bags. If storage is full, free space and draft then undraft again to retry. The drafted state and gear tracking survive a reload.

Older saves can carry armor and a weapon left equipped by a previous draft. The first Undraft after updating treats that equipment as draft gear, including for pawns who redrafted before the update and recorded an empty gear change. For pawns already undrafted, click Draft then Undraft once. Later cycles preserve gear put on outside the draft.

## Start a settlement

Place a villager and select **Colony**. The clock starts at 08:00 and advances 1.44 game minutes per simulation second. A full cycle takes 16 minutes 40 seconds at normal speed. Speed cycles through normal, fast and paused. The menu, editor drags and open storage panel suspend planning and the town clock. Items pauses the selected villager. Stay here cancels awake work and stops autonomous planning while needs continue to decline.

## Timed work

The selected worker shows job progress and +1 for a waiting step. A villager already going to drink can wash at the same source when hygiene is below 30. A villager going to wash can also drink when water is below 30. A missing source or urgent hunger, energy or bladder below 18 drops the follow-up. Travel finishes before the work timer starts. Wound treatment and defense can interrupt normal work.

[timed_action.rs](../../game/src/editor/build/timed_action.rs) supplies the clock for bush interactions and ordered actions for direct jobs, autonomous work, taking nearby stacks and [[Crafting and recipes]]. Each caller checks its own targets. The queue runs one step at a time and discards leftover frame time on completion. Jobs are transient. Loading reconstructs work from the settlement. Combat swing phase stays separate from work progress. Check the timed_action tests and raid suite after changing Person timing.

## Read the icons

Only active conditions appear along the right edge, below the day and night clock in direct control. Select a villager or cycle through Colony to inspect another person. Hover over a face to see the condition, its severity and what helps. Click a need to request care. Comfort and stamina show passive recovery tips only. Controlled or stationary characters must be near the source. Wound and bleeding icons open Items, where H shows Health.

Higher percentages mean a need is better satisfied. One to four marks indicate increasing urgency below 50%, 30%, 20% and 12%. Active bleeding goes first. Wounds and bleeding use health and remaining blood respectively. The icons disappear as the conditions resolve.

| Rating | Recovery |
| --- | --- |
| Food | Autonomous villagers eat grain or meat from their bag or a reachable store. In direct control, use a hotbar ration from [[Villager and item panels]]. Pointing at yourself or a store cannot start eating. |
| Water | Drink at a well or shoreline. Drinking increases bathroom urgency. |
| Sleep | Use a reachable bed, or sleep in place. |
| Toilet | Place an Outhouse from Props on outdoor ground. One villager reserves each outhouse and routes to the tile in front of its door. Keep that tile clear. The visit takes 5.6 simulation seconds including opening the door, stepping inside, turning, shutting the door, sitting on the seat, standing, reopening the door and leaving it closed. In direct control stand in front and use E, Bathroom or the toilet need. Movement interrupts the visit. The exterior tile stays the navigation and save anchor so cancelled visits cannot strand anyone inside. |
| Comfort | Sit on a chair, bench, stool, sofa or cart bench for gradual recovery. Sleep also restores comfort. |
| Fun | Exercise, socialize or move quickly in direct control. |
| Social | Talk to an awake neighbor. Both gain recreation and company. |
| Clean | Wash at a well or shoreline. |
| Stamina | Take a break or sleep. Work and travel draw it down. |

At each decision villagers address the lowest ratings first. Thresholds are 30 by day, 55 during the 18:00â€“20:00 break and 18 at night. From 22:00 to 06:00 villagers seek beds. The default sleep period can be overridden by the hourly schedule. Each rating below 20 reduces autonomous walking and work speed by 12 percentage points, down to 40 percent. Hunger and thirst do not cause death in this version.

### Uninterrupted sleep

Once a villager reaches bed or starts resting in place, energy fills over nine simulation seconds. Drafting or assigning valid forced work interrupts sleep and preserves energy already recovered. Automatic defense, wound care and other needs wait until waking. A completed sleep satisfies that scheduled period. The villager stays off duty until the schedule changes, with urgent needs still available.

Map changes used to cancel a sleeper's action and the night schedule repeatedly assigned fresh naps. Preserve stationary Rest through route rebuilds while its bed exists. Run the tests filtered by `uninterrupted_sleep` and `urgent_care_waits` when changing job cancellation or scheduling.

## Assign work

Manual colony automation and Watch check reachable work in priority order. Off excludes automatic assignments. Direct orders, urgent personal needs and emergency response have separate rules. Check `--watch-days 1 42 priorities` after changing job selection. It catches kitchen work leaking through Off, marked work or visits jumping ahead of higher priorities, and wardens treating wounds without a qualified Doctor. Blocked food deliveries must yield to other needs.

Open **Work priorities** and choose 1 for first, 2 for normal, 3 for last or Off. All eleven columns show the villager's skill level beside the priority, even when Off. Mining controls surface cuts, tunnels and rock slices independently of Hauling. Both use Hauling skill. Mining defaults to 2 in older saves. Off stops automatic mining and still allows direct orders. Carving stairs stays under Hauling. Settings are individual. The second group enables species. Hares require a separate order. Wild species remain protected until enabled. Horses can never be hunted. Reset restores normal priorities with only ordered hares permitted. Each worker brings their own yield back, even with Herd care off.

- **Building** uses Hauling skill with its own priority. Workers choose the nearest reachable blueprint whose remaining cost is in allowed storage after other buildersâ€™ reservations. If the nearest site is a palisade beside the end post of a planned gate, the builder tries the gate first to open a passage. A missing gate supply or unreachable gate still lets the worker build the adjoining wall. Each palisade costs three logs. A gate spans three cells and costs six planks and two sticks. They skip shortfalls and reconsider on their next job search. Off leaves Build now available. Older saves default to 2.
- **Logging** uses orders on outdoor trees. A felled tree yields four wood.
- **Farming** uses **Zones â†’ Growing**. Paint over open soil, then inspect the growing zone to adjust sowing and harvesting independently. Farmers sow the selected crop, tend it at 33 and 67 percent growth, and carry the harvest to storage after the last pick. Base growing time is 4 days for 3 grain, 6 days for 3 cotton and 5 days for 2 Healwort leaves, plus worker visits. Crop cultivation adds one grain. Seed selection and Field care shorten growth. Berry bushes yield 2 every 3 days. Apple trees yield 4 after 12 days and every 4 days thereafter. Removing the zone leaves planted crops in place and cancels automated jobs there. The older Grow field brush is still available from the Editor.
- **Hunting** is an autonomous job. Work priorities and orders control eligible game. Direct control has no hunting action. Deer yield seven meat, turkey four, chicken two and hare three.
- **Herd care** tops up the trough when low. One grain supplies up to three portions. Water is free.

Use **Set store here** on an outdoor object to move the overflow stockpile. New maps start with eight grain there. See [[Storage]] for priorities and cart cargo. Open [[Animals]] for riding and care.

## Implementation

[town_colony.rs](../../game/src/colony/mod.rs) handles actions, reservations and the panel. [town_needs.rs](../../game/src/colony/life/needs.rs) scores needs and work, locates sources and manages crops. [town_nav.rs](../../game/src/colony/nav.rs) routes through doors and finds beds. Needs, priorities, allowed species and plot stages persist. Paths, activity timers and reservations rebuild after loading.

At first forest update a settlement with villagers gets four loose wheat seeds and four cotton seeds on nearby open soil where available. Pick them up or haul them into storage to unlock the crop buttons. The Grower can fetch loose seeds for a crop already selected. New selections check owned stock, excluding bird feeders.

Solo seed 45040 had two indoor beds, cooked meat and no outhouse after day 14. Expansion could load two planks at a time before six accumulated. With a spare indoor bed and insufficient sanitation, camp workers now prioritize timber and the outhouse before further expansion, deferring surplus crop work. Regression check on a save copy when requested: watch six planks and two sticks fund the outhouse, then verify a second resident joins with two prepared portions in stock. No save migration.
