# AMAZE Invariants

These entries summarize properties that must remain true for AMAZE room packs,
lifecycle gates, and reusable escape-room evidence.

## AMZ-I-01: Room Packs Preserve All Eight Surfaces

**Status:** VERIFIED

**Claim:** Every room version is represented through brief, floorplan, puzzle
graph, scenes, build, safety, playtest, and operations surfaces.

**Why it matters:** Physical room quality depends on combined puzzle, space,
safety, build, reset, operator, and evidence records.

**Enforcement:** The harness checks room contract files and exact required
headings for room packs.

**Evidence:** `CLAUDE.md`, `docs/specs/room-lifecycle.md`, and
`cargo run --manifest-path tools\\amaze-harness\\Cargo.toml --bin amaze -- check --room rooms\\TEMPLATE`.

## AMZ-I-02: Safety Blocks Promotion

**Status:** VERIFIED

**Claim:** Unresolved egress, emergency exit, staff override, unsafe movement,
panic pressure, electrical/fire hazard, or inaccessible required path blocks
advancement.

**Why it matters:** Safety debt cannot be hidden behind story, puzzle craft, or
later operations work.

**Enforcement:** Lifecycle gates, rubric hard gates, role review, and room
safety files make safety blockers explicit.

**Evidence:** `docs/specs/room-lifecycle.md`, `scoring/RUBRIC.md`,
`rooms/TEMPLATE/SAFETY.md`, and `.roles/ROLE.md`.

## AMZ-I-03: Required Beats Are Physical And Recoverable

**Status:** VERIFIED

**Claim:** Every required puzzle beat has a physical mechanism, build record,
durability/reliability posture, reset state, and manual fallback or bypass.

**Why it matters:** A required beat that cannot be built, reset, or recovered can
stop the room or force unsafe improvisation.

**Enforcement:** Build economics, visual readiness, bench evidence, and harness
commands check critical beat readiness.

**Evidence:** `docs/build-economics.md`, `docs/harness.md`, and
`cargo run --manifest-path tools\\amaze-harness\\Cargo.toml --bin amaze -- bench --rooms rooms --open`.

## AMZ-I-04: Scores And Versions Are Forward-Only

**Status:** VERIFIED

**Claim:** A scored version stays scored; later lessons create the next version
instead of rewriting history.

**Why it matters:** Room evidence must remain auditable as designs improve.

**Enforcement:** Design-system principle, lifecycle versioning, and rubric
versioning all preserve forward-only scoring.

**Evidence:** `docs/specs/design-system.md`, `docs/specs/room-lifecycle.md`,
and `scoring/RUBRIC.md`.

## AMZ-I-05: Product-Owned Fixtures Do Not Transfer Puzzle Semantics

**Status:** PARTIAL

**Claim:** AMAZE MUDDLE and COURT fixtures expose product-owned room surfaces
without turning AMAZE into a portable room SDK or moving puzzle semantics to
shared engines.

**Why it matters:** Shared adapter work should exercise room contracts without
making AMAZE a cross-repo dependency owner.

**Enforcement:** README reuse boundary and VTRACE fixture rows define the
boundary; package-level proof remains a trace gap.

**Evidence:** `README.md`, `docs/vtrace/TRACE.md`, `docs/vtrace/VERIFICATION.md`,
and `docs/vtrace/WORK_PACKAGES.md`.
