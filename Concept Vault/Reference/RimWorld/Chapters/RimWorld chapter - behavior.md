# Behavior explorer

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/behavior.html)

1,179 named declarations across 27 families from Core and all five expansions. Search for a job driver, think tree, duty, ability, raid strategy or ritual. These are installed XML records. They have not all been exercised in game.

## Trace a colonist’s work

Start with Humanlike to inspect nested decision nodes. Follow a treeDef to see what a subtree can decide. Then look up HaulGeneral for the work type and giver, and HaulToCell for the driver. The giver’s code bridges those last two records. See the measured delivery.

## Reading the outline

Indented classes show XML nesting in declaration order. Arrows show selected fields. A priority node, a conditional and a random choice interpret children differently. Parent templates, code and expansion patches can add or replace behavior. Links find matching names in these files, including ambiguous names across families. Treat them as leads and check the class before inferring a call.
