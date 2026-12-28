# Enemy groups

<!-- chains start -->
**Follow the simulation**

- [[RW 95 - Raids, endings, audio and randomness#95.01|95.01 · Who takes over a sapper raid when its specialists disappear?]]
- [[RW 95 - Raids, endings, audio and randomness#95.02|95.02 · Why might a destructive breacher be assigned to guard someone else?]]
- [[RW 95 - Raids, endings, audio and randomness#95.03|95.03 · Can a player block siege placement with an unbuilt blueprint?]]
- [[RW 95 - Raids, endings, audio and randomness#95.04|95.04 · Does twice the siege budget guarantee twice as many guns?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - enemies|Related chapter]] · 9 of 9 resolved

## 11.01

- [x] **Trace raid points into factions, pawn kinds and equipment**

The raid worker resolves faction, strategy, arrival and point adjustments. Faction group generation then spends the adjusted budget using available pawn kinds, with equipment generated for those pawn kinds.

Enemy raid generation resolves strategy and arrival mode before group instantiation. The faction group worker uses the adjusted points, so equal starting points can produce distinct budgets and pawn definitions across strategies. After resolving the arrival and strategy, adjusted points multiply by the arrival curve, then evaluate the strategy curve on that changed value. Age restriction and planet-layer factors follow. The floor is 105% of strategy minimum points. Pawn-group selection filters eligible costs against both the remaining budget and per-option caps, so the budget need not be spent exactly.

**Sources**  
IncidentWorker_Raid.TryGenerateRaidInfo / AdjustedRaidPoints · PawnGroupMakerUtility.GeneratePawns · PawnGenerator.GeneratePawn  
IncidentWorker_Raid.TryExecuteWorker, IncidentWorker_RaidEnemy.ResolveRaidStrategy, PawnGroupMakerUtility.GeneratePawns, IncidentWorker_Raid.TryGenerateRaidInfo, AdjustedRaidPoints, PawnGroupMakerUtility.GetOptions, ChoosePawnGenOptionsByPoints

**Resolved** · Traced

## 11.02

- [x] **Compare entry modes and edge selection**

Arrival mode has its own spawn resolver. Edge walk-in and center drop are separate workers with distinct selection paths before pawns can receive group duties.

Edge walk-in can pick an edge relative to the first supplied attack target. Otherwise it tries a walkable edge respecting roof policy and falls back to a random entry finder. Center drop has a separate 40% branch involving powered orbital beacons. Edge arrival tries a walkable edge cell that can reach the first attack target without crossing closed doors. The roof limit depends on the map tile. If this fails it can fall back to a random qualifying edge or regular entry search. Individual pawns spawn near the center within radius eight. Center drop usually sets a 520-tick opening delay, may choose a powered orbital beacon drop spot for non-mechs, and changes actual arrival mode to EdgeDrop if it cannot find a close center.

**Sources**  
PawnsArrivalModeWorker_EdgeWalkIn.TryResolveRaidSpawnCenter · PawnsArrivalModeWorker_CenterDrop.TryResolveRaidSpawnCenter  
PawnsArrivalModeWorker_EdgeWalkIn.TryResolveRaidSpawnCenter, PawnsArrivalModeWorker_CenterDrop.TryResolveRaidSpawnCenter, PawnsArrivalModeWorker_EdgeWalkIn.TryResolveRaidSpawnCenter, Arrive, PawnsArrivalModeWorker_CenterDrop.TryResolveRaidSpawnCenter

**Resolved** · Traced

## 11.03

- [x] **Follow assault, staging, sapper, breacher and siege transitions**

A raid strategy constructs a lord graph. Sappers can transition to ordinary assault after losing fighting sappers. Siege setup holds defenders for 450 ticks before the construction and bombardment sequence.

The sapper-specific transition uses Trigger_NoFightingSappers and a distinct give-up window from ordinary assault. A siege follows a different graph, so loss of a sapper and loss of a siege builder have separate control paths. When a sapper pawn is lost the graph re-enters the sapper toil and updates duties, with a transition to ordinary assault if no fighting sappers remain. Siege travels toward its site until TravelArrived or 5,000 ticks. NoBuilders, NoArtillery, pawn harm at the threshold, 30% losses or a 1.5–3 day timeout make it switch from siege to assault, which is distinct from departing after hostility ends.

**Sources**  
RaidStrategyWorker_ImmediateAttackSappers.MakeLordJob · Trigger_NoFightingSappers · RaidStrategyWorker_Siege.MakeLordJob · LordToil_Siege  
LordJob_AssaultColony.CreateGraph, LordJob_Siege.CreateGraph, LordJob_AssaultColony.CreateGraph, LordToil_AssaultColonySappers.UpdateAllDuties, LordJob_Siege.CreateGraph

**Resolved** · Traced

## 11.04

- [x] **Test traps, chokepoints and alternate paths**

Assault AI can use an avoid grid that includes a fraction of trap locations. Sappers and breachers can instead create paths through blockers via their own strategy behaviors.

Allowing avoidance changes path cost while a breacher can seek barriers as targets under its own duty. An expensive cell and a forbidden or impassable cell have different eligibility consequences. A dedicated breaching lord constructs a path through destroyable things with base blocked-wall and door tuning 20 and additive 0.015 per hit point. Its custom grid also adds offsets to destroyable edifices, an extra natural-wall cost, variable noise and a 600 penalty on fogged rooms containing dormant pawns, hives or ancient cryptosleep caskets. It projects a walking margin around the breach path and refreshes assignments when the selected goal is reached. Route comparisons require this grid, not just ordinary assault distance. Sappers choose a raid destination and assign capable sappers with escorts. If there are at least two pawns and no preferred sapper, the best eligible backup by Mining can take the duty. Breachers build a distinct breach path with width and walk margin driven by group size, refresh duties every 300 ticks and dirty their path grid when buildings change. Avoid-grid costs and direct destructive routing are different mechanisms.

**Sources**  
LordJob_AssaultColony.CreateGraph · LordToil_AssaultColonySappers · RaidStrategyWorker_ImmediateAttackBreaching  
AvoidGrid.Regenerate, LordToil_AssaultColony.UpdateAllDuties, JobGiver_AIBreaching.TryGiveJob, BreachingGrid.CreateBreachPath, CustomTuning, LordToil_AssaultColonyBreaching.UpdateAllDuties, Notify_ReachedDutyLocation, LordToil_AssaultColonySappers.UpdateAllDuties, LordToil_AssaultColonyBreaching.UpdateAllDuties, LordToilTick, Notify_BuildingSpawnedOnMap

**Resolved** · Traced

## 11.05

- [x] **Track group focus, defenders and reinforcements**

A lord supplies shared duties. Enemy search can constrain candidates by the assigned duty focus and radius. Siege defender setup and artillery resupply are separately managed group work.

Group duties are assigned by a LordToil to individual pawns. Siege attacker work and resupply are distinct from applying the shared target focus, so a support pawn can be under the same lord and choose a different task. Adding a pawn to an existing siege lord refreshes duties immediately. Allocation preserves existing builders and fills eligible vacancies. Every 500 game ticks it checks artillery existence, then counts supplies within 20 cells. Below four health-harming shells, it chooses a permitted shell def and drops six. Below five survival meals it drops 12. Nonclassic mortars get missing barrels when local stock and loaded barrels fall below mortar count. No artillery emits a memo that turns siege into ordinary assault. Siege first assigns everyone Defend for 450 ticks. Later its builder target is rounded from available pawn count and the sampled builder fraction, at least one and at least the number of qualifying friendly interaction buildings in range. It keeps existing builders, chooses additional eligible builders randomly, and gives everyone else Defend at the siege-center duty radius. Zero builders emits NoBuilders.

**Sources**  
AttackTargetFinder.BestAttackTarget · LordToil_Siege · LordToil.UpdateAllDuties  
LordToil_Siege.UpdateAllDuties, LordToil.UpdateAllDuties, AttackTargetFinder.BestAttackTarget, Lord.AddPawnInternal, LordToil_Siege.UpdateAllDuties, LordToilTick, DropSupplies, LordJob_Siege.CreateGraph, LordToil_Siege.UpdateAllDuties, SetAsBuilder, SetAsDefender

**Resolved** · Traced

## 11.06

- [x] **Trigger kidnapping, burning, theft and retreat**

Kidnapping and theft are gated transitions in the assault graph. A qualifying victim or valuable thing can move the group into a carrying-and-cover duty. Retreat has other independent triggers.

The assault graph adds independent candidate triggers for a kidnap victim and high-value things. It also includes the player-hostility transition, so faction goodwill changing mid-raid can bypass the loot branches. Kidnap checks every 120 ticks after more than 300 ticks without harm, cycling one eligible raider and seeking a victim within eight cells outside dangerous combat. Theft uses the same cadence and harm delay and tests local market value above its threshold. Kidnap cover changes phase after 1,200 ticks. Theft also requires no recent harm. Burning is an individual job: trashing can ignite flammable plants, or can choose ignition for a suitable non-door target with an available verb and no vacuum after the earlier attack branch.

**Sources**  
LordJob_AssaultColony.CreateGraph · Trigger_KidnapVictimPresent · Trigger_HighValueThingsAround · LordToil_KidnapCover · LordToil_StealCover  
LordJob_AssaultColony.CreateGraph, Trigger_KidnapVictimPresent.ActivateOn, Trigger_HighValueThingsAround.ActivateOn, Trigger_KidnapVictimPresent.ActivateOn, Trigger_HighValueThingsAround.ActivateOn, LordJob_Kidnap.CreateGraph, LordJob_Steal.CreateGraph, TrashUtility.TrashJob, JobDriver_Ignite.MakeNewToils

**Resolved** · Traced

## 11.07

- [x] **Capture leader loss and casualty thresholds**

The lord graph can transition on pawn loss or a fraction of colony damage. Map exitability can gate retreat, and the regular timeout is randomized between 26,000 and 38,000 ticks where enabled.

A damage-based retreat trigger draws a threshold between 25% and 35% and has a 900-tick parameter, with the map-exitable filter attached. Pawn loss also supplies its own trigger in the graph. The ordinary human assault timeout is 26,000–38,000 ticks. Sappers and breachers use 33,000–38,000. A separate map-exitable transition can trigger after 25–35% colony damage and a 900-point minimum. Generic lord panic flee requires a nonplayer faction with autoFlee, permission from the lord job and a map that can ever be exited. Its threshold uses a seeded faction-specific fraction of pawn losses. The violent-loss counter counts incapacitations, deaths and captures without a special leader multiplier in that counter.

**Sources**  
LordJob_AssaultColony.CreateGraph · Trigger_PawnLost · Trigger_FractionColonyDamageTaken · TriggerFilter_MapExitable  
LordJob_AssaultColony.CreateGraph, Trigger_FractionColonyDamageTaken.ActivateOn, LordJob_AssaultColony.CreateGraph, Lord.Notify_PawnLost, Trigger_FractionPawnsLost, TriggerFilter_MapExitable.AllowActivation

**Resolved** · Traced

## 11.08

- [x] **Test raid termination and stranded attackers**

An exit toil gives the group a route off map, with map exitability guarding some incoming transitions. Switching to exit duty and successfully despawning are separate outcomes.

Map exitability filters the timeout and fraction-damage retreat triggers before an exit toil can run. A stranded attacker with a stale path must yet pass job and map exit checks after that state change. Ordinary retreat assigns ExitMapBest at Jog, disables digging for that toil and interrupts jobs. The job giver still needs an exit destination and returns no job if it cannot find one. A successful ground exit order is Goto with exitMapOnArrival set, so choosing retreat is different from despawning. Map CanEverExit gates some transitions, while actual edge reachability gates a pawn's route.

**Sources**  
LordToil_ExitMap · TriggerFilter_MapExitable · LordJob_AssaultColony.CreateGraph  
LordJob_AssaultColony.CreateGraph, TriggerFilter_MapExitable, LordToil_ExitMap.UpdateAllDuties, LordToil_ExitMap.UpdateAllDuties, JobGiver_ExitMap.TryGiveJob, JobGiver_ExitMapBest.TryFindGoodExitDest, RCellFinder.TryFindBestExitSpot

**Resolved** · Traced

## 11.09

- [x] **Compare insect, mechanoid and human groups**

Humans, insects and mechs can reach attacks through distinct incident and lord workers. The ordinary human assault graph has flee and loot branches that should be checked per faction rather than generalized.

Pawn kinds and colony attack behavior are selected at different steps. Infestation's hive-spawn incident has its own spawn path, while a faction group raid goes through a raid worker and may supply mechanoid or human pawn kinds under that strategy. A standard infestation checks for an insect faction, fewer than 30 existing hives and a valid infestation cell. It scales its budget and creates at least one tunnel at about 220 adjusted points each. A tunnel's assault route can create an insect lord with timeout/flee disabled. Humanlike-only kidnapping, stealing and timeout transitions in the generic assault graph do not apply to Core insect or mech factions. Mech assault adds a game-ending exit trigger and the Core mech faction disables generic auto-flee.

**Sources**  
IncidentWorker_RaidEnemy · IncidentWorker_Infestation · LordJob_AssaultColony · faction XML, IncidentWorker_RaidEnemy.FactionCanBeGroupSource  
IncidentWorker_Infestation.TryExecuteWorker, IncidentWorker_Raid.TryExecuteWorker, IncidentWorker_RaidEnemy.FactionCanBeGroupSource, IncidentWorker_Infestation.CanFireNowSub, TryExecuteWorker, TunnelHiveSpawner, LordJob_AssaultColony.CreateGraph, Factions_Hidden.xml

**Resolved** · Traced

