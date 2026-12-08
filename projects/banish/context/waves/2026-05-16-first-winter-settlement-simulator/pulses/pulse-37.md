# Pulse 37 - Preset Recommendation

## Goal

Recommend a Pilgrim Loss campaign preset for a selected priority.

## Work

- Add `--recommend-campaign-preset` to `--stream playable`.
- Add `--priority` values for `continuity`, `score`, `memory`, `salvage`,
  `safety`, and `reputation`.
- Score every named campaign preset for the requested priority.
- Print the chosen preset, score, goals, total gain, average continuity score,
  reason, prompt, and replay command.
- Add regression coverage for continuity and safety recommendations.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Preset recommendation is now the shortest path from campaign intent to a
replayable named arc.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-campaign-preset --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-campaign-preset --priority safety
```

