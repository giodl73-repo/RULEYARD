# Foundation and pilot intake

| Step | Status | Evidence |
| --- | --- | --- |
| Establish governance | Foundation | Review panel, project intake, play evidence, and shared code contracts |
| Import AMAZE | Verified for native play | Exact imported tree, original history, fresh-checkout test suite |
| Import TIGRIS | Verified for native play | Exact imported tree, original history, fresh-checkout test suite |
| Compare pilot evidence | Verified | Both real native hosts record a refused action, recovery, and identical repeated replay evidence |
| Import remaining games and shared components | Verified | Eight further imports retained exact source trees, ancestry, and locked build paths |

Foundation check from the repository root is `python tools/validate_foundation.py`. Before a checkpoint, run `git diff --check`. Keep observed test and playtest evidence with the relevant project or wave.

[Pilot imports and verification](pilot-imports.md) · [Full workspace migration](migration.md)

## Active browser releases

CERES, HUNT, PARLOR, TIGRIS build from the exact imported trees under RULEYARD Pages.
The original and active URLs passed live browser checks with matching sample downloads.
Use the [project index](../../../projects/README.md) for the active workbenches.

## Catalog membership validation

On base 7bc066f9819135b0227e9cea6459c4669dd80fec, the host enabled CHARTER structural membership
validation. The Rust CLI reported passing membership for all
7 projects. The host-owned acceptance entries point
to the project entry points and carry task and recovery expectations.
Project runtime and readiness evidence remain pending in the new records.

## CHARTER workbench acceptance pilot

On RULEYARD base `3fe9489`, the [integration contract](../../../PROJECT_INTEGRATION.md#workbench-acceptance)
defines release evidence for playable tasks, scenario runs, and source-only
checks. The [HUNT record](../../../projects/acceptance/hunt.md) retains the
native WAVELENGTH batch and live planner's invalid-count refusal and exact
export recovery. The browser provenance matched the checked-out project
tree. All seven projects passed native CHARTER membership and launcher
catalog parity.

## TIGRIS hosted qualification

RULEYARD #1 strengthened TIGRIS's native checkpoint replay test. The Pages
job now runs that test on the reviewed RULEYARD-owned tree while retaining
the archived source pin and corresponding source replay for the published
browser package. The checkpoint test passed locally with Rust 1.95.0.

PARLOR's public runner still needs authorized access to the private FERRIS
fixture at its pinned revision. The native verification passed before that
fixture fetch. The FERRIS check remains a required part of qualification.

RULEYARD Pages uses the `FERRIS_READ_TOKEN` Actions secret for a PARLOR-only
checkout of the exact FERRIS revision. The repository owner provisions
read access to FERRIS. Checkout does not persist credentials, and the
fixture checkout is outside the public Pages artifact path. The existing
PARLOR verifier checks the revision, checkout cleanliness, and consumer
results. Without authorized access, the job reports the missing dependency.

## Repository acceptance evidence

The [RULEYARD acceptance record](../../../ACCEPTANCE.md) ties HUNT's browser
validation and exact recovery to its deployed source. At base `841eb4f6`,
the locked WAVELENGTH batch returned 36 runs and a 215-minute p95.

## HUNT launcher readiness

HUNT completes a fixed one-run synthetic forecast before reporting engine
readiness. The probe leaves the editor and exports alone. Fatal engine
failure reports an error, while a refused run count preserves readiness
and disables stale exports. The embedded check verifies retry and the
byte-identical request and report after correction.

## QUEST native session acceptance

The [QUEST acceptance record](../../../projects/acceptance/quest.md) records
the documented adventure startup, the unsupported command rejection, and the
unchanged status on retry at the exact imported project tree.

## AMAZE and BANISH native archive replays

At `58a6cc47`, [AMAZE](../../../projects/acceptance/amaze.md) rejected
an out-of-sequence breaker command and revealed the breaker sequence after
sorting the postcards. [BANISH](../../../projects/acceptance/banish.md)
reproduced the First Winter seed. A malformed run count silently fell back
to the default. BANISH now rejects malformed or missing run counts before
starting a simulation. The valid single-run and batch outputs matched the
baseline, and all nine locked tests passed.

## Project acceptance replay

At RULEYARD `5357b811`, the live CERES, PARLOR, and TIGRIS workflows
passed at mobile and desktop widths. CERES recovered identical native
comparison outputs after a missing input. PARLOR's native FEN proof
passed. TIGRIS reproduced the seeded result and passed all five
AI-opponent tests. Its simulator accepts a malformed player count and
uses a fallback, which remains an open CLI finding. The native AMAZE,
BANISH, and QUEST evidence matches the retained project trees. The
CHARTER audit cleared all 25 missing items and all seven membership
checks passed.

## TIGRIS simulator player-count validation

The native tree `802adc84b42d837057a7ff14008c8c6cab43637e` rejects
invalid explicit counts before simulation. Six refusal cases passed for
Parliament and UPSTAGE. Eight valid invocations matched their pre-change
output bytes. Pages qualifies the exact reviewed native tree separately
from the archived browser release.

## CERES and BANISH review metadata

At base `6da2557e`, nine CERES and eleven BANISH role cards were missing
CHARTER metadata. CERES slugs follow the existing role names and retain
the panel and editorial tiers. BANISH uses the titles and paths listed
in its role index. Existing review criteria remain intact.

Locked native tests passed for both projects. The RULEYARD foundation
check verified 55 links and two play evidence fixtures. CHARTER reports
zero findings across the seven registered games.

CERES Pages qualifies the exact reviewed RULEYARD project tree while
building and replaying the published archive from its existing release
pin. The release tree matches the base project tree, and the reviewed
tree differs by exactly the nine role cards.

## Shared crate roles

On RULEYARD 4f190bd, declare roles for COURT, RALLY, RACKET and MUDDLE.
COURT owns experience contracts. RALLY validates play evidence and RACKET
translates snapshots into frame plans. MUDDLE's window and Macroquad packages
own runtime entry points. The CLI package also provides a library those
hosts consume, so its implementation role retains that dependency evidence.

The four shared workspaces have no undeclared roles. COURT, RALLY, and
RACKET pass BICK enforcement. MUDDLE now reports seven disallowed edges,
down from seventeen, with its Cargo graph unchanged. The remaining edges
come from the CLI and host adapters calling peer implementations.

The locked workspace suites passed 133 tests across the four workspaces.
RULEYARD foundation validation checked 55 local links and both play
evidence fixtures. Hosted checks are pending.

## Project and browser crate roles

At RULEYARD 5f8adef, declare the 24 remaining roles in the root
BICK discovery sidecar. Browser and native control entry points are binaries.
Game logic and simulator libraries remain implementations. PARLOR
core owns the shared Game and Perft interfaces and evidence records,
so its four game implementations depend on a contract.

BICK discovery enforcement passed all 23 workspaces, with no manifest
exclusions. Cross-workspace role comparison matched 16 normal path
edges and found no role conflicts. The foundation validator checked
55 links and both synthetic play fixtures. PARLOR passed 33 locked
offline tests. The first hosted run rejected per-workspace sidecars
because five qualification jobs verify exact release trees. The
repository-root sidecar keeps both imported source trees identical
to the base, including Cargo manifests, lockfiles, and release pins.
Run discovery from the repository root with CHARTER's discovery
sidecar support.
