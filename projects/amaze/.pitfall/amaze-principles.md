# AMAZE Principles

These entries summarize durable AMAZE decision rules for trailer-scale
escape-room design.

## AMZ-P-01: Safety Is Part Of The Magic

**Status:** ACTIVE

**Statement:** Egress, override, accessibility, fire, electrical, and operator
control are designed into the fiction instead of patched on later.

**Rationale:** AMAZE designs physical rooms where immersive confinement must
never outrun real player safety.

**Decision rule:** A room cannot advance when safety, staff override, emergency
exit, or accessibility questions are unresolved.

**Evidence:** `docs/specs/design-system.md`, `docs/specs/room-lifecycle.md`,
`.roles/ROLE.md`, and `scoring/RUBRIC.md`.

## AMZ-P-02: Aha Before Artifact

**Status:** ACTIVE

**Statement:** A prop is not a puzzle until the player realization, clue path,
physical action, output, hinting, and reset state are clear.

**Rationale:** Escape-room quality depends on earned insight, not decorative
objects or undirected search.

**Decision rule:** New puzzle beats must name the aha, clue source, physical
mechanism, dependency, stuck signal, hint ladder, and reset state before
promotion.

**Evidence:** `docs/specs/design-system.md`, `docs/puzzle-hopper.md`, and
`docs/harness.md`.

## AMZ-P-03: Reset Is Design

**Status:** ACTIVE

**Statement:** A magical moment that cannot be verified and reset under
schedule pressure is not field-ready.

**Rationale:** Trailer-scale rooms need repeated public operation, not one-off
prototype success.

**Decision rule:** Required beats need explicit reset state, staff verification,
failure path, and target reset timing before readiness claims broaden.

**Evidence:** `docs/specs/design-system.md`, `docs/specs/room-lifecycle.md`,
`docs/build-economics.md`, and `docs/vtrace/VERIFICATION.md`.

## AMZ-P-04: Operators Are Part Of The System

**Status:** ACTIVE

**Statement:** Monitoring, hinting, acceleration, safety pause, reset, and
graceful exit are first-class design surfaces.

**Rationale:** Staff must keep teams safe, moving, and respected when puzzle,
timing, or device failures appear.

**Decision rule:** Room packs must expose operator sightlines, hint protocol,
failure handling, reset checklist, hard-exit plan, and recovery authority.

**Evidence:** `CLAUDE.md`, `docs/specs/design-system.md`, `docs/harness.md`,
and `.roles/ROLE.md`.

## AMZ-P-05: Evidence Beats Taste

**Status:** ACTIVE

**Statement:** Simulations, playtests, stuck states, hint timing, reset timing,
and failure logs decide whether a room advances.

**Rationale:** Author confidence cannot prove that a physical group experience
is safe, fair, memorable, or operable.

**Decision rule:** Advancement must cite simulation, score, playtest, bench,
visual readiness, or explicit accepted-risk evidence.

**Evidence:** `docs/specs/design-system.md`, `docs/vtrace/TRACE.md`,
`docs/vtrace/VERIFICATION.md`, and `scoring/RUBRIC.md`.
