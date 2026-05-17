# Pulse 33 - Campaign Log

## Goal

Make Pilgrim Loss campaign summaries collect into a compact run history.

## Work

- Add `--campaign-log` to `--stream playable`.
- Add comma-separated `--goals` for deterministic handoff sequences.
- Chain each summary into the next `-next` seed.
- Print entry count, goal sequence, total continuity gain, average continuity
  score, final seed, per-entry handoff rows, best plan, and a log prompt.
- Add regression coverage for multi-entry logs and final seed progression.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Campaign log is the first compact history format for Pilgrim Loss. It keeps the
public output text-first while proving that multiple settlement losses can become
one readable campaign run.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-log --goals memory,safety,reputation
```

