# Pulse 59 - Launcher UI Render Packet

## Goal

Turn the accepted launcher adoption packet into render-ready start and resume
card slots.

## Work

- Add `--launcher-ui-render-packet` to `--stream playable`.
- Reuse the launcher adoption packet so render readiness stays tied to the
  accepted card export receipt.
- Emit a deterministic render packet id, readiness flag, target, layout,
  adoption id, handoff target, start and resume card slots, and next screen
  boundary.
- Add regression coverage for render version, id, readiness, target, layout,
  handoff target, slot count, card ids, CTAs, and commands.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher UI render packet is now the render-ready boundary for start and resume
launcher cards before a player-facing screen summary.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui-render-packet --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui-render-packet --priority safety
```

