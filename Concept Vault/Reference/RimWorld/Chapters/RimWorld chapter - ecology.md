# Growing seasons and wildlife

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/ecology.html)

## Growth days and calendar days

The growth increment for a growing, active plant is the current growth rate divided by 60,000 times the crop’s configured growth days, with the entire product in the denominator. Resting plants stop. Vacuum of at least 0.5 also stops ordinary nonresistant plants. The growth rate combines fertility, temperature, light, noxious haze and drought multiplicatively.

Fertility sensitivity controls how much of the difference from ordinary soil reaches the crop. A crop with sensitivity 0.4 on soil with fertility 0.5 receives a factor of 0.8. A fully sensitive crop gets 0.5. A plant configured to ignore fertility gets one.

Potatoes use sensitivity 0.4 and 5.8 base growth days. With the 0.8 soil factor and all other factors at one, accumulating a full unit of growth would require 7.25 active days. If the temperature factor is also 0.5, the same calculation gives 14.5 active days. Initial growth and rest periods change the actual harvest date.

Temperature has a full-speed band. Below its lower edge, the factor interpolates from the crop’s minimum to the lower optimal threshold. Above the upper edge it falls toward the crop’s maximum. Thus adding light cannot compensate for a temperature multiplier of zero.

## How new wild animals enter

The map starts from tile animal density and examines biome animal weights, including coastal weights where applicable. It distinguishes animals that tolerate the current season. On a regular wild-spawn check every 1,213 ticks, the ecosystem must have room. The chance test uses 0.026955556 times desired density. A valid entry cell is still needed, with a map-edge reachability check disallowing passage through closed doors and treating fences as blockers.

At a hypothetical desired density of one the random test is about 2.70% per eligible check. This is a chance to try spawning. It does not guarantee that one particular species appears. Incident-driven arrivals follow separate logic.

Plant.GrowthPerTick / GrowthRate · PlantUtility.GrowthRateFactorFor_Fertility / GrowthRateFactorFor_Temperature · Plants_Cultivated_Farm.xml · WildAnimalSpawner.DesiredAnimalDensity / WildAnimalSpawnerTick.
