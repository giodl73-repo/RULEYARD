# AMAZE Architecture

## Scope

Repo: AMAZE

VTRACE stage: Architecture

Baseline date: 2026-06-01

## Architecture Elements

| Architecture ID | Parent Specs | Element | Responsibility | Boundary | Verification Target |
|---|---|---|---|---|---|
| ARCH-AMZ-001 | SPEC-AMZ-001 | Room lifecycle package | Holds room status, promotion gates, template surfaces, and next action. | Room folders own room truth. | Inspect lifecycle docs and room folders. |
| ARCH-AMZ-002 | SPEC-AMZ-002 | Harness command layer | Checks, lints, scores, simulates, optimizes, and reports room evidence. | Harness observes/designs; it does not replace room docs. | Run selected harness commands. |
| ARCH-AMZ-003 | SPEC-AMZ-003, SPEC-AMZ-004 | Physical readiness evidence layer | Tracks safety, build, BOM, reset, accessibility, and evidence labels. | Field readiness requires explicit playtest/ops evidence. | Inspect build economics, components, room status. |
| ARCH-AMZ-004 | SPEC-AMZ-005 | Shared-engine fixture boundary | Exposes product-owned MUDDLE/COURT room fixtures. | MUDDLE/COURT/RACKET own adapters/renderers, not puzzle rules. | Inspect fixture APIs and adapter docs. |

## Data And Control Flow

```text
room seed -> room lifecycle docs -> harness simulation/check/score
  -> safety/build/reset evidence -> promotion decision
  -> optional MUDDLE/COURT fixture -> shared-engine adapter proof
```

## Architecture Risks

| Risk ID | Risk | Mitigation |
|---|---|---|
| RISK-AMZ-001 | Simulation output is mistaken for field readiness. | Evidence labels and promotion gates remain separate. |
| RISK-AMZ-002 | Shared engines start owning puzzle semantics. | Fixture boundary requires AMAZE-owned state/commands. |
| RISK-AMZ-003 | Physical safety is treated as review-only prose. | Safety/build evidence is an architecture element. |

## Role Review Summary

No critical or major actionable findings remain. Exact package IDs, interface
schemas, and verification commands are deferred to later stages.
