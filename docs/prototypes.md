# BANISH Prototypes

BANISH has moved from stream discovery into concrete prototype tracks.

## Active prototypes

| Prototype | CLI | Core question | Current signal |
|---|---|---|---|
| Pilgrim Engine | `--stream pilgrim` | What should a moving settlement pack, anchor, salvage, or abandon across migrations? | `balanced-pilgrim` improves identity, cargo, strain, abandonment, and permanence together. |
| The Last Market Day | `--stream market` | How should periodic distribution prevent hidden shortages, rumors, hoarding, and trust collapse? | `market-commons` improves service, shortage visibility, rumors, hoarding, and trust together. |

## Commands

```powershell
cargo run --quiet -- --stream pilgrim --seed pilgrim-smoke --compare-policies --runs 24 --migrations 6
cargo run --quiet -- --stream market --seed market-smoke --compare-policies --runs 24 --seasons 8
```

## Pilgrim Engine interpretation

Pilgrim Engine should not be a normal town that occasionally changes maps. The
prototype signal says its identity needs three linked forms:

- **Packed identity:** mobile structures and supplies that preserve continuity.
- **Anchored identity:** permanent places that make prior settlements matter.
- **Salvaged identity:** recoverable loss that keeps abandonment strategic
  instead of purely punitive.

The first strong policy is `balanced-pilgrim`, which keeps all three forms in
tension without letting migration strain dominate the loop.

## Last Market Day interpretation

The Last Market Day should not be a generic stockpile optimizer. The prototype
signal says the market loop needs three coupled pressures:

- **Cadence:** how often households can actually access distribution.
- **Visibility:** whether shortages are seen before they become private crisis.
- **Legitimacy:** whether trust survives rumors and hoarding.

The first strong policy is `market-commons`, which combines cadence,
transparency, ration fairness, and rumor control. `weekly-stalls` and
`ration-tokens` help distribution, but they do not rebuild trust enough on their
own.
