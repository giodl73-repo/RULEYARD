# Pulse 40 - Checklist Export

## Goal

Emit stable Pilgrim Loss checklist fields for future UI and save surfaces.

## Work

- Add `--preview-checklist-export` to `--stream playable`.
- Reuse `--priority` to build the same preview checklist as the human-readable
  command.
- Emit stable `export:*` fields for version, priority, preset, preset label,
  goals, first goal, first plan, first playable command, replay command,
  inspection targets, final seed, total gain, and average continuity score.
- Add regression coverage for export version, preset, first command, replay
  command, and inspection targets.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Checklist export is the first UI/save-friendly shape for the Pilgrim Loss
prototype handoff.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --preview-checklist-export --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --preview-checklist-export --priority safety
```

