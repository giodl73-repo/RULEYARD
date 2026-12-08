# Pilgrim Loss Spine

Pilgrim Loss is the first focused playable BANISH spine. It combines only three
core streams:

- **Pilgrim Engine:** what the settlement packs, anchors, salvages, or abandons.
- **Storm Cycle:** what survives across repeated settlement attempts.
- **Legible Loss:** whether loss becomes packed, shared, revealed, wasted, or
  remembered.

## Command

```powershell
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

## Spine policies

| Policy | Pilgrim Engine | Storm Cycle | Purpose |
|---|---|---|---|
| `baseline` | `baseline` | `baseline` | Control: neither migration nor campaign continuity is tuned. |
| `migration-only` | `balanced-pilgrim` | `baseline` | Tests whether better packing is enough without campaign carryover. |
| `campaign-only` | `baseline` | `pilgrim-engine` | Tests whether campaign continuity works without better migration identity. |
| `pilgrim-loss` | `balanced-pilgrim` | `pilgrim-engine` | Focused playable spine: movement identity plus campaign continuity plus legible loss. |

## Current signal

| Policy | Movement identity | Campaign continuity | Loss legibility | Abandonment pressure | Spine score |
|---|---:|---:|---:|---:|---:|
| `baseline` | 74.3 | 13.7 | 98.4 | 59.4 | 56.7 |
| `migration-only` | 93.3 | 13.7 | 98.4 | 52.4 | 67.2 |
| `campaign-only` | 74.3 | 96.9 | 98.4 | 18.7 | 88.8 |
| `pilgrim-loss` | 93.3 | 96.9 | 98.4 | 11.7 | 94.4 |

## Interpretation

The spine needs both halves:

- `migration-only` proves that better packing improves identity but does not
  create campaign continuity.
- `campaign-only` proves that repeated-settlement carryover is powerful, but it
  lacks the player-facing migration identity.
- `pilgrim-loss` combines both, reducing abandonment pressure while preserving
  the legible-loss thesis.

The first playable BANISH loop should therefore start with **prepare -> migrate
-> settle -> lose visibly -> carry forward**. Other streams should stay outside
the first vertical slice unless they directly support one of those verbs.

The vertical-slice contract and first playable state model are in
[`vertical-slice.md`](vertical-slice.md). The playable stream runs one departure,
one migration, one settlement, one visible loss report, and one carry-forward
result.

The first selectable decision is `--pack`, which currently supports `balanced`,
`light-carts`, `hearth-kit`, `memory-chest`, and `heavy-wagons`.
The second selectable decision is `--route`, which currently supports
`old-road`, `river-road`, `ridge-pass`, `marsh-cut`, and `sheltered-valley`.
The third selectable decision is `--anchor`, which currently supports
`hearth-circle`, `storehouse-yard`, `memory-stone`, `workshop-row`, and
`open-common`.
The lose-visibly phase now emits a ledger for `packed`, `anchored`, `salvaged`,
`abandoned`, `wasted`, and `remembered` outcomes so carry-forward memory is
explainable.
Use `--compare-plans` to compare named complete strategies. Current plans are
`balanced`, `memory-pilgrimage`, `material-salvage`, `safe-caravan`, and
`public-legacy`.
Use `--recommend-plan --goal <goal>` to pick a strategy for `memory`, `salvage`,
`safety`, `reputation`, or `readiness`.
Recommendations now include a playable prompt plus an exact `try_command` for
the next run.
Use `--campaign-handoff --goal <goal>` to run the recommended plan and carry its
memory, carryover, and reputation into the next settlement seed.
Use `--campaign-summary --goal <goal>` to print that two-settlement handoff as a
readable campaign arc with inherited totals and continuity gain.
Use `--campaign-log --goals memory,safety,reputation` to chain multiple
summaries into a compact run history with a final seed and best plan.
Use `--campaign-replay --goals memory,safety,reputation` to emit a stable replay
contract with inputs, outputs, entry rows, best plan, and exact replay command.
Use `--campaign-preset <name>` with log or replay commands to pick a named arc:
`memory-road`, `safe-legacy`, `public-chronicle`, or `hard-salvage`.
Use `--compare-campaign-presets` to rank those named arcs before replaying one.
Use `--recommend-campaign-preset --priority <priority>` to pick an arc for
`continuity`, `score`, `memory`, `salvage`, `safety`, or `reputation`.
Use `--preview-campaign-replay --priority <priority>` to print the recommended
preset, replay contract summary, and first playable command together.
Use `--preview-checklist --priority <priority>` to turn that preview into
prototype handoff steps.
Use `--preview-checklist-export --priority <priority>` to emit stable checklist
fields for future UI/save work.
Use `--launcher-action --priority <priority>` to print the first playable command
and follow-up inspection targets for a future launcher.
Use `--launcher-confirm --priority <priority>` to echo the selected run command
and replay contract before starting.
Use `--launcher-session --priority <priority>` to record the confirmed action as
a started playable session.
Use `--launcher-resume --priority <priority>` to emit the resume command for the
recorded current seed and tracked inspection fields.
Use `--launcher-report --priority <priority>` to compare the original start
command with the resumed command after the seed advances.
Use `--launcher-telemetry --priority <priority>` to emit stable `telemetry:*`
fields for future UI/save consumers.
Use `--launcher-manifest --priority <priority>` to group launcher telemetry into
a text-first save boundary.
Use `--launcher-restore --priority <priority>` to verify the manifest before
resuming from it.
Use `--launcher-receipt --priority <priority>` to mark a verified manifest as
resumed.
Use `--launcher-closeout --priority <priority>` to record what the receipt
completed and what remains inspectable.
Use `--launcher-handoff --priority <priority>` to bundle closeout, resumed
command, and inspect targets for a future UI.
Use `--launcher-ui --priority <priority>` to turn the handoff packet into a
player-facing ready card.
Use `--launcher-start --priority <priority>` to present the initial confirmed run
as a player-facing start card.
Use `--launcher-card-compare --priority <priority>` to show start and resume
cards side by side.
Use `--launcher-card-export --priority <priority>` to emit stable fields for the
start and resume cards.
Use `--launcher-card-export-receipt --priority <priority>` to confirm those
fields are ready for launcher UI adoption.
Use `--launcher-adoption-packet --priority <priority>` to bundle the accepted
receipt with the first launcher UI handoff target.
Use `--launcher-ui-render-packet --priority <priority>` to turn that adoption
packet into render-ready start and resume card slots.
Use `--launcher-ui-screen --priority <priority>` to frame the render packet as a
player-facing launch screen.
Use `--launcher-player-choice --priority <priority> --choice <start|resume>` to
record which launcher card the player selected.
Use `--launcher-command-receipt --priority <priority> --choice <start|resume>`
to confirm the selected launcher command is ready to execute.

All launcher packets that expose ready/save/render/command state are
prototype-scoped evidence. They must carry
`readiness_scope=prototype-evidence-not-release-ready`; run
`pwsh -NoProfile -File tests\check-launcher-readiness-scope.ps1` before changing
launcher readiness language.
