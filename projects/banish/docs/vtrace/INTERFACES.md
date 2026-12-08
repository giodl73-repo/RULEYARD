# BANISH Interfaces

## Scope

Repo: BANISH

VTRACE stage: Interfaces

Baseline date: 2026-06-01

## Interface Matrix

| Interface ID | Parent Architecture | Interface | Producer | Consumer | Contract | Evidence |
|---|---|---|---|---|---|---|
| IF-BAN-001 | ARCH-BAN-001 | Simulation stream report | Simulator CLI | Analyst, product reviewer | Report names stream, seed, policy, run count, result fields, and exploratory/promoted claim label. | Run selected stream smoke. |
| IF-BAN-002 | ARCH-BAN-002 | Validation command surface | Cargo binaries | Maintainer, verification runner | Repo-local commands cover tests, stream smokes, playable slice proof, and gamepack validation with scoped output. | `cargo test`, CLI/gamepack commands. |
| IF-BAN-003 | ARCH-BAN-003 | Playable/launcher packet | Pilgrim Loss/playable binaries | Prototype designer, player-experience reviewer | Packet exposes choice, manifest, restore, receipt, closeout, handoff, replay, and UI evidence as prototype-scoped until validation closes. | Inspect or run playable outputs. |
| IF-BAN-004 | ARCH-BAN-004 | Gamepack adoption packet | `data/` gamepack and validator | Gamepack maintainer | Packet must pass validation and carry clear source/corpus status before adoption. | `validate-gamepack` output. |
| IF-BAN-005 | ARCH-BAN-005 | MUDDLE host/surface | BANISH MUDDLE fixture | MUDDLE host/client | BANISH exposes product-owned world state, save/load, transcript, and surface commands; MUDDLE owns rendering/client behavior. | Run or inspect MUDDLE fixture. |

## Boundary Rules

- Simulation output without stream, seed, policy, run count, and result context is exploratory.
- Playable and launcher packets are prototype evidence until validation gates close.
- Gamepack adoption is blocked by failed validation or unclear source/corpus status.
- BANISH must not claim clone fidelity or move renderer/client behavior into product logic.

## Role Review Summary

BANISH exposes `.roles/ROLE.md`. Review uses the local world-builder
simulation, RALLY evidence, prototype/playable slice, gamepack validation,
MUDDLE boundary, originality/provenance, skeptical game-director, and
future-agent lenses.

No critical or major actionable findings remain. Schema details and command
levels are deferred to verification, validation, trace, and work packages.
