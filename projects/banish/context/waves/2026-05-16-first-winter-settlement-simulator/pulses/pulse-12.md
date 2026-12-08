# Pulse 12 - Legible Loss Thesis

## Goal

Promote the current prototype learnings into a cross-prototype design thesis.

## Work

- Add `--stream loss` and `--stream legible-loss`.
- Synthesize the active prototypes into five thesis metrics:
  - packed,
  - shared,
  - revealed,
  - wasted,
  - remembered.
- Roll the metrics into a legibility score.

## Early signal

The smoke run scores strongly overall:

| Metric | Value |
|---|---:|
| Packed | 103.0 |
| Shared | 99.4 |
| Revealed | 84.8 |
| Wasted | 6.8 |
| Remembered | 77.0 |
| Legibility score | 91.5 |

The design implication is clear: BANISH should make loss readable. The strongest
areas are packed continuity and shared legitimacy. The next weakest areas are
revealed shortages and remembered consequences, so future prototype work should
make observability and memory more explicit.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream loss --seed loss-smoke --runs 24
```
