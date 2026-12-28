# Manned weapons and threats

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 69 - Manned weapons and threats#69.01|69.01 · Why can a pawn accept the Man command but leave a gun unmanned?]]
- [[RW 69 - Manned weapons and threats#69.02|69.02 · How does manual mortar loading differ from automatic turret staffing?]]
- [[RW 69 - Manned weapons and threats#69.03|69.03 · What happens when shell settings change after a colonist has loaded a mortar?]]
- [[RW 69 - Manned weapons and threats#69.04|69.04 · Can an artillery target remain selected while Hold Fire is enabled?]]
- [[RW 69 - Manned weapons and threats#69.05|69.05 · Why can the revenant reveal during approach, then change victims before hypnosis?]]
- [[RW 69 - Manned weapons and threats#69.06|69.06 · What connects a successful revenant hypnosis, the flesh sample and its escape state?]]

## 69.01

- [x] **Why can a pawn accept the Man command but leave a gun unmanned?**

1. A player selects a tool user and opens the manning menu on an artillery building with an interaction cell.
2. CompMannable checks reach and reservation, required work tags and layer whitelist before its callback issues ManTurret. The driver takes the turret reservation and identifies whether fuel or a shell must be fetched before occupying the interaction cell.
3. Once at the stand spot, each manning tick updates the comp's last operator and tick. MannedNow requires a spawned operator recorded within one tick, and Building_TurretGun uses this to gate weapon ticking.

**Exceptions and recovery**  Loss of touch or job interruption stops the updates and the turret can become unmanned almost immediately. The menu can accept a command before the driver discovers that no eligible nearby shell or barrel exists.

**Evidence**  `CompMannable.CompFloatMenuOptions, JobDriver_ManTurret.TryMakePreToilReservations, JobDriver_ManTurret.MakeNewToils, CompMannable.ManForATick, CompMannable.MannedNow.get, Building_TurretGun.Tick`

[Trace in browser](../Web/chains.html#69.01) · [CompMannable.CompFloatMenuOptions](../Web/index.html#lookup=CompMannable.CompFloatMenuOptions) · [JobDriver_ManTurret.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_ManTurret.TryMakePreToilReservations) · [JobDriver_ManTurret.MakeNewToils](../Web/index.html#lookup=JobDriver_ManTurret.MakeNewToils) · [CompMannable.ManForATick](../Web/index.html#lookup=CompMannable.ManForATick) · [CompMannable.get_MannedNow](../Web/index.html#lookup=CompMannable.get_MannedNow) · [Building_TurretGun.Tick](../Web/index.html#lookup=Building_TurretGun.Tick)

[[RW 09 - Combat targeting#09.07|Related investigation 09.07 · Test explosives, fire, traps, turrets and mortar scatter]]

## 69.02

- [x] **How does manual mortar loading differ from automatic turret staffing?**

1. A job to man a mortar can be requested manually or selected by a man-turrets duty. The barrel and shell can be independently missing.
2. The automatic job giver requires a reachable turret and finds reserveable nearby shell supply before issuing a 2,000-tick job with an override check. The manual driver tests whether an empty non-classic barrel requires refuel, searches eligible supplies within 40 cells and reserves one. A barrel takes a 240-tick fitting wait.
3. A missing shell uses a separate search within 40 cells. Colonists and colony mechs respect the selected shell filter. A load updates CompChangeableProjectile and consumes carried shell contents. The manning loop can jump back into these supply steps.

**Exceptions and recovery**  Automatic job selection can fail for lack of spare supply even though a loaded turret could be manually manned. GunNeedsRefueling specifically gates the mortar barrel case and classic mortars bypass that driver refuel branch.

**Evidence**  `JobGiver_ManTurrets.TryGiveJob, JobDriver_ManTurret.GunNeedsLoading, JobDriver_ManTurret.GunNeedsRefueling, JobDriver_ManTurret.FindAmmoForTurret, JobDriver_ManTurret.FindFuelForTurret, JobDriver_ManTurret.MakeNewToils, Toils_Refuel.FinalizeRefueling, CompChangeableProjectile.LoadShell`

[Trace in browser](../Web/chains.html#69.02) · [JobGiver_ManTurrets.TryGiveJob](../Web/index.html#lookup=JobGiver_ManTurrets.TryGiveJob) · [JobDriver_ManTurret.GunNeedsLoading](../Web/index.html#lookup=JobDriver_ManTurret.GunNeedsLoading) · [JobDriver_ManTurret.GunNeedsRefueling](../Web/index.html#lookup=JobDriver_ManTurret.GunNeedsRefueling) · [JobDriver_ManTurret.FindAmmoForTurret](../Web/index.html#lookup=JobDriver_ManTurret.FindAmmoForTurret) · [JobDriver_ManTurret.FindFuelForTurret](../Web/index.html#lookup=JobDriver_ManTurret.FindFuelForTurret) · [JobDriver_ManTurret.MakeNewToils](../Web/index.html#lookup=JobDriver_ManTurret.MakeNewToils) · [Toils_Refuel.FinalizeRefueling](../Web/index.html#lookup=Toils_Refuel.FinalizeRefueling) · [CompChangeableProjectile.LoadShell](../Web/index.html#lookup=CompChangeableProjectile.LoadShell)

[[RW 09 - Combat targeting#09.09|Related investigation 09.09 · Check whether each weapon has ammunition, reload or suppression behavior]]

## 69.03

- [x] **What happens when shell settings change after a colonist has loaded a mortar?**

1. A changeable-projectile turret contains a shell that the latest filter excludes. A colonist is manning it.
2. On the turret tick, the extract-capable and colonist-manned branch tests the already loaded shell against its new filter. When excluded, ExtractShell removes the load and tries to place the resulting shell nearby.
3. The operator's manning loop sees the empty projectile comp and returns to its shell-selection step, using the updated allowances. A player can also use the extract command when offered.

**Exceptions and recovery**  If the new filter and nearby supply have no common option, loading fails even when disallowed shells are visibly close. Unmanned or otherwise extract-ineligible turrets can keep the old load until an eligible branch runs.

**Evidence**  `Building_TurretGun.Tick, Building_TurretGun.GetGizmos, Building_TurretGun.ExtractShell, CompChangeableProjectile.RemoveShell, JobDriver_ManTurret.MakeNewToils, JobDriver_ManTurret.FindAmmoForTurret`

[Trace in browser](../Web/chains.html#69.03) · [Building_TurretGun.Tick](../Web/index.html#lookup=Building_TurretGun.Tick) · [Building_TurretGun.GetGizmos](../Web/index.html#lookup=Building_TurretGun.GetGizmos) · [Building_TurretGun.ExtractShell](../Web/index.html#lookup=Building_TurretGun.ExtractShell) · [CompChangeableProjectile.RemoveShell](../Web/index.html#lookup=CompChangeableProjectile.RemoveShell) · [JobDriver_ManTurret.MakeNewToils](../Web/index.html#lookup=JobDriver_ManTurret.MakeNewToils) · [JobDriver_ManTurret.FindAmmoForTurret](../Web/index.html#lookup=JobDriver_ManTurret.FindAmmoForTurret)

[[RW 09 - Combat targeting#09.09|Related investigation 09.09 · Check whether each weapon has ammunition, reload or suppression behavior]]

## 69.04

- [x] **Can an artillery target remain selected while Hold Fire is enabled?**

1. A turret receives a valid target while the hold-fire setting is active, or the toggle is activated after a target was already chosen.
2. OrderAttack checks validity and minimum and maximum range. A valid new target is stored as forcedTarget, and when cooldown allows it invokes the normal start attempt. The hold flag can reject actual firing and show a warning while keeping the new target.
3. Clicking Hold Fire on after a previous target is different: the toggle callback clears the forced target and warmup through ResetForcedTarget. A destroyed target is also cleared by the tick path.

**Exceptions and recovery**  The tick path clears forced targets where the turret loses eligibility to accept them and clears hold fire where the toggle is no longer allowed. A started projectile has its own lifecycle once launched.

**Evidence**  `Building_TurretGun.OrderAttack, Building_TurretGun.GetGizmos, Building_TurretGun.ResetForcedTarget, Building_TurretGun.TryStartShootSomething, Building_TurretGun.Tick`

[Trace in browser](../Web/chains.html#69.04) · [Building_TurretGun.OrderAttack](../Web/index.html#lookup=Building_TurretGun.OrderAttack) · [Building_TurretGun.GetGizmos](../Web/index.html#lookup=Building_TurretGun.GetGizmos) · [Building_TurretGun.ResetForcedTarget](../Web/index.html#lookup=Building_TurretGun.ResetForcedTarget) · [Building_TurretGun.TryStartShootSomething](../Web/index.html#lookup=Building_TurretGun.TryStartShootSomething) · [Building_TurretGun.Tick](../Web/index.html#lookup=Building_TurretGun.Tick)

[[RW 09 - Combat targeting#09.05|Related investigation 09.05 · Trace aiming, cooldown, burst retargeting and interruption]]

## 69.05

- [x] **Why can the revenant reveal during approach, then change victims before hypnosis?**

1. The revenant enters its attack job with a selected enemy target in ordinary map play.
2. Notify_Starting copies the live enemy target into the job. The stalk phase follows the victim and periodically checks for a closer eligible target within ten cells. At the population-dependent reveal range it forces visibility and slows the simulation to normal speed.
3. On a free stance at melee reach, it adds the target to the temporary hypnosis registry for 2,500 ticks and starts the touch-required hypnosis toil. The persistent hypnosis effect is applied only after the later completion path.

**Exceptions and recovery**  A despawned or off-map victim at stalk finish, or a failed path, ends stale temporary hypnosis where applicable, then seeks another candidate within 20 cells. With none found the component switches to Wander.

**Evidence**  `JobGiver_RevenantAttack.TryGiveJob, JobDriver_RevenantAttack.Notify_Starting, JobDriver_RevenantAttack.MakeNewToils, JobDriver_RevenantAttack.Notify_PatherFailed, RevenantUtility.GetClosestTargetInRadius, GameComponent_Anomaly.Hypnotize, GameComponent_Anomaly.EndHypnotize`

[Trace in browser](../Web/chains.html#69.05) · [JobGiver_RevenantAttack.TryGiveJob](../Web/index.html#lookup=JobGiver_RevenantAttack.TryGiveJob) · [JobDriver_RevenantAttack.Notify_Starting](../Web/index.html#lookup=JobDriver_RevenantAttack.Notify_Starting) · [JobDriver_RevenantAttack.MakeNewToils](../Web/index.html#lookup=JobDriver_RevenantAttack.MakeNewToils) · [JobDriver_RevenantAttack.Notify_PatherFailed](../Web/index.html#lookup=JobDriver_RevenantAttack.Notify_PatherFailed) · [RevenantUtility.GetClosestTargetInRadius](../Web/index.html#lookup=RevenantUtility.GetClosestTargetInRadius) · [GameComponent_Anomaly.Hypnotize](../Web/index.html#lookup=GameComponent_Anomaly.Hypnotize) · [GameComponent_Anomaly.EndHypnotize](../Web/index.html#lookup=GameComponent_Anomaly.EndHypnotize)

[[RW 32 - Anomaly#32.04|Related investigation 32.04 · Run each entity’s reveal, attack, containment and countermeasure]]

## 69.06

- [x] **What connects a successful revenant hypnosis, the flesh sample and its escape state?**

1. The revenant reached its victim and entered the touch-required hypnosis phase. Damage during the attack may have set injuredWhileAttacking.
2. The phase stores an end tick from its unhypnotized-colonist curve. Losing touch fails the toil. If the revenant is stunned it waits even after that end tick. When the completion gate passes, CompRevenant.Hypnotize applies the lasting hediff and records the victim.
3. A set injury flag produces a flesh chunk with the same biosignature and clears that flag. Escape begins, and the hypnosis toil's finish action removes the temporary registry entry. The later escape driver schedules invisibility and can leave additional smears after matching biosignature analysis.

**Exceptions and recovery**  Hitting the creature can set the sample condition without preventing completion. Interrupting before the completion gate does not run the sample or permanent-hypnosis branch, and breaking touch and stunning have different effects on job progression.

**Evidence**  `JobDriver_RevenantAttack.MakeNewToils, CompRevenant.PostPostApplyDamage, CompRevenant.Hypnotize, GameComponent_Anomaly.EndHypnotize, JobDriver_RevenantEscape.MakeNewToils`

[Trace in browser](../Web/chains.html#69.06) · [JobDriver_RevenantAttack.MakeNewToils](../Web/index.html#lookup=JobDriver_RevenantAttack.MakeNewToils) · [CompRevenant.PostPostApplyDamage](../Web/index.html#lookup=CompRevenant.PostPostApplyDamage) · [CompRevenant.Hypnotize](../Web/index.html#lookup=CompRevenant.Hypnotize) · [GameComponent_Anomaly.EndHypnotize](../Web/index.html#lookup=GameComponent_Anomaly.EndHypnotize) · [JobDriver_RevenantEscape.MakeNewToils](../Web/index.html#lookup=JobDriver_RevenantEscape.MakeNewToils)

[[RW 32 - Anomaly#32.04|Related investigation 32.04 · Run each entity’s reveal, attack, containment and countermeasure]]

