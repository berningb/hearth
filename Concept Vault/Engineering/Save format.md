# Save format
[[Towns and saves]] · [[Runtime order]] · [[Character guide]]

## Map JSON
[Map, Tile and Object](../../game/src/world/map.rs) derive Serde. Map carries name, slot, optional seed, colony, drops, hearth_version, size, tiles and objects. The tiles vector is row-major. For an even size S, coordinates run from −S/2 through S/2 − 1. The tile index is (z + S/2) × S + (x + S/2). Map::tile clamps reads, so use inside for boundary checks.

Tile stores kind, height, depth and tint. Object holds kind, position, width/depth, yaw, diagonal flag, elevation, group, level, missing cells, decor flag, smoke, post visibility and finish overrides. A person and work order are optional. See [[Roof and wall finishes]] for local keys. Cloning a building must keep related objects together with a fresh group ID.

## Loader limits
[editor.rs](../../game/src/editor/mod.rs) read_map rejects files over 32 MiB. Validate before experimenting with an exported copy.

- Even map size 16–200, exactly size² tiles. Height −12…32, depth 0…44.
- Object width and depth 1–128. Both footprint extrema inside the map. Level 0–15, yaw 0–3.
- Color index below 9, roof style below 6, smoke below 4, finish below 12. Optional floor and roof finishes below 9.
- Corner coordinates local to the footprint, side 0–3 and style 1 or 2. Group below half the maximum u64.
- Missing version defaults to zero and triggers stove migration. Add defaults for new fields and test old JSON before replacing saves.

## Ownership and timing
Dirty maps write slot zero on the timer, menu, mode exit or shutdown. The timer resets to one second. Automated testing bypasses normal autosave. Check the named slot separately when testing switching.

[stash.rs](../../game/src/combat/stash.rs) uses a separate arena Snapshot with three loot bins, 26 bag entries, arrow and bandage counts, 20 wear entries, five armor durability values and selected slot. It does not capture the running wave. For item loss, identify which snapshot should own the item before debugging the UI.
