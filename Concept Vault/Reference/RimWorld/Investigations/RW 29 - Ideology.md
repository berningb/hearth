# Ideology

<!-- chains start -->
**Follow the simulation**

- [[RW 54 - Expansion interactions#54.04|54.04 · What does an Ideology Archonexus relocation do to active Anomaly, Biotech and Odyssey progression?]]
- [[RW 60 - Coordination and ownership#60.09|60.09 · Can conversion change sleeping arrangements and sever animal bonds?]]
- [[RW 60 - Coordination and ownership#60.10|60.10 · Can choosing a ritual position assign a bed?]]
- [[RW 65 - Guests and captivity#65.02|65.02 · Who can act on the ideology target chosen in the prisoner tab?]]
- [[RW 65 - Guests and captivity#65.05|65.05 · When does the Suppress selection actually increase a slave's suppression?]]
- [[RW 65 - Guests and captivity#65.07|65.07 · What does canceling the slave execution confirmation restore?]]
- [[RW 66 - Shared caches and delayed work#66.08|66.08 · Why can planned ritual furniture affect placement guidance?]]
- [[RW 71 - Job failure conditions#71.01|71.01 · What prevents a relic container from being opened when another pawn starts interacting with it?]]
- [[RW 74 - Social and ritual decisions#74.01|74.01 · What does Begin actually commit after a ritual roster has been planned?]]
- [[RW 74 - Social and ritual decisions#74.02|74.02 · Can a guest leave a ritual without canceling it for everyone?]]
- [[RW 74 - Social and ritual decisions#74.03|74.03 · When does Cancel Ritual still run an outcome worker?]]
- [[RW 74 - Social and ritual decisions#74.04|74.04 · When is a role selected from the Social card actually assigned or removed?]]
- [[RW 74 - Social and ritual decisions#74.07|74.07 · How does adding a preferred xenotype change social opinion without changing genes?]]
- [[RW 77 - Bills and design tools#77.03|77.03 · When does choosing a style or graphic variant affect the next item a bill produces?]]
- [[RW 85 - Signals and event dispatch#85.01|85.01 · Does accepting a desperate joiner award charity development points before the pursuing threat arrives?]]
- [[RW 85 - Signals and event dispatch#85.04|85.04 · What makes a sky-lantern festival target usable, and why can it still reject assigned participants?]]
- [[RW 85 - Signals and event dispatch#85.05|85.05 · When can a new colonist connect to a Gauranlen tree after its connector dies?]]
- [[RW 85 - Signals and event dispatch#85.08|85.08 · Who reacts when an Ideology relic is lost or destroyed?]]
- [[RW 86 - Pawn creation and development#86.08|86.08 · Does Work Drive duration use the caster's or the target's ideology?]]
- [[RW 92 - Population and daily time#92.03|92.03 · Why can the population graph and an ideology's believer count include different people?]]
- [[RW 94 - Quest selection and fallback#94.05|94.05 · How does the Archonexus picker turn goods across maps and caravans into seven selectable item rows?]]
- [[RW 94 - Quest selection and fallback#94.06|94.06 · Which Archonexus choices take effect before the player actually picks the new tile?]]
- [[RW 94 - Quest selection and fallback#94.08|94.08 · How do crafting and trader generation select an Ideology style for the same item definition?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 44 - Needs and life events#44.02|44.02 · When does the neural-supercharge demand create a thought and when will the pawn use the machine?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - ideology|Related chapter]] · 9 of 9 resolved

## 29.01

- [x] **Compare fixed and fluid ideologies, reforms and generated beliefs**

Fluid ideology's initial absolute meme-count range is one. Foundation generation and later reform are distinct stages, with reform dependent on the selected ideology type and earned progress.

The one-meme initial fluid generation cap applies to foundation creation. It does not describe the allowed meme count after earned reform because that uses the separate reform route. Reformation thresholds rise 10, 12, 14, 16, 18 and 20 points as the reform count reaches five. The reform tracks one change to memes, structure or styles in its first stage and opens precepts, narrative and appearance in its second. Committing copies the edited ideology onto the existing object, resets development points, increments reform count and refreshes building style references.

**Sources**  
IdeoFoundation.MemeCountRangeFluidAbsolute, Ideo, IdeoUtility, IdeoFoundation.AddRequiredPreceptsForMemes  
IdeoFoundation.MemeCountRangeFluidAbsolute, IdeoUtility, IdeoFoundation.AddRequiredPreceptsForMemes, IdeoDevelopmentTracker.NextReformationDevelopmentPoints / Notify_Reformed / Dialog_ReformIdeo / IdeoDevelopmentUtility.ApplyChangesToIdeo

**Resolved** · Traced

## 29.02

- [x] **Resolve memes, precepts, apparel, food and mood conflicts**

Roles and memes constrain available precepts. The belief-driven restrictions are applied through active precepts and role state, including apparel and thought effects, so effects can differ between two pawns in one colony.

Trait-compatible clothing can still break a role's apparel requirement. Precept and role lookups use the pawn's own ideology, so the same item or meal can produce different consequences for different pawns on the same map. Adding a precept that lists required memes succeeds with any one matching required meme, while any matching conflicting meme rejects it. An issue allowing only one precept rejects a second answer and shared exclusion tags add a separate check. Cannibalism_Abhorrent binds the eating event and human leather apparel to distinct thoughts, with a Cannibal trait exception on the ingestion memory. Ravenous cannibalism occupies the same issue and can favor human leather instead. This gives a concrete source example where food, worn apparel and role apparel need independent checks. Cannibalism_Abhorrent listens to AteHumanMeat for the eater's memory and separately for knowledge by believers. Wearing human leather is checked by ThoughtWorker_Precept_HumanLeatherApparel instead of the ingestion event. The negative memory lists Cannibal as a nullifying trait. A precept-specific role garment check may still run independently for that pawn.

**Sources**  
Ideo, IdeoFoundation, Precept_Role, Ideology/Defs/ThoughtDefs, Ideo.AddPrecept  
Ideo.AddPrecept, Precept_Role, Ideology/Defs/ThoughtDefs, IdeoFoundation.CanAdd / Precepts_Cannibalism.xml / ThoughtWorker_Precept_HumanLeatherApparel / Precept_Role.ApparelRequirements, Precepts_Cannibalism.xml / Precept_Role.ApparelRequirements

**Resolved** · Traced

## 29.03

- [x] **Measure certainty loss, conversion and crisis**

Conversion reduces certainty and can change ideology at zero with new certainty 0.5. Certainty is clamped and mood affects passive daily change. Biotech age modifiers can change the size of a conversion attempt.

With factor scaling disabled, a 0.10 reduction at 0.12 certainty leaves 0.02. At 0.10 certainty the reduction converts and sets the new value to 0.50. Babies and classic mode exit first, and returning to a previously held ideology skips the new-member history event. At mood 20%, 50% and 80%, the passive base rates are +0.01, +0.02 and +0.03 certainty per day. At the child life-stage lower age Biotech multiplies losses by two and divides positive changes by two. A mental state or deathrest suppresses passive gain. Crisis runs a separate 0.5 conversion attempt with age scaling disabled, so 0.60 becomes 0.10 without conversion while 0.50 can convert.

**Sources**  
Pawn_IdeoTracker.IdeoConversionAttempt / CertaintyChangeFactor / CertaintyChangePerDay  
Pawn_IdeoTracker.IdeoConversionAttempt, Pawn_IdeoTracker.CertaintyChangePerDay, ConversionTuning.CertaintyPerDayByMoodCurve / Pawn_IdeoTracker.IdeoTrackerTickInterval / ApplyCertaintyChangeFactor / IdeoConversionAttempt / MentalState_IdeoChange.PreStart

**Resolved** · Traced

## 29.04

- [x] **Trace role eligibility, duties and special abilities**

Assigning a role can change apparel expectations, available abilities and work settings. Roles have chosen-pawn restrictions, so membership alone does not guarantee eligibility.

Role eligibility can block an assignment before apparel checks. Apparel expectations and granted abilities are consequences of role state, so removing that role changes the conditions for retaining its granted abilities independently of whether the same apparel remains equipped. ValidatePawn rejects factionless pawns, dead or destroyed pawns, player pawns outside the free non-slave colonist set and pawns failing role requirements. The Leader example raises expectations by two, governs faction leadership, and supplies the role and ability used by LeaderSpeech. Assigning a successor in play clears leader roles in other faction ideologies. The outgoing pawn's temporary abilities, disabled work and apparel state are refreshed on removal and the incoming role abilities are rebuilt. A singleton role assignment writes the new pawn and notifies the old pawn of removal before notifying the new one. Both paths dirty temporary abilities, work types and apparel role state. Assigning a player leader while playing sets faction leader and clears any other leader roles in that faction's ideologies. A role's ability list is refreshed by FillOrUpdateAbilities, letting the cache follow the new holder.

**Sources**  
Precept_Role, Pawn_IdeoTracker, Ideology/Defs/PreceptDefs, Precept_Role.GenerateNewApparelRequirements  
Precept_Role, Pawn_IdeoTracker, Ideology/Defs/PreceptDefs, Precept_Role.ValidatePawn / Notify_PawnAssigned / Notify_PawnUnassigned / Precept_RoleSingle.Assign / FillOrUpdateAbilities / Precepts_Role.xml / Precepts_Ritual.xml, Precept_RoleSingle.Assign / Precept_Role.ValidatePawn

**Resolved** · Traced

## 29.05

- [x] **Test ritual scheduling, attendance, quality and outcomes**

Ritual participant roles and valid focus determine who can join. Quality components weight eligible positive outcomes. For a base positive weight 0.4, quality 0.5 produces 0.2 before normalization.

With just a possible positive weight 0.4 and possible nonpositive weight 0.6, quality 0.5 yields probability 0.2 divided by 0.8, or 25% positive. A disallowed outcome is omitted from the normalizer. Negative and neutral weights are unchanged by quality. A calendared ritual adds its obligation at its selected day, at the exact relative tick match, unless it is an anytime ritual or fails the required player-ideology restriction. Generated dates avoid existing occupied dates and prefer spaced dates. A humanlike attendee whose role counts must be inside the gathering area for at least half the duration to contribute at resolution. For two eligible outcomes with base weights 0.4 positive and 0.6 nonpositive at 0.5 quality, normalized positive weight is 0.2 divided by 0.8, or 25%. LeaderSpeech is one explicit anytime comparison. ParticipantCount only accumulates while an eligible pawn is inside the gathering area. Humanlikes must attend at least half of the configured duration or half of progress ticks for a dynamic duration. In a 2,000-tick ritual a countable pawn present 999 ticks contributes zero and at 1,000 ticks contributes one. A role marked countsAsParticipant false contributes zero even when present throughout. The preview counts expected participants before live attendance is known.

**Sources**  
RitualBehaviorDef, RitualOutcomeEffectWorker_FromQuality.ChanceWithQuality  
RitualOutcomeEffectWorker_FromQuality.GetOutcomeChanceAtQuality, RitualOutcomeEffectWorker_FromQuality.ChanceWithQuality, RitualObligationTrigger_Date.RandomDate / Tick / CurrentTickRelative / OccursOnTick / RitualOutcomeComp_ParticipantCount.Tick / Count / RitualOutcomeEffectWorker_FromQuality.GetOutcomeChanceAtQuality / RitualPatterns.xml, RitualOutcomeComp_ParticipantCount.Tick / GetQualityFactor

**Resolved** · Traced

## 29.06

- [x] **Follow relic clues, recovery and installation**

Relic hunt site generation, entry and recovery use separate steps. A reliquary pilgrimage has its own script. First entering a map does not establish possession or installation of the relic.

Relic Hunt schedules clue subquests at 300,000–600,000 tick intervals until five successes. Starting extraction passes a security trigger. Destroying the quest relic fails the hunt. If the altar map is removed while the live relic remains on that map, the worker keeps it available for a later visit. When the relic is no longer on the altar map, the normal map-removal path sends the success signal. A reliquary accepts a particular relic object via its relic predicate rather than a ThingDef alone. Pilgrims require a loaded reliquary and have separate exits for veneration, map removal, destruction and hostility. A clue chain commissions the altar with the particular relic object. If a map is removed while that live object remains there, the altar worker despawns it or removes it from its holder and resets the spawn flag for a return visit. Installation reserves relic and reliquary, checks fullness during approach and carrying, and requires a 300-tick wait before deposit. If the container disappears or fills during the wait, that toil fails. Ordinary installed-container despawn attempts to drop all held objects nearby. WillReplace is the exception. A reliquary rejects the ThingDef query for storage because eligibility depends on the individual object's relic marker. A generic item with the same definition as the quest relic does not satisfy Accepts. Recovery from a reliquary is separate from ancient altar quest completion and uses the held object identity.

**Sources**  
Script_RelicHunt.xml, Script_ReliquaryPilgrims.xml, quest-part signals  
QuestNode_Root_RelicHunt.RunInt, SitePartWorker_AncientAltar.ShouldKeepMapForRelic, SitePartWorker_AncientAltar.Notify_SiteMapAboutToBeRemoved, CompRelicContainer.Accepts, QuestNode_Root_ReliquaryPilgrims.RunInt, QuestNode_Root_RelicHunt.RunInt / SitePartWorker_AncientAltar.Notify_SiteMapAboutToBeRemoved / JobDriver_InstallRelic.TryMakePreToilReservations / MakeNewToils / CompRelicContainer.Accepts / CompThingContainer.PostDeSpawn, CompRelicContainer.Accepts / IsRelic

**Resolved** · Traced

## 29.07

- [x] **Trace suppression, slave rebellions and emancipation**

Suppression changes through interactions and other actions. Rebellion initiation has a mean-time calculation and a separate participation gate per pawn, so a single initiator does not imply everyone joins.

Vacuum and pocket maps that prevent prisoner escape reject participants before the awake and downed checks. Local rebellions further filter eligible peers within 35 cells. Holding other factors fixed, the weapon factor divides initiation MTB by four. Passive suppression falls by 0.0025 times SlaveSuppressionFallRate on an unfrozen need interval. Rebellion aborts without an exit and group-up cell. On start it wakes and undrafts recruits, ends their jobs, drops carried things and updates attack targets. Aggressive groups can move from assembly to an assault and then an exit-fighting toil. Passive groups head into the escape toil. Adding or losing members clears reachability cache. Emancipation requires a secure slave in the selected mode, then GuestRelease unclaims property and either leaves the pawn on the map if wild or home-faction player or runs the departure branch. Without modifiers an unfrozen suppression need falls 0.0025 per interval. Its bar marks 30% and 15%. An emancipation job reserves the slave and can fail due to a changed interaction mode, downing, aggression, forbiddance, insecure status or another pawn interacting. Only after reaching the secure slave does it call GenGuest.EmancipateSlave.

**Sources**  
SlaveRebellionUtility.IncrementSuppression / InitiateSlaveRebellionMtbDays / CanParticipateInSlaveRebellion  
SlaveRebellionUtility.CanParticipateInSlaveRebellion, SlaveRebellionUtility.InitiateSlaveRebellionMtbDays, Need_Suppression.NeedInterval / SlaveRebellionUtility.StartSlaveRebellion / LordJob_SlaveRebellion.CreateGraph / Notify_PawnLost / JobDriver_EmancipateSlave.MakeNewToils / GenGuest.SlaveRelease / GuestRelease, Need_Suppression.NeedInterval / DrawSuppressionBar / JobDriver_EmancipateSlave.TryMakePreToilReservations / MakeNewToils / SlaveRebellionUtility.InitiateSlaveRebellionMtbDays

**Resolved** · Traced

## 29.08

- [x] **Test Gauranlen pruning, dryad roles and pod recovery**

Pruning raises clamped connection strength with pawn pruning and Plants modifiers. Nearby buildings can increase daily loss. Connected dryad capacity comes from a connection-strength curve and the special pod requires three dryads.

Nearby qualifying structures add a daily loss based on the nearest blocking building. In Gaumaker mode the 300-tick check needs three dryads and a valid cell to spawn the cocoon. The complementary branch destroys an existing cocoon when mode or count no longer qualifies. A caste cocoon takes five days. Completion replaces the old pawn with a generated dryad and copies biological age and a non-numerical name. A mode change or tree-return condition destroys the cocoon early and releases its occupant. The three-day healing pod restores the existing dryad's conditions or missing parts, and an empty pod expires after 600 ticks. Gauranlen pruning multiplies a base gain by PruningSpeed or 0.75 when the stat is disabled, plus its Plants skill curve.

**Sources**  
CompTreeConnection.Prune / MaxDryads / ConnectionStrengthLossPerDay / DryadsToCreatePod  
CompTreeConnection.ConnectionStrengthLossPerDay, CompTreeConnection.CompTick, Buildings_Misc.xml / CompDryadCocoon.TryAcceptPawn / Complete / CompTick / CompDryadHealingPod.TryAcceptPawn / CompTreeConnection.ConnectionStrengthGainPerHourOfPruning

**Resolved** · Traced

## 29.09

- [x] **Run each Archonexus transfer and final result**

A hidden root manages special cycle quests. Faction deals exchange a settlement for map pieces, use restricted survivor selection and are followed by starting a new colony. The final map leads to the Archonexus core.

The first two cycles gate settlement offers at 350,000 wealth. Each chooser allows five colonists, five animals and seven items, with one relic on the first transfer and two on the second. Canceling reopens the offer. Completing a transfer clears research and reapplies player starting research plus finished ClassicStart projects, and resets faction relations. The third cycle spawns an Ancients site 10–40 tiles away. A selected pawn must reach the core interaction cell and receives an activation job. The activation starts a six-second countdown and then credits, counting living non-lodger humanlikes on the core map and passing exit-to-menu to the credits screen.

**Sources**  
Script_EndGame_ArchonexusVictory.xml, QuestNode_Root_ArchonexusVictory, Building_ArchonexusCore, QuestNode_Root_ArchonexusVictory.RunInt  
QuestNode_Root_ArchonexusVictory_Cycle.PickNewColony, QuestPart_NewColony, MoveColonyUtility.MoveColonyAndReset, QuestNode_Root_ArchonexusVictory_ThirdCycle.RunInt, Building_ArchonexusCore.GetMultiSelectFloatMenuOptions, ArchonexusCountdown.EndGame

**Resolved** · Traced

