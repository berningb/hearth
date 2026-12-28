# Mood, recreation and breakdowns

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/rhythm.html)

A pawn can eat, lose a negative thought and remain close to a mental break. The thought changes the target mood. Current mood takes time to catch up, and the game separately tracks how long it has been low.

## What changes first?

Instant mood includes the base level and thought offsets. The ordinary mood definition supplies rise and fall speeds. When the need is active, each update moves the current value toward the target and clamps at that target. At the normal settings this means up to 12 percentage points per in-game hour upward and 8 downward. The interval fraction is 0.06 of an hour, giving steps of 0.72 and 0.48 percentage points respectively.

Current mood 30%, target 54%. With no other changes, an active pawn needs about two in-game hours to reach the new target. Reversing the same gap takes about three hours. Sleep, frozen needs and changing thoughts can alter the timeline.

## When a bad mood becomes a risk

A pawn’s personal threshold sets the minor line. Major uses four sevenths of it and extreme uses one seventh. For an illustrative 35% threshold the lines are 35%, 20% and 5%. Separate counters gain 150 ticks per qualifying check and reset when their respective conditions clear.

The ordinary mood test checks the recovery lockout first. It then considers the most severe eligible counter above 2,000 ticks. From zero that takes 14 qualifying increments, or 2,100 tracked ticks. The next step is probabilistic.

| Eligible tier | Mean interval used by the roll |
| --- | --- |
| Extreme | 0.5 days |
| Major | 0.8 days |
| Minor | 4 days |

Those intervals describe sustained eligibility. A specific break still has to be available. The recovery timer can be set to 15,000 ticks, six in-game hours. Other causes of mental states can follow different paths.

## Why another chessboard may not help

Tolerance is tracked by recreation kind. The gain function adds 0.65 times its supplied amount, up to one. The recreation factor is one minus tolerance. Above 0.5 tolerance, boredom for that kind switches on. Two facilities of the same kind share this history. The reduction rate depends on expectations, so adding a different kind can help where a duplicate does little.

Need_Mood.CurInstantLevel · Need_Seeker.NeedInterval · Core/Defs/NeedDefs/Needs.xml · MentalBreaker.TestMoodMentalBreak / MentalBreakerTickInterval · JoyToleranceSet.JoyFactorFromTolerance. Examples assume normal settings.
