# How incidents get picked

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/events.html)

An event definition is an offer to try something, not a calendar appointment. The storyteller schedules attempts. The incident worker then checks whether the specific map, faction, pawns and locations let it happen.

## Attempts, weights and execution

- A storyteller component runs its own timing rule. A mean time between events (MTB) component checks on a schedule and may not produce an event on that check.
- It builds incident parameters for its category, including target and points, then filters to usable definitions.
- The eligible incidents are selected. Category weights, points, target conditions and definition checks can rule one out or change its relative chance.
- Execution does another feasibility check. A failed event can stop here, even after selection.
- Some events choose a location, faction or victim during execution. For a raid, generation of a faction group and a valid arrival location are additional steps.

MTB is an average waiting time across repeated random trials. “1 day MTB” does not mean “one event every day”. Each event can also need different eligibility conditions.

StorytellerComp_CategoryMTB.MakeIntervalIncidents · StorytellerComp.TrySelectRandomIncident / UsableIncidentsInCategory · IncidentDef.Worker · IncidentWorker.CanFireNow / TryExecute

## Disease visits selected pawns

Human disease incidents need at least one potential victim. The worker samples a rounded fraction of that eligible list. Core human disease definitions use a fraction from 0.2 to 0.5. It clamps the result to at least one and at most the disease’s victim cap. It then randomizes who receives the condition.

If 10 potential victims qualify, the raw fraction gives 2 to 5. A one-victim cap reduces this to one. With 2 eligible victims, a rounded fraction below one is clamped upward to one. The incident can still fail if applying conditions produces no victims and no blocked-condition explanation.

Incidents_Map_Disease.xml · IncidentWorker_DiseaseHuman.ActualVictims / TryExecuteWorker · IncidentWorker_Disease.CanFireNowSub

## Infestation points become tunnels

Base infestation requires the general incident checks, an insect faction and fewer than 30 spawned hives on the map. It also needs a valid infestation cell. After a point curve, the worker makes at least one tunnel, using randomized rounding after division by 220. The placement utility rejects unsuitable cells.

The multiplier drops linearly from 0.7 at zero points to 0.45 at 5,000. At 500 points the multiplier is 0.675. That gives 337.5 / 220 = 1.534. The fractional part is the chance of rounding up, so the request is for two tunnels about 53.4% of the time and one otherwise. At 1,000 points the result is 650 / 220 = 2.955, about a 95.5% chance of three. Placement and insect count are separate.

IncidentWorker_Infestation.TryExecuteWorker · Verse.GenMath.RoundRandom

Incidents_Map_Threats.xml · IncidentWorker_Infestation.CanFireNowSub / TryExecuteWorker · InfestationCellFinder.TryFindCell / InfestationUtility.SpawnTunnels

## Manhunters use different checks

A manhunter pack selects an animal kind compatible with the event point budget. It also needs a valid entry cell. The selected animal count comes from the incident point budget and kind. Spawned animals are set to leave after a random 60,000 to 120,000 ticks, unless other state changes them first. The count is separate from the 1.35-day storyteller component interval for the broad random event category.

IncidentWorker_AggressiveAnimals.CanFireNowSub / TryExecuteWorker · AggressiveAnimalIncidentUtility.TryFindAggressiveAnimalKind / GetAnimalsCount / GenerateAnimals

## Visitors can carry a small trader

Neutral visitor generation resolves a faction and creates a peaceful pawn group. The visitor worker checks the resolved group before making a lord and spawning the pawns. It then makes a separate random check. On 75% of successful visitor executions it tries to turn a pawn into a small trader. A faction without eligible visitor trader kinds can prevent that conversion. A group arriving does not guarantee trade stock.

IncidentWorker_VisitorGroup.TryExecuteWorker / TryConvertOnePawnToSmallTrader · TraderKindDef.CalculatedCommonality

## Global random events have gates

The Random storyteller’s main component checks a mean interval of 1.35 days. It assigns categories their own weights. The component also defines a minimum of one day passed and separate category timing rules. When an event with points is picked, its point multiplier is randomly between 0.5 and 1.5. This changes incident budget. It does not bypass the incident worker’s local checks or guarantee an enemy raid.

Storyteller/Storytellers.xml · StorytellerComp_RandomMain · StorytellerComp_CategoryMTB · StorytellerComp_CategoryMTBByBiome

## Trace a failed event

Start with the storyteller and component. Check its category and target. Read the incident definition’s eligibility fields. Then follow the worker’s CanFireNowSub and TryExecuteWorker checks. For a disease inspect the victim list. For an infestation inspect hive count and valid cells. For a visitor inspect faction stock and group generation. For a raid inspect pawn budget and arrival cell.

These findings are static code paths in RimWorld 1.7.5041 rev1065. They describe representative incident families, not every DLC, mod or live map. Random selection weights are not daily probabilities. No save was run.
