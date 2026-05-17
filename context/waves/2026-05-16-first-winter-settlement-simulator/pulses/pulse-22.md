# Pulse 22 - First Vertical Slice

## Goal

Convert the Pilgrim Loss spine into a concrete first playable-slice contract.

## Work

- Add `docs/vertical-slice.md`.
- Define the product promise, core loop, required systems, non-goals, and
  acceptance gates.
- Keep the first playable scope limited to Pilgrim Engine, Storm Cycle, and
  Legible Loss.
- Link the contract from README, product plan, Pilgrim Loss spine docs, stream
  mixing matrix, and wave docs.

## Decision

The first playable loop is:

**prepare -> migrate -> settle -> lose visibly -> carry forward**

The next implementation step should be a smallest playable state model with one
departure, one migration, one settlement, one loss report, and one carry-forward
result.

## Validation

```powershell
git --no-pager diff --check
```
