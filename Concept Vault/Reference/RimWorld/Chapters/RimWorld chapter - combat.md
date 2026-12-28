# Combat, from target to injury

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/combat.html)

One attack passes through several separate decisions. Can the attacker act? Can it reach or see the target? Does the hit roll succeed? Does cover intercept the shot? Which body part is struck, and how much damage gets past armor? Downing comes after that chain.

Keep the rolls separate. A displayed hit chance does not predict damage or downing by itself. A hit may strike cover, armor may reduce or deflect its damage, and an injured pawn can keep fighting.

## Choosing a target

Attack target search filters candidates through target validity, faction and attack reach. Reachable melee search has separate handling for bashing doors and fences. A target that is visible or nearby may still fail the search because it cannot be reached under the current danger and traversal rules.

Combat jobs can also be directly ordered. Weapon verbs check their own range, target, line and cooldown when they run. The AI target search and the weapon's shot check are distinct, so a selected target can become invalid before firing.

## Ranged shots

The estimated direct aim chance combines shooter and distance, equipment, weather, gas and target posture. The standard-target aim chance is then adjusted by target size. Total estimated hit chance also multiplies by the chance of passing cover.

For example, if aim chance after size and posture is 60% and the combined cover block chance is 50%, the estimated overall hit chance is 30%. This is a calculation example, not a promise of a particular shot outcome. The projectile can miss or be intercepted by a cover object.

Cover is evaluated from cells adjacent to the target along the shot. Multiple cover chances combine progressively. A target definition can disable cover benefits. Some verbs can go wild and redirect a shot away from its intended aim. Gas can reduce aim independently of physical cover.

After a projectile launches, its impact determines the struck thing and damage. A bullet intercepted by a wall or piece of cover does not injure the pawn behind it. Shot accuracy and the cover object's own damage are separate results.

## Melee

Melee attacks use attacker hit chance and defender dodge chance. A successful attack applies weapon damage tools, with a random damage amount from 80% to 120% of the adjusted base amount. Tools can add damage types and extra damage instances. Melee weapons and natural attacks can therefore produce multiple injury effects from one swing.

Outdoor light and indoor lighting offsets can modify melee hit or dodge stats. A pawn that misses is distinct from a pawn whose attack is dodged. Both outcomes deal no ordinary weapon damage.

## Armor and body parts

Damage is applied to a body part. Armor checks clothing that covers that part and the pawn's own armor rating for the damage type. Armor penetration is compared with those ratings. Metal armor can deflect a hit or diminish it, with distinct combat log outcomes. Damage types without an armor category bypass this armor-rating path.

Injury damage can propagate to other body parts for damage types and amounts that permit it. Fragmentation thresholds and randomized propagation ranges influence which parts receive damage. A single projectile can therefore create more than one injury.

## Downing and death

Being hit is not the same as being downed. Injuries reduce health and can damage capacities. Pain, consciousness, blood loss, shock, missing parts and the pawn's overall health state affect whether it remains able to act. A pawn may be incapacitated before every body part is destroyed. Conversely, a wounded pawn may remain standing.

Damage workers also handle special cases, including damage immunity settings for player faction pawns, part destruction, damage propagation and death notifications. The exact downing threshold depends on the resulting health state and capacities, so a single damage number cannot describe all targets.

## Practical example

A shooter aims through a doorway at a pawn behind a wall segment. First the attacker needs a valid ranged target and a legal shot line. The estimated aim is reduced by distance, equipment and posture. Cover contributes a separate block chance. If the projectile passes cover and reaches the pawn, a body part is selected. Apparel covering that part and the pawn's armor are checked against the damage's penetration. Injury can then spread. The pawn goes down only if the resulting health and capacities cross an incapacitation condition.

Verse.AI.AttackTargetFinder · Verse.Verb_LaunchProjectile.TryCastShot · Verse.ShotReport · Verse.CoverUtility.CalculateOverallBlockChance · RimWorld.Verb_MeleeAttack.TryCastShot · RimWorld.Verb_MeleeAttackDamage.DamageInfosToApply · Verse.ArmorUtility.GetPostArmorDamage / ApplyArmor · Verse.DamageWorker_AddInjury.ApplyToPawn / ApplyDamageToPart

## One armor layer, three outcomes

Subtract penetration from armor rating and floor at zero. A rating of 0.8 against penetration 0.2 leaves 0.6. A uniform roll below 0.3 cancels the damage. From 0.3 to below 0.6 it halves damage with randomized rounding, converting sharp damage to blunt. The remaining 40% passes this layer at full strength. For 20 incoming damage that means 0, 10 or 20 before further checks. Apparel itself can take damage.

The downing test checks pain shock, whether the pawn can stay awake, and whether a normally mobile pawn can move. Some life stages are always downed. Death has separate checks for lethal conditions, required capacities and effects that prevent death.

Verse.ArmorUtility.ApplyArmor · Verse.Pawn_HealthTracker.ShouldBeDowned / ShouldBeDead

## What remains uncertain

These notes come from static inspection of the installed Assembly-CSharp.dll. They describe code paths and formulas, not measured combat outcomes. Weapon definitions, pawn stats, DLC and mods change inputs. Full numeric injury propagation and every incapacitation condition still require tracing additional health and capacity code, then confirming with controlled in-game tests.
