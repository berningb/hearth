# RimWorld simulation chains

[[RimWorld class review|Review of 7,184 leads]] · [[RimWorld dependency map|Dependency map]] · [Search source paths](Web/review.html)

<!-- chains start -->
Start with [[RimWorld connected examples|twelve complete scenarios]] or [search decisions and compiled callbacks](Web/chains.html). See [[RimWorld code coverage]] for scope and limitations.

The method view includes generated code such as the two dropdown callbacks in Assign → Carry. Search for SetCountForGroup to see the compiler-generated caller. A reference shows a possible connection. Read the surrounding checks before inferring that the action happens.
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]] · [All chains as CSV](Web/simulation-chains.csv)

520 source traces across 53 topics. Each trace follows a trigger through selection, a state change and a failure or alternate branch. Links open the local method index. The installed assembly and definitions are from 1.7.5041 rev1065.

These traces extend the 382 questions. Some follow different parts of the same investigation. The 40 unresolved measurements and comparisons retain their original status.

## Storage and hauling

- [[RW 49 - Storage and hauling#49.01|49.01 · How does a shelf keep its settings from blueprint through completion?]]
- [[RW 49 - Storage and hauling#49.02|49.02 · How do cancellation and failed construction differ for linked storage that is still being built?]]
- [[RW 49 - Storage and hauling#49.03|49.03 · What happens to shared settings when linking or unlinking shelves?]]
- [[RW 49 - Storage and hauling#49.04|49.04 · How does a storage priority edit reach the hauling and merging lists?]]
- [[RW 49 - Storage and hauling#49.05|49.05 · What happens when a chosen storage cell changes before the hauler reaches it?]]
- [[RW 49 - Storage and hauling#49.06|49.06 · Can two pawns claim the last shelf cell for different stacks?]]
- [[RW 49 - Storage and hauling#49.07|49.07 · What happens when a carried stack only partly fits on arrival?]]
- [[RW 49 - Storage and hauling#49.08|49.08 · How does a stack merge free a slot and when can the merge still fail?]]
- [[RW 49 - Storage and hauling#49.09|49.09 · How does deleting a stockpile change both stored items and a bill’s chosen output?]]
- [[RW 49 - Storage and hauling#49.10|49.10 · How can an in-flight material delivery survive another pawn turning its blueprint into a frame?]]

## Inventory and supplies

- [[RW 50 - Inventory and supplies#50.01|50.01 · How does changing medical stock affect the pawn’s next pickup?]]
- [[RW 50 - Inventory and supplies#50.02|50.02 · How does a colonist pack a meal before getting hungry?]]
- [[RW 50 - Inventory and supplies#50.03|50.03 · What happens when the player clicks Consume on held food?]]
- [[RW 50 - Inventory and supplies#50.04|50.04 · How can a scheduled dose bring spare drugs into personal stock?]]
- [[RW 50 - Inventory and supplies#50.05|50.05 · What remains in an inventory after an Unload Everything order?]]
- [[RW 50 - Inventory and supplies#50.06|50.06 · How does a doctor take medicine from stock or a carrier, and when is it actually spent?]]
- [[RW 50 - Inventory and supplies#50.07|50.07 · How does a reloadable garment or equipment ability get new charges?]]
- [[RW 50 - Inventory and supplies#50.08|50.08 · What does Gear’s Drop button do to held items, worn clothing and mechanitor bandwidth?]]
- [[RW 50 - Inventory and supplies#50.09|50.09 · How does canceled caravan loading distinguish the packer’s own items from cargo?]]

## Bills and unfinished work

- [[RW 51 - Bills and unfinished work#51.01|51.01 · What becomes persistent when a pawn starts long crafting work?]]
- [[RW 51 - Bills and unfinished work#51.02|51.02 · Why does reassigning a bill sometimes block a replacement crafter, then later let them start fresh?]]
- [[RW 51 - Bills and unfinished work#51.03|51.03 · Can a compatible bill on a different bench finish an orphaned item?]]
- [[RW 51 - Bills and unfinished work#51.04|51.04 · What survives deleting an active ordinary crafting bill?]]
- [[RW 51 - Bills and unfinished work#51.05|51.05 · Does pasting a bill duplicate its unfinished item or just its settings?]]
- [[RW 51 - Bills and unfinished work#51.06|51.06 · Why can a bill start and then fail when another pawn consumes part of a selected stack?]]
- [[RW 51 - Bills and unfinished work#51.07|51.07 · Who clears a bench, and why can selecting a recipe cause hauling instead of production?]]
- [[RW 51 - Bills and unfinished work#51.08|51.08 · Why might a crafting pawn bring fuel before taking ingredients, or abandon a partly completed job after a blackout?]]
- [[RW 51 - Bills and unfinished work#51.09|51.09 · When does a produced item count as completed if delivery fails?]]
- [[RW 51 - Bills and unfinished work#51.10|51.10 · Why can a target-count bill remain paused below its production target?]]

## Orders and recovery

- [[RW 52 - Orders and recovery#52.01|52.01 · Why can replacing an order lose the old queue even when the new job fails?]]
- [[RW 52 - Orders and recovery#52.02|52.02 · What happens if a previously accepted order can no longer reserve its target?]]
- [[RW 52 - Orders and recovery#52.03|52.03 · What wins when a target vanishes just as a step could finish?]]
- [[RW 52 - Orders and recovery#52.04|52.04 · Why can two interruption paths cause different waits?]]
- [[RW 52 - Orders and recovery#52.05|52.05 · Can a melee attacker change targets instead of waiting after path failure?]]
- [[RW 52 - Orders and recovery#52.06|52.06 · Can turning off work leave the pawn doing it?]]
- [[RW 52 - Orders and recovery#52.07|52.07 · How does a forced reservation displace another worker?]]
- [[RW 52 - Orders and recovery#52.08|52.08 · Which claims disappear when a job ends on one of several maps?]]
- [[RW 52 - Orders and recovery#52.09|52.09 · How can a drafted move displace an allied pawn?]]
- [[RW 52 - Orders and recovery#52.10|52.10 · What happens to queued orders when a pawn jumps?]]
- [[RW 52 - Orders and recovery#52.11|52.11 · Does every hit make a worker reconsider its task?]]
- [[RW 52 - Orders and recovery#52.12|52.12 · Why can a pawn reserve a work target then carry something else first?]]

## Colony size and simulation cost

- [[RW 53 - Colony size and simulation cost#53.01|53.01 · How does adding eligible work types change a pawn's next job search?]]
- [[RW 53 - Colony size and simulation cost#53.02|53.02 · When does looking for one working target touch the whole map rather than local regions?]]
- [[RW 53 - Colony size and simulation cost#53.03|53.03 · When does one wall or terrain edit schedule a larger connected rebuild?]]
- [[RW 53 - Colony size and simulation cost#53.04|53.04 · How much of a growing storage layout is reconsidered each tick?]]
- [[RW 53 - Colony size and simulation cost#53.05|53.05 · Can a reachability result be reused between nearby construction or hauling candidates?]]
- [[RW 53 - Colony size and simulation cost#53.06|53.06 · What happens when many pawns request paths before the next tick?]]
- [[RW 53 - Colony size and simulation cost#53.07|53.07 · What work is shifted into indexing every time the colony spawns or removes an object?]]
- [[RW 53 - Colony size and simulation cost#53.08|53.08 · What continues to run on a second colony map while the camera watches the first?]]
- [[RW 53 - Colony size and simulation cost#53.09|53.09 · What changes when pawns arrive or depart and tables next request a colonist list?]]
- [[RW 53 - Colony size and simulation cost#53.10|53.10 · Does mass construction regenerate every mesh section in one shot?]]

## Expansion interactions

- [[RW 54 - Expansion interactions#54.01|54.01 · Do Ideology darklight braziers count for an Imperial throne room?]]
- [[RW 54 - Expansion interactions#54.02|54.02 · Can Royalty's Empire generate an Odyssey Starjack using Biotech xenotypes?]]
- [[RW 54 - Expansion interactions#54.03|54.03 · What changes an Ideology growth-vat precept thought in a Biotech colony?]]
- [[RW 54 - Expansion interactions#54.04|54.04 · What does an Ideology Archonexus relocation do to active Anomaly, Biotech and Odyssey progression?]]
- [[RW 54 - Expansion interactions#54.05|54.05 · Can Odyssey fishing produce Biotech or Anomaly items instead of a fish?]]
- [[RW 54 - Expansion interactions#54.06|54.06 · What does Biotech pollution do to Odyssey catches?]]
- [[RW 54 - Expansion interactions#54.07|54.07 · Can an Anomaly ghoul get Odyssey's blood warmer?]]
- [[RW 54 - Expansion interactions#54.08|54.08 · Does Anomaly ghoul infusion erase Biotech genes or displace Ideology and Royalty state?]]

## Construction and utilities

- [[RW 55 - Construction and utilities#55.01|55.01 · When does a valid blueprint produce a blocker-removal job instead of placement failing?]]
- [[RW 55 - Construction and utilities#55.02|55.02 · Can a replacement tear down the old building without guaranteeing its successor?]]
- [[RW 55 - Construction and utilities#55.03|55.03 · What happens when an install blueprint loses its original crate or reinstallation target?]]
- [[RW 55 - Construction and utilities#55.04|55.04 · What does FullRefund do to objects under a newly completed footprint?]]
- [[RW 55 - Construction and utilities#55.05|55.05 · How does removing a floor invalidate a building plan without directly cancelling it?]]
- [[RW 55 - Construction and utilities#55.06|55.06 · Why does changing a power switch update an entire circuit instead of only one device?]]
- [[RW 55 - Construction and utilities#55.07|55.07 · What happens to a powered appliance when its specific conduit disappears?]]
- [[RW 55 - Construction and utilities#55.08|55.08 · Why can atomic refueling deliver material but leave a machine empty?]]
- [[RW 55 - Construction and utilities#55.09|55.09 · Can a deconstructed fuelled appliance return unspent fuel as well as construction materials?]]

## Care and relationships

- [[RW 56 - Care and relationships#56.01|56.01 · How does a hungry baby's feed source change who moves or consumes supplies?]]
- [[RW 56 - Care and relationships#56.02|56.02 · How does an urgent childcare job pick a safer place if the crib is too cold?]]
- [[RW 56 - Care and relationships#56.03|56.03 · How do a child's birthday options become actual passions, and what if a gene suppresses one?]]
- [[RW 56 - Care and relationships#56.04|56.04 · What makes an accepted proposal become a completed marriage, and when can the ceremony be called off?]]
- [[RW 56 - Care and relationships#56.05|56.05 · Can a rescue quest count its pickup before the patient reaches bed?]]
- [[RW 56 - Care and relationships#56.06|56.06 · When does an arrest request turn into resistance or imprisonment?]]
- [[RW 56 - Care and relationships#56.07|56.07 · What shuts down both halves of a social fight when one pawn can no longer continue?]]
- [[RW 56 - Care and relationships#56.08|56.08 · How does a Run Wild break change the pawn's actual pawn kind and recruitment path?]]
- [[RW 56 - Care and relationships#56.09|56.09 · Which parts of a surgery are committed if the bill is interrupted after anesthesia?]]

## Production and exchange

- [[RW 57 - Production and exchange#57.01|57.01 · Can a player deliberately finish a sale when the trader lacks enough silver?]]
- [[RW 57 - Production and exchange#57.02|57.02 · Why can a legal trade be cancelled by the negotiator before items move?]]
- [[RW 57 - Production and exchange#57.03|57.03 · How does finishing a trade affect faction goodwill and inspired trade?]]
- [[RW 57 - Production and exchange#57.04|57.04 · Does buying a pawn change ownership before orbital delivery?]]
- [[RW 57 - Production and exchange#57.05|57.05 · Why can an orbital purchase arrive near a different beacon from the sale inventory?]]
- [[RW 57 - Production and exchange#57.06|57.06 · Where does an in-person trader put bought goods, and what happens to goods sold back?]]
- [[RW 57 - Production and exchange#57.07|57.07 · When can an incoming purchase change the colony's tracked wealth?]]
- [[RW 57 - Production and exchange#57.08|57.08 · Where does a quest's item reward go if its original delivery map was lost?]]
- [[RW 57 - Production and exchange#57.09|57.09 · Can a quest reward overload a caravan even if every member is already carrying a full load?]]

## Map changes and hazards

- [[RW 58 - Map changes and hazards#58.01|58.01 · How do gas clouds spread through a doorway and dissipate differently under a roof?]]
- [[RW 58 - Map changes and hazards#58.02|58.02 · What happens when deadlife dust reaches a corpse, grave or active shambler?]]
- [[RW 58 - Map changes and hazards#58.03|58.03 · When do snow and sand alter route costs, and do their penalties stack?]]
- [[RW 58 - Map changes and hazards#58.04|58.04 · Why can ground glow differ from the visual brightness of the lamp?]]
- [[RW 58 - Map changes and hazards#58.05|58.05 · How do fish populations follow a terrain edit that connects or disconnects water?]]
- [[RW 58 - Map changes and hazards#58.06|58.06 · Can dirt spill sideways when a tile cannot hold more of its own filth?]]
- [[RW 58 - Map changes and hazards#58.07|58.07 · How does a pawn with serious temperature injury find shelter?]]
- [[RW 58 - Map changes and hazards#58.08|58.08 · Which part of a roof collapse damages occupants, and when is the roof tile cleared?]]
- [[RW 58 - Map changes and hazards#58.09|58.09 · Can escalating fire danger cause a weather roll earlier than the default duration?]]

## World events and travel

- [[RW 59 - World events and travel#59.01|59.01 · How does a long-range scanner create a mineable world site?]]
- [[RW 59 - World events and travel#59.02|59.02 · How do settlement abandonment and gravship departure affect remaining pawns and quest tags?]]
- [[RW 59 - World events and travel#59.03|59.03 · When can a destroyed quest map redirect a scheduled reward or arriving pawn?]]
- [[RW 59 - World events and travel#59.04|59.04 · How does a new faction leader replace an absent quest asker?]]
- [[RW 59 - World events and travel#59.05|59.05 · How does a prisoner-rescue site turn a named prisoner into a recruited colonist?]]
- [[RW 59 - World events and travel#59.06|59.06 · When does a stranded caravan stop moving versus disappear after its last owner dies?]]
- [[RW 59 - World events and travel#59.07|59.07 · When does an emptied temporary encounter map disappear while its world site stays?]]
- [[RW 59 - World events and travel#59.08|59.08 · Can a quest keep a missing pawn eligible for later world events after its map is gone?]]

## Coordination and ownership

- [[RW 60 - Coordination and ownership#60.01|60.01 · Why can changing a mech’s group stop it charging?]]
- [[RW 60 - Coordination and ownership#60.02|60.02 · Which mechs stay controlled when apparel reduces bandwidth?]]
- [[RW 60 - Coordination and ownership#60.03|60.03 · Why can an active mech bill pause while another still fits?]]
- [[RW 60 - Coordination and ownership#60.04|60.04 · How does losing a control group move its members?]]
- [[RW 60 - Coordination and ownership#60.05|60.05 · How can a single escort order change a departing caravan?]]
- [[RW 60 - Coordination and ownership#60.06|60.06 · How do imprisonment, manual disconnection and mechlink removal differ?]]
- [[RW 60 - Coordination and ownership#60.07|60.07 · Which occupant can lose an ordinary bed during reassignment?]]
- [[RW 60 - Coordination and ownership#60.08|60.08 · Why might new partners keep separate beds?]]
- [[RW 60 - Coordination and ownership#60.09|60.09 · Can conversion change sleeping arrangements and sever animal bonds?]]
- [[RW 60 - Coordination and ownership#60.10|60.10 · Can choosing a ritual position assign a bed?]]

## Farms and animal management

- [[RW 61 - Farms and animal management#61.01|61.01 · Why can a crop appear selected after the game warns it cannot be grown there?]]
- [[RW 61 - Farms and animal management#61.02|61.02 · What actually stops when Allow Sowing and Allow Cutting are toggled?]]
- [[RW 61 - Farms and animal management#61.03|61.03 · How do manual harvest and plant-cut designations differ from automatic crop harvesting?]]
- [[RW 61 - Farms and animal management#61.04|61.04 · Does pen auto-cut remove plants immediately when the button is pressed?]]
- [[RW 61 - Farms and animal management#61.05|61.05 · Does adding an example animal in the pen’s Food tab change which livestock gets moved there?]]
- [[RW 61 - Farms and animal management#61.06|61.06 · What does the training checkbox schedule when a new ability has prerequisites?]]
- [[RW 61 - Farms and animal management#61.07|61.07 · When do Follow Drafted and Follow Fieldwork give a pet an actual follow job?]]
- [[RW 61 - Farms and animal management#61.08|61.08 · Does editing a herd limit immediately mark the animal for a manual slaughter order?]]

## Combat orders

- [[RW 62 - Combat orders#62.01|62.01 · What happens to queued work and carried items when Draft is toggled?]]
- [[RW 62 - Combat orders#62.02|62.02 · Does switching off Fire at Will disable all combat actions?]]
- [[RW 62 - Combat orders#62.03|62.03 · Why do pawns in the same drafted group take different actions against one target?]]
- [[RW 62 - Combat orders#62.04|62.04 · How does clicking a weapon gizmo differ from directly ordering a right-click attack?]]
- [[RW 62 - Combat orders#62.05|62.05 · Why does a drafted Go Here order near a map edge sometimes leave the map?]]
- [[RW 62 - Combat orders#62.06|62.06 · How does a drafted field-tend order pick medicine and keep a patient still?]]
- [[RW 62 - Combat orders#62.07|62.07 · How does Carry to Exit choose between a portal and a normal caravan edge?]]
- [[RW 62 - Combat orders#62.08|62.08 · Why can Capture be unavailable while Rescue is possible for the same downed pawn?]]

## Schedule and policy controls

- [[RW 63 - Schedule and policy controls#63.01|63.01 · Does copying a schedule also copy the source pawn's active rest or work state?]]
- [[RW 63 - Schedule and policy controls#63.02|63.02 · Can copying work priorities cancel work that the receiving pawn already started?]]
- [[RW 63 - Schedule and policy controls#63.03|63.03 · When does dragging a new allowed-area assignment immediately stop a pawn's job?]]
- [[RW 63 - Schedule and policy controls#63.04|63.04 · What does copying, inverting or deleting an allowed area do to pawn assignments?]]
- [[RW 63 - Schedule and policy controls#63.05|63.05 · Why can a policy be undeletable while a pawn is away, and what happens to old references?]]
- [[RW 63 - Schedule and policy controls#63.06|63.06 · How does dragging a policy dropdown over multiple pawns apply changes while respecting each target's available menu?]]
- [[RW 63 - Schedule and policy controls#63.07|63.07 · When does the save dialog show its confirmation compared with writing the save file?]]
- [[RW 63 - Schedule and policy controls#63.08|63.08 · Why can two saves list the same game version but only one prompts for a mod mismatch?]]

## Knowledge and unlocks

- [[RW 64 - Knowledge and unlocks#64.01|64.01 · What does a techprof subpersona core finish when its use job completes?]]
- [[RW 64 - Knowledge and unlocks#64.02|64.02 · Can a queued techprint be consumed after its project becomes researched?]]
- [[RW 64 - Knowledge and unlocks#64.03|64.03 · Does a skill textbook cap training by a pawn's displayed aptitude or base level?]]
- [[RW 64 - Knowledge and unlocks#64.04|64.04 · Can an Anomaly research book finish a project outside the colony's selected study topic?]]
- [[RW 64 - Knowledge and unlocks#64.05|64.05 · How does analyzing a Biotech signal chip unlock the next research tier without using the chip up?]]
- [[RW 64 - Knowledge and unlocks#64.06|64.06 · Why does finishing mechtech send a boss warning before any boss appears?]]
- [[RW 64 - Knowledge and unlocks#64.07|64.07 · How does Philophagy pick and transfer a skill when both ritual pawns have different strengths?]]
- [[RW 64 - Knowledge and unlocks#64.08|64.08 · Does Chronophagy age both pawns by the same amount when the invoker reaches the age floor?]]

## Guests and captivity

- [[RW 65 - Guests and captivity#65.01|65.01 · How can one prisoner be queued for conversion and hemogen farming at the same time?]]
- [[RW 65 - Guests and captivity#65.02|65.02 · Who can act on the ideology target chosen in the prisoner tab?]]
- [[RW 65 - Guests and captivity#65.03|65.03 · What changes when Reduce Will is switched to Enslave?]]
- [[RW 65 - Guests and captivity#65.04|65.04 · How does selecting Interrogate differ from a medical inspection for a hidden entity?]]
- [[RW 65 - Guests and captivity#65.05|65.05 · When does the Suppress selection actually increase a slave's suppression?]]
- [[RW 65 - Guests and captivity#65.06|65.06 · What makes a permitted prisoner bloodfeed consume hemogen and change recruitment resistance?]]
- [[RW 65 - Guests and captivity#65.07|65.07 · What does canceling the slave execution confirmation restore?]]

## Shared caches and delayed work

- [[RW 66 - Shared caches and delayed work#66.01|66.01 · Can two active maps repeatedly check different halves of the same-sized storage lists?]]
- [[RW 66 - Shared caches and delayed work#66.02|66.02 · Can the first construction query change the answer for a second material quantity?]]
- [[RW 66 - Shared caches and delayed work#66.03|66.03 · Why might several blueprints trigger only one failed material search?]]
- [[RW 66 - Shared caches and delayed work#66.04|66.04 · Why does closing a room sometimes create no roof work?]]
- [[RW 66 - Shared caches and delayed work#66.05|66.05 · Why can newly included dirt wait even with a free cleaner?]]
- [[RW 66 - Shared caches and delayed work#66.06|66.06 · Why can a damaged building be indexed but receive no repair order?]]
- [[RW 66 - Shared caches and delayed work#66.07|66.07 · How can a distant hostile prevent automatic undrafting?]]
- [[RW 66 - Shared caches and delayed work#66.08|66.08 · Why can planned ritual furniture affect placement guidance?]]

## Outfits and equipment

- [[RW 67 - Outfits and equipment#67.01|67.01 · Is Swap Outfit a guaranteed exchange of everything on the stand?]]
- [[RW 67 - Outfits and equipment#67.02|67.02 · What happens when an ordered garment clashes with clothes already stored on an outfit stand?]]
- [[RW 67 - Outfits and equipment#67.03|67.03 · How does Force Wear from a stand differ from a whole-outfit swap?]]
- [[RW 67 - Outfits and equipment#67.04|67.04 · Does a pawn kind’s apparel budget cap every item generated on a new pawn?]]
- [[RW 67 - Outfits and equipment#67.05|67.05 · Why can a generated pawn gain a free parka or vacuum protection after apparel selection?]]
- [[RW 67 - Outfits and equipment#67.06|67.06 · Can generated clothing start locked or unusable by another pawn?]]

## Character and health controls

- [[RW 68 - Character and health controls#68.01|68.01 · Does changing a starting pawn's life stage or xenotype edit that pawn or generate a replacement?]]
- [[RW 68 - Character and health controls#68.02|68.02 · What does confirming Banish on the Character card actually change?]]
- [[RW 68 - Character and health controls#68.03|68.03 · What happens when a downed patient's medicine category or a doctor's self-tend checkbox changes mid-job?]]
- [[RW 68 - Character and health controls#68.04|68.04 · Why can a meal policy shown in the Health card fail to constrain a meal choice?]]
- [[RW 68 - Character and health controls#68.05|68.05 · How does choosing a specific xenogerm replace the old patient's surgery queue?]]
- [[RW 68 - Character and health controls#68.06|68.06 · Does confirming an unauthorized royal implant immediately trigger a faction penalty?]]

## Manned weapons and threats

- [[RW 69 - Manned weapons and threats#69.01|69.01 · Why can a pawn accept the Man command but leave a gun unmanned?]]
- [[RW 69 - Manned weapons and threats#69.02|69.02 · How does manual mortar loading differ from automatic turret staffing?]]
- [[RW 69 - Manned weapons and threats#69.03|69.03 · What happens when shell settings change after a colonist has loaded a mortar?]]
- [[RW 69 - Manned weapons and threats#69.04|69.04 · Can an artillery target remain selected while Hold Fire is enabled?]]
- [[RW 69 - Manned weapons and threats#69.05|69.05 · Why can the revenant reveal during approach, then change victims before hypnosis?]]
- [[RW 69 - Manned weapons and threats#69.06|69.06 · What connects a successful revenant hypnosis, the flesh sample and its escape state?]]

## Expansion devices and rescue

- [[RW 70 - Expansion devices and rescue#70.01|70.01 · What does ordering a colonist to pilot the Odyssey gravship actually start?]]
- [[RW 70 - Expansion devices and rescue#70.02|70.02 · When does the Odyssey destination picker charge fuel and what happens if the player declines the settlement warning?]]
- [[RW 70 - Expansion devices and rescue#70.03|70.03 · How does a Biotech subcore scanner choose an occupant, consume ingredients and create a core?]]
- [[RW 70 - Expansion devices and rescue#70.04|70.04 · What happens to a Biotech ripscanner occupant when Odyssey moves the occupied building?]]
- [[RW 70 - Expansion devices and rescue#70.05|70.05 · How does the Royalty shuttle-crash rescue schedule pursuers and the replacement shuttle?]]
- [[RW 70 - Expansion devices and rescue#70.06|70.06 · Can a Royalty shuttle-crash rescue pay out if some passengers miss departure?]]

## Job failure conditions

- [[RW 71 - Job failure conditions#71.01|71.01 · What prevents a relic container from being opened when another pawn starts interacting with it?]]
- [[RW 71 - Job failure conditions#71.02|71.02 · Can a disabled mech still be delivered to a charger after it despawns into a colonist's carry slot?]]
- [[RW 71 - Job failure conditions#71.03|71.03 · Why can a wastepack loading job succeed with empty space still in the atomizer?]]
- [[RW 71 - Job failure conditions#71.04|71.04 · Does an ordinary item use continue if the user is moved off its interaction cell during warmup?]]
- [[RW 71 - Job failure conditions#71.05|71.05 · What happens to animals already on ropes when a pen marker goes away during delivery?]]
- [[RW 71 - Job failure conditions#71.06|71.06 · When is a carried book dropped rather than returned to storage after reading?]]

## Sleep and survival

- [[RW 72 - Sleep and survival#72.01|72.01 · Why can changing one humanlike bed to prisoner use affect other beds in the room?]]
- [[RW 72 - Sleep and survival#72.02|72.02 · Can someone own a medical bed, and what does the medical toggle do to former assignments?]]
- [[RW 72 - Sleep and survival#72.03|72.03 · What changes when Use Medical Bed is ordered for a pawn already lying in that bed?]]
- [[RW 72 - Sleep and survival#72.04|72.04 · When does a predator warn the player, and what can break off a hunt before the kill?]]
- [[RW 72 - Sleep and survival#72.05|72.05 · What happens to prey ownership and eating after a predator's chase ends?]]
- [[RW 72 - Sleep and survival#72.06|72.06 · Can a forced extinguish order retarget a nearby fire on the way to its original target?]]
- [[RW 72 - Sleep and survival#72.07|72.07 · How does extinguishing an ally differ from clearing a burning cell?]]

## World layout and furnishings

- [[RW 73 - World layout and furnishings#73.01|73.01 · Where does the wreckage quest place its engine when a 20×20 site cannot fit?]]
- [[RW 73 - World layout and furnishings#73.02|73.02 · How does an outpost generator choose a location and turn the generated buildings into a derelict site?]]
- [[RW 73 - World layout and furnishings#73.03|73.03 · What does a procedural room keep intact before adding its furniture?]]
- [[RW 73 - World layout and furnishings#73.04|73.04 · Why can a generated room contain fewer furniture pieces than its requested count?]]
- [[RW 73 - World layout and furnishings#73.05|73.05 · How does a generated loot crate handle a blocked location or loot it cannot contain?]]
- [[RW 73 - World layout and furnishings#73.06|73.06 · When does a procedural scatter pass relax its placement rules or give up?]]
- [[RW 73 - World layout and furnishings#73.07|73.07 · Which placement rules survive when the preferred pawn spawn cell is blocked?]]

## Social and ritual decisions

- [[RW 74 - Social and ritual decisions#74.01|74.01 · What does Begin actually commit after a ritual roster has been planned?]]
- [[RW 74 - Social and ritual decisions#74.02|74.02 · Can a guest leave a ritual without canceling it for everyone?]]
- [[RW 74 - Social and ritual decisions#74.03|74.03 · When does Cancel Ritual still run an outcome worker?]]
- [[RW 74 - Social and ritual decisions#74.04|74.04 · When is a role selected from the Social card actually assigned or removed?]]
- [[RW 74 - Social and ritual decisions#74.05|74.05 · When does a Social-card romance order consume the cooldown and change the relationship?]]
- [[RW 74 - Social and ritual decisions#74.06|74.06 · Does the Social-card pregnancy switch belong to one pawn or the pair?]]
- [[RW 74 - Social and ritual decisions#74.07|74.07 · How does adding a preferred xenotype change social opinion without changing genes?]]

## Shuttles and quest objects

- [[RW 75 - Shuttles and quest objects#75.01|75.01 · How do two loaders avoid claiming the same shipment twice?]]
- [[RW 75 - Shuttles and quest objects#75.02|75.02 · What changes when cargo merges into an existing stack inside a pod?]]
- [[RW 75 - Shuttles and quest objects#75.03|75.03 · What state does Cancel Loading clear across a pod group?]]
- [[RW 75 - Shuttles and quest objects#75.04|75.04 · Can a shuttle refuse a passenger while seats look empty?]]
- [[RW 75 - Shuttles and quest objects#75.05|75.05 · Why can a passenger leave a stationary shuttle without a launch?]]
- [[RW 75 - Shuttles and quest objects#75.06|75.06 · Can a launch report both extra colonists and satisfied requirements?]]
- [[RW 75 - Shuttles and quest objects#75.07|75.07 · How can a pawn finish a terminal objective before its work step ends?]]
- [[RW 75 - Shuttles and quest objects#75.08|75.08 · What survives an interrupted ancient-door interaction?]]

## Path scoring and obstructions

- [[RW 76 - Path scoring and obstructions#76.01|76.01 · Why can two pawns with the same goal explore different cells?]]
- [[RW 76 - Path scoring and obstructions#76.02|76.02 · How does touching a multi-cell workbench change the goal?]]
- [[RW 76 - Path scoring and obstructions#76.03|76.03 · How are a forbidden grid offset, dangerous ground and fog combined?]]
- [[RW 76 - Path scoring and obstructions#76.04|76.04 · How do water costs change when a pawn has a special swimming cost?]]
- [[RW 76 - Path scoring and obstructions#76.05|76.05 · When does a destroyable wall become a route candidate?]]
- [[RW 76 - Path scoring and obstructions#76.06|76.06 · How does a doorway compete with ordinary terrain cost?]]
- [[RW 76 - Path scoring and obstructions#76.07|76.07 · Why can a pawn reconsider blockers far from both ends of a route?]]
- [[RW 76 - Path scoring and obstructions#76.08|76.08 · Why might two walkable endpoints fail to permit a diagonal step?]]
- [[RW 76 - Path scoring and obstructions#76.09|76.09 · What happens to an older frontier entry after a cheaper route reaches the same cell?]]
- [[RW 76 - Path scoring and obstructions#76.10|76.10 · How can a completed path request still end in a failed job?]]

## Bills and design tools

- [[RW 77 - Bills and design tools#77.01|77.01 · Why does increasing a bill’s target also move its unpause threshold?]]
- [[RW 77 - Bills and design tools#77.02|77.02 · Why might a shelf appear only through a submenu in a bill’s destination selector?]]
- [[RW 77 - Bills and design tools#77.03|77.03 · When does choosing a style or graphic variant affect the next item a bill produces?]]
- [[RW 77 - Bills and design tools#77.04|77.04 · What does a category checkbox change when the thing-filter tree is searched or collapsed?]]
- [[RW 77 - Bills and design tools#77.05|77.05 · What does toggling an Undiscovered Item row do without revealing its name?]]
- [[RW 77 - Bills and design tools#77.06|77.06 · Why does Place Blueprints on a monument sometimes create only part of the plan?]]
- [[RW 77 - Bills and design tools#77.07|77.07 · When does a completed monument count as destroyed even if its planned parts still stand?]]
- [[RW 77 - Bills and design tools#77.08|77.08 · Does spawning a sketch fail as a whole when one element cannot be placed?]]
- [[RW 77 - Bills and design tools#77.09|77.09 · How does a sketch suggest roofing for closed rooms without roofing an open courtyard?]]
- [[RW 77 - Bills and design tools#77.10|77.10 · What happens after confirming where to plant a special seed item?]]
- [[RW 77 - Bills and design tools#77.11|77.11 · Which planting orders survive merging or splitting a seed stack?]]
- [[RW 77 - Bills and design tools#77.12|77.12 · Can a full bookcase treat one of its own books differently from a book waiting to be hauled in?]]
- [[RW 77 - Bills and design tools#77.13|77.13 · How does a bookcase book become a reading job and where does the book go afterward?]]

## Genetics and appearance

- [[RW 78 - Genetics and appearance#78.01|78.01 · What is saved when the custom xenotype editor accepts a design?]]
- [[RW 78 - Genetics and appearance#78.02|78.02 · How can an editor show selected genes that do not count toward the biostat totals?]]
- [[RW 78 - Genetics and appearance#78.03|78.03 · Can a loaded xenogerm design start assembly without every pack in its saved template?]]
- [[RW 78 - Genetics and appearance#78.04|78.04 · What can make the xenogerm assembler accept a plan but wait or cancel after starting?]]
- [[RW 78 - Genetics and appearance#78.05|78.05 · Why can a gene still appear in the inspection panel while contributing zero to totals?]]
- [[RW 78 - Genetics and appearance#78.06|78.06 · What happens to a held ovum if genetic assignment fails at fertilization?]]
- [[RW 78 - Genetics and appearance#78.07|78.07 · How does selecting a surrogate bind an embryo item to one surgery, and what can fail after selection?]]
- [[RW 78 - Genetics and appearance#78.08|78.08 · Which growth vat is chosen for a loose embryo, and what happens if power or food runs out?]]
- [[RW 78 - Genetics and appearance#78.09|78.09 · When does a change in condition severity force health and mood to refresh?]]
- [[RW 78 - Genetics and appearance#78.10|78.10 · Can a hidden condition progress before it appears and when will doctors consider it?]]
- [[RW 78 - Genetics and appearance#78.11|78.11 · When do new traits suppress existing traits, and what keeps a trait suppressed after a gene changes?]]
- [[RW 78 - Genetics and appearance#78.12|78.12 · Does accepting a haircut or tattoo commit it immediately, and why can the hair color lag behind?]]
- [[RW 78 - Genetics and appearance#78.13|78.13 · How does an apparel color picked in the styling dialog become actual dyed clothing?]]

## Travel and cargo decisions

- [[RW 79 - Travel and cargo decisions#79.01|79.01 · What happens to later waypoints when a forming caravan accepts a planned route?]]
- [[RW 79 - Travel and cargo decisions#79.02|79.02 · How does the world route planner keep multi-leg travel estimates consistent?]]
- [[RW 79 - Travel and cargo decisions#79.03|79.03 · What happens to replaced clothing and weapons when equipping caravan gear from the world tab?]]
- [[RW 79 - Travel and cargo decisions#79.04|79.04 · Where does dragged gear go when unequipped into caravan inventory?]]
- [[RW 79 - Travel and cargo decisions#79.05|79.05 · Why does removing one uncollected item from a forming caravan stop multiple haulers?]]
- [[RW 79 - Travel and cargo decisions#79.06|79.06 · Does removing a loaded item from a forming caravan drop it into the world or edit the manifest?]]
- [[RW 79 - Travel and cargo decisions#79.07|79.07 · Why does the transport loading window sometimes warn about movement even though the pods can hold the cargo?]]
- [[RW 79 - Travel and cargo decisions#79.08|79.08 · How does editing a loading group preserve or discard work already done?]]
- [[RW 79 - Travel and cargo decisions#79.09|79.09 · How are unassigned cargo counts spread across multiple transporters?]]
- [[RW 79 - Travel and cargo decisions#79.10|79.10 · Why can a cargo row show a mass threshold without blocking a larger selection?]]
- [[RW 79 - Travel and cargo decisions#79.11|79.11 · Why can a food row show a short spoilage estimate even if the freshest stacks will be loaded?]]
- [[RW 79 - Travel and cargo decisions#79.12|79.12 · Who comes along when a pawn casts Farskip from a map versus a world caravan?]]
- [[RW 79 - Travel and cargo decisions#79.13|79.13 · What does Farskip do differently when aimed at a loaded map or at an allied caravan?]]

## Interface and settings

- [[RW 80 - Interface and settings#80.01|80.01 · Can the research search find a project by an item it unlocks?]]
- [[RW 80 - Interface and settings#80.02|80.02 · Can research start when it unlocks structures the colony's ideologies cannot design?]]
- [[RW 80 - Interface and settings#80.03|80.03 · Does dragging a mod while searching change its actual load order?]]
- [[RW 80 - Interface and settings#80.04|80.04 · What happens when a saved mod list includes packages missing from this installation?]]
- [[RW 80 - Interface and settings#80.05|80.05 · When does a screen resolution change roll back automatically?]]
- [[RW 80 - Interface and settings#80.06|80.06 · How does Options discover and save an individual mod's settings panel?]]
- [[RW 80 - Interface and settings#80.07|80.07 · Does the stat search remove nonmatches or navigate within the full list?]]
- [[RW 80 - Interface and settings#80.08|80.08 · What does changing materials in a buildable's info card actually recalculate?]]
- [[RW 80 - Interface and settings#80.09|80.09 · Which History entries survive the 200-entry limit and what does pinning persist?]]
- [[RW 80 - Interface and settings#80.10|80.10 · How do History graph samples and historical event markers turn into dates?]]
- [[RW 80 - Interface and settings#80.11|80.11 · What changes immediately when the player chooses another storyteller mid-save?]]
- [[RW 80 - Interface and settings#80.12|80.12 · How are Custom difficulty values initialized and reset from a preset?]]

## Expansion encounters

- [[RW 81 - Expansion encounters#81.01|81.01 · Why can an unnatural corpse return after destruction or escape a container?]]
- [[RW 81 - Expansion encounters#81.02|81.02 · How does an unnatural corpse turn into an awoken attacker and complete its lethal action?]]
- [[RW 81 - Expansion encounters#81.03|81.03 · Can the awoken corpse pursue its victim between maps, and when does downing defeat it?]]
- [[RW 81 - Expansion encounters#81.04|81.04 · What happens if a creepjoiner is attacked, arrested, released or breaks out?]]
- [[RW 81 - Expansion encounters#81.05|81.05 · Can arrest prevent a creepjoiner's latent psychic agony or other downside?]]
- [[RW 81 - Expansion encounters#81.06|81.06 · How does carrying a downed shambler affect its attempt to rise?]]
- [[RW 81 - Expansion encounters#81.07|81.07 · How does one shambler seeing or taking a hit alert the others?]]
- [[RW 81 - Expansion encounters#81.08|81.08 · How does a fleshmass source choose a growth cell and recover from cut tendrils?]]
- [[RW 81 - Expansion encounters#81.09|81.09 · When does tearing down active fleshmass provoke a fleshbeast counterattack?]]
- [[RW 81 - Expansion encounters#81.10|81.10 · What happens to a fleshmass source's network if the source leaves on an Odyssey gravship?]]
- [[RW 81 - Expansion encounters#81.11|81.11 · What happens after a colony mech loses effective control, and can it pull nearby mechs into a feral event?]]
- [[RW 81 - Expansion encounters#81.12|81.12 · How does a warqueen release war urchins and what happens to them when the carrier is destroyed?]]
- [[RW 81 - Expansion encounters#81.13|81.13 · How does warqueen steel autofill select a hauling job and why can its low-resources warning stay on?]]
- [[RW 81 - Expansion encounters#81.14|81.14 · What does the recurring mental break from an unnatural corpse make its victim target?]]

## Targeting and injury

- [[RW 82 - Targeting and injury#82.01|82.01 · Why does target posture affect the hit tooltip and projectile arrival at different stages?]]
- [[RW 82 - Targeting and injury#82.02|82.02 · What happens when a wild-miss trajectory would cross a nearby wall?]]
- [[RW 82 - Targeting and injury#82.03|82.03 · Why can a scatter tooltip differ from a forced-miss weapon's real launch distribution?]]
- [[RW 82 - Targeting and injury#82.04|82.04 · Why can smoke or broadshield apparel activate when a shot hits nearby?]]
- [[RW 82 - Targeting and injury#82.05|82.05 · How do actual target, intended target and shooter guilt survive a bullet interception?]]
- [[RW 82 - Targeting and injury#82.06|82.06 · How can one DamageInfo packet create multiple injury attempts?]]
- [[RW 82 - Targeting and injury#82.07|82.07 · How can a defender hold a shooting position near an ally instead of chasing?]]
- [[RW 82 - Targeting and injury#82.08|82.08 · Can collateral risk change automatic target selection before a projectile exists?]]

## Transfer and ownership rules

- [[RW 83 - Transfer and ownership rules#83.01|83.01 · Why can normal sarcophagus hauling register a burial without granting the first-burial memory?]]
- [[RW 83 - Transfer and ownership rules#83.02|83.02 · When does the drafted corpse menu offer burial even though the corpse is already stored?]]
- [[RW 83 - Transfer and ownership rules#83.03|83.03 · How does a drafted corpse-display order pick a cage and produce blood and visual feedback on delivery?]]
- [[RW 83 - Transfer and ownership rules#83.04|83.04 · Can a player-forced haul displace other haulers who already claimed all remaining container space?]]
- [[RW 83 - Transfer and ownership rules#83.05|83.05 · What happens to a whole food unit that contains more nutrition than a biosculpter pod still needs?]]
- [[RW 83 - Transfer and ownership rules#83.06|83.06 · Can gear that pawns are barred from taking still count toward a production target?]]
- [[RW 83 - Transfer and ownership rules#83.07|83.07 · Can two recipe requirements allocate from one physical stack without sending two pickups for that stack?]]
- [[RW 83 - Transfer and ownership rules#83.08|83.08 · Why does cancelling a gestator bill return materials during gathering but destroy an unreleased finished mech?]]

## Footprints and visual placement

- [[RW 84 - Footprints and visual placement#84.01|84.01 · How does a rotated multi-cell object move between cell-grid entries?]]
- [[RW 84 - Footprints and visual placement#84.02|84.02 · Does a billiards table need clear diagonal corners as well as clear sides?]]
- [[RW 84 - Footprints and visual placement#84.03|84.03 · Why can an attached monolith piece select the parent and show brackets wider than its base?]]
- [[RW 84 - Footprints and visual placement#84.04|84.04 · Why does a royal shuttle preview reject a clear footprint when its doorway cell is blocked?]]
- [[RW 84 - Footprints and visual placement#84.05|84.05 · Does the visible turret gun in a placement ghost use a separate graphic and center?]]
- [[RW 84 - Footprints and visual placement#84.06|84.06 · When does hit-point damage redraw a building's scratches, and what area do they use?]]
- [[RW 84 - Footprints and visual placement#84.07|84.07 · What happens to smoothing orders when a solid building appears or disappears over their cells?]]
- [[RW 84 - Footprints and visual placement#84.08|84.08 · How does fog collect a soft edge on the visible side of one map cell?]]
- [[RW 84 - Footprints and visual placement#84.09|84.09 · Why can a visual targeting line end away from the target's cell center?]]

## Signals and event dispatch

- [[RW 85 - Signals and event dispatch#85.01|85.01 · Does accepting a desperate joiner award charity development points before the pursuing threat arrives?]]
- [[RW 85 - Signals and event dispatch#85.02|85.02 · How does a settlement trade request turn its slate values and caravan delivery into a quest reward?]]
- [[RW 85 - Signals and event dispatch#85.03|85.03 · Why can recent faction goodwill history differ from the visible goodwill change?]]
- [[RW 85 - Signals and event dispatch#85.04|85.04 · What makes a sky-lantern festival target usable, and why can it still reject assigned participants?]]
- [[RW 85 - Signals and event dispatch#85.05|85.05 · When can a new colonist connect to a Gauranlen tree after its connector dies?]]
- [[RW 85 - Signals and event dispatch#85.06|85.06 · Does destroying a Void Awakening structure advance the stage like activating it?]]
- [[RW 85 - Signals and event dispatch#85.07|85.07 · What changes with each Cerebrex stabilizer destruction and with the final core choice?]]
- [[RW 85 - Signals and event dispatch#85.08|85.08 · Who reacts when an Ideology relic is lost or destroyed?]]

## Pawn creation and development

- [[RW 86 - Pawn creation and development#86.01|86.01 · What happens when a pawn request combines a fixed age, age ranges and a newborn option?]]
- [[RW 86 - Pawn creation and development#86.02|86.02 · Can a pawn generation filter be relaxed when it never returns an acceptable pawn?]]
- [[RW 86 - Pawn creation and development#86.03|86.03 · How do backstory, traits and a pawn kind set the starting level of a skill?]]
- [[RW 86 - Pawn creation and development#86.04|86.04 · Can a randomly generated pawn be assigned a skill passion against the ordinary passion budget?]]
- [[RW 86 - Pawn creation and development#86.05|86.05 · How much Medicine practice does one treatment grant with each medicine tier?]]
- [[RW 86 - Pawn creation and development#86.06|86.06 · Whose bedroom triggers the Jealous trait's mood penalty?]]
- [[RW 86 - Pawn creation and development#86.07|86.07 · Does the Joyous Presence mood boost need conversation, proximity or an awake source?]]
- [[RW 86 - Pawn creation and development#86.08|86.08 · Does Work Drive duration use the caster's or the target's ideology?]]
- [[RW 86 - Pawn creation and development#86.09|86.09 · Do work speed and skill learning increase together while mining and researching?]]

## Rendering and feedback

- [[RW 87 - Rendering and feedback#87.01|87.01 · When does a hidden pawn render node suppress its whole subtree?]]
- [[RW 87 - Rendering and feedback#87.02|87.02 · Does a moving pawn reopen the draw-request list on every frame?]]
- [[RW 87 - Rendering and feedback#87.03|87.03 · How can a pawn sprite inherit its parent offset while ignoring parent rotation?]]
- [[RW 87 - Rendering and feedback#87.04|87.04 · How are body-type apparel textures chosen, and why do packs use a different path?]]
- [[RW 87 - Rendering and feedback#87.05|87.05 · Which wound graphics are allowed to show above clothing?]]
- [[RW 87 - Rendering and feedback#87.06|87.06 · How do damage tint, invisibility and statue colors affect a pawn material?]]
- [[RW 87 - Rendering and feedback#87.07|87.07 · How do simultaneous forbidden, unpowered and burning-wick icons combine?]]
- [[RW 87 - Rendering and feedback#87.08|87.08 · Which flecks continue aging while simulation ticks are paused?]]
- [[RW 87 - Rendering and feedback#87.09|87.09 · Does a thrown visual fleck disappear when it hits a wall?]]
- [[RW 87 - Rendering and feedback#87.10|87.10 · Can a culled pawn in the larger shadow rectangle still enter the shadow-only draw branch?]]

## Storage and bill exceptions

- [[RW 88 - Storage and bill exceptions#88.01|88.01 · Who actually rejects a forbidden source in ordinary autonomous hauling?]]
- [[RW 88 - Storage and bill exceptions#88.02|88.02 · Why can a compatible food stack in a prison fail both an ordinary haul and a bonus pickup?]]
- [[RW 88 - Storage and bill exceptions#88.03|88.03 · Can a wild animal stop ordinary corpse hauling even when the colony can reach a grave?]]
- [[RW 88 - Storage and bill exceptions#88.04|88.04 · Can a forced haul start from a foreign shelf despite its current storage priority?]]
- [[RW 88 - Storage and bill exceptions#88.05|88.05 · Why can a queued construction order decline to reuse material already in the builder's hands?]]
- [[RW 88 - Storage and bill exceptions#88.06|88.06 · Why can dispatching material for one new floor first strip a different floor nearby?]]
- [[RW 88 - Storage and bill exceptions#88.07|88.07 · Why does painting a manual Haul designation sometimes fail on an item that could still move to better storage?]]
- [[RW 88 - Storage and bill exceptions#88.08|88.08 · Does a dumping zone just have a different label from a stockpile, or does it start with different item rules?]]
- [[RW 88 - Storage and bill exceptions#88.09|88.09 · Does hiding a stockpile disable hauling or only hide its map overlay?]]
- [[RW 88 - Storage and bill exceptions#88.10|88.10 · Can a reading policy reject a risky book while the storage tab still offers no equivalent risk slider?]]

## Incidents and quest workers

- [[RW 89 - Incidents and quest workers#89.01|89.01 · Why do work sites become rarer even when a colony grows stronger?]]
- [[RW 89 - Incidents and quest workers#89.02|89.02 · Why can a work site belong to a faction absent from ordinary diplomacy?]]
- [[RW 89 - Incidents and quest workers#89.03|89.03 · What actually starts a work site's surprise reinforcement roll?]]
- [[RW 89 - Incidents and quest workers#89.04|89.04 · Why do beggars ask for resources the colony can plausibly provide?]]
- [[RW 89 - Incidents and quest workers#89.05|89.05 · When do delivered gifts count for the beggars' request?]]
- [[RW 89 - Incidents and quest workers#89.06|89.06 · Can the sanguophage meeting use a bedroom or a prison cell?]]
- [[RW 89 - Incidents and quest workers#89.07|89.07 · Why does allowed xenogerm reimplantation complete a sanguophage hosting quest while absorption can betray it?]]
- [[RW 89 - Incidents and quest workers#89.08|89.08 · Does opening the loot complete an Ancient Complex loot quest?]]
- [[RW 89 - Incidents and quest workers#89.09|89.09 · Can an Ancient Complex terminal be destroyed after its data has been collected?]]
- [[RW 89 - Incidents and quest workers#89.10|89.10 · Why can completing every terminal still leave a shuttle Ancient Complex mission unfinished?]]

## Save fields and migration

- [[RW 90 - Save fields and migration#90.01|90.01 · Can a missing save field and a malformed one produce different values for the same setting?]]
- [[RW 90 - Save fields and migration#90.02|90.02 · Can an object reference survive a renamed thing's ID prefix change?]]
- [[RW 90 - Save fields and migration#90.03|90.03 · When are unresolved saved raid members removed from a lord's member list?]]
- [[RW 90 - Save fields and migration#90.04|90.04 · Which key-value pairs survive if a dictionary's saved key or value list is incomplete?]]
- [[RW 90 - Save fields and migration#90.05|90.05 · What does an old, removed prisoner interaction mode become on load?]]
- [[RW 90 - Save fields and migration#90.06|90.06 · Which type does a deep-saved object use if its recorded class no longer exists?]]
- [[RW 90 - Save fields and migration#90.07|90.07 · How do old colored lamps preserve color after their definitions are merged?]]
- [[RW 90 - Save fields and migration#90.08|90.08 · How does an old biosculpter save handle a pawn waiting to enter versus one inside?]]
- [[RW 90 - Save fields and migration#90.09|90.09 · How does an old quest's saved remaining time become today's acceptance deadline?]]

## Hostility and targeting

- [[RW 91 - Hostility and targeting#91.01|91.01 · Why does a predator count as hostile to the whole colony before every colonist would treat it as hostile?]]
- [[RW 91 - Hostility and targeting#91.02|91.02 · Why can a temporary-site caravan still be blocked after visible fighters stop attacking?]]
- [[RW 91 - Hostility and targeting#91.03|91.03 · How does Force Wear decide between a pawn and another outfit stand?]]
- [[RW 91 - Hostility and targeting#91.04|91.04 · Why can an ability take a charge even if no nearby target receives its effect?]]
- [[RW 91 - Hostility and targeting#91.05|91.05 · How can using one ability disable a different command or ritual?]]
- [[RW 91 - Hostility and targeting#91.06|91.06 · Why can a single damage definition remove different HP from a wall, door, plant and corpse?]]
- [[RW 91 - Hostility and targeting#91.07|91.07 · Why can a blast affect a wall with no clear line to its tile, yet damage a large object only once?]]
- [[RW 91 - Hostility and targeting#91.08|91.08 · What distinguishes a skyfaller punching a roof from its actual impact?]]
- [[RW 91 - Hostility and targeting#91.09|91.09 · What happens to cargo when an explosive skyfaller reaches its landing cell?]]

## Population and daily time

- [[RW 92 - Population and daily time#92.01|92.01 · Which pawn trackers are rebuilt when a living pawn leaves and returns to a map?]]
- [[RW 92 - Population and daily time#92.02|92.02 · Which policy and control trackers does a humanlike gain through a faction or life-stage change?]]
- [[RW 92 - Population and daily time#92.03|92.03 · Why can the population graph and an ideology's believer count include different people?]]
- [[RW 92 - Population and daily time#92.04|92.04 · Can a pawn begin a recreational walk and abandon it if the outside conditions change?]]
- [[RW 92 - Population and daily time#92.05|92.05 · Does a scheduled switch interrupt recreation before or after the last joy gain?]]
- [[RW 92 - Population and daily time#92.06|92.06 · Why can a book being carried count as available recreation for a map alert?]]
- [[RW 92 - Population and daily time#92.07|92.07 · Can two colonies run different timetable hours at the same game tick?]]
- [[RW 92 - Population and daily time#92.08|92.08 · Can the same quadrum show different seasons at different colonies?]]
- [[RW 92 - Population and daily time#92.09|92.09 · Why can a pawn's shown food consumption change even when its size stays constant?]]

## Designations and item indexing

- [[RW 93 - Designations and item indexing#93.01|93.01 · How does smoothing become indexed work and what happens when its wall disappears?]]
- [[RW 93 - Designations and item indexing#93.02|93.02 · Why can creating a thing order remove its forbidden flag while loading that order keeps the saved flag?]]
- [[RW 93 - Designations and item indexing#93.03|93.03 · Which carried and contained objects can map search reveal and what does clicking their result select?]]
- [[RW 93 - Designations and item indexing#93.04|93.04 · Why can a vanished or renamed map-search result stick briefly even with a live remove callback?]]
- [[RW 93 - Designations and item indexing#93.05|93.05 · Can a reward summary group stacks that the inventory could not actually merge?]]
- [[RW 93 - Designations and item indexing#93.06|93.06 · Can a generated inhabitant pass the nominal 100 connected cells gate with only a 50-cell starting region?]]
- [[RW 93 - Designations and item indexing#93.07|93.07 · What happens if a recipe sends the object factory missing or unsuitable material?]]
- [[RW 93 - Designations and item indexing#93.08|93.08 · Why can changing material in the architect change an icon's image as well as its tint?]]
- [[RW 93 - Designations and item indexing#93.09|93.09 · When can a valid source sprite be packed into an atlas at half or quarter resolution?]]

## Quest selection and fallback

- [[RW 94 - Quest selection and fallback#94.01|94.01 · When does a C# quest reuse a world pawn or generate a new one even when an eligible pawn exists?]]
- [[RW 94 - Quest selection and fallback#94.02|94.02 · How does the XML quest chooser fall back among a faction leader, a royal asker and no asker?]]
- [[RW 94 - Quest selection and fallback#94.03|94.03 · Why can a quest show fewer reward choices than requested or repeat an item across packages?]]
- [[RW 94 - Quest selection and fallback#94.04|94.04 · How can a quest keep reward parts shared between options and ask for the favor recipient after completion?]]
- [[RW 94 - Quest selection and fallback#94.05|94.05 · How does the Archonexus picker turn goods across maps and caravans into seven selectable item rows?]]
- [[RW 94 - Quest selection and fallback#94.06|94.06 · Which Archonexus choices take effect before the player actually picks the new tile?]]
- [[RW 94 - Quest selection and fallback#94.07|94.07 · How are ideology hair, beard and tattoo choices seeded, and what happens when all styles are filtered out?]]
- [[RW 94 - Quest selection and fallback#94.08|94.08 · How do crafting and trader generation select an Ideology style for the same item definition?]]
- [[RW 94 - Quest selection and fallback#94.09|94.09 · How does a quest letter choose its jump target or replace its recipient list at delivery?]]

## Raids, endings, audio and randomness

- [[RW 95 - Raids, endings, audio and randomness#95.01|95.01 · Who takes over a sapper raid when its specialists disappear?]]
- [[RW 95 - Raids, endings, audio and randomness#95.02|95.02 · Why might a destructive breacher be assigned to guard someone else?]]
- [[RW 95 - Raids, endings, audio and randomness#95.03|95.03 · Can a player block siege placement with an unbuilt blueprint?]]
- [[RW 95 - Raids, endings, audio and randomness#95.04|95.04 · Does twice the siege budget guarantee twice as many guns?]]
- [[RW 95 - Raids, endings, audio and randomness#95.05|95.05 · Which launch consequences happen before the screen fades?]]
- [[RW 95 - Raids, endings, audio and randomness#95.06|95.06 · Can two endings show similar credits yet remove passengers at different times?]]
- [[RW 95 - Raids, endings, audio and randomness#95.07|95.07 · Why can a valid one-shot sound be skipped a second time?]]
- [[RW 95 - Raids, endings, audio and randomness#95.08|95.08 · How does a sound variant become part of the recent-play history?]]
- [[RW 95 - Raids, endings, audio and randomness#95.09|95.09 · Can a looping sound start if the object making it has disappeared?]]
- [[RW 95 - Raids, endings, audio and randomness#95.10|95.10 · Does a seeded choice advance the surrounding simulation random sequence?]]
- [[RW 95 - Raids, endings, audio and randomness#95.11|95.11 · Why can rare event checks use two draws instead of one?]]


## Pursuit and reservations

- [[RW 96 - Pursuit and reservations#96.01|96.01 · When does an escort start following again?]]
- [[RW 96 - Pursuit and reservations#96.02|96.02 · Where can a defender stand when its charge is carried?]]
- [[RW 96 - Pursuit and reservations#96.03|96.03 · When can a shooter stop without looking for better cover?]]
- [[RW 96 - Pursuit and reservations#96.04|96.04 · Can attack claims exceed the preferred number of attackers?]]
- [[RW 96 - Pursuit and reservations#96.05|96.05 · What happens if an ordinary reservation fails midway through work?]]
- [[RW 96 - Pursuit and reservations#96.06|96.06 · Why can a follower start moving even while close to the leader?]]
- [[RW 96 - Pursuit and reservations#96.07|96.07 · Does defending a fixed point use the same search center as protecting an escortee?]]
- [[RW 96 - Pursuit and reservations#96.08|96.08 · Can a seasonal animal check dispatch work for a non-animal?]]
- [[RW 96 - Pursuit and reservations#96.09|96.09 · Can an always-active thought be inactive?]]
- [[RW 96 - Pursuit and reservations#96.10|96.10 · Can a jump start even though the job giver returns NoJob?]]
- [[RW 96 - Pursuit and reservations#96.11|96.11 · Does an occupied escape destination disqualify a jump?]]
- [[RW 96 - Pursuit and reservations#96.12|96.12 · Does reaching an ambush cell always produce a short wait?]]
- [[RW 96 - Pursuit and reservations#96.13|96.13 · When does pursuit clear an invalid enemy from memory?]]
- [[RW 96 - Pursuit and reservations#96.14|96.14 · Does an AI self-cast always ask whether the caster is a valid target?]]
- [[RW 96 - Pursuit and reservations#96.15|96.15 · Can a forced egg-box order bypass the minimum egg count and still fail to start?]]
- [[RW 96 - Pursuit and reservations#96.16|96.16 · Why can a deep-drilling job expire before a resource stack appears?]]
- [[RW 96 - Pursuit and reservations#96.17|96.17 · What changes which marked roof tile is removed first?]]
- [[RW 96 - Pursuit and reservations#96.18|96.18 · Does ejecting a partly filled tank return the fractional fuel?]]
- [[RW 96 - Pursuit and reservations#96.19|96.19 · When can a mechanitor ignore a mech's automatic repair toggle?]]
- [[RW 96 - Pursuit and reservations#96.20|96.20 · Does clearing the deeper of snow or sand leave the other deposit behind?]]
- [[RW 96 - Pursuit and reservations#96.21|96.21 · What can stop a strip order after a pawn has been assigned?]]
- [[RW 96 - Pursuit and reservations#96.22|96.22 · Can a saved trigger reason decide whether a tick transition fires?]]

## Haul orders and gestation

- [[RW 97 - Haul orders and gestation#97.01|97.01 · Why can one haul command queue several different items?]]
- [[RW 97 - Haul orders and gestation#97.02|97.02 · What happens when a forced portal loader already carries something else?]]
- [[RW 97 - Haul orders and gestation#97.03|97.03 · Why can a corpse obsession end at a dining table?]]
- [[RW 97 - Haul orders and gestation#97.04|97.04 · When does a gestated mech acquire its overseer?]]
- [[RW 97 - Haul orders and gestation#97.05|97.05 · When does a dryad tree actually change mode?]]
- [[RW 97 - Haul orders and gestation#97.06|97.06 · How does a forced interaction collect ingredients from multiple stacks?]]
- [[RW 97 - Haul orders and gestation#97.07|97.07 · Can an explicit interaction component resolve to a different slot?]]
- [[RW 97 - Haul orders and gestation#97.08|97.08 · What does the blasting charge’s Detonate command start?]]
- [[RW 97 - Haul orders and gestation#97.09|97.09 · What happens when fresh wort is added to a partly fermented barrel?]]
- [[RW 97 - Haul orders and gestation#97.10|97.10 · Can a pawn empty the fermenting barrel when no better beer storage exists?]]
- [[RW 97 - Haul orders and gestation#97.11|97.11 · Can a single roof job finish more than its reserved cell?]]
- [[RW 97 - Haul orders and gestation#97.12|97.12 · What happens to the zero-growth plant if a sow job is interrupted?]]
- [[RW 97 - Haul orders and gestation#97.13|97.13 · Can a completed milking job produce no milk while still emptying the animal's resource meter?]]
- [[RW 97 - Haul orders and gestation#97.14|97.14 · Does the pawn who lands the final pick hit determine the whole deposit yield?]]
- [[RW 97 - Haul orders and gestation#97.15|97.15 · Can a trader’s preference make the quoted sale price exceed the purchase price?]]

## Blood and resurrection

- [[RW 98 - Blood and resurrection#98.01|98.01 · Does coagulation tend every condition on the patient?]]
- [[RW 98 - Blood and resurrection#98.02|98.02 · Why can a bite give less hemogen than the ability panel suggests?]]
- [[RW 98 - Blood and resurrection#98.03|98.03 · Does one blindness roll cover both eyes after resurrection?]]
- [[RW 98 - Blood and resurrection#98.04|98.04 · How do two resurrectors avoid choosing the same body?]]
- [[RW 98 - Blood and resurrection#98.05|98.05 · Can a mech spend charges even if revival fails?]]
- [[RW 98 - Blood and resurrection#98.06|98.06 · Does a death explosion necessarily destroy both gear and body?]]
- [[RW 98 - Blood and resurrection#98.07|98.07 · Is roar target validation deterministic for the same hearing level?]]
- [[RW 98 - Blood and resurrection#98.08|98.08 · Does Chunkskip always select the geometrically closest rocks?]]
- [[RW 98 - Blood and resurrection#98.09|98.09 · What damage does the brain damage chance effect actually request?]]
- [[RW 98 - Blood and resurrection#98.10|98.10 · What happens if a devourer’s target disappears during the leap?]]
- [[RW 98 - Blood and resurrection#98.11|98.11 · Can interrupted digestion count as complete before the progress bar ends?]]
- [[RW 98 - Blood and resurrection#98.12|98.12 · Does the clotting gene use the same eligibility checks as a tending job?]]
- [[RW 98 - Blood and resurrection#98.13|98.13 · Can tending a wound from a scaria attack still prevent infection?]]
- [[RW 98 - Blood and resurrection#98.14|98.14 · Can a permanent-wound cure remove more than one hediff?]]
- [[RW 98 - Blood and resurrection#98.15|98.15 · What stops deathrest from counting down after lethal injuries?]]
- [[RW 98 - Blood and resurrection#98.16|98.16 · Can an immune pawn's toxic condition stop improving outdoors?]]
- [[RW 98 - Blood and resurrection#98.17|98.17 · Does rot gas exposure immediately infect both lungs?]]
- [[RW 98 - Blood and resurrection#98.18|98.18 · Does suppressing the poisoning message also suppress the health change?]]
- [[RW 98 - Blood and resurrection#98.19|98.19 · Does the 0.5 in cut damage mean a coin flip to spread injury?]]

## Quest references and tile rules

- [[RW 99 - Quest references and tile rules#99.01|99.01 · Can a quest retain a faction reservation after its faction disappears?]]
- [[RW 99 - Quest references and tile rules#99.02|99.02 · How do missing pawn references affect a restored quest?]]
- [[RW 99 - Quest references and tile rules#99.03|99.03 · What does an empty tile mutator entry mean?]]
- [[RW 99 - Quest references and tile rules#99.04|99.04 · Can the aurora incident fire without benefiting every colony?]]
- [[RW 99 - Quest references and tile rules#99.05|99.05 · Does a successful incident return always mean cargo landed?]]
- [[RW 99 - Quest references and tile rules#99.06|99.06 · Does a successful arithmetic quest preflight calculate the result?]]
- [[RW 99 - Quest references and tile rules#99.07|99.07 · When is a random quest delay drawn and what can postpone it?]]
- [[RW 99 - Quest references and tile rules#99.08|99.08 · Does hiding the shuttle countdown stop the timer?]]
- [[RW 99 - Quest references and tile rules#99.09|99.09 · Why can a water devourer assault use more than its discounted budget?]]
- [[RW 99 - Quest references and tile rules#99.10|99.10 · Can an accepted meteorite incident succeed before the crash letter arrives?]]
- [[RW 99 - Quest references and tile rules#99.11|99.11 · Can a trade caravan announce its arrival without getting a trade lord?]]
- [[RW 99 - Quest references and tile rules#99.12|99.12 · Can an orbital trader arrive without a working communications console?]]
- [[RW 99 - Quest references and tile rules#99.13|99.13 · What happens when the abasia joiner letter is accepted, rejected or left waiting?]]
- [[RW 99 - Quest references and tile rules#99.14|99.14 · Does a site keep every threat point assigned during quest generation?]]
- [[RW 99 - Quest references and tile rules#99.15|99.15 · Can the quest site-part selector use a definition above its usual point threshold?]]
- [[RW 99 - Quest references and tile rules#99.16|99.16 · Does a quest skyfaller node use the specialized skyfaller quest part?]]
- [[RW 99 - Quest references and tile rules#99.17|99.17 · Which class actually drives an ancient heat vent?]]
- [[RW 99 - Quest references and tile rules#99.18|99.18 · Are the two blood-rain overlays recreated each time weather starts?]]
- [[RW 99 - Quest references and tile rules#99.19|99.19 · Why does the undercave collapse component not run on every map?]]

## Developer actions and state

- [[RW 100 - Developer actions and state#100.01|100.01 · Why can a developer pawn tool affect a pawn inside a holder?]]
- [[RW 100 - Developer actions and state#100.02|100.02 · Does the developer charge control actually offer subtraction?]]
- [[RW 100 - Developer actions and state#100.03|100.03 · What switches the devourer to its closed body graphic?]]
- [[RW 100 - Developer actions and state#100.04|100.04 · Does a chair warning prove every seat is unusable?]]
- [[RW 100 - Developer actions and state#100.05|100.05 · Why does a second request to open the inspection tab leave it open?]]
- [[RW 100 - Developer actions and state#100.06|100.06 · Does one failed startup initializer stop all later initializers?]]
- [[RW 100 - Developer actions and state#100.07|100.07 · Does accepting a new key binding immediately save it?]]
- [[RW 100 - Developer actions and state#100.08|100.08 · Does painting a snow-clearing area remove snow immediately?]]
- [[RW 100 - Developer actions and state#100.09|100.09 · What changes when Claim accepts a building?]]
- [[RW 100 - Developer actions and state#100.10|100.10 · When does confirming a dryad caste change the tree's active mode?]]
- [[RW 100 - Developer actions and state#100.11|100.11 · Can Cut Now add a plant-cut order with wind turbine auto-cut disabled?]]
- [[RW 100 - Developer actions and state#100.12|100.12 · Does accepting the portal dialog move selected pawns at once?]]
- [[RW 100 - Developer actions and state#100.13|100.13 · Does the legacy world-label implementation receive the shared mesh callbacks?]]
- [[RW 100 - Developer actions and state#100.14|100.14 · How does a planet information tab appear without a direct constructor call?]]
- [[RW 100 - Developer actions and state#100.15|100.15 · Where are the continuous zoom presets actually selected?]]
- [[RW 100 - Developer actions and state#100.16|100.16 · Can the legacy font setting affect the current world labels?]]
- [[RW 100 - Developer actions and state#100.17|100.17 · Can a drafted ghoul use the medical rest command just because its provider is allowed?]]
- [[RW 100 - Developer actions and state#100.18|100.18 · When can manually erased home cells return?]]

## Path costs, zones and signals

- [[RW 101 - Path costs, zones and signals#101.01|101.01 · How much path cost does one visible turret add?]]
- [[RW 101 - Path costs, zones and signals#101.02|101.02 · Can adding one zone cell enlarge the home area by more than one cell?]]
- [[RW 101 - Path costs, zones and signals#101.03|101.03 · Why might the second regional exit be cheaper for this particular cell?]]
- [[RW 101 - Path costs, zones and signals#101.04|101.04 · Does marking overlay geometry dirty also draw it?]]
- [[RW 101 - Path costs, zones and signals#101.05|101.05 · Do all signals carry the same arguments?]]
