# Pulse 34 - Replay Contract

## Goal

Make Pilgrim Loss campaign logs replayable from stable text inputs and outputs.

## Work

- Add `--campaign-replay` to `--stream playable`.
- Reuse comma-separated `--goals` and the current Pilgrim Loss policy.
- Emit `contract_version`, `input:*`, `output:*`, `entry:*`, and
  `replay_command` lines.
- Keep the contract text-first so future UI and save-file work can consume it
  without depending on presentation output.
- Add regression coverage for version, seed, policy, goals, final seed, output
  gain, and replay command.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

The replay contract is versioned as `pilgrim-loss-replay-v1`. It preserves the
campaign-log values but makes the input/output boundary explicit.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-replay --goals memory,safety,reputation
```

