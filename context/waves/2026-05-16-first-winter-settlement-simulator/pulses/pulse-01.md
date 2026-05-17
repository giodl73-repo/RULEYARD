# Pulse 01 - First Winter Scaffold

## Goal

Create BANISH as the first video-game/world-building simulator repo in the
Games Design series.

## Work

- Scaffold repo docs, wave records, and local skills.
- Add a Rust CLI simulator for settlement survival pressure.
- Use RALLY for deterministic runs, actor traces, metrics, validation findings,
  and variant comparison reports.
- Register BANISH in TRACKER dependency intake and RALLY usage tracking.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --seed first-winter-smoke
cargo run --quiet -- --seed first-winter-smoke --compare-variants --runs 24 --years 5
```
