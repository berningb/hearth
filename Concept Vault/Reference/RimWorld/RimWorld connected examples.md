# Connected simulation examples

[[RimWorld field guide]] · [[RimWorld simulation chains]] · [Search all chains](Web/chains.html)

These are conditional walkthroughs of the installed code. Follow the numbered links for detailed branches and source methods. They do not report an observed playthrough.

## One shelf, two haulers, one remaining cell

1. Set the shelf filter on the blueprint. The frame inherits the effective settings. Construction consumes the materials and the building joins the specified group. [[RW 49 - Storage and hauling#49.01|49.01]]

2. Raise its priority. The map reorders its lists and retests affected items. Priority alone does not replace the destination in an existing job. [[RW 49 - Storage and hauling#49.04|49.04]]

3. Two workers may have considered the cell. The first ordinary reservation blocks the other respected claimant even when they carry different items. [[RW 49 - Storage and hauling#49.06|49.06]]

4. If the second worker only discovers failure when starting queued work, the tracker discards the stale order. A failure during fresh startup takes a different path. [[RW 52 - Orders and recovery#52.02|52.02]]

5. Now change the filter while the winner walks. A rejected item can invalidate the job before placement. A priority change that preserves acceptance may leave the job intact. [[RW 49 - Storage and hauling#49.05|49.05]]

6. If placement actually runs and only part fits, the transferred amount stays put. The worker can search for a second destination for the remainder. [[RW 49 - Storage and hauling#49.07|49.07]]

7. If instead the job ends, cleanup releases several kinds of reservations across maps. The ordinary carry rule may attempt a nearby drop. [[RW 52 - Orders and recovery#52.08|52.08]]

## An unfinished garment changes hands on paper

1. A recipe using an unfinished item records creator, ingredients and remaining work. The pawn’s current job is only part of the saved state. [[RW 51 - Bills and unfinished work#51.01|51.01]]

2. Restrict the bill to a different worker. The original author may still be bound while the new worker cannot resume the original item. This can leave both unable to act. [[RW 51 - Bills and unfinished work#51.02|51.02]]

3. Removing the original worker’s priority can interrupt ordinary work. A forced job can survive that edit, so first check which job is actually running. [[RW 63 - Schedule and policy controls#63.02|63.02]]

4. When the binding getter later finds the author unavailable, it can clear the link. The current scan can still skip the bill. A later scan may begin a new item with fresh materials. [[RW 51 - Bills and unfinished work#51.02|51.02]]

5. Restoring the original worker can allow that worker to recover the old item on a compatible bill, subject to ingredient filters and access. A new bench does not change authorship. [[RW 51 - Bills and unfinished work#51.03|51.03]]

6. Completion consumes ingredients and credits production before delivery. If the preferred shelf is full, placement nearby does not reverse production credit. [[RW 51 - Bills and unfinished work#51.09|51.09]]

## A doctor packs medicine, then gets drafted

1. Use Assign → Carry to choose the medicine and desired count. A later stock check looks for the shortfall. Setting a quota does not hand the pawn any items. [[RW 50 - Inventory and supplies#50.01|50.01]]

2. Drafting can interrupt pending jobs. Medicine already in personal inventory has a different owner from an object currently being carried. [[RW 62 - Combat orders#62.01|62.01]]

3. A drafted field-tend order searches the doctor’s inventory. The remote medicine cabinet is outside this selection branch. [[RW 62 - Combat orders#62.06|62.06]]

4. An ordinary tend search has more options. It can draw from a ground stack or an eligible animal. Acquisition, the treatment wait and applying the dose are different stages. [[RW 50 - Inventory and supplies#50.06|50.06]]

5. Lowering the patient’s medical-care category can disallow the selected dose while the job is active. The treatment permission and inventory quota are separate settings. [[RW 68 - Character and health controls#68.03|68.03]]

6. If a failure condition wins before finalization, the wait alone has not treated the patient. After a completed tend, a future inventory check can see a deficit. [[RW 52 - Orders and recovery#52.03|52.03]]

## A growing colony changes how far work searches reach

1. Adding eligible work types changes the next rebuild of that pawn’s work list. Reusing the sorted list still leaves the cost of testing work. [[RW 53 - Colony size and simulation cost#53.01|53.01]]

2. An unsuccessful region search can fall back to map candidates. A small isolated component can exhaust first and avoid that scan. [[RW 53 - Colony size and simulation cost#53.02|53.02]]

3. Several valid paths can enter the same processing batch. A chunk size describes how work is split, not how many requests may exist. [[RW 53 - Colony size and simulation cost#53.06|53.06]]

4. Opening another map adds another map simulation pass even while the camera stays on the colony. [[RW 53 - Colony size and simulation cost#53.08|53.08]]

5. The haul scan’s shared counter means this can also change which groups receive periodic checks. For a fixed map position, M maps and G stable groups, the step is M modulo G. The number of distinct indices before repetition is G divided by gcd(G,M). Direct notifications remain separate. [[RW 66 - Shared caches and delayed work#66.01|66.01]]

## A pollution change reaches the fishing economy

1. A terrain edit can change connected water and the population used by fishing. First identify the water body used by the job. [[RW 58 - Map changes and hazards#58.05|58.05]]

2. With Odyssey fishing and Biotech pollution, the resolver tests the water body’s pollution before the rare catch. A successful tox roll forces a population-limited fish. [[RW 54 - Expansion interactions#54.06|54.06]]

3. Otherwise a permitted rare roll can choose an item from the biome pool. Pack conditions decide which seeds or tomes can be drawn. A placed rare result updates the map timer instead of consuming an ordinary fish. [[RW 54 - Expansion interactions#54.05|54.05]]

## A rescue shuttle leaves with an incomplete manifest

1. Royalty schedules the replacement shuttle separately from the pursuers. The boarding window starts when the replacement arrives. It can leave early if satisfied. [[RW 70 - Expansion devices and rescue#70.05|70.05]]

2. For a shuttle that sets a colonist limit, check queued entry orders as well as occupied seats. A pawn on the way may already count toward the limit. [[RW 75 - Shuttles and quest objects#75.04|75.04]]

3. At departure the contents determine the satisfied or unsatisfied signal. Extra colonists can generate an additional signal. [[RW 75 - Shuttles and quest objects#75.06|75.06]]

4. Follow the specific rescue quest’s listeners. With the asker aboard, an unsatisfied departure can still activate the success reward branch. Missing tracked civilians can cost goodwill independently. [[RW 70 - Expansion devices and rescue#70.06|70.06]]

## A prisoner gets a bed, a conversion target and a procedure

1. Setting a prisoner bed in a suitable enclosed room can change the other eligible beds as well. Check room eligibility before assuming an individual setting will persist. [[RW 72 - Sleep and survival#72.01|72.01]]

2. Medical use clears ordinary owners. A patient occupying a bed and a pawn owning it are separate states. [[RW 72 - Sleep and survival#72.02|72.02]]

3. The prisoner interaction list can hold a conversion choice and a separate hemogen-farming checkbox. The latter can produce a medical bill without erasing the warden’s assignment. [[RW 65 - Guests and captivity#65.01|65.01]]

4. A warden with the right beliefs must still be available. The interaction can lower certainty or switch ideology. The selected mode alone is insufficient. [[RW 65 - Guests and captivity#65.02|65.02]]

5. If conversion succeeds, the ideology change can unclaim an incompatible bed and remove forbidden bonds. Those consequences require their own checks. [[RW 60 - Coordination and ownership#60.09|60.09]]

## A mechanitor changes gear before leaving the map

1. Choose a worn item for removal. An apparel item can affect mech bandwidth, so check the projected losses in the confirmation path. [[RW 50 - Inventory and supplies#50.08|50.08]]

2. After the actual change, the tracker rebuilds control with older assignments considered first. A cheap newer unit cannot leap over an unaffordable unit in the running total. [[RW 60 - Coordination and ownership#60.02|60.02]]

3. Gestation bills get a separate capacity pass. Having enough material and a powered machine cannot bypass a suspended bill. [[RW 60 - Coordination and ownership#60.03|60.03]]

4. If group capacity also falls, remaining groups can receive reassigned units. A new mode may stop a charging job. [[RW 60 - Coordination and ownership#60.04|60.04]]

5. A controller walking off the map can be offered Escort for groups left behind. A formation in progress has another check for sendable members. [[RW 60 - Coordination and ownership#60.05|60.05]]

## A full bookcase, a risky book and a failed return

1. A full bookcase can reject an external book while still considering one it already holds. A change in contents can also invalidate the room’s cached beauty. [[RW 77 - Bills and design tools#77.12|77.12]]

2. With Anomaly active, a reading policy may reject that book’s mental-break risk even though it still passes storage filters. The direct Read now action uses its own checks. [[RW 88 - Storage and bill exceptions#88.10|88.10]]

3. For automatic reading the selection includes eligible books in holders. The pawn prefers candidates that can still provide an outcome, then takes the selected book to a reading spot. [[RW 77 - Bills and design tools#77.13|77.13]]

4. The reading step closes the book when it ends. A successful finalizer can request hauling to suitable storage elsewhere. Interruption can instead leave the book at the reader’s cell. [[RW 71 - Job failure conditions#71.06|71.06]]

## A production target says enough while ingredients are unavailable

1. Raise a target from 20 to 30 with the original unpause threshold at 10. The ordinary edit moves the threshold to 20. The next production check sees both numbers. [[RW 77 - Bills and design tools#77.01|77.01]]

2. Check whether the menu changed the output location or the group counted toward the target. Linked shelves can appear as one choice. [[RW 77 - Bills and design tools#77.02|77.02]]

3. In the unrestricted general counting path an outfit stand can contribute matching gear even when hauling from the stand is disabled. Ingredient discovery independently skips disabled sources. [[RW 83 - Transfer and ownership rules#83.06|83.06]]

4. An already paused bill can stay paused below its target until the lower threshold is reached. Counts, usable inputs and permitted delivery destinations answer three separate questions. [[RW 51 - Bills and unfinished work#51.10|51.10]]

5. Once production is eligible, two requirements can use the same physical stack. If compatible requirements consume four and five units from ten available, the combined pickup is nine units. [[RW 83 - Transfer and ownership rules#83.07|83.07]]

6. A competing pickup can shrink the stack after selection. The carry step can fail, leaving a later scan to choose ingredients again. [[RW 51 - Bills and unfinished work#51.06|51.06]]

## A player changes a cargo manifest while two workers are loading

1. The transfer widget can present a useful mass stopping point. The final capacity check belongs to a different layer. [[RW 79 - Travel and cargo decisions#79.10|79.10]]

2. A spoilage warning displays the earliest estimate across candidate stacks. It cannot establish which particular meals the haulers will pick. [[RW 79 - Travel and cargo decisions#79.11|79.11]]

3. The loading dialog distributes remaining groups using mass order and entry counts. Already assigned contents can affect the result. [[RW 79 - Travel and cargo decisions#79.09|79.09]]

4. When workers choose cargo, planned loads on the same transporter can reduce the apparent outstanding demand. [[RW 75 - Shuttles and quest objects#75.01|75.01]]

5. Editing the order rebuilds demand from current contents and remaining transferables. It interrupts affected haul jobs so a fresh selection can use the new plan. [[RW 79 - Travel and cargo decisions#79.08|79.08]]

6. When a delivered stack merges aboard, only the added quantity is deducted. Group completion and a shuttle’s required passengers remain separate checks. [[RW 75 - Shuttles and quest objects#75.02|75.02]]

## Three Ancient Complex offers with different endings

1. For a loot complex, clearing active threats can resolve the quest before anyone takes the loot. The contents are not a pickup checklist. [[RW 89 - Incidents and quest workers#89.08|89.08]]

2. For an objective involving a terminal, completion is emitted by the component. Waiting until the worker visibly leaves is not how the signal is defined. [[RW 75 - Shuttles and quest objects#75.07|75.07]]

3. For the terminal variant, the quest aggregates the individual completion signals. Destruction of a terminal that already reports completion has its own check. [[RW 89 - Incidents and quest workers#89.09|89.09]]

4. The shuttle mission needs both the combined terminal signal and site destruction. Completing the terminals disables the early site-loss failure listener. The sequence therefore matters. [[RW 89 - Incidents and quest workers#89.10|89.10]]

## Checks on the examples

The map-order formula was checked by enumerating 2,304 combinations of map position, one to eight maps and one to 64 groups. Each case compared the distinct indices from repeated increments with the greatest-common-divisor prediction. It assumes a fixed order and no counter reset during the interval.

A second check used five units of one material and requests for two and eight in both orders. Reusing the first Boolean for the same key gives two positive answers in one order and two negative answers in the other. These are independent arithmetic checks. The compiled game was never run for this review. See [[RW 66 - Shared caches and delayed work#66.02|66.02 · Can the first construction query change the answer for a second material quantity?]].
