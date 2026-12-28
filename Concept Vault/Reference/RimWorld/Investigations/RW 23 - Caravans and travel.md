# Caravans and travel

<!-- chains start -->
**Follow the simulation**

- [[RW 50 - Inventory and supplies#50.09|50.09 · How does canceled caravan loading distinguish the packer’s own items from cargo?]]
- [[RW 59 - World events and travel#59.06|59.06 · When does a stranded caravan stop moving versus disappear after its last owner dies?]]
- [[RW 62 - Combat orders#62.05|62.05 · Why does a drafted Go Here order near a map edge sometimes leave the map?]]
- [[RW 62 - Combat orders#62.07|62.07 · How does Carry to Exit choose between a portal and a normal caravan edge?]]
- [[RW 75 - Shuttles and quest objects#75.01|75.01 · How do two loaders avoid claiming the same shipment twice?]]
- [[RW 75 - Shuttles and quest objects#75.02|75.02 · What changes when cargo merges into an existing stack inside a pod?]]
- [[RW 75 - Shuttles and quest objects#75.03|75.03 · What state does Cancel Loading clear across a pod group?]]
- [[RW 79 - Travel and cargo decisions#79.01|79.01 · What happens to later waypoints when a forming caravan accepts a planned route?]]
- [[RW 79 - Travel and cargo decisions#79.02|79.02 · How does the world route planner keep multi-leg travel estimates consistent?]]
- [[RW 79 - Travel and cargo decisions#79.03|79.03 · What happens to replaced clothing and weapons when equipping caravan gear from the world tab?]]
- [[RW 79 - Travel and cargo decisions#79.04|79.04 · Where does dragged gear go when unequipped into caravan inventory?]]
- [[RW 79 - Travel and cargo decisions#79.05|79.05 · Why does removing one uncollected item from a forming caravan stop multiple haulers?]]
- [[RW 79 - Travel and cargo decisions#79.06|79.06 · Does removing a loaded item from a forming caravan drop it into the world or edit the manifest?]]
- [[RW 79 - Travel and cargo decisions#79.07|79.07 · Why does the transport loading window sometimes warn about movement even though the pods can hold the cargo?]]
- [[RW 79 - Travel and cargo decisions#79.08|79.08 · How does editing a loading group preserve or discard work already done?]]
- [[RW 79 - Travel and cargo decisions#79.09|79.09 · How are unassigned cargo counts spread across multiple transporters?]]
- [[RW 79 - Travel and cargo decisions#79.11|79.11 · Why can a food row show a short spoilage estimate even if the freshest stacks will be loaded?]]
- [[RW 91 - Hostility and targeting#91.02|91.02 · Why can a temporary-site caravan still be blocked after visible fighters stop attacking?]]
- [[RW 91 - Hostility and targeting#91.09|91.09 · What happens to cargo when an explosive skyfaller reaches its landing cell?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 46 - Travel and world events#46.04|46.04 · What does a temporary site's forced-reform timer do if no colonist can reform the caravan?]]
- [[RW new 46 - Travel and world events#46.05|46.05 · Can a moving caravan carry a sick but walking pawn without dedicating a pack animal?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - travel|Related chapter]] · 7 of 8 resolved

## 23.01

- [x] **Trace who gathers each item and pack animal**

Caravan formation assigns duties to rope animals, gather items, collect downed pawns and leave. The gather-items stage waits until transferables are loaded before sending its completion memo.

Caravan formation runs separate duties for gathering items, roping animals and collecting downed pawns. A designated pack animal is itself a gather target and also a potential inventory destination for item work. Duty completion therefore depends on separate arrival and inventory checks. An item gatherer must have Manipulation. It picks the nearest reachable, reservable object among selected remaining amounts after counting other gather jobs on the same lord. A preferred pack carrier is chosen by 1 minus encumbrance fraction minus 0.02 per cell. A 20%-loaded carrier ten cells away scores 0.60, while a 40%-loaded one five cells away scores 0.50. Equal scores keep the earlier lord member. If no animal qualifies, the driver tries self then fallback carriers. The roping stage assigns colonists and animals requiring a rope a rope duty while other members wait.

**Sources**  
LordToil_PrepareCaravan_GatherItems.LordToilTick; LordToil_PrepareCaravan_RopeAnimals.UpdateAllDuties; LordToil_PrepareCaravan_GatherDownedPawns.CheckAllPawnsArrived  
LordToil_PrepareCaravan_GatherItems.LordToilTick, LordToil_PrepareCaravan_RopeAnimals.UpdateAllDuties, LordToil_PrepareCaravan_GatherDownedPawns.CheckAllPawnsArrived, JobGiver_PrepareCaravan_GatherItems.TryGiveJob, GatherItemsForCaravanUtility.FindThingToHaul, JobDriver_PrepareCaravan_GatherItems.FindCarrier, JobDriver_PrepareCaravan_GatherItems.GetCarrierScore, JobDriver_PrepareCaravan_GatherItems.FindBestCarrier, LordToil_PrepareCaravan_RopeAnimals.UpdateAllDuties

**Resolved** · Traced

## 23.02

- [x] **Interrupt formation and resolve missing members**

Formation has distinct pause, stop, forced depart and member removal paths. Gathering can add items back to its transferables, so changing a participant may change outstanding pickup work.

Removing a member updates the caravan's forming job separately from forcing the rest to depart. A stack can be returned to the transferables through its own path, so canceling a carrier's route can change pending quantities as well as pawns. Removing a spawned packer drops inventory marked as unpacked caravan cargo and clears the cache. The drop callback restores a matching amount to transferables only if the lord is still gathering items. If another owner remains, the removed member is marked to unload, removed from lord duties when present, optionally removed from the downed list and has its current job ended as Incompletable. Removing the last owner stops formation.

**Sources**  
CaravanFormingUtility.StopFormingCaravan; RemovePawnFromCaravan; ForceCaravanDepart; TryAddItemBackToTransferables  
CaravanFormingUtility.RemovePawnFromCaravan, CaravanFormingUtility.ForceCaravanDepart, CaravanFormingUtility.TryAddItemBackToTransferables, CaravanFormingUtility.RemovePawnFromCaravan, CaravanFormingUtility.TryAddItemBackToTransferables, Pawn_InventoryTracker.DropAllPackingCaravanThings, Pawn_InventoryTracker.DropAllNearPawnHelper

**Resolved** · Traced

## 23.03

- [x] **Compare carried mass, terrain, roads and seasonal travel**

For positive capacity, the mass speed multiplier goes from 2 empty to 1 at capacity, with a separate immobilization check above capacity. Route cost also applies tile difficulty and road factors.

Speed factors at zero, half and full loading are 2, 1.5 and 1. Holding all other multipliers constant gives time per tile of 50%, 66.67%, and 100% of the full-load value before rounding. Terrain, roads and seasonal conditions influence path cost separately. Terrain adds biome difficulty, hill offset and a season term before edge road scaling. Hill offsets for flat, small hills, large hills and mountainous are 0, 0.5, 1.5 and 3. Winter adds up to 2 times the winter fraction, reduced linearly from full at 0 °C to zero at 5 °C. At 100% winter and 2.5 °C it adds 1, turning a terrain difficulty of 3 into 4 before road scaling.

**Sources**  
CaravanTicksPerMoveUtility.GetMoveSpeedFactorFromMass; Caravan.ImmobilizedByMass; WorldPathing.FindPath  
CaravanTicksPerMoveUtility.GetMoveSpeedFactorFromMass, CaravanTicksPerMoveUtility.GetTicksPerMove, WorldPathing.FindPath, WorldPathGrid.CalculatedMovementDifficultyAt, WorldPathGrid.GetCurrentWinterMovementDifficultyOffset, WorldPathGrid.HillinessMovementDifficultyOffset

**Resolved** · Traced

## 23.04

- [ ] **Measure food choice, forage, rest, sickness and starvation**

Caravan eating searches its inventory and ranks eligible foods. Ordinary walkers rest while stopped. Carried passengers or bed users can regain rest while moving. Forage respects spare mass.

The needs tracker feeds by calling Ingested with the pawn's wanted nutrition and adding returned nutrition to their level. Rest is processed separately in the same tracker. Forage entering shared inventory can affect later food selection but does not immediately feed the whole caravan. Rest advances when the caravan is not moving or the pawn has a caravan bed or is carried, using the bed's rest effectiveness if present. Feeding may follow an infant-specific track: suckling tries a cached feasible feeder in the same caravan and clears invalid associations before considering another linked pawn. Caravan food selection scans the shared inventory, excludes noningestible food and chooses highest score, keeping the first on ties. Humanlike scoring adds up to 0.999 for sooner expiry. Before severe hunger it rejects humanlike foods at or below the low preference cutoff. Pawns rest while stopped or when in a caravan bed or being carried, using bed effectiveness if available. Forage is capped by spare mass divided by item mass and delivered to inventory. Starvation adds seeded per-pawn malnutrition severity around 0.0011325 per need interval.

**Sources**  
Caravan_NeedsTracker.TrySatisfyFoodNeed; TrySatisfyRestNeed; Caravan_ForageTracker.Forage  
Caravan_NeedsTracker.TrySatisfyFoodNeed, Caravan_NeedsTracker.TrySatisfyRestNeed, Caravan_ForageTracker.Forage, Caravan_NeedsTracker.TrySatisfyRestNeed, Caravan_NeedsTracker.TrySatisfyFoodNeed, CaravanInventoryUtility.TryGetBestFood, CaravanPawnsNeedsUtility.CanEatForNutritionNow, CaravanPawnsNeedsUtility.GetFoodScore, Caravan_NeedsTracker.TrySatisfyRestNeed, Caravan_ForageTracker.Forage, Need_Food.NeedInterval

**Still open**  
Actual food use and sickness frequency depend on route and manifest. Compare complete disease and medical handling separately.

## 23.05

- [x] **Test splitting, merging, trading and returning**

Caravans own pawn memberships and distributed item inventories. Trade sends purchased goods to the caravan inventory path. Reunion, splitting and returning are separate operations with membership and capacity checks.

Inventory lives on member pawns. A split computes transferable units, while trade locates an owner for goods and allocates acquired stacks to an eligible carrier. A same-count manifest can still be distributed differently across pawn inventories after joining. Splitting requires at least one standing owner on each side. The split moves outgoing pawns' existing inventory away first, then transfers the chosen quantities to the new caravan. Merging groups eligible selected caravans on the same tile or within half the average tile size and moves donor pawns and their inventories into the survivor. Trade items are independently assigned to a recipient, preferring a non-overencumbered eligible pawn before wider fallbacks. Returning to a player home map uses edge entry and individual unloading, whereas entering another map ordinarily retains carried inventory.

**Sources**  
CaravanInventoryUtility; Caravan.GiveSoldThingToCaravan; Dialog_SplitCaravan; CaravanArrivalAction_Enter, CaravanInventoryUtility.AllInventoryItems  
Dialog_SplitCaravan, CaravanInventoryUtility.GetOwnerOf, CaravanInventoryUtility.FindPawnToMoveInventoryTo, Caravan.GiveSoldThingToCaravan, Dialog_SplitCaravan.CheckForErrors, Dialog_SplitCaravan.TrySplitCaravan, CaravanMergeUtility.CloseToEachOther, CaravanMergeUtility.TryMergeSelectedCaravans, CaravanInventoryUtility.FindPawnToMoveInventoryTo, Caravan_TraderTracker.GiveSoldThingToPlayer, CaravanArrivalAction_Enter.Arrived

**Resolved** · Traced

## 23.06

- [x] **Trigger Ambush, ManhunterAmbush, CaravanMeeting and CaravanDemand separately**

Ambush, ManhunterAmbush, CaravanMeeting and CaravanDemand were all outside the prior map or world probe target. Ambush checks for an entry cell. ManhunterAmbush adds a suitable aggressive species check. Meeting needs a valid faction. Demand builds demands and a pawn group.

Ambush permits an existing map only with a valid entry cell. A caravan's world tile must allow generation of an encounter map. Manhunter then adds species suitability, while meeting and demand have different workers. Shared gating rejects existing maps, unimplemented biomes and blocking world objects. Manhunters prefer a local kind, fall back globally and apply Scaria plus permanent manhunter state. Meetings offer trade, attack or move on. Demands need goods and attackers, then offer giving goods or fighting. Giving transfers cargo and passes attackers to the world. Fighting can create an encounter map with assault duties.

**Sources**  
IncidentWorker_Ambush.CanFireNowSub; IncidentWorker_Ambush_ManhunterPack.CanFireNowSub; IncidentWorker_CaravanMeeting.CanFireNowSub; IncidentWorker_CaravanDemand.TryExecuteWorker; scripts.html  
IncidentWorker_Ambush.CanFireNowSub, IncidentWorker_Ambush_ManhunterPack.CanFireNowSub, IncidentWorker_CaravanMeeting.CanFireNowSub, IncidentWorker_CaravanDemand.TryExecuteWorker, CaravanIncidentUtility.CanFireIncidentWhichWantsToGenerateMapAt, IncidentWorker_Ambush_ManhunterPack.GeneratePawns, IncidentWorker_CaravanMeeting.TryExecuteWorker, IncidentWorker_CaravanDemand.ActionGive, IncidentWorker_CaravanDemand.ActionFight

**Resolved** · Traced

## 23.07

- [x] **Follow combat survivors, map exit and abandoned supplies**

Exiting pawns can join an existing caravan or form one. A legal exit requires a suitable edge and world destination. Combat completion and which pawns or items leave are separate state changes.

A single pawn leaving can join a suitable existing caravan or form a new one. The map-exit gate and selected edge are checked before interpreting absence from the encounter map as successful regrouping. Ground items require separate transfer and do not become pawn inventory automatically. A departing colonist can generate an autojoinable caravan when no nearby one qualifies. Existing-caravan matching requires same tile or neighboring tile, proper ownership and reachable map edge. When joining, AddPawn explicitly includes its carried pawn for world tracking. Other standing undrafted pawns eligible to join are woken and asked to reconsider jobs. A downed or absent pawn gets no automatic reassignment in that wake loop and loose cargo is not included by the pawn-only exit method. A spawned survivor must reach the map edge to autojoin a nearby caravan. The search considers the same or neighbouring tiles, needs autoJoinable, and excludes pocket maps. A player colonist or controlled subhuman can create a new caravan if no eligible one exists. Joining passes carried pawns into world tracking through caravan.AddPawn. Remaining ground items do not enter the caravan with an exiting pawn.

**Sources**  
CaravanExitMapUtility.ExitMapAndJoinOrCreateCaravan; CanExitMapAndJoinOrCreateCaravanNow  
CaravanExitMapUtility.ExitMapAndJoinOrCreateCaravan, CaravanExitMapUtility.CanExitMapAndJoinOrCreateCaravanNow, CaravanExitMapUtility.FindCaravanToJoinFor, CaravanExitMapUtility.ExitMapAndJoinOrCreateCaravan, CaravanExitMapUtility.ExitMapAndCreateCaravan, CaravanExitMapUtility.FindCaravanToJoinFor, MapParent.Notify_CaravanFormed, CaravanExitMapUtility.FindCaravanToJoinFor, CaravanExitMapUtility.CanExitMapAndJoinOrCreateCaravanNow, CaravanExitMapUtility.ExitMapAndJoinOrCreateCaravan

**Resolved** · Traced

## 23.08

- [x] **Test pods, launch range, delivery and return options**

Launch checks validate a target tile and compare world traversal distance to available fuel range. The pod carrying and arrival action determine delivery and the ability to return from that tile.

Launch checks each pod's minimum fuel. Group range reads the least fuel available, computes integer range with fuel-per-tile and layer factor, and applies a fixed maximum if configured. A valid landing and a return journey require separately available actions. At fuel f, per-tile cost p and layer factor L, maximum distance first truncates f/(pL) down. Less than minimum fuel gives 0. A nonpositive computed range after that minimum-fuel gate uses an unbounded intermediate range before applying a finite maximum if configured. Range alone cannot select the arrival action. On arrival an invalid original action falls back to a loaded map on the destination tile, then caravan formation if any potential owner and allowed passable tile, then delivery to an eligible caravan on that tile. Map drop removes passengers from world tracking and instantiates incoming pods near the selected cell. Pod-formed caravans extract pawns and assign other cargo to their inventories. Shuttle arrival has a separate vehicle-preserving route, while regular drop pods instantiate incoming pods and provide no return-launch action in that branch.

**Sources**  
CompLaunchable.TryLaunch; CompLaunchable.MaxLaunchDistanceAtFuelLevel; TransportersArrivalAction  
CompLaunchable.CanLaunch, CompLaunchable.MinFuelLevelInGroup, CompLaunchable.MaxLaunchDistanceAtFuelLevel, TransportersArrivalAction, CompLaunchable.MaxLaunchDistanceAtFuelLevel, CompLaunchable.ChoseWorldTarget, TravellingTransporters.Arrived, TransportersArrivalActionUtility.DropTravellingDropPods, TransportersArrivalAction_FormCaravan.CanFormCaravanAt, TransportersArrivalAction_FormCaravan.Arrived, TransportersArrivalAction_LandInSpecificCell.Arrived

**Resolved** · Traced

