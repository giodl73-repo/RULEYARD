# BANISH Pitfalls

## BAN-PF-01: Simulator Output Becomes Product Truth

**Status:** MITIGATED

**Pattern:** A strong seeded run or comparison is written as a product decision
without stream, seed, policy, run count, result fields, and review scope.

**Domain:** Deterministic game-design simulations and world-building prototypes.

**Detection difficulty:** The output is deterministic and persuasive, so the
missing context is easy to overlook in prose.

**Structural solution:** Require VTRACE verification and role-reviewed claim
labels before promotion.

**Evidence:** `REQ-BAN-001`, `SPEC-BAN-001`, `VAL-BAN-001`, and
`cargo run --quiet --bin banish -- --seed first-winter-smoke`.

## BAN-PF-02: Role Surface Disappears From Governance Docs

**Status:** MITIGATED

**Pattern:** VTRACE summaries say the repo has no `.roles/` surface even after
the role index exists.

**Domain:** Repo governance, VTRACE review, and agent handoff.

**Detection difficulty:** The stale sentence sits in many stage files and does
not break code or tests.

**Structural solution:** Treat `.roles/ROLE.md` as a required evidence surface
for simulation, shared-kernel, originality, and playable-slice changes.

**Evidence:** `docs/vtrace/*.md` updated on 2026-08-24 and `.roles/ROLE.md`.

## BAN-PF-03: Shared Evidence Dependency Adds Glue

**Status:** MITIGATED

**Pattern:** A shared evidence system looks semantically compatible but adds
adapter code, output preservation work, or product-policy leakage.

**Domain:** RALLY, SCENARIUM, and future shared simulation evidence systems.

**Detection difficulty:** Compatibility demos can pass while the deletion gate
fails.

**Structural solution:** Require a deletion-gate proof that preserves output and
reduces product-local evidence glue before adoption.

**Evidence:** `docs/scenarium-adoption.md` records the stopped SCENARIUM
pressure test and retained RALLY path.

## BAN-PF-04: Multi-Binary Cargo Examples Stop Reproducing

**Status:** MITIGATED

**Pattern:** Docs use `cargo run --quiet -- ...` after the repo has multiple
binaries, so Cargo cannot infer which executable to run.

**Domain:** Customer-facing README commands, VTRACE validation commands, and
future-agent replay.

**Detection difficulty:** Existing `--bin banish` commands still pass, hiding
that the shorter published examples fail.

**Structural solution:** Set `default-run = "banish"` and validate both default
simulation and playable-slice commands.

**Evidence:** `Cargo.toml`, `cargo run --quiet -- --seed first-winter-smoke`,
and `cargo run --quiet -- --stream playable --seed slice-smoke`.

## BAN-PF-05: Prototype Launcher Looks Shippable

**Status:** MITIGATED

**Pattern:** Start/resume cards, save manifests, receipts, and UI packets appear
production-ready before player validation and release gates close.

**Domain:** Pilgrim Loss playable slice, MUDDLE launchers, and customer-facing
demo surfaces.

**Detection difficulty:** The text-first launcher emits polished packets and
complete command arcs even though the evidence is still prototype-scoped.

**Structural solution:** Keep launcher evidence labelled as prototype evidence
until role review closes readiness levels, player-value criteria, and release
boundaries. CLI launcher packets that expose `ready`, `save_status`, or UI
handoff state must emit `readiness_scope=prototype-evidence-not-release-ready`.

**Evidence:** `REQ-BAN-005`, `VAL-BAN-002`, `docs/vertical-slice.md`,
`docs/vtrace/WORK_PACKAGES.md`, and
`tests/check-launcher-readiness-scope.ps1`.
