# Pulse 19 - Rootwater Prototype

## Goal

Promote Rootwater into a living-terrain prototype that tests whether water,
farms, roads, and housing can grow from the same root network without collapsing
future terrain.

## Work

- Add `--stream rootwater` and `--stream root`.
- Model water flow, farm yield, route capacity, housing canopy, terrain health,
  overgrowth, and drought breaks.
- Compare `baseline`, `deep-wells`, `terrace-roots`, `living-causeways`, and
  `rootwater`.
- Wire Rootwater into `--stream loss` so shared loss includes terrain health,
  wasted loss includes overgrowth and drought breaks, and remembered loss
  includes living-terrain recovery.

## Early signal

`rootwater` improves all seven tracked dimensions. It raises water, farms,
routes, housing, and terrain health while reducing overgrowth and drought-break
rate. Single-purpose policies reveal the design danger: deep wells improve water
but starve routes and terrain; terrace roots chase farming but collapse the
living network.

The legible-loss synthesis now scores 98.3, with waste falling to 6.9 because
overgrowth and drought breaks become visible infrastructure tradeoffs.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream rootwater --seed rootwater-smoke --compare-policies --runs 24 --seasons 10
cargo run --quiet -- --stream loss --seed loss-smoke --runs 24
```
