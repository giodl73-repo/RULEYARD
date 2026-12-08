# Pulse 09 - Pilgrim Engine Prototype

## Goal

Promote the top-ranked original design seed into the first concrete BANISH
prototype stream.

## Work

- Add `--stream pilgrim` and `--stream pilgrim-engine`.
- Model migration-scale decisions around packed structures, permanent anchors,
  abandoned structures, settlement identity, cargo, and migration strain.
- Compare `baseline`, `pack-light`, `anchor-shrines`, `salvage-caravan`, and
  `balanced-pilgrim`.
- Add `docs/prototypes.md` as the active prototype board.

## Early signal

`balanced-pilgrim` improves all five tracked dimensions: identity, cargo,
strain, abandonment, and permanence. The other policies are useful design
warnings: packing light protects mobility but weakens identity, anchoring
shrines builds place-memory but raises strain, and salvage alone does not create
a coherent moving settlement.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream pilgrim --seed pilgrim-smoke --compare-policies --runs 24 --migrations 6
```
