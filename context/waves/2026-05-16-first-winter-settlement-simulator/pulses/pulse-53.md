# Pulse 53 - Launcher Start Card

## Goal

Present the initial confirmed Pilgrim Loss launcher run as a player-facing start
card before the save/restore path.

## Work

- Add `--launcher-start` to `--stream playable`.
- Reuse launcher confirmation state so the start card stays tied to the selected
  run command, replay contract, next save seed, continuity progress, and inspect
  targets.
- Emit a start-card version, deterministic card id, confirmed state, UI target,
  title, subtitle, preset, priority, plan, CTA, start run, replay command,
  progress summary, and inspect targets.
- Add regression coverage that the start card preserves the confirmed run,
  replay preset, next seed, and inspect fields.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher start card is now the text-first player-facing card for the initial
confirmed run.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-start --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-start --priority safety
```

