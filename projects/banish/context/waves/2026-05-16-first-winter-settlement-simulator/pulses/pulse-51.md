# Pulse 51 - Launcher Handoff

## Goal

Bundle Pilgrim Loss launcher closeout, resumed command, and remaining inspect
targets for a future UI.

## Work

- Add `--launcher-handoff` to `--stream playable`.
- Reuse launcher closeout state so the packet stays tied to the receipt,
  completed work, resumed command, continuity summary, and inspect targets.
- Emit a handoff version, deterministic packet id, UI target, ready state,
  closeout id, closeout status, receipt id, resumed seed, resumed command,
  completed work list, continuity summary, and inspect targets.
- Add regression coverage that the packet bundles closeout state for the future
  UI target while preserving resumed command and inspect fields.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher handoff is now the text-first packet boundary between the CLI launcher
spine and a future UI ready card.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-handoff --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-handoff --priority safety
```

