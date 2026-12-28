# Ship launch and colony survival

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/ending.html)

The Core escape ship, an Odyssey gravship and a caravan use different movement and completion checks. An escape ship is evaluated as a connected group of buildings. Its launch is a victory sequence.

## Which buildings belong to the ship?

Starting from the selected building, the search follows adjacent ship parts across shared cardinal edges. It keeps track of visited buildings. A corner contact alone cannot join two sections.

| Required part | Minimum |
| --- | --- |
| Engine | 3 |
| Reactor, computer core, structural beam and sensor cluster | 1 each |
| Ship cryptosleep casket | 1, with at least one occupied casket in the connected ship |

Two engines on the main hull plus a third touching only at a corner still leave the hull short one engine. A connected empty casket can meet the part count while the separate occupancy check fails.

## Reactor startup and launch

The Core reactor requires heavy terrain and has an uncovered placement check. Its startup component uses the default 14-day duration in this installation. The component schedules an endpoint 840,000 game ticks after activation and changes from starting once the tick count passes that endpoint. The definition supplies a raid-beacon incident target during startup. Exact event timing still depends on the storyteller.

Any connected hibernating or nonrunning component can block launch. The final screen fade and countdown use 7.2 seconds of frame time. That countdown is separate from the reactor’s simulation clock. The ending routine checks connected ship parts and records departing occupants.

## When an empty base is still alive

The game checks more than the currently selected map. Free colonists on other maps, eligible ejectable pods, player-controlled caravans and traveling transporters can prevent a colony-loss decision. Colonists borrowed by quests and some expansion mechanics also affect this path. The active launch countdown suppresses that ordinary ending check.

ShipUtility.RequiredParts / ShipBuildingsAttachedTo / LaunchFailReasons · Buildings_Ship.xml · CompProperties_Hibernatable.startupDays · CompHibernatable.CompTick · ShipCountdown.CountdownEnded · GameEnder.CheckOrUpdateGameOver. The individual expansion victories have their own quest paths.
