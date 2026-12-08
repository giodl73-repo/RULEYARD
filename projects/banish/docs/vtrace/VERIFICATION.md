# BANISH Verification

## Scope

Repo: BANISH

VTRACE stage: Verification

Baseline date: 2026-06-01

## Verification Ladder

| Level | Verification ID | Parent Requirements / Interfaces | Command Or Inspection | Purpose | Expected Evidence |
|---|---|---|---|---|---|
| L0 | VER-BAN-001 | REQ-BAN-003 | Inspect `README.md`, `PRODUCT_PLAN.md`, `docs/streams.md`, `docs/prototypes.md` | Confirm active streams, prototypes, and policy signals are discoverable. | Current state and next decision are visible. |
| L0 | VER-BAN-002 | REQ-BAN-004, IF-BAN-002 | `cargo test --quiet` | Prove repo-local baseline tests pass. | Passing test output or explicit blocker. |
| L1 | VER-BAN-003 | REQ-BAN-001, REQ-BAN-002, IF-BAN-001 | `cargo run --quiet --bin banish -- --seed first-winter-smoke` | Verify default deterministic simulation evidence. | Stream, seed, policy/run/result context or scoped blocker. |
| L1 | VER-BAN-004 | REQ-BAN-004, REQ-BAN-005, IF-BAN-003 | `cargo run --quiet --bin banish -- --stream playable --seed slice-smoke` | Verify playable slice evidence remains prototype-scoped. | Playable output and claim label. |
| L2 | VER-BAN-005 | REQ-BAN-006, IF-BAN-004 | `cargo run --quiet --bin validate-gamepack` | Verify gamepack adoption packet. | Validation pass or blocked packet status. |
| L2 | VER-BAN-006 | REQ-BAN-007, IF-BAN-005 | `cargo run --quiet --bin banish-muddle -- --save target\pilgrim-loss.muddle` | Verify product-owned MUDDLE fixture. | Save/surface proof without renderer ownership transfer. |

## Verification Rules

- Simulation evidence must name stream, seed, policy, run count, and result
  context before it can support a promoted claim.
- Playable and launcher verification remains prototype evidence until
  validation closes. Launcher packets with ready/save/render/command status
  preserve `readiness_scope=prototype-evidence-not-release-ready`.
- Gamepack and MUDDLE checks are L2 because they affect adoption boundaries.

## Role Review Summary

BANISH exposes `.roles/ROLE.md`. Review uses the local world-builder
simulation, RALLY evidence, prototype/playable slice, gamepack validation,
MUDDLE boundary, originality/provenance, skeptical game-director, and
future-agent lenses.

No critical or major actionable findings remain. Exact acceptance thresholds are
deferred to validation, trace, and work packages.
