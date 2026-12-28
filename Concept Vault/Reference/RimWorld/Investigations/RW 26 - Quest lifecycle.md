# Quest lifecycle

<!-- chains start -->
**Follow the simulation**

- [[RW 57 - Production and exchange#57.08|57.08 · Where does a quest's item reward go if its original delivery map was lost?]]
- [[RW 57 - Production and exchange#57.09|57.09 · Can a quest reward overload a caravan even if every member is already carrying a full load?]]
- [[RW 59 - World events and travel#59.03|59.03 · When can a destroyed quest map redirect a scheduled reward or arriving pawn?]]
- [[RW 59 - World events and travel#59.05|59.05 · How does a prisoner-rescue site turn a named prisoner into a recruited colonist?]]
- [[RW 70 - Expansion devices and rescue#70.05|70.05 · How does the Royalty shuttle-crash rescue schedule pursuers and the replacement shuttle?]]
- [[RW 70 - Expansion devices and rescue#70.06|70.06 · Can a Royalty shuttle-crash rescue pay out if some passengers miss departure?]]
- [[RW 75 - Shuttles and quest objects#75.06|75.06 · Can a launch report both extra colonists and satisfied requirements?]]
- [[RW 75 - Shuttles and quest objects#75.07|75.07 · How can a pawn finish a terminal objective before its work step ends?]]
- [[RW 75 - Shuttles and quest objects#75.08|75.08 · What survives an interrupted ancient-door interaction?]]
- [[RW 77 - Bills and design tools#77.07|77.07 · When does a completed monument count as destroyed even if its planned parts still stand?]]
- [[RW 85 - Signals and event dispatch#85.02|85.02 · How does a settlement trade request turn its slate values and caravan delivery into a quest reward?]]
- [[RW 89 - Incidents and quest workers#89.02|89.02 · Why can a work site belong to a faction absent from ordinary diplomacy?]]
- [[RW 89 - Incidents and quest workers#89.04|89.04 · Why do beggars ask for resources the colony can plausibly provide?]]
- [[RW 89 - Incidents and quest workers#89.05|89.05 · When do delivered gifts count for the beggars' request?]]
- [[RW 89 - Incidents and quest workers#89.06|89.06 · Can the sanguophage meeting use a bedroom or a prison cell?]]
- [[RW 89 - Incidents and quest workers#89.07|89.07 · Why does allowed xenogerm reimplantation complete a sanguophage hosting quest while absorption can betray it?]]
- [[RW 89 - Incidents and quest workers#89.08|89.08 · Does opening the loot complete an Ancient Complex loot quest?]]
- [[RW 89 - Incidents and quest workers#89.09|89.09 · Can an Ancient Complex terminal be destroyed after its data has been collected?]]
- [[RW 89 - Incidents and quest workers#89.10|89.10 · Why can completing every terminal still leave a shuttle Ancient Complex mission unfinished?]]
- [[RW 93 - Designations and item indexing#93.05|93.05 · Can a reward summary group stacks that the inventory could not actually merge?]]
- [[RW 94 - Quest selection and fallback#94.01|94.01 · When does a C# quest reuse a world pawn or generate a new one even when an eligible pawn exists?]]
- [[RW 94 - Quest selection and fallback#94.02|94.02 · How does the XML quest chooser fall back among a faction leader, a royal asker and no asker?]]
- [[RW 94 - Quest selection and fallback#94.03|94.03 · Why can a quest show fewer reward choices than requested or repeat an item across packages?]]
- [[RW 94 - Quest selection and fallback#94.04|94.04 · How can a quest keep reward parts shared between options and ask for the favor recipient after completion?]]
- [[RW 94 - Quest selection and fallback#94.09|94.09 · How does a quest letter choose its jump target or replace its recipient list at delivery?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 46 - Travel and world events#46.07|46.07 · What happens to birth or death while colonists are lent to a faction?]]
- [[RW new 46 - Travel and world events#46.08|46.08 · How do eligible quests keep following a faction leader after a replacement?]]
- [[RW new 46 - Travel and world events#46.09|46.09 · Does opportunistic refugee betrayal become more likely when the colony is incapacitated?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - quests|Related chapter]] · 8 of 8 resolved

## 26.01

- [x] **Trace random roots, special roots and supporting scripts**

The natural chooser selects random roots that can run and satisfy weighting constraints. Special roots require their own initiator. Supporting scripts supply reusable steps without being independent natural draws. The startup probe classified 35 random roots, 61 special roots and 55 supporting scripts.

**Sources**  
NaturalRandomQuestChooser.ChooseNaturalRandomQuest, QuestScriptDef.CanRun, scripts.html

**Resolved** · Traced

## 26.02

- [x] **Follow slate inputs, references, signals and delayed parts**

Slate values pass inputs between nodes during generation. After generation, non-global signals must match Quest{id}. and a part's listening mode can restrict which quest states receive them.

Quest generation initializes a slate from caller inputs before running the root. For quest 17, non-global Quest17.Open passes namespace routing while Quest18.Open is dropped before parts run. A global signal bypasses namespace routing, but each part still checks quest state. An enabled delay finishes at enable tick plus duration when its optional home-map gate passes.

**Sources**  
QuestGen.Generate, Quest.Notify_SignalReceived, QuestPart.SignalListenMode  
QuestGen.Generate, Quest.Notify_SignalReceived, QuestPart_Delay.QuestPartTick

**Resolved** · Traced

## 26.03

- [x] **Test acceptance, refusal, expiration and automatic start**

Accept invokes quest-part preparation, stores accepter and tick, and sends initiation. A part that needs a choice can block auto-accept. Offer expiry has an end state, while the dismissed field is separate.

Acceptance initiates parts and records the accepting pawn and tick. A choice can prevent auto-accept, while dismissing an offer is tracked separately from changing its end state. A dismissal cannot be inferred from the expiry state alone. Acceptance runs each part's pre-accept hook, records the tick and accepter, clears dismissal and sends the initiate signal. Expiration before acceptance becomes historical and cleans the parts without the ordinary outcome letter. The quest-list dismissal control toggles visibility, while changing royal heir or another script may define a separate outcome. Autoaccept sets an acceptance tick during generation and sends initiation after registration, unless a part blocks it. Two reward choices block autoaccept. EndGame_ShipEscape declares autoaccept. Manual acceptance applies PreQuestAccept to parts, sets acceptance tick and pawn, clears dismissal and initiates. An initially accepted quest starts after Add registers its signal receiver and calls post-add handlers. Root autoAccept can be vetoed by any generated part. Dismissal is serialized separately, and an unaccepted offer with zero expiry enters EndedOfferExpired ahead of other state checks.

**Sources**  
Quest.Accept / End, QuestPart_Choice.PreventsAutoAccept  
Quest.Accept, Quest.End, QuestPart_Choice.PreventsAutoAccept, Quest.Accept, Quest.State, QuestGen.Generate, QuestManager.Add, MainTabWindow_Quests.DoDismissButton, QuestPart_Choice.PreventsAutoAccept, Script_EndGame_ShipEscape.xml, Quest.Accept, Quest.State, Quest.ExposeData, QuestGen.Generate, QuestManager.Add

**Resolved** · Traced

## 26.04

- [x] **Compare rewards, scaling, letters and faction consequences**

A choice stores alternative part groups and discards unused ones when chosen. End outcome selects letter tone and sound. Actual rewards and faction changes require the script's particular parts.

The item stash can use a specified single item or list. Otherwise its generator uses 70–130% of QuestTuning.PointsToRewardMarketValueCurve evaluated at budget points. The site part owns the actual generated things and the quest marks its displayed reward used at map generation without creating a second reward payload. Choice selection cleans parts unique to rejected branches and preserves parts shared by the selected one. The item reward generator gives ordinary item selection a market-value target range of 0.7–1.3 times the allotted budget. It publishes the realized total market value to its quest slate for the generated reward parts. Choosing one option removes and cleans parts exclusive to alternatives, while keeping shared parts. Goodwill outcomes are handled by a different signal-driven part that invokes faction goodwill and can emit hostility feedback. Quest availability letters derive from the root's overrides, autoaccepted state and quest name. Stash reward generation uses a specific item or list when provided. Otherwise it draws standard items in 70–130% of the reward-curve value for points. It stores the items in the site part and marks the advertised reward used on map generation. Royal ascent marks its reward choice used when the pickup shuttle is sent, but separately distinguishes sent satisfied and unsatisfied for quest outcomes and letters.

**Sources**  
QuestPart_Choice.Choose, Quest.End, Script_EndGame_RoyalAscent.xml  
SitePartWorker_ItemStash.Notify_GeneratedByQuestGen, Script_ItemStash.xml, QuestPart_Choice.Choose, Reward_Items.InitFromValue, Reward_Items.GenerateQuestParts, QuestPart_Choice.Choose, QuestPart_FactionGoodwillChange.Notify_QuestSignalReceived, QuestUtility.SendLetterQuestAvailable, SitePartWorker_ItemStash.Notify_GeneratedByQuestGen, Script_ItemStash.xml, Script_EndGame_RoyalAscent.xml, Quest.End

**Resolved** · Traced

## 26.05

- [x] **Exercise success, partial success and failure where defined**

Quest End can classify success, failure or unknown outcome. A script can branch among those outcomes independently of whether the player keeps an item in one route.

QuestPart_QuestEnd uses its fixed outcome first, otherwise an OUTCOME signal argument, otherwise Unknown. The stash expires with an explicit Fail endpoint. Its NoWorldObject branch omits an outcome, so disappearing after a visit can conclude with Unknown without checking that the player recovered any loot. The UI treats Unknown separately from Success and Fail. Quest terminal outcomes are Success, Fail, Unknown and InvalidPreAcceptance. There is no generic partial-success enum. MergeOutcomes emits Fail as soon as any child fails. Otherwise it waits for all children and emits Success if one succeeded or Unknown if none did. ChangeRoyalHeir uses Unknown for title holder or heir death before monument completion, while lost map and expired construction resolve differently. Royal ascent uses distinct shuttle signals for sent satisfied and sent unsatisfied. In general QuestPart_QuestEnd chooses a fixed outcome, then the signal's OUTCOME argument, then Unknown. Ordinary stash removal after entry is Unknown and the unopened timeout is Fail. Royal ascent handling therefore cannot be inferred from the stash or from the fact of departure alone.

**Sources**  
Quest.End, QuestEndOutcome, QuestPart_QuestEnd  
QuestPart_QuestEnd.Notify_QuestSignalReceived, Quest.State, QuestPart_NoWorldObject.QuestPartTick, Script_ItemStash.xml, QuestEndOutcome, QuestPart_MergeOutcomes.CheckEnd, Quest.End, Script_ChangeRoyalHeir.xml, Script_EndGame_RoyalAscent.xml, Script_ItemStash.xml, QuestPart_QuestEnd.Notify_QuestSignalReceived

**Resolved** · Traced

## 26.06

- [x] **Remove required pawns, items, sites and maps**

The item stash generates a timed world object and listens for map generation and site removal. Royal ascent has separate failures for loss of the lodger, hostility and map removal.

The Core stash listens for site.MapGenerated to disable its timer and otherwise waits for the physical world object to disappear. Loot ownership is not a quest-end conditional in this script. A quest-hosted pawn's death or an abandoned map can instead supply a separate failure signal in Royal Ascent. EndGame_ShipEscape ends in failure for loss of the whole EscapeShip world object or the specially tagged reactor. Reactor destruction emits its own signal before base destruction. A site timeout removes the world object through its part, then completes with that object as SUBJECT when available. ChangeRoyalHeir listens separately for map removal and the death of each named pawn. An item or pawn's absence affects a quest when the script registers a matching condition or receives an associated signal. Royal ascent defines named branches for map removal, the Empire becoming hostile, the asker losing faction leadership, destruction, departure or running wild, and pickup craft destruction. Stash loss before entry uses the timeout; its no-object conclusion after entry does not test possession. These are script-owned dependency checks and no common required-item removal rule is applied by Quest.End itself.

**Sources**  
Script_ItemStash.xml, Script_EndGame_RoyalAscent.xml  
Script_ItemStash.xml, QuestPart_NoWorldObject.QuestPartTick, Script_EndGame_RoyalAscent.xml, Building_ShipReactor.Destroy, QuestPart_WorldObjectTimeout.DelayFinished, MapParent.Notify_MyMapRemoved, Script_EndGame_ShipEscape.xml, Script_ChangeRoyalHeir.xml, Script_EndGame_RoyalAscent.xml, Script_ItemStash.xml, QuestPart_NoWorldObject.QuestPartTick, Quest.End

**Resolved** · Traced

## 26.07

- [x] **Check cleanup and duplicate signal handling after reload**

CleanupQuestParts checks cleanedUp before callback phases. A repeated signal still passes through each part's state-dependent listener, so repeat handling depends on the part type.

Cleanup uses a quest-level flag. Signal dispatch still checks the part's listening state for each delivery. Thus a duplicate completion signal may be ignored by an OngoingOnly part after the quest ends while HistoricalOnly or Always parts still require their own repeat guards. Cleanup invokes pre-cleanup on all parts before invoking cleanup, then records completion and notifies factions. History retains serialized parts until 1,800,000 ticks after cleanup. Loading re-registers receivers and restores part state and enable ticks. A duplicate enable signal cannot re-enable an active part or a disabled nonreactivatable one. The signal dispatcher enumerates receivers and has a 3,000 per-frame cap, while individual listeners decide how to handle repeated signals. Cleanup runs every part's Notify_PreCleanup before calling any Cleanup, then marks cleanedUp and notifies faction and ideology managers. cleanedUp is saved. A historical duplicate End returns before invoking cleanup. An OngoingOnly listener rejects later historical signals, while HistoricalOnly and Always listeners remain eligible. A particular reward may still need its own safeguards.

**Sources**  
Quest.CleanupQuestParts / Notify_SignalReceived / ExposeData  
Quest.CleanupQuestParts, Quest.Notify_SignalReceived, Quest.ExposeData, Quest.CleanupQuestParts, Quest.QuestTick, Quest.Notify_SignalReceived, QuestManager.ExposeData, SignalManager.SendSignal, QuestPartActivable.Notify_QuestSignalReceived, QuestPartActivable.ExposeData, Quest.CleanupQuestParts, Quest.ExposeData, Quest.End, Quest.Notify_SignalReceived

**Resolved** · Traced

## 26.08

- [x] **Finish the generated item stash by collection and separately by timeout**

Stash generation was observed ongoing. Its 12–28 day timeout is disabled by generating the site map. Loading up the loot and bringing it home are downstream actions.

The stash's site part owns its loot before map generation. GenStep_ItemStash passes that collection into concrete stockpile contents. Entering the map disables the 12–28-day quest timeout and marks the reward choice used. Picking up the loot is a physical transfer. Once the map has no blockers, ordinary site removal destroys the world object and the no-object handler concludes with Unknown. If the timer expires before entry, its own completion branch removes the site, shows the expiry letter and ends in Fail.

**Sources**  
OpportunitySite_ItemStash, QuestPart_WorldObjectTimeout, live.html, QuestPart_WorldObjectTimeout.DelayFinished  
Script_ItemStash.xml, GenStep_ItemStash.ScatterAt, Site.ShouldRemoveMapNow, QuestPart_NoWorldObject.QuestPartTick, QuestPart_WorldObjectTimeout.DelayFinished

> [!note]- Earlier observation
> Stash generated and entered Ongoing. Collection and timeout were not exercised.

**Resolved** · Traced

