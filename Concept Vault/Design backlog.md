# Design backlog
[[Start Here]] · [[Design principles]] · [[Current handoff]] · [[RimWorld work systems]] · [[Verification]]

## What would make Hearth feel like a living settlement?

Give the player a reason to switch between running the village and living in it. A storm ruins grain, a miller notices the shortage, a cart brings in food, and the player takes over a guard when hammering outside the gate draws the dead. The next morning the settlement still bears the consequences.

This is an idea list for a medieval settlement builder with direct control and optional zombie defense. It draws on the installed Project Zomboid and RimWorld builds, Hearth’s own systems and original design ideas. Priorities are recommendations. Player-reported defects still come first.

**How to read this list** — Each checkbox names the remaining change. P0 protects existing play. P1 completes the first settlement loop. P2 deepens the simulation. P3 holds larger experiments. A checked item needs a verified player outcome in its own chapter. Keep IDs stable when moving items.

**161 proposed features and 9 verification tasks** · [[#P0 · Reliable work and control|12 reliability changes]] · [[#P1 · A settlement that can run itself|54 settlement features]] · [[#P2 · Seasons, people and a working economy|71 simulation features]] · [[#P3 · Larger experiments to prototype separately|24 experiments]] · [[#Verification backlog|9 checks]]

## Where to start

| Playable milestone | First work | How to tell it works |
| --- | --- | --- |
| 1. Trust the queue | W01–W06 | Queue two bandage orders with one cloth. The second shows the shortage immediately. Cancel the first, then finish the second. Exactly one cloth disappears. |
| 2. Run a workshop | W07–W10, C01–C04, L01–L03 | Ask for six bandages. A worker fetches cloth, makes the shortfall, delivers it and stops. Taking one bandage restarts production. |
| 3. Survive a breach | D01–D06, H01–H03, B01–B03 | Hammering attracts a group. A door splinters, a guard falls, a neighbor carries them inside and the carpenter repairs the door. Save halfway and reload. |
| 4. Feed the village through winter | F01–F05, E01–E04, A01–A03 | One bad harvest forces a choice between seed, animal feed and meals. Stored food and warm shelter change who makes it through winter. |
| 5. Give people reasons to stay | S01–S05, T01–T03, B07 | A visiting family offers a scarce skill but needs beds and meals. Accepting them changes the work roster and the food forecast. |

For a short first release, ship milestone 1. Test with two villagers competing for one stack, then repeat in direct control. Avoid adding new professions before workers can explain why a job stopped.

## What already works

| Existing baseline | Remaining boundary |
| --- | --- |
| [[Villager routines]] and [[Crafting and recipes]] cover timed jobs, batch crafting, interruptions, work preferences, claimed work targets and paired water trips. | Queued crafts can promise the same stock. Closing the book discards unfinished orders. Villagers need production orders of their own. |
| [[Storage]] covers container capacity, acceptance, priorities, cart cargo and walk-to-store delivery. | Automatic deliveries and food searches are ground-floor limited. Personal supplies and colony totals need clearer coordination. |
| [[Villagers and inventory]] and [[Practice rival and zombie waves]] cover town weapons, armor wear, wounds, treatment and saved night waves. | Finish the siege, rescue and recovery loops. Verify remaining arena differences case by case. |
| [[Animals]] and [[Terrain and water]] cover hunting, carcasses, fishing, horses, carts, troughs and berry regrowth. Grain already has a planting and tending cycle. | Add sustainable herds, broader farming, food processing and long-term ecological pressure. |
| [[Weather and smoke]], [[Building anatomy]] and [[Indoor routes and direct control]] cover weather visuals, multi-level buildings, windows, doors and traversal. | Give shelter, heat, sound, structural damage and construction labor consequences in survival play. |

## P0 · Reliable work and control

### W · One job system for both modes

- [ ] **W01** Give workers, containers, stacks and work sites stable identities. Removing a neighboring object must never redirect an order.
- [ ] **W02** Reserve exact ingredient quantities across crafting, hauling, eating and treatment. Show total, promised and free amounts separately.
- [ ] **W03** Claim tools, workstations, beds, workspace tiles and destination capacity. Let two workers use different free slots at the same bench.
- [ ] **W04** Release claims on cancellation, death, replacement, demolition or unreachable targets. Reconcile claims on load without duplicating goods.
- [ ] **W05** Show the first blocker on each order, who holds the resource and a way to locate it. Distinguish missing stock, missing skill, distance and blocked access.
- [ ] **W06** Allow individual cancel, reorder, pause, resume and urgent insertion. Preserve completed batches and charge unfinished work only once.
- [ ] **W07** Run multi-step jobs through fetch, walk, equip, work, return tools and deliver. Recheck the next step after each handoff.
- [ ] **W08** Keep deliberate orders running with menus closed. Save their remaining work and let the player decide whether to hand them back when leaving direct control.
- [ ] **W09** Let rescue, fire, immediate danger and critical needs interrupt ordinary work. Resume only if the task is still safe and useful.
- [ ] **W10** Check usable limbs, mobility, tools, permissions and skill before assigning. Offer another worker when the first cannot finish.
- [ ] **W11** Prevent endless retries. After repeated failures, show the blocked tile or resource and retry when conditions change.
- [ ] **W12** Put remaining instant interactions on the shared clock where delay matters. Start with barricading, equipment changes and field repairs. Keep simple inspection instant.

## P1 · A settlement that can run itself

### C · Production and tools

- [ ] **C01** Add workstation orders for a fixed count, repeat forever or maintain a target stock. Count items in transit.
- [ ] **C02** Set allowed workers, skill range, ingredient quality, search radius and output destination per order.
- [ ] **C03** Let villagers craft from the same recipes and material rules as the player. Show the current worker and progress at the bench.
- [ ] **C04** Choose the nearest suitable free station and keep its access tile clear. Move the job if the station is dismantled.
- [ ] **C05** Group interchangeable ingredients into one recipe. Allow exact choices, exclusions and a cheapest-first rule.
- [ ] **C06** Separate retained tools from consumed inputs. Give saws, axes, knives and hammers job-specific wear and a visible remaining-use estimate.
- [ ] **C07** Let a worker borrow, swap and return tools. A broken tool pauses work and offers a replacement.
- [ ] **C08** Separate recipe workload from output count. Let practice, injuries, light, tool quality and batch setup affect completion time.
- [ ] **C09** Add sharpening, patching, dismantling and salvage. Damaged items yield fewer usable parts.
- [ ] **C10** Track unfinished long projects at the bench so a second qualified worker can finish them after a shift change.

### L · Storage, hauling and supply

- [ ] **L01** Filter stores by item, quality, freshness and minimum reserve. Keep seed, medicine and emergency food out of routine consumption.
- [ ] **L02** Create hauling orders for loose goods, workshop output and stranded supplies. Let players forbid an item or mark it urgent.
- [ ] **L03** Set minimum and maximum restock levels for kitchens, guard posts and treatment rooms. Refill before a worker runs out.
- [ ] **L04** Include reachable upper floors in automatic hauling and meals. Flag stock trapped behind a blocked stair or door.
- [ ] **L05** Combine compatible pickup and drop-off stops. Respect weight, occupied hands and storage space along the route.
- [ ] **L06** Assign a villager and cart to a repeated route. Show loading, travel, unloading and a blocked return path.
- [ ] **L07** Add a settlement stock ledger with locations, recent gains, losses, consumption and estimated days remaining.
- [ ] **L08** Save personal loadouts and work kits. Keep a hunter supplied with arrows and a medic supplied with dressings without taking favorites.
- [ ] **L09** Add a missing-item search across stores, packs, carts and the ground. Show the owner, floor and last known place.

### J · Schedules, safety and orders

- [ ] **J01** Draw individual schedules for sleep, work, recreation, meals and watch duty. Support night shifts and copying a schedule.
- [ ] **J02** Add allowed areas, forbidden rooms, safe routes and an emergency shelter zone. Preview whether a worker can reach their bed and food.
- [ ] **J03** Assign specialists for cooking, smithing, construction, hauling, medicine, cleaning and guard duty. Let a generalist cover an absence.
- [ ] **J04** Show a sortable roster of work, injuries, skills, fatigue and current destination. Jump directly to a worker.
- [ ] **J05** Give direct orders to a selected group. Preview which workers will accept, refuse or wait and why.
- [ ] **J06** Add shift handovers and relief for exhausted guards. Leave a warning when an essential post has no cover.
- [ ] **J07** Let workers yield in doorways, negotiate narrow stairs and back out of deadlocks while carrying loads.

### B · Construction with consequences

- [ ] **B01** Keep free editing available. Add an optional settlement mode where plans require materials, deliveries and worker time.
- [ ] **B02** Show each plan’s costs, missing goods, builder and access point. Allow cancellation and fair material recovery.
- [ ] **B03** Create repair orders for damaged structures. Let players prioritize a gate over cosmetic work and set repair thresholds.
- [ ] **B04** Stage construction so walls cannot trap the builder. Flag enclosed exits and unreachable scaffolding before work starts.
- [ ] **B05** Build gates, shutters, bars, barricades and temporary plank patches with distinct cost, sight, sound and strength tradeoffs.
- [ ] **B06** Add door permissions, locks, keys and emergency overrides. Rescue routes must explain which lock prevents access.
- [ ] **B07** Recognize indoor rooms and assign bedrooms, kitchens, workshops, infirmaries and common halls by use.
- [ ] **B08** Move or deconstruct occupied buildings safely. Rehome beds, suspend jobs and account for stored goods before removal.

### D · Threats and defense

- [ ] **D01** Give work and combat noises a location, intensity and duration independent of speaker volume. Let walls and doors dampen sound.
- [ ] **D02** Give enemies sight, hearing and a last known location. Let them investigate, lose the trail and search instead of always knowing the nearest resident.
- [ ] **D03** Compare open routes with the time to break a barrier. Let enemies converge on a weak entrance and reroute when it opens.
- [ ] **D04** Track individual door, shutter, gate and wall health. Show cracks, splinters and imminent failure from both camera modes.
- [ ] **D05** Update movement, visibility, projectiles and sound together when a breach opens or closes. Save the exact damaged section.
- [ ] **D06** Add a watch bell, muster points and civilian evacuation. Let the player call off the alarm without losing ordinary assignments.
- [ ] **D07** Assign patrol paths, sentry posts, firing arcs and fallback lines. Show gaps in watch coverage.
- [ ] **D08** Set engagement rules for pursuit, hold ground, retreat, conserve arrows and avoid friendly fire.
- [ ] **D09** Give defenders spear reach, shield protection, shove and disengage actions with stamina costs and clear warnings.
- [ ] **D10** Add crouching, quiet walking, peeking and distractions. Show when noise or exposure risks detection.
- [ ] **D11** Assemble a post-raid report with casualties, missing residents, breached sections, ammunition used and repair orders.
- [ ] **D12** Offer persistent roaming groups alongside scheduled waves. Allow quiet nights and lingering threats after dawn.

### H · Rescue and treatment

- [ ] **H01** Add a downed state with a visible rescue deadline, stabilization option and recovery chance before death.
- [ ] **H02** Let helpers drag or carry a casualty to a safe bed. Replan if the route closes or the rescuer is injured.
- [ ] **H03** Assign medics to triage multiple patients by danger, travel time and supplies. Allow manual overrides.
- [ ] **H04** Turn beds into treatment spaces with cleanliness, light and stocked medicine affecting care quality.
- [ ] **H05** Give dirty wounds infection risk, symptoms, cleaning, redressing and follow-up checks. Explain what changed in the health panel.
- [ ] **H06** Make pain, blood loss and fatigue affect accuracy, grip and work. Show which task became unsafe and why.
- [ ] **H07** Support recovery plans, light duties, healing estimates and return-to-work criteria.
- [ ] **H08** Give fallen residents a recovery order, personal effects, burial or memorial and a record of how they died.

## P2 · Seasons, people and a working economy

### F · Food, water and farming

- [ ] **F01** Forecast meals, drinking water, seed and winter feed separately. Warn before a harvest shortfall becomes starvation.
- [ ] **F02** Give fields crop choices, sowing windows, seed costs and harvest yields. Start with grain, beans and roots.
- [ ] **F03** Let moisture, frost, fertility and soil exhaustion affect yields. Show the likely result before planting.
- [x] **F04** Mill grain into flour and bake bread at a stove, fireplace or firepit.
- [ ] Add shared pots of stew with portions, substitutions, fuel and leftovers.
- [ ] **F05** Extend freshness into spoilage that depends on temperature, moisture and storage. Preserve food by drying, smoking, salting or cooling it.
- [ ] **F06** Use the oldest safe ingredients first. Label spoiled stacks, separate mixed freshness and allow composting.
- [ ] **F07** Distinguish clean, suspect and contaminated water. Let players collect rain, draw from wells, boil water and refill containers.
- [ ] **F08** Schedule irrigation and water hauling. Make trough refills cost water when survival rules are enabled.
- [ ] **F09** Add manure, compost, crop rotation, weeds, pests and localized blight with visible countermeasures.
- [ ] **F10** Grow orchards, herb plots and managed berry patches. Offer a nondestructive inspection before clearing an unripe bush.
- [ ] **F11** Set meal policies by role, illness, travel and shortages. Show the morale cost of rationing.
- [ ] **F12** Tie diet variety, hot meals, shared tables and food poisoning to ingredients and preparation conditions.

### E · Weather, shelter and fire

- [ ] **E01** Add a calendar, seasons, daylight changes and a short forecast. Surface expected frost and growing days remaining.
- [ ] **E02** Calculate room temperature from outside weather, volume, insulation, open windows, roofs and heat sources.
- [ ] **E03** Track wet clothing, wind exposure and warmth. Let shelter, dry clothes and a hearth reverse cold stress.
- [ ] **E04** Require fuel for heat and cooking in survival mode. Add firewood targets and automatic stove tending.
- [ ] **E05** Give sparks and unattended fires a spread model based on material, rain and wind. Show smoke before serious damage.
- [ ] **E06** Assign firefighting, bucket lines, firebreaks and evacuation. Keep water access and exit routes visible.
- [ ] **E07** Let blocked chimneys and poor ventilation cause indoor smoke and breathing trouble.
- [ ] **E08** Let mud, snow and ice affect travel, cart loads and tracks. Provide paths, boots and clearing orders as responses.
- [ ] **E09** Add drought, heat waves, storms and local flooding with advance signs and repairable consequences.
- [ ] **E10** Connect dirt, waste, latrines and water contamination. Schedule cleaning and show the source of a sanitation problem.

### A · Animals, fishing and woodland

- [ ] **A01** Define pens, gates, grazing areas and shelter. Assign herds and identify escapes or overcrowding.
- [ ] **A02** Add breeding, young animals, aging and herd limits. Forecast feed demand before winter.
- [ ] **A03** Collect eggs, milk, wool and manure through scheduled husbandry where the species supports it.
- [ ] **A04** Track handling skill, trust, taming and training. Show when a frightened animal may flee or injure a handler.
- [ ] **A05** Manage animal illness, quarantine, veterinary rounds and recovery pens using existing injury care.
- [ ] **A06** Let wild populations replenish, migrate and respond to hunting pressure. Set seasonal limits and protect breeding stock.
- [ ] **A07** Turn tracks, droppings, calls and disturbed plants into clues for hunters. Let noisy work scare prey.
- [ ] **A08** Add baited traps and fishing nets with checking routes, escape risk and bycatch release.
- [ ] **A09** Track fish stocks by water body. Let seasons, spawning and repeated catches influence future fishing.
- [ ] **A10** Add tree nurseries, replanting, coppicing and protected woodland. Forecast sustainable timber output.
- [ ] **A11** Assign draft teams to plowing and hauling. Include rest, harness care and safe unhitching when a cart gets stuck.

### S · Residents, relationships and morale

- [ ] **S01** Give residents backgrounds, aptitudes, preferences and a small number of traits with clear effects on decisions.
- [ ] **S02** Add memories of recent events and an inspectable morale history. Show the strongest positive and negative influences.
- [ ] **S03** Let friendships, rivalries, trust and grief develop through shared work, rescues and loss.
- [ ] **S04** Make room privacy, noise, sleep interruptions, furnishings and crowding influence rest and satisfaction.
- [ ] **S05** Let visitors and refugees request shelter or join. Show their skills, needs, relationships and likely impact on supplies.
- [ ] **S06** Add stress responses with visible warning signs and ways to intervene through rest, company or reassignment.
- [ ] **S07** Add recreation choices, communal meals, festivals and memorial gatherings that residents can attend autonomously.
- [ ] **S08** Let experienced residents mentor apprentices during real jobs. Show time traded for learning.
- [ ] **S09** Track household membership, shared rooms and personal belongings. Respect ownership during automated hauling.
- [ ] **S10** Add disputes, mediation, promises and voluntary departure when repeated needs go unmet.

### K · Knowledge, materials and trades

- [ ] **K01** Add recipe knowledge from books, mentors, exploration and practice. Let a worker consult a reference at the bench.
- [ ] **K02** Show experience, next milestones and concrete skill benefits for each role. Avoid making basic survival depend on a rare book.
- [ ] **K03** Give crafted goods quality based on material condition, skill and tools. Display the effect on warmth, durability, value or efficiency.
- [ ] **K04** Add a timber chain from felled wood through sawing, seasoning and joinery. Let an axe and saw offer different time and waste tradeoffs.
- [ ] **K05** Add quarrying, ore extraction, charcoal, smelting, forging and tempering with transport and fuel costs.
- [ ] **K06** Process hides and fibers into leather, thread, cloth, warm garments, straps and armor linings.
- [ ] **K07** Turn clay into bricks, cookware and sealed storage jars. Share the kiln between household and construction orders.
- [ ] **K08** Grow and dry medicinal herbs. Let trained workers prepare remedies and sterile supplies with expiry dates.
- [ ] **K09** Unlock improvements through demonstrated use, such as a better mill after repeated milling. Show new capabilities before investment.
- [ ] **K10** Add armor fitting, maintenance, recovery of intact parts and comparison of protection, mobility and repair cost.

### T · Trade and settlement events

- [ ] **T01** Bring traveling merchants with limited stock, interests and departure times. Show what the settlement can spare.
- [ ] **T02** Support barter with a final review of value, carrying capacity, ownership and reserved stock before transfer.
- [ ] **T03** Add time-limited requests for food, tools, lodging or treatment with explicit risks and rewards.
- [ ] **T04** Let nearby communities specialize in resources and remember fulfilled orders, refused aid and broken agreements.
- [ ] **T05** Make prices and availability respond to harvests, scarcity, road danger, quality and season.
- [ ] **T06** Generate incidents from actual conditions, such as vermin in exposed stores or travelers following a lit road.
- [ ] **T07** Give events a warning, a response window and recovery time. Avoid stacking unrelated disasters during an active crisis by default.
- [ ] **T08** Keep a readable chronicle of arrivals, deaths, raids, harvests, trades and notable deeds with links to people and places.

### U · Feedback, controls and accessibility

- [ ] **U01** Add a village overview for food days, water, fuel, medical supplies, beds, blocked jobs and uncovered shifts.
- [ ] **U02** Let alerts jump to the affected worker or tile. Group repeats, snooze noncritical warnings and choose which events pause play.
- [ ] **U03** Preview an order’s route, duration, carried load, danger and expected result before confirmation.
- [ ] **U04** Add overlays for sound, enemy sight, safe routes, storage reach, room heat, fire risk and soil quality.
- [ ] **U05** Provide a short action history explaining who consumed goods, changed a plan, interrupted work or caused an injury.
- [ ] **U06** Add searchable shortcuts, rebinding with conflict checks and hold-or-toggle choices for repeated actions.
- [ ] **U07** Offer scalable text, high contrast, shape-based warnings and sound captions with direction and distance.
- [ ] **U08** Allow reduced camera shake, weather intensity, motion and flashing without hiding gameplay warnings.
- [ ] **U09** Add a guided first week with optional goals for food, shelter, treatment, work orders and the first defense.
- [ ] **U10** Add a comparison view for two items, recipes, workers or buildings that explains the practical difference in plain language.

## P3 · Larger experiments to prototype separately

These change the scale or tone of play. Test each in a small scenario before committing it to a standard settlement.

### X · Exploration and the wider world

- [ ] **X01** Let the player send a party beyond the town boundary with a return date, supplies, pack animals and a home guard.
- [ ] **X02** Generate ruined farmsteads, mills, watchtowers and abandoned villages with believable supplies and local stories.
- [ ] **X03** Keep explored locations persistent. Loot stays taken, barricades remain and residents remember visits.
- [ ] **X04** Add hand-drawn map notes, landmarks, last-seen threats and routes shared by returning scouts.
- [ ] **X05** Support temporary camps, cooking, night watch, field medicine and rescue of overdue parties.
- [ ] **X06** Connect settlements by roads, bridges, ferries and courier routes. Let damaged crossings disrupt deliveries.
- [ ] **X07** Let players establish a seasonal logging camp, quarry or fishing outpost with explicit upkeep and return shipments.
- [ ] **X08** Add diplomatic agreements, border disputes, escorts and mutual defense with non-undead neighbors.

### Y · Optional survival and siege rules

- [ ] **Y01** Offer bite-related illness with configurable transmission, visible stages, care choices and an off switch.
- [ ] **Y02** Add reanimation rules, safe body handling and quarantine areas. Explain cause of death and risk to survivors.
- [ ] **Y03** Let players conceal light with shutters, set decoy fires and use sound lures to divert a roaming group.
- [ ] **Y04** Add trip alarms, pits, spike defenses and reset jobs. Make friendly routes and animal danger visible.
- [ ] **Y05** Model load-bearing supports, localized collapse, falling debris and shoring. Preview danger before removing a support.
- [ ] **Y06** Add underground cellars, root stores and escape passages with ventilation, drainage and navigation constraints.
- [ ] **Y07** Turn wind and flowing water into mechanical power for mills, pumps and workshops. Allow manual fallbacks.
- [ ] **Y08** Support longer-term disability, mobility aids, prostheses and adapted jobs so injured residents retain useful roles.
- [ ] **Y09** Add family generations, inheritance, growing older and succession of duties for long campaigns.
- [ ] **Y10** Offer configurable victory goals such as enduring a winter, reopening a trade route or sheltering a displaced village. Allow play to continue.

### Z · Scenarios and replayability

- [ ] **Z01** Start with a lone survivor, a stranded caravan, an established village or a damaged keep. Preview starting risks and supplies.
- [ ] **Z02** Choose peaceful settlement, scarce survival or siege-focused presets. Expose food decay, weather, mortality and raid frequency independently.
- [ ] **Z03** Let players assemble a starting household with complementary skills and a limited equipment budget.
- [ ] **Z04** Offer a planning pause with ghost orders and a timeline of what will happen when play resumes.
- [ ] **Z05** Add seed-based challenge maps with comparable starting conditions and a shareable end-of-season summary.
- [ ] **Z06** Provide optional rotating recovery saves, a preview of recent events and a way to restore a town before a destructive mistake.

## Verification backlog

These are checks and engineering safeguards. Some behavior may already pass. Record failures before scheduling replacement work.

- [ ] **V01** Compare town and arena melee, guarding, armor damage, ammunition recovery, lodged arrows, treatment, death and looting. Document intentional differences. Repeat after saving and loading.
- [ ] **V02** Test rotated homes, edited stairs, shared openings, window traversal and interrupted climbs in both control modes. Include workers carrying goods.
- [ ] **V03** Compare the older web editor with native tools one operation at a time using [[Web crosswalk]]. Keep only useful missing behavior.
- [ ] **V04** Run a week-long settlement test with simultaneous jobs. Balance the ledger for produced, consumed, dropped, reserved and destroyed goods.
- [ ] **V05** Test old saves, canceled actions, owner changes, mid-job reloads and interrupted writes. Keep current towns recoverable.
- [ ] **V06** Profile a crowded market, a blocked staircase and a night breach. Track frame time, repeated pathfinding and stalled workers.
- [ ] **V07** Verify the main actions in a rendered town at small and large UI sizes. Check the cursor, held tools, progress, sound and cancellation together.
- [ ] **V08** Check new buildings and movable objects for collision, clearance, reach, support, lighting and navigation after rotation and relocation.
- [ ] **V09** Test peaceful mode and editor freedom after every survival change. A player who disables raids must still have a complete settlement game.

## Evidence and maintenance

- Hearth baseline comes from the linked chapters and [native sources](../game/src), especially timed_action.rs, town_colony.rs, town_needs.rs, town_pack/book.rs, town_storage.rs, town_health.rs, town_raids.rs and town_harvest.rs.
- Project Zomboid Steam build 27379912 supplied examples of a timed queue, retained saws, alternate materials and world noise in ISTimedActionQueue.lua, ISHandcraftAction.lua, recipes_carpentry.txt and ISBarricadeAction.lua.
- RimWorld 1.7.5041 rev1065 supplied examples of work priorities, capacity checks, variable workloads and reservation interfaces. See [[RimWorld work systems]] for the static evidence and limits.
- This design assessment uses source and chapter review. Runtime parity remains unverified. Before starting an item, check its current chapter and source. Narrow or close any item that has landed elsewhere. Move verified results to [[Current handoff]] and the relevant feature chapter.



## Settlement defenses and orders

W06 and D03 are underway. Personal crafting gained per-order holds and urgent insertion. Settlement builders prioritize a planned gate beside palisades. In Watch with waves enabled, a housed settlement with two prepared meals per person can build a south road entrance and four flanking palisades from spare timber. A full perimeter, route comparison and general job controls remain open.


## Perimeter and breach recovery

After the first private home, Watch can plan walls alongside a housing lot in peaceful and hostile towns. It shifts gates to clear approaches and follows dry ground beside a narrow bend in a river. Villagers collect loose timber and mark trees on the planned line for chopping. One gate uses six planks and two sticks. A palisade costs three logs. Builders finish one section at a time. Enabling waves controls attacks independently of construction.

A copied settlement with waves off built a gate and palisade in 320 simulated seconds. For details see [[Roadmap#Settlement perimeter]].
