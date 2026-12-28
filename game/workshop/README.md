# Hearth Workshop

Workshop tools search, import, and publish local assets. The game reads `Concept Vault/Library` at launch.

This folder holds the local Workshop command-line tools. `library` is a shortcut to `Concept Vault/Library`. Use `python workshop.py --help` to list tools. Pass a JSON job with `--job path/to/job.json` or pipe JSON with `--job -`. Run `python world_sync.py` to copy missing game assets and rebuild missing kit part exports.

```powershell
'{"q":"timber crate"}' | python workshop.py reuse --job -
'{"q":"lantern"}' | python workshop.py library --job -
python workshop.py import --input 'C:/path/to/model.glb'
python workshop.py template-catalog
python workshop.py game
```

Use Sculta for 3D modeling. Reference assets and authoring outputs are in `library`.

## Game overrides

Publish a Workshop model or texture by selecting the slot and library path in a JSON job. Restart Hearth to see changes. Slots apply across all maps. Replacing one changes the appearance of existing placements. Reset restores the built-in asset. Previous files are saved in `HearthPack/History` next to `Hearth.exe`.

```powershell
'{"slot":"studio1","file":"library/Parts/lantern/lantern.glb"}' | python workshop.py publish --job -
'{"slot":"studio1","reset":true}' | python workshop.py publish --job -
```

Set `HEARTH_EXE` to point the authoring tools at a different build or `HEARTH_PROJECT` to point at a different game folder.
