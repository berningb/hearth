# Character guide
[[Start Here]] · [[Source map]] · [[Verification]] · [[Villager running animation]]

This guide follows the native Bevy code in `game/src`. Start with the character's owner. A town villager can appear in the arena inventory screen without joining the fight.

| Character | Identity and initial state | Read next |
| --- | --- | --- |
| Town villager | A map object of kind Villager owns a `Person`. Direct control uses that same person. | [[Villager routines]] · [[Indoor routes and direct control]] |
| Yard player | `Yard.f[0]`, bow in hand, all five armor pieces, 12 arrows and eight bandages at initialization. | [[Character rigs and equipment]] · [[Arena injuries and treatment]] |
| Practice rival | Slot 1, axe, legs and boots. Starts passive. | [[Practice rival and zombie waves]] |
| Zombies | Slots 2–9, reused across waves. Each starts unarmed with 52 HP. | [[Practice rival and zombie waves]] |

## Identity across saves

Fresh towns start with two villagers. Add more through NPC → Villager. In [town_colony.rs](../../game/src/colony/mod.rs), `Person::new` assigns names by villager order, cycling through Rowan, Mira, Aster, Bryn, Fenn, Iris, Lark, Oren, Pip, Reed, Sage and Wren. A name can repeat. The first three specialize in chopping, farming and hunting respectively, then the pattern repeats.

The map saves name, origin, world position, heading, carried resources, needs, stay flag, skills and equipment. The next simulation tick reconstructs runtime behavior. Paths, bed reservations, door requests, active jobs, partial progress and possession are transient. Changing the object's x, z, level or yaw resets the person's placement and cancels work. Removing a harvested object can shift indices. Check selection, controlled index and bed references in `tick` before caching an index elsewhere.

[main.rs](../../game/src/main.rs) defines `Fighter` and `Yard`. [waves.rs](../../game/src/combat/waves.rs) assigns slots. Town work consumes no arena ammo and the needs loop has no wound or starvation death mechanic. See [[Design backlog]] for plans and [[Villagers and inventory]] for a short walkthrough.
