# Pulse 35 - Campaign Presets

## Goal

Let Pilgrim Loss campaign logs and replay contracts use named arcs.

## Work

- Add campaign presets: `memory-road`, `safe-legacy`, `public-chronicle`, and
  `hard-salvage`.
- Add `--campaign-preset <name>` with `--campaign-log` and `--campaign-replay`.
- Keep explicit `--goals` supported and preferred when both goals and preset are
  provided.
- Include preset name, label, and goals in log output.
- Include `input:preset` and a preset-based replay command in replay output.
- Add regression coverage for preset-driven log and replay goals.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Named campaign arcs are now the user-facing way to replay common Pilgrim Loss
sequences without remembering comma-separated goals.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-replay --campaign-preset safe-legacy
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-log --campaign-preset public-chronicle
```

