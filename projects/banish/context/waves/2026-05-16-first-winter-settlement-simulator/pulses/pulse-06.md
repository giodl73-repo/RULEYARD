# Pulse 06 - Storm Cycle

## Goal

Activate the run-settlement stream from the evolved rubric by modeling repeated
settlements, carryover, abandonment, reputation, and campaign pressure.

## Work

- Add `--stream storm` and `--stream storm-cycle`.
- Compare `baseline`, `fast-charter`, `salvage-law`, `reputation-first`, and
  `pilgrim-engine`.
- Track completion rate, abandonment rate, carryover, reputation, and
  impatience pressure across repeated settlement cycles.
- Keep the model abstract and BANISH-owned; RALLY only supplies seeded runs,
  actor traces, metrics, findings, and comparison reports.

## Early signal

`pilgrim-engine` is the strongest first Storm Cycle policy. In the smoke
comparison it improved all five tracked dimensions: completion rate,
abandonment rate, carryover, reputation, and impatience pressure. `salvage-law`
also looks viable, but it is more about cashing out failed settlements than
building a coherent campaign identity.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream storm --seed storm-smoke --compare-policies --runs 24 --cycles 5
```
