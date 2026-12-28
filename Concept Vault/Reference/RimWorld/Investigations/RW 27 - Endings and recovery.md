# Endings and recovery

<!-- chains start -->
**Follow the simulation**

- [[RW 95 - Raids, endings, audio and randomness#95.05|95.05 · Which launch consequences happen before the screen fades?]]
- [[RW 95 - Raids, endings, audio and randomness#95.06|95.06 · Can two endings show similar credits yet remove passengers at different times?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - ending|Related chapter]] · 6 of 6 resolved

## 27.01

- [x] **Verify ship connectivity and launch requirements**

The Core ship walk traverses cardinally joined parts. The connected hull needs three engines, reactor, core, beam, sensor and a casket with at least one occupant in the ship.

A corner-only engine is outside the cardinal traversal. With two connected engines the three-engine requirement fails. A connected empty casket satisfies its building count but not the separate any-contents requirement. Each connected hibernatable part also reports hibernation or a non-running state as a launch failure.

**Sources**  
ShipUtility.RequiredParts / ShipBuildingsAttachedTo / LaunchFailReasons  
ShipUtility.ShipBuildingsAttachedTo, ShipUtility.LaunchFailReasons, ShipUtility.RequiredParts

**Resolved** · Traced

## 27.02

- [x] **Test startup raids and interrupted launch**

Default reactor startup is 14 days, or 840,000 ticks, and supplies a raid beacon target while starting. The launch fade is a separate 7.2-second countdown with a cancellation path.

The starting reactor's raid-beacon behavior belongs to its startup state. The later launch countdown can cancel independently, so the short fade cannot be used as evidence for when a startup state or raid target actually ended. Confirming startup starts every connected hibernating part. Reactor startup uses the 14-day CompProperties_Hibernatable default and tags its starting map Map_RaidBeacon. The standard storyteller raid-beacon configuration uses its own threat generator with raid eligibility, one-day on and half-day off periods in the cited configuration. Launch validates required and ready connected parts and an occupied ship casket when clicked. The 7.2-second presentation countdown uses frame delta and recomputes the attached part list when it ends. Its ordinary update does not repeat LaunchFailReasons each frame. The escape quest launch signal is sent by ForceLaunch when countdown begins. The standalone reactor computes its deadline as startup days times 60,000 ticks and changes to Running only on a tick strictly after that deadline. Cassandra's ordinary major-threat cycle excludes the raid-beacon tag, but the beacon has its own raid-only generator with one day on, half a day off, one to two events and minimum threat points 500. The independent launch fade is 7.2 seconds. CancelCountdown clears the fade and disables its callback without resetting the reactor's state.

**Sources**  
CompHibernatable.CompTick, Buildings_Ship.xml, ShipCountdown.CancelCountdown  
CompHibernatable.CompTick, ShipCountdown.CancelCountdown, Buildings_Ship.xml, ShipUtility.ShipStartupGizmos, ShipUtility.StartupHibernatingParts, ShipUtility.LaunchFailReasons, CompHibernatable.Startup, Building_ShipComputerCore.ForceLaunch, ShipCountdown.ShipCountdownUpdate, Buildings_Ship.xml, Storytellers.xml, CompHibernatable.Startup, CompHibernatable.CompTick, Storytellers.xml, ShipCountdown.InitiateCountdown, ShipCountdown.CancelCountdown

**Resolved** · Traced

## 27.03

- [x] **Trace passenger selection, pets and survivors**

On countdown completion the code builds the credits list from the occupied connected caskets before destroying the connected buildings. Nearby or disconnected caskets are absent from that traversal.

Destruction and passenger selection use attachment to the root building. A disconnected casket with an occupant is excluded from credits and hull removal regardless of its proximity to a connected casket. Launch counts occupants of connected cryptosleep caskets. Standing nearby, being bonded to an occupant or being in an unrelated casket does not put a pawn on the launch roster. The credit routine records each occupied attached casket's ContainedThing and destroys the connected ship buildings. Normal entry uses an interaction-cell job with a 500-tick wait and attempts container acceptance. Quest lodgers cannot choose the ordinary casket command. An animal would need to be accepted into a connected casket rather than follow its handler. Countdown credits each attached occupied cryptosleep casket's ContainedThing without a humanlike check. Thus the credits function itself treats a contained animal the same as a contained colonist. Ordinary pawn entry is blocked for quest lodgers, unreachable caskets and occupied caskets. The countdown only destroys buildings reached by the hull traversal. The carry-to-casket command requires a downed target, manipulation, a reachable reservable pawn and a suitable casket. It excludes quest lodgers and guest prisoners with another host. An eligible downed animal can take this path, but a healthy pet beside its handler does not qualify. The job rechecks acceptance and waits 500 ticks before insertion. The ordinary ship credits leave exitToMainMenu at its false default, unlike the Archonexus ending.

**Sources**  
ShipCountdown.CountdownEnded, ShipUtility.ShipBuildingsAttachedTo  
ShipCountdown.CountdownEnded, ShipUtility.ShipBuildingsAttachedTo, ShipCountdown.CountdownEnded, ShipUtility.ShipBuildingsAttachedTo, Building_CryptosleepCasket.GetFloatMenuOptions, JobDriver_EnterCryptosleepCasket.MakeNewToils, ShipCountdown.CountdownEnded, ShipUtility.ShipBuildingsAttachedTo, Building_CryptosleepCasket.GetFloatMenuOptions, Building_Casket.Accepts, FloatMenuOptionProvider_CarryToCryptosleepCasket.GetSingleOptionFor, JobDriver_CarryToCryptosleepCasket.MakeNewToils, GameVictoryUtility.ShowCredits

**Resolved** · Traced

## 27.04

- [x] **Check last pawn downed, missing, kidnapped or off map**

Loss checks all maps, ejectable pods, carried free colonists, controlled caravans, pods in transit and borrowed colonists. Odyssey cutscenes and Anomaly death-refusal or devoured pawns add exceptions.

Game-over evaluation looks beyond spawned humanlikes. A controlled caravan or a free colonist in an ejectable transporter can keep the colony alive when the home map has no qualifying pawn. Anomaly and Odyssey contribute additional early exits. A spawned downed free colonist still counts because the spawned population check does not filter downing. A hosted captive is excluded through IsFreeColonist. Ejectable living occupants, carried colonists, controlled caravans and transport pods in transit have separate survival paths. Borrowed colonists return without setting a new ending, and Anomaly provides special paths for death-refusal corpses and free colonists held by a devourer.

**Sources**  
GameEnder.CheckOrUpdateGameOver  
GameEnder.CheckOrUpdateGameOver, GameEnder.CheckOrUpdateGameOver, MapPawns.FreeColonistsSpawnedOrInPlayerEjectablePodsCount, Pawn.IsFreeColonist

**Resolved** · Traced

## 27.05

- [x] **Trigger rescue or continuation offers where supported**

Game over schedules a letter after 400 ticks. At a countdown value of -20,000 it can replace that letter with a wanderer offer, subject to surviving player humanlikes and Anomaly conditions.

The delayed wanderer check at -20,000 occurs separately from the 400-tick game-over letter. The offer passes an additional surviving-humanlike and Anomaly gate, so receiving the first letter does not establish that the offer is scheduled. After the 400-tick game-over countdown an eight-hour 20,000-tick wait gates the ordinary continuation option. Any living player-faction humanlike blocks the offer. Anomaly adds death refusal and void awakening conditions. The UI requires a root-surface player home. Confirm invokes a forced GameEndedWanderersJoin incident whose worker still requires a reachable unfogged edge; the dialog clears the ending and stamps respite even though it does not check the returned incident Boolean.

**Sources**  
GameEnder.GameEndTick / CanSpawnNewWanderers  
GameEnder.GameEndTick, GameEnder.CanSpawnNewWanderers, GameEnder.GameEndTick, GameEnder.CanSpawnNewWanderers, ChoiceLetter_GameEnded, Dialog_ChooseNewWanderers, IncidentWorker_GameEndedWanderersJoin.TryFindEntryCell

**Resolved** · Traced

## 27.06

- [x] **Follow credits, continued play and persistent world state**

The escape ending gives connected casket occupants credit and destroys connected ship buildings after showing credits. The ending routine works from the selected hull and supplies a separate branch for scripted credits.

CountdownEnded enumerates connected caskets for credits and again processes the attached hull for removal. Survival outside that traversal and any subsequent saved world state are independent of which passenger names were credited. The ordinary launch credits pass default exitToMainMenu false, then destroy the connected ship while leaving disconnected structures and other maps outside that traversal. Screen_Credits only returns to the main menu when the flag is true. Royal ascent may call the string-based countdown which has no ship root and shows scripted credits without destroying a connected hull. Archonexus passes true explicitly.

**Sources**  
ShipCountdown.CountdownEnded, GameVictoryUtility.ShowCredits  
ShipCountdown.CountdownEnded, GameVictoryUtility.ShowCredits, ShipCountdown.InitiateCountdown, ShipCountdown.CountdownEnded, GameVictoryUtility.ShowCredits, Screen_Credits, ArchonexusCountdown.EndGame

**Resolved** · Traced

