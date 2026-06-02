# BANISH Architecture

## Scope

Repo: BANISH

VTRACE stage: Architecture

Baseline date: 2026-06-01

## Architecture Elements

| Architecture ID | Parent Specs | Element | Responsibility | Boundary | Verification Target |
|---|---|---|---|---|---|
| ARCH-BAN-001 | SPEC-BAN-001, SPEC-BAN-002 | Simulation stream layer | Runs seeded stream/policy comparisons and reports design signals. | Simulation claims require seed/run/policy context. | Run selected stream smokes. |
| ARCH-BAN-002 | SPEC-BAN-003 | Validation command layer | Provides tests, stream smokes, playable commands, and gamepack validation. | Commands prove scoped evidence only. | `cargo test`, selected CLI commands. |
| ARCH-BAN-003 | SPEC-BAN-004 | Prototype/playable layer | Produces Pilgrim Loss and launcher packets. | Prototype evidence is not production readiness. | Inspect playable/launcher outputs. |
| ARCH-BAN-004 | SPEC-BAN-005 | Gamepack layer | Validates structured gamepack adoption packets. | Failed or unclear packets block adoption. | `validate-gamepack`. |
| ARCH-BAN-005 | SPEC-BAN-006 | MUDDLE fixture boundary | Exposes product-owned host/surface behavior. | MUDDLE owns clients/rendering, not BANISH rules. | Run or inspect MUDDLE fixture commands. |

## Data And Control Flow

```text
design question -> stream/seed/policy run -> signal report
  -> prototype/playable or gamepack packet
  -> validation command -> adoption or blocked decision
  -> optional MUDDLE fixture proof
```

## Architecture Risks

| Risk ID | Risk | Mitigation |
|---|---|---|
| RISK-BAN-001 | Exploratory simulations become product claims. | Require seed/run/policy/result context and claim labels. |
| RISK-BAN-002 | Launcher evidence overstates readiness. | Keep prototype/playable layer separate from validation closure. |
| RISK-BAN-003 | Shared client absorbs product rules. | Maintain product-owned MUDDLE host/surface boundary. |

## Role Review Summary

No critical or major actionable findings remain. Exact package IDs, interface
schemas, and verification commands are deferred to later stages.
