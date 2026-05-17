# Pulse 16 - Salt Year Prototype

## Goal

Promote Salt Year into a storm-fertility prototype that tests whether the same
coastal disaster can create both resource and debt.

## Work

- Add `--stream salt` and `--stream salt-year`.
- Model storm yield, salt exposure, field fertility, drainage labor, seed
  reserve, recovery memory, and ruined fields.
- Compare `baseline`, `storm-harvest`, `dike-wall`, `marsh-rotation`, and
  `salt-year`.
- Wire Salt Year into `--stream loss` so shared loss includes seed reserve,
  wasted loss includes salt exposure and ruined fields, and remembered loss
  includes recovery memory.

## Early signal

`salt-year` improves six of seven tracked dimensions: salt exposure, field
fertility, drainage labor, seed reserve, recovery memory, and ruined field rate.
It does not maximize storm yield. That is the useful BANISH tradeoff: storm
abundance is only playable when the settlement pays for recovery before fields
become debt.

The legible-loss synthesis now scores 95.8, with waste falling to 11.3 because
salt exposure and ruined fields become recoverable decisions instead of hidden
environmental collapse.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream salt --seed salt-smoke --compare-policies --runs 24 --years 9
cargo run --quiet -- --stream loss --seed loss-smoke --runs 24
```
