# Pulse 47 - Launcher Manifest

## Goal

Group Pilgrim Loss launcher telemetry into a text-first save boundary.

## Work

- Add `--launcher-manifest` to `--stream playable`.
- Reuse launcher telemetry so the manifest stays tied to the stable session,
  preset, plan, seed, command, continuity, and inspect fields.
- Emit a manifest version, manifest id, save status, telemetry version, session
  id, statuses, preset, priority, plan, seeds, commands, continuity summary,
  inspect targets, and save-ready boundary marker.
- Add regression coverage that the manifest groups telemetry fields under a
  deterministic save id and ready status.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher manifest is now the text-first save boundary for the future playable
launcher.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-manifest --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-manifest --priority safety
```

