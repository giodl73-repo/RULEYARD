# Pulse 32 - Campaign Summary

## Goal

Make Pilgrim Loss campaign handoff readable as a two-settlement arc.

## Work

- Add `--campaign-summary` to `--stream playable`.
- Reuse `--goal` to pick the recommended plan before summarizing.
- Print the handoff details, inherited total, next-run base total, next-run
  inherited total, realized continuity gain, readable arc lines, and a summary
  prompt.
- Add regression coverage for first-settlement, inheritance, second-settlement,
  and campaign-meaning arc lines.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Campaign summary is now the preferred output when checking whether a loss run can
be understood as campaign continuity, not just as a set of numeric deltas.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-summary --goal memory
```

