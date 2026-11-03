# BANISH CONOPS

## Scope

Repo: BANISH

VTRACE stage: CONOPS

Baseline date: 2026-06-01

This CONOPS describes how BANISH users turn deterministic world-building
simulation runs into product decisions, playable Pilgrim Loss evidence, and
shared-engine adoption fixtures while preserving seed, stream, and policy
traceability.

## Operational Scenarios

| Scenario ID | Actor | Trigger | Nominal Flow | Degraded / Failure Flow | Evidence Output |
|---|---|---|---|---|---|
| CON-BAN-001 | Simulator analyst | A design question targets settlement pressure. | Select stream, seed, policy set, run comparison, inspect survival/resource/trust/loss metrics. | If seed/run count/policy is missing, treat the result as exploratory and do not promote claims. | Stream report, comparison rows, policy signal. |
| CON-BAN-002 | Prototype designer | A stream signal should become a playable slice. | Choose prototype spine, run playable commands, compare plans or campaign presets, produce handoff/summary/log/replay packets. | If launcher or replay evidence is incomplete, keep the slice prototype-scoped. | Playable output, campaign handoff, launcher packets. |
| CON-BAN-003 | Gamepack maintainer | A gamepack is proposed for adoption. | Validate default or named gamepack, inspect data references, record adoption scope. | If validation fails or source/corpus status is unclear, block adoption until packet is fixed. | `validate-gamepack` output, gamepack docs. |
| CON-BAN-004 | MUDDLE adapter maintainer | Pilgrim Loss surface needs shared-client proof. | Run product-owned MUDDLE host/surface launcher, save/load/transcript paths, and Macroquad/native client as fixture evidence. | If renderer behavior requires BANISH rules, reject boundary and add interface requirements. | MUDDLE save, transcript, checkpoint, host/surface proof. |

## Operating Modes

| Mode | Purpose | Entry Condition | Exit Condition |
|---|---|---|---|
| Simulation stream | Explore pressure loops through seeded runs. | Product question and stream are selected. | Signal is promoted, held, or rejected with seed/run evidence. |
| Prototype/playable | Convert stream signal into player-facing slice evidence. | Prototype spine is active. | Playable and launcher outputs support next design decision. |
| Gamepack adoption | Validate structured gamepack evidence. | Packet exists under `data/` or documented default. | Packet is accepted, blocked, or revised. |
| Shared-client fixture | Exercise MUDDLE without moving product rules. | Pilgrim Loss host/surface is stable. | Fixture evidence passes and remains product-owned. |

## Role Review Summary

BANISH exposes `.roles/ROLE.md`. CONOPS review uses the local world-builder
simulation, RALLY evidence, prototype/playable slice, gamepack validation,
MUDDLE boundary, originality/provenance, skeptical game-director, and
future-agent lenses.

Findings:

| Lens | Finding | Disposition |
|---|---|---|
| RALLY Evidence | Scenario claims must carry stream, seed, policy, run count, and result. | Addressed in CON-BAN-001. |
| Prototype Slice | Playable and launcher outputs must remain prototype-scoped unless validation closes. | Addressed in CON-BAN-002. |
| Gamepack Validation | Adoption packets need an explicit blocked path. | Addressed in CON-BAN-003. |
| MUDDLE Boundary | Shared-client proof must not move product rules into MUDDLE. | Addressed in CON-BAN-004. |

Fixed-point decision:

No critical or major actionable findings remain for the CONOPS stage. Exact
requirement IDs, validation command levels, interface rows, and work packages
are deferred to later VTRACE stages.
