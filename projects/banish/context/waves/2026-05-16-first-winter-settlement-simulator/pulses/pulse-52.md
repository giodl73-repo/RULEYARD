# Pulse 52 - Launcher UI Summary

## Goal

Turn a Pilgrim Loss launcher handoff packet into a player-facing ready card.

## Work

- Add `--launcher-ui` to `--stream playable`.
- Reuse launcher handoff state so the UI summary stays tied to closeout,
  resumed command, continuity progress, and remaining inspect targets.
- Emit a UI version, deterministic card id, ready state, target, title,
  subtitle, preset, priority, plan, CTA, resume command, progress summary, and
  inspect targets.
- Add regression coverage that the UI card preserves handoff readiness, target,
  resumed command, and inspect fields.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher UI summary is now the text-first ready-card surface for the future UI.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-ui --priority safety
```

