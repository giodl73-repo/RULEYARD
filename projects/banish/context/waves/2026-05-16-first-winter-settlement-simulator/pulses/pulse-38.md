# Pulse 38 - Replay Preview

## Goal

Show the recommended Pilgrim Loss replay arc and first playable command together.

## Work

- Add `--preview-campaign-replay` to `--stream playable`.
- Reuse `--priority` to recommend the best campaign preset.
- Build the matching replay contract for the recommended preset.
- Print the recommendation, contract version/input/output summary, and first
  playable command.
- Add regression coverage linking the recommendation, replay contract preset,
  first goal, first plan, and first command.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Replay preview is now the shortest text-first bridge from campaign intent to a
specific playable command.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --preview-campaign-replay --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --preview-campaign-replay --priority safety
```

