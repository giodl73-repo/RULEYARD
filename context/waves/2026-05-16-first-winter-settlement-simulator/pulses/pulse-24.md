# Pulse 24 - Selectable Pack Choices

## Goal

Turn the prepare phase of the Pilgrim Loss playable slice into the first
selectable decision.

## Work

- Add `--pack` to `--stream playable`.
- Support `balanced`, `light-carts`, `hearth-kit`, `memory-chest`, and
  `heavy-wagons`.
- Make each pack choice alter migration strain, anchored structures, carryover,
  reputation, memory, readiness, and the prepare decision text.
- Add a regression test proving pack choices change playable outcomes.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Pack choice is the first player-facing lever because it sits at the start of the
loop and can visibly affect every later phase without requiring UI work yet.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --pack light-carts
cargo run --quiet -- --stream playable --seed slice-smoke --pack heavy-wagons
cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest
```

