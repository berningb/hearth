# Relationships and social life

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/social.html)

RimWorld stores directional opinions, direct relationships, memories and interaction rules. One compliment or insult changes a relationship through its own event and thoughts. A shared faction alone can make two pawns count as knowing each other, but it does not make them friends.

## When can a conversation happen?

A pawn must have the social interaction tracker, be capable of talking, awake and not burning. Mental states, duties, draft status and social mode can further restrict random interactions. The maximum ordinary interaction range is six cells. After more than 320 ticks since the last interaction, the ordinary random branch checks on a 60-tick cadence. Mean intervals for quiet, normal and super-active modes are 22,000, 6,600 and 550 ticks. A pending failed attempt has a separate retry path.

## Opinion, memory and relationships

Each pawn computes an opinion of another. The direction matters. A colonist can like a friend who dislikes them. Direct relations such as parent, lover and spouse are stored separately from the opinion number. Memories of events involving a named pawn feed later reactions. Shared ideology, traits, appearance, actions and history can add further thoughts.

Friend threshold is +20. Rival threshold is −20. These labels follow opinion values, while direct family and partnership links remain distinct.

## Romance is a gated attempt

A random romance attempt has no weight in the tutorial, when either pawn is juvenile, when the initiator is inhumanized, or when they already have a love relation. A factor below 0.15 or either opinion below the calculated minimum also stops selection. The base minimum is +5, with other relationship and history factors changing the effective threshold.

If an attempt is chosen, success is a separate roll. The chance combines the recipient’s secondary romance factor, opinion, existing partners and compatibility factors, then clamps from zero to one. For an ordinary attempt with neutral partner and attraction factors, a recipient opinion of 62 contributes (62 − 5) / 95 = 0.6. With a base chance of 0.6 this gives 36% success after selection. Modifiers mean an eligible pair still may never attempt romance in a given period.

The breakup worker starts from weight 0.02 and scales it with the initiator’s opinion. A spouse multiplies the weight by 0.4. Targeted psychic love multiplies it by 0.1. These are relative selection weights, not daily probabilities. The initiator chooses among negative social memories as a breakup reason, weighted toward stronger offences. The recipient can gain a “broke up with me” memory.

## Conflict and exceptions

Negative interactions such as insults and slights have their own weights, modified by a negative-interaction factor. They can be suppressed for some slave and free-pawn combinations. Social interaction selection and physical fighting are different systems. A social slight does not directly imply a brawl. A social fight requires its own job/state path and can be affected by violence capability, faction, duty and danger rules.

When a fight is possible, the recipient’s opinion of the initiator scales the base fight chance. At −100 the multiplier is 4. At neutral it is 1. At +100 it is 0.6. Movement, manipulation, health, traits and age difference also matter. A successful fight check tries to put both pawns into the social fighting state.

Pawn_InteractionsTracker.SocialFightChance / StartSocialFight · InteractionWorker_Breakup.RandomSelectionWeight · InteractionWorker_RomanceAttempt.SuccessChance

## Useful implementation model

- Keep opinion directional and derived from named memories and stable traits.
- Store family and partnership links separately from numeric opinion.
- Gate romance before rolling for success. Show the main reason an attempt was unavailable.
- Use separate systems for conversation, hostile words and physical combat.

Installed RimWorld 1.7.5041 rev1065. Evidence inspected with ILSpy in Pawn_InteractionsTracker, SocialInteractionUtility, InteractionWorker_RomanceAttempt, InteractionWorker_Breakup, InteractionWorker_Slight, InteractionWorker_Insult, RelationsUtility and Pawn_RelationsTracker. XML definitions and live saves were not exhaustively traced. Random selection weights are not observed daily probabilities.
