# RimWorld assembly atlas

[[RimWorld field guide]] · [[RimWorld simulation chains]] · [[RimWorld code coverage]]

[Open the searchable assembly atlas](Web/assembly.html) to follow a decision from its type to its methods, fields, callers and XML. The page runs locally. The tables below also work without a browser.

## Start with a question

| Question | Where to look | What to check |
| --- | --- | --- |
| How can a pawn ignore a shorter route? | [PathFinderJob](Web/assembly.html#t=Verse.PathFinderJob) · [[RW 76 - Path scoring and obstructions#76.01|Search order]] | The search estimate affects the frontier. The chosen pawn's actual step costs enter separately. |
| Who writes the medicine quota? | [SetCountForGroup](Web/assembly.html#060085D7) · [[RW 50 - Inventory and supplies#50.01|Restocking]] | Expand Referenced by to see the generated Assign-column callback. Follow the stored field to inspect who reads the count. |
| What are the six shelf-priority values? | [StoragePriority](Web/assembly.html#t=RimWorld.StoragePriority) · [[RW 49 - Storage and hauling#49.04|Priority changes]] | Unstored is zero, Low is one, Normal is two, Preferred is three, Important is four and Critical is five. Numeric order and eligibility are separate tests. |
| What binds an unfinished item? | [StartOrResumeBillJob](Web/assembly.html#060057DD) · [[RW 51 - Bills and unfinished work#51.02|Worker changes]] | Check the binding getter before assuming that a new worker can take over. |
| What distinguishes reachable cargo from committed space? | [IHaulSource](Web/assembly.html#t=RimWorld.IHaulSource) · [[RW 83 - Transfer and ownership rules#83.04|Displaced deliveries]] | Follow the concrete implementation. Source enumeration, reservations and en-route capacity use different state. |
| What can end a job? | [JobCondition](Web/assembly.html#t=Verse.AI.JobCondition) · [[RW 52 - Orders and recovery#52.04|Recovery]] | Read the enumerated states first, then the driver and tracker's responses. A constant may be compiled directly into a caller. |

## Scope of the scan

The initial index contained 8,696 classes. The assembly scan recovered all of them, plus 570 additional top-level declarations. The additional set contains 308 enums, 160 structs, 85 interfaces, 13 delegates and four compiler support classes. The atlas also includes 6,962 nested types. Nested types include both named helpers and generated code.

| Group | Types | Managed bodies declared directly | Types without their own managed body |
| --- | ---: | ---: | ---: |
| Original 7,445 leads | 7,445 | 38,949 | 25 |
| Other classes from the earlier index | 1,251 | 18,314 | 0 |
| Additional top-level declarations | 570 | 1,422 | 430 |
| Nested declarations | 6,962 | 32,007 | 322 |
| Total | 16,228 | 90,692 | 777 |

**Original lead** is a historical label. The atlas retains it even after a later trace explains a type. The scan examined 68,023 conditional instructions in those 38,949 bodies and identified 30,316 distinct method-to-field store pairs. The same field can be stored by several methods. Each pair counts once regardless of how many times the code runs. A class without a body can still provide constants or inherit behavior.

## How to use the evidence

1. Choose **Types**. Search for a class name or restrict the list to the original leads. The type view shows the base, directly declared interfaces, derived classes, nested helpers and method list.
2. Select a method. Instructions, conditional branches, backward branches and byte length describe compiled structure. Backward branches can suggest a loop. None of these counts measures elapsed time.
3. Open a field. Stored by and Loaded by show direct field instructions. Addresses used by can lead to indirect changes, including edits to structs. A collection can also change through a method call without replacing its field.
4. For a class selected by a definition, check XML matches. For example, [WorkGiver_DoBill](Web/assembly.html#t=RimWorld.WorkGiver_DoBill) has different data records for different workstations. The records are literal candidates before inheritance, expansion gates and patches.
5. Look for a numbered simulation trace. If none exists, the atlas provides a source map. It does not establish every player-facing effect.

## Downloadable tables

- [Declared types](Web/assembly-types.csv) covers all 16,228 entries and separates the earlier review groups.
- [Declared methods](Web/assembly-methods.csv) includes 91,671 declarations, of which 979 lack a managed body. Eight-digit tokens identify overloads within this build. The atlas also indexes 63,983 field declarations.
- [XML reference candidates](Web/assembly-xml.csv) contains 27,078 distinct matches from 1,562 definition files across Core and the five expansions. The scan checked root element names, Class attributes and class or worker slots. It matched 3,964 types, including 3,474 original leads.
- [Simulation chains](Web/simulation-chains.csv) contains the separately interpreted behavior. [Earlier name comparison](Web/simulation-coverage.csv) stays scoped to the original 8,696 classes.

## Corrections from this review

- [[RW 10 - Injury and medicine#10.01|Injury application]] · [ApplyToPawn](Web/assembly.html#06001D59) can run an initial portion plus up to 25 repeats in the ApplyAllDamage branch. Each pass subtracts the cumulative reported damage. That branch does not guarantee 26 wounds.
- [[RW 35 - Art and scale#35.07|Shadow culling]] · The [culling job](Web/assembly.html#0600F0F8) changes a local struct for a shadow-only candidate without storing it back into the array on that branch. Computing the flag does not establish that the shadow appeared.
- [[RW 35 - Art and scale#35.04|Apparel]] · A configured parent tag can redirect the head or body route. The body tattoo node depends on Ideology.
- [[RW 36 - Controls and feedback#36.08|Resource counts]] · The periodic refresh uses elapsed simulation ticks, TicksGame modulo 204. Direct updates can happen between those checks.

## Limits

The scan covers the installed Assembly-CSharp.dll and the local definition files. It omits the metadata-only module marker. Direct calls can miss dynamic dispatch, external and generic member references, reflection and native engine behavior. XML matching cannot determine which optional record ran. The atlas is structural evidence. The number of classes still lacking a detailed explanation is not a count of undiscovered mechanics.

