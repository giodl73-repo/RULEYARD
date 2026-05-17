# Pulse 50 - Launcher Closeout

## Goal

Record what a Pilgrim Loss launcher restore receipt completed and what remains
inspectable after resume.

## Work

- Add `--launcher-closeout` to `--stream playable`.
- Reuse launcher receipt state so closeout stays tied to the verified manifest,
  resumed seed, resumed command, continuity summary, and inspect targets.
- Emit a closeout version, deterministic closeout id, closed status, receipt id,
  resumed seed, completed work list, resumed run command, continuity summary,
  and remaining inspect targets.
- Add regression coverage that closeout records completed work and preserves the
  inspectable fields.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher closeout is now the deterministic post-resume summary surface for the
text-first launcher flow.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-closeout --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-closeout --priority safety
```

