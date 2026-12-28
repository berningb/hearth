# Anomaly: contain, study, advance

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/anomaly.html)

Anomaly systems connect a captured creature’s escape risk, a containment building, research and the monolith’s stage gates. The same entity can be both a prisoner to secure and a source of study.

## Entity escape interval

The escape check starts from the holding platform’s base mean interval. Poor movement ability makes escape less likely by lengthening that interval. Containment strength is compared with the entity’s minimum required strength. Relative strength below the minimum sharply shortens the interval. At the threshold the curve returns to its baseline. Increasing the margin slows escapes further.

Time in captivity changes the interval too. The curve is 1× at day 15, 1.2× at day 60, 1.5× at day 120 and 2× at day 240. For an entity with base interval 10 days, 50% movement and 120 days held, before strength and temperature effects the interval is 10 × 2 × 1.5 = 30 days. This is a mean time, not a scheduled escape date.

Entities whose platform grants a cold bonus use another curve, from 1.5× at −30°C to 1× at 0°C. A supported entity at −30°C therefore increases the 30-day example by 50% to 45 days, assuming neutral containment strength. Cold does not improve every entity.

ContainmentUtility.InitiateEscapeMtbDays · GetEscapeIntervalMultiplier · TryGetColdContainmentBonus · Data/Anomaly/Defs building and entity comps

## Security also affects study

Containment strength has a separate study-knowledge multiplier. The inspected curve starts at 0.5× just below the minimum, 1× at the minimum and 1.3× at a surplus of 100. A stronger cell can increase knowledge production while reducing escape pressure. Check each entity’s minimum and each holder’s strength instead of assuming every occupant needs the same room.

Escape eligibility is checked independently. If the entity cannot participate, the escape interval returns −1. A platform occupant, entity state, ability to move and other restrictions can prevent the roll entirely.

## Monolith: stages and entity research

With the standard Anomaly playstyle, activating the monolith advances the level, records the activator and opens the first study component. Before each click, CanActivate checks the next level and any required Codex discoveries. At the Basic threshold, the Waking stage needs seven discovered Basic entities. The next locked gate needs twelve Advanced entities. The counters report the remaining discoveries.

Seven Basic discoveries can permit the Waking transition. Twelve Advanced discoveries gate the later VoidAwakened step. Researching one entity repeatedly does not satisfy a count of distinct discovered entries.

The monolith does not accept every stage through the same manual activation. The level definition controls whether activation advances the stage. Activation also checks and may generate the monolith finale quest when the endgame has not already passed and the selected playstyle generates the monolith.

Auto-activation is stored as a future tick. The monolith signals a warning 300,000 ticks beforehand, or five days, then performs its last-minute check at 60 ticks before the scheduled tick. These alerts do not replace the stage’s discovery gate when a manual advance is required.

## Other Anomaly settings

The Ambient Anomaly playstyle disables monolith generation. Its description warns that threats can occur but remain rare by default and that the monolith endgame is unavailable. Threat occurrence can therefore be decoupled from finale progression.

Many entity escapes and mental states have species-specific jobs, conditions and thresholds. This page explains the shared containment interval and the monolith stage gates, not every creature’s attack sequence or every psychic ritual outcome.

Building_VoidMonolith.CanActivate / Activate / CheckAndGenerateQuest · ContainmentUtility · MonolithLevels.xml · AnomalyPlaystyles.xml. Static inspection of the installed Anomaly expansion. Exact escape chance per tick, all entity-specific conditions and finale quest branches still need individual traces.
