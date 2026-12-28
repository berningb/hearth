# Inside two live colonies

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/live.html)

RimWorld 1.7.5041 rev1065 · Core and all five expansions · isolated quick-test colonies. A temporary map component recorded the running game. Times below are simulation ticks on the first map, not expected travel times on other maps.

## Why the hauler walked past the closer stockpile

Ten rice started in Normal storage at (133,112). The other two cells were (133,110) and (147,111), using map X and Z. At tick 242 the test called `StoreUtility.TryFindBestBetterStoreCellFor` three times for the same pawn and stack.

| Near | Far | Result |
| --- | --- | --- |
| Normal | Normal | No better cell |
| Preferred | Critical | Far cell |
| Preferred | Critical, rice excluded | Near cell |

After restoring rice to the far filter, the probe ordered the generated HaulToCell job. At 242 the destination was reserved. At 295 the pawn had the rice and still held the reservation. At 514 the stack of ten was in Critical storage, the pawn was waiting and the reservation had cleared. Pickup to delivery took 219 ticks in this layout.

When diagnosing idle haulers, change one setting at a time. First give the destination a higher priority, then check the exact item against its filter. A legal move still needs an available worker. This run tested an ordered job. It did not measure when a worker would choose hauling on their own.

## Meals, refrigeration and a starting timetable

One simple meal marked contaminated by cooking merged with three clean ones. Splitting off one left a stack of three. Both resulting stacks reported 0.25 for `PoisonPercent`. The probe read stack state before anyone ate. It did not sample illnesses.

Direct calls to `GenTemperature.RotRateAtTemperature` returned 0 at −1 and 0 °C, 0.5 at 5 °C and 1 at 10 and 20 °C. These are rate multipliers. A room with a fluctuating temperature needs observations across time.

One starting pawn had Sleep assigned from 22:00 through 05:59, Anything for the other 16 hours. These were assignments, not observations of actual sleep.

## Six chances to talk

In the second colony at tick 242, three awake, standing colonists made six ordered pairs. A talking to B and B talking to A counted separately. All six passed `CanInteractNowWith` for romance, but only two had a positive random selection weight. The largest was 0.01424. For chitchat all six had positive weights, with a maximum of 1. An explicit `TryInteractWith` chitchat succeeded.

Deep talk, slight and insult also had positive weights for all six pairs. The other 63 interactions had zero positive pairs. Some depend on a specific job or role. The weights are relative inputs, not probabilities or a prediction of the next conversation.

## One generated quest, eight parts

The chooser returned 0.9292 for OpportunitySite_ItemStash at a 500-point input. The probe then requested this script directly. It entered Ongoing with eight parts in list order.

- Involved factions
- Spawn a world object
- Letter
- Quest end
- World object timeout
- Choice
- Another quest end
- No world object

These are registered handlers. The two end handlers did not mean the quest ended twice. Generation was observed, but travel, loot collection and timeout were not exercised.

## Which events passed the first check?

Of 116 map checks, 42 passed, including only events allowed by their own workers under the sampled conditions. RaidEnemy was blocked. Seven of 11 world checks passed. Ambush, ManhunterAmbush, CaravanMeeting and CaravanDemand required other targets and were left untested.

Of 35 random quest roots, 21 had positive weight. The remaining 116 scripts were 61 special roots and 55 supporting scripts. Weights and gates were sampled sequentially in one starting colony. Probing can consume random draws. No event frequencies can be inferred.

Browse all 350 records for the exact worker, result and XML source. The test used a separate save folder. The temporary mod was removed from the game after testing.
