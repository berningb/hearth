# Source directory

[Project map](../../README.md) · [Startup and scheduling](main.rs) · [Runtime order](../../Concept%20Vault/Engineering/Runtime%20order.md)

## Which UI owns this?

| Visible element | Owner |
| --- | --- |
| Title screen and bindings | [menu](ui/menu/) |
| Picking and placement | [editor](editor/) |
| Villager panels, work popup and stock lists | [Settlement panel directory](ui/settlement_ui/README.md) |
| Town panes and layout | [Town UI](ui/interface/mod.rs) → [workspace](ui/interface/workspace.rs) |
| Nameplates and sleep cues | [labels](ui/interface/labels.rs) · [snooze](ui/interface/snooze.rs) |
| HUD creation and inventory slots | [hud](ui/hud/mod.rs) → [widgets](ui/hud/) |
| Shared UI settings | [ui](ui/settings.rs) |

## Gameplay

- [colony](colony/) runs jobs, needs, pack, storage, raids, health, and [settlement](colony/settlement/) work, growing, mining and discovery. Start with [colony/mod.rs](colony/mod.rs). Job files live in [colony/jobs](colony/jobs/), daily life in [colony/life](colony/life/), visitors and captives in [colony/people](colony/people/), and raids in [colony/defense](colony/defense/).
- [entities](entities/) holds [player](entities/player/), [fauna](entities/fauna/), and [wildlife](entities/wildlife/). Each keeps gameplay beside `mod.rs` and drawing in `art/`. Fish lives under [wildlife/fish](entities/wildlife/fish/).
- [world](world/) holds maps, [land](world/land.rs), buildings, weather, fire, fog, light, and [simulation](world/simulation/).
- [editor](editor/) is Map Designer. [editor/build](editor/build/) includes construction, carrying and care. [editor/replay](editor/replay/) contains playback and frame statistics.
- [combat](combat/) handles attacks and health.
- [items](items/) holds [goods](items/goods/), [inventory](items/inventory/) previews, and [fixtures](items/fixtures/).

## Visuals and content

- [visuals](visuals/) holds [art](visuals/art/), [animation](visuals/animation/), [rendering](visuals/rendering/), [materials](visuals/materials/), and [shaders](visuals/shaders/).
- [content](content/) holds [library](content/library/) catalog code, [workshop](content/workshop/) runtime integration, and [embedded](content/embedded/) resources. [Local Workshop](../workshop/) holds authoring files.
- [ui](ui/) holds shared settings plus the menu, HUD, town panes, and settlement panels.

Keep private helpers beside their screen. Update this directory when ownership changes.
