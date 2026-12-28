# Royalty

<!-- chains start -->
**Follow the simulation**

- [[RW 54 - Expansion interactions#54.01|54.01 · Do Ideology darklight braziers count for an Imperial throne room?]]
- [[RW 68 - Character and health controls#68.06|68.06 · Does confirming an unauthorized royal implant immediately trigger a faction penalty?]]
- [[RW 79 - Travel and cargo decisions#79.12|79.12 · Who comes along when a pawn casts Farskip from a map versus a world caravan?]]
- [[RW 79 - Travel and cargo decisions#79.13|79.13 · What does Farskip do differently when aimed at a loaded map or at an allied caravan?]]
- [[RW 84 - Footprints and visual placement#84.04|84.04 · Why does a royal shuttle preview reject a clear footprint when its doorway cell is blocked?]]
- [[RW 91 - Hostility and targeting#91.04|91.04 · Why can an ability take a charge even if no nearby target receives its effect?]]
- [[RW 91 - Hostility and targeting#91.05|91.05 · How can using one ability disable a different command or ritual?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 44 - Needs and life events#44.08|44.08 · Why can the Authority need appear in the definitions without being added to current Royalty pawns?]]
- [[RW new 47 - Expansion mechanics#47.02|47.02 · What happens to a caravan that takes the Royalty shuttle permit?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - royalty|Related chapter]] · 8 of 8 resolved

## 28.01

- [x] **Trace honor sources, inheritance, title changes and renunciation**

Favor is tracked per faction. The tracker checks thresholds for an awardable title, records heirs by faction, and handles a separate title-reduction path. A holder's death can trigger an inheritance result for that title.

The Imperial title definitions set Freeholder at one favor and the next two titles at six each. From Freeholder, 12 available favor covers novice and acolyte in order, while 11 stops at novice. Default heir search tries living family within faction in configured relation order, then the same-faction humanlike with highest opinion, then family from outside the faction. Within a family class it sorts oldest first and prefers an eligible pawn with no title. An heir already above the deceased rank receives no inherited favor. Renouncing removes that rank's permits, reverts one rank, and zeros favor. The normal promotion ladder costs 1, 6, 6, 8, 10, 14 and 20 honor from Freeholder through Count. Honor denominated tribute uses RoyalFavorValue instead of silver market value. Base humanlike value is 3 and each unit of gold is 0.015, so 200 gold has raw value 3. The favor trade line rounds its currency cost upward and credits the negotiating pawn with the transfer amount in the trader's faction pool. Inheritance and renunciation remain distinct from trade and run through the heir and title trackers. Honor is stored separately by granting faction. GainFavor adjusts that pool and runs OnFavorChanged, while a successful TryRemoveFavor uses SetFavor to subtract from the same pool. A laborer permit therefore draws from advancement honor during cooldown. Negative permit balance does not partially spend because TryRemoveFavor returns false when the current balance is too small.

**Sources**  
Pawn_RoyaltyTracker.GainFavor / GetTitleAwardedWhenUpdating / SetHeir / ReduceTitle  
RoyalTitles_Empire.xml, Pawn_RoyaltyTracker.GetTitleAwardedWhenUpdating, Pawn_RoyaltyTracker.Notify_PawnKilled, Pawn_RoyaltyTracker.ReduceTitle, RoyalTitleInheritanceWorker.FindHeir, RoyalTitles_Empire.xml / TradeUtility.GetPricePlayerSell / Tradeable_RoyalFavor.CostToInt / ResolveTrade / Items_Resource_Stuff.xml / Races_Humanlike.xml / Pawn_RoyaltyTracker.ReduceTitle / RoyalTitleInheritanceWorker.FindHeir, Pawn_RoyaltyTracker.GainFavor / TryRemoveFavor / ReduceTitle / RoyalTitleInheritanceWorker.FindHeir

**Resolved** · Traced

## 28.02

- [x] **Test throne, bedroom, apparel and work restrictions**

Royal title definitions add room, apparel and work rules. Bed and throne suitability can block quest or ceremony access independently of pawn title. Compare the specific title's requirements because thresholds and restrictions vary.

An acolyte's definition lists Cleaning as a disabled work tag and RoyalTier2 or allowed alternatives for torso and head. Count adds a minimum apparel quality of Normal and disables work categories including Mining and Animals. An ascetic does not become conceited at the award, while ordinary player colonists use their conceited-trait eligibility. CanUpdateTitle checks favor independently of the bestowing quest's room conditions. Acolyte provides a concrete combined case. It lists Cleaning under disabled work tags. The torso and head requirements use RoyalTier2 with different allowed alternatives. The throne room needs 24 tiles, tagged flooring, an assigned throne and two glowing braziers. Beds and production buildings are forbidden there, with more exclusions from active expansions. Its bedroom needs 16 tiles and tagged flooring. The double-bed rule can be disabled by SlabBed_Preferred, and Biotech adds DeathrestCasket as a bed alternative while also applying its own building-tag restriction. Apparel satisfaction, room grace and the title's disabled work checks run independently. Bedroom and throne thoughts request unmet room requirements with grace-period conditions excluded. The throne enumerator returns early if there is no owned throne, its parent chain is not spawned or the map is less than ten ticks old. Bestowing instead tests the bestower's current room against the prospective title, so absence of an ongoing throne thought does not establish ceremony eligibility.

**Sources**  
RoyalTitles_Empire.xml, Pawn_RoyaltyTracker.AllTitlesInEffectForReading, Script_Bestower.xml  
RoyalTitles_Empire.xml, RoyalTitleUtility.ShouldBecomeConceitedOnNewTitle, Pawn_RoyaltyTracker.CanUpdateTitle, Script_Bestower.xml, RoyalTitles_Empire.xml (Acolyte) / RoomRequirement.MetOrDisabled / Pawn_RoyaltyTracker.GetUnmetThroneroomRequirements / GetUnmetBedroomRequirements / RoyalTitleUtility.ShouldBecomeConceitedOnNewTitle, Pawn_RoyaltyTracker.GetUnmetThroneroomRequirements / ThoughtWorker_ThroneRoomRequirementsNotMet.UnmetRequirements / JobDriver_BestowingCeremony.AnalyzeThroneRoom

**Resolved** · Traced

## 28.03

- [x] **Run bestowing with failed and interrupted ceremonies**

The bestowing quest uses the current title candidate and ceremony checks. Favor sufficient to upgrade does not itself perform bestowing. Throne suitability, map safety and ceremony attendance can affect progress.

TryUpdateTitle applies rewards and post-change processing only if the recorded title changes. A ceremony interrupted before that transition therefore has a distinct effect from an interruption after the award. Accepting a bestowal needs the recipient on a colony map, an eligible throne room, no danger and no ongoing bestowal. The lord gives 600 ticks for an early wait and can expire a waiting or interrupted ceremony after 30,000 ticks on its relevant transition. CeremonyDone and CeremonyFailed are distinct quest signals. The root also fails on either principal's death, stranded bestower or shuttle, or faction hostility. A failed offer does not permanently consume a pending promotion. Eligibility again tests CanUpdateTitle and absence of a current bestowal quest, so a qualified pawn can get another offer. The command checks throne requirements before start. The bestowing wait toil checks them again and calls MakeCeremonyFail if the room changed. The lord graph handles a blocked path to the spot by sending CeremonyFailed and can switch into an interruption state when the bestower enters a mental state, with a separate recovery transition when the mental state ends.

**Sources**  
Script_Bestower.xml, Pawn_RoyaltyTracker.CanUpdateTitle / TryUpdateTitle  
Pawn_RoyaltyTracker.TryUpdateTitle, Script_Bestower.xml, QuestNode_Root_BestowingCeremony.RunInt / LordJob_BestowingCeremony.CreateGraph / RoyalTitleUtility.ShouldGetBestowingCeremonyQuest / Pawn_RoyaltyTracker.CanUpdateTitle, Command_BestowerCeremony / JobDriver_BestowingCeremony.AnalyzeThroneRoom / MakeNewToils

**Resolved** · Traced

## 28.04

- [x] **Trace permit points, targeting, cooldown and honor spending**

Acolyte unlocks one permit point and can buy Laborer Team for one point. Activating that permit spends four favor if faction, cooldown and target checks allow it. Laborer Gang needs Count, the earlier permit and eight favor per use.

A purchased Laborer Team permit consumes one permit point, while a permitted use that spends four favor is charged to favor. A successor permit can require both the earlier permit and the higher title. Neither threshold is equivalent to a destination or cooldown check. CallLaborerTeam unlocks at Acolyte, costs one permit point, and requests four laborers for four days. First use or 60 elapsed days makes a call free. Early use costs four favor. The worker limits targeting to 44.9 cells without line of sight and routes through the permit quest before updating last-used tick and subtracting favor. The base aid check rejects hostile Empire, underground maps and Orbit when Odyssey is active. The caravan path separately requires usableOnWorldMap.

**Sources**  
RoyalPermits_Empire.xml, Pawn_RoyaltyTracker.AddPermit / GetPermitPoints, RoyalTitlePermitWorker  
RoyalPermits_Empire.xml, Pawn_RoyaltyTracker.AddPermit, RoyalTitlePermitWorker, RoyalPermits_Empire.xml / RoyalTitlePermitWorker.FillAidOption / FillCaravanAidOption / AidDisabled_NewTemp / RoyalTitlePermitWorker_CallLaborers.ValidateTarget

**Resolved** · Traced

## 28.05

- [x] **Measure meditation focus, psyfocus decay and neural heat**

Psyfocus checks at a 150-tick pawn hash interval and decays by the active band rate divided by 400 when the pawn is not meditating. Neural heat recovers separately each elapsed tick using RecoveryRate.

Meditation adds the pawn's focus-gain stat plus usable focus-object strength, divided by 60,000 per tick and clamped. At 0.50 combined daily gain, 6,000 meditation ticks add 0.05 focus when unclamped. At 60% focus, the high band loses 0.01875 percentage points per eligible 150-tick check while idle. As focus falls below 25%, the lowest band decrement applies. Meditation noted within 10 game ticks suppresses that decay. Heat independently loses RecoveryRate times elapsed seconds.

**Sources**  
Pawn_PsychicEntropyTracker.PsychicEntropyTrackerTickInterval / GainPsyfocus_NewTemp  
MeditationUtility.PsyfocusGainPerTick, JobDriver_Meditate, Pawn_PsychicEntropyTracker.GainPsyfocus_NewTemp, Pawn_PsychicEntropyTracker.PsychicEntropyTrackerTickInterval

**Resolved** · Traced

## 28.06

- [x] **Test psycasts, implants, anima trees and linking**

The focus band limits allowed psycast level, and psychic entropy is checked separately. A linked pawn must meet meditation and focus constraints even when its implant or gained level grants access to an ability.

At exactly 25% focus the band permits up to ability level four, while any focus below it caps at level two. Exactly 50% permits level six. For the heat precheck, equality with maximum entropy does not overflow because it uses a strict greater-than comparison. Using a neuroformer invokes UseItem, installs PsychicAmplifier in Brain or upgrades its existing level by one, then destroys the item. The component rejects a non-colonist or extra-home-faction pawn by default, absence of the body-part record and an implant already at its limit. Anima linking instead consumes required grass minus the quality-dependent number preserved and adds one level. Psycast UI checks sensitivity, psylink level, queued focus cost, focus band and queued heat. Activation separately attempts to add entropy before subtracting the actual focus cost. A psychic effect on an immune target uses a separate effect gate. The anima linking stage starts at one participant and adds present spectators. Six effective participants yield 2 progress per tick. A quality of 0.8 preserves five grass when the outcome applies. The tree component removes required grass minus preserved grass, farthest first, then adds one psylink level. This acquisition does not use the entropy and focus gates for casting.

**Sources**  
Pawn_PsychicEntropyTracker.MaxAbilityLevel / WouldOverflowEntropy, MeditationUtility, Royalty/Defs/AbilityDefs  
Pawn_PsychicEntropyTracker.PsyfocusBand, Pawn_PsychicEntropyTracker.MaxAbilityLevel, Pawn_PsychicEntropyTracker.WouldOverflowEntropy, Core/Defs/HediffDefs/Hediffs_Psycasts.xml / CompUseEffect_InstallImplant.CanBeUsedBy / DoEffect / CompPsylinkable.FinishLinkingRitual / Psycast.GizmoDisabled / Activate / CanApplyPsycastTo, RitualStage_AnimaTreeLinking.ProgressPerTick / RitualOutcomeEffectWorker_AnimaTreeLinking.Apply / Pawn_PsychicEntropyTracker.WouldOverflowEntropy

**Resolved** · Traced

## 28.07

- [x] **Trace empire hostility, deserter and hospitality outcomes**

The introductory deserter script contains an explicit goodwill change and a special site. Hospitality guest outcomes are separate quest parts and can carry their own signal-driven faction consequences.

The deserter script queues an Empire raid subscript after a sampled 1,800–2,400 ticks and disables its stash timeout when the map is generated. Hospitality guest consequences operate under separate signals. The deserter's acceptance uses ensureHostile with −100 Empire goodwill, followed by a later raid. Generic hospitality instead checks for the asker's faction and rolls a 50% chance to attach a goodwill-for-average-mood branch. That branch waits for SentSatisfied and resolves a separate success or failure signal using the lodger group. These are independent of already traced guest arrest, abandonment and shuttle outcomes. Intro_Deserter joins an Empire trooper, requests -100 goodwill with the ensure-hostile path, and schedules an Empire raid after about 1,800–2,400 ticks. The ensure-hostile worker takes the more negative of the configured -100 and the faction's change needed to reach hostility. Its stash timeout is disabled on map generation, expiry fails, and entered-site map removal succeeds. Intro_Wimp instead grants eight Imperial favor to the accepter on satisfied shuttle departure. The shared hospitality worker for joiners, guarded prisoners and animals invalidates unaccepted offers on asker hostility and fails ongoing ones. It grants the chosen reward on satisfied pickup. Unsatisfied pickup, destroyed craft, illegal recruitment, enslavement, harmful surgery and xenogerm absorption have explicit failure branches, most with a -5 goodwill change. Eligible nonparalyzed joiners can roll a separate mood bonus. The worker samples the last 120,000 ticks and rounds a curve with 1 goodwill at 50% mood and 20 at 100%. Refugees use a separate interactions worker with departure/assault paths and can surface delayed item rewards or a betrayal subquest with a separate +10 goodwill reward. Accepting the deserter applies −100 Empire goodwill with ensureHostile enabled before the joiner's arrival. The scheduled raid is a later effect. Hospitality quests instead supply conduct-related failure signals, so accepting a guest does not use the deserter's immediate hostile faction branch.

**Sources**  
Script_Intro_Deserter.xml, Script_Hospitality_Root_Joiners.xml, Script_Hospitality_Utility.xml  
Script_Intro_Deserter.xml, Script_Hospitality_Root_Joiners.xml, Script_Hospitality_Utility.xml, Script_Intro_Deserter.xml / Script_Hospitality_Utility.xml (Util_MaybeApplyGoodwillForMood) / Script_EndGame_RoyalAscent.xml, Script_Intro_Deserter.xml, QuestPart_FactionGoodwillChange.Notify_QuestSignalReceived, Script_Intro_Wimp.xml, Script_Hospitality_Worker.xml, Script_Hospitality_Root_Animals.xml, Script_Hospitality_Root_Prisoners.xml, Script_Hospitality_Root_Joiners.xml, Script_Hospitality_Utility.xml, QuestPart_FactionGoodwillForMoodChange, QuestNode_Root_Hospitality_Refugee.RunInt, QuestNode_Root_RefugeeDelayedReward.RunInt, QuestNode_Root_RefugeeBetrayal.RunInt, Script_Intro_Deserter.xml / Script_Hospitality_Root_Joiners.xml / Script_Hospitality_Utility.xml

**Resolved** · Traced

## 28.08

- [x] **Run royal ascent through shuttle arrival, departure and failure**

Royal ascent checks a Count or higher and guest bedroom conditions. The Stellarch's stay lasts 720,000 ticks before shuttle timing. Death, Empire hostility and map loss supply failure routes.

Royal ascent requires guest survival and valid shuttle departure as separate conditions. The scripted 720,000-tick stay can complete without victory if the guest dies or map/faction conditions fail before departure. The 720,000-tick wait is followed by an arrival signal and a 180,000-tick shuttle leave delay. SentSatisfied ends the quest successfully, but credits use SentWithExtraColonists. SentUnsatisfied, shuttle destruction, loss of the asker or removal of the map can end the quest in failure. Thus satisfying pickup and taking a colonist to the ending are distinct success-related signals.

**Sources**  
Script_EndGame_RoyalAscent.xml, QuestNode_RequirementsToAcceptColonistWithTitle, QuestNode_ShuttleDelay, QuestNode_ShuttleDelay.RunInt  
Script_EndGame_RoyalAscent.xml, QuestNode_ShuttleDelay.RunInt, Script_EndGame_RoyalAscent.xml / QuestNode_ShuttleDelay.RunInt

**Resolved** · Traced

