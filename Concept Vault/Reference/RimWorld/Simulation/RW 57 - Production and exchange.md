# Production and exchange

[[RimWorld simulation chains]] · [[RimWorld field guide]]

- [[RW 57 - Production and exchange#57.01|57.01 · Can a player deliberately finish a sale when the trader lacks enough silver?]]
- [[RW 57 - Production and exchange#57.02|57.02 · Why can a legal trade be cancelled by the negotiator before items move?]]
- [[RW 57 - Production and exchange#57.03|57.03 · How does finishing a trade affect faction goodwill and inspired trade?]]
- [[RW 57 - Production and exchange#57.04|57.04 · Does buying a pawn change ownership before orbital delivery?]]
- [[RW 57 - Production and exchange#57.05|57.05 · Why can an orbital purchase arrive near a different beacon from the sale inventory?]]
- [[RW 57 - Production and exchange#57.06|57.06 · Where does an in-person trader put bought goods, and what happens to goods sold back?]]
- [[RW 57 - Production and exchange#57.07|57.07 · When can an incoming purchase change the colony's tracked wealth?]]
- [[RW 57 - Production and exchange#57.08|57.08 · Where does a quest's item reward go if its original delivery map was lost?]]
- [[RW 57 - Production and exchange#57.09|57.09 · Can a quest reward overload a caravan even if every member is already carrying a full load?]]

## 57.01

- [x] **Can a player deliberately finish a sale when the trader lacks enough silver?**

1. The selected goods produce a net payout larger than the available trader currency.
2. The trade window tests the trader's post-deal balance and asks for confirmation when funds are short. The accepted action then checks the colony can afford its own balance, recalculates net currency and limits the currency line to available funds before resolving items.
3. Confirming can still move the selected goods while the trader pays only their available currency. The clamp changes the currency line rather than proportionally reducing the sale stacks.

**Exceptions and recovery**  A colony that cannot afford its required payment gets a rejected-input message and no transfers. Cancelling the trader-short confirmation avoids the partial payout.

**Evidence**  `Dialog_Trade.DoWindowContents, TradeDeal.DoesTraderHaveEnoughSilver, TradeDeal.TryExecute, TradeDeal.UpdateCurrencyCount, TradeDeal.LimitCurrencyCountToFunds, Tradeable.ResolveTrade`

[Trace in browser](../Web/chains.html#57.01) · [Dialog_Trade.DoWindowContents](../Web/index.html#lookup=Dialog_Trade.DoWindowContents) · [TradeDeal.DoesTraderHaveEnoughSilver](../Web/index.html#lookup=TradeDeal.DoesTraderHaveEnoughSilver) · [TradeDeal.TryExecute](../Web/index.html#lookup=TradeDeal.TryExecute) · [TradeDeal.UpdateCurrencyCount](../Web/index.html#lookup=TradeDeal.UpdateCurrencyCount) · [TradeDeal.LimitCurrencyCountToFunds](../Web/index.html#lookup=TradeDeal.LimitCurrencyCountToFunds) · [Tradeable.ResolveTrade](../Web/index.html#lookup=Tradeable.ResolveTrade)

[[RW 24 - Trade and factions#24.01|Related investigation 24.01 · Reconcile live buy and sell prices with rounding and modifiers]]

## 57.02

- [x] **Why can a legal trade be cancelled by the negotiator before items move?**

1. The inventory is accepted and the colony can afford the selected deal, but it includes a natural organ with Ideology active.
2. TradeDeal.TryExecute creates a TradedOrgan history event for any organ line. If there is an organ sale it separately creates SoldOrgan. Each calls the negotiator's about-to-do history check before item transfer.
3. A denied event aborts the deal. Approved events are recorded before transfer. A transaction can record the general event before a later sale-specific check rejects execution.

**Exceptions and recovery**  The blocked item is not exchanged for currency merely because the trade window allowed it into the list. Remove the denied line or use a negotiator whose applicable history checks allow it.

**Evidence**  `TradeDeal.TryExecute, IdeoUtility.Notify_PawnAboutToDo, Tradeable.ResolveTrade`

[Trace in browser](../Web/chains.html#57.02) · [TradeDeal.TryExecute](../Web/index.html#lookup=TradeDeal.TryExecute) · [IdeoUtility.Notify_PawnAboutToDo](../Web/index.html#lookup=IdeoUtility.Notify_PawnAboutToDo) · [Tradeable.ResolveTrade](../Web/index.html#lookup=Tradeable.ResolveTrade)

[[RW 24 - Trade and factions#24.03|Related investigation 24.03 · Compare worn, bonded, forbidden and damaged goods]]

## 57.03

- [x] **How does finishing a trade affect faction goodwill and inspired trade?**

1. The colony executes a non-gift deal with a trader who represents a faction.
2. TryExecute sums the sale-line total for the player's outbound goods while resolving lines. The trader's faction receives that sum and casts value divided by 600 to an integer goodwill attempt. Pawn traders can also create a TradedWith tale.
3. A 1,200 value sale-line total attempts +2 goodwill before the faction's restrictions, while a purchase-only deal gives no positive sale-value goodwill. Any deal with a nonempty transfer action ends the negotiator's Inspired Trade inspiration.

**Exceptions and recovery**  Executing with no transferred lines does not consume the inspiration. Ordinary sales do not apply the gift-mode goodwill curve, and faction rejection can still prevent the positive goodwill change.

**Evidence**  `TradeDeal.TryExecute, Tradeable.CurTotalCurrencyCostForDestination.get, Faction.Notify_PlayerTraded, Faction.CanChangeGoodwillFor, InspirationHandler.EndInspiration`

[Trace in browser](../Web/chains.html#57.03) · [TradeDeal.TryExecute](../Web/index.html#lookup=TradeDeal.TryExecute) · [Tradeable.get_CurTotalCurrencyCostForDestination](../Web/index.html#lookup=Tradeable.get_CurTotalCurrencyCostForDestination) · [Faction.Notify_PlayerTraded](../Web/index.html#lookup=Faction.Notify_PlayerTraded) · [Faction.CanChangeGoodwillFor](../Web/index.html#lookup=Faction.CanChangeGoodwillFor) · [InspirationHandler.EndInspiration](../Web/index.html#lookup=InspirationHandler.EndInspiration)

[[RW 24 - Trade and factions#24.06|Related investigation 24.06 · Follow gifts, goodwill thresholds, hostility and natural drift]]

## 57.04

- [x] **Does buying a pawn change ownership before orbital delivery?**

1. A pawn is selected from a trader's stock and the deal executes.
2. The trader's delivery routine splits or selects the pawn and calls PreTraded. That method drops and forbids possessions if spawned, clears ownership claims and prior guest status, then joins the colony as a faction member or applies the eligible slave guest status.
3. Ownership is set before orbital drop pod creation. General sale goes in the reverse direction by clearing faction and recording a sold humanlike tale and relation update, while an extra home or host faction can get a hostility-making goodwill attempt.

**Exceptions and recovery**  An incoming slave status is based on the joining state in the pawn record, not on being carried in a particular pod. A trader's physical delivery method still decides where the pawn appears.

**Evidence**  `Tradeable.ResolveTrade, TradeShip.GiveSoldThingToPlayer, TradeShip.GiveSoldThingToTrader, Pawn.PreTraded, TradeUtility.SpawnDropPod`

[Trace in browser](../Web/chains.html#57.04) · [Tradeable.ResolveTrade](../Web/index.html#lookup=Tradeable.ResolveTrade) · [TradeShip.GiveSoldThingToPlayer](../Web/index.html#lookup=TradeShip.GiveSoldThingToPlayer) · [TradeShip.GiveSoldThingToTrader](../Web/index.html#lookup=TradeShip.GiveSoldThingToTrader) · [Pawn.PreTraded](../Web/index.html#lookup=Pawn.PreTraded) · [TradeUtility.SpawnDropPod](../Web/index.html#lookup=TradeUtility.SpawnDropPod)

[[RW 24 - Trade and factions#24.03|Related investigation 24.03 · Compare worn, bonded, forbidden and damaged goods]]

## 57.05

- [x] **Why can an orbital purchase arrive near a different beacon from the sale inventory?**

1. Powered orbital beacon coverage exposed outgoing goods and the ship now owes an incoming purchased stack.
2. The outgoing scan discovers eligible items from powered beacon cells and deduplicates overlaps. Incoming delivery instead selects a fresh TradeDropSpot at the map, preferring an unroofed beacon with a legal nearby cell. The preferred unroofed beacon check does not require its power comp to be on.
3. The ship calls PreTraded and creates an incoming transporter with that item. The selected receive cell is not a transfer link to any particular sale source cell or money stack.

**Exceptions and recovery**  Fallback selection tries other beacons, comms consoles and other suitable map cells when the preferred geometry fails. There still needs to be enough eligible sale currency to authorize the deal.

**Evidence**  `Building_OrbitalTradeBeacon.AllPowered, TradeUtility.AllLaunchableThingsForTrade, TradeShip.GiveSoldThingToPlayer, DropCellFinder.TradeDropSpot, TradeUtility.SpawnDropPod, DropPodUtility.MakeDropPodAt`

[Trace in browser](../Web/chains.html#57.05) · [Building_OrbitalTradeBeacon.AllPowered](../Web/index.html#lookup=Building_OrbitalTradeBeacon.AllPowered) · [TradeUtility.AllLaunchableThingsForTrade](../Web/index.html#lookup=TradeUtility.AllLaunchableThingsForTrade) · [TradeShip.GiveSoldThingToPlayer](../Web/index.html#lookup=TradeShip.GiveSoldThingToPlayer) · [DropCellFinder.TradeDropSpot](../Web/index.html#lookup=DropCellFinder.TradeDropSpot) · [TradeUtility.SpawnDropPod](../Web/index.html#lookup=TradeUtility.SpawnDropPod) · [DropPodUtility.MakeDropPodAt](../Web/index.html#lookup=DropPodUtility.MakeDropPodAt)

[[RW 24 - Trade and factions#24.02|Related investigation 24.02 · Trace usable silver and orbital beacon coverage]]

## 57.06

- [x] **Where does an in-person trader put bought goods, and what happens to goods sold back?**

1. The selected deal exchanges ordinary goods with a spawned trader or the stock carried by their party.
2. The trader tracker remembers the original stock's held position, splits the bought count, calls PreTraded and tries nearby placement. For a sale to the trader it checks existing stock, then finds a compatible stack using normal transferable and stacking rules.
3. Successfully placed purchases are also added to the trader group's extraForbiddenThings list. Outbound stacks can merge into compatible trader stock with ordinary stack limits explicitly ignored during that merge. Pawns take a distinct path through faction and trader inventory logic.

**Exceptions and recovery**  Unplaceable output reaches placement error handling. A merge failure takes a different path from having no merge candidate, so a pile shape on the ground cannot establish what remains in the trader inventory.

**Evidence**  `Pawn_TraderTracker.GiveSoldThingToPlayer, Pawn_TraderTracker.GiveSoldThingToTrader, TradeUtility.ThingFromStockToMergeWith, TransferableUtility.TransferAsOne, Thing.TryAbsorbStack`

[Trace in browser](../Web/chains.html#57.06) · [Pawn_TraderTracker.GiveSoldThingToPlayer](../Web/index.html#lookup=Pawn_TraderTracker.GiveSoldThingToPlayer) · [Pawn_TraderTracker.GiveSoldThingToTrader](../Web/index.html#lookup=Pawn_TraderTracker.GiveSoldThingToTrader) · [TradeUtility.ThingFromStockToMergeWith](../Web/index.html#lookup=TradeUtility.ThingFromStockToMergeWith) · [TransferableUtility.TransferAsOne](../Web/index.html#lookup=TransferableUtility.TransferAsOne) · [Thing.TryAbsorbStack](../Web/index.html#lookup=Thing.TryAbsorbStack)

[[RW 24 - Trade and factions#24.03|Related investigation 24.03 · Compare worn, bonded, forbidden and damaged goods]]

## 57.07

- [x] **When can an incoming purchase change the colony's tracked wealth?**

1. A buy is complete, the ship's stock has been charged and the purchased thing is in an incoming transporter or already unloaded.
2. WealthWatcher counts eligible haulable things recursively through map-connected holders and checks spawned-or-spawned-parent state and fog. It excludes passing ships, map components, non-player pawn holders and quest lodger holdings. Normal reads reuse the last count until more than 5,000 ticks pass.
3. A purchase in passing-ship stock is omitted. Once present through an eligible map holder, the stack contributes market value × quantity to the next item recount, while outgoing held silver or stock can leave that same scan.

**Exceptions and recovery**  Immediate UI wealth need not match a quote or a same-tick trade event. A forced recount and actual held position are useful to distinguish a cache delay from a holder exclusion.

**Evidence**  `TradeShip.GiveSoldThingToPlayer, WealthWatcher.CalculateWealthItems, WealthWatcher.WealthItemsFilter, WealthWatcher.RecountIfNeeded, WealthWatcher.ForceRecount`

[Trace in browser](../Web/chains.html#57.07) · [TradeShip.GiveSoldThingToPlayer](../Web/index.html#lookup=TradeShip.GiveSoldThingToPlayer) · [WealthWatcher.CalculateWealthItems](../Web/index.html#lookup=WealthWatcher.CalculateWealthItems) · [WealthWatcher.WealthItemsFilter](../Web/index.html#lookup=WealthWatcher.WealthItemsFilter) · [WealthWatcher.RecountIfNeeded](../Web/index.html#lookup=WealthWatcher.RecountIfNeeded) · [WealthWatcher.ForceRecount](../Web/index.html#lookup=WealthWatcher.ForceRecount)

[[RW 25 - Storyteller and difficulty#25.02|Related investigation 25.02 · Trace wealth, population, adaptation and difficulty multipliers]]

## 57.08

- [x] **Where does a quest's item reward go if its original delivery map was lost?**

1. An item reward already exists as a quest part and its delivery signal fires after the original map parent was abandoned or became unsuitable.
2. Reward_Items generates either a caravan transfer part or a drop-pod part. Drop-pod delivery verifies the stored map parent and suitability. If necessary it asks for a replacement player map respecting the root script unless canRetargetAnyMap permits ignoring it.
3. A valid replacement receives the surviving unspawned reward items, and the part can use the same trade drop spot procedure as orbital delivery. Already-spawned and destroyed things do not become duplicate deliveries.

**Exceptions and recovery**  No valid active map means the handler returns without delivery. A quest completion state and a successful drop-pod spawn are therefore separate observations.

**Evidence**  `Reward_Items.GenerateQuestParts, QuestPart_DropPods.Notify_QuestSignalReceived, QuestPart_DropPods.GetRandomDropSpot, Quest.TryFindNewSuitablePlayerMapParentForRetarget, DropCellFinder.TradeDropSpot`

[Trace in browser](../Web/chains.html#57.08) · [Reward_Items.GenerateQuestParts](../Web/index.html#lookup=Reward_Items.GenerateQuestParts) · [QuestPart_DropPods.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_DropPods.Notify_QuestSignalReceived) · [QuestPart_DropPods.GetRandomDropSpot](../Web/index.html#lookup=QuestPart_DropPods.GetRandomDropSpot) · [Quest.TryFindNewSuitablePlayerMapParentForRetarget](../Web/index.html#lookup=Quest.TryFindNewSuitablePlayerMapParentForRetarget) · [DropCellFinder.TradeDropSpot](../Web/index.html#lookup=DropCellFinder.TradeDropSpot)

[[RW 26 - Quest lifecycle#26.04|Related investigation 26.04 · Compare rewards, scaling, letters and faction consequences]]

## 57.09

- [x] **Can a quest reward overload a caravan even if every member is already carrying a full load?**

1. The reward's generation parameters request delivery to a caravan and the reward signal arrives with a stored caravan or a CARAVAN argument.
2. GiveToCaravan validates the caravan and reward contents, joins rewarded pawns directly, then passes item rewards through CaravanInventoryUtility.GiveThing. That routine first seeks non-overencumbered valid carriers but falls back to valid carriers already overencumbered, then any remaining candidate.
3. The reward is inserted into a pawn inventory and may raise total carried mass instead of refusing delivery at the normal travel capacity. Item payloads are cleared from the quest part after processing.

**Exceptions and recovery**  If no caravan resolves, the handler returns. If no pawn can accept the item or container insertion fails, the helper logs the error and destroys the item.

**Evidence**  `Reward_Items.GenerateQuestParts, QuestPart_GiveToCaravan.Notify_QuestSignalReceived, CaravanInventoryUtility.GiveThing, CaravanInventoryUtility.FindPawnToMoveInventoryTo, Caravan.MassUsage.get`

[Trace in browser](../Web/chains.html#57.09) · [Reward_Items.GenerateQuestParts](../Web/index.html#lookup=Reward_Items.GenerateQuestParts) · [QuestPart_GiveToCaravan.Notify_QuestSignalReceived](../Web/index.html#lookup=QuestPart_GiveToCaravan.Notify_QuestSignalReceived) · [CaravanInventoryUtility.GiveThing](../Web/index.html#lookup=CaravanInventoryUtility.GiveThing) · [CaravanInventoryUtility.FindPawnToMoveInventoryTo](../Web/index.html#lookup=CaravanInventoryUtility.FindPawnToMoveInventoryTo) · [Caravan.get_MassUsage](../Web/index.html#lookup=Caravan.get_MassUsage)

[[RW 26 - Quest lifecycle#26.04|Related investigation 26.04 · Compare rewards, scaling, letters and faction consequences]]

