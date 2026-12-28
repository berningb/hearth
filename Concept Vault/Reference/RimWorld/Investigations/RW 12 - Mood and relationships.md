# Mood and relationships

<!-- chains start -->
**Follow the simulation**

- [[RW 56 - Care and relationships#56.04|56.04 · What makes an accepted proposal become a completed marriage, and when can the ceremony be called off?]]
- [[RW 56 - Care and relationships#56.07|56.07 · What shuts down both halves of a social fight when one pawn can no longer continue?]]
- [[RW 56 - Care and relationships#56.08|56.08 · How does a Run Wild break change the pawn's actual pawn kind and recruitment path?]]
- [[RW 74 - Social and ritual decisions#74.05|74.05 · When does a Social-card romance order consume the cooldown and change the relationship?]]
- [[RW 86 - Pawn creation and development#86.06|86.06 · Whose bedroom triggers the Jealous trait's mood penalty?]]
- [[RW 86 - Pawn creation and development#86.07|86.07 · Does the Joyous Presence mood boost need conversation, proximity or an awake source?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 44 - Needs and life events#44.07|44.07 · What makes a pawn a witness to a death, and how is that different from hearing that a colonist died?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - social|Related chapter]] · 8 of 9 resolved

## 12.01

- [x] **Reconstruct opinion from traits, beauty, kinship and memories**

Opinion sums relation offsets and thought offsets, then applies hediff multipliers and caps at ±100. Hostility suppresses a positive result. Beauty and other social factors can enter through situational thoughts.

The query is directional. For example, pawn A's injury multiplier and memories are applied when calculating A's opinion of B, whereas B's corresponding effects feed B's separate result. Inspect both viewpoints. For a declaration set totaling +75 relation opinion and +18 social thoughts, two hediff factors of 0.8 and 0.5 yield round(93 × 0.4) = 37 before clamp. Positive value becomes zero for hostile pairs. Self, dead observer and nonhumanlike target return zero immediately.

**Sources**  
Pawn_RelationsTracker.OpinionOf · ThoughtHandler.TotalOpinionOffset  
Pawn_RelationsTracker.OpinionOf, Pawn_RelationsTracker.OpinionExplanation, Pawn_RelationsTracker.OpinionOf, ThoughtHandler.TotalOpinionOffset

**Resolved** · Traced

## 12.02

- [x] **Trace proximity, encounter frequency and pair selection**

An interaction can pass partner eligibility but have zero random selection weight. Six ordered pairs were considered in the prior probe, and only two had positive romance weight.

The ordinary/quiet/super-active random interaction mean intervals are 6,600, 22,000 and 550 ticks. The tracker checks attempt eligibility and then selection weights, so these constants cannot directly predict one pair's conversation frequency. Ordinary random selection shuffles spawned same-faction pawns and tries the first eligible recipient with a drawable interaction. The target normally needs to be within 6 cells and pass line of sight. A carried target bypasses the position/spawn checks, with initiator and recipient permissions still required.

**Sources**  
Pawn_InteractionsTracker.TryInteractRandomly / CanInteractNowWith · InteractionWorker_RomanceAttempt.RandomSelectionWeight  
Pawn_InteractionsTracker.InteractionsTrackerTickInterval, Pawn_InteractionsTracker.TryInteractRandomly, Pawn_InteractionsTracker.TryInteractRandomly and CanInteractNowWith, SocialInteractionUtility.IsGoodPositionForInteraction

> [!note]- Earlier observation
> All six ordered pairs passed romance interaction eligibility. Two had positive random weight.

**Resolved** · Traced

## 12.03

- [x] **Test courtship, rejection, partnership, marriage and breakup**

Romance attempt selection and acceptance have separate calculations. A successful attempt can replace relation state. Proposals and breakups use separate interaction workers.

If the initiator is in the TryRomance job, the interaction places a 900,000-tick cooldown on the initiator before the success roll. On success the worker removes an ExLover link to the partner and adds Lover, with separate cleanup for incompatible prior relationships. With no psychic bond exception, a hypothetical recipient opinion of 52.5 gives an opinion factor of 0.5. A 0.8 secondary attraction factor and 1 partner factor yield 0.24 ordinary success, or 0.40 on Biotech TryRomance. Opinion at or below 5 zeros the ordinary factor. A compatible psychic bond goes straight to success unless a pawn is a quest helper. At recipient opinion +20, proposal acceptance is 0.45 if both ideology events permit and the recipient is eligible. Acceptance replaces Lover with Fiance. A rejected proposal has a separate 0.4 chance of removing Lover and making ExLover. Ordinary breakup weight is 0.02 times reversed opinion interpolation, with a 0.4 spouse multiplier and 0.1 targeted PsychicLove multiplier. Breakup converts Spouse to ExSpouse or Lover/Fiance to ExLover.

**Sources**  
InteractionWorker_RomanceAttempt.Interacted · InteractionWorker_MarriageProposal · InteractionWorker_Breakup  
InteractionWorker_RomanceAttempt.Interacted, InteractionWorker_RomanceAttempt.SuccessChance, InteractionWorker_RomanceAttempt.SuccessChance and OpinionFactor, InteractionWorker_MarriageProposal.AcceptanceChance and Interacted, InteractionWorker_Breakup.RandomSelectionWeight and Interacted

**Resolved** · Traced

## 12.04

- [x] **Follow family generation, adoption if present and bereavement**

Generation can consider existing links through relation workers. The child worker has separate chance and relation creation paths. A death notification can clear spouse thoughts and update relations.

Child generation computes relation chance and creates links in separate worker calls. Generation can change the request while adding relationships, so generating a linked child and querying kinship on an existing pair are different paths. The generated parent worker sets father or mother and can generate a relationship to the known other parent. It offers a spouse link on an 85% roll if that parent has no love partner and is outside the Gay-trait branch, with ex-partner links as the alternatives. Death dirties potentially related pawns' social thoughts, removes marriage-related memories and applies relation cleanup. Biotech declares ParentBirth separately from Core's Parent and Child. No adoption relation appeared in those installed relation definitions. Core parent generation writes father or mother links and can assign the known other parent as spouse or ex-partner. Biotech also implements adoption through Designator_Adopt. It accepts an eligible nonplayer nonshambler pawn, with life-stage and faction checks, changes faction to the player, assigns a usable current bed and offers a baby naming letter where relevant. The designation does not write Parent or ParentBirth relations. A death separately invalidates surviving relatives' situational thoughts and runs relation cleanup. The child relation worker can assign a father or mother and then create a relationship to the known other parent. If that parent does not have the Gay trait or another love partner, an 85% roll can add Spouse. Other paths create ex-partners. On death the relation tracker dirties the surviving relatives' situational thoughts, clears spouse marriage memories and runs death relation cleanup. Biotech's ParentBirth is a distinct relation from the Core Parent and Child entries.

**Sources**  
PawnRelationWorker_Child.GenerationChance / CreateRelation · Pawn_RelationsTracker.Notify_PawnKilled  
PawnRelationWorker_Child.GenerationChance, PawnRelationWorker_Child.CreateRelation, PawnGenerator.GeneratePawn, PawnRelationWorker_Child.CreateRelation, Pawn_RelationsTracker.Notify_PawnKilled, PawnRelations_FamilyByBlood.xml, PawnRelations_FamiltyByBlood.xml, PawnRelationWorker_Child.CreateRelation, Designator_Adopt.CanDesignateThing and DesignateThing, Pawn.AdoptableBy, Pawn_RelationsTracker.Notify_PawnKilled, PawnRelationWorker_Child.CreateRelation, Pawn_RelationsTracker.Notify_PawnKilled, PawnRelations_FamilyByBlood.xml, PawnRelations_FamiltyByBlood.xml

**Resolved** · Traced

## 12.05

- [x] **Trace jealousy, affairs and social fights**

Social fight probability is separately defined per interaction. Opinion and partner eligibility feed romance. Removing or replacing a partner can produce memories and change subsequent interactions.

The recipient's tracker performs the social-fight roll after an interaction. Romance updates can change partner links, but the fight probability is calculated by the receiving interaction path with its own factors. An ordinary insult has 0.04 base fight chance. At recipient opinion −50 the opinion multiplier is 2.5, giving 0.10 before other factors. At +50 it is 0.8, giving 0.032. Either movement or manipulation at or below 0.3 makes the capacity multiplier zero. Traits and hediff stages modify the result separately. On successful romance, the worker drops least-liked existing lovers or fiances only while a further love relationship is disallowed. Living former partners who have mood can gain CheatedOnMe, a 120-day −70 opinion memory limited to one per partner and paired with a 25-day mood thought. Affair is separate: a spouse detects a living lover or fiance when the other spouse's current number of relationships violates willingness. An insult's social fight uses the receiving pawn's distinct capacity, opinion, health and trait calculation. The insult interaction declares 0.04 base fight chance. At −50 opinion the opinion multiplier is 2.5, giving 0.10 before capacities, conditions and traits. If the recipient's current lover is at opinion +100, the ordinary proposal for a new romance receives partner factor zero when the ideology event disallows the additional relationship. A permitted additional relationship leaves that particular partner penalty inactive.

**Sources**  
InteractionDef.socialFightBaseChance · Pawn_InteractionsTracker.TryInteractWith · InteractionWorker_RomanceAttempt.Interacted  
Pawn_InteractionsTracker.CheckSocialFightStart, Pawn_InteractionsTracker.SocialFightChance, InteractionWorker_RomanceAttempt.Interacted, Interactions_Social.xml, Pawn_InteractionsTracker.SocialFightChance, InteractionWorker_RomanceAttempt.BreakLoverAndFianceRelations and TryAddCheaterThought, Thoughts_Memory_Social.xml, ThoughtWorker_Affair.CurrentSocialStateInternal, Pawn_InteractionsTracker.SocialFightChance, Interactions_Social.xml, Pawn_InteractionsTracker.SocialFightChance, InteractionWorker_RomanceAttempt.PartnerFactor

**Resolved** · Traced

## 12.06

- [x] **Measure memory stacking, decay and thought refresh**

The memory handler inserts or groups compatible memories and removes expired ones. Dirty situational thoughts refresh through a separate handler, so an opinion modifier can change without expiring a memory.

After a merge or gain, the handler applies a per-partner stack limit and then a per-definition limit. It removes old memories to satisfy each limit. Renewing a matching memory can reset its age without introducing another entry. Age advances by 150 per thought interval. A memory with duration 600 expires on the fifth such advancement because discard requires age greater than duration. Permanent memories bypass expiry. Situational invalidation clears both caches, and social cache entries expire at 300 ticks since last query or qualify for state recalculation after 100 ticks.

**Sources**  
MemoryThoughtHandler.TryGainMemory / RemoveExpiredMemories · SituationalThoughtHandler.Notify_SituationalThoughtsDirty  
MemoryThoughtHandler.TryGainMemory, MemoryThoughtHandler.OldestMemoryInGroup, MemoryThoughtHandler.OldestMemoryOfDef, Thought_Memory.ThoughtInterval, Thought_Memory.ShouldDiscard, SituationalThoughtHandler.Notify_SituationalThoughtsDirty, SituationalThoughtHandler.CachedSocialThoughts

**Resolved** · Traced

## 12.07

- [x] **Trigger minor, major and extreme breaks**

The major mood line is four-sevenths of the minor line and extreme is one-seventh. Eligible counters accrue in 150-tick steps and the roll follows more than 2,000 qualifying ticks.

If the minor threshold is 0.35, the major line is 0.20 and extreme 0.05. Being below one of those thresholds advances the corresponding counter and does not immediately run a mental-state change. Below-threshold mood counters advance in 150-tick steps. The roll requires more than 2,000 qualifying ticks, so the first poll that can pass after a zero counter is 2,100 ticks. Mean intervals at eligible extreme, major and minor gates are 0.5, 0.8 and 4 days respectively, with extreme checked first. Definition CommonalityFor then weights the allowed break list.

**Sources**  
MentalBreaker.TestMoodMentalBreak / MentalBreakerTickInterval  
MentalBreaker.BreakThresholdExtreme, MentalBreaker.BreakThresholdMajor, MentalBreaker.MentalBreakerTickInterval, MentalBreaker.MentalBreakerTickInterval, MentalBreaker.TestMoodMentalBreak, MentalBreaker.TryDoRandomMoodCausedMentalBreak

**Resolved** · Traced

## 12.08

- [x] **Trace recovery, catharsis, inspirations and interactions with needs**

The normal mood-break roll has a recovery lockout. Break recovery and inspiration use separate handlers, so a recovery thought, resumed work and inspiration should be tracked independently.

Inspiration has an independent 100-tick polling gate. Mood below 0.5 fails the normal start check, while its mean interval interpolates from 210 days at 0.5 mood to 10 at full mood, before other eligibility. A normal mood-caused state gives its configured recovery thought when the pawn survives and can hold mood. Berserk configures Catharsis at +40 mood for three days with a stack limit of five. The breaker restarts its 15,000-tick lockout, while inspiration uses a separate 100-tick check and requires mood at least 0.5. Sleep recovery also depends on the mental-state definition.

**Sources**  
MentalBreaker.MentalBreakerTickInterval · MentalStateHandler · InspirationHandler  
InspirationHandler.InspirationHandlerTickInterval, InspirationHandler.StartInspirationMTBDays, MentalState.RecoverFromState, MentalBreaker.Notify_RecoveredFromMentalState, MentalStates_Mood.xml, Thoughts_Memory_Misc.xml, InspirationHandler.InspirationHandlerTickInterval

**Resolved** · Traced

## 12.09

- [ ] **Compare social networks over several seasons**

The running game stores pairwise relations plus memory and situational opinion effects. A season introduces changes from new memories, expiry, new links, death and off-map events.

Long-run relationship state consists of direct links plus transient thought modifiers. A snapshot of opinion can change solely from memory expiry while the direct-link graph remains identical. Snapshots can be separated into direct relationship links, social memories with remaining duration, and situational thoughts recalculated from current state. A death can dirty the last group for living relatives before new opinions are next requested. Therefore opinion trends cannot be recovered by comparing relationship links alone.

**Sources**  
Pawn_RelationsTracker.OpinionOf / Notify_PawnKilled / Notify_PawnSold · MemoryThoughtHandler.RemoveExpiredMemories  
Pawn_RelationsTracker.ExposeData, Pawn_RelationsTracker.OpinionOf, MemoryThoughtHandler.MemoryThoughtInterval, Pawn_RelationsTracker.ExposeData and Notify_PawnKilled, ThoughtHandler.TotalOpinionOffset, Thought_Memory.DurationTicks

**Still open**  
Seasonal trends require full-state trajectories and were not measured.

