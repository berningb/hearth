# Web crosswalk
[[Source map]] · [[Design backlog]] · [[Frog routing]]

The web editor under work/ records earlier behavior. Compare one action, resulting state and visible feedback. Verify the native equivalent before marking parity. File names here omit .js. These are lookup pointers, not a feature-completion checklist.

| Behavior | Web files | Native starting point |
|---|---|---|
| Picking, rectangle select, group copies | pickIndex, groupSelect, groupCopy, clipboard, ghost | editor.rs |
| Partial walls, floors and overhangs | shape, shapeCoverage, footprint, edgeUI, diagonal, insertFloor, storeys, supports, raiseSection | editor.rs and town.rs |
| Roof pieces | roofSelect, roofOverlay, roofDrag, roofs, sectionCover, flat | town_buildings.rs |
| Doors, curved corners and windows | manualDoors, relocateDoor, entrances, doorClearance, doorLibrary, openPreview, windows, cornerStyles | town_buildings.rs and town_player.rs |
| Surface tools | tilePaint, wallStroke, roofPaint, wallpaper, wallCatalog, surfaceCatalog, surfaceFinishes, paintUI | build/paint.rs |
| Furniture and placement | layout, tabletop, stacking, propBrush, propResize, placementGlow, fortSnap | town.rs and town_land.rs |
| Terrain, water and world generation | terrainEdit, terrainSurface, terrainUI, earth, landscape, waterBrush, water, hydrology, mapGen, maps, mapPreview | town_maps.rs and town.rs |
| Materials and effects | glow, pixelPass, pixelMaterials, pixWalls, pixSurfaces, pixVariations, autoStove, smoke, meadow, tufts, weatherFX, weather, puddles, climate | town_light, town_glow, town_smoke, town_weather |
| Animals and villagers | wildlife, wildlifeRig, villager, villagerRig, roam, indoor, access, interact, player | town_land, town_nav, town_player |
| Colony work | colony, colonySim, colonyUI, workWalk, plot, fields | town_colony.rs |
| Inventory and medical UI | anatomy, health, characterSheet, fullTabs, portrait, quickbar, groundItems, lootArt, wearKit | inventory, town_pack, viewer, health |

Try `rg -n "function .*roof" work/roof*.js` in a shell that expands globs. In PowerShell use `rg -n -i "function .*roof" work -g "roof*.js"`. Avoid searching all of work/ without an include filter. It also contains the Rust toolchain.
