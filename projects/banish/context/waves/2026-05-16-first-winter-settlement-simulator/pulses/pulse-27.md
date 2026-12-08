# Pulse 27 - Loss Ledger

## Goal

Make the Pilgrim Loss playable slice explain end-of-loop loss and carry-forward
memory.

## Work

- Add a printed loss ledger to `--stream playable`.
- Report `packed`, `anchored`, `salvaged`, `abandoned`, `wasted`, and
  `remembered` categories.
- Tie each ledger row to the selected pack, route, and anchor choices.
- Update the lose-visibly decision text to use playable state values instead of
  only upstream prototype aggregates.
- Add a regression test proving the ledger explains carry-forward memory and
  visible abandonment.
- Update product, spine, vertical-slice, and wave docs.

## Decision

The ledger is the first readable end-of-loop explanation. It turns loss from
summary metrics into a player-facing account of why the next settlement has its
current memory, reputation, salvage, and visible loss.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --pack hearth-kit --route sheltered-valley --anchor memory-stone
```

