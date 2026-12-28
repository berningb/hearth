# Royal titles, permits and ascent

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/royalty.html)

Imperial favor is tracked per pawn and faction. It can unlock a title after enough favor accumulates. A title can also award permit points, which buy lasting permissions. Using the permit may spend favor and start a cooldown.

## From favor to a bestowing ceremony

For the Empire, the definition stores the next title’s favor cost. Yeoman costs 6, Acolyte 6, Knight 8, Praetor 10 and Baron 14. When the current favor reaches the next title cost, the pawn can update title. A bestowing ceremony quest may then offer the staged event where the faction formally awards the rank and psylink.

The ceremony quest uses the target pawn and bestowing faction. The title selected from current favor determines its room requirements. The quest is not a routine random offer. It checks the throne room before acceptance and separately checks that the pawn is on a player home map, no active danger blocks the map and a bestower and ceremony place can be resolved.

A pawn with 6 favor after Yeoman qualifies to update to Acolyte. If the Acolyte throne room requirements are unmet, the ceremony quest’s acceptance check reports that. Meeting the favor threshold alone does not satisfy those spatial requirements.

RoyalTitles_Empire.xml · Pawn_RoyaltyTracker.CanUpdateTitle / GetTitleAwardedWhenUpdating · RoyalTitleUtility.ShouldGetBestowingCeremonyQuest / GenerateBestowingCeremonyQuest · QuestNode_Root_BestowingCeremony · QuestPart_RequirementsToAcceptThroneRoom.CanAccept

## Titles unlock permit points

Some titles award permit points. Acolyte gives one point. Buying the basic Laborer Team permit costs one point and requires at least Acolyte, plus four favor when calling the aid. The Laborer Gang requires Count, the Team permit and one permit point, and its call costs eight favor. The permit purchase and permit activation are two different transactions.

Aid offers check whether the pawn has enough faction favor and whether the permit is off cooldown. Some permits are usable on the world map. Others require a valid map, faction and landing or target conditions. An eligible title does not override those worker checks.

With Acolyte and 4 Empire favor, the one point can buy Laborer Team and its aid can be called if the other permit checks pass. Spending the four favor does not consume the permit point. A second use is blocked until its cooldown expires.

RoyalPermits_Empire.xml · RoyalTitlePermitDef.minTitle / prerequisite / permitPointCost · Pawn_RoyaltyTracker.GetPermitPoints / AddPermit · RoyalTitlePermitWorker

## Royal ascent is a protection job

The endgame ascent script asks for a current Imperial Stellarch and only becomes acceptable when the colony has a Count or higher Imperial title holder and can meet bedroom requirements for the lodgers. It makes the Stellarch one of the visitors. The colony must keep the guest’s mood above the quest’s threshold while providing royal needs.

The shuttle delay is 720,000 ticks, or 12 days. When the pickup signal occurs, the player can send the required Stellarch and accept extra colonists. If the guest dies before pickup, the quest fails and applies −5 Imperial goodwill. If the Empire becomes hostile, a quest failure signal is set. Map removal also ends the quest as a failure.

Royal ascent is gated by more than a high title. It needs the right Empire state, suitable sleeping rooms, a generated Stellarch, a safe home map and survival through the visit. A damaged relationship can block acceptance or fail an active quest.

Hospitality/Script_EndGame_RoyalAscent.xml · QuestNode_RequirementsToAcceptColonistWithTitle · QuestNode_RequirementsToAcceptBedroom · QuestNode_ShuttleDelay · QuestPart_End

## Failure cases to check

- No ceremony. Check whether the pawn belongs to the player, has Royalty enabled and has enough faction favor for the next title.
- Ceremony cannot be accepted. Assign the required throne and satisfy its room requirements. Check map danger and pawn location.
- Permit unavailable. Check permit points, minimum title, prerequisite, favor, cooldown, map layer and target.
- Ascent quest not offered. Check the Count threshold, bedroom acceptance rules and whether a Stellarch is available.
- Active ascent fails. Protect the visitor, avoid faction hostility and keep the home map intact until shuttle pickup.

Static inspection of RimWorld 1.7.5041 rev1065 and the installed Royalty definitions. Title text, throne-room constraints and permit costs can change with XML patches. The social consequences and live quest timings were not tested in a save.
