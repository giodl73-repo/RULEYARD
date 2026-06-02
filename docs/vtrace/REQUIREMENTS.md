# AMAZE Requirements

## Scope

Repo: AMAZE

VTRACE stage: Requirements

Baseline date: 2026-06-01

## Requirement Matrix

| Requirement ID | Requirement | Source | Rationale | Priority | Owner Surface | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-AMZ-001 | AMAZE shall keep each promoted room tied to a room lifecycle state and next promotion gate. | NEED-AMZ-004 / CON-AMZ-001 | Future agents need an unambiguous resume point. | must | `rooms/`, lifecycle docs | inspection | proposed |
| REQ-AMZ-002 | AMAZE shall require puzzle beats to be represented as puzzle graph, phase, simulation, or scoring evidence before promotion. | NEED-AMZ-001 / CON-AMZ-001 | Aha quality must be testable rather than asserted. | must | room docs, harness | inspection, command | proposed |
| REQ-AMZ-003 | AMAZE shall block build/playtest promotion when safety, accessibility, egress, reset, or operator-control evidence is missing. | NEED-AMZ-002 / CON-AMZ-002 | Built rooms create real-world safety and operations risk. | must | room template, safety/build docs | inspection | proposed |
| REQ-AMZ-004 | AMAZE shall track BOM, sourcing, durability, reliability, replacement, and reset burden for prototype/build candidates. | NEED-AMZ-002 / CON-AMZ-002 | Physical build feasibility is part of design readiness. | must | `components/`, build economics, room docs | inspection | proposed |
| REQ-AMZ-005 | AMAZE shall provide repo-local harness commands for room check, lint, score, matrix, simulation, and optimization evidence. | MSC-AMZ-002 / CON-AMZ-003 | Design claims need repeatable command evidence. | must | `tools/amaze-harness` | command | proposed |
| REQ-AMZ-006 | AMAZE shall label simulation evidence separately from playtest, prototype, and field-ready evidence. | CON-AMZ-003 | Simulation cannot silently become field readiness. | must | room docs, scoring records | inspection | proposed |
| REQ-AMZ-007 | AMAZE shall expose MUDDLE and COURT fixtures only as product-owned room surfaces, hosts, snapshots, or validation packets. | NEED-AMZ-003 / CON-AMZ-004 | Shared engines must not own escape-room rules. | must | MUDDLE/COURT fixture APIs | inspection, command | proposed |
| REQ-AMZ-008 | AMAZE shall reject adapter changes that require MUDDLE, COURT, or RACKET to carry puzzle semantics. | CON-AMZ-004 | Adapter boundaries protect product ownership. | must | shared-engine interfaces | review | proposed |

## Deferred Definitions

| Deferred ID | Item | Disposition |
|---|---|---|
| DEF-AMZ-001 | Exact room lifecycle status vocabulary. | Defer to specification baseline. |
| DEF-AMZ-002 | Harness L0/L1/L2 command ladder. | Defer to verification. |
| DEF-AMZ-003 | Fixture interface schema rows for MUDDLE and COURT. | Defer to interfaces. |

## Role Review Summary

Role lenses applied from `.roles/`: safety governance, build readiness,
BOM/durability, reset operations, throughput/hinting, simulation evidence,
puzzle craft, spatial flow, and template contract stewardship.

Findings:

| Role | Finding | Disposition |
|---|---|---|
| Safety Governance Steward | Safety blockers need explicit must-level requirements. | Addressed by REQ-AMZ-003. |
| BOM/Durability Auditor | Build economics cannot be optional for prototype candidates. | Addressed by REQ-AMZ-004. |
| Simulation Evidence Analyst | Simulation labels must prevent false field-readiness claims. | Addressed by REQ-AMZ-006. |
| Adapter Boundary | Shared-engine fixture ownership must be testable. | Addressed by REQ-AMZ-007 and REQ-AMZ-008. |

Fixed-point decision:

No critical or major actionable findings remain for the requirements stage.
Exact specs, interface schemas, verification command levels, and work packages
are deferred to later VTRACE stages.
