# Trading, prices and gifts

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/trade.html)

RimWorld trade is a negotiated exchange between one colony negotiator and one trader. The screen lists transferable stacks, computes a price per unit, and checks that both sides can complete the proposed deal.

## How price is formed

Starting from market value, the player’s sale price uses a global 0.6 factor. The purchase price uses 1.4. Trader type, item sell-price stat, negotiator skill, faction settlement and difficulty modify those bases. Buys have a 0.5 silver minimum and sales a 0.01 minimum. Values above 99.5 are rounded to whole numbers.

A 100-silver item at neutral modifiers starts near 60 silver when sold and 140 when bought. The gap is the trade margin. Negotiation and trader-specific modifiers move both prices.

Stack count multiplies unit price. Items can have different market values based on quality, hit points, stuff, or other stats. Favor currency follows a separate path and uses royal favor value.

## What can be traded

Definitions first gate whether a kind of thing is ever sellable. Current state can add restrictions. TradeDeal checks the trader’s willingness to buy, whether the item is sellable now, and whether the colony pawn can legally sell it from its current position. Nearby protected or reserved contents can surface as an explanation in the trade dialog.

Transferables group compatible things and expose a count to move. A count is a proposed stack quantity, not a reservation against another colonist. Before execution the deal must still validate affordability, trader inventory and sale restrictions.

## Trader inventory and limits

Trader stock is supplied by generated inventories and can be replenished or altered by trader kind, faction, incident and visit. The transaction is constrained by stock actually offered and currency available. Some trader types specialize in goods, while others buy only selected categories. A negotiator can compare quotes across traders because the trader price-type factor is explicit.

Caravan trade operates through the caravan negotiator and inventory. A colony trade interaction uses a pawn physically able to trade with the visitor. Orbital trade requires a trade ship contact and a powered comms path, with silver and goods launched from the home map. These interfaces lead to related pricing logic but different access and transport rules.

## Gifts and faction goodwill

Gift mode suppresses ordinary currency settlement. Goods can be offered to another faction and goodwill changes are calculated from the gift’s value and diplomacy rules. A gift is still a physical transfer, so choosing items and reaching the recipient remain prerequisites. Relationship goodwill is distinct from the pawn-to-pawn social opinion system.

## Follow a stack of ten goods

Suppose market value is 100 per unit and the negotiator gains 10%, with other modifiers neutral. Each unit sells for 66 or costs 126 to buy. Ten sold units therefore bring 660. Offering the same ten as a trade gift starts at 660 / 40 = 16.5 raw goodwill.

The game adjusts that value in quarter-point steps using a curve based on current goodwill plus gains so far, then handles the remainder and converts the capped result to an integer. The final change can differ from 16.5. A prisoner belonging to the receiving faction doubles the base contribution.

For orbital trade, the scan visits cells covered by powered orbital beacons and deduplicates goods in overlapping coverage. A shelf outside coverage can be perfect colony storage while contributing nothing to the launch list. The trader’s stock generators also determine which item definitions it handles.

FactionGiftUtility.GetBaseGoodwillChange / PostProcessedGoodwillChange · TradeUtility.AllLaunchableThingsForTrade · TraderKindDef.WillTrade

## Useful checks when trade fails

- Can this trader buy the category?
- Is the item forbidden, reserved, tainted, or blocked by a nearby protection rule?
- Does the trader have enough silver or requested stock?
- Can the negotiator reach and interact with the trader?
- Is this a gift session, favor trade or silver deal?
- For orbital exchange, is the comms setup and launchable cargo available?

TradeUtility.GetPricePlayerBuy / GetPricePlayerSell / PlayerSellableNow · TradeDeal.AddAllTradeables / UpdateCurrencyCount / InSellablePosition · Tradeable · TradeSession · TradeableUtility · TradeShip · TransportShip

## Limits of this pass

These are static findings from installed RimWorld 1.7.5041 rev1065. Individual stock tables, filter exceptions and the active diplomacy curve can vary. Exact final quotes also depend on live difficulty, faction and pawn state. No trade session or save was run.
