# Genes, childhood and belief

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/biotech.html)

These expansions add systems that change which jobs are possible, how pawns develop, and what colony life means to them. Their shared design pattern is a visible need or rule feeding into ordinary job selection.

## Children learn through daily activity

Children have a learning need. They seek learning activities during Recreation or Anything time. The learning need falls by 0.00045 per need interval. When a learning action succeeds, its own activity applies a gain. A satisfied need increases growth points. The age tracker scales growth by learning level, the child’s growth factor and their biological aging rate.

Growth points unlock tiers rather than directly assigning adult skill. The thresholds are 30, 55, 80, 100, 120, 135, 150 and 162. At 100, one passion gain becomes available. Tier 8 offers a choice of six traits, plus the tier’s passion gains. Learning can improve the options at later growth moments. It cannot ensure that a preferred trait appears.

A child with 100 growth points has reached tier 4. Reaching 120 earns tier 5. How quickly the child gets there depends on aging and learning, so the age milestone and tier are separate facts.

Need_Learning.Learn / NeedInterval · Pawn_AgeTracker.GrowthPointsPerDay / GrowthTier · GrowthUtility.GrowthTiers. Learning activities are independently gated by the child’s schedule and local conditions.

## Genes and xenotypes

Pawn_GeneTracker separates endogenes from xenogenes. The displayed gene set includes active genes and genes overridden by another gene. That distinction explains why a gene can remain present but have no current effect.

Gene definitions can add complexity, metabolism and archite requirements. Those are gene-set accounting values, not an automatic quality score. The xenotype definition groups genes and presentation. A custom xenotype can differ from the pawn’s current active gene effects. To diagnose a stat, inspect the active and overridden genes and their gene stat parts.

Genes can also define resources and periodic effects. A resource gene ticks over time and can expose a gizmo. A pawn can have several genes that contribute to one outcome. Appearance labels alone do not tell whether a gene is active.

Pawn_GeneTracker.GenesListForReading · GeneDef.biostatCpx / biostatMet / biostatArc / resource fields · gene-specific Gene classes. Exact totals depend on the installed gene definitions and active gene combination.

## Mechanitors run a bandwidth budget

Total bandwidth comes from the overseer’s MechBandwidth stat. Used bandwidth sums controlled, non-gestating mechs and gestating subjects. A mech’s BandwidthCost is compared against remaining capacity before control can be granted.

With 6 bandwidth and two active mechs costing 2 and 3, used bandwidth is 5 and one remains. A new mech costing 2 fails the capacity check. Gestating mechs are counted through a separate tracker property.

Control groups and bandwidth are different limits. A pawn can have free bandwidth but no available control group. Dropping gear with a positive MechBandwidth stat offset can remove capacity. The game can warn about which mechs would lose their overseer control.

MechanitorUtility.CanControlMech · Pawn_MechanitorTracker.TotalBandwidth / UsedBandwidth / TotalAvailableControlGroups / TryGetMechsLostFromBandwidthReduction

## Ideology makes values operational

An ideology stores memes, roles, precepts and style. A precept can affect a mood thought, restrict an action or change what the colony treats as acceptable. The relevant check is usually the pawn’s applicable precept or role, not the label shown over a ritual icon.

Ritual definitions describe participant roles, who counts as a participant, substitutions, child eligibility, reachability requirements and timed stages. A funeral’s base behavior lasts 5,000 ticks. Its moralist role can be required to reach the focus and does not count toward the participant total. Other rituals use their own duration, roles and stage-ending rules.

Ritual quality evaluates the actual setup and participants through a ritual worker. The definition’s duration alone does not promise a good outcome. A colonist can be nearby yet fail a role requirement, be unable to reach the focus or not qualify as a participant.

Ideo · PreceptDef · RitualBehaviorDef · RitualRoleTag · RitualBehaviorWorker_Funeral. Ideology XML contains many distinct role and stage combinations.

## Useful checks

- For a slow-growing child, inspect the learning schedule, need level, aging speed and current growth tier.
- For a missing gene effect, inspect active versus overridden genes and the source stat part.
- For an idle mech, check remaining bandwidth, gestation, command groups and the overseer link.
- For a failed ritual, check the specific role, required focus, reachable cells, participant status and stage triggers.
- For a mood penalty, identify the active precept and thought before changing the schedule or assigning a role.

Static inspection of RimWorld 1.7.5041 rev1065, Assembly-CSharp.dll, Data/Biotech and Data/Ideology. Expansion rules, defs and methods vary. These examples are code and definition traces, not results from a live colony.
