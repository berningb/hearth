# Hearth

[Current work](Concept%20Vault/Current%20handoff.md) · [Game guide](Concept%20Vault/Start%20Here.md) · [Runtime order](Concept%20Vault/Engineering/Runtime%20order.md) · [Build and install](Concept%20Vault/Verification.md)

Download the latest Windows build from [Releases](https://github.com/berningb/hearth/releases/latest). Open **Hearth Settlement.lnk** to play a local install. Open **game/src/main.rs** to follow startup. Module declarations at the top map Rust names to disk paths. Search for `fn main()` and `add_systems` to see when code runs.

## Where does this happen?

[Browse source folders and UI owners](game/src/README.md)

| Question | Start here | Follow through |
| --- | --- | --- |
| What did I click? | [Editor controls](game/src/editor/controls.rs) | [Town interactions](game/src/entities/player/interaction.rs) |
| How does a villager get work? | [Work menu](game/src/ui/settlement_ui/work_menu.rs) | [Choices and assignment](game/src/colony/context.rs) → [Colony jobs](game/src/colony/mod.rs) |
| Can they reach it? | [Navigation](game/src/colony/nav.rs) | [Buildings](game/src/world/buildings.rs) · [Rooms](game/src/world/rooms.rs) |
| What can I craft? | [Recipe book](game/src/colony/pack/book.rs) | [Pack](game/src/colony/pack.rs) · [Storage](game/src/colony/storage.rs) |
| How does town simulation work? | [Town](game/src/world/map.rs) | [Needs](game/src/colony/life/needs.rs) · [Health](game/src/colony/health.rs) · [Wildlife](game/src/entities/fauna/mod.rs) |
| Where is the interface? | [Main menu](game/src/ui/menu/) | [Settlement UI](game/src/ui/settlement_ui/) · [Town UI](game/src/ui/interface/) · [HUD](game/src/ui/hud/) |
| Where is combat? | [Combat](game/src/combat/) | [Inventory](game/src/items/inventory/) · [Replay](game/src/editor/replay/) |
| Where are models and artwork? | [Concepts](Concept%20Art/) · [Authoring](game/workshop/) | [Assets](game/assets/) · [Asset records](Concept%20Vault/Catalog/) |

## Reading the tree

- **Concept Vault/** holds design decisions, progress and engineering notes. Use the [source map](Concept%20Vault/Source%20map.md) for individual symbols.
- **game/** holds the [Rust project](game/README.md). Under [src](game/src/), folders follow the job: colony, combat, content, editor, entities, items, ui, visuals, and world.
- **game/tools/** holds [project utilities](game/tools/). **game/work/** holds working files. **game/target/** holds compiler output.
- **Hearth.exe** is the installed game. [AGENTS.md](AGENTS.md) covers project working rules.
