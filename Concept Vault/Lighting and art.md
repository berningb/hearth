# Lighting and art
[[Skill index]] · [[Source map]]

## Dusk
Full night uses peak moonlight of 115 lux and ambient brightness 22. Held and mounted torches reach 18 m and peak at 75,000 lm before flicker. Noon remains unchanged.

Native files [town_light.rs](../game/src/world/light.rs), [town_glow.rs](../game/src/world/glow.rs), [town_glow.wgsl](../game/src/visuals/shaders/town_glow.wgsl) and [town_finish.wgsl](../game/src/visuals/shaders/town_finish.wgsl).

The fragment shader writes inverse emission to alpha on selected panes and lamp cores. Depth testing hides blocked sources. A half-size mask and mip chain feed three four-tap samples at 0.34, 1 and 2.1 times the radius. Weights are 0.4, 0.65 and 0.72. The radius follows zoom and clamps to 4–74 pixels. Screen blending preserves bright centers. Warm point lights illuminate nearby objects. Avoid swapping camera HDR at dusk, which previously caused missing terrain while pipelines compiled.

## Assets
Use the live GLBs under Concept Vault/Library. See [[Reference workflow]] for model changes and supported note fields. Keep game/assets for native fallbacks. Inventory thumbnails and placeable previews should match the world assets. Town icons share a studio atlas. Wait for the textured render pipeline before releasing studio entities. The target style is detailed medieval 3D pixel art.

**All modeling and mesh changes use Sculta under the project rules.** Ask before substituting another modeling tool. Use [AGENTS.md](../AGENTS.md) for approved ArtCraft CLI examples, editable sources and safe output paths. PhotoCraft handles raster art, VectorCraft handles vector illustrations, TextureCraft inspects and exports maps. Temporary UVs do not establish compatibility. Keep original assets intact.
