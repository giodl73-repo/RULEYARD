# Pulse 54 - Launcher Card Comparison

## Goal

Show Pilgrim Loss launcher start and resume cards side by side.

## Work

- Add `--launcher-card-compare` to `--stream playable`.
- Reuse launcher start card and UI summary state so comparison stays tied to the
  confirmed start command, resumed command, seed change, continuity progress,
  and inspect targets.
- Emit a comparison version, deterministic comparison id, UI target, start card
  id, resume card id, titles, CTAs, start command, resume command, seed change,
  continuity summary, and inspect targets.
- Add regression coverage that comparison preserves both cards, both CTAs, both
  commands, seed change, and inspect fields.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher card comparison is now the text-first side-by-side UI review surface
for the start and resume cards.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-compare --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-compare --priority safety
```

