# BANISH

## Private Rust/WASM design desk

Run the original First Winter model with your own seed, compare openings and
profiles, or play/resume the native Pilgrim Loss text prototype in a browser.
Full native results, findings, traces, session state, saves and Debug remain
downloadable. The private workbench uses authenticated Actions artifact delivery
and loopback serving, without public Pages publication.

See [build/download guidance](browser/settlement-workbench/BUILD.md),
[source/rights scope](browser/settlement-workbench/SOURCE-SCOPE.md) and the
[execution wave](context/waves/2026-11-03-private-wasm/WAVE.md). Original gameplay,
CLI, native manifest/lock and readiness gates stay unchanged. This remains
exploratory design/prototype evidence; other lab streams and graphical clients
retain their source/native contracts.


**Settlement / world-building pressure lab for video-game design** — deterministic
streams on [RALLY](https://github.com/giodl73-repo/RALLY) and a Pilgrim Loss play
surface on [MUDDLE](https://github.com/giodl73-repo/MUDDLE). Not a shippable
city-builder and not a commercial-game clone.

> **Hand this repo to someone for 20 minutes?** start at [SHOWCASE.md](SHOWCASE.md)
> (designer door + implementer door).

## SKU (lab product)

Seeded, variant-comparable **world-building pressure models** (First Winter and
sibling streams) plus a product-owned **Pilgrim Loss** MUDDLE slice — so design
bets become metrics, traces, and playable room arcs you can review.

## What this repo does

- Builds deterministic Rust simulators for world-building game loops.
- Uses [RALLY](https://github.com/giodl73-repo/RALLY) for seeded runs,
  actor traces, metrics, validation findings, and variant comparison reports.
- Keeps BANISH-specific settlement policy local to this repo.
- Records design waves and pulses so simulator output can become product
  guidance instead of throwaway test output.

## First simulator

The first simulator is **First Winter**: a small settlement tries to survive five
years of food, fuel, housing, population, and winter pressure.

```powershell
cargo test --quiet
pwsh -NoProfile -File tests\check-launcher-readiness-scope.ps1
cargo run --quiet -- --seed first-winter-smoke
cargo run --quiet -- --seed first-winter-smoke --runs 24 --years 5
cargo run --quiet -- --seed first-winter-smoke --compare-variants --runs 24 --years 5
cargo run --quiet -- --seed first-winter-smoke --compare-profiles --runs 24 --years 5
cargo run --quiet -- --stream household --seed household-smoke --compare-policies --runs 24 --seasons 8
cargo run --quiet -- --stream logistics --seed logistics-smoke --compare-policies --runs 24 --days 30
cargo run --quiet -- --stream storm --seed storm-smoke --compare-policies --runs 24 --cycles 5
cargo run --quiet -- --stream story --seed story-smoke --compare-policies --runs 24 --chapters 8
cargo run --quiet -- --stream prototype --seed prototype-smoke --runs 24
cargo run --quiet -- --stream pilgrim --seed pilgrim-smoke --compare-policies --runs 24 --migrations 6
cargo run --quiet -- --stream market --seed market-smoke --compare-policies --runs 24 --seasons 8
cargo run --quiet -- --stream granary --seed granary-smoke --compare-policies --runs 24 --seasons 8
cargo run --quiet -- --stream lantern --seed lantern-smoke --compare-policies --runs 24 --nights 12
cargo run --quiet -- --stream orchard --seed orchard-smoke --compare-policies --runs 24 --years 10
cargo run --quiet -- --stream blacksoil --seed blacksoil-smoke --compare-policies --runs 24 --years 12
cargo run --quiet -- --stream salt --seed salt-smoke --compare-policies --runs 24 --years 9
cargo run --quiet -- --stream lowland --seed lowland-smoke --compare-policies --runs 24 --years 8
cargo run --quiet -- --stream hearthline --seed hearthline-smoke --compare-policies --runs 24 --winters 7
cargo run --quiet -- --stream rootwater --seed rootwater-smoke --compare-policies --runs 24 --seasons 10
cargo run --quiet -- --stream loss --seed loss-smoke --runs 24
cargo run --quiet -- --stream pilgrim-loss --seed spine-smoke --compare-policies --runs 12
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
```

## MUDDLE surface API

BANISH exposes a product-owned Pilgrim Loss play surface for MUDDLE adapter work:

```rust
let surface = banish::pilgrim_loss_muddle_surface();
let host = banish::pilgrim_loss_muddle_host();
```

The surface provides room ids, exits, resource/status defaults, objectives, and
command hints without moving MUDDLE renderer code into BANISH. The host implements
MUDDLE's `MuddleHost` contract for stateful Pilgrim Loss play, including
checkpoint export/import for launcher choice, manifest readiness, route scouting,
supplies, continuity, visible loss resolution, hearth lighting, and closeout
state.

Run the product-owned MUDDLE launcher with:

```powershell
cargo run --quiet --bin banish-muddle
cargo run --quiet --bin banish-muddle -- --save pilgrim-loss.muddle
cargo run --quiet --bin banish-muddle -- --load pilgrim-loss.muddle --save pilgrim-loss.muddle
cargo run --quiet --bin banish-muddle -- --transcript pilgrim-loss-transcript.txt
cargo run --quiet --bin banish-muddle-window -- --open
cargo run --quiet --bin banish-muddle-window -- --save pilgrim-loss.window.muddle --transcript pilgrim-loss.window.txt --open
cargo run --quiet --bin banish-muddle-window -- --load pilgrim-loss.window.muddle --save pilgrim-loss.window.muddle --transcript pilgrim-loss.window.txt --open
cargo run --quiet --bin banish-muddle-macroquad
cargo run --quiet --bin banish-muddle-macroquad -- --save pilgrim-loss.macroquad.muddle --transcript pilgrim-loss.macroquad.txt
```

The native Macroquad launcher opens the Pilgrim Loss slice directly with a
product-owned title and default save/transcript/import/export paths. The first
complete command arc is: `choose resume`, `inspect manifest`, `pack memory`,
`go trail`, `scout route`, `ration supplies`, `go crossing`, `resolve loss`,
`go camp`, `light hearth`, `closeout`.

Launcher packets are prototype evidence, not release readiness. CLI outputs
that expose ready/save/render/command status carry
`readiness_scope=prototype-evidence-not-release-ready`, and
`tests/check-launcher-readiness-scope.ps1` verifies that boundary.

Variants:

| Variant | Purpose |
|---|---|
| `baseline` | Current starter-settlement pressure model. |
| `storehouse-first` | Tests whether early food buffers dominate survival. |
| `shelter-first` | Tests whether housing capacity is the first bottleneck. |
| `forester-camp` | Tests whether fuel resilience matters more than food. |
| `hard-winter` | Stress case for harsh-weather tuning. |

Analysis starts in [`docs/world-builder-rubric.md`](docs/world-builder-rubric.md)
and [`docs/game-analysis.md`](docs/game-analysis.md). The first 50-game matrix
is in [`docs/corpus-50.md`](docs/corpus-50.md), and the targeted 60-game
calibration is in [`docs/corpus-60.md`](docs/corpus-60.md), with structured data
in [`data/world-builder-corpus.csv`](data/world-builder-corpus.csv). Original
BANISH design seeds are in
[`docs/original-designs.md`](docs/original-designs.md). The evolved category map
is in [`docs/evolved-categories.md`](docs/evolved-categories.md), and active
simulator streams are summarized in [`docs/streams.md`](docs/streams.md). The
stream mixing matrix is in
[`docs/stream-mixing-matrix.md`](docs/stream-mixing-matrix.md). The
simulator uses abstract genre profiles such as `exile-village`,
`society-survival`, `story-colony`, `deep-fortress`, and `storm-cycle`; these
are design-pressure models, not clones of reference games.

The current prototype selector ranks **Pilgrim Engine** as the first design seed
to move toward a prototype because the Storm Cycle stream has the strongest
carryover and abandonment signal. The first Pilgrim Engine prototype now tests
packed, permanent, and abandoned structure decisions across migrations.
The second prototype, **The Last Market Day**, tests distribution cadence,
hidden shortages, rumors, hoarding, and trust. The third prototype, **The Common
Granary**, tests shared storage as political legitimacy. Active prototype notes
are in [`docs/prototypes.md`](docs/prototypes.md). The current cross-prototype
thesis is **legible loss**: crises should teach what was packed, shared,
revealed, wasted, or remembered. **Lantern Census** strengthens the revealed
axis by making invisible households measurable before collapse, while
**Orchard Law** adds remembered-place pressure through laws attached to living
food sources, and **Blacksoil Compact** adds industrial debt where prosperity
must be traded against future food. **Salt Year** adds coastal storm debt, where
disaster fertility must be managed before it ruins fields. **Lowland Bell** adds
flood warning and evacuation pressure where partial recovery matters more than
perfect walls. **Hearthline** adds connected civic warmth where survival depends
on heated paths, not isolated homes. **Rootwater** adds living infrastructure
where water, farms, roads, and housing reshape future terrain together.

The streams should now be mixed into focused game spines rather than combined
all at once. The current recommendation is **Pilgrim Loss** as the first playable
spine: Pilgrim Engine + Storm Cycle + Legible Loss. The runnable spine notes are
in [`docs/pilgrim-loss-spine.md`](docs/pilgrim-loss-spine.md), and the first
vertical-slice contract and playable state model are in
[`docs/vertical-slice.md`](docs/vertical-slice.md).

The next cross-system project map is
[`docs/porto-ceres-map-project.md`](docs/porto-ceres-map-project.md): an Ash Vale
BANISH slice where PORTO supplies place/route constraints, CERES supplies
facility economy evidence, and RLINE `rfacility-core` supplies aligned facility
vocabulary.

[`docs/canon-ash-vale-scenario.md`](docs/canon-ash-vale-scenario.md) adds CANON
identity and continuity ids for that slice so BANISH can iterate the scenario
without renaming the same places, forge, and winter-route decision each time.

[`docs/knowledge-system-gamepack.md`](docs/knowledge-system-gamepack.md) expands
that pattern into ten BANISH game seeds that each use LUCIA, MAXIM, CERES,
PORTO, and CANON with explicit cross-system rubric scores.

## Relationship to other game-design repos

HUNT owns puzzle-hunt production. QUEST owns tabletop RPG workshop structure.
TIGRIS owns board-game design. AMAZE owns escape-room design and simulation.
BANISH is the video-game/world-building stream.

## Review roles

Read [`.roles/ROLE.md`](.roles/ROLE.md) before changing simulation claims,
playable-slice behavior, evidence contracts, external references, or shared
RALLY, MUDDLE, and SCENARIUM boundaries.

The completed consumer-led SCENARIUM pressure test and stop gate are documented in
[`docs/scenarium-adoption.md`](docs/scenarium-adoption.md).

## Games infrastructure

BANISH uses two shared games-design tools:

- **[RALLY](https://github.com/giodl73-repo/RALLY)** — shared simulation and validation substrate. Deterministic seeded runs, actor traces, metrics, validation findings, and variant comparison reports.
- **[MUDDLE](https://github.com/giodl73-repo/MUDDLE)** — shared room-command UX engine. BANISH hosts the Pilgrim Loss vertical slice through MUDDLE's adapter contracts, with CLI, browser-window, and native Macroquad clients.

## Reuse boundary

BANISH is a specialist video-game and world-building product, not a supported
portfolio library. Settlement policy, simulation streams, prototype selection,
Pilgrim Loss state, and the BANISH-side MUDDLE host remain local. Its public
Rust surface currently serves BANISH-owned binaries and clients.

The `muddle-banish-spike` crate is a MUDDLE-owned experimental fixture and does
not depend on BANISH. Knowledge-system gamepacks, validation binaries, examples,
and planned scenario maps are likewise not downstream adoption. Generic seeded
simulation belongs to RALLY and room-command contracts belong to MUDDLE. BANISH
becomes directly reusable only when a separate consumer pins a bounded versioned
surface and owns compatibility proof for it.

## Non-goals

- BANISH is not a clone, rules recreation, asset pack, or walkthrough for any
  existing commercial game.
- BANISH will not move settlement-specific policy into RALLY.
- BANISH will not become a game engine before the design simulator proves which
  systems are worth making interactive.

## Docs

| Doc | Role |
|---|---|
| [SHOWCASE.md](SHOWCASE.md) | Dual-audience handoff |
| [docs/show/designer-brief.md](docs/show/designer-brief.md) | Systems designer path |
| [docs/show/implementer-brief.md](docs/show/implementer-brief.md) | Sim implementer path |
| [PRODUCT_PLAN.md](PRODUCT_PLAN.md) | Thesis and wedge |
| [docs/vertical-slice.md](docs/vertical-slice.md) | Pilgrim Loss vertical slice |

## License

BANISH uses separate licenses for software and content. Source code,
executable scripts, tests, configuration, and ordinary software
documentation are MIT-licensed (copyright Gio Della-Libera). Original
non-software content is licensed CC BY-NC 4.0 (copyright Gio Della-Libera);
commercial use of that content requires separate written permission.
Third-party material remains under its own terms.
See [LICENSE](./LICENSE) for the complete notice.
