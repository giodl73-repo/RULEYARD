# Pulse 26 - Selectable Anchor Choices

## Goal

Turn the settle phase of the Pilgrim Loss playable slice into the third
selectable decision.

## Work

- Add `--anchor` to `--stream playable`.
- Support `hearth-circle`, `storehouse-yard`, `memory-stone`, `workshop-row`,
  and `open-common`.
- Make each anchor choice alter permanence, salvage, abandonment, carryover,
  reputation, memory, visible loss severity, and readiness.
- Add a regression test proving anchor choices change settlement outcomes.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Anchor choice should come after pack and route choice because it is the first
moment where the moving settlement becomes a place again. It decides what turns
permanent, what can be salvaged, and what becomes memory.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --anchor storehouse-yard
cargo run --quiet -- --stream playable --seed slice-smoke --anchor memory-stone
cargo run --quiet -- --stream playable --seed slice-smoke --anchor workshop-row
cargo run --quiet -- --stream playable --seed slice-smoke --anchor open-common
```

