# Pulse 17 - Lowland Bell Prototype

## Goal

Promote Lowland Bell into a flood-warning prototype that tests whether warning
lead time, evacuation capacity, and mobile stockpiles matter more than pretending
the floodplain can be permanently walled off.

## Work

- Add `--stream lowland` and `--stream lowland-bell`.
- Model warning lead, evacuation capacity, mobile stockpiles, goods saved, flood
  loss, recovery memory, and stranded districts.
- Compare `baseline`, `high-walls`, `early-bells`, `raft-muster`, and
  `lowland-bell`.
- Wire Lowland Bell into `--stream loss` so packed loss includes movable goods,
  revealed loss includes warning lead, wasted loss includes flood loss and
  stranding, and remembered loss includes recovery memory.

## Early signal

`lowland-bell` improves all seven tracked dimensions. It eliminates stranded
district runs and saves goods, but flood cleanup remains visible. `high-walls`
regresses because walls reduce warning practice and mobility.

The legible-loss synthesis now scores 96.0. Lowland Bell lowers waste to 8.8 and
raises remembered recovery to 98.5, while packed and revealed scores fall
slightly because the synthesis now asks whether goods and warnings can move
before crisis rather than only whether resources persist after crisis.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream lowland --seed lowland-smoke --compare-policies --runs 24 --years 8
cargo run --quiet -- --stream loss --seed loss-smoke --runs 24
```
