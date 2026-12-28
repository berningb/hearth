# RimWorld class review

[[RimWorld field guide]] · [[RimWorld dependency map]] · [[RimWorld simulation chains]] · [Class search](Web/review.html) · [Follow a branch](Web/flow.html) · [Ledger](Web/lead-review.csv)

**7,184 leads · 205 leads linked to 98 new traces · 5,910 scoped source rules · 1,048 data or binding records · 1 previously explained · 20 unconfirmed entry points**

All five partitions have source findings for build 1.7.5041 rev1065. Read the numbered chains for end-to-end explanations. The other entries combine programmatic inspection of method bodies, direct references, source lines and selected manual checks. Each finding covers a particular member, decision or declaration. An entry alone cannot establish every combination of conditions or a runtime outcome.

The earlier reference list is preserved under Evidence category in [the comparison](Web/simulation-coverage.csv). Filter by Review status for current work. The 40 [[RimWorld open questions|evidence requests]] remain separate. No game sessions or saves contributed evidence.

## Findings by primary role

Roles are provisional. Presentation and developer code can change gameplay state. The final column counts local findings with no confirmed external selection or consumer, including inlined constants.

| Role | Numbered trace | Source rule | Data or binding | Prior explanation | Unconfirmed entry |
| --- | ---: | ---: | ---: | ---: | ---: |
| Gameplay | 147 | 4,724 | 153 | 0 | 11 |
| Data | 23 | 187 | 786 | 1 | 3 |
| Infrastructure | 2 | 151 | 41 | 0 | 2 |
| Presentation | 29 | 745 | 59 | 0 | 2 |
| Debugging | 4 | 103 | 9 | 0 | 2 |

## Source checklist

The batches below track the original partitions. Numbered trace groups organize the same classes by behavior.

- [x] [[RW review 96|Batch 96]] · 1,437 findings · 53 leads linked to numbered traces · 5 entry points unconfirmed
- [x] [[RW review 97|Batch 97]] · 1,437 findings · 34 leads linked to numbered traces · 7 entry points unconfirmed
- [x] [[RW review 98|Batch 98]] · 1,437 findings · 46 leads linked to numbered traces · 1 entry points unconfirmed
- [x] [[RW review 99|Batch 99]] · 1,437 findings · 37 leads linked to numbered traces · 5 entry points unconfirmed
- [x] [[RW review 100|Batch 100]] · 1,436 findings · 35 leads linked to numbered traces · 2 entry points unconfirmed

## New findings

- [x] [[RW 96 - Pursuit and reservations]] · 22 chains
- [x] [[RW 97 - Haul orders and gestation]] · 15 chains
- [x] [[RW 98 - Blood and resurrection]] · 19 chains
- [x] [[RW 99 - Quest references and tile rules]] · 19 chains
- [x] [[RW 100 - Developer actions and state]] · 18 chains
- [x] [[RW 101 - Path costs, zones and signals]] · 5 chains

## What remains open

These entries have no confirmed external call or type selection in the checked sources. The gaps were compared with XML, the caller graph and the decompiled implementation. The 40 questions that require measurements or additional builds remain on their original checklist.


The external path into each of the following types could not be confirmed from this build. The linked record preserves what the declaration or implementation establishes. An absent direct call can arise through reflection, engine callbacks, unused code or inlining.

- [ ] [KTrie.StringTrie&#96;1](Web/review.html#KTrie.StringTrie%601) · Add rejects a null string key before delegating to the underlying character trie. No call site using this string-keyed adapter was found in the indexed assembly.
- [ ] [LudeonTK.KeyFrameExtensions](Web/review.html#LudeonTK.KeyFrameExtensions) · The Vector4 conversions preserve keyframe time, value and both tangents. The Vector2 conversions only carry time and value. No call site was found for this adapter.
- [ ] [RimWorld.EntityStudyTuning](Web/review.html#RimWorld.EntityStudyTuning) · Empty static class with no declared members. Study configuration is instead visible in CompProperties_StudyUnlocks. No consumer of this empty type was found.
- [ ] [RimWorld.MetalbloodUtility](Web/review.html#RimWorld.MetalbloodUtility) · HasMetalblood returns true exactly when Anomaly is active and the pawn has a hediff whose def is Metalblood. The scanned source contains the extension declaration and no call sites, so no gameplay decision is attributed to this helper.
- [ ] [RimWorld.QuestGen.QuestGen_Debug](Web/review.html#RimWorld.QuestGen.QuestGen_Debug) · The Log extension adds a QuestPart_Log. It prefers a quest-qualified explicit signal, falls back to the slate's inSignal, and defaults to OngoingOnly. No caller of the extension was found in the reviewed sources.
- [ ] [RimWorld.StoryDangerUtility](Web/review.html#RimWorld.StoryDangerUtility) · Scale returns 0, 1 and 2 for None, Low and High, with 0 for anything else. Storyteller and music code use the enum directly. Those comparisons do not establish a caller of this conversion.
- [ ] [Verse.AI.Toils_Effects](Web/review.html#Verse.AI.Toils_Effects) · MakeSound returns a toil that plays the supplied one-shot sound at its actor's current map position when initAction runs. The scanned game sources contain only the helper's own MakeSound declaration and toil label.
- [ ] [Verse.BlackScreenFixer](Web/review.html#Verse.BlackScreenFixer) · The Unity Start callback reapplies the current resolution and fullscreen mode when width and height are nonzero. The checked assembly does not establish which scene or object carries the component.
- [ ] [Verse.CameraSwooper](Web/review.html#Verse.CameraSwooper) · Update increments elapsed swoop time by Unity Time.deltaTime and ends the swoop and calls the optional completion callback once elapsed time reaches TotalSwoopTime. The scanned game source contains only the class declaration as a type reference.
- [ ] [Verse.DamageTuning](Web/review.html#Verse.DamageTuning) · SpreadDamageChance is declared as 0.5f. The reviewed cut worker uses half weight for the internal part, while the small-pawn propagation check uses a 0.5001 health-scale threshold. Neither proves a 50% spread roll. No named consumer was recovered.
- [ ] [Verse.Deque&#96;1](Web/review.html#Verse.Deque%601) · The deque starts with eight slots and doubles capacity when full. PopFront clears the consumed slot and advances the head modulo capacity. The scanned game source contains only the generic type's own declaration.
- [ ] [Verse.DirectXmlSaveFormatter](Web/review.html#Verse.DirectXmlSaveFormatter) · The formatter inserts newline text nodes around children and recursively indents elements by two spaces per level. An empty root is unchanged. No external call site was found in the reviewed sources.
- [ ] [Verse.FastEntityTypeComparer](Web/review.html#Verse.FastEntityTypeComparer) · Uses ordinary ThingCategory equality and casts the enum to int for its hash code. No consumer of the static Instance was found in the indexed assembly.
- [ ] [Verse.GraphicDatabaseUtility](Web/review.html#Verse.GraphicDatabaseUtility) · GraphicNamesInFolder adds unique names from loaded assets. No external call to that utility surfaced in the checked assembly.
- [ ] [Verse.MaterialLoader](Web/review.html#Verse.MaterialLoader) · MatWithEnding converts textures from the requested Textures subfolder into materials, lowercases each texture name and returns the first suffix match. A miss logs a warning and returns BaseContent.BadMat. External use was not established.
- [ ] [Verse.PerfTest](Web/review.html#Verse.PerfTest) · Times creation and front-removal of 100000 integers, computes and sums their square roots and prints elapsed time, milliseconds and sum. No call site for the benchmark was found.
- [ ] [Verse.Printer_Mesh](Web/review.html#Verse.Printer_Mesh) · Appends transformed mesh vertices to a material submesh, fills missing colors with white and missing UVs with zero, and offsets triangle indices by the old vertex count. No call site for this printing routine was found.
- [ ] [Verse.ProfilerPairValidation](Web/review.html#Verse.ProfilerPairValidation) · BeginSample pushes a stack trace. EndSample pops it and compares stack depth and frames, logging mismatches with exceptions for specific profiler frame pairs. No stock call to either entry point was found.
- [ ] [Verse.SimpleColorExtension](Web/review.html#Verse.SimpleColorExtension) · ToUnityColor — returns color switch { SimpleColor.White => Color.white, SimpleColor.Red => Color.red, SimpleColor.Green => Color.green, SimpleColor.Blue => Color.blue, SimpleColor.Magenta => Color.magenta, SimpleColor.Yellow => Color.yellow, SimpleColor.Cyan => Color.cyan, SimpleColor.Orange => ColorLibrary.Orange, _ => throw new ArgumentException(), }. External dispatch not established.
- [ ] [Verse.Triangulator](Web/review.html#Verse.Triangulator) · Triangulate clears reused output, normalizes the point order by signed area, and clips ears until two vertices remain. It reverses completed output. Fewer than three vertices yield no indices, and an exhausted search budget yields partial output. No caller was found in the reviewed sources.

## Evidence notes

The pawn retention rule was previously explained in [[RW 59 - World events and travel#59.08|59.08]]. The new pawn-list trace adds reference cleanup after loading. The tile mutator loader used a contextual keyword that confused the initial parser. Its Required assignment was checked in the method and added explicitly to the outline. The branch maps provide an independent check of condition order.
