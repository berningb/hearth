# RimWorld work systems and Hearth

Craft Anything inspected the locally installed RimWorld 1.7.5041 rev1065. This is a static comparison of definitions and assembly metadata. No live simulation or timing measurements.

## Most useful next change

Reserve quantities for queued crafting. If two orders each need the last cloth, Hearth currently accepts both and stops the second when it cannot pay. A reservation would show the shortage when the player queues the second order. The cloth could stay in its container until work finishes.

Start with one actor and one stack. Give each claim a stable container identity, item, quantity and order ID. Release it on interruption, completion, death or invalidation. Check that moving a container or canceling an order never duplicates or loses resources. Expand to multiple villagers only after those checks pass.

## Evidence and design implications

| Local RimWorld evidence | Useful Hearth application |
| --- | --- |
| Assembly-CSharp.dll exposes JobQueue operations for adding at either end, inspecting the next job and removing work by type. | Keep routine tasks in order. Allow urgent treatment to take priority and recheck interrupted tasks before resuming. |
| JobDriver exposes current work steps, interruption and pre-work reservations. ReservationManager includes stack checks, claims and release by actor or target. | Separate walking, acquiring ingredients and doing work. Show which step is blocked and who holds the resource. |
| Data/Core/Defs/WorkGiverDefs/WorkGivers.xml marks firefighting as emergency work. Medical jobs include priorities and capacity requirements. | Check physical ability before assigning work. Show why a villager skipped a task. |
| Data/Core/Defs/RecipeDefs/Recipes_Meals.xml defines simple meals and a bulk recipe with 1,200 work units. Recipes_Food.xml ties work to cooking speed and skill. | Tune batch workload independently of output count. Keep worker speed separate from the recipe. |

The metadata identifies available operations. Exact decision order and reservation lifetimes remain unverified. These recommendations are design options. See [[Villager routines]] and [[Crafting and recipes]] for the implemented behavior.

## Detailed source references

See [[RimWorld field guide]] for the installed game’s decision rules and [[RimWorld open questions]] for unresolved branches. These notes describe RimWorld. Hearth implementation status stays in this chapter.
