# Persistence

<!-- chains start -->
**Follow the simulation**

- [[RW 59 - World events and travel#59.08|59.08 · Can a quest keep a missing pawn eligible for later world events after its map is gone?]]
- [[RW 63 - Schedule and policy controls#63.07|63.07 · When does the save dialog show its confirmation compared with writing the save file?]]
- [[RW 63 - Schedule and policy controls#63.08|63.08 · Why can two saves list the same game version but only one prompts for a mod mismatch?]]
- [[RW 90 - Save fields and migration#90.01|90.01 · Can a missing save field and a malformed one produce different values for the same setting?]]
- [[RW 90 - Save fields and migration#90.02|90.02 · Can an object reference survive a renamed thing's ID prefix change?]]
- [[RW 90 - Save fields and migration#90.03|90.03 · When are unresolved saved raid members removed from a lord's member list?]]
- [[RW 90 - Save fields and migration#90.04|90.04 · Which key-value pairs survive if a dictionary's saved key or value list is incomplete?]]
- [[RW 90 - Save fields and migration#90.05|90.05 · What does an old, removed prisoner interaction mode become on load?]]
- [[RW 90 - Save fields and migration#90.06|90.06 · Which type does a deep-saved object use if its recorded class no longer exists?]]
- [[RW 90 - Save fields and migration#90.07|90.07 · How do old colored lamps preserve color after their definitions are merged?]]
- [[RW 90 - Save fields and migration#90.08|90.08 · How does an old biosculpter save handle a pawn waiting to enter versus one inside?]]
- [[RW 90 - Save fields and migration#90.09|90.09 · How does an old quest's saved remaining time become today's acceptance deadline?]]
<!-- chains end -->

<!-- beyond start -->
**Related findings from the second review**

- [[RW new 48 - Interface and history#48.07|48.07 · When do separate combat histories merge, and why can the battle log contain more than twenty battles?]]
<!-- beyond end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - time|Related chapter]] · 4 of 7 resolved

## 40.01

- [x] **Trace IDs, references and post-load rebuilding**

The game writes world and maps deeply. A reservation stores claimant and job references, target, claimant limit, quantity and layer. Loading resolves references before post-load initialization. Path following has a separate resume step.

**Sources**  
Game.ExposeData, ReservationManager.Reservation.ExposeData, ScribeLoader.FinalizeLoading, Pawn_PathFollower.TryResumePathingAfterLoading

**Resolved** · Traced

## 40.02

- [ ] **Reload mid-haul, mid-bill and mid-construction**

The checkpoint persisted the job, carried stack identity and destination claim. The recipe driver has its own serialized state, so the haul result cannot establish bill or frame behavior.

Work is stored on different owners. The recipe driver writes remaining work, start tick and time already spent. The frame writes completed work and its material container. If a frame has 40 out of 100 work done, its remaining work is 60 even if a different builder takes over. A haul also requires valid job and target references.

**Sources**  
JobDriver_HaulToCell.ExposeData, JobDriver_DoBill.ExposeData, ReservationManager.ExposeData  
JobDriver_DoBill.ExposeData, Frame.ExposeData, Frame.WorkLeft, ReservationManager.ExposeData

> [!note]- Earlier observation
> After loading the tick 432 save, the same pawn carried the same stack with the destination reserved. The delivery completed at tick 673.

**Still open**  
Serialization alone cannot confirm that each restored job successfully resumes.

## 40.03

- [ ] **Reload during raids, caravan encounters, rituals and quest timers**

Timed quest parts serialize delay state and run their own tick handler. Check remaining ticks and resulting signals independently of the letter shown to the player.

The delay deadline is enableTick plus delayTicks. A delay enabled at 200 for 600 ticks has 50 ticks left at 750. At 800 it can finish, except a required home map can keep it waiting. The alert text and the trigger have separate conditions.

**Sources**  
QuestPart_Delay.ExposeData and QuestPartTick, Game.ExposeData  
QuestPart_Delay.TicksLeft, QuestPart_Delay.QuestPartTick, QuestPart_Delay.ExposeData

**Still open**  
Separate lord state, ritual roles and encounter participants must also resolve for each scenario.

## 40.04

- [x] **Check map transitions and off-map storage**

Removing a map includes a pawn handoff to the world. A caravan persists its pawn holder and path follower separately. An off-map pawn need not belong to a caravan.

A traveling caravan stores the next tile, remaining and total movement cost, destination, moving and paused flags and arrival action. A caravan paused partway through a tile can therefore retain partial travel progress independently of a local map. Its pawn owner carries members separately from that path state. Caravan.AddPawn extracts a carried pawn and adds it separately. Loose goods use CaravanInventoryUtility.GiveThing. On map entry the default keeps inventory, DropInstantly places it near the pawn, and UnloadIndividually sets the unload flag. When a map is removed, the world handoff instead unclaims ownership, clears guest status and the unload flag, and removes the overseer link from eligible colony mechs. Passing a pawn to the world is not equivalent to creating a caravan.

**Sources**  
MapDeiniter.PassPawnsToWorld, WorldPawns.PassToWorld, Caravan.ExposeData  
Caravan_PathFollower.ExposeData, Caravan.ExposeData, MapDeiniter.PassPawnsToWorld, Caravan.AddPawn, Caravan.AddPawnOrItem, CaravanEnterMapUtility.Enter, MapDeiniter.CleanUpAndPassToWorld

**Resolved** · Traced

## 40.05

- [x] **Compare save state with uninterrupted control**

Two branches from one checkpoint matched on actor, carried stack, delivery quantity and released destination. Timing and reported wealth diverged. This is a comparison of visible fields, not equality of all simulation state.

**Sources**  
FieldCheckpoint, tick 500 samples and delivery observations, Pawn_PathFollower.TryResumePathingAfterLoading, WealthWatcher.RecountIfNeeded

> [!note]- Earlier observation
> Both branches delivered all ten rice and released the destination. Observed delivery ticks were 667 and 673. Wealth at tick 500 differed by 11.

**Resolved** · Verified

## 40.06

- [ ] **Test autosaves, backups and version migration on copies**

The ordinary autosaver takes the first unused slot, then the oldest modified slot. Permadeath uses its own name. Compatibility hooks run separately from file selection.

An existing target causes a replacement save to be written before the previous file is moved to its old-file path. SaveGame passes the permadeath flag to the keep-old-file option. Ordinary autosaves select an unused slot first and otherwise the least recently written slot. This is separate from loading compatibility conversions.

**Sources**  
Autosaver.NewAutosaveFileName and DoAutosave, BackCompatibility.PreLoadSavegame and PostLoadSavegame  
SafeSaver.Save, GameDataSaveLoader.SaveGame, Autosaver.NewAutosaveFileName

**Still open**  
A particular failed write or older build migration needs a corresponding file or fault fixture.

## 40.07

- [x] **Document unsupported missing-content cases and diagnostic messages**

Unresolved definition references can emit an error before or after compatibility conversion. Missing class resolution can report a fallback type. Loading with a fallback does not establish that the missing behavior survived.

A renamed definition first goes through the compatibility name conversion. An unresolved lookup reports the original name and, when changed, its converted name. A definition explicitly recognized as removed avoids that error. A missing class instead attempts type conversion and then a fallback type with a diagnostic. These paths do not promise restoration of missing behavior.

**Sources**  
ScribeExtractor, BackCompatibility.BackCompatibleDefName and GetBackCompatibleType  
ScribeExtractor, BackCompatibility.BackCompatibleDefName, BackCompatibility.WasDefRemoved, BackCompatibility.GetBackCompatibleType

**Resolved** · Traced

