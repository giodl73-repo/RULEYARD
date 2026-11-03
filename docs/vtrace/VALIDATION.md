# BANISH Validation

## Scope

Repo: BANISH

VTRACE stage: Validation

Baseline date: 2026-06-01

## Validation Scenarios

| Validation ID | Parent Verification | Scenario | Acceptance Standard | Evidence |
|---|---|---|---|---|
| VAL-BAN-001 | VER-BAN-001, VER-BAN-003 | Analyst promotes a settlement pressure signal. | Claim includes stream, seed, policy, run count, result context, and scoped exploratory/promoted label. | Simulation stream report. |
| VAL-BAN-002 | VER-BAN-004 | Prototype designer evaluates playable slice. | Playable/launcher packet supports a prototype decision but does not claim production readiness. | Playable output, handoff, launcher packet. |
| VAL-BAN-003 | VER-BAN-005 | Gamepack maintainer adopts a packet. | Validator passes and packet source/corpus status is clear. Failed or unclear packets remain blocked. | `validate-gamepack` output and gamepack docs. |
| VAL-BAN-004 | VER-BAN-006 | MUDDLE consumes Pilgrim Loss fixture. | BANISH owns world/product rules and MUDDLE owns rendering/client behavior. | MUDDLE save/surface/transcript proof. |

## Claim Rules

- Exploratory simulations cannot be cited as promoted product signals.
- Playable evidence stays prototype-scoped until validation gates close.
- Launcher ready/save/render/command packets carry
  `readiness_scope=prototype-evidence-not-release-ready`.
- Gamepack adoption is blocked by failed validation or unclear packet provenance.
- BANISH must not claim clone fidelity.

## Role Review Summary

BANISH exposes `.roles/ROLE.md`. Review uses the local world-builder
simulation, RALLY evidence, prototype/playable slice, gamepack validation,
MUDDLE boundary, originality/provenance, skeptical game-director, and
future-agent lenses.

No critical or major actionable findings remain. Acceptance thresholds and
implementation tasks move to trace and work packages.
