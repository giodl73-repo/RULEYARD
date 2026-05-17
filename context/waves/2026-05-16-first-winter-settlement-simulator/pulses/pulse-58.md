# Pulse 58 - Launcher Adoption Packet

## Goal

Bundle the accepted launcher card export receipt with the first launcher UI
handoff target.

## Work

- Add `--launcher-adoption-packet` to `--stream playable`.
- Reuse the card export receipt so the packet stays tied to accepted stable
  fields.
- Emit a deterministic adoption packet id, readiness flag, adoption target,
  handoff target, receipt id, export id, comparison id, UI card ids, required
  fields, and next render boundary.
- Add regression coverage for packet version, id, readiness, adoption target,
  handoff target, card ids, and field counts.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Launcher adoption packet is now the bridge from accepted stable card exports to
the future render-ready launcher UI surface.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-adoption-packet --priority continuity
cargo run --quiet -- --stream playable --seed slice-smoke --launcher-adoption-packet --priority safety
```

