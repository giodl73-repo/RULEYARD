# Pulse 60 - Launcher UI Screen Summary

## Goal

Frame the render-ready launcher card slots as a player-facing launch screen.

## Work

- Add `--launcher-ui-screen` to `--stream playable`.
- Reuse the launcher UI render packet so the screen summary stays tied to the
  accepted adoption packet and start/resume card slots.
- Emit a deterministic screen id, render status, render id, title, subtitle,
  primary and secondary slots, continuity progress, start/resume screen slots,
  and next player-choice boundary.
- Add regression coverage for screen version, id, render status, title,
  subtitle, slots, CTAs, and render slot count.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher UI screen summary is now the first player-facing text contract for the
start/resume launcher screen before recording a player choice.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui-screen --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui-screen --priority safety
```

