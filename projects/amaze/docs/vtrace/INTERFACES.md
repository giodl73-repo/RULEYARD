# AMAZE Interfaces

## Scope

Repo: AMAZE

VTRACE stage: Interfaces

Baseline date: 2026-06-01

## Interface Matrix

| Interface ID | Parent Architecture | Interface | Producer | Consumer | Contract | Evidence |
|---|---|---|---|---|---|---|
| IF-AMZ-001 | ARCH-AMZ-001 | Room lifecycle record | Room folder and lifecycle docs | Designer, builder, future agent | Room state, promotion gate, blockers, and next action remain visible in repo-local room surfaces. | Inspect `rooms/` and lifecycle docs. |
| IF-AMZ-002 | ARCH-AMZ-002 | Harness command surface | `tools/amaze-harness` | Designer, reviewer, verification runner | Commands accept room paths and emit check, lint, score, matrix, simulation, optimization, ops, and lifecycle evidence without replacing room docs. | Run selected harness commands. |
| IF-AMZ-003 | ARCH-AMZ-003 | Physical readiness packet | Room docs, build economics, components | Builder, safety steward, operator | Packet carries BOM, sourcing, durability, reset, accessibility, safety, operator-control, and evidence label fields before build/playtest promotion. | Inspect build/readiness records. |
| IF-AMZ-004 | ARCH-AMZ-004 | MUDDLE room surface | AMAZE fixture surface | MUDDLE host/client | Surface exposes room state and commands only; MUDDLE owns rendering/client behavior and does not own puzzle semantics. | Inspect or run MUDDLE fixture path. |
| IF-AMZ-005 | ARCH-AMZ-004 | COURT validation packet | AMAZE fixture exporter | COURT/RACKET adapter path | Packet exposes product-owned room snapshot and validation expectations; COURT/RACKET consume adapter proof only. | Inspect COURT snapshot/validation packet. |

## Boundary Rules

- MUDDLE, COURT, and RACKET must not carry escape-room puzzle rules.
- Harness outputs are evidence, not automatic promotion.
- Simulation, playtest, prototype, and field-ready labels must remain distinct.
- Physical readiness fields are required before real-world build or playtest claims.

## Role Review Summary

Role lenses applied from `.roles/`: safety governance, build readiness,
reset operations, simulation evidence, puzzle craft, and adapter boundaries.

No critical or major actionable findings remain. Package-level schema details
and command levels are deferred to verification, validation, trace, and work
packages.
