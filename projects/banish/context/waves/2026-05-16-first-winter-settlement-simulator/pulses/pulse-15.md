# Pulse 15 - Blacksoil Compact Prototype

## Goal

Promote Blacksoil Compact into an industrial-debt prototype that tests whether
mining prosperity remains playable when it creates delayed food loss unless the
community votes labor into remediation.

## Work

- Add `--stream blacksoil` and `--stream blacksoil-compact`.
- Model ore surplus, soil toxicity, farm yield, remediation labor, compact
  trust, food debt, and crisis years.
- Compare `baseline`, `deep-shafts`, `rotation-vote`, `slag-ledger`, and
  `blacksoil-compact`.
- Wire Blacksoil Compact into `--stream loss` so shared loss includes repair
  trust and wasted loss includes toxicity and food debt.

## Early signal

`blacksoil-compact` improves six of seven tracked dimensions: soil toxicity,
farm yield, remediation labor, compact trust, food debt, and crisis rate. It
does not improve ore surplus. That is the useful tradeoff: BANISH prosperity
should be strongest when it is repaired before it becomes future famine, not
when extraction is maximized.

The legible-loss synthesis rises to 95.7, with shared repair trust at 106.2 and
remembered loss at 92.7 while waste falls to 15.8.

## Validation

```powershell
cargo test --quiet
cargo run --quiet -- --stream blacksoil --seed blacksoil-smoke --compare-policies --runs 24 --years 12
cargo run --quiet -- --stream loss --seed loss-smoke --runs 24
```
