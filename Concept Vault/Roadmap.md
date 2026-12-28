# Hearth roadmap

[[Start Here]] Â· [[Design backlog]] Â· [[Current handoff]] Â· [[Verification]]

## Settlement perimeter

- [x] Peaceful Watch, copied town 0, seed 41008. Eight villagers, six private homes, no perimeter, no stored logs or planks and an unfinished house. Waves off. Settlers collected loose timber and completed one Gate and one Palisade within 320 simulated seconds. No stock or defenses supplied to the test. The existing floor order remained queued. The chosen eastern boundary follows the bank near x=8. Two residents reached zero hunger at the final sample.
- [ ] Confirm the entire circuit finishes on developed terrain while food and housing recover. The short copied-town check verifies construction starts. Full closure and crossings were checked separately on staged ground.

- [x] Watch builds entrances and palisades with waves on or off. With planks available, entrances come first. Three logs can fund a wall while the saw catches up. The 17 by 17 clear-ground case uses four gates and 52 palisades. The planner checks the whole footprint before spending. It remembers the rectangle and reserves gate approaches during settlement growth.
- [x] The game executable ran `--defense-check` in memory. One villager walked through each gate and back, eight crossings. The test used a clear founder map. Random sandbox carts and animals can occupy a lane.
- [x] Triggered destruction of the south gate and a southwest wall section. The settlement queued unpaid plans, took six planks, two sticks and three logs, then a villager rebuilt both. Total clock time including crossings was 73.5 simulated seconds. Initial placement was staged. No player save used.

## Day 30 follow-through

Baseline 8D53E73C. Slot 16 was copied and its SHA-256 matched the live file. Use bounded runs and keep the original save untouched.

- [x] Located repeated full-map work on the copied checkpoint. A bed transfer with its only approach blocked by deer caused 122 failed searches over 37,301 to 37,305 cells in 20 seconds. Combined path time dropped from 1,482 ms to 61 ms after testing blocked destinations from the receiving side. Separate profiles also showed repeated crop searches and a cold catalog read.
- [x] Compared copied slot 16 for 20 simulated seconds at 1×, 5×, 10× and 20×. Headless p95 was 4.845, 14.183, 27.902 and 52.166 ms. Steps above 50 ms were 1/400, 2/80, 1/40 and 3/20 respectively.
- [ ] Reduce the cold first step (434–463 ms) and bring 20× consistently below 50 ms. Check rendered play separately.
- [ ] Day 31 shortage, seed 45040. Harvest timers completed 14 times by 530 s. At 850 s the revised milling rule reduced empty hunger from 16 to 8 with 27 residents, one grain and zero meals. Rebuild production before supplies run out and verify two meals per resident. A short recovery alone does not close this.
- [x] Reserving individual pickups protects shared ingredients. Doctor cancellation, reassignment and reload passed with one dose. Watch storage is transient and must be active when testing Watch claims after reload.
- [x] After integration, reloaded hauling, crafting and surgery. A successful peg leg install clears the missing flag. Unit passed 771, failed 0, ignored 1 long run.
- [ ] Verify visible blocker text in play and expand interruption coverage to every handoff.

## Release priorities

Open boxes include implementation and checks awaiting gameplay evidence. Record the build, seed and outcome before closing a check. The full feature list lives in [[Design backlog]].

## Autonomous settlements

- [ ] Repeat Growth 731. Last run ended with 26 hungry residents, 29 reserved grain, no meals and no equipped hoe. Confirm the settlement can restart farming from depleted tools and stone.
- [ ] Replace worn hoes and sickles, protect starter materials and seeds, and recover milling, baking and hunting when a kitchen fails.
- [ ] Scale food reserves with population. Check raw fallback, drinking water, fuel, clothing and sheltered medical beds before recruitment.
- [ ] Repeat 45040 solo and with three founders. Verify first shelter, indoor beds, sanitation and recruitment before surplus farming or expansion.
- [ ] Reduce travel to water, beds and toilets. Check work after rest, injuries, deaths and shortages.
- [ ] Check multiple seeds at 50 and 100 days without intervention. Record empty hunger and thirst samples, meals, tools, clothing, population, deaths and production trends. Include peaceful and hostile starts. Check winter after E01.

## Worker orders

- [ ] Complete [[Design backlog#P0 Â· Reliable work and control|W01â€“W12]]. Check two workers competing for one stack across hauling, food, care and construction. Show free quantities, claimant, blocker and location.
- [ ] Check demolition, cancellation, death, blocked routes and reassignment. Release tools, station slots and storage space. Retry when access returns.
- [ ] Support pause, resume, reorder, urgent insertion and handoff between direct and settlement control. Keep personal crafting after closing the book.
- [ ] Verify fetch, equip, work, return and delivery after emergencies. Check injury, skill, permission, timed actions, stairs, gates and crowded rooms.

## Performance

- [ ] Resolve Windows AppHangB1. Compare last-stall.txt and frame logs during pickup, blocked storage and route planning. See [[Troubleshooting]].
- [ ] Compare matched 1Ã—, 5Ã—, 10Ã— and 20Ã— sessions with 26+ residents, thousands of drops, sealed rooms, upstairs furniture and heavy stockpile traffic.
- [ ] Record p95, p99, frames over 50 ms, memory, effective speed and planning costs across ten days. Check pause and return to 1Ã—. Historical peaks reached 870 ms planning and 657 ms jobs.
- [ ] Measure rain, snow, camera orbit, cutaways, exploration and autosave under comparable loads.

## Saves

- [ ] Reload active orders, crafting, building, hauling, bedside care and surgery. Reconcile reservations, spent ingredients, carried goods and remaining progress exactly once.
- [ ] Check ownership, beds, animals, equipment, nested containers and explored tiles. Compare inventory totals before and after.
- [ ] Check legacy saves, interrupted writes, failed autosaves, immediate exit, manual saves and switching towns on disposable copies.

## Health and exposure

- [ ] Check two doctors sharing one dose, interrupted pickup, stale orders, severe bleeding, rescue, ordinary bed fallback, feeding and hydration. Repeat with the only doctor sick.
- [ ] Verify dressing costs, local and systemic infection, immunity, medicine cooldown, emergency care and recovery.
- [ ] Check surgery before and after anesthesia, replacement consumption, aftercare, scars, limb function, appearance, equipment and reload.
- [ ] Decide hunger and thirst consequences. Verify wet clothing, cold, warming, drying and fire loss during storms.

## Visibility and weather

- [ ] Check 18-tile shared sight and nine-tile ground and wall torch sight. Verify overlap, dim explored land, unseen terrain, hidden animals and loot, reload and map reset.
- [ ] Check direct control, editor return, night work, automatic torch fetching and loss of sight and work light in rain.
- [ ] Check roof holes, overhead floors, sheltered flames, wet fires, steam, interiors and camera orbit.

## Final integration

- [ ] After worker and save changes settle, repeat interrupted orders with scarce medicine and supplies. Reconcile a week of inventory movements.
- [ ] After survival and routing changes settle, compare live and headless results on the same seed. Record remaining issues in [[Current handoff]].

## First implementation pass

Source changes awaiting gameplay checks. See [[Villager routines]], [[Towns and saves]], [[Villagers and inventory]] and [[Verification]].

- [ ] Close the crafting book mid-batch, transfer an order and check loose pickup claims against station use. Confirm large designations share planning time.
- [ ] Reload direct chopping, collecting, harvesting and site orders. Validate fresh routes and check the 32 MiB save limit preserves the prior file. Walking, transport legs, personal recipes and surgical progress now have save coverage. Validate old towns with simultaneous work.
- [ ] Compare ordinary ground routing with bridges and upstairs routes. Measure frame costs.
- [x] Confirm medicine reduces local wound infection and systemic infection.
- [ ] Check scarce stone with a missing hoe, hammer or sickle. Confirm spare tools leave enough rock for recovery.
The second pass added inventory queue snapshots, pause, promotion, cancellation and handoff. Check live station changes and actor switching.

## Second implementation pass

Release `8D53E73C` Â· [[Current handoff]] Â· [[Verification]]

- [x] Restore the minimap in town and Watch. Keep unexplored land hidden and preserve the arena zone and survivor count.
- [x] Run Unit and short Watch scenarios after the shared source changes land. Record simulated days separately from any staged starting population.
- [ ] Integrate order restoration with care and supply claims last. Check save recovery and resource totals.
- [x] Inspected 1280 Ã— 780 screenshots of Watch and town control on seed 731. Settlement minimap visible at upper right in both. Unit confirmed black unknown terrain and dim memory.
- [x] Second Unit passed nested inventory, moving beds, clinic progress, walking, stale targets, transfer and map-switch cases, including seven sticks and two planks delivered once. Shared run recorded 738 passes, 20 failures and one ignored long test.
- [x] Two days on seed 45040 in a development build. Solo kept one founder with five portions. Standard grew from three to six with 13 portions. Neither ended with zero hunger. Recorder initialization then moved after preset setup for accurate founder logs.
- [ ] Baseline 731 reached nine with every latest hunger reading at zero around day six. Stronger recruitment threshold retained six with two cooked portions by day five at 16:13. Both observations came from capped logs. Repeat on the integrated release.


## Integrated verification

- [x] The combined Unit suite passed 761 cases with no failures. The one ignored case runs 50 days. The suite included the read-only local slot check. See [[Verification]].
- [x] Queue snapshots retain elapsed work and release only cancelled materials. Two stations cannot consume the same flour. Competing doctor claims, interrupted medicine pickup and sick sole doctor passed. Surgery retained the assigned bed and remaining time.
- [x] Direct transfer, delayed harvest, competing loose stacks, two planks, nested containers, changing prey, carrying furniture and an interrupted save passed. Dynamic targets lacking a stable mark return to the planner.
- [x] Verified overlapping shared sight, saved exploration, torch pickup, rain, shelter, wall orientation, night work, wet clothing, cold, hunger, thirst, recovery, infection, prosthesis function and amputation in Unit.
- [x] Watch now holds two portions for each current resident plus the next arrival. In a kitchen shortage the cook can mill an emergency batch without using the last planting grain. No meal creates grain or fire for free.
- [ ] Source changes still needing a complete check include stable identities for all sites, one reservation system across all tasks, a consistent blocker and claimant display, timed gear and barricades, and appearance after surgery.

### Short runs on copies

The checkpoint is a temporary copy of slot 16, seed 45040, 27 living people, day 30 and 4,328 loose stacks. No original slot is written. Starting at this stage avoids simulating the first month. The previous day-50 seed 731 record remains a distinct historic case.

| Speed | Headless p95 ms | Headless p99 ms | Peak ms | Steps over 50 ms |
| --- | ---: | ---: | ---: | ---: |
| 1Ã— | 31.13 | 62.10 | 652.58 | 10 / 400 |
| 5Ã— | 96.45 | 164.62 | 664.83 | 20 / 80 |
| 10Ã— | 141.83 | 213.04 | 701.79 | 16 / 40 |
| 20Ã— | 243.31 | 243.31 | 674.28 | 20 / 20 |

Release 8D53E73C ended each run at 27 residents, 37 portions, 60 grain and zero empty hunger readings. Each sample covers the same 20 simulated seconds including the first planning update. These timings exclude window presentation. Windows freeze diagnosis and extended rendered performance remain open.

- [x] Seed 45040 ran two days after the food changes. Solo ended with one resident, five portions, seven grain. Three founders grew to six, with fourteen portions and eight grain. Both had one hoe at camp and zero residents with empty hunger.
- [x] In a normal 90-second sample the 27-person checkpoint finished with 38 meals, 53 grain, 33 rock and five hoes. All residents had positive hunger.
- [ ] In a staged shortage the simulation removed loose meals, flour, hoes and rocks and capped hunger at 12 on a private copy. At 420 seconds, five portions, 29 grain, five rock and one hoe were at camp. Seven villagers still had empty hunger. Repeat until all recover and remain fed.
- [ ] The updated seed 731 sample reached day six at 07:37 before the wall-clock cap. All six most recent hunger readings were between 47 and 83, with two portions and eight grain. Repeat from a mature state to check depletion. A short checkpoint cannot establish 50- or 100-day stability.

### Late settlement recovery on release 8D53E73C

- [x] Day 30 checkpoint, slot 16, seed 45040. The staged shortage ended at 360 simulated seconds with nine empty hunger bars. A separate run from the same starting point reached 530 seconds in 27.97 real seconds. All 27 residents survived, all hunger scores were positive, and the stockpile held three meals, 31 grain, 18 rocks and one hoe. The final snapshot matched the console totals for hunger and population. The original slot and the untouched copy have matching SHA-256 digests.
- [ ] Confirm a stable surplus. Three prepared meals for 27 residents remains below the recruitment threshold. Record a full harvest cycle on the next short checkpoint.
- [x] Upper-right minimap visible during Watch and settlement control. [[Settlement minimap 731.png|Open rendered capture]]. The temporary capture hook was removed before shipment.
- [x] Unit 761 passed, zero failures, one long balance case ignored. Read-only legacy town loading was enabled. Combined release installed and matched SHA-256. The independent 50-day balance case stays deferred per the request for short simulations.
