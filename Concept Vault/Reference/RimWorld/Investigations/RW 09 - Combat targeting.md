# Combat targeting

<!-- chains start -->
**Follow the simulation**

- [[RW 50 - Inventory and supplies#50.07|50.07 · How does a reloadable garment or equipment ability get new charges?]]
- [[RW 62 - Combat orders#62.02|62.02 · Does switching off Fire at Will disable all combat actions?]]
- [[RW 62 - Combat orders#62.03|62.03 · Why do pawns in the same drafted group take different actions against one target?]]
- [[RW 62 - Combat orders#62.04|62.04 · How does clicking a weapon gizmo differ from directly ordering a right-click attack?]]
- [[RW 66 - Shared caches and delayed work#66.07|66.07 · How can a distant hostile prevent automatic undrafting?]]
- [[RW 69 - Manned weapons and threats#69.01|69.01 · Why can a pawn accept the Man command but leave a gun unmanned?]]
- [[RW 69 - Manned weapons and threats#69.02|69.02 · How does manual mortar loading differ from automatic turret staffing?]]
- [[RW 69 - Manned weapons and threats#69.03|69.03 · What happens when shell settings change after a colonist has loaded a mortar?]]
- [[RW 69 - Manned weapons and threats#69.04|69.04 · Can an artillery target remain selected while Hold Fire is enabled?]]
- [[RW 82 - Targeting and injury#82.01|82.01 · Why does target posture affect the hit tooltip and projectile arrival at different stages?]]
- [[RW 82 - Targeting and injury#82.02|82.02 · What happens when a wild-miss trajectory would cross a nearby wall?]]
- [[RW 82 - Targeting and injury#82.03|82.03 · Why can a scatter tooltip differ from a forced-miss weapon's real launch distribution?]]
- [[RW 82 - Targeting and injury#82.04|82.04 · Why can smoke or broadshield apparel activate when a shot hits nearby?]]
- [[RW 82 - Targeting and injury#82.07|82.07 · How can a defender hold a shooting position near an ally instead of chasing?]]
- [[RW 82 - Targeting and injury#82.08|82.08 · Can collateral risk change automatic target selection before a projectile exists?]]
- [[RW 91 - Hostility and targeting#91.07|91.07 · Why can a blast affect a wall with no clear line to its tile, yet damage a large object only once?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 45 - Combat and environmental hazards#45.01|45.01 · Does a shield absorb the shot that breaks it?]]
- [[RW new 45 - Combat and environmental hazards#45.02|45.02 · Can shots escape a shield bubble from inside?]]
- [[RW new 45 - Combat and environmental hazards#45.03|45.03 · Why can a bombardment be intercepted without a projectile crossing the boundary?]]
- [[RW new 45 - Combat and environmental hazards#45.05|45.05 · Why can one spike trap produce multiple wound attempts?]]
- [[RW new 45 - Combat and environmental hazards#45.06|45.06 · When can ground supply a melee attack?]]
- [[RW new 47 - Expansion mechanics#47.01|47.01 · How does a persona weapon bond, and what blocks equipping it later?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - combat|Related chapter]] · 9 of 9 resolved

## 09.01

- [x] **Trace threat detection and target switching**

Shootable candidates are weighted by score. Distance costs up to 40 points, current aim at the searcher adds 10, and the same target attacked within 300 ticks gains 40. The usual candidate window is within 30 points of the best score.

An otherwise identical candidate eight cells farther away can still win the score comparison if it was the last attacked target and remains inside the 300-tick window. Eligibility checks still run before that bonus. With no penalties, an 8-cell target scores 52. An otherwise identical 16-cell target attacked within 300 ticks scores 84. Cover subtracts 10 times block chance, an adult noncombatant loses 50, a juvenile combatant loses 25, and a downed pawn loses another 50. Target priority multiplies the resulting score. The ordinary AI defaults to a 56-cell acquisition radius and a 65-cell retention radius. It loses targets that are destroyed, too far, unreachable, threat-disabled or stale by engagement time. It also runs acquisition while holding a valid target and can switch to a different result. Without a fresh candidate the retained target survives only when chasing is enabled.

**Sources**  
AttackTargetFinder.GetAvailableShootingTargetsByScore / GetShootingTargetScore  
AttackTargetFinder.GetShootingTargetScore and BestAttackTarget, AttackTargetFinder.GetShootingTargetScore and NonCombatantScore, JobGiver_AIFightEnemy.UpdateEnemyTarget, ShouldLoseTarget, FindAttackTarget

**Resolved** · Traced

## 09.02

- [x] **Compare drafted fire, automatic responses and hunting**

Drafted fire uses the pawn stance and explicit attack order. Enemy AI chooses a target and can issue a move to a firing position. Hunting is a job with a pursuit and corpse pickup phase.

Hunt requests a position within 95% of weapon range, then calls CastVerb with canHitNonTargetPawns false. Both move and attack steps have a 5,000-tick deadline from job start. An AI fight job can retain a legal firing position when it can hit the enemy and has cover or is within five cells. Hunter work instead starts a Hunt job against its chosen prey and the driver moves into range to attack the designated animal. A direct player attack can set a target outside the autonomous threat scan and still must pass attack availability and range checks. Wait_Combat checks adjacent threats for a melee strike before ranged fire. Ranged auto-attack requires enabled violence and a ranged-capable job and respects FireAtWill, then searches auto-targetable threats with line of sight from the current position. Disabling FireAtWill also cancels an active warmup. Hunting is a separate job against selected prey that can seek a firing position. Drafted attack orders explicitly pick a target via the menu.

**Sources**  
JobGiver_AIFightEnemy.TryGiveJob / UpdateEnemyTarget · JobDriver_Hunt.MakeNewToils  
JobDriver_Hunt.MakeNewToils, Toils_Combat.CastVerb, JobGiver_AIFightEnemy.TryGiveJob, JobDriver_Hunt.MakeNewToils, Verb.TryStartCastOn, JobDriver_Wait.CheckForAutoAttack, Pawn_DraftController.FireAtWill, JobDriver_Hunt.MakeNewToils, FloatMenuOptionProvider_DraftedAttack

**Resolved** · Traced

## 09.03

- [x] **Test line of sight at corners and partial cover**

Cell-level line checks determine if a shot is possible. Adjacent cover can then block part of the viable shot probability, independently of the legal line.

ShotReport only walks the shoot line for blind smoke when TryFindShootLineFromTo succeeds. Smoke then applies a 0.7 factor unless the weapon ignores accuracy maluses. The cover estimate multiplies the adjusted aim afterward. For a pawn the line finder tests the root before trying adjacent lean source cells. For a target thing it can also test its shootable footprint or lean cells. A blocked direct ray can therefore still yield a legal shot. Partial cover is a separate roll using 1 minus the product of the individual pass chances. Adjusted 30% and 20% blockers produce 44% total, not 50%. An open door has zero base block chance.

**Sources**  
Verb.TryFindShootLineFromTo / CanHitCellFromCellIgnoringRange · CoverUtility.CalculateOverallBlockChance  
ShotReport.HitReportFor, ShotReport.TotalEstimatedHitChance, Verb.TryFindShootLineFromTo, CanHitFromCellIgnoringRange, ShootLeanUtility, CoverUtility.CalculateOverallBlockChance, BaseBlockChance

> [!note]- Earlier observation
> A six-cell straight sight line passed, failed with a wall in its center and passed again after removal.

**Resolved** · Traced

## 09.04

- [x] **Measure range bands, darkness, weather and shooter skill**

The shot estimate combines range-dependent shooter accuracy, weapon accuracy, weather, gas and posture. Target size adjusts aim before the chance of passing cover.

The pre-size aim product adds the darkness offset, then floors at 0.0201. A nonstanding target at range 4.5 cells or beyond contributes a 0.5 posture factor. The final displayed estimate multiplies aim by pass-cover chance and clamps to [0,1]. The accuracy anchors are 3, 12, 25 and 40 cells. The assault rifle's listed anchors are 0.60, 0.70, 0.65 and 0.55. At 18.5 cells, those definition values interpolate to 0.675 before equipment and pawn conditions. The shooter factor compounds per-cell accuracy with distance, weather contributes a multiplier and darkness adds an offset before the floor.

**Sources**  
ShotReport.HitReportFor · VerbProperties.GetHitChanceFactor · StatDef ShootingAccuracyPawn  
ShotReport.AimOnTargetChance, ShotReport.FactorFromPosture, ShotReport.TotalEstimatedHitChance, RangedIndustrial.xml, VerbProperties.GetHitChanceFactor, ShotReport.AimOnTargetChance_StandardTarget and HitReportFor

**Resolved** · Traced

## 09.05

- [x] **Trace aiming, cooldown, burst retargeting and interruption**

Warmup completion enters the burst path. The burst tick advances individual shots through their per-shot interval and the verb can fail a subsequent shot when the line fails.

Verb ticks serialize remaining burst delay and shots. A follow-up shot can fail when stopBurstWithoutLos is enabled and the shoot line has disappeared between shots. The assault rifle declares 1.0-second warmup, 3 shots separated by 10 ticks, 1.70-second cooldown and 30.9-cell range, before stat modifiers. After completion at relative tick zero, nominal later shots are at +10 and +20, assuming the target remains valid and the shot can fire. Warmup begins after a valid shoot-line check. WarmupComplete loads the burst count and fires immediately. Later shots use the current target, recheck availability and can terminate the burst if the verb requires line of sight and loses it. Between shots the pawn uses the burst interval cooldown, then switches to the adjusted final cooldown. General burst code does not rerun target selection between shots.

**Sources**  
Verb.WarmupComplete / BurstingTick · Verb_LaunchProjectile.TryCastShot  
Verb.ExposeData, Verb.VerbTick, Verb_LaunchProjectile.TryCastShot, RangedIndustrial.xml, Verb.WarmupComplete, Verb.VerbTick, Verb.TryCastNextBurstShot, Verb.TryStartCastOn, WarmupComplete, TryCastNextBurstShot, Verb_LaunchProjectile.TryCastShot

**Resolved** · Traced

## 09.06

- [x] **Follow misses, intercepts, friendly fire and projectile travel**

A launched projectile advances over ticks and can test for interception across the traversed segment. Adjacent cover, intervening objects and interceptors can receive the impact instead of the selected pawn.

Flight duration derives from distance divided by projectile speed. A pawn interception term scales with body size from 0.1 to 2, and launch flags determine which hit categories are checked along the segment. A launch at hypothetical 12 cells and 0.7 cells per tick takes ceil(12/0.7) = 18 ticks before normal impact, or can end sooner if a segment intercepts something. A minimum of one tick is enforced. After forced-radius handling, the firing code can choose a wild miss, a cover impact or an intended hit. The launched projectile then travels toward its used target, which can differ from the intended target. Traversed cells can intercept eligible projectiles. A standing non-target pawn's base intercept chance is 0.4 times clamped body size before distance and other adjustments. For allied factions the intercept branch uses either zero when preventFriendlyFire is set or the difficulty multiplier otherwise.

**Sources**  
Verb_LaunchProjectile.TryCastShot · Projectile.TickInterval / CheckForFreeInterceptBetween / ImpactSomething  
Projectile.StartingTicksToImpact, Projectile.CheckForFreeInterceptBetween, Verb_LaunchProjectile.TryCastShot, Projectile.Launch, Projectile.StartingTicksToImpact, Projectile.CheckForFreeInterceptBetween, Verb_LaunchProjectile.TryCastShot, Projectile.Launch, CheckForFreeInterceptBetween, CanHit

**Resolved** · Traced

## 09.07

- [x] **Test explosives, fire, traps, turrets and mortar scatter**

A direct projectile uses an impact path that differs from an explosive delay and blast. Mortars use forced miss placement in the launch verb. Turrets and traps supply their own target or trigger logic.

Forced misses have two pattern branches. Even dispersal caches burst targets, while the other branch samples radial cells within the radius. This is distinct from projectile explosion processing. The mortar's linked Artillery_Mortar has a 9-cell standard forced miss radius or 13 in classic mode, 29.9 minimum range, 500 maximum range and no direct line-of-sight requirement. The listed radius is a starting value before the shooter and distance adjustments. Turrets maintain their own warmup and cooldown counters and retry targeting on a 15-tick hash interval. Traps roll on an entering pawn with faction and animal factors, and may destroy themselves and queue a replacement blueprint. Overhead explosive projectiles can use forced miss before ordinary aim and cover resolution. At impact the explosion passes radius, damage, falloff and fire chance separately to the explosion object. Explosion damage and armor penetration interpolate from 100% at center to 20% at radius when falloff is enabled. Damage rounds stochastically and floors at one. Ignition chance uses the same falloff and then attempts fire growth on the affected cell. Traps trigger from a separate pawn-entry roll. Turrets warm up and cool down independently, and mortar forced-miss radius can divert the shot before the usual aim roll.

**Sources**  
Verb_LaunchProjectile.TryCastShot · Projectile_Explosive.Impact · Building_TurretGun · Building_Trap  
Verb_LaunchProjectile.GetForcedMissTarget, Projectile_Explosive.Impact and Explode, Buildings_Security_Turrets.xml, VerbProperties.ForcedMissRadius, Verb_LaunchProjectile.TryCastShot, Building_TurretGun.Tick, Building_Trap.CheckSpring, SpringChance, Spring, Verb_LaunchProjectile.TryCastShot, Projectile_Explosive, GenExplosion.DoExplosion, Explosion.GetDamageAmountAt, GetArmorPenetrationAt, AffectCell, Building_Trap.CheckSpring, Building_TurretGun.Tick, Verb_LaunchProjectile.TryCastShot

**Resolved** · Traced

## 09.08

- [x] **Resolve melee tools, dodge, reach and attack timing**

A melee attacker rolls hit and then the defender can dodge. If the attack lands, damage tools apply with the ordinary damage amount randomized between 80% and 120% of adjusted base.

The hit and dodge rolls represent two gated events. Example with hypothetical 0.8 hit and 0.25 dodge inputs gives 0.6 probability before damage logic when both rolls apply. Damage then uses the selected maneuver's tool. The assault rifle's two fallback melee tools are stock and barrel, each power 9 and cooldown 2 seconds before pawn or equipment modifiers. A stock has Blunt capacity, while the barrel declares Blunt and Poke, allowing different maneuvers at the same power.

**Sources**  
Verb_MeleeAttack.TryCastShot · Verb_MeleeAttackDamage.DamageInfosToApply  
Verb_MeleeAttack.TryCastShot, Verb_MeleeAttackDamage.DamageInfosToApply, RangedIndustrial.xml, Verb_MeleeAttack.TryCastShot, Verb_MeleeAttackDamage.DamageInfosToApply

**Resolved** · Traced

## 09.09

- [x] **Check whether each weapon has ammunition, reload or suppression behavior**

A standard launch verb invokes attached components if present. CompChangeableProjectile supports selectable ammo on compatible weapons and CompApparelVerbOwner records a use on matching apparel. Per-weapon conclusions require the definition and component set.

A loaded changeable-projectile component overrides the default projectile, with the stored count used by that component. A weapon's ammunition and any status effects therefore need its own verb and comp record. The assault rifle's parent chain BaseHumanMakeableGun to BaseMakeableGun to BaseGunWithQuality to BaseGun supplies no shell component. Its shoot verb defaults to Bullet_AssaultRifle. Turret_Mortar instead links to Artillery_Mortar with CompProperties_ChangeableProjectile and separate shell filters. Firing uses the selected shell and decrements loaded count. Barrel durability belongs to the turret's separate fuel mechanism. The equipment table identifies 94 primary declarations. Of those, one carries a changeable projectile component and 15 declare a reloadable ability component. Reloading an ability does not establish that ordinary shots consume ammo. For example the base assault rifle has a three-shot burst, nominal range 30.9 and a default bullet. Check the linked turret building as well as its gun. Stock ranged firing does not require every weapon to expose an ammunition component. Launch optionally notifies a changeable projectile component or consumes an apparel charge. Successful attack shots can separately spend fuel when that verb specifies fuel per shot. Installed turret and special weapon definitions include component-based exceptions, so the flags and components of the concrete def govern ammunition rather than a universal burst counter. The static ThingDef predicate requires an item with verbs or tools and no apparel. Applying it to inherited XML locates the same 94 entries, including 78 without the enumerated resource components. Direct bullet hits call the stagger handler. With ordinary defaults an eligible hit at body size no greater than stopping power plus 0.001 requests 95 ticks with a speed factor of 0.17. Nearby impacts notify things in nine cells. The pawn’s proximity handler forwards to apparel. That notification by itself is not a universal suppression meter.

**Sources**  
Verb_LaunchProjectile.TryCastShot · CompChangeableProjectile.Notify_ProjectileLaunched · CompApparelVerbOwner.UsedOnce  
Verb_LaunchProjectile.Projectile, CompChangeableProjectile.Notify_ProjectileLaunched, RangedIndustrial.xml, BaseWeapons.xml, Buildings_Security_Turrets.xml, CompChangeableProjectile.Notify_ProjectileLaunched, equipment.csv, CompChangeableProjectile.Notify_ProjectileLaunched, Verb_LaunchProjectile.TryCastShot, Verb.TryCastNextBurstShot, Buildings_Security_Turrets.xml, RangedSpecial.xml, ThingDef.IsWeapon, Bullet.Impact, Bullet.NotifyImpact, StaggerHandler.Notify_BulletImpact, Pawn.Notify_BulletImpactNearby

**Resolved** · Traced

