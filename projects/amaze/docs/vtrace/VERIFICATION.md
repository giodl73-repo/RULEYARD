# AMAZE Verification

## Scope

Repo: AMAZE

VTRACE stage: Verification

Baseline date: 2026-06-01

## Verification Ladder

| Level | Verification ID | Parent Requirements / Interfaces | Command Or Inspection | Purpose | Expected Evidence |
|---|---|---|---|---|---|
| L0 | VER-AMZ-001 | REQ-AMZ-001, IF-AMZ-001 | Inspect `docs/specs/room-lifecycle.md` and `rooms/` | Confirm lifecycle state, gate, blockers, and next action are visible. | Lifecycle and room records are present and coherent. |
| L0 | VER-AMZ-002 | REQ-AMZ-002, REQ-AMZ-005, IF-AMZ-002 | `cargo run --manifest-path tools\amaze-harness\Cargo.toml --bin amaze -- check --room rooms\TEMPLATE` | Prove a room can enter harness check flow. | Check output or explicit blocker. |
| L1 | VER-AMZ-003 | REQ-AMZ-005, IF-AMZ-002 | `cargo run --manifest-path tools\amaze-harness\Cargo.toml --bin amaze -- lint --rooms rooms` | Detect room corpus/template drift. | Lint output for all rooms. |
| L1 | VER-AMZ-004 | REQ-AMZ-002, REQ-AMZ-006 | `cargo run --manifest-path tools\amaze-harness\Cargo.toml --bin amaze -- score --rooms rooms` | Verify puzzle/scoring evidence remains distinct from readiness claims. | Scoring output and evidence labels. |
| L2 | VER-AMZ-005 | REQ-AMZ-003, REQ-AMZ-004, IF-AMZ-003 | Inspect build economics, components, safety/reset/accessibility fields | Verify physical readiness evidence before promotion. | Build/safety packet or explicit blocked status. |
| L2 | VER-AMZ-006 | REQ-AMZ-007, REQ-AMZ-008, IF-AMZ-004, IF-AMZ-005 | Inspect or run MUDDLE/COURT fixture paths | Confirm product-owned fixture boundary. | Fixture evidence does not transfer puzzle semantics. |

## Verification Rules

- L0 is the resume check for future agents.
- L1 is the standard pre-change repo verification.
- L2 is required before build/playtest, fixture adoption, or readiness claims.
- A failed command can still be valid evidence only when the failure is captured
  as a blocker and not promoted.

## Role Review Summary

Role lenses applied from `.roles/`: safety governance, build readiness,
simulation evidence, reset operations, puzzle craft, and adapter boundaries.

No critical or major actionable findings remain. Exact room-specific promotion
thresholds are deferred to validation, trace, and work packages.
