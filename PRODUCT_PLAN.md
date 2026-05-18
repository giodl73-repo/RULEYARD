# BANISH Product Plan

## Thesis

Video-game design needs the same disciplined simulation loop that TIGRIS brought
to board games: small deterministic models, visible design pressure, repeatable
variant comparisons, and documented promotion from simulator finding to product
decision.

BANISH begins with world-building simulators: settlements, resource chains,
population pressure, seasonal risk, and player-authored planning constraints.

## First product wedge: First Winter

First Winter is a compact settlement survival model. A starting town must last
five years while balancing:

- population and labor,
- food production and storage,
- wood/fuel production,
- housing capacity,
- winter severity,
- shortage and collapse risk.

The point is not visual fidelity. The point is to learn which pressure loops
create legible world-building decisions.

## Pressure model

The first simulator should answer:

1. Does early storage dominate all other starts?
2. Does shelter-first planning prevent population fragility?
3. Does fuel resilience matter only in hard winters or in ordinary runs too?
4. Which metrics best expose settlement risk: survival, final population,
   shortage years, or collapse rate?

## Rubric-driven analysis

BANISH analyzes world-building games at the pattern level, then converts those
patterns into simulator hypotheses. The first rubric axes are documented in
`docs/world-builder-rubric.md` and include survival pressure, resource
legibility, logistics friction, environmental hostility, population
individuality, social stability, event story pressure, settlement tempo, failure
texture, and meta-progression fit.

The first implementation uses abstract profiles rather than exact game rules:

- `exile-village`
- `society-survival`
- `story-colony`
- `deep-fortress`
- `storm-cycle`

## Corpus target

The first BANISH corpus milestone was 50 reviewed video games plus original
design seeds. The current calibration expands that to 60 targeted reviews rather
than a broad 100-game sweep. The review matrix is a pressure map: each game gets
source-backed rubric scores, a profile assignment, and one simulator lesson. The
first design set then turns gaps into original concepts such as Hearthline, The
Common Granary, Rootwater, and Lantern Census.

## Evolved streams

The 60-game calibration keeps BANISH in five streams:

1. **First Winter** for material survival and resource legibility.
2. **Logistics Flow** for storage, paths, services, and throughput failure.
3. **Household Stability** for trust, class, family, morale, and legitimacy.
4. **Story Colony** for agent/event story pressure after household state exists.
5. **Storm Cycle** for repeated settlement runs and carryover.

Implementation order: Household Stability first, Logistics Flow second, Storm
Cycle third, Story Colony fourth. All five evolved streams now have an active
simulator.

## Active stream status

| Stream | Status | Current signal |
|---|---|---|
| First Winter | Active | Material survival control model. |
| Household Stability | Active | `common-granary` improves trust, morale, unrest, and productivity together. |
| Logistics Flow | Active | `maintenance-first` exposes hidden maintenance debt as the dominant service-delivery bottleneck. |
| Storm Cycle | Active | `pilgrim-engine` improves completion, abandonment, carryover, reputation, and impatience pressure together. |
| Story Colony | Active | `chronicle-keepers` improves continuity, bonds, stress, harm, and memorable incidents together. |

## Prototype selection

The prototype selector scores original design seeds against the five active
stream signals. The current ranking puts **Pilgrim Engine** first, ahead of
**The Last Market Day**, **The Common Granary**, and **Lantern Census**.

Next prototype target: **Pilgrim Engine**, because it turns BANISH's strongest
new signal into a distinct moving-settlement loop.

## Active prototypes

Pilgrim Engine is now active as the first prototype stream. It tests whether a
moving settlement can preserve identity while deciding what to pack, what to
make permanent, and what to abandon before each migration.

Current policy signal: `balanced-pilgrim` improves identity, cargo, migration
strain, abandonment, and permanence together.

The Last Market Day is now active as the second prototype stream. It tests
whether periodic distribution can prevent hidden shortages from becoming rumors,
hoarding, and trust collapse.

Current policy signal: `market-commons` improves service rate, hidden shortage
rate, rumors, hoarding, and trust together.

The Common Granary is now active as the third prototype stream. It tests whether
shared storage can remain legitimate when hamlets choose how much to contribute,
withdraw, audit, and withhold.

Current policy signal: `common-covenant` maximizes store, trust, contribution,
withdrawal control, and free-riding control, but creates a spoilage tradeoff.
`open-ledger` is the lower-risk alternative when avoiding waste matters more
than maximum reserves.

Lantern Census is now active as the fourth prototype stream. It tests whether
household visibility can be maintained through lantern upkeep, census walks,
service routing, and trust.

Current policy signal: `night-watch` improves visibility, missed services,
lantern uptime, census accuracy, and trust together.

Orchard Law is now active as the fifth prototype stream. It tests whether laws
can become remembered places by tying legitimacy, food, repeal cost, and civic
memory to public orchards.

Current policy signal: `living-law` strongly improves civic memory, legitimacy,
food yield, and maturity, while leaving blight as an explicit ecological cost.

Blacksoil Compact is now active as the sixth prototype stream. It tests whether
industrial prosperity can stay legitimate when mining slowly poisons farmland
unless citizens vote labor into remediation.

Current policy signal: `blacksoil-compact` improves toxicity, farm yield,
remediation labor, trust, food debt, and crisis rate, but sacrifices ore surplus.

Salt Year is now active as the seventh prototype stream. It tests whether storms
can be both fertility and debt when coastal fields become richer but risk salt
ruin if overexposed.

Current policy signal: `salt-year` eliminates salt exposure and ruined fields
while improving fertility, drainage labor, seed reserve, and recovery memory,
but gives up peak storm yield.

Lowland Bell is now active as the eighth prototype stream. It tests whether
floodplain survival is driven by warning lead time, evacuation capacity, mobile
stockpiles, and partial recovery rather than walls.

Current policy signal: `lowland-bell` improves warning lead, evacuation,
stockpile mobility, goods saved, flood loss, recovery memory, and stranded rate.
`high-walls` regresses because it reduces mobility and warning practice.

Hearthline is now active as the ninth prototype stream. It tests whether winter
survival depends on connected heated public rooms between homes, workshops, and
food stores rather than isolated heat sources.

Current policy signal: `hearthline` improves connection rate, heated rooms, fuel
buffer, travel exposure, civic warmth, and cold break rate. `isolated-stoves`
regresses because private heat does not create a traversable civic network.

Rootwater is now active as the tenth prototype stream. It tests whether a living
root city can assign roots to water, farms, roads, and housing without collapsing
future terrain.

Current policy signal: `rootwater` improves water flow, farm yield, route
capacity, housing canopy, terrain health, overgrowth, and drought break rate.
Single-purpose root policies expose the danger: deep wells or terrace roots can
starve other living infrastructure.

## Prototype thesis: Legible Loss

The active prototypes now roll up into one thesis: BANISH should make crisis
loss legible. A good run should teach what was packed, shared, revealed, wasted,
or remembered after pressure hits.

Current synthesis signal: `--stream loss` scores the prototype set strongly
overall. Lantern Census lifts revelation, Orchard Law strengthens memory, and
Blacksoil Compact makes delayed industrial debt legible, Salt Year makes
disaster fertility legible, Lowland Bell makes disaster warning legible, and
Hearthline makes winter movement legible. Rootwater makes living terrain legible.
The next design pressure is not more abundance; it is deciding which prosperity,
warning, connection, or terrain growth should be maintained before it becomes
food debt, field ruin, flood loss, cold exposure, overgrowth, or ecological
memory.

## Stream mixing strategy

The active streams are now a design palette. Future games should select focused
stream clusters instead of inheriting every prototype at once.

Current recommended spines:

| Candidate | Core streams | Purpose |
|---|---|---|
| Pilgrim Loss | Pilgrim Engine, Storm Cycle, Legible Loss | Moving-settlement campaign identity. |
| Civic Scarcity | Common Granary, Last Market Day, Blacksoil Compact | Resource legitimacy and repair politics. |
| Disaster Commons | Lowland Bell, Salt Year, Lantern Census | Warning, visibility, and recovery before collapse. |
| Living Infrastructure | Rootwater, Orchard Law, Hearthline | Place-based systems where infrastructure changes terrain and memory. |

The first playable BANISH convergence pass should start with **Pilgrim Loss**,
then treat the other spines as separate candidate products or expansion tracks.

## First playable spine: Pilgrim Loss

Pilgrim Loss is now runnable as `--stream pilgrim-loss`. It compares the control
case against `migration-only`, `campaign-only`, and the combined `pilgrim-loss`
spine.

Current signal:

| Policy | Movement | Continuity | Legibility | Abandonment pressure | Spine score |
|---|---:|---:|---:|---:|---:|
| `baseline` | 74.3 | 13.7 | 98.4 | 59.4 | 56.7 |
| `migration-only` | 93.3 | 13.7 | 98.4 | 52.4 | 67.2 |
| `campaign-only` | 74.3 | 96.9 | 98.4 | 18.7 | 88.8 |
| `pilgrim-loss` | 93.3 | 96.9 | 98.4 | 11.7 | 94.4 |

Decision: the first playable loop should start with **prepare -> migrate ->
settle -> lose visibly -> carry forward**.

## First vertical slice

The first vertical slice is defined in [`docs/vertical-slice.md`](docs/vertical-slice.md).
It deliberately keeps the playable scope to Pilgrim Engine, Storm Cycle, and
Legible Loss. It now has both a runnable state-model smoke and a visible
MUDDLE/Macroquad vertical slice:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke
cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest
cargo run --quiet -- --stream playable --seed slice-smoke --pack hearth-kit --route sheltered-valley
cargo run --quiet -- --stream playable --seed slice-smoke --pack hearth-kit --route sheltered-valley --anchor memory-stone
cargo run --quiet -- --stream playable --seed slice-smoke --compare-plans
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-plan --goal memory
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-handoff --goal memory
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-summary --goal memory
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-log --goals memory,safety,reputation
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-replay --goals memory,safety,reputation
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-replay --campaign-preset safe-legacy
cargo run --quiet -- --stream playable --seed slice-smoke --compare-campaign-presets
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-campaign-preset --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --preview-campaign-replay --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --preview-checklist --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --preview-checklist-export --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-action --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-confirm --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-session --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-resume --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-report --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-telemetry --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-manifest --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-restore --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-receipt --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-closeout --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-handoff --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-start --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-compare --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-export --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-export-receipt --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-adoption-packet --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui-render-packet --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui-screen --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-player-choice --priority continuity --choice resume
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-command-receipt --priority continuity --choice resume
cargo run --quiet --bin banish-muddle-macroquad
```

Acceptance gates:

| Gate | Target |
|---|---|
| Spine score | `pilgrim-loss` remains above `90.0`. |
| Movement identity | Above `85.0`. |
| Campaign continuity | Above `85.0`. |
| Abandonment pressure | Below `25.0`. |
| Loss legibility | Above `90.0`. |

The current playable state model runs one departure, one migration, one
settlement, one visible loss report, and one carry-forward result. The prepare
phase is now selectable with `balanced`, `light-carts`, `hearth-kit`,
`memory-chest`, and `heavy-wagons`; those choices visibly change strain,
anchoring, carryover, reputation, memory, and readiness.
The migrate phase is now selectable with `old-road`, `river-road`, `ridge-pass`,
`marsh-cut`, and `sheltered-valley`; those choices visibly change route strain,
visible loss severity, anchoring, carryover, reputation, memory, and readiness.
The settle phase is now selectable with `hearth-circle`, `storehouse-yard`,
`memory-stone`, `workshop-row`, and `open-common`; those choices visibly change
permanence, salvage, abandonment, carryover, reputation, memory, loss severity,
and readiness.
The lose-visibly phase now emits an explicit ledger for what was packed,
anchored, salvaged, abandoned, wasted, and remembered, so carry-forward memory
is explainable instead of just numeric.
Complete named plans can now be compared side by side with `--compare-plans`.
The current named plans are `balanced`, `memory-pilgrimage`, `material-salvage`,
`safe-caravan`, and `public-legacy`.
The comparison can also recommend a plan for `memory`, `salvage`, `safety`,
`reputation`, or `readiness`.
Recommendations now include a player-facing prompt and exact command for the
next run.
Campaign handoff can now run the recommended plan and carry memory, carryover,
and reputation into the next settlement seed.
Campaign summary now turns that two-run handoff into a readable arc that names
the first settlement, inheritance, second settlement, and continuity gain.
Campaign log now chains multiple campaign summaries into one compact run history
with per-entry continuity gain, final seed, and best-performing plan.
Campaign replay now emits a versioned text contract with explicit input seed,
policy, goals, output totals, per-entry outcomes, best plan, and replay command.
Campaign presets now provide named arcs (`memory-road`, `safe-legacy`,
`public-chronicle`, and `hard-salvage`) for log and replay commands.
Campaign preset comparison now ranks those arcs by total continuity gain and
average continuity score before choosing one for replay.
Campaign preset recommendation now selects a named arc for a priority:
`continuity`, `score`, `memory`, `salvage`, `safety`, or `reputation`.
Campaign replay preview now shows the recommended preset, replay contract
summary, and first playable command together.
Campaign preview checklist now turns that preview into prototype handoff steps:
priority, preset, first command, replay contract, inspection targets, and next
seed.
Campaign checklist export now emits stable UI/save-friendly fields for the
preview checklist.
Campaign launcher action now distills the export into the first playable command,
inspection targets, and next seed for a future launcher.
Campaign launcher confirmation now echoes the chosen run command, replay
contract command, contract summary, and inspection targets before a run.
Campaign launcher session now records that confirmed action as a started session
with a deterministic session id, current seed, replay contract, and tracked
continuity state.
Campaign launcher resume now turns that session into a ready-to-run resume view
using the recorded current seed and inspection targets.
Campaign launcher report now compares the original start command with the
resumed command after the current seed advances.
Campaign launcher telemetry now emits stable `telemetry:*` fields for the
session, preset, plan, seeds, commands, continuity scores, and inspect targets.
Campaign launcher manifest now groups that telemetry into a text-first save
boundary with a version, manifest id, save status, commands, continuity state,
and inspect targets.
Campaign launcher restore now verifies that manifest boundary with explicit
checks before exposing the resume command.
Campaign launcher receipt now marks the verified manifest as resumed with a
deterministic receipt id, resumed seed, resumed command, and verified checks.
Campaign launcher closeout now records what the receipt completed and what
remains inspectable after the resumed command.
Campaign launcher handoff now bundles the closeout, resumed command, continuity
summary, and remaining inspect targets for a future UI.
Campaign launcher UI summary now turns that handoff packet into a player-facing
ready card with title, subtitle, CTA, resume command, progress, and inspect
targets.
Campaign launcher start card now presents the initial confirmed run as a
player-facing start card before the save/restore path.
Campaign launcher card comparison now shows the start and resume cards side by
side with commands, CTAs, seed change, continuity, and inspect targets.
Campaign launcher card export now emits stable `export:*` fields for both cards
so future UI/save consumers can read ids, titles, CTAs, commands, seed change,
continuity, and inspect targets without parsing comparison prose.
Campaign launcher card export receipt now confirms those stable fields are
present, accepted, and ready for launcher UI adoption.
Campaign launcher adoption packet now bundles that accepted receipt with the
future UI handoff target, exported card ids, required fields, and next render
boundary.
Campaign launcher UI render packet now turns the accepted adoption packet into
render-ready start and resume card slots with ids, titles, CTAs, commands,
layout, and next screen boundary.
Campaign launcher UI screen summary now frames those render-ready slots as a
player-facing launch screen with title, subtitle, progress, primary/secondary
slots, and player-choice boundary.
Campaign launcher player choice packet now records whether the player selected
the start or resume slot, with selected card id, seed, command, available slots,
and launch-command boundary.
Campaign launcher command receipt now confirms the selected start or resume
command is seed-bound, present, and ready for execution.

Good stopping point: the text-first launcher can now present start/resume, record
a player choice, and confirm the selected command is ready to execute. The native
MUDDLE/Macroquad launcher now starts the Pilgrim Loss host directly and carries a
small complete command arc: choose resume, inspect manifest, pack memory, scout
route, ration supplies, resolve visible loss, light the winter hearth, and close
out with continuity recorded.

## Upstream dependencies

- RALLY is required now for seeded simulation, metrics, validation findings, and
  comparison reports.
- ROLES is planned for video-game design review panels once the first simulator
  produces product decisions.
- PROOF/MDPATH are out of scope until the repo has enough docs to justify a doc
  validation gate.

## Non-goals

- Do not copy commercial game systems, names, data, UI, art, maps, or balance
  tables.
- Do not build a general game engine before simulator findings justify it.
- Do not make TRACKER or RALLY own BANISH-specific simulation policy.
