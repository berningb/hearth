# Reference workflow



[[Reuse library]] Â· [[Workshop acceptance]] Â· [[Asset catalog]]



## Native Library



The Obsidian vault owns the live Library folder. game/workshop holds the command-line tools, and game/workshop/library is a Windows junction to that same folder. The legacy HearthWorkshop junction points at workshop for compatibility. Workshop/ prefixes are saved IDs. Keep these stable across folder changes. The game builds cards from the live atlas, groups aliases and reads the exported state labels plus vault controls. Select an animation or state to preview it. Select again to restart. People and animals use joint poses and local tracks. Staged examples include prop damage, weather and some creature reactions. Variant controls change the isolated preview. Details groups the states by motion and shows original clip sources below gameplay fields. Keep raw data syntax out of this view. Check narrow cards with long paths and enlarged text. Previewing has no effect on saves or gameplay.



## Reference sheets

Open a Library card and select Sheet. Use the wheel to zoom toward the pointer, drag to pan, Fit to reset, and Escape to return. Previous and Next follow the filtered list. Nested models also have sheets. Open them from Variants or search.

The 3200 × 2200 PNGs in Library/HearthBuild/Sheets are static references keyed by card ID. They show the default studio mesh, including staged assemblies, with +Z as front. Measurements describe model bounds in centimetres. The palette shows up to seven base colors. Terrain uses sampled tile colors. These renders do not simulate gameplay lighting, animations or material effects.

To refresh from the shared root, set CARGO_HOME and RUSTUP_HOME as in game/tools/verify.ps1. Compile game/sheet_raster.rs with rustc --edition 2024 --crate-type cdylib -O -o game/work/sheet_raster.dll. Set HEARTH_SHEET_EXPORT to a fresh absolute work directory and run the verified game with --test-menu --library Workshop/Game/assets/hen --test-sheet in that directory. Clear the variable after export. Run python game/tools/library_sheets.py EXPORT STAGING then run the registered sheet-audit tool with EXPORT/cards.json and STAGING. Check the renders before copying the PNGs and index.json into Library/HearthBuild/Sheets. Changing the Library tabs can break coordinate-based menu replays. Test Details and Sheet at 1280 × 780 and 800 × 540 using the current UI scale.

## Find and reuse



Start from the Reuse library. Search by game ID, label or part. A related result is a candidate, not confirmation of a match. Compare scale, silhouette, rig and game load site before choosing a source. Preserve the original when making a variant in Sculta.



Open [[Motion library]] and choose an asset. Windows opens Hearth with the selected card and state. In Obsidian editing mode, use Ctrl+click. The selected action starts in the preview pane. Workshop studies describe staged motions. Gameplay may differ.



## Live game edits



Hearth watches this vault’s Library and Catalog folders on Windows. Save a file and allow one short pause for the editor to finish writing. No publish step or restart is needed. The game reads the files even when Obsidian is closed.



- Add or replace a compatible, self-contained Hearth GLB in the matching Library subject folder, such as Characters/Goblin or Creatures/hen. Keep the GLB and Sculta source together. Existing Workshop/Game/assets IDs stay in Library/stable-ids.json. A new file without that map uses its relative path as the Workshop ID. Remove the GLB to remove the imported model from Build and Library.

- Edit the matching note in Catalog/Assets below the editable marker. Add a line like `Hearth name:: Copper kettle` to override its display name. Words in the editable section are searchable in the game Library. Add `Hearth enabled:: false` to hide a reviewed asset and its aliases. Remove that line to restore it. Deleting a reviewed note also hides the entry. Restore the original note to recover it. Avoid changing the generated Game ID.

- Edit Library/Game/cards.json for imported model categories, Game/templates.json for supported runtime fields and Game/motion for compatible resident clips. Asset states.json controls reviewed aliases, state labels and selectors. Sync updates reference pages and search checks, independently of the live game.

- Editing a Sculta source requires exporting the GLB. Native rig and kit replacements must keep the named nodes in order. Core game systems still use compiled fallback art for required kits, and some specialized renderers use embedded art. Removing a card does not erase saves, recipes or built-in behavior. New gameplay logic and rig types require code.



If an open card or placed model stays stale, check the vault path and ID, then the model validation result. Changes must invalidate the Build pages, atlas, open preview and town prop cache together. Regression covers add, replace, hide, restore and remove with the game running.



## Where to edit



- **Obsidian** owns the reviewed identity, expected states, aliases, selectors and source checksums in [Asset states.json](<Asset states.json>). This is a reviewed contract. Never populate it by copying test output. Each asset note has an editable area below the boundary for fitting advice, alternate search terms and links. Save and sync the reference index to refresh search.

- **Vault Library** owns exported models and local tracks. Game code owns action implementations and preview logic. Register changes using [[Workshop acceptance]]. Renaming a note cannot change a model. Do not publish an existing slot to resolve a reference warning.

- **Generated reference blocks** show the actual source links, category, preview links and controls. Leave the comments intact. Unexpected edits to managed content are reported and preserved. Old or unmapped records remain for review. When a contract record needs removal, preserve authored notes before retiring it.



## Naming



Keep each existing game ID exactly as registered. The display name may differ. For example, [[H-hare-593a88b9|Rabbit]] has the game ID `Hare`. File names use `H-<lowercase-dashed-id>-<eight-hex-digits>.md`. The suffix comes from the original ID and keeps similar names distinct. Do not rename these files by hand. New game IDs should use stable descriptive names and keep earlier references as aliases. A pose, finish or animation belongs on the same record when it is a state of that asset.



## Incremental checks



[[Frog memory]] Â· [[Dependency map]] Â· [[Frog log]]



Project resume and local asset searches refresh the dependency index. Local asset files, game code and vault edits invalidate affected records. Browser coverage and approvals are retired.



Use `python game/tools/hearth_refs.py impact motion:courser` to see which records depend on a clip. Code references come from literal names and enum references. Computed relationships may need separate inspection. Querying a file shows recorded dependencies, not a complete runtime call graph.



Use `python game/tools/hearth_refs.py check --full` to compare the cache with a fresh full scan. Use `python game/tools/hearth_refs.py sync --full` to rebuild after fixing a discrepancy. Check appearance directly in Hearth after changing a preview.



## Check locally



From the Hearth project root, run these commands as needed.



```powershell

python game/tools/hearth_refs.py search "rabbit fur hop"

python game/tools/hearth_refs.py sync

python game/tools/hearth_refs.py check

```



The checker opens no model. A clean result prints one line and exits with code 0. A difference exits with code 1 and lists affected records. Search refreshes the local index first. The Windows handler opens registered links in Hearth. Resolve differences in the owning source. Keep reviewed IDs and aliases stable. Inspect any conflicts before merging. The local index under %LOCALAPPDATA%\HearthReferences is disposable.



## Offline motion review



Hero, villager, and most animal motion stays in pose code. Keep experimental rig studies out of the live asset folders. Use the global model-pipeline skill for intake and local motion review.



