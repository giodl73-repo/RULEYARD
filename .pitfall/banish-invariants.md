# BANISH Invariants

## BAN-INV-01: Simulation Evidence Carries Reproduction Context

**Status:** MITIGATED

**Claim:** Any promoted simulation signal names stream, seed, policy, run count,
result fields, and scoped status.

**Why it matters:** Without these fields, attractive simulator output cannot be
rerun or challenged.

**Enforcement:** VTRACE verification rows and CLI reports preserve command and
result context.

**Evidence:** `VER-BAN-003`, `VAL-BAN-001`, and
`cargo run --quiet --bin banish -- --seed first-winter-smoke`.

## BAN-INV-02: Gamepack Adoption Fails Closed

**Status:** MITIGATED

**Claim:** Failed or unclear gamepack packets block adoption rather than being
treated as playable or corpus-ready.

**Why it matters:** Gamepack data crosses from design notes into structured
reuse, so source/corpus ambiguity must stop the handoff.

**Enforcement:** `validate-gamepack` validates the current packet set.

**Evidence:** `SPEC-BAN-005`, `VAL-BAN-003`, and
`cargo run --quiet --bin validate-gamepack`.

## BAN-INV-03: MUDDLE Boundary Remains Product-Owned

**Status:** MITIGATED

**Claim:** BANISH exposes Pilgrim Loss host/surface behavior while MUDDLE owns
renderer and client behavior.

**Why it matters:** Shared-client code should not absorb settlement policy or
BANISH-specific progression rules.

**Enforcement:** MUDDLE fixture commands and `.roles` shared-kernel review.

**Evidence:** `REQ-BAN-007`, `IF-BAN-005`, and
`cargo run --quiet --bin banish-muddle -- --save target\pilgrim-loss.muddle`.

## BAN-INV-04: Default CLI Examples Resolve To BANISH

**Status:** MITIGATED

**Claim:** `cargo run --quiet -- ...` examples resolve to the `banish` binary in
the multi-binary crate.

**Why it matters:** README and wave commands are the customer and future-agent
entry point; unresolved Cargo binaries make validation evidence look broken.

**Enforcement:** `default-run = "banish"` in `Cargo.toml`.

**Evidence:** `BAN-PF-04`, `cargo run --quiet -- --seed first-winter-smoke`, and
`cargo run --quiet -- --stream playable --seed slice-smoke`.

## BAN-INV-05: Role Review Is A Real Repo Surface

**Status:** MITIGATED

**Claim:** VTRACE role-review summaries refer to `.roles/ROLE.md` rather than
claiming BANISH has no role index.

**Why it matters:** PITFALL, VTRACE, and dependency adoption rely on the role
lanes to turn simulator findings into reviewed decisions.

**Enforcement:** VTRACE role-review summaries cite the local role index and
review lenses.

**Evidence:** `.roles/ROLE.md`, `docs/vtrace/REVIEW.md`, and `BAN-PF-02`.

## BAN-INV-06: Launcher Readiness Is Prototype-Scoped

**Status:** MITIGATED

**Claim:** Launcher packets may say a manifest, render packet, card export, or
command is ready only when the packet also carries
`readiness_scope=prototype-evidence-not-release-ready`.

**Why it matters:** Start/resume cards and receipts look customer-facing, so the
scope must travel with the executable evidence instead of living only in docs.

**Enforcement:** `tests/check-launcher-readiness-scope.ps1` runs representative
launcher commands and rejects missing scope or release-readiness overclaims.

**Evidence:** `BAN-PF-05`, `REQ-BAN-005`, and
`tests/check-launcher-readiness-scope.ps1`.
