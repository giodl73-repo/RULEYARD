# AMAZE Validation

## Scope

Repo: AMAZE

VTRACE stage: Validation

Baseline date: 2026-06-01

## Validation Scenarios

| Validation ID | Parent Verification | Scenario | Acceptance Standard | Evidence |
|---|---|---|---|---|
| VAL-AMZ-001 | VER-AMZ-001, VER-AMZ-002 | Future agent resumes a room from repo state. | The agent can identify lifecycle state, next gate, and blockers without asking for oral context. | Lifecycle docs, room folder, harness check output. |
| VAL-AMZ-002 | VER-AMZ-003, VER-AMZ-004 | Designer promotes puzzle-flow evidence. | Puzzle graph, simulation, score, and aha-quality evidence support the claim and do not hide search-friction blockers. | Harness lint/score/matrix records. |
| VAL-AMZ-003 | VER-AMZ-005 | Builder evaluates prototype or field-readiness claim. | BOM, sourcing, durability, reset, accessibility, safety, and operator controls are present or promotion is blocked. | Physical readiness packet. |
| VAL-AMZ-004 | VER-AMZ-006 | Shared-engine adapter consumes AMAZE fixture. | MUDDLE/COURT/RACKET receive product-owned state/snapshot evidence without owning puzzle rules. | Fixture proof and boundary review. |

## Claim Rules

- Simulation validates design behavior, not field readiness.
- Prototype/build claims require physical readiness evidence.
- Fixture proof validates adapter boundary only.
- Missing safety, reset, accessibility, or operator evidence blocks promotion.

## Role Review Summary

Role lenses applied from `.roles/`: safety governance, build readiness,
simulation evidence, puzzle craft, reset operations, and adapter boundaries.

No critical or major actionable findings remain. Room-specific work packages
will carry any promotion or fixture implementation tasks.
