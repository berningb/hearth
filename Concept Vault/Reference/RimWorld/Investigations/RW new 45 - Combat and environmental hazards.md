# Combat and environmental hazards

[[RimWorld beyond the checklist]] · [[RimWorld field guide]]

## 45.01

- [x] **Does a shield absorb the shot that breaks it?**

An active shield subtracts damage times its energy-loss factor for eligible ranged or explosive hits. Even a hit that takes energy below zero is marked absorbed. Exactly zero follows the ordinary absorption branch. EMP separately zeros energy and breaks the shield without setting this absorption flag.

**What the earlier entry left out**  Personal energy loss and the exact zero boundary were missing.

Related investigation · [[RW 09 - Combat targeting#09.06|09.06 · Follow misses, intercepts, friendly fire and projectile travel]]

**Code and definitions**  CompShield.PostPreApplyDamage

Search local code index · [CompShield](../Web/index.html#lookup=CompShield)

## 45.02

- [x] **Can shots escape a shield bubble from inside?**

The interceptor checks its active state, projectile category and hostility rules. When outgoing interception is disabled, a segment starting inside or exactly on the radius passes this interceptor. Other eligible segments must cross the circle outline. This uses the last projectile position, so the launcher’s current cell cannot decide the result alone.

**What the earlier entry left out**  The travel segment and the origin of an outgoing shot were missing.

Related investigation · [[RW 09 - Combat targeting#09.06|09.06 · Follow misses, intercepts, friendly fire and projectile travel]]

**Code and definitions**  CompProjectileInterceptor.CheckIntercept

Search local code index · [CompProjectileInterceptor](../Web/index.html#lookup=CompProjectileInterceptor)

## 45.03

- [x] **Why can a bombardment be intercepted without a projectile crossing the boundary?**

The bombardment checks its target cell against active air-capable interceptors. A null or nonhostile instigator normally bypasses one unless configured to intercept nonhostile fire. The successful check plays its effect and returns true without the ordinary projectile hit-point deduction. Random fire attempts use another gate and skip thick roofs.

**What the earlier entry left out**  Overhead impacts have a separate interception path.

Related investigation · [[RW 09 - Combat targeting#09.07|09.07 · Test explosives, fire, traps, turrets and mortar scatter]]

**Code and definitions**  Bombardment.TryDoExplosion, Bombardment.StartRandomFire, CompProjectileInterceptor.CheckBombardmentIntercept, CompProjectileInterceptor.BombardmentCanStartFireAt

Search local code index · [Bombardment](../Web/index.html#lookup=Bombardment) · [CompProjectileInterceptor](../Web/index.html#lookup=CompProjectileInterceptor)

## 45.04

- [x] **How does a foam turret choose between burning targets?**

It scans radial cells within effective range in pattern order. It skips cells without line of sight and returns the first position containing a fire or an object with attached fire. It never scores fire size in this method. An empty scan produces an invalid target.

**What the earlier entry left out**  The automatic extinguisher has its own target finder.

Related investigation · [[RW 20 - Weather and hazards#20.03|20.03 · Test ignition, spread, firefighting and rain extinction]]

**Code and definitions**  Building_TurretFoam.TryFindNewTarget

Search local code index · [Building_TurretFoam](../Web/index.html#lookup=Building_TurretFoam)

## 45.05

- [x] **Why can one spike trap produce multiple wound attempts?**

For a pawn, the trap samples one multiplier from 0.8 to 1.2 on TrapMeleeDamage. It reuses this damage value for five separate Stab calls with penetration equal to 0.015 times that value. Only the first result is explicitly attached to the trap battle log entry here. Five calls do not guarantee five distinct injuries.

**What the earlier entry left out**  The hit count and log grouping were missing.

Related investigation · [[RW 09 - Combat targeting#09.07|09.07 · Test explosives, fire, traps, turrets and mortar scatter]]

**Code and definitions**  Building_TrapDamager.SpringSub

Search local code index · [Building_TrapDamager](../Web/index.html#lookup=Building_TrapDamager)

## 45.06

- [x] **When can ground supply a melee attack?**

The source takes its tools from the terrain definition. Its owner check requires the same spawned pawn, the current terrain definition matching the source, and at least 1,200 ticks since the recorded terrain attack. Moving to a different cell of the same terrain type alone does not invalidate that match. This check does not guarantee a tool is defined.

**What the earlier entry left out**  The terrain verb owner adds an independent eligibility test.

Related investigation · [[RW 09 - Combat targeting#09.08|09.08 · Resolve melee tools, dodge, reach and attack timing]]

**Code and definitions**  Pawn_MeleeVerbs_TerrainSource.Create, Pawn_MeleeVerbs_TerrainSource.Verse.IVerbOwner.VerbsStillUsableBy

Search local code index · [Pawn_MeleeVerbs_TerrainSource](../Web/index.html#lookup=Pawn_MeleeVerbs_TerrainSource)

## 45.07

- [x] **What protects a cell from tornado damage?**

The tornado checks nearby damage every 15 staggered ticks and roof removal every 20. Distant damage uses a random event check. Thick roofs, natural rock buildings and factionless standard walls protect their cells in the immunity test. Roof removal additionally skips natural roofs and checks neighboring support after the drops.

**What the earlier entry left out**  Storm track damage and roof removal run on separate schedules.

Related investigation · [[RW 20 - Weather and hazards#20.06|20.06 · Test volcanic winter, eclipse, solar flare and concurrent conditions]]

**Code and definitions**  Tornado.Tick, Tornado.CellImmuneToDamage, Tornado.DestroyRoofs

Search local code index · [Tornado](../Web/index.html#lookup=Tornado)

## 45.08

- [x] **Can an uprooted tree die without an alert?**

A newly created minified tree starts with 420,000 ticks. Each call to Tick decrements the counter and destroys the tree at zero. The warning looks for trees with at most 60,000 ticks left and also needs a qualifying colonist whose ideology warns about tree chopping. Silence does not establish a safe remaining lifetime.

**What the earlier entry left out**  Transplanting creates a per-tree lifetime and a conditional warning.

Related investigation · [[RW 16 - Agriculture and ecology#16.02|16.02 · Compare planting windows, harvest thresholds and plant cutting]]

**Code and definitions**  MinifiedTree.PostMake, MinifiedTree.Tick, Alert_MinifiedTreeAboutToDie.GetReport

Search local code index · [MinifiedTree](../Web/index.html#lookup=MinifiedTree) · [Alert_MinifiedTreeAboutToDie](../Web/index.html#lookup=Alert_MinifiedTreeAboutToDie)

## 45.09

- [x] **Why can a mass animal insanity event affect fewer than three animals?**

A candidate species needs at least three spawned, unfogged, factionless, non-downed animals outside aggressive mental states. Only the portion of the incident budget above 250 is halved. The worker shuffles eligible animals of one chosen kind and stops before the next animal exceeds budget. The budget need only cover one animal to qualify.

**What the earlier entry left out**  The minimum population and actual point budget are different checks.

Related investigation · [[RW 17 - Animal husbandry#17.07|17.07 · Track animal revenge, hunting and pack response]]

**Code and definitions**  IncidentWorker_AnimalInsanityMass.AnimalUsable, IncidentWorker_AnimalInsanityMass.TryExecuteWorker

Search local code index · [IncidentWorker_AnimalInsanityMass](../Web/index.html#lookup=IncidentWorker_AnimalInsanityMass)

## 45.10

- [x] **What trips a hidden insect ambush?**

SpawnSetup samples a radius of 5 to 8 cells. Every 60 staggered ticks the trigger scans for a player-controlled colonist with sight to the ambush. Activation uses a threat curve based on a player home map. Each generated insect needs a reachable standable destination within five cells to receive a ground spawner with a 240 to 480 tick delay. The trigger destroys itself.

**What the earlier entry left out**  The buried ambush has its own proximity and visibility checks.

Related investigation · [[RW 16 - Agriculture and ecology#16.06|16.06 · Follow animal population caps, migration and predation]]

**Code and definitions**  InsectAmbush.SpawnSetup, InsectAmbush.Tick, InsectAmbush.Activate

Search local code index · [InsectAmbush](../Web/index.html#lookup=InsectAmbush)

