# SCENARIUM Adoption Gate

## Decision

BANISH is a valid named SCENARIUM adopter, but migration is **conditionally
admitted**. Do not add an additive dual-write projection: it would increase
evidence glue while leaving all duplicated RALLY types in place.

The first implementation slice must replace the complete First Winter evidence
family while preserving RALLY-owned deterministic mechanics and BANISH-owned
world-building policy.

## Frame

Working owner system:

- BANISH already runs deterministic world-building simulations with RALLY
  `RunSeed`, `ActorTrace`, percentage helpers, and neutral evidence records.
- BANISH owns settlement rules, variants, profiles, thresholds, findings, CLI
  language, and playable-slice policy.

Missing shared capability:

- SCENARIUM owns stricter versioned runs, directional metrics, findings,
  comparisons, provenance, and reference-closed evidence packets.
- RALLY still carries duplicate neutral evidence definitions used by BANISH.

Proposed result:

- retain RALLY `RunSeed`, `ActorTrace`, and game-mechanics helpers;
- replace BANISH use of RALLY `SimulationRun`, `SimulationMetric`,
  `ComparisonDelta`, `ComparisonReport`, `ValidationFinding`, and
  `ValidationReport` with SCENARIUM records;
- preserve existing BANISH commands and text output;
- add no BANISH policy, game mechanics, or RUNE descriptors to SCENARIUM.

## Source audit

BANISH currently uses the six migratable RALLY evidence families across 18
simulation result types and 18 validation-report construction sites. Comparison
construction is centralized in `src/support/report.rs`, while run, metric, and
finding construction is concentrated in `src/support/sim.rs`.

The narrowest coherent owner slice is First Winter:

- `SettlementResult` in `src/types.rs`;
- `simulate_settlement` and `simulate_batch` in `src/support/sim.rs`;
- `compare_to_baseline` and `compare_profile_to_baseline` in
  `src/support/report.rs`;
- the First Winter CLI paths in `src/main.rs`.

An additive projection is rejected because it removes no production type use.
Replacing only metrics is also rejected because it leaves two parallel evidence
models in one result.

## Contract gap

SCENARIUM `Finding` exposes `severity()` but not `code()`, `location()`, or
`message()`. BANISH prints those fields as part of its established CLI evidence
contract. A direct migration would otherwise require JSON re-parsing, duplicate
BANISH finding storage, or loss of output.

The only admissible SCENARIUM API prerequisite is read-only accessors for those
three already-persisted fields. This does not change `scenarium.v1` and must be
covered by existing finding round-trip tests.

No other SCENARIUM API expansion is admitted by this review.

## First Winter slice

The implementation slice must:

1. preserve the current RALLY-derived random sequence by constructing
   `RunSeed` from the legacy run identity;
2. store one SCENARIUM `RunRecord` instead of RALLY run, metric, and validation
   evidence records;
3. preserve all current metric names and finding codes;
4. use explicit higher/lower metric directions for both First Winter comparison
   paths;
5. preserve accepted, warning, and error CLI output;
6. add one retained deterministic fixture and one invalid-evidence test;
7. record production LOC added and removed;
8. stop if evidence glue is not reduced or if BANISH policy must move upstream.

Success authorizes migration of the remaining BANISH streams one family at a
time. It does not authorize immediate deletion of the RALLY definitions; those
remain until every recorded RALLY consumer has migrated or pinned its rollback
revision.

## Role review

| Role | Decision | Finding |
|---|---|---|
| World-Building Systems Designer | pass | Settlement rules, variants, profiles, thresholds, and finding language remain BANISH-owned. |
| Simulation Evidence Auditor | conditional pass | SCENARIUM strengthens metric direction and invalid-evidence behavior, but deterministic and CLI parity must be retained. |
| Playable Slice Producer | pass with limit | Evidence migration must not expand launcher or player-facing machinery. |
| Shared Kernel Boundary Engineer | conditional pass | Keep RALLY mechanics; replace only its duplicate neutral evidence records. Add only missing read-only `Finding` accessors upstream. |
| Originality & Provenance Reviewer | pass | The migration introduces no external content, names, assets, or commercial-game rules. |
| Skeptical Game Director | conditional pass | A dual-write is rejected. Continue only if the First Winter slice records measurable simplification. |
| Evidence Contract Editor | blocked pending accessor | Existing finding code, location, and message output cannot be preserved through the current SCENARIUM API. |
| Product Narrative Editor | pass | The migration supports the existing First Winter product story and adds no new product claim. |
| World-Builder Player | pass | No player rule or consequence changes are proposed. |
| Gameplay Programmer | conditional pass | RALLY RNG identity, rollback pins, and save/replay independence must remain explicit. |
| Future Agent | pass | Scope, prerequisite, deletion target, stop gate, and affected files are named here. |

## Rollback

Rollback restores the last passing BANISH RALLY revision and removes the
SCENARIUM dependency. Historical output and fixtures are not rewritten.

## Stop gate

Stop the migration if any of the following occurs:

- First Winter needs parallel RALLY and SCENARIUM evidence records;
- output parity requires parsing SCENARIUM JSON back into BANISH structures;
- SCENARIUM must learn settlement or game policy;
- production evidence glue does not decrease;
- deterministic sequences or established CLI fields change.
