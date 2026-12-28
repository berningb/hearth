# Mech production and upkeep

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/mechs.html)

Mechs are a production chain, a power load, a waste stream and a control budget. Failure in one stage can strand a forming mech even when the workstation and materials appear intact.

## Gestation uses a bill with stages

A mech recipe can require a mechanitor, research, ingredients and one or more gestation cycles. A light recipe uses 1,800 work units and has a base forming period of 120,000 ticks, or two days. Its light-mech template asks for 50 steel and one basic subcore. Worker skill affects work speed. Work is performed by the autonomous gestator, not by a pawn standing at the console.

The gestator must be powered and the bound mechanitor must be alive and not suspended. It ticks the active bill only while those checks pass. Loss of power, death or suspension pauses forming. Waste is produced at completion. Gestation can reserve the intended mech's bandwidth before the new mech joins the overseer. The tracker counts bandwidth from active gestation bills separately.

One light mech gestation costs an illustrative 2 bandwidth. With 6 total and 5 already used, this bill has insufficient capacity even before the mech appears. A bill paused for a suspended bound pawn still has its own gestation-cycle state.

Resurrection is another family of recipes. It has a mech corpse as a source and uses a matching gestator tier. A dead mech does not return through the ordinary new-mech bill.

Building_MechGestator.BoundPawnStateAllowsForming / Tick / Notify_FormingCompleted · Pawn_MechanitorTracker.UsedBandwidthFromGestation · Recipes_MechGestator_Light.xml · Recipes_MechResurrection.xml

## Charging drains energy and makes waste

A standard recharger draws 200 power while operating and accepts only medium, heavy and ultraheavy mechs. The basic charger is for light mechs. Charging adds energy at 0.0008333 per tick, equivalent to 50 units per day on a 60,000-tick day, until the mech is full or the charger is unavailable.

During charging, waste progress scales with the mech's WastepacksPerRecharge stat and the fraction of its energy capacity being restored. At a full waste cycle the charger creates one pack and resets its progress if its internal container is empty. Its container holds five packs. When the cycle is full and that container is still occupied, charging is disallowed. A blocked waste output can therefore stop an otherwise powered charger.

Mech energy falls by 10 per day while active and 3 while idle. At zero, the mech shuts down. While self-shutdown it gains 1 per day. It wakes once energy reaches 15 or when charging begins. A downed mech loses energy at a separately modified rate. These base rates are adjusted by the mech's energy-usage stat.

Building_MechCharger.ChargePerTick / WasteProducedPerTick / CanPawnChargeCurrently · Need_MechEnergy.NeedInterval / FallPerDay · Buildings_Rechargers.xml

## Waste storage needs its own plan

Rechargers and gestators store produced packs internally. Hauling is separate from the production job. The basic atomizer holds ten packs and consumes one every 30,000 ticks while powered. That is one pack per half day, or two per day at continuous operation. Filling it with ten packs represents five days of work. Power loss pauses atomization and preserves partial progress. A powered, full atomizer cannot accept more packs until the contents are processed.

This creates a throughput check. If a charger produces three packs daily and the atomizer consumes two, the stored total grows by one per day. An overflow can eventually stop recharging. More chargers increase waste input, while extra atomizers increase disposal throughput only when they can be powered and supplied.

CompAtomizer.TicksPerAtomize / SpaceLeft / TicksLeftUntilAllAtomized · Building_WastepackAtomizer.Tick · Buildings_Misc.xml

## Control limits are two different numbers

Used bandwidth is the sum of bandwidth costs for overseen active mechs, plus the costs reserved by gestating bills. Gestating pawns are excluded from the active-subject sum to avoid double-counting. A new control link checks the spare bandwidth against that mech's BandwidthCost.

Control groups limit how many separate groups the mechanitor can organize. They do not add bandwidth. Within command control, the pawn's mechanitor tracker allows commands within 24.9 cells. A mech can remain overseen outside that map command radius, but direct command options can disappear.

Dropping equipment with a positive MechBandwidth stat offset can lower capacity. The tracker can estimate which assigned mechs must be detached when capacity falls below current use. Losing one piece of gear can therefore affect several controlled mechs.

MechanitorUtility.CanControlMech / TryGetMechsLostFromBandwidthReduction · Pawn_MechanitorTracker.TotalBandwidth / UsedBandwidth / TotalAvailableControlGroups

## Gene inheritance depends on gene category

Pawn_GeneTracker keeps endogenes and xenogenes in separate lists. Installing a xenotype adds its genes to one list or the other based on the xenotype's inheritable flag. Gene effects are collected from active genes and overridden genes, so inherited membership does not guarantee an expressed effect.

Pregnancy chooses genetic contributors and a set of inherited genes through separate logic. The code allows up to 50 assignment tries. With two eligible parents, a gene from one parent has a base one-half inheritance chance. A second contributor route has its own chance. IVF multiplies pregnancy chance by two, but it does not double gene inheritance odds. A gene already overridden in the child can still be present without contributing its normal effect.

Some xenogenes are introduced by a xenogerm rather than inherited through ordinary reproduction. Xenogenes and endogenes can have different persistence and gene-removal behavior. Inspect the exact gene flag and pregnancy path when explaining a child’s phenotype.

Pawn_GeneTracker.AddGene / CheckForOverrides · PregnancyUtility.ChanceOfNoFatherWithCandidates / ChanceToInheritOneParent / ChanceToInheritTwoParents / MaxGeneAssignmentTries

## Mechanical edge cases

- A gestator may pause when its bound pawn is suspended even though the gestator has power and ingredients.
- A full waste container can stop charging after the waste progress cycle completes.
- Mechanitor bandwidth can be occupied by active gestation before a mech is ready to control.
- Zero-energy shutdown is recoverable, but self-shutdown alone gains energy slowly at 1 per day.
- An atomizer without power pauses its timer. Its partial cycle is saved.
- A xenotype can list inherited genes whose effects are overridden in the current gene set.

Static inspection of installed RimWorld 1.7.5041 rev1065 and Data/Biotech definitions. Exact waste per charge, mech bandwidth costs and gene inheritance outcomes depend on individual definitions and pawn state. No live colony or save was run.
