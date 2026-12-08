# Pulse 41 - Launcher Action

## Goal

Distill the Pilgrim Loss checklist export into the first playable launcher
action.

## Work

- Add `--launcher-action` to `--stream playable`.
- Reuse `--priority` and the checklist export path.
- Print compact launcher lines: selected preset, priority, first goal, first
  plan, run command, inspection targets, next seed, total gain, and average
  continuity score.
- Add regression coverage that launcher action uses the same first command and
  inspection targets as the export.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher action is now the smallest text-first surface for starting a Pilgrim
Loss prototype run from campaign intent.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-action --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-action --priority safety
```

