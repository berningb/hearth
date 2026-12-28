# Social and ritual decisions

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 74 - Social and ritual decisions#74.01|74.01 · What does Begin actually commit after a ritual roster has been planned?]]
- [[RW 74 - Social and ritual decisions#74.02|74.02 · Can a guest leave a ritual without canceling it for everyone?]]
- [[RW 74 - Social and ritual decisions#74.03|74.03 · When does Cancel Ritual still run an outcome worker?]]
- [[RW 74 - Social and ritual decisions#74.04|74.04 · When is a role selected from the Social card actually assigned or removed?]]
- [[RW 74 - Social and ritual decisions#74.05|74.05 · When does a Social-card romance order consume the cooldown and change the relationship?]]
- [[RW 74 - Social and ritual decisions#74.06|74.06 · Does the Social-card pregnancy switch belong to one pawn or the pair?]]
- [[RW 74 - Social and ritual decisions#74.07|74.07 · How does adding a preferred xenotype change social opinion without changing genes?]]

## 74.01

- [x] **What does Begin actually commit after a ritual roster has been planned?**

1. A precept opens a setup dialog with target, roster filter, organizer and any forced roles. The filter excludes pawns already in lords and subhumans. An animal can remain eligible through a matching special role.
2. The dialog checks at least one participant, required spectators, unsafe temperatures for ordinary participants and outcome-specific concerns. Begin passes the configured assignments to the precept callback, which invokes its behavior’s TryExecuteOn using the forced action path. The dialog closes on the callback’s true result.
3. The execution worker can create the running lord. The dialog choices alone are assignment data and do not perform the ritual. Initiation still does not grant the outcome because the lord tracks attendance and progress separately.

**Exceptions and recovery**  Closing setup avoids invocation. The low-predicted-quality warning under 25% is shown within the explicit confirmation-text branch when the outcome requests it. The default precept callback returns true after invoking the worker, so close alone does not prove the worker successfully created a lord.

**Evidence**  `Precept_Ritual.GetRitualBeginWindow, Dialog_BeginRitual.BlockingIssues, Dialog_BeginLordJob.DoButtonRow, Dialog_BeginRitual.Start, RitualBehaviorWorker.TryExecuteOn`

[Trace in browser](../Web/chains.html#74.01) · [Precept_Ritual.GetRitualBeginWindow](../Web/index.html#lookup=Precept_Ritual.GetRitualBeginWindow) · [Dialog_BeginRitual.BlockingIssues](../Web/index.html#lookup=Dialog_BeginRitual.BlockingIssues) · [Dialog_BeginLordJob.DoButtonRow](../Web/index.html#lookup=Dialog_BeginLordJob.DoButtonRow) · [Dialog_BeginRitual.Start](../Web/index.html#lookup=Dialog_BeginRitual.Start) · [RitualBehaviorWorker.TryExecuteOn](../Web/index.html#lookup=RitualBehaviorWorker.TryExecuteOn)

[[RW 29 - Ideology#29.05|Related investigation 29.05 · Test ritual scheduling, attendance, quality and outcomes]]

## 74.02

- [x] **Can a guest leave a ritual without canceling it for everyone?**

1. An active participant can receive Leave Ritual if they are neither organizer nor extra required participant and do not hold a required role. The command is disabled for the last participant.
2. The gizmo adds that pawn to a forced-leave set, notifies the lord of a player-forced loss and interrupts the pawn's current job. Pawn loss can run a stage-specific leave action and remove the assigned role or spectator entry.
3. The rest of the lord can continue if its stage conditions remain satisfied. The forced-leave record prevents the same pawn being reinvited. Time accumulated before leaving can remain in stage attendance data used at completion.

**Exceptions and recovery**  Mental-state changes also notify participant loss and can change the roster without a UI click. A death can preserve a role assignment where that role explicitly opts out of removal on death, while dead attendees are excluded from aggregated outcome presence.

**Evidence**  `LordJob_Ritual.GetPawnGizmos, LordJob_Ritual.Notify_PawnLost, LordJob_Ritual.Notify_InMentalState, RitualRoleAssignments.RemoveParticipant, LordJob_Ritual.ApplyOutcome`

[Trace in browser](../Web/chains.html#74.02) · [LordJob_Ritual.GetPawnGizmos](../Web/index.html#lookup=LordJob_Ritual.GetPawnGizmos) · [LordJob_Ritual.Notify_PawnLost](../Web/index.html#lookup=LordJob_Ritual.Notify_PawnLost) · [LordJob_Ritual.Notify_InMentalState](../Web/index.html#lookup=LordJob_Ritual.Notify_InMentalState) · [RitualRoleAssignments.RemoveParticipant](../Web/index.html#lookup=RitualRoleAssignments.RemoveParticipant) · [LordJob_Ritual.ApplyOutcome](../Web/index.html#lookup=LordJob_Ritual.ApplyOutcome)

[[RW 29 - Ideology#29.05|Related investigation 29.05 · Test ritual scheduling, attendance, quality and outcomes]]

## 74.03

- [x] **When does Cancel Ritual still run an outcome worker?**

1. A running ritual exposes a confirmable cancellation command. Stage logic can also independently fail after a trigger's allowed time.
2. Cancel sends the lord-specific signal. The signal transition calls ApplyOutcome at progress zero, flagged canceled, and runs the stage interruption action. Stage failure instead reports the reason and passes current progress as a canceled outcome.
3. The base finished predicate rejects canceled rituals, so completion mood effects and the completed-obligation removal do not run. Some configured outcome effects explicitly opt into failure application. Both branches reset outcome component data and remove the lord.

**Exceptions and recovery**  Canceling the confirmation leaves the signal unsent. Progress, minimum time and essential-stage flags alone cannot convert a canceled outcome to ordinary success. The ended flag prevents a second application.

**Evidence**  `LordJob_Ritual.GetCancelGizmo, LordJob_Ritual.Cancel, LordJob_Ritual.CreateGraph, LordJob_Ritual.RitualFinished, LordJob_Ritual.ApplyOutcome`

[Trace in browser](../Web/chains.html#74.03) · [LordJob_Ritual.GetCancelGizmo](../Web/index.html#lookup=LordJob_Ritual.GetCancelGizmo) · [LordJob_Ritual.Cancel](../Web/index.html#lookup=LordJob_Ritual.Cancel) · [LordJob_Ritual.CreateGraph](../Web/index.html#lookup=LordJob_Ritual.CreateGraph) · [LordJob_Ritual.RitualFinished](../Web/index.html#lookup=LordJob_Ritual.RitualFinished) · [LordJob_Ritual.ApplyOutcome](../Web/index.html#lookup=LordJob_Ritual.ApplyOutcome)

[[RW 29 - Ideology#29.05|Related investigation 29.05 · Test ritual scheduling, attendance, quality and outcomes]]

## 74.04

- [x] **When is a role selected from the Social card actually assigned or removed?**

1. Choose Role is for free non-slave colonists. It needs a valid ritual target and an active role the pawn meets; the leader option is limited by colony primary ideology.
2. The Social card opens a RoleChange ritual, forces the pawn into role_changer, and stores the selected role or null for removal. The ritual setup can show the replaced holder and the warning. The running ritual passes assignments to its outcome worker.
3. RoleChange commits only if the configured quality offset is strictly above 0.5. On replacement it unassigns the pawn’s old role without a loss thought and assigns the target role with thoughts. Removing only the old role can generate a role-loss thought.

**Exceptions and recovery**  A canceled or failed ceremony does not complete assignment through this chain. The ritual dialog also has a distinct immediate Assign callback for a role choice whose extra confirmation text is empty. Do not treat every role-selection control as the Social card’s deferred ceremony path.

**Evidence**  `SocialCardUtility.DrawPawnRoleSelection, Dialog_BeginRitual.SetRoleToChangeTo, Dialog_BeginRitual.DrawRoleSelection, RitualRoleAssignments.SetRoleChangeSelection, RitualOutcomeEffectWorker_RoleChange.Apply, Precept_RoleSingle.Assign`

[Trace in browser](../Web/chains.html#74.04) · [SocialCardUtility.DrawPawnRoleSelection](../Web/index.html#lookup=SocialCardUtility.DrawPawnRoleSelection) · [Dialog_BeginRitual.SetRoleToChangeTo](../Web/index.html#lookup=Dialog_BeginRitual.SetRoleToChangeTo) · [Dialog_BeginRitual.DrawRoleSelection](../Web/index.html#lookup=Dialog_BeginRitual.DrawRoleSelection) · [RitualRoleAssignments.SetRoleChangeSelection](../Web/index.html#lookup=RitualRoleAssignments.SetRoleChangeSelection) · [RitualOutcomeEffectWorker_RoleChange.Apply](../Web/index.html#lookup=RitualOutcomeEffectWorker_RoleChange.Apply) · [Precept_RoleSingle.Assign](../Web/index.html#lookup=Precept_RoleSingle.Assign)

[[RW 29 - Ideology#29.04|Related investigation 29.04 · Trace role eligibility, duties and special abilities]]

## 74.05

- [x] **When does a Social-card romance order consume the cooldown and change the relationship?**

1. The Social card builds Try Romance candidates from spawned free colonists, sorted by predicted success. Rejected candidates with explanations can appear disabled. The button also enforces the initiator’s saved cooldown.
2. Choosing an eligible target can open a prior-relationship warning. Confirming builds a TryRomance job with RomanceAttempt. The driver approaches twice around an interaction wait, and may suspend a sleeping target's job to try to make interaction possible.
3. The interaction worker sets the initiator’s 900,000-tick cooldown upon actually executing the TryRomance interaction, before success is rolled. Success changes lover links under the applicable partner checks; rejection can leave memories and still consume the cooldown.

**Exceptions and recovery**  Declining the warning never issues the job. A despawned target or failed interaction opportunity before the worker is invoked cannot consume the cooldown via this path. The percentage in the UI is a prediction from current inputs.

**Evidence**  `SocialCardUtility.DrawTryRomance, SocialCardUtility.RomanceOptions, RelationsUtility.RomanceOption, RelationsUtility.GiveRomanceJobWithWarning, RelationsUtility.GiveRomanceJob, JobDriver_Romance.MakeNewToils, InteractionWorker_RomanceAttempt.Interacted`

[Trace in browser](../Web/chains.html#74.05) · [SocialCardUtility.DrawTryRomance](../Web/index.html#lookup=SocialCardUtility.DrawTryRomance) · [SocialCardUtility.RomanceOptions](../Web/index.html#lookup=SocialCardUtility.RomanceOptions) · [RelationsUtility.RomanceOption](../Web/index.html#lookup=RelationsUtility.RomanceOption) · [RelationsUtility.GiveRomanceJobWithWarning](../Web/index.html#lookup=RelationsUtility.GiveRomanceJobWithWarning) · [RelationsUtility.GiveRomanceJob](../Web/index.html#lookup=RelationsUtility.GiveRomanceJob) · [JobDriver_Romance.MakeNewToils](../Web/index.html#lookup=JobDriver_Romance.MakeNewToils) · [InteractionWorker_RomanceAttempt.Interacted](../Web/index.html#lookup=InteractionWorker_RomanceAttempt.Interacted)

[[RW 12 - Mood and relationships#12.03|Related investigation 12.03 · Test courtship, rejection, partnership, marriage and breakup]]

## 74.06

- [x] **Does the Social-card pregnancy switch belong to one pawn or the pair?**

1. The row requires a shown pregnancy approach, Children Allowed, and an eligible pair. An away world pawn or a pair that can never produce a child causes the control to reject the click.
2. The menu callback calls SetPregnancyApproach with the selected partner. The tracker writes the same mode into both pawns' dictionaries. A later Lovin completion reads the female pawn’s stored approach for that partner and multiplies both fertility inputs.
3. Avoid Pregnancy applies 0.25, Normal 1 and Try for Baby 4 to the partner factor. The completion also applies a 0.05 base chance. An eligible roll creates pregnancy only after inherited-gene assignment succeeds.

**Exceptions and recovery**  Choosing Try for Baby does not override sterility, a disabled child setting, an interrupted lovin job or a gene assignment failure. Avoid Pregnancy lowers chance rather than eliminating it.

**Evidence**  `SocialCardUtility.DrawPregnancyApproach, Pawn_RelationsTracker.SetPregnancyApproach, PregnancyUtility.CanEverProduceChild, PregnancyUtility.GetPregnancyChanceFactor, PregnancyUtility.PregnancyChanceForPartners, JobDriver_Lovin.MakeNewToils, PregnancyUtility.GetInheritedGeneSet`

[Trace in browser](../Web/chains.html#74.06) · [SocialCardUtility.DrawPregnancyApproach](../Web/index.html#lookup=SocialCardUtility.DrawPregnancyApproach) · [Pawn_RelationsTracker.SetPregnancyApproach](../Web/index.html#lookup=Pawn_RelationsTracker.SetPregnancyApproach) · [PregnancyUtility.CanEverProduceChild](../Web/index.html#lookup=PregnancyUtility.CanEverProduceChild) · [PregnancyUtility.GetPregnancyChanceFactor](../Web/index.html#lookup=PregnancyUtility.GetPregnancyChanceFactor) · [PregnancyUtility.PregnancyChanceForPartners](../Web/index.html#lookup=PregnancyUtility.PregnancyChanceForPartners) · [JobDriver_Lovin.MakeNewToils](../Web/index.html#lookup=JobDriver_Lovin.MakeNewToils) · [PregnancyUtility.GetInheritedGeneSet](../Web/index.html#lookup=PregnancyUtility.GetInheritedGeneSet)

[[RW 30 - Biotech families and genes#30.01|Related investigation 30.01 · Trace fertility, pregnancy, childbirth and infant care]]

## 74.07

- [x] **How does adding a preferred xenotype change social opinion without changing genes?**

1. The ideology editor's precept menu can offer unlisted built-in or custom xenotypes. The option carries the precept and selected xenotype data.
2. Selecting a valid option passes through the nested xenotype callback. It constructs a Precept_Xenotype, sets its built-in or custom reference and adds it to the ideology with initialization, recaching and the edited flag.
3. The preferred-xenotype social thought later checks the observer's ideology preference against the target's genes. It uses the preferred stage for a match and the other stage for a nonmatch. Custom identity uses the custom matching utility. No genes are added to the target by changing the preference.

**Exceptions and recovery**  A rejected editor option has its action cleared. If either required DLC is inactive, the target has no genes, or the observer's ideology has no preference, the worker returns inactive. A similar visible skin or name is not sufficient for a custom match.

**Evidence**  `IdeoUIUtility.AddPrecept, IdeoUIUtility/<>c__DisplayClass107_6.<AddPrecept>b__14, Ideo.AddPrecept, Ideo.IsPreferredXenotype, GeneUtility.PawnIsCustomXenotype, ThoughtWorker_Precept_PreferredXenotype_Social.ShouldHaveThought`

[Trace in browser](../Web/chains.html#74.07) · [IdeoUIUtility.AddPrecept](../Web/index.html#lookup=IdeoUIUtility.AddPrecept) · [Ideo.AddPrecept](../Web/index.html#lookup=Ideo.AddPrecept) · [Ideo.IsPreferredXenotype](../Web/index.html#lookup=Ideo.IsPreferredXenotype) · [GeneUtility.PawnIsCustomXenotype](../Web/index.html#lookup=GeneUtility.PawnIsCustomXenotype) · [ThoughtWorker_Precept_PreferredXenotype_Social.ShouldHaveThought](../Web/index.html#lookup=ThoughtWorker_Precept_PreferredXenotype_Social.ShouldHaveThought)

[[RW 29 - Ideology#29.02|Related investigation 29.02 · Resolve memes, precepts, apparel, food and mood conflicts]]

