# Expansion combinations

<!-- chains start -->
**Follow the simulation**

- [[RW 54 - Expansion interactions#54.08|54.08 · Does Anomaly ghoul infusion erase Biotech genes or displace Ideology and Royalty state?]]
- [[RW 70 - Expansion devices and rescue#70.04|70.04 · What happens to a Biotech ripscanner occupant when Odyssey moves the occupied building?]]
- [[RW 81 - Expansion encounters#81.10|81.10 · What happens to a fleshmass source's network if the source leaves on an Odyssey gravship?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - scripts|Related chapter]] · 7 of 7 resolved

## 34.01

- [x] **Diff Core alone, individual packs and all packs**

Applying the top-level dependency checks to named, non-abstract XML declarations gives 6,328 for Core and 13,435 with all packs. Single additions give 7,038 for Royalty, 8,330 for Ideology, 7,677 for Biotech, 7,771 for Anomaly and 7,913 for Odyssey. These are source counts before inheritance and implied definitions.

**Sources**  
LoadedModManager.ParseAndProcessXML, ModLister.AllModsActiveNoSuffix, ModLister.AnyModActiveNoSuffix, pack-diff.csv

**Resolved** · Traced

## 34.02

- [x] **Resolve patch order, inherited definitions and absent dependencies**

The installed patch files contain 23 replacements, three attribute changes and three additions. Royalty changes the Core PowerClaw parent to BodyPartProstheticMakeableBase and adds SpecializedLimbs research before inheritance resolves. A list of new items alone misses this recipe change.

**Sources**  
LoadedModManager.LoadAllActiveMods, LoadedModManager.ApplyPatches, Recipes_Prosthetics.xml

**Resolved** · Traced

## 34.03

- [x] **Test ideology rules on genes, children and nonhuman pawns**

Genes have separate endogenous and xenogenic lists and can be overridden. Ideology ritual role assignment independently tests pawn eligibility and attendance.

Gene overrides alter the active gene set within the pawn. Ritual assignment receives the pawn and its own role and attendance filters. A xenogenic override can leave a pawn's ritual eligibility unchanged if the role's predicates remain unchanged. A concrete cross-pack precept gate exists in Odyssey fishing. The zone's prioritized work menu sends a SlaughteredFish history event with the pawn as Doer and disables fishing if the ideology vetoes it. Only after that does the menu check whether Fishing work is disabled. A Biotech juvenile cannot fill the Ideology funeral speaker role because its definition disables child assignment and the role checks developmental stage. The sacrifice-animal role instead requires a true animal in the player faction with body size at least 0.8, so a nonhuman mech cannot fill it. Ordinary gene overrides change active effects without changing the nominal gene definition. Where a gene changes a value a role checks, the resolved pawn stat still matters. Odyssey fishing separately records SlaughteredFish with a pawn Doer and the Ideology history veto can block that work. Ideology TreeConnection has one required connector role, disallows children, and requires PlantCutting. The role inherits the colonist filter, which rejects nonhumanlike, prisoner, incompatible work type and disabled skill as applicable. The connector then checks same-ideology membership when required by the precept, active PsychicSensitivity greater than zero, and absence of the recent ConnectedTreeDied memory. Biotech PsychicAbility_Deaf forces PsychicSensitivity trait degree −2. The trait applies a −1 sensitivity offset, so a standard 1.0-sensitivity adult carrying that active gene and no compensating modifiers reaches zero and fails this Ideology ritual. The test reads the pawn's resolved stat, so a conflicting override or a compensating modifier can change the result. The sacrifice animal role is different: it requires an actual animal, minimum body size 0.8 and player faction. A mech does not qualify merely because it is nonhuman.

**Sources**  
Pawn_GeneTracker.AddGene / CheckForOverrides and RitualRoleAssignments.TryAssign / CanParticipate  
Pawn_GeneTracker.CheckForOverrides / RitualRoleAssignments.TryAssign / CanParticipate / Zone_Fishing.GetFloatMenuOptions / HistoryEvent.Notify_PawnAboutToDo_Job, Ritual_Behaviors.xml, RitualRole.AppliesIfChild, RitualRoleAnimal.AppliesToPawn, Pawn_GeneTracker.CheckForOverrides, Zone_Fishing.GetFloatMenuOptions, Ritual_Behaviors.xml, RitualRole.AppliesIfChild, RitualRoleColonist.AppliesToPawn, RitualRoleColonistConnectable.AppliesToPawn, GeneDefs_Spectrum.xml, Traits_Spectrum.xml, Pawn_GeneTracker.CheckForOverrides, RitualRoleAnimal.AppliesToPawn

**Resolved** · Traced

## 34.04

- [x] **Trace royal roles with ideology restrictions**

Royal title requirements are properties of the title. Ideology ritual assignment evaluates eligibility independently by role and selected pawns.

A pawn can satisfy a royal title's apparel requirement and still fail a ritual role's separate eligibility check. Combining the requirements needs the actual title, precept and equipped apparel checks. Acquiring a title does not automatically assign a ritual role. A royal with a title listing required apparel disables non-title apparel requirements in ApparelUtility. This includes a role's apparel requirements, but does not remove the role itself. Ideological nudity and the Nudist trait suppress apparel requirements before the title precedence branch. The funeral's tagged moralist check independently tests same ideology and player faction, so a pawn can hold the relevant royal title and remain ineligible to speak.

**Sources**  
RoyalTitleDef, Pawn_RoyaltyTracker and RitualRoleAssignments.TryAssign  
RoyalTitleDef / Pawn_RoyaltyTracker / RitualRoleAssignments.TryAssign, ApparelUtility.IsRequirementActive, Precept_Role, RoyalTitles_Empire.xml, RitualRoleTag.AppliesToRole, Ritual_Behaviors.xml

**Resolved** · Traced

## 34.05

- [x] **Move mechs, prisoners, animals and contained entities on ships where allowed**

Ship collection tests each object on connected cells using bringAlongOnGravship and object exclusions. It checks goodwill impact separately after collection.

An object touching a ship cell is included only when the cell is its own Position. Ethereal things are excluded except blueprints and frames. Captured pawn goodwill is evaluated after collection by iterating the ship's included pawns. Pawn collection saves rotation and drafted state. It tries to drop a carried item near the pawn and only adds the result if the result survives and passes ship inclusion. Kidnapping excludes colony prisoners and slaves, controlled pawns and hostile or factionless pawns. A friendly non-player pawn on valid substructure can instead incur a goodwill change. Mechs, prisoners and animals on valid ship cells use the common Pawn inclusion rule and are not filtered by those categories. Launch counts kidnapped nonhostile foreign pawns separately at −10 base goodwill per qualifying pawn, excluding player-controlled pawns, prisoners and slaves. Contained entities follow the selected holding platform: GenerateGravship calls PreSwapMap to mark the building in transit before despawn. Building_HoldingPlatform explicitly avoids ejecting while marked, and serializes its inner ThingOwner. A platform left off the valid hull is not moved by this path.

**Sources**  
RimWorld.Planet.Gravship.CopyCellContents / ShouldBringOnGravship / CheckAffectedGoodwill  
Gravship.ShouldBringOnGravship / AddThing / CheckAffectedGoodwill / Gravship.AddThing / GravshipUtility.ConsideredKidnapped / Gravship.CheckAffectedGoodwill, Gravship.CopyCellContents, Gravship.CheckAffectedGoodwill, GravshipUtility.ConsideredKidnapped, GravshipUtility.GenerateGravship, Thing.PreSwapMap, Building_HoldingPlatform.DeSpawn, Building_HoldingPlatform.ExposeData

**Resolved** · Traced

## 34.06

- [x] **Check quest eligibility on orbital, temporary and mobile maps**

The common quest map node rejects pocket maps, rejects orbital maps unless space is allowed, and applies layer lists. A fallback draw chooses eligible player home maps with free colonists.

A root with canBeSpace enabled still rejects an orbital map if its valid tile is blacklisted. Pocket maps are always rejected by this node. Turning mustBeInfestable on separately requires a viable infestation cell even on a suitable layer. When the generic node must choose a map, it restricts the pool to acceptable player homes. The preferred free-colonist count is at least one. It tries a random qualifying home and falls back to any acceptable home with a free colonist. A requested minimum of four can therefore still yield a two-colonist home. A slate-provided existing map is separately checked for acceptability before this search. Natural selection requires CanRun on the incident target and positive root weighting, with the script's allowed layers checked separately from the quest's map nodes. The default GetMap accepts a passed nonhome map if eligible but rejects pocket maps. Fallback chooses eligible player homes and uses preferred colonist count as a priority. Orbital Fugitive opts into space and separately requests a generated site on the Orbit layer, 2–8 orbital tiles away. Generic Root_Site first reads a slate map, then may use a random player tile excluding caravans, then a random surface tile as origin. Its site layer can differ from the origin if permitted by its own whitelist and same-or-adjacent requirement. This establishes a site-generation path distinct from a colony-map draw. A moving gravship is a WorldObject and cannot supply a Map to GetMap. After landing, retargeting considers suitable player homes first, then suitable loaded maps containing a player grav engine, including temporary maps that need not be home maps. A caller-supplied nonhome map can pass QuestNode_GetMap if it satisfies the normal acceptance predicate. The fallback, in contrast, only samples player-home maps, first meeting the preferred colonist count and then with any free colonist. Pocket maps always fail this node, and valid orbital maps require canBeSpace with compatible layer filters. The in-flight Gravship is a WorldObject, so it cannot satisfy this Map-typed slate node. Storyteller targets list loaded maps, player-controlled caravans and world separately.

**Sources**  
RimWorld.QuestGen.QuestNode_GetMap.IsAcceptableMap / TryFindMap  
QuestNode_GetMap.IsAcceptableMap / TryFindMap, QuestNode_GetMap.TryFindMap, QuestNode_GetMap.IsAcceptableMap, NaturalRandomQuestChooser.ChooseNaturalRandomQuest, QuestScriptDef.CanRun, QuestScriptDef.CanQuestOccurOnTile, QuestScriptDef.TryFindNewSuitableMapParentForRetarget, QuestNode_GetMap.TestRunInt, QuestNode_GetMap.TryFindMap, QuestNode_Root_Site.TryGetLayer, QuestNode_Root_Site.TryFindSiteTile, Script_OrbitalFugitive.xml, RimWorld.Planet.Gravship, QuestNode_GetMap.TestRunInt, QuestNode_GetMap.TryFindMap, QuestNode_GetMap.IsAcceptableMap, Gravship, Storyteller.AllIncidentTargets

**Resolved** · Traced

## 34.07

- [x] **Test simultaneous events with competing faction and map requirements**

The storyteller interval iterates potential incidents. Each execution rechecks CanFireNow then updates the incident target's StoryState only after a successful execution.

For incidents iterated in one storyteller pass, the second CanFireNow runs after the first TryFire returns. State changes from a successful first event can invalidate the later contender. A failed execution does not add a target story-history entry. Randy's orbital branch requires two days since the global LastIncidentTick even when that last incident fired on another map. Thus in the same iterator pass a successful surface attempt can suppress a later orbital attempt. A failed surface execution leaves the global timestamp unchanged. Other incident cooldowns use the target-local history and optional linked defs, so they need not suppress the same incident on different maps. Raid faction and spawn location are resolved by the worker at execution.

**Sources**  
Storyteller.StorytellerTick / TryFire  
Storyteller.StorytellerTick / TryFire, Storytellers.xml, Storyteller.MakeIncidentsForInterval, Storyteller.TryFire, StorytellerComp_RandomMain.MakeIntervalIncidents, IncidentWorker.FiredTooRecently, IncidentWorker_Raid.TryGenerateRaidInfo

**Resolved** · Traced

