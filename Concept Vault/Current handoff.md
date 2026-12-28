# Current handoff

**Entity art aligned** | Main 4C98B0DD installed and hash matched. Player, fauna, and wildlife each keep gameplay at `mod.rs` and drawing in `art/`. Cat pose sits with fauna art. Goblin and fishing poses sit with player art. Falls and resident clips sit with wildlife art. Build passed. Handbook and catalog checks clean.

**Entities regrouped** | Main 2C2D3701 installed and hash matched. `entities` now keeps player, fauna, and wildlife. Fish lives under wildlife with the fishing pose. Fauna art sits with fauna. Player control, interaction, species, and goblin pose sit together. Build passed. Handbook and catalog checks clean.

**Source folders merged** | Main F2B864DD installed and hash matched. `game/src` now keeps nine folders: colony, combat, content, editor, entities, items, ui, visuals, and world. Shaders, animation, art, materials, and rendering sit under visuals. Screens sit under ui. Goods, inventory, and fixtures sit under items. Library, workshop, and embedded sit under content. Settlement is under colony. Simulation is under world. Build and replay are under editor. Build passed. Handbook and catalog checks clean.

**Source layout organized** | Main 5F8FFE9C installed and hash matched. Colony files now sit in jobs, life, people, and defense. Library, workshop, replay, and build names dropped leftover prefixes. Land helpers live under world/land. Build passed. Handbook and catalog checks clean.

**Game layout organized** | Main E715BC16 installed and hash matched. Shaders now live in src/visuals/shaders. The settlement minimap is editor/minimap.rs. Painted catalog sources sit in icons/painted/catalog. Tools have a README. Build passed. Handbook and catalog checks clean.

**Game leftovers removed** | Main 2A578C59 installed and hash matched. Retired acceptance history, offline rig studies, one-off work scripts, unused hotbar and build icon sources, and review dumps are gone. Live source, packed assets, current tools, and the Rust toolchain remain. Build passed. Handbook check clean.

**Leftover art removed** | Main 2A578C59 installed and hash matched. Concept Art now keeps the five named icon sheets and painted scenes. Opening, prototype capture galleries, and unused trumpet audio are gone. Build passed. Handbook check clean.

**File layout locked** | Main 7470A6BF installed and hash matched. AGENTS.md now requires the current grouped folders for assets, Library, source, tools, and work files. Handbook check clean.

**Eel hunting** | Main 7470A6BF installed and hash matched. Villagers can Hunt now on a right-clicked eel, strike from a reachable bank, and yield Whole fish. Hunt-enabled pawns seek nearby eels. Swimming pawns fight back. Build passed. Live hunt unverified. See [[Animals]].

**Library cleanup** | Main 2210788D installed and hash matched. Removed retired browser UI. Shared fonts, preview rendering and Workshop exports retained. Five browser helper tests compile under cfg(test). Crafting catalog test module now uses its explicit path. Build passed. Cache cleanup blocked by missing Cargo cache tag.

**Vault Library grouped** | Combined release installed and hash checked. Library models now sit in subject folders. Goblin is in Characters/Goblin. Human bodies are in Characters/Human characters. GIFs and leftover Game/assets copies are gone. Existing Workshop IDs stay in stable-ids.json. Catalog check clean.

**Models grouped per item** | Main 19E8008A installed and hash matched. Each model folder now keeps its GLB, Sculta source, and animation data together. Hero lives in models/characters/hero. Eel swim data lives in eel/animation. Build passed. Catalog check clean.

**Generators removed** | Main D4EF9E12 installed and hash matched. Unused `game/assets/generators` scripts are gone. Packed bread, flour, cooked meat, fireplace, firepit, grain grinder, and tanning rack GLBs remain. Build passed. Catalog check clean.

**Assets grouped by type** | Main D4EF9E12 installed and hash matched. Packed files now live under assets/models, assets/icons, assets/audio, and assets/textures. Creatures sit in models/creatures. Build passed. Catalog check clean.

**Assets grouped by subject** | Main DCEA5284 installed and hash matched. Packed files left the assets root and now live in characters, creatures, fishing, equipment, forage, food, furnishings, buildings, construction, terrain, transport, kits, effects, textures, and ui. Build passed. Catalog check clean.

**Colony source split** | Main 87CAD3E0 installed and hash matched. Arena Survival, Hunger Games and Fishing Hole source is gone. `game/src` is grouped into editor, animation, entities, world, colony, interface and replay. Build passed. Catalog check clean.

**Colony-only menu** | Main 6D023CFA installed and hash matched. Home now offers Colony Manager, Watch, Map Designer, Settings and Quit. Arena Survival, Hunger Games and Fishing Hole are no longer launchable.

**Art and assets merged** | Main DC0E9A73 installed and hash matched. `game/art` is gone. Packed runtime files, Sculta sources, painted icons, and generators now live together in `game/assets`. Library copies stayed flat for the vault pass.

**Definitions cleaned** | Main 2D6156EB installed and hash matched. `game/definitions` now keeps the shipped defaults, alias map, mass table, and the two compilers. The unused design simulator and its tests are gone. Runtime values matched the previous snapshot.

**Art folder grouped** | Main 6135FED9 installed and hash matched. `game/art` then had `sources` by subject, plus icon, menu, audio, and generator folders. Library copies stayed flat for the vault pass. Catalog check clean.

**Game folder reorganized** | Main 6135FED9 installed at the Hearth root and hash matched. Scripts live in `game/tools`. Loose `src` modules are grouped into feature folders. Vault is still `Concept Vault` and is the next cleanup. Catalog check clean. Window opened as Hearth / Build & Survive.

**Workshop and work moved into game** | Main 105ECB82 installed at the Hearth root and hash matched. `workshop` and `work` now live under `game`. Vault Library stayed in place. Catalog check clean. Window opened as Hearth / Build & Survive.

**Root install and game source** | Main 6CD43A72 installed at the Hearth root and hash matched. `prototype` is now `game`. Shortcut targets `Hearth.exe` beside it. Build passed. Window opened as Hearth / Build & Survive.

**Library screen removed** | Main EC4DED32 installed in Game and hash matched. The in-game Library authoring screen is retired. `--library` no longer opens it. Vault asset files stay in `Concept Vault/Library`. Build passed. Gameplay unverified.

**Folder restructure and Game install** | Main C518CF4D installed in Game and hash matched. Build passed. Catalog check clean. Launch Hearth.exe. Gameplay unverified.

**Day 30 follow-through** | Main 023280BE installed and hash verified. Unit 771 passed, one long test skipped. Slot 16 speed and shortage results in [[Roadmap]]. Prioritize food throughput at 850 s and cold-start stalls. Clinic handoff and implant reload checks passed.

**Six-area integration** | Main 8D53E73C installed and hash checked. Unit passed 761 with zero failures and one deferred long run. Minimap inspected in town and Watch. Staged day 30 on copied slot 16, seed 45040, recovered from empty loose food with 27 alive, zero empty hunger and three portions at 530 s. [[Roadmap]] tracks remaining risks including 20× stalls, food margin, worker claims and extended runs.

**Settlement reliability** | Main 2D069042 installed and hash checked. Worker retries and pickup claims, overhead crafting, direct order reload, ground navigation, local medicine and tool reserves. Dev check and Build passed. See [[Roadmap]] for remaining integration and runtime checks.

**Doctor work and bedside care** | Main 6DBE8800 installed and hash matched. Work and Health share Doctor rank. Patient and bed menus reserve care, with physical dressings and separate doses. See [[Villagers and inventory]]. Development check and Build passed, 570 assets clean. Gameplay and visuals unverified.

**Torch sight and rain** | Main FAA4E049 installed and hash matched. Lit ground and wall torches reveal nine tiles. Rain extinguishes exposed flames and removes their work light and sight until sheltered or dry. See [[Villagers and inventory]]. Development check and Build passed, 570 assets clean. Visuals and gameplay unverified.

**Settlement fog of war** | Main 0825CB56 installed and hash matched. Villagers share 18-tile sight. Saved exploration dims outside sight and unvisited terrain stays black. Undiscovered patches skip terrain and prop work. See [[Towns and saves]]. Development check and Build passed, 570 assets clean. Runtime shader, visuals, save round trip and FPS unverified.

**Worker job performance** | Main 01BDF435 installed and hash matched. Supply queries filter before seed validation and share pickup claims. Navigation uses indexed terrain visits and checks blocked rooms before long searches. See [[Verification]] for supply and path timing. Development check and Build passed, 570 assets clean. Runtime gain and gameplay unverified.

**Watch planning stalls** | Main 0EEEB7FB installed and hash matched. Housing searches reuse routes, failed regions and bed candidates. Idle workers retain retries. New frame-simulation.csv tracks memory and housing time. See [[Verification]]. Combined release includes Watch chapel furnishing and the hidden Social tab. Development check and Build passed, 570 assets clean. Runtime timing and visuals unverified.

**Rain and orbit performance** | Main 2712052C installed and hash matched. Rain shares shelter transforms within a frame, offscreen effects skip drawing and orbit refreshes only affected cut walls. Reduced stair and heat scans. See [[Verification]] for frame-costs.csv. Combined release includes separate tanning rack progress and track spans. Development check and Build passed, 570 assets clean. FPS and visuals unverified.

**Night work and torches** | Main F5A0E1EF installed and hash matched. Workers fetch, make and equip torches. Right-click a wall or ground to place one. See [[Villagers and inventory]]. Combined build includes the release profile, Settings and roof controls, outhouse supply priority, tanning and clothing, frog movement and floating log pickup. Earlier route and Watch field compile errors resolved. Development check and Build passed, 570 assets clean. Gameplay and visuals unverified.

**Action bar icons** | Main 45DF8EEF installed and hash matched. All nine supplied SVGs embedded as PNGs. Build and reference checks passed. Inspected 24 px normal and selected export preview only. Live UI unverified. See [[Build tools and panels]].

**Harvest trips and settlement controls** | Main 9C094A2C installed and hash matched. Pawns keep harvests in inventory through successive picks and deliver when finished or full. Playback icons, weather, day and time above toggles, floor controls in Building. Build passed. Regression code compiled only. Gameplay and visuals unverified. See [[Villager routines]] and [[Build tools and panels]].

**HUD visibility** | Main 4C257845 installed and hash matched. Previous independent icons missing in player screenshot. Four toggles now share settlement bar parent with green checks and red crosses. Maps tab removed. Build passed. Live visibility unverified. See [[Build tools and panels]].

**Settlement HUD** | Main F24160B5 installed and hash matched. Full-width bar, separate Building tools, lower-right Rooms, Temperature, Roofs and Autopilot toggles with hover tips. Camera-centered thermal tint and room readings. Build passed, live UI unverified. See [[Build tools and panels]].

**Founding zones** | Main DC73A6CD installed and hash matched. Watch and Manager founders walk to mark stockpiles and growing zones. Existing zones retained. Build and source checks passed. Updated opt-in regressions unrun. See [[Villager routines]].

**Startup** | Main 6D872683 installed and hash matched. Shortcut and ordinary launch open Home. Explicit --build keeps Maps. Build passed, no visual check.

**Colony Manager founders** | Main 6A870A8C installed and hash matched. Play opens management. Situation maps use Watch camp planning with orders enabled. Stopping Autopilot restores the previous control mode. Seed 50148 inspected read-only. Build passed, gameplay unverified. See [[Villager routines]].

**Live Autopilot and care** | Main 5A48F0DC installed and hash matched. Upper-right button checks physical press and shows active Watch work. Solo 29248 simulated button regression passed with harvest day 1 and room day 5. Care orders moved into villager Health inspector. No visual test. See [[Interface guide]].

**Solo Autopilot** | Main 577AA868 installed and hash matched. Shared Watch planner gathers carryable stacks and compares logs and trees in one route search. Seed 29984 save-copy regression passed. Harvest day 1, 21 floors and 20 walls finished day 4. Original save hash unchanged. No visual test. See [[Villager routines]].

**Live Autopilot** | Main 459AADE8 installed and hash matched. Upper-right toggle starts Watch planning on takeover, resumes pause at 1x and avoids blocked stockpile sites. Build and handbook passed. Regression compiled only. Live pawn behavior unverified. See [[Interface guide]].

**Rooms and floors** | Main 22B97C71 installed and hash matched. Centered type chooser and spaced Auto toggles for room and floor. Build passed. Visuals and clicks unverified. See [[Build tools and panels]].

**Personal crafting** | Main 7262A1C9 installed and hash matched. Both hand crafting menus count reachable storage and collect missing ingredients before crafting. Build and handbook passed. Two-crate regression compiled only. Gameplay and visuals unverified. See [[Crafting and recipes]].

**Situation cards** | Main 171C1FAC installed and hash matched. Party counts, shared painted gear row and terrain, size and seed beside the preview. Build passed. In-game visuals and clicks unverified. See [[Towns and saves]].

**Settlement terrain** | Main FECBA9AD installed and hash matched. River, Lake, Mountains and Coast keep seed and custom name when switching. Reset restores terrain. Build, catalog and handbook passed. Regression compiled only, gameplay and visuals unverified. See [[Towns and saves]].

**Maps and Situation** | Main 66685361 installed and hash matched. Six save thumbnails per page, eight live world details and two illustrated starting cards with a valley preview. Build, catalog and handbook passed. In-game visuals and clicks unverified. See [[Towns and saves]].

**Order priority** | Main 56DF8442 installed and hash matched. New orders interrupt eligible routine workers. Switching builders releases their unpaid reservations. Build passed, gameplay unverified. See [[Villager routines]].

**Item orders and swimming** | Main 5122574A installed and hash matched. Haul uses the shared designation. Collect queues inventory pickup. Pawns can swim across open water. Failed route searches spread across planning passes. Windows hang cause remains unconfirmed. Build, handbook and catalog passed. Gameplay unverified. See [[Selecting and editing]] and [[Troubleshooting]].

**Selected item actions** | Main 65979A01 installed and hash matched. Item panels show icon buttons for collection, hauling, plant work, relocation and other supported orders. Build, handbook and catalog passed. Gameplay and visuals unverified. See [[Selecting and editing]].

**Crafting Bench orders** | Main DB34FDCA installed and hash matched. Hand recipes only in Crafting. Select a bench to queue tools and upgrades. Grey Build cards still place unpaid blueprints. Build and catalog passed. Gameplay and visuals unverified. See [[Crafting and recipes]].

**Day length** | Main 4B32E882 installed and hash matched. All modes use 1,000 seconds per day at normal speed. Hunger nightfall follows the shared clock. Build passed. Gameplay unverified. See [[Villager routines]].

**Overhead crafting** | Main 7A518B7B installed and hash matched. Crafting shares the Build shelf and leaves the action bar and roster visible. Switching crafters or leaving the tab cancels unfinished work. Direct control retains its inventory Craft Book. Build and handbook passed. Gameplay and visuals unverified. See [[Crafting and recipes]].

**Build and Crafting** | Main C5E9535B installed and hash matched. Overhead Build plans structures. Crafting and the inventory Craft Book share portable recipes. Eye or K controls a villager. Tab opens personal inventory under direct control. Removed L. Seed counts use a multiplication sign. Build and handbook passed. Gameplay and visuals unverified. See [[Controls]].

**Player-led settlements** | Main E2FA046A installed and hash matched. Bare model cache separates founders on the same tile. Player decides zones and projects. Watch manages its own camp. Existing saves untouched. Build, catalog and handbook passed. Regression compiled only. In-game visuals unverified. See [[Villager routines]].

**Settlement selector** | Main F4D2B63C installed and hash matched. Maps opens on launch. Play resumes a save or creates a new river valley after choosing one or three bare settlers. Build, catalog and handbook passed. Regression compiled only. Live interaction unverified. See [[Towns and saves]].

**Shared settlement simulation** | Main D163281D installed and hash matched. Colony Manager resumes saves or starts the same three-founder valley as Watch. Direct control and issued jobs take precedence. Watch shares selection and read-only panel navigation. Build and source checks passed. Gameplay and UI unverified. See [[Interface guide]].

**Multi-floor Watch and camp layout** | Main CE2283FD installed and hash matched. Room access, heat, floor inspection, double height, upward housing, bed reuse, clear streets, catalog prop moves and outhouse comfort. Build passed. Regression sources compiled only. Live UI and gameplay unverified. See [[Building anatomy]] and [[Villagers and inventory]].

**Watch room overlays** | Main 27A88A4A installed and hash matched. Rooms & Heat beside Log in Watch and Storage in management. Both modes share room picking. Watch keeps editing disabled. Build passed. Live UI unverified. See [[Build tools and panels]].

**Room types and overlays** | Main 5F71BF61 installed and hash matched. 47 roles, 20 combinations and 28 new craftable furnishings. Room cards, saved type selection and estimated temperature overlay. Build, catalog and handbook passed. Regression compiled only. Inventory previews checked. In-game behavior and visuals unverified. See [[Building anatomy]] and [[Build tools and panels]].

**Watch building materials** | Main 3911D611 installed and hash matched. Floors and walls retain paid wood or stone on enclosure. Build and catalog passed. Regression compiled only. Gameplay unverified. See [[Villagers and inventory]].

**Watch housing** | Main 39B0BDC6 installed and hash matched. Recruitment checks usable beds, prepared portions and outhouses. First barracks holds up to six. Workers transfer beds to private cottages for comfort. Watch log shows recruitment status. Build, catalog and handbook passed. Regression compiled only. Gameplay and visuals unverified. See [[Villagers and inventory]] and [[Interface guide]].

**Watch** | Main D9AA5B95 installed and hash matched. Wild starter crops retain grass, prepared plots keep furrows. Includes energy-based night work, varied housing, bed relocation and stockpile changes. Recovered a completed fire worker still registered as working after checking its final state and integration. Batch empty. Build passed, live visuals unverified. See [[Villagers and inventory]].

**Watch livelihoods** | Main B20FA853 installed and hash matched. The installed headless command completed one day in 750 ms. Seed 731 benchmark completed 50 days in 56.59 seconds with eight survivors, eight assigned beds, sixteen equipped armor pieces and two outhouses. Results in LocalAppData/Hearth/Watch Runs/Livelihood 731. Build, catalog and handbook passed. Rust tests compiled only. Live rendering unverified. See [[Villagers and inventory]] and [[Interface guide]].

**Watch** | Main 6954FC76 installed and hash matched. Real equipment, camp supplies, deliveries, nine portable tools and painted icons. One 50-day headless run on seed 731 ended with eight settlers, five rooms, 60 grain and no deaths. Report and logs in LocalAppData/Hearth/Watch Runs/Tool economy 731. Reinforcement, control and log refinements followed the simulation launch. Build, handbook and catalog passed. Rust tests compiled only. Live rendering and controls unverified. See [[Villagers and inventory]] and [[Interface guide]].

**Colony Manager and Map Designer** | Main 55D16FFE installed and hash matched. Designer blocks K. Colony Manager and Hunger Games share starter species, pawn upkeep, combat and direct-control tools. Build, handbook and catalog passed. No Rust tests or live gameplay checks. See [[Arena and training]] and [[Build tools and panels]].

**Canopy fires and wolf packs** | Main 4DE0C719 installed and hash matched. Climbing flames, blackened tree collapse and hunting packs every two minutes. Combined build, catalog and handbook passed. No Rust tests or gameplay runs. Visuals and balance unverified. See [[Arena and training]].

**Wildfire lighting** | Main 2AB809B3 installed and hash matched. Grounded layered flames and pooled torch lights with overlap attenuation. Combined build, catalog and handbook passed. No Rust tests or gameplay runs. Night appearance and performance unverified. See [[Arena and training]].

**Hunger Games** | Main 5A858052 installed and hash matched. Live survivor count above minimap, four bot pairs, wider awareness and faster attacks. Combined build passed. Gameplay and visuals unverified. See [[Arena and training]].

**Predators and Hunger Games** | Main 6E9862EF installed and hash matched. Wolves and bears in shared populations. Hunger adds minimap, wildlife events, bot equipment decisions, breakable crates and chests. Closest chests at Cornucopia for all 24 starts. Build, catalog, handbook and offline predator pose review passed. No Rust tests or game runs. Live UI and behavior unverified. See [[Arena and training]].

**Hunger Games opening** | Main BB15E433 installed and hash matched. Raised 30 m ring, five-second countdown and trumpet, doubled area, forest, armor drops, terrain culling and navigation prewarm. Build, catalog and handbook passed. No Rust tests or game runs. Frame rate and gameplay unverified. See [[Arena and training]].

**Hunger Games** | Main 3DF44E20 installed and hash matched. Fixed 24-contestant Arena, kit selection, Tab Bio, weapons, AI and wildlife. Build, catalog and handbook passed. No Rust tests or game runs. Timing and visuals unverified. See [[Arena and training]].

**Arena backpack tooltips** | Main 8E0DD371 installed and hash matched. Inventory and storage hover shows weight, cargo slots and free attachment types. Build and handbook passed. No Rust tests or gameplay runs. See [[Arena and training]].

**Arena scavenging** | Main BAF7B856 installed and hash matched. Bare survivor, scarce chest supplies, occasional bags and denser settlements. Includes night lighting and text repairs. Build, refs and handbook passed. No Rust tests or gameplay runs. See [[Arena and training]].

**Arena healing** | Main F8D7D05E installed and hash matched. Remaining bandages stay in the selected slot. Build passed. No tests or visual runs. See [[Arena injuries and treatment]].

**Stick melee** | Main 08959CA9 installed and hash matched. Sticks deal 2 base damage and remain crafting materials. Build, catalog and handbook passed. No gameplay or visual runs. See [[Villagers and inventory]].

**Interaction prompts** | Main 0AE29D15 installed and hash matched. Previous and next actions use ^ and v. Checked both glyphs in town-type.ttf. Build passed. No visual or Rust tests run.

**Arena self-bandaging** | Main B96E045E installed and hash matched. Self-dressing drives the town rig and hand roll for the active wound. Shared build includes pickup reach, torch, Hand drops and melee combo changes. Build and catalog passed. No gameplay, visual checks or Rust tests run. See [[Arena injuries and treatment]].

**Startup crash** | Main 277EE442 installed and hash matched. D5A79B1A exited 101 on startup because the injury caption duplicated FocusPolicy. Removed the duplicate. Normal installed launch stayed responsive for 6.5 seconds and closed on request. No gameplay, tests or replays run. See [[Arena injuries and treatment]].

**Arena equipment and controls** | Main D5A79B1A installed and hash matched. Body armor can go straight to its matching slot or portrait. Pocket drops select the destination. Includes corpse persistence, E proximity looting, direct control vision and Health status changes. See [[Villagers and inventory]] and [[Arena and training]]. Build and catalog passed. No gameplay or Rust tests run. Reported item disappearance remains unconfirmed.

**Arena indoor loot** | Main BFE8F76C installed and hash matched. Newly generated market chests receive separate loot per floor. Tower supplies preserved. See [[Arena and training]]. Build and catalog passed. No tests or gameplay runs.

**Arena chest looting and HUD** | Main 80FD4A25 installed and hash matched. E opens aimed or nearest accessible chest in Nearby for drag transfers. Includes pixel apples and water drops with half hunger and thirst decay in Arena. See [[Arena and training]]. Build and catalog passed. No Rust tests or gameplay runs.

**Arena building and production** | Main 21594853 installed and hash matched. Craft book includes Game survival build objects and stations. Approach and point at a station, then press E for personal production. Combined build includes streaming terrain, discovery fog, needs gauges and kill count. See [[Arena and training]]. Compilation, catalog and handbook passed. No gameplay runs.

**Arena scavenging and first aid** | Main 8E51652D installed and hash matched. Arena Survival generates abandoned towns, loot chests and local zombie packs with Game crafting and construction. Treat injury starts timed bleeding care. Compile, catalog and handbook passed. No gameplay runs.

**Arena pursuit and visibility** | Main 7F5B495A installed and hash matched. Runner chases during recovery, sprint uses movement time, and Arena Survival keeps all directions visible within sight and wall limits. Compile, catalog and handbook passed. No gameplay runs.

**Arena Survival roster** | Main 78F2D610 installed and hash matched. Seven roles introduced over four waves, including Oak Roundshield, archer shots and axeman breaching. See [[Practice rival and zombie waves#Arena Survival roster]]. Compilation, catalog and handbook passed. No gameplay runs.

**Arena Survival** | Main ED5301E6 installed and hash matched. Renamed menu, key hint and map title. Z unchanged. Compilation and handbook passed. No gameplay runs.

**Zombie crawl and armor** | Main AD6AF16E installed and hash matched. Penetrating leg and foot shots interrupt attacks and trigger crawling. Armor durability above health. See [[Practice rival and zombie waves]]. Build, catalog and handbook passed. Regression compiled, no tests or replays run.

**Practice modes** | Main 29B32933 installed and hash matched. Home starts fresh arena and fishing sessions, pause resumes. Legacy arena saves ignored. Training Yard removed from Home and T shortcut retired. Compilation and handbook passed. No gameplay runs.

**Town performance** | Main A6D956CD installed and hash matched. Ground model reuse, bird fruit stacking, indexed hauling, background autosaves and local frame timing in [[Verification]]. Build, catalog and handbook passed. No Rust tests or replays run. Frame gains unmeasured.

**Log yield** | Main 8386464D installed and hash matched. Hand splitting, axe strikes and sawbench work produce four planks per log. Stick yields unchanged. Build, catalog and handbook passed. No tests or replays run.

**Water exits** | Main 5BC9D3BE installed and hash matched. Space and automatic villager routes clear banks up to one unit above water. Build, compilation including tests, catalog and handbook passed. No Rust tests or replays run.

**Resting seeds** | Main 51104555 installed and hash matched. Ground seeds now hold a fixed angle. Build and handbook passed. No Rust tests or visual replays run.

**Scarecrow coverage** | Main 39D4C61E installed and hash matched. Select a finished scarecrow for a gold ring and 8-tile radius label. Build and handbook passed. No Rust tests or replays run.

**Build Farming** | Main AFB06324 installed and hash matched. Bird feeder, Scarecrow and Seed basket are under Farming and searchable by farm. Shared item inspection and seed rotation included. Build and handbook passed. No Rust tests or replays run.

**Growing zone icons** | Main 82A96472 installed and hash matched. Two columns of crop rows use 44 px painted seed icons and show stock below the name. Build and handbook passed. No tests or visual replays run.

**Forest dispersal and growing** | Main 19E6EB33 installed and hash matched. Eight crop choices with owned seed counts, bird flight drops and feeding, squirrel caches, wild growth, scarecrows and seed baskets. See [[Animals]], [[Villager routines]] and [[Weather and smoke]]. Build, catalog and handbook passed. Icons checked at 44 px. No Rust tests or visual replays run.

**Building priority** | Main 6A95C278 installed and hash matched. Workers choose reachable blueprints with enough unreserved stored materials. Building defaults to 2 independently of Hauling. Build, catalog and handbook passed. No Rust tests or visual replays run. See [[Villager routines]].

**Forest pickups** | Main 0D150911 installed and hash matched. Birds deliver loose sticks. Collect eggs and empty nests. Select trees and loose items for details. Nearby branches fall and leaves persist. Build, catalog and handbook passed. No Rust tests or visual replays run. See [[Animals]].

**Wildlife arrivals and nesting** | Main 7BCF7741 installed and hash matched. Birds arrive before extinction and raise chicks in tree nests. Herd animals and roaming visitors enter on dry perimeter routes. Build, catalog and handbook passed. No Rust tests or visual replays run. See [[Animals]].

**River transport and returning birds** | Main 56D3EC41 installed and hash matched. Wood crosses cells and beaches, fallen twigs become Sticks, leaves move over land. Slot 5 autosave had zero birds. Empty legacy flocks recover on entering play. Build and catalog passed. No tests or replays run. See [[Animals]] and [[Terrain and water]].

**Changing wind** | Main 4F6E7F54 installed and hash matched. Shared gusts drive waves, plants, weather, smoke, river pickups and leaves. Birds and gusts shed cosmetic litter. Build and catalog passed. No Rust tests or visual replay run. See [[Weather and smoke]].

**Work priorities** | Main E09A2F9E installed and hash matched. Hauling header corrected. Mining has an independent priority. Build passed. No Rust tests or visual replay run. See [[Villager routines]].

**Animal deaths** | Main 3D811920 installed and hash matched. Selected animals keep their panel with time and cause in Log. Ground carcasses retain saved details. Build and catalog checks passed. No Rust tests or visual replay run. See [[Animals]].

**Stockpile remains and milling** | Main E769FBC3 installed and hash matched. Stockpile counts include physical carcasses, bodies and skeletons. Direct breakdown, grinder Bone Dust and bait added. Shared release includes storage layout and hover, haul priority and surface ditch fixes. Build passed. No Rust tests or visual replay run. See [[Villagers and inventory]].

**Blueprint materials** | Main C52D4A35 installed and hash matched. Only ghosts show material counts. Completed items retain Clone and Cancel. Build passed. No Rust tests or visual replay run. See [[Build tools and panels]].

**Build inspection** | Main A90A6C96 installed and hash matched. Selected ghosts and completed buildable items show red and green material rows with Clone and contextual Cancel. Build passed. No Rust tests or visual replay run. See [[Build tools and panels]].

**Construction** | Main 89E3C817 installed and hash matched. Full ghost rows and quick plans work with empty storage. Builders require all remaining materials in permitted storage after active claims. Build and catalog checks passed. No Rust tests or replay run. See [[Build tools and panels]].

**River pickups** | Main 03684B1F installed and hash matched. Forced Gather puts river finds in personal inventory. Bank and bridge routes use Nearby reach. Build and catalog checks passed. No Rust tests or replay run. See [[Villager routines]].

**Build and Production** | Main 537EAD7F installed and hash matched. Production gathers ten stations including Butcher Table. Unaffordable cards remain visible with available and required counts. Placement accounts for unpaid plans. Build, menu bounds and catalog checks passed. No in-game or Rust unit run. See [[Build tools and panels]].

**Collection and hauling** | Main B3B6319F installed and hash matched. Matching goods share pickup and stockpile trips within eight tiles. Berry varieties, apples and directly harvested crops enter inventory. Build and catalog checks passed. Regression cases compiled only. See [[Villager routines]].

**Sawbench and inventory artwork** | Main 994FEBFB installed and hash matched. Furniture and Utilities offer the Sawbench for plank and stick orders. New items require painted artwork during sync and release. Build, catalog and 44/64 px artwork checks passed. No in-game or Rust unit run. See [[Inventory PNG catalog]] and [[Crafting and recipes]].

**Pawn construction** | Main 1A75F94E installed and hash matched. Each site needs a worker in reach. Three hammer strokes add saved construction stages. Build passed. No unit or visual run. See [[Build tools and panels]].

**Shared animal behavior** | Main 69E0051E installed and hash matched. Saved birds, shared sleep and needs, animal card registration, inspection and hunting. Aquatic creatures retain fishing and capture. Build passed, catalog clean. No unit or visual run. See [[Animals]].

**Construction materials and progress** | Main 6E49AF35 installed and hash matched. Direct builds recheck stock and charge on completion. Crafting uses selected Nearby first. Rising frames, progress bars and villager fitting motion added. Build passed. No unit or visual run. See [[Build tools and panels]] and [[Crafting and recipes]].

**Animal order icons** | Main 721A43FE installed and hash matched. Queued actions use their panel icons overhead, including Hunt on hares. Replaces the Hunt diamond. Build passed. No visual run. See [[Animals]].

**Wild animal actions** | Main BB87F1BC installed and hash matched. Hunt and Tame appear together for eligible unmarked wildlife. Hares have Hunt only. A queued order shows Cancel. Build passed. No visual run. See [[Animals]].

**Queued animal orders** | Main 7EA06CC3 installed and hash matched. Tame and Slaughter icons follow animals until orders clear. Hunt retains its diamond. Build passed. No visual run. See [[Animals]].

**Animal info panel** | Main AB443378 installed and hash matched. Eligible wild animals show Tame in the Draft slot and Cancel while pending. Build passed. No visual run. See [[Animals]].

**Build cards and removal** | Main BCE97D3D installed and hash matched. Build search and shelves prefer gameplay cards over model aliases. Saved outdoor Workshop outhouses migrate on load. Select and Deconstruct static Build props or use Delete. Includes top-left Select and Build search. Compile passed. No tests or replays requested. See [[Build tools and panels]].

**Build menu** | Main 644DC368 installed and hash matched. Landscape, Buildings and Rooms require Admin. Build passed. No visual run. See [[Build tools and panels]].

**Animal sleep cues** | Main 6BE8E526 installed and hash matched. Floating Zs and breathing snore bubbles follow resting animal heads. Includes Slaughter icon and label beside Health. Build passed, catalog clean. No Rust tests or visual replays requested. See [[Animals]].

**Timber Fence Gate** | Main DDA8321F installed and hash matched. One-tile gate in Structures, fence upgrade and deconstruction controls, saved overlapping fence correction. Catalog clean. Compile only, no tests or replays. See [[Building anatomy]].

**Structures** | F7B1A450 installed and hash matched. Gate follows Fence and remains in Defense. 585 tests passed before the policy change. No visual replay. Routine Build now compiles only. Rust and visual tests require explicit requests.

**Living selection** | Main 23A00CD4 installed and hash matched. 585 tests passed. World and Animals list selection open the shared panel. Dog draft and visitor support checked with test objects only. Neither has a live population. Includes developer-only Tests menu, full-width Quit, one-cell fence joins and double gate controls. Visual replay skipped. See [[Animals]].

**Zone order** | 757FFA0D installed and hash matched. Animals follows Growing. Two pasture tests and installed --pasture-review passed. HEARTH_TEST_FILTER=pasture scoped this Build and verified.json records the filter.

**Pasture leads** | Both installed horse and chicken replays showed the lead from glove to animal and release inside the gate. See [[Animals]]. Main DD1BEFFE installed and hash matched. 580 tests passed.

**Animal camera and pastures** | Main 93610DCE installed and hash matched. 577 tests passed. Installed --animals-review centered a marked turkey and retained the hunt. --pasture-review selected the zone tool, inspected a six-tile pen and assigned a chicken through Herd. The arrival assertion passed. The front palisade obscured the bird in frame 70. See [[Animals]].

**Animal life and hunting** | Main C1039503 installed and hash matched. 573 tests passed. [[Animals]] covers flight, reproduction, needs and retaliation. Installed --animals-review passed and frame 30 showed Fleeing and a Hunt order with Cancel. Batch includes crate rules and transfers, palisade joins, seven Work columns and gear operations. Crate, Work and palisade visuals remain unchecked in this batch. General --settlement-review halted before Animals because the stockpile filter still accepted LOG at frame 87. Check filter group mapping and replay coordinates before relying on that replay.

**Inventory PNG catalog** | Main DD6453BB installed and hash matched. 560 tests passed. Home and Manage Gear replays passed and inspected. [[Inventory PNG catalog]] indexes all 524 PNGs. Active mappings cover 59 inventory IDs including String, six main choices and 26 Build cards. Other icons remain art references.

**Water zoom** | Main 0781C278 installed and hash matched. 560 tests passed. Eel replay passed. Frame 96 showed continuous pond water at 420% zoom. See [[Camera and visibility]].

**String cleanup** | Main 5A5247D5 installed and hash matched. 560 tests passed. Removed custom skein, renders and plate. String retains the shared roll mesh and inventory text label.


**Station orders and pawn gear** | Main 705F777D installed and hash matched. 560 tests passed. Cooking and woodcraft replays verified dragging the second recipe first, adding two batches, removing one and assigning the worker. Inspected both panels at 1280Ã—780. Storage and reload tests distinguish String from Cloth. Gear replay remains with the gear chat. See [[Crafting and recipes]].

**Woodcraft, Admin, Gear and Settings** | Main 89784D55 installed and hash matched. 554 tests passed. Verified bench production, cotton harvest, Admin spawning, camera settings and equipment grid. Inspected Settings and Gear at 1280Ã—780 and 800Ã—540. The native catalog now contains 504 registered assets. See [[Verification#Woodcraft and pawn equipment]].

**Pawn gear and health** | Main 13A87ECE matched. 546 tests passed. The --build --test-town --settlement-review --pawn-panel-review replay showed both Gear pages, a model click selecting Head, a row click selecting R shin and Overview returning to vitals. Player inventory stayed closed. See [[Villager and item panels#Settlement pawn card]].

**Escape and Settings** | Main 13A87ECE matched. 546 tests passed. --test-menu --escape-review verifies zone deselection, People, modal, resume and explicit Main menu. Normal and compact menu replays passed. See [[Interface guide]].

**Fishing skill and supplies** | Main 13A87ECE installed and hash matched. 546 tests passed. Work priority and Bio rank verified. The fetch replay took a rod and bait from storage, reeled in the marked fish and reached level 2. Single clicks on overlapping fish now mark one target. See [[Verification#Fishing orders]].

**Alt names** | Main 13A87ECE matched. 546 tests passed. Settlement names now work without a controlled villager. Use --build --test-town --settlement-review --labels-review to check Alt-click on Rowan, release and opposite Alt-click on Well at frames 19, 27 and 35. See [[Controls]].

**Pawn activity** | Main 7256A93B matched. 540 tests passed. Selection opens Log and preserves manual changes until selection changes. Frame 30 showed Rowan walking after idle. Settlement replay later stopped at frame 87 on the unrelated storage LOG filter assertion. See [[Villager and item panels#Settlement pawn card]].

**Fishing orders** | Main 7256A93B installed and hash matched. 540 tests passed. Orders â†’ Fish supports single clicks and drag marks. Live replay verified windup, cast, reel and catch. See [[Verification#Fishing orders]].

**Zone settings** | Main 7256A93B matched. 540 tests passed. --build --test-town --settlement-review --zone-resize-review verified Expand, Shrink and deselection with both Close and X. See [[Storage]].

**Floor movement and water** | Main 7256A93B installed and hash matched. 540 tests passed. Selected villagers walk to the picked floor. Deconstruct tool retained. Covered water excluded from manual and automatic Drink and Wash. Live mouse replay unverified. See [[Villager routines#Settlement orders]].

**Hunter delivery** | Main 7256A93B installed and hash matched. 540 tests passed, including two marks, mid-return reload, interruption and manual Hunt now. See [[Animals#Settlement designations]].

**Cooked Meat** | Main 21F7CE2B installed and hash matched. 535 game tests, 14 template tests and firepit order replay passed. One meat, 90 hunger, 48 game hours. Library plate 490 and inventory icon verified. See [[Crafting and recipes#Cooked meat]] and [[Villager and item panels#Cooked meat]].

**Standard right-click jobs** | Main 21F7CE2B installed and hash matched. 535 tests and jobs and kitchen click replays passed. New jobs must include selected-villager commands per AGENTS.md. Object jobs share Job::menu_entry. Fish assignment and stale catches verified in simulation. See [[Verification#Right-click coverage for new jobs]].

**Pawn selection** | Main 21F7CE2B installed and hash matched. 535 tests passed including empty clicks, slight movement, drag threshold and target switching. No live click replay. See [[Selecting and editing]].

**Context jobs** | Main 334009CA installed and hash matched. 531 tests and jobs and kitchen click replays passed. Select a villager and right-click a job, loose item or planned construction site. Ground-level recipe pieces only for blueprints. See [[Villager routines#Settlement orders]] and [[Build tools and panels]].

**Outhouse visits** | Main F3FC8B94 installed and hash matched. 521 tests passed. Checked entry, turning, privacy and exit in --test-town --privy-review. Seat anchor checked in four rotations. See [[Villager routines]].

**Map reset** | Main 49E1E82A installed and hash matched. 520 tests passed, including cancellation, write failure and slot isolation. Checked Maps â†’ Reset map â†’ Cancel on an isolated Alder Clearing copy. Confirm reset restores the original camp. See [[Towns and saves#Reset a map]].

**Uninterrupted sleep** | Main 49E1E82A installed and matched. 520 tests passed. Route rebuilds preserve sleep. Draft and forced work interrupt it. See [[Villager routines#Uninterrupted sleep]].

**Work now** | Main 49E1E82A installed and hash matched. 520 tests and kitchen click replay passed. Select a villager, right-click a grinder or baking fixture, then assign one queued batch. See [[Villager routines#Settlement orders]]. No pending station work.

**Kitchen orders** | Main 1C276CB1 installed and hash matched. 514 tests passed. Firepit click replay added two batches, removed one and displayed Cooking in Work. Supplies draw from allowed colony stock and loose stacks without separate hauling. See [[Crafting and recipes#Kitchen orders]].

**Fire motion** | Main 1C276CB1 installed and hash matched. 514 tests passed. Firepit and Fireplace have independent flame motion, rising sparks and synchronized amber lights. Checked nighttime captures and Library Burning previews. See [[Weather and smoke#Fire and chimneys]].

**Grain milling and bread** | Main 83AE84BF installed and hash matched. 509 tests passed. Mill 2 grain into flour. Bake flour and a fuel stick into 2 bread at a Stove, Fireplace or Firepit. Five revised models, icons and multi-view sheets audited. Opened the Firepit sheet in the installed Library. See [[Crafting and recipes#Milling and baking]].

**Zoom cutaways and mining outlines** | Main 04199287 installed and hash matched. 505 tests passed. Auto zoom reveals nearby cave floors and lakebeds. Mine hover draws a yellow block with blue selected layers. Terrain stairs end at the cut lip. Live display awaits inspection. See [[Camera and visibility]].

**Build stairs and Mine grid** | Main 06B71142 installed and hash matched. 500 tests passed. Build fits multi-tile stairways and ladders to cleared terrain and excavated landings. Orders stairs retired, saved shafts retained. Grid follows the mine cut. Live visuals await inspection. See [[Build tools and panels]].

**Fitted stairs and ladders** | Main 39C9F9F0 installed and hash matched. 497 tests passed. Floor or deck placement fits rise, stair run and ladder rungs. Saved landings, rotated previews, player traversal and villager routes passed. Live visuals await inspection. See [[Build tools and panels]].

**Mining cut height** | Main 39C9F9F0 installed and hash matched. 497 tests passed. Alt-scroll adjusts new mining targets in quarter-metre steps between 0.25 and 1 m in Orders and direct control. Existing orders keep their original bounds. See [[Build tools and panels]].

**Block mining** | Main 04F058B3 installed and hash matched. 493 tests passed. Orders marks one visible block per click. Direct control uses M then hold left-click. Surface and side breaks share saved terrain and salvage. Tests cover revealed blocks, digging below âˆ’3 m, reloads and queued face carving. Mining replay updated and awaiting a rendered run. See [[Build tools and panels]].

**Replay exploration** | Main 04F058B3 installed and hash matched. 493 tests passed. Menu replays hand over the staged scene and restore real-time input. Only the focused Floor controls replay ran for this change and verified camera movement and the 1Ã— button after handoff.

**Tests menu and legacy draft gear** | Main F731D146 installed and hash matched. 490 tests passed. Tests lists 21 visual replays. Menu launch passed at both sizes and from the installed executable. Draft and undraft replay verified gear stowing on an older pawn. See [[Verification]].

**Held ground selection** | Main 22841506 installed and hash matched. 490 tests passed. The workspace replay confirmed that a stationary left hold, box selection and Esc leave the settlement clock running. See [[Selecting and editing]].

**Building floor HUD** | Main CD951F2E installed and hash matched. 485 tests passed. The bottom bar has Down, Up and Auto beside smaller time buttons. The floor replay verified upper floor, roofs, Auto and pause at 1280 Ã— 780. See [[Camera and visibility]].

**Stockpile contents** | Main 6E638D8B installed and matched. 483 tests passed. Storage rules opens on Contents with quantities for every stored type, including items whose rules are off. Category buttons show the full rule lists. See [[Storage]].

**Cursor mining** | Main 22841506 installed and matched. 490 tests passed. Mine accepts the last roof layer over a shallow hollow. Closed terrain meshes now show saved cuts and rebuilt holes. Orders Up / Down changes quarter-metre layers without a preexisting tunnel. The 1280 Ã— 780 replay checked four carved cells and their visible opening. Keep one Routes cache across mining ticks. See [[Build tools and panels]].

**Assignable beds** | Main 22841506 installed and matched. 490 tests passed. Verified in Game using a copied save. Selecting the bed shows Rowan, Mira and Aster. Assigning Mira highlights her row, and Unassign returns the bed to shared use. See [[Indoor routes and direct control]].

**Grain harvest visuals** | Main 6E638D8B installed and matched. 483 tests passed. Harvest bundles are hidden on tilled tiles. Farm replay confirmed clean rows before and after harvest, seven retained stacks and a visible bundle outside the field. See [[Verification]].

**Grain field art** | Main 4B6B7F8F installed and matched. 477 tests passed. Farm replay shows rooted wheat in three stages and tilled rows visible after harvest. See [[Villager routines]] and [[Verification]].

**Underground building** | Main 22FCC4ED installed and matched. 477 tests. Full cut, three-flight shaft, second-level excavation and bed route passed. Inspected 1280 Ã— 780 Orders and Build views. See [[Build tools and panels]]. Zones and relocation remain surface-only.

**Game Build restored** | Main 22FCC4ED installed and matched. 477 tests passed. --test-menu --workspace-review checks relocation, Wall placement and left-drag free selection. Keep Row::Tools(Catalog) available with Projects and allow shelf commands while guarding editor shortcuts. See [[Build tools and panels]].

**Game and Editor** | Main 789B075C installed and matched. 476 tests passed. --test-menu --workspace-review checked menu, editor, Game and Build â†’ Relocate with a pawn delivering a chair. Source remains reserved during transit. See [[Build tools and panels]]. Includes stacked excavation.

**Stacked excavation** | Main 6C9EC44C installed and matched. 472 tests. Two underground routes, disconnected stairs, surface crossing, legacy conversion and deep pickup passed. Staged 1280 Ã— 780 mining review shows both stairs and clean layer. See [[Build tools and panels]]. Follow-up 777C4E48 passed 473 tests including Page Down and Page Up. Bank collision probes must use the local tunnel floor to allow crossing cell boundaries. See mining_stair_keys_change_floor_and_walker_stops_at_rock. Integrated 789B075C installed, hash matched, 476 tests passed.

**Mining** | Main FBF865D1 installed and matched. 470 tests passed, staged 1280 Ã— 780 tunnel review passed. Walk speed 1.725. See [[Build tools and panels]] for stair excavation and Tunnel. One walkable floor per column. Next check stacked surface navigation and mining-specific motion.

**Storage tree and compact dock** | Main 4173D09D installed. 467 tests, local saves and 1280 x 780 replay passed. Upper-left inventory groups stored items with hover names. Selecting existing stockpiles opens only right-hand rules. Seven tabs and thirteen orders. Orders width follows tool count after removing Paint and Erase. Tab no longer opens editor from settlement. Placement free, craft recipes on hover. See [[Storage]] and [[Verification]]. Next check full inventory at small window sizes.

**Orders and management** | Main B3AAA4EA installed. 465 tests, local saves and 1280 x 780 settlement replay passed. Twenty order tools, Work, People, Animals, Storage, Reports and Discoveries. Bright zone perimeter, 14% fill. Selected paths show real waypoints. See [[Build tools and panels]], [[Villager routines]], [[Animals]] and [[Verification]]. Next check small windows.

**Storage, fields and Draft** | Main F4E6CEA3 installed. 455 tests, local saves and settlement replay passed. Select a villager for six redesigned tabs and Draft. Gear opens inventory. Stockpiles support individual and group permissions. Growing zones automate grain only. See [[Storage]], [[Villager routines]], [[Villager and item panels]] and [[Verification]]. Next check larger equipment lists at narrow window sizes.

**Build shelf and villagers** | Main 59270EA3 installed. 447 tests, local slot load and settlement replay passed. Build shows 12 categories plus live cards, Editor opens the full library. Top portraits mirror actual rigs. Click for six tabs, Hold, Focus, Items or Colony. Verified raised axe and follow-through. See [[Build tools and panels]], [[Villager and item panels]], [[Villager routines]] and [[Verification]]. Roster limit 12. Social shows proximity and current activities. Next check larger colonies.

**Settlement dock** | Main 00AF6C45 installed. 444 tests, local saves and 1280 x 780 replay passed. Bottom Build, Orders and Zones tabs replace the combined task popup. Click the active tab again to collapse. Stockpile settings stay alongside the brushes. See [[Storage]], [[Villager routines]] and [[Verification]]. Next check narrow window layouts.

**Land & Tasks** | Main 3E14DEDC installed. 444 tests and local slots 0â€“4 passed. Build â†’ Zones opens the stockpile inspector, shape tools, six saved colors and orders. Build takeover and selected Tab inventory disabled. Legacy logs and loose goods gatherable. See [[Storage]] and [[Verification]].

**Alder Clearing** | Main E3C9275A verified, 442 tests passed. Five existing slots round-tripped with the running game closed. Build â†’ Maps â†’ Clearing â†’ Play. Three villagers, stockpile zones, designation tools, right-click work and walking. See [[Storage]], [[Villager routines]] and [[Verification]]. Filters are category-level. Individual right-click commands are transient.

**Home and colony rollback** | Main A03AD205 verified. 435 tests passed, including 5 unchanged local slots, swimming, fishing and ground-floor storage. Removed the 50-feature expansion, examples and management panels. Keep original jobs and automatic sleep. Asset inspection uses `--library`. Home checked at 1280Ã—780 and 800Ã—540 with S and L inactive. Retired state is ignored on load and omitted on resave. See [[Controls]] and [[Verification]].

**Build deletion** | Main 9D322077 matched. 507 tests passed. Delete handles mixed selections and individual automatic columns. Erase picks world targets directly. Cart storage follows surviving carts. No rendered pass. See [[Selecting and editing]].

**Build and craft art** | Main verified. 130 icons, 63 recipes, 504 tests passed. See [[Build tools and panels]] and [[Crafting and recipes]]. Build replay opened People and failed Cottage drag at frame 94 on both prior and initial icon builds. Check old replay coordinates separately.

**Inventory icons** | Flat beveled item sheet installed. 503 tests passed. See [[Villagers and inventory]]. Inspected loot101 in work/inventory-cuboid-replay. Frame 105 apple transfer assertion fails on both prior and revised builds. Check replay click timing against current controls separately.

**Catch choice** | Main 65A3F5F9 matched. 450 tests passed. LMB keeps, RMB tosses the original fish back. Both replays passed with the same 112 cm koi. See [[Verification]].

**Near-bank fishing** | Main 0C1A4929 matched, 437 tests passed. Both casting positions reached the same bank before landing. Up to 2.5 tiles of dry ground along line. See [[Verification]].

**Shore landing** | Main C2C25DB5 matched. 425 tests passed. Fish must reach 1.38 tiles from angler. Gold bar follows actual distance. See [[Verification]].

**Apple trees and bush clearing** | Main 29517554 matched. 419 tests passed. Plant one apple on open grass. First ripe crop at 300 simulation seconds, then three apples per 180 seconds after picking. Verified Library growth stages and Search debris frames. Use --test-menu --test-state --hold-state --library "Bush" "Search" to capture motion without changing cards. See [[Animals]] and [[Controls]].

**Pond breeding and counterpull** | Main 16C15B2B matched. 418 tests passed. Same-species adults can breed every three town days. Right-click caught fish near water to release. Opposing runs slows fish and reeling with a strong counterpull turns them toward shore. See [[Terrain and water]] and [[Verification]].

**Zombie Arena** | Main 16C15B2B matched, 418 tests passed. Separate 64 x 64 settlement save. --test-menu --arena-review passed orbit, pitch, west travel to x -11.95, waves, Tab, K and original settlement return. Training Yard remains separate. See [[Arena and training]].

**Fish growth and yield** | Main E4AD42C1 matched. 410 tests passed. Replay verified 112 cm koi at 20.46 kg and 15 yr 8 mo with nine meat in inventory. A simulated day adds one month. Item measurements freeze on landing. Saved pockets, bags and dropped carcasses preserve the catch. See [[Villagers and inventory]], [[Terrain and water]] and [[Verification]].


**Plant berry bushes** | Main 72ABA8A1 matched. 409 Rust tests and 14 definition tests passed. Checked 6 Library views across 3 varieties. Aim at grass, scroll and tap E. See [[Animals]] and [[Controls]].

**Fish sizes** | Main EBDB0531 matched. 403 tests passed. Fishing Hole replay landed 112 cm koi, 20.46 kg, 15 yr 8 mo. Stable age, mass and length control visible size, clearance, grip and fight. Size is fixed at spawn. Inventory stacks keep normal carry weights. See [[Terrain and water]] and [[Verification]].

**Design planning** | [[Design backlog]] now tracks 161 proposals and 9 verification tasks. Start with W01-W06 for stock reservations and cancellation. Priorities are suggestions. No game changes.

**Berry bushes** | Main A6DA4AC3 matched. 400 Rust tests, 14 definition tests and 5 rendered Library states passed. Stick searches consume bushes. Picking ripe red berries, blueberries or blackberries keeps each bush growing. See [[Animals]] and [[Villagers and inventory]].

**Shore fishing** | Main A6DA4AC3 matched. 400 tests and rendered pond replay passed. Running wake, handle steered by cursor, tip loaded toward fish, gradual bait retrieval and tension recovery on release. Koi 47 cm jumped into both hands, rod returned, second cast cancelled and fresh right press guarded both sides. Reel WAV auditioned separately because replay mutes cues. See [[Controls]], [[Terrain and water]] and [[Verification]].

**Home** | Main 0E70955F matched. 400 tests and normal and small menu replays passed. Main and pinned shortcuts launch without arguments. Existing cottage picture now has animated lighting, fireflies and stream glints. See [[Interface guide]].

**Shared timed actions** | Main 0E70955F matched. 400 tests passed. Player crafting queue, bulk transfer, bush timer and colony jobs share timing. Drink and wash can chain. No rendered replay. See [[Villager routines]], [[Crafting and recipes]] and [[RimWorld work systems]]. Reservations remain a proposal.

**Rod resistance** | Main DE96214D matched. 391 tests passed. Fishing Hole replay landed koi, cancelled second cast, blocked on fresh right press and turned sight both ways. Ten cane sections bend toward the mouse. Left-click casts and hooks, hold to brake runs or reel during rests. See [[Controls]] and [[Verification]].

**Bush search** | Main DE96214D matched. 391 tests passed. Tap E for 2.5 seconds of searching, alternating hands, rustling and gold progress. One roll per game day per bush. See [[Animals]]. No rendered replay.

**Cursor fishing** | Main 56D9B715 installed and matched. Mouse steers opposite runs. Feet locked from cast to landing. 385 tests and rendered Fishing Hole replay passed with opposing keyboard input. See [[Controls]].

**Fishing Hole** | Main 93542BC2 matched. 384 tests passed. Camera cast, koi landing, pond entry/resume/town restoration and both menu sizes passed. Rod visible on selection. Counter A/D then hold E on rests. Test replays mute fishing cues. See [[Terrain and water]] and [[Verification]].

**Rod fishing** | Main 5EA52F73 installed and matched. 382 tests and rendered player fishing replay passed. NPC fishing verified in simulation. New second starter has rod and 5 bait. See [[Terrain and water]], [[Crafting and recipes]], [[Villagers and inventory]] and [[Verification]].

**Shore fishing** | Main 1A60BB07 installed and matched. 376 tests passed. E casts beyond hand reach, E reels on bite. See [[Terrain and water]]. Live shore playtest pending. 12 Hearth specialist profiles configured with automatic routing in AGENTS.md. Wild and Sentinel used fallback roles during setup.

**Graphite interface** | Main 7D3719D4 verified and installed. 375 tests and placement, menu and catalog replays passed. Build defaults to Animals at 35%, shared menu paths, sidebar, search and density. See [[Build tools and panels]]. Recovered town_ui.rs from backup plus excerpts after encoding failure. Keep edits UTF-8 and encode before writing. Full Town replay beyond placement unverified.

**Build object selection** | 98108B3A installed and relaunched. 374 tests passed. Click and box selection include carts and simulation objects. Edit commands remain scoped to placed objects. See [[Building anatomy]].

**Builder panel restart** | Main 5CF9A529 matched. 371 tests passed including layout round trip. Existing large layout opened maximized at 2560 Ã— 1369. Earlier versions never recorded hidden panels. Hide once to persist. See [[Build tools and panels]].

**Build selection** | Main 5CF9A529 installed and hash matched. 371 tests passed including reversed fractional drags and rotated edges. Screen rectangle uses projected bounds and release position. No rendered replay. See [[Building anatomy]].

**Blood and injury decisions** | Main 96CAEBED installed and hash matched. 369 tests passed. Corpse pools persist with bodies, cuts have one 70% clot chance after 10 seconds, villagers use equipment and animals rest for serious wounds. No rendered replay. See [[Villagers and inventory]] and [[Animals]].

**Library sheets** | Main 2D113A0C hash matched. 484 checked sheets including nested variants. 363 tests passed. Library and Sheet replays passed at both window sizes. Regenerate after model changes. See [[Reference workflow]].

**Fractures** | Main 2045ACF7 installed and hash matched. 363 tests passed. Walk while bandaging, stand still to extract, stitch or fit a splint. Splint takes one stick and one bandage. Herd mobility responds to fractures. No rendered replay. See [[Villagers and inventory]] and [[Arena injuries and treatment]].

**Wounds** | Main 864BA138 installed and hash matched. 356 tests passed. Shared six injury types, blood drops and pools. H then hold F for self or V for nearby care. Herd uses whole-body damage. No rendered replay. See [[Villagers and inventory]] and [[Arena injuries and treatment]].

**Live vault** | Main C3790C06 verified, installed and relaunched. 351 tests passed. Isolated live GLB add, replace, note hide, restore and removal passed. Open Morel preview deletion and restore gave 476 to 475 to 476. Native fallbacks remain. See [[Reference workflow]].

**Asset capabilities** | Main C3790C06 installed and hash matched. Build passed 351 tests, definitions passed 14. Build and Library share 12 sections. Text tree shows 478 entries across 97 paths. Six alternate human models stay in game. Checked role filters, inheritance, grouped variants and search. No rendered replay. See [[Controls]] and [[Villagers and inventory]].

**Animal falls** | Main 56C1BF8D installed, hash matched and relaunched. 345 tests passed. Horse, deer, poultry and hare falls checked with projected mesh frames. Live kills not reviewed in game. [[Animals]]

**Tower sight** | Main 7A09F2B8 installed, hash verified and relaunched. 344 tests passed. Second window stops sight behind buildings. Exact screenshot angle unreviewed. [[Camera and visibility]]

**Arena gait** | Main 5FAE392F installed and hash matched. 343 tests and stride replay passed. Runtime elbows, knees and ankles for town and Build. See [[Villager running animation]] and [[Animals]]. Custom outfits not visually reviewed.

**Interaction wheel** | Main BCBBA554 installed and hash matched. 341 tests passed. Choices grow upward from 20 UI pixels above the melee meter. Visual check pending. [[Controls]]

**Settlement pursuit** | Main EC5DBAB4 installed and hash matched. 341 tests passed including corpse crossing, live blocker flanking and crowd spacing. Stride and path choices vary by spawn. Live combat feel unreviewed. See [[Practice rival and zombie waves]].

**Town melee** | Main EC5DBAB4 installed and hash verified. 341 tests passed including recovery timing. White lightning meter above prompts follows swing through recovery. Visual check pending. [[Controls]]

**Asset families and save retry** | Main 3F03F11D installed and hash checked at integration. Build passed 338 tests. Town controls and HUD split. Yard retries failed saves. Asset families covers 484 assets, 69 templates and 4,355 preview states. [[Controls]] Â· [[Villagers and inventory]]

**Library Details** | Main EC5DBAB4 installed and verified. Replaced code view with labeled traits, appearance, states and expandable sources. Checked split and expanded views at 800x540 and 1280x780. 341 tests passed. See [[Controls]].

**Library playback** | Main 5E60F036 installed and verified. Click a state to play or restart it. Click Variants to change the preview. 484 cards, 4355 state entries, 336 Rust and 6 dependency tests passed. Preview frames inspected for 12 examples including horse, armour, bench, bow and bed. Staged prop and creature previews approximate some actions. See [[Controls]] and [[Reference workflow]].

**Build panels** | Main CB812F09 installed, hash matched. 335 tests passed including both Tab selection regressions. Live Build showed Weather and Panels icons and Tab hid Walls. User resumed play before live reopen and corner checks. See [[Build tools and panels]] and [[Villager and item panels]].

**Native Library** | Main B7ABAEA6 installed and hash matched. Includes People controls. Local Add-ons replaces the Workshop folder. Browser, approval and snapshot gates retired. Use `--library` for asset inspection. Animation and variation metadata only. 330 Rust and 6 dependency tests passed. Both menu and Library replays passed at both sizes after retrying the small menu. See [[Controls]] and [[Reference workflow]]. Prior gates below are historical.

**People** | Installed A8F79CD5. All ten People keys inherit Resident and support K after reload. 329 Rust and 11 template tests passed. Browser controls and coverage passed using archived browser. Asset approvals retired. Main hash verified. See [[Workshop acceptance]].

**Asset reevaluation** | 484 review drafts pending, 2,733 states measured, 911 sequences and 39 condition panels. Workshop browser checks passed. No Rust tests or new game build. Active 786d933d1462 unchanged. See [[Workshop acceptance]]. Next verify gameplay, item chains and physics. Preserve the inspection-only Dead Tree note.

**Content acceptance** | Main 281C88F2, active 786d933d1462. 484 prior cards pinned, no fresh approvals claimed. 326 Rust and 18 Python tests passed. Browser review, template and slot checks, horse and resident replays passed. Use the verified target for draft exports. Resolve stale indexes before packaging. External work needs independent review.

**Live templates** | Main 313DA7D9 installed. [Guide](../game/definitions/README.md). 484 cards and 597 keys. 326 Rust and 10 Python tests passed. Browser inheritance, coverage, Town, horse and resident checks passed. New behavior handlers still require Rust.

**Horse riding** | Main 35523C9A installed. Trapped free horses recover near buildings. Courser and Ashfall join the herd. 325 tests passed including in-memory save check. Town, residents and horse replays passed. See [[Animals]].

**Build library** | B787437A installed. Folded Maps icon, responsive tabs and growing previews verified in game. 322 tests passed. Floating terrain controls can overlap wide libraries. See [[Build tools and panels]].

**Live Workshop creatures** | Truffle and Ashfall fitted. Select the goblin and press K for control. Place the eel in clear deep water. Leave room for roaming and unpause. See [[Verification]] and [[Props and scenery#Creatures]]. Flying and humanoid templates still need adapters.

**Ashfall** | Quadruped first fit complete. 482 Workshop assets, 2,713 states and 298 Rust tests passed. See [[Verification]] and [[Props and scenery#Creatures]]. Humanoid and flying still need visual fits.

**Dunecoil** | New serpent fit verified. 481 Workshop assets, 2,705 states and 298 Rust tests passed. Asset-only labels now load from Game/cards.json. See [[Verification]] and [[Props and scenery#Creatures]]. Humanoid, quadruped and flying still need first visual fits.

**Piplet** | Two new Sculta cards delivered together. 480 assets, 2,699 states and 297 Rust tests passed. First slime fit verified. See [[Props and scenery#Creatures]] and [[Verification]]. Humanoid, quadruped, flying and serpent still need first visual fits.

**Mushroom profile** | Workshop has 478 assets and 2,692 states. Mushroom monster and Woodland mushroom ring are separate scenery cards. The installed game passed 297 Rust tests. See [[Props and scenery#Creatures]] for the eight actions. Other template families need a visual fit check on first use.

**Model delivery** | Frog model_intake and model_finish now run Sculta audits, reviewed Workshop registration, guarded Cargo builds, packaging, browser coverage and vault checks. Goblin replay with recompilation passed 297 Rust tests, 476 cards and 2,683 states. Use [[Verification]] for retry and evidence checks. New profiles still require pose and appearance review.

**Goblin warrior** | World / Animals library card `Workshop/Game/assets/goblin`. Standing and Walk are Workshop poses. Hit reaction, Collapse and Sleep are studies. Not live fauna and not shipped. Pipeline now registers finished Hearth models unless preview only. See [[H-workshop-game-assets-goblin-d72d1449]] and [[Props and scenery#Creatures]].

**Eel swim review** | The shared Hearth build and Workshop Animals card use the same 14-joint river eel and three four-second swims. Check with --build --test-town --eel-review in an isolated folder. E catches yield Whole fish. See [[Villagers and inventory]] for behavior.

**Stag motion study** | Global model-pipeline skill, shared game/rig_review. Stag 12345 passed turn, walk and trot. Eel is a separate Sculta style study. No published changes. See [[Reference workflow]].

**Rabbit motion study** | game/rig_review/pipeline.py offline review. Candidate 7 reproduced. Blind Riggs ear proposal verified, redundant tail rejected. Three constrained hops passed frame QA. No game binding or card changes. See [[Reference workflow]].

**Riggs limb review** | Isolated OpenHarness articulate.py passed the six-pair placement and marker tests. No model edits or binding. Actual deformation remains untested. See [[Frog memory]].

**Riggs trial** | Isolated OpenHarness hook verified on Town Villager estimates. One retry passed six pairs. No model or game changes. See [[Frog memory]].

**Scout** | Hybrid catalog and Omni lookup verified on Dead-Tree. Exact runtime limits preserved. Unrecognized wording still needs review. See [[Frog memory]].

**Worker corrections** | [[Frog memory#Tested repair lessons]] records the cat gait, GLB, review, privacy, measurement and build fixes. Retrieval tested for four topics. No game change.

**Ginger cat** | Main A3D64348 installed and verified. 294 tests passed. World / Animals, village and generated maps. One feather per cat after five steps. Workshop tested 473 cards and 2691 states. See [[H-workshop-game-assets-cat-3ce61377]] and [[Props and scenery#Creatures]].

**Build panel layout** â€” Main 0B0D9299 installed with matching hash. 292 tests and Build passed. Move by the top grip, widen from either edge, F8 restores defaults. Layout persists locally. See [[Build tools and panels]]. Live pointer review remains optional.

**Cursor facing** Grounded WASD tracks the pointer without guard. Main 0B0D9299 verified and installed, 292 tests passed. Existing bow gait reused. Manual check pending for lateral footwork. See [[Controls]].

**Workshop 3D state inspector** â€” Main 06EFB807 installed and hash verified. 289 tests and Build passed. Chrome opened 555 unique cards and exercised 3,281 state selections including stills. 494 cards have timed playback. Game systems indexes 1,411 declarations including tests. Workshop studies are illustrative and 61 cards are static. Refresh snapshots after game changes as described in [[Art files]]. Further work can replace staged effects with native runtime tracks as they become available.

[[Start Here]] ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· [[Source map]] ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· [[Verification]]

**Zombie hover range** - BB9B7B27 installed and launched. 289 tests and Build passed. Isolated replay confirmed hover-only red for out-of-reach sword target, green with bow. Green takes priority, idle distant enemies have no outline. See [[Practice rival and zombie waves]].

**Zombie appearance and range** - Main 42CCE37B installed and launched. 288 tests passed. Day, night, fallen pose, red hover and green sword/bow verified in isolated render. Far target was outside view. See [[Practice rival and zombie waves]].

**Villager defense** - 8657E623 verified, installed and launched. 286 tests and Build passed. NPCs use carried armor, swords, axes and bows. Zombie markers, temporary health bars and red flashes. Check readability and balance in a live night raid. See [[Practice rival and zombie waves]].

**Settlement zombie waves** - Main CC3B6B84 installed and launched. 283 tests and Build passed. Initiate waves next to Dusk, 22:00 to 06:00, escalating speed, weapons and armor. Live balance check pending. See [[Practice rival and zombie waves]].

**Moving melee and backpedaling** - Main CC3B6B84 verified and installed. Sword and axe track cursor through contact. Backward travel reverses the gait after aim. 283 tests and Build passed. Live movement check pending. See [[Controls]].

**Asset collisions** - Main 1BE76351 installed and relaunched. Build and 277 tests passed. Live yard bodies block walking and routes. AGENTS.md requires physics for new assets. See [[Props and scenery]]. Manual in-game sweep pending.

**Bow draw pace** - Main 1C2B22EF verified and relaunched. Drawing slows walking by 42% and suppresses sprint until release. 276 tests and Build passed. Live feel check pending. See [[Controls]].

**Roof visibility** - Main 53B4B75D verified and relaunched. Forward sight through a doorway or window reveals the interior and cuts upper floors. 275 tests and Build passed. Live doorway check pending. See [[Camera and visibility]].

**Wildlife sight** - Main BF8090C4 verified and installed. Hares and water creatures follow direct-control sight. 275 tests and Build passed. Live shoreline turn check pending. See [[Camera and visibility]].

**Walking bow aim** - Main 456E0F19 verified and installed. Grounded draws and releases use the cursor while moving. 274 tests and Build passed. Live aiming check pending. See [[Controls]].

**Horse jump** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 456E0F19 matched. 274 tests and Build passed. Reviewed the Courser rig at takeoff, tuck, reach and recovery using simulated transforms. Saddle follows body pitch. Live rider and gallop feel pending. See [[Animals]].

**Nearby cargo** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 3B906628 verified and installed. Open cargo, Storage and L use inventory. Bare carts take four units. Shift-drag one or drag a stack between Nearby stores. 273 tests and Build passed including simulated input and capacity rollback. Live visual check pending. See [[Storage]].

**Lower raised sections** - Main 7281AB8A verified and relaunched. 264 tests and Build passed, including full 2x2 removal, Undo and overhang preservation. Live arrow check pending. See [[Building anatomy]].

**Overhangs** - Lower fills the selected space beneath a raised deck. 263 tests and Build passed. Main 625E618E verified and relaunched. Manual Market check pending. See [[Building anatomy]].

**Nested bags** - Main B9CC38E0 installed and relaunched. 262 tests and Build passed. Double-click a bag in Pockets or inside a bag. Back restores the parent page. Shift-click and drag use both panes. See [[Villagers and inventory]]. Manual visual check pending.

**Cart gravity** - Main 2657FCCF verified and relaunched. 255 tests and Build passed. Horse and cart fall separately on drops. Tested steps, ledges, mid-fall dismount, uphill walls, fords and cornering. Manual slope check pending. See [[Animals]].

**Day and night** - Main 42372163 verified and installed. All 252 tests passed. Normal speed gives four minutes each of daylight and night. Regrowth and decay follow the new day length. Check pacing in play. See [[Villager routines]].

**Cart steering** - Main 42372163 verified and relaunched. 252 tests and Build passed. Hitched horses ease through bends. Walking corner and reversal tested at 30 and 120 Hz. Manual feel check pending. See [[Animals]].

**Wearable packs** - Main CB88DB05 installed and relaunched. 250 tests and Build passed. Four craftable backpacks, new waist model, bedroll and canteen. Loaded swaps, nesting, death and preview tested. Manual drag and worn fit check pending. See [[Villagers and inventory]].

**Whole game and catches** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 7E036F32 verified and relaunched. 248 tests and Build passed. Ten species use whole pickup and axe processing. E catches aquatic life. See [[Animals]] and [[Villagers and inventory]]. Manual aim and icon check pending.

**Dropped logs** - Main 12B1AA40 installed and relaunched. Axe splits one inventory-dropped log per hit, including saved stacks. 243 tests and Build passed. Manual aim check pending. See [[Villagers and inventory]].

**Bag transfers** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main C27C21B9 installed and relaunched. Shift-click in an open container transfers whole stacks in either direction. Shift-drag moves one. 242 tests and Build passed. Manual click check pending. See [[Villagers and inventory]].

**Turkey butchering** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 400714E4 verified, installed and relaunched. 242 tests and Build passed. E and Nearby take one carcass. Two axe strikes drop meat. See [[Animals]] and [[Villagers and inventory]]. Visual prompt and icon check pending.

**Bag preview** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main E64C9918 installed and relaunched. Town now switches from character to selected 3D bag. 239 tests and Build passed, including camera layer isolation with real container meshes and Back. Manual visual check pending. See [[Villagers and inventory]].

**Cart crossings** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main E0A755B2 verified, installed and relaunched. 238 tests and Build passed. Linked carts and covered wagons ford with load-sensitive immersion, drag and wakes. Wake WGSL validated separately. Check the moving waterline visually in game. See [[Animals]].

**Inventory and container zoom** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 104B7247 verified and relaunched. 237 tests and Build passed. Side bags take drops. Health and bags expand across Nearby within the original frame. Two straps and a craftable torch use shared portrait and world meshes. See [[Villagers and inventory]]. Check the transition and torch at dusk in game.

**Trees and animals** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main B569EF39 verified and relaunched. 236 tests and Build passed. Round trunk collision, camera fade, animal swimming and bank jumps, mobile hares and mounted jump input. See [[Animals]] and [[Terrain and water]]. In-game visual review pending.

**Gable finish** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 5B88325E verified and relaunched. 233 tests and Build passed. Both gables inherit the wall finish and paint under the ridge. See [[Selecting and editing]]. Visual check on the pictured house pending.

**Wall clearance** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main BC1FFFC0 verified and relaunched. 227 tests and Build passed. Direct control now respects body width at steep banks and corners. See [[Terrain and water]]. Visual check in the original pit pending. Separate pocket panel and creature work left to their owners.

**Terrain selection** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Front-to-back picking and stationary dig guard in editor.rs. Cyan cut marks stay on the tile top. 225 tests and Build passed. Main D2C02BDB verified. See [[Terrain and water]].

**Workshop Meadow** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Browser verified 30 cards with loaded thumbnails, 20 under Plants and 10 under Rocks. Reload older Workshop tabs. See [[Art files]].

**Meadow scenery** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· 10 each of Flowers, Rock and Sedge in Town and Workshop. See [[Props and scenery]]. 221 tests and Build passed. Main installed and hash checked. Sculta previews reviewed, in-game visual check pending.

**2026-12-18** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Work in game/ (Rust and Bevy). Use work/ for the web reference. Keep the native app independent. Use Dec 18 pre/outputs/Hearth Settlement.lnk, targeting pre/outputs/Hearth.exe with `--build`.

- Cursor controls. Point at a reachable horse to mount with E, scroll the centered action list and tap E to confirm. Windows require aim through release. Includes bed sleep and stairwell changes. 130 tests and Town, Menu and Yard passed, including off-window E and horse mounting. See [[Controls]].
- Rooms now includes Floor, Balcony, Wall, Open wall and Railing. Square-grid enclosures auto-fill. Town replay frame 1522 verifies a Floor 2 balcony drag and wall opening. Columns beyond two tiles are automatic. See [[Build tools and panels]]. Packaged and launched after all checks.
- Double-click a building piece and left-drag to move the group. Single clicks still target individual components.
- Villagers navigate indoor doors and floor links to find beds.
- Select a villager and use K to take control. Tab opens the arena-style inventory. Colony handles needs and jobs. [[Villagers and inventory]]
- Latest verification passed 125 unit tests and Town, Menu and Yard replays. Recheck after edits. The evidence covers specific scenarios, not complete web parity.
- Town resources remain separate from equipment. Town arrows use the arena flight sweep and embed in the visible town mesh. E recovers them. Arrows strike villagers and hares. Check [[Villagers and inventory]] for injuries and treatment. [[Design backlog]]

**Movement** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Space loads the legs before a lower jump. In direct control use 1 for axe, 3 for sword and click or J to swing. See [[Character rigs and equipment]]. [[Terrain and water]] covers lake reflections and underwater scenery. Town movement now includes the approved run, jump and landing, low crouch and moving sneak. See [[Villager running animation]] for both previews and tuning. K leaves control. Esc opens the menu. Keybinds remaps jump and crouch. See [[Controls]]. The small menu replay also passed. The direct-control camera eases onto banks and water. See [[Camera and visibility]].

**Window vault** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Both hands plant, the hips turn and the boots swing sideways. See [[Indoor routes and direct control]] for the replay and contact test. Hold E and scroll to Vault through on either side of an open window. Tap E on broken glass. The Town replay verifies both crossings and arrows falling out of opened panes. 109 unit tests and Town, Menu and Yard passed. Use the single Hearth.exe in the animation workspace. The project shortcut points there. See [[Verification]] for packaging and [[Indoor routes and direct control]] for the replay.

**Next** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Play-test K-control into water and onto raised banks.  If asked for priorities, see [[Design backlog]]. Start with `python game/tools/handbook.py --resume "topic"`. See [[Agent lookup]] for progress updates.




**Movement** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Nearby fish scatter when you walk along the bank, swim past or jump into water. They regroup when you stop. Fishing is still planned. Move toward a crate or chest and press Space to jump onto it. Doors swing continuously and reveal the interior. Tap E on either side of a window to toggle it or hold E, scroll to Break and release with an axe or sword. Broken windows stay open. Arrows pass through open doors and open or broken windows. See [[Terrain and water]], [[Indoor routes and direct control]] and [[Controls]].

**Workshop** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Use $hearth-reuse and run `python game/tools/reuse.py "item parts"` before creating art. See [[Art files]]. The installed game includes Items ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€šÃ‚Â ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÂ¢Ã¢â‚¬Å¾Ã‚Â¢ Studio 1ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã¢â‚¬Å“4, town villager and terrain overrides. All suites passed. An isolated Town replay loaded four models, Orchard and a grass texture and exited 0. The live profile remains unchanged. Verify footprint and clipping for large props before publishing.


**Windows and wardrobe** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Closed casements use flat glazing. Editor and E actions use the same room state. 109 tests and Town, Menu and Yard passed. The animation workspace Hearth.exe was updated without closing the existing session. Hearth Workshop now shows 220 wardrobe models, 20 preset outfits included. Checked all 20 six-joint sets, 8 skin tones, fitting-room preview, search, material filters and a custom outfit save. Character maker now has Randomize and Save to Library. Verified 100 randomized combinations and one byte-identical preview export under Characters. The showcase hides source files. See [[Asset catalog]] for material and gameplay limits. No shared villager override was published. See [[Asset catalog]] and [[Indoor routes and direct control]].

**Context and checks** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Compact startup now keeps all pending checkpoints. For the full baseline add --full. See [[Token audit]] for the local usage meter and frame review script. Workflow tests and the three-frog counter comparison passed. Measure actual savings on the next comparable task.

## Settlement update
**2026-12-18** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· 125 release tests and Town, Menu and Yard passed. Packaged the verified binary and source in the animation workspace. See [[Villager routines]], [[Storage]], [[Animals]] and [[Character rigs and equipment]]. Town frames 2364, 2378 and 2392 cover the panels. Frames 2429 and 2474 show the saddle and bench with two attached carts and three boxes. H opens Health. Backslash hitches and Shift + Backslash releases. The let-2 output shortcut opens this same build.

**Open work** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Check long sessions on custom terrain, cornering and rider intersections. Grain is the only crop. Animals accept arrows and melee, and do not reproduce. Ground-level stores handle automatic work. Transfers are instant from the ledger. Move contents out before deleting a store. Native garment motion uses split waist hinges. There is no Unreal plugin.

**Active moodles** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· The right column uses cream pixel-art tiles with one to four severity marks. Hover for details and click to act. See [[Villager and item panels]]. All 44 variants checked at HUD size. 145 tests and release build passed without a replay. Use `verify.ps1 -Suite Build` for routine packaging. Full visual tours are opt-in. See [[Verification]].

**Bed sleep and stairs** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Tap E over a nearby free bed for 30x time and press E anywhere to wake. Side entry into the open stairwell now falls while the top tread supports normal travel. See [[Indoor routes and direct control]]. Both new tests passed in the 130-test suite with Town, Menu and Yard. The sleep regression uses simulated input. Check the HUD in a furnished custom room during play.
The shared build with sleep and stairs was packaged and launched. The installed executable matched the verified release by SHA-256.


**Hunting and carts** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· 141 tests plus Town, Menu and Yard passed. Packaged Frontier binary matches release SHA-256. Town frames 2497 through 2882 exercise guard, axe damage, partial loot, decay to skeleton, taking bone fragments, felling and splitting timber, and a covered team. See [[Animals]] and [[Controls]]. Next check tight wagon turns and loaded wagons on custom terrain. Wagon upgrades are free. The guard reduces frontal arrow power. NPC hunters still resolve jobs through the colony simulation.

**Town body loot** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Tab within 2.25 units lists dead villagers' stacks and supplies. See [[Villager and item panels]]. 144 tests plus Town, Menu and Yard passed. Separate verified shortcut in 2026-12-18/x20-pressing-tab-while-next-to/outputs. Existing game stayed open. Next check click and drag in live play.

**Gallop and animal falls** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Shift raises fit unloaded speed to 11 m/s. Player kills now animate all four species before settling. See [[Animals]]. 144 tests and Town, Menu and Yard passed. Separate shortcut in 2026-12-18/shift-while-riding-horse-should-make/outputs. Next review bird and horse falls in live play.

**Movement and HUD** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 let-2/outputs/Hearth Settlement.lnk now starts Movement/Hearth.exe. Walk, sprint, block and attack along actual travel. Stop to face the cursor. White walking dock removed. Tab opens Items, Z toggles Colony in direct control, K exits. 144 tests and Town, Menu, Yard passed. Town frames 2916 and 2956 verify running left and stopping with pointer right. Other simultaneous Lead work remains separate.

**Character takeover** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· K and Control keep live position and heading. Walk out of existing overlaps without automatic relocation. See [[Indoor routes and direct control]]. 145 tests and Town, Menu, Yard passed. Dec 18 let-2 and some Hearth Settlement shortcuts now start some/outputs/Hearth.exe. Restart to use the fix.

**Gallop fix** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Both Shift keys now accelerate even at zero food, water or energy. 145 tests plus Town, Menu and Yard passed. Verified let-2, some and shift-while-riding-horse-should-make shortcuts against release. See [[Animals]]. Next check feel on loaded teams.

**Horse cadence** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Full gallop is 2.27 strides per second with one saddle bounce. Travel unchanged. See [[Animals]]. 146 tests and Town, Menu and Yard passed. Three launchers verified. Next review riding feel at full speed.

**Selection rings** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Prop and character hover and selection use yellow ground circles. Structural outlines unchanged. See [[Selecting and editing]]. 147 tests and Build passed. Verified Dec 18 se/outputs/Hearth Settlement.lnk against release. Existing session untouched. Next check appearance in game.

**Hotbar rations** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Direct control uses Tab, F, hotbar selection and left-click. See [[Villager and item panels]]. 149 tests and Build passed. Dec 18 i-shouldnt-be-able-to-eat and se packages verified. Next check in-game feel.

**Tree bars** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Axe hits show remaining cuts for 30s then fade over 1.5s. See [[Props and scenery]]. 150 tests and Build passed, combined package also includes camera work. Dec 18 i-shouldnt-be-able-to-eat/outputs/Hearth Settlement.lnk targets verified Tree bars/Hearth.exe. Older game left running. Next review canopy clearance in game.

**Villager takeover** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Select gold diamonds through foliage or roofs. K or Control eases to the live villager over 0.48s. Floor checks and click jitter fixed. See [[Camera and visibility]]. 152 tests and Build passed. Verified Dec 18 cli/outputs/Hearth Settlement.lnk and executable. Earlier sessions unchanged. Next check in-game feel.

**Wall selection** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Alt-drag keeps the moved wall span outlined through release. Double-click selects the building. See [[Selecting and editing]]. 153 tests and Build passed. Verified Dec 18 when/outputs/Hearth Settlement.lnk and executable. Prior session left running. Next check in-game feel.

**Columns** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Single-click automatic storey and balcony columns to outline only the support. Double-click connected columns for the group. 155 tests and Build passed. Dec 18 when/outputs/Hearth Settlement.lnk verified against Columns/Hearth.exe. Existing session unchanged. Next check in-game feel.

**Wood pickups** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 for-some-reazosn-not-all-trees/outputs/Hearth Settlement.lnk opens the new build. Mesh hits, bush sticks, separate log/plank/stick pickups, pack previews and P to split. See [[Animals]]. 156 tests and Build passed. Next check live aiming and pack layout.
**Nearby loot** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 for-some-reazosn-not-all-trees/outputs/Hearth Settlement.lnk now targets Nearby/Hearth.exe. Click wood stacks in Tab within 2.25 units, see counts under backpack. 157 tests and Build passed. Old game left running. Check live UI next.
**Backpack** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 for-some-reazosn-not-all-trees/outputs/Hearth Settlement.lnk now targets Backpack/Hearth.exe. Wood in ordinary stackable slots, automatic migration, click or drag Nearby loot, ASCII X close. 161 tests and Build passed. Verify live visuals next.

**Wants & Needs** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 in-the-inventory-when-u-click/outputs/Hearth Settlement.lnk opens Needs/Hearth.exe. Tab, portrait, Wants & Needs. Nine live meters and up to two suggestions. See [[Villager and item panels]]. 161 tests and Build passed. Check live layout next.

**Hotbar** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 in-the-inventory-when-u-click/outputs/Hearth Settlement.lnk opens Hotbar/Hearth.exe. Equipped hand no longer shadows top row. Freed slots usable immediately. 162 tests and Build passed. Existing games left running. Check live slot interactions next.

**Pond life** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 let-3/outputs/Hearth Settlement.lnk opens Pond/Hearth.exe with --build. Perch, koi, surfacing frogs and turtles, floating logs and leaves. See [[Terrain and water]]. 164 tests and Build passed. Package hash verified. Live pond review pending.

**Inventory and loot** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 go-do-some-research-around-project/outputs/Hearth Settlement.lnk opens Inventory/Hearth.exe with --build. See [[Villager and item panels]] and [[Villagers and inventory]]. Added the AGENTS.md item checklist, items.rs catalog, source filtering, individual supplies, bone stacks, context actions and drag crafting. Build passed with 166 tests. Verify UI in game next. Food remains colony cargo. Durable handles for queued actions and Nearby stores are pending.

**River build** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 let-3/outputs/Hearth River.lnk opens River/Hearth.exe with --build. Single-species schools, frogs hopping from logs and banks, seeded driftwood, E and Nearby river pickups, rock arrows. 171 tests and Build passed. Live visual check pending. See [[Terrain and water]] and [[Villagers and inventory]].

**Instant Nearby loot** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 fiux/outputs/Hearth Nearby.lnk opens Nearby/Hearth.exe with --build. In Town and Yard, press left mouse to take one directly into the pack or Shift-click for the stack. Replaces dragging from loot. Build passed 174 tests, package hash verified. No live playtest. Food and furniture replay verification remains separate.

**Food and furniture** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 go-do-some-research-around-project/outputs/Hearth Settlement.lnk opens Food and storage/Hearth.exe. Saved apple, grain and meat stacks, nearby furniture, selected-source Shift+B, searched bodies persist to decay. 174 tests and Build passed. Focused rendered inventory and full Town passed. Menu passed. Yard run exited 0 but last checkpoint unconfirmed. User requested no more replays. See [[Villager and item panels]] and [[Verification]].

**Walking guard** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 when-2/outputs/Hearth Settlement.lnk opens Walking guard/Hearth.exe with --build. Hold right mouse to face the cursor while backing up or strafing. Shift sprint drops guard. 175 tests and Build passed, package hash verified. No live playtest. See [[Controls]].

**Sprint to guard** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 when-2/outputs/Hearth Settlement.lnk now opens Sprint to guard/Hearth.exe. Right mouse overrides Shift sprint, release to resume. Updated editor and town_player in shared source. Isolated Walking guard source with this change passed 175 tests and Build, hash verified. Excludes concurrent inventory and labels. No live playtest. See [[Controls]].

**Ground labels** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 pre/outputs/Hearth Settlement.lnk opens Hearth.exe with --build. Hold Alt in character mode for ground names and counts, hover a prop for its name. Build passed 180 tests and package hash matched. Includes concurrent inventory work as of build. No live playtest. See [[Controls]].

**Packs and proximity** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 go-do-some-research-around-project/outputs/Hearth Settlement.lnk opens Packs/Hearth.exe with --build. Includes guard and ground label changes. Nearby keeps its width, partial stacks stay visible, drag the title, hover a container for an outline. Carts and ground stores share L cargo. Tables take loose drops. I opens a worn pack, U drops it. See [[Villager and item panels]] and [[Villagers and inventory]]. Build passed 182 tests and package hash matched. No replays or live playtest.

**Interaction labels** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 pre/outputs/Hearth Settlement.lnk opens Interaction labels/Hearth.exe with --build. Alt-hover names NPCs, creatures, carts, troughs and interaction targets alongside loose item labels. 185 tests and Build passed. Hash matched. Inventory edits continued separately. No live playtest. See [[Controls]].

**Overhead names** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 pre/outputs/Hearth Settlement.lnk opens Overhead names/Hearth.exe with --build. Hold Alt for ground items and all visible NPC and creature names. Only props require hover. Controlled villager excluded. 185 tests and Build passed, hash matched. No live playtest. See [[Controls]].

**Container tabs** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 go-do-some-research-around-project/outputs/Hearth Settlement.lnk targets Container tabs/Hearth.exe with --build. The personal grid has bag tabs. Worn contents contribute zero encumbrance. Includes waist pack, nested ring boxes, repair, cups, food quality and heating, initial loot and death spill. See [[Villagers and inventory]] and [[Villager and item panels]]. Build passed 191 tests. Package hash starts 88B781E0. No live UI or replay run per request. Concurrent quick transfer work remains separate.

**Container tabs startup fix** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· The packaged BagLabel added FocusPolicy twice, panicking in hud::setup. The label helper supplies it. Fixed in shared hud.rs and rebuilt the exact Container tabs release in isolation with this one change. Dec 18 go-do-some-research-around-project/outputs/Hearth Settlement.lnk targets the corrected package (0DADB63D). Build passed 191 tests. Normal --build startup with a copy of town-0 stayed responsive for 8 seconds. No replay.

**World placement** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 pre/outputs/Hearth Settlement.lnk opens World placement/Hearth.exe with --build. Shift-click transfers stacks, plain T takes all, no Ctrl selection or Shift+T. Drag a header to move. Drag a carried item outside, pan at edges and release to walk within three tiles and place. 195 tests and Build passed, hash 94CC0982, isolated startup responsive 9s. No live drag test. Separate container grid work continued after build. See [[Villager and item panels]].

**Independent container grid** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 go-do-some-research-around-project/outputs/Hearth Settlement.lnk targets Container grid/Hearth.exe, hash EA6B8A13. Pockets, backpack, waist pack and jewelry boxes switch the center grid. Nearby keeps its world filter. Older saves sort eligible off-hotbar supplies once when both bags are empty. See [[Villager and item panels]]. 198 tests and Build passed, including a headless HUD grid switch test. Copied-save startup and migration verified. No replays. Separate Patch work on delivery is ongoing.

**Storage delivery** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 pre/outputs/Hearth Settlement.lnk opens Storage delivery/Hearth.exe with --build, hash 9E4D47FB. Green storage target, gold loose drop. Fixed early stop at 3.115 tiles. Replans blocked approaches. Includes independent container grid. 201 tests and Build passed, startup responsive on copied save. No live drag test. See [[Villager and item panels]].

**Main build** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Use Dec 18 pre/outputs/Hearth.exe and Hearth Settlement.lnk for all updates. User authorizes normal close for rebuilds. Run verify.ps1 -Suite Build then package.ps1 -Main. Previous feature folders archived under pre/work. Storage delivery included. 201 tests and Build passed, 9E4D47FB and shortcut verified. Left closed. See [[Verification]].

**Equipped hotbar** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Dec 18 pre/outputs/Hearth Settlement.lnk opens main Hearth.exe with --build, hash DE8449CC. Held icon and count in the gold hotbar slot. Separate Hand cell if the pocket is reused. 202 tests including headless HUD and Build passed. Installed via package.ps1 -Main. No live playtest. See [[Villager and item panels]].

**Container drag** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Hover a tab for 0.25 s to switch grids mid-drag. Exact slots include Pockets and sparse jewelry boxes. 206 tests and Build passed, main 832A9AFD verified. No replays or live playtest. See [[Villager and item panels]].

**Bag equipment** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 832A9AFD verified and relaunched. Back and Waist beside portrait toggle loaded bags into Pockets. Worn tabs and world models follow equipment. 206 tests and Build passed including input, weight and reload. Visual check in live play outstanding. See [[Villagers and inventory]].

**Held gear and weight** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main EC549E30 verified. Both hotbars mirror Hand and reserve its pocket. Backpack and waist use paged weight-based storage. 210 tests and release Build passed. No live visual playtest. See [[Villager and item panels]].

**Dynamic pockets** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 93BC8E56 verified. Town Pockets hold 16 kg and grow below the five fixed shortcuts. Spare armor starts packed on new town spawns. 212 tests and Build passed. No live playtest. See [[Villagers and inventory]].

**Weather rotation** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 49781E9B verified. Camera turns affect only new motion for rain, snow and wind. Splash rings stay aligned to the world during yaw. Build and 213 tests passed. Existing session left open. Reopen for a live rotation check. See [[Weather and smoke]].

**Passive comfort** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main E48B94E7 verified. Sit requires furniture. Comfort and stamina icons no longer start jobs. Cart seating also helps. Build and 215 tests passed. Check chair alignment live. See [[Villager routines]].

**Storage icons** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main E48B94E7 verified. Storage tabs and Town Nearby show details on hover. Container contents branch into draggable rows. 215 tests and Build passed. Live hover and drag review remains. See [[Villagers and inventory]].

**Single game output** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Verified one Hearth.exe and one Settlement shortcut in Dec 18 pre/outputs. Archived 30 previous games and 17 shortcuts under work/hearth-legacy-20261218-215828 with hashes. Default packaging targets Main. See [[Verification]].

**New chat packaging** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Global and project instructions direct every game update to Main. package.ps1 requires -SeparateExport for any custom directory. Nine routing checks passed. One game and shortcut verified. See [[Verification]].

**Shift equipment** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 641EA19D verified. Shift-click equips from Pockets and stows worn gear and Hand. Bag tabs and worn slots use the game models. 216 tests and Build passed. Live icon review remains. See [[Villagers and inventory]].

**Animal proximity loot** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 3139A4B3 verified. Tab lists carcass meat including hares. Nearby and direct actions share remaining portions. 217 tests and Build passed. Live UI unreviewed. See [[Animals]].

**Loaded bags** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main ED0A8329 verified. Drag or Shift-click wearable bags from tabs and worn slots. Overweight pockets slow movement. Nearby supports individual contents and whole bag recovery. 218 tests and Build passed. Live UI review pending. See [[Villagers and inventory]].

**Submerged ground** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main ED0A8329 verified. World-space sand and gravel with depth tint and softened risers. Corrected blocking replay expectation. 218 tests, Build and Town passed. Checked shoreline and swimming shots. See [[Terrain and water]].

**Bank jumps** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 423DA2E4 verified and relaunched. Hold movement toward a dry ledge at takeoff to clear up to one unit. Flat jumps unchanged. 219 tests and Build passed. Pictured location unverified. See [[Villager running animation]].

**Workshop world collection** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· 57 game models matched. Chrome verified 459 cards, 12 animal entries, 8 grass tints and Wardrobe. Kit-only groups download their parent. See [[Art files]].

**Jump facing** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 42DDE4DA verified and relaunched. Blocked movement, jump wind-up and flight ignore passive cursor turns. 220 tests and Build passed. Live animation check pending. See [[Character rigs and equipment]].

**Pit jumps** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main B3AB5E03 verified and relaunched. Two terrain increments walkable, grounded jump survives crossing the rim during wind-up. 222 tests and Build passed including one-tile pit traversal. Pictured location unverified. See [[Villager running animation]].

**Scenery and roofs** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Main 1A2D984F verified and relaunched. Rock footing, passable bushes, narrower trunks and longer gap jumps. Facing openings keeps exterior roofs and shadows. 223 tests and Build passed. Screenshot locations unverified. See [[Camera and visibility]] and [[Terrain and water]].

**Build library** - Main 9460778B verified and relaunched. 251 tests and Build passed including placement and reload for 434 Workshop models and 46 pickups. Manual drag and visual fit pending. See [[Build tools and panels]].

**Build categories** - Main 39DF166D installed and relaunched. 253 tests and Build passed. Six sections, nine categories each. Checked Style and Capes live. Weapons route tested in code only. Build guide reconstructed after encoding failure. See [[Build tools and panels]].

**Shared Build catalog** - Main EE4BC1D7 verified and relaunched. 257 tests passed. Browser checked Clothing and Items containers, Gear attachments, Porter 3D preview, 555 unique cards, no empty tiles. Six wearable files identical. See [[Build tools and panels]].

**Drag feedback and crafting** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Green and red hover checks, Shift, mounts, pockets, bags and storage. 262 tests and Build passed, main B9CC38E0 verified. No replays or live check. AGENTS.md now requires recipes. Next proposed step is the shared registry in [[Crafting and recipes]].

**Crafting book design** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Choose a model from all survival recipes, show costs and shortages, combine ingredients automatically without a grid. AGENTS.md and [[Crafting and recipes]] updated. Design only. Registry and book implementation pending.

**Craft book shipped** ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â· Tab > Craft book. 55 combinations for 50 results, nested bags and optional Nearby source, rotating model preview, batch crafting and ground-level placement. 274 tests and Build passed. Main 456E0F19 and shortcut verified. No live check or replays. Next expand structural and Workshop recipes. See [[Crafting and recipes]].


**Workshop asset states and acceptance** â€” E9EC46AE installed, hash matched, 290 tests and Build passed. Relaunched Build with stable scene keys. Three agents integrated. Browser exercised 585 source keys grouped into 472 cards, 2,686 states and 60 static cards. Controls and negative gate tests passed. See [[Workshop acceptance]] for required state registration. Playable Workshop studies are illustrative. A concurrent Build layout task owns the newer Lead checkpoint.

**Reference library** â€” [[Reference workflow]] and [[Reuse library]] link 472 reviewed IDs to 2,686 preview states. Interactive Workshop watches source changes. Frog search refreshes on demand. Full browser states, controls, live note updates, conflict preservation and the reference check passed. Launch Workshop for linked playback. No game build change.

**Motion links** â€” [[Motion library]] groups 1,865 timed previews by action. Windows hearth-preview links launch Workshop on demand or reuse the active server. Validated 3,158 card and state links. Browser checked Hop, Swim and Lit. No runtime game changes.

**Incremental references** â€” [[Frog memory]], [[Frog log]] and [[Dependency map]] connected to Workshop, resume and local frog lookups. Single-record edit rechecked one card. An unchanged repeat reused 472. Full scan and review recall checks passed. No game runtime changes.
Dead Tree registered in Workshop Imports. Pieces inspection preserves mesh data and restores playback. Build 294 tests passed. Browser coverage, search, controls and Workshop validation passed. No slot replaced. Preview license unverified.
**Workshop motion review** Â· Updated 27 contracts across 474 cards. Rig & Animations shows native tracks or Hearth part groups. Dead Tree uses Fell â†’ Logs. Bush uses Clear â†’ Sticks. Recheck Studio 1â€“4 when their assignments change. Run verify-motion.ps1 in the Workshop work directory. All 1,857 timed previews passed sampled checks, 2,675 states validated and the Build suite passed. Workshop actions do not add runtime interactions.



**Building controls and settlers** Â· Main game installed and relaunched, hash 3401E562â€¦03003DAA. One footprint, drag previews, interaction at 70% screen height, 2-tile cutaway, live glass, longer zoom and sight. Goblin body shared with Items. Check [[Camera and visibility]], [[Villagers and inventory]] and [[Verification]]. 319 tests and Placement, Sight, Residents and Town replays passed. Workshop 484 assets, 2,733 states. Spell bonus input reserved. Goblin uses native clothes with shared armor. Remaining review for individual armor fits.

**Raised doors and cutaway shadows** Â· Shared main BCD4883C verified and relaunched with compact Maps. Stone steps adapt to terrain under exterior doors. Both player and settlers can use them. Hidden roof, walls and upper floors retain sun and moon shadows. 322 tests plus Entrance, Sight and Town passed. See [[Building anatomy]] and [[Verification]]. Open approaches need room for the run and a dry landing.


**Corpse collision** | Main CB812F09 installed and hash verified. Walk across dead villagers, zombies and hares. Living actors still block. 335 tests passed including live-to-dead crossing. See [[Indoor routes and direct control]].

**Chicken reference sheet** | Desktop/projects/Hearth/Chicken.png rendered from unchanged hen.glb. Registered asset-sheet tool tested. Dimensions use source geometry. No runtime changes.

**Undraft gear** | Main 6E638D8B installed and hash matched. 483 tests passed. Undraft stows readied weapons and armor while keeping prior gear equipped. Tests cover reload, legacy saves, item condition and redrafting. See [[Villager routines]].

**Growing zone extensions** | Main CD951F2E installed and hash matched. 485 tests passed. Untouched soil gets sowing jobs before tended or tilled rows after ripe crops are harvested. Regression expands a live growing zone, verifies new sowing first and then verifies replanting. See [[Villager routines]].

**X deconstruction** | Main 04199287 installed and hash matched. 505 tests passed. Point at a removable placed object in Game and press X to queue villager deconstruction. F8 handles a direct-control X binding conflict. Regression covers overlapping targets, duplicate marks and underground orders. No live replay. See [[Controls]].

**Fitted stair deconstruction and cave view** | Main 2A34F59B installed and hash matched. 509 tests passed. Mining and tunnels replay confirmed X marks the stair, the floor stays open through zoom, and Up restores surface at close zoom. Day and night frames checked. Villager regression dismantles stairs from the landing after reload. See [[Camera and visibility]].

Eel attacks in town_fish compiled. Pawns can now hunt eels from the bank. See [[Animals]].
