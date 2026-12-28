# How a quest becomes a world event

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/quests.html)

Consider a rumor about a stash. The game must find a suitable site, decide what waits there, explain the offer, start a deadline and recognize the player’s arrival. A quest can finish even though a pawn has yet to carry a single item home.

## Choosing an opportunity

Natural selection filters scripts by whether the candidate is a random root and whether it belongs to the population-increasing group being considered. A trial run checks that the target tile and scenario can work. The script tests a copy of its variables so a failed test does not consume the actual generation state.

Weight can drop to zero for insufficient points, settlement age or progress, or because a recent appearance is inside the minimum repeat interval. Point curves and recent appearances can change the remaining weights. A weight of 1 is relative. Against one eligible alternative of weight 3 it would give a 25% chance within that draw.

NaturalRandomQuestChooser.ChooseNaturalRandomQuest and GetNaturalRandomSelectionWeight · QuestScriptDef.CanRun · QuestGen.Generate

## Accepting and resolving

The script builds a quest from smaller parts. A normal offer can expire before acceptance. Accepting runs each part’s preparation hook, records the accepting pawn and tick, then broadcasts an initiation signal scoped to the quest ID. A quest can listen for a particular world object or pawn to change state. Two simultaneous quests can therefore use the same kind of event independently.

When a choice has two or more alternatives, that part prevents automatic acceptance. Choosing removes the other alternatives and their associated parts. This affects which actions can occur later. The choice is more than a screen of reward icons.

Quest.Accept / Initiate / End · QuestPart_Choice.PreventsAutoAccept / Choose · QuestManager

## Item stash, step by step

- The Core opportunity script has selection weight 1, minimum points 0 and automatic acceptance. A viable map and site still have to be found.
- The script selects a site tile and branches according to whether violent quests are allowed. Site-part tags and faction rules constrain the encounter. The site appears on the planet.
- The script sets a timeout using a random day count with bounds 12 and 28. One day is 60,000 ticks. This deadline applies to the site after generation.
- If the timer wins, a letter fires and the quest fails. If the site map generates first, that signal disables this timeout and marks the reward choice used. Arrival and possession of the loot are separate events.
- After a visit, ordinary removal of the site can end the quest with Unknown. This branch checks for the missing site without checking whether a pawn took the loot. This reward listing uses items generated for the stash. A visitor still needs to secure and transport the goods.

Illustrative 15-day timer, or 900,000 ticks. Sending a caravan on day 14 does not itself disable the deadline. Generating the site map before the timeout does.

Data/Core/Defs/QuestScriptDefs/Script_ItemStash.xml · OpportunitySite_ItemStash · QuestPart_WorldObjectTimeout. Other scripts can use different signals, failure conditions and reward delivery.
