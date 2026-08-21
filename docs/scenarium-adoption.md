# SCENARIUM Adoption Gate

## Decision

BANISH pressure testing is closed as **stop-value-exhausted**. The First Winter
replacement prototype preserved deterministic and CLI behavior, but it added
substantially more production evidence glue than it removed.

Do not merge the prototype, add a SCENARIUM dependency, or expand SCENARIUM from
this result. BANISH remains on RALLY's current evidence records.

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

## Contract gap found during the pressure test

SCENARIUM `Finding` exposes `severity()` but not `code()`, `location()`, or
`message()`. BANISH prints those fields as part of its established CLI evidence
contract. A direct migration would otherwise require JSON re-parsing, duplicate
BANISH finding storage, or loss of output.

The prototype added read-only accessors for those already-persisted fields and
the `RunRecord` findings collection on an isolated SCENARIUM branch. The accessors
were sufficient to preserve output without JSON re-parsing, but the BANISH
deletion gate still failed. They are therefore not justified for merge by this
adopter alone.

## First Winter slice attempted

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

The prototype:

- pinned the isolated SCENARIUM accessor revision;
- replaced First Winter run, metric, finding, validation, and comparison
  construction;
- retained RALLY `RunSeed`, `ActorTrace`, and the legacy run identity;
- produced byte-for-byte identical single-run, variant-comparison, and
  profile-comparison CLI output;
- added deterministic and non-finite-evidence tests.

The rejected prototype is retained at BANISH commit
`4363c65b4eeeaf9195297209bc9cf6deed519a3f` on
`evidence/scenarium-first-winter`. Its production-only diff, excluding Cargo
metadata and the two tests, is 362 lines added and 118 removed:

| File | Added | Removed |
|---|---:|---:|
| `src/main.rs` | 60 | 16 |
| `src/types.rs` | 4 | 5 |
| `src/support/misc.rs` | 21 | 5 |
| `src/support/report.rs` | 97 | 46 |
| `src/support/sim.rs` | 180 | 46 |

The prototype and dependency were removed from the active branch.

Reproduce the proof from clean worktrees with:

```powershell
$repo = (git rev-parse --show-toplevel)
$parent = Split-Path $repo -Parent
$baseline = Join-Path $parent "banish-scenarium-baseline"
$prototype = Join-Path $parent "banish-scenarium-prototype"

git fetch origin evidence/scenarium-first-winter
git worktree add --detach $baseline 2ae8f1790fed1065b5b6507a39c3bdcca7f568fc
git worktree add --detach $prototype 4363c65b4eeeaf9195297209bc9cf6deed519a3f

cargo test --manifest-path (Join-Path $prototype "Cargo.toml") --locked scenarium_tests

$cases = @{
  single = "--seed scenarium-smoke --years 5"
  variants = "--seed scenarium-smoke --years 5 --runs 24 --compare-variants"
  profiles = "--seed scenarium-smoke --years 5 --runs 24 --compare-profiles"
}

foreach ($case in $cases.GetEnumerator()) {
  $baselineOut = Join-Path $parent "$($case.Key)-baseline.txt"
  $prototypeOut = Join-Path $parent "$($case.Key)-prototype.txt"
  & $env:ComSpec /d /c "cargo run --quiet --manifest-path `"$baseline\Cargo.toml`" --bin banish -- $($case.Value) > `"$baselineOut`""
  & $env:ComSpec /d /c "cargo run --quiet --manifest-path `"$prototype\Cargo.toml`" --locked --bin banish -- $($case.Value) > `"$prototypeOut`""
  if ((Get-FileHash $baselineOut).Hash -ne (Get-FileHash $prototypeOut).Hash) {
    throw "$($case.Key) output differs"
  }
}
```

All three SHA-256 comparisons match.

## Role review

| Role | Decision | Finding |
|---|---|---|
| World-Building Systems Designer | pass | Settlement rules, variants, profiles, thresholds, and finding language remain BANISH-owned. |
| Simulation Evidence Auditor | pass | Deterministic and CLI parity were proven, including BANISH-local compatibility for RALLY comparison status semantics. |
| Playable Slice Producer | pass with limit | Evidence migration must not expand launcher or player-facing machinery. |
| Shared Kernel Boundary Engineer | stop | The bounded replacement needed more adapter construction than the duplicated First Winter evidence it removed. |
| Originality & Provenance Reviewer | pass | The migration introduces no external content, names, assets, or commercial-game rules. |
| Skeptical Game Director | stop | The deletion thesis failed; preserving the simpler existing RALLY path is the stronger product decision. |
| Evidence Contract Editor | pass | Accessor proof preserved finding and CLI fields, but does not outweigh the failed simplification gate. |
| Product Narrative Editor | pass | The migration supports the existing First Winter product story and adds no new product claim. |
| World-Builder Player | pass | No player rule or consequence changes are proposed. |
| Gameplay Programmer | stop | The prototype preserved RNG identity and output but increased migration surface across 18 result types spanning 15 simulator streams. |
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

## Outcome

The stop gate fired on production evidence glue. BANISH proves that SCENARIUM's
contract can represent First Winter evidence, but representation compatibility
is not sufficient reason to replace a working owner path.

Revisit only if multiple BANISH streams independently need SCENARIUM-native
packets and a shared BANISH-local adapter can produce net deletion. Do not
generalize from this prototype and do not add RUNE descriptors.
