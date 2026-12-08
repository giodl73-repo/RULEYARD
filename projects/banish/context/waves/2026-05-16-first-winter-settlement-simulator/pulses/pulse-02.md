# Pulse 02 - Rubric Profiles

## Goal

Start analyzing world-building games in BANISH by turning public genre patterns
into a rubric and simulator profiles.

## Work

- Add a cited world-builder rubric.
- Add high-level game-analysis notes for five reference patterns.
- Extend First Winter with abstract profiles:
  - `exile-village`
  - `society-survival`
  - `story-colony`
  - `deep-fortress`
  - `storm-cycle`
- Add `--profile` and `--compare-profiles` simulator modes.

## Boundary

Profiles are design-pressure models, not copies of commercial game rules,
tables, events, UI, maps, text, or balance data.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --seed first-winter-smoke --compare-variants --runs 24 --years 5
cargo run --quiet -- --seed first-winter-smoke --compare-profiles --runs 24 --years 5
```
