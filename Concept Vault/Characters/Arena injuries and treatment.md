# Arena injuries and treatment
[[Character guide]] · [[Practice rival and zombie waves]] · [[Character rigs and equipment]]

## Using bandages in Game and Arena Survival

With bandages in hand, left-click once to treat your strongest bleed without opening Health. Keep the bandages equipped until treatment finishes. Switching items interrupts treatment. The inventory action **Treat injury** still uses the Health panel. Keep it open for that action. Stand still for arrow removal or stitching. Dressing takes 1.2 seconds and consumes one bandage on completion. Remaining bandages stay equipped in the same hotbar slot until the last roll is used. Repeat for additional wounds or hold F in Health. Right-click or taking damage interrupts treatment. Check treat_item_stitches_and_dresses_one_bleed_without_holding_a_key and packed_ammo_and_bandages_are_consumed_once.

Arena uses the town rig. For self-dressing, town_pack passes the active wound joint and elapsed fraction to Player.dressing. town_land::bandage_pose moves the arms and torso while preserving gait. Check that the roll changes hands for a right limb, then clears on completion or cancellation. The practice yard uses pose::tend separately.

Health marks active bleeding in red and other untreated injuries in amber. Linen wraps show treated areas on the portrait. If another wound on the same limb still bleeds, the wrap stays visible and the row still says BLEEDING.

## Injury rules

[health.rs](../../game/src/combat/health.rs) defines `LABEL`, `MAX`, `armor_slot` and `wound`. Humans start with 100 HP and 100 blood. Zombies start with 52 HP. Local part health is separate. Zero HP, blood, torso health or head health is fatal.

| Joint index, left then right where paired | Part | Maximum each | Armor |
| --- | --- | ---: | --- |
| 0 | Torso | 100 | Chest |
| 1 | Head | 60 | Helmet |
| 2, 5 | Upper arm | 40 | Chest |
| 3, 6 | Forearm | 36 | Chest |
| 4, 7 | Hand | 26 | Gloves |
| 8, 11 | Thigh | 48 | Legs |
| 9, 12 | Shin | 40 | Boots |
| 10, 13 | Foot | 30 | Boots |

## Armor durability

Fresh armor absorbs three covered hits. The third breaks the piece and the next unguarded hit can wound the exposed part. To salvage armor, aim for an uncovered zone. See [[Practice rival and zombie waves]] for enemy drops and [[Character rigs and equipment]] for wear on the model.

## Trace a hit

1. [melee.rs](../../game/src/combat/melee.rs) picks a living target under the cursor, rejecting intervening scenery. At impact the point must be within 1.62 for an axe or 1.04 for a fist, measured from one unit above the player's root, with a horizontal facing dot product above 0.55. Base damage is 26 or 10 times melee strength. [archery.rs](../../game/src/combat/archery.rs) uses 7 + 26 × shot power for human targets.
2. Guard above 0.5 blocks standard melee and arrow impacts. [waves.rs](../../game/src/combat/waves.rs) adds a facing check for zombie strikes. Despite its name, `absorb_arrow` handles all three attack paths. A covered hit consumes one durability and blocks all damage. The third hit on a fresh piece still blocks, then clears its gear bit and slot.
3. For damage reaching `wound`, any remaining protection multiplies raw damage by 0.72. Damage rounds to an integer with minimum one and reduces both local and total HP. Blade and arrow hits on zombies have special rules in [[Practice rival and zombie waves]].
4. Limb severity sums the missing fractions of all three parts on that side, capped at one. Walking scales by `1 − 0.58 × √worse_leg − 0.24 × better_leg`. Draw strength is `1 − 0.56 × right_arm − 0.44 × left_arm` with a floor of 0.18. Melee uses `1 − 0.61 × right_arm − 0.20 × left_arm`.

## Stop bleeding

The Yard and settlement share [injury types](../../game/src/colony/health.rs), blood rates and falling drops. Add the rates of all open wounds. Each starts at (0.65 + 1.25 × intensity) percentage points per second. Multiply by 0 for bruises, 0.25 for cuts, 0.8 for bites, 0.9 for lacerations and 1 for punctures or deep wounds. Stitches leave 30% of the original rate. Pools from drops spread and merge on the ground, then clear after 45 seconds without a new drop. A separate pool spreads beneath and around each dead body. It persists until the body is removed or recycled. In town the pool follows the body on reload and respects floor visibility. Check corpse_pools_track_bodies_and_survive_drop_expiration.

Open Health with **H**. The Yard uses [care.rs](../../game/src/editor/build/care.rs). Pull any arrow first (0.65 seconds). For deep wounds stitch first (3 seconds), then dress (1.2 seconds). Drag a bandage to the limb once per step or use quick treatment. Only dressing consumes a bandage. Pulling an arrow recovers it or drops it if the pack is full. Cuts have one 70% chance to clot after 10 seconds. Dress a cut early or if bleeding continues. Bruises heal in 20 seconds. The rival waits on small cuts unless blood falls below 65% or total blood loss reaches 0.5 per second. Walk at reduced speed while dressing. Movement interrupts extraction, stitching or splinting. Taking damage interrupts care. See [[Villagers and inventory]] for town controls and animal care.

One bandage stops that wound's loss and restores up to eight local and eight overall HP. A six-second mending timer adds one overall HP per second while total loss is zero. Dressing does not refill blood. Check `bleeding_stops_only_after_dressing` and `injury_is_local` when changing care.

## Fractures

A limb hit dealing at least 19 damage can also break the bone. Fractures do not bleed. The fracture penalty reduces arm or leg function until the bone heals. Target the fracture using the dressing control. Stand still for 2 seconds. A splint uses one stick and one bandage at completion, reduces the penalty and heals the fracture in 30 seconds. Fresh Yard players and rivals get two sticks. Saved stick counts persist. Dropped sticks use the existing loose stick from boards.glb.

## Health panel startup

If startup panics in hud::build::setup with duplicate FocusPolicy, check the injury caption in hud/build.rs. The label helper in hud.rs already supplies FocusPolicy::Pass. Keep only one per bundle. Verify by launching Hearth normally with stderr captured and checking that the menu stays open. Compilation alone misses duplicate components.
