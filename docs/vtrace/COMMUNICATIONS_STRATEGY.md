# BANISH Communications Strategy

## Purpose

This artifact maps accepted BANISH VTRACE intent to user-facing docs surfaces.
The docs package explains deterministic simulation, prototype/readiness labels,
gamepack validation, and MUDDLE boundaries without turning exploratory outputs
into product claims.

## Surface Plan

| Surface ID | Source IDs | Audience | User Question | Generated Docs | Cadence | Owner | Status |
|---|---|---|---|---|---|---|---|
| COMMS-BAN-README-001 | NEED-BAN-002 / MSC-BAN-001 / REQ-BAN-003 | maintainer / future agent | Where are active streams, prototypes, and validation paths? | `docs/README.md` docs map plus README routing | every docs wave | BANISH maintainer | planned |
| COMMS-BAN-CONCEPTS-001 | NEED-BAN-001 / REQ-BAN-001 / REQ-BAN-002 / WP-BAN-001 | simulator analyst / product reviewer | How should seeded simulation evidence be interpreted? | `docs/concepts/seeded-simulation-evidence.md` | when stream evidence semantics change | BANISH simulation owner | planned |
| COMMS-BAN-HOWTO-001 | REQ-BAN-004 / IF-BAN-001 / WP-BAN-001 | verification runner / future agent | How do I run and read deterministic stream smokes? | `docs/how-to/run-stream-smokes.md` | when stream command shape changes | BANISH CLI owner | planned |
| COMMS-BAN-GAMEPACK-001 | CON-BAN-003 / REQ-BAN-006 / WP-BAN-002 | gamepack maintainer | How do I validate a gamepack and decide adoption status? | `docs/how-to/validate-gamepacks.md` | when gamepack schema or taxonomy changes | BANISH gamepack owner | planned |
| COMMS-BAN-PROTOTYPE-001 | NEED-BAN-003 / REQ-BAN-005 / WP-BAN-003 | prototype designer / player-experience reviewer | What can the playable and launcher evidence claim? | `docs/concepts/playable-readiness-labels.md` | when prototype readiness labels change | BANISH prototype owner | planned |
| COMMS-BAN-MUDDLE-001 | NEED-BAN-004 / REQ-BAN-007 / WP-BAN-004 | MUDDLE adapter maintainer | What BANISH state is exposed without moving renderer behavior into BANISH? | `docs/examples/muddle-fixture-boundary.md` | when MUDDLE fixture behavior changes | BANISH fixture owner | planned |
| COMMS-BAN-CORPUS-001 | REV-BAN-003 / WP-BAN-001 / WP-BAN-002 / WP-BAN-003 / WP-BAN-004 | docs owner / future agent | Who owns docs updates after each stream, gamepack, prototype, or fixture change? | `docs/CORPUS.md` | every docs wave | BANISH docs owner | planned |

## Review Checklist

| Item | Required | Decision | Evidence / Rationale |
|---|---|---|---|
| Docs claims trace to controlled source IDs. | yes | accepted | Every row cites mission, CONOPS, requirement, interface, work-package, or review IDs. |
| Concepts/tutorials/examples do not overclaim unvalidated behavior. | yes | accepted | Simulation, prototype, gamepack, and MUDDLE rows preserve claim limits. |
| Public interfaces have expected usage or expected output docs. | if applicable | accepted | Stream, gamepack, playable, and MUDDLE surfaces are mapped to how-to or example docs. |
| `docs/CORPUS.md` names ownership and update obligations. | if multiple surfaces exist | planned | COMMS-BAN-CORPUS-001 records the corpus surface. |
