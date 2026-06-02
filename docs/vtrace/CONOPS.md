# AMAZE CONOPS

## Scope

Repo: AMAZE

VTRACE stage: CONOPS

Baseline date: 2026-06-01

This CONOPS describes how AMAZE users move an escape-room concept from seed to
evidence-backed promotion while preserving physical safety, reset operations,
build economics, and shared-engine boundaries.

## Operational Scenarios

| Scenario ID | Actor | Trigger | Nominal Flow | Degraded / Failure Flow | Evidence Output |
|---|---|---|---|---|---|
| CON-AMZ-001 | Puzzle designer | A room or puzzle idea enters the hopper. | Draft room surfaces, map puzzle phases, run beat simulation, score surprise and aha quality. | If puzzle flow is search-heavy, unsafe, or timing-brittle, keep the room in draft and record blockers. | Room folder updates, puzzle graph, simulation notes, rubric score. |
| CON-AMZ-002 | Builder / venue steward | A room approaches prototype or field build. | Review BOM, sourcing, durability, mechanism reliability, reset plan, safety controls, and accessibility constraints. | If build, egress, reset, or safety proof is missing, block promotion before playtest. | BOM rows, build economics review, safety/reset gates. |
| CON-AMZ-003 | Operator / playtest facilitator | A team simulation or playtest is requested. | Select team archetype, behavior probes, session duration, run harness simulation or record playtest, score outcomes. | If hint burden, reset time, or stuck-state risk exceeds threshold, return to design revision. | Simulation transcript, timing profile, hint/reset metrics, scored rubric. |
| CON-AMZ-004 | Shared-engine adapter maintainer | MUDDLE or COURT needs a product-owned escape-room fixture. | Export Silverstream or Prism Vault surface, host, checkpoint, or COURT validation packet while AMAZE owns room rules. | If renderer/client code needs puzzle semantics, reject the boundary and add adapter requirements. | MUDDLE host/surface output, COURT snapshot/validation packet, adapter diagnostics. |

## Operating Modes

| Mode | Purpose | Entry Condition | Exit Condition |
|---|---|---|---|
| Design draft | Shape room idea and puzzle graph. | New concept or failed promotion gate. | Room has coherent surfaces and next simulation target. |
| Simulation | Exercise player/team behavior before build. | Puzzle graph and timing assumptions exist. | Simulation evidence supports promote, revise, or block. |
| Build readiness | Prove physical feasibility. | Prototype candidate has puzzle and spatial evidence. | BOM, durability, reset, safety, and accessibility gates pass. |
| Adapter fixture | Support shared runtime validation. | Room has stable product-owned state/commands. | MUDDLE/COURT fixture is validated without transferring rules. |

## Role Review Summary

Role lenses applied from `.roles/`: safety governance, build readiness,
BOM/durability, reset operations, throughput/hinting, simulation evidence,
puzzle craft, spatial flow, and template contract stewardship.

Findings:

| Role | Finding | Disposition |
|---|---|---|
| Safety Governance Steward | CONOPS must block promotion before playtest when safety evidence is missing. | Addressed in CON-AMZ-002. |
| Reset Ops Reviewer | Operator reset and hint burden need degraded flows, not just nominal play. | Addressed in CON-AMZ-003. |
| Puzzle Craft | Puzzle hopper flow must distinguish aha quality from search friction. | Addressed in CON-AMZ-001. |
| Adapter Boundary | Shared runtime fixtures need a product-rule boundary scenario. | Addressed in CON-AMZ-004. |

Fixed-point decision:

No critical or major actionable findings remain for the CONOPS stage. Exact
requirement IDs, validation command levels, interface rows, and work packages
are deferred to later VTRACE stages.
