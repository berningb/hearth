# How hostile groups change plans

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/enemies.html)

Enemies share a group controller called a lord. It gives each pawn a duty and changes the group’s state when triggers fire. The raid strategy chooses the opening plan. Local events can redirect the group toward capture, theft, retreat or another objective.

## Ordinary assault

Attackers get assault duties and seek colony targets. With an avoid grid enabled, the group can avoid a fraction of trap locations. The group does not automatically become an assault on every enemy spawn. Some arrivals have an escort, siege, sapper or breaching job.

## Sappers select a path and work through obstacles

A sapper strategy requires a pawn kind that can sap and selects at least one. The first pawn must qualify as a good or backup sapper. A sapper with a building-destroying weapon can be rejected from the first slot if its weapon prevents it qualifying. The group chooses a raid destination and assigns a mining-capable pawn as sapper where possible. Others receive escort duties near that pawn.

A sapper selects and works toward a destination through the map. This is distinct from simply picking the shortest open corridor. If the group is failing to fight sappers, a graph trigger can switch it to ordinary assault. Sapper attacks time out after roughly 9.2 to 10.6 hours, if the map is exitable.

RaidStrategyWorker_ImmediateAttackSappers.CanUsePawn / MakeLordJob · SappersUtility.IsGoodSapper / IsGoodBackupSapper · LordToil_AssaultColonySappers · Trigger_NoFightingSappers

## Breachers deliberately break a route

The breaching toil updates its work plan every 300 ticks. It starts from a raider’s current cell, chooses a raid destination and builds a path for the group. Breach radius increases from 1 cell at zero raiders to 2 at 120, with interpolation between. It separates pawns into melee attackers, ranged building destroyers, ordinary ranged attackers, escorts and possible solo attackers. Some use weapons against structures. A 20% chance applies to the eligible solo-attack plan.

If a pawn cannot reach the breach start, its task fails that check. Pawn count also changes walk margin, from 2 to 4 across 0 to 60 raiders. This route can go through walls that an ordinary movement path would treat as impassable.

LordToil_AssaultColonyBreaching.LordToilTick / BalanceAndSetDuties · BreachingGrid.CreateBreachPath · BreachingUtility.FindVerbToUseForBreaching

## Sieges bring construction work

A siege strategy needs a faction allowed to siege and excludes animal pawn options. It picks a siege position. Its initial construction budget is a random 20–30% of raid points, with a floor of 60. So a 500-point raid starts with 100–150 points for siege work. That sub-budget builds defenses and the siege job also arranges meal supplies and shells.

The siege group first holds defenders during a 450-tick setup phase. The toil sets artillery shell targets of five per cannon and begins replenishment when the available count falls to four. Builder numbers and meal quantities scale with group size and are randomized from configured ranges.

RaidStrategyWorker_Siege.MakeLordJob / CanUseWith · LordToil_Siege · Buildings and siege settings

## Kidnap and steal after the attack begins

A colony assault graph can leave its attack state when it sees an eligible prisoner target. It can also switch into a theft phase when high-value things are nearby. The transitions are triggers, not promises that an individual attacker completes the act.

Kidnap cover asks for a good victim within eight cells and avoids targets already taken by another raider. The pawn can keep carrying a downed victim while moving under the kidnapping duty.

Steal cover looks within seven cells for a useful item. Already-carried goods become the current target. Other targets are chosen by the stealing utility and similarly tracked to reduce duplicated choices.

LordJob_AssaultColony.CreateGraph · Trigger_KidnapVictimPresent / Trigger_HighValueThingsAround · LordToil_KidnapCover · LordToil_StealCover · KidnapAIUtility / StealAIUtility

## Why they retreat

Humanlike factions with timeout and flee enabled can leave after a randomly chosen 26,000–38,000 ticks of assaulting or breaching. Sappers use 33,000–38,000 ticks. These time limits only transition when the map can be exited. A separate colony-damage trigger chooses 25–35% damage and checks at a 900-tick interval. Losing all pawns can change the state too. A raid reaching its time limit does not guarantee an exit route.

The assault state graph separately responds to prisoner and valuable-item triggers. That is why attackers who stop shooting may be taking a prisoner, gathering loot, or attempting to leave. Watch the group duty and current lord toil alongside the individual pawn job.

LordJob_AssaultColony.CreateGraph · Trigger_PawnLost · Trigger_FractionColonyDamageTaken · LordToil_ExitMap · TriggerFilter_MapExitable

## Limits

Findings use the installed RimWorld 1.7.5041 rev1065. DLC and mods add strategies, triggers, weapons and duties. Code inspection explains the configured rules, but I did not run a raid simulation or measure actual completion times. Point budgets and randomized pawn composition change outcomes.
