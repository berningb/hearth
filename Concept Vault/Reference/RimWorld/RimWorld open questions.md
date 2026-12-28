# RimWorld open questions

<!-- beyond start -->
[[RimWorld beyond the checklist|The second review]] adds 50 answered questions. The original 40 evidence gaps remain open.
<!-- beyond end -->

[[RimWorld field guide]]


## Pawn decisions

- [[RW 01 - Pawn decisions#01.06|01.06 · Measure job failure retries and cooldowns]] — Time real recovery loops with repeated failures and other jobs eligible.

## Movement

- [[RW 07 - Movement#07.09|07.09 · Measure failed path retries and region rebuilds]] — The number of rebuilds and retries in a particular layout needs the affected regions and actual job sequence.

## Daily routines

- [[RW 08 - Daily routines#08.01|08.01 · Record full schedules over multiple days]] — Multi-day activity measurement requires runtime.

## Mood and relationships

- [[RW 12 - Mood and relationships#12.09|12.09 · Compare social networks over several seasons]] — Seasonal trends require full-state trajectories and were not measured.

## Food, drugs and logistics

- [[RW 15 - Food, drugs and logistics#15.01|15.01 · Measure spoilage under fluctuating temperatures]] — Real freezer-outage temperature histories and outcome verification require measurements.
- [[RW 15 - Food, drugs and logistics#15.02|15.02 · Sample actual illness after merging meals]] — Observed illnesses and observed sample frequencies require sampling outside the source-only pass.
- [[RW 15 - Food, drugs and logistics#15.06|15.06 · Measure tolerance, addiction, withdrawal and overdose]] — Actual dose histories and stochastic overdose frequencies remain empirical.

## Power and utilities

- [[RW 19 - Power and utilities#19.06|19.06 · Test cooler exhaust, freezer insulation and heat waves]] — Exact coupled time series requires specific room geometry, heat wave profile and scheduled update phases.

## Research and progression

- [[RW 21 - Research and progression#21.05|21.05 · Measure critical shortages during progression]] — Aggregate shortage duration depends on colonist availability, scheduling and map access.

## Caravans and travel

- [[RW 23 - Caravans and travel#23.04|23.04 · Measure food choice, forage, rest, sickness and starvation]] — Actual food use and sickness frequency depend on route and manifest. Compare complete disease and medical handling separately.

## Trade and factions

- [[RW 24 - Trade and factions#24.01|24.01 · Reconcile live buy and sell prices with rounding and modifiers]] — The numeric code predictions are complete. Comparison with live UI quotes is outside the code-only scope.
- [[RW 24 - Trade and factions#24.05|24.05 · Test stock generation by trader type and faction]] — Exact stock distributions for specific trader kinds and seeds remain unmeasured.

## Storyteller and difficulty

- [[RW 25 - Storyteller and difficulty#25.05|25.05 · Measure recovery after deaths and population losses]] — A measured recovery trajectory still depends on the chosen colonist losses, storyteller, difficulty and follow-up state.
- [[RW 25 - Storyteller and difficulty#25.06|25.06 · Compare eligible incidents with executed events and failed starts]] — Counts of eligibility, worker failure and materialized incidents are empirical and remain unmeasured.

## Anomaly

- [[RW 32 - Anomaly#32.04|32.04 · Run each entity’s reveal, attack, containment and countermeasure]] — Code and definitions cover the 27 codex entries. Actual encounter outcomes for each variant, including escape and countermeasure success, remain unobserved.

## Odyssey

- [[RW 33 - Odyssey#33.06|33.06 · Measure vacuum, oxygen, temperature and suit behavior]] — Temperature and exposure over a chosen leak layout require concrete room state or a complete numerical model.

## Art and scale

- [[RW 35 - Art and scale#35.07|35.07 · Measure shadows, lighting, weather, particles and damage feedback]] — Visual timing or costs would require measured frames and remain unverified.
- [[RW 35 - Art and scale#35.08|35.08 · Check asset loading, atlases, caching and missing graphics]] — Quantify memory, cache residency and restart timings.

## Sound and music

- [[RW 37 - Sound and music#37.02|37.02 · Measure distance, camera zoom, muffling and simultaneous voices]] — Need actual mixing and perceived attenuation measurements.

## Engine and data loading

- [[RW 38 - Engine and data loading#38.05|38.05 · Measure hash scheduling, speed settings and pauses]] — Actual throughput requires runtime frame measurements.
- [[RW 38 - Engine and data loading#38.06|38.06 · Compare seeded runs and sources of divergence]] — Compare repeated multi-system runs and save/load paths if future evidence is available.

## Performance

- [[RW 39 - Performance#39.01|39.01 · Benchmark small, medium and large colonies on same map]] — A small, medium and large colony timing curve needs measured durations on the same hardware.
- [[RW 39 - Performance#39.02|39.02 · Separate rendering time, simulation ticks and interface costs]] — The managed call order gives no GPU duration or time spent inside each callback.
- [[RW 39 - Performance#39.03|39.03 · Profile job scans, path queries and failed searches]] — The cache lifetime is known. Actual hit rate and CPU cost depend on requests.
- [[RW 39 - Performance#39.04|39.04 · Measure region, room, power and inventory cache invalidation]] — Wall-clock costs are outside this code-only pass.
- [[RW 39 - Performance#39.05|39.05 · Track memory allocation, world pawn retention and cleanup]] — Allocation totals and the number of objects surviving a collection are runtime data.
- [[RW 39 - Performance#39.06|39.06 · Stress multi-map play, raids, fire and mass hauling]] — No stress-test throughput follows from the loop count.
- [[RW 39 - Performance#39.07|39.07 · Measure long-save load time and degradation over seasons]] — A seasonal degradation rate requires older saves and measured loading times.

## Persistence

- [[RW 40 - Persistence#40.02|40.02 · Reload mid-haul, mid-bill and mid-construction]] — Serialization alone cannot confirm that each restored job successfully resumes.
- [[RW 40 - Persistence#40.03|40.03 · Reload during raids, caravan encounters, rituals and quest timers]] — Separate lord state, ritual roles and encounter participants must also resolve for each scenario.
- [[RW 40 - Persistence#40.06|40.06 · Test autosaves, backups and version migration on copies]] — A particular failed write or older build migration needs a corresponding file or fault fixture.

## Cross-system failure tests

- [[RW 41 - Cross-system failure tests#41.09|41.09 · Track colony recovery after simultaneous food and labor losses]] — The recovery trajectory depends on the remaining roster, food and next event sequence.

## Long-run evidence

- [[RW 42 - Long-run evidence#42.01|42.01 · Repeat with fixed and varied seeds]] — A fixed generation seed alone cannot guarantee identical asynchronous scheduling or subsequent player decisions.
- [[RW 42 - Long-run evidence#42.02|42.02 · Compare early, established and late colonies]] — Early, middle and late colony outcomes need specified populations and economies.
- [[RW 42 - Long-run evidence#42.03|42.03 · Measure rare outcomes with sample size and uncertainty]] — A confidence interval for observed events requires independent trials and counts.
- [[RW 42 - Long-run evidence#42.04|42.04 · Track distribution of idle time, walking, useful work and failures]] — Code defines categories but supplies no population-wide duration distribution.
- [[RW 42 - Long-run evidence#42.05|42.05 · Follow population, wealth, mood, nutrition and health together]] — Longitudinal correlations require repeated observations or a specified full model.
- [[RW 42 - Long-run evidence#42.06|42.06 · Compare peaceful, hostile, extreme climate and resource-poor starts]] — The classes alone cannot predict survival rates for four colony populations.
- [[RW 42 - Long-run evidence#42.07|42.07 · Record contradictions between code, UI and observed outcomes]] — No new interface observations were collected. A possible explanation is not a confirmed discrepancy.
- [[RW 42 - Long-run evidence#42.08|42.08 · Repeat after version updates and isolate changed definitions]] — Only build 1.7.5041 rev1065 is in this comparison.
