# Trade, supply and goodwill

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/economy.html)

A trader’s visible offers come from generators. A stack’s price comes from a separate calculation. A gift uses the value of transferred goods to adjust faction goodwill. Each step has its own filters and limits.

## How a trader builds a stock list

A trader kind contains stock generators, trade currency, faction and orbital settings. A single-definition generator creates a configured amount of one item. A category generator chooses a configured number of eligible definitions, respecting exclusions and a maximum technology level. Each generator can also limit buy eligibility separately from what it generates for sale.

Counts can come from a range, a per-item override, or a target total price range. When both count and price ranges are set, it tries random counts up to 101 times to land within the value range. Generated stock is then held by that trader. A trade session changes counts in the deal. It does not rebuild a category’s random selection for every quote.

For 20 base-market-value medicine and a target stock value of 1,000–1,400, the count estimate spans roughly 50–70 items. Actual counts depend on the range and random draws.

Orbital ships generate their cargo from the TraderStock thing-set maker using their trader definition and current tile. Faction settlements and traveling caravans have different holders and inventories. Trader departure and caravan arrival change when the goods are available. Individual generators determine what each can buy and sell.

StockGenerator.RandomCountOf / StockGenerator_Category.GenerateThings / StockGenerator_SingleDef · TraderKindDef · TradeShip.GenerateThings · ThingSetMakerDefOf.TraderStock

## When settlement stock changes

The standard settlement tracker uses a 30-day regeneration interval, or 1,800,000 game ticks. Once the elapsed time exceeds the interval, its update can discard the old stock. Accessing the stock can then generate a replacement. Reopening the trading window immediately does not reroll the inventory. Visiting traders and orbital ships have separate lifetimes.

RimWorld.Planet.Settlement_TraderTracker.NextRestockTick / RegenerateStock

## Prices and buying power

Base player sale price is market value × 0.6, then trader, item-stat, pawn, difficulty and negotiator modifiers apply. Base purchase price is market value × 1.4 with its own trader, joining, difficulty and negotiator modifiers. The minimum is 0.01 for sales and 0.5 for purchases. Prices above 99.5 round to whole silver. Favor currency follows another route.

Suppose an item has market value 100, trader and difficulty modifiers are neutral, and the negotiator adds 10%. The sale quote is 100 × 0.6 × 1.1 = 66. The buy quote is 100 × 1.4 × 0.9 = 126. Ten units sell for 660 before currency rounding.

The deal recalculates how much currency each side must give. It can reject a transaction when offers, funds or current sellability no longer meet the deal. A quote is not a reservation on an item’s stack. Protected or otherwise unavailable colony items can be excluded by sellability and position rules.

TradeUtility.GetPricePlayerSell / GetPricePlayerBuy / PlayerSellableNow · TradeDeal.UpdateCurrencyCount / InSellablePosition · TraderKindDef.WillTrade

## Gifts and faction relations

Trade-deal gift mode suppresses ordinary currency settlement. For each offered stack, base goodwill starts with sale value × quantity / 40. A prisoner belonging to the recipient faction contributes double. The total is processed in quarter-point steps against a goodwill curve, then capped at 200.

Ten goods with a sale quote of 66 yield 16.5 raw goodwill before that curve. Current faction goodwill changes the curve multiplier. The final gain can differ from 16.5, so dividing total market value by 40 is not the final diplomacy result.

Gifts can also be sent through faction gift utilities. They still require transferable goods and a valid recipient. Goodwill is faction diplomacy. Pawn-to-pawn opinion uses separate memories and relations. A diplomatic gift does not directly make two colonists friends.

FactionGiftUtility.GetGoodwillChange / GetBaseGoodwillChange / PostProcessedGoodwillChange · DiplomacyTuning.GiftGoodwillFactorRelationsCurve · TradeDeal

## Caravan supplies

Caravans have an inventory that travels with their members. Trade with a settlement reads the caravan’s goods and the settlement’s generated stock. A traveling trader’s inventory belongs to that trader. Those inventories do not automatically become a shared colony stockpile while on the road.

For orbital sales, the launch scan visits item cells covered by powered orbital trade beacons and removes duplicate references when coverage overlaps. Goods outside every powered beacon’s tradeable cells do not enter that list. Storage priority cannot replace beacon coverage.

Once a deal transfers goods, the appropriate holder changes. A caravan must still move and unload its inventory. A ship must be contacted during its passage. Route, carrying capacity and access are separate from unit price.

Caravan · TradeShip.ColonyThingsWillingToBuy / GenerateThings · TradeUtility.AllLaunchableThingsForTrade · Building_OrbitalTradeBeacon.AllPowered

## What changes the answer

- Trader kind, faction, technology limit and stock-generator exclusions
- Trader buy willingness and trade currency
- Item quality, condition, stats, count and negotiator skill
- Difficulty trade-price settings and recipient faction goodwill
- Item sellability, protection, reservations and orbital beacon coverage

Find the active trader kind before estimating a quote. Then inspect its generator for the particular item, calculate the live quote, and verify the destination’s current currency or stock.

Local static inspection · RimWorld 1.7.5041 rev1065 · StockGenerator · TraderKindDef · TradeUtility · TradeDeal · FactionGiftUtility · TradeShip. Trader-specific generation tables, every stock-generator subtype and all diplomacy-curve values have not been catalogued. No live trade session or save was run.
