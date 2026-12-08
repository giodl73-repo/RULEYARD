# AMAZE Specification Baseline

## Scope

Repo: AMAZE

VTRACE stage: Specification Baseline

Baseline date: 2026-06-01

## Baseline Inventory

| Surface | Paths | Baseline Status | Notes |
|---|---|---|---|
| Mission/CONOPS/requirements | `docs/vtrace/` | current | VTRACE planning chain established through requirements. |
| Room lifecycle | `docs/specs/room-lifecycle.md`, `rooms/` | current | Room promotion and template surfaces are the controlled product path. |
| Harness | `docs/harness.md`, `tools/amaze-harness` | current | Provides check, lint, simulation, optimize, score, inventory, ops, lifecycle, and matrix command surfaces. |
| Safety/build/ops | `docs/build-economics.md`, `components/`, `.roles/` | current | Physical feasibility and safety are controlled design inputs. |
| Shared-engine fixtures | README MUDDLE/COURT references | current | Product-owned fixtures support MUDDLE/COURT/RACKET without transferring rules. |

## Specification Items

| Spec ID | Parent REQ IDs | Type | Baseline | Specification Statement | Verification | Validation | Owner Surface | Risk |
|---|---|---|---|---|---|---|---|---|
| SPEC-AMZ-001 | REQ-AMZ-001 | process | current | Room promotion state and next gate should be visible from room folders and lifecycle docs. | inspection | maintainer review | `rooms/`, lifecycle docs | medium |
| SPEC-AMZ-002 | REQ-AMZ-002, REQ-AMZ-005 | software/process | current | Harness-backed puzzle evidence should support check, lint, score, matrix, simulation, and optimization flows. | command | playtest review | `tools/amaze-harness` | medium |
| SPEC-AMZ-003 | REQ-AMZ-003, REQ-AMZ-004 | safety/ops | target | Build readiness requires BOM, sourcing, durability, reset, accessibility, safety, and operator-control evidence before promotion. | inspection | safety/build review | build docs, room docs | high |
| SPEC-AMZ-004 | REQ-AMZ-006 | evidence | target | Simulation, playtest, prototype, and field-ready evidence labels must be distinct. | inspection | operator review | scoring/room records | medium |
| SPEC-AMZ-005 | REQ-AMZ-007, REQ-AMZ-008 | interface | current | MUDDLE/COURT fixtures expose product-owned state and commands while shared engines own rendering/adaptation. | inspection, command | adapter review | fixture APIs | high |

## Unknowns And Deferred Detail

| Unknown ID | Unknown | Risk | Disposition |
|---|---|---|---|
| SPEC-AMZ-UNK-001 | Exact room lifecycle vocabulary is not frozen in VTRACE IDs. | Future work may use inconsistent promotion terms. | Defer to architecture/interfaces or work package. |
| SPEC-AMZ-UNK-002 | Harness command ladder is broad and needs L0/L1/L2 selection. | Verification could become too expensive or vague. | Defer to verification. |
| SPEC-AMZ-UNK-003 | Shared-engine fixture schemas are not captured as interface rows yet. | Adapter changes may be hard to trace. | Defer to interfaces. |

## Role Review Summary

Role lenses applied from `.roles/`: safety governance, build readiness,
BOM/durability, reset operations, throughput/hinting, simulation evidence,
puzzle craft, spatial flow, and template contract stewardship.

Findings:

| Role | Finding | Disposition |
|---|---|---|
| Build Readiness Auditor | Specification baseline must separate current harness behavior from target build readiness. | Addressed through baseline/status fields. |
| Safety Governance Steward | Safety/ops specs need high-risk classification. | Addressed by SPEC-AMZ-003. |
| Simulation Evidence Analyst | Evidence label separation belongs in specification before verification. | Addressed by SPEC-AMZ-004. |
| Template Contract Steward | Lifecycle vocabulary needs later locking. | Deferred as SPEC-AMZ-UNK-001. |

Fixed-point decision:

No critical or major actionable findings remain for the specification baseline.
Gate is `pass_with_risk` because exact lifecycle vocabulary, command levels, and
interface rows are deferred.
