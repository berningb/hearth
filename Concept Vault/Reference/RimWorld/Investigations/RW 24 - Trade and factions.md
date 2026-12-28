# Trade and factions

<!-- chains start -->
**Follow the simulation**

- [[RW 57 - Production and exchange#57.01|57.01 · Can a player deliberately finish a sale when the trader lacks enough silver?]]
- [[RW 57 - Production and exchange#57.02|57.02 · Why can a legal trade be cancelled by the negotiator before items move?]]
- [[RW 57 - Production and exchange#57.03|57.03 · How does finishing a trade affect faction goodwill and inspired trade?]]
- [[RW 57 - Production and exchange#57.04|57.04 · Does buying a pawn change ownership before orbital delivery?]]
- [[RW 57 - Production and exchange#57.05|57.05 · Why can an orbital purchase arrive near a different beacon from the sale inventory?]]
- [[RW 57 - Production and exchange#57.06|57.06 · Where does an in-person trader put bought goods, and what happens to goods sold back?]]
- [[RW 59 - World events and travel#59.04|59.04 · How does a new faction leader replace an absent quest asker?]]
- [[RW 85 - Signals and event dispatch#85.03|85.03 · Why can recent faction goodwill history differ from the visible goodwill change?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 46 - Travel and world events#46.01|46.01 · How do peace talks score their outcome, and what happens if the caravan has no diplomat?]]
- [[RW new 46 - Travel and world events#46.02|46.02 · Which goods can fulfill a settlement's posted trade request?]]
- [[RW new 46 - Travel and world events#46.06|46.06 · Why can faction goodwill refuse changes during a quest or settlement attack?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - trade|Related chapter]] · 6 of 8 resolved

## 24.01

- [ ] **Reconcile live buy and sell prices with rounding and modifiers**

A neutral 100-silver market value sells at 60 and buys at 140 before trader, item, difficulty and negotiator modifiers. Unit quotes above 99.5 round to whole silver. The deal separately settles the currency total.

A 100-silver item at 10% trade loss and 10% negotiator gain with all other factors neutral yields 59.4 on sale and 138.6 before purchase rounding, so the unit buy quote is 139. The deal sums noncurrency entries before converting the net to a currency count. Favor quotes return RoyalFavorValue. With neutral factors, two identical 100-silver items sell for 120 and one buys for 140, so a combined order charges 20 currency after netting. With 10% trade loss and 10% negotiator gain, sale is 59.4 and purchase 138.6 rounds to 139 per item. TradeDeal then sums quantity times quoted unit price and rounds the resulting settlement through CostToInt separately.

**Sources**  
TradeUtility.GetPricePlayerSell / GetPricePlayerBuy, TradeDeal.UpdateCurrencyCount  
TradeUtility.GetPricePlayerSell, TradeUtility.GetPricePlayerBuy, TradeDeal.UpdateCurrencyCount, TradeUtility.GetPricePlayerSell, TradeUtility.GetPricePlayerBuy, Tradeable.CurTotalCurrencyCostForSource, TradeDeal.UpdateCurrencyCount, Tradeable.CostToInt

**Still open**  
The numeric code predictions are complete. Comparison with live UI quotes is outside the code-only scope.

## 24.02

- [x] **Trace usable silver and orbital beacon coverage**

Orbital cargo is gathered from powered beacons' tradeable cells, using a deduplicated set of object references. A counted stockpile stack outside the coverage cannot fund an orbital deal.

Overlap is deduplicated by Thing identity, so a single 100-silver stack in two powered beacons covers a 100-silver fee and cannot cover 101. ColonyHasEnoughSilver applies this same enumeration before summing stack counts.

**Sources**  
TradeUtility.AllLaunchableThingsForTrade, Building_OrbitalTradeBeacon.AllPowered  
TradeUtility.AllLaunchableThingsForTrade, TradeUtility.ColonyHasEnoughSilver

**Resolved** · Traced

## 24.03

- [x] **Compare worn, bonded, forbidden and damaged goods**

PlayerSellableNow rejects nonfresh goods, corpse-worn apparel and biocoded objects. Local trade also requires a spawned holder or a supported exception and rejects fogged cells or nearby sale blockers in the same room.

The surface trader enumerator requires an ordinary item to be in the home area or any storage, unfogged and reachable with PassDoors at Danger.Some. Neither that predicate nor TradeDeal.InSellablePosition directly tests forbidden status or hit points. Worn apparel ordinarily fails the spawned-holder gate, while a biocoded item is rejected even on the ground. Bookcases, gene banks and outfit stands provide specific held-item exceptions. Nearby sale blockers affect cells within 6.9 tiles in the same room.

**Sources**  
TradeUtility.PlayerSellableNow, TradeDeal.InSellablePosition  
Pawn_TraderTracker.ColonyThingsWillingToBuy, Pawn_TraderTracker.ReachableForTrade, TradeUtility.PlayerSellableNow, TradeDeal.InSellablePosition

**Resolved** · Traced

## 24.04

- [x] **Observe settlement stock refresh and visiting trader lifetimes**

Settlement stock has a 1,800,000-tick interval before the tracker can discard it. Opening the same inventory twice within the interval does not reroll it. PassingShip starts with a 40,000-tick departure timer and TradeShip permits trading until departure.

Settlement tracker destroys stale stock only after elapsed ticks exceed 1,800,000. Reading absent or empty stock regenerates it, including if emptied before that timer. A passing ship instead decrements an initial 40,000-tick timer and departs at zero. A surface trader caravan has a normal 27,000–45,000 tick trigger after arriving at the trade position, with earlier departures for danger and a separate exit job after the trigger.

**Sources**  
Settlement_TraderTracker.RegenerateStock / NextRestockTick, TradeShip.CanTradeNow, PassingShip.PassingShipTick  
Settlement_TraderTracker.TraderTrackerTick, Settlement_TraderTracker.StockListForReading, PassingShip.PassingShipTick, LordJob_TradeWithColony.CreateGraph

**Resolved** · Traced

## 24.05

- [ ] **Test stock generation by trader type and faction**

Category stock generators can restrict category, exceptions and maximum tech level. The trader kind specifies separate generators and buy willingness, so finding a thing sold by one trader does not establish another trader will buy it.

The configured generator follows its category exclusions and maximum tech level even when the same trader will buy other items. Compare generated stock with buy acceptance by looking up generators and WillTrade separately for the same kind. The generator receives a trader kind, tile and making faction. Category stock samples distinct descendant defs, excludes above its generation tech cap and applies exclusion lists. Buying eligibility uses a separate maxTechLevelBuy and succeeds if any generator handles that def, even if the sampled stock does not contain it. The thing-set maker also discards any generated item whose tradeability prohibits trader sales.

**Sources**  
TraderKindDef.WillTrade, StockGenerator_Category.GenerateThings, TradeShip.GenerateThings  
StockGenerator_Category.GenerateThings, TraderKindDef.WillTrade, TraderKindDefs, ThingSetMaker_TraderStock.Generate, StockGenerator_Category.GenerateThings, StockGenerator_Category.HandlesThingDef, TraderKindDef.WillTrade

**Still open**  
Exact stock distributions for specific trader kinds and seeds remain unmeasured.

## 24.06

- [x] **Follow gifts, goodwill thresholds, hostility and natural drift**

A gift starts from sale value divided by 40, with doubled value for the recipient's own prisoner. If base goodwill stays outside natural goodwill plus or minus 50, the faction nudges it up to 10 points toward that band after 3,000,000 timer ticks.

Gifts start at quoted sale value divided by 40, with doubled value for returning the recipient's own prisoner. The postprocessor applies declining quarter-point increments, with curve factors of 1 at goodwill 0 and 0.25 at 75. New hostility and alliance trigger at −75 and +75, respectively, while the same faction returns to neutral at zero. Nonpermanent factions with goodwill drift after 3,000,000 ticks outside the natural range of ±50, with each step capped at 10 and the timer reset when within range.

**Sources**  
FactionGiftUtility.GetBaseGoodwillChange / PostProcessedGoodwillChange, Faction.CheckReachNaturalGoodwill / GoodwillToMakeHostile  
FactionGiftUtility.PostProcessedGoodwillChange, DiplomacyTuning.GiftGoodwillFactorRelationsCurve, FactionRelation.CheckKindThresholds, Faction.CheckReachNaturalGoodwill

**Resolved** · Traced

## 24.07

- [x] **Trace aid requests, cooldowns and allied casualties**

Military aid requires allied status and suitable arrival temperature, with a 60,000-tick request interval. The base quoted cost is 25 goodwill before adjustment, and blocking hostile lords can suppress the request.

Aid needs ally status, seasonal temperature within the faction range narrowed by four degrees, the 60,000-tick cooldown and no blocking hostile lord. Under ordinary local death handling, a collapsed roof produces −25 goodwill for a humanlike and −15 for an animal. Qualifying damage without a faction instigator uses −5 and −3. The player-kill path can make the faction hostile for a qualifying pawn kind when the victim was not guilty. Allied status does not make all casualties use one relationship effect.

**Sources**  
FactionDialogMaker.RequestMilitaryAidOption, Faction.Notify_MemberDied  
FactionDialogMaker.RequestMilitaryAidOption, Faction.Notify_MemberDied, Faction.GoodwillToMakeHostile

**Resolved** · Traced

## 24.08

- [x] **Test faction destruction and world pawn persistence**

Faction defeat is saved and excludes the faction from ordinary faction selection and goodwill changes. WorldPawns separately accepts pawns for normal retention, permanent retention or discard, so faction defeat is not evidence that its pawns vanished.

The defeat flag belongs to the faction and filters future selection. A retained quest pawn and a discarded ordinary pawn from that faction can follow different paths because membership does not dictate the WorldPawns retention decision. Base defeat checks for active spawned humanlike threats from the base faction. It replaces the settlement with a destroyed world object and sets defeated on the faction only when no other settlement belongs to it. That flag is saved and blocks ordinary goodwill changes. It does not delete all associated pawns. World-pawn transfer separately rejects still-spawned pawns and uses ordinary retention, keep-forever or immediate discard according to its own mode.

**Sources**  
Faction.ExposeData / CanChangeGoodwillFor, FactionManager.GetFactions, WorldPawns.PassToWorld  
Faction.ExposeData, FactionManager.GetFactions, WorldPawns.PassToWorld, SettlementDefeatUtility.CheckDefeated, SettlementDefeatUtility.IsDefeated, Faction.ExposeData, Faction.CanChangeGoodwillFor, WorldPawns.PassToWorld

**Resolved** · Traced

