# Storage and bill exceptions

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 88 - Storage and bill exceptions#88.01|88.01 · Who actually rejects a forbidden source in ordinary autonomous hauling?]]
- [[RW 88 - Storage and bill exceptions#88.02|88.02 · Why can a compatible food stack in a prison fail both an ordinary haul and a bonus pickup?]]
- [[RW 88 - Storage and bill exceptions#88.03|88.03 · Can a wild animal stop ordinary corpse hauling even when the colony can reach a grave?]]
- [[RW 88 - Storage and bill exceptions#88.04|88.04 · Can a forced haul start from a foreign shelf despite its current storage priority?]]
- [[RW 88 - Storage and bill exceptions#88.05|88.05 · Why can a queued construction order decline to reuse material already in the builder's hands?]]
- [[RW 88 - Storage and bill exceptions#88.06|88.06 · Why can dispatching material for one new floor first strip a different floor nearby?]]
- [[RW 88 - Storage and bill exceptions#88.07|88.07 · Why does painting a manual Haul designation sometimes fail on an item that could still move to better storage?]]
- [[RW 88 - Storage and bill exceptions#88.08|88.08 · Does a dumping zone just have a different label from a stockpile, or does it start with different item rules?]]
- [[RW 88 - Storage and bill exceptions#88.09|88.09 · Does hiding a stockpile disable hauling or only hide its map overlay?]]
- [[RW 88 - Storage and bill exceptions#88.10|88.10 · Can a reading policy reject a risky book while the storage tab still offers no equivalent risk slider?]]

## 88.01

- [x] **Who actually rejects a forbidden source in ordinary autonomous hauling?**

1. An undrafted worker scans for hauling work and a source is forbidden by its item flag or the worker's target area.
2. JobGiver_Work runs a thing validator that asks IsForbidden before HasJobOnThing. The haul work giver's own fast predicate checks fog, reservation, manipulation, reachability, social rules and fire without a direct IsForbidden check.
3. An item rejected by the outer validator never reaches ordinary job creation. Direct callers of the fast predicate need their own source policy test. Construction material delivery explicitly supplies one.

**Exceptions and recovery**  The slow PawnCanAutomaticallyHaul wrapper does reject forbidden items and distinguishes outside-area from ordinary forbiddance in its failure message. The general scanner and the fast helper must be read together.

**Evidence**  `JobGiver_Work.TryIssueJobPackage, ForbidUtility.IsForbidden, WorkGiver_Haul.JobOnThing, HaulAIUtility.PawnCanAutomaticallyHaul, HaulAIUtility.PawnCanAutomaticallyHaulFast_NewTemp, WorkGiver_ConstructDeliverResources.ResourceValidator_NewTemp`

[Trace in browser](../Web/chains.html#88.01) · [JobGiver_Work.TryIssueJobPackage](../Web/index.html#lookup=JobGiver_Work.TryIssueJobPackage) · [ForbidUtility.IsForbidden](../Web/index.html#lookup=ForbidUtility.IsForbidden) · [WorkGiver_Haul.JobOnThing](../Web/index.html#lookup=WorkGiver_Haul.JobOnThing) · [HaulAIUtility.PawnCanAutomaticallyHaul](../Web/index.html#lookup=HaulAIUtility.PawnCanAutomaticallyHaul) · [HaulAIUtility.PawnCanAutomaticallyHaulFast_NewTemp](../Web/index.html#lookup=HaulAIUtility.PawnCanAutomaticallyHaulFast_NewTemp) · [WorkGiver_ConstructDeliverResources.ResourceValidator_NewTemp](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.ResourceValidator_NewTemp)

[[RW 03 - Zones and permissions#03.03|Related investigation 03.03 · Test restricted sources, routes and destinations independently]]

## 88.02

- [x] **Why can a compatible food stack in a prison fail both an ordinary haul and a bonus pickup?**

1. A spawned human-edible food stack is left inside a prison and the hauler would otherwise have storage capacity.
2. The fast haul predicate asks SocialProperness with forPrisoner false and animalsCare true. The extra-pickup toil repeats the social check. For ordinary social-sensitive items the position or interaction cell is tested against the prison room.
3. The initial haul can report Reserved for prisoners, and the bonus pickup silently excludes the source. Non-humanlike pawns receive no automatic waiver from this particular call.

**Exceptions and recovery**  The helper permits things whose definition ignores social properness and unspawned things. Biotech hemogen uses the separate rule that a prison-room owner must be a bloodfeeder for the pack to be reserved by that room.

**Evidence**  `HaulAIUtility.PawnCanAutomaticallyHaulFast_NewTemp, SocialProperness.IsSociallyProper, SocialProperness.BloodfeedingPrisonerInRoom, Toils_Haul.CheckForGetOpportunityDuplicate, Biotech/Defs/ThingDefs_Items/Items_Food.xml`

[Trace in browser](../Web/chains.html#88.02) · [HaulAIUtility.PawnCanAutomaticallyHaulFast_NewTemp](../Web/index.html#lookup=HaulAIUtility.PawnCanAutomaticallyHaulFast_NewTemp) · [SocialProperness.IsSociallyProper](../Web/index.html#lookup=SocialProperness.IsSociallyProper) · [SocialProperness.BloodfeedingPrisonerInRoom](../Web/index.html#lookup=SocialProperness.BloodfeedingPrisonerInRoom) · [Toils_Haul.CheckForGetOpportunityDuplicate](../Web/index.html#lookup=Toils_Haul.CheckForGetOpportunityDuplicate)

[[RW 03 - Zones and permissions#03.05|Related investigation 03.05 · Compare drafted, forced, animal and emergency exceptions]]

## 88.03

- [x] **Can a wild animal stop ordinary corpse hauling even when the colony can reach a grave?**

1. A non-player animal is the first physical interaction reserver of a corpse that otherwise needs hauling.
2. Corpse hauling runs through its dedicated Hauling work giver at order 90. That giver rejects the corpse while such an animal physically reserves it. General hauling at order 15 excludes corpses.
3. The ordinary corpse-hauling path creates no job even if a reachable and accepting destination exists. On a later scan without that veto it can fall through to generic haul-to-storage dispatch.

**Exceptions and recovery**  The specific veto requires both animal race and non-player faction. Other ordinary reservation, fire and destination rules still apply after it passes.

**Evidence**  `WorkGiver_HaulCorpses.JobOnThing, WorkGiver_HaulGeneral.JobOnThing, PhysicalInteractionReservationManager.FirstReserverOf, WorkGiver_Haul.JobOnThing, HaulAIUtility.HaulToStorageJob, Core/Defs/WorkGiverDefs/WorkGivers.xml`

[Trace in browser](../Web/chains.html#88.03) · [WorkGiver_HaulCorpses.JobOnThing](../Web/index.html#lookup=WorkGiver_HaulCorpses.JobOnThing) · [WorkGiver_HaulGeneral.JobOnThing](../Web/index.html#lookup=WorkGiver_HaulGeneral.JobOnThing) · [PhysicalInteractionReservationManager.FirstReserverOf](../Web/index.html#lookup=PhysicalInteractionReservationManager.FirstReserverOf) · [WorkGiver_Haul.JobOnThing](../Web/index.html#lookup=WorkGiver_Haul.JobOnThing) · [HaulAIUtility.HaulToStorageJob](../Web/index.html#lookup=HaulAIUtility.HaulToStorageJob)

[[RW 04 - Hauling and storage#04.01|Related investigation 04.01 · Observe spontaneous haul selection and delay]]

## 88.04

- [x] **Can a forced haul start from a foreign shelf despite its current storage priority?**

1. An item physically sits in an accepting non-player storage building and the job is requested with forced true.
2. CurrentStoragePriorityOf finds the existing destination then StoragePriorityAtFor treats a forced source in a non-player building as Unstored. An ordinary priority lookup uses the building's settings.
3. The combined destination search can consider a player destination above Unstored even if its priority is below the foreign shelf's configured level.

**Exceptions and recovery**  The override is specific to a non-player Building already acting as origin. It leaves strict improvement and the normal destination validity tests in place.

**Evidence**  `StoreUtility.CurrentHaulDestinationOf, StoreUtility.CurrentStoragePriorityOf, StoreUtility.StoragePriorityAtFor, StoreUtility.TryFindBestBetterStorageFor, HaulAIUtility.HaulToStorageJob`

[Trace in browser](../Web/chains.html#88.04) · [StoreUtility.CurrentHaulDestinationOf](../Web/index.html#lookup=StoreUtility.CurrentHaulDestinationOf) · [StoreUtility.CurrentStoragePriorityOf](../Web/index.html#lookup=StoreUtility.CurrentStoragePriorityOf) · [StoreUtility.StoragePriorityAtFor](../Web/index.html#lookup=StoreUtility.StoragePriorityAtFor) · [StoreUtility.TryFindBestBetterStorageFor](../Web/index.html#lookup=StoreUtility.TryFindBestBetterStorageFor) · [HaulAIUtility.HaulToStorageJob](../Web/index.html#lookup=HaulAIUtility.HaulToStorageJob)

[[RW 04 - Hauling and storage#04.08|Related investigation 04.08 · Change priority while carrying]]

## 88.05

- [x] **Why can a queued construction order decline to reuse material already in the builder's hands?**

1. A player queues a build material order while its prospective hauler is already holding the required definition.
2. CanUseCarriedResource permits the matching held stack immediately unless the queue-order key event applies. With that event it checks the current job and each queued job for a HaulToContainer already using that exact held Thing as target A.
3. If an existing job uses the stack, the new job falls back to the reachable-resource search instead of reusing it through the carried shortcut. Without that conflict it can use the matching held stack.

**Exceptions and recovery**  A non-HaulToContainer job or an earlier job targeting a different stack passes this guard. The initial material-availability check still runs before the shortcut.

**Evidence**  `WorkGiver_ConstructDeliverResources.CanUseCarriedResource, WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor, WorkGiver_ConstructDeliverResources.ResourceValidator_NewTemp`

[Trace in browser](../Web/chains.html#88.05) · [WorkGiver_ConstructDeliverResources.CanUseCarriedResource](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.CanUseCarriedResource) · [WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor) · [WorkGiver_ConstructDeliverResources.ResourceValidator_NewTemp](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.ResourceValidator_NewTemp)

[[RW 06 - Construction#06.04|Related investigation 06.04 · Order material deliveries across adjacent blueprints]]

## 88.06

- [x] **Why can dispatching material for one new floor first strip a different floor nearby?**

1. A terrain blueprint has a reachable source and that carried batch can cover more than the demand already found.
2. FindNearbyNeeders excludes blueprints needing existing floor removal from the usual within-eight-cell batching pass. With spare supply and floor-removal permission it separately inspects eligible neighboring blueprints within three cells.
3. If a neighbor has removable top flooring, its cell can be reserved on the Floor layer and the pawn has floor-removal work enabled, the material work giver returns a RemoveFloor job for that cell marked ignoreDesignations.

**Exceptions and recovery**  Without a qualifying neighbor the original material dispatch proceeds. The secondary branch requires the initial blueprint itself to build terrain.

**Evidence**  `WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor, WorkGiver_ConstructDeliverResources.FindNearbyNeeders, WorkGiver_ConstructDeliverResources.IsNewValidNearbyNeeder, WorkGiver_ConstructDeliverResources.ShouldRemoveExistingFloorFirst, WorkGiver_ConstructDeliverResources.RemoveExistingFloorJob`

[Trace in browser](../Web/chains.html#88.06) · [WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor) · [WorkGiver_ConstructDeliverResources.FindNearbyNeeders](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.FindNearbyNeeders) · [WorkGiver_ConstructDeliverResources.IsNewValidNearbyNeeder](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.IsNewValidNearbyNeeder) · [WorkGiver_ConstructDeliverResources.ShouldRemoveExistingFloorFirst](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.ShouldRemoveExistingFloorFirst) · [WorkGiver_ConstructDeliverResources.RemoveExistingFloorJob](../Web/index.html#lookup=WorkGiver_ConstructDeliverResources.RemoveExistingFloorJob)

[[RW 06 - Construction#06.02|Related investigation 06.02 · Test interactions with trees, roofs, loose items and existing walls]]

## 88.07

- [x] **Why does painting a manual Haul designation sometimes fail on an item that could still move to better storage?**

1. A player applies the rectangular Haul designator over a cell that already holds an accepted item in storage.
2. The cell path checks only the first haulable. The thing path requires designateHaulable and no existing Haul mark, then rejects any item in valid storage without comparing its priority against better destinations.
3. An eligible item outside valid storage receives a Haul designation. When a carried item has a mark and a slot filter allows it at the intended drop cell, the cell-placement toil removes the mark before attempting the actual placement.

**Exceptions and recovery**  Existing valid storage can yield Already in storage while automatic storage search still finds a strict priority upgrade. A failed placement can occur after a mark was removed at a filter-accepting cell.

**Evidence**  `Designator_Haul.CanDesignateCell, Designator_Haul.CanDesignateThing, Designator_Haul.DesignateSingleCell, Designator_Haul.DesignateThing, StoreUtility.IsInValidStorage, StoreUtility.TryFindBestBetterStorageFor, Toils_Haul.PlaceHauledThingInCell`

[Trace in browser](../Web/chains.html#88.07) · [Designator_Haul.CanDesignateCell](../Web/index.html#lookup=Designator_Haul.CanDesignateCell) · [Designator_Haul.CanDesignateThing](../Web/index.html#lookup=Designator_Haul.CanDesignateThing) · [Designator_Haul.DesignateSingleCell](../Web/index.html#lookup=Designator_Haul.DesignateSingleCell) · [Designator_Haul.DesignateThing](../Web/index.html#lookup=Designator_Haul.DesignateThing) · [StoreUtility.IsInValidStorage](../Web/index.html#lookup=StoreUtility.IsInValidStorage) · [StoreUtility.TryFindBestBetterStorageFor](../Web/index.html#lookup=StoreUtility.TryFindBestBetterStorageFor) · [Toils_Haul.PlaceHauledThingInCell](../Web/index.html#lookup=Toils_Haul.PlaceHauledThingInCell)

[[RW 04 - Hauling and storage#04.01|Related investigation 04.01 · Observe spontaneous haul selection and delay]]

## 88.08

- [x] **Does a dumping zone just have a different label from a stockpile, or does it start with different item rules?**

1. The player draws a fresh resource stockpile or dumping stockpile.
2. The designator passes its preset into the zone constructor. The resource preset enables eight standard categories and explicitly excludes Biotech wastepacks. The dumping preset enables corpses and chunks and explicitly includes Biotech wastepacks.
3. The zone stores the resulting settings, and concrete item acceptance uses those settings plus the fixed parent rules for ever-storable things. Wastepack eligibility can differ from the moment the two zones are created.

**Exceptions and recovery**  This is preset initialization. Later edits can alter the active filter, and expansion of a pre-existing zone adds cells through Zone_Stockpile.AddCell without reinitializing its settings.

**Evidence**  `Designator_ZoneAddStockpile_Resources..ctor, Designator_ZoneAddStockpile_Dumping..ctor, Designator_ZoneAddStockpile.MakeNewZone, Zone_Stockpile..ctor, StorageSettings.SetFromPreset, ThingFilter.SetFromPreset, Zone_Stockpile.Accepts, Zone_Stockpile.AddCell, Biotech/Defs/ThingDefs_Items/Items_Resource_Manufactured.xml`

[Trace in browser](../Web/chains.html#88.08) · [Designator_ZoneAddStockpile.MakeNewZone](../Web/index.html#lookup=Designator_ZoneAddStockpile.MakeNewZone) · [StorageSettings.SetFromPreset](../Web/index.html#lookup=StorageSettings.SetFromPreset) · [ThingFilter.SetFromPreset](../Web/index.html#lookup=ThingFilter.SetFromPreset) · [Zone_Stockpile.Accepts](../Web/index.html#lookup=Zone_Stockpile.Accepts) · [Zone_Stockpile.AddCell](../Web/index.html#lookup=Zone_Stockpile.AddCell)

[[RW 03 - Zones and permissions#03.07|Related investigation 03.07 · Resolve quality, hit points, freshness, taint and special filters]]

## 88.09

- [x] **Does hiding a stockpile disable hauling or only hide its map overlay?**

1. The player toggles Hide on a stockpile or uses the stockpile tool's right-click bulk visibility commands.
2. The individual command toggles Zone.Hidden and dirties the zone mesh for each cell. The typed bulk command applies the same property to every stockpile on the current map.
3. The visibility flag is saved. Cells, storage settings, acceptance and the always-enabled haul destination remain available to storage jobs.

**Exceptions and recovery**  The global all-zones command also toggles plans. The stockpile-type command affects only the specified zone type.

**Evidence**  `Zone_Stockpile.GetGizmos, Command_Hide_ZoneStockpile.GetHideOptions, Command_Hide..ctor, Command_Hide.ToggleAll, Command_Hide.ToggleZones, Zone.set_Hidden, Zone.ExposeData, Zone_Stockpile.get_HaulDestinationEnabled`

[Trace in browser](../Web/chains.html#88.09) · [Zone_Stockpile.GetGizmos](../Web/index.html#lookup=Zone_Stockpile.GetGizmos) · [Command_Hide_ZoneStockpile.GetHideOptions](../Web/index.html#lookup=Command_Hide_ZoneStockpile.GetHideOptions) · [Command_Hide.ToggleAll](../Web/index.html#lookup=Command_Hide.ToggleAll) · [Command_Hide.ToggleZones](../Web/index.html#lookup=Command_Hide.ToggleZones) · [Zone.set_Hidden](../Web/index.html#lookup=Zone.set_Hidden) · [Zone.ExposeData](../Web/index.html#lookup=Zone.ExposeData) · [Zone_Stockpile.get_HaulDestinationEnabled](../Web/index.html#lookup=Zone_Stockpile.get_HaulDestinationEnabled)

[[RW 03 - Zones and permissions#03.02|Related investigation 03.02 · Compare overlapping zones, home area and allowed areas]]

## 88.10

- [x] **Can a reading policy reject a risky book while the storage tab still offers no equivalent risk slider?**

1. With Anomaly active, the player opens reading policy effects and sets a range for a book's allowed mental-break chance.
2. The reading policy dialog requests the conditional slider. It updates the effect filter's range, which ThingFilter.Allows checks against the actual Book.MentalBreakChancePerHour. Automatic reading requires both the definition filter and effect filter.
3. A book outside the range is excluded from autonomous reading. Ordinary storage-tab filter configuration does not request the separate slider.

**Exceptions and recovery**  A direct Read now menu checks manual readability with CanReadBook and does not use the autonomous policy test. Other manual-job prerequisites can still prevent reading.

**Evidence**  `Dialog_ManageReadingPolicies.DoContentsRect, ThingFilterUI.DoThingFilterConfigWindow, ThingFilterUI.DrawMentalBreakFilterConfig, ThingFilter.Allows, ITab_Storage.FillTab, BookUtility.IsValidBook, BookUtility.CanReadBook, Book.GetFloatMenuOptions`

[Trace in browser](../Web/chains.html#88.10) · [Dialog_ManageReadingPolicies.DoContentsRect](../Web/index.html#lookup=Dialog_ManageReadingPolicies.DoContentsRect) · [ThingFilterUI.DoThingFilterConfigWindow](../Web/index.html#lookup=ThingFilterUI.DoThingFilterConfigWindow) · [ThingFilterUI.DrawMentalBreakFilterConfig](../Web/index.html#lookup=ThingFilterUI.DrawMentalBreakFilterConfig) · [ThingFilter.Allows](../Web/index.html#lookup=ThingFilter.Allows) · [ITab_Storage.FillTab](../Web/index.html#lookup=ITab_Storage.FillTab) · [BookUtility.IsValidBook](../Web/index.html#lookup=BookUtility.IsValidBook) · [BookUtility.CanReadBook](../Web/index.html#lookup=BookUtility.CanReadBook) · [Book.GetFloatMenuOptions](../Web/index.html#lookup=Book.GetFloatMenuOptions)

[[RW 03 - Zones and permissions#03.07|Related investigation 03.07 · Resolve quality, hit points, freshness, taint and special filters]]

