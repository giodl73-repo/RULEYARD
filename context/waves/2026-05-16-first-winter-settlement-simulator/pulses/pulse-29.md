# Pulse 29 - Plan Recommendations

## Goal

Make the Pilgrim Loss playable strategy layer recommend a complete plan for a
player goal.

## Work

- Add `--recommend-plan` to `--stream playable`.
- Add `--goal` support for `memory`, `salvage`, `safety`, `reputation`, and
  `readiness`.
- Score all named complete plans and print the best plan, score, metrics, and
  reason.
- Include the recommendation line in `--compare-plans` output.
- Add regression coverage proving recommendations match the intended goals.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Recommendations are the first bridge from simulator output to a playable prompt:
the system can now tell the player which strategy to try next and why.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-plan --goal memory
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-plan --goal salvage
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-plan --goal safety
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-plan --goal reputation
cargo run --quiet -- --stream playable --seed slice-smoke --compare-plans --goal safety
```

