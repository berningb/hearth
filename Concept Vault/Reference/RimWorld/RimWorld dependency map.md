# RimWorld dependency map

[[RimWorld class review]] · [Interactive type map](Web/review.html) · [Direct references](Web/dependencies.csv)

## Decisions that cross systems

### Following and combat

The pursuit radius decides when to walk. The defense radius limits a cast search. Attack claims use a separate perimeter count. These checks answer different questions about the same pawn.

- [[RW 96 - Pursuit and reservations#96.01|96.01]] When does an escort start following again?
- [[RW 96 - Pursuit and reservations#96.06|96.06]] Why can a follower start moving even while close to the leader?
- [[RW 96 - Pursuit and reservations#96.02|96.02]] Where can a defender stand when its charge is carried?
- [[RW 96 - Pursuit and reservations#96.07|96.07]] Does defending a fixed point use the same search center as protecting an escortee?
- [[RW 96 - Pursuit and reservations#96.03|96.03]] When can a shooter stop without looking for better cover?
- [[RW 96 - Pursuit and reservations#96.04|96.04]] Can attack claims exceed the preferred number of attackers?

### Orders and claims

A menu can issue multiple forced orders. Compare best-effort startup claims with a later reservation toil that can end the job.

- [[RW 97 - Haul orders and gestation#97.01|97.01]] Why can one haul command queue several different items?
- [[RW 97 - Haul orders and gestation#97.02|97.02]] What happens when a forced portal loader already carries something else?
- [[RW 96 - Pursuit and reservations#96.05|96.05]] What happens if an ordinary reservation fails midway through work?
- [[RW 97 - Haul orders and gestation#97.03|97.03]] Why can a corpse obsession end at a dining table?

### Tree and gestator work

The tree copies a desired mode after a wait. The gestator constructs a pawn and establishes an overseer relationship before releasing any product.

- [[RW 97 - Haul orders and gestation#97.05|97.05]] When does a dryad tree actually change mode?
- [[RW 97 - Haul orders and gestation#97.04|97.04]] When does a gestated mech acquire its overseer?

### Resurrection

AI target exclusion, driver reservations and ability charges are separate checks. Human resurrection has its own side-effect routine.

- [[RW 98 - Blood and resurrection#98.04|98.04]] How do two resurrectors avoid choosing the same body?
- [[RW 98 - Blood and resurrection#98.05|98.05]] Can a mech spend charges even if revival fails?
- [[RW 100 - Developer actions and state#100.02|100.02]] Does the developer charge control actually offer subtraction?
- [[RW 98 - Blood and resurrection#98.03|98.03]] Does one blindness roll cover both eyes after resurrection?

### Quests and retained state

Generation writes a slate. Active parts can time signals or retain references. A hidden countdown alone does not establish that a delay was disabled.

- [[RW 99 - Quest references and tile rules#99.06|99.06]] Does a successful arithmetic quest preflight calculate the result?
- [[RW 99 - Quest references and tile rules#99.07|99.07]] When is a random quest delay drawn and what can postpone it?
- [[RW 99 - Quest references and tile rules#99.08|99.08]] Does hiding the shuttle countdown stop the timer?
- [[RW 99 - Quest references and tile rules#99.01|99.01]] Can a quest retain a faction reservation after its faction disappears?
- [[RW 99 - Quest references and tile rules#99.02|99.02]] How do missing pawn references affect a restored quest?

### Devourer assault and recovery

Group generation precedes duty assignment. Landing transfers a victim into the holder. Job cleanup compares elapsed ticks with a separate threshold. Body rendering reads the holder.

- [[RW 99 - Quest references and tile rules#99.09|99.09]] Why can a water devourer assault use more than its discounted budget?
- [[RW 98 - Blood and resurrection#98.10|98.10]] What happens if a devourer’s target disappears during the leap?
- [[RW 98 - Blood and resurrection#98.11|98.11]] Can interrupted digestion count as complete before the progress bar ends?
- [[RW 100 - Developer actions and state#100.03|100.03]] What switches the devourer to its closed body graphic?

### Home area and work

Changing a cell mask, adding a zone and performing the job are distinct operations. Automatic expansion can restore cells previously cleared by hand.

- [[RW 100 - Developer actions and state#100.18|100.18]] When can manually erased home cells return?
- [[RW 101 - Path costs, zones and signals#101.02|101.02]] Can adding one zone cell enlarge the home area by more than one cell?
- [[RW 100 - Developer actions and state#100.08|100.08]] Does painting a snow-clearing area remove snow immediately?
- [[RW 96 - Pursuit and reservations#96.20|96.20]] Does clearing the deeper of snow or sand leave the other deposit behind?

### Portal and material orders

The selection dialog changes requests and duties. Job givers and drivers still check reachability, collect materials and handle failed claims.

- [[RW 100 - Developer actions and state#100.12|100.12]] Does accepting the portal dialog move selected pawns at once?
- [[RW 97 - Haul orders and gestation#97.02|97.02]] What happens when a forced portal loader already carries something else?
- [[RW 97 - Haul orders and gestation#97.06|97.06]] How does a forced interaction collect ingredients from multiple stacks?
- [[RW 97 - Haul orders and gestation#97.07|97.07]] Can an explicit interaction component resolve to a different slot?

### Developer selection and labels

A shared virtual method need not select a concrete renderer. Reflection and XML explain other paths without a direct constructor reference.

- [[RW 100 - Developer actions and state#100.13|100.13]] Does the legacy world-label implementation receive the shared mesh callbacks?
- [[RW 100 - Developer actions and state#100.16|100.16]] Can the legacy font setting affect the current world labels?
- [[RW 100 - Developer actions and state#100.15|100.15]] Where are the continuous zoom presets actually selected?
- [[RW 100 - Developer actions and state#100.14|100.14]] How does a planet information tab appear without a direct constructor call?

### Incident and mood

Incident success, map conditions and the personal thought wrapper each impose separate gates.

- [[RW 99 - Quest references and tile rules#99.04|99.04]] Can the aurora incident fire without benefiting every colony?
- [[RW 99 - Quest references and tile rules#99.05|99.05]] Does a successful incident return always mean cargo landed?
- [[RW 96 - Pursuit and reservations#96.09|96.09]] Can an always-active thought be inactive?


## Control flow and callbacks

[Follow a branch](Web/flow.html) · [Member summaries](Web/flow-summary.csv) · [Incoming calls and overrides](Web/callback-map.csv)

The 7,184 source files contain 45,285 extracted method, initializer, local function and lambda graphs across 7,022 classes. The other 162 have no extracted executable graph. Check fields, base classes and XML for them. The graphs contain 270,081 blocks, 64,391 reachable conditional branches and 5,508 recorded finally-region transitions. Of the extracted declarations, 11,957 override a base member.

Use [jump to job target](Web/flow.html#RimWorld.JobGiver_AIJumpToJobTarget) to see how a side effect can precede a null return. Compare [the inspection tab](Web/flow.html#RimWorld.InspectPaneUtility) with [[RW 100 - Developer actions and state#100.05|the open-tab trace]]. The original IL confirms that two shadowed Find references in OpenTab refer to Verse.Find. The analysis qualified those two references in memory. No installed file changed.

Roslyn analyzed decompiled C# against installed metadata. Entry points include local function bodies and initializers. Links to overloaded methods use unique signatures where available. The callback table includes possible base dispatch, including paths where a caller can select a different implementation. Consult the assembly atlas for exact IL. Graphs do not enumerate every implicit exception, reflection target, iterator resume point or engine event.

## XML dispatch that literal class searches missed

The [path-aware XML table](Web/extra-xml.csv) scans 1,676 files without comments. It reproduces all 21,228 earlier distinct binding keys and adds 388 candidate keys. Coverage rises from 3,400 to 3,579 lead types. The table retains 381 ambiguous literals separately. The type browser excludes these ambiguous matches. A candidate is a pre-patch reference and can identify a template or filter.

| XML list | Reader | Consequence |
| --- | --- | --- |
| placeWorkers | BuildableDef.PlaceWorkers | Constructs and caches placement workers on demand. |
| inspectorTabs | WorldObjectDef.ResolveReferences | Resolves shared tabs. See [[RW 100 - Developer actions and state#100.14|planet inspection]]. |
| worldTabs | PlanetLayerDef.PostLoad | Creates tab instances for the layer. |
| worldDrawLayers | PlanetLayer.InitializeLayer | Constructs each draw layer and initializes it against the planet layer. |
| overlayClasses | WeatherWorker constructor | Obtains pooled overlays. See [[RW 99 - Quest references and tile rules#99.18|blood rain]]. |
| specialDesignatorClasses | DesignationCategoryDef.ResolveDesignators | Creates orders. See [[RW 100 - Developer actions and state#100.18|home-area tools]]. |
| whitelistedFloatMenuProviders | FloatMenuOptionProvider.SelectedPawnValid | Filters the current provider by concrete type. See [[RW 100 - Developer actions and state#100.17|ghoul rest]]. |
| customMapComponents | Map.FillComponents | Adds missing generator-specific types. See [[RW 99 - Quest references and tile rules#99.19|undercave collapse]]. |

## Reading the evidence

- [Method routes](Web/method-routes.csv) join incoming and outgoing references for 54,923 methods, including generated and nested methods. Use the token to distinguish overloads.
- [Field routes](Web/field-routes.csv) join writes to possible readers for 27,391 fields in or touched by the review. A read can precede the write or access a different object. Address loads appear separately in the direct references.
- [Branch outlines](Web/decision-routes.csv) contain 317,465 selected source steps. Line numbers refer to the local decompilation. A local assignment can affect a temporary. Check the IL field store before attributing persistence.
- [Component bindings](Web/component-bindings.csv) verify 378 constructor assignments against the literal source line, target ancestry and factory. Of these, 306 have a single assignment and no additional method or property logic in the outline. XML may change configured values.
- [Possible type consumers](Web/type-consumers.csv) record other files and lines using 4,152 unique short names. These are lexical clues for finding type checks and signatures. They do not establish dispatch.
- [Dispatch cases](Web/dispatch.csv) connect 2,152 types to factory or wrapper code. Same-name base tokens are candidates. Check overload and override signatures, inherited defaults and XML patches. The XML references show literal matches before inheritance.

## Shared entry points

### Verse.AI.JobDriver (202)

Job.MakeDriver → JobDriver.SetupToils → JobDriver.Cleanup

The job definition selects a driver and binds pawn and job. Setup assigns each yielded toil an actor, replaces undefined completion with Instant and routes setup exceptions to recovery. Cleanup runs finish actions independently before cleaning a valid current toil.

### Verse.AI.ThinkNode_JobGiver (202)

ThinkNode_JobGiver.TryIssueJobPackage → TryGiveJob

Null yields NoJob. A returned job can receive reporting overrides before the wrapper pairs it with its source node.

### Verse.AI.ThinkNode_Conditional (100)

ThinkNode_Conditional.TryIssueJobPackage → ThinkNode_Priority.TryIssueJobPackage

The test must differ from invert. The first valid child wins. A child exception is logged and the remaining children can still run.

### RimWorld.WorkGiver_Scanner (91)

WorkGiverDef.get_Worker → JobGiver_Work.TryIssueJobPackage

The definition caches the worker. A non-scan job can win first. Scanning separates the target predicate from later job construction on the winning scanner.

### RimWorld.QuestGen.QuestNode (258)

QuestNode.TestRun → TestRunInt / QuestNode.Run → RunInt

An optional callback precedes the test. Test exceptions yield false. Execution has its own exception handler that logs the slate.

### RimWorld.QuestPart (206)

Quest.Notify_SignalReceived / Quest.QuestTick

Global signals bypass the quest prefix check. Listening mode still filters by state. The tick loop invokes enabled activable parts. Each part’s exceptions are isolated.

### RimWorld.ThoughtWorker (222)

ThoughtWorker.CurrentState / ThoughtWorker.CurrentSocialState → ThoughtWorker.PostProcessedState

Failed eligibility supplies inactive before inversion. Inversion turns an inactive result into active stage zero and turns an active result off.

### RimWorld.IncidentWorker (76)

IncidentWorker.TryExecute → TryExecuteWorker → Storyteller.RecordIncidentFired

The no-colonist guard can return true before dispatch. Otherwise tales require success, while incident recording follows either normal worker result.

### Verse.ThingComp (276)

ThingWithComps.InitializeComps → ThingWithComps.PostMake / ThingWithComps.Tick

Construction sets parent, adds and initializes. Failed components are removed. PostMake calls PostPostMake on survivors. Ordinary ticks forward CompTick when invoked.

### Verse.HediffComp (69)

HediffWithComps.InitializeComps → HediffWithComps.PostMake / HediffWithComps.PostTickInterval

Initialization attaches properties and parent. Reverse post-make removes components that throw. Interval callbacks share a severity adjustment applied after the loop.

### RimWorld.AbilityComp (72)

Ability.Initialize / Ability.ApplyEffects

Initialization attaches the parent before initializing and removes failures. For lists of local targets each effect applies per target before the post-application pass.

