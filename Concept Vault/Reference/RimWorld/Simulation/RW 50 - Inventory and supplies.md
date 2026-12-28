# Inventory and supplies

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 50 - Inventory and supplies#50.01|50.01 · How does changing medical stock affect the pawn’s next pickup?]]
- [[RW 50 - Inventory and supplies#50.02|50.02 · How does a colonist pack a meal before getting hungry?]]
- [[RW 50 - Inventory and supplies#50.03|50.03 · What happens when the player clicks Consume on held food?]]
- [[RW 50 - Inventory and supplies#50.04|50.04 · How can a scheduled dose bring spare drugs into personal stock?]]
- [[RW 50 - Inventory and supplies#50.05|50.05 · What remains in an inventory after an Unload Everything order?]]
- [[RW 50 - Inventory and supplies#50.06|50.06 · How does a doctor take medicine from stock or a carrier, and when is it actually spent?]]
- [[RW 50 - Inventory and supplies#50.07|50.07 · How does a reloadable garment or equipment ability get new charges?]]
- [[RW 50 - Inventory and supplies#50.08|50.08 · What does Gear’s Drop button do to held items, worn clothing and mechanitor bandwidth?]]
- [[RW 50 - Inventory and supplies#50.09|50.09 · How does canceled caravan loading distinguish the packer’s own items from cargo?]]

## 50.01

- [x] **How does changing medical stock affect the pawn’s next pickup?**

1. The Assign table Carry column draws paintable dropdowns for the Medicine stock group and calls the pawn stock tracker’s definition and count setters. MedicineIndustrial is the default and the inherited count range is 0 to 3.
2. The stock work giver compares personal count with the desired count, finds the specific definition and rejects forbidden or unreservable stacks. It requests the lesser of the deficit and the stack. The job reserves that quantity, approaches and transfers it into inventory.
3. The medicine enters the pawn’s personal inventory rather than its carry slot. A later doctor job can use it under the patient's care policy. On load a now-invalid group item is replaced by the definition's default.

**Exceptions and recovery**  Unloading suppresses restocking. A failed search sets the next search 6,000 to 8,999 ticks later. If the stack vanishes or is forbidden before arrival, pickup fails.

**Evidence**  `PawnColumnWorker_Carry.DoCell, PawnColumnWorker_Carry.GenerateThingButtons, PawnColumnWorker_Carry.GenerateCountButtons, Pawn_InventoryStockTracker.SetCountForGroup, Pawn_InventoryStockTracker.SetThingForGroup, Pawn_InventoryStockTracker.ExposeData, JobGiver_TakeForInventoryStock.TryGiveJob, JobDriver_TakeInventory.MakeNewToils, Toils_Haul.TakeToInventory, InventoryStockGroups.xml, PawnTables.xml, PawnColumns_Misc.xml, Rand.Range`

[Trace in browser](../Web/chains.html#50.01) · [PawnColumnWorker_Carry.DoCell](../Web/index.html#lookup=PawnColumnWorker_Carry.DoCell) · [PawnColumnWorker_Carry.GenerateThingButtons](../Web/index.html#lookup=PawnColumnWorker_Carry.GenerateThingButtons) · [PawnColumnWorker_Carry.GenerateCountButtons](../Web/index.html#lookup=PawnColumnWorker_Carry.GenerateCountButtons) · [Pawn_InventoryStockTracker.SetCountForGroup](../Web/index.html#lookup=Pawn_InventoryStockTracker.SetCountForGroup) · [Pawn_InventoryStockTracker.SetThingForGroup](../Web/index.html#lookup=Pawn_InventoryStockTracker.SetThingForGroup) · [Pawn_InventoryStockTracker.ExposeData](../Web/index.html#lookup=Pawn_InventoryStockTracker.ExposeData) · [JobGiver_TakeForInventoryStock.TryGiveJob](../Web/index.html#lookup=JobGiver_TakeForInventoryStock.TryGiveJob) · [JobDriver_TakeInventory.MakeNewToils](../Web/index.html#lookup=JobDriver_TakeInventory.MakeNewToils) · [Toils_Haul.TakeToInventory](../Web/index.html#lookup=Toils_Haul.TakeToInventory) · [Rand.Range](../Web/index.html#lookup=Rand.Range)

[[RW 10 - Injury and medicine#10.05|Related investigation 10.05 · Trace doctor choice, medicine policy, tending and self-tend]]

## 50.02

- [x] **How does a colonist pack a meal before getting hungry?**

1. Food packing requires at most 0.4 inventory food nutrition, a map total of at least 1.5 human-edible nutrition per spawned colonist, and a pawn below overencumbrance.
2. The 20-cell reachable search excludes plants and trees, forbidden or socially improper food, and anything with a negative first-stage ingestion thought. A candidate stack must bring nutrition to at least 0.8. FoodOptimality ranks candidates and the job approaches and reserves the chosen stack.
3. The count aims at the food-need maximum, rounded down and constrained to at least one unit and the available stack. Food goes into personal inventory, where a later ingest job can use it.

**Exceptions and recovery**  A meal can be edible in a later desperate search and still fail this preparation job. A source disappearing or changing forbiddance before pickup ends the job. The next think pass can reconsider.

**Evidence**  `JobGiver_PackFood.TryGiveJob, JobGiver_PackFood.GetInventoryPackableFoodNutrition, JobGiver_PackFood.IsGoodPackableFoodFor, FoodUtility.ThoughtsFromIngesting, FoodUtility.FoodOptimality, JobDriver_TakeInventory.MakeNewToils, Toils_Haul.TakeToInventory`

[Trace in browser](../Web/chains.html#50.02) · [JobGiver_PackFood.TryGiveJob](../Web/index.html#lookup=JobGiver_PackFood.TryGiveJob) · [JobGiver_PackFood.GetInventoryPackableFoodNutrition](../Web/index.html#lookup=JobGiver_PackFood.GetInventoryPackableFoodNutrition) · [JobGiver_PackFood.IsGoodPackableFoodFor](../Web/index.html#lookup=JobGiver_PackFood.IsGoodPackableFoodFor) · [FoodUtility.ThoughtsFromIngesting](../Web/index.html#lookup=FoodUtility.ThoughtsFromIngesting) · [FoodUtility.FoodOptimality](../Web/index.html#lookup=FoodUtility.FoodOptimality) · [JobDriver_TakeInventory.MakeNewToils](../Web/index.html#lookup=JobDriver_TakeInventory.MakeNewToils) · [Toils_Haul.TakeToInventory](../Web/index.html#lookup=Toils_Haul.TakeToInventory)

[[RW 08 - Daily routines#08.05|Related investigation 08.05 · Test inventories, tables, dispensers and food policies]]

## 50.03

- [x] **What happens when the player clicks Consume on held food?**

1. The Gear button appears for a controllable colonist when it is currently ingestible and is either acceptable edible nutrition or a permitted drug.
2. The UI makes an ordered Ingest job for that object. Quantity is limited by the stack and the wanted amount. A tool user takes it from inventory to the carry slot, may search for a chew spot and table, then chews and finalizes.
3. Finalization applies nutrition and ingestion effects, reducing the stack and potentially applying poisoning or other effects.

**Exceptions and recovery**  A vanished source, loss of touch or carry ownership, or job takeover can end chewing before ingestion. A corpse feeding job can loop if the food need remains below 90%.

**Evidence**  `ITab_Pawn_Gear.DrawThingRow, FoodUtility.WillIngestFromInventoryNow, FoodUtility.IngestFromInventoryNow, JobDriver_Ingest.MakeNewToils, JobDriver_Ingest.PrepareToIngestToils_ToolUser, Toils_Ingest.FinalizeIngest`

[Trace in browser](../Web/chains.html#50.03) · [ITab_Pawn_Gear.DrawThingRow](../Web/index.html#lookup=ITab_Pawn_Gear.DrawThingRow) · [FoodUtility.WillIngestFromInventoryNow](../Web/index.html#lookup=FoodUtility.WillIngestFromInventoryNow) · [FoodUtility.IngestFromInventoryNow](../Web/index.html#lookup=FoodUtility.IngestFromInventoryNow) · [JobDriver_Ingest.MakeNewToils](../Web/index.html#lookup=JobDriver_Ingest.MakeNewToils) · [JobDriver_Ingest.PrepareToIngestToils_ToolUser](../Web/index.html#lookup=JobDriver_Ingest.PrepareToIngestToils_ToolUser) · [Toils_Ingest.FinalizeIngest](../Web/index.html#lookup=Toils_Ingest.FinalizeIngest)

[[RW 08 - Daily routines#08.05|Related investigation 08.05 · Test inventories, tables, dispensers and food policies]]

## 50.04

- [x] **How can a scheduled dose bring spare drugs into personal stock?**

1. Manage Drug Policies writes the entry's take-to-inventory count via a bounded numeric input. The scheduled entry also needs its schedule enabled. The dose also has to pass the scheduling and drug-permission gates.
2. The giver checks personal inventory and accessible legal sources. The ingest job caps the dose by stack and ingestion size. For scheduled entries it requests extra stock only if held units minus the dose is zero or less.
3. The ingest driver takes spare units before finalizing the dose. Consumption updates take records and can affect the drug need, addiction, or overdose health state.

**Exceptions and recovery**  Existing spare units suppress the request for more on that dose. AllowedToTakeToInventory rejects scheduled drugs, so the schedule route acquires reserves through an ingest job. An absent or forbidden source may leave the schedule due without a job.

**Evidence**  `Dialog_ManageDrugPolicies.DoEntryRow, Pawn_DrugPolicyTracker.ShouldTryToTakeScheduledNow, Pawn_DrugPolicyTracker.AllowedToTakeToInventory, JobGiver_TakeDrugsForDrugPolicy.FindDrugFor, DrugAIUtility.IngestAndTakeToInventoryJob, JobDriver_Ingest.PrepareToIngestToils_ToolUser, Pawn_DrugPolicyTracker.Notify_DrugIngested, CompDrug.PostIngested`

[Trace in browser](../Web/chains.html#50.04) · [Dialog_ManageDrugPolicies.DoEntryRow](../Web/index.html#lookup=Dialog_ManageDrugPolicies.DoEntryRow) · [Pawn_DrugPolicyTracker.ShouldTryToTakeScheduledNow](../Web/index.html#lookup=Pawn_DrugPolicyTracker.ShouldTryToTakeScheduledNow) · [Pawn_DrugPolicyTracker.AllowedToTakeToInventory](../Web/index.html#lookup=Pawn_DrugPolicyTracker.AllowedToTakeToInventory) · [JobGiver_TakeDrugsForDrugPolicy.FindDrugFor](../Web/index.html#lookup=JobGiver_TakeDrugsForDrugPolicy.FindDrugFor) · [DrugAIUtility.IngestAndTakeToInventoryJob](../Web/index.html#lookup=DrugAIUtility.IngestAndTakeToInventoryJob) · [JobDriver_Ingest.PrepareToIngestToils_ToolUser](../Web/index.html#lookup=JobDriver_Ingest.PrepareToIngestToils_ToolUser) · [Pawn_DrugPolicyTracker.Notify_DrugIngested](../Web/index.html#lookup=Pawn_DrugPolicyTracker.Notify_DrugIngested) · [CompDrug.PostIngested](../Web/index.html#lookup=CompDrug.PostIngested)

[[RW 15 - Food, drugs and logistics#15.05|Related investigation 15.05 · Trace scheduled drugs, social use and emergency medicine]]

## 50.05

- [x] **What remains in an inventory after an Unload Everything order?**

1. The unload flag depends on finding excess. Drug quotas, inventory-stock entries and a packable-food allowance supply keep quantities.
2. The tracker deducts kept amounts across stacks and picks the first excess. The job waits 10 ticks, finds nearby desperate storage, transfers the excess to the carry slot and places it.
3. Kept items remain held. Excess becomes a map stack or merges in storage. The flag clears once no unloadable item remains.

**Exceptions and recovery**  No storage results in a nearby drop. A pawn without manipulation or an item that cannot be stored also triggers nearby placement. A missing selected item ends the job incompletable.

**Evidence**  `Pawn_InventoryTracker.FirstUnloadableThing, Pawn_InventoryTracker.InventoryTrackerTick, JobGiver_UnloadYourInventory.TryGiveJob, JobDriver_UnloadYourInventory.MakeNewToils, StoreUtility.TryFindStoreCellNearColonyDesperate`

[Trace in browser](../Web/chains.html#50.05) · [Pawn_InventoryTracker.get_FirstUnloadableThing](../Web/index.html#lookup=Pawn_InventoryTracker.get_FirstUnloadableThing) · [Pawn_InventoryTracker.InventoryTrackerTick](../Web/index.html#lookup=Pawn_InventoryTracker.InventoryTrackerTick) · [JobGiver_UnloadYourInventory.TryGiveJob](../Web/index.html#lookup=JobGiver_UnloadYourInventory.TryGiveJob) · [JobDriver_UnloadYourInventory.MakeNewToils](../Web/index.html#lookup=JobDriver_UnloadYourInventory.MakeNewToils) · [StoreUtility.TryFindStoreCellNearColonyDesperate](../Web/index.html#lookup=StoreUtility.TryFindStoreCellNearColonyDesperate)

[[RW 04 - Hauling and storage#04.10|Related investigation 04.10 · Measure hauling across temporary maps and transports]]

## 50.06

- [x] **How does a doctor take medicine from stock or a carrier, and when is it actually spent?**

1. The tend work giver chooses medicine under the patient’s care category. It ranks by potency, lets the doctor’s own inventory win an equal-potency tie, and checks accessible colony animals only if no own or ground option qualifies.
2. The driver reserves the patient and a useful count of medicine. Own supplies skip the collection leg. Ground supplies are carried in, or another pawn is approached and waited on for 25 ticks before medicine transfers into the doctor’s inventory. A tend at speed factor 1 waits 600 ticks before finalization.
3. Finalize awards medicine XP, tends the chosen hediffs and consumes a dose. A player treating an eligible foreign nonprisoner increments its guest-care counter and can send a PlayerTended quest signal. A destroyed last dose clears the job target so the next cycle can find more.

**Exceptions and recovery**  Forbidden or despawned patient, changed care category, disabled self-tend, aggressive state or loss of immediate contact can interrupt prior to finalization. An uninterrupted later job can re-evaluate safe medicine and reach. The acquisition or wait step alone has not yet applied the treatment.

**Evidence**  `WorkGiver_Tend.JobOnThing, HealthAIUtility.FindBestMedicine, JobDriver_TendPatient.TryMakePreToilReservations, JobDriver_TendPatient.CollectMedicineToils, JobDriver_TendPatient.MakeNewToils, Toils_Tend.FinalizeTend, TendUtility.DoTend`

[Trace in browser](../Web/chains.html#50.06) · [WorkGiver_Tend.JobOnThing](../Web/index.html#lookup=WorkGiver_Tend.JobOnThing) · [HealthAIUtility.FindBestMedicine](../Web/index.html#lookup=HealthAIUtility.FindBestMedicine) · [JobDriver_TendPatient.TryMakePreToilReservations](../Web/index.html#lookup=JobDriver_TendPatient.TryMakePreToilReservations) · [JobDriver_TendPatient.CollectMedicineToils](../Web/index.html#lookup=JobDriver_TendPatient.CollectMedicineToils) · [JobDriver_TendPatient.MakeNewToils](../Web/index.html#lookup=JobDriver_TendPatient.MakeNewToils) · [Toils_Tend.FinalizeTend](../Web/index.html#lookup=Toils_Tend.FinalizeTend) · [TendUtility.DoTend](../Web/index.html#lookup=TendUtility.DoTend)

[[RW 10 - Injury and medicine#10.05|Related investigation 10.05 · Trace doctor choice, medicine policy, tending and self-tend]]

## 50.07

- [x] **How does a reloadable garment or equipment ability get new charges?**

1. A manipulation-capable pawn has a worn or equipped reloadable comp that needs ammunition. Automatic replenishment checks carry-stack space and the component’s unforced ammo rules.
2. The utility searches reservable matching ammunition between min and max needed. The job queues source stacks, caps the total count, walks to gather ammo and reloads after the component’s wait. Ownership and need are rechecked during the job.
3. An apparel comp consumes either the full fixed refill amount or ammo-per-charge times the charges gained. Extra carried material drops near the pawn after queued reloads finish.

**Exceptions and recovery**  No manipulation, insufficient compatible ammo or an inaccessible candidate blocks acquisition. Unequipping the gear, satisfying its charge need elsewhere or losing the source while approaching can abort execution. Other hand weapons require their own comp before this path applies.

**Evidence**  `JobGiver_Reload.TryGiveJob, JobGiver_Reload.MakeReloadJob, ReloadableUtility.FindEnoughAmmo, ReloadableUtility.OwnerOf, JobDriver_Reload.MakeNewToils, JobDriver_Reload.ReloadAsMuchAsPossible, CompApparelReloadable.ReloadFrom`

[Trace in browser](../Web/chains.html#50.07) · [JobGiver_Reload.TryGiveJob](../Web/index.html#lookup=JobGiver_Reload.TryGiveJob) · [JobGiver_Reload.MakeReloadJob](../Web/index.html#lookup=JobGiver_Reload.MakeReloadJob) · [ReloadableUtility.FindEnoughAmmo](../Web/index.html#lookup=ReloadableUtility.FindEnoughAmmo) · [ReloadableUtility.OwnerOf](../Web/index.html#lookup=ReloadableUtility.OwnerOf) · [JobDriver_Reload.MakeNewToils](../Web/index.html#lookup=JobDriver_Reload.MakeNewToils) · [JobDriver_Reload.ReloadAsMuchAsPossible](../Web/index.html#lookup=JobDriver_Reload.ReloadAsMuchAsPossible) · [CompApparelReloadable.ReloadFrom](../Web/index.html#lookup=CompApparelReloadable.ReloadFrom)

[[RW 09 - Combat targeting#09.09|Related investigation 09.09 · Check whether each weapon has ammunition, reload or suppression behavior]]

## 50.08

- [x] **What does Gear’s Drop button do to held items, worn clothing and mechanitor bandwidth?**

1. The Gear row checks control, apparel locks, quest lodger permissions and gear whose pawn kind destroys it on dropping. A bandwidth-loss prompt can intercept a mechanitor’s apparel drop.
2. For a valid click, InterfaceDrop distinguishes the owner. Worn apparel starts RemoveApparel, equipped items start DropEquipment and plain inventory normally drops near the pawn directly. The confirmation lists projected lost bandwidth and affected mechs before running that action.
3. A direct drop moves the inventory item out of personal ownership. Clothing removal alters equipment coverage and may trigger a bandwidth and control-group update. Saved personal stock can later cause the pawn to reacquire an item of the same type.

**Exceptions and recovery**  Locked or lodger-blocked gear cannot follow the ordinary drop path. Declining the bandwidth confirmation leaves ownership unchanged. A direct inventory item with destroyOnDrop does not enter the nearby-drop branch.

**Evidence**  `ITab_Pawn_Gear.DrawThingRow, ITab_Pawn_Gear.InterfaceDrop, EquipmentUtility.QuestLodgerCanUnequip, MechanitorUtility.TryConfirmBandwidthLossFromDroppingThing, Pawn_MechanitorTracker.Notify_ApparelChanged, JobGiver_TakeForInventoryStock.TryGiveJob`

[Trace in browser](../Web/chains.html#50.08) · [ITab_Pawn_Gear.DrawThingRow](../Web/index.html#lookup=ITab_Pawn_Gear.DrawThingRow) · [ITab_Pawn_Gear.InterfaceDrop](../Web/index.html#lookup=ITab_Pawn_Gear.InterfaceDrop) · [EquipmentUtility.QuestLodgerCanUnequip](../Web/index.html#lookup=EquipmentUtility.QuestLodgerCanUnequip) · [MechanitorUtility.TryConfirmBandwidthLossFromDroppingThing](../Web/index.html#lookup=MechanitorUtility.TryConfirmBandwidthLossFromDroppingThing) · [Pawn_MechanitorTracker.Notify_ApparelChanged](../Web/index.html#lookup=Pawn_MechanitorTracker.Notify_ApparelChanged) · [JobGiver_TakeForInventoryStock.TryGiveJob](../Web/index.html#lookup=JobGiver_TakeForInventoryStock.TryGiveJob)

[[RW 08 - Daily routines#08.08|Related investigation 08.08 · Measure clothing score changes, forced gear and temperature]]

## 50.09

- [x] **How does canceled caravan loading distinguish the packer’s own items from cargo?**

1. Caravan gathering jobs can use inventory as temporary cargo space, rather than carrying every stack directly to a designated carrier. The inventory tracks these unpacked caravan objects by identity.
2. AddHauledCaravanItem transfers hauled cargo without merging and marks the resulting object. TransferCaravanItemsToCarrier moves those objects in order until a carrier becomes overencumbered. Stopping formation sets the involved pawns to unload and removes the lord.
3. Cargo still marked unpacked drops near the pawn immediately and the marker list clears. Cargo already transferred to a carrier follows ordinary unload allowances when it remains held. Ordinary personal stock carries no temporary cargo marker.

**Exceptions and recovery**  If a packer is removed mid-formation, it drops its marked cargo and the formation can survive if other owners remain. Without owners, formation stops. An absent or transferred item is not dropped from the packer twice.

**Evidence**  `JobDriver_PrepareCaravan_GatherItems.MakeNewToilsHaulInInventory, Pawn_InventoryTracker.AddHauledCaravanItem, Pawn_InventoryTracker.TransferCaravanItemsToCarrier, Pawn_InventoryTracker.DropAllPackingCaravanThings, CaravanFormingUtility.RemovePawnFromCaravan, CaravanFormingUtility.StopFormingCaravan`

[Trace in browser](../Web/chains.html#50.09) · [JobDriver_PrepareCaravan_GatherItems.MakeNewToilsHaulInInventory](../Web/index.html#lookup=JobDriver_PrepareCaravan_GatherItems.MakeNewToilsHaulInInventory) · [Pawn_InventoryTracker.AddHauledCaravanItem](../Web/index.html#lookup=Pawn_InventoryTracker.AddHauledCaravanItem) · [Pawn_InventoryTracker.TransferCaravanItemsToCarrier](../Web/index.html#lookup=Pawn_InventoryTracker.TransferCaravanItemsToCarrier) · [Pawn_InventoryTracker.DropAllPackingCaravanThings](../Web/index.html#lookup=Pawn_InventoryTracker.DropAllPackingCaravanThings) · [CaravanFormingUtility.RemovePawnFromCaravan](../Web/index.html#lookup=CaravanFormingUtility.RemovePawnFromCaravan) · [CaravanFormingUtility.StopFormingCaravan](../Web/index.html#lookup=CaravanFormingUtility.StopFormingCaravan)

[[RW 23 - Caravans and travel#23.02|Related investigation 23.02 · Interrupt formation and resolve missing members]]

