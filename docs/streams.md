# BANISH Simulator Streams

BANISH now has four active simulator streams and one planned stream. Each
stream owns a different pressure engine from the 50-game rubric.

## Active streams

| Stream | CLI | Pressure engine | Current best signal |
|---|---|---|---|
| First Winter | `--stream first-winter` or default | Material survival: food, fuel, housing, seasons, collapse. | `storehouse-first` improves population and shortage pressure in the control profile. |
| Household Stability | `--stream household` | Society survival: trust, morale, class bias, labor burden, unrest. | `common-granary` is the strongest first policy because it improves trust, morale, unrest, and productivity together. |
| Logistics Flow | `--stream logistics` | Deep-fortress flow: storage, paths, carriers, services, spoilage, maintenance debt. | `maintenance-first` is the first strong logistics policy because hidden maintenance debt dominates service delivery. |
| Storm Cycle | `--stream storm` | Run settlement: repeated settlements, carryover, abandonment, campaign pressure. | `pilgrim-engine` is strongest because it turns abandonment pressure into carryover and reputation instead of a collapse spiral. |

## Planned streams

| Stream | Depends on | Purpose |
|---|---|---|
| Story Colony | Household Stability | Add individual/household events once group state exists. |

## Commands

```powershell
cargo test --quiet
cargo run --quiet -- --seed first-winter-smoke --compare-profiles --runs 24 --years 5
cargo run --quiet -- --stream household --seed household-smoke --compare-policies --runs 24 --seasons 8
cargo run --quiet -- --stream logistics --seed logistics-smoke --compare-policies --runs 24 --days 30
cargo run --quiet -- --stream storm --seed storm-smoke --compare-policies --runs 24 --cycles 5
```

## Current interpretation

First Winter proves the material loop. Household Stability shows that a
settlement can remain productive while trust collapses. Logistics Flow shows
that path/storage improvements help, but hidden maintenance debt can dominate
the whole system. Storm Cycle shows that repeated-settlement design is not just
"win or lose again"; the interesting question is what survives a run, what gets
cashed out, and whether abandonment becomes strategic or merely punitive.

The next product decision should be whether **The Common Granary** becomes the
first Household Stability prototype, **The Last Market Day** becomes the first
Logistics Flow prototype, or **Pilgrim Engine** becomes the first campaign-loop
prototype.
