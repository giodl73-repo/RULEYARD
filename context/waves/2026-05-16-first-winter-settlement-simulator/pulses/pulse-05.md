# Pulse 05 - Multiple Streams

## Goal

Evolve BANISH beyond the First Winter control model by activating multiple
simulator streams from the 50-game rubric.

## Work

- Add `--stream household` for Household Stability.
  - Models trust, morale, food security, labor burden, class bias, unrest, and
    household fracture.
  - Compares `baseline`, `equal-rations`, `work-crews`, `winter-festival`,
    `strict-law`, and `common-granary`.
- Add `--stream logistics` for Logistics Flow.
  - Models delivery, demand, storage, paths, carrier capacity, service failures,
    spoilage, bottlenecks, and maintenance debt.
  - Compares `baseline`, `granary-grid`, `road-crews`, `warehouse-first`, and
    `maintenance-first`.
- Add `docs/streams.md` as the stream control board.

## Early signal

- Household Stability: `common-granary` is the first strong policy because it
  improves trust, morale, unrest, and productivity together.
- Logistics Flow: `maintenance-first` is the first strong policy because hidden
  maintenance debt dominates delivery and service failure.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream household --seed household-smoke --compare-policies --runs 24 --seasons 8
cargo run --quiet -- --stream logistics --seed logistics-smoke --compare-policies --runs 24 --days 30
```
