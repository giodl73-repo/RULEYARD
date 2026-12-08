# Pulse 57 - Launcher Card Export Receipt

## Goal

Confirm that Pilgrim Loss launcher card export fields are present and ready for
launcher UI adoption.

## Work

- Add `--launcher-card-export-receipt` to `--stream playable`.
- Reuse the launcher card export so the receipt stays tied to the exact exported
  card ids, comparison id, and stable fields.
- Emit a deterministic receipt id, acceptance flag, adoption target, export id,
  export target, comparison id, field count, required field list, and UI adoption
  boundary.
- Add regression coverage for receipt version, id, acceptance, adoption target,
  export version, field count, required fields, and inspect targets.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher card export receipt is now the adoption gate between stable card fields
and the future launcher UI handoff.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-export-receipt --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-card-export-receipt --priority safety
```

