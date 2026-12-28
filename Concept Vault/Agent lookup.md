# Agent lookup
[[Start Here]] · [[Frog routing]] · [[Skill index]] · [[Token audit]]

From the project root, run one command with a short phrase. It scans the notes locally and prints at most six snippets. Open the best match or use Obsidian quick switcher (Ctrl+O).

```powershell
python game/tools/handbook.py ladder
python game/tools/handbook.py armor durability
python game/tools/handbook.py roof_sections
```

| Question | Go directly to |
|---|---|
| What owns this behavior? | [[Source map]] or [[Runtime order]] |
| What does a click or shortcut do? | [[Interface guide]] |
| Which ID, footprint or variant? | [[Asset catalog]] or [[Props and scenery]] |
| Which resident, need or action? | [[Character guide]] |
| Which file had the old implementation? | [[Web crosswalk]] |
| Which asset supplies this model? | [[Art files]] |
| What must survive reload? | [[Save format]] |
| What changed recently? | [[Current handoff]] |
| Where is a specific symbol or test? | Search [[Native modules]] or [[Regression tests]] by name |

## Cheap handoff
Run `python game/tools/handbook.py --resume "topic"` once per new assignment. The compact view prefers the verified build, up to five recent records for pending chats and up to three topic matches. Use --resume --full for the entire handoff and checkpoint history, including Progress/Archive. A working record may be stale. Check batch status before assuming a ready record has shipped. Clearing a reconciled checkpoint archives it. Progress changes do not invalidate the reference catalog. Explicit catalog sync and check hash all tracked inputs.

For a change, substitute the active role and a short, non-sensitive summary. Each role has one replaceable note under Progress. Only one writer per role at a time. Use Lead for solo work.

```powershell
python game/tools/handbook.py --checkpoint Riggs working "Inspect upstairs path | town_nav.rs | test inn"
python game/tools/handbook.py --checkpoint Riggs blocked "Missing repro map | need seed and floor"
python game/tools/handbook.py --checkpoint Riggs ready "Fixed landing | route test passed | combined replay pending"
# Lead only, once the result is reflected in the chapter and handoff
python game/tools/handbook.py --clear Riggs
```

The lead keeps [[Current handoff]] short with the goal, completed work, exact verification, unresolved issues and next action. If interrupted, leave the pending notes intact. These records capture decisions and work status. They do not replay conversations, unsaved editor state or live processes.

Send one issue, one note path, ownership boundaries and a concrete check. A useful starting brief is “Fix the upper landing in town_nav.rs. Read Indoor routes and direct control. Check a rotated two-storey inn with a bed upstairs. Preserve existing edits. Report the failing case and the test result.”

## Maintain the book
After Rust symbols or tests change, run `python game/tools/handbook.py --refresh --check`. Only the two generated pages in Reference are regenerated. Use `--check` alone after prose edits. The checker covers local files and page links, excluding heading validation and external URLs. Update the one affected topic and [[Current handoff]]. Keep all session logs outside the vault.

## Active Hearth specialists

See [automatic team routing](../AGENTS.md#automatic-hearth-team) for current ownership. Frog names remain historical checkpoint keys.
