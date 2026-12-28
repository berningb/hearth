<!-- hearth:generated a0cc49fc2f58813e79556407a41353c6ad5a863be2281a0ecf2174d9b4f66c72 -->
# Grain

[[Reuse library]] · World / Farming · [Open in Hearth](hearth-preview://open/9042c408e4540d9b46220a14)

**Game ID** `Grain`  
**Reference** `H-grain-540faafb`

**Source aliases** `Workshop/Parts/grain/grain`

## Source files

- [library/Parts/grain/grain.glb](<file:///C:/Users/berni/OneDrive/Desktop/projects/Hearth/game/workshop/library/Parts/grain/grain.glb>)
- [library/Parts/grain/grain.sculta](<file:///C:/Users/berni/OneDrive/Desktop/projects/Hearth/game/workshop/library/Parts/grain/grain.sculta>)

## Preview states

- [Placed](hearth-preview://open/5dea95e7a035f5b3584aa677) · Still · Game assembly
- [Drop](hearth-preview://open/46c5c7bf13fd25fd77238017) · Motion · Workshop study
- [Dropped](hearth-preview://open/44dfc055ca7d6a78db846bda) · Still · Workshop study

## Reuse notes

Edit below this line. Include search terms, fitting advice and related asset links.

<!-- hearth:editable -->

The placed crop uses the procedural stalk and furrow meshes in `game/src/world/land/grain.rs`. Its shoots, green ears and ripe ears follow the existing Grain growing cycle. Harvest exposes the same bed. Both pieces are pass-through scenery. Dropped grain uses the separate pickup art.


Cotton reuses this crop's furrows and stalk mesh generator. Its green buds open into cream-white bolls. It is planted through growing zone settings and shares Grain's pass-through behavior.
