# Definitions

Shipped asset rules for Hearth. The game embeds `defaults.json` and falls back to it when no live Workshop overrides exist.

## Files

- `defaults.json` is the bundled runtime snapshot: build availability, icon scale, mass, capacity, hunger, light, riding, sight, and wildlife movement.
- `aliases.json` maps each canonical card to its Workshop IDs so copies share the same values.
- `mass.json` lists pickup weights in kilograms.
- `templates.py` compiles those sources, plus any saved overrides, into `defaults.json` and `Concept Vault/Library/Game/templates.json`.
- `capabilities.py` compiles gameplay roles into `game/src/content/workshop/capability_catalog.json`.

Workshop can still inspect and save overrides with `python workshop.py template-catalog` and the `template-save` job. Restart Hearth after a live save. Rebuild after changing `defaults.json`.

## Maintenance

From the Hearth root:

```powershell
python game/definitions/templates.py
python game/definitions/capabilities.py
```

Keep save IDs stable. Name changes affect the build menu only.
