# BANISH First Vertical Slice

The first playable BANISH vertical slice is **Pilgrim Loss**. It should prove one
focused loop before adding the rest of the prototype palette.

## Product promise

A moving settlement survives by deciding what to pack, what to anchor, what to
salvage, and what to abandon. Loss is not hidden failure; it becomes visible
campaign memory.

## Core loop

| Phase | Player verb | Required decision | Simulator source | Success signal |
|---|---|---|---|---|
| Prepare | Pack | Choose mobile structures, supplies, and memories before departure. | Pilgrim Engine | Cargo and identity rise without unsustainable strain. |
| Migrate | Move | Accept route strain and decide what cannot come. | Pilgrim Engine + Storm Cycle | Abandonment pressure stays strategic, not punitive. |
| Settle | Anchor | Choose what becomes permanent in the new place. | Pilgrim Engine | Permanence creates identity rather than locking the run. |
| Lose visibly | Read loss | See what was packed, shared, wasted, revealed, or remembered. | Legible Loss | Loss legibility remains high enough to inform next choices. |
| Carry forward | Continue | Convert prior settlement outcomes into reputation, carryover, and memory. | Storm Cycle | Campaign continuity rises across repeated settlements. |

## Required systems

| System | Minimum playable form | Not needed yet |
|---|---|---|
| Mobile inventory | A small set of packable structures/resources with identity and cargo values. | Full item economy or equipment trees. |
| Anchor sites | A few permanent-place choices that affect future settlements. | Large maps, zoning, or construction simulation. |
| Abandonment ledger | A clear list of what was left, salvaged, or remembered. | Full narrative generation. |
| Campaign carryover | Reputation/carryover/impatience values between settlement attempts. | Long campaign metaprogression. |
| Loss report | End-of-cycle summary using packed/shared/revealed/wasted/remembered language. | Full UI polish or analytics dashboards. |

## Explicit non-goals

- Do not include every prototype stream in the first playable slice.
- Do not add civic market/granary politics unless they directly support packing
  or carryover.
- Do not build an open-ended town builder before the migration loop works.
- Do not turn abandonment into a pure fail state.
- Do not require original art, maps, or real-time simulation yet.

## Acceptance gates

| Gate | Target |
|---|---|
| Spine score | `--stream pilgrim-loss --compare-policies` keeps `pilgrim-loss` above `90.0`. |
| Movement identity | Combined spine keeps movement identity above `85.0`. |
| Campaign continuity | Combined spine keeps campaign continuity above `85.0`. |
| Abandonment pressure | Combined spine keeps abandonment pressure below `25.0`. |
| Legible loss | Loss legibility stays above `90.0`. |
| Scope control | The playable slice uses three core streams or fewer. |

## Current measured signal

| Policy | Movement | Continuity | Legibility | Abandonment pressure | Spine score |
|---|---:|---:|---:|---:|---:|
| `baseline` | 74.3 | 13.7 | 98.4 | 59.4 | 56.7 |
| `migration-only` | 93.3 | 13.7 | 98.4 | 52.4 | 67.2 |
| `campaign-only` | 74.3 | 96.9 | 98.4 | 18.7 | 88.8 |
| `pilgrim-loss` | 93.3 | 96.9 | 98.4 | 11.7 | 94.4 |

## First playable state model

The contract now has a smallest runnable state model:

```powershell
cargo run --quiet -- --stream playable --seed slice-smoke
cargo run --quiet -- --stream playable --seed slice-smoke --pack memory-chest
```

The model runs one complete loop:

| Phase | Output |
|---|---|
| Prepare | Packs mobile structures and cargo while preserving identity. |
| Migrate | Applies route strain and leaves at least one visible loss. |
| Settle | Anchors structures at the new site and raises carryover. |
| Lose visibly | Reports packed, shared, wasted, and remembered values. |
| Carry forward | Banks memory and reputation for the next settlement. |

Current smoke result:

| Metric | Value |
|---|---:|
| Packed structures | 38 |
| Anchored structures | 33 |
| Abandoned structures | 1 |
| Carryover | 92 |
| Reputation | 82 |
| Memory | 138 |
| Playable readiness | 95.5 |

### Selectable prepare choices

The prepare phase is now the first interaction surface. Use `--pack` to choose
what kind of caravan leaves the old settlement:

| Pack choice | Intent | Tradeoff |
|---|---|---|
| `balanced` | Default caravan. | Keeps the original smoke profile. |
| `light-carts` | Move lighter. | Lower strain and smaller cargo/carryover. |
| `hearth-kit` | Preserve settlement identity. | More anchored structures and memory with moderate strain. |
| `memory-chest` | Preserve community memory. | Highest memory/readiness, less cargo than balanced. |
| `heavy-wagons` | Carry more material. | Highest cargo/carryover, more route strain. |

Current choice smoke results:

| Pack choice | Packed | Anchored | Abandoned | Carryover | Reputation | Memory | Readiness |
|---|---:|---:|---:|---:|---:|---:|---:|
| `light-carts` | 30 | 30 | 1 | 86 | 83 | 130 | 94.5 |
| `balanced` | 38 | 33 | 1 | 92 | 82 | 138 | 95.5 |
| `memory-chest` | 36 | 33 | 1 | 90 | 89 | 157 | 97.5 |
| `heavy-wagons` | 50 | 35 | 1 | 105 | 81 | 142 | 92.5 |

## Next implementation step

The next implementation should add a second decision point: after the pack choice
sets caravan posture, expose a migration route choice that changes strain,
abandonment, settlement anchoring, and visible-loss severity.
