# Pulse 61 - Launcher Player Choice Packet

## Goal

Record whether the player selected the start or resume launcher card.

## Work

- Add `--launcher-player-choice --choice <start|resume>` to `--stream playable`.
- Reuse the launcher UI screen summary so choices stay tied to the render-ready
  start/resume slots.
- Emit a deterministic choice id, choice status, screen id, selected slot,
  selected card id, selected seed, selected command, available slots, and next
  launch-command boundary.
- Add regression coverage for start and resume choices.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher player choice packet is now the first deterministic contract for the
player's start/resume decision before confirming a launch command.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-player-choice --priority continuity --choice start
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-player-choice --priority continuity --choice resume
```

