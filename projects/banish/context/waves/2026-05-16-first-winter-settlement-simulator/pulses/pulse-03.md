# Pulse 03 - Corpus 50

## Goal

Move BANISH from a five-reference rubric into a 50-game video/world-builder
analysis corpus and start creating original designs from the gaps.

## Work

- Add `data/world-builder-corpus.csv` with 50 reviewed games.
- Add `docs/corpus-50.md` as the readable summary.
- Add `docs/original-designs.md` with 10 original BANISH design seeds.
- Update README and product plan to make the corpus/design loop visible.

## Boundary

The corpus records public source URLs, pressure scores, profile assignments, and
BANISH simulator lessons. It does not copy commercial rules, event text, UI,
maps, balance tables, or assets.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --seed first-winter-smoke --compare-profiles --runs 24 --years 5
```
