# Pulse 25 - Selectable Route Choices

## Goal

Turn the migrate phase of the Pilgrim Loss playable slice into the second
selectable decision.

## Work

- Add `--route` to `--stream playable`.
- Support `old-road`, `river-road`, `ridge-pass`, `marsh-cut`, and
  `sheltered-valley`.
- Make each route choice alter strain, abandoned structures, anchoring,
  carryover, reputation, memory, visible loss severity, and readiness.
- Add a regression test proving route choices change migration outcomes.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Route choice should come after pack choice because pack defines caravan posture
and route defines what that posture risks. Together they create the first
two-step playable decision chain without needing UI work yet.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --route river-road
cargo run --quiet -- --stream playable --seed slice-smoke --route ridge-pass
cargo run --quiet -- --stream playable --seed slice-smoke --route marsh-cut
cargo run --quiet -- --stream playable --seed slice-smoke --route sheltered-valley
```

