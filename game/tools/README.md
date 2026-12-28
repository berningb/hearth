# Tools

Project utilities for Hearth. Run them from the project root unless a script says otherwise.

## Check and release

- `handbook.py` resumes notes, writes checkpoints, and refreshes generated references.
- `verify.ps1` fingerprints inputs, builds, and optionally runs tests or replays.
- `dev_check.py` shares a compile-only check across chats.
- `batch.py` coordinates one combined release.
- `package.ps1` installs the verified `Hearth.exe`.
- `verify_cargo.py` waits for Cargo and hashes game inputs.

## Catalog and Workshop

- `hearth_refs.py` searches, syncs, and checks the vault catalog.
- `hearth_delta.py` tracks catalog dependency changes.
- `reuse.py` finds live and Workshop matches before new content.
- `workshop_check.py` validates Workshop requirements.
- `workshop_index.py` rebuilds the Workshop function index.
- `library_sheets.py` renders library sheets with `game/work/sheet_raster.dll`.

## Play and review

- `playtest.ps1` launches a local play session.
- `review-frames.ps1` builds a contact sheet from capture frames.
- `hearth_open.py` and `hearth_watch.py` open or watch local references.
- `usage.py` summarizes local agent usage.

## Tests

- `test_batch.py`, `test_hearth_delta.py`, `test_workflow.py`, and `test_workshop_check.py` cover the matching tools.
