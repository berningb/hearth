# Design principles
[[Start Here]] · [[Design backlog]] · [[Web crosswalk]]

These are player preferences and design goals. Use the feature chapters for implemented behavior.

## World
Build a medieval settlement that can be explored on foot. Keep the native Rust and Bevy game playable independently. Use the earlier web editor as the interaction reference. Grid precision matters for walls, water, roads and props. Corners should transition across the tile. Leave underpasses usable. A player should understand which floor is active and what a drag will affect before committing.

## People
Residents keep personal inventories and world positions. A player can alternate between managing the village and controlling one resident. Autonomy should serve visible needs. Someone walking to bed should use the same door and stairs a player sees. Distinguish carried resources, stored supplies and worn gear. One active hand item at a time.

## Combat
The cursor should make aiming meaningful. Power, body location, armor condition and recoverable arrows give different outcomes. Preserve opportunities to loot intact armor. Treatment consumes time and supplies. The eventual siege loop should make door and wall damage readable before a breach.

## Presentation
Detailed 3D pixel art, warm selective glow, deliberate weather effects and natural movement. Check the actual held item, silhouette and hand alignment in several directions. Keep the scene readable when zoomed out. Use in-game models for previews wherever possible. Keep tools discoverable and avoid redundant panels. See [[Visual atlas]].
