# Pulse 11 - Common Granary Prototype

## Goal

Promote the third-ranked original design seed into a concrete shared-storage
and legitimacy prototype stream.

## Work

- Add `--stream granary` and `--stream common-granary`.
- Model shared store levels, hamlet trust, contribution rate, withdrawal
  pressure, free-riding, and spoilage.
- Compare `baseline`, `local-bins`, `open-ledger`, `labor-tithe`, and
  `common-covenant`.

## Early signal

`common-covenant` is the strongest overall policy because it maximizes shared
store, trust, contribution, withdrawal control, and free-riding control. Its
weakness is spoilage: too much successful reserve can become waste. `open-ledger`
is the low-waste alternative and may be better for a playable prototype if the
design needs scarcity to stay sharp.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream granary --seed granary-smoke --compare-policies --runs 24 --seasons 8
```
