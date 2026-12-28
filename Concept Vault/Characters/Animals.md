# Animals

## Age and size

Bio shows Young, Adult or Old, age and current size relative to a typical adult. Young animals grow gradually. Adult land animals and birds range from 80% to 120% of typical size, with horses limited to 90% through 110% for tack fit. The first two adults of each starter herd differ visibly in size. Old animals have lighter coloring. Fish and eels use months and measured length and weight. Other animals age in settlement days.

New maps start with mixed ages and two adult working horses where space allows. Newborns start at zero days. Existing saves retain age and receive an individual size on first load. New registered wildlife uses the same growth rules automatically.

## Horse gear

Select a living horse and open Gear to see the saddle and saddle pack. Bring a villager within three tiles. Click the handler row to switch between nearby villagers. Dismount before changing gear. Equip a leather horse saddle, then attach the handler’s existing backpack. The pack keeps its model, weight limit, attachments and contents.

Choose Add supplies to store pocket or bag items. Choose View pack contents to take them back. Click a stack to move it or Shift-click for one. Remove the pack to return it to a handler with a free backpack slot before removing the saddle. Horse loss drops the loaded pack and saddle separately. Older saves start with no saddle pack.

## Inspecting a creature

All living animal types share food, water and rest rules. Each animal follows its own sleep schedule and can also rest when tired. Movement, injury and threats can change when an animal settles. Sleeping animals show floating Zs independently of nameplates. Workshop animals use their sleep clip when available or a resting pose with slow breathing. Fish and eels can sleep in water. Turtles stay awake while floating. Frogs sleep only when perched on a bank or log. A water tile wakes land animals even when their swimming flag is clear, including after loading a save. A bridge provides dry footing.

Select a living animal in the world or click its row in Animals. The row also centers the camera. The same panel used for villagers opens on Log and records changes while the animal stays selected. Select Bio for traits, Needs for food, water and rest, or Health for condition. Tabs appear when the simulation has those details. Select a swimming fish to see its age, length and weight in Bio. A caught fish leaves the selection.

A selected animal keeps its panel when it dies. Log shows the time and cause of death. Bio, Needs at death and Health retain the final details, and animal orders disappear. Select a herd or hare carcass on the ground to reopen the record, including after saving and loading. Older carcasses and carcasses dropped from inventory lack individual records and show an unknown cause. When hunting or slaughter converts the animal directly into products, the panel stays available until deselection.

Among animals, only a future live dog with the library key `Workshop/Game/assets/dog` can use Draft. Draft holds position after the current step. Right-click open ground to move, then Undraft to resume roaming. The current library has no dog body. A visitor with a person record uses the human panel. There is no separate visitor population yet.

## Animal personalities

Bio shows three independently rolled traits for each animal. These apply to existing saves, newborns and future animal cards through the shared animal update. The game assigns missing traits once and preserves them on save. Offspring roll their own combination.

- People preference can be Shy, Neutral or Likes people. Shy animals keep a greater distance. Curious animals approach people when their movement allows it.
- Temperament can be Friendly, Calm or Aggressive. Friendly animals prefer company and avoid fighting back. Aggressive animals guard space or counterattack more readily when their species supports combat.
- Routine sets normal sleeping hours. Early risers sleep from 20:00 to 04:00, day-active animals from 22:00 to 06:00 and night owls from 10:00 to 18:00. Orders, injuries, fatigue and immediate danger still matter.

When a new animal lacks personality, check that the card enters the live animal registry and has a saved life record. Keep trait assignment in town_fauna/traits.rs. The all_registered_animals_keep_personality_after_reload regression covers herd, registered wildlife, birds and aquatic life.

## Settlement designations

Select Orders and click Hunt, then click eligible wildlife, or drag over several. Marks follow moving targets and Cancel removes them. Use the Animals tab to assign or cancel individual orders, including Tame and Slaughter. Tame converts a wild deer or turkey to the herd. The info panel offers Hunt and Tame side by side for unmarked wild deer and turkeys, Hunt for wild birds, hares and roaming animal cards, and Slaughter for eligible domestic or tamed animals. A pending order replaces the choices with Cancel and its icon. Every queued animal action shows its button icon above the animal until cancellation or completion, including Hunt on hares. For future actions, use the shared order and Art::animal_icon mapping in settlement_ui/pawns.rs so the panel and overhead icon stay in sync. Check movement, cancellation and completion for each supported animal. Dismount before marking a mount. Unhitch and untether animals first. After a timed close-range kill the worker carries the meat and all byproducts together. The automatic return takes precedence over another hunt or slaughter, including **Hunt now**, even with general hauling off. Each stack goes to a reachable accepting stockpile. If none can take the remaining goods, the worker returns to a meat store or their starting location and sets down anything that cannot be stored. Interrupted cargo drops together and a saved bundle resumes delivery on reload. Herd and hare carcasses use the processing rules below. Other wildlife drops meat and byproducts at ground level.

## Herd life and hunting

Open Animals and choose Wildlife or Herd. Each row shows age in settlement days, sex, life stage, health, attack damage before protection, meat portions, food, water, rest and current activity. A hare can be hunted from Wildlife. The selected villager's existing right-click orders still track moving game.

Wild deer and turkeys sprint away from nearby living pawns, then recover. Hares choose hops away from danger. Tamed and domestic stock stay calm. A marked hunt follows its target. A legacy unmarked tracking job reserves a fixed tile. Surviving adult deer and some adult turkeys can strike the nearby hunter. Deer usually require two blows. Hunting skill adds damage. A wounded animal retains its mark and injuries through saves. Cancelling before the kill produces no goods. Slaughter skips retaliation.

| Species | Adult HP | Attack | Meat | Mature day | Lifespan in days |
| --- | ---: | ---: | ---: | ---: | ---: |
| Horse | 145 | 18 | 9 | 5 | 72 |
| Deer | 78 | 13 | 7 | 4 | 48 |
| Turkey | 35 | 6 | 4 | 2 | 28 |
| Chicken | 22 | 3 | 2 | 1.5 | 20 |
| Hare | 45 | 0 | 3 | 1 | 15 |

Healthy adults of the same species and taming status seek mates. Young herd animals follow adults and grow in size, health, strength and yield. Horses must grow up before riding or pulling carts. Elders lose strength and health. Herd births pause at 14 per species or 48 total. Hares breed separately up to 24 and use the existing fixed rabbit carcass. Old age and prolonged lack of food or water leave recoverable remains. Free wild animals graze and get moisture from forage. Keep troughs supplied for livestock. Older saves start existing animals as adults.

## Injury response

Minor cuts and bruises allow normal activity. With serious injuries, free animals rest on land after completing a step. Injured serpents stop initiating attacks. Three seconds of rest reduces unstitched bleeding by 45% while resting. Animals still need help with persistent cuts, deep wounds, lodged arrows and broken bones. See [[Villagers and inventory]] for thresholds and controls.

## Animal deaths

Pools spread underneath carcasses, scaled to the animal. Picking up, butchering or removing the body removes its pool. Bones have no pool.

[Joint motion](../../game/src/entities/wildlife/art/animal_fall.rs) drives the existing hunting and carcass chain. Horses and deer fold through hip, knee and hoof chains, with the lead pair and final lean selected by variant. Chickens and turkeys tuck their legs and dip forward. Hare deaths transfer to a nine-part carcass rig on the harvest tick. The ears follow the head. Durations are 1.05 s for horses, 0.84 s for deer, 0.58 s for turkeys, 0.46 s for hens and 0.52 s for hares. Saves restore settled remains. Contact uses the lowest posed mesh point on a local horizontal plane. These are procedural poses with no dynamic collision response.

The Library samples the same core falls. Cat, Truffle, Morel, pond animals and flying bird fallback poses are preview behavior only. Existing authored tracks take priority for Dunecoil. No new gameplay items or recipes.

Regression trigger - interpolating offsets separately from rotations can separate knees from shins. Reattach children to the parent pin after blending, then solve ground height. Check collapse_contact_and_links across 49 samples and collapse_ends_in_saved_pose after motion expires.

## Limb animation audit

Current models and motion code suggest these priorities. No animal assets or playback changed in the town gait update.

1. Ginger cat swings four rigid legs. Use Truffle's upper leg, shin and paw chains as a reference for planting paws during travel.
2. Hare has rigid front and hind limbs. Hock and paw articulation would help with push-off, tuck and landing.
3. Hen and turkey lack separate shins and feet on the existing models. Add those parts before tuning toe contact.

Courser and stag already have three segments per leg. Check their contact timing before adding joints. The eel already uses weighted skinning.

## Inherited settings

Open the In-game library card and expand Inheritance & overrides. Edit Horse to change Courser and Ashfall together. A local value takes priority. Select Inherit to follow the parent or Reset to restore the shipped rule. Save and restart Hearth. Wildlife controls apply to Truffle, Dunecoil, Piplet and Morel. Resident controls apply to Villager and Goblin. See [Hearth templates](../../game/definitions/README.md).

## Birds

Surface play creates 6–8 starter birds from the existing wildlife kit, including on loaded maps. New flocks start across shuffled map regions on dry ground when available. First departures are staggered over 3–33 simulation seconds. Birds rest for 18–42 seconds between local flights. A ground departure has a one-in-four chance to seek a nearby unoccupied crown, skipping the previous tree. After a tree stop they seek dry ground. Removing the tree cancels the perch. Sleep pauses the remaining wait so the flock does not launch together on waking. Saved birds retain their positions, routes, traits, health, needs and hunt marks on reload. A surviving flock keeps its saved members. Each migration check schedules the next one 0.28–0.519 settlement days later. One or two adult birds fly in from outside a shared map edge while fewer than 12 birds live here. Empty flocks get three. The saved bird_return_day prevents reloads from duplicating arrivals. A map with birds_seeded and an empty flock used to stay empty after old age. Check birds_enter_from_outside_while_flock_is_alive for the arrival and repeat schedule. A bird yields one meat and one feather. Flight is pass-through for ground navigation. The live animal can be clicked, hit and hunted.

### Tree nests
A mature female with a suitable male within 24 tiles chooses a tree. She flies to loose dry sticks within 30 tiles, takes one per trip and returns with it in her beak. Orders, zones, forbidden tiles and claimed stacks protect supplies. Two sticks form the base. A third delivery finishes a nest. Thrushes prefer leaf lining, sparrows prefer feathers and jays use sticks. One egg incubates for 0.45 settlement days and hatches on her return. The chick stays for 0.28 days. Select the tree or nest to see progress. Collect egg cancels hatching. Take empty nest becomes available after collection or fledging. Four sites and 14 birds including reserved births limit nesting. See nest_requires_returns_survives_reload_and_hatches_once.


Birds also forage from ripe fruit, mature trees, stocked feeders and growing zones. Jays favor acorns and pinecones, thrushes favor fruit and sparrows favor grain. A visited field can lose a newly sown seed or one loose seed from the last harvest. Completed scarecrows deter these visits within eight tiles. Food is visible at the beak and the bird releases a real seed on the next flight. Flight can also shed a feather or drop a carried twig when startled.

Thrushes can line the third layer with a leaf and sparrows favor a feather. The first two layers still require sticks. An empty nest remains collectible before decaying into its supplies. A dead parent drops carried material and any unhatched egg. Its empty nest stays for 0.6 settlement days. Nests remaining after egg collection or fledging decay after 1.2 settlement days.

### Land arrivals
Each half-day boundary gives a seeded 75% chance of a land visitor when the herd and roaming land population total fewer than 36. [arrivals.rs](../../game/src/entities/fauna/arrivals.rs) probes clear dry routes from the perimeter. Herd animals walk to an inland home. Hares, cats and eligible registered walkers take an inward step before normal roaming. If no safe entrance exists, the visit is skipped. Check dry_edge_only_and_bounded_clock_arrivals.

## Registering animals

Publish a validated single-animal model with the Animals category in Game/cards.json or a valid Game/motion body profile. The game reads named motion tracks when provided and uses model bounds for unrigged animal cards. A placed living animal gets a personality, needs, sleep, inspection, hunt orders, health, breeding and death through town_fauna/creatures.rs. The old hare_life save field loads as animal_life. Decorative copies stay scenery. Riding, flight, swimming and species-specific attacks require their movement or combat profiles.

When an animal is visible but has no actions, check creature_kind, registration, decor and floor eligibility. Verify the animal has a Needs tab, sleeps when stationary at night and offers exactly one Hunt now action. The registered_animals_inherit_needs_sleep_and_hunt_eligibility regression checks the discovered profiles. Hunt marks track movement and are rechecked on completion.

## Placed creatures

Use World → Animals. Place on open ground and run the town clock. Newly published profiles load with the library at game startup. No setup is needed per placement. Dry residents avoid water. Courser and Ashfall can wade and swim. Snake, cat, mushroom and slime use their own travel clips. Wildlife keeps the last completed map tile across a reload. Movement checks terrain, moving stock, reservations and static obstacles. Oriented body bounds follow facing and position, with a separate gravity step for drops. The preview catalog can also show actions such as combat and collapse.

Place an eel on a clear water tile surrounded by eight water tiles, all at least two depth units deep. The spawn uses the river rig and responds to splashes. A goblin uses the settler brain. Select the goblin and press K to enter or leave direct control. It starts with a staff weapon and uses a two-hand thrust and sweep. Ground-level Courser and Ashfall placements join the saved herd when simulation runs with a villager or during direct control. Decorative copies stay scenery. Both horses support riding, feeding, tying and carts.
[[Villager routines]] Ãƒâ€šÃ‚Â· [[Controls]] Ãƒâ€šÃ‚Â· [[Villagers and inventory]]

Once the clock runs in a settled map, look for a horse, two carts and a feed trough near the first villager. A second horse, chickens, turkeys and deer appear on clear land. Crowded maps can fit fewer animals. The herd and carts save with the map. Reloading leaves the rider on foot.

## Movement

Deer, horses, turkeys and chickens follow gravity on drops, wade in shallow water and paddle at species-specific depths. Bank clearance is measured from the waterline. The launch still covers the submerged part of the body. Free animals blocked at a cliff search for a reachable dry exit, and returning stock continue across water before waiting for a handler. Workshop quadrupeds check their whole footprint against the waterline and launch at the edge so a slow approach cannot consume the jump. Check raised_bank_uses_waterline_for_route_and_takeoff and quadruped_leaps_from_deep_water_onto_a_raised_bank. Hares hop between neighboring tiles, paddle across channels and pause for hunting reservations. Their last landed tile is saved.

Hitched teams can ford rivers. Horses swim at their usual depth. Each cart adds resistance as its wheels sink, even after the horses reach the far bank. Heavy cargo makes the cart ride lower, and a second horse shares the pull. The cart settles under buoyancy and damping, with a wake while moving. Bridge decks stay dry. Hitch up on land and look for a low bank to climb out.

If construction covers a free horse, the simulation moves it to nearby open ground and resets its grazing spot. A blocked trough no longer stops grazing. The Market regression and the optional HEARTH_HORSE_FIXTURE test cover recovery and riding. Free horses take short walks near home between grazing pauses. Tied, resting and hitched horses stay put until released, rested or driven. A placed horse used to bypass the mount menu because it stayed in scenery or ambient wildlife. Keep one saved animal per placement. Check `placed_horses_roam_mount_ride_and_reload` for movement, selection, save and riding regressions.

Run `--build --test-town --horse-review` for the E prompt, mounted travel and dismount on both models. Keep paused maps without horses unseeded until play so starter stock does not obstruct movement.

## Handling a team

Select a villager and press K. Walk within 2.8 units and point at the horse to see its food, water and rest levels. The centered menu starts on Mount horse. Scroll to feed, hitch or ride a connected cart. Point away to zoom again.

| Input | Action |
| --- | --- |
| `E` | Use the selected action on the pointed horse or cart. Point at your mount and press E to dismount |
| `]` | Alternate nearby mount or dismount shortcut |
| `Backslash` | Hitch the nearest free cart within 3.65 m of the horse or the last cart. Press again to add another |
| `Shift+]` | Drive from the front cart bench after hitching |
| `Shift+Backslash` | Release the rear cart. Step off the bench before detaching that cart |
| `WASD` and `Shift` | Steer and move. Hold either Shift to gallop. Unloaded speed is 11 m/s versus 4.1 normally. Low food, water or rest reduces both speeds by up to 35% and never disables Shift |
| `L` | Manage storage, including cart crates |
| `[` | Give an apple to a hungry horse or grain to a hungry chicken, or top up a nearby trough |
| `K` | Leave direct control and dismount |

Mounted horses and their teammates lengthen their stride as they accelerate. At 11 m/s the four-beat gallop runs at 2.27 strides per second, with one saddle bounce per stride. Cart wheels still turn with actual travel.

## Wagons, harnesses and tethering

Point at the exact dray to select **Hitch cart**. Only the rear cart in a train offers **Unhitch cart**. Point at an unhitched dray and choose **Build covered wagon** to convert it. **Fit iron wheels** reduces the rolling resistance from that vehicle and its cargo by 23 percent. Conversion and wheel upgrades currently cost no materials. Building each crate still takes two wood in [[Storage]].

| Vehicle | Horses | Empty load | Crates | Storage slots |
| --- | --- | --- | --- | --- |
| Dray | 1 | 85 kg | 4 | 80 |
| Covered wagon | 2 | 205 kg | 12 | 240 |

Bring an untied horse within 3.65 m of the covered wagon and a second free horse within 6 m of the first. Choose **Hitch two horses** on the wagon or on the lead horse when the wagon is its closest free vehicle. The terrain must accommodate the partner and both axles. A wagon travels alone. **Ride cart** from either horse uses the bench. Both share the effort and the less fit horse sets the pace. Unhitch before converting back to a dray, then remove extra crates until four or fewer remain.

**Tie horse** is available on an unhitched horse within 2.8 m of a ground-floor railing, fence post or lamp post. The lead stays visible. Choose **Untie horse** before riding, hitching or letting it seek the trough. Removing the anchor releases the horse. Harnesses, reins and leads follow the moving rig visually. They do not simulate collisions.

The riding prompt shows the combined load. Heavier loads slow the team and use up more energy, food and water per metre. Allow room for wide turns. The horse slows its steering as the drawbar bends and keeps pulling through tight corners. If the way ahead is blocked, the team can pivot together when the axles have clearance. Each drawbar bends up to 60 degrees. A cart can stop the team if its axle hits an obstacle. Riding uses outdoor tile checks. An unhitched horse can swim and automatically jump up banks. Use the regular jump key in the saddle for a manual jump. The rider leans forward with the saddle as the horse lifts its shoulders, folds its front legs and gathers its hind legs. The front hooves reach forward on descent. The knees absorb contact over 0.21 seconds as the stride resumes. Jump height and travel still come from the movement simulation. Teams can descend ledges and ford rivers. The horse drops first, then each cart falls under gravity when its axle clears the edge. A dray pitches toward its hitch. Buildings and uphill steps above half a metre still block travel. Dismount for combat, windows and stairs.

## Care and hunting

Horses and chickens seek the trough by an outdoor route. Leave the path open and unhitch a waiting horse so it can feed itself. One grain adds up to three portions. Keepers refill water and use available grain when supplies run low. Water refills are free. Horses recover energy while standing and sleep at night. Wild game browses for food and moisture.

In Colony, enable the desired species for a hunter. The hunter reserves a nearby target, approaches it, and processes it on site. The hunter carries meat back and leaves other materials at the kill. Deer yield seven portions, turkeys four and chickens two. Colony hunters leave horses alone. This system uses tracking jobs. New species do not reproduce or respawn after hunting.

## Apple trees

Plant one apple on nearby open grass using the same wheel and E as berries. A seedling grows to a young tree after 60 simulation seconds and a mature tree after 120. Small green apples appear at 180, turn gold at 240 and ripen red at 300. Tap E to pick three apples over 2.5 seconds. The tree stays full size and produces another ripe crop after 180 seconds. Build > Trees > Tree offers a ripe Apple tree. Library > Tree > Variants shows its stages.

## Growing berry bushes

Plant one red berry, blueberry or blackberry on nearby open grass with E. Choose among carried varieties with the wheel. The two-second action rechecks occupancy, terrain, reach and inventory before spending one berry. A seedling grows into a young bush at 60 simulation seconds and reaches full size at 120. Small fruit appears at 180 seconds, growing fruit at 240 and ripe fruit at 300. The first two stages cannot be searched for sticks. A mature bush can be cleared, including the unripe crop. Harvesting ripe fruit leaves a mature bush with the same variety. Subsequent crops follow normal berry regrowth.

Build > Trees > Bush offers the three ripe varieties. Library > Bush > Variants shows each model and its growth states. Planted types persist when moved or saved. Wild bushes still choose their fruit by location.

Completing a stick search topples the bush. Loose leaves and twigs settle briefly before fading. They are visual debris only. Picking berries preserves the bush. Preview Search on Bush or any berry variant in the Library.

## Hunting and gathering
- Aim within 1.35 units and tap E. The 2.5-second search bends the villager toward the bush and rustles the leaves under a gold progress bar. E again, movement or jumping cancels without a roll.
- Bare or unripe bush searches clear the whole bush. The roll gives nothing 25% of the time, one stick 50% and two sticks 25%. Full pockets route finds to worn bags, then the ground. The colony removal pass skips axe drops for hand searches.
- A bare bush rolls a one-in-three chance of starting fruit each simulation minute. The first check is staggered across bushes. Small green and larger peach clusters each last one minute. Ripe red berries, blueberries or blackberries stay until picked. Tap E to pick two and keep the bush. The same location regrows the same variety. Growth and inventory persist through saves.

While controlling a villager, movement sets facing and attack direction. Stop to turn and aim with the cursor. Tab opens Items, Z toggles Colony and K returns to editing. Hold right click to guard against incoming frontal arrows. Drag with the middle button to orbit. Release guard to attack. Use the axe in slot 1 or sword in slot 3 with left click. With the bow in slot 2, hold left click to draw and release to fire.

- Aim at an animal and attack. A red flash confirms damage. On a fatal hit the legs fold, the body rolls onto its side and the head settles. Chickens fall in 0.46 seconds, turkeys in 0.58, deer in 0.84 and horses in 1.05. Reloading shows the settled pose. Press E or use Nearby to collect the whole carcass. Leave it where it fell or drop it from Items, stand close and strike with the axe (slot 1, left click). Pick up the results separately. Ground remains turn to bones after two game days.
- Aim at a frog, fish, perch, koi or turtle within 2.25 units and press E from shore or while swimming. A successful catch removes that individual from the map across saves. Drop it on land to clean it.

| Game | Axe hits | Meat | Other drops |
| --- | --- | --- | --- |
| Deer | 3 | 7 | Hide, 3 bones, fat |
| Horse | 3 | 9 | Hide, 4 bones, fat |
| Turkey | 2 | 4 | Feathers |
| Chicken | 2 | 2 | Feathers |
| Hare | 2 | 3 | Hide, 1 bone |
| Turtle | 2 | 2 | Shell |
| Koi | 1 | 2 | Fat |
| Perch | 1 | 2 | 1 bone |
| Fish or frog | 1 | 1 | None |

- Strike a skeleton with the axe. Point at the fragments and press E to take three bones into the pack, or use Nearby to take one or all.
- One axe hit clears a bush and drops two sticks. Three hits fell a Tree, Maple, Pine or Fir and drop two logs. Aim at a loose item and press E to take it. Strike a log with the axe to scatter four planks and two sticks, each collected separately. Planks count as wood for storage and building crates.
- Tab shows Logs, Planks and Sticks in normal backpack boxes. Click a Nearby wood stack for one piece or Shift-click for the whole stack within 2.25 units. No aiming is needed. On the items page press P to split one carried log into four planks and two sticks.
- Open the pack with Tab. Press B on the items page or drag a bone onto a stick to spend one of each for three arrows. These stack with ordinary arrows.
- Point at the trunk of a Tree or Maple and press E for an apple. Each tree replenishes one apple per game day. Feed horse appears when the horse is hungry and the controlled villager has an apple.

## Verification

The tests in [town_fauna.rs](../../game/src/entities/fauna/mod.rs) cover filtering and reservations, persistence, portion accounting and night rest, a route around a fence, cart loads and bench controls, river crossings, bank exits, hare hops and saddle jumps. The wagon cases cover clearance, pairing, removal, 12-crate storage, directed hitching, iron wheel resistance and tether release. [wagon.rs](../../game/src/entities/fauna/wagon.rs) contains the menu and formation rules. Check [town_player.rs](../../game/src/entities/player/mod.rs) for input and [town_fauna_art.rs](../../game/src/entities/fauna/art/mod.rs) for gait and wheel animation.

Bush search regression checks. If two sticks exceed starter pocket capacity, try worn bags before dropping the entire stack once. Check bush_search_removal_and_loot_survive_reload and bush_search_full_pockets_drop_once. If shoulder rotation shortens the leading reach, turn that shoulder forward. Check bush_search_reaches_with_both_hands_then_recovers.

Route regression. Adult livestock chasing mates across work areas could block stair access and cancel fishing trips. Pair them locally within five metres. Check fishing_off_allows_direct_order_and_walks_to_both_stores_before_cast, mining_full_block_then_three_flights_and_second_level_base and mining_two_levels_keep_surface_paths_and_separate_work_faces whenever social movement changes.

The starter clearing has no trough. Free livestock there forage for food and moisture. Check tamed_game_can_survive_the_meadow_without_troughs. Run --build --test-town --settlement-review --animals-review for the Wildlife panel and Hunt button.

Click a name, stats or activity in Wildlife or Herd to close the list and center the camera at the current animal position. Hares use their mid-hop position. Zoom and orders stay unchanged. The --animals-review replay clicks Hunt, then the marked row, and captures target/animal-focus.png.

## Pastures and pens

Choose Zones > Animals or Animals > New pasture. Paint dry tiles with the brush or rectangle. Inspect, expand, shrink, recolor, hide or remove the area like other zones. Pastures never accept stockpile deliveries. Inspect shows whether the pasture is open or enclosed and how many animals are assigned.

Under Animals > Herd, click the Zone button to cycle through compatible pastures and back to unassigned. Horses and tame deer accept open pasture. Chickens and tame turkeys need a pen for assignment and breeding. Surround the interior with fences, palisades or walls and leave a gate for entry. Gates contain roaming stock. Assigned animals walk through the center of a gate while returning. No path means the animal cannot reach the area. Pen open means the perimeter broke. Repair it to resume automatic return. A tied, hitched or ridden animal waits for release. Offspring inherit the assignment and need room to spawn. Removal clears assignments and leaves animals alive.

The --pasture-review settlement replay covers the Zones tool, pen inspector, Herd assignment and arrival. Tests cover freehand extension, saved assignments, shrinking and deleting, legacy stockpiles, gates and broken perimeters.

## Leading stock

When an assigned animal is outside its pasture, an available pawn with herd care enabled can fetch it automatically. Select a pawn and right-click the animal for **Lead to pasture**. The pawn approaches the animal before a curved lead appears between their glove and its head. They walk ahead on the gate route and slow down to keep the animal close. Arrival, cancellation, broken pen, changed assignment or loss of the animal releases the lead. Assignments persist on reload and handlers replan. If nobody can take the job, livestock retain independent return after a short wait of up to 20 simulation seconds.

The existing leadline mesh is a visual part of the handling action. No inventory rope is consumed. Check automatic_and_direct_escort_attach_only_at_pickup_and_release_inside, large_stock_can_be_led_through_a_gate and escort_cancels_on_reassignment_and_reload_releases_the_line. Run --build --test-town --settlement-review --lead-review with optional --lead-bird to inspect the walking and release frames.

### Squirrels
Squirrels can arrive from dry edges and share the creature Bio, traits, sleep, movement, aging and hunting systems. Select one to see its activity. A squirrel takes one loose seed at a time and carries it for several hops before burying it on unclaimed soil. After about five sixteenths of a day it retrieves most caches. One in three remains forgotten and can sprout. Cargo and buried seeds survive a save. The squirrel uses the nine hare joints with shortened ears and six tapered tail tufts.

Eels chase the nearest living pawn within five tiles in open water at the same water level. Each eel can bite for 15 base damage every 1.5 seconds. Bridge decks protect crossings. Fishing lures take priority for the targeted eel. Select a villager, right-click a visible eel and choose **Hunt now** to strike it from a reachable bank with a spear, sword, axe or bow. Hunters with Hunt enabled also seek nearby eels. A swimming pawn fights back against an eel within five tiles. A kill marks the eel caught and yields Whole fish.
