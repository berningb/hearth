# Odyssey: building, launching and landing a gravship

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/odyssey.html)

A gravship trip links four systems. A quest may provide the engine or upgrades. The assembled ship must pass launch checks. It becomes a world object in flight. Landing then chooses a map and applies an outcome.

## Getting the engine and enlarging the ship

`Script_GravShip.xml` describes an early mechanoid distress signal that can crash land a working grav engine nearby. The engine passively scans for gravship technology. Later scripts offer gravcores and gravlite panels to increase supported ship size. Some ask the player to disassemble a defended relay. Others lead into dangerous underground caves that can take days to explore.

The basic gravship research unlocks the pilot console, fuel tanks and thrusters. Complex gravship research unlocks larger thrusters and points toward orbital resources. A grav anchor is the key choice at the original settlement. Without one, launching abandons that map.

Data/Odyssey/Defs/QuestScriptDefs/Script_GravShip.xml · ResearchProjects_Misc.xml · GravshipUtility

## Launch checks and route selection

Launching checks the installed grav engine, component configuration, usable pilot console, fuel, thrusters and ship size limits. A ship can be visually complete while missing one of these working components. Power, damage or placement restrictions can also prevent a facility from counting as ready. The launch dialog lets the player review the planned destination and crew before committing.

Orbital destinations use the orbital layer. The standard orbital fugitive quest puts its target 2–8 orbital tiles from the colony, then branches between the fugitive, possible pirate guards and reward. An abandoned satellite is a different site with a distinct expiry condition. A quest about a satellite can fail because it moves to a higher, unreachable orbit before arrival.

Concrete range example. A destination three orbital tiles away is inside the fugitive quest’s 2–8 tile range. A location one tile away falls outside that specific quest rule even if it looks nearby on the map.

Data/Odyssey/Defs/QuestScriptDefs/Script_OrbitalFugitive.xml · Script_SpaceSites.xml · Dialog_BeginGravshipLaunch · GravshipUtility

## Landing is a second decision

A landing site must fit the ship’s footprint and satisfy placement rules. The player can move the landing marker to find an acceptable area. The launch map can be abandoned when there is no anchor, so an invalid or unwanted destination has a real settlement cost.

Landing can roll an outcome. The local Odyssey definitions include a minor crash that damages some ship buildings, an overheated grav engine that lengthens the next launch cooldown, a thruster breakdown and grav nausea. These are different outcomes, so a safe-looking landing marker does not mean every component arrives untouched.

GravshipPlacementUtility · GravshipCapturer · LandingOutcomeWorker · LandingOutcomes.xml

## Orbit has its own hazards and services

Vacuum protection and breathable air are independent. The Odyssey tutorial calls for vacsuits or advanced armor and recommends oxygen pumps with airtight walls and doors. Pawns can seek oxygen when vacuum exposure reaches the relevant stage and the local vacuum level is high enough. In the inspected oxygen job, vacuum below 0.5 prevents the emergency search. Forced jobs also suppress it.

Some orbital platforms are hostile and described as protected by long-range automatic weapons. Their world-object definition specifies that a gravship needs a signal jammer to approach safely. A gravship without a jammer should choose another site or accept the risk. Other orbital locations, including asteroids and debris, have different access and encounter rules.

JobGiver_FindOxygen · Alert_LowOxygen · Data/Odyssey/Defs/WorldObjectDefs/WorldObjects.xml · Script_SpaceSites.xml

## What launch changes

The gravship becomes a world object and carries the ship structure to the new map. Landing reconstructs the ship arrangement and resolves any landing outcome. Crew jobs handle boarding and leaving separately from piloting. A destination change therefore does not prove that every colonist is aboard, alive or protected.

A grav anchor preserves the original colony site. Without it, the old map is abandoned when the gravship launches. Plan the return trip, available fuel, oxygen and orbital clothing before leaving. An orbital quest may have a limited deadline, and a route to a world-object tile does not guarantee safe arrival or landing.

## Worked failure examples

- Engine present, no launch. Inspect the pilot console, fuel, thrusters, connected component layout and supported substructure capacity. Engine possession alone does not make a complete ship.
- Landing site rejected. Move the landing marker until the ship footprint fits. Check overlays and conflicting structures. Inspect the accepted placement result before launch.
- Orbital visit destroyed. A hostile platform’s weapon system can threaten an approach. The object definition calls for a signal jammer on the gravship for safe approach.
- Ship lands but cannot relaunch. Check for the overheated-engine outcome, fuel, disabled thrusters and launch cooldown. Each can block movement even after a successful landing.

Static evidence from installed RimWorld 1.7.5041 rev1065. Quest chains: Script_GravShip.xml, Script_OrbitalFugitive.xml, Script_SpaceSites.xml. Runtime: GravshipUtility, GravshipPlacementUtility, Dialog_BeginGravshipLaunch, JobGiver_FindOxygen and LandingOutcomeWorker. No ship was launched in a live save.
