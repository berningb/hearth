# Royal titles, strange studies and a ship in the sky

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/expeditions.html)

Expansion mechanics add new decision layers onto familiar colony routines. A title can demand courtly behavior. An anomaly study can unlock a new threat. A gravship turns buildings, fuel and oxygen into a travelling base.

## Royalty: honor comes with obligations

Honor is faction standing attached to a pawn. Accepting a title changes the pawn’s rank and can unlock permits or psycasts, but higher ranks also demand more impressive rooms, better clothing and more elaborate throne rooms. The title checks apply to the pawn and their assigned royal room. A missing requirement can cause mood penalties or make promotion unavailable.

Psyfocus is a personal resource. A psycast needs enough focus and may impose neural heat. Neural heat is a separate capacity limit. A pawn can therefore have enough focus but still be unable to cast. Meditation replenishes focus according to the pawn’s meditation type, location and links. A permit can be free when unused or off cooldown. Reusing it early can require sufficient favor. Painblock lists a base focus cost of 0.02 and a heat gain of 8. The final cost depends on casting conditions.

Royal title and permit logic: RoyalTitleDef, Pawn_RoyaltyTracker, RoyalTitlePermitWorker. Psycasts: Psycast.CanCast, RoyalTitlePermitWorker, Royalty/Defs/AbilityDefs/Abilities.xml. Values depend on pawn, title, meditation type and cast.

## Anomaly: study changes what the colony faces

Study notes connect an entity to research. Study jobs, books, samples and observation can contribute different amounts. Some unlocks require thresholds or a particular entity. Research projects can unlock containment parts, devices or new ways to investigate the monolith.

Containment strength depends on the room and its equipment. The anomaly system compares the available strength with the contained entity’s requirements. If containment is insufficient, an alert warns that escape risk exists. Study work can also expose pawns to danger or disturbing effects, so a safe laboratory is not simply a room with storage capacity.

Separate three questions when an entity is idle: is it physically contained, does the room meet its strength requirement, and is a researcher allowed and able to perform the next study job?

Monolith activation advances a staged progression. Its study component records progress, while transitions can change the threat landscape and available investigations. Anomaly incidents also respect the selected playstyle and storyteller settings.

AnomalyUtility, GameComponent_Anomaly, CompStudiableMonolith, CompStudyUnlocksMonolith, JobDriver_StudyInteract, JobDriver_StudyItem, Alert_InsufficientContainmentStrength. Core and Anomaly definitions provide thresholds and unlock links.

## Odyssey: a moving base still needs life support

A gravship is assembled from facilities, thrusters and other components, then launched and placed at a destination. The placement step must find a valid landing area. Buildings and occupants can be carried along, while shields and ship facilities add their own launch requirements.

Oxygen is supplied and moved through the ship by oxygen components. Colonists without sufficient oxygen can receive an alert and seek oxygen through a dedicated job. That creates a logistics loop: keep the oxygen system powered and supplied, preserve walkable access to it, and allow time for pawns to refill. Boarding and leaving use their own jobs, so setting a destination does not guarantee that every pawn has boarded.

Thrusters contribute to movement and launch capacity. A ship’s actual performance depends on installed components and current state. Build requirements, landing placement and oxygen supply should be checked separately from the route choice.

GravshipUtility, GravshipPlacementUtility, GravshipCapturer, CompGravshipThruster, CompGravshipFacility, CompOxygenPusher, JobGiver_FindOxygen, JobDriver_BoardOrLeaveGravship, Dialog_BeginGravshipLaunch. Static inspection notes; no ship was launched.

## Three checks that change the outcome

Containment. The room calculation includes lighting, wall and door health, flooring, roof coverage and other holders. For an indoor room with open roof cells the roof term is −30 before the holder multiplier. With a neutral multiplier, a subtotal of 95 becomes 65. Door health contributes through an average divided by five when applicable.

Flight. Gravship fuel combines any required layer transition cost with traversal distance multiplied by the destination range factor, per-tile cost and fuel modifier. The minimum is 50. At neutral factors and 10 fuel per tile on the same layer, three tiles cost 50 and eight cost 80. Unconnected layers can fail the route test first.

Vacuum. The oxygen-seeking job checks whether Odyssey is active, the pawn is affected by vacuum and the exposure stage index is at least one. The job checks vacuum at the predicted destination when available, otherwise the current position. A vacuum value under 0.5 suppresses that search. Player-forced work can also suppress it. A qualifying pawn looks for an oxygenated region.

StatWorker_ContainmentStrength · GravshipUtility.TryGetPathFuelCost · JobGiver_FindOxygen.TryGiveJob

The installed build includes separate data folders for Royalty, Anomaly and Odyssey. Their XML defs describe thresholds, costs and dependencies. The shared assembly supplies runtime checks. Mods can patch both, and exact outcomes depend on the active DLC configuration.
