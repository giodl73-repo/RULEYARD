# Pulse 36 - Preset Comparison

## Goal

Rank Pilgrim Loss campaign presets before choosing an arc for replay.

## Work

- Add `--compare-campaign-presets` to `--stream playable`.
- Simulate every named campaign preset from the same seed and policy.
- Rank presets by total continuity gain, then average continuity score.
- Print the best preset and one `preset_rank` row per named arc.
- Add regression coverage for ranking order and configured preset coverage.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Preset comparison is now the player-facing way to choose between reusable
campaign arcs before committing to a replay contract.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --compare-campaign-presets
```

