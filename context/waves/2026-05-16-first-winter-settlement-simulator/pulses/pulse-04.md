# Pulse 04 - Evolved Categories

## Goal

Persist the answer to: what is the rubric telling us, and what categories has
BANISH evolved?

## Result

The 50-game corpus splits by pressure engine rather than theme:

- Deep Fortress / Logistics Machine
- Exile Village / Frontier Survival
- Society Survival
- Story Colony
- Storm Cycle / Run Settlement

## Decision

BANISH should become multiple simulator streams:

1. First Winter as the material survival control model.
2. Household Stability as the next simulator.
3. Logistics Flow after Household Stability.
4. Storm Cycle after the durable-town streams are grounded.
5. Story Colony after household/group state exists.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --seed first-winter-smoke --compare-profiles --runs 24 --years 5
```
