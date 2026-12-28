# Frog routing
[[Skill index]] · [[Verification]] · [[Current handoff]]

All seven roles use the project startup and progress routine in [[Agent lookup]]. Each owns its own checkpoint and assigned chapter. The lead alone merges the shared handoff. For read-only reviews, report findings to the lead without changing files.

Use local Qwen frogs only. All seven profiles use [[Reference workflow]] to check reuse before new work. Include the project path, specific task, owned files and chapter, constraints and one acceptance test. Include any relevant image paths in the brief. For parallel work agree shared fields and system ordering first. Reuse a worker for its own follow-up.

| Frog | First files | Recent assignment |
| --- | --- | --- |
| Patch | editor.rs, town_player.rs, town_pack.rs | Possession and inventory integration |
| Riggs | town_nav.rs, town_land.rs, town_buildings.rs, art.rs | Rigging, indoor routes, sleep pose |
| Palette | town_ui.rs, town_maps.rs, editor.rs | Surfaces, handles, selection and maps |
| Pix | assets/, work/pix*.js, town_finish.wgsl | Pixel materials and glow |
| Gauge | verify.ps1, tests beside feature | Independent QA |
| Scout | work/ and source references | Compare a missing behavior |
| Quill | README and this vault | Handoff and documentation |

## Assignment template
> Goal and one concrete example. You own [files or functions]. Read [one note] and [symbols]. Keep existing edits. Reuse existing 3D assets. Follow AGENTS.md for any modeling. Parent handles the final build. Report changes, tests, blockers and one remaining limitation in under 100 words.

Use [[Frog memory]] and [[Dependency map]] for local checks. The runner controls the desktop indicators. Avoid duplicate cargo builds. Each worker should use one targeted test where useful. One integrator checks the combined build.

## Review and repair

Use [[Frog memory#Tested repair lessons]] for repeat failures. Codex chooses tasks and suggests roles. Selected nonsensitive Hearth draft tasks may use Grok as a separate coordinator through hearth_lead.py. Grok can choose a local role and flag a checked draft for revision. File checks run locally and only Codex integrates changes. No other files, personal data, secrets, raw logs or vault notes go to Grok. Keep ordinary frog work local.
