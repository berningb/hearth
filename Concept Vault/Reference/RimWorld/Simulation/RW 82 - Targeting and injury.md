# Targeting and injury

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 82 - Targeting and injury#82.01|82.01 · Why does target posture affect the hit tooltip and projectile arrival at different stages?]]
- [[RW 82 - Targeting and injury#82.02|82.02 · What happens when a wild-miss trajectory would cross a nearby wall?]]
- [[RW 82 - Targeting and injury#82.03|82.03 · Why can a scatter tooltip differ from a forced-miss weapon's real launch distribution?]]
- [[RW 82 - Targeting and injury#82.04|82.04 · Why can smoke or broadshield apparel activate when a shot hits nearby?]]
- [[RW 82 - Targeting and injury#82.05|82.05 · How do actual target, intended target and shooter guilt survive a bullet interception?]]
- [[RW 82 - Targeting and injury#82.06|82.06 · How can one DamageInfo packet create multiple injury attempts?]]
- [[RW 82 - Targeting and injury#82.07|82.07 · How can a defender hold a shooting position near an ally instead of chasing?]]
- [[RW 82 - Targeting and injury#82.08|82.08 · Can collateral risk change automatic target selection before a projectile exists?]]

## 82.01

- [x] **Why does target posture affect the hit tooltip and projectile arrival at different stages?**

1. A directed shot targets a pawn who is lying down.
2. ShotReport applies a close execution factor of 7.5 at 3.9 cells or less and a far posture factor of 0.5 at 4.5 or more. TryCastShot uses AimOnTargetChance_IgnoringPosture for its wild-miss check. It retains execution and target size while skipping the far posture factor.
3. ImpactSomething separately applies a 50% prone miss check to the actual used-target pawn at flight distance squared of at least 20.25. The tooltip includes the posture multiplier in estimated aim times cover.

**Exceptions and recovery**  Report distance uses map cells and the arrival check uses projectile origin and destination. Interception can select another pawn before this intended arrival check.

**Evidence**  `ShotReport.HitReportFor, ShotReport.FactorFromExecution.get, ShotReport.FactorFromPosture.get, ShotReport.TotalEstimatedHitChance.get, Verb_LaunchProjectile.TryCastShot, Projectile.ImpactSomething`

[Trace in browser](../Web/chains.html#82.01) · [ShotReport.HitReportFor](../Web/assembly.html#060039FB) · [ShotReport.get_FactorFromExecution](../Web/assembly.html#060039F4) · [ShotReport.get_FactorFromPosture](../Web/assembly.html#060039F3) · [ShotReport.get_TotalEstimatedHitChance](../Web/assembly.html#060039F9) · [Verb_LaunchProjectile.TryCastShot](../Web/index.html#lookup=Verb_LaunchProjectile.TryCastShot) · [Projectile.ImpactSomething](../Web/index.html#lookup=Projectile.ImpactSomething)

[[RW 09 - Combat targeting#09.04|Related investigation 09.04 · Measure range bands, darkness, weather and shooter skill]]

## 82.02

- [x] **What happens when a wild-miss trajectory would cross a nearby wall?**

1. A direct projectile fails its aim gate and gets a displaced destination.
2. ShootLine.ChangeDestToMissWild samples a radius from the chance curve then a direction that does not send the line behind the shooter. A blocked direct line is walked point by point and shortened to the first filled tile beyond 1.5 cells unless the obstacle is an open door.
3. The new launch point can therefore be a wall tile instead of the raw displaced destination. The projectile retains an independent intended target and hit flags, allowing eligible incidental impacts.

**Exceptions and recovery**  Overhead projectiles, null maps and visible adjusted endpoints skip this shortening. Independent flight interception can still happen later.

**Evidence**  `Verb_LaunchProjectile.TryCastShot, ShootLine.ChangeDestToMissWild, ShootLine.Points, ShootLeanUtility.CellCanSeeCell, Projectile.Launch, Projectile.CheckForFreeInterceptBetween`

[Trace in browser](../Web/chains.html#82.02) · [Verb_LaunchProjectile.TryCastShot](../Web/index.html#lookup=Verb_LaunchProjectile.TryCastShot) · [ShootLine.ChangeDestToMissWild](../Web/assembly.html#060039EE) · [ShootLine.Points](../Web/assembly.html#060039EF) · [ShootLeanUtility.CellCanSeeCell](../Web/index.html#lookup=ShootLeanUtility.CellCanSeeCell) · [Projectile.Launch](../Web/index.html#lookup=Projectile.Launch) · [Projectile.CheckForFreeInterceptBetween](../Web/index.html#lookup=Projectile.CheckForFreeInterceptBetween)

[[RW 09 - Combat targeting#09.06|Related investigation 09.06 · Follow misses, intercepts, friendly fire and projectile travel]]

## 82.03

- [x] **Why can a scatter tooltip differ from a forced-miss weapon's real launch distribution?**

1. A weapon with ForcedMissRadius above 0.5 cells displays its report and fires.
2. The report uses raw radius and one divided by the number of cells in that radius. Launch can apply a manning-pawn force-miss multiplier and a distance-dependent adjustment. A verb with even dispersal can cache a precomputed burst pattern instead of drawing an independent radial tile.
3. Even dispersal rotates its pattern, sorts positions by shooter distance and pops from the cache. If the chosen tile differs from the target cell, that branch launches there.

**Exceptions and recovery**  If the adjusted radius is too small or the chosen tile is the intended cell, the normal aim and cover logic still runs. A raw-radius tooltip does not describe each burst's actual arrival frequency.

**Evidence**  `ShotReport.GetTextReadout, Verb_LaunchProjectile.TryCastShot, Verb_LaunchProjectile.GetForcedMissTarget, Verb_LaunchProjectile.GenerateEvenDispersalForcedMissTargets, VerbUtility.CalculateAdjustedForcedMiss`

[Trace in browser](../Web/chains.html#82.03) · [ShotReport.GetTextReadout](../Web/assembly.html#060039FD) · [Verb_LaunchProjectile.TryCastShot](../Web/index.html#lookup=Verb_LaunchProjectile.TryCastShot) · [Verb_LaunchProjectile.GetForcedMissTarget](../Web/index.html#lookup=Verb_LaunchProjectile.GetForcedMissTarget) · [Verb_LaunchProjectile.GenerateEvenDispersalForcedMissTargets](../Web/index.html#lookup=Verb_LaunchProjectile.GenerateEvenDispersalForcedMissTargets) · [VerbUtility.CalculateAdjustedForcedMiss](../Web/index.html#lookup=VerbUtility.CalculateAdjustedForcedMiss)

[[RW 09 - Combat targeting#09.07|Related investigation 09.07 · Test explosives, fire, traps, turrets and mortar scatter]]

## 82.04

- [x] **Why can smoke or broadshield apparel activate when a shot hits nearby?**

1. A Bullet lands beside a spawned living wearer with reactive apparel.
2. NotifyImpact packages bullet, hitThing and impact cell, notifies the direct hit and then objects in the first nine radial cells excluding that hit. A pawn forwards the packet to its worn apparel.
3. A non-colonist's smoke belt can react to a non-explosive shot from a hostile turret when outside blind smoke. Broadshield can react to a hostile interceptable non-explosive shot if a nearby active broadshield is absent.

**Exceptions and recovery**  The impact is already selected before this notification, which happens before direct damage. A reactive wearer may never be the object hit by that bullet.

**Evidence**  `Bullet.Impact, Bullet.NotifyImpact, Pawn.Notify_BulletImpactNearby, Pawn_ApparelTracker.Notify_BulletImpactNearby, SmokepopBelt.Notify_BulletImpactNearby, BroadshieldPack.Notify_BulletImpactNearby, BroadshieldPack.NearbyActiveBroadshield`

[Trace in browser](../Web/chains.html#82.04) · [Bullet.Impact](../Web/index.html#lookup=Bullet.Impact) · [Bullet.NotifyImpact](../Web/index.html#lookup=Bullet.NotifyImpact) · [Pawn.Notify_BulletImpactNearby](../Web/index.html#lookup=Pawn.Notify_BulletImpactNearby) · [Pawn_ApparelTracker.Notify_BulletImpactNearby](../Web/index.html#lookup=Pawn_ApparelTracker.Notify_BulletImpactNearby) · [SmokepopBelt.Notify_BulletImpactNearby](../Web/index.html#lookup=SmokepopBelt.Notify_BulletImpactNearby) · [BroadshieldPack.Notify_BulletImpactNearby](../Web/index.html#lookup=BroadshieldPack.Notify_BulletImpactNearby) · [BroadshieldPack.NearbyActiveBroadshield](../Web/index.html#lookup=BroadshieldPack.NearbyActiveBroadshield)

[[RW 09 - Combat targeting#09.06|Related investigation 09.06 · Follow misses, intercepts, friendly fire and projectile travel]]

## 82.05

- [x] **How do actual target, intended target and shooter guilt survive a bullet interception?**

1. A projectile impacts a different thing from the attack order's intended target.
2. Bullet.Impact creates a log entry with both entities and passes DamageInfo with the original intended target to the actual hit thing. Its packet sets instigator guilt false for a drafted pawn launcher.
3. The health tracker checks the actual pawn victim's home faction and packet's guilt flag. It can notify a pawn instigator's guilt tracker for qualifying damage to a player-home victim. Drafted bullet packets bypass that branch.

**Exceptions and recovery**  Helpful damage and certain victim types or states also bypass the guilt check. This does not suppress the separate damage or absorption path on the actual hit thing.

**Evidence**  `Bullet.Impact, DamageInfo..ctor, DamageInfo.InstigatorGuilty.get, Thing.TakeDamage, Pawn_HealthTracker.PreApplyDamage, Pawn_GuiltTracker.Notify_Guilty`

[Trace in browser](../Web/chains.html#82.05) · [Bullet.Impact](../Web/index.html#lookup=Bullet.Impact) · [DamageInfo.get_InstigatorGuilty](../Web/assembly.html#06003582) · [Thing.TakeDamage](../Web/index.html#lookup=Thing.TakeDamage) · [Pawn_HealthTracker.PreApplyDamage](../Web/index.html#lookup=Pawn_HealthTracker.PreApplyDamage) · [Pawn_GuiltTracker.Notify_Guilty](../Web/index.html#lookup=Pawn_GuiltTracker.Notify_Guilty)

[[RW 10 - Injury and medicine#10.01|Related investigation 10.01 · Follow damage through clothing, armor, body parts and organs]]

## 82.06

- [x] **How can one DamageInfo packet create multiple injury attempts?**

1. An injury worker receives a positive amount with propagation allowed, or a caller sets ApplyAllDamage.
2. The default packet has a 2–4 propagation parts range. Ordinary fragmentation at or above its minimum rolls a count and splits the amount across copied packets. ApplyAllDamage instead loops through bounded portions and decrements its remaining amount by the cumulative reported totalDamageDealt.
3. The initial attempt and up to 25 repeats give a maximum of 26 attempts in this branch. Each attempt goes through body-part and armor checks and accumulated results can differ from the nominal packet value.

**Exceptions and recovery**  Below the ordinary fragmentation threshold or with propagation disabled, the direct attempt runs. A forced hit part already missing does not cause a new random part choice.

**Evidence**  `DamageInfo..ctor, DamageInfo.SetApplyAllDamage, DamageInfo.SetAllowDamagePropagation, DamageWorker_AddInjury.ApplyToPawn, DamageWorker_AddInjury.ApplyDamageToPart, DamageWorker_AddInjury.GetExactPartFromDamageInfo`

[Trace in browser](../Web/chains.html#82.06) · [DamageInfo.SetApplyAllDamage](../Web/assembly.html#0600359A) · [DamageInfo.SetAllowDamagePropagation](../Web/assembly.html#06003598) · [DamageWorker_AddInjury.ApplyToPawn](../Web/index.html#lookup=DamageWorker_AddInjury.ApplyToPawn) · [DamageWorker_AddInjury.ApplyDamageToPart](../Web/index.html#lookup=DamageWorker_AddInjury.ApplyDamageToPart) · [DamageWorker_AddInjury.GetExactPartFromDamageInfo](../Web/index.html#lookup=DamageWorker_AddInjury.GetExactPartFromDamageInfo)

[[RW 10 - Injury and medicine#10.01|Related investigation 10.01 · Follow damage through clothing, armor, body parts and organs]]

## 82.07

- [x] **How can a defender hold a shooting position near an ally instead of chasing?**

1. An AI defender with an enemy constructs a casting-position request constrained around the protected pawn.
2. JobGiver_AIDefendPawn requests the protected position as locus, a flag radius, 50 regions and cover when effective range exceeds seven. The finder checks reachable, walkable, allowed and reservable firing cells, legal range, line of fire and known danger.
3. An acceptable preferred spot can win immediately. Otherwise a high-scoring current cell can stay selected, and the algorithm scans the caster-side half first before checking the opposite half. Cover, movement, desired range and avoid-grid costs affect preference.

**Exceptions and recovery**  Missing required verb or region fails the request. When the locus lies outside the first marked set, the search expands the marking toward it. A false result can still return the current cell as its out argument.

**Evidence**  `JobGiver_AIDefendPawn.TryFindShootingPosition, CastPositionFinder.TryFindCastPosition, CastPositionFinder.EvaluateCell, CastPositionFinder.CastPositionPreference, RegionTraverser.MarkRegionsBFS, Verb.CanHitTargetFrom`

[Trace in browser](../Web/chains.html#82.07) · [JobGiver_AIDefendPawn.TryFindShootingPosition](../Web/index.html#lookup=JobGiver_AIDefendPawn.TryFindShootingPosition) · [CastPositionFinder.TryFindCastPosition](../Web/index.html#lookup=CastPositionFinder.TryFindCastPosition) · [CastPositionFinder.EvaluateCell](../Web/index.html#lookup=CastPositionFinder.EvaluateCell) · [CastPositionFinder.CastPositionPreference](../Web/index.html#lookup=CastPositionFinder.CastPositionPreference) · [RegionTraverser.MarkRegionsBFS](../Web/index.html#lookup=RegionTraverser.MarkRegionsBFS) · [Verb.CanHitTargetFrom](../Web/index.html#lookup=Verb.CanHitTargetFrom)

[[RW 09 - Combat targeting#09.01|Related investigation 09.01 · Trace threat detection and target switching]]

## 82.08

- [x] **Can collateral risk change automatic target selection before a projectile exists?**

1. Several shootable entities are known to an attack target searcher using a collateral-aware verb.
2. The finder scores candidates with searcher history, cover and threat context. The blast term checks visible things in the candidate's radius and penalizes nonhostiles. The direct-shot cone term enumerates possible ShootLines toward nearby displaced destinations for eligible pawns and verbs.
3. A friendly entity can depress weight while a hostile one can add a smaller blast bonus. Legal candidates up to 30 points below the best get inverse-lerp weights. If the best score is below one, the fallback assigns that top candidate a single weight of one.

**Exceptions and recovery**  The cone term skips overhead projectiles and unsupported verbs. Actual flight still has independent hit-flag and friendly-fire decisions.

**Evidence**  `AttackTargetFinder.BestAttackTarget, AttackTargetFinder.GetShootingTargetScore, AttackTargetFinder.GetAvailableShootingTargetsByScore, AttackTargetFinder.FriendlyFireBlastRadiusTargetScoreOffset, AttackTargetFinder.FriendlyFireConeTargetScoreOffset, ShotReport.HitReportFor, Projectile.CanHit`

[Trace in browser](../Web/chains.html#82.08) · [AttackTargetFinder.BestAttackTarget](../Web/index.html#lookup=AttackTargetFinder.BestAttackTarget) · [AttackTargetFinder.GetShootingTargetScore](../Web/index.html#lookup=AttackTargetFinder.GetShootingTargetScore) · [AttackTargetFinder.GetAvailableShootingTargetsByScore](../Web/index.html#lookup=AttackTargetFinder.GetAvailableShootingTargetsByScore) · [AttackTargetFinder.FriendlyFireBlastRadiusTargetScoreOffset](../Web/index.html#lookup=AttackTargetFinder.FriendlyFireBlastRadiusTargetScoreOffset) · [AttackTargetFinder.FriendlyFireConeTargetScoreOffset](../Web/index.html#lookup=AttackTargetFinder.FriendlyFireConeTargetScoreOffset) · [ShotReport.HitReportFor](../Web/assembly.html#060039FB) · [Projectile.CanHit](../Web/index.html#lookup=Projectile.CanHit)

[[RW 09 - Combat targeting#09.01|Related investigation 09.01 · Trace threat detection and target switching]]

