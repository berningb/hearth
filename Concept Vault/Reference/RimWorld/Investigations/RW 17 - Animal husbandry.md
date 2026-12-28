# Animal husbandry

<!-- chains start -->
**Follow the simulation**

- [[RW 61 - Farms and animal management#61.04|61.04 · Does pen auto-cut remove plants immediately when the button is pressed?]]
- [[RW 61 - Farms and animal management#61.05|61.05 · Does adding an example animal in the pen’s Food tab change which livestock gets moved there?]]
- [[RW 61 - Farms and animal management#61.06|61.06 · What does the training checkbox schedule when a new ability has prerequisites?]]
- [[RW 61 - Farms and animal management#61.07|61.07 · When do Follow Drafted and Follow Fieldwork give a pet an actual follow job?]]
- [[RW 61 - Farms and animal management#61.08|61.08 · Does editing a herd limit immediately mark the animal for a manual slaughter order?]]
- [[RW 71 - Job failure conditions#71.05|71.05 · What happens to animals already on ropes when a pen marker goes away during delivery?]]
- [[RW 72 - Sleep and survival#72.04|72.04 · When does a predator warn the player, and what can break off a hunt before the kill?]]
- [[RW 72 - Sleep and survival#72.05|72.05 · What happens to prey ownership and eating after a predator's chase ends?]]
- [[RW 91 - Hostility and targeting#91.01|91.01 · Why does a predator count as hostile to the whole colony before every colonist would treat it as hostile?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 45 - Combat and environmental hazards#45.09|45.09 · Why can a mass animal insanity event affect fewer than three animals?]]
- [[RW new 47 - Expansion mechanics#47.09|47.09 · What does the Odyssey sentience catalyst change about animal training?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - care|Related chapter]] · 7 of 7 resolved

## 17.01

- [x] **Test pen assignment, gates, ropes and escape**

A suitable pen must accept the animal and pass reachability with fence restrictions. The rope pickup cell must be walkable by handler and animal. If no pen qualifies, a hitch may be a separate fallback.

Pen search rejects markers that dislike the animal or are forbidden to its roper. Without forced work it also checks that the animal is free to reserve and not roped by another handler. The route respects the animal's fence restrictions. A pen query returns no new designation when its best candidate is exactly the current pen. If none qualifies it can report separate no enclosed, no usable and no reachable reasons using flags recorded as it visits markers. Markers consult where the animal can be delivered with the animal's fence restrictions, not just where the handler can go alone. A pen roping job requires matching faction, rope-managed animal, usable attachment cell and applicable reservation. Closest mode skips an animal already in an enclosed pen. Destination and handler reach tests apply the animal's fence restrictions. A viable enclosed marker issues RopeToPen, an accepted unenclosed marker uses RopeRoamerToUnenclosedPen, and a suitable hitch can instead issue RopeRoamerToHitchingPost. Broken enclosure changes the pen eligibility, so a gate tile and its enclosure state are separate from the marker's filter.

**Sources**  
AnimalPenUtility.CheckUseAndReach; RopeAttachmentInteractionCell; GetHitchingPostAnimalShouldBeTakenTo  
AnimalPenUtility.CheckUseAndReach, AnimalPenUtility.GetPenAnimalShouldBeTakenTo, AnimalPenUtility.GetPenAnimalShouldBeTakenTo, AnimalPenUtility.CheckUseAndReach, AnimalPenUtility.GetPenAnimalShouldBeTakenTo and GetHitchingPostAnimalShouldBeTakenTo, WorkGiver_TakeToPen.JobOnThing, AnimalPenEnclosureStateCalculator

**Resolved** · Traced

## 17.02

- [x] **Trace food search, grazing, malnutrition and hay storage**

Animals search map food subject to diet and reachability. A hay stack and rooted grass are distinct food targets, and storing hay does not give an animal access through a closed barrier.

Initial food search must produce a candidate consistent with the eater's food types and path conditions. Stored hay can therefore coexist with starvation if its stockpile is inaccessible to that animal. Pen and graze sources enter the search through dependencies separate from nutritional need. A selected growing food source can generate a Harvest job when the wanted food matches the plant's harvested product. Edible live grass can be used as a plant source. Food already present in storage still requires an allowable reachable choice. Predator food shortages can produce a PredatorHunt job when the selector returns live prey. Muffalo uses VegetarianRoughAnimal and the map search can include standing plants when the diet supports Plant or Tree and the search permits it. Otherwise it uses the food-source group without standing plants or trees. Hay is a stored raw plant resource with a 60-day rot start under full-rate storage conditions. The search checks permitted food, reachable space, freshness until desperation, and awareness. A silo full of hay on the other side of an unreachable boundary cannot satisfy those gates.

**Sources**  
FoodUtility.BestFoodSourceOnMap; RimWorld.JobGiver_GetFood.TryGiveJob; Animals_Farm.xml  
FoodUtility.BestFoodSourceOnMap, JobGiver_GetFood.TryGiveJob, Animals_Farm.xml, JobGiver_GetFood.TryGiveJob, FoodUtility.BestFoodSourceOnMap, Animals_Farm.xml, Races_Animal_CowGroup.xml, Items_Resource_RawPlant.xml, FoodUtility.BestFoodSourceOnMap, JobGiver_GetFood.TryGiveJob, CompRottable.TickInterval

**Resolved** · Traced

## 17.03

- [x] **Measure taming, training, decay and bonds**

Taming multiplies handler chance by a wildness curve with factors 2, 1 and 0 at 0%, 50% and 100%. Base training decay interval falls from 12 to 6 days across the same range. A bond multiplies ordinary taming chance by 4 and training chance by 5 before the training cap. Advanced training recursively requests prerequisites.

Training intent propagates through required trainables. A successful interaction can preserve a prerequisite even while an advanced behavior remains unavailable. Decay uses effective pawn wildness, with 12 days at zero and six at one. At 0.5 the threshold is nine days and is checked on rare ticks. Decay selects one positive skill that is not a prerequisite of another positive skill. Suspended or unspawned pawns advance the counter by 250, dryads skip decay, and eligible tameness reaching zero can return an animal to the wild.

**Sources**  
InteractionWorker_RecruitAttempt.Interacted; TrainableUtility.DegradationPeriodTicks; Pawn_TrainingTracker.SetWantedRecursive; Toils_Interpersonal  
Pawn_TrainingTracker.SetWantedRecursive, TrainableUtility.DegradationPeriodTicks, Toils_Interpersonal, Pawn_TrainingTracker.TrainingTrackerTickRare, TrainableUtility.DegradationPeriodTicks, TrainableUtility.TamenessCanDecay

**Resolved** · Traced

## 17.04

- [x] **Follow mating, pregnancy, eggs and inherited properties**

Egg progress respects activity and sterility. Fertilization selects the next egg type. Mammal birth creates a pawn and parent relations, with Biotech inheritance handled through a separate inherited gene set.

Unfertilized progress can stop at a configured fraction below one. Fertilization resets the count to its maximum and remembers the male. A clutch consumes that count by its size and stores parent information on the hatcher when available. Fertilized egg production stores a second parent on the hatcher and consumes a clutch-sized fertilization count. Mammal newborn generation has a newborn developmental stage and a forced list from inherited genes when appropriate. Identical heritable xenotypes may carry their existing name or icon. This is a separate generation path from producing a fertilized egg thing. Adult chicken laying uses a nominal one-day interval and one egg per event, with 2,500-tick checks weighted by body resource growth. Available fertilization replaces the unfertilized egg with EggChickenFertilized and consumes the stored count. The fertilized definition expects 3.5 hatch days. Hatching generates one newborn per egg and copies eligible parent faction area restriction, adding parent links for flesh offspring. Mammal pregnancies use a different birth hediff and do not pass through the egg comp.

**Sources**  
CompEggLayer.CompTick; CompEggLayer.NextEggType; Hediff_Pregnant.DoBirthSpawn; PregnancyUtility.GetInheritedGeneSet  
CompEggLayer.ProgressStoppedBecauseUnfertilized, CompEggLayer.Fertilize, CompEggLayer.ProduceEgg, CompEggLayer.ProduceEgg, Hediff_Pregnant.DoBirthSpawn, PregnancyUtility.GetInheritedGeneSet, Races_Animal_ChickenGroup.xml, Items_Resource_AnimalProduct.xml, CompEggLayer.CompTick and ProduceEgg, CompHatcher.Hatch, Hediff_Pregnant

**Resolved** · Traced

## 17.05

- [x] **Test automatic slaughter, shearing and milking**

Auto-slaughter computes eligible animals separately from work assignment, including a pregnancy check. A slaughter job still needs an eligible reserving worker. Milking and shearing use separate resource comps with configured intervals and outputs.

Auto-slaughter skips bonded animals when disallowed. Pregnant females are collected separately when eligible and sorted by descending pregnancy severity before appending to the female candidates. Milk and wool use independent comp selectors. Sex and age limits precede the total limit. Each choice is removed from the total list, so it cannot be counted twice. Nonpregnant lists are oldest-first, with eligible pregnant females appended. Three eligible adult females at an adult-female cap of two and total cap of two give one slaughter. Successful and failed milking or shearing reset fullness. A three-day interval at speed one needs 180,000 active ticks.

**Sources**  
AutoSlaughterManager.AnimalsToSlaughter; WorkGiver_Slaughter.HasJobOnThing; WorkGiver_Milk.GetComp; WorkGiver_Shear.GetComp  
AutoSlaughterManager.AnimalsToSlaughter, WorkGiver_Milk.GetComp, WorkGiver_Shear.GetComp, AutoSlaughterManager.AnimalsToSlaughter, CompHasGatherableBodyResource.CompTick, CompHasGatherableBodyResource.Gathered

**Resolved** · Traced

## 17.06

- [x] **Compare hauling, rescue, guarding and release behavior**

Hauling uses the stockpile destination search. Rescue finds a bed and reserves the pawn and destination. Humanlike work priorities should not be used to explain these animal job givers.

Rescue needs a valid patient, a bed and a reservable bed target. Learned behavior alone cannot issue a rescue with nowhere to carry the patient. Hauling has independent stockpile and job checks. A successful rescue needs the bed as well as a patient. Animal hauling uses the hauling giver and storage destination checks, so an available rescuer or hauler is insufficient without a valid target. Guard and release change combat-related control instead of issuing those pickup jobs. The Animal decision tree requires completed Obedience for follow and defend, completed Rescue for a 75-cell rescue search, and completed Haul plus manipulation for the hauling branch. Hauling creates the same storage job family used by pawns. Rescue resolves a suitable reachable bed instead. The defend-master giver sets flag radius to 5 normally and 50 when the master has released the trained animal and its Release training is complete.

**Sources**  
JobGiver_Haul.TryGiveJob; JobGiver_RescueNearby.TryGiveJob; TrainableDefOf  
JobGiver_RescueNearby.TryGiveJob, JobGiver_Haul.TryGiveJob, JobGiver_RescueNearby.TryGiveJob, JobGiver_Haul.TryGiveJob, TrainableDefOf, Animal.xml, JobGiver_Haul.TryGiveJob, JobGiver_RescueNearby.TryGiveJob, JobGiver_AIDefendMaster.GetFlagRadius

**Resolved** · Traced

## 17.07

- [x] **Track animal revenge, hunting and pack response**

Hunting is assigned by the hunt work giver, while an animal choosing prey calls FoodUtility. Separate revenge behavior may follow handler or hunter harm.

Hunting eligibility, predator prey selection and failed tame revenge are distinct entry points. Testing an untamed animal's aggression after damage does not establish the chance that attempting to tame that same species will trigger a reaction. Failed taming checks a factionless non-mental-state recipient and the tame-failure retaliation chance. Damage uses its own manhunter gate before reaching shared propagation. That shared path starts at a 50% chance to try pack escalation when big threats are allowed, reduced by the attacker factor if caused by damage. Packmates must match the same or cross-aggro def, faction, district and be within 24 cells. Ordinary hunting requires an eligible Hunt designation and a viable firing position.

**Sources**  
WorkGiver_HunterHunt.HasJobOnThing; FoodUtility.IsAcceptablePreyFor; InteractionWorker_RecruitAttempt.Interacted  
WorkGiver_HunterHunt.HasJobOnThing, FoodUtility.IsAcceptablePreyFor, InteractionWorker_RecruitAttempt.Interacted, Pawn_MindState.CheckStartMentalStateBecauseRecruitAttempted, Pawn_MindState.StartManhunterBecauseOfPawnAction, Pawn_MindState.GetPackmates, WorkGiver_HunterHunt.HasJobOnThing

**Resolved** · Traced

