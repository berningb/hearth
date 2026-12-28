# Travel and world events

[[RimWorld beyond the checklist]] · [[RimWorld field guide]]

## 46.01

- [x] **How do peace talks score their outcome, and what happens if the caravan has no diplomat?**

With no eligible diplomat the game shows a message without a draw. Otherwise a negotiation-dependent factor multiplies disaster and backfire and divides success and triumph, with flounder fixed. At factor 4 the five weights are 0.20, 0.40, 0.20, 0.1375 and 0.025 before normalization. The diplomat gets 6,000 Social XP, then the site signals Resolved and is destroyed.

**What the earlier entry left out**  The traveling negotiation and its weighted outcomes were missing from goodwill analysis.

Related investigation · [[RW 24 - Trade and factions#24.06|24.06 · Follow gifts, goodwill thresholds, hostility and natural drift]]

**Code and definitions**  PeaceTalks.Notify_CaravanArrived, PeaceTalks.GetBadOutcomeWeightFactor, BestCaravanPawnUtility.FindBestDiplomat

Search local code index · [PeaceTalks](../Web/index.html#lookup=PeaceTalks) · [BestCaravanPawnUtility](../Web/index.html#lookup=BestCaravanPawnUtility)

## 46.02

- [x] **Which goods can fulfill a settlement's posted trade request?**

An active request requires the exact def and full count. Goods must be fresh, apparel cannot be corpse-tainted, and when quality applies it must be at least Normal. Fulfillment removes and destroys the goods, attempts 12 goodwill, emits its quest signal and disables the request.

**What the earlier entry left out**  Ordinary tradeability misses the request filter and fulfillment settlement.

Related investigation · [[RW 24 - Trade and factions#24.03|24.03 · Compare worn, bonded, forbidden and damaged goods]]

**Code and definitions**  TradeRequestComp.FulfillRequestCommand, TradeRequestComp.PlayerCanGive, TradeRequestComp.Fulfill, Script_TradeRequest.xml

Search local code index · [TradeRequestComp](../Web/index.html#lookup=TradeRequestComp)

## 46.03

- [x] **How does a detected caravan site schedule follow-up raids?**

While the site map exists the component counts down to a raid attempt using local threat points × 1.5. It schedules the next attempt using its delay range, default 18–24 hours, before testing execution. A failed attempt still schedules the next but does not increment raids sent. Losing the map clears countdowns.

**What the earlier entry left out**  The detection timer is site-owned, separate from ordinary storyteller scheduling.

Related investigation · [[RW 25 - Storyteller and difficulty#25.03|25.03 · Check cooldowns, forced incidents and category conflicts]]

**Code and definitions**  TimedDetectionRaids.StartDetectionCountdown, TimedDetectionRaids.CompTickInterval, TimedDetectionRaids.ResetCountdown

Search local code index · [TimedDetectionRaids](../Web/index.html#lookup=TimedDetectionRaids)

## 46.04

- [x] **What does a temporary site's forced-reform timer do if no colonist can reform the caravan?**

A sendable colonist opens a reform dialog that destroys the site on completion. Otherwise it gathers player-faction and player-hosted pawns and creates a caravan only if an eligible owner exists. The site is destroyed either way on this branch.

**What the earlier entry left out**  Voluntary exit did not cover the forced-reform UI and ownerless case.

Related investigation · [[RW 23 - Caravans and travel#23.07|23.07 · Follow combat survivors, map exit and abandoned supplies]]

**Code and definitions**  TimedForcedExit.CompTickInterval, TimedForcedExit.ForceReform, Dialog_FormCaravan.AllSendablePawns, CaravanExitMapUtility.ExitMapAndCreateCaravan

Search local code index · [TimedForcedExit](../Web/index.html#lookup=TimedForcedExit) · [Dialog_FormCaravan](../Web/index.html#lookup=Dialog_FormCaravan) · [CaravanExitMapUtility](../Web/index.html#lookup=CaravanExitMapUtility)

## 46.05

- [x] **Can a moving caravan carry a sick but walking pawn without dedicating a pack animal?**

A moving spawned caravan spends one eligible humanlike carrier on each opted-in member who would benefit from bed rest, in member order. Downed, mentally breaking or manipulation-incapable members cannot carry anyone. A stationary caravan clears the carried list.

**What the earlier entry left out**  The rest analysis lacked the allocation rule for sick carried travelers.

Related investigation · [[RW 23 - Caravans and travel#23.04|23.04 · Measure food choice, forage, rest, sickness and starvation]]

**Code and definitions**  Caravan_CarryTracker.RecalculateCarriedPawns, Caravan_CarryTracker.CalculatePawnsWhoCanCarry, Caravan_CarryTracker.WantsToBeCarried, CaravanCarryUtility.WouldBenefitFromBeingCarried

Search local code index · [Caravan_CarryTracker](../Web/index.html#lookup=Caravan_CarryTracker) · [CaravanCarryUtility](../Web/index.html#lookup=CaravanCarryUtility)

## 46.06

- [x] **Why can faction goodwill refuse changes during a quest or settlement attack?**

An ongoing quest's enabled matching pair lock rejects goodwill change in both directions. A separate check rejects positive goodwill during a player attack on any settlement of the counterpart. That attack check does not itself reject negative changes. Defeat and permanent-enemy rules have independent gates.

**What the earlier entry left out**  Thresholds did not cover temporary pair locks or the attack-specific gate.

Related investigation · [[RW 24 - Trade and factions#24.06|24.06 · Follow gifts, goodwill thresholds, hostility and natural drift]]

**Code and definitions**  Faction.CanChangeGoodwillFor, QuestUtility.IsGoodwillLockedByQuest, QuestPart_FactionGoodwillLocked.AppliesTo

Search local code index · [Faction](../Web/index.html#lookup=Faction) · [QuestUtility](../Web/index.html#lookup=QuestUtility) · [QuestPart_FactionGoodwillLocked](../Web/index.html#lookup=QuestPart_FactionGoodwillLocked)

## 46.07

- [x] **What happens to birth or death while colonists are lent to a faction?**

The loan records free colonists loaded into the shuttle. A live newborn of a tracked pawn takes the birther's faction and joins the return manifest. A tracked death removes the pawn and can return their corpse separately. The Empire returns living passengers by shuttle and other lenders use a drop pod. Delivery needs a valid return or fallback map.

**What the earlier entry left out**  The loan-specific off-map return manifest was missing.

Related investigation · [[RW 26 - Quest lifecycle#26.04|26.04 · Compare rewards, scaling, letters and faction consequences]]

**Code and definitions**  QuestPart_LendColonistsToFaction.Enable, QuestPart_LendColonistsToFaction.Notify_PawnBorn, QuestPart_LendColonistsToFaction.Notify_PawnKilled, QuestPart_LendColonistsToFaction.Complete, Script_PawnLend.xml

Search local code index · [QuestPart_LendColonistsToFaction](../Web/index.html#lookup=QuestPart_LendColonistsToFaction)

## 46.08

- [x] **How do eligible quests keep following a faction leader after a replacement?**

A successful replacement emits NoLongerFactionLeader using the old leader's tags with both old and new pawns. A listening part calls each part's replacement hook and copies the old tags to the new leader, skipping the rewrite if either pawn argument is absent.

**What the earlier entry left out**  Existing failure branches did not cover successor reference migration.

Related investigation · [[RW 26 - Quest lifecycle#26.06|26.06 · Remove required pawns, items, sites and maps]]

**Code and definitions**  Faction.Notify_LeaderDied, Faction.Notify_LeaderLost, Faction.TryGenerateNewLeader, QuestPart_ReplaceLostLeaderReferences.Notify_QuestSignalReceived, QuestPart.ReplacePawnReferences

Search local code index · [Faction](../Web/index.html#lookup=Faction) · [QuestPart_ReplaceLostLeaderReferences](../Web/index.html#lookup=QuestPart_ReplaceLostLeaderReferences) · [QuestPart](../Web/index.html#lookup=QuestPart)

## 46.09

- [x] **Does opportunistic refugee betrayal become more likely when the colony is incapacitated?**

An eligible free colonist from the tracked list supplies the map. The game divides downed colonists by total colonists minus one and maps that from 120 to 15 mean days. One or fewer counted colonists uses 15 days. No eligible betrayer yields a negative interval and skips the random check, otherwise checked every ten ticks.

**What the earlier entry left out**  Script outcomes did not explain the vulnerability-dependent timer.

Related investigation · [[RW 26 - Quest lifecycle#26.05|26.05 · Exercise success, partial success and failure where defined]]

**Code and definitions**  QuestPart_BetrayMTB.MTBDays, QuestPart_BetrayMTB.CanBetray, QuestPart_MTB.QuestPartTick

Search local code index · [QuestPart_BetrayMTB](../Web/index.html#lookup=QuestPart_BetrayMTB) · [QuestPart_MTB](../Web/index.html#lookup=QuestPart_MTB)

