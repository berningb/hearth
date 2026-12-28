# Guests and captivity

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 65 - Guests and captivity#65.01|65.01 · How can one prisoner be queued for conversion and hemogen farming at the same time?]]
- [[RW 65 - Guests and captivity#65.02|65.02 · Who can act on the ideology target chosen in the prisoner tab?]]
- [[RW 65 - Guests and captivity#65.03|65.03 · What changes when Reduce Will is switched to Enslave?]]
- [[RW 65 - Guests and captivity#65.04|65.04 · How does selecting Interrogate differ from a medical inspection for a hidden entity?]]
- [[RW 65 - Guests and captivity#65.05|65.05 · When does the Suppress selection actually increase a slave's suppression?]]
- [[RW 65 - Guests and captivity#65.06|65.06 · What makes a permitted prisoner bloodfeed consume hemogen and change recruitment resistance?]]
- [[RW 65 - Guests and captivity#65.07|65.07 · What does canceling the slave execution confirmation restore?]]

## 65.01

- [x] **How can one prisoner be queued for conversion and hemogen farming at the same time?**

1. The prisoner tab builds separate exclusive rows and nonexclusive checkboxes from interaction definitions. The Hemogen Farm definition is nonexclusive and hidden for an active Hemogenic gene.
2. The checkbox callback toggles the nonexclusive mode and can immediately create an ExtractHemogenPack bill. The guard checks a spawned candidate with consciousness above 0.45, no blood-loss hediff, eligible recipe and no duplicate bill. Later 15,000-tick hash checks can create a replacement bill once eligibility returns.
3. Doctor completion produces a hemogen pack and adds 0.45 blood-loss severity, with a possible faction violation report. The exclusive conversion or recruitment choice remains stored separately.

**Exceptions and recovery**  Disabling the checkbox removes the existing matching bill. Disabled eligibility prevents queue creation, and the recipe rechecks usable blood before spawning the pack. A prisoner that has not recovered from blood loss is not repeatedly queued by the automatic path.

**Evidence**  `ITab_Pawn_Visitor.DrawNonExclusiveInteractionRow, ITab_Pawn_Visitor.NonExclusiveInteractionToggled, Pawn_GuestTracker.ToggleNonExclusiveInteraction, Pawn_GuestTracker.GuestTrackerTickInterval, SanguophageUtility.CanSafelyBeQueuedForHemogenExtraction, Recipe_ExtractHemogen.ApplyOnPawn`

[Trace in browser](../Web/chains.html#65.01) · [ITab_Pawn_Visitor.DrawNonExclusiveInteractionRow](../Web/index.html#lookup=ITab_Pawn_Visitor.DrawNonExclusiveInteractionRow) · [ITab_Pawn_Visitor.NonExclusiveInteractionToggled](../Web/index.html#lookup=ITab_Pawn_Visitor.NonExclusiveInteractionToggled) · [Pawn_GuestTracker.ToggleNonExclusiveInteraction](../Web/index.html#lookup=Pawn_GuestTracker.ToggleNonExclusiveInteraction) · [Pawn_GuestTracker.GuestTrackerTickInterval](../Web/index.html#lookup=Pawn_GuestTracker.GuestTrackerTickInterval) · [SanguophageUtility.CanSafelyBeQueuedForHemogenExtraction](../Web/index.html#lookup=SanguophageUtility.CanSafelyBeQueuedForHemogenExtraction) · [Recipe_ExtractHemogen.ApplyOnPawn](../Web/index.html#lookup=Recipe_ExtractHemogen.ApplyOnPawn)

[[RW 14 - Captivity and visitors#14.02|Related investigation 14.02 · Test cell ownership, feeding, tending and prison breaks]]

## 65.02

- [x] **Who can act on the ideology target chosen in the prisoner tab?**

1. Clicking Convert stores the exclusive mode and initializes an unset target to the colony’s primary ideology. The adjacent icon opens a list that contains the player's ideologies.
2. The nested button callback changes ideoForConversion only when a warden of that ideology is available for the menu. The work giver later requires an awake secure prisoner, a talking and reserving warden who holds that exact ideology, and a recipient whose current ideology differs.
3. The driver approaches, chats and retries an interactable position. It records the last interaction and calls ConvertIdeoAttempt, which lowers certainty and can switch the recipient to the initiator’s ideology. The success letter can mention loss of the recipient’s old role.

**Exceptions and recovery**  An unset or unavailable matching warden can leave the mode selected with no job. Schedule, mental state, security or loss of the selected mode can interrupt. A failed conversion on a prisoner uses the ordinary failure branch without the free recipient’s offended or social fight branch.

**Evidence**  `ITab_Pawn_Visitor.DoPrisonerTab, ITab_Pawn_Visitor.InteractionModeChanged, ITab_Pawn_Visitor.ColonyHasAnyWardenOfIdeo, WorkGiver_Warden_Convert.JobOnThing, JobDriver_ConvertPrisoner.MakeNewToils, Toils_Interpersonal.TryConvert, InteractionWorker_ConvertIdeoAttempt.Interacted`

[Trace in browser](../Web/chains.html#65.02) · [ITab_Pawn_Visitor.DoPrisonerTab](../Web/index.html#lookup=ITab_Pawn_Visitor.DoPrisonerTab) · [ITab_Pawn_Visitor.InteractionModeChanged](../Web/index.html#lookup=ITab_Pawn_Visitor.InteractionModeChanged) · [ITab_Pawn_Visitor.ColonyHasAnyWardenOfIdeo](../Web/index.html#lookup=ITab_Pawn_Visitor.ColonyHasAnyWardenOfIdeo) · [WorkGiver_Warden_Convert.JobOnThing](../Web/index.html#lookup=WorkGiver_Warden_Convert.JobOnThing) · [JobDriver_ConvertPrisoner.MakeNewToils](../Web/index.html#lookup=JobDriver_ConvertPrisoner.MakeNewToils) · [Toils_Interpersonal.TryConvert](../Web/index.html#lookup=Toils_Interpersonal.TryConvert) · [InteractionWorker_ConvertIdeoAttempt.Interacted](../Web/index.html#lookup=InteractionWorker_ConvertIdeoAttempt.Interacted)

[[RW 29 - Ideology#29.01|Related investigation 29.01 · Compare fixed and fluid ideologies, reforms and generated beliefs]]

## 65.03

- [x] **What changes when Reduce Will is switched to Enslave?**

1. The prisoner tab stores one exclusive mode. Enslave can be selected even if no willing warden is present, in which case the tab issues a caution. Will and recruit resistance are separate values.
2. The warden work giver builds an eligible prisoner job. Both modes share the will-reduction path, and the operation checks security, wakefulness and schedule. Positive will is reduced according to negotiation. Inspired Recruitment under Enslave can bypass that reduction stage.
3. At the terminal interaction Reduce Will exits without enslavement. Enslave emits the Enslaved quest signal, then attempts to change the prisoner to Slave guest status, log history and unlock clothing. A completed first enslavement records a separate history event.

**Exceptions and recovery**  An eligible creepjoiner can become aggressive and abort the actual state change even after the quest signal was emitted. Missing wardens, invalid security or an earlier mode change can stop the job before that point.

**Evidence**  `ITab_Pawn_Visitor.DrawExclusiveInteractionRow, ITab_Pawn_Visitor.InteractionModeChanged, WorkGiver_Warden_Enslave.JobOnThing, JobDriver_EnslaveOrReduceWillPrisoner.MakeNewToils, InteractionWorker_EnslaveAttempt.Interacted, GenGuest.TryEnslavePrisoner`

[Trace in browser](../Web/chains.html#65.03) · [ITab_Pawn_Visitor.DrawExclusiveInteractionRow](../Web/index.html#lookup=ITab_Pawn_Visitor.DrawExclusiveInteractionRow) · [ITab_Pawn_Visitor.InteractionModeChanged](../Web/index.html#lookup=ITab_Pawn_Visitor.InteractionModeChanged) · [WorkGiver_Warden_Enslave.JobOnThing](../Web/index.html#lookup=WorkGiver_Warden_Enslave.JobOnThing) · [JobDriver_EnslaveOrReduceWillPrisoner.MakeNewToils](../Web/index.html#lookup=JobDriver_EnslaveOrReduceWillPrisoner.MakeNewToils) · [InteractionWorker_EnslaveAttempt.Interacted](../Web/index.html#lookup=InteractionWorker_EnslaveAttempt.Interacted) · [GenGuest.TryEnslavePrisoner](../Web/index.html#lookup=GenGuest.TryEnslavePrisoner)

[[RW 14 - Captivity and visitors#14.03|Related investigation 14.03 · Compare resistance, recruitment, release and execution]]

## 65.04

- [x] **How does selecting Interrogate differ from a medical inspection for a hidden entity?**

1. The Anomaly prisoner tab hides the Interrogate mode until gray flesh has appeared, independently of whether the selected prisoner is infected.
2. A warden must reserve an awake prisoner, meet Talking requirements and pass the interaction schedule. The driver runs up to three interrogation loops, each going to the prisoner and choosing an interactable position before attempting an InterrogateIdentity interaction.
3. A successful interaction rolls 0.15 times the warden’s SocialImpact. Only an undetected Metalhorror implant can respond. A second 0.5 check is passed to the implant’s Detect call and the utility can send a subtle detection letter.

**Exceptions and recovery**  The job can fail if the prisoner is no longer secure, is asleep, despawns or enters a mental state. The random roll can fail, and a successful skill roll on an uninfected pawn cannot produce a detection. A lack of detection does not establish the prisoner is clear.

**Evidence**  `ITab_Pawn_Visitor.DoPrisonerTab, WorkGiver_Warden_InterrogateIdentity.JobOnThing, JobDriver_InterrogatePrisoner.MakeNewToils, Toils_Interpersonal.Interrogate, InteractionWorker_InterrogateIdentity.Interacted, InterrogateUtility.GetChance, MetalhorrorUtility.Detect`

[Trace in browser](../Web/chains.html#65.04) · [ITab_Pawn_Visitor.DoPrisonerTab](../Web/index.html#lookup=ITab_Pawn_Visitor.DoPrisonerTab) · [WorkGiver_Warden_InterrogateIdentity.JobOnThing](../Web/index.html#lookup=WorkGiver_Warden_InterrogateIdentity.JobOnThing) · [JobDriver_InterrogatePrisoner.MakeNewToils](../Web/index.html#lookup=JobDriver_InterrogatePrisoner.MakeNewToils) · [Toils_Interpersonal.Interrogate](../Web/index.html#lookup=Toils_Interpersonal.Interrogate) · [InteractionWorker_InterrogateIdentity.Interacted](../Web/index.html#lookup=InteractionWorker_InterrogateIdentity.Interacted) · [InterrogateUtility.GetChance](../Web/index.html#lookup=InterrogateUtility.GetChance) · [MetalhorrorUtility.Detect](../Web/index.html#lookup=MetalhorrorUtility.Detect)

[[RW 32 - Anomaly#32.05|Related investigation 32.05 · Follow infections, hidden entities and detection]]

## 65.05

- [x] **When does the Suppress selection actually increase a slave's suppression?**

1. The Slave tab stores a chosen interaction mode and shows the suppression bar and decay. A normal suppression visit can become due below 0.7 suppression at more than 60,000 ticks since the preceding timestamp.
2. The warden needs a reservable awake nondowned target under Suppress mode. The driver approaches, writes the last-suppressed timestamp before performing the Suppress social interaction, and forces a brief wait on the target.
3. A successful interaction adds suppression using the warden’s SuppressionPower times the current-level curve and the need maximum. The resulting need is one input to the future rebellion calculation.

**Exceptions and recovery**  An invalid, forbidden, asleep or mentally unstable target can stop execution. Timestamp and change in suppression do not occur in the same callback: a failed interaction after timestamping can postpone another visit without adding suppression.

**Evidence**  `ITab_Pawn_Visitor.DoSlaveTab, Need_Suppression.get_CanBeSuppressedNow, Pawn_GuestTracker.get_ScheduledForSlaveSuppression, WorkGiver_Warden_SuppressSlave.JobOnThing, JobDriver_SuppressSlave.SetLastSuppressionTime, JobDriver_SuppressSlave.TrySuppress, InteractionWorker_Suppress.Interacted, SlaveRebellionUtility.IncrementInteractionSuppression`

[Trace in browser](../Web/chains.html#65.05) · [ITab_Pawn_Visitor.DoSlaveTab](../Web/index.html#lookup=ITab_Pawn_Visitor.DoSlaveTab) · [Need_Suppression.get_CanBeSuppressedNow](../Web/index.html#lookup=Need_Suppression.get_CanBeSuppressedNow) · [Pawn_GuestTracker.get_ScheduledForSlaveSuppression](../Web/index.html#lookup=Pawn_GuestTracker.get_ScheduledForSlaveSuppression) · [WorkGiver_Warden_SuppressSlave.JobOnThing](../Web/index.html#lookup=WorkGiver_Warden_SuppressSlave.JobOnThing) · [JobDriver_SuppressSlave.SetLastSuppressionTime](../Web/index.html#lookup=JobDriver_SuppressSlave.SetLastSuppressionTime) · [JobDriver_SuppressSlave.TrySuppress](../Web/index.html#lookup=JobDriver_SuppressSlave.TrySuppress) · [InteractionWorker_Suppress.Interacted](../Web/index.html#lookup=InteractionWorker_Suppress.Interacted) · [SlaveRebellionUtility.IncrementInteractionSuppression](../Web/index.html#lookup=SlaveRebellionUtility.IncrementInteractionSuppression)

[[RW 29 - Ideology#29.07|Related investigation 29.07 · Trace suppression, slave rebellions and emancipation]]

## 65.06

- [x] **What makes a permitted prisoner bloodfeed consume hemogen and change recruitment resistance?**

1. The prisoner must allow Bloodfeed. A sanguophage below its hemogen target may prioritize a secure, reachable and reservable prisoner over hemogen packs. The manual option also has its own target gate in this build.
2. CanFeedOnPrisoner rejects a victim if another 0.4499 blood loss would kill them. During the job the driver rechecks security and permission, walks to the cell and waits 120 ticks with the prisoner before DoBite.
3. The bite raises the biter’s hemogen, changes the victim’s hemogen if applicable, adds 0.4499 blood loss and a bite mark, and gives FedOn memories where available. It also raises prisoner resistance by up to one, limited by the kind’s initial-resistance maximum.

**Exceptions and recovery**  Forbidden, unsafe or unreservable targets prevent selection. Losing permission or security before the bite ends the job. The manual float-menu provider checks clickedPawn.IsBloodfeeder in this installed build, whereas the autonomous giver checks the feeding pawn before its prisoner search.

**Evidence**  `FloatMenuOptionProvider_PrisonerBloodfeed.GetSingleOptionFor, JobGiver_GetHemogen.TryGiveJob, JobGiver_GetHemogen.CanFeedOnPrisoner, JobDriver_PrisonerBloodfeed.MakeNewToils, SanguophageUtility.DoBite`

[Trace in browser](../Web/chains.html#65.06) · [FloatMenuOptionProvider_PrisonerBloodfeed.GetSingleOptionFor](../Web/index.html#lookup=FloatMenuOptionProvider_PrisonerBloodfeed.GetSingleOptionFor) · [JobGiver_GetHemogen.TryGiveJob](../Web/index.html#lookup=JobGiver_GetHemogen.TryGiveJob) · [JobGiver_GetHemogen.CanFeedOnPrisoner](../Web/index.html#lookup=JobGiver_GetHemogen.CanFeedOnPrisoner) · [JobDriver_PrisonerBloodfeed.MakeNewToils](../Web/index.html#lookup=JobDriver_PrisonerBloodfeed.MakeNewToils) · [SanguophageUtility.DoBite](../Web/index.html#lookup=SanguophageUtility.DoBite)

[[RW 30 - Biotech families and genes#30.07|Related investigation 30.07 · Test hemogen, deathrest, gene regrowth and resurrection conditions]]

## 65.07

- [x] **What does canceling the slave execution confirmation restore?**

1. Selecting Execute on the Slave tab writes the selected mode. A nonhostile former faction triggers a confirmation box after that assignment.
2. The Confirm action has no further mutation. The nested Cancel callback restores the captured previous interaction mode. Actual work is a separate path: the warden must qualify, reserve the target, be capable of violence and satisfy the relevant history-event ideology gates.
3. Leaving Execute selected allows later SlaveExecution work, whose job driver performs the action. The definition routes this mode to SlaveExecution rather than changing the pawn’s health directly from the tab.

**Exceptions and recovery**  Canceling restores the previous mode rather than defaulting to Suppress. The Imprison option instead returns before writing any new mode if no appropriate prisoner bed can be found. A saved Execute selection by itself does not bypass ideology refusal.

**Evidence**  `ITab_Pawn_Visitor.DoSlaveTab, ITab_Pawn_Visitor/<>c__DisplayClass7_0.<DoSlaveTab>b__6, WorkGiver_Warden_ExecuteSlave.JobOnThing, WorkGiver_Warden.IsExecutionIdeoAllowed, JobDriver_ExecuteSlave.MakeNewToils, Jobs_Work.xml`

[Trace in browser](../Web/chains.html#65.07) · [ITab_Pawn_Visitor.DoSlaveTab](../Web/index.html#lookup=ITab_Pawn_Visitor.DoSlaveTab) · [WorkGiver_Warden_ExecuteSlave.JobOnThing](../Web/index.html#lookup=WorkGiver_Warden_ExecuteSlave.JobOnThing) · [WorkGiver_Warden.IsExecutionIdeoAllowed](../Web/index.html#lookup=WorkGiver_Warden.IsExecutionIdeoAllowed) · [JobDriver_ExecuteSlave.MakeNewToils](../Web/index.html#lookup=JobDriver_ExecuteSlave.MakeNewToils)

[[RW 29 - Ideology#29.07|Related investigation 29.07 · Trace suppression, slave rebellions and emancipation]]

