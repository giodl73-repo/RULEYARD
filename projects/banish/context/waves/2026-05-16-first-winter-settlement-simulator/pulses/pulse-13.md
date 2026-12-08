# Pulse 13 - Lantern Census Prototype

## Goal

Promote Lantern Census into an observability prototype that strengthens the
revealed-loss axis of the BANISH thesis.

## Work

- Add `--stream lantern` and `--stream lantern-census`.
- Model household visibility, lantern uptime, census accuracy, missed services,
  and trust.
- Compare `baseline`, `oil-ration`, `census-walkers`, `signal-windows`, and
  `night-watch`.
- Wire Lantern Census into `--stream loss` so revealed and remembered losses use
  visibility evidence.

## Early signal

`night-watch` improves all five tracked dimensions: visibility, missed services,
lantern uptime, census accuracy, and trust. The legible-loss synthesis improves
from 91.5 to 95.1, with revealed loss rising to 92.4 and remembered loss rising
to 87.8.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream lantern --seed lantern-smoke --compare-policies --runs 24 --nights 12
cargo run --quiet -- --stream loss --seed loss-smoke --runs 24
```
