# Pulse 23 - Playable State Model

## Goal

Convert the Pilgrim Loss vertical-slice contract into the first runnable
playable state model.

## Work

- Add `--stream playable` with aliases `vertical-slice` and `slice`.
- Run one complete state loop: prepare, migrate, settle, lose visibly, and carry
  forward.
- Emit decisions, consequences, core state values, metrics, and validation
  findings from the CLI.
- Add a regression test that proves all five phases run and produce visible
  loss plus carry-forward memory.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

The first playable state model should stay deterministic and text-first. It is
not a UI yet; it is the acceptance harness for the first interaction surface.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke
```

