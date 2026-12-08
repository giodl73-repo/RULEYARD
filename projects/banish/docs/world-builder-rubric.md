# BANISH World-Builder Rubric

## Decision supported

This rubric supports BANISH's first analysis decision: which world-building
design dimensions should become simulator inputs before any interactive game
engine work begins.

## Source basis

The first pass uses public, high-level product descriptions only. It extracts
genre patterns, not copied rules, balance tables, UI layouts, maps, art, event
text, or named content.

| Reference | Public source | Design signal used |
|---|---|---|
| Banished | Shining Rock describes exiled travelers building a new village, managing workers/inventory, crafting, trading, winter/disaster survival, and a mix of hunting/gathering/farming for food: https://www.shiningrocksoftware.com/game/ | Local resource survival and village self-sufficiency. |
| Frostpunk | 11 bit studios describes Frostpunk as a "society survival game" about managing citizens and infrastructure as ruler of the last city on Earth: https://www.frostpunkgame.com/ | Central crisis, infrastructure survival, and social stability. |
| RimWorld | The Steam page describes a colony sim driven by an AI storyteller, colonist moods/needs/relationships, generated worlds, weather, fires, and raids: https://store.steampowered.com/app/294100/RimWorld/ | Event-story pressure and individual colonist state. |
| Dwarf Fortress | The Steam page emphasizes generated worlds, civilizations, personalities, fortress survival, starvation, madness, weather, geology, and detailed material/body systems: https://store.steampowered.com/app/975370/Dwarf_Fortress/ | Deep simulation texture and failure as discovery. |
| Against the Storm | The Steam page describes a roguelite city builder with networks of settlements, species needs, storms, biomes, modifiers, queen impatience, and meta-progression: https://store.steampowered.com/app/1336490/Against_the_Storm/ | Run-based settlement tempo and external countdown pressure. |

## Rubric axes

Score each axis 0-9. A score is not a quality rating; it is a pressure rating.

| Axis | Measures | First simulator proxy |
|---|---|---|
| Survival Pressure | How quickly basic needs can collapse the settlement. | `survival_rate`, `collapse_rate`, shortage deaths. |
| Resource Legibility | Whether players can understand which resource loop failed. | Separate food, wood/fuel, and housing metrics. |
| Logistics Friction | How much transport, storage, and work ordering matter. | `logistics_drag`, shortage years, blocked planner turns. |
| Environmental Hostility | How strongly weather/biome/events perturb a stable plan. | `fuel_volatility`, event years, winter penalty. |
| Population Individuality | Whether people are fungible labor or distinct agents. | Planned; currently abstracted as social/growth pressure. |
| Social Stability | Whether morale, law, fear, or trust becomes a survival system. | `stability`, social pressure, low-stability findings. |
| Event Story Pressure | Whether external incidents co-author the run. | `event_pressure`, event year rate. |
| Settlement Tempo | Whether the design rewards one durable town or repeated starts. | Compare five-year survival versus profile pressure. |
| Failure Texture | Whether failure teaches what to change next. | Validation findings plus comparison reports. |
| Meta-Progression Fit | Whether a run feeds a larger campaign layer. | Planned; out of scope for First Winter. |

## Initial genre profiles

These profiles are abstract simulator inputs. They are not replicas of named
games.

| Profile | Inspired pattern | Simulator emphasis |
|---|---|---|
| `exile-village` | Small local survival town. | Food/fuel/housing balance with moderate events. |
| `society-survival` | Central crisis society. | Fuel volatility and social stability. |
| `story-colony` | Character-driven colony. | Event pressure and social volatility. |
| `deep-fortress` | Deep simulation fortress. | Logistics drag and many interacting failure points. |
| `storm-cycle` | Run-based storm settlement. | High event pressure, volatile resources, faster growth/collapse. |

## Recommendations

### Adopt now

1. Add profile comparison to First Winter so BANISH can compare design patterns,
   not only opening policies.
2. Treat `stability` and `event_year_rate` as first-class metrics alongside
   survival, collapse, and shortage years.
3. Keep analysis docs pattern-level and cite public descriptions only.
4. Use the evolved category map in
   [`evolved-categories.md`](evolved-categories.md) to split BANISH into
   multiple simulator streams instead of one generic world-builder model.

### Prototype behind a compatibility boundary

1. Population individuality should become a second simulator after First Winter,
   likely with household/worker traits rather than named characters.
2. Meta-progression should wait until BANISH has at least two local simulations.

### Reject or defer

1. Do not copy rule tables, exact resource recipes, events, text, UI, or maps
   from any reference game.
2. Do not build a general engine until the rubric produces repeated simulator
   findings worth making interactive.

## Knowledge-system gamepack gate

The ten-game knowledge-system pack adds a second rubric layer for cross-repo
readiness. A BANISH game seed should not move from scenario pack to prototype
planning until it scores at least 3/4 on all of these axes:

| Axis | Owning repo | What must be visible |
|---|---|---|
| BANISH playability | BANISH | A repeated lossy player choice. |
| People-history continuity | LUCIA | Households, obligations, or civic memory that affect play. |
| Reference grounding | MAXIM | Concepts, mechanisms, and confusion checks to research. |
| Economy viability | CERES | Facility, storage, market, labor, or production alternatives. |
| Map/access pressure | PORTO | Place, route, terrain, seasonality, or supply reach constraints. |
| Identity continuity | CANON | Stable ids for scenario entities and consequence events. |

Validation:

```powershell
cargo run --quiet --bin validate-gamepack
```

## Nature-rite gamepack gate

The FAUNA/FLORA/RITE gamepack adds a third rubric layer for ecological and
meaning-system readiness. A BANISH game seed should not move from nature-rite
scenario pack to prototype planning until it scores at least 3/4 on all of these
axes:

| Axis | Owning repo | What must be visible |
|---|---|---|
| BANISH playability | BANISH | A repeated lossy player choice. |
| Living animal pressure | FAUNA | Animal behavior changes timing, safety, food, labor, disease, fear, or trust. |
| Plant growth/succession | FLORA | Growth, regeneration, blight, soil, fuel, medicine, fiber, or succession changes the decision. |
| Meaning/obligation | RITE | Sacred obligation changes what choices are legitimate, forbidden, costly, or trusted. |
| Cross-system coupling | BANISH + Knowledge Systems | Animal, plant, and ritual pressures form one indivisible player dilemma. |

Validation:

```powershell
cargo run --quiet --bin validate-gamepack -- data\nature-rite-gamepack.json
```

## Panel-loop gamepack gate

The panel-loop pack adds a fourth rubric layer for Design Labs-style governance.
A seed should not move from panel-loop pack to prototype planning until it scores
at least 3/4 on all axes and includes a complete brief, artifact, five-voice
panel, innovation, and handoff record.

| Axis | Owning repo | What must be visible |
|---|---|---|
| BANISH playability | BANISH | A repeated lossy player choice. |
| Repo grammar | Each Knowledge System | Each contribution uses the owning repo's actual grammar. |
| Consumer usefulness | TRACKER + downstream repos | The seed can become fixtures, validators, or scenario packets. |
| Evidence readiness | MAXIM + repo fixtures | Source prompts, fixture path, or validation command is named. |
| Boundary discipline | TRACKER | No system absorbs sibling-owned maps, economy, identity, ecology, interpretation, or ritual work. |
| Rubric learning | TRACKER + Knowledge Systems | The panel identifies a reusable scoring insight or caps it. |
| Cross-system coupling | BANISH + Knowledge Systems | The systems form one indivisible settlement dilemma. |

Validation:

```powershell
cargo run --quiet --bin validate-gamepack -- data\panel-loop-gamepack.json
```
