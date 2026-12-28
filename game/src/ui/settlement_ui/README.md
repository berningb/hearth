# Settlement interface map

This folder contains the town and settlement panels. The module entry and shared panel setup live in [settlement_ui/mod.rs](mod.rs). Start there for installation, common widgets, panel layout, selection, and overlay wiring.

## Find a screen or interaction

| Feature | Files | What they own |
| --- | --- | --- |
| Build and place catalog | [catalog.rs](catalog.rs) | Browse buildable pieces, inspect stock and costs, and choose items for placement. |
| Selected object details | [inspection.rs](inspection.rs), [selection_actions.rs](selection_actions.rs), used as the inspection controls module | Inspect the selected world object and show its available controls. |
| Villager and animal panel | [pawns.rs](pawns.rs), [pawns/creature.rs](pawns/creature.rs), [pawns/gear.rs](pawns/gear.rs) | Pawn details, actions, creature details, and gear. |
| Villager roster | [roster.rs](roster.rs) | Browse and select settlement residents. |
| Work assignment popup | [work_menu.rs](work_menu.rs) | Show available jobs for a selected villager and clicked target. |
| Storage crate panel | [crate_panel.rs](crate_panel.rs) | Open and interact with a selected storage crate. |
| Stock and filter rules | [stocktree.rs](stocktree.rs), [filters.rs](filters.rs) | Browse stock categories and configure what storage accepts. |
| Kitchen and cooking | [kitchen.rs](kitchen.rs) | Manage kitchen recipe and cooking controls. |
| Settlement management | [management.rs](management.rs) | Settlement-wide management pages and their controls. |
| Community and visitors | [community.rs](community.rs) | Community, captive, and visitor choices. |
| Automation | [autopilot.rs](autopilot.rs) | Autopilot controls and related panel state. |
| Selection actions | [selection_actions.rs](selection_actions.rs) | Actions exposed for selected entities. |
| Shared item icons | [icons.rs](icons.rs) | Resolve and create UI item icons. |
| Color and tint | [tint.rs](tint.rs) | Shared tint behavior used by settlement UI. |

## Trace a change

For a panel that appears or updates incorrectly, check its feature file first, then follow its registration and shared drawing or input logic in [settlement_ui/mod.rs](mod.rs). For a missing action, inspect the feature's click handler and the corresponding game command or selection source. For work choices, follow [work_menu.rs](work_menu.rs) into [colony context](../../colony/context.rs) and [colony jobs](../../colony/mod.rs). For build costs, follow [catalog.rs](catalog.rs) into [the recipe book](../../colony/pack/book.rs).

This map describes current file ownership. Several panels share common state and widgets through the parent module, so a visible panel may depend on code in both its feature file and [settlement_ui/mod.rs](mod.rs).
