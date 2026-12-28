# Care and relationships

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 56 - Care and relationships#56.01|56.01 · How does a hungry baby's feed source change who moves or consumes supplies?]]
- [[RW 56 - Care and relationships#56.02|56.02 · How does an urgent childcare job pick a safer place if the crib is too cold?]]
- [[RW 56 - Care and relationships#56.03|56.03 · How do a child's birthday options become actual passions, and what if a gene suppresses one?]]
- [[RW 56 - Care and relationships#56.04|56.04 · What makes an accepted proposal become a completed marriage, and when can the ceremony be called off?]]
- [[RW 56 - Care and relationships#56.05|56.05 · Can a rescue quest count its pickup before the patient reaches bed?]]
- [[RW 56 - Care and relationships#56.06|56.06 · When does an arrest request turn into resistance or imprisonment?]]
- [[RW 56 - Care and relationships#56.07|56.07 · What shuts down both halves of a social fight when one pawn can no longer continue?]]
- [[RW 56 - Care and relationships#56.08|56.08 · How does a Run Wild break change the pawn's actual pawn kind and recruitment path?]]
- [[RW 56 - Care and relationships#56.09|56.09 · Which parts of a surgery are committed if the bill is interrupted after anesthesia?]]

## 56.01

- [x] **How does a hungry baby's feed source change who moves or consumes supplies?**

1. An autofeed candidate is a suckling baby and an eligible caregiver. Their setting can be Urgent, Childcare or Never, which affects when the work can be offered.
2. The utility chooses between self-breastfeeding, carrying the baby to a different lactating pawn, and a BottleFeedBaby job for item food. Bottle feeding reserves and collects food into the feeder’s inventory, while the common driver carries the baby and tries a safe reachable seat.
3. The baby's suckle job synchronizes both pawns. Bottle food consumption raises nutrition and can increase exposure to the caregiver’s ideology. Breastfeeding adds paired memories only when the baby's fullness rises by more than 0.6 during the job.

**Exceptions and recovery**  Missing food, lost manipulation, destroyed baby or loss of suckle eligibility invalidates the job. A caregiver that still carries the baby gets a bring-to-safety finalizer, so interrupted feeding can become relocation instead of leaving the child in the carry slot.

**Evidence**  `ChildcareUtility.MakeAutofeedBabyJob, ChildcareUtility.CanMomAutoBreastfeedBabyNow, JobDriver_FeedBaby.MakeNewToils, JobDriver_BottleFeedBaby.MakeNewToils, JobDriver_BottleFeedBaby.FeedBabyFoodFromInventory, JobDriver_Breastfeed.Breastfeed`

[Trace in browser](../Web/chains.html#56.01) · [ChildcareUtility.MakeAutofeedBabyJob](../Web/index.html#lookup=ChildcareUtility.MakeAutofeedBabyJob) · [ChildcareUtility.CanMomAutoBreastfeedBabyNow](../Web/index.html#lookup=ChildcareUtility.CanMomAutoBreastfeedBabyNow) · [JobDriver_FeedBaby.MakeNewToils](../Web/index.html#lookup=JobDriver_FeedBaby.MakeNewToils) · [JobDriver_BottleFeedBaby.MakeNewToils](../Web/index.html#lookup=JobDriver_BottleFeedBaby.MakeNewToils) · [JobDriver_BottleFeedBaby.FeedBabyFoodFromInventory](../Web/index.html#lookup=JobDriver_BottleFeedBaby.FeedBabyFoodFromInventory) · [JobDriver_Breastfeed.Breastfeed](../Web/index.html#lookup=JobDriver_Breastfeed.Breastfeed)

[[RW 30 - Biotech families and genes#30.01|Related investigation 30.01 · Trace fertility, pregnancy, childbirth and infant care]]

## 56.02

- [x] **How does an urgent childcare job pick a safer place if the crib is too cold?**

1. The urgent giver asks for an unsafe baby whose autofeed setting permits urgent help. The safety utility checks whether the child can suckle and the caregiver can haul it. A recent temperature move prevents another temperature request during a 2,500-tick window.
2. After pickup the job plans a new destination. Selection prefers a medically needed bed first, then comfortable placement, then safe but less comfortable placement. A comfortable floor cell can outrank an unsafe crib. The job reserves the final bed or cell before walking.
3. On arrival the driver releases the destination reservation and tucks into the bed or drops the baby at the destination cell. A medical bed can be selected ahead of a more comfortable ordinary option for a patient requiring medical rest.

**Exceptions and recovery**  Lost manipulation, an invalid or forbidden destination, being drafted or downed during transport, or loss of the carried baby prevents completion. The destination is calculated again during a new job rather than retained indefinitely.

**Evidence**  `JobGiver_BringBabyToSafety.TryGiveJob, ChildcareUtility.FindUnsafeBaby, ChildcareUtility.BabyNeedsMovingForTemperatureReasons, ChildcareUtility.SafePlaceForBaby, JobDriver_BringBabyToSafety.MakeNewToils, JobDriver_BringBabyToSafety.FindBedForBaby, Toils_Bed.TuckIntoBed`

[Trace in browser](../Web/chains.html#56.02) · [JobGiver_BringBabyToSafety.TryGiveJob](../Web/index.html#lookup=JobGiver_BringBabyToSafety.TryGiveJob) · [ChildcareUtility.FindUnsafeBaby](../Web/index.html#lookup=ChildcareUtility.FindUnsafeBaby) · [ChildcareUtility.BabyNeedsMovingForTemperatureReasons](../Web/index.html#lookup=ChildcareUtility.BabyNeedsMovingForTemperatureReasons) · [ChildcareUtility.SafePlaceForBaby](../Web/index.html#lookup=ChildcareUtility.SafePlaceForBaby) · [JobDriver_BringBabyToSafety.MakeNewToils](../Web/index.html#lookup=JobDriver_BringBabyToSafety.MakeNewToils) · [JobDriver_BringBabyToSafety.FindBedForBaby](../Web/index.html#lookup=JobDriver_BringBabyToSafety.FindBedForBaby) · [Toils_Bed.TuckIntoBed](../Web/index.html#lookup=Toils_Bed.TuckIntoBed)

[[RW 30 - Biotech families and genes#30.01|Related investigation 30.01 · Trace fertility, pregnancy, childbirth and infant care]]

## 56.03

- [x] **How do a child's birthday options become actual passions, and what if a gene suppresses one?**

1. Biotech biological growth birthdays evaluate growth tier and derive passion options, trait options and increments. The offered number of passion increments is limited by the count of skills below major.
2. The age tracker passes the values to a Growth Moment letter, which stores the tier and choices. Confirming the letter calls MakeChoices. The method ignores archive mode and increments each selected eligible passion before processing its gene interaction.
3. An active DropAll passion gene also receives an increment to its stored pre-gene passion, preserving the upgrade across subsequent gene-state changes. The letter also records the chosen trait and applies valid choices, so rereading an archived letter cannot apply another increment.

**Exceptions and recovery**  If a supposedly selectable skill already has major passion at commit, the method warns and returns. The change loop is sequential. Earlier increments are not rolled back by that later invalid choice.

**Evidence**  `Pawn_AgeTracker.TryChildGrowthMoment, ChoiceLetter_GrowthMoment.ConfigureGrowthLetter, ChoiceLetter_GrowthMoment.OpenLetter, ChoiceLetter_GrowthMoment.MakeChoices`

[Trace in browser](../Web/chains.html#56.03) · [Pawn_AgeTracker.TryChildGrowthMoment](../Web/index.html#lookup=Pawn_AgeTracker.TryChildGrowthMoment) · [ChoiceLetter_GrowthMoment.ConfigureGrowthLetter](../Web/index.html#lookup=ChoiceLetter_GrowthMoment.ConfigureGrowthLetter) · [ChoiceLetter_GrowthMoment.OpenLetter](../Web/index.html#lookup=ChoiceLetter_GrowthMoment.OpenLetter) · [ChoiceLetter_GrowthMoment.MakeChoices](../Web/index.html#lookup=ChoiceLetter_GrowthMoment.MakeChoices)

[[RW 30 - Biotech families and genes#30.02|Related investigation 30.02 · Follow learning, school, growth moments and age restrictions]]

## 56.04

- [x] **What makes an accepted proposal become a completed marriage, and when can the ceremony be called off?**

1. The proposal can replace Lover with Fiance, leaving a later ceremony to commit Spouse. The joinable ceremony brings the pair and guests to a gathering area.
2. The ceremony advances after at least 5,000 ticks in the gathering stage and both fiances are present. MarryAdjacentPawn requires adjacency for a 2,500-tick wait and the Fiance relation throughout. Only the lower-ID pawn executes the final marriage action.
3. Marriage changes the relation, adds marriage memories, handles name changes, attempts to share a bed and records spouse-count history. Once the lord sees Spouse, the after-party starts and attendees within 18 cells of either spouse can receive AttendedWedding.

**Exceptions and recovery**  Drafting the partner or leaving adjacency interrupts that marriage job. Loss of the fiance relation, destruction of a participant, or the lord’s killed-pawn trigger can call off the ceremony before completion. An interrupted wait does not itself create Spouse.

**Evidence**  `InteractionWorker_MarriageProposal.Interacted, LordJob_Joinable_MarriageCeremony.CreateGraph, LordJob_Joinable_MarriageCeremony.AreFiancesInPartyArea, LordJob_Joinable_MarriageCeremony.ShouldCeremonyBeCalledOff, JobDriver_MarryAdjacentPawn.MakeNewToils, MarriageCeremonyUtility.Married, LordJob_Joinable_MarriageCeremony.WeddingSucceeded`

[Trace in browser](../Web/chains.html#56.04) · [InteractionWorker_MarriageProposal.Interacted](../Web/index.html#lookup=InteractionWorker_MarriageProposal.Interacted) · [LordJob_Joinable_MarriageCeremony.CreateGraph](../Web/index.html#lookup=LordJob_Joinable_MarriageCeremony.CreateGraph) · [LordJob_Joinable_MarriageCeremony.AreFiancesInPartyArea](../Web/index.html#lookup=LordJob_Joinable_MarriageCeremony.AreFiancesInPartyArea) · [LordJob_Joinable_MarriageCeremony.ShouldCeremonyBeCalledOff](../Web/index.html#lookup=LordJob_Joinable_MarriageCeremony.ShouldCeremonyBeCalledOff) · [JobDriver_MarryAdjacentPawn.MakeNewToils](../Web/index.html#lookup=JobDriver_MarryAdjacentPawn.MakeNewToils) · [MarriageCeremonyUtility.Married](../Web/index.html#lookup=MarriageCeremonyUtility.Married) · [LordJob_Joinable_MarriageCeremony.WeddingSucceeded](../Web/index.html#lookup=LordJob_Joinable_MarriageCeremony.WeddingSucceeded)

[[RW 12 - Mood and relationships#12.03|Related investigation 12.03 · Test courtship, rejection, partnership, marriage and breakup]]

## 56.05

- [x] **Can a rescue quest count its pickup before the patient reaches bed?**

1. The carrying job requires a patient and a permissible bed. Autonomous rescue rejects a foreign patient, a forbidden patient and the 25-cell enemy proximity check before constructing a job.
2. The bed driver reserves the patient and a sleeping slot. For a qualifying foreign rescue, the start-carry callback can assign the player as host and emit Rescued on quest tags. The carrier then travels and validates the bed on arrival.
3. Successful tucking drops the patient at the bed, checks usability again, queues the patient's bed response and records Notify_RescuedBy when appropriate. A quest signal at pickup and the landed-in-bed state therefore occur at different stages.

**Exceptions and recovery**  A downed patient who stands before pickup can invalidate an ordinary Rescue or Capture. A later unusable bed or loss of the patient aborts transport. The finish action drops a still-carried thing, and this does not retract the earlier pickup signal.

**Evidence**  `HealthAIUtility.CanRescueNow, JobDriver_TakeToBed.TryMakePreToilReservations, JobDriver_TakeToBed.MakeNewToils, JobDriver_TakeToBed.CheckMakeTakeeGuest, Toils_Bed.TuckIntoBed, RestUtility.TuckIntoBed`

[Trace in browser](../Web/chains.html#56.05) · [HealthAIUtility.CanRescueNow](../Web/index.html#lookup=HealthAIUtility.CanRescueNow) · [JobDriver_TakeToBed.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_TakeToBed.TryMakePreToilReservations) · [JobDriver_TakeToBed.MakeNewToils](../Web/index.html#lookup=JobDriver_TakeToBed.MakeNewToils) · [JobDriver_TakeToBed.CheckMakeTakeeGuest](../Web/index.html#lookup=JobDriver_TakeToBed.CheckMakeTakeeGuest) · [Toils_Bed.TuckIntoBed](../Web/index.html#lookup=Toils_Bed.TuckIntoBed) · [RestUtility.TuckIntoBed](../Web/index.html#lookup=RestUtility.TuckIntoBed)

[[RW 10 - Injury and medicine#10.04|Related investigation 10.04 · Test blood loss, rescue order and unreachable beds]]

## 56.06

- [x] **When does an arrest request turn into resistance or imprisonment?**

1. The Arrest job targets a pawn and a prisoner bed. The victim may be physically reachable and still resist. A downed or nonviolent pawn has guaranteed acceptance, as does a guilty colonist who is not a quest lodger.
2. After approaching, the driver notifies the target's lord, creates harm clamor and sends arrest quest signals, then calls the acceptance roll. The normal probability uses the arrester’s stat times the target kind's factor. Acceptance reaches pickup and prisoner designation, and the victim is carried to the selected bed.
3. CapturedBy changes guest status, while the operation can affect faction relations at the acceptance check before the target is settled. On success the patient is tucked into a bed under prisoner rules.

**Exceptions and recovery**  Refusal emits a threat message and can try Berserk for a nonhostile or factionless victim. The driver's job ends incompletable, so a started arrest and its social consequences can occur without a successful capture. Bed loss can separately fail transport after acceptance.

**Evidence**  `JobDriver_TakeToBed.MakeNewToils, Pawn.GetAcceptArrestChance, Pawn.CheckAcceptArrest, Pawn_GuestTracker.CapturedBy, Pawn_GuestTracker.SetGuestStatus`

[Trace in browser](../Web/chains.html#56.06) · [JobDriver_TakeToBed.MakeNewToils](../Web/index.html#lookup=JobDriver_TakeToBed.MakeNewToils) · [Pawn.GetAcceptArrestChance](../Web/index.html#lookup=Pawn.GetAcceptArrestChance) · [Pawn.CheckAcceptArrest](../Web/index.html#lookup=Pawn.CheckAcceptArrest) · [Pawn_GuestTracker.CapturedBy](../Web/index.html#lookup=Pawn_GuestTracker.CapturedBy) · [Pawn_GuestTracker.SetGuestStatus](../Web/index.html#lookup=Pawn_GuestTracker.SetGuestStatus)

[[RW 14 - Captivity and visitors#14.01|Related investigation 14.01 · Trace arrest, capture, rescue and guest status]]

## 56.07

- [x] **What shuts down both halves of a social fight when one pawn can no longer continue?**

1. An eligible interaction can roll a social fight through the recipient’s interaction tracker. Both participants need usable melee verbs, and state restrictions can reject a prisoner striking a free pawn.
2. StartSocialFight requests reciprocal SocialFighting states with the other pawn recorded as opponent. The state handler dirties situational thoughts and changes job control when the definition calls for it. Each state tests whether the opponent still has the matching reciprocal state.
3. Despawn, death, downing or loss of the matching state causes recovery. PostEnd stops jobs, clears melee threat and asks the other pawn to recover too. Surviving participants with mood can gain either an anger or cathartic fight memory.

**Exceptions and recovery**  A rejection by one state handler can leave only one side active. The reciprocal-state condition then resolves that mismatch on the tick path. Its recovery memory is distinct from the generic mood-break Catharsis.

**Evidence**  `Pawn_InteractionsTracker.CheckSocialFightStart, Pawn_InteractionsTracker.SocialFightPossible, Pawn_InteractionsTracker.StartSocialFight, MentalStateHandler.TryStartMentalState, MentalState_SocialFighting.MentalStateTick, MentalState_SocialFighting.PostEnd`

[Trace in browser](../Web/chains.html#56.07) · [Pawn_InteractionsTracker.CheckSocialFightStart](../Web/index.html#lookup=Pawn_InteractionsTracker.CheckSocialFightStart) · [Pawn_InteractionsTracker.SocialFightPossible](../Web/index.html#lookup=Pawn_InteractionsTracker.SocialFightPossible) · [Pawn_InteractionsTracker.StartSocialFight](../Web/index.html#lookup=Pawn_InteractionsTracker.StartSocialFight) · [MentalStateHandler.TryStartMentalState](../Web/index.html#lookup=MentalStateHandler.TryStartMentalState) · [MentalState_SocialFighting.MentalStateTick](../Web/index.html#lookup=MentalState_SocialFighting.MentalStateTick) · [MentalState_SocialFighting.PostEnd](../Web/index.html#lookup=MentalState_SocialFighting.PostEnd)

[[RW 12 - Mood and relationships#12.05|Related investigation 12.05 · Trace jealousy, affairs and social fights]]

## 56.08

- [x] **How does a Run Wild break change the pawn's actual pawn kind and recruitment path?**

1. The break is eligible for a spawned player-controlled colonist who is not downed, a quest lodger or nonrecruitable. Toxic Fallout, Biotech Noxious Haze or an unsuitable season can prevent this specific break.
2. Starting sends the RanWild quest signal, changes the pawn kind to WildMan and sets faction to null, grants Catharsis and stops existing jobs. It does not wait for an ordinary timed mental state to restore the original colonist status.
3. A tame designation can reach the person through the animal work giver. TryRecruit chooses TameAttempt for either an animal or a wild person, with Social as its active skill for the humanlike participant. Successful recruitment assigns faction again.

**Exceptions and recovery**  Unavailable permitted food, recent handling or an unreachable wild person prevents the attempt. The former colonist stays a wild humanlike until a recruit or another actual state-changing path resolves it.

**Evidence**  `MentalBreakWorker_RunWild.BreakCanOccur, MentalBreakWorker_RunWild.TryStart, WorkGiver_Tame.JobOnThing, JobDriver_Tame.MakeNewToils, Toils_Interpersonal.TryRecruit, InteractionWorker_RecruitAttempt.DoRecruit, RecruitUtility.Recruit`

[Trace in browser](../Web/chains.html#56.08) · [MentalBreakWorker_RunWild.BreakCanOccur](../Web/index.html#lookup=MentalBreakWorker_RunWild.BreakCanOccur) · [MentalBreakWorker_RunWild.TryStart](../Web/index.html#lookup=MentalBreakWorker_RunWild.TryStart) · [WorkGiver_Tame.JobOnThing](../Web/index.html#lookup=WorkGiver_Tame.JobOnThing) · [JobDriver_Tame.MakeNewToils](../Web/index.html#lookup=JobDriver_Tame.MakeNewToils) · [Toils_Interpersonal.TryRecruit](../Web/index.html#lookup=Toils_Interpersonal.TryRecruit) · [InteractionWorker_RecruitAttempt.DoRecruit](../Web/index.html#lookup=InteractionWorker_RecruitAttempt.DoRecruit) · [RecruitUtility.Recruit](../Web/index.html#lookup=RecruitUtility.Recruit)

[[RW 12 - Mood and relationships#12.07|Related investigation 12.07 · Trigger minor, major and extreme breaks]]

## 56.09

- [x] **Which parts of a surgery are committed if the bill is interrupted after anesthesia?**

1. A medical bill has an eligible surgeon, patient and ingredient plan. The doctor collects queued supplies and places them before the recipe work starts.
2. Bill_Medical.Notify_BillWorkStarted attempts anesthesia when the recipe requires it. A successful anesthesia start can consume one placed medicine immediately and save its definition in the bill. Later work checks placed ingredient validity and contact. The recipe commit consumes the remaining ingredients and calls Notify_IterationCompleted.
3. Iteration completion calls the operation worker and records surgery. Artificial-part installation does its own failure check and only then restores/replaces the part and applies the implant hediff. The bill removes itself on completion.

**Exceptions and recovery**  Deleting the bill, losing contact or removing ingredients can stop the path before iteration completion. Already-spent anesthesia medicine is not part of the remaining ingredient set. After a completed failed surgery the intended implant may be absent even though the recipe has spent its inputs.

**Evidence**  `JobDriver_DoBill.MakeNewToils, Toils_Recipe.DoRecipeWork, Bill_Medical.Notify_BillWorkStarted, Toils_Recipe.FinishRecipeAndStartStoringProduct, Bill_Medical.Notify_IterationCompleted, Recipe_InstallArtificialBodyPart.ApplyOnPawn, Recipe_Surgery.CheckSurgeryFail`

[Trace in browser](../Web/chains.html#56.09) · [JobDriver_DoBill.MakeNewToils](../Web/index.html#lookup=JobDriver_DoBill.MakeNewToils) · [Toils_Recipe.DoRecipeWork](../Web/index.html#lookup=Toils_Recipe.DoRecipeWork) · [Bill_Medical.Notify_BillWorkStarted](../Web/index.html#lookup=Bill_Medical.Notify_BillWorkStarted) · [Toils_Recipe.FinishRecipeAndStartStoringProduct](../Web/index.html#lookup=Toils_Recipe.FinishRecipeAndStartStoringProduct) · [Bill_Medical.Notify_IterationCompleted](../Web/index.html#lookup=Bill_Medical.Notify_IterationCompleted) · [Recipe_InstallArtificialBodyPart.ApplyOnPawn](../Web/index.html#lookup=Recipe_InstallArtificialBodyPart.ApplyOnPawn) · [Recipe_Surgery.CheckSurgeryFail](../Web/index.html#lookup=Recipe_Surgery.CheckSurgeryFail)

[[RW 10 - Injury and medicine#10.07|Related investigation 10.07 · Compare surgery failure types and implants]]

