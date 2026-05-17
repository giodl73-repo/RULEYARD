# Pulse 30 - Recommendation Prompt

## Goal

Turn Pilgrim Loss plan recommendations into a playable next-run prompt.

## Work

- Add prompt text to `--recommend-plan` output.
- Add an exact `try_command` for the recommended pack, route, and anchor.
- Include prompts in `--compare-plans` recommendation output.
- Add regression coverage for prompt and command generation.
- Update product, spine, vertical-slice, and wave docs.

## Decision

Recommendations should not stop at analysis. They should invite the next run by
naming the plan, stating the tradeoff, and printing the command the player can
execute.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --recommend-plan --goal memory
cargo run --quiet -- --stream playable --seed slice-smoke --compare-plans --goal safety
```

