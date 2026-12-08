# AMAZE Pitfalls

These entries capture recurring physical escape-room failure classes and cite
AMAZE's existing structural countermeasures.

## AMZ-PF-01: Search Soup

**Status:** MITIGATED

**Pattern:** Players inspect everything because no clue tells them what matters.

**Domain:** Puzzle graph, prop placement, clueing, red herrings, and operator
hinting.

**Detection difficulty:** Search feels like engagement until teams repeatedly
touch irrelevant objects or need attention-directing hints.

**Structural solution:** Name the aha, clue sources, red herrings, observable
stuck signal, and hint ladder before adding props.

**Evidence:** `docs/specs/design-system.md`, `docs/puzzle-hopper.md`, and
`scoring/RUBRIC.md`.

## AMZ-PF-02: Fragile Magic Prop

**Status:** MITIGATED

**Pattern:** A satisfying mechanism cannot survive public use, transport,
reset, or player force.

**Domain:** Build plans, components, devices, materials, spares, and bench
evidence.

**Detection difficulty:** Prototype success can hide abuse, vibration, reset,
replacement, and staff-recovery failures.

**Structural solution:** Run durability, abuse-case, visual, spare, bench,
admin-replacement, chaos, and manual-bypass review before build readiness.

**Evidence:** `docs/specs/design-system.md`, `docs/build-economics.md`,
`components/DEVICE-REVIEW.md`, and `docs/harness.md`.

## AMZ-PF-03: Invisible Operator State

**Status:** MITIGATED

**Pattern:** Staff cannot tell whether players are stuck, succeeding, facing
device failure, or approaching safety/timing risk.

**Domain:** Operator sightlines, monitoring, hints, NPC/operator voices, device
success states, and multi-room coverage.

**Detection difficulty:** Designers know the room state; operators under time
pressure do not.

**Structural solution:** Define operator-visible success, false positives,
false negatives, stuck signals, intervention triggers, and recovery authority
for risky beats.

**Evidence:** `docs/specs/design-system.md`, `docs/harness.md`,
`docs/behavior-testing.md`, and `.roles/ROLE.md`.

## AMZ-PF-04: Reset Theater

**Status:** MITIGATED

**Pattern:** Staff can reset only by remembering hidden state or inspecting too
many details under schedule pressure.

**Domain:** Operations packs, build state, transformation states, playtest
evidence, and reset checklists.

**Detection difficulty:** A designer can reset the prototype while trained
staff cannot reliably reset public runs.

**Structural solution:** Use explicit reset verification steps, reset target
times, count/photo/camera-visible state, replacement staging, and playtest reset
evidence.

**Evidence:** `docs/specs/design-system.md`, `docs/specs/room-lifecycle.md`,
`docs/build-economics.md`, and `rooms/TEMPLATE/OPS.md`.

## AMZ-PF-05: Late Safety Review

**Status:** MITIGATED

**Pattern:** Hazards are found after story, floorplan, puzzle, and build choices
harden.

**Domain:** Briefs, floorplans, safety reviews, build planning, staff override,
egress, accessibility, and emergency extraction.

**Detection difficulty:** Fun prototypes can look ready before movement,
egress, electrical, accessibility, or panic-pressure risks are reviewed.

**Structural solution:** Review safety from the first brief and block
advancement on unresolved egress, override, hazard, accessibility, or extraction
issues.

**Evidence:** `CLAUDE.md`, `docs/specs/design-system.md`,
`docs/specs/room-lifecycle.md`, `rooms/TEMPLATE/SAFETY.md`, and `.roles/ROLE.md`.
