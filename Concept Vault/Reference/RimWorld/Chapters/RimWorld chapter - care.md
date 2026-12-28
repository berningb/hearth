# Wardens and animal handlers

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/care.html)

Two workers can walk up to a target and talk, yet their jobs resolve very differently. A warden normally chips away at resistance. An animal handler can roll for an immediate taming result.

## Why a prisoner still has not joined

The warden checks care eligibility and mental state. For ordinary recruiting or resistance reduction, the prisoner must be scheduled for interaction and awake. A downed prisoner must be in bed. The warden must be able to talk and reserve the prisoner. A reduce-only order stops producing this work once resistance reaches zero.

Ordinary resistance loss starts at one point and multiplies by negotiation ability, the prisoner’s current mood factor and the prisoner’s opinion factor toward this warden. Mood factors at 0%, 50% and 100% are 0.2, 1 and 1.5. Opinion factors at −100, 0 and +100 are 0.5, 1 and 1.5. Loss cannot exceed remaining resistance.

With negotiation ability 1, half mood and neutral opinion, one visit removes 1 point. At full mood and +100 opinion the same visit can remove 2.25. If only 0.4 remains, the visit removes 0.4. In the ordinary resistance branch, reaching zero finishes that reduction. A later eligible recruitment interaction can bring the prisoner into the colony. Inspired recruitment has a separate exception.

Escape is a separate system. A prisoner normally has to be awake to initiate a break. Movement capacity divides the base mean interval after clamping between 0.01 and 1. A pawn with 50% movement therefore has twice the base interval before other modifiers. Doors, recent escapes, health and special restrictions can affect the result. Mean intervals are not countdowns.

WorkGiver_Warden_Chat · InteractionWorker_RecruitAttempt.Interacted · PrisonBreakUtility.InitiatePrisonBreakMtbDays / CanParticipateInPrisonBreak

## Taming and keeping skills

Ordinary taming multiplies the handler’s tame chance by a wildness curve. At 0%, 50% and 100% wildness the factors are 2, 1 and 0 respectively. A handler with 20% base chance against 75% wildness starts at 10% before other adjustments. Special cases can bypass that path.

Requesting an advanced skill recursively requests prerequisites. When decay is due, the game picks among skills with progress, excluding prerequisites of other skills still in progress. It takes one step off the chosen skill. Reaching zero can remove a learned skill. Tameness can be exempt. The base interval runs from 12 days at zero wildness to six at full wildness. At half wildness that is nine days, subject to the tracker’s pauses and resets.

## Why a handler leaves an animal where it is

Retrieving a roaming animal and balancing occupied pens use different configurations of the same work giver. A release-to-wild designation or forbidden position can exclude a candidate. A hitching post can be a fallback. The balancing comparison uses total body size per district cell, so a pen containing two large animals can be more crowded than one with four small animals.

Compare projected densities after a move. The candidate pen would hold 5 body-size units in 100 cells and the other would retain 7 in 100. The comparison is 0.05 × 1.2 < 0.07, so the candidate is better. At 6 versus 7 the comparison fails. The margin discourages moves for tiny differences.

InteractionWorker_RecruitAttempt · Pawn_TrainingTracker.SetWantedRecursive · TrainableUtility.DegradationPeriodTicks · WorkGiver_TakeToPen · AnimalPenBalanceCalculator.IsBetterPen. Static examples omit individual animal restrictions and live scheduling.
