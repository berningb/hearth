# Character rigs and equipment
[[Character guide]] Ã‚Â· [[Arena injuries and treatment]]

## Town presentation

[town_land.rs](../../game/src/world/land.rs) keeps the original body, head, armL, armR, legL and legR frames. [town_stride.rs](../../game/src/visuals/animation/stride.rs) adds elbows, knees and ankles at runtime. Boots face +Z. See [[Villager running animation]] for Arena gait sharing, attachment rules and verification. Simulation owns travel.

`villagers` converts person position and heading into the building frame. On arrival at a reserved bed it switches the visual root to `sleep_frame` and uses `sleeping_pose`. The simulation position remains beside the bed. The cut level follows the bed while sleeping and `Town.stroll` adjusts picking. Check these before changing the save position to fix a visual offset.

`dress` rebuilds attachments when the gear mask or weapon changes. It matches the second and fourth underscore-separated armor name fields to pivot and slot. The bow follows the left forearm. Axe, sword, staff and bandage follow the right forearm. In town, carried_bow compensates for the display rotation so the string is above the grip. Player.draw drives the two-arm aiming pose. The town dress signature omits remaining wear. A damaged piece can look unchanged until it breaks.

## Town melee

Use the unmodified axe and sword pieces from HandWeapons in dress. Model +Y follows the shaft and +Z faces the axe edge. The right fist center relative to armR is (-0.011, -0.465, 0.011). Keep LootKit display rotations for dropped items. Applying them to held tools put the axe blade behind the hand.

In town_land.rs attack_pose drives the windup, overhead chop or lateral cut, then recovery. In town_player.rs aim samples the arc once as the swing crosses 45 percent remaining. LMB and J track the cursor on foot while moving or standing. The first ray follows the slope at contact. Recovery retains the strike direction. Lower rays reach small animals and logs. The nearest solid surface and closed openings limit the reach of each ray. Melee and swept arrow segments call town_harvest::impact before resolving farther actor hits. town_health.rs handles armor and wounds without spawning embedded arrows. See [[Controls]] and [[Villager running animation]].

In direct control the cursor steers facing while idle on the ground, guarding or drawing a bow on foot. Walking bow shots use the cursor ray through release without redirecting movement. Holding movement into an obstacle keeps your heading even at zero speed. Jump wind-up and flight ignore cursor turns, including if you release movement in midair. Walk backwards or sideways with right mouse held to keep facing the threat. Holding right mouse takes priority over Shift sprint. Release right mouse with Shift and movement held to resume sprinting. Middle-drag orbits. Hold right mouse on foot to interrupt a swing or draw, slow down and raise both arms. The guard pose leaves the legs on the current walk cycle. The right wrist turns an equipped sword or axe across the chest. Release right mouse to attack again.

A full guard reduces incoming arrow power by 80% within 60 degrees on either side of the facing direction. Armor and the fixed component of wound damage still apply. Rear hits retain full power. This mitigation only affects arrows striking the controlled villager. Training Yard uses its own guard rules.

Sword ID 11 uses slot 3 by default. A legacy pack receives one sword in a free slot when loaded. Keep the issue flag when dropping items so that a sword cannot replenish on reload.

## Items and persistence

Use **Tab** while controlling a villager or **Items** on a selection. [town_pack.rs](../../game/src/colony/pack.rs) uses `prepare` and `commit` with a separate Yard for inventory presentation. `Equipment` stores portable slots, condition, arrow and bandage counts, selection, gear and weapon. Colony resources live in `Person.bag` separately. New villagers pack their armor and bow and start empty-handed.

| Zero-based slots | Meaning |
| --- | --- |
| 0Ã¢â‚¬â€œ4 | Quick access |
| 5Ã¢â‚¬â€œ19 | Other pack slots. Condition travels with the item in slots 0Ã¢â‚¬â€œ19. |
| 20Ã¢â‚¬â€œ24 | Helmet, chest, legs, boots, gloves in that order. Item IDs 6Ã¢â‚¬â€œ10, gear bits 0Ã¢â‚¬â€œ4. |
| 25 | Hand. Axe 0, bow 1, bandage 4 or town sword 11. An empty slot produces weapon state 3. Arrows use ID 5 in the pack. |

`Equipment::load` checks IDs, selection, armor correspondence and wear range 0Ã¢â‚¬â€œ3. Invalid data falls back to defaults. Valid data derives gear from durability and weapon from the hand slot. Check [inventory.rs](../../game/src/items/inventory/mod.rs) for `starter`, `wear` and `swap_slots` before adding a new ID.

## Yard presentation

[art.rs](../../game/src/visuals/art/mod.rs) places parts and supplies armor finishes. [pose.rs](../../game/src/visuals/animation/mod.rs) uses `Part(owner, joint)` and `Gear` to animate and show the active rig. Body injury indices are listed in [[Arena injuries and treatment]]. Treatment changes hand presentation. [archery.rs](../../game/src/combat/archery.rs) coordinates arms and tackle. Embedded arrows follow the joint transform. Zombies branch to `undead_pose` and `crawl_pose`.

For regressions check `support_boot_stays_planted`, `sleeper_faces_up_with_head_at_pillow`, `villager_equipment_roundtrip_is_independent_of_arena`, `crawl_plants_alternate_hands_and_dies_prone` and `undead_stance_and_landing`. Compare the Items panel with the equipped person after closing it.

## Town clothing, livestock and draft teams

[town_fauna_art.rs](../../game/src/entities/fauna/art/mod.rs) loads the Sculta exports in game/assets. The matching editable sources sit beside each GLB under game/assets/models. Workshop Imports contains both forms. All measurements use metres. Sculta exports to +Y up, +Z forward.

- Croft uses the Workshop Smith Apron with linen panels, a pocket and straw hat. Burgh uses Pine Doublet with brass trim and a wool cap. The name picks the variant. A Workshop Villager replacement takes precedence. A helmet or chest piece hides the corresponding layer. Each half of the hem hangs from a waist pivot. The damped hinge responds to stride and riding. These panels have no cloth collision solver.
- Courser, Stag, Hen and Gobbler use three palettes per species. One deer palette omits antlers. The simulation drives heading and distance. A 1.42 m stride moves from a four-beat walk to paired diagonals. The lower leg meets the upper at an analytic knee and the hoof stays level. Check hoof_stance_is_planted_and_knee_meets for level-ground contact and loop closure. This test does not cover slopes, quick turns or collisions.
- The saddle pelvis is at 1.49 m plus the horse bounce. The cart bench uses 1.05 m at 0.54 m forward of the axle. Dray wheels turn with distance at 0.48 m radius. The deck shows up to four copies of the game crate. Manger water and grain disappear independently as stores run out.
- Cabinet and Closet use centred ground pivots for 1 Ãƒâ€” 1 and 2 Ãƒâ€” 1 footprints. Their doors, pulls and drawers are named Sculta parts. The furniture models are static.
- [town_land.rs](../../game/src/world/land.rs) updates Grain height from the crop order without recreating the terrain or resetting jobs. Empty plots keep 15 percent height for selection.
