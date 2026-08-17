# BANISH Knowledge-System Gamepack

Status: scenario pack  
Data: [`data\knowledge-system-gamepack.json`](..\data\knowledge-system-gamepack.json)  
Validation: `cargo run --quiet --bin validate-gamepack`

## Goal

Define ten distinct BANISH game seeds that use every current Knowledge Systems
repo without collapsing their boundaries.

Each game must use:

- **LUCIA** for people-history, cultural memory, household continuity, or
  inherited obligations.
- **MAXIM** for reference-library grounding: concepts, materials, mechanisms,
  old-world/new-world bridges, and confusion checks.
- **CERES** for facility, production, storage, market, labor, and viability
  questions.
- **PORTO** for map, route, access, terrain, climate, and seasonal constraints.
- **CANON** for stable ids, aliases, scenario continuity, and event memory.

BANISH records its bounded MAXIM consumer posture in
[`maxim-adoption.toml`](..\maxim-adoption.toml). MAXIM prompts guide research;
they do not certify game rules, simulations, or factual claims.

## Ten game seeds

| # | Game | Core pressure | Strongest knowledge-system hinge |
|---:|---|---|---|
| 1 | Last Road Before Winter | Keep, move, or lose the shared forge as roads degrade. | PORTO + CERES + CANON |
| 2 | Lantern Census of the Floodplain | Make hidden households visible before evacuation. | LUCIA + PORTO + CANON |
| 3 | Orchard Oath | Turn law into living food places that can rot. | LUCIA + MAXIM + PORTO |
| 4 | Blacksoil Compact | Trade mining prosperity against inherited soil repair. | CERES + MAXIM + CANON |
| 5 | Salt Year | Treat storms as both fertility and delayed field debt. | PORTO + MAXIM + LUCIA |
| 6 | Hearthline Pass | Survive winter through connected warmth, not isolated stoves. | CERES + PORTO + MAXIM |
| 7 | Rootwater Commons | Balance living infrastructure across water, farms, roads, and homes. | PORTO + MAXIM + CERES |
| 8 | Last Market Bell | Keep distribution legitimate under rumors and hidden shortage. | CERES + LUCIA + CANON |
| 9 | Common Granary of Riverford | Make shared storage legitimate despite spoilage and free-riding. | CERES + LUCIA + PORTO |
| 10 | Pilgrim Ledger | Preserve identity through packed, anchored, salvaged, and abandoned things. | LUCIA + CANON + PORTO |

## Cross-system rubric

Score each game 0-4 on each axis. A game is ready for prototype planning only
when every axis is at least 3.

| Axis | 0 | 2 | 4 |
|---|---|---|---|
| BANISH playability | The idea is theme only. | The player pressure is named. | The player must make a clear, repeated, lossy choice. |
| LUCIA people-history | People are flavor text. | Household or civic memory is named. | People-history continuity changes what the player can trust or preserve. |
| MAXIM reference grounding | Concepts are hand-waved. | Reference concepts are named. | The game identifies mechanisms, confusion points, and old-world/new-world bridges to research. |
| CERES economy | Facilities or resources are decorative. | A facility, market, storage, labor, or viability question is named. | A CERES-style scenario could compare alternatives. |
| PORTO map/access | The map is backdrop. | Place, route, terrain, or seasonality matters. | Access constraints drive the central choice. |
| CANON continuity | Names can drift between drafts. | Scenario ids exist. | Stable ids connect entities, events, consequences, and later playtest records. |

## Validation

```powershell
cargo run --quiet --bin validate-gamepack
git grep -n "Last Road Before Winter" -- docs\knowledge-system-gamepack.md data\knowledge-system-gamepack.json
```
