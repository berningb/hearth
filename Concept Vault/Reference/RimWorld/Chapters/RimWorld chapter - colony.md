# From colony wealth to a raid

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/colony.html)

A storyteller decides when to try an event. The event then needs a valid target, a budget and an encounter it can actually generate. A larger stockpile can affect strength without scheduling a specific attack.

## When danger can arrive

| Storyteller | Core timing settings |
| --- | --- |
| Cassandra | Major threats use 4.6 active days, 6 off, a target of 1–2 and minimum spacing of 1.9 days. |
| Phoebe | 8 active days, 8 off and a target of one major threat. |
| Randy | The main random component has a 1.35-day mean interval across categories. Its point multiplier ranges from 0.5 to 1.5. |

These are component settings. Major threats include more than enemy raids, and other components can run on separate schedules. The mean interval does not identify the next day an enemy will arrive.

## What contributes to strength

Move the sliders to isolate two contributions to the default budget. Assume healthy adult free colonists with no special modifiers. The wealth input is the value supplied to the storyteller. The result stops before random variation, adaptation, difficulty, time and clamps.

At 400,000 wealth, 2,400 points come from wealth and five adults contribute 140 each, for 3,100 before modifiers. At 14,000 wealth the wealth-only contribution is zero, but colonists still count. Health blends each positive contribution 65% toward its health-scaled value. At half health the resulting multiplier is 0.675. Eligible trained-capable animals, colony mechs and some other pawns have distinct rules.

The game applies target variation and a difficulty-weighted adaptation factor, threat scale and a curve for time settled. The default calculation clamps the result between a configured minimum and 10,000. Raid-specific adjustments can follow.

## From points to enemies

The raid worker resolves a faction, strategy, arrival mode and applicable age restrictions. A valid spawn center is required. Arrival and strategy can change the point allowance. A pawn group generator then has to spend that budget using available faction options. The same initial budget can produce different numbers and types of fighters. See combat resolution for what happens once they attack.

Storyteller/Storytellers.xml · StorytellerUtility.DefaultThreatPointsNow · IncidentWorker_Raid.TryGenerateRaidInfo / AdjustedRaidPoints · PawnGroupMakerUtility.GeneratePawns

## Why a powered freezer can still warm up

A power network evaluates net generation and stored energy. Under shortages it can shut down randomly selected consumers. When capacity returns it periodically tries to restart eligible devices. The check interval divides 200 ticks by the waiting count with a minimum of 30 ticks. Switching on generation need not bring every appliance back immediately.

A standard battery holds 600 watt-days. Its charging efficiency is 50% and it drains up to 5 watts while charged. One day of 200 watts surplus contributes 100 watt-days before losses from the ongoing drain. More batteries can store more energy but cannot fix persistent underproduction.

A cooler checks both adjacent sides. An impassable side blocks the cooling operation. With a 26°C exhaust and 0°C cold side, its temperature difference factor is 1 − 26/130 = 0.8. While actively cooling, it pushes 1.25 times the magnitude of the calculated cooling-energy request out the other side. A sealed exhaust room heats up and reduces efficiency. When idle, the unit uses a lower power setting.

Check power first, then orientation and blocked cells, then the exhaust space. Finally check the actual food temperature. A 5°C food stack still accumulates rot at half speed.

PowerNet.PowerNetTick / ChangeStoredEnergy · CompPowerBattery.AddEnergy · Buildings_Power.xml · Building_Cooler.TickRare · GenTemperature.RotRateAtTemperature

## Why skill and research advance at different rates

For a 100 XP practice event with neutral learning modifiers, no passion gives 35 XP, minor passion 100 and major passion 150. After more than 4,000 XP for that skill since midnight, ordinary learning receives a further 0.2 multiplier. The same major-passion practice now gives 30. Direct learning can bypass the daily modifier.

Project progress uses a separate calculation. ResearchPerformed scales its incoming work by 0.00825 and difficulty research speed, then divides by the applicable tech-level cost factor. With both factors at one, 1,000 incoming units contribute 8.25 project progress. The work contributed by a researcher can already reflect other stats upstream.

SkillRecord.LearnRateFactor / LearningSaturatedToday · ResearchManager.ResearchPerformed. Static inspection, base settings, no live timing.
