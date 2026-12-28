# From planet to mountain base

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/terrain.html)

A single planet tile supplies climate and geography. The detailed colony map is generated separately. This explains why the planet preview can tell you the biome without showing the position of a cave or a steam geyser.

## Which biome wins?

Surface generation starts with a latitude-dependent temperature, subtracts an elevation adjustment, adds local noise and can apply the selected world temperature curve. Rainfall comes from another field. Biomes compete for the resulting tile. An implemented, naturally generating biome must support the planet layer. Its worker then supplies a score. The highest score wins, with an equal score leaving the previous winner in place.

## Generating a playable map

The map generator sorts its passes by order and definition index. One pass can suppress others. Each pass receives a random seed derived from the map seed and a pass-specific number, with repeated numbers distinguished by occurrence. A change to an early pass can still affect later work through the map it leaves behind. Reproducing a map therefore requires compatible settings, generator inputs and definitions.

## What happens under a mountain?

The ordinary rock pass examines elevation and cave grids. Above the 0.7 threshold it places rock where the cave value is nonpositive. Roof selection still runs over a carved cave. Thin rock roof requires elevation above 0.728 and thick roof above 0.798. The thick check runs first. A later flood fill removes very small natural roof groups.

At elevation 0.76 a cave cell can be open but carry thin rock overhead. At 0.82 it can carry thick overhead mountain. These examples describe the rock pass before cleanup and subsequent generation steps.

Terrain assignment separately checks the natural terrain at the cell. Terrain that cannot support rock can change the result again. On the finished map, check the roof layer before assuming a walkable passage opens to the sky.

RimWorld.Planet.WorldGenStep_Terrain.BiomeFrom · Verse.MapGenerator.GenerateContentsIntoMap / GetSeedPart · GenStep_RocksFromGrid.Generate · GenStep_Terrain.Generate. Thresholds describe this installed generator. Special sites can use different passes.
