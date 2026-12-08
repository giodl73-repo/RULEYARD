# Pulse 55 - Corpus 60 Calibration

## Goal

Extend the BANISH world-builder corpus from 50 to 60 reviewed games with a
targeted calibration pass before deciding whether a broad 100-game pass is
worthwhile.

## Research question

Do 10 targeted additional games expose a new pressure family, or do they
reinforce the existing gaps around moving settlements, legible loss, social
legitimacy, observability, environmental debt, and infrastructure-as-map?

## Work

- Add BANISH-051 through BANISH-060 to
  `data/world-builder-corpus.csv`.
- Add `docs/corpus-60.md` with source URLs, updated distribution, findings, and
  recommendations.
- Update README, product plan, and wave index to make the 60-game calibration
  discoverable.

## Decision

The calibration reinforces the current five-profile map and the Pilgrim Loss
direction. BANISH should not broaden to 100 games yet; it should keep building
the first playable spine unless a future targeted pass finds a new pressure
family.

## Validation

```powershell
$rows = Import-Csv data\world-builder-corpus.csv
$rows.Count
$rows | Group-Object primary_profile
cargo test --quiet
```

