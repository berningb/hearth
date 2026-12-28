# Source map
[[Start Here]] · [[Verification]] · [[Frog routing]]

Source paths below start at [game/src](../game/src). Search the named function first. Large files change often, so avoid line-number bookmarks.

## Rust crate boundaries

Use the package name without the `hearth-` prefix with `python game/tools/dev_check.py --crate NAME`. Paths in this table start in `game/src`. Each package has its own Cargo.toml and lib.rs. Some modules retain their original paths so art tools and vault links keep working.

| Package | Owns | Entry points |
| --- | --- | --- |
| hearth-simulation | Tile saves, excavation, mine migration, timed actions | world/simulation/terrain.rs, world/simulation/lib.rs |
| hearth-goods | Stable item IDs, seed mappings, pickup lookup, tool wear and food aging | items/goods/inventory.rs, editor/build/items.rs |
| hearth-materials | Shader handles, uniforms and Bevy material plugins for buildings, beds of rivers, water, visibility and portraits | visuals/materials/lib.rs |
| hearth-rendering | GLB loading, Piece, gait and glow | visuals/rendering/models.rs, visuals/rendering/piece.rs, visuals/animation/gait.rs, world/glow.rs |
| hearth-fixtures | Model recipes and blocking bounds for furniture, plus hand tools and medical props | items/fixtures/lib.rs, world/room_furniture.rs, visuals/art/hand_tools.rs, visuals/art/medical.rs |
| hearth-ui | Settings controls, action types and generated icons | ui/settings.rs, ui/settlement_ui/icons.rs, colony/life/moodle_art.rs |
| hearth-embedded | Menu imagery and ordered kit descriptions | content/embedded/lib.rs |
| hearth-trials | Game loop, systems, input, saves, scene assembly and gameplay rules | main.rs, world/map.rs, editor/build/item_actions.rs, items/inventory/mod.rs, ui/menu/mod.rs |

Fixtures depend on rendering and goods. Keep the catalog free of UI dependencies. Keep world access and Workshop overrides in game adapters. Map and Object still refer to live colony, health, wildlife, construction and storage types. Moving those systems independently requires untangling their saved records and method calls first. Preserve serialized field names and defaults when extracting data.

## Source lookup

| Task | Rust entry points | Web references under work/ |
| --- | --- | --- |
| App modes | main.rs, menu.rs, editor.rs install and scene | app.js |
| Selection and resizing | editor.rs controls, pick, drag, fit, resize_levels, edit_section, wall_bounds | edgeUI.js, roofDrag.js, groupSelect.js, groupCopy.js |
| Geometry and persistence | towns/town.rs Map, Object, frame, allowed, furnish | shape.js, footprint.js, layout.js, diagonal.js |
| Walls, openings, roofs | towns/town_buildings.rs wall_layout, barriers, storey, roof_sections | windows.js, entrances.js, cornerStyles.js, roofs.js |
| Brushes | editor/build/paint.rs, town_finish.wgsl | tilePaint.js, roofPaint.js, wallStroke.js |
| UI and thumbnails | towns/town_ui.rs setup/input/update, towns/town_icons.rs frame | app.js, paintUI.js, wallpaper.js |
| Terrain, props | towns/town_land.rs render, prop, villagers | terrainEdit.js, water.js, meadow.js |
| Atmosphere | towns/town_weather.rs, towns/town_smoke.rs, towns/town_light.rs, towns/town_glow.rs | weatherFX.js, smoke.js, glow.js |
| World selection | towns/town_maps.rs Atlas, editor.rs read_map/save_named/play_map | maps.js, mapGen.js, mapPreview.js |
| Walking | towns/town_player.rs enter/walk/leave | player.js, interact.js |
| Sim | towns/town_colony.rs tick, towns/town_nav.rs Routes | colonySim.js, workWalk.js |
| Equipment | towns/town_pack.rs, inventory.rs, hud.rs, viewer.rs, art.rs | characterSheet.js, quickbar.js, groundItems.js |
| Combat | melee.rs, health.rs, hit.rs, archery.rs, waves.rs, stash.rs, main.rs | separate arena prototype |

## Shared contracts
- Grid uses X/Z, height Y. LEVEL is 2.6. Floor indices start at zero. A cut of 99 shows exteriors.
- A building group includes storeys, features and furnishings. Map.frame handles diagonal rotation. Local cells must be transformed for picking, placement and NPC travel.
- Keep geometry and collision on the same wall layout. A door key is (group, level, cell, side).
- Keep save fields backward-compatible. Rebuild caches on revision changes. See [[Towns and saves]].
