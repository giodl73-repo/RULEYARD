# BANISH Principles

## BAN-P-01: Pressure Before Production

**Decision rule:** Treat BANISH as a pressure lab until simulator output and
role review justify a product slice.

**Rationale:** A compelling world-building idea is not enough; the repo exists
to find which pressures create legible player decisions.

**Test:** A promoted design decision cites a stream, seed, policy, run count,
result context, and review status.

**Evidence:** `REQ-BAN-001`, `SPEC-BAN-001`, `VER-BAN-003`, and
`cargo run --quiet -- --seed first-winter-smoke`.

## BAN-P-02: Legible Loss Is The Spine

**Decision rule:** Prefer mechanics that show what was packed, anchored,
salvaged, abandoned, wasted, or remembered.

**Rationale:** The strongest cross-prototype thesis is that crisis should teach
consequences instead of hiding them behind score changes.

**Test:** Playable outputs include a readable loss ledger before they support a
Pilgrim Loss claim.

**Evidence:** `docs/vertical-slice.md`, `VAL-BAN-002`, and
`cargo run --quiet -- --stream playable --seed slice-smoke`.

## BAN-P-03: Shared Kernels Do Not Own BANISH Policy

**Decision rule:** Keep settlement rules, policies, thresholds, findings, and
product language inside BANISH unless a shared dependency removes net local
complexity.

**Rationale:** RALLY, MUDDLE, and SCENARIUM are substrates; BANISH is the
product owner for this design space.

**Test:** Dependency adoption must name the deleted local surface and the
preserved output contract.

**Evidence:** `docs/scenarium-adoption.md` and `BAN-PF-03`.

## BAN-P-04: Genre Learning Is Not Cloning

**Decision rule:** Use abstract genre profiles and rubric patterns, never
commercial-game rules, names, data, UI, art, maps, or balance tables.

**Rationale:** BANISH should learn from world-building patterns without
shipping derivative design material.

**Test:** Reference discussion remains pattern-level and original BANISH
concepts carry their own names and mechanics.

**Evidence:** `NEED-BAN-001`, `REQ-BAN-008`, `docs/world-builder-rubric.md`,
and `.roles/parliament/originality-and-provenance-reviewer.md`.

## BAN-P-05: Prototype Evidence Is Not Production Readiness

**Decision rule:** Label playable and launcher packets as prototype evidence
until validation gates explicitly close.

**Rationale:** Start/resume cards, receipts, and UI packets can look shippable
before player value and adoption boundaries are proven.

**Test:** Product docs and validation rows preserve prototype-scoped language
for launcher evidence.

**Evidence:** `REQ-BAN-005`, `SPEC-BAN-004`, `VAL-BAN-002`, and
`BAN-PF-05`.
