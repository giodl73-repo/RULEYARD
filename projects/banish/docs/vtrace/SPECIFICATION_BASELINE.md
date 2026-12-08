# BANISH Specification Baseline

## Scope

Repo: BANISH

VTRACE stage: Specification Baseline

Baseline date: 2026-06-01

## Baseline Inventory

| Surface | Paths | Baseline Status | Notes |
|---|---|---|---|
| Mission/CONOPS/requirements | `docs/vtrace/` | current | VTRACE planning chain established through requirements. |
| Simulator streams | `src/`, `README.md`, `PRODUCT_PLAN.md`, `docs/streams.md` | current | Stream and policy simulations provide seeded design signals. |
| Prototype/playable | `docs/prototypes.md`, `docs/pilgrim-loss-spine.md`, `docs/vertical-slice.md` | current | Pilgrim Loss and launcher flows are active prototype evidence. |
| Gamepacks | `data/`, `docs/*gamepack.md`, `validate-gamepack` | current | Structured adoption packets have validation surfaces. |
| Shared-client fixture | MUDDLE host/surface binaries | current | Product-owned MUDDLE fixture supports shared clients. |

## Specification Items

| Spec ID | Parent REQ IDs | Type | Baseline | Specification Statement | Verification | Validation | Owner Surface | Risk |
|---|---|---|---|---|---|---|---|---|
| SPEC-BAN-001 | REQ-BAN-001, REQ-BAN-002 | evidence | current | Simulation outputs should include stream, seed, policy, run count, and scoped result before promotion. | command, inspection | simulator review | CLI/reports | high |
| SPEC-BAN-002 | REQ-BAN-003 | process | current | Active stream, prototype status, and policy signal should be discoverable from repo docs. | inspection | maintainer review | docs | medium |
| SPEC-BAN-003 | REQ-BAN-004 | software | current | Baseline validation should include repo tests, selected stream smokes, playable command, and gamepack validation. | command | n/a | Cargo binaries | medium |
| SPEC-BAN-004 | REQ-BAN-005 | evidence | target | Playable and launcher outputs should remain prototype-scoped until validation gates close. | inspection | player-experience review | playable/launcher docs | medium |
| SPEC-BAN-005 | REQ-BAN-006 | data | current | Gamepack adoption requires validation pass and clear source/corpus status. | command, inspection | adoption review | `data/`, docs | high |
| SPEC-BAN-006 | REQ-BAN-007, REQ-BAN-008 | interface | current | MUDDLE fixture evidence is product-owned and must not claim clone or renderer ownership. | command, review | adapter review | MUDDLE binaries/API | high |

## Unknowns And Deferred Detail

| Unknown ID | Unknown | Risk | Disposition |
|---|---|---|---|
| SPEC-BAN-UNK-001 | Minimal validation command set across many streams is not selected. | Verification can become too broad. | Defer to verification. |
| SPEC-BAN-UNK-002 | Gamepack schema/failure taxonomy is not VTRACE-indexed. | Adoption blockers may be hard to trace. | Defer to interfaces/spec refinement. |
| SPEC-BAN-UNK-003 | Launcher readiness levels are not frozen. | Prototype evidence may be overstated. | Defer to validation. |

## Role Review Summary

BANISH exposes `.roles/ROLE.md`. Specification review uses the local
world-builder simulation, RALLY evidence, prototype/playable slice, gamepack
validation, MUDDLE boundary, originality/provenance, skeptical game-director,
and future-agent lenses.

Findings:

| Lens | Finding | Disposition |
|---|---|---|
| RALLY Evidence | Seed/run/policy fields need to be specification-level, not only CONOPS text. | Addressed by SPEC-BAN-001. |
| Prototype Slice | Prototype scope needs a target evidence spec. | Addressed by SPEC-BAN-004. |
| Gamepack Validation | Source/corpus status belongs in gamepack adoption spec. | Addressed by SPEC-BAN-005. |
| MUDDLE Boundary | Clone and renderer ownership claims must be forbidden. | Addressed by SPEC-BAN-006. |

Fixed-point decision:

No critical or major actionable findings remain for the specification baseline.
Gate is `pass_with_risk` because exact command ladder, gamepack schema rows, and
launcher readiness levels are deferred.
