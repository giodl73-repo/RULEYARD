# Pulse 08 - Prototype Selector

## Goal

Turn the five active simulator streams into a prototype-selection layer that
ranks BANISH original design seeds by current simulator signal.

## Work

- Add `--stream prototype` and `--stream prototypes`.
- Score the 10 original design seeds against First Winter, Household Stability,
  Logistics Flow, Storm Cycle, and Story Colony.
- Use current best signal policies as stream evidence:
  `storehouse-first`, `common-granary`, `maintenance-first`, `pilgrim-engine`,
  and `chronicle-keepers`.
- Keep selection transparent by printing rank, score, strongest stream, and
  signal policy for each design.

## Early signal

The current selector ranks **Pilgrim Engine** first, followed by **The Last
Market Day**, **The Common Granary**, and **Lantern Census**. This makes Pilgrim
Engine the best first prototype candidate because it is supported by the
strongest clean stream signal and gives BANISH a distinct moving-settlement
identity.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream prototype --seed prototype-smoke --runs 24
```
