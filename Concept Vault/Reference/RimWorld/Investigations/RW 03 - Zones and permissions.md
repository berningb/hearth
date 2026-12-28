# Zones and permissions

<!-- chains start -->
**Follow the simulation**

- [[RW 49 - Storage and hauling#49.03|49.03 · What happens to shared settings when linking or unlinking shelves?]]
- [[RW 49 - Storage and hauling#49.04|49.04 · How does a storage priority edit reach the hauling and merging lists?]]
- [[RW 63 - Schedule and policy controls#63.03|63.03 · When does dragging a new allowed-area assignment immediately stop a pawn's job?]]
- [[RW 63 - Schedule and policy controls#63.04|63.04 · What does copying, inverting or deleting an allowed area do to pawn assignments?]]
- [[RW 77 - Bills and design tools#77.04|77.04 · What does a category checkbox change when the thing-filter tree is searched or collapsed?]]
- [[RW 77 - Bills and design tools#77.05|77.05 · What does toggling an Undiscovered Item row do without revealing its name?]]
- [[RW 88 - Storage and bill exceptions#88.01|88.01 · Who actually rejects a forbidden source in ordinary autonomous hauling?]]
- [[RW 88 - Storage and bill exceptions#88.02|88.02 · Why can a compatible food stack in a prison fail both an ordinary haul and a bonus pickup?]]
- [[RW 88 - Storage and bill exceptions#88.08|88.08 · Does a dumping zone just have a different label from a stockpile, or does it start with different item rules?]]
- [[RW 88 - Storage and bill exceptions#88.09|88.09 · Does hiding a stockpile disable hauling or only hide its map overlay?]]
- [[RW 88 - Storage and bill exceptions#88.10|88.10 · Can a reading policy reject a risky book while the storage tab still offers no equivalent risk slider?]]
- [[RW 93 - Designations and item indexing#93.02|93.02 · Why can creating a thing order remove its forbidden flag while loading that order keeps the saved flag?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - index|Related chapter]] · 8 of 8 resolved

## 03.01

- [x] **Trace drag, erase, merge, split and deletion**

Dragging onto a compatible selected zone extends cardinally from it. Occupied zone cells are excluded from reassignment. During addition, remaining disconnected groups can start separate zones. Erasing cells follows a different rule. Erasing the final cell deregisters the zone.

The erase designator records touched zones and checks each once after successful designation. CheckContiguous flood-fills from cells[0] and removes every remaining zone cell outside that component. Erasing a bridge can delete the disconnected arm from the zone rather than create a new zone there.

**Sources**  
Designator_ZoneAdd.DesignateMultiCell / Designator_ZoneDelete.DesignateSingleCell / Zone.RemoveCell  
Designator_ZoneDelete.FinalizeDesignationSucceeded, Zone.CheckContiguous, RemoveCell

**Resolved** · Traced

## 03.02

- [x] **Compare overlapping zones, home area and allowed areas**

The zone manager maps each cell to one zone. Pawn restrictions refer to a separate area object. Adding zone cells can notify automatic home-area expansion.

Area tests read effective pawn restriction membership separately from the zone grid. A missing or zero-cell allowed area imposes no restriction. Zone deletion clears the zone-grid cell while leaving the pawn-area mechanism separate.

**Sources**  
ZoneManager.ZoneAt / Zone.AddCell / ForbidUtility.InAllowedArea  
ForbidUtility.InAllowedArea, Zone.RemoveCell, ZoneManager.ZoneAt

**Resolved** · Traced

## 03.03

- [x] **Test restricted sources, routes and destinations independently**

Source and target can be filtered by IsForbidden independently. An allowed area can also be supplied to the path grid separately from the source and destination checks.

JobGiver_Work checks the source before calling the haul work giver. The fast haul predicate alone does not test IsForbidden. The storage search separately rejects forbidden destinations. A normal undrafted pawn with a nonempty applicable allowed area instead pays +600 per outside-area route cell. The route can cross that area boundary if needed. Drafting or an inapplicable or empty restriction omits the allowed-area grid.

**Sources**  
ForbidUtility.IsForbidden / PathFinder.MapGridRequest / StoreUtility.IsGoodStoreCell  
JobGiver_Work.TryIssueJobPackage, HaulAIUtility.PawnCanAutomaticallyHaul, JobGiver_Work.TryIssueJobPackage, HaulAIUtility.PawnCanAutomaticallyHaul, HaulAIUtility.PawnCanAutomaticallyHaulFast_NewTemp, StoreUtility.IsGoodStoreCell, PathUtility.GetAllowedArea, PathGridJob.CostForCell

**Resolved** · Traced

## 03.04

- [x] **Toggle forbidden items and doors**

The item path reads the player's forbiddable component and can inherit forbidden status from its location. Door traversal has its own IsForbiddenToPass check, which bypasses the ordinary drafted exemption.

Changing a forbidden item or door updates distinct checks. The standard haul driver consults the source flag before pickup. A drafted pawn ignores the general forbid check, but IsForbiddenToPass uses bypassDraftedCheck set to true, so door restrictions can still apply. Changing an item after pickup therefore differs from changing the next door in the walking route.

**Sources**  
ForbidUtility.IsForbidden / IsForbiddenToPass  
ForbidUtility.IsForbidden, IsForbiddenToPass, JobDriver_HaulToCell.MakeNewToils, Pawn_PathFollower.PatherTick

**Resolved** · Traced

## 03.05

- [x] **Compare drafted, forced, animal and emergency exceptions**

The generic pawn forbidden gate exempts drafted pawns, mental states, rebelling slaves, and colony mechs requiring a mechanitor. Following a master has a cell-target exemption.

Following a master exempts a cell target without exempting an item target. Mental state, rebellion and mechanitor-required colony mech exemptions are checked without the cell-only qualifier. A player's forced reservation override is separate from these forbid rules.

**Sources**  
ForbidUtility.CaresAboutForbidden  
ForbidUtility.CaresAboutForbidden, ReservationManager.Reserve

**Resolved** · Traced

## 03.06

- [x] **Test linked shelves and copied filters**

Haul job sizing can use the linked storage group in place of the individual slot group. Copying storage settings copies filter allowances.

A newly linked group copies its first member's settings. The group then owns the active settings and its first member supplies parent limits. The effective filter can reject an item allowed in the copied settings if the parent rejects it.

**Sources**  
HaulAIUtility.HaulToCellStorageJob / StorageSettings.CopyFrom  
StorageGroup.InitFrom, GetParentStoreSettings, StorageSettings.AllowedToAccept

**Resolved** · Traced

## 03.07

- [x] **Resolve quality, hit points, freshness, taint and special filters**

Concrete Thing filters evaluate the item's category/def and applicable quality, condition and special filters. Storage acceptance also combines active and parent filters.

An item must pass def membership, applicable condition and quality ranges, and the disallowed special worker checks. Any disallowed matching worker under the item's category vetoes it. The installed 47 special declarations cover corpses and ownership, freshness, food ingredients and dietary categories, unfinished goods, apparel and weapon smeltability, burnability and biocoding, corpse-worn and age-specific clothing, gender, and book subjects. Colony, slave, friendly mech, enemy mech and unnatural corpse options are independent switches. With Anomaly, the reading policy can separately filter by mental-break chance per hour. The stockpile tab omits that slider. See 88.10. With Anomaly, the reading policy can separately filter by mental-break chance per hour. The stockpile tab omits that slider. See 88.10.

**Sources**  
ThingFilter.Allows / StorageSettings.AllowedToAccept  
ThingFilter.Allows, StorageSettings.AllowedToAccept, SpecialThingFilters.xml in Core, Ideology, Biotech and Anomaly

> [!note]- Earlier observation
> With an allowed hit-point range of 50–100%, the rice passed at 60/60 and failed at 1/60.

**Resolved** · Traced

## 03.08

- [x] **Measure when edits invalidate jobs**

A priority edit notifies the haul-destination manager. A filter edit invokes the owner settings callback. The haul driver's approach checks its destination is still valid for storage.

The approach and carry toils independently fail when their target fails IsValidStorageFor. Direct placement has its own incomplete-drop branch. Lowering priority without changing acceptance or available space does not fail those validity checks. The driver evaluates end and failure conditions before handling completion of the current active toil. A newly invalid destination can therefore be caught on the next applicable driver check. An edit is not an immediate universal cancellation event. At placement, partial transfer uses the separate retry branch.

**Sources**  
StorageSettings.Priority / TryNotifyChanged / JobDriver_HaulToCell.MakeNewToils  
JobDriver_HaulToCell.MakeNewToils, Toils_Haul.CarryHauledThingToCell, StoreUtility.IsValidStorageFor, JobDriver.DriverTick, JobDriver.DriverTickInterval, JobDriver.CheckCurrentToilEndOrFail

> [!note]- Earlier observation
> Removing rice from the filter after pickup led to the other stockpile. Lowering priority alone left the original drop intact.

**Resolved** · Traced

