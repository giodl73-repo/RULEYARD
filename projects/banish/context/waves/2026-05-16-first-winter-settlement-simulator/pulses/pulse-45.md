# Pulse 45 - Launcher Report

## Goal

Compare a Pilgrim Loss launcher session's original start command with its
resumed command after the current seed advances.

## Work

- Add `--launcher-report` to `--stream playable`.
- Reuse launcher resume state so the report stays tied to the confirmed start,
  current seed, replay contract, and inspection targets.
- Emit compared status, preset, priority, start seed, resume seed, start command,
  resume command, unchanged plan fields, changed seed, continuity summary, and
  inspect targets.
- Add regression coverage that the report detects seed advancement while keeping
  the pack, route, and anchor plan unchanged.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher report is now the deterministic text-first comparison surface between
session start and resume.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-report --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-report --priority safety
```

