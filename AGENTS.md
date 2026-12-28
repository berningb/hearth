# Hearth continuity

## Test catalog is opt-in

Do not open or run the Hearth test catalog, Tests menu, feature tour, or replay collection unless the user explicitly requests it. This includes --tests-menu-review. Routine changes use source checks and compilation only. Never run the Rust test suite, filtered tests, or visual tests unless the user explicitly requests them. “Run tests” means -Suite Unit. Visual replays require a separate explicit visual request. Batch Build compiles only. Keep the shared batch, installation and hash checks.

## Mandatory Workshop asset registration

The native Library screen, Workshop browser, browser coverage, release snapshots and Workshop approval checks are retired. Preserve local authoring files, existing review history, canonical IDs and aliases. Track states and selectors in Concept Vault/Catalog/Asset states.json. Use the project memory and dependency map. Search with `python game/tools/hearth_refs.py search "terms"` and run sync and check after catalog changes. Record staged examples separately from runtime behavior. Keep standard game verification and file format safeguards.

Every fresh Hearth chat and assigned specialist starts from the project root with `python game/tools/handbook.py --resume "topic"` using a short task keyword. For "continue", use --resume alone. Read the matching section and verify against current code. Respect the latest user request. Avoid loading the full vault or earlier chats.

For changes, run `python game/tools/handbook.py --checkpoint Patch working "Goal | file or symbol | next check"` using your own role (Lead for parent). Replace it at meaningful milestones, before a pause or when blocked. Finish with status ready or blocked, actual test result and next step. Keep summaries under 320 characters without secrets or logs. Skip writes for read-only tasks. Update the relevant chapter in place when behavior changes.

## One Hearth game across chats

Use this shared game for all game features. Each parent chat runs `python game/tools/batch.py begin` before editing game inputs, including before delegating edits. Repeat begin before resuming edits after ready. The ID comes from CODEX_THREAD_ID. Keep specialists under their parent registration. Skip registration for read-only work and changes outside the game build. Use separate file or symbol ownership. Preserve concurrent edits. Do focused checks that can run independently. Leave shared Rust tests, release builds and installation to the batch. Use `python game/tools/dev_check.py` for routine full-game compile checks. Concurrent checks share success only for matching inputs. See [[Verification]] for focused crate checks and incremental builds.

After all writers in that chat finish and focused checks pass, run `python game/tools/batch.py ready` once. If deferred, report pending combined verification and finish immediately without polling or rebuilding. Only the last ready chat runs the combined Build suite and main package automatically. Record the resulting installation in the shared handoff once. If incomplete, use `python game/tools/batch.py blocked` and record the reason. See Concept Vault/Verification.md for recovery.

Confirm the installed hash matches the verified build. Launch the shared `Hearth.exe` with `--build` when requested. Keep the single Hearth Settlement shortcut beside it. Never copy the game or create a launcher in the current chat's output directory. If verification or installation fails, keep the existing installation and resolve the failure. Only use `-SeparateExport -OutputDirectory` for an explicit user request for a separate copy. Internal Cargo artifacts stay under target. Hearth Workshop remains separate.

## Local content

Hearth reads local Workshop files directly at launch. No browser, acceptance receipts or release activation are required. JSON authoring jobs remain available through game/workshop/workshop.py.

## Current file layout

Keep the layout that is already in place. Put every new file in the matching existing folder. Do not dump models, icons, notes, scripts, captures, or copies at the project root, `game/src`, `game/assets`, or `Concept Vault/Library`. Do not recreate flat dumps such as `Library/Game/assets` or loose files beside grouped folders. Do not invent a new top-level folder unless the user asks for one.

Project root holds `game`, `Concept Vault`, and `Concept Art`. Game code lives in the existing `game/src` modules. `game/src` itself keeps only `main.rs` and `README.md`. Top-level source folders are `colony`, `combat`, `content`, `editor`, `entities`, `items`, `ui`, `visuals`, and `world`. Tools stay in `game/tools`. Temporary experiments, logs, and one-off scripts stay in `game/work` or `target`. Cargo artifacts stay under `target`.

`game/assets` is grouped by media type, then by subject. Packed models go in `game/assets/models/<subject>/<item>/` with the GLB, Sculta source, and animation data together. Subjects are `characters`, `creatures`, `fishing`, `equipment`, `forage`, `food`, `furnishings`, `buildings`, `construction`, `terrain`, `transport`, `kits`, `effects`, and `meadow`. Icons stay in `game/assets/icons`, with new painted item art in `icons/painted/custom`. Audio stays in `game/assets/audio`. Textures stay in `game/assets/textures` or `textures/house`. See `game/assets/README.md`.

The vault Library uses the same subjects with capital folder names: `Characters/Goblin`, `Characters/Human characters`, `Creatures`, `Fishing/catches`, `Fishing/gear`, and the matching Buildings, Construction, Equipment, Forage, Food, Furnishings, Terrain, Transport, Kits, Effects, Meadow, Textures, and Icons folders. Keep each model’s GLB, Sculta source, and animation together. Existing Workshop IDs stay in `Library/stable-ids.json`. `game/workshop/library` is a junction to that Library. Vault notes stay in the existing Concept Vault chapters. See [[Art files]].

## Keep Hearth context small

- At a feature boundary, write the verified state and next action to the vault. A new chat can resume from it. If the user continues here, stay in this chat and use a targeted lookup. Use --resume --full only when needed.
- Use the Codex specialists only for independent work. The lead owns shared checkpoints, packaging and live app control. Existing handbook role names are compatibility keys only. Include the project path, task, owned files and note, constraints, and one acceptance check. Pass relevant attachments explicitly. Reuse the same owner for follow-ups. Request a short result with evidence and unresolved issues.
- Batch related searches. Prefer symbol locations and narrow excerpts, about 400 tokens per routine inspection. Expand when evidence requires it. Keep raw logs in game/work/ or target/, use compact.py for long logs, and check exit codes. Automate repetitive work locally. For frame sequences start with ./game/tools/review-frames.ps1 -Frames "game/vault*.png" using the relevant capture pattern, then inspect important frames at full size.
- Lead coordinates shared interfaces and combined verification. Use focused checks during iteration and batch.py for combined releases. Keep rendered Town, Menu and Yard replays and screenshot exports opt-in. Skip the feature tour for routine changes. Keep updates concise. Measure only when useful with python game/tools/usage.py. See [[Token audit]] in the vault.

At combined release, reconcile pending records against files, update [Current handoff](<Concept Vault/Current handoff.md>) with verified state and open work, then --clear only integrated roles. Run `python game/tools/handbook.py --check` (add --refresh after Rust symbol or test changes). See [Agent lookup](Concept%20Vault/Agent%20lookup.md) and [Verification](Concept%20Vault/Verification.md).

## Required asset physics

Every world asset needs explicit physics behavior before shipping. Solid objects must block walking and navigation at their actual position, orientation, scale and height. Include movable, spawned and loaded assets outside the static map cache. Keep colliders synchronized through movement and state changes. Model support surfaces and openings appropriately. Document intentional pass-through elements such as grass, rugs and effects in the catalog. Test contact, clearance, rotation, relocation and interaction access as applicable. A visual mesh or picking hitbox alone is insufficient. Include collision regressions in the opt-in Unit suite.

# Hearth artwork

Follow global creative direction. Choose modeling tools freely while preserving editable sources and runtime compatibility. Capture focused visual evidence for artwork changes.

Art specialists can run these installed CLIs headlessly for 2D illustration and texture work. Use PowerShell from the project root. Keep experiments under game/work/ and preserve the original artwork. Use fresh output paths for each run.

## VectorCraft

For heraldry, icons and vector illustrations, retain the editable source and check the raster export at game size. These commands use the shield example in game/work/pix-test.

```powershell
$vector = 'C:/Program Files/ArtCraft/VectorCraft/vectorcraft-cli.exe'
& $vector --safe-mode convert game/work/pix-test/shield.svg game/work/crest.vectorcraft
& $vector --safe-mode convert game/work/crest.vectorcraft game/work/crest.png --width 256
```

## PhotoCraft

For raster documents, layers, format conversion and batch work, inspect the input with info and use commands to check engine parameters before running actions.

```powershell
$photo = 'C:/Program Files/ArtCraft/PhotoCraft/photocraft-cli.exe'
& $photo info game/work/pix-test/shield.png
& $photo convert game/work/pix-test/shield.png game/work/crest.pcraft
& $photo convert game/work/crest.pcraft game/work/crest-preview.png
```

## TextureCraft

Use existing Sculta assets as read-only inputs for UV inspection and texture map export. Check the UV report first. If uvsGenerated is true, the exported maps rely on temporary UVs and cannot be assumed to match the original GLB. Verify mesh and UV changes against the exported asset. Inspect each texture set before using it in Hearth.

```powershell
$texture = 'C:/Program Files/TextureCraft/texturecraft-cli.exe'
& $texture --no-prefs --threads 2 info game/work/stovekit.glb
& $texture --no-prefs --threads 2 export game/work/stovekit.glb game/work/test-maps --size 128
```

Texture export accepts powers of two from 128 to 8192. Start small because each material can produce several maps. The stove example produces 110 files.
## Search before creating Hearth content

Use the installed $hearth-reuse skill for every asset or content task. Before making anything new, run `python game/tools/reuse.py "item material parts"` from this root for each distinct item. Check the live game and Workshop matches, reuse compatible assets when they fit the visual brief and create original work when needed. If the helper fails, check game/assets, the Workshop library and Concept Vault/Catalog directly. Register reusable additions in the library and keep originals intact. This applies to assigned workers too.

## Crafting requirement for every new asset
Apply this to every new Hearth asset, including Workshop imports, variants, furniture, structures, gear, containers and decorations. Record its recipe ID and role in the asset record before marking it complete. See [[Crafting and recipes]] in Concept Vault.
- Every manufactured item and player-placeable asset must have a working survival recipe or construction recipe that produces it. Specify input IDs and quantities, tools and station, output ID and amount, and initial condition or container state. Use order-independent combinations with no crafting grid. The crafting book must show each model, its cost, owned and missing amounts, and availability even when the player cannot craft it. Select the desired output explicitly when different recipes share ingredients. Register the recipe in game/src/colony/pack/book.rs (RECIPES) using the inventory ID or exact prop key. Test the book entry, preview tile, costs, result and any shortcut that produces it. A design note alone is insufficient.
- Gathered resources, food, salvage, fauna and other natural sources must supply an obtainable ingredient or processing recipe. Record the acquisition path and downstream recipe. Purely visual components, alternate skins, animations and effects must reference the owning asset's recipe or production chain. Do not require crafting a living creature or a texture.
- Verify a reachable starting path, correct costs and outputs, missing ingredients, capacity failures without loss or duplication, and save/reload. Include bag and Nearby inputs where supported. Free editor placement is separate from survival acquisition. Track older gaps explicitly.

## Painted icon requirement for every new item
When adding any inventory item, craft output, buildable or Workshop item, automatically run `python game/tools/hearth_refs.py sync` after registration. Exact catalog matches are packed automatically. For every missing key use $imagegen without waiting for a reminder. Reference `game/assets/icons/painted/catalog/catalog-524.png` and the closest original png/ tiles. Show the complete item in three-quarter view, warm matte faceted shading, beveled edges, transparent square, clear margins, no text or frame. Save to the reported custom/ path. Never add new entries to legacy-keys.json or substitute a tool or model preview. Sync again, inspect at 44 and 64 pixels and run hearth_refs.py check. See [[Inventory PNG catalog]].

## Gameplay item completion checklist
Apply to every new or changed Hearth gameplay item, including Workshop imports. Classify scenery and fixtures explicitly. A fixture needs its intended world interaction. A portable item is complete only when all applicable checks pass.
- Search for reusable assets first. Register a stable catalog ID, inspect text, icon, world appearance, held or worn appearance where relevant, stack policy, storage and equipment rules.
- Provide a normal acquisition route and at least one working use beyond moving or inspecting it. A tested crafting ingredient counts.
- Verify Nearby discovery, pickup, move, split or merge, drop and recovery, full-pack refusal, supported storage and body loot. Preserve quantity and condition through death and save/reload.
- Add catalog validation and gameplay tests. Check the interaction in game and update the inventory chapter and reusable asset record. Document exceptions and outstanding checks explicitly.

## Automatic Hearth team

For Hearth and Workshop tasks automatically choose specialists by the table below. No user invocation needed. Applies to lead only. User directs creative decisions. Lead owns production, coordination, integration, live app, combined verification and release. These roles supersede historical Frog routing. Keep existing handbook checkpoint keys.

Skip delegation for tiny fixes and dependent steps. For substantial tasks start with one matching specialist. Use up to five concurrent subagents per session when independent work benefits. Assign separate write ownership, agree on shared interfaces before edits and reserve shared files for the lead. For cross-system features include independent risk or regression checks when useful. Reuse owners. Never start the whole roster. If custom types are unavailable use the fallback type with the specialist name and brief from its profile under ~/.codex/agents. Use gameplay or worker for edits when fallback is read-only. Include exact shared root, files, chapter, scope, reuse matches and acceptance check. No nested delegation. Record verified lessons in the relevant existing chapter.

| Agent | Trigger | Fallback |
| --- | --- | --- |
| hearth_crown | Game design, scope, progression and balance | trace |
| hearth_forge | Rust/Bevy architecture, performance, tools and persistence | tooling |
| hearth_mind | Villager AI, jobs, schedules and navigation | gameplay |
| hearth_blade | Combat, wounds, survival, enemies and raids | gameplay |
| hearth_ledger | Inventory, crafting, storage and economy | gameplay |
| hearth_mason | Terrain, construction, placement and collisions | gameplay |
| hearth_wild | Fishing, wildlife, ecology and animal behavior | gameplay |
| hearth_canvas | Art direction, models, materials, lighting and effects | visual_review |
| hearth_motion | Animation, rigs, poses and interaction timing | motion |
| hearth_glass | Interface, feedback, controls and accessibility | visual_review |
| hearth_echo | Audio, ambience and music | media |
| hearth_sentinel | Regression testing, save compatibility and independent QA | regression |

## Complete gameplay features

### Selected villager right-click jobs

Every new or changed villager job and every new target that supports work must ship with the shared right-click menu in the same change. This includes new variants, interactive assets, resources, animals, stations, blueprints and terrain work. Select a villager, right-click the actual target and choose a clear action. For example, right-click a visible fish and choose **Fish here** to assign that exact catch to the selected villager.

- Reuse the existing job and target eligibility rules. Route object work through `work` in `game/src/colony/mod.rs` and `Job::menu_entry` in `game/src/colony/context.rs`. For other sources, wire picking in `game/src/editor/controls.rs`, discovery in `context::options` and assignment in `context::issue`. Use the shared `game/src/ui/settlement_ui/work_menu.rs` popup. Keep action, target, command and designation matches exhaustive. Explicitly explain actions that have no player-selectable target or are automatic follow-up steps.
- Show relevant choices and explain blocked work. Recheck the exact target, supplies, skills, equipment, reservations and route before replacing work. Preserve inventory, costs, cancellation, normal schedules and permanent priorities. Keep existing ground movement and camera controls.
- Include a regression proving the menu offers the job, the selected villager receives it for the clicked target, and unavailable or stale targets fail safely. Verify completion and inspect the interaction in game for new picking paths. See `Concept Vault/Verification.md`.

- For villager jobs requiring carried tools or consumables, use the shared trip planner in `game/src/colony/jobs/tools.rs`. Check the whole trip before assignment, visit reachable storage for missing supplies, and recheck stock on arrival. Cover both direct and scheduled jobs. Include the applicable Work priority and pawn skill.

For a new gameplay activity, include its normal acquisition and costs, inventory and save behavior, player controls, meaningful feedback, tools and animation, and autonomous villager behavior where applicable. Check existing systems before creating new ones. Include a fitting skill challenge when the activity calls for one. Verify the full loop, interruptions, and failure cases. Report remaining gaps explicitly. Respect narrower requests.
