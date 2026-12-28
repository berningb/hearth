# Captivity and visitors

<!-- chains start -->
**Follow the simulation**

- [[RW 56 - Care and relationships#56.06|56.06 · When does an arrest request turn into resistance or imprisonment?]]
- [[RW 65 - Guests and captivity#65.01|65.01 · How can one prisoner be queued for conversion and hemogen farming at the same time?]]
- [[RW 65 - Guests and captivity#65.03|65.03 · What changes when Reduce Will is switched to Enslave?]]
- [[RW 68 - Character and health controls#68.02|68.02 · What does confirming Banish on the Character card actually change?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - care|Related chapter]] · 6 of 6 resolved

## 14.01

- [x] **Trace arrest, capture, rescue and guest status**

Capture and rescue use carrying jobs and bed selection, while the guest tracker records guest or prisoner status. The pawn's treatment status and allegiance can change at different steps.

The carrying driver can establish guest status at the start-carry action before target placement in bed. Capture also has a separate prisoner-status check, so a failed carrying trip can occur after ownership or care state has changed. The capture job turns a previously released target back to MaintainOnly, clears its released state and then calls CapturedBy if it is not already a colony prisoner. A non-capture rescue sets a temporary player host for eligible foreign pawns and emits Rescued on their quest tags. Wild people and babies are excluded from this guest assignment. Downed or violence-disabled targets accept arrest. A guilty colonist who is not a quest lodger also has chance one, as do the hypnosis and zero-aggression gene exceptions. Otherwise the arrester’s arrest success stat, or its missing-stat fallback, is multiplied by the target kind factor. Refusal attempts berserk if the target lacks a faction or the arrester is not hostile. A foreign home faction is notified before the roll.

**Sources**  
Pawn_GuestTracker.SetGuestStatus · WorkGiver_RescueDowned.JobOnThing · RestUtility.FindBedFor  
JobDriver_TakeToBed.CheckMakeTakeeGuest and CheckMakeTakeePrisoner, Pawn_GuestTracker.SetGuestStatus, JobDriver_TakeToBed.CheckMakeTakeePrisoner and CheckMakeTakeeGuest, Pawn_GuestTracker.CapturedBy, Pawn.GetAcceptArrestChance, Pawn.CheckAcceptArrest, JobDriver_TakeToBed.MakeNewToils

**Resolved** · Traced

## 14.02

- [x] **Test cell ownership, feeding, tending and prison breaks**

The warden can skip delivery if suitable nutrition is already available in the prison room. Escape timing uses separate eligibility and movement factors, with base interval divided by movement clamped between 0.01 and 1.

A pawn with 0.5 movement doubles the baseline break interval before other factors. Nearby participants in a different participating room face another 0.5 random gate. Room proximity and ability to initiate are separate. Food delivery scans shared prison-room regions for edible nutrition and compares it with prisoners' demand. Demand includes hungry prisoners below the hunger threshold plus 0.02. An operable, reachable paste dispenser can satisfy the food scan for a manipulator, while a prisoner holding food may already be covered. Prison break initiation separately requires an eligible prisoner in a prison cell, and divides the base interval by movement clamped to 0.01–1.

**Sources**  
WorkGiver_Warden_DeliverFood.JobOnThing / FoodAvailableInRoomTo · PrisonBreakUtility.InitiatePrisonBreakMtbDays  
PrisonBreakUtility.InitiatePrisonBreakMtbDays, PrisonBreakUtility.StartPrisonBreak, WorkGiver_Warden_DeliverFood.JobOnThing, NutritionAvailableForFrom, PrisonBreakUtility.InitiatePrisonBreakMtbDays, RestUtility.CanUseBedNow, WorkGiver_Tend.HasJobOnThing

**Resolved** · Traced

## 14.03

- [x] **Compare resistance, recruitment, release and execution**

Resistance reduction scales with the warden and prisoner mood and opinion. Standard recruiting requires a later eligible attempt after ordinary reduction reaches zero. Execution uses a separate work giver and reservation path.

Resistance reduction has a base value of 1 before warden, mood and opinion factors. The display shows at least 0.1 while positive. Therefore report rounding must not be used as the internal zero test. RecruitUtility clears the guest host, unlocks apparel and then changes faction when necessary. Release carries the secure prisoner to the designated cell, then calls GenGuest.PrisonerRelease and sends Released to quest tags. Changing the released flag clears the prisoner's reachability cache. Execution work checks the active execution interaction, target reservation and the warden's Violent work tag before offering a job.

**Sources**  
InteractionWorker_RecruitAttempt.Interacted · WorkGiver_Warden_Chat · WorkGiver_Warden_DoExecution  
InteractionWorker_RecruitAttempt.Interacted, InteractionWorker_RecruitAttempt.BaseResistanceReductionPerInteraction, InteractionWorker_RecruitAttempt.Interacted, RecruitUtility.Recruit, JobDriver_ReleasePrisoner.MakeNewToils, Pawn_GuestTracker.Released, WorkGiver_Warden_DoExecution.JobOnThing

**Resolved** · Traced

## 14.04

- [x] **Track warden availability and negotiation failures**

The chat work giver checks care eligibility, ability to talk, reservation and target condition. The ordinary interaction uses the prisoner's opinion toward that particular warden for resistance loss.

Warden-specific opinion offsets are evaluated against the prisoner's relation to the initiating warden. Changing the assigned negotiator can change resistance reduction while the prisoner's resistance value and room remain fixed. The warden's query returns an explicit mental-state or too-recent interaction failure. When creating recruitment or resistance work, the warden must be able to talk and reserve the target, and the prisoner must be awake and either standing or in bed. The interaction then reads this prisoner's opinion of that warden.

**Sources**  
WorkGiver_Warden.ShouldTakeCareOfPrisoner · WorkGiver_Warden_Chat.JobOnThing · InteractionWorker_RecruitAttempt.Interacted  
InteractionWorker_RecruitAttempt.Interacted, WorkGiver_Warden_Chat.HasJobOnThing, WorkGiver_Warden_Chat.HasJobOnThing and JobOnThing, InteractionWorker_RecruitAttempt.Interacted

**Resolved** · Traced

## 14.05

- [x] **Test visitors using colony beds, food and facilities**

Guest status is recorded separately from faction. Bed eligibility and food social propriety are independent checks, so a bed or meal in reach may still be unsuitable for a visiting pawn.

Setting a host updates ownership, disabled work, ideology membership and mechanitor guest status. It does not in itself reserve a bed or dispense food. Later jobs apply their own criteria. A visitor bed can fail because it is unspawned, on another map, burning, full, ideology-forbidden, socially improper or marked ForPrisoners. The guest flag alone does not bypass any of these rules. The route then checks physical reach and slot reservations separately. The ordinary visitor lord walks to a gathering spot, holds that point, takes wounded group members when eligible and leaves on time or danger triggers. The neutral guest tree attempts patient bed rest before it attempts map exit. Bed suitability still requires matching guest/bed restrictions and reachable usable space. A paste machine must belong to the visitor's faction or host and satisfy power, feedstock, dietary and manipulation checks; hospitality status alone does not grant use of arbitrary facilities. A guest bed must have the sleeper's map and matching prisoner/slave status, pass social propriety when requested and have a usable sleeping slot. A guest's host faction also matters when finding meals. A powered stocked nutrient paste dispenser is valid only if its faction matches the getter or the getter's host, manipulation and reach succeed, and the eater accepts paste under dietary and social checks. Being hosted does not itself grant access to an arbitrary bed or machine. The ordinary VisitColony lord sends visitors to a gathering spot and then on to departure. Separately, the neutral guest think tree tries PatientGoToBed before a walk-to-exit job, explaining why an injured guest can use medical care while an able guest leaves.

**Sources**  
Pawn_GuestTracker.SetGuestStatus · RestUtility.IsValidBedFor · SocialProperness · FoodUtility.TryFindBestFoodSourceFor  
Pawn_GuestTracker.SetGuestStatus, RestUtility.FindBedFor, FoodUtility.TryFindBestFoodSourceFor, RestUtility.CanUseBedNow and IsValidBedFor, FoodUtility.TryFindBestFoodSourceFor, Pawn_GuestTracker.SetGuestStatus, LordJob_VisitColony.CreateGraph, Humanlike.xml, RestUtility.CanUseBedNow and IsValidBedFor, FoodUtility.BestFoodSourceOnMap, RestUtility.CanUseBedNow and IsValidBedFor, FoodUtility.BestFoodSourceOnMap and IsFoodSourceOnMapSociallyProper, Pawn_GuestTracker.SetGuestStatus, LordJob_VisitColony.CreateGraph, Humanlike.xml

**Resolved** · Traced

## 14.06

- [x] **Follow escaped, rescued and returned pawns off map**

Relation notifications can check rescued status when a pawn exits the map or changes faction. This permits a rescue consequence after the carrier's job is already over.

Guest status can notify a pawn's lord it was made prisoner, and capture notifies the home faction. This changes group bookkeeping before any prison escape or departure transfers the pawn off map. On exit or faction change, the rescue tracker can grant RescuedRelative memory and show a message to a living mood-bearing relative, then clears its stored relative pointer so later callbacks cannot award again. A living pawn newly passed to the world also clears the pointer. Releasing unclaims owned facilities, clears draft and interactions, and sets the guest’s released flag. Eligible guests can stay and have host cleared. Otherwise a legal exit starts a Goto job with exitMapOnArrival. Pawn.ExitMap can first transfer through the caravan branch, or notify the lord, notify relation rescue handling, pass the pawn to world tracking and emit LeftMap. A later valid pawn generation request can redress the same world pawn rather than construct a new record. A nonreleased colony prisoner leaving through the ordinary exit path triggers Notify_PrisonerEscaped and grants an escape thought to other living colonists. Exit clears its mind and UnloadEverything flag but preserves normal inventory ownership through the world-pawn transfer.

**Sources**  
Pawn_RelationsTracker.Notify_ExitedMap / Notify_ChangedFaction / CheckRescued  
Pawn_GuestTracker.SetGuestStatus, Pawn_GuestTracker.CapturedBy, WorldPawns.PassToWorld, Pawn_RelationsTracker.Notify_ExitedMap, Notify_ChangedFaction, Notify_PassedToWorld and CheckRescued, GenGuest.GuestRelease, Pawn.ExitMap, Pawn_RelationsTracker.Notify_ExitedMap and CheckRescued, WorldPawns.PassToWorld, PawnGenerator.GenerateOrRedressPawnInternal, GuestUtility.Notify_PrisonerEscaped, PrisonBreakUtility.StartPrisonBreak

**Resolved** · Traced

