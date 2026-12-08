# Pulse 20 - Stream Mixing Matrix

## Goal

Turn the completed prototype set into a reusable design palette so future games
can choose focused stream clusters instead of inheriting every BANISH system.

## Work

- Add `docs/stream-mixing-matrix.md`.
- Classify possible game directions by core, support, and avoid/defer streams.
- Group streams into families: movement and campaign, civic legitimacy,
  visibility and warning, environmental debt, infrastructure as map, and
  character continuity.
- Identify first playable spine candidates: Pilgrim Loss, Civic Scarcity,
  Disaster Commons, and Living Infrastructure.

## Decision

The current recommendation is **Pilgrim Loss** as the first playable BANISH
spine: Pilgrim Engine + Storm Cycle + Legible Loss. It has the clearest campaign
identity and avoids diluting the prototype set into an everything-simulator.

Other stream mixes should remain available as separate game directions or
expansion tracks.

## Validation

```powershell
git --no-pager diff --check
```
