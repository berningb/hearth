# Save fields and migration

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 90 - Save fields and migration#90.01|90.01 · Can a missing save field and a malformed one produce different values for the same setting?]]
- [[RW 90 - Save fields and migration#90.02|90.02 · Can an object reference survive a renamed thing's ID prefix change?]]
- [[RW 90 - Save fields and migration#90.03|90.03 · When are unresolved saved raid members removed from a lord's member list?]]
- [[RW 90 - Save fields and migration#90.04|90.04 · Which key-value pairs survive if a dictionary's saved key or value list is incomplete?]]
- [[RW 90 - Save fields and migration#90.05|90.05 · What does an old, removed prisoner interaction mode become on load?]]
- [[RW 90 - Save fields and migration#90.06|90.06 · Which type does a deep-saved object use if its recorded class no longer exists?]]
- [[RW 90 - Save fields and migration#90.07|90.07 · How do old colored lamps preserve color after their definitions are merged?]]
- [[RW 90 - Save fields and migration#90.08|90.08 · How does an old biosculpter save handle a pawn waiting to enter versus one inside?]]
- [[RW 90 - Save fields and migration#90.09|90.09 · How does an old quest's saved remaining time become today's acceptance deadline?]]

## 90.01

- [x] **Can a missing save field and a malformed one produce different values for the same setting?**

1. A caller uses Scribe_Values with an explicit default. For example, Pawn_GuestTracker sets the default for recruitable to true.
2. Saving normally omits a value equal to the supplied default. A null distinct from a non-null default is written with IsNull. A caller can force the element to be written.
3. During LoadingVars a missing node returns the supplied default. An IsNull node returns the type's default. Thus a missing recruitable field becomes true, while IsNull on the bool yields false.

**Exceptions and recovery**  An ordinary parse failure logs the node and returns the type's default too. A nonparse exception caught by the outer XML handler returns the supplied default instead. The writer rejects Thing and Def types for this value path.

**Evidence**  `Pawn_GuestTracker.ExposeData, Scribe_Values.Look, ScribeExtractor.ValueFromNode, ParseHelper.FromString`

[Trace in browser](../Web/chains.html#90.01) · [Pawn_GuestTracker.ExposeData](../Web/index.html#lookup=Pawn_GuestTracker.ExposeData) · [Scribe_Values.Look](../Web/index.html#lookup=Scribe_Values.Look) · [ScribeExtractor.ValueFromNode](../Web/index.html#lookup=ScribeExtractor.ValueFromNode) · [ParseHelper.FromString](../Web/index.html#lookup=ParseHelper.FromString)

[[RW 40 - Persistence#40.07|Related investigation 40.07 · Document unsupported missing-content cases and diagnostic messages]]

## 90.02

- [x] **Can an object reference survive a renamed thing's ID prefix change?**

1. A non-null reference is serialized as its load ID. During LoadingVars the reader stores the ID under the current parent and field path, and resolution runs once loaded objects have been registered.
2. LoadedObjectDirectory first tries the exact string. For a requested Thing or subtype only, a missing exact ID triggers a lookup by the numeric suffix parsed from the saved ID.
3. A successful numeric match is logged as back-compat and cast to the requested type. This can retain a reference even when the definition-derived prefix changed and the thing's numeric ID did not.

**Exceptions and recovery**  A missing target or failed cast returns the default. If the string is already null or empty it returns the default without the missing-target warning. The save writer emits null for destroyed things unless explicitly allowed and still emits null for discarded things even with that flag.

**Evidence**  `Scribe_References.Look, Scribe_References.CheckSaveReferenceToDestroyedThing, CrossRefHandler.ResolveAllCrossReferences, CrossRefHandler.TakeResolvedRef, LoadedObjectDirectory.RegisterLoaded, LoadedObjectDirectory.ObjectWithLoadID, Thing.IDNumberFromThingID`

[Trace in browser](../Web/chains.html#90.02) · [Scribe_References.Look](../Web/index.html#lookup=Scribe_References.Look) · [Scribe_References.CheckSaveReferenceToDestroyedThing](../Web/index.html#lookup=Scribe_References.CheckSaveReferenceToDestroyedThing) · [CrossRefHandler.ResolveAllCrossReferences](../Web/index.html#lookup=CrossRefHandler.ResolveAllCrossReferences) · [CrossRefHandler.TakeResolvedRef](../Web/index.html#lookup=CrossRefHandler.TakeResolvedRef) · [LoadedObjectDirectory.RegisterLoaded](../Web/index.html#lookup=LoadedObjectDirectory.RegisterLoaded) · [LoadedObjectDirectory.ObjectWithLoadID](../Web/index.html#lookup=LoadedObjectDirectory.ObjectWithLoadID) · [Thing.IDNumberFromThingID](../Web/index.html#lookup=Thing.IDNumberFromThingID)

[[RW 40 - Persistence#40.01|Related investigation 40.01 · Trace IDs, references and post-load rebuilding]]

## 90.03

- [x] **When are unresolved saved raid members removed from a lord's member list?**

1. Lord.ExposeData removes destroyed or null members from its ownership lists when saving, then writes the remaining objects as references.
2. Scribe_Collections registers all list IDs while reading fields. Cross-reference resolution builds a list with one result per ID, preserving a default/null entry where lookup fails.
3. In PostLoadInit the lord itself removes null pawn, building and corpse entries and null extra forbidden things. It then assigns itself to each surviving pawn's lord field and continues into state-graph reconstruction.

**Exceptions and recovery**  A missing or IsNull reference-list node registers a null list of wanted IDs. In the cross-reference pass the resolver returns a new empty list. An individual missing target, by contrast, can occupy a null position until the consumer prunes it.

**Evidence**  `Lord.ExposeData, Lord.ExposeData_StateGraph, Scribe_Collections.Look, CrossRefHandler.TakeResolvedRefList, LoadedObjectDirectory.ObjectWithLoadID, ScribeLoader.FinalizeLoading`

[Trace in browser](../Web/chains.html#90.03) · [Lord.ExposeData](../Web/index.html#lookup=Lord.ExposeData) · [Lord.ExposeData_StateGraph](../Web/index.html#lookup=Lord.ExposeData_StateGraph) · [Scribe_Collections.Look](../Web/index.html#lookup=Scribe_Collections.Look) · [CrossRefHandler.TakeResolvedRefList](../Web/index.html#lookup=CrossRefHandler.TakeResolvedRefList) · [LoadedObjectDirectory.ObjectWithLoadID](../Web/index.html#lookup=LoadedObjectDirectory.ObjectWithLoadID) · [ScribeLoader.FinalizeLoading](../Web/index.html#lookup=ScribeLoader.FinalizeLoading)

[[RW 40 - Persistence#40.03|Related investigation 40.03 · Reload during raids, caravan encounters, rituals and quest timers]]

## 90.04

- [x] **Which key-value pairs survive if a dictionary's saved key or value list is incomplete?**

1. Scribe_Collections saves dictionaries as separate keys and values arrays using the same enumeration order.
2. On read it creates the dictionary and builds it immediately unless either side is explicitly Reference mode. In that case it builds during ResolvingCrossRefs. The overload with persistent working lists keeps the already read side available during that second pass.
3. The builder walks both lists up to the shorter length. It skips null keys and preserves an existing value for a duplicate key. Equal duplicate values pass quietly, and a conflicting duplicate is logged without replacing the first value.

**Exceptions and recovery**  Count mismatches and missing working lists are logged. A null value can still be added for a valid key. Using the convenience overload with only one Reference side logs that persistent key and value lists are required. PostLoadInit clears retained working lists.

**Evidence**  `Scribe_Collections.Look, Scribe_Collections.BuildDictionary, CrossRefHandler.TakeResolvedRefList`

[Trace in browser](../Web/chains.html#90.04) · [Scribe_Collections.Look](../Web/index.html#lookup=Scribe_Collections.Look) · [Scribe_Collections.BuildDictionary](../Web/index.html#lookup=Scribe_Collections.BuildDictionary) · [CrossRefHandler.TakeResolvedRefList](../Web/index.html#lookup=CrossRefHandler.TakeResolvedRefList)

[[RW 40 - Persistence#40.01|Related investigation 40.01 · Trace IDs, references and post-load rebuilding]]

## 90.05

- [x] **What does an old, removed prisoner interaction mode become on load?**

1. The guest tracker requests its exclusive interaction mode through Scribe_Defs. A null definition is represented by an omitted default field when saving.
2. The loader can rename a definition first. If its result is missing, the original name and type are checked against the removed-def list. The old NoInteraction prisoner mode is listed and suppresses the usual unresolved-def error.
3. The definition returns null. The guest tracker's PostLoadInit replaces a null interaction mode with MaintainOnly before resuming use, and applies the same fallback to a mode disallowed for a wild man.

**Exceptions and recovery**  A missing def without a known removal remains diagnosable. Exact installed names short-circuit renaming. Matching the saved environment also bypasses the renaming chain.

**Evidence**  `Pawn_GuestTracker.ExposeData, Scribe_Defs.Look, ScribeExtractor.DefFromNode, BackCompatibility.BackCompatibleDefName, BackCompatibility.CheckSaveIdenticalToCurrentEnvironment, BackCompatibility.WasDefRemoved`

[Trace in browser](../Web/chains.html#90.05) · [Pawn_GuestTracker.ExposeData](../Web/index.html#lookup=Pawn_GuestTracker.ExposeData) · [Scribe_Defs.Look](../Web/index.html#lookup=Scribe_Defs.Look) · [ScribeExtractor.DefFromNode](../Web/index.html#lookup=ScribeExtractor.DefFromNode) · [BackCompatibility.BackCompatibleDefName](../Web/index.html#lookup=BackCompatibility.BackCompatibleDefName) · [BackCompatibility.CheckSaveIdenticalToCurrentEnvironment](../Web/index.html#lookup=BackCompatibility.CheckSaveIdenticalToCurrentEnvironment) · [BackCompatibility.WasDefRemoved](../Web/index.html#lookup=BackCompatibility.WasDefRemoved)

[[RW 40 - Persistence#40.07|Related investigation 40.07 · Document unsupported missing-content cases and diagnostic messages]]

## 90.06

- [x] **Which type does a deep-saved object use if its recorded class no longer exists?**

1. A deep node provides a Class attribute or defaults to the requested type's full name. The extractor first asks the version-aware class resolver.
2. The resolver tries eligible converters and the assembly type name. If no type is found, the extractor tries the current def's dynamic class for Thing, Hediff, Ability and Thought families and otherwise uses the requested T.
3. It logs the fallback decision, attempts construction with the supplied arguments, then runs ExposeData with the node as context. Eligible instance objects are registered for later cross-reference and post-load passes.

**Exceptions and recovery**  An abstract class, a failed constructor or a type/cast error is caught and yields a default result with a diagnostic. A definition-based replacement runs the replacement class's loader and may leave old class-specific behavior behind.

**Evidence**  `ScribeExtractor.SaveableFromNode, ScribeExtractor.GetBestFallbackType, ScribeExtractor.TryFindDef, ScribeExtractor.CreateInstance, BackCompatibility.GetBackCompatibleType, CrossRefHandler.RegisterForCrossRefResolve, PostLoadIniter.RegisterForPostLoadInit`

[Trace in browser](../Web/chains.html#90.06) · [ScribeExtractor.SaveableFromNode](../Web/index.html#lookup=ScribeExtractor.SaveableFromNode) · [ScribeExtractor.GetBestFallbackType](../Web/index.html#lookup=ScribeExtractor.GetBestFallbackType) · [ScribeExtractor.TryFindDef](../Web/index.html#lookup=ScribeExtractor.TryFindDef) · [ScribeExtractor.CreateInstance](../Web/index.html#lookup=ScribeExtractor.CreateInstance) · [BackCompatibility.GetBackCompatibleType](../Web/index.html#lookup=BackCompatibility.GetBackCompatibleType) · [CrossRefHandler.RegisterForCrossRefResolve](../Web/index.html#lookup=CrossRefHandler.RegisterForCrossRefResolve) · [PostLoadIniter.RegisterForPostLoadInit](../Web/index.html#lookup=PostLoadIniter.RegisterForPostLoadInit)

[[RW 40 - Persistence#40.07|Related investigation 40.07 · Document unsupported missing-content cases and diagnostic messages]]

## 90.07

- [x] **How do old colored lamps preserve color after their definitions are merged?**

1. When compatibility applies, universal def conversion can map StandingLamp_Red, StandingLamp_Green, StandingLamp_Blue and Darklamp to StandingLamp.
2. PreLoadSavegame clears a temporary lamp map. During LoadingVars the converter reads the original XML def text and remembers the assigned old color for the loaded building.
3. At PostLoadInit it finds the same building's CompGlower and combines hue and saturation from the remembered color with HSV brightness from the current glower color. The new def can therefore retain its brightness behavior and the old visual color.

**Exceptions and recovery**  No color is applied when there is no recorded old name or no glower. A save whose environment is treated as identical bypasses PostExposeData compatibility work.

**Evidence**  `BackCompatibility.PreLoadSavegame, BackCompatibility.PostExposeData, BackCompatibilityConverter_Universal.BackCompatibleDefName, BackCompatibilityConverter_Universal.PreLoadSavegame, BackCompatibilityConverter_Universal.PostExposeData, BackCompatibilityConverter_Universal.SaveLampColor, BackCompatibilityConverter_Universal.ApplyLampColor, Thing.ExposeData`

[Trace in browser](../Web/chains.html#90.07) · [BackCompatibility.PreLoadSavegame](../Web/index.html#lookup=BackCompatibility.PreLoadSavegame) · [BackCompatibility.PostExposeData](../Web/index.html#lookup=BackCompatibility.PostExposeData) · [BackCompatibilityConverter_Universal.BackCompatibleDefName](../Web/index.html#lookup=BackCompatibilityConverter_Universal.BackCompatibleDefName) · [BackCompatibilityConverter_Universal.PreLoadSavegame](../Web/index.html#lookup=BackCompatibilityConverter_Universal.PreLoadSavegame) · [BackCompatibilityConverter_Universal.PostExposeData](../Web/index.html#lookup=BackCompatibilityConverter_Universal.PostExposeData) · [BackCompatibilityConverter_Universal.SaveLampColor](../Web/index.html#lookup=BackCompatibilityConverter_Universal.SaveLampColor) · [BackCompatibilityConverter_Universal.ApplyLampColor](../Web/index.html#lookup=BackCompatibilityConverter_Universal.ApplyLampColor) · [Thing.ExposeData](../Web/index.html#lookup=Thing.ExposeData)

[[RW 40 - Persistence#40.06|Related investigation 40.06 · Test autosaves, backups and version migration on copies]]

## 90.08

- [x] **How does an old biosculpter save handle a pawn waiting to enter versus one inside?**

1. The universal converter reaches PostLoadInit for a game whose recorded build is below 3156.
2. It ends loaded carry-to-pod and enter-pod drivers with Incompletable. For a building with CompBiosculpterPod it checks whether Occupant exists.
3. An empty pod has currentCycleKey cleared. An occupied pod is exempt from that cycle-clear branch. Both get autoLoadNutrition set true.

**Exceptions and recovery**  The migration leaves job and occupancy decisions separate. On build 3156 or later, this universal branch does not run. The branch itself does not reset the occupied pod's cycle key.

**Evidence**  `BackCompatibilityConverter_Universal.PostExposeData, BackCompatibilityConverter_Universal.BiosculpterReworkBackCompat, CompBiosculpterPod.ClearCycle, JobDriver.EndJobWith`

[Trace in browser](../Web/chains.html#90.08) · [BackCompatibilityConverter_Universal.PostExposeData](../Web/index.html#lookup=BackCompatibilityConverter_Universal.PostExposeData) · [BackCompatibilityConverter_Universal.BiosculpterReworkBackCompat](../Web/index.html#lookup=BackCompatibilityConverter_Universal.BiosculpterReworkBackCompat) · [CompBiosculpterPod.ClearCycle](../Web/index.html#lookup=CompBiosculpterPod.ClearCycle) · [JobDriver.EndJobWith](../Web/index.html#lookup=JobDriver.EndJobWith)

[[RW 40 - Persistence#40.06|Related investigation 40.06 · Test autosaves, backups and version migration on copies]]

## 90.09

- [x] **How does an old quest's saved remaining time become today's acceptance deadline?**

1. Quest.ExposeData reads the current acceptanceExpireTick field with default minus one. The converter named 1_5 applies to major 1 saves through minor 5 and to major 0 saves.
2. During LoadingVars the converter separately reads the old ticksUntilAcceptanceExpiry field with minus one as its default. A nonnegative value is added to GenTicks.TicksGame as seen at conversion.
3. That sum replaces the quest's stored deadline. The current quest's remaining time getter subtracts the current game tick and clamps the result at zero, unless the deadline is the minus-one sentinel.

**Exceptions and recovery**  A missing legacy field leaves the current-format deadline untouched. A legacy value of zero maps to the conversion-time tick rather than the minus-one sentinel. This is a load conversion rule, independent of the active quest part's own timers.

**Evidence**  `Quest.ExposeData, Quest.get_TicksUntilExpiry, BackCompatibilityConverter_1_5.AppliesToVersion, BackCompatibilityConverter_1_5.PostExposeData, BackCompatibility.PostExposeData, Scribe_Values.Look`

[Trace in browser](../Web/chains.html#90.09) · [Quest.ExposeData](../Web/index.html#lookup=Quest.ExposeData) · [Quest.get_TicksUntilExpiry](../Web/index.html#lookup=Quest.get_TicksUntilExpiry) · [BackCompatibilityConverter_1_5.AppliesToVersion](../Web/index.html#lookup=BackCompatibilityConverter_1_5.AppliesToVersion) · [BackCompatibilityConverter_1_5.PostExposeData](../Web/index.html#lookup=BackCompatibilityConverter_1_5.PostExposeData) · [BackCompatibility.PostExposeData](../Web/index.html#lookup=BackCompatibility.PostExposeData) · [Scribe_Values.Look](../Web/index.html#lookup=Scribe_Values.Look)

[[RW 40 - Persistence#40.06|Related investigation 40.06 · Test autosaves, backups and version migration on copies]]

