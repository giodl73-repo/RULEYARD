# Pulse 46 - Launcher Telemetry

## Goal

Emit stable Pilgrim Loss launcher telemetry fields for future UI/save consumers.

## Work

- Add `--launcher-telemetry` to `--stream playable`.
- Reuse launcher report state so telemetry stays tied to the confirmed session,
  resume command, replay contract, current seed, continuity summary, and inspect
  targets.
- Emit versioned `telemetry:*` keys for session id, statuses, preset, priority,
  first goal, plan, seeds, seed advancement, commands, continuity totals, and
  inspect targets.
- Add regression coverage that telemetry exports the stable session, plan, seed,
  score, and tracking fields.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher telemetry is now the stable text-first field contract for future
UI/save integration.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-telemetry --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-telemetry --priority safety
```

