# Art files
[[Lighting and art]] · [[Inventory PNG catalog]] · [[Skill index]] · [[Asset catalog]] · [[Visual atlas]]

Use [game/assets](../../game/assets) for packed runtime files and the editable sources they come from. Check the actual load site before changing a file. GLB pieces are embedded into the binary. Rebuild to see changes.

`game/assets` is grouped by media type, then by subject. `models/` holds one folder per model, with the GLB, Sculta source, and animation data together, such as `models/characters/hero` and `models/creatures/courser`. `icons/` holds painted inventory art, action-bar icons, menu sheets, and UI atlases. `audio/` holds fishing cues. `textures/` holds ground maps and `textures/house` building finishes. Painted inventory tiles stay in `icons/painted/png` and `icons/painted/custom` because the game loads them by key.

The vault Library uses the same subject folders. Goblin lives in `Library/Characters/Goblin`, human bodies in `Library/Characters/Human characters`, and animals in `Library/Creatures`. Existing Workshop IDs stay in `Library/stable-ids.json`. New files stay in these folders. Do not dump models or copies at the Library root or recreate `Library/Game/assets`. See the Current file layout section in AGENTS.md.

| Area | First files under assets/ |
|---|---|
| Character and equipment | models/characters/hero/hero.glb, models/characters/villager/villager.glb, models/equipment/armor/armor.glb, models/equipment/axe/axe.glb, models/equipment/sword/sword.glb, models/equipment/longbow/longbow.glb |
| Treatment and item display | models/equipment/bandage/bandage.glb, models/equipment/bandage_roll/bandage_roll.glb, models/effects/blood/blood.glb, models/kits/groundItems/groundItems.glb, icons/painted/ |
| Construction | models/kits/kit/kit.glb, models/buildings/curves/curves.glb, models/buildings/support/support.glb, models/construction/palisade/palisade.glb, models/furnishings/stovekit/stovekit.glb |
| Vegetation, terrain and animals | models/terrain/forestkit/forestkit.glb, models/terrain/rocks/rocks.glb, models/terrain/lakebed/lakebed.glb, models/fishing/catches/shoal/shoal.glb, models/terrain/sedge/sedge.glb, models/construction/earthblock/earthblock.glb, textures/grass.png, models/creatures/wildlife/wildlife.glb |
| Water | models/terrain/waterkit/waterkit.glb, textures/riverbed.png, textures/refraction.png, textures/Sand.png |
| Small props | models/furnishings/pixchest/pixchest.glb, models/furnishings/pixlantern/pixlantern.glb |
| Building finishes | textures/house/ contains floor1–9, roof1–9 and material-specific wall PNGs |
| Menu and typography | icons/ui/menu.png, icons/ui/town-actions.png, icons/ui/town-type.ttf and license files |

[art.rs](../../game/src/visuals/art/mod.rs) reads mesh pieces and builds equipment and loot visuals. [town_land.rs](../../game/src/world/land.rs) loads town kits. Check the direction, origin, hand contact and occlusion in motion. Preview thumbnails separately from world rendering. A shared studio scene previously leaked animal meshes onto unrelated thumbnails.

Models and mesh changes require Sculta. Ask before substituting another tool. For 2D art commands and texture UV checks see [AGENTS.md](../../AGENTS.md). Keep experiments under work/ with fresh output names. Never paste credentials into source, examples or notes.
## Hearth Workshop

Asset library → In-game library has an orbitable 3D state inspector. Filter by action or search Horse, Wall, Crate or Villager. Game poses come from workshop/motion.rs and workshop/people.rs. Workshop studies such as hits, generic drops and break-apart loops are illustrative only. No gameplay or source assets are modified. Separate Game systems tab indexes Rust declarations, related call names and tests.

Refresh after catalog or pose changes with the verified shared Hearth.exe --build --workshop-scenes. This snapshots the unscaled Build studio into HearthBuild/scenes.json using workshop/scenes.rs. Run python game/tools/workshop_index.py and the Workshop project's work/full-states.cjs then work/controls.cjs with Node. See the Workshop README for details. Check the scene export again if atlas indexes change.


Choose Meadow in the Collection dropdown for 30 scenery cards. Plants contains ten flowers and ten grass tufts. Rocks contains ten rock models. Thumbnails use Workshop icon rendering from the matching Sculta sources.

Asset library groups world objects and surfaces alongside outfits. Search common names or grass variants. Workshop startup copies missing game art without overwriting local files. Run python -B world_sync.py in Workshop for missing Sculta part exports and thumbnails. Kit-only groups download the full kit.

Before asset work use $hearth-reuse and run `python game/tools/reuse.py "item and components"` from the project root. Search both the live project and Workshop and inspect the closest matches before generating. Workshop lives in the workshop folder. Its Hearth game panel publishes optional files to HearthPack beside the active executable. Restart to load changes. See game/src/content/workshop/mod.rs and the Workshop README for slots and CLI examples.

Items → Studio 1–4 store stable slot names in maps. A slot represents a static one-cell prop across all maps. The same GLB renders in the icon atlas and town. Missing slots show the built-in crate, vase, chair or rock. Villager affects all town villagers and requires the six named joint groups. Grass, path and sand accept color PNGs. Restore built-in archives the override without changing saves.

## Workshop state workflow

Read [[Workshop acceptance]] before editing. The In-game library consolidates aliases without deleting source files. Wind, light, rain, snow, wear, repairs and pack variants use selectors inside the preview. Creature reactions, wheel failure, contact, opening and breakage are viewer demonstrations. The Rust export uses stable scene IDs. Refresh the snapshot after geometry changes and rerun the browser inventory after changing any preview logic.

The live source is view-source.txt in workshop. The last integration used work/stateviewer/upgrade.py and install.py at the game root. Those are historical assembly scripts with old UI inputs. Start future edits from the current live files to avoid reverting concurrent changes. Browser scripts live under the Workshop project's work directory, alongside its esbuild, Three.js and Playwright dependencies.
