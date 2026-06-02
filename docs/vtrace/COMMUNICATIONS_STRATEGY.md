# AMAZE Communications Strategy

## Purpose

This artifact maps accepted AMAZE VTRACE intent to user-facing docs surfaces.
The docs package explains room lifecycle, harness evidence, physical-readiness
limits, and shared-engine fixture boundaries without replacing the controlled
VTRACE baseline.

## Surface Plan

| Surface ID | Source IDs | Audience | User Question | Generated Docs | Cadence | Owner | Status |
|---|---|---|---|---|---|---|---|
| COMMS-AMZ-README-001 | NEED-AMZ-004 / MSC-AMZ-001 / WP-AMZ-001 | future maintainer / room designer | Where do I start, and what room state is current? | `docs/README.md` docs map plus README routing | every docs wave | AMAZE maintainer | planned |
| COMMS-AMZ-CONCEPTS-001 | NEED-AMZ-001 / REQ-AMZ-002 / SPEC-AMZ-002 | puzzle designer / playtest facilitator | What counts as fair puzzle evidence instead of asserted fun? | `docs/concepts/room-evidence.md` | when puzzle lifecycle or scoring changes | AMAZE puzzle steward | planned |
| COMMS-AMZ-HOWTO-001 | REQ-AMZ-005 / IF-AMZ-002 / WP-AMZ-003 | verification runner / future agent | How do I run the standard room harness commands? | `docs/how-to/run-room-harness.md` | when harness command shape changes | AMAZE harness owner | planned |
| COMMS-AMZ-SAFETY-001 | NEED-AMZ-002 / REQ-AMZ-003 / SPEC-AMZ-003 / WP-AMZ-001 | builder / venue steward / operator | What proof blocks or allows prototype and field promotion? | `docs/concepts/physical-readiness.md` | when safety, reset, or lifecycle gates change | AMAZE safety steward | planned |
| COMMS-AMZ-FIXTURE-001 | NEED-AMZ-003 / REQ-AMZ-007 / IF-AMZ-004 / IF-AMZ-005 / WP-AMZ-002 | MUDDLE, COURT, and RACKET adapter maintainers | What fixture behavior is product-owned by AMAZE? | `docs/examples/shared-engine-fixtures.md` | when fixture APIs or evidence changes | AMAZE fixture owner | planned |
| COMMS-AMZ-TRACE-001 | TR-AMZ-001 / TR-AMZ-002 / WP-AMZ-001 / WP-AMZ-002 / WP-AMZ-003 | reviewer / portfolio maintainer | How did the closed work packages change the user story? | `docs/traces/vtrace-room-evidence-walkthrough.md` | when work packages close | AMAZE VTRACE owner | planned |
| COMMS-AMZ-CORPUS-001 | REV-AMZ-003 / WP-AMZ-001 / WP-AMZ-002 / WP-AMZ-003 | docs owner / future agent | Who owns each docs surface and when does it update? | `docs/CORPUS.md` | every docs wave | AMAZE docs owner | planned |

## Review Checklist

| Item | Required | Decision | Evidence / Rationale |
|---|---|---|---|
| Docs claims trace to controlled source IDs. | yes | accepted | Every planned surface cites mission, requirement, interface, trace, review, or work-package IDs. |
| Concepts/tutorials/examples do not overclaim unvalidated behavior. | yes | accepted | Safety and fixture rows keep simulation, adapter, and field-readiness limits explicit. |
| Public interfaces have expected usage or expected output docs. | if applicable | accepted | Harness and shared-engine rows map to command/API surfaces. |
| `docs/CORPUS.md` names ownership and update obligations. | if multiple surfaces exist | planned | COMMS-AMZ-CORPUS-001 records the corpus surface. |
