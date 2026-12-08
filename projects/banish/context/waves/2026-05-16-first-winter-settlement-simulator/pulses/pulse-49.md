# Pulse 49 - Launcher Receipt

## Goal

Mark a verified Pilgrim Loss launcher restore manifest as resumed.

## Work

- Add `--launcher-receipt` to `--stream playable`.
- Reuse launcher restore checklist state so receipts stay tied to the verified
  manifest, resume seed, resume command, checks, and inspect targets.
- Emit a receipt version, deterministic receipt id, resumed flag, manifest id,
  ready state, save status, resumed seed, resumed command, status summary, check
  count, verification state, and inspect targets.
- Add regression coverage that the receipt marks the manifest resumed and keeps
  the verified resume command and manifest id.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher receipt is now the deterministic post-restore confirmation surface for
the text-first launcher flow.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-receipt --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-receipt --priority safety
```

