# Hearth · Field guide
Build a medieval town and run a colony of villagers.

[Project map](../README.md) · [[Runtime order]] · [[Source map]]

**Assets** · [[Frog memory]] · [[Dependency map]] · [[Motion library]] · [[Reuse library]] · [[Reference workflow]]

**Play** · [[First session]] · [[Controls]] · [[Visual atlas]] · [[Current handoff]]

> [!tip] For agents
> Hearth loads local Workshop files at launch. Track asset states in [asset states](Catalog/Asset%20states.json). See [[Verification]] for build checks.
> Run `python game/tools/handbook.py --resume "topic"` from the project root. Open one relevant note and confirm the behavior in source. [[Agent lookup]] explains how to refresh the indexes.

## 1 · World and construction
| Find | Chapter |
|---|---|
| Maps | [[Terraformer]] · [[Towns and saves]] · [[Terrain and water]] |
| Buildings | [[Building anatomy]] · [[Roof and wall finishes]] · [[Camera and visibility]] |
| Library | [[Asset catalog]] · [[Props and scenery]] |
| Atmosphere | [[Weather and smoke]] · [[Lighting and art]] · [[Art files]] |

## 2 · People and survival
| Find | Chapter |
|---|---|
| Residents | [[Character guide]] · [[Villager routines]] · [[Indoor routes and direct control]] |
| Gear | [[Villagers and inventory]] · [[Character rigs and equipment]] |
| Fighting | [[Practice rival and zombie waves]] · [[Arena injuries and treatment]] |

## 3 · Interface
[[Interface guide]] · [[Build tools and panels]] · [[Selecting and editing]] · [[Villager and item panels]] · [[Arena and training]]

## 4 · Development
- **Direction** · [[Design principles]] · [[Design backlog]] · [[Web crosswalk]]
- **Code** · [[Source map]] · [[Runtime order]] · [[Save format]] · [[Native modules]]
- **QA** · [[Troubleshooting]] · [[Verification]] · [[Regression tests]]
- **Frogs** · [[Frog routing]] · [[Skill index]] · [[Token audit]]

## Local project
`C:/Users/berni/OneDrive/Desktop/projects/Hearth`

[Launch Hearth](../Hearth%20Settlement.lnk) · [Project rules](../AGENTS.md) · [Native source](../game/src) · [Workshop](../game/workshop)

Baseline checked 2026-12-18. Keep the handoff current and update the affected chapter when behavior changes.

- [[Roadmap]] · Settlement reliability and remaining gameplay checks
