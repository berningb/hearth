# Script explorer

[[RimWorld field guide]] · [[RimWorld open questions]]

[Open interactive chapter](../Web/scripts.html)

131 incidents, 151 quest scripts and 68 social interactions loaded by RimWorld 1.7.5041. Open a row to see its worker, installed XML file, declared settings and links to related scripts.

## Read the live results

At tick 242, incidents were checked against the map first, then the world if the map was an invalid target. Quest weights use 500 points. Interaction counts show ordered pairs with positive random weight. See test conditions and limits.

## How to follow a script

Each outline shows explicit class declarations in XML document order. Indentation follows nested classes. A branch can pass over entire groups. Settings are scalar fields in the original declaration. Inheritance, patches and runtime decisions can change the result. Links show exact name references in these 350 declarations, so dynamic references and calls from code can be missing. A supporting script can run even though it has no independent draw.
