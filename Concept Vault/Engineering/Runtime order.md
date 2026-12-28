# Runtime order
[[Source map]] · [[Agent lookup]] · [[Verification]]

[Cargo.toml](../../game/Cargo.toml) defines hearth-trials, Rust 2024, Bevy 0.16.1 and serde JSON. [main.rs](../../game/src/main.rs) creates the app. Startup installs the menu, art and HUD. PreUpdate handles menu input after UI focus. Esc behavior depends on the current modal state.

## Editor
The active editor update chain in editor.rs runs in this order

1. import_map → town_ui::input
2. town_pack::prepare → inventory::input with the town flag enabled → town_pack::commit
3. town_ui::map_preview → controls → show_ghost
4. town_land::render → town_buildings::render → town_ui::update

The colony shortcut runs before town UI input. Colony buttons, tick and display run in sequence after land render. A selected villager's Tab can become an Items command before the normal editor controls see it. Check key consumption before adding shortcuts. Last handles editor autosave.

## Yard
menu::playing gates the arena chain. Inventory input with the town flag disabled runs first, followed by fortifications, treatment controls, play, waves and collision resolution. Pose and bow handling precede bleeding and arrow advance. Treatment tick, item recovery, projectile visuals, armor wear, cutaway and HUD refresh follow. Last runs stash autosave.

## Safe boundaries
The arena fighter and town resident use different persistence owners. For item bugs trace the town adapter and the common inventory separately. Town geometry and its UI are managed independently from Yard scenery. For cold-start problems check menu visibility and asset creation before changing gameplay systems. [Menu](../../game/src/ui/menu/mod.rs) · [Town adapter](../../game/src/colony/pack.rs) · [[Save format]]
