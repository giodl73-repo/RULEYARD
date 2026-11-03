# BANISH Requirements

## Scope

Repo: BANISH

VTRACE stage: Requirements

Baseline date: 2026-06-01

## Requirement Matrix

| Requirement ID | Requirement | Source | Rationale | Priority | Owner Surface | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-BAN-001 | BANISH shall tie simulation claims to stream, seed, policy, run count, and result fields. | NEED-BAN-001 / CON-BAN-001 | World-building signals must be reproducible. | must | simulator CLI, docs | command, inspection | proposed |
| REQ-BAN-002 | BANISH shall distinguish exploratory outputs from promoted product signals when evidence is incomplete. | CON-BAN-001 | Missing run context must not become a claim. | must | docs, reports | inspection | proposed |
| REQ-BAN-003 | BANISH shall keep active streams and prototypes discoverable from repo docs. | MSC-BAN-001 / CON-BAN-002 | Future agents need current policy/prototype state. | must | README, product plan, stream docs | inspection | proposed |
| REQ-BAN-004 | BANISH shall provide repo-local deterministic validation for tests, selected stream smokes, playable slice commands, and gamepack validation. | NEED-BAN-002 / CON-BAN-003 | Adoption needs repeatable command evidence. | must | Cargo binaries | command | proposed |
| REQ-BAN-005 | BANISH shall keep playable and launcher outputs prototype-scoped until validation gates close. | NEED-BAN-003 / CON-BAN-002 | Launcher artifacts are not production readiness by default. | must | playable/launcher docs | inspection, command | proposed |
| REQ-BAN-006 | BANISH shall block gamepack adoption when validation fails or packet source/corpus status is unclear. | CON-BAN-003 | Structured packets need explicit acceptance criteria. | must | `data/`, gamepack docs | command, inspection | proposed |
| REQ-BAN-007 | BANISH shall expose MUDDLE host/surface evidence without moving renderer/client behavior into BANISH. | NEED-BAN-004 / CON-BAN-004 | Shared-client boundaries protect product ownership. | must | MUDDLE binaries/API | command, review | proposed |
| REQ-BAN-008 | BANISH shall not claim to recreate a named commercial game. | Mission constraints | Product thesis is pressure-pattern modeling. | must | docs, simulator labels | review | proposed |

## Deferred Definitions

| Deferred ID | Item | Disposition |
|---|---|---|
| DEF-BAN-001 | Minimal stream-smoke command set for L0/L1/L2. | Defer to verification. |
| DEF-BAN-002 | Gamepack acceptance schema and failure taxonomy. | Defer to specification/interface stages. |
| DEF-BAN-003 | Playable launcher readiness levels. | Defer to validation. |

## Role Review Summary

BANISH exposes `.roles/ROLE.md`. Requirements review uses the local
world-builder simulation, RALLY evidence, prototype/playable slice, gamepack
validation, MUDDLE boundary, originality/provenance, skeptical game-director,
and future-agent lenses.

Findings:

| Lens | Finding | Disposition |
|---|---|---|
| RALLY Evidence | Requirements must force seed/run/policy traceability. | Addressed by REQ-BAN-001. |
| Prototype Slice | Launcher evidence needs scoped claim language. | Addressed by REQ-BAN-005. |
| Gamepack Validation | Adoption blocker must be explicit. | Addressed by REQ-BAN-006. |
| MUDDLE Boundary | Renderer/client ownership must stay outside BANISH. | Addressed by REQ-BAN-007. |

Fixed-point decision:

No critical or major actionable findings remain for the requirements stage.
Exact specs, interface schemas, verification command levels, and work packages
are deferred to later VTRACE stages.
