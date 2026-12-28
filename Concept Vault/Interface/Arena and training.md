# Arena and training
[[Interface guide]] Ã‚Â· [[Villager and item panels]]

## Arena Survival

With the Hand slot empty, aim at a nearby enemy and press **left mouse** or **J** to punch. Hold to repeat. Punches have 1.04 units of reach and deal 9 base damage as bruises. Armor can block them.

Walking and sprinting through bushes or under tree canopies slows you to half speed. You can walk straight through trunks. The survivor sweeps foliage aside with free hands as nearby plants bend and spring back. Overlapping foliage slows you only once.

Successful ground pickups with **E** or Nearby trigger a 0.56-second bend, reach and recovery in direct control. Inventory updates immediately. Failed transfers leave the pose unchanged. Combat, swimming and vaulting take priority.

Open **Tab > Craft book > Build** for Game's survival build objects or **Production** for just the stations. Choose **Craft & place**, point at clear ground nearby, rotate with **R** and left-click to build. Stay still until the work finishes. Right-click cancels placement. Material and table requirements still apply. Admin tools and wall removal are separate.

Walk up to a finished station, point at it and press **E** to open **Production**. This panel crafts from your inventory and selected Nearby source. Only that station's recipes appear. A crafting bench also supports table recipes. A well fills cups. Losing access stops production.

Choose **Arena Survival** or press Z in the menu. You start bare and unarmed with empty pockets and no bags. Small settlements have 4–5 buildings and larger towns have 6–8. Look down side alleys for second rows of buildings. Each run generates new terrain as you walk in any direction. Trails lead to abandoned settlements and bridges cross winding rivers. The starting area has at least two settlements. Press **E** beside a body with loot, crate, chest, box or other storage furniture to open it in **Nearby**. Drag items into your inventory. Aim at a specific target to choose it. With no aimed action, E selects the nearest reachable source within 2.25 units. Empty bodies are skipped. **Tab** still opens general inventory. One cache is close to spawn and each settlement has two or three beside its roads. Look for bandages, food, cloth, weapons, armor and ammunition. Market chests on both floors receive separate supplies when the settlement first generates. Returning does not refill them. Tower and keep chests hold one piece of armor or three arrows.

Dark fog covers unexplored ground in both direct control and build view. Direct control uses the editor player sight cone and range. Turn or walk to uncover terrain. Walls and doors affect sight. Previously discovered ground stays mapped for the run. Panning the camera does not uncover new areas. Home resets exploration along with the world.

During direct control, the bottom HUD shows red apples for food on the left and blue drops for water on the right. Each icon holds ten points and drains from the top. Food and water drain at half the settlement rate. The center counts zombies killed across waves and roaming groups until you start a fresh run. Select food, a water cup or a canteen on the hotbar and left-click once per bite or 100 ml sip. Tab still offers Eat and Drink. Hover over a backpack in inventory or nearby storage to see its weight, cargo slots used, and the number and types of free attachment slots. Roadside and market chests hold one bandage and one other find. Three of nineteen equally likely finds are bags, including a waist bag, backpack and scout pack. Bread and water cups are possible finds.

The clearing shares starter materials with Game. The same crafting recipes, mining, deconstruction and resource costs apply. Each settlement has a crafting bench, sawbench, spinner and firepit. See [[Arena injuries and treatment]] for bandages.

Arena starts at 15:00. A full day and night take 16 minutes 40 seconds at normal speed. Wave timers still use simulation seconds.

Local groups guard settlements and trails immediately. After 60 seconds of simulation the first wave mixes Walkers, a Runner and a Crawler. Axemen arrive in wave two, Shieldbearers and Archers in wave three and Knights in wave four. See [[Practice rival and zombie waves#Arena Survival roster]] for counters.

Middle drag rotates and tilts the camera. Scroll to zoom. WASD moves, Shift sprints, Space jumps and C crouches with default bindings. Jump near a table and keep moving to cross it, or stop on the tabletop. Use Tab for inventory. Press K to release direct control and plan construction and assign work. Select a villager and press K to take control again. Use the wave button to stop or restart raids. See [[Camera and visibility]] and [[Practice rival and zombie waves]].

Resume from the pause overlay to continue the current run. Returning through Home starts a fresh Arena Survival or Fishing Hole, including a new rod and 24 bait at the pond. Choose Game to return to the original settlement. Neither practice mode saves progress. Older arena files are ignored.

## Combat and HUD

| Input | Result |
| --- | --- |
| WASD or arrows, Shift, Space | Move relative to the camera, sprint, dash. Use middle drag to orbit and wheel to zoom. |
| Left mouse or J | Strike at the cursor. With bow, hold to draw, watch power reach Full Draw and release to fire. |
| Right mouse or K | Guard or cancel a drawn shot. |
| 1Ã¢â‚¬â€œ5, Alt+wheel, Tab | Select a hotbar item or open [[Villager and item panels#Inventory and equipment]]. E responds to the nearby loot prompt. |
| V, 6Ã¢â‚¬â€œ0 | Toggle all owned armor or individual helmet, chest, legs, boots and gloves in order. |
| F | Enter or finish fortifying. C cycles Stakes, Braced wall and Open gate. R rotates the preview. Left-drag builds, hold X to erase under the pointer. Esc leaves the tool. |

Read HP and equipped armor count separately from **Blood** and **Loss per second**. The action line changes with the held item, construction, wound treatment or a depleted supply. Watch armor notices for broken pieces. If the HUD asks for focus, click the yard before testing combat. Opening inventory captures attacks but movement and simulation can continue.

## Treat a wound

1. Press H or click the portrait in Inventory. Turn the model by dragging. Click an embedded arrow to pull it before dressing that wound.
2. Drag a bandage to the injured limb or its row. Enter starts care for an eligible open wound, preferring the player, and closes the sheet. In non-live practice the rival can also qualify.
3. Stay still until progress finishes. Movement, a dash, guarding or damage interrupts care. Check for remaining blood loss after pulling an arrow. Apply a dressing if needed.

For quick care, close the sheet, select bandages and left-click to treat the highest-rate untreated player wound. Keep bandages selected. Watch the action line for interruption or recovery.

## Training layout

The developer-only yard fixture has a 14 Ãƒâ€” 11 fighting area with a 13 Ãƒâ€” 11 construction grid. Four two-section braced barricades leave both center lanes open. Each section blocks movement, melee and arrows. The live rival can smash through. Use F and hold X to remove sections. R outside construction restores the layout.

## Fortification durability

Stakes take two hits, a braced wall takes four and an open gate takes five. The gate reserves three cells and uses two post colliders so the middle remains passable. Test rotation with an approach through the center. These arena plans are separate from the town defense cards in [[Props and scenery]].

## Source and check

`main.rs` Ã¢â€ â€™ `play` handles movement, attack and reset. See `melee.rs` Ã¢â€ â€™ `pick`, `archery.rs`, `fortify.rs` Ã¢â€ â€™ `input`, `waves.rs` Ã¢â€ â€™ `wave_status` and `hud.rs` Ã¢â€ â€™ `update`. Portrait requests from `viewer.rs` reach `care.rs` Ã¢â€ â€™ `targeted` and `tick`. See `health.rs` for bleeding and `stash.rs` for inventory persistence.

Check R with F active first. The preview should turn without resetting the yard. Exit with Esc, verify the menu stays closed, then press Esc again to open it.

## Arena regression

Default livestock used to spawn a horse across the west lane and stop movement at x -1.90. Seed the team and carts at (-14, 10) with populate_at. Run --test-menu --arena-review to check travel past x -7, camera yaw and pitch, waves, inventory, editor and original map return.

## Hunger Games

Colony Manager and Hunger Games share the day length, base need rates, pawn injury and load effects, urgent wound treatment, melee reach and damage, direct-control crafting, storage, supplies and wildlife rules. Alder Clearing and Hunger Games draw from the same starting species. Terrain and map size affect placement and population. Existing saves retain their animals. Arena Survival keeps its longer day and slower food and water drain.

Bots use carried food and water. Check inventory with a stack of three apples. Checking for supplies must leave all three intact and eating once must leave two. Fighter.carried removes an item, so only use it for a transfer or payment. Match strategy, alliances, kits, traps and timed events remain specific to Hunger Games.

Choose **Hunger Games** or **H** from Home, then choose one of ten kit cards. The match uses Arena controls, equipment and survival systems. One player and 23 computer contestants start empty-handed on individual raised stone platforms 30 m from the center. A five-second countdown holds all contestants until the trumpet sounds. Camera orbit remains available. The 362 × 362 m fixed map has a central horn of crates, continuous mixed woodland from behind the platforms to the square map edges, work sites and two lakes. Full-condition armor lies on every approach at 21 m. Supply chests at 6, 80 and 144 m offer weapons, wearable gear and supplies. No random terrain generation, settlements, zombies or wave toggle.

The nearest chests from all 24 platforms are in the Cornucopia. Bots compare useful weapons, ammunition and missing armor with distance, nearby opponents, wildlife and health. They can rush the center, collect loose armor, withdraw upgrades, retreat or fight. Press E to loot intact storage. Crates and chests show a health bar on impact. Four axe or sword hits or five lighter melee hits spill the contents. Crates also drop two planks.

The minimap header shows the live contestant count, including the player while alive. The north-up minimap caches starting terrain and woods, with live player position, facing and safe circle. The gold center marks the Cornucopia. Red and orange patches mark active wildfires. At 5:00 after the trumpet wildfires ignite in six separate areas. Every nine seconds flames spread to nearby trees and brush without crossing water. Each site burns for 36 seconds and consumes its fuel. Heat damages nearby contestants and animals. Bots try to escape. Flames climb the trunks into the crowns. Embers, drifting smoke and light rise with them. Trees turn black, topple around their bases and settle briefly before burning away at 36 seconds. They share torch color, flicker, day/night power and 18 m light range, with reduced brightness where fires overlap. The nearest 18 fires within 85 m have active plumes. Effects are pass-through and solid trunks clear on burnout. Other contestants stay hidden.

Wolves and bears join the shared wildlife population in settlement, Arena Survival and Hunger Games. The native Library shows three-dimensional animal poses. Wolves hunt farther at night. Starting at 2:00 in Hunger Games, a pack of up to three wolves enters every two minutes. They spawn at least 16 m from survivors and pursue and flank living contestants. Only the two newest packs remain. Hunger Games also adds repeated migrations across the clearing, periods of increased aggression and drifting stinging swarms. Leave the cloud to avoid damage. Naturalists draw less attention and take half sting damage.

Opening performance | Keep the fixed simulation intact while limiting terrain patches and vegetation to a moving window around the player. Warm navigation during countdown. Read weapon availability directly from each bin instead of cloning its inventory every frame. Check that movement remains locked until GO, that camera orbit works, and that crossing the render boundary preserves loot and terrain edits. The start signal uses the existing sound setting. The session is temporary like Arena Survival.

**Tab → Bio** shows the rules, current kit, playstyle, and ratings for combat, survival, stealth, alliances and opportunism. Left and right arrows browse contestants. Ratings influence AI decisions. Four social strategists each pair with a neighboring opportunist. Armed followers stay near their partner. Within 12 m they share sightings, focus attacks and approach from opposite sides unless defending themselves in melee. Partnerships end at three survivors or 30 minutes. Bots scan all directions out to 18–26 m before stealth reductions and check sight lines before choosing a target. Concealment limits detection to 2 m until the existing late hunt. Archers back away from close attackers while aiming and sidestep when a partner blocks the shot. Faster pursuit and shorter attack cooldowns increase pressure without changing damage. Human movement remains under player control. **K** opens survival construction directly to prevent taking control of opponents.

**6** sets a snare with cloth, **7** sets a trip alarm with a rock, and **8** makes a brush blind with a leaf. Each also needs two sticks, or one for Trappers. Devices are pass-through effects at the user's feet. Snares hold for three seconds. Orange loops mark hazards and green loops mark player devices. A blind reduces detection while the contestant stays nearby.

The safe radius starts at 168 m, contracts after 15 minutes and reaches 1 m at 38 minutes. Outside damage intensifies at 37 minutes. The 25–40 minute duration is a tuning target. Last contestant standing wins. Player elimination ends the session and shows placement. Escape opens the existing return menu.

Source checks and compilation only. Match pacing, combat balance, card layout, device visibility, motion and frame rate still need in-game review.
