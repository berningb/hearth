# Hostility and targeting

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 91 - Hostility and targeting#91.01|91.01 · Why does a predator count as hostile to the whole colony before every colonist would treat it as hostile?]]
- [[RW 91 - Hostility and targeting#91.02|91.02 · Why can a temporary-site caravan still be blocked after visible fighters stop attacking?]]
- [[RW 91 - Hostility and targeting#91.03|91.03 · How does Force Wear decide between a pawn and another outfit stand?]]
- [[RW 91 - Hostility and targeting#91.04|91.04 · Why can an ability take a charge even if no nearby target receives its effect?]]
- [[RW 91 - Hostility and targeting#91.05|91.05 · How can using one ability disable a different command or ritual?]]
- [[RW 91 - Hostility and targeting#91.06|91.06 · Why can a single damage definition remove different HP from a wall, door, plant and corpse?]]
- [[RW 91 - Hostility and targeting#91.07|91.07 · Why can a blast affect a wall with no clear line to its tile, yet damage a large object only once?]]
- [[RW 91 - Hostility and targeting#91.08|91.08 · What distinguishes a skyfaller punching a roof from its actual impact?]]
- [[RW 91 - Hostility and targeting#91.09|91.09 · What happens to cargo when an explosive skyfaller reaches its landing cell?]]

## 91.01

- [x] **Why does a predator count as hostile to the whole colony before every colonist would treat it as hostile?**

1. A wild predator is running PredatorHunt against living prey in a player faction.
2. The thing-to-faction hostility overload tests recent attacks and recognizes active prey of that faction at any distance. The thing-to-thing predicate additionally requires the hunter to be within 12 cells of prey when the only cause is the active hunt. Recent attacks satisfy both predator branches independently.
3. An incident or map-wide query using faction hostility can classify the hunt earlier than a pawn-specific acquisition query, without changing faction goodwill.

**Exceptions and recovery**  An ended hunt, dead target or non-PredatorHunt job no longer supplies live prey. Other hostility branches still apply when individual state or faction hostility requires them.

**Evidence**  `GenHostility.HostileTo, GenHostility.IsPredatorHostileTo, GenHostility.GetPreyOfMyFaction, Faction.HasPredatorRecentlyAttackedAnyone, AttackTargetFinder.BestAttackTarget`

[Trace in browser](../Web/chains.html#91.01) · [GenHostility.HostileTo](../Web/index.html#lookup=GenHostility.HostileTo) · [GenHostility.IsPredatorHostileTo](../Web/index.html#lookup=GenHostility.IsPredatorHostileTo) · [GenHostility.GetPreyOfMyFaction](../Web/index.html#lookup=GenHostility.GetPreyOfMyFaction) · [Faction.HasPredatorRecentlyAttackedAnyone](../Web/index.html#lookup=Faction.HasPredatorRecentlyAttackedAnyone) · [AttackTargetFinder.BestAttackTarget](../Web/index.html#lookup=AttackTargetFinder.BestAttackTarget)

[[RW 17 - Animal husbandry#17.07|Related investigation 17.07 · Track animal revenge, hunting and pack response]]

## 91.02

- [x] **Why can a temporary-site caravan still be blocked after visible fighters stop attacking?**

1. A caravan reform command asks whether an active hostile threat remains on the loaded site map.
2. FormCaravanComp requests the faction threat scan with dormant pawns counted and fog inclusion determined by the map parent's rule. The ordinary threat test excludes non-searchers, disabled targets, prisoners, panic-fleeing and sleeping pawns, and some dormant or uninitiated components.
3. The separate dormant candidate branch can still reject reform when a faction-hostile unfogged pawn has an unawake dormancy comp and is not threat-disabled. Reform also separately checks aggro mental states among free colonists.

**Exceptions and recovery**  Fog visibility and the map's reach-unfogged constraint affect this check. Destroying every visible attacker is insufficient when the parent rule includes a relevant hidden hostile.

**Evidence**  `FormCaravanComp.AnyActiveThreatNow.get, FormCaravanComp.CanFormOrReformCaravanNow.get, GenHostility.AnyHostileActiveThreatToPlayer, GenHostility.AnyHostileActiveThreatTo, GenHostility.IsActiveThreatTo, GenHostility.IsPotentialThreat`

[Trace in browser](../Web/chains.html#91.02) · [FormCaravanComp.get_AnyActiveThreatNow](../Web/index.html#lookup=FormCaravanComp.get_AnyActiveThreatNow) · [FormCaravanComp.get_CanFormOrReformCaravanNow](../Web/index.html#lookup=FormCaravanComp.get_CanFormOrReformCaravanNow) · [GenHostility.AnyHostileActiveThreatToPlayer](../Web/index.html#lookup=GenHostility.AnyHostileActiveThreatToPlayer) · [GenHostility.AnyHostileActiveThreatTo](../Web/index.html#lookup=GenHostility.AnyHostileActiveThreatTo) · [GenHostility.IsActiveThreatTo](../Web/index.html#lookup=GenHostility.IsActiveThreatTo) · [GenHostility.IsPotentialThreat](../Web/index.html#lookup=GenHostility.IsPotentialThreat)

[[RW 23 - Caravans and travel#23.07|Related investigation 23.07 · Follow combat survivors, map exit and abandoned supplies]]

## 91.03

- [x] **How does Force Wear decide between a pawn and another outfit stand?**

1. The player chooses Force Wear for apparel held on an outfit stand, then clicks a second target.
2. The callback starts a cursor with TargetingParameters.ForForceWear. Its validator excludes objects without a thing, the acting pawn and unstrippable pawn kinds. It can admit a downed humanlike, secured prisoner, ordinary colonist or Odyssey outfit stand under the applicable type checks.
3. Clicking an outfit stand that can store the apparel issues PutApparelOnOutfitStand. A valid pawn that passes the downstream equip checks instead gets ForceTargetWear. The queue modifier is read as targeting begins and attached to the issued order.

**Exceptions and recovery**  A cursor-accepted pawn can still reject the job when wearing the new apparel would replace a locked piece. Some early admissions such as downed humanlike happen before the ordinary quest-lodger rejection in the validator.

**Evidence**  `Building_OutfitStand.GetFloatMenuOptionForForceWear, TargetingParameters.ForForceWear, TargetingParameters.CanTarget, Pawn_ApparelTracker.WouldReplaceLockedApparel, Pawn_JobTracker.TryTakeOrderedJob`

[Trace in browser](../Web/chains.html#91.03) · [Building_OutfitStand.GetFloatMenuOptionForForceWear](../Web/index.html#lookup=Building_OutfitStand.GetFloatMenuOptionForForceWear) · [TargetingParameters.ForForceWear](../Web/index.html#lookup=TargetingParameters.ForForceWear) · [TargetingParameters.CanTarget](../Web/index.html#lookup=TargetingParameters.CanTarget) · [Pawn_ApparelTracker.WouldReplaceLockedApparel](../Web/index.html#lookup=Pawn_ApparelTracker.WouldReplaceLockedApparel) · [Pawn_JobTracker.TryTakeOrderedJob](../Web/index.html#lookup=Pawn_JobTracker.TryTakeOrderedJob)

[[RW 36 - Controls and feedback#36.02|Related investigation 36.02 · Test context menu priorities and disabled reasons]]

## 91.04

- [x] **Why can an ability take a charge even if no nearby target receives its effect?**

1. A local ability job reaches activation at a legal target cell with area targeting enabled.
2. QueueCastingJob first checks CanQueueCast and applicable effects, then schedules a confirmed cast or directly uses a noninterrupting self-cast. At activation PreActivate consumes charge and starts applicable cooldown handling before gathering affected targets.
3. An area cast enumerates things around the chosen cell, rejects fogged things and requires targeting-parameter acceptance and every effect comp's Valid result. It then applies effects to that list and sends PostApplied to each comp. An empty list can leave no direct target effect after the charge transition.

**Exceptions and recovery**  Definitions can opt out of gathering through area enumeration and use the clicked target directly. Cast confirmation and queued-job acceptance happen earlier than affected-target gathering.

**Evidence**  `Ability.QueueCastingJob, Ability.CanApplyOn, Ability.ShowCastingConfirmationIfNeeded, Ability.PreActivate, Ability.Activate, Ability.GetAffectedTargets, Ability.ValidAOEAffectedTarget, Ability.ApplyEffects`

[Trace in browser](../Web/chains.html#91.04) · [Ability.QueueCastingJob](../Web/index.html#lookup=Ability.QueueCastingJob) · [Ability.CanApplyOn](../Web/index.html#lookup=Ability.CanApplyOn) · [Ability.ShowCastingConfirmationIfNeeded](../Web/index.html#lookup=Ability.ShowCastingConfirmationIfNeeded) · [Ability.PreActivate](../Web/index.html#lookup=Ability.PreActivate) · [Ability.Activate](../Web/index.html#lookup=Ability.Activate) · [Ability.GetAffectedTargets](../Web/index.html#lookup=Ability.GetAffectedTargets) · [Ability.ValidAOEAffectedTarget](../Web/index.html#lookup=Ability.ValidAOEAffectedTarget) · [Ability.ApplyEffects](../Web/index.html#lookup=Ability.ApplyEffects)

[[RW 28 - Royalty#28.06|Related investigation 28.06 · Test psycasts, implants, anima trees and linking]]

## 91.05

- [x] **How can using one ability disable a different command or ritual?**

1. A pawn activates a charge or cooldown ability. Its def may share an AbilityGroupDef with other abilities or a ritual precept.
2. PreActivate decrements charges where used. For grouped cooldowns it chooses either the group duration or def override and notifies all abilities and ritual precepts whose cooldown group matches. Ungrouped abilities start independent cooldown based on their per-charge and exhausted charge rules.
3. Sibling abilities can enter the same cooldown without being cast themselves. At a per-charge cooldown expiry, one charge returns and another cooldown starts if still below maximum.

**Exceptions and recovery**  Ability cooldown readiness is separate from whether the job finds usable targets. Non-per-charge StartCooldown sets the stored charge count back to its maximum while the cooldown gate controls readiness.

**Evidence**  `Ability.PreActivate, Ability.Notify_GroupStartedCooldown, Ability.StartCooldown, Ability.CooldownTick, Precept_Ritual.Notify_CooldownFromAbilityStarted`

[Trace in browser](../Web/chains.html#91.05) · [Ability.PreActivate](../Web/index.html#lookup=Ability.PreActivate) · [Ability.Notify_GroupStartedCooldown](../Web/index.html#lookup=Ability.Notify_GroupStartedCooldown) · [Ability.StartCooldown](../Web/index.html#lookup=Ability.StartCooldown) · [Ability.CooldownTick](../Web/index.html#lookup=Ability.CooldownTick) · [Precept_Ritual.Notify_CooldownFromAbilityStarted](../Web/index.html#lookup=Precept_Ritual.Notify_CooldownFromAbilityStarted)

[[RW 28 - Royalty#28.06|Related investigation 28.06 · Test psycasts, implants, anima trees and linking]]

## 91.06

- [x] **Why can a single damage definition remove different HP from a wall, door, plant and corpse?**

1. A thing using hit points receives a damage packet handled by the base worker.
2. The worker applies building damage factor, a passable-versus-impassable modifier and optional flammability scaling. A shambler instigator adds a building multiplier. A Biotech melee-door condition also admits a damage packet with the weapon body-part group set. Plant and corpse categories use their own damage factors.
3. The resulting amount is randomized-round, clamped to remaining hit points, subtracted and can kill the object at zero. The damage number therefore depends on victim category and instigator, even with the same attack definition.

**Exceptions and recovery**  A damage def that does not harm health or a victim without hit points does not enter this HP path. Pawn injury workers can have different body part and armor behavior.

**Evidence**  `Thing.TakeDamage, DamageWorker.Apply, DamageInfo.WeaponBodyPartGroup.get, Thing.Kill`

[Trace in browser](../Web/chains.html#91.06) · [Thing.TakeDamage](../Web/index.html#lookup=Thing.TakeDamage) · [DamageWorker.Apply](../Web/index.html#lookup=DamageWorker.Apply) · [DamageInfo.get_WeaponBodyPartGroup](../Web/assembly.html#0600357E) · [Thing.Kill](../Web/index.html#lookup=Thing.Kill)

[[RW 10 - Injury and medicine#10.01|Related investigation 10.01 · Follow damage through clothing, armor, body parts and organs]]

## 91.07

- [x] **Why can a blast affect a wall with no clear line to its tile, yet damage a large object only once?**

1. An explosion has a center, radius and optional sight-cell or angular restrictions.
2. The base damage worker initially admits in-bounds radial cells with sight from center, then applies optional angular and LOS restrictions. From open walkable cells it adds cardinal nonstandable edifice cells within radius that were absent from the open list.
3. The explosion can apply wall-facing damage at this blast frontier. Its damagedThings list de-duplicates across affected cells, so a multi-cell building does not take one ordinary worker damage packet per square of footprint. A Bomb def may instead destroy Fire or remove sufficiently vulnerable terrain or foundation.

**Exceptions and recovery**  Ignored things are skipped after accounting, and particular damage definitions can override the base worker. This cell generation is distinct from visual dust and displayed radius.

**Evidence**  `Explosion.StartExplosion, Explosion.AffectCell, DamageWorker.ExplosionCellsToHit, DamageWorker.ExplosionDamageThing, DamageWorker.ExplosionDamageTerrain, TerrainGrid.Notify_TerrainDestroyed`

[Trace in browser](../Web/chains.html#91.07) · [Explosion.StartExplosion](../Web/index.html#lookup=Explosion.StartExplosion) · [Explosion.AffectCell](../Web/index.html#lookup=Explosion.AffectCell) · [DamageWorker.ExplosionCellsToHit](../Web/index.html#lookup=DamageWorker.ExplosionCellsToHit) · [DamageWorker.ExplosionDamageThing](../Web/index.html#lookup=DamageWorker.ExplosionDamageThing) · [DamageWorker.ExplosionDamageTerrain](../Web/index.html#lookup=DamageWorker.ExplosionDamageTerrain) · [TerrainGrid.Notify_TerrainDestroyed](../Web/index.html#lookup=TerrainGrid.Notify_TerrainDestroyed)

[[RW 09 - Combat targeting#09.07|Related investigation 09.07 · Test explosives, fire, traps, turrets and mortar scatter]]

## 91.08

- [x] **What distinguishes a skyfaller punching a roof from its actual impact?**

1. An incoming non-reversed skyfaller is approaching impact and its def allows roof hits.
2. Tick calls HitRoof when no more than 15 ticks remain and the roof step has not run. HitRoof looks across the footprint. If roof exists it uses the footprint, or expands by one tile for non-minimal destruction, and invokes the roof collapse worker.
3. The roof step can precede cargo creation and impact damage. In the expanded border, occupied pawn cells and roof-supporting edifices are excluded from the footprint extension, while cells in the actual footprint are still processed.

**Exceptions and recovery**  A def without hitRoof skips this branch. If there is no roof on the footprint, it marks the step done and returns. The ordinary impact follows at the impact tick.

**Evidence**  `Skyfaller.Tick, Skyfaller.HitRoof, RoofCollapserImmediate.DropRoofInCells, Skyfaller.Impact`

[Trace in browser](../Web/chains.html#91.08) · [Skyfaller.Tick](../Web/index.html#lookup=Skyfaller.Tick) · [Skyfaller.HitRoof](../Web/index.html#lookup=Skyfaller.HitRoof) · [RoofCollapserImmediate.DropRoofInCells](../Web/index.html#lookup=RoofCollapserImmediate.DropRoofInCells) · [Skyfaller.Impact](../Web/index.html#lookup=Skyfaller.Impact)

[[RW 18 - Buildings and rooms#18.04|Related investigation 18.04 · Test roof support, collapse chains and injury]]

## 91.09

- [x] **What happens to cargo when an explosive skyfaller reaches its landing cell?**

1. The incoming skyfaller reaches Impact with configured explosive damage and one or more contents.
2. The impact optionally starts an explosion with zero falloff. The worker uses the inner contents as ignored things if damageSpawnedThings is false. SpawnThings then tries nearby placement for each content with footprint separation unless contentsCanOverlap permits overlap.
3. Placement can recover pawns from invalid terrain or kill them if that recovery fails, and full-fill buildings placed within an explosive radius can trigger terrain destruction. Next it destroys any contents left in the holder and resolves impact effects, letter, skyfaller destruction and optional spawned thing.

**Exceptions and recovery**  Direct hit damage and payload placement order are separate. A legal skyfaller landing center does not guarantee that every large or overlapping payload finds a valid placement.

**Evidence**  `Skyfaller.Impact, Skyfaller.SpawnThings, GenExplosion.DoExplosion, GenPlace.TryPlaceThing, PawnUtility.RecoverFromUnwalkablePositionOrKill, ThingOwner.ClearAndDestroyContents`

[Trace in browser](../Web/chains.html#91.09) · [Skyfaller.Impact](../Web/index.html#lookup=Skyfaller.Impact) · [Skyfaller.SpawnThings](../Web/index.html#lookup=Skyfaller.SpawnThings) · [GenExplosion.DoExplosion](../Web/index.html#lookup=GenExplosion.DoExplosion) · [GenPlace.TryPlaceThing](../Web/index.html#lookup=GenPlace.TryPlaceThing) · [PawnUtility.RecoverFromUnwalkablePositionOrKill](../Web/index.html#lookup=PawnUtility.RecoverFromUnwalkablePositionOrKill) · [ThingOwner.ClearAndDestroyContents](../Web/index.html#lookup=ThingOwner.ClearAndDestroyContents)

[[RW 23 - Caravans and travel#23.08|Related investigation 23.08 · Test pods, launch range, delivery and return options]]

