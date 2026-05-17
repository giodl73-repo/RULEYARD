# Pulse 43 - Launcher Session

## Goal

Record the confirmed Pilgrim Loss launcher action as the start of a playable
session.

## Work

- Add `--launcher-session` to `--stream playable`.
- Reuse launcher confirmation so session state stays tied to the selected run
  command and replay contract.
- Emit a deterministic session id, started state, selected preset, priority,
  first goal, first plan, started command, replay contract, current seed, and
  tracked continuity fields.
- Add regression coverage that the session records the confirmed start, current
  seed, and replay preset.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher session summary is now the first text-first save/resume boundary for
the future playable launcher.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-session --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-session --priority safety
```

