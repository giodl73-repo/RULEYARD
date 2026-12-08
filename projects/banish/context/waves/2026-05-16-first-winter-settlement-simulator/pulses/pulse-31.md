# Pulse 31 - Campaign Handoff

## Goal

Make Pilgrim Loss recommendations repeatable across two settlement runs.

## Work

- Add `--campaign-handoff` to `--stream playable`.
- Reuse `--goal` to select the recommended complete plan.
- Run the recommended plan once, calculate inherited memory, carryover, and
  reputation, then run the same plan against the next settlement seed.
- Print first-run values, inherited values, next-run base values, next-run
  inherited values, continuity score, prompt, and command.
- Add regression coverage proving inherited values improve the next settlement.
- Update README, product plan, spine docs, vertical-slice docs, and wave docs.

## Decision

Campaign handoff is the first proof that the playable loop is not just a single
settlement smoke. Loss and memory can now become inputs to the next run.

## Validation

```powershell
cargo fmt
$env:CARGO_INCREMENTAL='0'
cargo test --quiet
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-handoff --goal memory
cargo run --quiet -- --stream playable --seed slice-smoke --campaign-handoff --goal safety
```

