# Combat orders

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 62 - Combat orders#62.01|62.01 · What happens to queued work and carried items when Draft is toggled?]]
- [[RW 62 - Combat orders#62.02|62.02 · Does switching off Fire at Will disable all combat actions?]]
- [[RW 62 - Combat orders#62.03|62.03 · Why do pawns in the same drafted group take different actions against one target?]]
- [[RW 62 - Combat orders#62.04|62.04 · How does clicking a weapon gizmo differ from directly ordering a right-click attack?]]
- [[RW 62 - Combat orders#62.05|62.05 · Why does a drafted Go Here order near a map edge sometimes leave the map?]]
- [[RW 62 - Combat orders#62.06|62.06 · How does a drafted field-tend order pick medicine and keep a patient still?]]
- [[RW 62 - Combat orders#62.07|62.07 · How does Carry to Exit choose between a portal and a normal caravan edge?]]
- [[RW 62 - Combat orders#62.08|62.08 · Why can Capture be unavailable while Rescue is possible for the same downed pawn?]]

## 62.01

- [x] **What happens to queued work and carried items when Draft is toggled?**

1. A selected pawn is awake and controllable and may have prior prioritized work, queued jobs or a carried object.
2. The draft gizmo changes Drafted. The setter clears prioritized work and queues, re-enables fire at will and interrupts a player-interruptible job. Drafting can end voluntary group membership, drop packing items and wake a dormant pawn. Undrafting releases destination reservations.
3. A pawn undrafted while carrying an ordinary object can drop it and interrupt the active job. With a suckling baby, the undraft path starts a bring-to-safety job that keeps the carried baby. Food being eaten from inventory is moved back there before job interruption.

**Exceptions and recovery**  The setter only interrupts player-interruptible jobs through this branch. Downing and deathrest disable the gizmo, while mechanitor restrictions can separately disable drafting a mech.

**Evidence**  `Pawn_DraftController.GetGizmos, Pawn_DraftController.Drafted.set, Pawn_JobTracker.IsCurrentJobPlayerInterruptible, Pawn_JobTracker.ClearQueuedJobs, Pawn_JobTracker.StartJob, ChildcareUtility.MakeBringBabyToSafetyJob`

[Trace in browser](../Web/chains.html#62.01) · [Pawn_DraftController.GetGizmos](../Web/index.html#lookup=Pawn_DraftController.GetGizmos) · [Pawn_DraftController.get_Drafted](../Web/index.html#lookup=Pawn_DraftController.get_Drafted) · [Pawn_JobTracker.IsCurrentJobPlayerInterruptible](../Web/index.html#lookup=Pawn_JobTracker.IsCurrentJobPlayerInterruptible) · [Pawn_JobTracker.ClearQueuedJobs](../Web/index.html#lookup=Pawn_JobTracker.ClearQueuedJobs) · [Pawn_JobTracker.StartJob](../Web/index.html#lookup=Pawn_JobTracker.StartJob) · [ChildcareUtility.MakeBringBabyToSafetyJob](../Web/index.html#lookup=ChildcareUtility.MakeBringBabyToSafetyJob)

[[RW 01 - Pawn decisions#01.04|Related investigation 01.04 · Test forced orders, queued orders and drafting]]

## 62.02

- [x] **Does switching off Fire at Will disable all combat actions?**

1. A drafted pawn with a ranged weapon has an active combat wait or is warming up a shot.
2. The gizmo toggles FireAtWill. Turning it off soft-cancels a warmup. Wait_Combat still enters CheckForAutoAttack but its ranged branch checks fire-at-will before searching for an eligible visible threat.
3. The same wait function has earlier nearby melee and fire-beating logic with their own gates. A separately ordered AttackStatic uses its own attack driver, so the toggle is neither a general melee stop nor a ban on new explicit fire orders.

**Exceptions and recovery**  The toggle does not remove a projectile that already launched. Draft changes or changing primary weapon can reset FireAtWill to true later.

**Evidence**  `Pawn_DraftController.GetGizmos, Pawn_DraftController.FireAtWill.set, Pawn_DraftController.Notify_PrimaryWeaponChanged, Pawn_StanceTracker.CancelBusyStanceSoft, JobDriver_Wait.CheckForAutoAttack, JobDriver_AttackStatic.MakeNewToils`

[Trace in browser](../Web/chains.html#62.02) · [Pawn_DraftController.GetGizmos](../Web/index.html#lookup=Pawn_DraftController.GetGizmos) · [Pawn_DraftController.get_FireAtWill](../Web/index.html#lookup=Pawn_DraftController.get_FireAtWill) · [Pawn_DraftController.Notify_PrimaryWeaponChanged](../Web/index.html#lookup=Pawn_DraftController.Notify_PrimaryWeaponChanged) · [Pawn_StanceTracker.CancelBusyStanceSoft](../Web/index.html#lookup=Pawn_StanceTracker.CancelBusyStanceSoft) · [JobDriver_Wait.CheckForAutoAttack](../Web/index.html#lookup=JobDriver_Wait.CheckForAutoAttack) · [JobDriver_AttackStatic.MakeNewToils](../Web/index.html#lookup=JobDriver_AttackStatic.MakeNewToils)

[[RW 09 - Combat targeting#09.02|Related investigation 09.02 · Compare drafted fire, automatic responses and hunting]]

## 62.03

- [x] **Why do pawns in the same drafted group take different actions against one target?**

1. A player right-clicks an eligible target with multiple drafted pawns selected. Some have a usable shot and others only a reachable melee attack.
2. The provider builds a list from pawns with a valid attack callback. It tries a ranged action first, then melee. Its single group action plays a marker derived from the first eligible pawn and obtains each attack callback again before invoking it.
3. One order can therefore issue different job types to different pawns. The marker does not establish the individual action. An invalid pawn is excluded and a changed pawn or target state can still suppress that pawn's callback at activation.

**Exceptions and recovery**  Mechs outside command range fail their eligibility check. With no eligible pawns the provider can show a disabled reason or no option. Nonhostile quick-targetable buildings follow a separate auto-takeable test.

**Evidence**  `FloatMenuOptionProvider_DraftedAttack.GetMultiselectAttackOption, FloatMenuOptionProvider_DraftedAttack.GetAttackAction, FloatMenuUtility.GetRangedAttackAction, FloatMenuUtility.GetMeleeAttackAction, Pawn_JobTracker.TryTakeOrderedJob`

[Trace in browser](../Web/chains.html#62.03) · [FloatMenuOptionProvider_DraftedAttack.GetMultiselectAttackOption](../Web/index.html#lookup=FloatMenuOptionProvider_DraftedAttack.GetMultiselectAttackOption) · [FloatMenuOptionProvider_DraftedAttack.GetAttackAction](../Web/index.html#lookup=FloatMenuOptionProvider_DraftedAttack.GetAttackAction) · [FloatMenuUtility.GetRangedAttackAction](../Web/index.html#lookup=FloatMenuUtility.GetRangedAttackAction) · [FloatMenuUtility.GetMeleeAttackAction](../Web/index.html#lookup=FloatMenuUtility.GetMeleeAttackAction) · [Pawn_JobTracker.TryTakeOrderedJob](../Web/index.html#lookup=Pawn_JobTracker.TryTakeOrderedJob)

[[RW 09 - Combat targeting#09.02|Related investigation 09.02 · Compare drafted fire, automatic responses and hunting]]

## 62.04

- [x] **How does clicking a weapon gizmo differ from directly ordering a right-click attack?**

1. A weapon verb is available and the player starts a targeting cursor through its command gizmo.
2. ProcessInput starts targeting the chosen verb or appends a pawn sharing the verb properties to the existing targeting session. After clicking, Targeter dispatches to each applicable pawn targeting verb or orders selected turrets to attack. Verb.OrderForceTarget chooses AttackMelee, AttackStatic or UseVerbOnThing.
3. A ranged weapon job stores the chosen verb and target. A forced melee job against a downed pawn can mark killIncappedTarget. AttackStatic drives TryStartAttack on the target and counts attacks initiated.

**Exceptions and recovery**  A target adjacent and inside effective minimum range is rejected by OrderForceTarget. During AttackStatic, a job with the applicable stop flags can end when the target can no longer be hit.

**Evidence**  `Command_VerbTarget.ProcessInput, Targeter.OrderVerbForceTarget, Targeter.OrderPawnForceTarget, Verb.OrderForceTarget, JobDriver_AttackStatic.MakeNewToils`

[Trace in browser](../Web/chains.html#62.04) · [Command_VerbTarget.ProcessInput](../Web/index.html#lookup=Command_VerbTarget.ProcessInput) · [Targeter.OrderVerbForceTarget](../Web/index.html#lookup=Targeter.OrderVerbForceTarget) · [Targeter.OrderPawnForceTarget](../Web/index.html#lookup=Targeter.OrderPawnForceTarget) · [Verb.OrderForceTarget](../Web/index.html#lookup=Verb.OrderForceTarget) · [JobDriver_AttackStatic.MakeNewToils](../Web/index.html#lookup=JobDriver_AttackStatic.MakeNewToils)

[[RW 09 - Combat targeting#09.05|Related investigation 09.05 · Trace aiming, cooldown, burst retargeting and interruption]]

## 62.05

- [x] **Why does a drafted Go Here order near a map edge sometimes leave the map?**

1. The player clicks an exit-grid cell or a normal neighboring square with a drafted pawn.
2. The move provider first finds a standable nearby cell and checks reachability and mech command range. Its callback selects a destination near the click, then PawnGotoAction makes Goto and checks the original click cell for exit status.
3. A click on the exit grid sets exitMapOnArrival for a non-mech. On arrival at an edge or exit cell, the driver's exit branch can call Pawn.ExitMap with caravan join or creation allowed. A colony mech does not get the flag through the same click.

**Exceptions and recovery**  On a temporary map without the exit-grid behavior, near-edge clicks can instead show a caravan reform message. The action also avoids issuing duplicate Go Here jobs for an unchanged destination.

**Evidence**  `FloatMenuOptionProvider_DraftedMove.GetSingleOption, FloatMenuOptionProvider_DraftedMove.PawnCanGoto, FloatMenuOptionProvider_DraftedMove.PawnGotoAction, RCellFinder.BestOrderedGotoDestNear, JobDriver_Goto.MakeNewToils, JobDriver_Goto.TryExitMap`

[Trace in browser](../Web/chains.html#62.05) · [FloatMenuOptionProvider_DraftedMove.GetSingleOption](../Web/index.html#lookup=FloatMenuOptionProvider_DraftedMove.GetSingleOption) · [FloatMenuOptionProvider_DraftedMove.PawnCanGoto](../Web/index.html#lookup=FloatMenuOptionProvider_DraftedMove.PawnCanGoto) · [FloatMenuOptionProvider_DraftedMove.PawnGotoAction](../Web/index.html#lookup=FloatMenuOptionProvider_DraftedMove.PawnGotoAction) · [RCellFinder.BestOrderedGotoDestNear](../Web/index.html#lookup=RCellFinder.BestOrderedGotoDestNear) · [JobDriver_Goto.MakeNewToils](../Web/index.html#lookup=JobDriver_Goto.MakeNewToils) · [JobDriver_Goto.TryExitMap](../Web/index.html#lookup=JobDriver_Goto.TryExitMap)

[[RW 23 - Caravans and travel#23.07|Related investigation 23.07 · Follow combat survivors, map exit and abandoned supplies]]

## 62.06

- [x] **How does a drafted field-tend order pick medicine and keep a patient still?**

1. A drafted doctor selects a valid patient with tendable injuries and may be carrying medicine.
2. The menu searches inventory only and issues TendPatient with draftedTend. When medicine is available and the patient can be reserved it can also offer an explicit no-medicine version. The driver uses a wait with the patient for another-pawn drafted tending.
3. WaitWith maintains the patient's posture for the duration, calculated from 600 divided by MedicalTendSpeed. FinalizeTend applies the tending. The wait's finish action releases an ordinary waiting job on the patient.

**Exceptions and recovery**  Medicine policy is checked again by the driver, self-tending can be disabled and the wait fails if the patient can no longer be reached immediately. A drafted field order does not search a remote stockpile for supplies.

**Evidence**  `FloatMenuOptionProvider_DraftedTend.GetOptionsFor, HealthAIUtility.FindBestMedicine, JobDriver_TendPatient.MakeNewToils, Toils_General.WaitWith, Toils_Tend.FinalizeTend`

[Trace in browser](../Web/chains.html#62.06) · [FloatMenuOptionProvider_DraftedTend.GetOptionsFor](../Web/index.html#lookup=FloatMenuOptionProvider_DraftedTend.GetOptionsFor) · [HealthAIUtility.FindBestMedicine](../Web/index.html#lookup=HealthAIUtility.FindBestMedicine) · [JobDriver_TendPatient.MakeNewToils](../Web/index.html#lookup=JobDriver_TendPatient.MakeNewToils) · [Toils_General.WaitWith](../Web/index.html#lookup=Toils_General.WaitWith) · [Toils_Tend.FinalizeTend](../Web/index.html#lookup=Toils_Tend.FinalizeTend)

[[RW 10 - Injury and medicine#10.05|Related investigation 10.05 · Trace doctor choice, medicine policy, tending and self-tend]]

## 62.07

- [x] **How does Carry to Exit choose between a portal and a normal caravan edge?**

1. A pawn chooses the order on a downed and reachable target, with the map providing either a pocket portal or a surface exit.
2. In a pocket map the menu finds a portal and issues CarryDownedPawnToPortal with the portal and casualty as separate targets. Otherwise it finds an exit spot and issues CarryDownedPawnToExit with failIfCantJoinOrCreateCaravan set.
3. The portal driver reserves and collects the casualty before executing its portal base toils. The surface driver uses the kidnap-derived take-and-exit path, then calls Pawn.ExitMap when it reaches the edge or exit cell. The menu label can distinguish carrying a colony pawn from taking a foreign pawn.

**Exceptions and recovery**  Missing path or portal disables the order. If the casualty recovers and is awake during pickup, the job can fail, and the surface toils can still fail later when caravan exit becomes unavailable.

**Evidence**  `FloatMenuOptionProvider_CarryPawnToExit.GetSingleOptionFor, RCellFinder.TryFindExitPortal, RCellFinder.TryFindBestExitSpot, JobDriver_TakeAndEnterPortal.MakeNewToils, JobDriver_Kidnap.MakeNewToils, JobDriver_TakeAndExitMap.MakeNewToils, Jobs_Work.xml`

[Trace in browser](../Web/chains.html#62.07) · [FloatMenuOptionProvider_CarryPawnToExit.GetSingleOptionFor](../Web/index.html#lookup=FloatMenuOptionProvider_CarryPawnToExit.GetSingleOptionFor) · [RCellFinder.TryFindExitPortal](../Web/index.html#lookup=RCellFinder.TryFindExitPortal) · [RCellFinder.TryFindBestExitSpot](../Web/index.html#lookup=RCellFinder.TryFindBestExitSpot) · [JobDriver_TakeAndEnterPortal.MakeNewToils](../Web/index.html#lookup=JobDriver_TakeAndEnterPortal.MakeNewToils) · [JobDriver_Kidnap.MakeNewToils](../Web/index.html#lookup=JobDriver_Kidnap.MakeNewToils) · [JobDriver_TakeAndExitMap.MakeNewToils](../Web/index.html#lookup=JobDriver_TakeAndExitMap.MakeNewToils)

[[RW 23 - Caravans and travel#23.07|Related investigation 23.07 · Follow combat survivors, map exit and abandoned supplies]]

## 62.08

- [x] **Why can Capture be unavailable while Rescue is possible for the same downed pawn?**

1. The player inspects a downed pawn who may be eligible for rescue or capture.
2. Rescue asks HealthAIUtility if the target can be rescued, then looks for a non-prisoner bed. Capture first checks CanBeCaptured then searches with GuestStatus.Prisoner. Each retry can ignore existing reservations during bed selection and shows a distinct missing-bed reason when no bed is found.
3. Acceptance queues a specific pawn and bed in a take-to-bed job. A capture path can update the casualty's prisoner status through the take-to-bed driver before tucking them into the bed. The rescue path uses its own rescued state.

**Exceptions and recovery**  A bed found while ignoring reservations still does not guarantee a successful job claim or continued access. Changing prisoner bed assignment can therefore remove Capture without removing a reachable rescue bed.

**Evidence**  `FloatMenuOptionProvider_CapturePawn.GetSingleOptionFor, FloatMenuOptionProvider_RescuePawn.GetSingleOptionFor, HealthAIUtility.CanRescueNow, RestUtility.FindBedFor, JobDriver_TakeToBed.MakeNewToils, JobDriver_TakeToBed.CheckMakeTakeePrisoner`

[Trace in browser](../Web/chains.html#62.08) · [FloatMenuOptionProvider_CapturePawn.GetSingleOptionFor](../Web/index.html#lookup=FloatMenuOptionProvider_CapturePawn.GetSingleOptionFor) · [FloatMenuOptionProvider_RescuePawn.GetSingleOptionFor](../Web/index.html#lookup=FloatMenuOptionProvider_RescuePawn.GetSingleOptionFor) · [HealthAIUtility.CanRescueNow](../Web/index.html#lookup=HealthAIUtility.CanRescueNow) · [RestUtility.FindBedFor](../Web/index.html#lookup=RestUtility.FindBedFor) · [JobDriver_TakeToBed.MakeNewToils](../Web/index.html#lookup=JobDriver_TakeToBed.MakeNewToils) · [JobDriver_TakeToBed.CheckMakeTakeePrisoner](../Web/index.html#lookup=JobDriver_TakeToBed.CheckMakeTakeePrisoner)

[[RW 10 - Injury and medicine#10.04|Related investigation 10.04 · Test blood loss, rescue order and unreachable beds]]

