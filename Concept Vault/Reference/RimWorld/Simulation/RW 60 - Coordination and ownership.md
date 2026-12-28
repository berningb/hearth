# Coordination and ownership

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 60 - Coordination and ownership#60.01|60.01 · Why can changing a mech’s group stop it charging?]]
- [[RW 60 - Coordination and ownership#60.02|60.02 · Which mechs stay controlled when apparel reduces bandwidth?]]
- [[RW 60 - Coordination and ownership#60.03|60.03 · Why can an active mech bill pause while another still fits?]]
- [[RW 60 - Coordination and ownership#60.04|60.04 · How does losing a control group move its members?]]
- [[RW 60 - Coordination and ownership#60.05|60.05 · How can a single escort order change a departing caravan?]]
- [[RW 60 - Coordination and ownership#60.06|60.06 · How do imprisonment, manual disconnection and mechlink removal differ?]]
- [[RW 60 - Coordination and ownership#60.07|60.07 · Which occupant can lose an ordinary bed during reassignment?]]
- [[RW 60 - Coordination and ownership#60.08|60.08 · Why might new partners keep separate beds?]]
- [[RW 60 - Coordination and ownership#60.09|60.09 · Can conversion change sleeping arrangements and sever animal bonds?]]
- [[RW 60 - Coordination and ownership#60.10|60.10 · Can choosing a ritual position assign a bed?]]

## 60.01

- [x] **Why can changing a mech’s group stop it charging?**

1. The control-group column builds a dropdown for a mech. Selecting a group invokes its assignment callback.
2. Assign removes the pawn from every group on that tracker, appends a new assignment to the destination and applies its current mode.
3. The component set is refreshed. Leaving recharge while actually charging on MechCharge forcibly ends that job. The group wakes any dormant component and asks for a job override.

**Exceptions and recovery**  A recharge destination avoids this explicit interruption. The override is a request, so it need not produce a new job. Assignment also changes the ordering data used when capacity changes.

**Evidence**  `PawnColumnWorker_ControlGroup.Button_GenerateMenu, MechanitorControlGroup.Assign, MechanitorControlGroup.SetWorkModeForPawn, Pawn_JobTracker.CheckForJobOverride`

[Trace in browser](../Web/chains.html#60.01) · [PawnColumnWorker_ControlGroup.Button_GenerateMenu](../Web/index.html#lookup=PawnColumnWorker_ControlGroup.Button_GenerateMenu) · [MechanitorControlGroup.Assign](../Web/index.html#lookup=MechanitorControlGroup.Assign) · [MechanitorControlGroup.SetWorkModeForPawn](../Web/index.html#lookup=MechanitorControlGroup.SetWorkModeForPawn) · [Pawn_JobTracker.CheckForJobOverride](../Web/index.html#lookup=Pawn_JobTracker.CheckForJobOverride)

[[RW 36 - Controls and feedback#36.04|Related investigation 36.04 · Trace work, schedule, assign, animals and mech panels]]

## 60.02

- [x] **Which mechs stay controlled when apparel reduces bandwidth?**

1. The drop confirmation projects loss by subtracting the item’s bandwidth and considering assigned mechs newest first. Accepting the dialogue runs the drop action.
2. An apparel change rechecks bills, snapshots the controlled list and rebuilds it. The actual loop walks the descending assignment list in reverse, accumulating cost oldest first.
3. Each mech whose accumulated cost fits is controlled. A formerly controlled mech outside the limit receives a disconnect notification. The tracker then rechecks how many groups exist.

**Exceptions and recovery**  The running cost includes an over-budget mech, so a cheaper later mech does not jump the queue. The preview uses rounded individual costs and used bandwidth including gestation. It is a projection, separate from the control rebuild.

**Evidence**  `MechanitorUtility.TryConfirmBandwidthLossFromDroppingThing, MechanitorUtility.TryGetMechsLostFromBandwidthReduction, MechanitorUtility.GetMechsInAssignedOrder, Pawn_MechanitorTracker.Notify_ApparelChanged, Pawn_MechanitorTracker.Notify_BandwidthChanged`

[Trace in browser](../Web/chains.html#60.02) · [MechanitorUtility.TryConfirmBandwidthLossFromDroppingThing](../Web/index.html#lookup=MechanitorUtility.TryConfirmBandwidthLossFromDroppingThing) · [MechanitorUtility.TryGetMechsLostFromBandwidthReduction](../Web/index.html#lookup=MechanitorUtility.TryGetMechsLostFromBandwidthReduction) · [MechanitorUtility.GetMechsInAssignedOrder](../Web/index.html#lookup=MechanitorUtility.GetMechsInAssignedOrder) · [Pawn_MechanitorTracker.Notify_ApparelChanged](../Web/index.html#lookup=Pawn_MechanitorTracker.Notify_ApparelChanged) · [Pawn_MechanitorTracker.Notify_BandwidthChanged](../Web/index.html#lookup=Pawn_MechanitorTracker.Notify_BandwidthChanged)

[[RW 31 - Biotech mechs and waste#31.01|Related investigation 31.01 · Trace mechanitor creation, bandwidth and control range]]

## 60.03

- [x] **Why can an active mech bill pause while another still fits?**

1. A bandwidth change calls the active-bill capacity check. It begins with the cost of subjects outside gestation.
2. For each bill the tracker first checks that bill against subject cost. It then walks the active list adding integer bill costs in order.
3. A bill reached while the running sum is at or below capacity passes. An earlier bill consuming all remaining space blocks later ones. Each checked bill’s suspended flag is set to the inverse of its result.

**Exceptions and recovery**  If the bill being tested was outside the list, the final test adds its own cost to the accumulated sum. Rechecking capacity can clear the suspension flag. This is separate from material delivery.

**Evidence**  `Pawn_MechanitorTracker.Notify_BandwidthChanged, Pawn_MechanitorTracker.CheckAvailableBandwidthForBills, Pawn_MechanitorTracker.HasBandwidthForBill`

[Trace in browser](../Web/chains.html#60.03) · [Pawn_MechanitorTracker.Notify_BandwidthChanged](../Web/index.html#lookup=Pawn_MechanitorTracker.Notify_BandwidthChanged) · [Pawn_MechanitorTracker.CheckAvailableBandwidthForBills](../Web/index.html#lookup=Pawn_MechanitorTracker.CheckAvailableBandwidthForBills) · [Pawn_MechanitorTracker.HasBandwidthForBill](../Web/index.html#lookup=Pawn_MechanitorTracker.HasBandwidthForBill)

[[RW 31 - Biotech mechs and waste#31.01|Related investigation 31.01 · Trace mechanitor creation, bandwidth and control range]]

## 60.04

- [x] **How does losing a control group move its members?**

1. Changing equipment can change the available group count after the bandwidth check.
2. The tracker removes excess groups from the end and collects members of removed groups while there is another group. It recreates the command gizmos for the survivors.
3. Collected mechs are assigned to group zero and receive that group’s work mode, which can interrupt charging and trigger a job check.

**Exceptions and recovery**  Losing the final group logs a warning and leaves no survivor for reassignment. On new assignments a preferred matching mode wins over an empty group, then the first group serves as fallback.

**Evidence**  `Pawn_MechanitorTracker.Notify_ApparelChanged, Pawn_MechanitorTracker.Notify_ControlGroupAmountMayChanged, Pawn_MechanitorTracker.AssignPawnControlGroup, MechanitorControlGroup.Assign`

[Trace in browser](../Web/chains.html#60.04) · [Pawn_MechanitorTracker.Notify_ApparelChanged](../Web/index.html#lookup=Pawn_MechanitorTracker.Notify_ApparelChanged) · [Pawn_MechanitorTracker.Notify_ControlGroupAmountMayChanged](../Web/index.html#lookup=Pawn_MechanitorTracker.Notify_ControlGroupAmountMayChanged) · [Pawn_MechanitorTracker.AssignPawnControlGroup](../Web/index.html#lookup=Pawn_MechanitorTracker.AssignPawnControlGroup) · [MechanitorControlGroup.Assign](../Web/index.html#lookup=MechanitorControlGroup.Assign)

[[RW 31 - Biotech mechs and waste#31.01|Related investigation 31.01 · Trace mechanitor creation, bandwidth and control range]]

## 60.05

- [x] **How can a single escort order change a departing caravan?**

1. A group work-mode command supplies a mode and optional target. An exact repeat returns early.
2. On change the group applies the mode to each member and clears its tags. Escort checks whether the controller is already forming a caravan.
3. It looks up the formation controller and sendable pawns. Eligible members outside that formation get a message and a late-join request.

**Exceptions and recovery**  Mechs outside the sendable list are skipped. A separate Goto exit check can offer to switch groups of spawned, non-downed, non-escorting mechs left behind. Canceling that prompt does not issue the switch.

**Evidence**  `MechanitorControlGroupGizmo.GetWorkModeOptions, MechanitorControlGroup.SetWorkMode, CaravanFormingUtility.LateJoinFormingCaravan, JobDriver_Goto.TryExitMap, MechanitorUtility.Notify_PawnGotoLeftMap`

[Trace in browser](../Web/chains.html#60.05) · [MechanitorControlGroupGizmo.GetWorkModeOptions](../Web/index.html#lookup=MechanitorControlGroupGizmo.GetWorkModeOptions) · [MechanitorControlGroup.SetWorkMode](../Web/index.html#lookup=MechanitorControlGroup.SetWorkMode) · [CaravanFormingUtility.LateJoinFormingCaravan](../Web/index.html#lookup=CaravanFormingUtility.LateJoinFormingCaravan) · [JobDriver_Goto.TryExitMap](../Web/index.html#lookup=JobDriver_Goto.TryExitMap) · [MechanitorUtility.Notify_PawnGotoLeftMap](../Web/index.html#lookup=MechanitorUtility.Notify_PawnGotoLeftMap)

[[RW 31 - Biotech mechs and waste#31.01|Related investigation 31.01 · Trace mechanitor creation, bandwidth and control range]]

## 60.06

- [x] **How do imprisonment, manual disconnection and mechlink removal differ?**

1. A mechanitor becomes a prisoner, a player disconnects one mech, or a mechlink is removed.
2. The prisoner branch undrafts all mechs and changes the groups to SelfShutdown. Manual disconnection tries to remove the selected mech’s direct Overseer relationship.
3. A successful manual removal notifies the subject and plays feedback. Mechlink removal instead traverses all overseen pawns backwards, attempts to remove each relation and refreshes the owner’s dynamic components.

**Exceptions and recovery**  A failed manual relation removal skips the success feedback. Changing a group’s work mode alone does not perform that relationship removal.

**Evidence**  `Pawn_GuestTracker.SetGuestStatus, Pawn_MechanitorTracker.Notify_ChangedGuestStatus, FloatMenuOptionProvider_Mechanitor.GetOptionsFor, MechanitorUtility.ForceDisconnectMechFromOverseer, Pawn_MechanitorTracker.Notify_MechlinkRemoved`

[Trace in browser](../Web/chains.html#60.06) · [Pawn_GuestTracker.SetGuestStatus](../Web/index.html#lookup=Pawn_GuestTracker.SetGuestStatus) · [Pawn_MechanitorTracker.Notify_ChangedGuestStatus](../Web/index.html#lookup=Pawn_MechanitorTracker.Notify_ChangedGuestStatus) · [FloatMenuOptionProvider_Mechanitor.GetOptionsFor](../Web/index.html#lookup=FloatMenuOptionProvider_Mechanitor.GetOptionsFor) · [MechanitorUtility.ForceDisconnectMechFromOverseer](../Web/index.html#lookup=MechanitorUtility.ForceDisconnectMechFromOverseer) · [Pawn_MechanitorTracker.Notify_MechlinkRemoved](../Web/index.html#lookup=Pawn_MechanitorTracker.Notify_MechlinkRemoved)

[[RW 31 - Biotech mechs and waste#31.01|Related investigation 31.01 · Trace mechanitor creation, bandwidth and control range]]

## 60.07

- [x] **Which occupant can lose an ordinary bed during reassignment?**

1. The ownership dialog delegates assignment to the bed component. The claim method first rejects a medical bed or an existing owner.
2. An ordinary claim releases the claimant’s previous bed. If the destination is exactly full, the final owner in the current list is unclaimed before the new owner is added.
3. The new bed reference and assignment list are updated. The component notifies the room and removes the pawn from its uninstalled-assignment list.

**Exceptions and recovery**  This describes the underlying claim when reached. The UI can restrict candidates earlier. A Biotech deathrest casket uses a separate assignment reference and does not go through the ordinary bed replacement branch.

**Evidence**  `Dialog_AssignBuildingOwner.DrawUnassignedRow, CompAssignableToPawn_Bed.TryAssignPawn, Pawn_Ownership.ClaimBedIfNonMedical, Pawn_Ownership.UnclaimBed`

[Trace in browser](../Web/chains.html#60.07) · [Dialog_AssignBuildingOwner.DrawUnassignedRow](../Web/index.html#lookup=Dialog_AssignBuildingOwner.DrawUnassignedRow) · [CompAssignableToPawn_Bed.TryAssignPawn](../Web/index.html#lookup=CompAssignableToPawn_Bed.TryAssignPawn) · [Pawn_Ownership.ClaimBedIfNonMedical](../Web/index.html#lookup=Pawn_Ownership.ClaimBedIfNonMedical) · [Pawn_Ownership.UnclaimBed](../Web/index.html#lookup=Pawn_Ownership.UnclaimBed)

[[RW 08 - Daily routines#08.03|Related investigation 08.03 · Trace ownership, lovers, medical beds and floor sleep]]

## 60.08

- [x] **Why might new partners keep separate beds?**

1. A romance or marriage can request a shared bed. The helper tries one partner’s existing bed, then the reverse direction if necessary.
2. The owner needs a bed with an unowned sleeping slot. The willingness check must also accept the pairing.
3. The other pawn is asked to claim the bed. A successful ordinary claim can free the old bed and change room ownership.

**Exceptions and recovery**  The helper does not make space by evicting a third pawn. It reports the attempt as successful after invoking the claim without checking the return value. A claim refusal need not cause the reverse direction to run.

**Evidence**  `MarriageCeremonyUtility.Married, LovePartnerRelationUtility.TryToShareBed, LovePartnerRelationUtility.TryToShareBed_Int, Pawn_Ownership.ClaimBedIfNonMedical`

[Trace in browser](../Web/chains.html#60.08) · [MarriageCeremonyUtility.Married](../Web/index.html#lookup=MarriageCeremonyUtility.Married) · [LovePartnerRelationUtility.TryToShareBed](../Web/index.html#lookup=LovePartnerRelationUtility.TryToShareBed) · [LovePartnerRelationUtility.TryToShareBed_Int](../Web/index.html#lookup=LovePartnerRelationUtility.TryToShareBed_Int) · [Pawn_Ownership.ClaimBedIfNonMedical](../Web/index.html#lookup=Pawn_Ownership.ClaimBedIfNonMedical)

[[RW 08 - Daily routines#08.03|Related investigation 08.03 · Trace ownership, lovers, medical beds and floor sleep]]

## 60.09

- [x] **Can conversion change sleeping arrangements and sever animal bonds?**

1. The ideology tracker changes membership, updates certainty and refreshes counts for the old and new beliefs.
2. An owned bed that now forbids the pawn is unclaimed. Spouse restrictions are reconsidered separately. The new ideology is asked whether the member may perform the Bonded history event.
3. When bonding is disallowed, direct Bond relations are collected and removed in reverse list order. A notification names the affected pawns, then the tracker refreshes components and age-related state.

**Exceptions and recovery**  The bond removal requires a non-null ideology that rejects the event. No bond-removal letter is sent for an empty list. A bed may be lost even when bonds are allowed.

**Evidence**  `Pawn_IdeoTracker.SetIdeo, Pawn_Ownership.UnclaimBed, SpouseRelationUtility.RemoveSpousesAsForbiddenByIdeo, Pawn_IdeoTracker.RecacheIdeoComponents`

[Trace in browser](../Web/chains.html#60.09) · [Pawn_IdeoTracker.SetIdeo](../Web/index.html#lookup=Pawn_IdeoTracker.SetIdeo) · [Pawn_Ownership.UnclaimBed](../Web/index.html#lookup=Pawn_Ownership.UnclaimBed) · [SpouseRelationUtility.RemoveSpousesAsForbiddenByIdeo](../Web/index.html#lookup=SpouseRelationUtility.RemoveSpousesAsForbiddenByIdeo) · [Pawn_IdeoTracker.RecacheIdeoComponents](../Web/index.html#lookup=Pawn_IdeoTracker.RecacheIdeoComponents)

[[RW 29 - Ideology#29.03|Related investigation 29.03 · Measure certainty loss, conversion and crisis]]

## 60.10

- [x] **Can choosing a ritual position assign a bed?**

1. The claimed-bed position resolves the participant or the first pawn in a configured role. Existing ownership immediately supplies the position.
2. If enabled, the fallback searches for a bed and calls the pawn’s nonmedical claim method.
3. It returns a stage position at the found bed even though that claim’s return value is not tested. A successful ordinary claim also writes the ownership record.

**Exceptions and recovery**  A medical bed can be rejected by the claim method. The stage location alone cannot establish ownership. With neither an owned bed nor a successful search, the position is invalid.

**Evidence**  `RitualPosition_ClaimedBed.GetCell, RestUtility.FindBedFor, Pawn_Ownership.ClaimBedIfNonMedical`

[Trace in browser](../Web/chains.html#60.10) · [RitualPosition_ClaimedBed.GetCell](../Web/index.html#lookup=RitualPosition_ClaimedBed.GetCell) · [RestUtility.FindBedFor](../Web/index.html#lookup=RestUtility.FindBedFor) · [Pawn_Ownership.ClaimBedIfNonMedical](../Web/index.html#lookup=Pawn_Ownership.ClaimBedIfNonMedical)

[[RW 29 - Ideology#29.05|Related investigation 29.05 · Test ritual scheduling, attendance, quality and outcomes]]

