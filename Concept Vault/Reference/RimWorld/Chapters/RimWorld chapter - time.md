# Simulation time and save files

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/time.html)

## What a tick means

Normal speed targets 60 simulation ticks per real second. A game day has 60,000 ticks, or 1,000 real seconds at that target. A busy map can fall behind. TickManager accumulates elapsed time and limits catch-up work per rendered frame. Screen refresh and the simulation clock are separate.

In ordinary operation, the game lets maps prepare, advances the game tick, then runs normal, rare and long tick lists. World, storyteller and quest updates occur later before the maps complete their post-tick work. A single frame can contain multiple simulation updates.

## Why hundreds of objects do not all update together

Rare updates use a 250-tick interval. Long updates use 2,000. Each object enters a bucket based on its hash and interval. The simulation visits the bucket corresponding to the current tick remainder. This spreads work over time. It also means a new device can briefly appear idle before its next scheduled update.

A rare object in bucket 17 can update at ticks 17, 267 and 517. Another in bucket 120 updates at 120 and 370. Both have the same frequency. Schedule differences are especially visible when watching a cooler or another device respond to a changed room.

## How a loaded colony reconnects

The game writes a metadata header and a nested game record through the save system. Version checking precedes ordinary loading. Loading first populates values. Finalization resolves references between records, then runs post-load initialization. That ordering lets a record refer to something encountered later in the file.

For example, a colonist and their assigned target can appear in different records. Restoring only the colonist’s numbers cannot restore that association. Persistent values such as game time and mental-break counters differ from temporary caches that can be rebuilt.

TickManager.DoSingleTick / TickRateMultiplier · TickList.BucketOf / Tick · GameDataSaveLoader.CheckVersionAndLoadGame · ScribeLoader.FinalizeLoading · MentalBreaker.ExposeData. No save files were opened or rewritten.
