# Haul orders and gestation

[[RimWorld class review]] · [[RimWorld simulation chains]] · [[RimWorld code coverage]]

## 97.01

### Why can one haul command queue several different items?

The float menu inspects items directly held by a haul source. One potentially haulable item with better storage unlocks a single option. Clicking scans the current contents again and tries to construct a forced storage job per item.

**Result**  
Each successful job is marked player-forced. The first submission uses normal ordering and subsequent submissions request queuing.

**Limits and recovery**  
Null jobs are skipped. The first-job flag changes before acceptance is known, so the queue flag does not prove that the first order succeeded.

**Evidence**  
HaulSourceUtility.GetFloatMenuOptions, StoreUtility.TryFindBestBetterStorageFor, HaulAIUtility.HaulToStorageJob, Pawn_JobTracker.TryTakeOrderedJob

[HaulSourceUtility](../Web/review.html#RimWorld.HaulSourceUtility) · [Trace](../Web/chains.html#97.01)

## 97.02

### What happens when a forced portal loader already carries something else?

A HaulToPortal order starts with a specified stack or asks the portal utility for a load. The driver tries as many queue A and B reservations as possible and reports success. At startup it tries to drop a different carried thing nearby for a forced job.

**Result**  
It sets A, count and initialCount, attempts the item reservation and uses the inherited container sequence with a 90-tick deposit wait. initialCount is serialized.

**Limits and recovery**  
Neither the drop nor the startup reservation return value gates those assignments. The inherited driver checks for canceled portal loading before deposit.

**Evidence**  
JobDriver_HaulToPortal.TryMakePreToilReservations, JobDriver_HaulToPortal.Notify_Starting, JobDriver_HaulToPortal.ExposeData, JobDriver_HaulToContainer.MakeNewToils, Toils_Haul.DepositHauledThingInContainer

[JobDriver_HaulToPortal](../Web/review.html#RimWorld.JobDriver_HaulToPortal) · [Trace](../Web/chains.html#97.02)

## 97.03

### Why can a corpse obsession end at a dining table?

The driver reserves the grave when present, otherwise the corpse. A grave adds an interaction-cell wait and opening step before reserving the corpse. After pickup an 80% branch tries a random reachable, reservable, item-free cell on a colonist table.

**Result**  
It reserves C, carries the corpse there, places it outside storage mode, forbids the remaining corpse reference and notifies an active corpse obsession.

**Limits and recovery**  
A skipped or unsuccessful table search tries a spot within five cells of an outside point, then within ten of the pawn. Losing contact while opening can fail the job.

**Evidence**  
JobDriver_HaulCorpseToPublicPlace.TryMakePreToilReservations, JobDriver_HaulCorpseToPublicPlace.MakeNewToils, JobDriver_HaulCorpseToPublicPlace.FindCellToDropCorpseToil, JobDriver_HaulCorpseToPublicPlace.TryFindTableCell, JobDriver_HaulCorpseToPublicPlace.ForbidAndNotifyMentalStateToil

[JobDriver_HaulCorpseToPublicPlace](../Web/review.html#RimWorld.JobDriver_HaulCorpseToPublicPlace) · [Trace](../Web/chains.html#97.03)

## 97.04

### When does a gestated mech acquire its overseer?

The powered gestator advances an active bill when the bound pawn’s state allows it. At forming completion the production bill takes the first pawn kind whose race matches the product definition, requests a newborn in the bound pawn’s faction and adds the direct overseer relation.

**Result**  
The machine announces completion, destroys the old contents, attempts to contain the pawn and produces waste using the integer WastepacksPerRecharge stat.

**Limits and recovery**  
The kind lookup assumes a match. EjectContents explicitly removes and destroys contained pawns before invoking base ejection.

**Evidence**  
Building_MechGestator.Tick, Building_MechGestator.Notify_FormingCompleted, Bill_ProductionMech.CreateProducts, Building_MechGestator.EjectContents

[Bill_ProductionMech](../Web/review.html#RimWorld.Bill_ProductionMech) · [Trace](../Web/chains.html#97.04)

## 97.05

### When does a dryad tree actually change mode?

The Ideology scanner considers dryad spawners for the connected pawn when current and desired modes differ. It creates ChangeTreeMode and copies the forced flag. The driver makes no pre-toil claim. It approaches to touch range and waits 120 ticks with progress.

**Result**  
FinalizeMode copies the then-current desired mode. A connected pair gets a mote at its midpoint. The job includes the caste sound and waits another 60 ticks.

**Limits and recovery**  
The driver fails on a missing or despawned target. The desired mode is read at finalization, so the assignment need not reflect the value at selection.

**Evidence**  
WorkGiver_ChangeTreeMode.PotentialWorkThingsGlobal, WorkGiver_ChangeTreeMode.HasJobOnThing, WorkGiver_ChangeTreeMode.JobOnThing, JobDriver_ChangeTreeMode.TryMakePreToilReservations, JobDriver_ChangeTreeMode.MakeNewToils, CompTreeConnection.FinalizeMode

[WorkGiver_ChangeTreeMode](../Web/review.html#RimWorld.WorkGiver_ChangeTreeMode) · [JobDriver_ChangeTreeMode](../Web/review.html#RimWorld.JobDriver_ChangeTreeMode) · [Trace](../Web/chains.html#97.05)

## 97.06

### How does a forced interaction collect ingredients from multiple stacks?

An interaction order requests an optional material and count. The utility exits when its ingredient search finds nothing. It places the first stack in B, queues the rest, sets count and marks the job player-forced. The driver attempts queue reservations opportunistically, then requires the primary B reservation and the interactable A reservation.

**Result**  
The pickup loop subtracts collected quantities and can fetch more stacks. The actor travels to the spawned parent or object. A positive activation stat divides the duration and saved progress reduces the remaining wait.

**Limits and recovery**  
Loss of access or an invalid interaction can fail the job. The wait finish callback signals interaction end. If the required item is missing at use, the final callback logs and exits. Otherwise it destroys the carried material before invoking the interaction.

**Evidence**  
InteractionUtility.OrderInteraction, HaulAIUtility.FindFixedIngredientCount, JobDriver_InteractThing.TryMakePreToilReservations, JobDriver_InteractThing.MakeNewToils, JobDriver_InteractThing.WaitForActivate

[InteractionUtility](../Web/review.html#RimWorld.InteractionUtility) · [JobDriver_InteractThing](../Web/review.html#RimWorld.JobDriver_InteractThing) · [Trace](../Web/chains.html#97.06)

## 97.07

### Can an explicit interaction component resolve to a different slot?

The component overload rejects anything outside CompInteractable and records the requested component’s index in the parent’s complete component list. The driver handles minus one by asking for the first interactable. Other values index a list filtered to interactable components. GetComps preserves relative order while skipping other types.

**Result**  
A non-interactable earlier in the full list can shift the index to a different component or beyond the filtered list. This is a possible mismatch in code. No stock placement or live occurrence is assumed.

**Limits and recovery**  
A target without a component container returns null in the indexed path. The job initializes this field to minus one, while its serializer supplies zero as the default for an absent field.

**Evidence**  
InteractionUtility.OrderInteraction, JobDriver_InteractThing.get_Interactable, ThingWithComps.GetComps, Job.ExposeData

[InteractionUtility](../Web/review.html#RimWorld.InteractionUtility) · [JobDriver_InteractThing](../Web/review.html#RimWorld.JobDriver_InteractThing) · [Trace](../Web/chains.html#97.07)

## 97.08

### What does the blasting charge’s Detonate command start?

The building creates a command linked to its explosive component and disables it if the wick is already lit. The callback requests StartWick. A positive radius and an unlit wick allow the component to record the instigator, sample the configured wick range, start sound, notify nearby pawns and refresh overlays.

**Result**  
The default range before XML changes is 140 to 150 ticks. Each active tick maintains sound, checks configured messages against the current count, decrements the count and requests detonation at zero or below.

**Limits and recovery**  
A zero or negative radius prevents starting. StopWick clears the active flag and instigator, updates overlays and ends the sound. A separate countdown can start the wick from CompTick.

**Evidence**  
Building_BlastingCharge.GetGizmos, Building_BlastingCharge.Command_Detonate, CompProperties_Explosive constructor, CompExplosive.StartWick, CompExplosive.CompTick, CompExplosive.StopWick

[Building_BlastingCharge](../Web/review.html#RimWorld.Building_BlastingCharge) · [CompProperties_Explosive](../Web/review.html#RimWorld.CompProperties_Explosive) · [CompExplosive](../Web/review.html#RimWorld.CompExplosive) · [Trace](../Web/chains.html#97.08)

## 97.09

### What happens when fresh wort is added to a partly fermented barrel?

The fill work giver looks for an unfermented barrel with room for wort. It rejects burning or deconstruction-marked barrels and temperatures below the configured minimum plus 2 degrees or above the maximum minus 2 degrees. The driver reserves the barrel and wort, requests the barrel's remaining space, approaches with the wort and waits 200 ticks. Losing access to the barrel cancels the wait. If the barrel fills, the job ends before depositing more.

**Result**  
Adding wort resets accumulated temperature ruin and consumes a stack portion up to the 25-unit cap. Progress becomes the amount-weighted mean of the old progress and zero for the fresh wort.

**Limits and recovery**  
Fermentation takes 360,000 ticks at its ideal speed starting from zero. At temperatures below 7 degrees Celsius it slows, and if the temperature component reaches complete ruin its signal clears both the barrel's count and progress.

**Evidence**  
WorkGiver_FillFermentingBarrel.HasJobOnThing, WorkGiver_FillFermentingBarrel.FindWort, JobDriver_FillFermentingBarrel.MakeNewToils, Building_FermentingBarrel.AddWort, Building_FermentingBarrel.TickRare, CompTemperatureRuinable.CompTick, Building_FermentingBarrel.ReceiveCompSignal

[WorkGiver_FillFermentingBarrel](../Web/review.html#RimWorld.WorkGiver_FillFermentingBarrel) · [JobDriver_FillFermentingBarrel](../Web/review.html#RimWorld.JobDriver_FillFermentingBarrel) · [Building_FermentingBarrel](../Web/review.html#RimWorld.Building_FermentingBarrel) · [CompTemperatureRuinable](../Web/review.html#RimWorld.CompTemperatureRuinable) · [Trace](../Web/chains.html#97.09)

## 97.10

### Can a pawn empty the fermenting barrel when no better beer storage exists?

The extraction scanner accepts a completed fermenting barrel if it is reservable and not burning. The job waits 200 ticks at touch range and fails during the wait if the barrel becomes inaccessible, disappears, becomes forbidden or is no longer fermented.

**Result**  
The extractor produces a beer stack equal to the stored wort count, empties the barrel and attempts to place the beer near the pawn. Only then does it look for a better storage cell.

**Limits and recovery**  
If storage search fails, the job ends Incompletable after barrel extraction and the local placement attempt. If a cell is found, later toils reserve the beer and cell and carry the placed stack to storage.

**Evidence**  
WorkGiver_TakeBeerOutOfFermentingBarrel.HasJobOnThing, JobDriver_TakeBeerOutOfFermentingBarrel.MakeNewToils, Building_FermentingBarrel.TakeOutBeer, StoreUtility.TryFindBestBetterStoreCellFor

[Building_FermentingBarrel](../Web/review.html#RimWorld.Building_FermentingBarrel) · [WorkGiver_TakeBeerOutOfFermentingBarrel](../Web/review.html#RimWorld.WorkGiver_TakeBeerOutOfFermentingBarrel) · [JobDriver_TakeBeerOutOfFermentingBarrel](../Web/review.html#RimWorld.JobDriver_TakeBeerOutOfFermentingBarrel) · [Trace](../Web/chains.html#97.10)

## 97.11

### Can a single roof job finish more than its reserved cell?

The roof scanner checks designation, ceiling reservation, reachable touch position and support at the root. A qualifying blocker can produce a blocker-clearing job instead. An unreachable cell can use its reachable edifice as the place to work. The roof driver reserves the root on the ceiling layer and spends 65 work units at 1.7 times Construction Speed. The job fails if the root loses its build-roof designation or support, or gains a roof before the build toil completes.

**Result**  
The completed effect tests the root and eight adjacent cells. Each in-bounds designated unroofed cell in range of a roof holder that has no roof-blocking thing receives constructed roof and a temporary roof mote.

**Limits and recovery**  
The effect can skip individual neighbors while finishing the root. A qualifying mortar with the dormant wake-up component inside a newly roofed cell is activated.

**Evidence**  
WorkGiver_BuildRoof.HasJobOnCell, WorkGiver_BuildRoof.JobOnCell, JobDriver_AffectRoof.TryMakePreToilReservations, JobDriver_AffectRoof.MakeNewToils, JobDriver_BuildRoof.MakeNewToils, JobDriver_BuildRoof.DoWorkFailOn, JobDriver_BuildRoof.DoEffect

[JobDriver_AffectRoof](../Web/review.html#RimWorld.JobDriver_AffectRoof) · [WorkGiver_BuildRoof](../Web/review.html#RimWorld.WorkGiver_BuildRoof) · [JobDriver_BuildRoof](../Web/review.html#RimWorld.JobDriver_BuildRoof) · [Trace](../Web/chains.html#97.11)

## 97.12

### What happens to the zero-growth plant if a sow job is interrupted?

The sow work giver requires a wanted plant, suitable growth season and a qualifying reservable cell. It may return a cut or haul-aside job if a removable blocker needs clearing first. The sow driver rechecks plantability, adjacent obstruction and duplicate plants on approach. Once there, it spawns and reserves the plant at zero growth and marks it sown.

**Result**  
The recurring toil accumulates Plant Work Speed times elapsed ticks and awards Plants experience. Completing the required work sets growth to 0.0001, dirties the plant mesh and records the completed sow.

**Limits and recovery**  
A finish action destroys the spawned plant while it still has incomplete sow work. If the pawn loses touch or the plant is despawned, null or forbidden, the progress toil can fail before completion.

**Evidence**  
WorkGiver_GrowerSow.ExtraRequirements, WorkGiver_GrowerSow.JobOnCell, JobDriver_PlantSow.TryMakePreToilReservations, JobDriver_PlantSow.MakeNewToils

[JobDriver_PlantSow](../Web/review.html#RimWorld.JobDriver_PlantSow) · [Trace](../Web/chains.html#97.12)

## 97.13

### Can a completed milking job produce no milk while still emptying the animal's resource meter?

The animal work giver scans faction animals. It requires a full active milk component and excludes downed, roped, unavailable or unreservable animals. The milk component checks life stage and any female-only restriction, and excludes shamblers when Anomaly is active. At touch range the driver puts the animal into a temporary maintain-posture wait and adds Animal Gather Speed times elapsed ticks toward 400 work. An inactive or no longer full comp ends the toil as Incompletable.

**Result**  
When the work reaches 400, the driver calls Gathered. Animal Gather Yield is used as the success probability. A successful roll creates near-pawn stacks of the configured milk definition, with amount rounded randomly from resource amount times fullness.

**Limits and recovery**  
A failed roll displays Product Wasted and creates no milk, but Gathered resets fullness to zero in either case. Job cleanup interrupts the animal's temporary maintain-posture wait if it is still current.

**Evidence**  
WorkGiver_GatherAnimalBodyResources.HasJobOnThing, WorkGiver_Milk.GetComp, CompMilkable.get_Active, JobDriver_Milk.get_WorkTotal, JobDriver_GatherAnimalBodyResources.MakeNewToils, CompHasGatherableBodyResource.Gathered

[WorkGiver_GatherAnimalBodyResources](../Web/review.html#RimWorld.WorkGiver_GatherAnimalBodyResources) · [CompMilkable](../Web/review.html#RimWorld.CompMilkable) · [JobDriver_Milk](../Web/review.html#RimWorld.JobDriver_Milk) · [JobDriver_GatherAnimalBodyResources](../Web/review.html#RimWorld.JobDriver_GatherAnimalBodyResources) · [Trace](../Web/chains.html#97.13)

## 97.14

### Does the pawn who lands the final pick hit determine the whole deposit yield?

A player-controlled mining job needs a Mine or Mine Vein designation unless its job explicitly ignores designations. The miner reserves the target and works at touch range. Pick hits use 80 base damage for natural rock or 40 for other targets. On a wasteable-yield deposit, pawn-inflicted Mining damage contributes the fraction of maximum hit points removed times that miner's Mining Yield, and the special final-hit path explicitly adds the remaining hit points.

**Result**  
DestroyMined uses the accumulated fraction for wasteable yield, randomly rounds the resulting stack size and floors an eligible drop at one. The definition's drop chance can still prevent a drop. The destroyed deposit also increments Cells Mined.

**Limits and recovery**  
The accumulated fraction is saved and can include different miners' contributions. If a Mine Vein designation was present, the final-hit path asks adjacent cells to flood-fill fresh visible same-def vein designations after the deposit is destroyed.

**Evidence**  
JobDriver_Mine.TryMakePreToilReservations, JobDriver_Mine.MakeNewToils, JobDriver_Mine.DoDamage, Mineable.PreApplyDamage, Mineable.Notify_TookMiningDamage, Mineable.DestroyMined, Mineable.TrySpawnYield, Mineable.ExposeData, Designator_MineVein.FloodFillDesignations

[Mineable](../Web/review.html#RimWorld.Mineable) · [Designator_MineVein](../Web/review.html#RimWorld.Designator_MineVein) · [Trace](../Web/chains.html#97.14)

## 97.15

### Can a trader’s preference make the quoted sale price exceed the purchase price?

A tradeable initializes prices unless its cached purchase price is already positive. Currency uses base market value in both directions. Other goods query buy and sell preferences separately. The five defined tiers multiply by 0.4, 0.7, 1, 2 or 5. The trade utility calculates the two quotes using their other respective factors.

**Result**  
The initializer caps the sale quote at the purchase quote. GetPriceFor selects the cached side requested. A settlement gift sent by pod also uses the sale preference when valuing non-silver goods.

**Limits and recovery**  
For gifts without a trader kind the preference multiplier defaults to one. Silver takes its market value directly. These gift paths feed goodwill calculation separately from the tradeable’s price cap.

**Evidence**  
PriceTypeUtlity.PriceMultiplier, Tradeable.InitPriceDataIfNeeded, Tradeable.GetPriceFor, TradeUtility.GetPricePlayerBuy, TradeUtility.GetPricePlayerSell, FactionGiftUtility.GetGoodwillChange

[PriceTypeUtlity](../Web/review.html#RimWorld.PriceTypeUtlity) · [Trace](../Web/chains.html#97.15)

