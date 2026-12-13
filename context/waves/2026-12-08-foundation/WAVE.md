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
