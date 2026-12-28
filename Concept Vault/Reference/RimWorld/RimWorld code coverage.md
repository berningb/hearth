# What the code review covers

[[RimWorld class review|Review of 7,184 leads]] · [[RimWorld dependency map|Dependency map]] · [Search source paths](Web/review.html)

[[RimWorld field guide]] · [[RimWorld simulation chains]] · [Search compiled references](Web/chains.html) · [Type comparison](Web/simulation-coverage.csv)

The first 422 traces connect to 203 distinct questions on the original checklist. Several traces can explain the same question. The checklist still has 40 open evidence requests, including observed timings, outcomes, reload behavior and comparisons between versions.

For all declarations, use [[RimWorld assembly atlas]]. The next table keeps the historical 8,696-class denominator. Its name matches can change as new traces are added.

## Evidence by type at the 422-trace handoff

| Evidence in this vault | Indexed types |
| --- | ---: |
| Short name cited in a new chain’s source field | 804 |
| Short name elsewhere in Markdown only | 708 |
| No short-name match | 7,184 |
| Total | 8,696 |

The [handoff comparison with review columns](Web/simulation-coverage.csv) adds the chain IDs and compiled reference counts. The [earlier snapshot](Web/type-mentions.csv) records the previous review. Short-name matching can count incidental words and merge equal names in different namespaces. A rule explained in plain language may have no name match. A matched type can still have unexamined branches.

## Why the second code search mattered

The earlier method index does not show the callers of [Pawn_InventoryStockTracker.SetCountForGroup](Web/chains.html#method-34263). A scan of direct compiled references finds the generated callback inside PawnColumnWorker_Carry.GenerateCountButtons. Checking the enclosing code and the Assign table definition confirms the user action. The Carry column exposes separate dropdowns for the count and the medicine type. See [[RW 50 - Inventory and supplies#50.01|the restocking chain]].

## How to read the method view

The scan inspected 90,692 method bodies in the installed assembly and retained 227,764 distinct internal source, opcode and target combinations. Of these, 38,153 originate in nested types, which include compiler-generated code. The simulation-chain browser also includes declarations without direct edges. The [assembly atlas](Web/assembly.html) adds field access, base types and direct XML matches. Eight-digit metadata tokens distinguish overloads within this build.

- A direct call identifies a possible path. Conditions in the caller decide whether it runs.
- A virtual call can resolve to an override. A function-pointer reference can register a future callback.
- The scan excludes 177,141 uses of member-reference operands, including external calls and some generic methods. Reflection, XML selection, runtime dispatch and native engine work need separate evidence.
- The counts cannot establish execution frequency, CPU cost, GPU cost or the total number of gameplay mechanics.

## Search results and corrections

The 7,445 original leads retain their historical label in the atlas. The current short-name count above is recalculated after each review. Reading a method, finding a type name and explaining a complete decision are different levels of evidence. See [[RimWorld assembly atlas#Corrections from this review|the corrected injury, shadow and resource notes]].

The source for the initial forbidden-item check in ordinary hauling is [[RW 88 - Storage and bill exceptions#88.01|the work scanner]]. A direct caller of the fast haul helper still needs to test source policy. A drafted pawn can ignore ordinary item restrictions while a door independently checks passage. The alternate material delivery branch is documented in [[RW 88 - Storage and bill exceptions#88.06|floor removal before dispatch]].

## What remains uncertain

The installed version cannot resolve another build’s behavior or establish measured results for a particular colony. A complete type list also cannot enumerate every combination of pawn state, map topology, expansion settings and event timing. Use [[RimWorld open questions]] to distinguish unresolved results from code paths already found.
