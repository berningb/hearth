# Daily routines

<!-- chains start -->
**Follow the simulation**

- [[RW 50 - Inventory and supplies#50.02|50.02 · How does a colonist pack a meal before getting hungry?]]
- [[RW 50 - Inventory and supplies#50.03|50.03 · What happens when the player clicks Consume on held food?]]
- [[RW 50 - Inventory and supplies#50.08|50.08 · What does Gear’s Drop button do to held items, worn clothing and mechanitor bandwidth?]]
- [[RW 60 - Coordination and ownership#60.07|60.07 · Which occupant can lose an ordinary bed during reassignment?]]
- [[RW 60 - Coordination and ownership#60.08|60.08 · Why might new partners keep separate beds?]]
- [[RW 67 - Outfits and equipment#67.01|67.01 · Is Swap Outfit a guaranteed exchange of everything on the stand?]]
- [[RW 67 - Outfits and equipment#67.03|67.03 · How does Force Wear from a stand differ from a whole-outfit swap?]]
- [[RW 67 - Outfits and equipment#67.06|67.06 · Can generated clothing start locked or unusable by another pawn?]]
- [[RW 68 - Character and health controls#68.04|68.04 · Why can a meal policy shown in the Health card fail to constrain a meal choice?]]
- [[RW 72 - Sleep and survival#72.01|72.01 · Why can changing one humanlike bed to prisoner use affect other beds in the room?]]
- [[RW 72 - Sleep and survival#72.02|72.02 · Can someone own a medical bed, and what does the medical toggle do to former assignments?]]
- [[RW 72 - Sleep and survival#72.03|72.03 · What changes when Use Medical Bed is ordered for a pawn already lying in that bed?]]
- [[RW 92 - Population and daily time#92.04|92.04 · Can a pawn begin a recreational walk and abandon it if the outside conditions change?]]
- [[RW 92 - Population and daily time#92.05|92.05 · Does a scheduled switch interrupt recreation before or after the last joy gain?]]
- [[RW 92 - Population and daily time#92.06|92.06 · Why can a book being carried count as available recreation for a map alert?]]
- [[RW 92 - Population and daily time#92.07|92.07 · Can two colonies run different timetable hours at the same game tick?]]
- [[RW 92 - Population and daily time#92.09|92.09 · Why can a pawn's shown food consumption change even when its size stays constant?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 43 - Work and machines#43.02|43.02 · How does a nutrient paste dispenser combine hoppers and choose how much food to consume?]]
- [[RW new 44 - Needs and life events#44.05|44.05 · How does low light become a mood penalty, and what prevents it?]]
- [[RW new 44 - Needs and life events#44.06|44.06 · What makes clothing tainted, and how does wearing several pieces affect mood?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - household|Related chapter]] · 8 of 9 resolved

## 08.01

- [ ] **Record full schedules over multiple days**

The initial live probe recorded timetable assignments only. Humanlike evaluates food, rest and other needs within its active branches, so an assignment is distinct from an actual activity.

The rest selector consults the current timetable only when making its decision. A scheduled Sleep hour gives score eight after the rest gates, but the tick tracker can continue the current job unless an override condition wins. Actual activity over days needs a run.

**Sources**  
live.html / ThinkTreeDefs/Humanlike.xml / JobGiver_GetRest.GetPriority  
JobGiver_GetRest.GetPriority, Pawn_JobTracker.JobTrackerTickInterval, Humanlike.xml

**Still open**  
Multi-day activity measurement requires runtime.

## 08.02

- [x] **Compare shift workers, night owls and interrupted sleep**

Anything yields rest priority eight below 0.30. Work returns zero in the rest-priority check, and a recent disturbance can prevent lying down. Traits and schedule context can affect observed choices.

With 20% rest, Anything, Joy and Sleep each score eight if allowed to sleep, while Work and Meditate score zero. An enforced canSleepTick blocks the score before timetable checks. Night Owl’s separate awake thoughts cover 11:00–17:59 for daytime and 23:00–05:59 for nighttime. The trait's mood windows and the rest selector's schedule thresholds answer different questions.

**Sources**  
JobGiver_GetRest.GetPriority / RestUtility.DisturbancePreventsLyingDown  
JobGiver_GetRest.GetPriority, ThoughtWorker_IsDayForNightOwl.CurrentStateInternal, ThoughtWorker_IsNightForNightOwl.CurrentStateInternal

**Resolved** · Traced

## 08.03

- [x] **Trace ownership, lovers, medical beds and floor sleep**

Bed validation includes social appropriateness and reservation, and owners can share with a suitable love partner. The rest giver can fall back to a valid ground spot.

A bed can pass geometric reachability yet fail social ownership, danger or reservation. When a valid owner shares, an unowned sleeping slot occupied by the requesting pawn gets priority over another empty unowned slot. Ground sleep follows a separate fallback. The medical-rest branch can retain a valid current medical bed or search reachable medical beds by type and danger. When that branch does not supply a bed, a valid owned bed precedes the bed of the most liked living love partner. Those checks precede general bed passes. Invalid or unshareable beds are skipped before the ground option.

**Sources**  
RestUtility.BedOwnerWillShare / FindBedFor / JobGiver_GetRest.TryFindGroundSleepSpotFor  
RestUtility.IsValidBedFor, BedOwnerWillShare, GetBedSleepingSlotPosFor, JobGiver_GetRest.TryFindGroundSleepSpotFor, RestUtility.FindBedFor, RestUtility.IsValidBedFor, LovePartnerRelationUtility.ExistingMostLikedLovePartnerRel

**Resolved** · Traced

## 08.04

- [x] **Measure hunger thresholds and meal ranking**

Food priority is 9.5 when below the race desire threshold if category, need and feeding gates permit. Actual choices use food source evaluation and starvation state.

FoodOptimality starts at 300 minus distance. DesperateOnly food loses 150. Fresh food within 30,000 ticks of rotting gains 12 if eating now, so with all other factors equal it can outrank an otherwise identical source eleven cells closer. The validator still rejects meals the pawn cannot access or eat before the score matters.

**Sources**  
JobGiver_GetFood.GetPriority / TryGiveJob / FoodUtility.TryFindBestFoodSourceFor  
FoodUtility.FoodOptimality, TryFindBestFoodSourceFor, StackCountForNutrition

**Resolved** · Traced

## 08.05

- [x] **Test inventories, tables, dispensers and food policies**

Normal food selection allows own inventory, pack animal inventory and dispenser refill, with other gates for forbidden and socially improper food. Ingestion and finding an eating spot occur later.

A meal available in private inventory can bypass a world pickup leg. Eating location is selected later and can still differ by reachable seating and surface. The result of food search is therefore insufficient to predict dining at a table. The search uses the food’s chair radius, or the paste meal’s radius for a dispenser. A sitting spot must have an eating surface in one of four cardinal cells. The first search prefers a reachable seat with no danger. The fallback finds a reservable standing spot and may retry a seat with no more danger than that spot. An empty dispenser can first generate a hopper fill job. If that fails the new search excludes dispensers and corpses.

**Sources**  
JobGiver_GetFood.TryGiveJob / FoodUtility.TryFindBestFoodSourceFor / JobDriver_Ingest  
FoodUtility.TryFindBestFoodSourceFor, JobGiver_GetFood.TryGiveJob, JobDriver_Ingest.MakeNewToils, Toils_Ingest.TryFindChairOrSpot, JobGiver_GetFood.TryGiveJob, WorkGiver_CookFillHopper.HopperFillFoodJob

**Resolved** · Traced

## 08.06

- [x] **Track comfort, beauty, outdoors and room thoughts**

The game represents comfort, beauty and outdoors as separate needs. Room-related memories add another path into mood.

An indoor-preferring pawn's outdoor need is disabled and updated to full by the interval routine. For other pawns outdoor temperature exposure and roof conditions are separate inputs. A room-related thought can change without lowering that outdoors need. A comfort use at tick 100 remains an instantaneous input at 115 but has expired at 116. A comfort level of 0.6 enters Comfortable, then 0.7, 0.8 and 0.9 enter progressively higher categories. Instant beauty level is the base plus 0.1 times measured beauty clamped to the unit interval. Raising beauty by two adds 0.2 before clamping. These need inputs are independent of the bedroom memory.

**Sources**  
Need_Comfort / Need_Beauty / Need_Outdoors / Thoughts_Memory_RoomStats.xml (SleptInBedroom), Need_Outdoors.NeedInterval, Need_Beauty.CurrentInstantBeauty, Need_Comfort.CurInstantLevel  
Need_Outdoors.NeedInterval, Need_Comfort.ComfortUsed, Need_Beauty.CurrentInstantBeauty, Thoughts_Memory_RoomStats.xml, Need_Comfort.CurInstantLevel, Need_Comfort.CurCategory, Need_Beauty.LevelFromBeauty

**Resolved** · Traced

## 08.07

- [x] **Compare recreation variety, boredom and group play**

Joy tolerance belongs to the recreation kind. Above 0.5 tolerance its kind is bored. Adding a second provider of that same kind shares tolerance. The active joy giver still selects from suitable jobs.

At 40% tolerance the fifth-power chance factor is 0.07776. Two recreation sources of one kind get the same tolerance multiplier and are both skipped once that kind is bored. A chosen provider that returns no job is zeroed before the next weighted attempt.

**Sources**  
JoyToleranceSet.JoyFactorFromTolerance / JobGiver_GetJoy  
JobGiver_GetJoy.TryGiveJob, JoyToleranceSet.BoredOf

**Resolved** · Traced

## 08.08

- [x] **Measure clothing score changes, forced gear and temperature**

The apparel optimizer compares proposed gain with worn candidates and uses current apparel scoring. Forced apparel and allowed policy constrain replacements before the pawn starts changing.

The optimizer skips an item whose score gain is below 0.05, whose biocode conflicts or whose required body parts are absent. A score gain can be positive but still too small for replacement. Forced garments constrain allowed replacements independently of weather scoring. Take two eligible garments at full durability with zero offsets and no penalties. Combined sharp and blunt armor of 0.4 gives a base 0.5. Combined armor of 0.1 gives 0.2. If the latter has cold insulation 30 and warmth is needed, the factor is 8 and its score reaches 1.6, beating the 0.5 garment with no insulation. Without a need for warmth, that bonus drops out. At 50 percent durability the pre-offset factor is 0.3, rising to 1 at 52 percent.

**Sources**  
JobGiver_OptimizeApparel.ApparelScoreGain / ApparelScoreRaw / TryGiveJob  
JobGiver_OptimizeApparel.TryGiveJob, ApparelScoreGain, ApparelScoreRaw, JobGiver_OptimizeApparel.ApparelScoreRaw, JobGiver_OptimizeApparel.ApparelScoreGain

**Resolved** · Traced

## 08.09

- [x] **Test emergency overrides during rest and work**

Some emergencies live in the constant tree and can override running jobs. The main tree also has burning response, critical mental states and safety branches above normal activity.

A valid constant-tree emergency can interrupt a running job at the pawn's hash interval. Main-tree burning and mental-state nodes can also win the next ordinary decision before normal work or rest. Player ordering has a separate fire-attachment veto. In the Humanlike main tree Downed comes before BurningResponse, which precedes the critical mental-state branch. These can preempt later ordinary decisions only if they supply a job. After earlier branches and queued work, drafted orders can return Wait_Combat before emergency work. An ongoing tend is subject to its own failures and override checks, not replaced solely because fire exists on the map.

**Sources**  
ThinkTreeDefs/Humanlike.xml / Pawn_JobTracker.JobTrackerTickInterval  
Pawn_JobTracker.JobTrackerTickInterval, IsCurrentJobPlayerInterruptible, Humanlike.xml, Humanlike.xml, JobGiver_Orders.TryGiveJob, JobDriver_TendPatient.MakeNewToils

**Resolved** · Traced

