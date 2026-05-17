# Pulse 21 - Pilgrim Loss Spine

## Goal

Convert the stream mixing recommendation into the first runnable playable-spine
convergence stream.

## Work

- Add `--stream pilgrim-loss` and `--stream spine`.
- Compare `baseline`, `migration-only`, `campaign-only`, and `pilgrim-loss`.
- Combine Pilgrim Engine, Storm Cycle, and Legible Loss into spine metrics:
  movement identity, campaign continuity, loss legibility, abandonment pressure,
  and spine score.
- Document the first playable loop as prepare, migrate, settle, lose visibly,
  carry forward.

## Early signal

`pilgrim-loss` scores 94.4 against the baseline score of 56.7. The partial mixes
are informative: `migration-only` raises movement identity but leaves campaign
continuity weak, while `campaign-only` fixes continuity but lacks the
player-facing migration identity. The combined spine is strongest because it
reduces abandonment pressure while preserving legible loss.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream pilgrim-loss --seed spine-smoke --compare-policies --runs 12
cargo run --quiet -- --stream pilgrim-loss --seed spine-smoke --runs 12
```
