# BANISH Mission

## Scope

Repo: BANISH

VTRACE stage: Mission

Baseline date: 2026-06-01

BANISH is a deterministic world-building simulator lab for video-game design.
Its mission is to convert settlement survival, migration, logistics, household,
story, and loss-pressure simulations into product decisions through seeded runs,
variant comparisons, evidence packets, and visible launcher/playable slices.

## Mission Need

| Need ID | Need | Primary User | Success Signal |
|---|---|---|---|
| NEED-BAN-001 | Discover which settlement and world-building pressure loops create legible player decisions. | Video-game designer, simulator analyst | Seeded runs and policy comparisons identify pressure signals without cloning reference games. |
| NEED-BAN-002 | Preserve a runnable, deterministic validation path for active streams and prototypes. | Maintainer, future agent | `cargo test`, stream smokes, and gamepack validation commands remain repo-local. |
| NEED-BAN-003 | Turn simulator findings into playable Pilgrim Loss and launcher evidence. | Prototype designer, player-experience reviewer | Playable commands expose choice, manifest, restore, receipt, closeout, handoff, and UI packets. |
| NEED-BAN-004 | Keep shared MUDDLE integration product-owned. | MUDDLE adapter maintainer | BANISH exposes surface/host contracts while MUDDLE owns rendering/client behavior. |

## Mission Success Criteria

| Criterion ID | Criterion | Evidence Surface | Deferred Detail |
|---|---|---|---|
| MSC-BAN-001 | A future agent can identify active streams, prototype status, and current policy signal. | `README.md`, `PRODUCT_PLAN.md`, `docs/streams.md`, `docs/prototypes.md` | Trace rows deferred to `TRACE.md`. |
| MSC-BAN-002 | Simulation claims are backed by deterministic seeds and comparison commands. | `cargo run --quiet -- --stream ...` | Command levels deferred to `VERIFICATION.md`. |
| MSC-BAN-003 | Gamepack and playable-slice evidence is validated before adoption claims. | `validate-gamepack`, `docs/*gamepack.md`, `docs/vertical-slice.md` | Validation scenarios deferred to `VALIDATION.md`. |
| MSC-BAN-004 | MUDDLE launcher evidence remains fixture/product-owned, not renderer-owned. | `banish-muddle*` binaries | Interface ownership deferred to `INTERFACES.md`. |

## Constraints

- BANISH models genre pressure patterns; it must not recreate a specific
  commercial game.
- Seeded simulation evidence must stay tied to command, seed, run count, and
  stream.
- MUDDLE rendering/client logic must not become BANISH product logic.
- Playable launcher/UI claims remain prototype evidence until validation gates
  close.

## Initial Validation Expectations

```powershell
cargo test --quiet
cargo run --quiet --bin banish -- --seed first-winter-smoke
cargo run --quiet --bin banish -- --stream playable --seed slice-smoke
cargo run --quiet --bin validate-gamepack
cargo run --quiet --bin banish-muddle -- --save target\pilgrim-loss.muddle
```

## Role Review Summary

BANISH exposes `.roles/ROLE.md`. Mission review uses the local world-builder
simulation, RALLY evidence, prototype/playable slice, MUDDLE adapter boundary,
originality/provenance, skeptical game-director, and future-agent lenses.

Findings:

| Lens | Finding | Disposition |
|---|---|---|
| World-builder Simulation | Mission must keep pressure-loop learning separate from clone reproduction. | Addressed in constraints. |
| RALLY Evidence | Seed, run count, policy, and stream must be preserved for claims. | Deferred to verification and trace. |
| Prototype / Playable Slice | Launcher evidence should not become production-readiness by prose. | Addressed in constraints. |
| MUDDLE Boundary | Product-owned host/surface must not absorb renderer behavior. | Addressed in NEED-BAN-004. |

Fixed-point decision:

No critical or major actionable findings remain for the mission stage. Exact
requirements, command levels, interface rows, and work packages are deferred to
later VTRACE stages.
