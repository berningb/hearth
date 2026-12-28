# Population and daily time

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 92 - Population and daily time#92.01|92.01 · Which pawn trackers are rebuilt when a living pawn leaves and returns to a map?]]
- [[RW 92 - Population and daily time#92.02|92.02 · Which policy and control trackers does a humanlike gain through a faction or life-stage change?]]
- [[RW 92 - Population and daily time#92.03|92.03 · Why can the population graph and an ideology's believer count include different people?]]
- [[RW 92 - Population and daily time#92.04|92.04 · Can a pawn begin a recreational walk and abandon it if the outside conditions change?]]
- [[RW 92 - Population and daily time#92.05|92.05 · Does a scheduled switch interrupt recreation before or after the last joy gain?]]
- [[RW 92 - Population and daily time#92.06|92.06 · Why can a book being carried count as available recreation for a map alert?]]
- [[RW 92 - Population and daily time#92.07|92.07 · Can two colonies run different timetable hours at the same game tick?]]
- [[RW 92 - Population and daily time#92.08|92.08 · Can the same quadrum show different seasons at different colonies?]]
- [[RW 92 - Population and daily time#92.09|92.09 · Why can a pawn's shown food consumption change even when its size stays constant?]]

## 92.01

- [x] **Which pawn trackers are rebuilt when a living pawn leaves and returns to a map?**

1. A living pawn despawns in a map transfer or caravan departure.
2. Despawn clears reservations and deregisters from the map. It removes path following, rotation, native verbs, filth, ropes, flight, calling, interactions and drafting trackers. Spawn removes the pawn from world tracking if present and reconstructs applicable trackers.
3. Core health, age, skills and inventory are outside the despawn removal list. New map trackers include a path follower, with interactions only for flesh pawns and drafting added for qualifying player pawns or colony mechs.

**Exceptions and recovery**  Killing uses a separate removal list that also clears needs, job and work settings, among other components. A respawn can also reject an invalid pawn after adding components.

**Evidence**  `Pawn.DeSpawn, Pawn.SpawnSetup, Pawn.Kill, PawnComponentsUtility.RemoveComponentsOnDespawned, PawnComponentsUtility.AddComponentsForSpawn, PawnComponentsUtility.RemoveComponentsOnKilled`

[Trace in browser](../Web/chains.html#92.01) · [Pawn.DeSpawn](../Web/index.html#lookup=Pawn.DeSpawn) · [Pawn.SpawnSetup](../Web/index.html#lookup=Pawn.SpawnSetup) · [Pawn.Kill](../Web/index.html#lookup=Pawn.Kill) · [PawnComponentsUtility.RemoveComponentsOnDespawned](../Web/index.html#lookup=PawnComponentsUtility.RemoveComponentsOnDespawned) · [PawnComponentsUtility.AddComponentsForSpawn](../Web/index.html#lookup=PawnComponentsUtility.AddComponentsForSpawn) · [PawnComponentsUtility.RemoveComponentsOnKilled](../Web/index.html#lookup=PawnComponentsUtility.RemoveComponentsOnKilled)

[[RW 13 - Pawn generation and advancement#13.01|Related investigation 13.01 · Compare storyteller starters, recruits and world pawns]]

## 92.02

- [x] **Which policy and control trackers does a humanlike gain through a faction or life-stage change?**

1. Pawn faction change or recalculation of its life stage calls dynamic component maintenance.
2. Player or player-hosted humanlikes can acquire a food policy tracker. Player-faction humanlikes get outfit, drug, schedule, reading and carried-stock trackers. Biotech adds learning only during the child life stage for this branch.
3. Becoming non-child removes the child learning tracker. Being player-affiliated, player-hosted or on a holding platform can add player settings. Needs are then checked and refreshed.

**Exceptions and recovery**  A nonplayer humanlike loses drafting control through this method, but these policy containers are initialized when needed and are outside that branch's removal logic. A humanlike must also be spawned or treated as spawned to add drafting.

**Evidence**  `Pawn.SetFaction, Pawn_AgeTracker.RecalculateLifeStageIndex, PawnComponentsUtility.AddAndRemoveDynamicComponents, Pawn_NeedsTracker.AddOrRemoveNeedsAsAppropriate`

[Trace in browser](../Web/chains.html#92.02) · [Pawn.SetFaction](../Web/index.html#lookup=Pawn.SetFaction) · [Pawn_AgeTracker.RecalculateLifeStageIndex](../Web/index.html#lookup=Pawn_AgeTracker.RecalculateLifeStageIndex) · [PawnComponentsUtility.AddAndRemoveDynamicComponents](../Web/index.html#lookup=PawnComponentsUtility.AddAndRemoveDynamicComponents) · [Pawn_NeedsTracker.AddOrRemoveNeedsAsAppropriate](../Web/index.html#lookup=Pawn_NeedsTracker.AddOrRemoveNeedsAsAppropriate)

[[RW 13 - Pawn generation and advancement#13.02|Related investigation 13.02 · Trace childhood, adulthood, traits and disabled work]]

## 92.03

- [x] **Why can the population graph and an ideology's believer count include different people?**

1. The history recorder samples free colonists while an ideology separately refreshes its believer count.
2. Both start with maps, caravans and travelling transports. The map lookup includes living contained pawns, and the transport lookup also checks unspawned pawns aboard the current gravship. The history recorder filters for free colonists and drops quest lodgers. The believer query also excludes cryptosleep and filters for the same ideology, excluding slaves and lodgers.
3. A qualifying active caravan member counts. A free colonist in cryptosleep can still contribute to population history while being excluded from the recached believer total. The ideology refresh also recalculates role activity.

**Exceptions and recovery**  For an active minor Ideology, crossing the three-believer threshold after a prior cached result can send an obligations activation or deactivation letter. The count refresh returns zero without updating it when configuring an ideology or outside play.

**Evidence**  `MapPawns.get_AllPawns, MapPawns.get_AllPawnsUnspawned, PawnsFinder.get_AllMapsCaravansAndTravellingTransporters_Alive, PawnsFinder.get_AllCaravansAndTravellingTransporters_AliveOrDead, PawnsFinder.get_AllMapsCaravansAndTravellingTransporters_Alive_FreeColonists_NoLodgers, PawnsFinder.get_AllMapsCaravansAndTravellingTransporters_Alive_FreeColonists_NoCryptosleep, HistoryAutoRecorderWorker_FreeColonists.PullRecord, Ideo.RecacheColonistBelieverCount`

[Trace in browser](../Web/chains.html#92.03) · [MapPawns.get_AllPawns](../Web/index.html#lookup=MapPawns.get_AllPawns) · [MapPawns.get_AllPawnsUnspawned](../Web/index.html#lookup=MapPawns.get_AllPawnsUnspawned) · [PawnsFinder.get_AllMapsCaravansAndTravellingTransporters_Alive](../Web/index.html#lookup=PawnsFinder.get_AllMapsCaravansAndTravellingTransporters_Alive) · [PawnsFinder.get_AllCaravansAndTravellingTransporters_AliveOrDead](../Web/index.html#lookup=PawnsFinder.get_AllCaravansAndTravellingTransporters_AliveOrDead) · [PawnsFinder.get_AllMapsCaravansAndTravellingTransporters_Alive_FreeColonists_NoLodgers](../Web/index.html#lookup=PawnsFinder.get_AllMapsCaravansAndTravellingTransporters_Alive_FreeColonists_NoLodgers) · [PawnsFinder.get_AllMapsCaravansAndTravellingTransporters_Alive_FreeColonists_NoCryptosleep](../Web/index.html#lookup=PawnsFinder.get_AllMapsCaravansAndTravellingTransporters_Alive_FreeColonists_NoCryptosleep) · [HistoryAutoRecorderWorker_FreeColonists.PullRecord](../Web/index.html#lookup=HistoryAutoRecorderWorker_FreeColonists.PullRecord) · [Ideo.RecacheColonistBelieverCount](../Web/index.html#lookup=Ideo.RecacheColonistBelieverCount)

[[RW 29 - Ideology#29.04|Related investigation 29.04 · Trace role eligibility, duties and special abilities]]

## 92.04

- [x] **Can a pawn begin a recreational walk and abandon it if the outside conditions change?**

1. The walk joy giver considers a pawn and a possible route.
2. It first checks outside conditions. Rain at or above 0.25 or a blocking map condition fails the map check. Pawn checks add outdoor temperature outside its comfortable range and vacuum when the pawn cares. The giver also needs an eligible region and un-forbidden route and declines if basic needs will soon intervene.
3. The walk driver reuses the outside test as a fail condition after starting. Otherwise it grants joy during movement and ends on its time limit or the general joy completion rules.

**Exceptions and recovery**  Without any held map the pawn overload passes its outside gate, but this alone does not supply the region and path required to begin walking.

**Evidence**  `JoyUtility.EnjoyableOutsideNow, GameConditionManager.AllowEnjoyableOutsideNow, JoyGiver_GoForWalk.TryGiveJob, JobDriver_GoForWalk.MakeNewToils, JoyUtility.JoyTickCheckEnd`

[Trace in browser](../Web/chains.html#92.04) · [JoyUtility.EnjoyableOutsideNow](../Web/index.html#lookup=JoyUtility.EnjoyableOutsideNow) · [GameConditionManager.AllowEnjoyableOutsideNow](../Web/index.html#lookup=GameConditionManager.AllowEnjoyableOutsideNow) · [JoyGiver_GoForWalk.TryGiveJob](../Web/index.html#lookup=JoyGiver_GoForWalk.TryGiveJob) · [JobDriver_GoForWalk.MakeNewToils](../Web/index.html#lookup=JobDriver_GoForWalk.MakeNewToils) · [JoyUtility.JoyTickCheckEnd](../Web/index.html#lookup=JoyUtility.JoyTickCheckEnd)

[[RW 08 - Daily routines#08.07|Related investigation 08.07 · Compare recreation variety, boredom and group play]]

## 92.05

- [x] **Does a scheduled switch interrupt recreation before or after the last joy gain?**

1. An active job calls the shared joy interval helper.
2. For an ordinary job, lack of a joy need interrupts first. Otherwise the helper scales the grant by the source's JoyGainFactor, job rate and interval length, applies joy through the need, and assigns optional joy skill practice.
3. Only after the grant does the helper interrupt an ordinary job whose schedule now disallows joy. With joy above 0.9999 it can instead complete the job or advance a toil depending on the configured full-joy action.

**Exceptions and recovery**  A job with ignoreJoyTimeAssignment bypasses the schedule gate. The doUntilGatheringEnded flag bypasses missing-need, schedule and full-joy exits here, leaving the gathering job to decide when it ends.

**Evidence**  `JoyUtility.JoyTickCheckEnd, Need_Joy.GainJoy, Pawn_TimetableTracker.get_CurrentAssignment, JobDriver.EndJobWith, JobDriver.ReadyForNextToil`

[Trace in browser](../Web/chains.html#92.05) · [JoyUtility.JoyTickCheckEnd](../Web/index.html#lookup=JoyUtility.JoyTickCheckEnd) · [Need_Joy.GainJoy](../Web/index.html#lookup=Need_Joy.GainJoy) · [Pawn_TimetableTracker.get_CurrentAssignment](../Web/index.html#lookup=Pawn_TimetableTracker.get_CurrentAssignment) · [JobDriver.EndJobWith](../Web/index.html#lookup=JobDriver.EndJobWith) · [JobDriver.ReadyForNextToil](../Web/index.html#lookup=JobDriver.ReadyForNextToil)

[[RW 08 - Daily routines#08.07|Related investigation 08.07 · Compare recreation variety, boredom and group play]]

## 92.06

- [x] **Why can a book being carried count as available recreation for a map alert?**

1. The recreation-source alert evaluates a player home with a spawned colonist.
2. It compares unique advertised joy kinds against the map's expectation threshold. The list includes kinds needing no thing, player recreation buildings and visible matching food or drugs. Reading can come from a visible loose book, a book carried by a spawned free colonist, or a nonempty unfogged bookcase.
3. A carried book can still satisfy the availability count. If the count falls below the requirement, the alert reports available and missing kinds for the first qualifying map.

**Exceptions and recovery**  This code counts listed kinds without checking whether every colonist can reach, reserve or use each source. A fogged loose book does not count through the loose-book branch.

**Evidence**  `Alert_NeedJoySources.GetReport, Alert_NeedJoySources.NeedJoySource, Alert_NeedJoySources.GetExplanation, JoyUtility.JoyKindsOnMapCount, JoyUtility.JoyKindsOnMapTempList, JoyUtility.CheckForReadingRecreation`

[Trace in browser](../Web/chains.html#92.06) · [Alert_NeedJoySources.GetReport](../Web/index.html#lookup=Alert_NeedJoySources.GetReport) · [Alert_NeedJoySources.NeedJoySource](../Web/index.html#lookup=Alert_NeedJoySources.NeedJoySource) · [Alert_NeedJoySources.GetExplanation](../Web/index.html#lookup=Alert_NeedJoySources.GetExplanation) · [JoyUtility.JoyKindsOnMapCount](../Web/index.html#lookup=JoyUtility.JoyKindsOnMapCount) · [JoyUtility.JoyKindsOnMapTempList](../Web/index.html#lookup=JoyUtility.JoyKindsOnMapTempList) · [JoyUtility.CheckForReadingRecreation](../Web/index.html#lookup=JoyUtility.CheckForReadingRecreation)

[[RW 08 - Daily routines#08.07|Related investigation 08.07 · Compare recreation variety, boredom and group play]]

## 92.07

- [x] **Can two colonies run different timetable hours at the same game tick?**

1. A colonist's current timetable assignment asks for the hour at its tile.
2. Thing lookup resolves its tile's longitude, and GenDate rounds longitude divided by 15 to a whole hour zone. It adds 2,500 ticks per zone hour to absolute time and wraps into the 24-hour day.
3. At the same absolute tick, tiles at +30 and -30 degrees use hour indices four hours apart modulo 24. Initial absolute time compensates for the starting tile's zone so its timetable clock begins at 06:00.

**Exceptions and recovery**  An invalid tile falls back to longitude zero. A non-colonist or colony prisoner gets Anything from CurrentAssignment regardless of the hour.

**Evidence**  `Pawn_TimetableTracker.get_CurrentAssignment, GenLocalDate.HourOfDay, GenLocalDate.LocationForDate, GenDate.TimeZoneAt, GenDate.LocalTicksOffsetFromLongitude, GenDate.HourOfDay, GenTicks.get_ConfiguredTicksAbsAtGameStart`

[Trace in browser](../Web/chains.html#92.07) · [Pawn_TimetableTracker.get_CurrentAssignment](../Web/index.html#lookup=Pawn_TimetableTracker.get_CurrentAssignment) · [GenLocalDate.HourOfDay](../Web/index.html#lookup=GenLocalDate.HourOfDay) · [GenLocalDate.LocationForDate](../Web/index.html#lookup=GenLocalDate.LocationForDate) · [GenDate.TimeZoneAt](../Web/index.html#lookup=GenDate.TimeZoneAt) · [GenDate.LocalTicksOffsetFromLongitude](../Web/index.html#lookup=GenDate.LocalTicksOffsetFromLongitude) · [GenDate.HourOfDay](../Web/index.html#lookup=GenDate.HourOfDay) · [GenTicks.get_ConfiguredTicksAbsAtGameStart](../Web/index.html#lookup=GenTicks.get_ConfiguredTicksAbsAtGameStart)

[[RW 08 - Daily routines#08.01|Related investigation 08.01 · Record full schedules over multiple days]]

## 92.08

- [x] **Can the same quadrum show different seasons at different colonies?**

1. The local calendar computes a season from the tile's latitude and its longitude-adjusted year fraction.
2. Quadrum only groups the longitude-adjusted twelfths. Season reports the highest seasonal weight after applying latitude weights and shifting the southern seasonal curve by half a year. Equatorial and polar weights depend on the world's overall temperature setting.
3. At matching local year fractions, northern and southern seasonal sites can display different seasons while sharing the same quadrum. In a normal-temperature world the fully equatorial band extends to 15 degrees absolute latitude, and the fully polar band begins at 75 degrees.

**Exceptions and recovery**  The reported season uses Permanent Summer or Permanent Winter only at weight 1. Blended bands can keep an ordinary reported season. GetDominantSeason instead compares the permanent weights with the four ordinary weights.

**Evidence**  `GenDate.Quadrum, GenDate.Season, GenDate.YearPercent, SeasonUtility.GetReportedSeason, SeasonUtility.GetDominantSeason, SeasonUtility.GetSeason, SeasonUtility.GetSeasonalAreaSeason, LatitudeSectionUtility.GetLatitudeSection, LatitudeSectionUtility.GetMaxLatitude`

[Trace in browser](../Web/chains.html#92.08) · [GenDate.Quadrum](../Web/index.html#lookup=GenDate.Quadrum) · [GenDate.Season](../Web/index.html#lookup=GenDate.Season) · [GenDate.YearPercent](../Web/index.html#lookup=GenDate.YearPercent) · [SeasonUtility.GetReportedSeason](../Web/index.html#lookup=SeasonUtility.GetReportedSeason) · [SeasonUtility.GetDominantSeason](../Web/index.html#lookup=SeasonUtility.GetDominantSeason) · [SeasonUtility.GetSeason](../Web/index.html#lookup=SeasonUtility.GetSeason) · [SeasonUtility.GetSeasonalAreaSeason](../Web/index.html#lookup=SeasonUtility.GetSeasonalAreaSeason) · [LatitudeSectionUtility.GetLatitudeSection](../Web/index.html#lookup=LatitudeSectionUtility.GetLatitudeSection) · [LatitudeSectionUtility.GetMaxLatitude](../Web/index.html#lookup=LatitudeSectionUtility.GetMaxLatitude)

[[RW 20 - Weather and hazards#20.01|Related investigation 20.01 · Follow weather transitions, climate, altitude and seasons]]

## 92.09

- [x] **Why can a pawn's shown food consumption change even when its size stays constant?**

1. A pawn's info card requests nutrition eaten per day from its race stats display.
2. The value uses the fed-category rate, including life stage, health and trait factors and current bed hunger factor. Biotech adds lactation to that calculation before multiplying by the curve for non-overridden gene metabolism.
3. The card multiplies the resulting rate by 60,000 ticks and formats it to two decimal places at most. Actual food loss uses the same rate routine with the current hunger category and deducts a 150-tick interval while unfrozen.

**Exceptions and recovery**  An Anomaly holding platform zeroes this calculation for a held target. The shown value uses the fed category and reflects current modifiers, so it does not predict a fixed amount across changed hunger, treatment or bed conditions.

**Evidence**  `RaceProperties.SpecialDisplayStats, RaceProperties.NutritionEatenPerDay, Need_Food.FoodFallPerTickAssumingCategory, Need_Food.NeedInterval`

[Trace in browser](../Web/chains.html#92.09) · [RaceProperties.SpecialDisplayStats](../Web/index.html#lookup=RaceProperties.SpecialDisplayStats) · [RaceProperties.NutritionEatenPerDay](../Web/index.html#lookup=RaceProperties.NutritionEatenPerDay) · [Need_Food.FoodFallPerTickAssumingCategory](../Web/index.html#lookup=Need_Food.FoodFallPerTickAssumingCategory) · [Need_Food.NeedInterval](../Web/index.html#lookup=Need_Food.NeedInterval)

[[RW 08 - Daily routines#08.04|Related investigation 08.04 · Measure hunger thresholds and meal ranking]]

