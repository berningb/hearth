# Practice rival and zombie waves
[[Character guide]] · [[Arena injuries and treatment]]

## Practice

In [main.rs](../../game/src/main.rs) see `play`. **T** toggles live rival behavior. **B** switches axe and bow, cancels the swing and charge, and sets a 0.65-second wait. The live rival approaches at base speed 1.46, stopping within 1.1 with the axe or 5 with the bow. Attack attempts begin below 1.42 or 10 respectively. Base waits are 1.03 and 1.42 seconds. Hurt, recovery, retreat and treatment can delay the next attack.

If a fort blocks the direct line, the live rival closes in and switches to the axe at the wall to break through. Use B to reselect the bow.

The attack counter cycles through right forearm, left shin, torso, left forearm and right shin. The bow aims at a joint transform. An intervening collision can change the result. The rival does not request guard. In [care.rs](../../game/src/editor/build/care.rs) the live rival prioritizes exposed wounds over lodged arrows, then greater blood loss. It may back away for up to 1.65 seconds within 3.2 units before starting care. Successful dressing sets a three-second cooldown.

## Settlement waves

In Build, use **Initiate waves** next to the day/night control. During the day it shows the upcoming wave. During the night click **Stop wave** to disable future waves and clear the current attackers. The setting, night number, spawn count, timer and attackers save with the map. The night runs from 22:00 to 06:00, including midnight. Dawn clears living and dead zombies. The day/night skip uses the same boundaries.

[town_raids.rs](../../game/src/colony/defense/raids.rs) uses the existing villager rig, hand weapons and breakable armor. Undead do not work or accept player control. They spawn on dry open ground outside the horizontal light radii with half a tile of clearance. A fully lit search area causes a retry. They can enter light to pursue the nearest living settler, using the colony routes and shared guard and injury rules.

Night one starts with four unarmed zombies. Night two brings faster axe runners, night three adds breastplates, night four adds swords and helmets, and nights five through seven add legs, boots and gloves. Movement, damage and attack rate scale through night 15. The count rises to 20 by night 17. Spawn intervals shorten to two seconds.

### Crowd movement

When a column stalls on a kill or piles into one approach, check both pursuit and the final movement check in `town_raids.rs`. Player collision uses a separate path. Dead people leave no movement reservation. Living people keep 0.73 units of horizontal clearance. Zombies vary stride by up to 6% and break equal route choices using spawn coordinates. In `town_nav.rs`, pursuit tries a detour around nearby living people and moving zombies’ next steps, then falls back to normal routes for narrow passages. Blocked steps preserve the waypoint and walking distance.

Regression checks include `raid_crosses_dead_body_and_flanks_live_blocker` and `raid_column_spreads_to_separate_attack_positions`.

### Settlement defense

Uncontrolled settlers interrupt their jobs when a living zombie is within 12 units. They use their own armor from pockets or bags, retain a melee weapon or loaded bow in hand, and otherwise prefer a sword, axe or loaded bow. Hold-position villagers fight in place. Others pursue the nearest zombie. They stop defending after the last local threat or at dawn and resume normal planning. The player keeps manual control.

NPC melee aims at the torso and wears out chest armor. Equipped archers check for allies and clear lanes up to 10 units, spend real ammunition and launch normal town projectiles. Arrows can still intercept moving objects. Once out of ammunition, they switch to available melee gear. Gear stays equipped after combat.

Living zombies use the shared villager rig with pale green skin, dark hair, burgundy clothing, a forward lean, head tilt and a red downward marker. Only the eyes glow. Fallen zombies keep their colors and rest with limbs spread. The marker follows player visibility. Melee and arrow contact, including armor blocks, flash character meshes red for 0.18 seconds and refresh the four-second health display. Green bars indicate villagers and red bars indicate zombies. These timers do not persist in saves.

### Zombie outlines

[town_outline.rs](../../game/src/world/land/outline.rs) projects visible living zombies and their equipment into a silhouette mask. Green has priority for reachable zombies, even under the cursor. Red appears only when hovering an unreachable zombie or hovering a zombie in Build. Unreachable targets without hover have no edge. The check tests the cursor contact and torso, then uses the same melee swing angles, slopes and limits as actual contact for hovered targets (sword 1.72, axe 1.62). A bow assumes full draw and uses the existing 26-unit travel-aim limit or an unobstructed aimed shot. This is an aiming aid. Turning, charge and motion still affect actual hits.

Set HEARTH_UNDEAD_TEST to an existing capture directory for a short isolated --test-town replay. Frames 115 and 145 cover the night and day palette plus hover. Frames 210, 223, 235 and 250 cover no hover, near sword hover, distant sword hover and bow hover.

## Arena melee

Hold left mouse or J with an axe or sword for a diagonal cut, returning backhand and overhead finish. A fresh press after contact queues one follow-up. Each of the first two cuts blends back to ready over 0.16 seconds after its attack period. Starting within that interval carries the current pose into the next windup. Guard, weapon changes and loss of focus clear the chain. The existing weapon periods, strength scaling, reach and single damage sample at 0.45 remaining stay in town_player.rs. See MeleeChain and town_land.rs arena_cut. Window breaking, staff, NPCs and settlement swings retain their usual motion.

## Arena waves

Local packs spawn once per region outside the starting clearing, independently of waves, with four or five zombies per settlement and three per trail group. A sighting within nine units, close contact or a hit alerts the group. After twelve seconds without contact the pack stops chasing and pathfinding. Wave cleanup and the wave toggle leave local groups and their loot alone. The HUD counts wave attackers only. Check the initial population, benches and stocked caches in arena_uses_settlement_player_and_buildable_ground_beyond_old_yard.

In settlement raids and Arena Survival, a penetrating arrow to either leg or foot interrupts a zombie's attack. It falls over 0.78 seconds, crawls at 0.35 world units per second and bites at shin height. Armor absorbs hits before the injury check. The gold bar above health shows remaining durability across each attacker's original armor pieces, three points per piece. Unarmored waves show health alone. Check both ankles, boot breakage, interrupted swings, pursuit and reload with `exposed_foot_interrupts_zombie_and_crawl_survives_reload`.

Arena Survival uses the settlement simulation and town_raids.rs in daylight and at night. Wave one sends four attackers. Each round adds one up to twenty. After the last attacker dies, the next round starts after five seconds. Arena bodies and loot remain where each zombie fell, including when waves stop or the region unloads and returns. If the last kill disappears mid-fight, check round cleanup in town_raids.rs. The arena_rounds_restart_in_daylight_after_intermission regression checks position and single kill credit through restart and wave stop. Routes, light exclusion, gear, injuries, defenses and loot follow settlement rules.

### Arena Survival roster

Arena roles use the settlement rig and hit bones. They apply only to Arena Survival. Night raids keep their original wave loadouts. The wave notice identifies each arrival.

| First wave | Role | Threat and counter |
| --- | --- | --- |
| 1 | Walker | Slow pursuit. A penetrating headshot kills it. |
| 1 | Runner | Sprints for 1.3 seconds per 3.8 seconds of movement. Starts a fresh sprint after a swing or a non-disabling hit. Shoot a leg to stop the sprint. |
| 1 | Crawler | Starts prone, bites ankles and dies to a headshot. |
| 2 | Axeman | Breaks wooden barricades in three hits. Each swing lasts 2.25 seconds. Attack during recovery. |
| 3 | Shieldbearer | The Workshop Oak Roundshield blocks frontal arrows. Flank it or hit the feet to drop the guard. |
| 3 | Archer | Carries eight arrows. Needs a clear shot within ten units. Close within 2.4 units to interrupt its draw. |
| 4 | Knight | Sword and five armor pieces. Aim for exposed elbow and knee seams to bypass plate. |

A retreat during a Runner swing used to leave it stationary through recovery and consume its sprint timer. The Runner now pursues immediately while the attack cooldown continues. Check retreat before and after contact and a chest hit with `runner_chases_after_windup_contact_or_non_leg_hit`. Arena Survival uses the editor player sight cone, short awareness radius, sight range and wall and floor occlusion. Check `arena_turns_use_editor_sight_and_occlusion` and compare the arena with settlement visibility.

Wave four contains all seven roles. Subsequent waves rotate the order and repeat the roster to fill the wave. Shield collision follows the forward-facing board. The board is part of the guard pose and has no separate inventory slot. When checking changes, verify front, side and low shots, both joint seams, spent ammunition, palisade removal and path updates after the third swing.

## Legacy yard replay only

Press **Z** outside inventory and fort placement to change modes. `Yard::change_mode` rebuilds combat state while keeping player position, inventory, crates, fort and view settings. The rival becomes inactive in waves. **R** resets to practice. Death of the player or active rival schedules a restart after 1.25 seconds. An ordinary wave transition keeps the player's injuries.

[waves.rs](../../game/src/combat/waves.rs) starts wave n with the lesser of n + 2 and eight zombies around an ellipse. Initial positions shift away from the player if too close. Only the first n − 1 zombies, capped at seven, receive the wave loadout. Each equipped piece starts with three uses.

| Wave | Total | Armored | Loadout |
| ---: | ---: | ---: | --- |
| 1 | 3 | 0 | None |
| 2 | 4 | 1 | Chest |
| 3 | 5 | 2 | First helmet, second chest |
| 4 | 6 | 3 | Helmet and chest |
| 5 | 7 | 4 | Add legs |
| 6 onward | 8 | 5, then 6, then 7 | All five pieces |

`tick` steers toward the player with separation from nearby living zombies. Speed varies by variant and wave up to wave ten, with a leg injury penalty. A nearby fort obstruction or player distance below 1.15 can start a 0.72-second swing. At impact an obstruction takes the strike first. Otherwise the player must still be within 1.34. Guard must exceed 0.5 and face the threat with a dot product above 0.25. Armor gets the next check. An exposed strike deals 11 raw damage and creates a wound.

A penetrating arrow or blade uses `zombie_hit`. Head hits are lethal, torso hits deal 26, and leg or foot hits start a fall, cancel the first interrupted swing and leave the zombie crawling. Crawlers advance at 0.35 and alternate shin targets. Punches use ordinary wounds.

After the last kill, a five-second intermission precedes detaching lodged shafts, removing zombie wound records, salvaging gear and reusing slots. Check `waves_preserve_player_and_ignore_dead_targets` and `undead_arrow_rules`.


## Settlement defenses and orders

Melee undead following a route through a gate stop to batter it. Gate posts block the two sides of a three-tile entrance. The central lane admits residents. The third strike removes the gate during settlement waves. Attackers can still go around an exposed flank.


## Perimeter and breach recovery

After the first private home, Watch can plan walls alongside a housing lot in peaceful and hostile towns. It shifts gates to clear approaches and follows dry ground beside a narrow bend in a river. Villagers collect loose timber and mark trees on the planned line for chopping. One gate uses six planks and two sticks. A palisade costs three logs. Builders finish one section at a time. Enabling waves controls attacks independently of construction.

A copied settlement with waves off built a gate and palisade in 320 simulated seconds. For details see [[Roadmap#Settlement perimeter]].
