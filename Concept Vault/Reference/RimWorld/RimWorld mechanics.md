# How RimWorld systems interact

RimWorld 1.7.5041 rev1065 · Core definitions · Craft Anything 0.7.0

## Why a stocked kitchen can still leave colonists unhappy

1. **Growing food.** Rice has a base yield of 6 in 3 growth days. Corn yields 22 in 11.3 growth days. Rice gives an earlier first harvest. Corn gives more food per harvest, so fewer harvests are needed for the same amount. These are growth parameters. Light, temperature, fertility, growing season, blight and weather can change the actual wait.
2. **Getting a cook.** The work selector distinguishes emergency and normal work. It checks which jobs the pawn can perform and searches for targets using priority, distance and reachability. A high cooking priority alone cannot guarantee a meal.
3. **Finding ingredients.** A bill searches for qualifying ingredients. Stack reservations track claims against available quantities. When diagnosing idle cooks, check the recipe filter, accessible stock and competing claims separately.
4. **Cooking.** A single simple meal requires 0.5 nutrition. The bulk recipe takes 2.0 nutrition and 1,200 work units for four meals. Cooking speed affects the time. The batch gives no nutrition discount.
5. **Eating.** A meal can satisfy hunger and still leave a bad memory. Eating without a table carries −3 mood for one day, capped at one copy. Ascetics are exempt, as are followers of the applicable rough-living precept with Ideology.
6. **Mental breaks.** Thoughts contribute to instantaneous mood. The break system tracks time below minor, major and extreme thresholds separately and checks whether a break can occur. One bad meal can push a borderline pawn below a threshold without guaranteeing an immediate break.

## Other interactions

| System | What changes the outcome |
| --- | --- |
| Room impressiveness | The score combines space, beauty, cleanliness and wealth. Adding expensive furniture changes only part of the calculation. |
| Flu | Severity and immunity advance separately. Base daily increases are 0.2488 severity before immunity and 0.2388 immunity while sick. Severity 1 is lethal. Tending has a 12-hour base duration and slows severity growth. Once immune, severity falls by 0.4947 per day at base. |
| Medical care | Doctor quality, medicine potency, medicine quality cap and the bed’s treatment modifier enter the care calculation. The patient’s immunity gain speed affects a separate calculation. Treating the patient buys time for immunity to catch up. |
| Threat strength | The default threat budget considers wealth, population, pawn health, time since settlement, difficulty, adaptation and random variation. The base storyteller’s time multiplier is 0.70 at day 10 and 1.00 at day 40. This affects incident strength and does not specify the date of the next raid. |
| Research | Completion updates progress, checks prerequisites, processes unlocks and sends notifications. Some projects also trigger power recalculation. |

## Evidence and limits

Craft Anything inspected 13 selected types in the installed Assembly-CSharp.dll. Static method references identify inputs and checks. They do not establish every runtime branch, exact timing or mod overrides. No save was loaded.

- Food and work — Plant.get_GrowthRate, JobGiver_Work.TryIssueJobPackage, WorkGiver_DoBill, ReservationManager.CanReserveStack, JobDriver_Ingest, FoodUtility
- Mood and rooms — Need_Mood.get_CurInstantLevel, MentalBreaker.MentalBreakerTickInterval, RoomStatWorker_Impressiveness.GetScore
- Health and progression — TendUtility.CalculateBaseTendQuality, ImmunityRecord.ImmunityChangePerTick, StorytellerUtility.DefaultThreatPointsNow, ResearchManager.FinishProject

Values come from these files under Data/Core/Defs in the installed game.

- ThingDefs_Plants/Plants_Cultivated_Farm.xml
- RecipeDefs/Recipes_Meals.xml
- ThoughtDefs/Thoughts_Memory_Misc.xml
- HediffDefs/Hediffs_Local_Infections.xml
- Storyteller/Storytellers.xml
