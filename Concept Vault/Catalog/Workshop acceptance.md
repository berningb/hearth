# Workshop acceptance

**Historical workflow**. Hearth now loads local files directly. Browser coverage and acceptance approvals are retired. Inspect add-ons through the Library in Hearth. Keep stable IDs, aliases and state metadata in [[Reference workflow]]. Earlier review records below are retained for reference.

[[Reuse library]] | [[Reference workflow]] | [[Asset catalog]] · [[Verification]] · [[Art files]] · [[Crafting and recipes]]

The Obsidian [[Reuse library]] is the central record of accepted assets and reuse guidance. See [[Reference workflow]]. The Hearth Workshop **In-game library** supplies the actual preview inventory for each distinct game asset. A card represents one usable object, creature, fixture or outfit. [Asset states.json](<Asset states.json>) records the accepted IDs, source aliases, expected state names, required playback and selectors for those cards. The live game determines which actions work in play. Label illustrative Workshop actions separately.

## Before creating anything

1. Run `python game/tools/handbook.py --resume workshop` and `python game/tools/reuse.py "item material parts"`. Search synonyms, rig names, related components, Workshop files and the live load site. Compare source hashes and rendered silhouettes.
2. Reuse the stable ID when a match exists. A second folder, new export, palette, damage level, season, held pose or attachment loadout normally belongs under the same card. Preserve old IDs as aliases for existing saves. Keep the source files intact. Keep separate gameplay identities when the same geometry has different rules, such as Chest and Jewelry box.
3. Write down the applicable actions, entry and exit conditions, persistent state, supported gear, recipe or acquisition path and physics. For a new visual state, name its owning asset. Use Sculta for any new or changed 3D artwork.
4. Put editable source, game art and Workshop references in their proper places. Register any new key in the game catalog and the Workshop. Give a combined source kit individual previews for each usable part. Keep combined source kits internal.

## Required coverage by behavior

| Asset | Check in the library and in play where supported |
|---|---|
| Portable props and tools | Placed, carried or equipped, release, first contact, bounce and final dropped pose. Damage should follow the item's construction. A blade snaps away from the grip. No generic explosion for clothing or living things. |
| Containers and carts | Closed, opening, open, closing, drawers and relevant empty or loaded states. Show wheel failure and its result for each axle. Keep the body and intact hardware connected. |
| Lamps, torches and plants | Lit and unlit for lights. Check wind strength, direction and precipitation on flame and foliage. Keep stems rooted. |
| Creatures | Idle, travel, hit and recovery, collapse and grounded endpoint, sleep with visible Zs. Add species actions such as riding, grazing, jumping, hauling, swimming, land flop and splash return where applicable. |
| Clothing and packs | Outfit alone and on a wearer. Test movement, applicable wound locations, visible tears, bleeding, stitch repairs and each legal attachment combination. Test a pack alone and worn. |
| Architecture | Applicable corner, finish, cutaway, opening, door, shutter, window, damage and repair states. Preserve working colliders and openings. |
| Static components and effects | Assign an owner or give a specific static reason. Check source, thumbnail, scale, material, pivots and view framing. Link non-model assets to their owning record and production path. |

## Existing asset review

All 484 existing cards now have source findings, captured preview evidence and individual review drafts. Use Attributes & conditions on a card for source findings. Compare poses & light samples visible dimensions and replays compatible actions. Physics clearance and acquisition still require game evidence. Large swim bounds can come from the water backdrop. Exclude background water from the measurement and recheck Ashfall against its runtime body. Review a placed item and an equipped item separately.

## Completion gate

Hearth loads local Workshop files directly. Browser coverage and acceptance receipts are retired. A stale Obsidian index still needs hearth_refs.py sync, then check again.

- Use one entry per visible ID in Asset states.json. Prefix timed labels with `+`. Record the complete selector options under `controls`, secondary source keys under `aliases`, and the model file's SHA-256 where applicable. A still-only asset needs `staticReason`. Review each change against gameplay first. Never regenerate requirements from the latest test results to make a failure disappear.
- The Rust studio exports scenes by stable key. After changes to geometry, poses or card mappings, verify the shared build and run game/target/release/hearth-trials.exe with `--build --workshop-scenes`. Wait for the exported scenes and catalog. Never use a thumbnail offset from another snapshot.
- In the Workshop project work directory run `node full-states.cjs` and `node controls.cjs`. The first captures actual cards, aliases, playable labels and options in HearthBuild. It does not approve them. Rebuild the function index with `python game/tools/workshop_index.py` after Rust declaration changes.
- Inspect relevant frames before contact, at contact, at the motion extreme and at rest. Scrub in both directions, switch states and orbit. Check that lighting, particles, attachments and clothing visibility reset. Verify the in-game interaction, inventory, crafting, physics and persistence requirements in AGENTS.md. A passing browser run cannot establish those behaviors.
- Run `python game/tools/workshop_check.py` and `python game/tools/handbook.py --check` at the game root. Fix failures in the source and rerun the checks. Record the verified result and remaining gaps in [[Current handoff]]. The checked-in requirements describe reviewed coverage. Discovery of an unlisted gameplay behavior requires updating the card and its requirements together.


## Regression tests

Run `python game/tools/test_workshop_check.py` for the installed library and a deliberately corrupted in-memory fixture. The latter must report errors. This test leaves real assets unchanged. A healthy library reports zero issues when running the validator normally.

## Motion preflight and migration

Search the local registry, current game use and compatible parts before creating motion. Check the trigger, support or grip, contact, release, recovery, final state and actual game outcome. Look up unfamiliar interactions in a public reference using generic object terms. Keep suggestions distinct from gameplay and authored clips.

In Workshop, open Asset checks → Motion checks. Inspect actions, ideas, references and unresolved classifications. Use Rig & Animations → Use similar setup for compatible imports. Check the shape, role and attachment points before transfer. Unknown items remain still until identified. A file name alone cannot validate a skeleton. The Studio slots are replaceable, so inspect what is currently assigned.

Run ./verify-motion.ps1 in the Workshop work directory before accepting a changed motion. It runs motion-check.cjs, full-states.cjs and controls.cjs. Inspect motion-results.json and relevant frames. Check ground support, continuity during reverse scrubbing, change of pose and stable endpoints. Confirm the visible intent manually. Keep the reviewed state contract independent. Follow the remaining registry checks above.
## People placement
When a People card appears as scenery, check the resolved People group and the Resident template together. Human variants retain resident_card while using Villager simulation. Goblin retains species defaults. Decor is exempt. Run people_keep_card_and_control_after_reload and LiveTemplates.test_people for category changes.
