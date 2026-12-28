# Weather and smoke
[[Lighting and art]] · [[Terrain and water]] · [[Visual atlas]]

## Weather
[town_weather.rs](../../game/src/world/weather.rs) reads wind, precipitation and temperature in that order. Amount and wind are normalized from 0–100. Snow fraction is clamped from (1 − temperature) / 2. At +1 or higher it rains. At zero it is an equal mix. At −1 or below it snows. Precipitation still controls total intensity.

Wetness starts building above 40% rain. Terrain batches preserve the dry finish. Check wetness and snow settlement separately from falling particles. Pausing effects also affects particle movement. For visual parity compare web weatherFX.js, puddles.js and climate.js. Treat individual splashes and puddle density as separate checks.

Rain makes short splash arcs and rings at the world surface. Basins fill at repeatable locations above 40% rain and dry as wetness recedes. Puddles do not alter saved elevations. Snow records alternating tracks at foot level for up to 14 seconds, and swimmers leave expanding wakes. The camera focus for surface effects is 180 units along its forward vector. The airborne precipitation layer is closer. Rain, snow and wind integrate each frame of velocity in screen coordinates. Turning changes future motion only. Ground splashes use world axes so rings stay put during yaw. Check by pausing weather and rotating, then resuming with strong wind.

## Fire and chimneys

[town_fire.rs](../../game/src/world/fire.rs) gives each placed Firepit and Fireplace its own phase. The same pulse drives flame height and amber light. Each flame's color bands share a pivot, and six reusable sparks drift upward and shrink. The fireplace limits their travel to the arch. If the Library shows static flames, check that Burning loads the named GLB pieces before mesh batching. Placed uses the still model. Compare successive frames with `--build --test-town --fire-review` and run `flame_tracks_light_and_sparks_rise_inside_each_hearth` after changing motion or mesh names.

[town_smoke.rs](../../game/src/world/smoke.rs) resolves a stove with stove_for and computes its outlet against the map and visible floor cut. Its rebuild and animate paths serve different purposes. Check the stove indoors, then the outlet with all roofs visible and from another camera angle. Legacy version-zero maps run migrate_stoves once on load.

A floating cap can arise from using different surface coordinates for the chimney and the roof. Check diagonal placement, mixed roof styles, top storey and terrace transitions before changing the asset. Verify stoves_route_to_top_and_migrate_once after migration changes.

## Heat across storeys

Thermal comfort uses the active fire's placed floor. A stair or ladder passes attenuated warmth only when the construction access system resolves a fitted landing at both ends. Each landing transmits 62% of the arriving warmth, with fire-range falloff applied before each transfer. Closed floors block heat. A double-height home spans two storeys without a phantom upper room, so a hearth can warm its upper air. Fire warmth is sampled once into a Thermal object for both exposure and heat maps. The heat map samples five points for a room's estimated air temperature. Check open and blocked landings, upper floors without an access piece, diagonal connections, and a double-height room alongside a sealed neighboring floor.

## Changing wind
[breeze.rs](../../game/src/entities/wildlife/breeze.rs) uses the weather clock. A heading holds for 18 seconds with small fluctuations and turns toward the next heading over eight seconds. Weather strength scales the gusts. Plant lean, rain, snow, smoke and water share the direction. The water material receives accumulated travel so a change of heading leaves fish wakes and bobber rings in world space.

Bird departures and gusts release leaves and sticks. Natural branch breaks favor the six closest trees even in still weather. The cooldown is 12–21 seconds minus up to four seconds for wind. Loose stack limits are 64 sticks and 90 leaves. [shedding.rs](../../game/src/world/land/shedding.rs) turns falling pieces into saved items on contact. Loose single leaves move over land and water until claimed, protected or stored.

### Seed dispersal
Bird cargo and dropped acorns and pinecones persist through a save, including midair. Seeds tumble during the fall, then rest at a fixed angle on land. Single seeds still drift across water to level banks. Keep the resting orientation independent of wind and elapsed time, including after the ground meshes rebuild. Marked items, zones and stockpiles protect seeds. Unclaimed single seeds may root on open soil above freezing. Rain raises each growth check from 4% to as much as 17%. Wild germination checks run 16 times per settlement day. Annual seedlings mature without tending, while new trees grow in the established orchard stages.
