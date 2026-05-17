# Pulse 39 - Preview Checklist

## Goal

Turn Pilgrim Loss replay preview output into prototype handoff steps.

## Work

- Add `--preview-checklist` to `--stream playable`.
- Reuse `--priority` to recommend the campaign preset and build the replay
  preview.
- Print a checklist header with priority, preset, first goal, first plan, and
  final seed.
- Print six handoff steps: choose priority, use preset, run first playable, save
  replay contract, inspect after the run, and continue from the final seed.
- Add regression coverage for checklist steps and command links.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

The checklist is now the practical bridge from a text-first replay preview to an
interactive prototype session.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --preview-checklist --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --preview-checklist --priority safety
```

