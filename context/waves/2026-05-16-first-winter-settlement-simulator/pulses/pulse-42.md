# Pulse 42 - Launcher Confirmation

## Goal

Echo the selected Pilgrim Loss launcher action and replay contract before a run.

## Work

- Add `--launcher-confirm` to `--stream playable`.
- Reuse `--priority` and the launcher action path.
- Print selected preset, priority, confirmation state, run command, replay
  command, contract summary, and inspection targets.
- Add regression coverage that confirmation echoes the action command, replay
  command, preset, and next seed.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher confirmation is now the final pre-run text surface before a future
launcher starts the selected playable command.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-confirm --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-confirm --priority safety
```

