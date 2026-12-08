# Pulse 62 - Launcher Command Receipt

## Goal

Confirm the selected start or resume launcher command is ready to execute.

## Work

- Add `--launcher-command-receipt --choice <start|resume>` to `--stream
  playable`.
- Reuse the launcher player choice packet so command receipts stay tied to the
  selected screen slot, card id, seed, and command.
- Emit a deterministic command receipt id, readiness flag, command kind, choice
  id, selected slot, selected card, selected seed, selected command, readiness
  checks, and execute boundary.
- Add regression coverage for start and resume command receipts.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher command receipt is the current good stopping point for BANISH: the
text-first launcher can present start/resume, record a player choice, and confirm
the selected command is ready to execute.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-command-receipt --priority continuity --choice start
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-command-receipt --priority continuity --choice resume
```

