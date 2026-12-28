# Hauling and storage

<!-- chains start -->
**Follow the simulation**

- [[RW 49 - Storage and hauling#49.05|49.05 · What happens when a chosen storage cell changes before the hauler reaches it?]]
- [[RW 49 - Storage and hauling#49.07|49.07 · What happens when a carried stack only partly fits on arrival?]]
- [[RW 49 - Storage and hauling#49.08|49.08 · How does a stack merge free a slot and when can the merge still fail?]]
- [[RW 50 - Inventory and supplies#50.05|50.05 · What remains in an inventory after an Unload Everything order?]]
- [[RW 67 - Outfits and equipment#67.02|67.02 · What happens when an ordered garment clashes with clothes already stored on an outfit stand?]]
- [[RW 77 - Bills and design tools#77.11|77.11 · Which planting orders survive merging or splitting a seed stack?]]
- [[RW 77 - Bills and design tools#77.12|77.12 · Can a full bookcase treat one of its own books differently from a book waiting to be hauled in?]]
- [[RW 83 - Transfer and ownership rules#83.04|83.04 · Can a player-forced haul displace other haulers who already claimed all remaining container space?]]
- [[RW 88 - Storage and bill exceptions#88.03|88.03 · Can a wild animal stop ordinary corpse hauling even when the colony can reach a grave?]]
- [[RW 88 - Storage and bill exceptions#88.04|88.04 · Can a forced haul start from a foreign shelf despite its current storage priority?]]
- [[RW 88 - Storage and bill exceptions#88.07|88.07 · Why does painting a manual Haul designation sometimes fail on an item that could still move to better storage?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - live|Related chapter]] · 10 of 10 resolved

## 04.01

- [x] **Observe spontaneous haul selection and delay**

General hauling is a scanning work giver. It applies haul checks before issuing a storage job. Work eligibility and competing branches govern delay.

**Sources**  
WorkGiver_HaulGeneral / JobGiver_Work.TryIssueJobPackage / HaulAIUtility.HaulToStorageJob

> [!note]- Earlier observation
> All three colonists had hauling enabled at priority 1. The game selected pawn 282 without an order. The destination was claimed at tick 307, 67 ticks after setup.

**Resolved** · Verified

## 04.02

- [x] **Resolve equal-priority destination ties from outside storage**

Same-priority cells can compete when their priority is strictly above the source. The worker compares squared horizontal distance and accepts a tie into the current best result for tested candidates.

Within a group the worker stops at a valid nearest-so-far candidate after a small index threshold. A tested candidate at equal squared distance can replace the previous best. Therefore two equidistant cells in distinct single-cell groups resolve to the later tested valid group, assuming equal priority and no earlier cutoff.

**Sources**  
StoreUtility.TryFindBestBetterStoreCellFor / TryFindBestBetterStoreCellForWorker  
StoreUtility.TryFindBestBetterStoreCellFor, TryFindBestBetterStoreCellForWorker

> [!note]- Earlier observation
> Equal priority, unequal distance. The closer cell won 100 of 100 repeated queries on the same layout. Equal distance remains separate.

**Resolved** · Traced

## 04.03

- [x] **Compare reachability, walking cost and distance**

Reachability is a yes/no storage check. The preference metric for candidate cells is geometric squared distance, so a cell across a long detour can still win.

The distance origin is the stack's held position if it or its parent is spawned. The carrier's held position is the fallback. A reachable nearby stack destination can rank ahead of an easier walk to a farther cell because the comparison uses squared geometric distance.

**Sources**  
StoreUtility.TryFindBestBetterStoreCellForWorker / IsGoodStoreCell  
StoreUtility.TryFindBestBetterStoreCellForWorker, IsGoodStoreCell

**Resolved** · Traced

## 04.04

- [x] **Test shelves, ground stacks and containers**

Slot-group candidates are compared separately from non-slot-group destinations. A non-slot destination supersedes a valid slot destination only at strictly higher priority in the combined search.

A shelf or ground stockpile enters the slot calculation through its slot group. A haul-accepting container enters the non-slot search. A container tying the valid slot priority loses this final comparison even if geographically nearer.

**Sources**  
StoreUtility.TryFindBestBetterStorageFor / TryFindBestBetterNonSlotGroupStorageFor  
StoreUtility.TryFindBestBetterStorageFor

**Resolved** · Traced

## 04.05

- [x] **Combine pickups across stacks**

A haul configured for duplicates can search within eight cells for a reachable matching source when the carried stack has room and the job still requests more.

Regular HaulToCell storage creation sets haulOpportunisticDuplicates true. Haul-aside creation clears it. The duplicate validator excludes full source stacks, nonstackable metadata, the destination cell itself and any unreservable match. A half-full compatible stack within eight cells can qualify where a full stack one cell away fails.

**Sources**  
JobDriver_HaulToCell.MakeNewToils / Toils_Haul.CheckForGetOpportunityDuplicate  
HaulAIUtility.HaulToCellStorageJob, HaulAsideJobFor, Toils_Haul.CheckForGetOpportunityDuplicate

**Resolved** · Traced

## 04.06

- [x] **Trace overcapacity and partial drop-offs**

Job creation uses carrying capacity and storage layout. Incomplete placement can retain remainder, retarget to storage and repeat the carry-to-cell step.

General hauling requests fitInStoreCell false. At an occupied compatible destination it starts with the def stack limit, then caps the job count to available space in the linked or local group. StartCarryThing separately caps pickup by current stack space and source count. If only ten fit at the initially targeted cell, leftover cargo can take the carry-to-cell loop instead of requiring a separate job.

**Sources**  
HaulAIUtility.HaulToCellStorageJob / Toils_Haul.PlaceHauledThingInCell  
HaulAIUtility.HaulToStorageJob, HaulToCellStorageJob, Toils_Haul.StartCarryThing, PlaceHauledThingInCell

**Resolved** · Traced

## 04.07

- [x] **Fill destination during travel**

The carry step checks storage validity. A failed or partial drop separately allows a new search starting at Unstored. The driver can set a new target and jump back, or switch to hauling aside with opportunistic pickup disabled. The final cell alone cannot identify which path ran.

**Sources**  
Toils_Haul.CarryHauledThingToCell, Toils_Haul.PlaceHauledThingInCell

> [!note]- Earlier observation
> Filling the destination after pickup resulted in ten rice at the alternate cell and both cells unclaimed.

**Resolved** · Verified

## 04.08

- [x] **Change priority while carrying**

The job keeps its target cell. The carry check tests whether the destination accepts the stack. It does not rerank otherwise valid cells after a priority edit. Excluding the item changes the validity test itself.

**Sources**  
JobDriver_HaulToCell.MakeNewToils, Toils_Haul.CarryHauledThingToCell

> [!note]- Earlier observation
> Lowered Critical to Low after pickup at tick 553. The same ten rice reached the original cell by tick 953 despite an available Preferred cell.

**Resolved** · Verified

## 04.09

- [x] **Trace merging, deterioration, ownership and metadata**

Carried objects and split stacks preserve data through component hooks. Food contamination fractions merge by quantity, and splitting copies the fraction. The previous live probe observed 25 percent.

Splitting, absorbing and deterioration are distinct operations. The food-poisoning component copies its fraction on split but blends quantity on absorption. Container and stack operations cannot be assumed to enforce every per-component quality or ownership rule uniformly. A base stack match requires the same item def and stuff, no destroyed inputs and no relic. Components can veto the match, and quality requires equal grades. Absorbing weights hit points by quantity and rounds up. Environmental deterioration adds 0.5 for unroofed and 0.5 for outdoor temperature, plus terrain offset. Rain scales the unroofed factor up to fivefold and a protecting edifice multiplies it by zero in the Core stat part. This is a distinct process from rot.

**Sources**  
Thing.SplitOff / CompFoodPoisonable.PreAbsorbStack / PostSplitOff / live.html  
Thing.SplitOff, CompFoodPoisonable.PostSplitOff, PreAbsorbStack, Thing.CanStackWith, TryAbsorbStack, ThingWithComps.CanStackWith, CompQuality.AllowStackWith, StatPart_EnvironmentalEffects.TransformValue, Stats_Basics_General.xml

**Resolved** · Traced

## 04.10

- [x] **Measure hauling across temporary maps and transports**

The work giver and destination search use the carrier's current map. World transfer and map transition have separate logic outside this job.

A storage-haul job resolves the destination through pawn.Map. Current storage and priorities on a different map never enter that search. Caravan cargo assignment has a distinct forming workflow and cannot be predicted from local destination priorities. Ordinary storage jobs consult the carrier’s map only. Caravan departure instead creates a world object with designated pawns, calls ExitMap with join/create disabled for each, and passes members to the world pawn tracker. Pawns retain their inventory owners. A loading transporter tracks the remaining transferables and receives cargo into its own ThingOwner. A valid stockpile elsewhere is never a local storage job destination.

**Sources**  
HaulAIUtility.HaulToStorageJob / Map.haulDestinationManager  
HaulAIUtility.HaulToStorageJob, CaravanFormingUtility.StartFormingCaravan, HaulAIUtility.HaulToStorageJob, CaravanExitMapUtility.ExitMapAndCreateCaravan, CaravanMaker.MakeCaravan, CompTransporter.innerContainer, JobDriver_HaulToContainer

**Resolved** · Traced

