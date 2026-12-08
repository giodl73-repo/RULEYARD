# AMAZE Work Packages

## Scope

Repo: AMAZE

VTRACE stage: Work Packages

Baseline date: 2026-06-01

## Package Backlog

| WP ID | Source | Title | Outcome | Verification / Validation | Status |
|---|---|---|---|---|---|
| WP-AMZ-001 | GAP-AMZ-001, REV-AMZ-001 | Lock room promotion thresholds | `docs/specs/room-lifecycle.md` already defines lifecycle states, minimum evidence, promotion gates, version labels, and field-ready thresholds; inspected as the current threshold contract. | VER-AMZ-001, VER-AMZ-005, VAL-AMZ-001, VAL-AMZ-003 | complete |
| WP-AMZ-002 | GAP-AMZ-002, REV-AMZ-002 | Prove MUDDLE/COURT fixture schemas | `cargo test --manifest-path tools\amaze-harness\Cargo.toml --quiet` passed, including MUDDLE/COURT/RACKET fixture tests; Silverstream and Prism Vault MUDDLE save commands also passed. | VER-AMZ-006, VAL-AMZ-004 | complete |
| WP-AMZ-003 | TR-AMZ-002 | Select standard harness command set | Default VTRACE harness commands now use `--bin amaze`; `check --room rooms\TEMPLATE` passed after the command correction. Broader non-VTRACE harness docs still need a follow-up sweep. | VER-AMZ-002, VER-AMZ-003, VER-AMZ-004, VAL-AMZ-002 | complete |

## Execution Rules

- Do one package per commit unless the implementation is inseparable.
- Update trace/review rows when a package closes a gap.
- Do not promote physical readiness without safety, reset, accessibility, and operator evidence.
