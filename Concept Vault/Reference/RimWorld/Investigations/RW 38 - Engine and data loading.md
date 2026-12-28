# Engine and data loading

<!-- chains start -->
**Follow the simulation**

- [[RW 53 - Colony size and simulation cost#53.06|53.06 · What happens when many pawns request paths before the next tick?]]
- [[RW 80 - Interface and settings#80.03|80.03 · Does dragging a mod while searching change its actual load order?]]
- [[RW 80 - Interface and settings#80.04|80.04 · What happens when a saved mod list includes packages missing from this installation?]]
- [[RW 80 - Interface and settings#80.06|80.06 · How does Options discover and save an individual mod's settings panel?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - time|Related chapter]] · 6 of 8 resolved

## 38.01

- [x] **Map initialization order from content packs through game start**

Play-data load clears graphics, loads active packs, copies definitions to global databases, resolves references, generates implied definitions, binds DefOfs, loads controls and bakes textures.

Definition databases must exist before cross-reference resolution and DefOf binding. Input preferences occur later. The startup sequence after loaded content follows the play-data stage before entry constructs a scenario and starts map generation. On the managed path, early reference resolution and early DefOf binding precede implied defs. The second cycle resolves implied references and rebinds DefOfs. Deferred phases load pawn biographies, inject final translations, run startup constructors and bake atlases. New game init selects the player's settlement, generates the map, finalizes it, installs it as CurrentMap, runs post-start scenario callbacks and research, and broadcasts StartedNewGame.

**Sources**  
Verse.PlayDataLoader.DoPlayLoad  
PlayDataLoader.DoPlayLoad / LoadedModManager.LoadAllActiveMods / Root_Play.Init / Game.InitNewGame

**Resolved** · Traced

## 38.02

- [x] **Resolve XML inheritance, references, patches and generated definitions**

Patches run on combined XML before inheritance resolution. The play-data stage resolves ordinary references, produces implied defs and then resolves those references in a second pass.

Royalty sets the Core PowerClaw parent before XmlInheritance resolves. The subsequent recipe-maker research requirement is SpecializedLimbs, so the inherited craftability result differs from adding an unrelated finished definition. Implied defs then receive a later reference pass. Player-buildable ThingDefs produce Blueprint_name and Frame_name with entityDefToBuild pointing to the original definition. A minifiable definition also gets Blueprint_Install_name. These appear in the pre-resolve implied-def pass, before implied cross-reference resolution. Electrical stoves therefore have Blueprint_ElectricStove and Frame_ElectricStove without declarations bearing those names in XML.

**Sources**  
Verse.LoadedModManager.LoadAllActiveMods / ApplyPatches and Verse.PlayDataLoader.DoPlayLoad  
LoadedModManager.LoadAllActiveMods / PlayDataLoader.DoPlayLoad / Recipes_Prosthetics.xml / ThingDefGenerator_Buildings.ImpliedBlueprintAndFrameDefs / NewBlueprintDef_Thing / NewFrameDef_Thing / DefGenerator.GenerateImpliedDefs_PreResolve

**Resolved** · Traced

## 38.03

- [x] **Trace class factories and callbacks missing from static references**

The XML loader resolves named types through loaded assemblies and builds reusable deserializers. Custom-loadable nodes are handled through callbacks, and pawn render nodes discover subclasses dynamically.

A class named in XML can resolve to an external loaded assembly without any direct constructor caller in the method index. Custom loading emits a separate construction and callback sequence. Dynamic render nodes additionally enumerate eligible types. DirectXmlToObjectNew uses the field's type when no Class attribute is present and otherwise resolves the name against all assemblies in the field's namespace context. An unresolved name throws ArgumentException. Custom-loading parser generation requires a parameterless constructor and a discovered LoadDataFromXmlCustom method, then emits construction and a call into that method.

**Sources**  
Verse.DirectXmlToObjectNew.ResolveTypeForNode / EmitIlToCreateCustomLoadable and Verse.PawnRenderTree.InitializeDynamicNodeTypes  
DirectXmlToObjectNew.ResolveTypeForNode / EmitIlToCreateCustomLoadable / PawnRenderTree.InitializeDynamicNodeTypes

**Resolved** · Traced

## 38.04

- [x] **Map component update order and tick intervals**

Map pre-tick covers item availability, hauling updates and path scheduling. Core tick buckets then run before map post-tick, which invokes map component ticks and tile mutator workers.

MapPreTick precedes the increment of ticksGameInt. Bucket work reads the incremented value. MapPostTick then precedes the game component tick, so a map's pre-tick and a game component tick for the same simulation step can report values one apart.

**Sources**  
Verse.TickManager.DoSingleTick and Verse.Map.MapPreTick / MapPostTick  
TickManager.DoSingleTick / Map.MapPreTick / Map.MapPostTick / GameComponentUtility.GameComponentTick

**Resolved** · Traced

## 38.05

- [ ] **Measure hash scheduling, speed settings and pauses**

Rare and long TickList buckets use fixed 250- and 2,000-tick intervals with hash- and modulo-based scheduling. TickManager accumulates elapsed real time and applies speed and pause rules.

A hash ending at remainder 5 for a rare or long interval runs when TicksGame modulo that interval equals 5. Nominal Normal and Fast multipliers are 1 and 3, while Superfast can be 6, 12 when idle, or 18 with no map. Pause yields zero.

**Sources**  
Verse.TickList.BucketOf / Tick and Verse.TickManager.TickManagerUpdate / TickRateMultiplier  
TickList.BucketOf / Tick / TickManager.TickRateMultiplier

**Still open**  
Actual throughput requires runtime frame measurements.

## 38.06

- [ ] **Compare seeded runs and sources of divergence**

A seeded random utility call saves the caller's random state, installs a seed and restores prior state on completion. Ordinary calls share the evolving random state, making call order relevant.

ChanceSeeded saves and restores the caller's random stream around the seeded draw. Repeating that call with the same arguments does not advance the caller stream, while inserting a successful ordinary random draw can alter following decisions. This establishes a source of divergence and leaves first-divergence chronology open.

**Sources**  
Verse.Rand.PushState / PopState / ChanceSeeded / RangeSeeded  
Rand.ChanceSeeded / PushState / PopState

**Still open**  
Compare repeated multi-system runs and save/load paths if future evidence is available.

## 38.07

- [x] **Trace object spawn, despawn, transfer, destruction and cleanup**

Spawn sets up region, lister and grid membership. Despawn unregisters them. Destroy can first despawn and remove selection. Transfer may put a pawn in a world or held state through its own path.

Changing Position on a spawned object de-registers it from region and grids and registers the moved position afterward. Actual despawn additionally removes the tooltip, selection and dynamic drawing registrations. Transfer logic must distinguish a held object from one still registered on the source map. Destroying a held thing notifies its owner. For non-motes the reservation cleanup scans all maps, releasing ordinary and physical interaction reservations, attack target claims when applicable, and designations. Map loss invokes the same cleanup. A mere despawn is distinct, because an item can move into a holder and keep its identity and a job reference.

**Sources**  
Verse.Thing.SpawnSetup / DeSpawn / Destroy and RimWorld.GravshipUtility.AbandonMap  
Thing.Position / DeSpawn / SpawnSetup / GravshipUtility.AbandonMap, Thing.Destroy, Thing.DeSpawn, Thing.Notify_MyMapRemoved, Thing.RemoveAllReservationsAndDesignationsOnThis

**Resolved** · Traced

## 38.08

- [x] **Check which work runs asynchronously and how results rejoin simulation**

Pathfinding completes scheduled jobs before recycling prior job state, then computes work for the new tick. A synchronous path request also forces scheduled completion before taking a current grid snapshot.

Each PathFinderTick completes previously scheduled grid/path jobs, finalizes their recycled data, and only afterward computes and gathers new requests. FindPathNow forces completion too, so a synchronous caller can encounter a barrier even when asking for one pawn's route. The barrier counts both path and grid jobs and gathers their handles before completing scheduled work.

**Sources**  
Verse.PathFinder.PathFinderTick / ForceCompleteScheduledJobs / FindPathNow  
PathFinder.PathFinderTick / ForceCompleteScheduledJobs / FindPathNow

**Resolved** · Traced

