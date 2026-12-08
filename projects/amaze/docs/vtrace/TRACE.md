# AMAZE Trace

## Scope

Repo: AMAZE

VTRACE stage: Trace

Baseline date: 2026-06-01

## Trace Matrix

| Trace ID | Mission / CONOPS | Requirements | Specs | Architecture | Interfaces | Verification | Validation | Status |
|---|---|---|---|---|---|---|---|---|
| TR-AMZ-001 | NEED-AMZ-004, CON-AMZ-001 | REQ-AMZ-001 | SPEC-AMZ-001 | ARCH-AMZ-001 | IF-AMZ-001 | VER-AMZ-001 | VAL-AMZ-001 | traced |
| TR-AMZ-002 | NEED-AMZ-001, CON-AMZ-001, CON-AMZ-003 | REQ-AMZ-002, REQ-AMZ-005, REQ-AMZ-006 | SPEC-AMZ-002, SPEC-AMZ-004 | ARCH-AMZ-002 | IF-AMZ-002 | VER-AMZ-002, VER-AMZ-003, VER-AMZ-004 | VAL-AMZ-002 | traced |
| TR-AMZ-003 | NEED-AMZ-002, CON-AMZ-002 | REQ-AMZ-003, REQ-AMZ-004 | SPEC-AMZ-003 | ARCH-AMZ-003 | IF-AMZ-003 | VER-AMZ-005 | VAL-AMZ-003 | traced_with_work_package_needed |
| TR-AMZ-004 | NEED-AMZ-003, CON-AMZ-004 | REQ-AMZ-007, REQ-AMZ-008 | SPEC-AMZ-005 | ARCH-AMZ-004 | IF-AMZ-004, IF-AMZ-005 | VER-AMZ-006 | VAL-AMZ-004 | traced_with_work_package_needed |

## Open Trace Gaps

| Gap ID | Gap | Disposition |
|---|---|---|
| GAP-AMZ-001 | Room-specific promotion thresholds are not locked. | Create work package for lifecycle/readiness threshold refinement. |
| GAP-AMZ-002 | Shared-engine fixture schemas need package-level proof. | Create work package for MUDDLE/COURT fixture schema evidence. |

Deferred specification visibility: SPEC-AMZ-UNK-001, SPEC-AMZ-UNK-002, and
SPEC-AMZ-UNK-003 are intentionally dispositioned through later architecture,
interface, verification, and work-package rows rather than treated as accepted
implementation specs.

## Role Review Summary

Role lenses applied from `.roles/`. No critical or major actionable trace gaps
remain outside the listed work-package candidates.
