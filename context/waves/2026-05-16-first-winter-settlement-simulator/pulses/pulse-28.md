# Pulse 28 - Plan Comparison

## Goal

Make complete Pilgrim Loss playable strategies comparable side by side.

## Work

- Add `--compare-plans` to `--stream playable`.
- Add named complete plans: `balanced`, `memory-pilgrimage`,
  `material-salvage`, `safe-caravan`, and `public-legacy`.
- Compare baseline and candidate plans across readiness, memory, carryover,
  visible loss severity, and abandoned structures.
- Add `--baseline-plan` and `--candidate-plan` selectors.
- Add regression coverage proving plan comparison scores complete choices.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Plan comparison is the first strategy layer. It lets pack, route, and anchor
choices be evaluated together instead of as isolated smoke runs.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --compare-plans
cargo run --quiet -- --stream playable --seed slice-smoke --compare-plans --baseline-plan safe-caravan --candidate-plan material-salvage
```

