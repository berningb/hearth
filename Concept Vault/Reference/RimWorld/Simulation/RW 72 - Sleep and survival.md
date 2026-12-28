# Sleep and survival

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 72 - Sleep and survival#72.01|72.01 · Why can changing one humanlike bed to prisoner use affect other beds in the room?]]
- [[RW 72 - Sleep and survival#72.02|72.02 · Can someone own a medical bed, and what does the medical toggle do to former assignments?]]
- [[RW 72 - Sleep and survival#72.03|72.03 · What changes when Use Medical Bed is ordered for a pawn already lying in that bed?]]
- [[RW 72 - Sleep and survival#72.04|72.04 · When does a predator warn the player, and what can break off a hunt before the kill?]]
- [[RW 72 - Sleep and survival#72.05|72.05 · What happens to prey ownership and eating after a predator's chase ends?]]
- [[RW 72 - Sleep and survival#72.06|72.06 · Can a forced extinguish order retarget a nearby fire on the way to its original target?]]
- [[RW 72 - Sleep and survival#72.07|72.07 · How does extinguishing an ally differ from clearing a burning cell?]]

## 72.01

- [x] **Why can changing one humanlike bed to prisoner use affect other beds in the room?**

1. A player selects an ordinary humanlike bed and chooses a different owner type. Other beds in the same room may already have occupants assigned.
2. SetBedOwnerTypeByInterface runs at most once per rendered frame and builds the affected list from selected beds plus related room beds. Entering prisoner use expands across eligible room beds. Switching away includes existing prisoner beds. An action affecting assigned humanlikes on another bed may require confirmation.
3. Applying the owner type clears old owners, changes color and notifies the district and room of changes affecting their contained beds and role. It is therefore a room-level change for the prisoner case even when the initial click targeted one bed.

**Exceptions and recovery**  Map-edge rooms cannot retain the requested prisoner assignment through this callback and affected beds fall back to colonist use. Baby beds and nonhumanlike beds are excluded from the ordinary owner-type setter. Medical remains a separate setting.

**Evidence**  `Building_Bed.GetGizmos, Building_Bed.SetBedOwnerTypeByInterface, Building_Bed.RoomCanBePrisonCell, Building_Bed.ForOwnerType.set, Building_Bed.RemoveAllOwners, District.Notify_RoomShapeOrContainedBedsChanged, Room.Notify_RoomShapeChanged`

[Trace in browser](../Web/chains.html#72.01) · [Building_Bed.GetGizmos](../Web/index.html#lookup=Building_Bed.GetGizmos) · [Building_Bed.SetBedOwnerTypeByInterface](../Web/index.html#lookup=Building_Bed.SetBedOwnerTypeByInterface) · [Building_Bed.RoomCanBePrisonCell](../Web/index.html#lookup=Building_Bed.RoomCanBePrisonCell) · [Building_Bed.get_ForOwnerType](../Web/index.html#lookup=Building_Bed.get_ForOwnerType) · [Building_Bed.RemoveAllOwners](../Web/index.html#lookup=Building_Bed.RemoveAllOwners) · [District.Notify_RoomShapeOrContainedBedsChanged](../Web/index.html#lookup=District.Notify_RoomShapeOrContainedBedsChanged) · [Room.Notify_RoomShapeChanged](../Web/index.html#lookup=Room.Notify_RoomShapeChanged)

[[RW 08 - Daily routines#08.03|Related investigation 08.03 · Trace ownership, lovers, medical beds and floor sleep]]

## 72.02

- [x] **Can someone own a medical bed, and what does the medical toggle do to former assignments?**

1. A bed definition permits the medical setting and the player toggles it on an assigned bed.
2. The Medical setter clears assigned owners before changing the flag. It marks colors and the map mesh dirty, sends room bed-type notification and notifies both facility components so their links can react.
3. Assigned sleeping slots and occupied sleeping slots are different. A medical bed reports no assignable slots through the ordinary ownership accessors, yet the physical slots can hold patients. Slot occupancy is detected by a pawn having a job and bed posture at that cell.

**Exceptions and recovery**  Toggling back to nonmedical does not restore the cleared owner list. On first spawning, a medical-default def can apply its initial flag. The persisted default-applied bit stops repeated initialization on routine reload.

**Evidence**  `Building_Bed.Medical.set, Building_Bed.SpawnSetup, Building_Bed.ExposeData, Building_Bed.FacilityChanged, Building_Bed.GetCurOccupant, Building_Bed.GetSleepingSlotPos`

[Trace in browser](../Web/chains.html#72.02) · [Building_Bed.get_Medical](../Web/index.html#lookup=Building_Bed.get_Medical) · [Building_Bed.SpawnSetup](../Web/index.html#lookup=Building_Bed.SpawnSetup) · [Building_Bed.ExposeData](../Web/index.html#lookup=Building_Bed.ExposeData) · [Building_Bed.FacilityChanged](../Web/index.html#lookup=Building_Bed.FacilityChanged) · [Building_Bed.GetCurOccupant](../Web/index.html#lookup=Building_Bed.GetCurOccupant) · [Building_Bed.GetSleepingSlotPos](../Web/index.html#lookup=Building_Bed.GetSleepingSlotPos)

[[RW 08 - Daily routines#08.03|Related investigation 08.03 · Trace ownership, lovers, medical beds and floor sleep]]

## 72.03

- [x] **What changes when Use Medical Bed is ordered for a pawn already lying in that bed?**

1. An undrafted humanlike selects a player medical bed they can use, and the medical-rest predicate allows the request.
2. The menu callback rechecks the bed state, reach and reservation eligibility. If the pawn is already running LayDown for that exact bed, it sets restUntilHealed on the existing job. Otherwise it creates an ordered LayDown job with that flag. It also resets the pawn's last disturbance tick.
3. A new LayDown job goes to the bed and uses the shared laying-down toil without claiming a medical bed as personal property. The in-place change lets an existing rest job continue with a treatment-rest flag.

**Exceptions and recovery**  A pending surgery with no available doctor can return a different disabled reason from simply not being injured. A colony slave needs a slave medical bed in this menu path, and a downed noncrawler may fail the approach if outside the bed footprint.

**Evidence**  `Building_Bed.GetBedRestFloatMenuOption, HealthAIUtility.ShouldSeekMedicalRest, WorkGiver_PatientGoToBedTreatment.AnyAvailableDoctorFor, Pawn_MindState.ResetLastDisturbanceTick, JobDriver_LayDown.MakeNewToils, Toils_Bed.ClaimBedIfNonMedical, Toils_LayDown.LayDown`

[Trace in browser](../Web/chains.html#72.03) · [Building_Bed.GetBedRestFloatMenuOption](../Web/index.html#lookup=Building_Bed.GetBedRestFloatMenuOption) · [HealthAIUtility.ShouldSeekMedicalRest](../Web/index.html#lookup=HealthAIUtility.ShouldSeekMedicalRest) · [WorkGiver_PatientGoToBedTreatment.AnyAvailableDoctorFor](../Web/index.html#lookup=WorkGiver_PatientGoToBedTreatment.AnyAvailableDoctorFor) · [Pawn_MindState.ResetLastDisturbanceTick](../Web/index.html#lookup=Pawn_MindState.ResetLastDisturbanceTick) · [JobDriver_LayDown.MakeNewToils](../Web/index.html#lookup=JobDriver_LayDown.MakeNewToils) · [Toils_Bed.ClaimBedIfNonMedical](../Web/index.html#lookup=Toils_Bed.ClaimBedIfNonMedical) · [Toils_LayDown.LayDown](../Web/index.html#lookup=Toils_LayDown.LayDown)

[[RW 08 - Daily routines#08.03|Related investigation 08.03 · Trace ownership, lovers, medical beds and floor sleep]]

## 72.04

- [x] **When does a predator warn the player, and what can break off a hunt before the kill?**

1. A hungry predator's food query selects live prey and emits PredatorHunt. The job begins with no mandatory target reservation.
2. The hunt drives a follow-and-melee toil. Its pre-tick warning needs spawned player prey, within 60 cells, and more than 2,500 ticks since that predator's last notification. Humanlike prey get a threat letter. The first successfully initiated attack has a surprise flag only for non-colonist prey.
3. If the hunt runs beyond 5,000 ticks and the prey is farther than two cells, the approach can fail. A separate damage callback can make the predator flee from a non-prey ranged instigator if external violence applies and the hunter is neither downed nor in a mental state.

**Exceptions and recovery**  Being near the prey at 5,000 ticks does not alone end the hunt. Ranged violence from the prey itself fails the specific third-party flee check.

**Evidence**  `JobGiver_GetFood.TryGiveJob, JobDriver_PredatorHunt.TryMakePreToilReservations, JobDriver_PredatorHunt.MakeNewToils, JobDriver_PredatorHunt.CheckWarnPlayerInterval, JobDriver_PredatorHunt.Notify_DamageTaken, Pawn_MindState.StartFleeingBecauseOfPawnAction`

[Trace in browser](../Web/chains.html#72.04) · [JobGiver_GetFood.TryGiveJob](../Web/index.html#lookup=JobGiver_GetFood.TryGiveJob) · [JobDriver_PredatorHunt.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_PredatorHunt.TryMakePreToilReservations) · [JobDriver_PredatorHunt.MakeNewToils](../Web/index.html#lookup=JobDriver_PredatorHunt.MakeNewToils) · [JobDriver_PredatorHunt.CheckWarnPlayerInterval](../Web/index.html#lookup=JobDriver_PredatorHunt.CheckWarnPlayerInterval) · [JobDriver_PredatorHunt.Notify_DamageTaken](../Web/index.html#lookup=JobDriver_PredatorHunt.Notify_DamageTaken) · [Pawn_MindState.StartFleeingBecauseOfPawnAction](../Web/index.html#lookup=Pawn_MindState.StartFleeingBecauseOfPawnAction)

[[RW 17 - Animal husbandry#17.07|Related investigation 17.07 · Track animal revenge, hunting and pack response]]

## 72.05

- [x] **What happens to prey ownership and eating after a predator's chase ends?**

1. A PredatorHunt target despawns as live prey or the target is already a corpse.
2. The transition tries to resolve the prey's spawned corpse. A valid corpse replaces the live target and the driver flags it permitted for player-faction predators or forbidden for other predators. The predator then approaches, chews and finalizes ingestion.
3. The same job can loop back to eat again while the food need remains below 90% full. It updates the attack-target cache at job start, when it initiates an attack and on completion.

**Exceptions and recovery**  A missing or unspawned corpse fails instead of turning this job's last prey into a different food choice. Destruction of the new corpse target or loss of contact can abort chewing or force a later search.

**Evidence**  `JobDriver_PredatorHunt.MakeNewToils, Toils_Combat.FollowAndMeleeAttack, Toils_Ingest.ChewIngestible, Toils_Ingest.FinalizeIngest, AttackTargetsCache.UpdateTarget, ForbidUtility.SetForbidden`

[Trace in browser](../Web/chains.html#72.05) · [JobDriver_PredatorHunt.MakeNewToils](../Web/index.html#lookup=JobDriver_PredatorHunt.MakeNewToils) · [Toils_Combat.FollowAndMeleeAttack](../Web/index.html#lookup=Toils_Combat.FollowAndMeleeAttack) · [Toils_Ingest.ChewIngestible](../Web/index.html#lookup=Toils_Ingest.ChewIngestible) · [Toils_Ingest.FinalizeIngest](../Web/index.html#lookup=Toils_Ingest.FinalizeIngest) · [AttackTargetsCache.UpdateTarget](../Web/index.html#lookup=AttackTargetsCache.UpdateTarget) · [ForbidUtility.SetForbidden](../Web/index.html#lookup=ForbidUtility.SetForbidden)

[[RW 17 - Animal husbandry#17.07|Related investigation 17.07 · Track animal revenge, hunting and pack response]]

## 72.06

- [x] **Can a forced extinguish order retarget a nearby fire on the way to its original target?**

1. A burning clicked cell supports prioritizing nearby fire work with one or more selected capable pawns.
2. The provider checks firefighter availability, reachability and the clicked cell's allowed area, then queues nearby fires for each still-eligible selected pawn. The driver prunes invalid targets, tries to reserve when approaching and watches the occupied or next path cell for unattached fire.
3. A fire on the path can replace the active target immediately. The pawn stops the route and starts beating it. When a target disappears or is extinguished, the loop can search for a new reachable reserveable fire and sort its remaining queue by distance.

**Exceptions and recovery**  The order succeeds when it has no queued target or reaches the 600-second converted limit of actual extinguishing ticks. Its initial pre-reservation hook does not reserve every fire in the queue.

**Evidence**  `FloatMenuOptionProvider_ExtinguishFires.GetSingleOption, FloatMenuOptionProvider_ExtinguishFires.PawnCanExtinguish, JobDriver_ExtinguishFiresNearby.TryMakePreToilReservations, JobDriver_ExtinguishFiresNearby.MakeNewToils, JobDriver_ExtinguishFiresNearby.StartBeatingFireIfAnyAt, Jobs_Misc.xml`

[Trace in browser](../Web/chains.html#72.06) · [FloatMenuOptionProvider_ExtinguishFires.GetSingleOption](../Web/index.html#lookup=FloatMenuOptionProvider_ExtinguishFires.GetSingleOption) · [FloatMenuOptionProvider_ExtinguishFires.PawnCanExtinguish](../Web/index.html#lookup=FloatMenuOptionProvider_ExtinguishFires.PawnCanExtinguish) · [JobDriver_ExtinguishFiresNearby.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_ExtinguishFiresNearby.TryMakePreToilReservations) · [JobDriver_ExtinguishFiresNearby.MakeNewToils](../Web/index.html#lookup=JobDriver_ExtinguishFiresNearby.MakeNewToils) · [JobDriver_ExtinguishFiresNearby.StartBeatingFireIfAnyAt](../Web/index.html#lookup=JobDriver_ExtinguishFiresNearby.StartBeatingFireIfAnyAt)

[[RW 41 - Cross-system failure tests#41.08|Related investigation 41.08 · Compare fire response during sleep, drafting and medical care]]

## 72.07

- [x] **How does extinguishing an ally differ from clearing a burning cell?**

1. One selected pawn right-clicks a burning living target that shares faction or compatible host faction.
2. The dedicated option checks reachability and takes the attached Fire as the job target. It issues a single BeatFire order instead of seeding the nearby-fire queue. The driver tries to reserve on approach and checks reach again while beating the fire.
3. Successfully destroying the attachment increments FiresExtinguished and ends the single-target job. The approach's opportunistic checks can still replace the target with an unattached fire at the occupied or next cell.

**Exceptions and recovery**  The option is unavailable for invalid faction relationships, dead targets or a missing attachment. Unreachable targets show the no-path reason, and the job fails if the targeted fire despawns before the interaction finishes.

**Evidence**  `FloatMenuOptionProvider_PutOutFireOnPawn.GetSingleOptionFor, Pawn_JobTracker.TryTakeOrderedJob, JobDriver_BeatFire.TryMakePreToilReservations, JobDriver_BeatFire.MakeNewToils, JobDriver_BeatFire.StartBeatingFireIfAnyAt`

[Trace in browser](../Web/chains.html#72.07) · [FloatMenuOptionProvider_PutOutFireOnPawn.GetSingleOptionFor](../Web/index.html#lookup=FloatMenuOptionProvider_PutOutFireOnPawn.GetSingleOptionFor) · [Pawn_JobTracker.TryTakeOrderedJob](../Web/index.html#lookup=Pawn_JobTracker.TryTakeOrderedJob) · [JobDriver_BeatFire.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_BeatFire.TryMakePreToilReservations) · [JobDriver_BeatFire.MakeNewToils](../Web/index.html#lookup=JobDriver_BeatFire.MakeNewToils) · [JobDriver_BeatFire.StartBeatingFireIfAnyAt](../Web/index.html#lookup=JobDriver_BeatFire.StartBeatingFireIfAnyAt)

[[RW 41 - Cross-system failure tests#41.08|Related investigation 41.08 · Compare fire response during sleep, drafting and medical care]]

