# Belief, ritual and Ideology endings

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/ideology.html)

An ideology is shared doctrine with individual pawn state. Conversion changes that state. Rituals make a scheduled social event into an outcome roll. Relic and Archonexus quests connect beliefs to faction choices and the game ending.

## Certainty and conversion

Certainty is clamped from zero to one. Conversion attempts subtract a requested amount, then apply the pawn’s age factor in Biotech. Younger humanlike pawns can have a larger certainty change factor than adults. When certainty reaches zero, the pawn changes to the converter’s ideology and starts again at 50% certainty.

With 0.8 certainty and a 0.2 reduction, an adult in the base calculation falls to 0.6. A pawn at the child age-curve endpoint has factor 2, so the same attempt can subtract 0.4. Both still stop at zero.

Certainty also changes over time. The pawn tracker uses a mood curve and age factor to determine daily change. Reassurance and other effects can offset it. Conversion progress and certainty are separate: persuasion can reduce conviction before the belief itself changes.

Pawn_IdeoTracker.IdeoConversionAttempt / OffsetCertainty / CertaintyChangeFactor / CertaintyChangePerDay · ConversionTuning

## Roles and ritual quality

Ideology roles are precepts with chosen-pawn restrictions, required skills or traits, apparel and abilities. A pawn can be a colonist and still be ineligible for a particular role. Assigning a role can change work capabilities and apparel requirements. Role changes notify pawn abilities, work settings and apparel trackers.

Ritual quality comes from starting quality and contributing quality components. Expectations, recent repetition, attendance and the quality worker’s applicable components alter it. Higher quality changes the relative weight of positive outcomes. Negative outcomes retain their configured chance. A ritual is still an outcome roll, so excellent execution need not guarantee the most favorable result.

For an eligible positive outcome configured at base weight 0.4, quality 50% makes its weighted chance input 0.2. A negative outcome configured at 0.4 remains 0.4. Final probability is normalized across all outcomes that are possible for that ritual.

Precept_Role · RitualOutcomeEffectWorker_FromQuality.GetOutcome / ChanceWithQuality / GetOutcomeChanceAtQuality · RitualOutcomeComp_Quality

## Relics turn beliefs into expeditions

The relic hunt quest scripts generate sites and their parts. A reliquary pilgrimage is a separate site quest. A relic’s ownership, discovery and recovery are tracked through quest parts and signals. Reaching the site is not equivalent to claiming the relic. Site generation, map entry and item handling can each trigger different state changes.

Check the quest’s specific signal names before implementing an equivalent. The same class of site can host discovery, timeout, reward and cleanup events. A generic “quest complete on arrival” rule would skip those distinctions.

Data/Ideology/Defs/QuestScriptDefs/Script_RelicHunt.xml · Script_ReliquaryPilgrims.xml · QuestPart signal handlers · Ideo relic definitions

## Archonexus victory is a chain

The first two Archonexus cycles each have a 350,000 wealth gate. The transfer lets the player choose five colonists, five animals and seven items, plus one relic the first time and two the second. Research resets, then the starting research rules are applied again.

The third cycle creates an Ancients site 10–40 tiles away. Activating the core starts a six-second fade. The tally uses living player-faction humanlikes on the core map, excluding quest lodgers. The credits lead to the main menu.

Data/Ideology/Defs/QuestScriptDefs/Script_EndGame_ArchonexusVictory.xml · QuestNode_Root_ArchonexusVictory · JobDriver_ActivateArchonexusCore · ArchonexusCountdown · Building_ArchonexusCore

## Scope

Methods establish the state transitions, but exact eligibility varies with precepts and role definitions. Relic scripts and Archonexus code have additional expansion-specific parts. This page draws from the installed Ideology XML and Assembly-CSharp.dll. It does not replay a save or test quest outcomes in a live colony.
