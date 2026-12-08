# AMAZE Mission

## Scope

Repo: AMAZE

VTRACE stage: Mission

Baseline date: 2026-06-01

AMAZE is an escape-room design workshop for physical, resettable, inspectable
game spaces. Its mission is to turn room concepts into playable, buildable,
safe, operable, and memorable built environments through a disciplined loop of
design, simulation, scoring, surprise logging, improvement, and version lock.

## Mission Need

| Need ID | Need | Primary User | Success Signal |
|---|---|---|---|
| NEED-AMZ-001 | Convert room ideas into fair puzzle graphs and playable aha moments. | Puzzle designer, playtest facilitator | Puzzle beats can be simulated, scored, and revised without relying on prop-search frustration. |
| NEED-AMZ-002 | Keep physical build, reset, safety, accessibility, and operator controls inside the design loop. | Builder, operator, venue steward | Room specs carry BOM, durability, reset, safety, and staffing evidence before promotion. |
| NEED-AMZ-003 | Provide product-owned MUDDLE and COURT adoption fixtures without moving escape-room rules into shared engines. | MUDDLE/RACKET adapter maintainer | Silverstream and Prism Vault fixtures expose room state, commands, checkpoints, and validation packets while AMAZE keeps puzzle ownership. |
| NEED-AMZ-004 | Preserve a repeatable promotion path from seed to simulation, prototype, playtest, and field-ready room. | Future maintainer or agent | Room folders and harness commands make current status, blockers, and next gates obvious. |

## Mission Success Criteria

| Criterion ID | Criterion | Evidence Surface | Deferred Detail |
|---|---|---|---|
| MSC-AMZ-001 | A future agent can identify the active room lifecycle and next promotion gate. | `README.md`, `docs/specs/room-lifecycle.md`, `rooms/` | Exact trace rows deferred to `TRACE.md`. |
| MSC-AMZ-002 | A room can be checked, simulated, optimized, scored, and reviewed with repo-local commands. | `docs/harness.md`, `tools/amaze-harness` | Command levels deferred to `VERIFICATION.md`. |
| MSC-AMZ-003 | Safety and operations are first-class requirements, not late checklist items. | `.roles/`, `docs/build-economics.md`, room templates | Requirement IDs deferred to `REQUIREMENTS.md`. |
| MSC-AMZ-004 | Shared-engine adoption remains product-owned and adapter-safe. | MUDDLE and COURT fixture APIs in `README.md` | Interface ownership deferred to `INTERFACES.md`. |

## Constraints

- AMAZE must not move MUDDLE, COURT, or RACKET renderer logic into the room repo.
- Built-environment claims need safety, reset, accessibility, and operator proof.
- Simulation evidence is not field readiness until playtest and ops gates close.
- Fixture evidence must stay labeled as fixture evidence.

## Initial Validation Expectations

```powershell
cargo run --manifest-path tools\amaze-harness\Cargo.toml --bin amaze -- check --room rooms\TEMPLATE
cargo run --manifest-path tools\amaze-harness\Cargo.toml --bin amaze -- lint --rooms rooms
cargo run --manifest-path tools\amaze-harness\Cargo.toml --bin amaze -- score --rooms rooms
cargo run --manifest-path tools\amaze-harness\Cargo.toml --bin amaze -- matrix --room rooms\0001-signal-in-the-silverstream
```

## Role Review Summary

Role lenses applied from `.roles/`: safety governance, build readiness,
BOM/durability, reset operations, throughput/hinting, simulation evidence,
puzzle craft, spatial flow, and template contract stewardship.

Findings:

| Role | Finding | Disposition |
|---|---|---|
| Safety Governance Steward | Mission must treat egress, fire, electrical, visibility, accessibility, and operator controls as design inputs. | Addressed in NEED-AMZ-002 and constraints. |
| Puzzle Craft / Aha Graph | Mission must distinguish fair aha moments from search frustration. | Addressed in NEED-AMZ-001. |
| Template Contract Steward | Room lifecycle and template evolution must be traceable for future agents. | Addressed in NEED-AMZ-004. |
| Adapter / Runtime Lens | MUDDLE and COURT adoption fixtures must not transfer product rules. | Addressed in NEED-AMZ-003 and constraints. |

Fixed-point decision:

No critical or major actionable findings remain for the mission stage. Exact
requirements, command levels, interface rows, and work packages are deferred to
later VTRACE stages.
