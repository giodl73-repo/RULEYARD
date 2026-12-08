# Pulse 48 - Launcher Restore

## Goal

Verify a Pilgrim Loss launcher save manifest before resuming from it.

## Work

- Add `--launcher-restore` to `--stream playable`.
- Reuse launcher manifest state so restore checks stay tied to the save
  boundary, telemetry version, session id, resume seed, resume command,
  continuity summary, and inspect targets.
- Emit a restore checklist version, manifest id, ready state, status summary,
  eight explicit restore checks, resume command, and inspect targets.
- Add regression coverage that restore verifies the manifest id, ready status,
  resume seed, resume command, and inspect target checks.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher restore is now the deterministic pre-resume verification surface for
text-first save manifests.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-restore --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-restore --priority safety
```

