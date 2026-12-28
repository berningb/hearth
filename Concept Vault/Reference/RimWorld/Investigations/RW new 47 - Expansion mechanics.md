# Expansion mechanics

[[RimWorld beyond the checklist]] · [[RimWorld field guide]]

## 47.01

- [x] **How does a persona weapon bond, and what blocks equipping it later?**

A bondable persona weapon codes for its wielder when equipped and stores the same weapon on the pawn's equipment tracker. EquipmentUtility rejects another pawn's coded weapon and can reject a second bondable weapon for the current wielder. A trait with neverBond makes the weapon nonbiocodable, so that ordinary bond does not form.

**What the earlier entry left out**  The melee trace covers attacks but not Royalty's equipment ownership state.

Related investigation · [[RW 09 - Combat targeting#09.08|09.08 · Resolve melee tools, dodge, reach and attack timing]]

**Code and definitions**  CompBladelinkWeapon.Biocodable, CompBladelinkWeapon.Notify_Equipped, CompBladelinkWeapon.OnCodedFor, CompBiocodable.Notify_Equipped, EquipmentUtility.CanEquip, WeaponTraitDefs.xml

Search local code index · [CompBladelinkWeapon](../Web/index.html#lookup=CompBladelinkWeapon) · [CompBiocodable](../Web/index.html#lookup=CompBiocodable) · [EquipmentUtility](../Web/index.html#lookup=EquipmentUtility)

## 47.02

- [x] **What happens to a caravan that takes the Royalty shuttle permit?**

The map permit creates a shuttle transport ship for a valid landing cell. The caravan route instead packages caravan inventory and directly held members into a travelling shuttle, removes the caravan world object and retains the selected arrival action. A free use still stamps permit use. Paid use also removes favor.

**What the earlier entry left out**  The permit investigation covers entitlement, favor and cooldown but does not follow the caravan transport lifecycle.

Related investigation · [[RW 28 - Royalty#28.04|28.04 · Trace permit points, targeting, cooldown and honor spending]]

**Code and definitions**  RoyalTitlePermitWorker_CallShuttle.ValidateTarget, RoyalTitlePermitWorker_CallShuttle.CallShuttle, RoyalTitlePermitWorker_CallShuttle.CallShuttleToCaravan, CompLaunchable.ChoseWorldTarget

Search local code index · [RoyalTitlePermitWorker_CallShuttle](../Web/index.html#lookup=RoyalTitlePermitWorker_CallShuttle) · [CompLaunchable](../Web/index.html#lookup=CompLaunchable)

## 47.03

- [x] **When does a biosculpter consume ingredients and eject its occupant after a power cut?**

Entry requires the selection state and power, and cycle-specific extra ingredients are consumed on acceptance. The pod needs five nutrition. Powered progress resumes after shorter interruptions, but a 60,000-tick power-cut counter ejects the occupant.

**What the earlier entry left out**  The chronic-conditions and aging investigation does not follow Ideology's biosculpter lifecycle.

Related investigation · [[RW 10 - Injury and medicine#10.08|10.08 · Trace chronic conditions, aging, scars and prosthetic tradeoffs]]

**Code and definitions**  CompBiosculpterPod.CanAcceptOnceCycleChosen, CompBiosculpterPod.TryAcceptPawn, CompBiosculpterPod.CompTick, CompBiosculpterPod_AgeReversalCycle.CycleCompleted, Buildings_Ideo.xml

See also [[RW new 44 - Needs and life events#44.03|44.03 · Pawn effects and eligibility]]

Search local code index · [CompBiosculpterPod](../Web/index.html#lookup=CompBiosculpterPod) · [CompBiosculpterPod_AgeReversalCycle](../Web/index.html#lookup=CompBiosculpterPod_AgeReversalCycle)

## 47.04

- [x] **What happens to the neural supercharger after use, and what pauses its recharge?**

After using it, the pawn receives the NeuralSupercharge brain hediff and the unit discharges. Its recharge countdown only advances while powered.

**What the earlier entry left out**  The earlier refueling trace omits the brain effect and the power-dependent recharge timer.

Related investigation · [[RW 19 - Power and utilities#19.05|19.05 · Measure automatic refueling, switching and repair]]

**Code and definitions**  CompNeuralSupercharger.CanAutoUse, JobGiver_GetNeuralSupercharge.TryGiveJob, JobDriver_GetNeuralSupercharge.MakeNewToils, CompRechargeable.CompTick, Buildings_Ideo.xml

See also [[RW new 44 - Needs and life events#44.02|44.02 · Pawn effects and eligibility]]

Search local code index · [CompNeuralSupercharger](../Web/index.html#lookup=CompNeuralSupercharger) · [JobGiver_GetNeuralSupercharge](../Web/index.html#lookup=JobGiver_GetNeuralSupercharge) · [JobDriver_GetNeuralSupercharge](../Web/index.html#lookup=JobDriver_GetNeuralSupercharge) · [CompRechargeable](../Web/index.html#lookup=CompRechargeable)

## 47.05

- [x] **How does a Biotech growth vat age a child and what happens if its supplies fail?**

A working child vat applies 20 biological age ticks per game tick at unit occupant speed and finishes when its occupant reaches 18. Power loss or no nutrition raises normalized biostarvation by 0.5 per day. Powered and fed operation lowers it by 0.1 per day. The embryo path uses a 540,000-tick nominal deadline and can destroy a fully starved embryo.

**What the earlier entry left out**  The learning chapter covers growth points and growth moments but does not trace the vat's food, power and ejection state.

Related investigation · [[RW 30 - Biotech families and genes#30.02|30.02 · Follow learning, school, growth moments and age restrictions]]

**Code and definitions**  Building_GrowthVat.Tick, Building_GrowthVat.BiostarvationDailyOffset, Building_GrowthVat.DestroyEmbryo, Building_GrowthVat.EmbryoBirth, Buildings_Misc.xml

Search local code index · [Building_GrowthVat](../Web/index.html#lookup=Building_GrowthVat)

## 47.06

- [x] **What stops a Polux tree from cleaning pollution, and does it make wastepacks?**

The tree's pump targets eligible pollution within 7.9 cells every 25,000 ticks and clears pollution directly. Its zero pumps-per-wastepack setting skips the pack-spawn branch. The component checks for qualifying artificial buildings in radius on a 60-tick hash and disables the pump when its obstruction cache is populated.

**What the earlier entry left out**  The pollution investigation follows manual or infrastructure cleanup but omits the Biotech tree's distinct clearance rules.

Related investigation · [[RW 31 - Biotech mechs and waste#31.05|31.05 · Trace pollution spread, cleanup, freezing and disposal]]

**Code and definitions**  CompPollutionPump.CompTick, CompPollutionPump.GetCellToUnpollute, CompPollutionPump.Pump, Plants_Special.xml

Search local code index · [CompPollutionPump](../Web/index.html#lookup=CompPollutionPump)

## 47.07

- [x] **Who can undergo ghoul infusion and how does it affect faction membership?**

The Anomaly recipe requires an adult pawn that is not already a mutant. A successful surgery changes it to Ghoul and moves it into the player faction. The violation check uses the pre-conversion home faction and reports a base -50 goodwill effect when the procedure counts as a violation.

**What the earlier entry left out**  The entity investigation covers existing ghouls and attacks but does not trace the colony conversion bill.

Related investigation · [[RW 32 - Anomaly#32.04|32.04 · Run each entity’s reveal, attack, containment and countermeasure]]

**Code and definitions**  Recipe_GhoulInfusion.AvailableOnNow, Recipe_GhoulInfusion.ApplyOnPawn, Recipes_Surgery_Misc.xml

Search local code index · [Recipe_GhoulInfusion](../Web/index.html#lookup=Recipe_GhoulInfusion)

## 47.08

- [x] **How does the bioferrite harvester decide which held entities produce material and when it unloads?**

A powered harvester sums the output of occupied linked platforms. Output is entity body size times density and drops to zero for an entity marked BioferriteExtracted. The buffer caps at 60 and becomes ready for hauling at 30 whole units. Taking it out rounds down and keeps any fractional remainder.

**What the earlier entry left out**  Containment research covers safety, suppression and study, while automatic bioferrite extraction is a separate production route.

Related investigation · [[RW 32 - Anomaly#32.03|32.03 · Measure containment, escape timing, study and suppression]]

**Code and definitions**  Building_BioferriteHarvester.BioferritePerDay, Building_BioferriteHarvester.Tick, Building_BioferriteHarvester.TakeOutBioferrite, CompProducesBioferrite.BioferritePerDay

Search local code index · [Building_BioferriteHarvester](../Web/index.html#lookup=Building_BioferriteHarvester) · [CompProducesBioferrite](../Web/index.html#lookup=CompProducesBioferrite)

## 47.09

- [x] **What does the Odyssey sentience catalyst change about animal training?**

When an animal has the catalyst hediff, effective trainability advances one entry in intelligence-order definitions and clamps at the highest tier. The same hediff offsets wildness by -0.25 and consciousness by +0.10. It changes training eligibility rather than directly completing training tasks, and a top-tier animal gains no extra tier.

**What the earlier entry left out**  The base animal training investigation follows training and bond chances without the one-tier upgrade that changes eligibility.

Related investigation · [[RW 17 - Animal husbandry#17.03|17.03 · Measure taming, training, decay and bonds]]

**Code and definitions**  TrainableUtility.GetTrainability, TrainableUtility.GetNextHighestTrainability, Hediff_SentienceCatalyst.TipStringExtra, Hediffs_BodyParts_Prosthetic.xml

Search local code index · [TrainableUtility](../Web/index.html#lookup=TrainableUtility) · [Hediff_SentienceCatalyst](../Web/index.html#lookup=Hediff_SentienceCatalyst)

