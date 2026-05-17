# BANISH Prototypes

BANISH has moved from stream discovery into the first prototype track.

## Active prototype

| Prototype | CLI | Core question | Current signal |
|---|---|---|---|
| Pilgrim Engine | `--stream pilgrim` | What should a moving settlement pack, anchor, salvage, or abandon across migrations? | `balanced-pilgrim` improves identity, cargo, strain, abandonment, and permanence together. |

## Command

```powershell
cargo run --quiet -- --stream pilgrim --seed pilgrim-smoke --compare-policies --runs 24 --migrations 6
```

## Interpretation

Pilgrim Engine should not be a normal town that occasionally changes maps. The
prototype signal says its identity needs three linked forms:

- **Packed identity:** mobile structures and supplies that preserve continuity.
- **Anchored identity:** permanent places that make prior settlements matter.
- **Salvaged identity:** recoverable loss that keeps abandonment strategic
  instead of purely punitive.

The first strong policy is `balanced-pilgrim`, which keeps all three forms in
tension without letting migration strain dominate the loop.
