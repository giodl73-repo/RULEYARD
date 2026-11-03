# BANISH Trace

## Scope

Repo: BANISH

VTRACE stage: Trace

Baseline date: 2026-06-01

## Trace Matrix

| Trace ID | Mission / CONOPS | Requirements | Specs | Architecture | Interfaces | Verification | Validation | Status |
|---|---|---|---|---|---|---|---|---|
| TR-BAN-001 | NEED-BAN-001, CON-BAN-001 | REQ-BAN-001, REQ-BAN-002 | SPEC-BAN-001 | ARCH-BAN-001 | IF-BAN-001 | VER-BAN-003 | VAL-BAN-001 | traced |
| TR-BAN-002 | NEED-BAN-002, MSC-BAN-001 | REQ-BAN-003, REQ-BAN-004 | SPEC-BAN-002, SPEC-BAN-003 | ARCH-BAN-002 | IF-BAN-002 | VER-BAN-001, VER-BAN-002 | VAL-BAN-001 | traced |
| TR-BAN-003 | NEED-BAN-003, CON-BAN-002 | REQ-BAN-005 | SPEC-BAN-004 | ARCH-BAN-003 | IF-BAN-003 | VER-BAN-004 | VAL-BAN-002 | traced |
| TR-BAN-004 | CON-BAN-003 | REQ-BAN-006 | SPEC-BAN-005 | ARCH-BAN-004 | IF-BAN-004 | VER-BAN-005 | VAL-BAN-003 | traced_with_work_package_needed |
| TR-BAN-005 | NEED-BAN-004, CON-BAN-004 | REQ-BAN-007, REQ-BAN-008 | SPEC-BAN-006 | ARCH-BAN-005 | IF-BAN-005 | VER-BAN-006 | VAL-BAN-004 | traced_with_work_package_needed |

## Open Trace Gaps

| Gap ID | Gap | Disposition |
|---|---|---|
| GAP-BAN-001 | Stream command ladder and acceptance thresholds need execution evidence. | Create work package for deterministic stream verification. |
| GAP-BAN-002 | Gamepack schema/failure taxonomy is not VTRACE-indexed. | Create work package for gamepack adoption taxonomy. |
| GAP-BAN-003 | Launcher readiness levels need closure criteria. | Closed by `BAN-PF-05` executable readiness scope. |

Deferred specification visibility: SPEC-BAN-UNK-001, SPEC-BAN-UNK-002, and
SPEC-BAN-UNK-003 are intentionally dispositioned through later verification,
interfaces, validation, and work-package rows rather than treated as accepted
implementation specs.

## Role Review Summary

BANISH exposes `.roles/ROLE.md`; local review lenses cover simulation evidence,
shared-kernel boundaries, originality/provenance, playable-slice readiness, and
future-agent handoff. The original trace gaps are closed by `WORK_PACKAGES.md`
for the current fixture-backed simulator/gamepack/playable slice. `BAN-PF-05`
is mitigated by launcher outputs that preserve prototype readiness scope.
