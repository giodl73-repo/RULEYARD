# Pulse 18 - Hearthline Prototype

## Goal

Promote Hearthline into a connected-warmth prototype that tests whether winter
survival depends on heated public routes between homes, workshops, and food
stores.

## Work

- Add `--stream hearthline` and `--stream hearth`.
- Model connected homes, heated rooms, fuel buffer, travel exposure, civic
  warmth, and cold breaks.
- Compare `baseline`, `isolated-stoves`, `heated-halls`, `covered-ways`, and
  `hearthline`.
- Wire Hearthline into `--stream loss` so shared loss includes civic warmth,
  wasted loss includes travel exposure and cold breaks, and remembered loss
  includes the warmth network.

## Early signal

`hearthline` improves all six tracked dimensions: connection rate, heated rooms,
fuel buffer, travel exposure, civic warmth, and cold break rate. `isolated-stoves`
regresses because private heat does not create traversable public warmth.

The legible-loss synthesis now scores 97.4, with waste falling to 7.2 and
remembered civic warmth rising to 100.6. The useful design lesson is that warmth
is not a radius or household stat; it is a maintained path.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream hearthline --seed hearthline-smoke --compare-policies --runs 24 --winters 7
cargo run --quiet -- --stream loss --seed loss-smoke --runs 24
```
