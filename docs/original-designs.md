# BANISH Original Design Seeds

These are original BANISH concepts derived from the 50-game corpus gaps. They
are not implementations yet; each is a simulator hypothesis with a validation
target.

## Design 001 - Hearthline

**Premise:** A cold-climate settlement survives by maintaining a continuous
"hearth line" of heated public rooms between homes, workshops, and food stores.

**Core pressure:** Heat is not a radius; it is a connected civic network.

**Simulator target:** Active as `--stream hearthline`; tests whether connected
homes, heated public rooms, fuel buffers, travel exposure, civic warmth, and
cold breaks make warmth a civic network.

## Design 002 - Lowland Bell

**Premise:** A floodplain town grows around bells that warn districts to move
goods, livestock, and people before seasonal water rises.

**Core pressure:** Warning time and evacuation capacity matter more than walling
off the environment.

**Simulator target:** Active as `--stream lowland`; tests whether warning lead,
evacuation capacity, mobile stockpiles, goods saved, flood loss, and recovery
memory can make floodplain loss partially recoverable.

## Design 003 - The Common Granary

**Premise:** Several hamlets share one central granary, but each hamlet can
withhold labor or food if trust falls.

**Core pressure:** Food logistics and political legitimacy are the same system.

**Simulator target:** Active Common Granary prototype with shared storage,
hamlet contribution, withdrawal pressure, free-riding, spoilage, and trust.

## Design 004 - Rootwater

**Premise:** A tree-root city survives drought by choosing which roots become
housing, water conduits, farms, or roads.

**Core pressure:** The map is alive; infrastructure choices change future
terrain.

**Simulator target:** Active as `--stream rootwater`; tests whether water roots,
farm roots, road roots, housing canopy, terrain health, overgrowth, and drought
breaks can co-evolve as living infrastructure.

## Design 005 - Salt Year

**Premise:** Coastal fields become more productive after storms but also become
salted and unusable if overexposed.

**Core pressure:** The same disaster is both resource and debt.

**Simulator target:** Active as `--stream salt`; tests whether storm yield, salt
exposure, field fertility, drainage labor, seed reserve, and recovery memory can
make disaster both resource and debt.

## Design 006 - Lantern Census

**Premise:** Citizens are only counted if their household lanterns stay lit
through winter; unlit households become invisible to planners and services.

**Core pressure:** Information failure precedes material failure.

**Simulator target:** Active Lantern Census prototype with visibility, lantern
uptime, census accuracy, missed services, and trust.

## Design 007 - Pilgrim Engine

**Premise:** A moving settlement must decide which buildings are permanent,
which are packed, and which are abandoned before each migration.

**Core pressure:** Settlement identity persists while the map changes.

**Simulator target:** Active Pilgrim Engine prototype with migration decisions,
packed/permanent/abandoned structure pressure, identity, cargo, and strain.

## Design 008 - Orchard Law

**Premise:** Every law is attached to a public orchard. A law becomes stronger
as the orchard matures, but cutting it down removes both food and legitimacy.

**Core pressure:** Governance is spatial and ecological.

**Simulator target:** Active as `--stream orchard`; tests whether public orchards
can bind law legitimacy, food yield, repeal cost, blight, and civic memory.

## Design 009 - Blacksoil Compact

**Premise:** Mining enriches the town but slowly poisons farmland unless
citizens vote to rotate labor into remediation work.

**Core pressure:** Prosperity creates a future food crisis unless social
coordination succeeds.

**Simulator target:** Active as `--stream blacksoil`; tests whether mining
surplus, soil toxicity, remediation votes, compact trust, and food debt can stay
legible together.

## Design 010 - The Last Market Day

**Premise:** The settlement has one market day per season; missed trades create
rumors, hoarding, and hidden household shortages.

**Core pressure:** Distribution cadence is more important than total stock.

**Simulator target:** Active Last Market Day prototype with periodic
distribution, hidden shortages, rumors, hoarding, and trust.

## Design 011 - Reading the Runes: World's End

**Premise:** Rival institutes investigate the Great Pyramid and other monuments,
connect incomplete evidence into competing catastrophe theories, and prepare
settlements before the hidden causal history repeats.

**Core pressure:** A specific theory enables high-leverage preparation, but every
untested shared premise can make several defenses fail together.

**Simulator target:** Candidate wave only. Test generated causal histories,
derived clues, evidence provenance, theory revision, preparation regret, and
legible loss before promotion to an active stream. See
[`reading-the-runes-worlds-end.md`](reading-the-runes-worlds-end.md).

## Design gaps these cover

| Gap | Covered by |
|---|---|
| Social stability tied to physical infrastructure | Hearthline, Common Granary, Orchard Law |
| Connected survival infrastructure | Hearthline |
| Environmental risk as delayed debt | Salt Year, Blacksoil Compact |
| Prosperity as repair obligation | Blacksoil Compact |
| Disaster warning as recovery | Lowland Bell |
| Information/observability as a survival pressure | Lantern Census, Last Market Day |
| Moving or repeated settlements | Pilgrim Engine |
| Living terrain / infrastructure co-evolution | Rootwater |
| Causal uncertainty before catastrophe | Reading the Runes: World's End |

## Prototype selector

The active selector compares these design seeds against the five simulator
streams: First Winter, Household Stability, Logistics Flow, Storm Cycle, and
Story Colony.

```powershell
cargo run --quiet -- --stream prototype --seed prototype-smoke --runs 24
```

Current ranking:

| Rank | Design | Strongest stream | Signal policy |
|---|---|---|---|
| 1 | Pilgrim Engine | Storm Cycle | `pilgrim-engine` |
| 2 | The Last Market Day | Logistics Flow | `maintenance-first` |
| 3 | The Common Granary | Household Stability | `common-granary` |
| 4 | Lantern Census | Story Colony | `chronicle-keepers` |

Decision: move **Pilgrim Engine** toward the first prototype because the
repeated-settlement stream has the cleanest current signal and gives BANISH a
distinct campaign-loop identity.

## Active prototype: Pilgrim Engine

```powershell
cargo run --quiet -- --stream pilgrim --seed pilgrim-smoke --compare-policies --runs 24 --migrations 6
```

Current policy signal:

| Policy | Signal |
|---|---|
| `balanced-pilgrim` | Improves identity, cargo, strain, abandonment, and permanence together. |
| `pack-light` | Reduces strain and protects cargo, but weakens permanence and settlement identity. |
| `anchor-shrines` | Builds permanence and identity, but migration strain becomes too high. |
| `salvage-caravan` | Builds cargo through recovery, but does not protect identity or permanence enough. |

Prototype conclusion: **Pilgrim Engine** should become a moving-settlement
design where the central choice is not "keep or lose buildings"; it is how much
identity lives in packed structures, anchored places, and recoverable salvage.

## Active prototype: The Last Market Day

```powershell
cargo run --quiet -- --stream market --seed market-smoke --compare-policies --runs 24 --seasons 8
```

Current policy signal:

| Policy | Signal |
|---|---|
| `market-commons` | Improves service, hidden shortages, rumors, hoarding, and trust together. |
| `weekly-stalls` | Strongly improves service cadence, but trust remains fragile. |
| `ration-tokens` | Reduces hidden shortages and hoarding, but does not rebuild legitimacy enough. |
| `public-ledger` | Improves transparency, but cadence remains too weak. |

Prototype conclusion: **The Last Market Day** should become a distribution game
where missed market cadence creates invisible household state before visible
collapse.

## Active prototype: The Common Granary

```powershell
cargo run --quiet -- --stream granary --seed granary-smoke --compare-policies --runs 24 --seasons 8
```

Current policy signal:

| Policy | Signal |
|---|---|
| `common-covenant` | Maximizes shared store, trust, contribution, withdrawal control, and free-riding control, but creates spoilage. |
| `open-ledger` | Strong trust and free-riding control without the spoilage tradeoff. |
| `labor-tithe` | Produces strong contribution but creates free-riding pressure. |
| `local-bins` | Reduces free-riding slightly, but fails the shared legitimacy loop. |

Prototype conclusion: **The Common Granary** should become a political logistics
game where the strongest food policy may still be wrong if it creates invisible
waste or makes abundance too easy.
