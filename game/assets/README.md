# Assets

Packed runtime files live here by media type, then by subject. Each model has its own folder with the GLB, the Sculta source when one exists, and animation data when that model has any. Add new files inside the matching folder below. Do not leave models, icons, or textures loose in `game/assets`.

## Layout

- `models` holds one folder per model, grouped by subject.
- `icons` holds painted inventory art, action-bar icons, menu sheets, and UI atlases.
- `audio` holds fishing cues.
- `textures` holds ground maps and `textures/house` building finishes.

## Models

Example: `models/characters/hero/hero.glb` sits beside `hero.sculta`. Eel swim data lives in `models/fishing/catches/eel/animation/eel-swim.json`.

- `models/characters` hero, villager, and goblin
- `models/creatures` animals, horses, cats, and harvestable wildlife
- `models/fishing/gear` rods, line, bait, and lead line
- `models/fishing/catches` eel, pond fish, frog, turtle, and shoal
- `models/equipment` weapons, armor, bags, clothing, treatment, and carry gear
- `models/forage` fruit and berries
- `models/food` bread, flour, and cooked meat
- `models/furnishings` cabinets, fires, stations, lanterns, and chests
- `models/buildings` burgh, croft, curves, and supports
- `models/construction` boards, logs, palisades, and earth blocks
- `models/terrain` trees, rocks, water beds, river debris, and garden beds
- `models/transport` wagons, carts, wheels, and yokes
- `models/kits` shared ground-item and furniture meshes
- `models/effects` blood, fragments, and remains
- `models/meadow` flower, sedge, and rock folders

Hero, villager, and most animal motion is pose code in `game/src/visuals/animation`, not a clip file. Those folders keep the GLB and source together.

## Icons

- `icons/painted` painted item icons. `png` is the catalog, `custom` is new item art, and `catalog` holds the source sheet and pack scripts.
- `icons/action-bar` packed colony icons beside their SVG sources
- `icons/menu` menu navigation source art
- `icons/ui` menu sheets, atlases, town icons, and the town font

## Audio and textures

- `audio/fishing` cast, nibble, plunge, and reel
- `textures` grass, sand, riverbed, and refraction
- `textures/house` building finish textures

The build embeds packed files. Rebuild after changing one.
