# RimWorld decision paths

[[RimWorld field guide]] · [[RimWorld open questions]]

Use these examples to connect decisions across systems. Each link opens the exact checklist entry with the underlying method or definition. The examples describe the code in build 1.7.5041.

## Why rice on the map may never become a meal

1. [[RW 03 - Zones and permissions#03.01|Check whether the rice is still zoned.]] Erasing the connecting strip can remove the designation from the other arm without moving the items.
2. [[RW 04 - Hauling and storage#04.02|Compare storage priorities.]] A priority improvement comes before a distance comparison. Equal-distance ties among the tested candidates can depend on scan order.
3. [[RW 02 - Reservations and races#02.02|Count claims as well as units.]] A stack of ten with six claimed can accept four more only if the claimant limits are compatible.
4. [[RW 05 - Bills and production#05.01|Check the boundary of the recipe search.]] For an ordinary ground stack exactly six cells away, a six-cell search radius fails the strict distance check.
5. [[RW 05 - Bills and production#05.10|Read the last failed search timestamp.]] After failure at tick 1,000 the ordinary search can reopen at 1,501–1,601. A menu check can see restocked rice earlier.
6. [[RW 08 - Daily routines#08.05|Trace the meal after cooking.]] The eating job still needs a suitable seat next to an eating surface or a place to stand.

## Why a hauler changed direction

1. [[RW 03 - Zones and permissions#03.03|Separate permissions from route costs.]] Inspect the allowed target first. A route can still cross a restricted intermediate tile at extra cost.
2. [[RW 04 - Hauling and storage#04.08|Ask whether the target is still valid.]] Dropping priority alone does not force a complete reranking while carrying.
3. [[RW 04 - Hauling and storage#04.07|Distinguish invalidation from failed placement.]] An invalid cell can fail the carry step. A partial drop has a separate fallback search. The same final location can follow different jobs.
4. [[RW 02 - Reservations and races#02.06|Check how the old job ended.]] Ordinary ending, suspension and a carrying override can leave different claims and physical items.
5. [[RW 36 - Controls and feedback#36.08|Separate observations made on different clocks.]] A carrying transfer can update resources before a normal counter pass. A wealth query can still use cached data.

## Why a lit hospital can lose a treatment bonus

1. [[RW 19 - Power and utilities#19.01|Identify the connected power network.]] A nearby light can be on a different circuit.
2. [[RW 41 - Cross-system failure tests#41.03|Inspect the linked monitor.]] A powered monitor contributes to treatment, immunity and surgery. The bed can remain usable when the monitor stops contributing.
3. [[RW 18 - Buildings and rooms#18.07|Check whether the facility is actually active.]] Connection and eligibility are separate checks.
4. [[RW 10 - Injury and medicine#10.05|Check the doctor and selected medicine.]] The final treatment also depends on inputs outside the room.

## Why a quest can end without a reward in storage

1. [[RW 26 - Quest lifecycle#26.01|Locate the entry point.]] A support script is called by another script. A random root has its own selection gates.
2. [[RW 34 - Expansion combinations#34.06|Find the selected home map.]] A requested population can be a preference. A pocket map can fail before that preference is considered.
3. [[RW 26 - Quest lifecycle#26.08|Follow the site lifetime.]] Entering an item stash disables its arrival timer. Ordinary removal can end in Unknown without proving the loot was picked up.
4. [[RW 23 - Caravans and travel#23.05|Inspect who holds the goods.]] Possession during travel and availability to the home colony are different states.

