# Pulse 10 - Last Market Day Prototype

## Goal

Promote the second-ranked original design seed into a concrete logistics/social
prototype stream.

## Work

- Add `--stream market` and `--stream last-market-day`.
- Model seasonal market distribution, actual demand, hidden shortages, rumors,
  hoarding, and trust.
- Compare `baseline`, `weekly-stalls`, `public-ledger`, `ration-tokens`, and
  `market-commons`.
- Tighten service-rate measurement to actual seasonal demand so the metric
  cannot exceed 100%.

## Early signal

`market-commons` improves all five tracked dimensions: service rate, hidden
shortage rate, rumors, hoarding, and trust. `weekly-stalls` and `ration-tokens`
solve parts of distribution, but neither rebuilds legitimacy enough alone.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream market --seed market-smoke --compare-policies --runs 24 --seasons 8
```
