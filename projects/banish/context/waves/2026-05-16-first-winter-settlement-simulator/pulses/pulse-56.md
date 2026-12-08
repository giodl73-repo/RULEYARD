# Pulse 56 - Launcher Card Export

## Goal

Emit stable fields for Pilgrim Loss launcher start and resume cards.

## Work

- Add `--launcher-card-export` to `--stream playable`.
- Reuse the launcher card comparison so the export stays tied to the start card,
  resume card, commands, CTAs, seed change, continuity summary, and inspect
  targets.
- Emit a deterministic export id, export target, comparison id, card ids, card
  titles, CTAs, run commands, seed change, continuity fields, and inspect
  targets.
- Add regression coverage for export version, id, target, ordered stable fields,
  commands, continuity values, and inspect targets.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher card export is now the UI/save-friendly stable-field surface for the
side-by-side start and resume cards.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-export --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-export --priority safety
```

