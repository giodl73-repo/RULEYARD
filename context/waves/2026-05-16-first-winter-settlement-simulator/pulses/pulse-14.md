# Pulse 14 - Orchard Law Prototype

## Goal

Promote Orchard Law into a civic-memory prototype that tests whether laws become
stronger when they are attached to long-lived public food sources.

## Work

- Add `--stream orchard` and `--stream orchard-law`.
- Model orchard maturity, law legitimacy, food yield, repeal cost, civic memory,
  and blight.
- Compare `baseline`, `quick-decrees`, `deep-roots`, `harvest-charter`, and
  `living-law`.
- Wire Orchard Law into `--stream loss` so remembered loss includes place-bound
  law, while wasted loss includes blight.

## Early signal

`living-law` is the strongest memory policy: it improves maturity, legitimacy,
food yield, repeal cost, civic memory, and blight relative to baseline. The
legible-loss synthesis now reads the tradeoff: remembered loss rises slightly,
but orchard blight raises wasted loss, dropping the total score from 95.1 to
91.3. That is a useful design pressure because memory now carries ecological
debt instead of behaving like a free permanent upgrade.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream orchard --seed orchard-smoke --compare-policies --runs 24 --years 10
cargo run --quiet -- --stream loss --seed loss-smoke --runs 24
```
