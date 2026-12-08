# CANON Ash Vale Scenario

Status: scenario sketch  
Scenario: Ash Vale: Last Road Before Winter  
Canon fixture: `repos\knowledge-systems\canon\fixtures\consumers\banish-ash-vale.json`

## Goal

Use CANON to keep BANISH scenario identity stable while PORTO, CERES, and RLINE
contribute different evidence layers. CANON does not make the mechanics. It names
the durable entities and continuity events so later prototypes can refer to the
same place, facility, and scenario without drift.

## Canonical scenario identity

| Canon id | BANISH meaning | Owning system boundary |
|---|---|---|
| `scenario:banish:ash-vale-last-road-before-winter` | Scenario identity for the Ash Vale winter-route pressure slice. | BANISH owns scenario mechanics and player-facing outcomes. |
| `place:porto:ash-vale:riverford` | Market town / regional access anchor. | PORTO owns place and access evidence. |
| `place:porto:ash-vale:hillkiln` | Upland village / fragile industry site. | PORTO owns place and access evidence. |
| `facility:ceres:shared-forge` | Shared forge as the canonical facility reference. | CERES owns economic viability; RLINE owns generic facility shape. |
| `concept:banish:legible-loss` | The design promise that losses teach what changed. | BANISH owns game-design interpretation. |

## Continuity event

`event:banish:ash-vale-forge-winter-choice` records the first canonical scenario
decision:

> BANISH tests whether the shared forge remains at Hillkiln, moves toward
> Riverford, or fails as winter route reliability degrades.

The event connects the scenario, Hillkiln, Riverford, the shared forge, and
legible loss. This lets future prototypes, save files, playtest reports, or
PORTO/CERES packets cite the same scenario decision.

## Playable pressure

The player is not choosing a best abstract build order. The player is choosing
which identity survives the winter:

1. Keep the forge at **Hillkiln** and accept fragile customer reach.
2. Move forge work toward **Riverford** and accept dependence on imported stock.
3. Split maintenance labor and risk losing road reliability and repair capacity.

CANON keeps those choices attached to stable ids. BANISH remains free to change
the mechanics, pacing, UI, and failure states while preserving continuity across
iterations.

## Validation

```powershell
git grep -n "scenario:banish:ash-vale-last-road-before-winter" -- docs\canon-ash-vale-scenario.md
```
