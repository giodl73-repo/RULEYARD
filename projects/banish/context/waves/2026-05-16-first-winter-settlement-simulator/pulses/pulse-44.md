# Pulse 44 - Launcher Resume

## Goal

Resume a Pilgrim Loss launcher session from its recorded current seed and
tracked inspection fields.

## Work

- Add `--launcher-resume` to `--stream playable`.
- Reuse launcher session state so resume output stays tied to the confirmed
  action, replay contract, current seed, and inspection targets.
- Emit a ready resume status, resume seed, resume command, source command,
  replay contract, continuity summary, and inspect targets.
- Add regression coverage that resume uses the session current seed and stable
  tracking fields.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher resume is now the deterministic text-first bridge from a started
session to the next playable command.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-resume --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-resume --priority safety
```

