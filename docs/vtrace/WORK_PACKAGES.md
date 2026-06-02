# BANISH Work Packages

## Scope

Repo: BANISH

VTRACE stage: Work Packages

Baseline date: 2026-06-01

## Package Backlog

| WP ID | Source | Title | Outcome | Verification / Validation | Status |
|---|---|---|---|---|---|
| WP-BAN-001 | GAP-BAN-001, REV-BAN-001 | Execute deterministic stream verification | `cargo run --quiet --bin banish -- --seed first-winter-smoke` passed and emitted run id, seed, metrics, warnings, and scoped review status for the baseline stream. | VER-BAN-003, VAL-BAN-001 | complete |
| WP-BAN-002 | GAP-BAN-002, REV-BAN-002 | Lock gamepack schema and failure taxonomy | `cargo run --quiet --bin validate-gamepack` passed and validated 10 BANISH knowledge-system games; adoption remains blocked for failed validation or unclear packet provenance. | VER-BAN-005, VAL-BAN-003 | complete |
| WP-BAN-003 | GAP-BAN-003, REV-BAN-003 | Define playable/launcher readiness labels | `cargo run --quiet --bin banish -- --stream playable --seed slice-smoke` passed with `status: pass` and `playable_readiness`; evidence remains prototype-scoped until validation gates close. | VER-BAN-004, VAL-BAN-002 | complete |
| WP-BAN-004 | TR-BAN-005 | Prove MUDDLE fixture boundary | `cargo run --quiet --bin banish-muddle -- --save target\pilgrim-loss.muddle` passed and saved a product-owned MUDDLE session; renderer/client ownership remains outside BANISH. | VER-BAN-006, VAL-BAN-004 | complete |

## Execution Rules

- Simulation packages must preserve stream, seed, policy, run count, and result context.
- Gamepack packages must keep failed or unclear packets blocked.
- Launcher evidence remains prototype-scoped until validation closes.
