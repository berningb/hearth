# How a colony works

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/index.html)

Trace a decision from the first eligibility check to its outcome. The examples use the installed game’s rules and show where a different pawn, route or setting changes the result.

## One stack, two decisions

Imagine enough fresh rice for one meal. A cook stands at a stove with an active bill. A hauler is free. Change a rule to see what each could do before either starts.

Illustration of eligibility only. The shelf is the sole alternative storage. Both pawns can reach the rice. Existing stockpiles accept it. Assume a non-fixed ingredient, no emergencies and ordinary exclusive claims. An actual job can lose the race to reserve the stack.

## What the player paints

### Stockpiles and growing zones

Each cell has one zone owner. Clicking an existing zone of the tool’s type selects it. With no zone selected, a drag across one matching zone can expand it. Already-owned cells are skipped. New cells join through north, south, east or west neighbors. When nothing else connects, the tool starts another zone. Drawing across two stockpiles does not automatically merge them.

The stockpile tool rejects impassable terrain, protected map edges and objects that disallow zones. Shrinking a zone checks connectivity from its first stored cell. After erasure, the connected group containing the first remaining cell keeps the zone. Disconnected arms lose the designation. Removing the last cell deregisters the zone. The physical goods remain where they are until someone moves them.

### Home and allowed areas

These are separate overlays. Home supplies ordinary cleaning targets and guides firefighting. Fire on a nearby pawn has special handling. A colonist’s allowed area can rule out a work target, item or drop cell. The ordinary check ignores an empty restriction. Drafting and other exceptions can bypass checks. This is a decision about targets, so an area outline alone cannot guarantee the exact walking route.

### Growing and harvesting

The growing zone stores a crop choice and sowing and cutting permissions. A grower checks season, fertility, light or roof requirements, existing plants and obstructions. Disabling sowing can leave a mature crop available for harvest. The harvest scanner checks maturity, yield, permission and reservation. Its no-cut rule distinguishes the selected crop from a different plant.

After a successful harvest, the game creates a stack near the worker. Yield can vary. A later haul moves the stack if appropriate. A cook can find qualifying loose rice even before a hauler arrives.

Designator_ZoneAdd.DesignateMultiCell · Designator_ZoneDelete · Zone.CheckContiguous · ForbidUtility.InAllowedArea · WorkGiver_CleanFilth · WorkGiver_FightFires · WorkGiver_GrowerSow · WorkGiver_GrowerHarvest · JobDriver_PlantWork

### What a shelf changes

A stockpile associates cells with a filter and priority. A shelf supplies its own storage cells. Both expose a group of slots, and the map can look up the group for a cell. A linked shelf can use shared settings. The physical contents come from items on those cells. Editing a filter changes where things belong without moving the things instantly.

- Ordinary stockpile. Starts at Normal with broad categories including food, materials, items, weapons and apparel.

- Dumping stockpile. Uses the same storage machinery with a preset for corpses and chunks, plus wastepacks with Biotech. The general haul scanner skips corpses, which have their own work giver.

- Ordinary shelf. Starts at Preferred with room for three stacks per cell. Fixed restrictions exclude chunks, plants, buildings, large corpses and applicable wastepacks. User filters cannot override those limits.

- Individual items. The filter can check item type, hit-point percentage, quality and special exclusions. A damaged garment can be refused even when the shelf accepts its clothing category.

Zone_Stockpile.Notify_SettingsChanged · SlotGroup.HeldThings · Building_Storage.GetStoreSettings · StorageSettings.AllowedToAccept · ThingFilter.SetFromPreset / Allows · Buildings_Furniture.xml, ShelfBase and StorageShelfBase

## How hauling starts

- Track potential work. A map-level collection reacts to spawning, despawning, permission changes, haul designations and storage changes. It also revisits cells and haul sources incrementally. An ordinary item can qualify automatically. Some objects require a haul designation or existing storage.

- Choose work. When routine work wins the daily decision, the pawn’s work settings order enabled categories from 1 through 4. Zero disables a category. Natural priority breaks category ties. Within a category, work givers have their own ordering. Emergency work has a separate path.

- Check the pawn. A candidate on the map list may be forbidden, unreachable, reserved or burning. Food can have social restrictions. A map-wide candidate list cannot promise that this particular pawn can finish the trip.

- Evaluate the current location. If current storage rejects the stack, treat it as Unstored for ordinary relocation. Valid storage establishes a floor. Ordinary improvement hauling looks strictly above that floor.

Unstored → Low → Normal → Preferred → Important → Critical
Moving the same goods between two Normal stockpiles has no priority benefit. A distant Critical shelf can beat a nearby Preferred shelf. The pawn’s work priority uses a different scale.

### Why the nearest square might stay empty

Storage groups are ordered by priority. Each eligible group checks the filter, then considers cells relative to the item’s held position, falling back to the carrier for an unspawned item. The comparison uses squared horizontal distance. Reachability is checked separately. Route length is not the ranking metric.

The accurate search picks an early stopping index by rounding down 0.5–1.8% of the group size. At or beyond it, an acceptable cell at least as close as the current candidate can stop that group’s scan. A 20-cell group therefore can stop at its first qualifying square. Cell order can be shuffled. Equal-distance candidates can replace a prior choice. There is no guarantee of the globally nearest tile.

A candidate needs free stack capacity or a compatible partial stack. Other blockers include fire, reservations, forbidden cells, obstructing construction and an unreachable trip from pickup to destination. Non-slot containers are searched separately. At equal priority a valid slot destination wins that comparison. Shelves count as slots.

ListerHaulables.ShouldBeHaulable · Pawn_WorkSettings · JobGiver_Work.TryIssueJobPackage · WorkGiver_Haul · HaulAIUtility.HaulToStorageJob · StoreUtility.StoragePriorityAtFor / TryFindBestBetterStorageFor / TryFindBestBetterStoreCellForWorker / IsGoodStoreCell

### Pickup, transport and recovery

A cell haul names a source and a destination. Before walking, the driver reserves the destination and then the source. A standard claim can cover the whole stack even if the pawn will carry less. The reservation manager tracks the claimant, job, target, layer, allowed claimant count and quantity. A count of −1 means the entire available stack. Shared claims require compatible limits and enough quantity.

The hauler walks to the stack, picks up a load, may collect compatible extras, walks to the destination and drops the goods. A person physically interacting with the source can block the pickup. A newly forbidden target, missing source or fire can invalidate the trip. Outstanding job claims are cleared during job cleanup.

If a storage drop leaves a remainder, the placement routine can search again and reserve a different cell. It can then try a temporary spot out of the way. An exceptional final branch destroys the carried remainder and logs a warning if even that fails. This is a code path, with no measured frequency. A safer design for an original game would keep the remainder in hand and flag the blocked delivery.

### Two ways to save a trip

Merge partial stacks. A separate work giver scans within the same slot group or linked storage group. Normally the receiving stack must be at least as large as the source. If 12 units move toward a stack of 70 with a limit of 75, the order asks for 5. Forced merging can relax the relative-size rule.

Haul on the way to another job. An eligible unforced job at least three cells away can be queued behind a short haul. For an original distance of 20 cells, pickup must be within 10 of the pawn and drop-off within 12 of the original goal. The full detour must fit within 34, and the two outside legs together cannot exceed 20. These are geometric screens. Region, permission and reservation checks still apply. The first candidate passing all checks can win.

ReservationManager.CanReserve · JobDriver_HaulToCell.TryMakePreToilReservations / MakeNewToils · Toils_Haul.PlaceHauledThingInCell · WorkGiver_Merge.JobOnThing · Pawn_JobTracker.TryOpportunisticJob. General pickup cap 30 cells or 50% of original distance, whichever is smaller. Drop-off cap 50 cells or 60%. Detour cap 1.7×.

## What a pawn looks for next

A storage priority answers “where should this go?” A job supplies its own answer to “what do I need?” A Critical shelf does not make its contents untouchable or guarantee that workers use them first.

### Construction · a bed needs 45 wood

Subtract delivered materials from each requirement. On targets that track incoming loads, ordinary delivery also accounts for goods already en route. If 20 wood is present and another pawn is bringing 15, only 10 remain to schedule. A different builder can finish later.

The scanner checks availability and can use matching material already carried. Otherwise it searches from the pawn for a reachable qualifying stack. It can gather matching stacks within five cells of the first pickup and look for nearby construction needs within eight cells. The chosen first drop can be the site closest by Manhattan distance to the resource. A construction load can therefore serve several blueprints.

The delivery job records the source, chosen container and original construction target, with extra pickups and deliveries in queues. It reserves targets, walks to a valid build spot, converts a blueprint to a frame when necessary and deposits goods. Finishing requires a supplied frame, clearance, usable work position and qualified worker.

WorkGiver_ConstructDeliverResources.ResourceDeliverJobFor · JobDriver_HaulToContainer · Blueprint_Build.MakeSolidThing · WorkGiver_ConstructFinishFrames · Buildings_Furniture.xml

### Refueling · wood for a generator

Automatic work checks ownership, fuel level, the auto-refuel setting and threshold, cooldown, access and reservations. Standard refueling seeks a nearby reachable item matching the device’s fuel filter. A device requiring a complete refill uses a different search. It gathers matching stacks through reachable regions and needs enough for the full amount before assigning the job.

RefuelWorkGiverUtility.CanRefuel / FindBestFuel / FindAllFuel / RefuelJob

### Eating · why a pawn walks past food

Food searches can compare carried food with map sources and use pack animal supplies or desperate alternatives in specific cases. Diet, food policy, forbidden state, social rules, reservation, danger and reachability all affect the candidates. Scoring starts at 300 minus distance and incorporates preference, mood and freshness. Fresh food with under 30,000 ticks to rot gets a 12-point bonus for immediate eating. In the ordinary carried-versus-map comparison, carried food receives a 32-point deduction. Seating and an adjacent eating surface are considered separately.

JobGiver_GetFood · FoodUtility.TryFindBestFoodSourceFor / BestFoodSourceOnMap / FoodOptimality · JobDriver_Ingest

### Medicine · what the doctor brings

The patient’s care policy can exclude a medicine or all medicines. The healer checks permitted inventory and reachable supplies using the patient’s position for the map search. Potency affects ranking. A carried option wins an equal-potency comparison. The availability check asks whether one unit can be claimed with up to ten claimants. Tending without medicine remains possible in appropriate cases. This differs from a standard exclusive hauling reservation.

HealthAIUtility.FindBestMedicine · WorkGiver_Tend.JobOnThing · TendUtility.DoTend

### Cold storage · two separate losses

Temperature affects spoilage. At or below 0°C the base rot multiplier is zero. At 5°C it is 0.5 and at 10°C or above it is 1. Exposure can separately reduce hit points. Roofing, outdoor temperature exposure, rain, terrain and protective storage surfaces can affect deterioration. Painting a freezer stockpile alone changes neither refrigeration nor exposure.

CompRottable · GenTemperature.RotRateAtTemperature · SteadyEnvironmentEffects.FinalDeteriorationRate

## From recipe to finished meal

### 1. Decide whether more are needed

The worker checks the station, fuel, fire, reservations, bill order, worker restrictions, skill and repeat conditions. A target-count bill can pause at the target and resume at a lower threshold. With a target of 10 and a restart threshold of 5, a paused bill stays paused at 8. This avoids repeatedly waking up a cook after every meal.

Three independent settings often look similar. Count scope says which finished goods satisfy the target. Ingredient radius and filters constrain pickup. Output mode says where to take the product. Counting meals on one shelf does not automatically confine the cook’s rice search to that shelf.

### 2. Find a complete set of inputs

A simple meal requires 0.5 nutrition. The four-meal recipe needs 2.0. For ordinary loose items the stack must be inside the configured radius from the bill giver, pass the recipe and applicable bill filters, be permitted and be reservable. At the exact radius the loose-item distance test fails. Fixed ingredients can bypass the user ingredient filter. Enabled haul sources have a separate contents search.

The region search expands from the work area and can stop when a sufficient set is found. A building’s interaction cell is the usual distance reference when comparing ingredients. Without mixing, each requirement needs a sufficient quantity of one eligible type, possibly from several stacks. With mixing, the selection orders candidates by ascending contribution per unit and then distance, accumulating value. A globally shortest shopping trip is not guaranteed.

### 3. Turn the plan into a job

The bill job carries the workstation target, a queue of specific ingredient stacks and a parallel queue of quantities. It reserves the station and as many queued inputs as possible. A planned quantity is distinct from a successful reservation. The worker collects what fits, brings it to the station, places it at an ingredient spot and physically reserves the staged stack. Remaining pickups can require more trips.

An unavailable stack can invalidate the plan. A failed automatic ingredient search can set a 500–600 tick retry delay. The right-click search has an exception. For recipes with unfinished work, resuming can require the original creator, recipe, acceptable ingredients and an available unfinished item.

### 4. Put away the result

- Drop on floor. Put products near the worker and finish. Later haulers can collect them.

- Best stockpile. Search for a suitable storage cell starting from Unstored.

- Specific stockpile. Search within the selected slot group. If no cell is found at this stage, the product is placed nearby.

For the ordinary storage branch, only the first resulting stack is considered for direct delivery. Extra result stacks and amounts beyond carrying capacity are placed nearby. A successful craft can therefore leave goods on the floor.

### 5. Recount

The general resource counter totals eligible items in storage slot groups, excluding nonfresh and fogged items. It does not ask whether one particular cook can reach them. Some bills use this count plus carried goods. Other counting paths inspect matching things, haul sources, a chosen storage group, equipped items or quality and condition limits. A map total, the bill’s product count and immediately usable ingredients can all differ.

Bill_Production.ShouldDoNow · RecipeWorkerCounter.CountProducts · ResourceCounter.UpdateResourceCounts · WorkGiver_DoBill.StartOrResumeBillJob / TryFindBestIngredientsHelper / TryFindBestBillIngredientsInSet_AllowMix · JobDriver_DoBill.CollectIngredientsToils · Toils_Recipe.FinishRecipeAndStartStoringProduct · Recipes_Meals.xml

## When the colony seems stuck

Why are supplies visible but nobody moves them?Check whether the current tile already accepts them at equal or greater priority. Then check the destination’s fixed filter, partial stack compatibility, spare capacity, fire and reservations. Finally check the hauler’s work settings and permitted area. A destination visible to the map can still be unusable by this pawn.

Why is the cook ignoring a full warehouse?Check whether the bill is active and below its target. Verify skill, usable stove, fuel, interaction cell, recipe filters and radius. Check the actual available stacks and required nutrition. A stack promised to another job can be visible in storage counts. A recent failed ingredient search can also delay another attempt.

Why did the farmer abandon rice on the ground?Harvesting finished when the yield appeared. Hauling follows its own work priorities. Other tasks may win, a cook may claim the stack, or no accepting storage may exist. The field is a source of work without being a stockpile.

Why did a builder pick up wood for a different site?Look for nearby sites needing the same material. One trip can serve several recipients. Compare delivered and en-route quantities before assuming duplicate work. A replacement frame may also have inherited the original blueprint’s task.

Why is a job taking a detour?Distinguish an opportunistic haul inserted ahead of the planned job, an extra pickup during an existing haul, a separate merge job and a construction delivery serving several sites. The ordinary extra-pickup search uses an eight-cell radius and checks compatible partial stacks, remaining capacity and destination validity.

How could these rules be tested in a live colony?
- Use one pawn, one unrestricted stack, one Normal stockpile and one Preferred shelf. Hold work priorities fixed. Change only the shelf to Normal and repeat with the stack already stored.
- Disable hauling and leave one stack of fresh rice in the field. Enable cooking. Move the bill radius just inside and outside the measured distance to the stove. Allow time for the retry delay.
- Enable a second pawn and a second stove. Give both cooks access to a single qualifying stack. Observe which job reserves it first and how cancellation changes availability.
- Fill the output shelf before a recipe finishes. Check the product’s position and whether a later haul takes over. Repeat with Drop on floor.

These are proposed controlled tests. No saved colony was changed.

## Search the installed systems

Search class names, methods and named Core definitions. 

Definition results show direct XML fields before patches, plus inherited work giver class links where marked. All 301 Core job and work giver records link to their assigned classes. For the two pen handlers with constructor-only entries, search WorkGiver_TakeToPen for inherited behavior. Method results list selected direct call references from the assembly. A reference can be conditional. Results omit generated methods from other types, indirect calls and some framework details. Class names alone indicate what can be researched.

### Coverage and evidence

Local static study with Craft Anything 0.7.0 and ILSpy. The class index contains 8,696 top-level class names, including supporting libraries and expansion-related names. The method index covers 57,830 method entries across those 8,696 classes. The Core index covers 6,629 named records and templates in 554 XML files, including 196 job, 105 work giver and 94 recipe entries. These figures measure indexing, not the number of behaviors independently verified.

The detailed walkthrough covers logistics and connected activities. Linked chapters cover travel, fighting, social decisions, commerce, quests and colony systems. The new chapters cover representative incidents, stock generation, injuries and all five expansion families. Some individual scripts, patch combinations and runtime branches remain unverified. See the live tests for observed hauling, meal stacks, conversation, quest generation and event checks. Other chapters describe code and data unless marked as observed.

Placement, schedule and camera guide · Earlier mechanics notes · Texture measurements
